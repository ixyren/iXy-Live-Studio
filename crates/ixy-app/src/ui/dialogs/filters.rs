use crate::app::{ActiveModal, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use ixy_core::{FilterCategory, FilterItem, default_filters_catalog};
use ixy_theme::{
    ButtonVariant, badge_pill, icon_button, modal_backdrop, section_heading, studio_button,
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

    let mut left_panel = div()
        .w(px(260.0))
        .h_full()
        .p_3()
        .border_r_1()
        .border_color(theme.border)
        .flex()
        .flex_col()
        .gap_2()
        .child(section_heading("Active Filters", &theme));

    if let Some(ref it) = item {
        if it.filters.is_empty() {
            left_panel = left_panel.child(
                div()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child("No filters applied. Add one from the catalog →"),
            );
        } else {
            for (idx, flt) in it.filters.iter().enumerate() {
                let fid = flt.id;
                left_panel = left_panel.child(
                    div()
                        .w_full()
                        .p_2()
                        .rounded(px(5.0))
                        .bg(theme.bg_elevated)
                        .border_1()
                        .border_color(theme.border_subtle)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1p5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(toggle_switch(
                                    ("flt-en", idx),
                                    flt.enabled,
                                    &theme,
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(s) = this.state.editable_scene_mut()
                                            && let Some(i) =
                                                s.items.iter_mut().find(|i| i.id == item_id)
                                            && let Some(f) =
                                                i.filters.iter_mut().find(|f| f.id == fid)
                                        {
                                            f.enabled = !f.enabled;
                                        }
                                        this.persist();
                                        cx.notify();
                                    }),
                                ))
                                .child(div().text_xs().child(flt.name.clone())),
                        )
                        .child(icon_button(
                            ("flt-rm", idx),
                            "✕",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(s) = this.state.editable_scene_mut()
                                    && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                                {
                                    i.filters.retain(|f| f.id != fid);
                                }
                                this.persist();
                                cx.notify();
                            }),
                        )),
                );
            }
        }
    }

    let mut right_panel = div()
        .flex_1()
        .h_full()
        .p_3()
        .flex()
        .flex_col()
        .gap_2()
        .child(section_heading("Add OBS Audio/Video & Effect Filter", &theme));

    let mut grid = div().flex().flex_wrap().gap_1p5();
    for (idx, (fid, name, cat)) in default_filters_catalog().into_iter().enumerate() {
        let cat_lbl = match cat {
            FilterCategory::AudioVideo => "A/V",
            FilterCategory::Effect => "FX",
        };
        grid = grid.child(studio_button(
            ("flt-add", idx),
            format!("+ {name} [{cat_lbl}]"),
            ButtonVariant::Secondary,
            &theme,
            cx.listener(move |this, _, _, cx| {
                this.push_undo(format!("Add Filter {name}"));
                if let Some(s) = this.state.editable_scene_mut()
                    && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                {
                    i.filters.push(FilterItem::new(fid, name, cat));
                }
                this.persist();
                cx.notify();
            }),
        ));
    }
    right_panel = right_panel.child(grid);

    if let Some(ref it) = item {
        right_panel = right_panel
            .child(div().pt_2().child(badge_pill(
                format!("Target Source: {}", it.name),
                theme.accent_subtle,
                theme.accent_hover,
            )));
    }

    let body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .child(left_panel)
        .child(right_panel)
        .into_any_element();

    let footer = studio_button(
        "flt-close",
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
        "modal-filters",
        "Source Filters",
        740.0,
        460.0,
        body,
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
