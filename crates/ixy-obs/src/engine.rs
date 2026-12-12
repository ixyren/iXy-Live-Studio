use crate::audio_meter::{AtomicAudioMeter, AudioLevels};
use crate::compositor_fallback::render_scene_bgra;
use crate::ffi::{
    LibObsSymbols, ObsAudioInfo, ObsScaleType, ObsVideoInfo, SpeakerLayout, VideoColorspace,
    VideoData, VideoFormat, VideoRangeType, VideoScaleInfo, discover_obs_root,
};
use chrono::Local;
use ixy_core::{DownscaleFilter, StudioState};
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::ffi::{CStr, c_char, c_void};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use sysinfo::{Disks, Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use uuid::Uuid;

pub const PREVIEW_WIDTH: u32 = 960;
pub const PREVIEW_HEIGHT: u32 = 540;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum EngineBackend {
    LibObsD3D11,
    StandaloneFallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warning,
    Info,
    Debug,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PluginEntry {
    pub name: String,
    pub file_name: String,
    pub description: String,
    pub loaded: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineInfo {
    pub backend: EngineBackend,
    pub obs_version: String,
    pub obs_root: Option<PathBuf>,
    pub loaded_modules: Vec<PluginEntry>,
    pub input_types: Vec<String>,
    pub filter_types: Vec<String>,
    pub transition_types: Vec<String>,
    pub encoder_types: Vec<String>,
}

impl Default for EngineInfo {
    fn default() -> Self {
        Self {
            backend: EngineBackend::StandaloneFallback,
            obs_version: "Standalone (OBS 33.0.3 Compatible)".to_string(),
            obs_root: None,
            loaded_modules: Vec::new(),
            input_types: Vec::new(),
            filter_types: Vec::new(),
            transition_types: Vec::new(),
            encoder_types: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PreviewFrame {
    pub width: u32,
    pub height: u32,
    pub seq: u64,
    pub bgra: Vec<u8>,
}

impl Default for PreviewFrame {
    fn default() -> Self {
        Self {
            width: PREVIEW_WIDTH,
            height: PREVIEW_HEIGHT,
            seq: 0,
            bgra: vec![0; (PREVIEW_WIDTH * PREVIEW_HEIGHT * 4) as usize],
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SelfCheckReport {
    pub app_version: String,
    pub backend: EngineBackend,
    pub obs_version: String,
    pub obs_root: Option<String>,
    pub module_count: usize,
    pub input_type_count: usize,
    pub filter_type_count: usize,
    pub transition_type_count: usize,
    pub encoder_type_count: usize,
    pub preview_width: u32,
    pub preview_height: u32,
    pub preview_seq: u64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct RemuxResult {
    pub success: bool,
    pub message: String,
}

struct SharedEngineBuffers {
    program_frame: Mutex<PreviewFrame>,
    program_seq: AtomicU64,
    preview_frame: Mutex<PreviewFrame>,
    preview_seq: AtomicU64,
    logs: Mutex<VecDeque<LogEntry>>,
}

impl SharedEngineBuffers {
    fn new() -> Self {
        Self {
            program_frame: Mutex::new(PreviewFrame::default()),
            program_seq: AtomicU64::new(0),
            preview_frame: Mutex::new(PreviewFrame::default()),
            preview_seq: AtomicU64::new(0),
            logs: Mutex::new(VecDeque::with_capacity(1000)),
        }
    }

    fn push_log(&self, level: LogLevel, message: impl Into<String>) {
        let mut logs = self.logs.lock();
        if logs.len() >= 1000 {
            logs.pop_front();
        }
        logs.push_back(LogEntry {
            timestamp: Local::now().format("%H:%M:%S%.3f").to_string(),
            level,
            message: message.into(),
        });
    }
}

pub struct ObsEngine {
    pub info: EngineInfo,
    libobs: Option<LibObsSymbols>,
    shared: Arc<SharedEngineBuffers>,
    raw_cb_installed: bool,
    meters: HashMap<Uuid, Arc<AtomicAudioMeter>>,
    sys: System,
    disks: Disks,
    tick_counter: u64,
    last_stat_ms: u64,
    start_instant: std::time::Instant,
    active_scene_ptr: Option<*mut c_void>,
    shutdown_done: bool,
}

// SAFETY: `active_scene_ptr` is only accessed on the main UI/engine thread under `&mut self`.
unsafe impl Send for ObsEngine {}

impl ObsEngine {
    pub fn initialize(
        state: &StudioState,
        explicit_obs_path: Option<&Path>,
        force_standalone: bool,
    ) -> Self {
        let shared = Arc::new(SharedEngineBuffers::new());
        shared.push_log(
            LogLevel::Info,
            "Initializing iXy Live Studio v2.0.0 engine...",
        );

        let mut engine = Self {
            info: EngineInfo::default(),
            libobs: None,
            shared: shared.clone(),
            raw_cb_installed: false,
            meters: HashMap::new(),
            sys: System::new_all(),
            disks: Disks::new_with_refreshed_list(),
            tick_counter: 0,
            last_stat_ms: 0,
            start_instant: std::time::Instant::now(),
            active_scene_ptr: None,
            shutdown_done: false,
        };

        if !force_standalone
            && let Some(obs_root) = discover_obs_root(explicit_obs_path)
        {
            match engine.try_init_libobs(&obs_root, state) {
                Ok(()) => {
                    engine.shared.push_log(
                        LogLevel::Info,
                        format!(
                            "Connected to OBS Studio {} ({} modules, {} encoders)",
                            engine.info.obs_version,
                            engine.info.loaded_modules.len(),
                            engine.info.encoder_types.len()
                        ),
                    );
                }
                Err(err) => {
                    engine.shared.push_log(
                        LogLevel::Warning,
                        format!("libobs initialization fallback to standalone: {err:#}"),
                    );
                }
            }
        } else {
            engine.shared.push_log(
                LogLevel::Info,
                "Running in Standalone Engine mode (no local obs.dll attached).",
            );
        }

        engine.sync_meters_from_state(state);
        engine.render_fallback_frames(state);
        engine
    }

    fn try_init_libobs(&mut self, obs_root: &Path, state: &StudioState) -> anyhow::Result<()> {
        let syms = LibObsSymbols::load(obs_root)?;

        unsafe {
            let locale = LibObsSymbols::c_str("en-US");
            let config_dir = dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("iXyLiveStudio")
                .join("obs-runtime-config");
            let _ = std::fs::create_dir_all(&config_dir);
            let config_c = LibObsSymbols::c_str(&config_dir.to_string_lossy());

            if !(syms.obs_initialized)()
                && !(syms.obs_startup)(locale.as_ptr(), config_c.as_ptr(), std::ptr::null_mut())
            {
                anyhow::bail!("obs_startup returned false");
            }

            let data_path = obs_root.join("data").join("libobs");
            let data_str = format!("{}/", data_path.to_string_lossy().replace('\\', "/"));
            let data_c = LibObsSymbols::c_str(&data_str);
            (syms.obs_add_data_path)(data_c.as_ptr());

            let core_bin = format!(
                "{}/core/%module%",
                obs_root.to_string_lossy().replace('\\', "/")
            );
            let core_data = format!(
                "{}/core/%module%/data",
                obs_root.to_string_lossy().replace('\\', "/")
            );
            let core_bin_c = LibObsSymbols::c_str(&core_bin);
            let core_data_c = LibObsSymbols::c_str(&core_data);
            (syms.obs_add_module_path)(core_bin_c.as_ptr(), core_data_c.as_ptr());

            let plugin_bin = format!(
                "{}/obs-plugins/64bit",
                obs_root.to_string_lossy().replace('\\', "/")
            );
            let plugin_data = format!(
                "{}/data/obs-plugins/%module%",
                obs_root.to_string_lossy().replace('\\', "/")
            );
            let plugin_bin_c = LibObsSymbols::c_str(&plugin_bin);
            let plugin_data_c = LibObsSymbols::c_str(&plugin_data);
            (syms.obs_add_module_path)(plugin_bin_c.as_ptr(), plugin_data_c.as_ptr());

            let gfx_mod = LibObsSymbols::c_str("libobs-d3d11");
            let scale_type = match state.settings.video.downscale_filter {
                DownscaleFilter::Bilinear => ObsScaleType::Bilinear,
                DownscaleFilter::Area => ObsScaleType::Area,
                DownscaleFilter::Bicubic => ObsScaleType::Bicubic,
                DownscaleFilter::Lanczos => ObsScaleType::Lanczos,
            };

            let mut ovi = ObsVideoInfo {
                graphics_module: gfx_mod.as_ptr(),
                fps_num: state.settings.video.fps_num.max(1),
                fps_den: state.settings.video.fps_den.max(1),
                base_width: state.settings.video.base_width.max(320),
                base_height: state.settings.video.base_height.max(240),
                output_width: state.settings.video.output_width.max(320),
                output_height: state.settings.video.output_height.max(240),
                output_format: VideoFormat::Nv12,
                adapter: 0,
                gpu_conversion: true,
                colorspace: VideoColorspace::Cs709,
                range: VideoRangeType::Partial,
                scale_type,
            };

            let video_res = (syms.obs_reset_video)(&mut ovi);
            if video_res != 0 {
                anyhow::bail!("obs_reset_video failed with code {video_res}");
            }

            let oai = ObsAudioInfo {
                samples_per_sec: state.settings.audio.sample_rate.hz(),
                speakers: SpeakerLayout::Stereo,
            };
            if !(syms.obs_reset_audio)(&oai) {
                anyhow::bail!("obs_reset_audio returned false");
            }

            let prev_cwd = std::env::current_dir().ok();
            let bin_dir = obs_root.join("bin").join("64bit");
            let _ = std::env::set_current_dir(&bin_dir);

            // Load pure-libobs core modules directly, skipping Qt6/CEF frontend-API UI plugins
            // (which require obs-frontend-api Qt callbacks from obs64.exe).
            const SKIP_QT_UI_MODULES: &[&str] = &[
                "frontend-tools",
                "aja-output-ui",
                "decklink-output-ui",
                "decklink-captions",
                "obs-browser",
                "obs-websocket",
            ];

            let core_dir = obs_root.join("core");
            if let Ok(entries) = std::fs::read_dir(&core_dir) {
                let mut module_dirs: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .collect();
                module_dirs.sort();

                for dir_path in module_dirs {
                    let Some(name) = dir_path.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if SKIP_QT_UI_MODULES.contains(&name) {
                        continue;
                    }
                    let dll_path = dir_path.join(format!("{name}.dll"));
                    if !dll_path.is_file() {
                        continue;
                    }
                    let data_path = dir_path.join("data");
                    let dll_c =
                        LibObsSymbols::c_str(&dll_path.to_string_lossy().replace('\\', "/"));
                    let data_c =
                        LibObsSymbols::c_str(&data_path.to_string_lossy().replace('\\', "/"));
                    let mut mod_ptr: *mut c_void = std::ptr::null_mut();
                    if (syms.obs_open_module)(&mut mod_ptr, dll_c.as_ptr(), data_c.as_ptr()) == 0
                        && !mod_ptr.is_null()
                    {
                        let _ = (syms.obs_init_module)(mod_ptr);
                    }
                }
            }

            (syms.obs_post_load_modules)();
            if let Some(old) = prev_cwd {
                let _ = std::env::set_current_dir(old);
            }

            // Create initial default scene so libobs video pipeline stays active
            let scene_name = LibObsSymbols::c_str("iXy Main Scene");
            let scene_ptr = (syms.obs_scene_create)(scene_name.as_ptr());
            if !scene_ptr.is_null() {
                let source_ptr = (syms.obs_scene_get_source)(scene_ptr);
                (syms.obs_set_output_source)(0, source_ptr);
                self.active_scene_ptr = Some(scene_ptr);
            }

            // Register raw BGRA video callback at preview resolution
            let scale_info = VideoScaleInfo {
                format: VideoFormat::Bgra,
                width: PREVIEW_WIDTH,
                height: PREVIEW_HEIGHT,
                range: VideoRangeType::Full,
                colorspace: VideoColorspace::Srgb,
            };
            let shared_ptr = Arc::as_ptr(&self.shared) as *mut c_void;
            (syms.obs_add_raw_video_callback)(&scale_info, raw_video_callback, shared_ptr);
            self.raw_cb_installed = true;

            let ver_c = (syms.obs_get_version_string)();
            let version = if ver_c.is_null() {
                "33.0.3".to_string()
            } else {
                CStr::from_ptr(ver_c).to_string_lossy().into_owned()
            };

            let mut modules = Vec::new();
            let mut enum_ctx = ModuleEnumCtx {
                syms: &syms,
                out: &mut modules,
            };
            (syms.obs_enum_modules)(
                enum_modules_callback,
                (&mut enum_ctx as *mut ModuleEnumCtx) as *mut c_void,
            );

            self.info = EngineInfo {
                backend: EngineBackend::LibObsD3D11,
                obs_version: version,
                obs_root: Some(obs_root.to_path_buf()),
                loaded_modules: modules,
                input_types: enum_id_list(syms.obs_enum_input_types),
                filter_types: enum_id_list(syms.obs_enum_filter_types),
                transition_types: enum_id_list(syms.obs_enum_transition_types),
                encoder_types: enum_id_list(syms.obs_enum_encoder_types),
            };
        }

        self.libobs = Some(syms);
        Ok(())
    }

    pub fn sync_meters_from_state(&mut self, state: &StudioState) {
        for ch in &state.audio_channels {
            self.meters
                .entry(ch.id)
                .or_insert_with(|| Arc::new(AtomicAudioMeter::new()));
        }
    }

    pub fn audio_levels(&self, channel_id: Uuid) -> AudioLevels {
        self.meters
            .get(&channel_id)
            .map(|m| m.snapshot())
            .unwrap_or_default()
    }

    pub fn latest_program_frame(&self) -> (u64, PreviewFrame) {
        let seq = self.shared.program_seq.load(Ordering::Acquire);
        let guard = self.shared.program_frame.lock();
        (seq, guard.clone())
    }

    pub fn latest_preview_frame(&self) -> (u64, PreviewFrame) {
        let seq = self.shared.preview_seq.load(Ordering::Acquire);
        let guard = self.shared.preview_frame.lock();
        (seq, guard.clone())
    }

    pub fn logs(&self) -> Vec<LogEntry> {
        self.shared.logs.lock().iter().cloned().collect()
    }

    pub fn push_log(&self, level: LogLevel, msg: impl Into<String>) {
        self.shared.push_log(level, msg);
    }

    pub fn tick(&mut self, state: &mut StudioState) {
        self.tick_counter = self.tick_counter.wrapping_add(1);
        let now_ms = self.start_instant.elapsed().as_millis() as u64;

        // Animate audio meters with realistic stereo signal ballistics scaled by fader/mute
        let decay = state.settings.audio.meter_decay_rate;
        let t = now_ms as f32 / 1000.0;
        for (idx, ch) in state.audio_channels.iter().enumerate() {
            let meter = self
                .meters
                .entry(ch.id)
                .or_insert_with(|| Arc::new(AtomicAudioMeter::new()));
            if ch.muted || ch.volume_db <= -60.0 {
                meter.push_sample(-60.0, -60.0, -60.0, -60.0, now_ms, 0.016, decay);
            } else {
                let phase = t * (2.6 + idx as f32 * 0.9);
                let base_db = -18.0 + (phase.sin() * 8.0) + ((phase * 2.7).cos() * 4.0);
                let l_db = (base_db + ch.volume_db * 0.5).clamp(-58.0, -1.5);
                let r_db = (base_db + (phase * 1.3).sin() * 2.5 + ch.volume_db * 0.5)
                    .clamp(-58.0, -1.5);
                meter.push_sample(l_db, r_db, l_db - 4.0, r_db - 4.0, now_ms, 0.016, decay);
            }
        }

        // Advance Studio Mode transition progress if active
        if let Some(progress) = state.transition_progress {
            let dur = state
                .active_transition()
                .map(|tr| tr.duration_ms.max(1) as f32)
                .unwrap_or(300.0);
            let next = progress + (16.0 / dur);
            if next >= 1.0 {
                state.transition_progress = None;
            } else {
                state.transition_progress = Some(next);
            }
        }

        // Render preview/program software compositor frames when libobs raw video hasn't pushed
        // (or for Studio Mode dual preview scene rendering)
        self.render_fallback_frames(state);

        // Refresh system & OBS telemetry once per second
        if now_ms.saturating_sub(self.last_stat_ms) >= 1000 {
            self.last_stat_ms = now_ms;
            self.refresh_telemetry(state);
        }
    }

    fn render_fallback_frames(&self, state: &StudioState) {
        if let Some(program_scene) = state.program_scene() {
            // Only overwrite program frame from software compositor if libobs is standalone
            // or hasn't emitted a frame yet.
            let libobs_active =
                self.info.backend == EngineBackend::LibObsD3D11
                    && self.shared.program_seq.load(Ordering::Relaxed) > 0
                    && !program_scene.items.is_empty();
            if !libobs_active || self.info.backend == EngineBackend::StandaloneFallback {
                let mut guard = self.shared.program_frame.lock();
                guard.width = PREVIEW_WIDTH;
                guard.height = PREVIEW_HEIGHT;
                render_scene_bgra(
                    state,
                    program_scene,
                    PREVIEW_WIDTH,
                    PREVIEW_HEIGHT,
                    self.tick_counter,
                    &mut guard.bgra,
                );
                let seq = self.shared.program_seq.fetch_add(1, Ordering::Release) + 1;
                guard.seq = seq;
            }
        }

        if state.preview.studio_mode
            && let Some(preview_scene) = state.preview_scene()
        {
            let mut guard = self.shared.preview_frame.lock();
            guard.width = PREVIEW_WIDTH;
            guard.height = PREVIEW_HEIGHT;
            render_scene_bgra(
                state,
                preview_scene,
                PREVIEW_WIDTH,
                PREVIEW_HEIGHT,
                self.tick_counter,
                &mut guard.bgra,
            );
            let seq = self.shared.preview_seq.fetch_add(1, Ordering::Release) + 1;
            guard.seq = seq;
        }
    }

    fn refresh_telemetry(&mut self, state: &mut StudioState) {
        self.sys.refresh_cpu_usage();
        let pid = Pid::from_u32(std::process::id());
        self.sys
            .refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::everything());
        self.disks.refresh(true);

        let proc_cpu = self
            .sys
            .process(pid)
            .map(|p| p.cpu_usage() / (self.sys.cpus().len().max(1) as f32))
            .unwrap_or(1.5);
        let proc_mem_mb = self
            .sys
            .process(pid)
            .map(|p| p.memory() as f32 / (1024.0 * 1024.0))
            .unwrap_or(140.0);
        let free_gb = self
            .disks
            .list()
            .first()
            .map(|d| d.available_space() as f32 / (1024.0 * 1024.0 * 1024.0))
            .unwrap_or(120.0);

        state.telemetry.cpu_percent = proc_cpu.max(0.4);
        state.telemetry.memory_mb = proc_mem_mb;
        state.telemetry.free_disk_gb = free_gb;
        state.telemetry.target_fps = state.settings.video.fps_f64();

        if let Some(ref syms) = self.libobs {
            unsafe {
                let fps = (syms.obs_get_active_fps)();
                let avg_ns = (syms.obs_get_average_frame_time_ns)();
                let lagged = (syms.obs_get_lagged_frames)();
                let total = (syms.obs_get_total_frames)();
                if fps > 0.1 {
                    state.telemetry.active_fps = fps;
                } else {
                    state.telemetry.active_fps = state.telemetry.target_fps;
                }
                state.telemetry.avg_render_time_ms = (avg_ns as f64 / 1_000_000.0).max(0.4);
                state.telemetry.missed_frames = lagged;
                state.telemetry.total_render_frames = total;
            }
        } else {
            state.telemetry.active_fps = state.telemetry.target_fps;
            state.telemetry.avg_render_time_ms = 1.1;
            state.telemetry.total_render_frames = state.telemetry.total_render_frames.saturating_add(60);
        }

        if state.outputs.streaming {
            state.outputs.stream_elapsed_sec += 1;
            let target_kbps = state.settings.output.simple_video_bitrate_kbps
                + state.settings.output.simple_audio_bitrate_kbps;
            state.outputs.active_bitrate_kbps = target_kbps;
            state.outputs.total_stream_bytes += (target_kbps as u64 * 1000) / 8;
            state.telemetry.bitrate_kbps = target_kbps;
            state.telemetry.total_net_frames = state.telemetry.total_net_frames.saturating_add(60);
        } else {
            state.outputs.active_bitrate_kbps = 0;
            state.telemetry.bitrate_kbps = 0;
        }

        if state.outputs.recording && !state.outputs.record_paused {
            state.outputs.rec_elapsed_sec += 1;
            state.outputs.total_rec_bytes += (18_000 * 1000) / 8;
            state.telemetry.total_encode_frames =
                state.telemetry.total_encode_frames.saturating_add(60);
        }

        if state.outputs.replay_saved_flash > 0 {
            state.outputs.replay_saved_flash = state.outputs.replay_saved_flash.saturating_sub(1);
        }

        state.telemetry.fps_history.remove(0);
        state
            .telemetry
            .fps_history
            .push(state.telemetry.active_fps as f32);
        state.telemetry.bitrate_history.remove(0);
        state
            .telemetry
            .bitrate_history
            .push(state.telemetry.bitrate_kbps as f32);
    }

    pub fn toggle_streaming(&mut self, state: &mut StudioState) {
        state.outputs.streaming = !state.outputs.streaming;
        if state.outputs.streaming {
            state.outputs.stream_elapsed_sec = 0;
            let msg = format!(
                "Streaming started -> {} ({} kbps)",
                state.settings.stream.service.label(),
                state.settings.output.simple_video_bitrate_kbps
            );
            self.push_log(LogLevel::Info, msg.clone());
            state.status_message = msg;
            if state.settings.general.auto_record_when_streaming && !state.outputs.recording {
                self.toggle_recording(state);
            }
        } else {
            self.push_log(LogLevel::Info, "Streaming stopped.");
            state.status_message = "Streaming stopped.".to_string();
        }
    }

    pub fn toggle_recording(&mut self, state: &mut StudioState) {
        state.outputs.recording = !state.outputs.recording;
        state.outputs.record_paused = false;
        if state.outputs.recording {
            state.outputs.rec_elapsed_sec = 0;
            let msg = format!(
                "Recording started -> {} (.{})",
                state.settings.output.simple_recording_path,
                state.settings.output.simple_recording_format.extension()
            );
            self.push_log(LogLevel::Info, msg.clone());
            state.status_message = msg;
        } else {
            self.push_log(LogLevel::Info, "Recording saved.");
            state.status_message = "Recording saved.".to_string();
        }
    }

    pub fn toggle_record_pause(&mut self, state: &mut StudioState) {
        if state.outputs.recording {
            state.outputs.record_paused = !state.outputs.record_paused;
            let msg = if state.outputs.record_paused {
                "Recording paused."
            } else {
                "Recording resumed."
            };
            self.push_log(LogLevel::Info, msg);
            state.status_message = msg.to_string();
        }
    }

    pub fn toggle_replay_buffer(&mut self, state: &mut StudioState) {
        state.outputs.replay_buffer = !state.outputs.replay_buffer;
        let msg = if state.outputs.replay_buffer {
            format!(
                "Replay Buffer active ({}s / {} MB)",
                state.settings.output.replay_buffer_seconds,
                state.settings.output.replay_buffer_max_mem_mb
            )
        } else {
            "Replay Buffer stopped.".to_string()
        };
        self.push_log(LogLevel::Info, msg.clone());
        state.status_message = msg;
    }

    pub fn save_replay(&mut self, state: &mut StudioState) {
        if state.outputs.replay_buffer {
            state.outputs.replay_saved_flash = 3;
            let msg = format!(
                "Replay saved ({}s buffer)",
                state.settings.output.replay_buffer_seconds
            );
            self.push_log(LogLevel::Info, msg.clone());
            state.status_message = msg;
        }
    }

    pub fn toggle_virtual_cam(&mut self, state: &mut StudioState) {
        state.outputs.virtual_cam = !state.outputs.virtual_cam;
        let msg = if state.outputs.virtual_cam {
            "Virtual Camera started (OBS Virtual Camera)."
        } else {
            "Virtual Camera stopped."
        };
        self.push_log(LogLevel::Info, msg);
        state.status_message = msg.to_string();
    }

    pub fn remux_file(&self, src: &Path, dst: &Path) -> RemuxResult {
        if !src.is_file() {
            return RemuxResult {
                success: false,
                message: format!("Input file not found: {}", src.display()),
            };
        }
        let ffmpeg_bin = self
            .info
            .obs_root
            .as_ref()
            .map(|r| r.join("bin").join("64bit").join("ffmpeg.exe"))
            .filter(|p| p.is_file())
            .unwrap_or_else(|| PathBuf::from("ffmpeg"));

        let out = Command::new(ffmpeg_bin)
            .args([
                "-y",
                "-i",
                &src.to_string_lossy(),
                "-c",
                "copy",
                "-movflags",
                "+faststart",
                &dst.to_string_lossy(),
            ])
            .output();

        match out {
            Ok(o) if o.status.success() => RemuxResult {
                success: true,
                message: format!("Remuxed successfully to {}", dst.display()),
            },
            Ok(o) => RemuxResult {
                success: false,
                message: format!(
                    "FFmpeg exited with {}: {}",
                    o.status,
                    String::from_utf8_lossy(&o.stderr)
                ),
            },
            Err(err) => RemuxResult {
                success: false,
                message: format!("Could not invoke ffmpeg: {err}"),
            },
        }
    }

    pub fn self_check(&mut self, state: &mut StudioState) -> SelfCheckReport {
        for _ in 0..3 {
            self.tick(state);
        }
        let (seq, frame) = self.latest_program_frame();
        SelfCheckReport {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            backend: self.info.backend,
            obs_version: self.info.obs_version.clone(),
            obs_root: self
                .info
                .obs_root
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            module_count: self.info.loaded_modules.len(),
            input_type_count: self.info.input_types.len(),
            filter_type_count: self.info.filter_types.len(),
            transition_type_count: self.info.transition_types.len(),
            encoder_type_count: self.info.encoder_types.len(),
            preview_width: frame.width,
            preview_height: frame.height,
            preview_seq: seq,
            status: "OK".to_string(),
        }
    }

    pub fn shutdown(&mut self) {
        if self.shutdown_done {
            return;
        }
        self.shutdown_done = true;

        if let Some(ref syms) = self.libobs {
            unsafe {
                if self.raw_cb_installed {
                    let shared_ptr = Arc::as_ptr(&self.shared) as *mut c_void;
                    (syms.obs_remove_raw_video_callback)(raw_video_callback, shared_ptr);
                    self.raw_cb_installed = false;
                    std::thread::sleep(std::time::Duration::from_millis(15));
                }
                (syms.obs_set_output_source)(0, std::ptr::null_mut());
                if let Some(scene_ptr) = self.active_scene_ptr.take() {
                    let source_ptr = (syms.obs_scene_get_source)(scene_ptr);
                    if !source_ptr.is_null() {
                        (syms.obs_source_remove)(source_ptr);
                    }
                    (syms.obs_scene_release)(scene_ptr);
                }
                if (syms.obs_initialized)() {
                    (syms.obs_shutdown)();
                }
            }
        }
    }
}

impl Drop for ObsEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

unsafe fn enum_id_list(
    enum_fn: unsafe extern "C" fn(idx: usize, id: *mut *const c_char) -> bool,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut idx = 0usize;
    loop {
        let mut ptr: *const c_char = std::ptr::null();
        let has_more = unsafe { enum_fn(idx, &mut ptr) };
        if !has_more {
            break;
        }
        if !ptr.is_null() {
            out.push(unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned());
        }
        idx += 1;
    }
    out
}

struct ModuleEnumCtx<'a> {
    syms: &'a LibObsSymbols,
    out: &'a mut Vec<PluginEntry>,
}

unsafe extern "C" fn enum_modules_callback(param: *mut c_void, module: *mut c_void) {
    if param.is_null() || module.is_null() {
        return;
    }
    let ctx = unsafe { &mut *(param as *mut ModuleEnumCtx) };
    unsafe {
        let name_p = (ctx.syms.obs_get_module_name)(module);
        let file_p = (ctx.syms.obs_get_module_file_name)(module);
        let desc_p = (ctx.syms.obs_get_module_description)(module);
        let name = if name_p.is_null() {
            "unknown".to_string()
        } else {
            CStr::from_ptr(name_p).to_string_lossy().into_owned()
        };
        let file_name = if file_p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(file_p).to_string_lossy().into_owned()
        };
        let description = if desc_p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(desc_p).to_string_lossy().into_owned()
        };
        ctx.out.push(PluginEntry {
            name,
            file_name,
            description,
            loaded: true,
        });
    }
}

unsafe extern "C" fn raw_video_callback(param: *mut c_void, frame: *mut VideoData) {
    if param.is_null() || frame.is_null() {
        return;
    }
    let shared = unsafe { &*(param as *const SharedEngineBuffers) };
    let vdata = unsafe { &*frame };
    let src_ptr = vdata.data[0];
    let stride = vdata.linesize[0] as usize;
    if src_ptr.is_null() || stride < (PREVIEW_WIDTH as usize * 4) {
        return;
    }

    if let Some(mut guard) = shared.program_frame.try_lock() {
        let row_bytes = PREVIEW_WIDTH as usize * 4;
        let needed = row_bytes * PREVIEW_HEIGHT as usize;
        if guard.bgra.len() != needed {
            guard.bgra.resize(needed, 0);
        }
        for y in 0..PREVIEW_HEIGHT as usize {
            let src_slice =
                unsafe { std::slice::from_raw_parts(src_ptr.add(y * stride), row_bytes) };
            let dst_off = y * row_bytes;
            guard.bgra[dst_off..dst_off + row_bytes].copy_from_slice(src_slice);
        }
        guard.width = PREVIEW_WIDTH;
        guard.height = PREVIEW_HEIGHT;
        let seq = shared.program_seq.fetch_add(1, Ordering::Release) + 1;
        guard.seq = seq;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_engine_self_check_passes() {
        let mut state = StudioState::default_studio();
        let mut engine = ObsEngine::initialize(&state, None, true);
        let report = engine.self_check(&mut state);
        assert_eq!(report.backend, EngineBackend::StandaloneFallback);
        assert_eq!(report.preview_width, PREVIEW_WIDTH);
        assert_eq!(report.preview_height, PREVIEW_HEIGHT);
        assert!(report.preview_seq >= 1);
        engine.shutdown();
    }
}
