use crate::settings::ObsSettings;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

/// All OBS Studio 33.0.3 input source IDs supported by iXy Live Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceKind {
    MonitorCapture,
    WindowCapture,
    GameCapture,
    VideoCaptureDevice,
    AudioInputCapture,
    AudioOutputCapture,
    ApplicationAudioCapture,
    BrowserSource,
    MediaSource,
    ImageSource,
    ImageSlideShow,
    TextGdiPlus,
    TextFreetype2,
    ColorSource,
    SceneSource,
    Group,
}

impl SourceKind {
    pub const CATALOG: &'static [SourceKind] = &[
        SourceKind::MonitorCapture,
        SourceKind::WindowCapture,
        SourceKind::GameCapture,
        SourceKind::VideoCaptureDevice,
        SourceKind::ApplicationAudioCapture,
        SourceKind::AudioInputCapture,
        SourceKind::AudioOutputCapture,
        SourceKind::BrowserSource,
        SourceKind::MediaSource,
        SourceKind::ImageSource,
        SourceKind::ImageSlideShow,
        SourceKind::TextGdiPlus,
        SourceKind::TextFreetype2,
        SourceKind::ColorSource,
        SourceKind::SceneSource,
        SourceKind::Group,
    ];

    pub fn obs_id(self) -> &'static str {
        match self {
            SourceKind::MonitorCapture => "monitor_capture",
            SourceKind::WindowCapture => "window_capture",
            SourceKind::GameCapture => "game_capture",
            SourceKind::VideoCaptureDevice => "dshow_input",
            SourceKind::AudioInputCapture => "wasapi_input_capture",
            SourceKind::AudioOutputCapture => "wasapi_output_capture",
            SourceKind::ApplicationAudioCapture => "wasapi_process_output_capture",
            SourceKind::BrowserSource => "browser_source",
            SourceKind::MediaSource => "ffmpeg_source",
            SourceKind::ImageSource => "image_source",
            SourceKind::ImageSlideShow => "slideshow",
            SourceKind::TextGdiPlus => "text_gdiplus_v3",
            SourceKind::TextFreetype2 => "text_ft2_source_v2",
            SourceKind::ColorSource => "color_source_v3",
            SourceKind::SceneSource => "scene",
            SourceKind::Group => "group",
        }
    }

    pub fn from_obs_id(id: &str) -> Self {
        match id {
            "monitor_capture" => SourceKind::MonitorCapture,
            "window_capture" => SourceKind::WindowCapture,
            "game_capture" => SourceKind::GameCapture,
            "dshow_input" => SourceKind::VideoCaptureDevice,
            "wasapi_input_capture" => SourceKind::AudioInputCapture,
            "wasapi_output_capture" => SourceKind::AudioOutputCapture,
            "wasapi_process_output_capture" => SourceKind::ApplicationAudioCapture,
            "browser_source" => SourceKind::BrowserSource,
            "ffmpeg_source" | "vlc_source" => SourceKind::MediaSource,
            "image_source" => SourceKind::ImageSource,
            "slideshow" => SourceKind::ImageSlideShow,
            "text_gdiplus" | "text_gdiplus_v2" | "text_gdiplus_v3" => SourceKind::TextGdiPlus,
            "text_ft2_source" | "text_ft2_source_v2" => SourceKind::TextFreetype2,
            "color_source" | "color_source_v2" | "color_source_v3" => SourceKind::ColorSource,
            "scene" => SourceKind::SceneSource,
            "group" => SourceKind::Group,
            _ => SourceKind::ImageSource,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            SourceKind::MonitorCapture => "Display Capture",
            SourceKind::WindowCapture => "Window Capture",
            SourceKind::GameCapture => "Game Capture",
            SourceKind::VideoCaptureDevice => "Video Capture Device",
            SourceKind::AudioInputCapture => "Audio Input Capture",
            SourceKind::AudioOutputCapture => "Audio Output Capture",
            SourceKind::ApplicationAudioCapture => "Application Audio Capture (BETA)",
            SourceKind::BrowserSource => "Browser",
            SourceKind::MediaSource => "Media Source",
            SourceKind::ImageSource => "Image",
            SourceKind::ImageSlideShow => "Image Slide Show",
            SourceKind::TextGdiPlus => "Text (GDI+)",
            SourceKind::TextFreetype2 => "Text (FreeType 2)",
            SourceKind::ColorSource => "Color Source",
            SourceKind::SceneSource => "Scene",
            SourceKind::Group => "Group",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            SourceKind::MonitorCapture
            | SourceKind::WindowCapture
            | SourceKind::GameCapture
            | SourceKind::VideoCaptureDevice => "Capture",
            SourceKind::AudioInputCapture
            | SourceKind::AudioOutputCapture
            | SourceKind::ApplicationAudioCapture => "Audio",
            SourceKind::BrowserSource | SourceKind::MediaSource => "Media & Web",
            SourceKind::ImageSource
            | SourceKind::ImageSlideShow
            | SourceKind::TextGdiPlus
            | SourceKind::TextFreetype2
            | SourceKind::ColorSource => "Graphics & Text",
            SourceKind::SceneSource | SourceKind::Group => "Composition",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            SourceKind::MonitorCapture => "MON",
            SourceKind::WindowCapture => "WIN",
            SourceKind::GameCapture => "GAM",
            SourceKind::VideoCaptureDevice => "CAM",
            SourceKind::AudioInputCapture => "MIC",
            SourceKind::AudioOutputCapture => "SPK",
            SourceKind::ApplicationAudioCapture => "APP",
            SourceKind::BrowserSource => "WEB",
            SourceKind::MediaSource => "MED",
            SourceKind::ImageSource => "IMG",
            SourceKind::ImageSlideShow => "SLD",
            SourceKind::TextGdiPlus | SourceKind::TextFreetype2 => "TXT",
            SourceKind::ColorSource => "CLR",
            SourceKind::SceneSource => "SCN",
            SourceKind::Group => "GRP",
        }
    }

    pub fn is_audio_only(self) -> bool {
        matches!(
            self,
            SourceKind::AudioInputCapture
                | SourceKind::AudioOutputCapture
                | SourceKind::ApplicationAudioCapture
        )
    }

    pub fn has_audio(self) -> bool {
        matches!(
            self,
            SourceKind::AudioInputCapture
                | SourceKind::AudioOutputCapture
                | SourceKind::ApplicationAudioCapture
                | SourceKind::BrowserSource
                | SourceKind::MediaSource
                | SourceKind::VideoCaptureDevice
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SourceColorTag {
    #[default]
    None,
    Red,
    Green,
    Blue,
    Amber,
    Purple,
    Cyan,
    Magenta,
}

impl SourceColorTag {
    pub const ALL: &'static [SourceColorTag] = &[
        SourceColorTag::None,
        SourceColorTag::Red,
        SourceColorTag::Green,
        SourceColorTag::Blue,
        SourceColorTag::Amber,
        SourceColorTag::Purple,
        SourceColorTag::Cyan,
        SourceColorTag::Magenta,
    ];

    pub fn hex(self) -> Option<u32> {
        match self {
            SourceColorTag::None => None,
            SourceColorTag::Red => Some(0xEF4444),
            SourceColorTag::Green => Some(0x22C55E),
            SourceColorTag::Blue => Some(0x3B82F6),
            SourceColorTag::Amber => Some(0xF59E0B),
            SourceColorTag::Purple => Some(0xA855F7),
            SourceColorTag::Cyan => Some(0x06B6D4),
            SourceColorTag::Magenta => Some(0xEC4899),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BoundsType {
    #[default]
    None,
    Stretch,
    ScaleInner,
    ScaleOuter,
    ScaleToWidth,
    ScaleToHeight,
    MaxOnly,
}

impl BoundsType {
    pub const ALL: &'static [BoundsType] = &[
        BoundsType::None,
        BoundsType::Stretch,
        BoundsType::ScaleInner,
        BoundsType::ScaleOuter,
        BoundsType::ScaleToWidth,
        BoundsType::ScaleToHeight,
        BoundsType::MaxOnly,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BoundsType::None => "No bounds",
            BoundsType::Stretch => "Stretch to bounds",
            BoundsType::ScaleInner => "Scale to inner bounds",
            BoundsType::ScaleOuter => "Scale to outer bounds",
            BoundsType::ScaleToWidth => "Scale to width of bounds",
            BoundsType::ScaleToHeight => "Scale to height of bounds",
            BoundsType::MaxOnly => "Maximum size only",
        }
    }
}

/// 2D OBS scene item transform matching `obs_transform_info` + `obs_sceneitem_crop`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Transform {
    pub pos_x: f32,
    pub pos_y: f32,
    pub width: f32,
    pub height: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation: f32,
    pub alignment: u32,
    pub bounds_type: BoundsType,
    pub bounds_alignment: u32,
    pub bounds_x: f32,
    pub bounds_y: f32,
    pub crop_left: i32,
    pub crop_right: i32,
    pub crop_top: i32,
    pub crop_bottom: i32,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            pos_x: 0.0,
            pos_y: 0.0,
            width: 1280.0,
            height: 720.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation: 0.0,
            alignment: 5,
            bounds_type: BoundsType::None,
            bounds_alignment: 0,
            bounds_x: 0.0,
            bounds_y: 0.0,
            crop_left: 0,
            crop_right: 0,
            crop_top: 0,
            crop_bottom: 0,
        }
    }
}

impl Transform {
    pub fn effective_width(&self) -> f32 {
        (self.width - (self.crop_left + self.crop_right).max(0) as f32).max(16.0)
            * self.scale_x.abs().max(0.05)
    }

    pub fn effective_height(&self) -> f32 {
        (self.height - (self.crop_top + self.crop_bottom).max(0) as f32).max(16.0)
            * self.scale_y.abs().max(0.05)
    }

    pub fn reset(&mut self) {
        self.pos_x = 0.0;
        self.pos_y = 0.0;
        self.scale_x = 1.0;
        self.scale_y = 1.0;
        self.rotation = 0.0;
        self.bounds_type = BoundsType::None;
        self.bounds_x = 0.0;
        self.bounds_y = 0.0;
        self.crop_left = 0;
        self.crop_right = 0;
        self.crop_top = 0;
        self.crop_bottom = 0;
    }

    pub fn fit_to_screen(&mut self, canvas_w: f32, canvas_h: f32) {
        let base_w = (self.width - (self.crop_left + self.crop_right).max(0) as f32).max(1.0);
        let base_h = (self.height - (self.crop_top + self.crop_bottom).max(0) as f32).max(1.0);
        let scale = (canvas_w / base_w).min(canvas_h / base_h);
        self.scale_x = scale * self.scale_x.signum();
        self.scale_y = scale * self.scale_y.signum();
        self.pos_x = (canvas_w - base_w * scale) * 0.5;
        self.pos_y = (canvas_h - base_h * scale) * 0.5;
    }

    pub fn stretch_to_screen(&mut self, canvas_w: f32, canvas_h: f32) {
        let base_w = (self.width - (self.crop_left + self.crop_right).max(0) as f32).max(1.0);
        let base_h = (self.height - (self.crop_top + self.crop_bottom).max(0) as f32).max(1.0);
        self.scale_x = (canvas_w / base_w) * self.scale_x.signum();
        self.scale_y = (canvas_h / base_h) * self.scale_y.signum();
        self.pos_x = 0.0;
        self.pos_y = 0.0;
    }

    pub fn center_to_screen(&mut self, canvas_w: f32, canvas_h: f32) {
        self.pos_x = (canvas_w - self.effective_width()) * 0.5;
        self.pos_y = (canvas_h - self.effective_height()) * 0.5;
    }

    pub fn flip_horizontal(&mut self) {
        self.scale_x = -self.scale_x;
    }

    pub fn flip_vertical(&mut self) {
        self.scale_y = -self.scale_y;
    }

    pub fn rotate_90_cw(&mut self) {
        self.rotation = (self.rotation + 90.0).rem_euclid(360.0);
    }

    pub fn rotate_90_ccw(&mut self) {
        self.rotation = (self.rotation - 90.0).rem_euclid(360.0);
    }
}

/// Typed property value compatible with `obs_data_t`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PropertyValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Color(u32),
    List(String, Vec<String>),
    Path(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyDefinition {
    pub key: String,
    pub label: String,
    pub value: PropertyValue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterCategory {
    AudioVideo,
    Effect,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterItem {
    pub id: Uuid,
    pub name: String,
    pub filter_type_id: String,
    pub category: FilterCategory,
    pub enabled: bool,
    pub params: BTreeMap<String, PropertyValue>,
}

impl FilterItem {
    pub fn new(filter_type_id: &str, name: &str, category: FilterCategory) -> Self {
        let mut params = BTreeMap::new();
        match filter_type_id {
            "chroma_key_filter_v2" => {
                params.insert("key_color".into(), PropertyValue::Color(0x00B140));
                params.insert("similarity".into(), PropertyValue::Int(400));
                params.insert("smoothness".into(), PropertyValue::Int(80));
                params.insert("spill".into(), PropertyValue::Int(100));
                params.insert("opacity".into(), PropertyValue::Float(1.0));
            }
            "color_filter_v2" => {
                params.insert("gamma".into(), PropertyValue::Float(0.0));
                params.insert("contrast".into(), PropertyValue::Float(0.0));
                params.insert("brightness".into(), PropertyValue::Float(0.0));
                params.insert("saturation".into(), PropertyValue::Float(0.0));
                params.insert("hue_shift".into(), PropertyValue::Float(0.0));
                params.insert("opacity".into(), PropertyValue::Float(1.0));
            }
            "crop_filter" => {
                params.insert("left".into(), PropertyValue::Int(0));
                params.insert("top".into(), PropertyValue::Int(0));
                params.insert("right".into(), PropertyValue::Int(0));
                params.insert("bottom".into(), PropertyValue::Int(0));
            }
            "sharpness_filter_v2" => {
                params.insert("sharpness".into(), PropertyValue::Float(0.08));
            }
            "clut_filter" => {
                params.insert("image_path".into(), PropertyValue::Path(String::new()));
                params.insert("clut_amount".into(), PropertyValue::Float(1.0));
            }
            "noise_suppress_filter_v2" => {
                params.insert(
                    "method".into(),
                    PropertyValue::List(
                        "RNNoise (higher quality)".into(),
                        vec![
                            "RNNoise (higher quality)".into(),
                            "Speex (low CPU)".into(),
                            "NVIDIA Noise Removal".into(),
                        ],
                    ),
                );
                params.insert("suppress_level".into(), PropertyValue::Int(-30));
            }
            "noise_gate_filter" => {
                params.insert("open_threshold".into(), PropertyValue::Float(-26.0));
                params.insert("close_threshold".into(), PropertyValue::Float(-32.0));
                params.insert("attack_time".into(), PropertyValue::Int(25));
                params.insert("hold_time".into(), PropertyValue::Int(200));
                params.insert("release_time".into(), PropertyValue::Int(150));
            }
            "compressor_filter" => {
                params.insert("ratio".into(), PropertyValue::Float(10.0));
                params.insert("threshold".into(), PropertyValue::Float(-18.0));
                params.insert("attack_time".into(), PropertyValue::Int(6));
                params.insert("release_time".into(), PropertyValue::Int(60));
                params.insert("output_gain".into(), PropertyValue::Float(0.0));
            }
            "gain_filter" => {
                params.insert("db".into(), PropertyValue::Float(0.0));
            }
            "limiter_filter" => {
                params.insert("threshold".into(), PropertyValue::Float(-6.0));
                params.insert("release_time".into(), PropertyValue::Int(60));
            }
            "eq_filter" => {
                params.insert("low".into(), PropertyValue::Float(0.0));
                params.insert("mid".into(), PropertyValue::Float(0.0));
                params.insert("high".into(), PropertyValue::Float(0.0));
            }
            _ => {}
        }
        Self {
            id: Uuid::new_v4(),
            name: name.to_string(),
            filter_type_id: filter_type_id.to_string(),
            category,
            enabled: true,
            params,
        }
    }
}

pub fn default_filters_catalog() -> Vec<(&'static str, &'static str, FilterCategory)> {
    vec![
        (
            "noise_suppress_filter_v2",
            "Noise Suppression",
            FilterCategory::AudioVideo,
        ),
        (
            "noise_gate_filter",
            "Noise Gate",
            FilterCategory::AudioVideo,
        ),
        (
            "compressor_filter",
            "Compressor",
            FilterCategory::AudioVideo,
        ),
        ("gain_filter", "Gain", FilterCategory::AudioVideo),
        ("limiter_filter", "Limiter", FilterCategory::AudioVideo),
        ("eq_filter", "3-Band Equalizer", FilterCategory::AudioVideo),
        ("chroma_key_filter_v2", "Chroma Key", FilterCategory::Effect),
        (
            "color_filter_v2",
            "Color Correction",
            FilterCategory::Effect,
        ),
        ("crop_filter", "Crop/Pad", FilterCategory::Effect),
        ("sharpness_filter_v2", "Sharpen", FilterCategory::Effect),
        ("clut_filter", "Apply LUT", FilterCategory::Effect),
    ]
}

pub fn default_properties_for_kind(kind: SourceKind) -> Vec<PropertyDefinition> {
    match kind {
        SourceKind::MonitorCapture => vec![
            PropertyDefinition {
                key: "method".into(),
                label: "Capture Method".into(),
                value: PropertyValue::List(
                    "Windows 10 (1903 and up)".into(),
                    vec![
                        "Automatic".into(),
                        "DXGI Desktop Duplication".into(),
                        "Windows 10 (1903 and up)".into(),
                    ],
                ),
            },
            PropertyDefinition {
                key: "monitor_id".into(),
                label: "Display".into(),
                value: PropertyValue::List(
                    "Primary Monitor (1920x1080 @ 0,0)".into(),
                    vec![
                        "Primary Monitor (1920x1080 @ 0,0)".into(),
                        "Secondary Monitor (2560x1440 @ 1920,0)".into(),
                    ],
                ),
            },
            PropertyDefinition {
                key: "capture_cursor".into(),
                label: "Capture Cursor".into(),
                value: PropertyValue::Bool(true),
            },
            PropertyDefinition {
                key: "force_sdr".into(),
                label: "Force SDR".into(),
                value: PropertyValue::Bool(false),
            },
        ],
        SourceKind::WindowCapture => vec![
            PropertyDefinition {
                key: "window".into(),
                label: "Window".into(),
                value: PropertyValue::List(
                    "Active Foreground Window".into(),
                    vec![
                        "Active Foreground Window".into(),
                        "[Code.exe]: Visual Studio Code".into(),
                        "[chrome.exe]: Google Chrome".into(),
                    ],
                ),
            },
            PropertyDefinition {
                key: "method".into(),
                label: "Capture Method".into(),
                value: PropertyValue::List(
                    "Windows 10 (1903 and up)".into(),
                    vec!["Automatic".into(), "BitBlt".into(), "Windows 10 (1903 and up)".into()],
                ),
            },
            PropertyDefinition {
                key: "cursor".into(),
                label: "Capture Cursor".into(),
                value: PropertyValue::Bool(true),
            },
        ],
        SourceKind::GameCapture => vec![
            PropertyDefinition {
                key: "capture_mode".into(),
                label: "Mode".into(),
                value: PropertyValue::List(
                    "Capture any fullscreen application".into(),
                    vec![
                        "Capture any fullscreen application".into(),
                        "Capture specific window".into(),
                        "Capture foreground window with hotkey".into(),
                    ],
                ),
            },
            PropertyDefinition {
                key: "allow_transparency".into(),
                label: "Allow Transparency".into(),
                value: PropertyValue::Bool(false),
            },
            PropertyDefinition {
                key: "limit_framerate".into(),
                label: "Limit capture framerate".into(),
                value: PropertyValue::Bool(false),
            },
            PropertyDefinition {
                key: "capture_cursor".into(),
                label: "Capture Cursor".into(),
                value: PropertyValue::Bool(true),
            },
            PropertyDefinition {
                key: "anti_cheat_hook".into(),
                label: "Use anti-cheat compatibility hook".into(),
                value: PropertyValue::Bool(true),
            },
        ],
        SourceKind::VideoCaptureDevice => vec![
            PropertyDefinition {
                key: "video_device_id".into(),
                label: "Device".into(),
                value: PropertyValue::List(
                    "Integrated Webcam (1080p)".into(),
                    vec![
                        "Integrated Webcam (1080p)".into(),
                        "OBS Virtual Camera".into(),
                        "Elgato Cam Link 4K".into(),
                    ],
                ),
            },
            PropertyDefinition {
                key: "res_type".into(),
                label: "Resolution/FPS Type".into(),
                value: PropertyValue::List(
                    "Device Default".into(),
                    vec!["Device Default".into(), "Custom".into()],
                ),
            },
            PropertyDefinition {
                key: "resolution".into(),
                label: "Resolution".into(),
                value: PropertyValue::Text("1920x1080".into()),
            },
            PropertyDefinition {
                key: "buffering".into(),
                label: "Buffering".into(),
                value: PropertyValue::Bool(false),
            },
        ],
        SourceKind::BrowserSource => vec![
            PropertyDefinition {
                key: "url".into(),
                label: "URL".into(),
                value: PropertyValue::Text("https://obsproject.com/browser-source".into()),
            },
            PropertyDefinition {
                key: "width".into(),
                label: "Width".into(),
                value: PropertyValue::Int(800),
            },
            PropertyDefinition {
                key: "height".into(),
                label: "Height".into(),
                value: PropertyValue::Int(600),
            },
            PropertyDefinition {
                key: "fps".into(),
                label: "Use custom frame rate".into(),
                value: PropertyValue::Int(60),
            },
            PropertyDefinition {
                key: "reroute_audio".into(),
                label: "Control audio via OBS".into(),
                value: PropertyValue::Bool(true),
            },
            PropertyDefinition {
                key: "shutdown".into(),
                label: "Shutdown source when not visible".into(),
                value: PropertyValue::Bool(false),
            },
        ],
        SourceKind::MediaSource => vec![
            PropertyDefinition {
                key: "local_file".into(),
                label: "Local File".into(),
                value: PropertyValue::Path(String::new()),
            },
            PropertyDefinition {
                key: "looping".into(),
                label: "Loop".into(),
                value: PropertyValue::Bool(true),
            },
            PropertyDefinition {
                key: "restart_on_activate".into(),
                label: "Restart playback when source becomes active".into(),
                value: PropertyValue::Bool(true),
            },
            PropertyDefinition {
                key: "hw_decode".into(),
                label: "Use hardware decoding when available".into(),
                value: PropertyValue::Bool(true),
            },
            PropertyDefinition {
                key: "speed_percent".into(),
                label: "Speed (%)".into(),
                value: PropertyValue::Int(100),
            },
        ],
        SourceKind::ImageSource => vec![
            PropertyDefinition {
                key: "file".into(),
                label: "Image File".into(),
                value: PropertyValue::Path(String::new()),
            },
            PropertyDefinition {
                key: "unload".into(),
                label: "Unload image when not showing".into(),
                value: PropertyValue::Bool(false),
            },
        ],
        SourceKind::TextGdiPlus | SourceKind::TextFreetype2 => vec![
            PropertyDefinition {
                key: "text".into(),
                label: "Text".into(),
                value: PropertyValue::Text("iXy LIVE STUDIO".into()),
            },
            PropertyDefinition {
                key: "font_size".into(),
                label: "Font Size".into(),
                value: PropertyValue::Int(48),
            },
            PropertyDefinition {
                key: "color".into(),
                label: "Color".into(),
                value: PropertyValue::Color(0xFFFFFF),
            },
            PropertyDefinition {
                key: "opacity".into(),
                label: "Opacity (%)".into(),
                value: PropertyValue::Int(100),
            },
            PropertyDefinition {
                key: "outline".into(),
                label: "Outline".into(),
                value: PropertyValue::Bool(true),
            },
        ],
        SourceKind::ColorSource => vec![
            PropertyDefinition {
                key: "color".into(),
                label: "Color".into(),
                value: PropertyValue::Color(0x1E1B4B),
            },
            PropertyDefinition {
                key: "width".into(),
                label: "Width".into(),
                value: PropertyValue::Int(1920),
            },
            PropertyDefinition {
                key: "height".into(),
                label: "Height".into(),
                value: PropertyValue::Int(1080),
            },
        ],
        _ => vec![PropertyDefinition {
            key: "device_id".into(),
            label: "Device".into(),
            value: PropertyValue::Text("Default".into()),
        }],
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaPlaybackState {
    pub playing: bool,
    pub progress: f32,
    pub duration_sec: u32,
}

impl Default for MediaPlaybackState {
    fn default() -> Self {
        Self {
            playing: true,
            progress: 0.25,
            duration_sec: 120,
        }
    }
}

/// A scene item placed inside an OBS Scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneItem {
    pub id: Uuid,
    pub source_id: Uuid,
    pub name: String,
    pub kind: SourceKind,
    pub visible: bool,
    pub locked: bool,
    pub color_tag: SourceColorTag,
    pub transform: Transform,
    pub properties: Vec<PropertyDefinition>,
    pub filters: Vec<FilterItem>,
    pub group_parent: Option<Uuid>,
    pub media_state: Option<MediaPlaybackState>,
}

impl SceneItem {
    pub fn new(name: impl Into<String>, kind: SourceKind, transform: Transform) -> Self {
        let media_state = matches!(kind, SourceKind::MediaSource | SourceKind::ImageSlideShow)
            .then(MediaPlaybackState::default);
        Self {
            id: Uuid::new_v4(),
            source_id: Uuid::new_v4(),
            name: name.into(),
            kind,
            visible: true,
            locked: false,
            color_tag: SourceColorTag::None,
            transform,
            properties: default_properties_for_kind(kind),
            filters: Vec::new(),
            group_parent: None,
            media_state,
        }
    }

    pub fn property_color(&self) -> Option<u32> {
        self.properties.iter().find_map(|p| {
            if p.key == "color"
                && let PropertyValue::Color(c) = p.value
            {
                return Some(c);
            }
            None
        })
    }

    pub fn property_text(&self) -> Option<&str> {
        self.properties.iter().find_map(|p| {
            if p.key == "text"
                && let PropertyValue::Text(ref t) = p.value
            {
                return Some(t.as_str());
            }
            None
        })
    }
}

/// An OBS Scene containing ordered scene items (top-most item first in UI list).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: Uuid,
    pub name: String,
    pub items: Vec<SceneItem>,
    pub filters: Vec<FilterItem>,
}

impl Scene {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            items: Vec::new(),
            filters: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MonitoringType {
    #[default]
    None,
    MonitorOnly,
    MonitorAndOutput,
}

impl MonitoringType {
    pub fn next(self) -> Self {
        match self {
            MonitoringType::None => MonitoringType::MonitorOnly,
            MonitoringType::MonitorOnly => MonitoringType::MonitorAndOutput,
            MonitoringType::MonitorAndOutput => MonitoringType::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MonitoringType::None => "Monitor Off",
            MonitoringType::MonitorOnly => "Monitor Only (mute output)",
            MonitoringType::MonitorAndOutput => "Monitor and Output",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            MonitoringType::None => "Off",
            MonitoringType::MonitorOnly => "Mon",
            MonitoringType::MonitorAndOutput => "M+O",
        }
    }
}

/// Audio mixer channel matching OBS `VolumeControl` + `OBSAdvAudioCtrl`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioChannel {
    pub id: Uuid,
    pub name: String,
    pub source_kind: SourceKind,
    pub volume_db: f32,
    pub muted: bool,
    pub mono: bool,
    pub balance: f32,
    pub sync_offset_ms: i32,
    pub monitoring: MonitoringType,
    pub tracks: [bool; 6],
    pub active_in_scene: bool,
    pub hidden: bool,
}

impl AudioChannel {
    pub fn new(name: impl Into<String>, source_kind: SourceKind) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            source_kind,
            volume_db: 0.0,
            muted: false,
            mono: false,
            balance: 0.0,
            sync_offset_ms: 0,
            monitoring: MonitoringType::None,
            tracks: [true, true, false, false, false, false],
            active_in_scene: true,
            hidden: false,
        }
    }

    /// Converts dB (-60..0, where <= -60 means -inf) into a normalized [0.0..1.0] fader position.
    pub fn fader_norm(&self) -> f32 {
        if self.volume_db <= -60.0 {
            0.0
        } else {
            ((self.volume_db + 60.0) / 60.0).clamp(0.0, 1.0)
        }
    }

    pub fn set_fader_norm(&mut self, norm: f32) {
        let clamped = norm.clamp(0.0, 1.0);
        if clamped <= 0.005 {
            self.volume_db = -96.0;
        } else {
            self.volume_db = -60.0 + clamped * 60.0;
        }
    }

    pub fn linear_gain(&self) -> f32 {
        if self.muted || self.volume_db <= -60.0 {
            0.0
        } else {
            10.0_f32.powf(self.volume_db / 20.0)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TransitionKind {
    Cut,
    #[default]
    Fade,
    Swipe,
    Slide,
    Stinger,
    FadeToColor,
    LumaWipe,
}

impl TransitionKind {
    pub const ALL: &'static [TransitionKind] = &[
        TransitionKind::Cut,
        TransitionKind::Fade,
        TransitionKind::Swipe,
        TransitionKind::Slide,
        TransitionKind::Stinger,
        TransitionKind::FadeToColor,
        TransitionKind::LumaWipe,
    ];

    pub fn obs_id(self) -> &'static str {
        match self {
            TransitionKind::Cut => "cut_transition",
            TransitionKind::Fade => "fade_transition",
            TransitionKind::Swipe => "swipe_transition",
            TransitionKind::Slide => "slide_transition",
            TransitionKind::Stinger => "obs_stinger_transition",
            TransitionKind::FadeToColor => "fade_to_color_transition",
            TransitionKind::LumaWipe => "luma_wipe_transition",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TransitionKind::Cut => "Cut",
            TransitionKind::Fade => "Fade",
            TransitionKind::Swipe => "Swipe",
            TransitionKind::Slide => "Slide",
            TransitionKind::Stinger => "Stinger",
            TransitionKind::FadeToColor => "Fade to Color",
            TransitionKind::LumaWipe => "Luma Wipe",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransitionItem {
    pub id: Uuid,
    pub name: String,
    pub kind: TransitionKind,
    pub duration_ms: u32,
}

impl TransitionItem {
    pub fn new(name: impl Into<String>, kind: TransitionKind, duration_ms: u32) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            kind,
            duration_ms,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OutputRuntimeState {
    pub streaming: bool,
    pub recording: bool,
    pub record_paused: bool,
    pub replay_buffer: bool,
    pub virtual_cam: bool,
    pub stream_elapsed_sec: u64,
    pub rec_elapsed_sec: u64,
    pub replay_saved_flash: u8,
    pub active_bitrate_kbps: u32,
    pub total_stream_bytes: u64,
    pub total_rec_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub cpu_percent: f32,
    pub memory_mb: f32,
    pub free_disk_gb: f32,
    pub active_fps: f64,
    pub target_fps: f64,
    pub avg_render_time_ms: f64,
    pub missed_frames: u32,
    pub total_render_frames: u32,
    pub skipped_frames: u32,
    pub total_encode_frames: u32,
    pub dropped_frames: u32,
    pub total_net_frames: u32,
    pub bitrate_kbps: u32,
    pub congestion: f32,
    pub fps_history: Vec<f32>,
    pub bitrate_history: Vec<f32>,
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self {
            cpu_percent: 2.1,
            memory_mb: 148.0,
            free_disk_gb: 256.0,
            active_fps: 60.0,
            target_fps: 60.0,
            avg_render_time_ms: 1.4,
            missed_frames: 0,
            total_render_frames: 0,
            skipped_frames: 0,
            total_encode_frames: 0,
            dropped_frames: 0,
            total_net_frames: 0,
            bitrate_kbps: 0,
            congestion: 0.0,
            fps_history: vec![60.0; 32],
            bitrate_history: vec![0.0; 32],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DockVisibility {
    pub scenes: bool,
    pub sources: bool,
    pub audio_mixer: bool,
    pub transitions: bool,
    pub controls: bool,
    pub stats: bool,
    pub context_toolbar: bool,
    pub status_bar: bool,
    pub docks_locked: bool,
    pub mixer_vertical: bool,
    pub scenes_grid_mode: bool,
}

impl Default for DockVisibility {
    fn default() -> Self {
        Self {
            scenes: true,
            sources: true,
            audio_mixer: true,
            transitions: true,
            controls: true,
            stats: false,
            context_toolbar: true,
            status_bar: true,
            docks_locked: false,
            mixer_vertical: false,
            scenes_grid_mode: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PreviewScalingMode {
    #[default]
    ScaleToWindow,
    Canvas1To1,
    Output1To1,
}

impl PreviewScalingMode {
    pub const ALL: &'static [PreviewScalingMode] = &[
        PreviewScalingMode::ScaleToWindow,
        PreviewScalingMode::Canvas1To1,
        PreviewScalingMode::Output1To1,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PreviewScalingMode::ScaleToWindow => "Scale to Window",
            PreviewScalingMode::Canvas1To1 => "Canvas (1:1)",
            PreviewScalingMode::Output1To1 => "Output (1:1)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PreviewSettings {
    pub scaling_mode: PreviewScalingMode,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub locked: bool,
    pub preview_enabled: bool,
    pub studio_mode: bool,
    pub t_bar_position: f32,
    pub show_program_labels: bool,
}

impl Default for PreviewSettings {
    fn default() -> Self {
        Self {
            scaling_mode: PreviewScalingMode::ScaleToWindow,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            locked: false,
            preview_enabled: true,
            studio_mode: false,
            t_bar_position: 0.0,
            show_program_labels: true,
        }
    }
}

/// Complete mutable studio state driving GPUI and synchronized with `libobs`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioState {
    pub active_profile: String,
    pub profiles: Vec<String>,
    pub active_collection: String,
    pub collections: Vec<String>,
    pub settings: ObsSettings,
    pub scenes: Vec<Scene>,
    pub program_scene_id: Uuid,
    pub preview_scene_id: Uuid,
    pub selected_item_id: Option<Uuid>,
    pub copied_transform: Option<Transform>,
    pub audio_channels: Vec<AudioChannel>,
    pub transitions: Vec<TransitionItem>,
    pub active_transition_id: Uuid,
    pub transition_progress: Option<f32>,
    pub fade_to_black: bool,
    pub docks: DockVisibility,
    pub preview: PreviewSettings,
    #[serde(skip)]
    pub outputs: OutputRuntimeState,
    #[serde(skip)]
    pub telemetry: TelemetrySnapshot,
    #[serde(skip)]
    pub status_message: String,
}

impl StudioState {
    pub fn default_studio() -> Self {
        let mut scene_starting = Scene::new("Starting Soon");
        scene_starting.items.push(SceneItem::new(
            "Starting Banner",
            SourceKind::TextGdiPlus,
            Transform {
                pos_x: 240.0,
                pos_y: 420.0,
                width: 1440.0,
                height: 240.0,
                ..Default::default()
            },
        ));
        scene_starting.items.push(SceneItem::new(
            "Studio Backdrop",
            SourceKind::ColorSource,
            Transform {
                pos_x: 0.0,
                pos_y: 0.0,
                width: 1920.0,
                height: 1080.0,
                ..Default::default()
            },
        ));

        let mut scene_live = Scene::new("Live Gameplay");
        let mut cam = SceneItem::new(
            "Facecam (1080p)",
            SourceKind::VideoCaptureDevice,
            Transform {
                pos_x: 1440.0,
                pos_y: 720.0,
                width: 440.0,
                height: 320.0,
                ..Default::default()
            },
        );
        cam.color_tag = SourceColorTag::Cyan;

        let mut overlay = SceneItem::new(
            "Stream Overlay",
            SourceKind::TextGdiPlus,
            Transform {
                pos_x: 40.0,
                pos_y: 36.0,
                width: 620.0,
                height: 92.0,
                ..Default::default()
            },
        );
        overlay.color_tag = SourceColorTag::Purple;

        let mut display = SceneItem::new(
            "Main Display Capture",
            SourceKind::MonitorCapture,
            Transform {
                pos_x: 0.0,
                pos_y: 0.0,
                width: 1920.0,
                height: 1080.0,
                ..Default::default()
            },
        );
        display.color_tag = SourceColorTag::Blue;

        scene_live.items = vec![overlay, cam, display];

        let mut scene_chatting = Scene::new("Just Chatting");
        scene_chatting.items = vec![
            SceneItem::new(
                "Chat Overlay",
                SourceKind::BrowserSource,
                Transform {
                    pos_x: 1320.0,
                    pos_y: 80.0,
                    width: 540.0,
                    height: 920.0,
                    ..Default::default()
                },
            ),
            SceneItem::new(
                "Full Facecam",
                SourceKind::VideoCaptureDevice,
                Transform {
                    pos_x: 60.0,
                    pos_y: 80.0,
                    width: 1220.0,
                    height: 920.0,
                    ..Default::default()
                },
            ),
            SceneItem::new(
                "Studio Gradient",
                SourceKind::ColorSource,
                Transform {
                    pos_x: 0.0,
                    pos_y: 0.0,
                    width: 1920.0,
                    height: 1080.0,
                    ..Default::default()
                },
            ),
        ];

        let mut scene_brb = Scene::new("Be Right Back");
        scene_brb.items = vec![
            SceneItem::new(
                "BRB Loop Video",
                SourceKind::MediaSource,
                Transform {
                    pos_x: 0.0,
                    pos_y: 0.0,
                    width: 1920.0,
                    height: 1080.0,
                    ..Default::default()
                },
            ),
            SceneItem::new(
                "BRB Message",
                SourceKind::TextGdiPlus,
                Transform {
                    pos_x: 320.0,
                    pos_y: 440.0,
                    width: 1280.0,
                    height: 200.0,
                    ..Default::default()
                },
            ),
        ];

        let program_id = scene_live.id;
        let preview_id = scene_chatting.id;
        let selected_item_id = scene_live.items.first().map(|i| i.id);

        let t_cut = TransitionItem::new("Cut", TransitionKind::Cut, 0);
        let t_fade = TransitionItem::new("Fade", TransitionKind::Fade, 300);
        let t_stinger = TransitionItem::new("iXy Stinger", TransitionKind::Stinger, 650);
        let active_transition_id = t_fade.id;

        let mut mic = AudioChannel::new("Mic/Aux", SourceKind::AudioInputCapture);
        mic.volume_db = -3.0;
        let mut desktop = AudioChannel::new("Desktop Audio", SourceKind::AudioOutputCapture);
        desktop.volume_db = -6.0;
        let mut media = AudioChannel::new("Media / Alert Audio", SourceKind::MediaSource);
        media.volume_db = -9.0;

        Self {
            active_profile: "Default (1080p60)".to_string(),
            profiles: vec![
                "Default (1080p60)".to_string(),
                "Low-Latency Twitch 720p60".to_string(),
                "Local Recording 1440p60".to_string(),
            ],
            active_collection: "iXy Broadcast Setup".to_string(),
            collections: vec!["iXy Broadcast Setup".to_string()],
            settings: ObsSettings::default(),
            scenes: vec![scene_starting, scene_live, scene_chatting, scene_brb],
            program_scene_id: program_id,
            preview_scene_id: preview_id,
            selected_item_id,
            copied_transform: None,
            audio_channels: vec![desktop, mic, media],
            transitions: vec![t_cut, t_fade, t_stinger],
            active_transition_id,
            transition_progress: None,
            fade_to_black: false,
            docks: DockVisibility::default(),
            preview: PreviewSettings::default(),
            outputs: OutputRuntimeState::default(),
            telemetry: TelemetrySnapshot::default(),
            status_message: "Ready — iXy Live Studio v2.0.0".to_string(),
        }
    }

    pub fn program_scene(&self) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == self.program_scene_id)
    }

    pub fn program_scene_mut(&mut self) -> Option<&mut Scene> {
        let id = self.program_scene_id;
        self.scenes.iter_mut().find(|s| s.id == id)
    }

    pub fn preview_scene(&self) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == self.preview_scene_id)
    }

    /// Returns the scene currently being edited (Preview in Studio Mode, Program otherwise).
    pub fn editable_scene_id(&self) -> Uuid {
        if self.preview.studio_mode {
            self.preview_scene_id
        } else {
            self.program_scene_id
        }
    }

    pub fn editable_scene(&self) -> Option<&Scene> {
        let id = self.editable_scene_id();
        self.scenes.iter().find(|s| s.id == id)
    }

    pub fn editable_scene_mut(&mut self) -> Option<&mut Scene> {
        let id = self.editable_scene_id();
        self.scenes.iter_mut().find(|s| s.id == id)
    }

    pub fn selected_item(&self) -> Option<&SceneItem> {
        let sel = self.selected_item_id?;
        self.editable_scene()?
            .items
            .iter()
            .find(|item| item.id == sel)
    }

    pub fn selected_item_mut(&mut self) -> Option<&mut SceneItem> {
        let sel = self.selected_item_id?;
        self.editable_scene_mut()?
            .items
            .iter_mut()
            .find(|item| item.id == sel)
    }

    pub fn active_transition(&self) -> Option<&TransitionItem> {
        self.transitions
            .iter()
            .find(|t| t.id == self.active_transition_id)
    }

    pub fn active_transition_mut(&mut self) -> Option<&mut TransitionItem> {
        let id = self.active_transition_id;
        self.transitions.iter_mut().find(|t| t.id == id)
    }

    pub fn select_scene(&mut self, scene_id: Uuid) {
        if self.scenes.iter().any(|s| s.id == scene_id) {
            if self.preview.studio_mode {
                self.preview_scene_id = scene_id;
            } else {
                self.program_scene_id = scene_id;
                self.preview_scene_id = scene_id;
            }
            self.selected_item_id = self
                .editable_scene()
                .and_then(|s| s.items.first().map(|i| i.id));
        }
    }

    pub fn execute_studio_transition(&mut self) {
        self.program_scene_id = self.preview_scene_id;
        self.preview.t_bar_position = 0.0;
        self.transition_progress = Some(0.0);
        self.selected_item_id = self
            .editable_scene()
            .and_then(|s| s.items.first().map(|i| i.id));
    }

    pub fn add_scene(&mut self, name: impl Into<String>) -> Uuid {
        let scene = Scene::new(name);
        let id = scene.id;
        self.scenes.push(scene);
        self.select_scene(id);
        id
    }

    pub fn duplicate_active_scene(&mut self) -> Option<Uuid> {
        let current = self.editable_scene()?.clone();
        let mut dup = Scene::new(format!("{} (Copy)", current.name));
        dup.items = current
            .items
            .into_iter()
            .map(|mut item| {
                item.id = Uuid::new_v4();
                item.source_id = Uuid::new_v4();
                item
            })
            .collect();
        let id = dup.id;
        self.scenes.push(dup);
        self.select_scene(id);
        Some(id)
    }

    pub fn remove_scene(&mut self, scene_id: Uuid) -> bool {
        if self.scenes.len() <= 1 {
            return false;
        }
        let Some(pos) = self.scenes.iter().position(|s| s.id == scene_id) else {
            return false;
        };
        self.scenes.remove(pos);
        let fallback_id = self.scenes[pos.min(self.scenes.len() - 1)].id;
        if self.program_scene_id == scene_id {
            self.program_scene_id = fallback_id;
        }
        if self.preview_scene_id == scene_id {
            self.preview_scene_id = fallback_id;
        }
        self.selected_item_id = self
            .editable_scene()
            .and_then(|s| s.items.first().map(|i| i.id));
        true
    }

    pub fn add_source_to_active_scene(&mut self, name: impl Into<String>, kind: SourceKind) -> Uuid {
        let bw = self.settings.video.base_width as f32;
        let bh = self.settings.video.base_height as f32;
        let transform = match kind {
            SourceKind::MonitorCapture | SourceKind::GameCapture | SourceKind::ColorSource => {
                Transform {
                    pos_x: 0.0,
                    pos_y: 0.0,
                    width: bw,
                    height: bh,
                    ..Default::default()
                }
            }
            SourceKind::TextGdiPlus | SourceKind::TextFreetype2 => Transform {
                pos_x: (bw - 720.0) * 0.5,
                pos_y: (bh - 140.0) * 0.5,
                width: 720.0,
                height: 140.0,
                ..Default::default()
            },
            SourceKind::AudioInputCapture
            | SourceKind::AudioOutputCapture
            | SourceKind::ApplicationAudioCapture => Transform {
                pos_x: 0.0,
                pos_y: 0.0,
                width: 0.0,
                height: 0.0,
                ..Default::default()
            },
            _ => Transform {
                pos_x: (bw - 960.0) * 0.5,
                pos_y: (bh - 540.0) * 0.5,
                width: 960.0,
                height: 540.0,
                ..Default::default()
            },
        };
        let item_name = name.into();
        let item = SceneItem::new(item_name.clone(), kind, transform);
        let id = item.id;
        if let Some(scene) = self.editable_scene_mut() {
            scene.items.insert(0, item);
        }
        if kind.has_audio() {
            self.audio_channels.push(AudioChannel::new(item_name, kind));
        }
        self.selected_item_id = Some(id);
        id
    }

    pub fn remove_item(&mut self, item_id: Uuid) -> bool {
        let Some(scene) = self.editable_scene_mut() else {
            return false;
        };
        let Some(pos) = scene.items.iter().position(|i| i.id == item_id) else {
            return false;
        };
        let removed = scene.items.remove(pos);
        let next_selected = scene
            .items
            .get(pos.min(scene.items.len().saturating_sub(1)))
            .map(|i| i.id);
        if self.selected_item_id == Some(item_id) {
            self.selected_item_id = next_selected;
        }
        if removed.kind.has_audio() {
            self.audio_channels.retain(|c| c.name != removed.name);
        }
        true
    }

    pub fn move_item(&mut self, item_id: Uuid, delta: isize) -> bool {
        let Some(scene) = self.editable_scene_mut() else {
            return false;
        };
        let Some(idx) = scene.items.iter().position(|i| i.id == item_id) else {
            return false;
        };
        let target = idx as isize + delta;
        if target < 0 || target >= scene.items.len() as isize {
            return false;
        }
        scene.items.swap(idx, target as usize);
        true
    }

    pub fn move_scene(&mut self, scene_id: Uuid, delta: isize) -> bool {
        let Some(idx) = self.scenes.iter().position(|s| s.id == scene_id) else {
            return false;
        };
        let target = idx as isize + delta;
        if target < 0 || target >= self.scenes.len() as isize {
            return false;
        }
        self.scenes.swap(idx, target as usize);
        true
    }
}
