use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb, rgba,
};
use ixy_theme::{badge_pill, dock_frame, icon_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let selected_id = app.state.selected_item_id;
    let items: Vec<_> = app
        .state
        .editable_scene()
        .map(|s| s.items.clone())
        .unwrap_or_default();

    let mut list = div()
        .id("sources-scroll")
        .flex_1()
        .min_h_0()
        .p_1p5()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_1();

    for (idx, item) in items.iter().enumerate() {
        let iid = item.id;
        let is_sel = Some(iid) == selected_id;
        let bg = if is_sel {
            theme.accent_subtle
        } else {
            rgba(0x00000000)
        };
        let border = if is_sel {
            theme.accent
        } else {
            rgba(0x00000000)
        };
        let hover = theme.bg_hover;

        let mut row = div()
            .id(("source-item", idx))
            .w_full()
            .min_h(px(26.0))
            .px_1p5()
            .rounded(px(4.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_between()
            .gap_1p5()
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.selected_item_id = Some(iid);
                cx.notify();
            }));

        let mut left = div().flex_1().min_w_0().flex().items_center().gap_1p5();
        if let Some(tag_hex) = item.color_tag.hex() {
            left = left.child(div().w(px(3.0)).h(px(14.0)).rounded(px(2.0)).bg(rgb(tag_hex)));
        }
        left = left
            .child(badge_pill(
                item.kind.badge(),
                theme.bg_elevated,
                theme.text_secondary,
            ))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .text_xs()
                    .text_color(if !item.visible {
                        theme.text_muted
                    } else if is_sel {
                        theme.text_primary
                    } else {
                        theme.text_secondary
                    })
                    .child(item.name.clone()),
            );

        let right = div()
            .flex()
            .items_center()
            .gap_0p5()
            .child(icon_button(
                ("src-vis", idx),
                if item.visible { "👁" } else { "⊘" },
                item.visible,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.push_undo("Toggle Source Visibility");
                    if let Some(scene) = this.state.editable_scene_mut()
                        && let Some(it) = scene.items.iter_mut().find(|i| i.id == iid)
                    {
                        it.visible = !it.visible;
                    }
                    this.persist();
                    cx.notify();
                }),
            ))
            .child(icon_button(
                ("src-lock", idx),
                if item.locked { "🔒" } else { "🔓" },
                item.locked,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.push_undo("Toggle Source Lock");
                    if let Some(scene) = this.state.editable_scene_mut()
                        && let Some(it) = scene.items.iter_mut().find(|i| i.id == iid)
                    {
                        it.locked = !it.locked;
                    }
                    this.persist();
                    cx.notify();
                }),
            ));

        row = row.child(left).child(right);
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
            "source-add",
            "+",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::AddSource;
                cx.notify();
            }),
        ))
        .child(icon_button(
            "source-remove",
            "−",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.remove_selected_source();
                cx.notify();
            }),
        ))
        .child(icon_button(
            "source-props",
            "⚙",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                if let Some(id) = this.state.selected_item_id {
                    this.modal = ActiveModal::Properties(id);
                }
                cx.notify();
            }),
        ))
        .child(icon_button(
            "source-filters",
            "fx",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                if let Some(id) = this.state.selected_item_id {
                    this.modal = ActiveModal::Filters(id);
                }
                cx.notify();
            }),
        ))
        .child(icon_button(
            "source-up",
            "↑",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                if let Some(id) = this.state.selected_item_id {
                    this.push_undo("Move Source Up");
                    this.state.move_item(id, -1);
                    this.persist();
                }
                cx.notify();
            }),
        ))
        .child(icon_button(
            "source-down",
            "↓",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                if let Some(id) = this.state.selected_item_id {
                    this.push_undo("Move Source Down");
                    this.state.move_item(id, 1);
                    this.persist();
                }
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

    dock_frame("Sources", None, body, &theme)
}
