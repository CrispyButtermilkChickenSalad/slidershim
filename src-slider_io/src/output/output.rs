use async_trait::async_trait;
use log::error;
use std::time::{Duration, Instant};
use tokio::time::{interval, Interval};

use crate::{shared::worker::AsyncJob, state::SliderState};

use super::{
  config::OutputMode, gamepad::GamepadOutput, hori::HoriOutput, keyboard::KeyboardOutput,
};

pub trait OutputHandler: Send {
  fn tick(&mut self, flat_input: &Vec<bool>) -> bool;
  fn reset(&mut self);
}

pub struct OutputJob {
  state: SliderState,
  mode: OutputMode,
  sensitivity: u8,
  handler: Option<Box<dyn OutputHandler>>,
  timer: Interval,
  was_enabled: bool,
}

impl OutputJob {
  pub fn new(state: &SliderState, mode: &OutputMode) -> Self {
    Self {
      state: state.clone(),
      mode: mode.clone(),
      sensitivity: 0,
      handler: None,
      timer: interval(Duration::MAX),
      was_enabled: false,
    }
  }
}

#[async_trait]
impl AsyncJob for OutputJob {
  async fn setup(&mut self) -> bool {
    match self.mode {
      OutputMode::Keyboard {
        layout,
        polling,
        sensitivity,
        direct_input,
      } => {
        self.sensitivity = sensitivity;
        self.handler = Some(Box::new(KeyboardOutput::new_with_air_keys(
          layout, direct_input,
          if self.state.use_external_air { Some(self.state.air_key_codes) } else { None })));
        self.timer = interval(Duration::from_micros(polling.to_t_u64()));

        true
      }
      OutputMode::Gamepad {
        layout,
        polling,
        sensitivity,
      } => {
        self.sensitivity = sensitivity;
        let handler = GamepadOutput::new(layout.clone());
        self.timer = interval(Duration::from_micros(polling.to_t_u64()));

        match handler {
          Some(handler) => {
            self.handler = Some(Box::new(handler));
            true
          }
          None => false,
        }
      }
      OutputMode::Hori {
        layout,
        polling,
        sensitivity,
      } => {
        self.sensitivity = sensitivity;
        let handler = HoriOutput::new(layout.clone());
        self.timer = interval(Duration::from_micros(polling.to_t_u64()));

        match handler {
          Some(handler) => {
            self.handler = Some(Box::new(handler));
            true
          }
          None => false,
        }
      }
      _ => {
        error!("Not implemented");
        false
      }
    }
  }

  async fn tick(&mut self) -> bool {
    let gated = matches!(self.mode, OutputMode::Keyboard { .. });
    let enabled = !gated || self.state.gate.lock().status(Instant::now()).enabled;
    let mut flat_input = {
      let input_handle = self.state.input.lock();
      input_handle.to_flat(&self.sensitivity)
    };
    if self.state.use_external_air {
      for (value, sensor) in flat_input[32..38].iter_mut()
        .zip(self.state.external_air.lock().sensors(Instant::now())) {
        *value = sensor != 0;
      }
    }

    if let Some(handler) = self.handler.as_mut() {
      if enabled {
        if !handler.tick(&flat_input) {
          error!("Keyboard/output transmission failed; disabling input");
          self.state.gate.lock().block();
          handler.reset();
          self.was_enabled = false;
          self.timer.tick().await;
          return false;
        }
      } else if self.was_enabled {
        handler.reset();
      }
    }
    self.was_enabled = enabled;
    self.timer.tick().await;

    true
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::output::config::{KeyboardLayout, PollingRate};
  use std::sync::{Arc, Mutex};
  struct Recorder(Arc<Mutex<Vec<Vec<bool>>>>);
  impl OutputHandler for Recorder {
    fn tick(&mut self, input: &Vec<bool>) -> bool {
      self.0.lock().unwrap().push(input.clone()); true
    }
    fn reset(&mut self) { self.0.lock().unwrap().push(vec![false; 41]); }
  }
  #[tokio::test]
  async fn ungated_slider_and_air_emit_without_a_game_but_faults_release_keys() {
    let mut state = SliderState::new();
    state.gate.lock().set_gated(false);
    state.use_external_air = true;
    state.input.lock().ground[0] = 255;
    state.external_air.lock().update([1; 6], Instant::now());
    let events = Arc::new(Mutex::new(vec![]));
    let mode = OutputMode::Keyboard { layout: KeyboardLayout::Tasoller,
      polling: PollingRate::Hundred, sensitivity: 20, direct_input: false };
    let mut job = OutputJob::new(&state, &mode);
    job.timer = interval(Duration::from_millis(1));
    job.handler = Some(Box::new(Recorder(events.clone())));
    job.sensitivity = 20;
    job.tick().await;
    assert!(events.lock().unwrap()[0][0]);
    assert!(events.lock().unwrap()[0][32..38].iter().all(|value| *value));
    state.gate.lock().stop_test();
    job.tick().await;
    assert!(events.lock().unwrap().last().unwrap()[0]);
    state.gate.lock().refresh_game(Instant::now(), true);
    job.tick().await;
    assert!(events.lock().unwrap().last().unwrap()[0]);
    state.gate.lock().refresh_game(Instant::now(), false);
    job.tick().await;
    assert!(events.lock().unwrap().last().unwrap()[0]);
    state.gate.lock().block();
    job.tick().await;
    assert!(events.lock().unwrap().last().unwrap().iter().all(|value| !*value));
    let count = events.lock().unwrap().len();
    job.tick().await;
    assert_eq!(events.lock().unwrap().len(), count);
    state.gate.lock().allow();
    job.tick().await;
    assert!(events.lock().unwrap().last().unwrap()[0]);
  }

  #[tokio::test]
  async fn switching_gate_releases_held_slider_and_air_until_game_is_active() {
    let mut state = SliderState::new();
    state.gate.lock().set_gated(false);
    state.use_external_air = true;
    state.input.lock().ground[0] = 255;
    state.external_air.lock().update([1; 6], Instant::now());
    let events = Arc::new(Mutex::new(vec![]));
    let mode = OutputMode::Keyboard { layout: KeyboardLayout::Tasoller,
      polling: PollingRate::Hundred, sensitivity: 20, direct_input: false };
    let mut job = OutputJob::new(&state, &mode);
    job.timer = interval(Duration::from_millis(1));
    job.handler = Some(Box::new(Recorder(events.clone())));
    job.sensitivity = 20;
    job.tick().await;
    state.gate.lock().set_gated(true);
    job.tick().await;
    assert!(events.lock().unwrap().last().unwrap().iter().all(|value| !*value));
    state.gate.lock().refresh_game(Instant::now(), true);
    job.tick().await;
    let recorded = events.lock().unwrap();
    assert!(recorded.last().unwrap()[0]);
    assert!(recorded.last().unwrap()[32..38].iter().all(|value| *value));
  }
}

impl Drop for OutputJob {
  fn drop(&mut self) {
    if let Some(handler) = self.handler.as_mut() {
      handler.reset();
    }
  }
}
