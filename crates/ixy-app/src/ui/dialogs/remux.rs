use crate::app::{ActiveModal, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use ixy_theme::{ButtonVariant, labeled_row, modal_backdrop, section_heading, studio_button};
use std::path::Path;

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let input_txt = if app.remux_input_path.is_empty() {
        format!(
            "{}\\recording.mkv",
            app.state.settings.output.simple_recording_path
        )
    } else {
        app.remux_input_path.clone()
    };
    let output_txt = if app.remux_output_path.is_empty() {
        format!(
            "{}\\recording.mp4",
            app.state.settings.output.simple_recording_path
        )
    } else {
        app.remux_output_path.clone()
    };

    let body = div()
        .flex_1()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(section_heading("Remux Recordings (MKV / FLV → MP4)", &theme))
        .child(labeled_row(
            "Source Recording",
            div()
                .px_2p5()
                .py_1()
                .rounded(px(4.0))
                .bg(theme.bg_input)
                .border_1()
                .border_color(theme.border)
                .text_xs()
                .child(input_txt.clone())
                .into_any_element(),
            &theme,
        ))
        .child(labeled_row(
            "Target File",
            div()
                .px_2p5()
                .py_1()
                .rounded(px(4.0))
                .bg(theme.bg_input)
                .border_1()
                .border_color(theme.border)
                .text_xs()
                .child(output_txt.clone())
                .into_any_element(),
            &theme,
        ))
        .child(
            div()
                .p_3()
                .rounded(px(5.0))
                .bg(theme.bg_elevated)
                .border_1()
                .border_color(theme.border_subtle)
                .text_xs()
                .text_color(theme.text_secondary)
                .child(app.remux_status.clone()),
        )
        .into_any_element();

    let footer = div()
        .flex()
        .items_center()
        .gap_2()
        .child(studio_button(
            "remux-run",
            "Remux",
            ButtonVariant::Primary,
            &theme,
            cx.listener(move |this, _, _, cx| {
                let res = this
                    .engine
                    .remux_file(Path::new(&input_txt), Path::new(&output_txt));
                this.remux_status = res.message;
                cx.notify();
            }),
        ))
        .child(studio_button(
            "remux-close",
            "Close",
            ButtonVariant::Secondary,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::None;
                cx.notify();
            }),
        ))
        .into_any_element();

    modal_backdrop(
        "modal-remux",
        "Remux Recordings",
        620.0,
        340.0,
        body,
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
