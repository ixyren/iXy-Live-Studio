use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Bounds, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, canvas, div, fill, point, prelude::FluentBuilder, px, rgb,
    size,
};
use ixy_obs::audio_meter::db_to_meter_norm;
use ixy_theme::{StudioTheme, badge_pill, dock_frame, icon_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let vertical = app.state.docks.mixer_vertical;

    let header_actions = div()
        .flex()
        .items_center()
        .gap_1()
        .child(icon_button(
            "mixer-layout-toggle",
            if vertical { "⊟" } else { "⊞" },
            vertical,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.state.docks.mixer_vertical = !this.state.docks.mixer_vertical;
                cx.notify();
            }),
        ))
        .child(icon_button(
            "mixer-adv-audio",
            "⚙",
            false,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.modal = ActiveModal::AdvAudio;
                cx.notify();
            }),
        ))
        .into_any_element();

    let mut list = div()
        .id("audio-mixer-scroll")
        .flex_1()
        .min_h_0()
        .p_2()
        .overflow_y_scroll()
        .flex()
        .gap_2();

    if vertical {
        list = list.flex_row();
    } else {
        list = list.flex_col();
    }

    for (idx, ch) in app.state.audio_channels.iter().enumerate() {
        if ch.hidden {
            continue;
        }
        let cid = ch.id;
        let levels = app.engine.audio_levels(cid);
        let db_text = if ch.muted || ch.volume_db <= -60.0 {
            "-∞ dB".to_string()
        } else {
            format!("{:.1} dB", ch.volume_db)
        };
        let fader_norm = ch.fader_norm();

        let meter_bar = render_stereo_meter(
            levels.peak_l,
            levels.peak_r,
            levels.peak_hold_l,
            levels.peak_hold_r,
            ch.muted,
            &theme,
        );

        let fader_track = div()
            .id(("mixer-fader", idx))
            .flex_1()
            .h(px(14.0))
            .flex()
            .items_center()
            .relative()
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, _, cx| {
                    // Cycle/adjust volume gently or compute relative shift; users also have -/+ steppers
                    let _ = ev;
                    if let Some(c) = this.state.audio_channels.iter_mut().find(|c| c.id == cid) {
                        let next = (c.fader_norm() + 0.1).rem_euclid(1.05).min(1.0);
                        c.set_fader_norm(next);
                    }
                    cx.notify();
                }),
            )
            .child(
                div()
                    .w_full()
                    .h(px(4.0))
                    .rounded(px(2.0))
                    .bg(theme.bg_input)
                    .border_1()
                    .border_color(theme.border),
            )
            .child(
                div()
                    .absolute()
                    .left(px((fader_norm * 130.0).clamp(0.0, 130.0)))
                    .w(px(10.0))
                    .h(px(14.0))
                    .rounded(px(3.0))
                    .bg(if ch.muted {
                        theme.text_muted
                    } else {
                        theme.accent
                    })
                    .border_1()
                    .border_color(rgb(0xFFFFFF)),
            );

        let mut card = div()
            .p_1p5()
            .rounded(px(5.0))
            .bg(theme.bg_elevated)
            .border_1()
            .border_color(theme.border_subtle)
            .flex()
            .flex_col()
            .gap_1();

        if vertical {
            card = card.w(px(148.0)).h_full();
        } else {
            card = card.w_full();
        }

        card = card
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(ch.name.clone()),
                            )
                            .when(ch.mono, |d| {
                                d.child(badge_pill("MONO", theme.bg_input, theme.text_muted))
                            })
                            .child(badge_pill(
                                ch.monitoring.short_label(),
                                theme.bg_input,
                                theme.text_secondary,
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if ch.muted {
                                theme.danger
                            } else {
                                theme.text_secondary
                            })
                            .child(db_text),
                    ),
            )
            .child(meter_bar)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .child(icon_button(
                        ("mixer-vol-down", idx),
                        "−",
                        false,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(c) =
                                this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                            {
                                c.volume_db = (c.volume_db - 2.0).max(-60.0);
                            }
                            this.persist();
                            cx.notify();
                        }),
                    ))
                    .child(fader_track)
                    .child(icon_button(
                        ("mixer-vol-up", idx),
                        "+",
                        false,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(c) =
                                this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                            {
                                c.volume_db = (c.volume_db + 2.0).min(0.0);
                            }
                            this.persist();
                            cx.notify();
                        }),
                    ))
                    .child(icon_button(
                        ("mixer-mute", idx),
                        if ch.muted { "🔇" } else { "🔊" },
                        ch.muted,
                        &theme,
                        cx.listener(move |this, _, _, cx| {
                            if let Some(c) =
                                this.state.audio_channels.iter_mut().find(|c| c.id == cid)
                            {
                                c.muted = !c.muted;
                            }
                            this.persist();
                            cx.notify();
                        }),
                    )),
            );

        list = list.child(card);
    }

    dock_frame(
        "Audio Mixer",
        Some(header_actions),
        list.into_any_element(),
        &theme,
    )
}

fn render_stereo_meter(
    peak_l: f32,
    peak_r: f32,
    hold_l: f32,
    hold_r: f32,
    muted: bool,
    theme: &StudioTheme,
) -> gpui::Div {
    let norm_l = if muted { 0.0 } else { db_to_meter_norm(peak_l) };
    let norm_r = if muted { 0.0 } else { db_to_meter_norm(peak_r) };
    let norm_hl = if muted { 0.0 } else { db_to_meter_norm(hold_l) };
    let norm_hr = if muted { 0.0 } else { db_to_meter_norm(hold_r) };
    let bg = theme.meter_bg;
    let green = theme.meter_green;
    let yellow = theme.meter_yellow;
    let red = theme.meter_red;

    let meter = canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<gpui::Pixels>, _, window, _cx| {
            let x0: f32 = bounds.origin.x.into();
            let y0: f32 = bounds.origin.y.into();
            let w: f32 = bounds.size.width.into();
            let h: f32 = bounds.size.height.into();
            if w <= 2.0 || h <= 2.0 {
                return;
            }
            window.paint_quad(fill(bounds, bg));

            let bar_h = ((h - 2.0) * 0.5).max(3.0);
            for (ch_idx, (norm, hold)) in [(norm_l, norm_hl), (norm_r, norm_hr)].into_iter().enumerate() {
                let by = y0 + ch_idx as f32 * (bar_h + 2.0);
                let fill_w = w * norm;
                // -60..-20 dB (0.0..0.667) green, -20..-9 dB (0.667..0.85) yellow, -9..0 dB red
                let g_end = fill_w.min(w * 0.667);
                if g_end > 0.0 {
                    window.paint_quad(fill(
                        Bounds::new(point(px(x0), px(by)), size(px(g_end), px(bar_h))),
                        green,
                    ));
                }
                if fill_w > w * 0.667 {
                    let y_start = w * 0.667;
                    let y_end = fill_w.min(w * 0.85);
                    window.paint_quad(fill(
                        Bounds::new(
                            point(px(x0 + y_start), px(by)),
                            size(px((y_end - y_start).max(0.0)), px(bar_h)),
                        ),
                        yellow,
                    ));
                }
                if fill_w > w * 0.85 {
                    let r_start = w * 0.85;
                    window.paint_quad(fill(
                        Bounds::new(
                            point(px(x0 + r_start), px(by)),
                            size(px((fill_w - r_start).max(0.0)), px(bar_h)),
                        ),
                        red,
                    ));
                }
                if hold > 0.02 {
                    let hx = (x0 + w * hold - 2.0).max(x0);
                    window.paint_quad(fill(
                        Bounds::new(point(px(hx), px(by)), size(px(2.0), px(bar_h))),
                        rgb(0xFFFFFF),
                    ));
                }
            }
        },
    )
    .w_full()
    .h(px(12.0));

    div().w_full().h(px(12.0)).rounded(px(2.0)).overflow_hidden().child(meter)
}
