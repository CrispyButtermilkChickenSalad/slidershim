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
    let (lights_worker, lights_haltable_worker) = match &config.lights_mode {
      LightsMode::None => (None, None),
      LightsMode::ChuniPipe => (
        None,
        Some(AsyncHaltableWorker::new("lights", ChuniPipeJob::new(&state))),
      ),
      LightsMode::UmgrWebsocket { faster, port } => (
        None,
        Some(AsyncHaltableWorker::new(
          "lights",
          UmgrWebsocketJob::new(&state, faster, port),
        )),
      ),
      _ => {
        let timer = LoopTimer::new();
        timers.push(("l", timer.fork()));
        (
          Some(AsyncWorker::new(
            "lights",
            LightsJob::new(&state, &config.lights_mode),
            timer,
          )),
          None,
        )
      }
    };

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
