use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb,
};
use ixy_theme::{ButtonVariant, badge_pill, modal_backdrop, section_heading, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let pgm_id = app.state.program_scene_id;
    let pvw_id = app.state.preview_scene_id;
    let pgm_name = app
        .state
        .program_scene()
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let pvw_name = app
        .state
        .preview_scene()
        .map(|s| s.name.clone())
        .unwrap_or_default();

    let top_row = div()
        .w_full()
        .h(px(160.0))
        .flex()
        .gap_3()
        .child(
            div()
                .flex_1()
                .h_full()
                .p_3()
                .rounded(px(6.0))
                .bg(rgb(0x090C12))
                .border_2()
                .border_color(theme.accent)
                .flex()
                .flex_col()
                .justify_between()
                .child(badge_pill("PREVIEW", theme.accent, rgb(0xFFFFFF)))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(pvw_name),
                ),
        )
        .child(
            div()
                .flex_1()
                .h_full()
                .p_3()
                .rounded(px(6.0))
                .bg(rgb(0x090C12))
                .border_2()
                .border_color(theme.live_bg)
                .flex()
                .flex_col()
                .justify_between()
                .child(badge_pill("PROGRAM", theme.live_bg, rgb(0xFFFFFF)))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .child(pgm_name),
                ),
        );

    let mut grid = div().flex().flex_wrap().gap_2();
    for (idx, scene) in app.state.scenes.iter().enumerate() {
        let sid = scene.id;
        let is_pgm = sid == pgm_id;
        let is_pvw = sid == pvw_id;
        let border = if is_pgm {
            theme.live_bg
        } else if is_pvw {
            theme.accent
        } else {
            theme.border
        };

        grid = grid.child(
            div()
                .id(("mv-scene", idx))
                .w(px(200.0))
                .h(px(110.0))
                .p_2()
                .rounded(px(6.0))
                .bg(theme.bg_elevated)
                .border_2()
                .border_color(border)
                .flex()
                .flex_col()
                .justify_between()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.select_scene(sid);
                    this.persist();
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(format!("Scene {}", idx + 1)),
                        )
                        .child(if is_pgm {
                            badge_pill("LIVE", theme.live_bg, rgb(0xFFFFFF))
                        } else if is_pvw {
                            badge_pill("PVW", theme.accent, rgb(0xFFFFFF))
                        } else {
                            div()
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(scene.name.clone()),
                ),
        );
    }

    let body = div()
        .flex_1()
        .p_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(top_row)
        .child(section_heading("Multiview Scenes (Click to Switch)", &theme))
        .child(grid)
        .into_any_element();

    let footer = studio_button(
        "mv-close",
        "Close Multiview",
        ButtonVariant::Primary,
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
    .into_any_element();

    modal_backdrop(
        "modal-multiview",
        "Multiview (Windowed)",
        900.0,
        540.0,
        body,
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
