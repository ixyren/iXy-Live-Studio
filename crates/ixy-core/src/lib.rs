//! Core domain model, OBS Studio 33.0.3 settings schema, scene graph, undo/redo, and persistence.

pub mod actions;
pub mod persistence;
pub mod settings;
pub mod state;

pub use actions::{StudioCommand, UndoStack};
pub use persistence::{
    ProfileData, SceneCollectionData, StoragePaths, import_obs_scene_collection_json,
    load_or_default_state, save_profile, save_scene_collection, save_settings,
};
pub use settings::{
    AccessibilityPreset, AccessibilitySettings, AdvancedSettings, AudioSampleRate, AudioSettings,
    ColorFormat, ColorRange, ColorSpace, DownscaleFilter, EncoderKind, GeneralSettings,
    HotkeySettings, MeterDecayRate, MultiviewLayout, ObsSettings, OutputMode, OutputSettings,
    PeakMeterType, ProcessPriority, RateControl, RecordingFormat, RecordingQuality, RendererKind,
    SpeakerChannels, StreamService, StreamSettings, ThemeId, VideoSettings,
};
pub use state::{
    AudioChannel, BoundsType, DockVisibility, FilterCategory, FilterItem, MediaPlaybackState,
    MonitoringType, OutputRuntimeState, PreviewScalingMode, PreviewSettings, PropertyDefinition,
    PropertyValue, Scene, SceneItem, SourceColorTag, SourceKind, StudioState, TelemetrySnapshot,
    Transform, TransitionItem, TransitionKind, default_filters_catalog, default_properties_for_kind,
};
