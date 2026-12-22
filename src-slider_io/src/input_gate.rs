#[cfg(test)]
mod tests {
  use super::*;
  use std::time::{Duration, Instant};

  #[test]
  fn starts_disabled_and_tests_expire_without_ui_polling() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    assert!(!gate.status(now).enabled);
    gate.start_test(now);
    assert!(gate.status(now).testing);
    assert!(!gate.status(now + Duration::from_secs(10)).enabled);
  }

  #[test]
  fn game_detection_expires_if_watcher_stops() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    gate.refresh_game(now, true);
    assert!(gate.status(now).game_active);
    assert!(!gate.status(now + Duration::from_secs(2)).enabled);
    gate.refresh_game(now, false);
    assert!(!gate.status(now).enabled);
  }

  #[test]
  fn stopping_a_test_does_not_disable_a_running_game() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    gate.start_test(now);
    gate.refresh_game(now, true);
    gate.stop_test();
    assert!(!gate.status(now).testing);
    assert!(gate.status(now).enabled);
    gate.clear();
    assert!(!gate.status(now).enabled);
  }

  #[test]
  fn matches_full_paths_not_similarly_named_processes() {
    assert!(matches_game_path(
      r"C:\Games\ChusanApp.exe", r"\\?\c:\games\chusanapp.EXE"));
    assert!(!matches_game_path(
      r"C:\Games\ChusanApp.exe", r"C:\Other\ChusanApp.exe"));
  }
}
