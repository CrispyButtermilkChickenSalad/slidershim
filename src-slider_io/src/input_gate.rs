use std::{
  sync::atomic::{AtomicU64, Ordering},
  time::{Duration, Instant},
};

static REVISION: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy)]
pub struct GateStatus {
  pub enabled: bool,
  pub gated: bool,
  pub testing: bool,
  pub game_active: bool,
  pub revision: u64,
}

pub struct InputGate {
  gated: bool,
  test_until: Option<Instant>,
  game_until: Option<Instant>,
  revision: u64,
  blocked: bool,
}

impl Default for InputGate {
  fn default() -> Self {
    Self {
      gated: true,
      test_until: None,
      game_until: None,
      revision: REVISION.fetch_add(1, Ordering::Relaxed),
      blocked: false,
    }
  }
}

impl InputGate {
  pub fn status(&self, now: Instant) -> GateStatus {
    let game_active = !self.blocked && self.game_until.map_or(false, |end| now < end);
    let testing = self.gated && !self.blocked && self.test_until.map_or(false, |end| now < end);
    GateStatus { enabled: !self.blocked && (!self.gated || testing || game_active),
      gated: self.gated, testing, game_active, revision: self.revision }
  }

  pub fn set_gated(&mut self, gated: bool) {
    if self.gated != gated {
      self.gated = gated;
      self.stop_test();
    }
  }

  pub fn start_test_if_revision(&mut self, now: Instant, expected: u64) -> bool {
    if !self.gated || self.blocked || expected != self.revision { return false; }
    self.test_until = Some(now + Duration::from_secs(10));
    self.revision = REVISION.fetch_add(1, Ordering::Relaxed);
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
  fn keyboard_output_is_enabled_without_a_game_or_test() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    assert!(!gate.status(now).enabled);
    gate.set_gated(false);
    assert!(gate.status(now).enabled);
    assert!(!gate.status(now).testing);
    assert!(gate.status(now + Duration::from_secs(10)).enabled);
  }

  #[test]
  fn game_detection_expires_if_watcher_stops() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    gate.refresh_game(now, true);
    assert!(gate.status(now).game_active);
    assert!(!gate.status(now + Duration::from_secs(2)).game_active);
    assert!(!gate.status(now + Duration::from_secs(2)).enabled);
    gate.refresh_game(now, false);
    assert!(!gate.status(now).enabled);
  }

  #[test]
  fn game_exit_and_context_clear_do_not_require_keyboard_permission() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    gate.set_gated(false);
    gate.refresh_game(now, true);
    gate.stop_test();
    assert!(!gate.status(now).testing);
    assert!(gate.status(now).enabled);
    gate.clear();
    assert!(gate.status(now).enabled);
  }

  #[test]
  fn matches_full_paths_not_similarly_named_processes() {
    assert!(matches_game_path(
      r"C:\Games\ChusanApp.exe", r"\\?\c:\games\chusanapp.EXE"));
    assert!(!matches_game_path(
      r"C:\Games\ChusanApp.exe", r"C:\Other\ChusanApp.exe"));
  }

  #[test]
  fn faults_block_output_until_the_context_is_allowed_again() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    gate.set_gated(false);
    gate.block();
    gate.refresh_game(now, true);
    gate.stop_test();
    assert!(!gate.status(now).enabled);
    gate.allow();
    assert!(gate.status(now).enabled);
  }

  #[test]
  fn optional_gate_expires_tests_and_game_detection_and_invalidates_old_grants() {
    let now = Instant::now();
    let mut gate = InputGate::default();
    gate.set_gated(false);
    let old = gate.status(now).revision;
    gate.set_gated(true);
    assert!(!gate.status(now).enabled);
    assert!(!gate.start_test_if_revision(now, old));
    let revision = gate.status(now).revision;
    assert!(gate.start_test_if_revision(now, revision));
    assert!(gate.status(now).testing);
    assert!(!gate.status(now + Duration::from_secs(10)).enabled);
    gate.refresh_game(now, true);
    assert!(gate.status(now).enabled);
    gate.stop_test();
    assert!(gate.status(now).enabled);
    assert!(!gate.status(now + Duration::from_secs(2)).enabled);
    gate.set_gated(false);
    assert!(gate.status(now).enabled);
    assert!(!gate.start_test_if_revision(now, gate.status(now).revision));
    gate.set_gated(true);
    gate.refresh_game(now, false);
    assert!(!gate.status(now).enabled);
  }
}
