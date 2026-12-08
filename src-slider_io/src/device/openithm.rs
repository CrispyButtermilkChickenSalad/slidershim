use log::{error, info};
use serialport::COMPort;
use std::{io::Write, thread, time::Duration};
use winapi::um::winuser::GetAsyncKeyState;

use crate::{shared::worker::ThreadJob, state::SliderState};

use super::openithm_protocol::{keyboard_ground, led_frame, AIR_KEYS};

pub struct OpenithmJob {
  state: SliderState,
  port: String,
  brightness: u8,
  correct_colors: bool,
  lights_enabled: bool,
  serial_port: Option<COMPort>,
}

impl OpenithmJob {
  pub fn new(
    state: &SliderState,
    port: &str,
    brightness: u8,
    correct_colors: bool,
    lights_enabled: bool,
  ) -> Self {
    Self {
      state: state.clone(),
      port: port.to_string(),
      brightness,
      correct_colors,
      lights_enabled,
      serial_port: None,
    }
  }
}

fn pressed(key: i32) -> bool {
  unsafe { GetAsyncKeyState(key) < 0 }
}

impl ThreadJob for OpenithmJob {
  fn setup(&mut self) -> bool {
    info!("Openithm uses native USB keyboard input; output emulation is disabled");
    if self.lights_enabled {
      match serialport::new(&self.port, 115200)
        .timeout(Duration::from_millis(100))
        .open_native()
      {
        Ok(port) => {
          info!("Openithm lighting port opened at {}", self.port);
          self.serial_port = Some(port);
        }
        Err(err) => {
          error!("Cannot open Openithm lighting port {}: {}", self.port, err);
          return false;
        }
      }
    }
    true
  }

  fn tick(&mut self) -> bool {
    {
      let mut input = self.state.input.lock();
      input.ground = keyboard_ground(pressed);
      input.air = AIR_KEYS.map(|key| if pressed(key) { 1 } else { 0 });
    }
    if let Some(port) = self.serial_port.as_mut() {
      let frame = {
        let mut lights = self.state.lights.lock();
        let frame = led_frame(&lights.ground, self.brightness, self.correct_colors);
        lights.dirty = false;
        frame
      };
      if let Err(err) = port.write_all(&frame) {
        error!(
          "Openithm lighting write failed on {}: {}. Reconnect and Apply to retry.",
          self.port, err
        );
        // Do not send another frame after a partial write: the firmware cannot resync.
        self.serial_port.take();
      }
    }
    // Refresh even unchanged frames before the firmware's loop-count watchdog expires.
    thread::sleep(Duration::from_millis(20));
    true
  }
}
