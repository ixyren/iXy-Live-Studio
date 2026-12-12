use crate::app::{ActiveModal, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use ixy_core::{EncoderKind, RecordingQuality};
use ixy_theme::{ButtonVariant, modal_backdrop, section_heading, studio_button};

pub fn render(app: &StudioApp, step: u8, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let goal = app.auto_config_goal;

    let body = match step {
        0 => div()
            .flex_1()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_heading("Step 1/3 — Usage Information", &theme))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_secondary)
                    .child("Specify what you want to use iXy Live Studio for:"),
            )
            .child(studio_button(
                "ac-goal-0",
                if goal == 0 {
                    "● Optimize for streaming, recording is secondary"
                } else {
                    "  Optimize for streaming, recording is secondary"
                },
                if goal == 0 {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.auto_config_goal = 0;
                    cx.notify();
                }),
            ))
            .child(studio_button(
                "ac-goal-1",
                if goal == 1 {
                    "● Optimize just for recording, I will not be streaming"
                } else {
                    "  Optimize just for recording, I will not be streaming"
                },
                if goal == 1 {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.auto_config_goal = 1;
                    cx.notify();
                }),
            ))
            .child(studio_button(
                "ac-goal-2",
                if goal == 2 {
                    "● I will only be using the virtual camera"
                } else {
                    "  I will only be using the virtual camera"
                },
                if goal == 2 {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.auto_config_goal = 2;
                    cx.notify();
                }),
            ))
            .into_any_element(),
        1 => div()
            .flex_1()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_heading("Step 2/3 — Video & Hardware Detection", &theme))
            .child(
                div()
                    .p_3()
                    .rounded(px(5.0))
                    .bg(theme.bg_elevated)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .text_xs()
                    .child(format!(
                        "Detected OBS Encoders: {} | Canvas: {}x{} @ {} fps",
                        app.engine.info.encoder_types.len(),
                        app.state.settings.video.base_width,
                        app.state.settings.video.base_height,
                        app.state.settings.video.fps_num
                    )),
            )
            .into_any_element(),
        _ => div()
            .flex_1()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_heading("Step 3/3 — Recommended Broadcast Profile", &theme))
            .child(
                div()
                    .p_3()
                    .rounded(px(5.0))
                    .bg(theme.bg_elevated)
                    .border_1()
                    .border_color(theme.accent)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_xs()
                    .child("• Encoder: Hardware (NVENC, H.264)")
                    .child(format!(
                        "• Video Bitrate: {} kbps",
                        if goal == 1 { 18000 } else { 6000 }
                    ))
                    .child("• Resolution: 1920x1080 @ 60 fps (Lanczos)"),
            )
            .into_any_element(),
    };

    let mut footer = div().flex().items_center().gap_2();
    if step > 0 {
        footer = footer.child(studio_button(
            "ac-back",
            "Back",
            ButtonVariant::Secondary,
            &theme,
            cx.listener(move |this, _, _, cx| {
                this.modal = ActiveModal::AutoConfig(step - 1);
                cx.notify();
            }),
        ));
    }
    if step < 2 {
        footer = footer.child(studio_button(
            "ac-next",
            "Next",
            ButtonVariant::Primary,
            &theme,
            cx.listener(move |this, _, _, cx| {
                this.modal = ActiveModal::AutoConfig(step + 1);
                cx.notify();
            }),
        ));
    } else {
        footer = footer.child(studio_button(
            "ac-apply",
            "Apply Settings",
            ButtonVariant::Primary,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.state.settings.output.simple_video_encoder = EncoderKind::NvencH264;
                if this.auto_config_goal == 1 {
                    this.state.settings.output.simple_recording_quality =
                        RecordingQuality::Indistinguishable;
                } else {
                    this.state.settings.output.simple_video_bitrate_kbps = 6000;
                }
                this.state.status_message = "Auto-Configuration settings applied.".to_string();
                this.persist();
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        ));
    }
    footer = footer.child(studio_button(
        "ac-cancel",
        "Cancel",
        ButtonVariant::Ghost,
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    ));

    modal_backdrop(
        "modal-autoconfig",
        "Auto-Configuration Wizard",
        580.0,
        380.0,
        body,
        Some(footer.into_any_element()),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
