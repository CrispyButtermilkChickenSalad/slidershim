use atomic_float::AtomicF64;
use log::info;
use std::sync::{atomic::Ordering, Arc};

use crate::{
  config::Config,
  air_hid::AirHidJob,
  game_watch::GameWatchJob,
  input_control::InputControlJob,
  device::{
    brokenithm::BrokenithmJob, config::DeviceMode, diva::DivaSliderJob, hid::HidJob,
    openithm::OpenithmJob,
  },
  lighting::{chuni_pipe::ChuniPipeJob, config::LightsMode, lighting::LightsJob, umgr_websocket::UmgrWebsocketJob},
  output::{config::OutputMode, output::OutputJob},
  shared::{
    utils::LoopTimer,
    worker::{AsyncHaltableWorker, AsyncWorker, ThreadWorker},
  },
  state::SliderState,
};

#[allow(dead_code)]
pub struct Context {
  state: SliderState,
  config: Config,
  device_thread_worker: Option<ThreadWorker>,
  device_async_worker: Option<AsyncWorker>,
  device_async_haltable_worker: Option<AsyncHaltableWorker>,
  output_worker: Option<AsyncWorker>,
  lights_worker: Option<AsyncWorker>,
  lights_haltable_worker: Option<AsyncHaltableWorker>,
  game_watch_worker: Option<AsyncHaltableWorker>,
  input_control_worker: Option<AsyncHaltableWorker>,
  air_worker: Option<ThreadWorker>,
  timers: Vec<(&'static str, Arc<AtomicF64>)>,
}

impl Context {
  pub fn new(config: Config) -> Self {
    info!("Context creating");
    info!("Device config {:?}", config.device_mode);
    info!("Output config {:?}", config.output_mode);
    info!("Lights config {:?}", config.lights_mode);

    let mut state = SliderState::new();
    state.gate.lock().set_gated(config.keyboard_gated);
    state.use_external_air = config.air_hid;
    state.air_key_codes = config.air_key_codes;
    state.gate.lock().block();
    let mut timers = vec![];
    let input_control_worker = Some(AsyncHaltableWorker::new(
      "input-control", InputControlJob::new(&state)));
    let game_watch_worker = Some(AsyncHaltableWorker::new(
      "game-watch", GameWatchJob::new(&state, &config.games)));
    let air_worker = if config.air_hid {
      Some(ThreadWorker::new("air-hid", AirHidJob::new(
        &state, config.air_vendor_id, config.air_product_id, &config.air_serial), LoopTimer::new()))
    } else { None };

    let (device_thread_worker, device_async_worker, device_async_haltable_worker) =
      match &config.device_mode {
        DeviceMode::None => (None, None, None),
        DeviceMode::Brokenithm {
          spec,
          lights_enabled,
          port,
        } => (
          None,
          None,
          Some(AsyncHaltableWorker::new(
            "brokenithm",
            BrokenithmJob::new(&state, spec, lights_enabled, port),
          )),
        ),
        DeviceMode::Hardware { spec, disable_air } => (
          {
            let timer = LoopTimer::new();
            timers.push(("d", timer.fork()));
            Some(ThreadWorker::new(
              "device",
              HidJob::from_config(&state, spec, disable_air),
              timer,
            ))
          },
          None,
          None,
        ),
        DeviceMode::DivaSlider { port, brightness } => (
          {
            let timer = LoopTimer::new();
            timers.push(("d", timer.fork()));
            Some(ThreadWorker::new(
              "diva",
              DivaSliderJob::new(&state, port, *brightness),
              timer,
            ))
          },
          None,
          None,
        ),
        DeviceMode::Openithm { port, brightness } => (
          {
            let timer = LoopTimer::new();
            timers.push(("d", timer.fork()));
            Some(ThreadWorker::new(
              "openithm",
              OpenithmJob::new(
                &state,
                port,
                *brightness,
                !matches!(config.lights_mode, LightsMode::None),
              ),
              timer,
            ))
          },
          None,
          None,
        ),
      };
    let output_worker = match (&config.device_mode, &config.output_mode) {
      (DeviceMode::Openithm { .. }, _) => None,
      (_, OutputMode::None) => None,
      _ => {
        let timer = LoopTimer::new();
        timers.push(("o", timer.fork()));
        Some(AsyncWorker::new(
          "output",
          OutputJob::new(&state, &config.output_mode),
          timer,
        ))
      }
    };
    let (lights_worker, lights_haltable_worker) =
      Self::start_lighting(&state, &config.lights_mode, &mut timers);

    Self {
      state,
      config,
      device_thread_worker,
      device_async_worker,
      device_async_haltable_worker,
      output_worker,
      lights_worker,
      lights_haltable_worker,
      game_watch_worker,
      input_control_worker,
      air_worker,
      timers,
    }

  }

  fn start_lighting(state: &SliderState, mode: &LightsMode,
    timers: &mut Vec<(&'static str, Arc<AtomicF64>)>)
    -> (Option<AsyncWorker>, Option<AsyncHaltableWorker>) {
    match mode {
      LightsMode::None => (None, None),
      LightsMode::ChuniPipe => (
        None,
        Some(AsyncHaltableWorker::new("lights", ChuniPipeJob::new(state))),
      ),
      LightsMode::UmgrWebsocket { faster, port } => (
        None,
        Some(AsyncHaltableWorker::new(
          "lights",
          UmgrWebsocketJob::new(state, faster, port),
        )),
      ),
      _ => {
        let timer = LoopTimer::new();
        timers.push(("l", timer.fork()));
        (
          Some(AsyncWorker::new(
            "lights",
            LightsJob::new(state, mode),
            timer,
          )),
          None,
        )
      }
    }
  }

  pub fn can_update_lighting(&self, next: &Config) -> bool {
    self.config.can_update_lighting(next)
  }

  pub async fn update_lighting(&mut self, next: Config) {
    self.state.gate.lock().set_gated(next.keyboard_gated);
    if let Some(worker) = self.lights_worker.take() { worker.stop().await; }
    if let Some(worker) = self.lights_haltable_worker.take() { worker.stop().await; }
    self.timers.retain(|(name, _)| *name != "l");
    {
      let mut lights = self.state.lights.lock();
      lights.ground.fill(0);
      lights.air_left.fill(0);
      lights.air_right.fill(0);
      lights.dirty = true;
    }
    let (worker, haltable) = Self::start_lighting(&self.state, &next.lights_mode, &mut self.timers);
    self.lights_worker = worker;
    self.lights_haltable_worker = haltable;
    self.config = next;
    info!("Lighting updated without restarting slider, output or air input");
  }

  pub fn clone_state(&self) -> SliderState {
    self.state.clone()
  }

  pub fn timer_state(&self) -> String {
    self
      .timers
      .iter()
      .map(|(s, f)| format!("{}:{:.1}/s", s, f.load(Ordering::SeqCst)))
      .collect::<Vec<String>>()
      .join(" ")
  }
}

impl Drop for Context {
  fn drop(&mut self) { self.state.gate.lock().clear(); }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::shared::worker::ThreadJob;
  use std::{sync::atomic::AtomicUsize, time::{Duration, Instant}};

  struct TrackedInput(Arc<AtomicUsize>);
  impl ThreadJob for TrackedInput {
    fn setup(&mut self) -> bool { true }
    fn tick(&mut self) -> bool {
      std::thread::sleep(Duration::from_millis(1));
      false
    }
  }
  impl Drop for TrackedInput {
    fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); }
  }

  #[tokio::test]
  async fn lighting_switch_keeps_slider_air_state_and_workers_alive() {
    let state = SliderState::new();
    state.gate.lock().set_gated(false);
    state.input.lock().ground[0] = 255;
    let received = Instant::now();
    state.external_air.lock().update([1; 6], received);
    let drops = Arc::new(AtomicUsize::new(0));
    let config = Config {
      raw: "{}".into(), device_mode: DeviceMode::DivaSlider { port: "COM4".into(), brightness: 63 },
      output_mode: OutputMode::None, lights_mode: LightsMode::None, games: vec![], keyboard_gated: false,
      air_hid: true, air_vendor_id: 0x2341, air_product_id: 0x8037,
      air_serial: String::new(), air_key_codes: [190,191,186,222,219,221],
      airslider_launcher: String::new(),
    };
    let mut context = Context {
      state: state.clone(), config: config.clone(),
      device_thread_worker: Some(ThreadWorker::new("test-slider", TrackedInput(drops.clone()), LoopTimer::new())),
      device_async_worker: None, device_async_haltable_worker: None, output_worker: None,
      lights_worker: None, lights_haltable_worker: None, game_watch_worker: None,
      input_control_worker: None,
      air_worker: Some(ThreadWorker::new("test-air", TrackedInput(drops.clone()), LoopTimer::new())),
      timers: vec![("d", LoopTimer::new().fork())],
    };
    let mut next = config.clone();
    next.lights_mode = LightsMode::Reactive {
      faster: false, layout: crate::lighting::config::ReactiveLayout::Even { splits: 16 },
      sensitivity: 20, color: crate::lighting::config::ColorScheme::default(),
    };
    assert!(context.can_update_lighting(&next));
    next.keyboard_gated = true;
    context.update_lighting(next).await;
    assert!(state.gate.lock().status(Instant::now()).gated);
    {
      let mut lights = state.lights.lock();
      lights.ground.fill(123);
      lights.air_left.fill(45);
      lights.air_right.fill(67);
    }
    next = config.clone();
    next.lights_mode = LightsMode::ChuniPipe;
    context.update_lighting(next).await;
    assert!(context.lights_worker.is_none());
    assert!(context.lights_haltable_worker.is_some());
    assert_eq!(state.lights.lock().ground, [0; 93]);
    assert_eq!(state.lights.lock().air_left, [0; 9]);
    assert_eq!(state.lights.lock().air_right, [0; 9]);
    context.update_lighting(config).await;
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    assert!(Arc::ptr_eq(&state.input, &context.state.input));
    assert!(Arc::ptr_eq(&state.external_air, &context.state.external_air));
    assert_eq!(context.state.input.lock().ground[0], 255);
    assert_eq!(context.state.external_air.lock().sensors(received), [1; 6]);
    assert_eq!(context.timers.len(), 1);
    assert_eq!(context.timers[0].0, "d");
    drop(context);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
  }
}
