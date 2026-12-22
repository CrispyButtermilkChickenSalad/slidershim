use hidapi::HidApi;
use log::{error, info, warn};
use std::{thread, time::{Duration, Instant}};
use crate::{
  air_protocol::{decode_report, AIR_USAGE, AIR_USAGE_PAGE},
  shared::worker::ThreadJob,
  state::SliderState,
};

pub struct AirHidJob {
  state: SliderState,
  vendor: u16,
  product: u16,
  serial: String,
  api: Option<HidApi>,
  device: Option<hidapi::HidDevice>,
  next_retry: Instant,
}

impl AirHidJob {
  pub fn new(state: &SliderState, vendor: u16, product: u16, serial: &str) -> Self {
    Self { state: state.clone(), vendor, product, serial: serial.to_string(),
      api: None, device: None, next_retry: Instant::now() }
  }

  fn connect(&mut self) -> Result<(), String> {
    let api = self.api.as_mut().ok_or("HID API unavailable")?;
    api.refresh_devices().map_err(|error| error.to_string())?;
    let matches: Vec<_> = api.device_list().filter(|device|
      device.vendor_id() == self.vendor && device.product_id() == self.product
        && device.usage_page() == AIR_USAGE_PAGE && device.usage() == AIR_USAGE
        && (self.serial.is_empty() || device.serial_number() == Some(self.serial.as_str())))
      .collect();
    if matches.len() != 1 {
      return Err(format!("Expected one matching air HID interface; found {}", matches.len()));
    }
    self.device = Some(matches[0].open_device(api).map_err(|error| error.to_string())?);
    info!("Air sensor HID connected (COM8 remains unopened)");
    Ok(())
  }
}

impl ThreadJob for AirHidJob {
  fn setup(&mut self) -> bool {
    match HidApi::new() {
      Ok(api) => { self.api = Some(api); true }
      Err(error) => { error!("Cannot initialize air HID: {}", error); false }
    }
  }

  fn tick(&mut self) -> bool {
    if self.device.is_none() {
      if Instant::now() < self.next_retry {
        thread::sleep(Duration::from_millis(50));
        return false;
      }
      self.next_retry = Instant::now() + Duration::from_secs(1);
      if let Err(error) = self.connect() {
        warn!("Air HID unavailable: {}", error);
        return false;
      }
    }
    let mut report = [0; 64];
    match self.device.as_ref().unwrap().read_timeout(&mut report, 50) {
      Ok(0) => false,
      Ok(count) => match decode_report(&report[..count]) {
        Some(values) => {
          self.state.external_air.lock().update(values, Instant::now());
          true
        }
        None => {
          warn!("Invalid air HID report; releasing sensors");
          self.state.external_air.lock().clear();
          false
        }
      },
      Err(error) => {
        warn!("Air HID disconnected: {}; releasing sensors", error);
        self.state.external_air.lock().clear();
        self.device = None;
        self.next_retry = Instant::now() + Duration::from_secs(1);
        false
      }
    }
  }
}

impl Drop for AirHidJob {
  fn drop(&mut self) { self.state.external_air.lock().clear(); }
}
