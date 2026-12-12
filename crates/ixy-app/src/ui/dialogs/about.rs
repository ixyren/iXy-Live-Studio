use crate::app::{ActiveModal, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div, px, rgb};
use ixy_theme::{ButtonVariant, badge_pill, modal_backdrop, section_heading, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;

    let body = div()
        .flex_1()
        .p_5()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .size(px(40.0))
                        .rounded(px(8.0))
                        .bg(theme.accent)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0xFFFFFF))
                        .child("iX"),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_base()
                                .font_weight(gpui::FontWeight::BOLD)
                                .child("iXy Live Studio v2.0.0"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_secondary)
                                .child("Complete OBS Studio 33.0.3 UI Rewrite in Pure Rust + GPUI"),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(badge_pill("Rust 2024", theme.accent_subtle, theme.accent_hover))
                .child(badge_pill("GPUI 0.3.0 (DX11)", theme.accent_subtle, theme.accent_hover))
                .child(badge_pill(
                    format!("OBS {}", app.engine.info.obs_version),
                    theme.accent_subtle,
                    theme.accent_hover,
                )),
        )
        .child(section_heading("Architecture", &theme))
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child("Replaces OBS Studio's legacy Qt6 C++ widget stack with a zero-overhead, 120fps GPU-accelerated GPUI interface backed by dynamic libobs 33.0.3 FFI, lock-free atomic volmeters, and atomic JSON persistence."),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_muted)
                .child("Repository: https://github.com/ixyren/iXy-Live-Studio · License: GPL-2.0-or-later"),
        )
        .into_any_element();

    let footer = studio_button(
        "about-close",
        "Close",
        ButtonVariant::Primary,
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
    .into_any_element();

    modal_backdrop(
        "modal-about",
        "About iXy Live Studio",
        540.0,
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
