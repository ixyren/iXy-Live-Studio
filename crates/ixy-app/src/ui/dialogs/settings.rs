use crate::app::{ActiveModal, SettingsTab, StudioApp};
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px, rgb, rgba,
};
use ixy_core::{
    AccessibilityPreset, AudioSampleRate, ColorFormat, ColorRange, ColorSpace, DownscaleFilter,
    EncoderKind, MeterDecayRate, MultiviewLayout, OutputMode, PeakMeterType, ProcessPriority,
    RateControl, RecordingFormat, RecordingQuality, RendererKind, SpeakerChannels, StreamService,
    ThemeId,
};
use ixy_theme::{
    ButtonVariant, icon_button, labeled_row, modal_backdrop, section_heading, studio_button,
    toggle_switch,
};

pub fn render(app: &StudioApp, tab: SettingsTab, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;

    let mut sidebar = div()
        .w(px(176.0))
        .h_full()
        .p_2()
        .bg(theme.bg_dock_header)
        .border_r_1()
        .border_color(theme.border)
        .flex()
        .flex_col()
        .gap_1();

    for (idx, &t) in SettingsTab::ALL.iter().enumerate() {
        let active = t == tab;
        let hover = theme.bg_hover;
        sidebar = sidebar.child(
            div()
                .id(("set-tab", idx))
                .w_full()
                .h(px(30.0))
                .px_2p5()
                .rounded(px(5.0))
                .bg(if active {
                    theme.accent_subtle
                } else {
                    rgba(0x00000000)
                })
                .border_1()
                .border_color(if active {
                    theme.accent
                } else {
                    rgba(0x00000000)
                })
                .flex()
                .items_center()
                .text_xs()
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if active {
                    theme.text_primary
                } else {
                    theme.text_secondary
                })
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.modal = ActiveModal::Settings(t);
                    cx.notify();
                }))
                .child(t.label()),
        );
    }

    let tab_body: AnyElement = match tab {
        SettingsTab::General => render_general(app, cx),
        SettingsTab::Stream => render_stream(app, cx),
        SettingsTab::Output => render_output(app, cx),
        SettingsTab::Audio => render_audio(app, cx),
        SettingsTab::Video => render_video(app, cx),
        SettingsTab::Hotkeys => render_hotkeys(app, cx),
        SettingsTab::Accessibility => render_accessibility(app, cx),
        SettingsTab::Advanced => render_advanced(app, cx),
    };

    let body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .child(sidebar)
        .child(
            div()
                .id("settings-content-scroll")
                .flex_1()
                .min_h_0()
                .p_4()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_3()
                .child(tab_body),
        )
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap_2()
        .child(studio_button(
            "settings-ok",
            "OK",
            ButtonVariant::Primary,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.apply_settings_draft();
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        ))
        .child(studio_button(
            "settings-apply",
            "Apply",
            ButtonVariant::Secondary,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.apply_settings_draft();
                cx.notify();
            }),
        ))
        .child(studio_button(
            "settings-cancel",
            "Cancel",
            ButtonVariant::Ghost,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        ))
        .into_any_element();

    modal_backdrop(
        "modal-settings",
        format!("Settings — {}", tab.label()),
        880.0,
        580.0,
        body,
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}

fn render_general(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let g = &app.settings_draft.general;
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("General & Appearance", &theme))
        .child(labeled_row(
            "Theme",
            studio_button(
                "set-gen-theme",
                g.theme.display_name(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = ThemeId::ALL;
                    let idx = all
                        .iter()
                        .position(|&t| t == this.settings_draft.general.theme)
                        .unwrap_or(0);
                    this.settings_draft.general.theme = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Language",
            studio_button(
                "set-gen-lang",
                g.language.clone(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.general.language =
                        if this.settings_draft.general.language.starts_with("English") {
                            "Español".to_string()
                        } else {
                            "English (US)".to_string()
                        };
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(section_heading("Output Confirmations & Automation", &theme))
        .child(labeled_row(
            "Show confirmation dialog when starting streams",
            toggle_switch(
                "set-gen-cs1",
                g.confirm_start_stream,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.general.confirm_start_stream =
                        !this.settings_draft.general.confirm_start_stream;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Show confirmation dialog when stopping streams",
            toggle_switch(
                "set-gen-cs2",
                g.confirm_stop_stream,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.general.confirm_stop_stream =
                        !this.settings_draft.general.confirm_stop_stream;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Automatically record when streaming",
            toggle_switch(
                "set-gen-autorec",
                g.auto_record_when_streaming,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.general.auto_record_when_streaming =
                        !this.settings_draft.general.auto_record_when_streaming;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(section_heading("Source Alignment Snapping & Multiview", &theme))
        .child(labeled_row(
            "Enable Source Snapping",
            toggle_switch(
                "set-gen-snap",
                g.source_snapping,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.general.source_snapping =
                        !this.settings_draft.general.source_snapping;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Multiview Layout",
            studio_button(
                "set-gen-mv",
                g.multiview_layout.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = MultiviewLayout::ALL;
                    let idx = all
                        .iter()
                        .position(|&m| m == this.settings_draft.general.multiview_layout)
                        .unwrap_or(0);
                    this.settings_draft.general.multiview_layout = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .into_any_element()
}

fn render_stream(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let s = &app.settings_draft.stream;
    let key_display = if s.stream_key.is_empty() {
        "(not configured — click Use Demo Key)".to_string()
    } else if app.show_stream_key {
        s.stream_key.clone()
    } else {
        "••••••••••••••••••••••••".to_string()
    };

    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("Streaming Service", &theme))
        .child(labeled_row(
            "Service",
            studio_button(
                "set-str-svc",
                s.service.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = StreamService::ALL;
                    let idx = all
                        .iter()
                        .position(|&sv| sv == this.settings_draft.stream.service)
                        .unwrap_or(0);
                    let next = all[(idx + 1) % all.len()];
                    this.settings_draft.stream.service = next;
                    this.settings_draft.stream.server_url = next.default_ingest_url().to_string();
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Server",
            div()
                .px_2p5()
                .py_1()
                .rounded(px(4.0))
                .bg(theme.bg_input)
                .border_1()
                .border_color(theme.border)
                .text_xs()
                .text_color(theme.text_primary)
                .child(s.server_url.clone())
                .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Stream Key",
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(
                    div()
                        .px_2p5()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.bg_input)
                        .border_1()
                        .border_color(theme.border)
                        .text_xs()
                        .child(key_display),
                )
                .child(studio_button(
                    "set-str-show",
                    if app.show_stream_key { "Hide" } else { "Show" },
                    ButtonVariant::Secondary,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.show_stream_key = !this.show_stream_key;
                        cx.notify();
                    }),
                ))
                .child(studio_button(
                    "set-str-demo",
                    "Use Demo Key",
                    ButtonVariant::Ghost,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.settings_draft.stream.stream_key =
                            "live_ixy_studio_demo_key_2026".to_string();
                        cx.notify();
                    }),
                ))
                .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Ignore streaming service setting recommendations",
            toggle_switch(
                "set-str-ign",
                s.ignore_service_bitrate_limits,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.stream.ignore_service_bitrate_limits =
                        !this.settings_draft.stream.ignore_service_bitrate_limits;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Multitrack Video (Enhanced Broadcasting)",
            toggle_switch(
                "set-str-enh",
                s.enhanced_broadcasting,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.stream.enhanced_broadcasting =
                        !this.settings_draft.stream.enhanced_broadcasting;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .into_any_element()
}

fn render_output(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let o = &app.settings_draft.output;
    let mode_lbl = match o.mode {
        OutputMode::Simple => "Simple",
        OutputMode::Advanced => "Advanced",
    };

    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("Output Mode", &theme))
        .child(labeled_row(
            "Output Mode",
            studio_button(
                "set-out-mode",
                mode_lbl,
                ButtonVariant::Primary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.output.mode = match this.settings_draft.output.mode {
                        OutputMode::Simple => OutputMode::Advanced,
                        OutputMode::Advanced => OutputMode::Simple,
                    };
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(section_heading("Streaming Encoder & Bitrate", &theme))
        .child(labeled_row(
            "Video Encoder",
            studio_button(
                "set-out-enc",
                o.simple_video_encoder.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = EncoderKind::ALL;
                    let idx = all
                        .iter()
                        .position(|&e| e == this.settings_draft.output.simple_video_encoder)
                        .unwrap_or(0);
                    this.settings_draft.output.simple_video_encoder = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Video Bitrate (kbps)",
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(icon_button(
                    "set-out-vbr-dec",
                    "−",
                    false,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.settings_draft.output.simple_video_bitrate_kbps =
                            this.settings_draft.output.simple_video_bitrate_kbps.saturating_sub(500).max(1000);
                        cx.notify();
                    }),
                ))
                .child(div().w(px(72.0)).text_xs().text_center().child(format!(
                    "{} kbps",
                    o.simple_video_bitrate_kbps
                )))
                .child(icon_button(
                    "set-out-vbr-inc",
                    "+",
                    false,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.settings_draft.output.simple_video_bitrate_kbps =
                            (this.settings_draft.output.simple_video_bitrate_kbps + 500).min(50000);
                        cx.notify();
                    }),
                ))
                .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Rate Control (Advanced)",
            studio_button(
                "set-out-rc",
                o.adv_rate_control.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = RateControl::ALL;
                    let idx = all
                        .iter()
                        .position(|&r| r == this.settings_draft.output.adv_rate_control)
                        .unwrap_or(0);
                    this.settings_draft.output.adv_rate_control = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(section_heading("Recording & Replay Buffer", &theme))
        .child(labeled_row(
            "Recording Quality",
            studio_button(
                "set-out-rqual",
                o.simple_recording_quality.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = RecordingQuality::ALL;
                    let idx = all
                        .iter()
                        .position(|&q| q == this.settings_draft.output.simple_recording_quality)
                        .unwrap_or(0);
                    this.settings_draft.output.simple_recording_quality = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Recording Format",
            studio_button(
                "set-out-rfmt",
                o.simple_recording_format.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = RecordingFormat::ALL;
                    let idx = all
                        .iter()
                        .position(|&f| f == this.settings_draft.output.simple_recording_format)
                        .unwrap_or(0);
                    this.settings_draft.output.simple_recording_format = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Enable Replay Buffer",
            toggle_switch(
                "set-out-rpl",
                o.replay_buffer_enabled,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.output.replay_buffer_enabled =
                        !this.settings_draft.output.replay_buffer_enabled;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .into_any_element()
}

fn render_audio(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let a = &app.settings_draft.audio;
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("General Audio", &theme))
        .child(labeled_row(
            "Sample Rate",
            studio_button(
                "set-aud-sr",
                a.sample_rate.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.audio.sample_rate =
                        match this.settings_draft.audio.sample_rate {
                            AudioSampleRate::Hz44100 => AudioSampleRate::Hz48000,
                            AudioSampleRate::Hz48000 => AudioSampleRate::Hz44100,
                        };
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Channels",
            studio_button(
                "set-aud-ch",
                a.channels.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = SpeakerChannels::ALL;
                    let idx = all
                        .iter()
                        .position(|&c| c == this.settings_draft.audio.channels)
                        .unwrap_or(0);
                    this.settings_draft.audio.channels = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(section_heading("Meters & Global Devices", &theme))
        .child(labeled_row(
            "Meter Decay Rate",
            studio_button(
                "set-aud-dec",
                a.meter_decay_rate.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = MeterDecayRate::ALL;
                    let idx = all
                        .iter()
                        .position(|&m| m == this.settings_draft.audio.meter_decay_rate)
                        .unwrap_or(0);
                    this.settings_draft.audio.meter_decay_rate = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Peak Meter Type",
            studio_button(
                "set-aud-pk",
                a.peak_meter_type.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.audio.peak_meter_type =
                        match this.settings_draft.audio.peak_meter_type {
                            PeakMeterType::SamplePeak => PeakMeterType::TruePeak,
                            PeakMeterType::TruePeak => PeakMeterType::SamplePeak,
                        };
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Disable Windows audio ducking",
            toggle_switch(
                "set-aud-duck",
                a.disable_windows_ducking,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.audio.disable_windows_ducking =
                        !this.settings_draft.audio.disable_windows_ducking;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .into_any_element()
}

fn render_video(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let v = &app.settings_draft.video;
    let res_presets = [(1920, 1080), (2560, 1440), (3840, 2160), (1280, 720)];
    let fps_presets = [30u32, 60, 120];

    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("Video Canvas & Output Resolution", &theme))
        .child(labeled_row(
            "Base (Canvas) Resolution",
            studio_button(
                "set-vid-base",
                format!("{}x{}", v.base_width, v.base_height),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    let cur = (
                        this.settings_draft.video.base_width,
                        this.settings_draft.video.base_height,
                    );
                    let idx = res_presets.iter().position(|&r| r == cur).unwrap_or(0);
                    let next = res_presets[(idx + 1) % res_presets.len()];
                    this.settings_draft.video.base_width = next.0;
                    this.settings_draft.video.base_height = next.1;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Output (Scaled) Resolution",
            studio_button(
                "set-vid-out",
                format!("{}x{}", v.output_width, v.output_height),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    let cur = (
                        this.settings_draft.video.output_width,
                        this.settings_draft.video.output_height,
                    );
                    let idx = res_presets.iter().position(|&r| r == cur).unwrap_or(0);
                    let next = res_presets[(idx + 1) % res_presets.len()];
                    this.settings_draft.video.output_width = next.0;
                    this.settings_draft.video.output_height = next.1;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Downscale Filter",
            studio_button(
                "set-vid-flt",
                v.downscale_filter.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = DownscaleFilter::ALL;
                    let idx = all
                        .iter()
                        .position(|&f| f == this.settings_draft.video.downscale_filter)
                        .unwrap_or(0);
                    this.settings_draft.video.downscale_filter = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Common FPS Values",
            studio_button(
                "set-vid-fps",
                format!("{} fps", v.fps_num),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    let cur = this.settings_draft.video.fps_num;
                    let idx = fps_presets.iter().position(|&f| f == cur).unwrap_or(0);
                    this.settings_draft.video.fps_num = fps_presets[(idx + 1) % fps_presets.len()];
                    this.settings_draft.video.fps_den = 1;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .into_any_element()
}

fn render_hotkeys(app: &StudioApp, _cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let mut col = div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(section_heading("Global Studio Hotkeys", &theme));

    for (action, keys) in &app.settings_draft.hotkeys.bindings {
        let key_str = if keys.is_empty() {
            "(Unassigned)".to_string()
        } else {
            keys.join(", ")
        };
        col = col.child(labeled_row(
            action.clone(),
            div()
                .px_2p5()
                .py_1()
                .rounded(px(4.0))
                .bg(theme.bg_input)
                .border_1()
                .border_color(theme.border)
                .text_xs()
                .text_color(if keys.is_empty() {
                    theme.text_muted
                } else {
                    theme.accent_hover
                })
                .child(key_str)
                .into_any_element(),
            &theme,
        ));
    }

    col.into_any_element()
}

fn render_accessibility(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let a = &app.settings_draft.accessibility;
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("Accessibility Colors", &theme))
        .child(labeled_row(
            "Preset",
            studio_button(
                "set-a11y-preset",
                a.preset.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = AccessibilityPreset::ALL;
                    let idx = all
                        .iter()
                        .position(|&p| p == this.settings_draft.accessibility.preset)
                        .unwrap_or(0);
                    let next = all[(idx + 1) % all.len()];
                    this.settings_draft.accessibility.preset = next;
                    if next == AccessibilityPreset::ColorblindDeuteranopia {
                        this.settings_draft.accessibility.custom_colors_enabled = true;
                        this.settings_draft.accessibility.selection_color = 0x38BDF8;
                        this.settings_draft.accessibility.crop_color = 0xFACC15;
                    } else if next == AccessibilityPreset::HighContrast {
                        this.settings_draft.accessibility.custom_colors_enabled = true;
                        this.settings_draft.accessibility.selection_color = 0xFFFF00;
                    } else {
                        this.settings_draft.accessibility.custom_colors_enabled = false;
                        this.settings_draft.accessibility.selection_color = 0xFF0000;
                    }
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Enable Custom Source Border Colors",
            toggle_switch(
                "set-a11y-en",
                a.custom_colors_enabled,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.accessibility.custom_colors_enabled =
                        !this.settings_draft.accessibility.custom_colors_enabled;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Selection Color",
            div()
                .size(px(20.0))
                .rounded(px(4.0))
                .bg(rgb(a.selection_color))
                .border_1()
                .border_color(theme.border)
                .into_any_element(),
            &theme,
        ))
        .into_any_element()
}

fn render_advanced(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let adv = &app.settings_draft.advanced;
    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .child(section_heading("General & Video Color Pipeline", &theme))
        .child(labeled_row(
            "Process Priority",
            studio_button(
                "set-adv-prio",
                adv.process_priority.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = ProcessPriority::ALL;
                    let idx = all
                        .iter()
                        .position(|&p| p == this.settings_draft.advanced.process_priority)
                        .unwrap_or(0);
                    this.settings_draft.advanced.process_priority = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Renderer",
            studio_button(
                "set-adv-rnd",
                match adv.renderer {
                    RendererKind::Direct3D11 => "Direct3D 11",
                    RendererKind::OpenGL => "OpenGL",
                },
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.advanced.renderer =
                        match this.settings_draft.advanced.renderer {
                            RendererKind::Direct3D11 => RendererKind::OpenGL,
                            RendererKind::OpenGL => RendererKind::Direct3D11,
                        };
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Color Format",
            studio_button(
                "set-adv-cfmt",
                adv.color_format.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = ColorFormat::ALL;
                    let idx = all
                        .iter()
                        .position(|&c| c == this.settings_draft.advanced.color_format)
                        .unwrap_or(0);
                    this.settings_draft.advanced.color_format = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Color Space",
            studio_button(
                "set-adv-cs",
                adv.color_space.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    let all = ColorSpace::ALL;
                    let idx = all
                        .iter()
                        .position(|&c| c == this.settings_draft.advanced.color_space)
                        .unwrap_or(0);
                    this.settings_draft.advanced.color_space = all[(idx + 1) % all.len()];
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Color Range",
            studio_button(
                "set-adv-cr",
                adv.color_range.label(),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.advanced.color_range =
                        match this.settings_draft.advanced.color_range {
                            ColorRange::Partial => ColorRange::Full,
                            ColorRange::Full => ColorRange::Partial,
                        };
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(section_heading("Recording & Network", &theme))
        .child(labeled_row(
            "Automatically remux to MP4",
            toggle_switch(
                "set-adv-remux",
                adv.auto_remux_to_mp4,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.advanced.auto_remux_to_mp4 =
                        !this.settings_draft.advanced.auto_remux_to_mp4;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Dynamically change bitrate to manage congestion",
            toggle_switch(
                "set-adv-dynbr",
                adv.dynamic_bitrate,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.advanced.dynamic_bitrate =
                        !this.settings_draft.advanced.dynamic_bitrate;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Enable Network Optimizations",
            toggle_switch(
                "set-adv-netopt",
                adv.new_network_code,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.settings_draft.advanced.new_network_code =
                        !this.settings_draft.advanced.new_network_code;
                    cx.notify();
                }),
            )
            .into_any_element(),
            &theme,
        ))
        .into_any_element()
}
