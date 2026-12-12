use crate::app::{ActiveModal, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use ixy_core::BoundsType;
use ixy_theme::{ButtonVariant, icon_button, labeled_row, modal_backdrop, section_heading, studio_button};
use uuid::Uuid;

pub fn render(app: &StudioApp, item_id: Uuid, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let item = app
        .state
        .editable_scene()
        .and_then(|s| s.items.iter().find(|i| i.id == item_id))
        .cloned();

    let body = if let Some(it) = item {
        let tf = it.transform;
        let step_row = |id_base: &'static str,
                        label: &'static str,
                        val: String,
                        on_dec: Box<dyn Fn(&mut StudioApp) + 'static>,
                        on_inc: Box<dyn Fn(&mut StudioApp) + 'static>| {
            let dec_id = format!("{id_base}-dec");
            let inc_id = format!("{id_base}-inc");
            labeled_row(
                label,
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .child(icon_button(
                        gpui::ElementId::Name(dec_id.into()),
                        "−",
                        false,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            on_dec(this);
                            this.persist();
                            cx.notify();
                        }),
                    ))
                    .child(div().w(px(76.0)).text_xs().text_center().child(val))
                    .child(icon_button(
                        gpui::ElementId::Name(inc_id.into()),
                        "+",
                        false,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            on_inc(this);
                            this.persist();
                            cx.notify();
                        }),
                    ))
                    .into_any_element(),
                &theme,
            )
        };

        div()
            .flex_1()
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(section_heading(format!("Transform: {}", it.name), &theme))
            .child(step_row(
                "tf-px",
                "Position X (px)",
                format!("{:.1}", tf.pos_x),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.pos_x -= 10.0;
                    }
                }),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.pos_x += 10.0;
                    }
                }),
            ))
            .child(step_row(
                "tf-py",
                "Position Y (px)",
                format!("{:.1}", tf.pos_y),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.pos_y -= 10.0;
                    }
                }),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.pos_y += 10.0;
                    }
                }),
            ))
            .child(step_row(
                "tf-rot",
                "Rotation (deg)",
                format!("{:.1}°", tf.rotation),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.rotation = (i.transform.rotation - 15.0).rem_euclid(360.0);
                    }
                }),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.rotation = (i.transform.rotation + 15.0).rem_euclid(360.0);
                    }
                }),
            ))
            .child(step_row(
                "tf-sx",
                "Scale X",
                format!("{:.2}x", tf.scale_x),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.scale_x = (i.transform.scale_x - 0.1).max(0.1);
                    }
                }),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.scale_x += 0.1;
                    }
                }),
            ))
            .child(step_row(
                "tf-sy",
                "Scale Y",
                format!("{:.2}x", tf.scale_y),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.scale_y = (i.transform.scale_y - 0.1).max(0.1);
                    }
                }),
                Box::new(move |this| {
                    if let Some(s) = this.state.editable_scene_mut()
                        && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                    {
                        i.transform.scale_y += 0.1;
                    }
                }),
            ))
            .child(labeled_row(
                "Bounding Box Type",
                studio_button(
                    "tf-bounds-cycle",
                    tf.bounds_type.label(),
                    ButtonVariant::Secondary,
                    &theme,
                    cx.listener(move |this, _, _, cx| {
                        let all = BoundsType::ALL;
                        if let Some(s) = this.state.editable_scene_mut()
                            && let Some(i) = s.items.iter_mut().find(|i| i.id == item_id)
                        {
                            let idx = all
                                .iter()
                                .position(|&b| b == i.transform.bounds_type)
                                .unwrap_or(0);
                            i.transform.bounds_type = all[(idx + 1) % all.len()];
                        }
                        this.persist();
                        cx.notify();
                    }),
                )
                .into_any_element(),
                &theme,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1p5()
                    .pt_2()
                    .child(studio_button(
                        "tf-fit",
                        "Fit to Screen",
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.transform_selected("Fit to Screen", |t, w, h| t.fit_to_screen(w, h));
                            cx.notify();
                        }),
                    ))
                    .child(studio_button(
                        "tf-stretch",
                        "Stretch to Screen",
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.transform_selected("Stretch to Screen", |t, w, h| {
                                t.stretch_to_screen(w, h)
                            });
                            cx.notify();
                        }),
                    ))
                    .child(studio_button(
                        "tf-center",
                        "Center",
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.transform_selected("Center to Screen", |t, w, h| {
                                t.center_to_screen(w, h)
                            });
                            cx.notify();
                        }),
                    ))
                    .child(studio_button(
                        "tf-flip-h",
                        "Flip H",
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.transform_selected("Flip Horizontal", |t, _, _| {
                                t.flip_horizontal()
                            });
                            cx.notify();
                        }),
                    ))
                    .child(studio_button(
                        "tf-reset",
                        "Reset",
                        ButtonVariant::Danger,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.transform_selected("Reset Transform", |t, _, _| t.reset());
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element()
    } else {
        div()
            .p_4()
            .text_xs()
            .text_color(theme.text_muted)
            .child("Source no longer exists.")
            .into_any_element()
    };

    let footer = studio_button(
        "tf-close",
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
        "modal-transform",
        "Scene Item Transform",
        560.0,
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
