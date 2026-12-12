use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use ixy_core::SourceKind;
use ixy_theme::{ButtonVariant, badge_pill, modal_backdrop, section_heading, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let categories = ["Capture", "Audio", "Media & Web", "Graphics & Text", "Composition"];

    let mut content = div()
        .id("add-source-scroll")
        .flex_1()
        .min_h_0()
        .p_4()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_3();

    for cat in categories {
        let mut grid = div().flex().flex_wrap().gap_2();
        for (idx, &kind) in SourceKind::CATALOG.iter().enumerate() {
            if kind.category() != cat {
                continue;
            }
            let hover = theme.bg_hover;
            grid = grid.child(
                div()
                    .id(("add-src-card", idx))
                    .w(px(210.0))
                    .p_2p5()
                    .rounded(px(6.0))
                    .bg(theme.bg_elevated)
                    .border_1()
                    .border_color(theme.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover).border_color(theme.accent))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.add_source(kind);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(kind.display_name()),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(kind.obs_id()),
                            ),
                    )
                    .child(badge_pill(kind.badge(), theme.accent_subtle, theme.accent_hover)),
            );
        }
        content = content.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(section_heading(cat, &theme))
                .child(grid),
        );
    }

    let footer = studio_button(
        "add-src-cancel",
        "Cancel",
        ButtonVariant::Secondary,
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
    .into_any_element();

    modal_backdrop(
        "modal-add-source",
        "Add Source (OBS Studio 33.0.3 Inputs)",
        720.0,
        520.0,
        content.into_any_element(),
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
