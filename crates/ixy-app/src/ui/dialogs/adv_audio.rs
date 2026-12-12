use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use ixy_theme::{ButtonVariant, icon_button, modal_backdrop, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;

    let header = div()
        .w_full()
        .px_3()
        .py_2()
        .bg(theme.bg_dock_header)
        .border_b_1()
        .border_color(theme.border)
        .flex()
        .items_center()
        .gap_2()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.text_secondary)
        .child(div().w(px(160.0)).child("Name"))
        .child(div().w(px(105.0)).child("Volume (dB)"))
        .child(div().w(px(62.0)).child("Mono"))
        .child(div().w(px(96.0)).child("Balance"))
        .child(div().w(px(105.0)).child("Sync Offset"))
        .child(div().w(px(155.0)).child("Audio Monitoring"))
        .child(div().flex_1().child("Tracks (1 - 6)"));

    let mut rows = div()
        .id("adv-audio-scroll")
        .flex_1()
        .min_h_0()
        .p_3()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_1p5();

    for (idx, ch) in app.state.audio_channels.iter().enumerate() {
        let cid = ch.id;
        let mut tracks_row = div().flex_1().flex().items_center().gap_1();
        for t in 0..6 {
            let active = ch.tracks[t];
            tracks_row = tracks_row.child(icon_button(
                ("adv-trk", idx * 10 + t),
                format!("{}", t + 1),
                active,
                &theme,
                cx.listener(move |this, _, _, cx| {
                    if let Some(c) = this.state.audio_channels.iter_mut().find(|c| c.id == cid) {
                        c.tracks[t] = !c.tracks[t];
                    }
                    this.persist();
                    cx.notify();
                }),
            ));
        }

        rows = rows.child(
            div()
                .w_full()
                .px_2()
                .py_1p5()
                .rounded(px(5.0))
                .bg(theme.bg_elevated)
                .border_1()
                .border_color(theme.border_subtle)
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .child(
                    div()
                        .w(px(160.0))
                        .truncate()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(ch.name.clone()),
                )
                .child(
                    div()
                        .w(px(105.0))
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon_button(
                            ("adv-vol-dec", idx),
                            "−",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(c) =
                                    this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                                {
                                    c.volume_db = (c.volume_db - 1.5).max(-60.0);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(div().w(px(46.0)).text_center().child(format!("{:.1}", ch.volume_db)))
                        .child(icon_button(
                            ("adv-vol-inc", idx),
                            "+",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(c) =
                                    this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                                {
                                    c.volume_db = (c.volume_db + 1.5).min(0.0);
                                }
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    div().w(px(62.0)).child(studio_button(
                        ("adv-mono", idx),
                        if ch.mono { "Mono" } else { "Stereo" },
                        if ch.mono {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Secondary
                        },
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(c) =
                                this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                            {
                                c.mono = !c.mono;
                            }
                            this.persist();
                            cx.notify();
                        }),
                    )),
                )
                .child(
                    div()
                        .w(px(96.0))
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon_button(
                            ("adv-bal-l", idx),
                            "L",
                            ch.balance < -0.1,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(c) =
                                    this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                                {
                                    c.balance = (c.balance - 0.25).max(-1.0);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(div().w(px(34.0)).text_center().child(format!("{:.1}", ch.balance)))
                        .child(icon_button(
                            ("adv-bal-r", idx),
                            "R",
                            ch.balance > 0.1,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(c) =
                                    this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                                {
                                    c.balance = (c.balance + 0.25).min(1.0);
                                }
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    div()
                        .w(px(105.0))
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon_button(
                            ("adv-sync-dec", idx),
                            "−",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(c) =
                                    this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                                {
                                    c.sync_offset_ms = (c.sync_offset_ms - 10).max(-500);
                                }
                                cx.notify();
                            }),
                        ))
                        .child(
                            div()
                                .w(px(46.0))
                                .text_center()
                                .child(format!("{}ms", ch.sync_offset_ms)),
                        )
                        .child(icon_button(
                            ("adv-sync-inc", idx),
                            "+",
                            false,
                            &theme,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(c) =
                                    this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                                {
                                    c.sync_offset_ms = (c.sync_offset_ms + 10).min(2000);
                                }
                                cx.notify();
                            }),
                        )),
                )
                .child(
                    div().w(px(155.0)).child(studio_button(
                        ("adv-mon", idx),
                        ch.monitoring.label(),
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(c) =
                                this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                            {
                                c.monitoring = c.monitoring.next();
                            }
                            this.persist();
                            cx.notify();
                        }),
                    )),
                )
                .child(tracks_row),
        );
    }

    let body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(header)
        .child(rows)
        .into_any_element();

    let footer = studio_button(
        "adv-audio-close",
        "Close",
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
        "modal-adv-audio",
        "Advanced Audio Properties",
        920.0,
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
