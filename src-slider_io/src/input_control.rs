use async_trait::async_trait;
use log::{error, warn};
use serde_json::{json, Value};
use std::{future::Future, io, time::{Duration, Instant}};
use tokio::{
  io::{AsyncReadExt, AsyncWriteExt},
  net::windows::named_pipe::{NamedPipeServer, ServerOptions},
  select, time::{timeout, sleep},
};
use crate::{shared::worker::AsyncHaltableJob, state::SliderState};

pub const CONTROL_PIPE: &str = r"\\.\pipe\slidershim_input_control";

pub fn status(state: &SliderState) -> Value {
  let now = Instant::now();
  let gate = state.gate.lock().status(now);
  json!({
    "enabled": gate.enabled, "gated": gate.gated, "testing": gate.testing, "gameActive": gate.game_active,
    "revision": gate.revision, "airConnected": state.external_air.lock().connected(now),
  })
}

fn apply_request(state: &SliderState, request: &Value) -> Result<(), &'static str> {
  match request.get("command").and_then(Value::as_str) {
    Some("status") => Ok(()),
    Some("stop") => { state.gate.lock().stop_test(); Ok(()) },
    Some("test") => {
      let expected = request.get("expectedRevision").and_then(Value::as_u64)
        .ok_or("test requires expectedRevision from a fresh status response")?;
      if state.gate.lock().start_test_if_revision(Instant::now(), expected) { Ok(()) }
      else { Err("gating is off, revision is stale, or input control is unavailable") }
    }
    _ => Err("unknown command"),
  }
}

pub struct InputControlJob { state: SliderState }
impl InputControlJob {
  pub fn new(state: &SliderState) -> Self { Self { state: state.clone() } }

  async fn connection(&self, pipe: &mut NamedPipeServer) -> io::Result<()> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 256];
    loop {
      let count = pipe.read(&mut buffer).await?;
      if count == 0 { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "control request closed")); }
      bytes.extend_from_slice(&buffer[..count]);
      if bytes.len() > 1024 { return Err(io::Error::new(io::ErrorKind::InvalidData, "control request too long")); }
      if bytes.contains(&b'\n') { break; }
    }
    let mut response = status(&self.state);
    let result = match serde_json::from_slice::<Value>(&bytes) {
      Ok(request) => apply_request(&self.state, &request),
      Err(_) => Err("invalid JSON request"),
    };
    match result {
      Ok(()) => response = status(&self.state),
      Err(reason) => { warn!("Input control rejected request: {}", reason); response["error"] = reason.into(); }
    }
    let mut output = response.to_string();
    output.push('\n');
    pipe.write_all(output.as_bytes()).await?;
    Ok(())
  }

  async fn serve(&self) {
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut pipe = loop {
      match ServerOptions::new().first_pipe_instance(true)
        .reject_remote_clients(true).create(CONTROL_PIPE) {
        Ok(pipe) => break pipe,
        Err(error) if Instant::now() < deadline &&
          [Some(5), Some(231)].contains(&error.raw_os_error()) => {
            sleep(Duration::from_millis(50)).await;
          }
        Err(error) => {
          error!("Cannot own input control pipe; blocking keyboard output: {}", error);
          self.state.gate.lock().block();
          return;
        }
      }
    };
    self.state.gate.lock().allow();
    loop {
      if let Err(error) = pipe.connect().await {
        error!("Input control connection failed; blocking keyboard output: {}", error);
        self.state.gate.lock().block();
        return;
      }
      let next = match ServerOptions::new()
        .reject_remote_clients(true).create(CONTROL_PIPE) {
        Ok(pipe) => pipe,
        Err(error) => {
          error!("Cannot own input control pipe; blocking keyboard output: {}", error);
          self.state.gate.lock().block();
          return;
        }
      };
      match timeout(Duration::from_millis(500), self.connection(&mut pipe)).await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => warn!("Input control failed: {}", error),
        Err(_) => warn!("Input control request timed out"),
      }
      pipe = next;
    }
  }
}
#[async_trait]
impl AsyncHaltableJob for InputControlJob {
  async fn run<F: Future<Output = ()> + Send>(self, stop: F) {
    select! { _ = stop => {}, _ = self.serve() => {} }
    self.state.gate.lock().clear();
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn test_requires_gating_and_fresh_revision() {
    let state = SliderState::new();
    state.gate.lock().set_gated(false);
    let old = status(&state)["revision"].as_u64().unwrap();
    assert!(apply_request(&state, &json!({"command":"test","expectedRevision":old})).is_err());
    assert!(status(&state)["enabled"].as_bool().unwrap());
    assert!(apply_request(&state, &json!({"command":"stop"})).is_ok());
    assert!(status(&state)["enabled"].as_bool().unwrap());
    assert!(apply_request(&state, &json!({"command":"test","expectedRevision":old})).is_err());
    assert!(apply_request(&state, &json!({"command":"test"})).is_err());
    state.gate.lock().set_gated(true);
    assert!(!status(&state)["enabled"].as_bool().unwrap());
    let revision = status(&state)["revision"].as_u64().unwrap();
    assert!(apply_request(&state, &json!({"command":"test","expectedRevision":revision})).is_ok());
    assert!(status(&state)["testing"].as_bool().unwrap());
    assert!(apply_request(&state, &json!({"command":"stop"})).is_ok());
    assert!(!status(&state)["enabled"].as_bool().unwrap());
    assert!(apply_request(&state, &json!({"command":"test","expectedRevision":revision})).is_err());
  }

  #[tokio::test]
  async fn named_pipe_client_receives_default_gated_status() {
    use tokio::net::windows::named_pipe::ClientOptions;
    let name = format!(r"\\.\pipe\slidershim-control-test-{}", std::process::id());
    let mut server = ServerOptions::new().first_pipe_instance(true).create(&name).unwrap();
    let mut client = ClientOptions::new().read(true).write(true).open(&name).unwrap();
    server.connect().await.unwrap();
    let state = SliderState::new();
    let revision = status(&state)["revision"].as_u64().unwrap();
    let job = InputControlJob::new(&state);
    let task = tokio::spawn(async move { job.connection(&mut server).await });
    let request = "{\"command\":\"status\"}\n";
    client.write_all(request.as_bytes()).await.unwrap();
    let mut response = vec![];
    timeout(Duration::from_secs(2), client.read_to_end(&mut response)).await.unwrap().unwrap();
    task.await.unwrap().unwrap();
    let response: Value = serde_json::from_slice(&response).unwrap();
    assert_eq!(response["testing"], false);
    assert_eq!(response["gated"], true);
    assert_eq!(response["enabled"], false);
    assert_eq!(response["revision"].as_u64().unwrap(), revision);
  }
}
