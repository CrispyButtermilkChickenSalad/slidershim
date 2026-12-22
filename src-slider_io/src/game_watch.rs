use async_trait::async_trait;
use log::{info, warn};
use std::{future::Future, io, mem, time::{Duration, Instant}};
use tokio::{select, time::sleep};
use winapi::um::{
  handleapi::{CloseHandle, INVALID_HANDLE_VALUE},
  processthreadsapi::OpenProcess,
  tlhelp32::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS},
  winbase::QueryFullProcessImageNameW,
  winnt::{HANDLE, PROCESS_QUERY_LIMITED_INFORMATION},
};
use crate::{config::GameProfile, input_gate::matches_game_path, shared::worker::AsyncHaltableJob, state::SliderState};

struct Handle(HANDLE);
impl Drop for Handle {
  fn drop(&mut self) { unsafe { CloseHandle(self.0); } }
}

fn game_running(games: &[GameProfile]) -> io::Result<bool> {
  if games.is_empty() { return Ok(false); }
  unsafe {
    let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if snapshot == INVALID_HANDLE_VALUE { return Err(io::Error::last_os_error()); }
    let snapshot = Handle(snapshot);
    let mut entry: PROCESSENTRY32W = mem::zeroed();
    entry.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;
    if Process32FirstW(snapshot.0, &mut entry) == 0 { return Err(io::Error::last_os_error()); }
    loop {
      let length = entry.szExeFile.iter().position(|value| *value == 0).unwrap_or(entry.szExeFile.len());
      let name = String::from_utf16_lossy(&entry.szExeFile[..length]);
      let candidate = games.iter().any(|game| std::path::Path::new(&game.executable_path)
        .file_name().map_or(false, |file| file.to_string_lossy().eq_ignore_ascii_case(&name)));
      let process = if candidate {
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID)
      } else { std::ptr::null_mut() };
      if !process.is_null() {
        let process = Handle(process);
        let mut path = [0u16; 32768];
        let mut length = path.len() as u32;
        if QueryFullProcessImageNameW(process.0, 0, path.as_mut_ptr(), &mut length) != 0 {
          let path = String::from_utf16_lossy(&path[..length as usize]);
          if games.iter().any(|game| matches_game_path(&game.executable_path, &path)) {
            return Ok(true);
          }
        } else {
          warn!("Cannot query candidate game image; refusing name-only match: {}", io::Error::last_os_error());
        }
      } else if candidate {
        warn!("Cannot inspect candidate game process: {}", io::Error::last_os_error());
      }
      if Process32NextW(snapshot.0, &mut entry) == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(18) { return Err(error); }
        return Ok(false);
      }
    }
  }
}

pub struct GameWatchJob { state: SliderState, games: Vec<GameProfile> }
impl GameWatchJob {
  pub fn new(state: &SliderState, games: &[GameProfile]) -> Self {
    Self { state: state.clone(), games: games.to_vec() }
  }

  async fn watch(&self) {
    let mut previous = false;
    loop {
      let active = match game_running(&self.games) {
        Ok(active) => active,
        Err(error) => { warn!("Cannot inspect configured games; detection unavailable: {}", error); false }
      };
      self.state.gate.lock().refresh_game(Instant::now(), active);
      if active != previous {
        info!("Configured game active: {}", active);
        previous = active;
      }
      sleep(Duration::from_millis(500)).await;
    }
  }
}
#[async_trait]
impl AsyncHaltableJob for GameWatchJob {
  async fn run<F: Future<Output = ()> + Send>(self, stop: F) {
    select! { _ = stop => {}, _ = self.watch() => {} }
    self.state.gate.lock().clear();
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn detects_an_already_running_exact_image_not_another_path_with_the_same_name() {
    let path = std::env::current_exe().unwrap();
    let mut profile = GameProfile {
      name: "Test process".into(),
      executable_path: path.to_string_lossy().into_owned(),
      launch_path: path.to_string_lossy().into_owned(),
    };
    assert!(game_running(&[profile.clone()]).unwrap());
    profile.executable_path = path.parent().unwrap().join("Other")
      .join(path.file_name().unwrap()).to_string_lossy().into_owned();
    assert!(!game_running(&[profile]).unwrap());
  }
}
