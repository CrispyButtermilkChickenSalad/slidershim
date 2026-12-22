use log::{info, warn};
use serde_json::Value;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

use crate::{
  device::config::DeviceMode, lighting::config::LightsMode, output::config::OutputMode, system,
};

#[derive(Debug, Clone)]
pub struct Config {
  pub raw: String,
  pub device_mode: DeviceMode,
  pub output_mode: OutputMode,
  pub lights_mode: LightsMode,
  pub games: Vec<GameProfile>,
  pub keyboard_gated: bool,
  pub air_hid: bool,
  pub air_vendor_id: u16,
  pub air_product_id: u16,
  pub air_serial: String,
  pub air_key_codes: [usize; 6],
  pub airslider_launcher: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GameProfile {
  pub name: String,
  pub executable_path: String,
  pub launch_path: String,
}

pub fn valid_executable_path(path: &str) -> bool {
  let path = Path::new(path);
  path.is_absolute() && path.extension().and_then(|ext| ext.to_str())
    .map_or(false, |ext| ext.eq_ignore_ascii_case("exe"))
}

pub fn valid_launch_path(path: &str) -> bool {
  let path = Path::new(path);
  path.is_absolute() && path.extension().and_then(|ext| ext.to_str()).map_or(false, |ext| {
    ["exe", "bat", "cmd"].iter().any(|allowed| ext.eq_ignore_ascii_case(allowed))
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn diva_lighting_changes_preserve_inputs_but_other_changes_require_rebuild() {
    let mut value: Value = serde_json::from_str(&Config::default().raw).unwrap();
    value["deviceMode"] = "diva".into();
    value["outputMode"] = "kb-32-tasoller".into();
    let original = Config::from_str(&value.to_string()).unwrap();
    value["ledMode"] = "chuni-pipe".into();
    let pipe = Config::from_str(&value.to_string()).unwrap();
    assert!(original.can_update_lighting(&pipe));
    value["ledMode"] = "serial".into();
    let serial = Config::from_str(&value.to_string()).unwrap();
    assert!(pipe.can_update_lighting(&serial));
    for (key, changed) in [
      ("divaSerialPort", Value::from("COM2")),
      ("divaBrightness", Value::from(64)),
      ("outputPolling", Value::from("500")),
      ("keyboardSensitivity", Value::from(21)),
      ("airInputMode", Value::from("vendor-hid")),
      ("airKeyCodes", serde_json::json!([190,191,186,222,219,221])),
    ] {
      let mut changed_value = value.clone();
      changed_value[key] = changed;
      let changed = Config::from_str(&changed_value.to_string()).unwrap();
      assert!(!original.can_update_lighting(&changed), "{}", key);
    }
    value["deviceMode"] = "none".into();
    let other = Config::from_str(&value.to_string()).unwrap();
    assert!(!other.can_update_lighting(&other));
  }

  #[test]
  fn diva_rejects_serial_lighting_that_owns_the_slider_port() {
    let mut value: Value = serde_json::from_str(&Config::default().raw).unwrap();
    value["deviceMode"] = "diva".into();
    value["divaSerialPort"] = "COM4".into();
    value["ledMode"] = "serial".into();
    value["ledSerialPort"] = " com4 ".into();
    assert!(Config::from_str(&value.to_string()).is_none());
    value["ledSerialPort"] = "COM5".into();
    assert!(Config::from_str(&value.to_string()).is_some());
    value["ledMode"] = "chuni-pipe".into();
    value["ledSerialPort"] = "COM4".into();
    assert!(Config::from_str(&value.to_string()).is_some());
  }

  #[test]
  fn gate_defaults_on_preserves_explicit_choice_and_diva_connection() {
    let mut value: Value = serde_json::from_str(&Config::default().raw).unwrap();
    value["deviceMode"] = "diva".into();
    let original = Config::from_str(&value.to_string()).unwrap();
    assert!(original.keyboard_gated);
    value["keyboardGated"] = false.into();
    let ungated = Config::from_str(&value.to_string()).unwrap();
    assert!(!ungated.keyboard_gated);
    assert!(original.can_update_lighting(&ungated));
    value["keyboardGated"] = true.into();
    assert!(Config::from_str(&value.to_string()).unwrap().keyboard_gated);
    value["keyboardGated"] = "true".into();
    assert!(Config::from_str(&value.to_string()).is_none());
  }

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
      DeviceMode::Openithm { port, brightness: 0 } if port == "COM8"));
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

    #[test]
    fn game_profiles_require_exact_absolute_images_and_separate_launch_paths() {
      let mut value: Value = serde_json::from_str(&Config::default().raw).unwrap();
      value["gameProfiles"] = serde_json::json!([{
        "name":"Game", "executablePath":r"C:\Games\game.exe", "launchPath":r"C:\Games\Play.bat"
      }]);
      assert!(Config::from_str(&value.to_string()).is_some());
      value["gameProfiles"][0]["executablePath"] = "game.exe".into();
      assert!(Config::from_str(&value.to_string()).is_none());
      value["gameProfiles"][0]["executablePath"] = r"C:\Games\Play.bat".into();
      assert!(Config::from_str(&value.to_string()).is_none());
    }
  }
}

impl Config {
  pub fn can_update_lighting(&self, next: &Self) -> bool {
    matches!(self.device_mode, DeviceMode::DivaSlider { .. })
      && self.device_mode == next.device_mode
      && self.output_mode == next.output_mode
      && self.games == next.games
      && self.air_hid == next.air_hid
      && self.air_vendor_id == next.air_vendor_id
      && self.air_product_id == next.air_product_id
      && self.air_serial == next.air_serial
      && self.air_key_codes == next.air_key_codes
      && self.airslider_launcher == next.airslider_launcher
  }

  pub fn from_str(s: &str) -> Option<Config> {
    let v: Value = serde_json::from_str(s).ok()?;

    let config = Config {
      raw: s.to_string(),
      device_mode: DeviceMode::from_serde_value(&v)?,
      output_mode: OutputMode::from_serde_value(&v)?,
      lights_mode: LightsMode::from_serde_value(&v)?,
      games: match v.get("gameProfiles") {
        None => vec![],
        Some(value) => match serde_json::from_value::<Vec<GameProfile>>(value.clone()) {
          Ok(games) if games.len() <= 32 && games.iter().all(|game|
            !game.name.trim().is_empty() && valid_executable_path(&game.executable_path)
              && valid_launch_path(&game.launch_path)) => games,
          _ => { warn!("Game profiles require names and absolute executable/launch paths"); return None; }
        },
      },
      keyboard_gated: match v.get("keyboardGated") {
        None => true,
        Some(Value::Bool(value)) => *value,
        Some(_) => { warn!("keyboardGated must be a boolean"); return None; }
      },
      air_hid: match v.get("airInputMode").and_then(Value::as_str).unwrap_or("none") {
        "none" => false,
        "vendor-hid" => true,
        _ => { warn!("Unknown air input mode"); return None; }
      },
      air_vendor_id: match v.get("airVendorId") {
        None => 0x2341,
        Some(value) => u16::try_from(value.as_u64()?).ok()?,
      },
      air_product_id: match v.get("airProductId") {
        None => 0x8037,
        Some(value) => u16::try_from(value.as_u64()?).ok()?,
      },
      air_serial: v.get("airSerialNumber").and_then(Value::as_str).unwrap_or("").to_string(),
      air_key_codes: match v.get("airKeyCodes") {
        None => [0xbf, 0xbe, 0xde, 0xba, 0xdd, 0xdb],
        Some(value) => {
          let codes = value.as_array()?;
          if codes.len() != 6 { warn!("Air key mapping requires six virtual keys"); return None; }
          let mut keys = [0; 6];
          for (key, value) in keys.iter_mut().zip(codes) {
            let code = value.as_u64()?;
            if code == 0 || code > 255 { warn!("Invalid air virtual key"); return None; }
            *key = code as usize;
          }
          keys
        }
      },
      airslider_launcher: v.get("airsliderLauncherPath").and_then(Value::as_str).unwrap_or("").to_string(),
    };
    if !config.airslider_launcher.is_empty() && !valid_executable_path(&config.airslider_launcher) {
      warn!("Airslider launcher requires an absolute executable path");
      return None;
    }
    if let DeviceMode::DivaSlider { port, .. } = &config.device_mode {
      if let LightsMode::Serial { port: input_port, .. } = &config.lights_mode {
        if port.trim().eq_ignore_ascii_case(input_port.trim()) {
          warn!("Diva slider output and serial LED input must use different ports");
          return None;
        }
      }
    }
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
    if let Err(error) = fs::write(config_path.as_path(), self.raw.as_str()) {
      warn!("Cannot save configuration: {}", error);
      return None;
    }
    info!("Config saved");

    Some(())
  }
}
