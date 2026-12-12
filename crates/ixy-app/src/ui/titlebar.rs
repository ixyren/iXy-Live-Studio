use crate::app::StudioApp;
use gpui::{
    Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px, rgb, rgba,
};
use ixy_obs::EngineBackend;
use ixy_theme::{ButtonVariant, badge_pill, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let is_libobs = app.engine.info.backend == EngineBackend::LibObsD3D11;
    let backend_label = if is_libobs {
        format!("libobs {} · D3D11", app.engine.info.obs_version)
    } else {
        "Standalone Engine · OBS 33 ABI".to_string()
    };
    let backend_bg = if is_libobs {
        rgba(0x22C55E28)
    } else {
        rgba(0x3B82F628)
    };
    let backend_fg = if is_libobs {
        theme.success
    } else {
        theme.accent_hover
    };

    let live = app.state.outputs.streaming;
    let rec = app.state.outputs.recording;

    div()
        .h(px(34.0))
        .w_full()
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .bg(theme.bg_dock_header)
        .border_b_1()
        .border_color(theme.border)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .size(px(18.0))
                        .rounded(px(4.0))
                        .bg(theme.accent)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0xFFFFFF))
                        .child("iX"),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child("iXy Live Studio"),
                )
                .child(badge_pill("v2.0.0", theme.accent_subtle, theme.accent_hover))
                .child(badge_pill(backend_label, backend_bg, backend_fg))
                .when(live, |d| {
                    d.child(badge_pill("LIVE", theme.live_bg, rgb(0xFFFFFF)))
                })
                .when(rec, |d| {
                    d.child(badge_pill("REC", theme.rec_bg, rgb(0xFFFFFF)))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(format!(
                            "Profile: {}  |  Collection: {}",
                            app.state.active_profile, app.state.active_collection
                        )),
                )
                .child(studio_button(
                    "titlebar-theme-cycle",
                    format!("Theme: {}", theme.id.display_name()),
                    ButtonVariant::Secondary,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        let next = this.state.settings.general.theme.next();
                        this.set_theme(next);
                        cx.notify();
                    }),
                )),
        )
}
