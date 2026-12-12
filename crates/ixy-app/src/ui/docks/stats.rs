use crate::app::StudioApp;
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use ixy_theme::{StudioTheme, dock_frame, icon_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let tel = &app.state.telemetry;

    let stat_row = |label: &'static str, val: String, theme: &StudioTheme| {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .text_xs()
            .child(div().text_color(theme.text_muted).child(label))
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(val),
            )
    };

    let header_actions = icon_button(
        "stats-close-btn",
        "✕",
        false,
        &theme,
        cx.listener(|this, _, _, cx| {
            this.state.docks.stats = false;
            cx.notify();
        }),
    )
    .into_any_element();

    let mut sparkline = div()
        .w_full()
        .h(px(26.0))
        .p_1()
        .rounded(px(4.0))
        .bg(theme.bg_input)
        .flex()
        .items_end()
        .gap(px(2.0));

    let max_fps = tel.target_fps.max(1.0) as f32;
    for &f in tel.fps_history.iter().rev().take(24).rev() {
        let ratio = (f / max_fps).clamp(0.1, 1.0);
        sparkline = sparkline.child(
            div()
                .flex_1()
                .h(px(ratio * 18.0))
                .rounded(px(1.0))
                .bg(if ratio > 0.9 {
                    theme.success
                } else {
                    theme.warning
                }),
        );
    }

    let body = div()
        .flex_1()
        .p_2()
        .flex()
        .flex_col()
        .gap_1()
        .child(stat_row("CPU Usage", format!("{:.1}%", tel.cpu_percent), &theme))
        .child(stat_row("Memory Usage", format!("{:.1} MB", tel.memory_mb), &theme))
        .child(stat_row("Disk Free", format!("{:.1} GB", tel.free_disk_gb), &theme))
        .child(stat_row("Active FPS", format!("{:.2} / {:.0}", tel.active_fps, tel.target_fps), &theme))
        .child(stat_row("Render Time", format!("{:.2} ms", tel.avg_render_time_ms), &theme))
        .child(stat_row(
            "Missed / Skipped",
            format!("{} / {}", tel.missed_frames, tel.skipped_frames),
            &theme,
        ))
        .child(stat_row("Dropped Frames", format!("{}", tel.dropped_frames), &theme))
        .child(stat_row("Output Bitrate", format!("{} kb/s", tel.bitrate_kbps), &theme))
        .child(sparkline)
        .into_any_element();

    dock_frame("Stats", Some(header_actions), body, &theme)
}
