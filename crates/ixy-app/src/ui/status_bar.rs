use crate::app::StudioApp;
use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};
use ixy_theme::badge_pill;

fn fmt_hms(sec: u64) -> String {
    let h = sec / 3600;
    let m = (sec % 3600) / 60;
    let s = sec % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn render(app: &StudioApp) -> impl IntoElement {
    let theme = app.theme;
    let tel = &app.state.telemetry;
    let out = &app.state.outputs;

    let drop_pct = if tel.total_net_frames > 0 {
        (tel.dropped_frames as f32 / tel.total_net_frames as f32) * 100.0
    } else {
        0.0
    };
    let health_color = if !out.streaming {
        theme.text_muted
    } else if drop_pct < 1.0 {
        theme.success
    } else if drop_pct < 5.0 {
        theme.warning
    } else {
        theme.danger
    };

    div()
        .h(px(26.0))
        .w_full()
        .px_3()
        .flex()
        .items_center()
        .justify_between()
        .bg(theme.bg_dock_header)
        .border_t_1()
        .border_color(theme.border)
        .text_xs()
        .text_color(theme.text_secondary)
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .text_color(theme.text_muted)
                        .child(app.state.status_message.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(if out.streaming {
                            badge_pill(
                                format!("LIVE {}", fmt_hms(out.stream_elapsed_sec)),
                                theme.live_bg,
                                rgb(0xFFFFFF),
                            )
                        } else {
                            div().child(format!("LIVE: {}", fmt_hms(out.stream_elapsed_sec)))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(if out.recording {
                            badge_pill(
                                format!("REC {}", fmt_hms(out.rec_elapsed_sec)),
                                theme.rec_bg,
                                rgb(0xFFFFFF),
                            )
                        } else {
                            div().child(format!("REC: {}", fmt_hms(out.rec_elapsed_sec)))
                        }),
                )
                .child(format!("CPU: {:.1}%", tel.cpu_percent))
                .child(format!("{:.2} fps", tel.active_fps))
                .child(format!(
                    "Dropped Frames: {} ({:.1}%)",
                    tel.dropped_frames, drop_pct
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(div().size(px(8.0)).rounded(px(2.0)).bg(health_color))
                        .child(format!("{} kb/s", tel.bitrate_kbps)),
                ),
        )
}
