use crate::StudioTheme;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, InteractiveElement, ParentElement, Rgba,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px, rgb, rgba,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
    LiveActive,
    RecActive,
}

/// Renders an OBS-style dock frame with crisp 26px header and dark surface body.
pub fn dock_frame(
    title: impl Into<SharedString>,
    header_actions: Option<AnyElement>,
    body: AnyElement,
    theme: &StudioTheme,
) -> Div {
    let mut header = div()
        .h(px(26.0))
        .w_full()
        .px_2()
        .flex()
        .items_center()
        .justify_between()
        .bg(theme.bg_dock_header)
        .border_b_1()
        .border_color(theme.border_subtle)
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.text_secondary)
                .child(title.into()),
        );

    if let Some(actions) = header_actions {
        header = header.child(actions);
    }

    div()
        .flex()
        .flex_col()
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border)
        .rounded(px(6.0))
        .overflow_hidden()
        .child(header)
        .child(div().flex_1().min_h_0().flex().flex_col().child(body))
}

/// Interactive broadcast button with hover/active feedback.
pub fn studio_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    theme: &StudioTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (bg, hover_bg, fg, border) = match variant {
        ButtonVariant::Primary => (theme.accent, theme.accent_hover, rgb(0xFFFFFF), theme.accent),
        ButtonVariant::Secondary => (
            theme.bg_elevated,
            theme.bg_hover,
            theme.text_primary,
            theme.border,
        ),
        ButtonVariant::Ghost => (
            rgba(0x00000000),
            theme.bg_hover,
            theme.text_secondary,
            rgba(0x00000000),
        ),
        ButtonVariant::Danger => (theme.danger, rgb(0xDC2626), rgb(0xFFFFFF), theme.danger),
        ButtonVariant::LiveActive => (theme.live_bg, rgb(0xB91C1C), rgb(0xFFFFFF), theme.live_bg),
        ButtonVariant::RecActive => (theme.rec_bg, rgb(0xC2410C), rgb(0xFFFFFF), theme.rec_bg),
    };

    div()
        .id(id.into())
        .h(px(26.0))
        .px_2p5()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(on_click)
        .child(label.into())
}

/// Compact square icon/glyph button for dock toolbars (`+`, `-`, arrows, lock, settings).
pub fn icon_button(
    id: impl Into<ElementId>,
    glyph: impl Into<SharedString>,
    active: bool,
    theme: &StudioTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let bg = if active {
        theme.accent_subtle
    } else {
        rgba(0x00000000)
    };
    let fg = if active {
        theme.accent_hover
    } else {
        theme.text_secondary
    };
    let hover = theme.bg_hover;

    div()
        .id(id.into())
        .h(px(22.0))
        .min_w(px(22.0))
        .px_1p5()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .bg(bg)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(on_click)
        .child(glyph.into())
}

/// Pill-shaped status or category badge.
pub fn badge_pill(label: impl Into<SharedString>, bg: Rgba, fg: Rgba) -> Div {
    div()
        .px_1p5()
        .py(px(1.0))
        .rounded(px(3.0))
        .bg(bg)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(label.into())
}

/// Interactive boolean toggle switch.
pub fn toggle_switch(
    id: impl Into<ElementId>,
    checked: bool,
    theme: &StudioTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let track_bg = if checked { theme.accent } else { theme.bg_input };
    let border = if checked { theme.accent } else { theme.border };
    div()
        .id(id.into())
        .w(px(34.0))
        .h(px(18.0))
        .p(px(2.0))
        .rounded(px(999.0))
        .bg(track_bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_end()
        .when(!checked, |d| d.justify_start())
        .cursor_pointer()
        .on_click(on_click)
        .child(div().size(px(12.0)).rounded(px(999.0)).bg(rgb(0xFFFFFF)))
}

pub fn section_heading(text: impl Into<SharedString>, theme: &StudioTheme) -> Div {
    div()
        .text_xs()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(theme.accent_hover)
        .pb_1()
        .border_b_1()
        .border_color(theme.border_subtle)
        .child(text.into())
}

pub fn labeled_row(
    label: impl Into<SharedString>,
    control: AnyElement,
    theme: &StudioTheme,
) -> Div {
    div()
        .w_full()
        .min_h(px(28.0))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .text_xs()
                .text_color(theme.text_secondary)
                .child(label.into()),
        )
        .child(control)
}

/// Centered modal overlay backdrop with header, scrollable body, and footer.
pub fn modal_backdrop(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    width_px: f32,
    height_px: f32,
    body: AnyElement,
    footer: Option<AnyElement>,
    theme: &StudioTheme,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let mut card = div()
        .id("modal-card")
        .w(px(width_px))
        .h(px(height_px))
        .max_w_full()
        .max_h_full()
        .flex()
        .flex_col()
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border)
        .rounded(px(8.0))
        .shadow_xl()
        .overflow_hidden()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .h(px(36.0))
                .px_3()
                .flex()
                .items_center()
                .justify_between()
                .bg(theme.bg_dock_header)
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(title.into()),
                )
                .child(icon_button(
                    "modal-close-x",
                    "✕",
                    false,
                    theme,
                    on_close,
                )),
        )
        .child(div().flex_1().min_h_0().flex().flex_col().child(body));

    if let Some(foot) = footer {
        card = card.child(
            div()
                .h(px(44.0))
                .px_3()
                .flex()
                .items_center()
                .justify_end()
                .gap_2()
                .bg(theme.bg_dock_header)
                .border_t_1()
                .border_color(theme.border)
                .child(foot),
        );
    }

    div()
        .id(id.into())
        .absolute()
        .inset_0()
        .bg(rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .child(card)
}
