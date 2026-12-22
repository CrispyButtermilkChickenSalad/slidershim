use std::{
  sync::atomic::{AtomicU64, Ordering},
  time::{Duration, Instant},
};

static REVISION: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy)]
pub struct GateStatus {
  pub enabled: bool,
  pub testing: bool,
  pub game_active: bool,
  pub revision: u64,
}

pub struct InputGate {
  test_until: Option<Instant>,
  game_until: Option<Instant>,
  revision: u64,
  blocked: bool,
}

impl Default for InputGate {
  fn default() -> Self {
    Self {
      test_until: None,
      game_until: None,
      revision: REVISION.fetch_add(1, Ordering::Relaxed),
      blocked: false,
    }
  }
}

impl InputGate {
  pub fn status(&self, now: Instant) -> GateStatus {
    let testing = !self.blocked && self.test_until.map_or(false, |end| now < end);
    let game_active = !self.blocked && self.game_until.map_or(false, |end| now < end);
    GateStatus { enabled: testing || game_active, testing, game_active, revision: self.revision }
  }

  pub fn start_test(&mut self, now: Instant) {
    if !self.blocked {
      self.test_until = Some(now + Duration::from_secs(10));
      self.revision = REVISION.fetch_add(1, Ordering::Relaxed);
    }
  }

  pub fn start_test_if_revision(&mut self, now: Instant, expected: u64) -> bool {
    if self.blocked || expected != self.revision { return false; }
    self.start_test(now);
    true
  }

  pub fn stop_test(&mut self) {
    self.test_until = None;
    self.revision = REVISION.fetch_add(1, Ordering::Relaxed);
  }

  pub fn refresh_game(&mut self, now: Instant, active: bool) {
    self.game_until = if active { Some(now + Duration::from_secs(1)) } else { None };
  }

  pub fn clear(&mut self) {
    self.stop_test();
    self.game_until = None;
  }

  pub fn block(&mut self) {
    self.clear();
    self.blocked = true;
  }

  pub fn allow(&mut self) {
    self.clear();
    self.blocked = false;
  }
}

pub fn matches_game_path(configured: &str, observed: &str) -> bool {
  fn normalize(path: &str) -> String {
    path.strip_prefix(r"\\?\").unwrap_or(path).replace('/', "\\").to_lowercase()
  }
  normalize(configured) == normalize(observed)
}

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

  #[test]
  fn stale_test_requests_cannot_override_stop_or_context_replacement() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    let revision = gate.status(now).revision;
    assert!(gate.start_test_if_revision(now, revision));
    gate.stop_test();
    assert!(!gate.start_test_if_revision(now, revision));
    let mut replacement = InputGate::default();
    assert!(!replacement.start_test_if_revision(now, revision));
    replacement.block();
    replacement.start_test(now);
    replacement.refresh_game(now, true);
    assert!(!replacement.status(now).enabled);
  }
}
