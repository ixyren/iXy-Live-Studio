//! Exact `#[repr(C)]` bindings for OBS Studio 33.0.3 (`obs.dll`).

#![allow(non_camel_case_types, dead_code)]

use anyhow::{Context, Result};
use libloading::{Library, Symbol};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoFormat {
    None = 0,
    I420 = 1,
    Nv12 = 2,
    Yvyu = 3,
    Yuy2 = 4,
    Uyvy = 5,
    Rgba = 6,
    Bgra = 7,
    Bgrx = 8,
    Y800 = 9,
    I444 = 10,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoColorspace {
    Default = 0,
    Cs601 = 1,
    Cs709 = 2,
    Srgb = 3,
    Cs2100Pq = 4,
    Cs2100Hlg = 5,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoRangeType {
    Default = 0,
    Partial = 1,
    Full = 2,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObsScaleType {
    Disable = 0,
    Point = 1,
    Bicubic = 2,
    Bilinear = 3,
    Lanczos = 4,
    Area = 5,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakerLayout {
    Unknown = 0,
    Mono = 1,
    Stereo = 2,
    TwoPointOne = 3,
    FourPointZero = 4,
    FourPointOne = 5,
    FivePointOne = 6,
    SevenPointOne = 8,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ObsVideoInfo {
    pub graphics_module: *const c_char,
    pub fps_num: u32,
    pub fps_den: u32,
    pub base_width: u32,
    pub base_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub output_format: VideoFormat,
    pub adapter: u32,
    pub gpu_conversion: bool,
    pub colorspace: VideoColorspace,
    pub range: VideoRangeType,
    pub scale_type: ObsScaleType,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ObsAudioInfo {
    pub samples_per_sec: u32,
    pub speakers: SpeakerLayout,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VideoScaleInfo {
    pub format: VideoFormat,
    pub width: u32,
    pub height: u32,
    pub range: VideoRangeType,
    pub colorspace: VideoColorspace,
}

pub const MAX_AV_PLANES: usize = 8;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VideoData {
    pub data: [*mut u8; MAX_AV_PLANES],
    pub linesize: [u32; MAX_AV_PLANES],
    pub timestamp: u64,
}

pub type ObsSourceT = c_void;
pub type ObsSceneT = c_void;
pub type ObsDataT = c_void;
pub type ObsOutputT = c_void;
pub type ObsModuleT = c_void;

pub type RawVideoCallback = unsafe extern "C" fn(param: *mut c_void, frame: *mut VideoData);
pub type LogHandlerFn = unsafe extern "C" fn(
    log_level: c_int,
    format: *const c_char,
    args: *mut c_void,
    param: *mut c_void,
);
pub type EnumModulesCb = unsafe extern "C" fn(param: *mut c_void, module: *mut ObsModuleT);

pub struct LibObsSymbols {
    _lib: std::mem::ManuallyDrop<Library>,
    pub obs_startup:
        unsafe extern "C" fn(locale: *const c_char, module_config_path: *const c_char, store: *mut c_void) -> bool,
    pub obs_shutdown: unsafe extern "C" fn(),
    pub obs_initialized: unsafe extern "C" fn() -> bool,
    pub obs_get_version_string: unsafe extern "C" fn() -> *const c_char,
    pub obs_add_data_path: unsafe extern "C" fn(path: *const c_char),
    pub obs_add_module_path: unsafe extern "C" fn(bin: *const c_char, data: *const c_char),
    pub obs_load_all_modules: unsafe extern "C" fn(),
    pub obs_load_core_modules: Option<unsafe extern "C" fn() -> bool>,
    pub obs_open_module: unsafe extern "C" fn(
        module: *mut *mut ObsModuleT,
        path: *const c_char,
        data_path: *const c_char,
    ) -> c_int,
    pub obs_init_module: unsafe extern "C" fn(module: *mut ObsModuleT) -> bool,
    pub obs_post_load_modules: unsafe extern "C" fn(),
    pub obs_reset_video: unsafe extern "C" fn(ovi: *mut ObsVideoInfo) -> c_int,
    pub obs_reset_audio: unsafe extern "C" fn(oai: *const ObsAudioInfo) -> bool,
    pub obs_enum_input_types:
        unsafe extern "C" fn(idx: usize, id: *mut *const c_char) -> bool,
    pub obs_enum_filter_types:
        unsafe extern "C" fn(idx: usize, id: *mut *const c_char) -> bool,
    pub obs_enum_transition_types:
        unsafe extern "C" fn(idx: usize, id: *mut *const c_char) -> bool,
    pub obs_enum_encoder_types:
        unsafe extern "C" fn(idx: usize, id: *mut *const c_char) -> bool,
    pub obs_enum_modules: unsafe extern "C" fn(callback: EnumModulesCb, param: *mut c_void),
    pub obs_get_module_name: unsafe extern "C" fn(module: *mut ObsModuleT) -> *const c_char,
    pub obs_get_module_file_name: unsafe extern "C" fn(module: *mut ObsModuleT) -> *const c_char,
    pub obs_get_module_description: unsafe extern "C" fn(module: *mut ObsModuleT) -> *const c_char,
    pub obs_add_raw_video_callback: unsafe extern "C" fn(
        conversion: *const VideoScaleInfo,
        callback: RawVideoCallback,
        param: *mut c_void,
    ),
    pub obs_remove_raw_video_callback:
        unsafe extern "C" fn(callback: RawVideoCallback, param: *mut c_void),
    pub obs_scene_create: unsafe extern "C" fn(name: *const c_char) -> *mut ObsSceneT,
    pub obs_scene_release: unsafe extern "C" fn(scene: *mut ObsSceneT),
    pub obs_scene_get_source: unsafe extern "C" fn(scene: *const ObsSceneT) -> *mut ObsSourceT,
    pub obs_set_output_source: unsafe extern "C" fn(channel: u32, source: *mut ObsSourceT),
    pub obs_source_create: unsafe extern "C" fn(
        id: *const c_char,
        name: *const c_char,
        settings: *mut ObsDataT,
        hotkey_data: *mut ObsDataT,
    ) -> *mut ObsSourceT,
    pub obs_source_release: unsafe extern "C" fn(source: *mut ObsSourceT),
    pub obs_source_remove: unsafe extern "C" fn(source: *mut ObsSourceT),
    pub obs_source_set_volume: unsafe extern "C" fn(source: *mut ObsSourceT, volume: f32),
    pub obs_source_set_muted: unsafe extern "C" fn(source: *mut ObsSourceT, muted: bool),
    pub obs_data_create: unsafe extern "C" fn() -> *mut ObsDataT,
    pub obs_data_release: unsafe extern "C" fn(data: *mut ObsDataT),
    pub obs_data_set_string:
        unsafe extern "C" fn(data: *mut ObsDataT, name: *const c_char, val: *const c_char),
    pub obs_get_active_fps: unsafe extern "C" fn() -> f64,
    pub obs_get_average_frame_time_ns: unsafe extern "C" fn() -> u64,
    pub obs_get_lagged_frames: unsafe extern "C" fn() -> u32,
    pub obs_get_total_frames: unsafe extern "C" fn() -> u32,
    pub base_set_log_handler: Option<unsafe extern "C" fn(handler: LogHandlerFn, param: *mut c_void)>,
}

// SAFETY: `LibObsSymbols` holds function pointers into process-global `obs.dll` which is thread-safe
// for control calls per libobs specification.
unsafe impl Send for LibObsSymbols {}
unsafe impl Sync for LibObsSymbols {}

pub fn discover_obs_root(explicit_path: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = explicit_path {
        candidates.push(p.to_path_buf());
    }
    if let Ok(env_path) = std::env::var("OBS_STUDIO_PATH") {
        candidates.push(PathBuf::from(env_path));
    }
    candidates.push(PathBuf::from("obs-runtime"));
    candidates.push(PathBuf::from(r"C:\Program Files\obs-studio"));
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\obs-studio"));

    candidates
        .into_iter()
        .find(|root| root.join("bin").join("64bit").join("obs.dll").is_file())
}

#[cfg(windows)]
fn configure_dll_directory(bin_dir: &Path) {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = bin_dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW(wide.as_ptr());
    }
}

#[cfg(not(windows))]
fn configure_dll_directory(_bin_dir: &Path) {}

impl LibObsSymbols {
    pub fn load(obs_root: &Path) -> Result<Self> {
        let bin_dir = obs_root.join("bin").join("64bit");
        let obs_dll = bin_dir.join("obs.dll");
        configure_dll_directory(&bin_dir);

        unsafe {
            let lib = Library::new(&obs_dll)
                .with_context(|| format!("Failed to load {}", obs_dll.display()))?;

            macro_rules! sym {
                ($name:literal) => {{
                    let s: Symbol<_> = lib
                        .get($name)
                        .with_context(|| format!("Missing symbol {:?}", CStr::from_bytes_with_nul_unchecked($name)))?;
                    *s
                }};
            }

            let base_set_log_handler = lib
                .get::<unsafe extern "C" fn(LogHandlerFn, *mut c_void)>(b"base_set_log_handler\0")
                .ok()
                .map(|s| *s);
            let obs_load_core_modules = lib
                .get::<unsafe extern "C" fn() -> bool>(b"obs_load_core_modules\0")
                .ok()
                .map(|s| *s);

            Ok(Self {
                obs_startup: sym!(b"obs_startup\0"),
                obs_shutdown: sym!(b"obs_shutdown\0"),
                obs_initialized: sym!(b"obs_initialized\0"),
                obs_get_version_string: sym!(b"obs_get_version_string\0"),
                obs_add_data_path: sym!(b"obs_add_data_path\0"),
                obs_add_module_path: sym!(b"obs_add_module_path\0"),
                obs_load_all_modules: sym!(b"obs_load_all_modules\0"),
                obs_load_core_modules,
                obs_open_module: sym!(b"obs_open_module\0"),
                obs_init_module: sym!(b"obs_init_module\0"),
                obs_post_load_modules: sym!(b"obs_post_load_modules\0"),
                obs_reset_video: sym!(b"obs_reset_video\0"),
                obs_reset_audio: sym!(b"obs_reset_audio\0"),
                obs_enum_input_types: sym!(b"obs_enum_input_types\0"),
                obs_enum_filter_types: sym!(b"obs_enum_filter_types\0"),
                obs_enum_transition_types: sym!(b"obs_enum_transition_types\0"),
                obs_enum_encoder_types: sym!(b"obs_enum_encoder_types\0"),
                obs_enum_modules: sym!(b"obs_enum_modules\0"),
                obs_get_module_name: sym!(b"obs_get_module_name\0"),
                obs_get_module_file_name: sym!(b"obs_get_module_file_name\0"),
                obs_get_module_description: sym!(b"obs_get_module_description\0"),
                obs_add_raw_video_callback: sym!(b"obs_add_raw_video_callback\0"),
                obs_remove_raw_video_callback: sym!(b"obs_remove_raw_video_callback\0"),
                obs_scene_create: sym!(b"obs_scene_create\0"),
                obs_scene_release: sym!(b"obs_scene_release\0"),
                obs_scene_get_source: sym!(b"obs_scene_get_source\0"),
                obs_set_output_source: sym!(b"obs_set_output_source\0"),
                obs_source_create: sym!(b"obs_source_create\0"),
                obs_source_release: sym!(b"obs_source_release\0"),
                obs_source_remove: sym!(b"obs_source_remove\0"),
                obs_source_set_volume: sym!(b"obs_source_set_volume\0"),
                obs_source_set_muted: sym!(b"obs_source_set_muted\0"),
                obs_data_create: sym!(b"obs_data_create\0"),
                obs_data_release: sym!(b"obs_data_release\0"),
                obs_data_set_string: sym!(b"obs_data_set_string\0"),
                obs_get_active_fps: sym!(b"obs_get_active_fps\0"),
                obs_get_average_frame_time_ns: sym!(b"obs_get_average_frame_time_ns\0"),
                obs_get_lagged_frames: sym!(b"obs_get_lagged_frames\0"),
                obs_get_total_frames: sym!(b"obs_get_total_frames\0"),
                base_set_log_handler,
                _lib: std::mem::ManuallyDrop::new(lib),
            })
        }
    }

    pub fn c_str(s: &str) -> CString {
        CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
    }
}
