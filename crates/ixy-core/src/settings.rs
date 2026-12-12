use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Studio visual theme identifiers mirroring OBS Studio themes plus iXy Obsidian.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemeId {
    #[default]
    IxyObsidian,
    ObsYami,
    ObsDark,
    ObsRachni,
    ObsAcri,
    ObsGrey,
    ObsLight,
}

impl ThemeId {
    pub const ALL: &'static [ThemeId] = &[
        ThemeId::IxyObsidian,
        ThemeId::ObsYami,
        ThemeId::ObsDark,
        ThemeId::ObsRachni,
        ThemeId::ObsAcri,
        ThemeId::ObsGrey,
        ThemeId::ObsLight,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            ThemeId::IxyObsidian => "iXy Obsidian (Default)",
            ThemeId::ObsYami => "OBS Yami",
            ThemeId::ObsDark => "OBS Dark",
            ThemeId::ObsRachni => "OBS Rachni",
            ThemeId::ObsAcri => "OBS Acri",
            ThemeId::ObsGrey => "OBS Grey",
            ThemeId::ObsLight => "OBS Light",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// Multiview layout options matching OBS Studio's Multiview configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MultiviewLayout {
    #[default]
    HorizontalTop8,
    HorizontalBottom8,
    VerticalLeft8,
    VerticalRight8,
    ScenesOnly24,
}

impl MultiviewLayout {
    pub const ALL: &'static [MultiviewLayout] = &[
        MultiviewLayout::HorizontalTop8,
        MultiviewLayout::HorizontalBottom8,
        MultiviewLayout::VerticalLeft8,
        MultiviewLayout::VerticalRight8,
        MultiviewLayout::ScenesOnly24,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MultiviewLayout::HorizontalTop8 => "Horizontal, Top (8 Scenes)",
            MultiviewLayout::HorizontalBottom8 => "Horizontal, Bottom (8 Scenes)",
            MultiviewLayout::VerticalLeft8 => "Vertical, Left (8 Scenes)",
            MultiviewLayout::VerticalRight8 => "Vertical, Right (8 Scenes)",
            MultiviewLayout::ScenesOnly24 => "Scenes Only (24 Scenes)",
        }
    }
}

/// General settings section (Section 1 of 8 in OBS Basic Settings).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub language: String,
    pub theme: ThemeId,
    pub confirm_start_stream: bool,
    pub confirm_stop_stream: bool,
    pub confirm_stop_record: bool,
    pub auto_record_when_streaming: bool,
    pub keep_recording_when_stream_stops: bool,
    pub replay_buffer_auto_start: bool,
    pub source_snapping: bool,
    pub snap_sensitivity: f32,
    pub screen_snap: bool,
    pub source_snap: bool,
    pub center_snap: bool,
    pub show_safe_areas: bool,
    pub show_grid: bool,
    pub system_tray_enabled: bool,
    pub minimize_to_tray: bool,
    pub studio_mode_portrait_layout: bool,
    pub studio_mode_show_labels: bool,
    pub multiview_layout: MultiviewLayout,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            language: "English (US)".to_string(),
            theme: ThemeId::IxyObsidian,
            confirm_start_stream: false,
            confirm_stop_stream: true,
            confirm_stop_record: false,
            auto_record_when_streaming: false,
            keep_recording_when_stream_stops: true,
            replay_buffer_auto_start: false,
            source_snapping: true,
            snap_sensitivity: 10.0,
            screen_snap: true,
            source_snap: true,
            center_snap: true,
            show_safe_areas: false,
            show_grid: false,
            system_tray_enabled: true,
            minimize_to_tray: false,
            studio_mode_portrait_layout: false,
            studio_mode_show_labels: true,
            multiview_layout: MultiviewLayout::HorizontalTop8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StreamService {
    #[default]
    Twitch,
    YouTubeRtmps,
    YouTubeHls,
    Kick,
    FacebookLive,
    Restream,
    CustomRtmp,
    CustomSrt,
    CustomWhip,
}

impl StreamService {
    pub const ALL: &'static [StreamService] = &[
        StreamService::Twitch,
        StreamService::YouTubeRtmps,
        StreamService::YouTubeHls,
        StreamService::Kick,
        StreamService::FacebookLive,
        StreamService::Restream,
        StreamService::CustomRtmp,
        StreamService::CustomSrt,
        StreamService::CustomWhip,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StreamService::Twitch => "Twitch",
            StreamService::YouTubeRtmps => "YouTube - RTMPS",
            StreamService::YouTubeHls => "YouTube - HLS",
            StreamService::Kick => "Kick",
            StreamService::FacebookLive => "Facebook Live",
            StreamService::Restream => "Restream.io",
            StreamService::CustomRtmp => "Custom RTMP / RTMPS",
            StreamService::CustomSrt => "Custom SRT",
            StreamService::CustomWhip => "Custom WHIP (WebRTC)",
        }
    }

    pub fn default_ingest_url(self) -> &'static str {
        match self {
            StreamService::Twitch => "rtmp://live.twitch.tv/app",
            StreamService::YouTubeRtmps => "rtmps://a.rtmps.youtube.com/live2",
            StreamService::YouTubeHls => "https://a.upload.youtube.com/http_upload_hls",
            StreamService::Kick => "rtmps://fa723fc1b171.global-contribute.live-video.net/app",
            StreamService::FacebookLive => "rtmps://live-api-s.facebook.com:443/rtmp/",
            StreamService::Restream => "rtmp://live.restream.io/live",
            StreamService::CustomRtmp => "rtmp://127.0.0.1:1935/live",
            StreamService::CustomSrt => "srt://127.0.0.1:9000",
            StreamService::CustomWhip => "https://127.0.0.1:8080/whip",
        }
    }
}

/// Stream settings section (Section 2 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamSettings {
    pub service: StreamService,
    pub server_url: String,
    pub stream_key: String,
    pub use_auth: bool,
    pub username: String,
    pub password: String,
    pub ignore_service_bitrate_limits: bool,
    pub enhanced_broadcasting: bool,
}

impl Default for StreamSettings {
    fn default() -> Self {
        Self {
            service: StreamService::Twitch,
            server_url: StreamService::Twitch.default_ingest_url().to_string(),
            stream_key: String::new(),
            use_auth: false,
            username: String::new(),
            password: String::new(),
            ignore_service_bitrate_limits: false,
            enhanced_broadcasting: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum OutputMode {
    #[default]
    Simple,
    Advanced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EncoderKind {
    #[default]
    NvencH264,
    NvencHevc,
    NvencAv1,
    X264,
    QsvH264,
    AmfH264,
}

impl EncoderKind {
    pub const ALL: &'static [EncoderKind] = &[
        EncoderKind::NvencH264,
        EncoderKind::NvencHevc,
        EncoderKind::NvencAv1,
        EncoderKind::X264,
        EncoderKind::QsvH264,
        EncoderKind::AmfH264,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EncoderKind::NvencH264 => "Hardware (NVENC, H.264)",
            EncoderKind::NvencHevc => "Hardware (NVENC, HEVC)",
            EncoderKind::NvencAv1 => "Hardware (NVENC, AV1)",
            EncoderKind::X264 => "Software (x264)",
            EncoderKind::QsvH264 => "Hardware (QSV, H.264)",
            EncoderKind::AmfH264 => "Hardware (AMD AMF, H.264)",
        }
    }

    pub fn obs_id(self) -> &'static str {
        match self {
            EncoderKind::NvencH264 => "jim_nvenc",
            EncoderKind::NvencHevc => "jim_hevc_nvenc",
            EncoderKind::NvencAv1 => "jim_av1_nvenc",
            EncoderKind::X264 => "obs_x264",
            EncoderKind::QsvH264 => "obs_qsv11_v2",
            EncoderKind::AmfH264 => "h264_texture_amf",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RecordingQuality {
    SameAsStream,
    #[default]
    High,
    Indistinguishable,
    Lossless,
}

impl RecordingQuality {
    pub const ALL: &'static [RecordingQuality] = &[
        RecordingQuality::SameAsStream,
        RecordingQuality::High,
        RecordingQuality::Indistinguishable,
        RecordingQuality::Lossless,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RecordingQuality::SameAsStream => "Same as stream",
            RecordingQuality::High => "High Quality, Medium File Size",
            RecordingQuality::Indistinguishable => "Indistinguishable Quality, Large File Size",
            RecordingQuality::Lossless => "Lossless Quality, Tremendously Large File Size",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RecordingFormat {
    #[default]
    Mkv,
    Mp4,
    FragmentedMp4,
    HybridMp4,
    Flv,
    Ts,
}

impl RecordingFormat {
    pub const ALL: &'static [RecordingFormat] = &[
        RecordingFormat::Mkv,
        RecordingFormat::Mp4,
        RecordingFormat::FragmentedMp4,
        RecordingFormat::HybridMp4,
        RecordingFormat::Flv,
        RecordingFormat::Ts,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RecordingFormat::Mkv => "Matroska Video (.mkv)",
            RecordingFormat::Mp4 => "MPEG-4 (.mp4)",
            RecordingFormat::FragmentedMp4 => "Fragmented MP4 (.mp4)",
            RecordingFormat::HybridMp4 => "Hybrid MP4 (.mp4)",
            RecordingFormat::Flv => "Flash Video (.flv)",
            RecordingFormat::Ts => "MPEG-TS (.ts)",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            RecordingFormat::Mkv => "mkv",
            RecordingFormat::Mp4 | RecordingFormat::FragmentedMp4 | RecordingFormat::HybridMp4 => {
                "mp4"
            }
            RecordingFormat::Flv => "flv",
            RecordingFormat::Ts => "ts",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RateControl {
    #[default]
    Cbr,
    Vbr,
    Cqp,
    Crf,
}

impl RateControl {
    pub const ALL: &'static [RateControl] = &[
        RateControl::Cbr,
        RateControl::Vbr,
        RateControl::Cqp,
        RateControl::Crf,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RateControl::Cbr => "CBR",
            RateControl::Vbr => "VBR",
            RateControl::Cqp => "CQP",
            RateControl::Crf => "CRF",
        }
    }
}

/// Output settings section (Section 3 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputSettings {
    pub mode: OutputMode,
    pub simple_video_bitrate_kbps: u32,
    pub simple_audio_bitrate_kbps: u32,
    pub simple_video_encoder: EncoderKind,
    pub simple_recording_path: String,
    pub simple_recording_quality: RecordingQuality,
    pub simple_recording_format: RecordingFormat,
    pub adv_rate_control: RateControl,
    pub adv_keyframe_interval_sec: u32,
    pub adv_preset: String,
    pub adv_tuning: String,
    pub adv_multipass: String,
    pub adv_profile: String,
    pub adv_lookahead: bool,
    pub adv_psycho_visual_tuning: bool,
    pub adv_b_frames: u32,
    pub replay_buffer_enabled: bool,
    pub replay_buffer_seconds: u32,
    pub replay_buffer_max_mem_mb: u32,
}

impl Default for OutputSettings {
    fn default() -> Self {
        let rec_dir = dirs::video_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("C:\\Users\\Public\\Videos"))
            .to_string_lossy()
            .into_owned();
        Self {
            mode: OutputMode::Simple,
            simple_video_bitrate_kbps: 6000,
            simple_audio_bitrate_kbps: 160,
            simple_video_encoder: EncoderKind::NvencH264,
            simple_recording_path: rec_dir,
            simple_recording_quality: RecordingQuality::High,
            simple_recording_format: RecordingFormat::Mkv,
            adv_rate_control: RateControl::Cbr,
            adv_keyframe_interval_sec: 2,
            adv_preset: "P5: Slow (Good Quality)".to_string(),
            adv_tuning: "High Quality".to_string(),
            adv_multipass: "Two Passes (Quarter Resolution)".to_string(),
            adv_profile: "high".to_string(),
            adv_lookahead: false,
            adv_psycho_visual_tuning: true,
            adv_b_frames: 2,
            replay_buffer_enabled: true,
            replay_buffer_seconds: 20,
            replay_buffer_max_mem_mb: 512,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AudioSampleRate {
    Hz44100,
    #[default]
    Hz48000,
}

impl AudioSampleRate {
    pub fn hz(self) -> u32 {
        match self {
            AudioSampleRate::Hz44100 => 44100,
            AudioSampleRate::Hz48000 => 48000,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AudioSampleRate::Hz44100 => "44.1 kHz",
            AudioSampleRate::Hz48000 => "48 kHz",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SpeakerChannels {
    Mono,
    #[default]
    Stereo,
    Ch21,
    Ch40,
    Ch41,
    Ch51,
    Ch71,
}

impl SpeakerChannels {
    pub const ALL: &'static [SpeakerChannels] = &[
        SpeakerChannels::Mono,
        SpeakerChannels::Stereo,
        SpeakerChannels::Ch21,
        SpeakerChannels::Ch40,
        SpeakerChannels::Ch41,
        SpeakerChannels::Ch51,
        SpeakerChannels::Ch71,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SpeakerChannels::Mono => "Mono",
            SpeakerChannels::Stereo => "Stereo",
            SpeakerChannels::Ch21 => "2.1",
            SpeakerChannels::Ch40 => "4.0",
            SpeakerChannels::Ch41 => "4.1",
            SpeakerChannels::Ch51 => "5.1",
            SpeakerChannels::Ch71 => "7.1",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MeterDecayRate {
    #[default]
    Fast,
    Medium,
    Slow,
}

impl MeterDecayRate {
    pub const ALL: &'static [MeterDecayRate] =
        &[MeterDecayRate::Fast, MeterDecayRate::Medium, MeterDecayRate::Slow];

    pub fn label(self) -> &'static str {
        match self {
            MeterDecayRate::Fast => "Fast (23.53 dB/s)",
            MeterDecayRate::Medium => "Medium (Type I PPM, 11.76 dB/s)",
            MeterDecayRate::Slow => "Slow (Type II PPM, 5.88 dB/s)",
        }
    }

    pub fn db_per_sec(self) -> f32 {
        match self {
            MeterDecayRate::Fast => 23.53,
            MeterDecayRate::Medium => 11.76,
            MeterDecayRate::Slow => 5.88,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PeakMeterType {
    #[default]
    SamplePeak,
    TruePeak,
}

impl PeakMeterType {
    pub fn label(self) -> &'static str {
        match self {
            PeakMeterType::SamplePeak => "Sample Peak",
            PeakMeterType::TruePeak => "True Peak (higher CPU usage)",
        }
    }
}

/// Audio settings section (Section 4 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    pub sample_rate: AudioSampleRate,
    pub channels: SpeakerChannels,
    pub desktop_audio_1: String,
    pub desktop_audio_2: String,
    pub mic_aux_1: String,
    pub mic_aux_2: String,
    pub mic_aux_3: String,
    pub mic_aux_4: String,
    pub meter_decay_rate: MeterDecayRate,
    pub peak_meter_type: PeakMeterType,
    pub monitoring_device: String,
    pub disable_windows_ducking: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            sample_rate: AudioSampleRate::Hz48000,
            channels: SpeakerChannels::Stereo,
            desktop_audio_1: "Default".to_string(),
            desktop_audio_2: "Disabled".to_string(),
            mic_aux_1: "Default".to_string(),
            mic_aux_2: "Disabled".to_string(),
            mic_aux_3: "Disabled".to_string(),
            mic_aux_4: "Disabled".to_string(),
            meter_decay_rate: MeterDecayRate::Fast,
            peak_meter_type: PeakMeterType::SamplePeak,
            monitoring_device: "Default".to_string(),
            disable_windows_ducking: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DownscaleFilter {
    Bilinear,
    Area,
    #[default]
    Bicubic,
    Lanczos,
}

impl DownscaleFilter {
    pub const ALL: &'static [DownscaleFilter] = &[
        DownscaleFilter::Bilinear,
        DownscaleFilter::Area,
        DownscaleFilter::Bicubic,
        DownscaleFilter::Lanczos,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DownscaleFilter::Bilinear => "Bilinear (Fastest, but blurry if scaling)",
            DownscaleFilter::Area => "Area (Weighted sum, 4/6/9 samples)",
            DownscaleFilter::Bicubic => "Bicubic (Sharpened scaling, 16 samples)",
            DownscaleFilter::Lanczos => "Lanczos (Sharpened scaling, 36 samples)",
        }
    }
}

/// Video settings section (Section 5 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoSettings {
    pub base_width: u32,
    pub base_height: u32,
    pub output_width: u32,
    pub output_height: u32,
    pub downscale_filter: DownscaleFilter,
    pub fps_num: u32,
    pub fps_den: u32,
}

impl VideoSettings {
    pub fn fps_f64(&self) -> f64 {
        if self.fps_den == 0 {
            60.0
        } else {
            self.fps_num as f64 / self.fps_den as f64
        }
    }
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            base_width: 1920,
            base_height: 1080,
            output_width: 1920,
            output_height: 1080,
            downscale_filter: DownscaleFilter::Bicubic,
            fps_num: 60,
            fps_den: 1,
        }
    }
}

/// Hotkeys settings section (Section 6 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeySettings {
    pub bindings: BTreeMap<String, Vec<String>>,
}

impl Default for HotkeySettings {
    fn default() -> Self {
        let mut bindings = BTreeMap::new();
        for (action, keys) in [
            ("Start Streaming", vec!["Ctrl+Shift+S"]),
            ("Stop Streaming", vec!["Ctrl+Shift+S"]),
            ("Start Recording", vec!["Ctrl+Shift+R"]),
            ("Stop Recording", vec!["Ctrl+Shift+R"]),
            ("Pause Recording", vec!["Ctrl+Shift+P"]),
            ("Unpause Recording", vec!["Ctrl+Shift+P"]),
            ("Start Replay Buffer", vec![]),
            ("Stop Replay Buffer", vec![]),
            ("Save Replay", vec!["F9"]),
            ("Start Virtual Camera", vec![]),
            ("Stop Virtual Camera", vec![]),
            ("Toggle Studio Mode", vec!["Ctrl+T"]),
            ("Transition (Studio Mode)", vec!["Space"]),
            ("Mute/Unmute Desktop Audio", vec!["Ctrl+M"]),
            ("Mute/Unmute Mic/Aux", vec!["Ctrl+Shift+M"]),
            ("Switch to Scene 1", vec!["F1"]),
            ("Switch to Scene 2", vec!["F2"]),
            ("Switch to Scene 3", vec!["F3"]),
            ("Switch to Scene 4", vec!["F4"]),
            ("Switch to Scene 5", vec!["F5"]),
        ] {
            bindings.insert(
                action.to_string(),
                keys.into_iter().map(str::to_string).collect(),
            );
        }
        Self { bindings }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AccessibilityPreset {
    #[default]
    Default,
    ColorblindDeuteranopia,
    HighContrast,
}

impl AccessibilityPreset {
    pub const ALL: &'static [AccessibilityPreset] = &[
        AccessibilityPreset::Default,
        AccessibilityPreset::ColorblindDeuteranopia,
        AccessibilityPreset::HighContrast,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AccessibilityPreset::Default => "Default",
            AccessibilityPreset::ColorblindDeuteranopia => "Colorblind (Deuteranopia)",
            AccessibilityPreset::HighContrast => "High Contrast",
        }
    }
}

/// Accessibility settings section (Section 7 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AccessibilitySettings {
    pub custom_colors_enabled: bool,
    pub selection_color: u32,
    pub crop_color: u32,
    pub hover_color: u32,
    pub preset: AccessibilityPreset,
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            custom_colors_enabled: false,
            selection_color: 0xFF0000,
            crop_color: 0x00FF00,
            hover_color: 0x3A86FF,
            preset: AccessibilityPreset::Default,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProcessPriority {
    High,
    AboveNormal,
    #[default]
    Normal,
    BelowNormal,
    Idle,
}

impl ProcessPriority {
    pub const ALL: &'static [ProcessPriority] = &[
        ProcessPriority::High,
        ProcessPriority::AboveNormal,
        ProcessPriority::Normal,
        ProcessPriority::BelowNormal,
        ProcessPriority::Idle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProcessPriority::High => "High",
            ProcessPriority::AboveNormal => "Above Normal",
            ProcessPriority::Normal => "Normal",
            ProcessPriority::BelowNormal => "Below Normal",
            ProcessPriority::Idle => "Idle",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RendererKind {
    #[default]
    Direct3D11,
    OpenGL,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorFormat {
    #[default]
    Nv12,
    I420,
    I444,
    Bgra,
    P010,
}

impl ColorFormat {
    pub const ALL: &'static [ColorFormat] = &[
        ColorFormat::Nv12,
        ColorFormat::I420,
        ColorFormat::I444,
        ColorFormat::Bgra,
        ColorFormat::P010,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ColorFormat::Nv12 => "NV12 (8-bit, 4:2:0, 2 planes)",
            ColorFormat::I420 => "I420 (8-bit, 4:2:0, 3 planes)",
            ColorFormat::I444 => "I444 (8-bit, 4:4:4, 3 planes)",
            ColorFormat::Bgra => "BGRA (8-bit)",
            ColorFormat::P010 => "P010 (10-bit, 4:2:0, 2 planes)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorSpace {
    #[default]
    Rec709,
    Rec601,
    Srgb,
    Rec2100Pq,
    Rec2100Hlg,
}

impl ColorSpace {
    pub const ALL: &'static [ColorSpace] = &[
        ColorSpace::Rec709,
        ColorSpace::Rec601,
        ColorSpace::Srgb,
        ColorSpace::Rec2100Pq,
        ColorSpace::Rec2100Hlg,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ColorSpace::Rec709 => "Rec. 709",
            ColorSpace::Rec601 => "Rec. 601",
            ColorSpace::Srgb => "sRGB",
            ColorSpace::Rec2100Pq => "Rec. 2100 (PQ)",
            ColorSpace::Rec2100Hlg => "Rec. 2100 (HLG)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ColorRange {
    #[default]
    Partial,
    Full,
}

impl ColorRange {
    pub fn label(self) -> &'static str {
        match self {
            ColorRange::Partial => "Limited",
            ColorRange::Full => "Full",
        }
    }
}

/// Advanced settings section (Section 8 of 8).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AdvancedSettings {
    pub process_priority: ProcessPriority,
    pub renderer: RendererKind,
    pub color_format: ColorFormat,
    pub color_space: ColorSpace,
    pub color_range: ColorRange,
    pub sdr_white_level_nits: u32,
    pub hdr_nominal_peak_nits: u32,
    pub filename_formatting: String,
    pub overwrite_if_exists: bool,
    pub auto_remux_to_mp4: bool,
    pub stream_delay_enabled: bool,
    pub stream_delay_sec: u32,
    pub auto_reconnect_enabled: bool,
    pub auto_reconnect_retry_sec: u32,
    pub auto_reconnect_max_retries: u32,
    pub network_bind_ip: String,
    pub dynamic_bitrate: bool,
    pub new_network_code: bool,
    pub low_latency_mode: bool,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            process_priority: ProcessPriority::Normal,
            renderer: RendererKind::Direct3D11,
            color_format: ColorFormat::Nv12,
            color_space: ColorSpace::Rec709,
            color_range: ColorRange::Partial,
            sdr_white_level_nits: 300,
            hdr_nominal_peak_nits: 1000,
            filename_formatting: "%CCYY-%MM-%DD %hh-%mm-%ss".to_string(),
            overwrite_if_exists: false,
            auto_remux_to_mp4: false,
            stream_delay_enabled: false,
            stream_delay_sec: 20,
            auto_reconnect_enabled: true,
            auto_reconnect_retry_sec: 2,
            auto_reconnect_max_retries: 25,
            network_bind_ip: "Default".to_string(),
            dynamic_bitrate: true,
            new_network_code: true,
            low_latency_mode: false,
        }
    }
}

/// Complete 8-section OBS Studio configuration tree.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ObsSettings {
    pub general: GeneralSettings,
    pub stream: StreamSettings,
    pub output: OutputSettings,
    pub audio: AudioSettings,
    pub video: VideoSettings,
    pub hotkeys: HotkeySettings,
    pub accessibility: AccessibilitySettings,
    pub advanced: AdvancedSettings,
}
