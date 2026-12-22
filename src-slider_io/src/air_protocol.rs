use std::time::{Duration, Instant};

pub const AIR_USAGE_PAGE: u16 = 0xff60;
pub const AIR_USAGE: u16 = 1;

pub fn decode_report(report: &[u8]) -> Option<[u8; 6]> {
  if report.len() != 3 || report[0] != 0x10 || report[1] != 1 || report[2] & 0xc0 != 0 {
    return None;
  }
  let mut sensors = [0; 6];
  for (index, sensor) in sensors.iter_mut().enumerate() {
    *sensor = (report[2] >> index) & 1;
  }
  Some(sensors)
}

#[derive(Default)]
pub struct AirInput {
  values: [u8; 6],
  received: Option<Instant>,
}

impl AirInput {
  pub fn update(&mut self, values: [u8; 6], now: Instant) {
    self.values = values;
    self.received = Some(now);
  }

  pub fn clear(&mut self) {
    self.values = [0; 6];
    self.received = None;
  }

  pub fn connected(&self, now: Instant) -> bool {
    self.received.map_or(false, |time| now.saturating_duration_since(time) < Duration::from_millis(250))
  }

  pub fn sensors(&self, now: Instant) -> [u8; 6] {
    if self.connected(now) { self.values } else { [0; 6] }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::{Duration, Instant};

  #[test]
  fn six_sensors_keep_their_declared_order() {
    assert_eq!(decode_report(&[0x10, 1, 0b100101]), Some([1, 0, 1, 0, 0, 1]));
    assert_eq!(decode_report(&[0x10, 1, 0]), Some([0; 6]));
  }

  #[test]
  fn malformed_or_incompatible_reports_are_rejected() {
    for report in [&[0x10, 1][..], &[0x11, 1, 0], &[0x10, 2, 0],
      &[0x10, 1, 0x80], &[0x10, 1, 0, 0]] {
      assert_eq!(decode_report(report), None);
    }
  }

  #[test]
  fn stale_or_disconnected_input_releases_all_sensors() {
    let now = Instant::now();
    let mut state = AirInput::default();
    assert_eq!(state.sensors(now), [0; 6]);
    state.update([1; 6], now);
    assert_eq!(state.sensors(now), [1; 6]);
    assert_eq!(state.sensors(now + Duration::from_millis(250)), [0; 6]);
    state.clear();
    assert_eq!(state.sensors(now), [0; 6]);
  }
}
