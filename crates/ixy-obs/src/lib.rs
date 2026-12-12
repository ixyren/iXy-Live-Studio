//! Dynamic OBS Studio 33.0.3 (`obs.dll`) FFI bridge, lock-free BGRA preview pipeline,
//! OBS volmeter ballistics, and software fallback compositor.

pub mod audio_meter;
pub mod compositor_fallback;
pub mod engine;
pub mod ffi;

pub use audio_meter::{AtomicAudioMeter, AudioLevels};
pub use engine::{
    EngineBackend, EngineInfo, LogEntry, LogLevel, ObsEngine, PluginEntry, PreviewFrame,
    RemuxResult, SelfCheckReport,
};
