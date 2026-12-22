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
