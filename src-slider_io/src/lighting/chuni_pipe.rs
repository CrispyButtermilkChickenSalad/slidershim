use async_trait::async_trait;
use log::{error, info, warn};
use std::{future::Future, io, time::Duration};
use tokio::{
  io::AsyncReadExt,
  net::windows::named_pipe::{ClientOptions, NamedPipeClient},
  select,
  time::sleep,
};

use crate::{shared::worker::AsyncHaltableJob, state::SliderState};
use super::chuni_protocol::{LedFrame, LedParser};

const PIPE: &str = r"\\.\pipe\chuni_led";

pub struct ChuniPipeJob {
  state: SliderState,
}

impl ChuniPipeJob {
  pub fn new(state: &SliderState) -> Self {
    Self { state: state.clone() }
  }

  async fn read_stream(&self, mut pipe: NamedPipeClient) -> io::Result<()> {
    let mut parser = LedParser::new();
    let mut buffer = [0; 4096];
    loop {
      let count = pipe.read(&mut buffer).await?;
      if count == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "LED pipe closed"));
      }
      for byte in &buffer[..count] {
        match parser.feed(*byte) {
          Ok(Some(frame)) => {
            let mut lights = self.state.lights.lock();
            match frame {
              LedFrame::Ground(rgb) => lights.ground = rgb,
              LedFrame::LeftAir(rgb) => lights.air_left = rgb,
              LedFrame::RightAir(rgb) => lights.air_right = rgb,
            }
            lights.dirty = true;
          }
          Ok(None) => {}
          Err(reason) => warn!("Chunithm LED pipe: {}", reason),
        }
      }
    }
  }

  async fn receive(&self, name: &str) {
    let mut waiting = false;
    loop {
      match ClientOptions::new().read(true).write(false).open(name) {
        Ok(pipe) => {
          waiting = false;
          info!("Chunithm LED pipe connected");
          if let Err(e) = self.read_stream(pipe).await {
            warn!("Chunithm LED pipe disconnected: {}; reconnecting", e);
          }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound || e.raw_os_error() == Some(231) => {
          if !waiting {
            warn!("Waiting for Chunithm LED pipe: {}", e);
            waiting = true;
          }
        }
        Err(e) => {
          error!("Cannot open Chunithm LED pipe: {}", e);
          return;
        }
      }
      sleep(Duration::from_secs(1)).await;
    }
  }
}

#[async_trait]
impl AsyncHaltableJob for ChuniPipeJob {
  async fn run<F: Future<Output = ()> + Send>(self, stop_signal: F) {
    select! {
      _ = stop_signal => info!("Chunithm LED pipe stopped"),
      _ = self.receive(PIPE) => {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use tokio::{io::AsyncWriteExt, net::windows::named_pipe::ServerOptions, time::timeout};

  #[tokio::test]
  async fn pipe_updates_lights_without_touching_slider_or_air_input() {
    let name = format!(r"\\.\pipe\slidershim-led-test-{}", std::process::id());
    let mut server = ServerOptions::new().first_pipe_instance(true).create(&name).unwrap();
    let client = ClientOptions::new().read(true).write(false).open(&name).unwrap();
    server.connect().await.unwrap();
    let state = SliderState::new();
    state.input.lock().ground[4] = 123;
    state.input.lock().air[2] = 1;
    let job = ChuniPipeJob::new(&state);
    let task = tokio::spawn(async move { job.read_stream(client).await });
    let mut frame = vec![0xe0, 2];
    frame.extend([1, 2, 3].repeat(31));
    server.write_all(&frame[..20]).await.unwrap();
    server.write_all(&frame[20..]).await.unwrap();
    timeout(Duration::from_secs(2), async {
      loop {
        if state.lights.lock().dirty { break; }
        sleep(Duration::from_millis(1)).await;
      }
    }).await.unwrap();
    assert_eq!(&state.lights.lock().ground[..3], &[2, 3, 1]);
    assert_eq!(state.input.lock().ground[4], 123);
    assert_eq!(state.input.lock().air[2], 1);
    drop(server);
    assert!(timeout(Duration::from_secs(2), task).await.unwrap().unwrap().is_err());
  }

  #[tokio::test]
  async fn stop_cancels_waiting_for_the_game() {
    let job = ChuniPipeJob::new(&SliderState::new());
    timeout(Duration::from_secs(2), job.run(async {})).await.unwrap();
  }
}
