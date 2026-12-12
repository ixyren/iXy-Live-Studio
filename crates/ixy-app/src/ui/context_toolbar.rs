use crate::app::{ActiveModal, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div, px, rgb};
use ixy_core::{PropertyValue, SourceKind};
use ixy_theme::{ButtonVariant, badge_pill, icon_button, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let selected = app.state.selected_item().cloned();

    let mut bar = div()
        .h(px(34.0))
        .w_full()
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .bg(theme.bg_surface)
        .border_b_1()
        .border_color(theme.border_subtle);

    if let Some(item) = selected {
        let item_id = item.id;
        let mut left = div()
            .flex()
            .items_center()
            .gap_2()
            .child(badge_pill(item.kind.badge(), theme.accent_subtle, theme.accent_hover))
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(item.name.clone()),
            )
            .child(studio_button(
                "ctx-props",
                "Properties",
                ButtonVariant::Secondary,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    this.modal = ActiveModal::Properties(item_id);
                    cx.notify();
                }),
            ))
            .child(studio_button(
                "ctx-filters",
                format!("Filters ({})", item.filters.len()),
                ButtonVariant::Secondary,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    this.modal = ActiveModal::Filters(item_id);
                    cx.notify();
                }),
            ))
            .child(studio_button(
                "ctx-transform",
                "Transform",
                ButtonVariant::Secondary,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    this.modal = ActiveModal::Transform(item_id);
                    cx.notify();
                }),
            ));

        // Source-type-specific quick controls (OBS Context Toolbar parity)
        match item.kind {
            SourceKind::MediaSource | SourceKind::ImageSlideShow => {
                let playing = item
                    .media_state
                    .as_ref()
                    .map(|m| m.playing)
                    .unwrap_or(false);
                left = left
                    .child(icon_button(
                        "ctx-media-play",
                        if playing { "⏸" } else { "▶" },
                        playing,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(it) = this.state.selected_item_mut()
                                && let Some(ref mut m) = it.media_state
                            {
                                m.playing = !m.playing;
                            }
                            cx.notify();
                        }),
                    ))
                    .child(icon_button(
                        "ctx-media-restart",
                        "⏮",
                        false,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            if let Some(it) = this.state.selected_item_mut()
                                && let Some(ref mut m) = it.media_state
                            {
                                m.progress = 0.0;
                                m.playing = true;
                            }
                            cx.notify();
                        }),
                    ));
            }
            SourceKind::BrowserSource => {
                left = left.child(studio_button(
                    "ctx-browser-refresh",
                    "Refresh Cache",
                    ButtonVariant::Ghost,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.status_message = "Browser source cache refreshed.".to_string();
                        cx.notify();
                    }),
                ));
            }
            SourceKind::ColorSource => {
                let hex = item.property_color().unwrap_or(0x1E1B4B);
                left = left.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(
                            div()
                                .size(px(16.0))
                                .rounded(px(3.0))
                                .border_1()
                                .border_color(theme.border)
                                .bg(rgb(hex)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(format!("#{hex:06X}")),
                        ),
                );
            }
            SourceKind::TextGdiPlus | SourceKind::TextFreetype2 => {
                if let Some(txt) = item.property_text() {
                    left = left.child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(format!("\"{txt}\"")),
                    );
                }
            }
            SourceKind::MonitorCapture | SourceKind::WindowCapture | SourceKind::GameCapture => {
                let cursor_on = item
                    .properties
                    .iter()
                    .find(|p| p.key == "capture_cursor" || p.key == "cursor")
                    .and_then(|p| match p.value {
                        PropertyValue::Bool(b) => Some(b),
                        _ => None,
                    })
                    .unwrap_or(true);
                left = left.child(studio_button(
                    "ctx-cursor-toggle",
                    if cursor_on { "Cursor: ON" } else { "Cursor: OFF" },
                    ButtonVariant::Ghost,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        if let Some(it) = this.state.selected_item_mut() {
                            for p in &mut it.properties {
                                if (p.key == "capture_cursor" || p.key == "cursor")
                                    && let PropertyValue::Bool(ref mut b) = p.value
                                {
                                    *b = !*b;
                                }
                            }
                        }
                        cx.notify();
                    }),
                ));
            }
            _ => {}
        }

        let right = div()
            .flex()
            .items_center()
            .gap_1p5()
            .child(icon_button(
                "ctx-vis",
                if item.visible { "👁" } else { "⊘" },
                item.visible,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    this.push_undo("Toggle Visibility");
                    if let Some(it) = this.state.selected_item_mut() {
                        it.visible = !it.visible;
                    }
                    this.persist();
                    cx.notify();
                }),
            ))
            .child(icon_button(
                "ctx-lock",
                if item.locked { "🔒" } else { "🔓" },
                item.locked,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    this.push_undo("Toggle Lock");
                    if let Some(it) = this.state.selected_item_mut() {
                        it.locked = !it.locked;
                    }
                    this.persist();
                    cx.notify();
                }),
            ));

        bar = bar.child(left).child(right);
    } else {
        bar = bar.child(
            div()
                .text_xs()
                .text_color(theme.text_muted)
                .child("No source selected — select a source in the canvas or Sources dock"),
        );
    }

    bar
}
