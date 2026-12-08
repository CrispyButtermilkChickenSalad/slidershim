use log::{info, warn};
use serde_json::Value;
use std::fs;

use crate::{
  device::config::DeviceMode, lighting::config::LightsMode, output::config::OutputMode, system,
};

#[derive(Debug, Clone)]
pub struct Config {
  pub raw: String,
  pub device_mode: DeviceMode,
  pub output_mode: OutputMode,
  pub lights_mode: LightsMode,
}

#[cfg(test)]
mod tests {
  use super::*;

  fn openithm_config() -> Value {
    let mut value: Value = serde_json::from_str(&Config::default().raw).unwrap();
    value["deviceMode"] = "openithm".into();
    value
  }

  #[test]
  fn openithm_settings_round_trip_and_allow_zero_brightness() {
    let mut value = openithm_config();
    value["openithmSerialPort"] = " COM8 ".into();
    value["openithmBrightness"] = 0.into();
    let config = Config::from_str(&value.to_string()).unwrap();
    assert!(matches!(&config.device_mode,
      DeviceMode::Openithm { port, brightness: 0, correct_colors: false } if port == "COM8"));
    assert!(Config::from_str(&config.raw).is_some());
    assert!(Config::from_str(&Config::default().raw).is_some());
  }

  #[test]
  fn openithm_rejects_invalid_brightness_and_empty_port() {
    for brightness in [-1, 256] {
      let mut value = openithm_config();
      value["openithmBrightness"] = brightness.into();
      assert!(Config::from_str(&value.to_string()).is_none());
    }

    let mut value = openithm_config();
    value["openithmSerialPort"] = " ".into();
    assert!(Config::from_str(&value.to_string()).is_none());
  }

  #[test]
  fn openithm_color_correction_defaults_off_and_round_trips() {
    let mut value = openithm_config();
    value.as_object_mut().unwrap().remove("openithmCorrectColors");
    let legacy = Config::from_str(&value.to_string()).unwrap();
    assert!(matches!(legacy.device_mode, DeviceMode::Openithm { correct_colors: false, .. }));
    value["openithmCorrectColors"] = true.into();
    let updated = Config::from_str(&value.to_string()).unwrap();
    assert!(matches!(updated.device_mode, DeviceMode::Openithm { correct_colors: true, .. }));
    assert!(Config::from_str(&updated.raw).is_some());
    value["openithmCorrectColors"] = "yes".into();
    assert!(Config::from_str(&value.to_string()).is_none());
  }

  #[test]
  fn openithm_rejects_emulation_and_shared_serial_port() {
    let mut value = openithm_config();
    value["outputMode"] = "kb-32-tasoller".into();
    assert!(Config::from_str(&value.to_string()).is_none());
    value["outputMode"] = "none".into();
    value["ledMode"] = "serial".into();
    value["ledSerialPort"] = " com8 ".into();
    assert!(Config::from_str(&value.to_string()).is_none());
    value["ledSerialPort"] = "COM5".into();
    assert!(Config::from_str(&value.to_string()).is_some());
  }

  #[test]
  fn existing_devices_still_accept_keyboard_output() {
    let mut value = openithm_config();
    value["outputMode"] = "kb-32-tasoller".into();
    for device in [
      "none",
      "tasoller-one",
      "yuancon",
      "yubideck",
      "diva",
      "brokenithm",
    ] {
      value["deviceMode"] = device.into();
      assert!(Config::from_str(&value.to_string()).is_some(), "{}", device);
    }
  }
}

impl Config {
  pub fn from_str(s: &str) -> Option<Config> {
    let v: Value = serde_json::from_str(s).ok()?;

    let config = Config {
      raw: s.to_string(),
      device_mode: DeviceMode::from_serde_value(&v)?,
      output_mode: OutputMode::from_serde_value(&v)?,
      lights_mode: LightsMode::from_serde_value(&v)?,
    };
    if let DeviceMode::Openithm { port, .. } = &config.device_mode {
      if port.is_empty() {
        warn!("Openithm requires a serial port");
        return None;
      }
      if !matches!(config.output_mode, OutputMode::None) {
        warn!("Openithm requires output mode None to preserve native keyboard input");
        return None;
      }
      if let LightsMode::Serial {
        port: input_port, ..
      } = &config.lights_mode
      {
        if port.eq_ignore_ascii_case(input_port.trim()) {
          warn!("Openithm output and serial LED input must use different ports");
          return None;
        }
      }
    }
    Some(config)
  }

  fn default() -> Self {
    Self::from_str(
      r##"{
      "deviceMode": "none",
      "outputMode": "none",
      "ledMode": "none",
      "disableAirStrings": false,
      "divaSerialPort": "COM1",
      "divaBrightness": 63,
      "openithmSerialPort": "COM8",
      "openithmBrightness": 63,
      "openithmCorrectColors": false,
      "brokenithmPort": 1606,
      "keyboardSensitivity": 20,
      "keyboardDirectInput": false,
      "outputPolling": "100",
      "outputWebsocketUrl": "localhost:3000",
      "ledFaster": false,
      "ledColorActive": "#ff00ff",
      "ledColorInactive": "#ffff00",
      "ledColorAirActive": "#0086ed",
      "ledColorAirInactive": "#000000",
      "ledSensitivity": 20,
      "ledWebsocketUrl": "localhost:3001",
      "ledSerialPort": "COM5"
    }"##,
    )
    .unwrap()
  }

  fn load_saved() -> Option<Self> {
    let config_path = system::get_config_path()?;
    if !config_path.exists() {
      return None;
    }
    info!("Config file found at {:?}", config_path);
    let saved_data = fs::read_to_string(config_path.as_path()).ok()?;
    return Self::from_str(saved_data.as_str());
  }

  pub fn load() -> Self {
    let t = Self::load_saved();
    warn!("{:?}", t);
    t.or_else(|| {
      warn!("Config loading from file failed, using default");
      Some(Self::default())
    })
    .unwrap()
  }

  pub fn save(&self) -> Option<()> {
    info!("Config saving...");
    let config_path = system::get_config_path()?;
    info!("Config saving to {:?}", config_path);
    fs::write(config_path.as_path(), self.raw.as_str()).unwrap();
    info!("Config saved");

    Some(())
  }
}
