use crate::app::{ActiveModal, LogFilter, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
};
use ixy_obs::LogLevel;
use ixy_theme::{ButtonVariant, modal_backdrop, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let filter = app.log_filter;
    let logs = app.engine.logs();

    let filters_bar = div()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(theme.border)
        .flex()
        .items_center()
        .gap_1p5()
        .child(studio_button(
            "log-f-all",
            "All",
            if filter == LogFilter::All {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.log_filter = LogFilter::All;
                cx.notify();
            }),
        ))
        .child(studio_button(
            "log-f-info",
            "Info",
            if filter == LogFilter::Info {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.log_filter = LogFilter::Info;
                cx.notify();
            }),
        ))
        .child(studio_button(
            "log-f-warn",
            "Warnings",
            if filter == LogFilter::Warning {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.log_filter = LogFilter::Warning;
                cx.notify();
            }),
        ))
        .child(studio_button(
            "log-f-err",
            "Errors",
            if filter == LogFilter::Error {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.log_filter = LogFilter::Error;
                cx.notify();
            }),
        ));

    let mut rows = div()
        .id("log-viewer-scroll")
        .flex_1()
        .min_h_0()
        .p_3()
        .overflow_y_scroll()
        .bg(theme.bg_input)
        .flex()
        .flex_col()
        .gap_1();

    for entry in logs.iter().rev() {
        let keep = match filter {
            LogFilter::All => true,
            LogFilter::Info => entry.level == LogLevel::Info,
            LogFilter::Warning => entry.level == LogLevel::Warning,
            LogFilter::Error => entry.level == LogLevel::Error,
        };
        if !keep {
            continue;
        }
        let color = match entry.level {
            LogLevel::Error => theme.danger,
            LogLevel::Warning => theme.warning,
            LogLevel::Info => theme.text_primary,
            LogLevel::Debug => theme.text_muted,
        };
        rows = rows.child(
            div()
                .text_xs()
                .text_color(color)
                .child(format!("[{}] {}", entry.timestamp, entry.message)),
        );
    }

    let body = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(filters_bar)
        .child(rows)
        .into_any_element();

    let footer = studio_button(
        "log-close",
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
        "modal-logs",
        "Current Session Log",
        760.0,
        480.0,
        body,
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
