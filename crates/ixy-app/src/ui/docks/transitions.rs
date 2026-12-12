use crate::app::StudioApp;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgba,
};
use ixy_theme::{ButtonVariant, dock_frame, icon_button, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let active_tr = app.state.active_transition().cloned();
    let active_id = app.state.active_transition_id;
    let fade_black = app.state.fade_to_black;

    let mut tr_list = div().flex().flex_col().gap_1();
    for (idx, tr) in app.state.transitions.iter().enumerate() {
        let tid = tr.id;
        let is_active = tid == active_id;
        let hover = theme.bg_hover;
        tr_list = tr_list.child(
            div()
                .id(("trans-item", idx))
                .w_full()
                .h(px(24.0))
                .px_2()
                .rounded(px(4.0))
                .bg(if is_active {
                    theme.accent_subtle
                } else {
                    rgba(0x00000000)
                })
                .border_1()
                .border_color(if is_active {
                    theme.accent
                } else {
                    rgba(0x00000000)
                })
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.active_transition_id = tid;
                    this.persist();
                    cx.notify();
                }))
                .child(tr.name.clone())
                .child(
                    div()
                        .text_color(theme.text_muted)
                        .child(format!("{}ms", tr.duration_ms)),
                ),
        );
    }

    let dur = active_tr.as_ref().map(|t| t.duration_ms).unwrap_or(300);

    let body = div()
        .flex_1()
        .p_2()
        .flex()
        .flex_col()
        .justify_between()
        .gap_2()
        .child(tr_list)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_secondary)
                                .child("Duration"),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(icon_button(
                                    "trans-dur-dec",
                                    "−",
                                    false,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(t) = this.state.active_transition_mut() {
                                            t.duration_ms = t.duration_ms.saturating_sub(50);
                                        }
                                        this.persist();
                                        cx.notify();
                                    }),
                                ))
                                .child(
                                    div()
                                        .w(px(52.0))
                                        .text_xs()
                                        .text_center()
                                        .child(format!("{dur} ms")),
                                )
                                .child(icon_button(
                                    "trans-dur-inc",
                                    "+",
                                    false,
                                    &theme,
                                    cx.listener(|this, _, _, cx| {
                                        if let Some(t) = this.state.active_transition_mut() {
                                            t.duration_ms = (t.duration_ms + 50).min(5000);
                                        }
                                        this.persist();
                                        cx.notify();
                                    }),
                                )),
                        ),
                )
                .child(studio_button(
                    "trans-ftb",
                    if fade_black {
                        "Fade to Black (ON)"
                    } else {
                        "Fade to Black"
                    },
                    if fade_black {
                        ButtonVariant::Danger
                    } else {
                        ButtonVariant::Secondary
                    },
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.fade_to_black = !this.state.fade_to_black;
                        cx.notify();
                    }),
                )),
        )
        .into_any_element();

    dock_frame("Scene Transitions", None, body, &theme)
}
