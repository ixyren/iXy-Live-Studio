use crate::app::StudioApp;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb, rgba,
};
use ixy_theme::{badge_pill, dock_frame, icon_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let editable_id = app.state.editable_scene_id();
    let program_id = app.state.program_scene_id;
    let preview_id = app.state.preview_scene_id;
    let studio_mode = app.state.preview.studio_mode;
    let grid_mode = app.state.docks.scenes_grid_mode;

    let header_actions = div()
        .flex()
        .items_center()
        .gap_1()
        .child(icon_button(
            "scenes-grid-toggle",
            if grid_mode { "☰" } else { "⊞" },
            grid_mode,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.state.docks.scenes_grid_mode = !this.state.docks.scenes_grid_mode;
                cx.notify();
            }),
        ))
        .into_any_element();

    let mut list = div()
        .id("scenes-scroll")
        .flex_1()
        .min_h_0()
        .p_1p5()
        .overflow_y_scroll()
        .flex()
        .gap_1();

    if grid_mode {
        list = list.flex_row().flex_wrap().content_start();
    } else {
        list = list.flex_col();
    }

    for (idx, scene) in app.state.scenes.iter().enumerate() {
        let sid = scene.id;
        let is_selected = sid == editable_id;
        let is_program = sid == program_id;
        let is_preview = studio_mode && sid == preview_id;

        let bg = if is_selected {
            theme.accent_subtle
        } else {
            rgba(0x00000000)
        };
        let border = if is_selected {
            theme.accent
        } else {
            rgba(0x00000000)
        };
        let hover = theme.bg_hover;

        let mut row = div()
            .id(("scene-item", idx))
            .px_2()
            .py_1()
            .rounded(px(4.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.select_scene(sid);
                this.persist();
                cx.notify();
            }));

        if grid_mode {
            row = row.w(px(90.0)).h(px(36.0));
        } else {
            row = row.w_full().min_h(px(26.0));
        }

        let mut badges = div().flex().items_center().gap_1();
        if is_program {
            badges = badges.child(badge_pill("PGM", theme.live_bg, rgb(0xFFFFFF)));
        }
        if is_preview {
            badges = badges.child(badge_pill("PVW", theme.accent, rgb(0xFFFFFF)));
        }

        row = row
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .text_color(if is_selected {
                        theme.text_primary
                    } else {
                        theme.text_secondary
                    })
                    .child(scene.name.clone()),
            )
            .child(badges);

        list = list.child(row);
    }

    let footer = div()
        .h(px(28.0))
        .px_1p5()
        .flex()
        .items_center()
        .gap_1()
        .border_t_1()
        .border_color(theme.border_subtle)
        .bg(theme.bg_dock_header)
        .child(icon_button(
            "scene-add",
            "+",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.add_scene_auto();
                cx.notify();
            }),
        ))
        .child(icon_button(
            "scene-remove",
            "−",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.remove_active_scene();
                cx.notify();
            }),
        ))
        .child(icon_button(
            "scene-dup",
            "❐",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.push_undo("Duplicate Scene");
                this.state.duplicate_active_scene();
                this.persist();
                cx.notify();
            }),
        ))
        .child(icon_button(
            "scene-up",
            "↑",
            false,
            &theme,
            cx.listener(move |this, _, _, cx| {
                this.push_undo("Move Scene Up");
                this.state.move_scene(editable_id, -1);
                this.persist();
                cx.notify();
            }),
        ))
        .child(icon_button(
            "scene-down",
            "↓",
            false,
            &theme,
            cx.listener(move |this, _, _, cx| {
                this.push_undo("Move Scene Down");
                this.state.move_scene(editable_id, 1);
                this.persist();
                cx.notify();
            }),
        ));

    let body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(list)
        .child(footer)
        .into_any_element();

    dock_frame("Scenes", Some(header_actions), body, &theme)
}
