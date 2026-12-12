use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb,
};
use ixy_core::{PropertyValue, SourceColorTag};
use ixy_theme::{
    ButtonVariant, icon_button, labeled_row, modal_backdrop, section_heading, studio_button,
    toggle_switch,
};
use uuid::Uuid;

pub fn render(app: &StudioApp, item_id: Uuid, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let item = app
        .state
        .editable_scene()
        .and_then(|s| s.items.iter().find(|i| i.id == item_id))
        .cloned();

    let mut content = div()
        .id("props-scroll")
        .flex_1()
        .min_h_0()
        .p_4()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_3();

    if let Some(it) = item {
        content = content.child(section_heading(
            format!("{} ({})", it.name, it.kind.display_name()),
            &theme,
        ));

        for (idx, prop) in it.properties.iter().enumerate() {
            let pkey = prop.key.clone();
            let control = match &prop.value {
                PropertyValue::Bool(b) => toggle_switch(
                    ("prop-bool", idx),
                    *b,
                    &theme,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(s) = this.state.editable_scene_mut()
                            && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                            && let Some(p) = i.properties.iter_mut().find(|p| p.key == pkey)
                            && let PropertyValue::Bool(ref mut val) = p.value
                        {
                            *val = !*val;
                        }
                        this.persist();
                        cx.notify();
                    }),
                )
                .into_any_element(),
                PropertyValue::List(current, options) => {
                    let opts = options.clone();
                    studio_button(
                        ("prop-list", idx),
                        current.clone(),
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(s) = this.state.editable_scene_mut()
                                && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                                && let Some(p) = i.properties.iter_mut().find(|p| p.key == pkey)
                                && let PropertyValue::List(ref mut cur, _) = p.value
                                && !opts.is_empty()
                            {
                                let pos = opts.iter().position(|o| o == cur).unwrap_or(0);
                                *cur = opts[(pos + 1) % opts.len()].clone();
                            }
                            this.persist();
                            cx.notify();
                        }),
                    )
                    .into_any_element()
                }
                PropertyValue::Int(val) => {
                    let pkey_inc = pkey.clone();
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(icon_button(
                            ("prop-int-dec", idx),
                            "−",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                let k = pkey.clone();
                                if let Some(s) = this.state.editable_scene_mut()
                                    && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                                    && let Some(p) = i.properties.iter_mut().find(|p| p.key == k)
                                    && let PropertyValue::Int(ref mut v) = p.value
                                {
                                    *v = (*v - 10).max(0);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(div().w(px(60.0)).text_xs().text_center().child(format!("{val}")))
                        .child(icon_button(
                            ("prop-int-inc", idx),
                            "+",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(s) = this.state.editable_scene_mut()
                                    && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                                    && let Some(p) = i.properties.iter_mut().find(|p| p.key == pkey_inc)
                                    && let PropertyValue::Int(ref mut v) = p.value
                                {
                                    *v += 10;
                                }
                                cx.notify();
                            }),
                        ))
                        .into_any_element()
                }
                PropertyValue::Color(hex) => {
                    let palette = [0x1E1B4B, 0x0F172A, 0xDC2626, 0x2563EB, 0x16A34A, 0xFFFFFF];
                    let mut swatches = div().flex().items_center().gap_1();
                    for (c_idx, c) in palette.into_iter().enumerate() {
                        swatches = swatches.child(
                            div()
                                .id(("prop-color", idx * 10 + c_idx))
                                .size(px(18.0))
                                .rounded(px(3.0))
                                .bg(rgb(c))
                                .border_1()
                                .border_color(if *hex == c {
                                    theme.accent_hover
                                } else {
                                    theme.border
                                })
                                .cursor_pointer()
                                .on_click({
                                    let k = pkey.clone();
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(s) = this.state.editable_scene_mut()
                                            && let Some(i) =
                                                s.items.iter_mut().find(|i| i.id == item_id)
                                            && let Some(p) =
                                                i.properties.iter_mut().find(|p| p.key == k)
                                            && let PropertyValue::Color(ref mut cur) = p.value
                                        {
                                            *cur = c;
                                        }
                                        this.persist();
                                        cx.notify();
                                    })
                                }),
                        );
                    }
                    swatches.into_any_element()
                }
                PropertyValue::Text(t) | PropertyValue::Path(t) => div()
                    .px_2()
                    .py_1()
                    .rounded(px(4.0))
                    .bg(theme.bg_input)
                    .border_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(theme.text_primary)
                    .child(if t.is_empty() {
                        "(Default / Unset)".to_string()
                    } else {
                        t.clone()
                    })
                    .into_any_element(),
                PropertyValue::Float(f) => div().text_xs().child(format!("{f:.2}")).into_any_element(),
            };
            content = content.child(labeled_row(prop.label.clone(), control, &theme));
        }

        // Source Color Tag row
        let mut tag_row = div().flex().items_center().gap_1();
        for (t_idx, &tag) in SourceColorTag::ALL.iter().enumerate() {
            let active = it.color_tag == tag;
            tag_row = tag_row.child(
                div()
                    .id(("prop-tag", t_idx))
                    .size(px(18.0))
                    .rounded(px(4.0))
                    .bg(tag.hex().map(rgb).unwrap_or(theme.bg_input))
                    .border_1()
                    .border_color(if active {
                        rgb(0xFFFFFF)
                    } else {
                        theme.border
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(s) = this.state.editable_scene_mut()
                            && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                        {
                            i.color_tag = tag;
                        }
                        this.persist();
                        cx.notify();
                    })),
            );
        }
        content = content
            .child(section_heading("Source Row Color Tag", &theme))
            .child(labeled_row("Color Tag", tag_row.into_any_element(), &theme));
    }

    let footer = studio_button(
        "props-ok",
        "OK",
        ButtonVariant::Primary,
        &theme,
        cx.listener(|this, _, _, cx| {
            this.persist();
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
    .into_any_element();

    modal_backdrop(
        "modal-properties",
        "Source Properties",
        580.0,
        460.0,
        content.into_any_element(),
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
