use crate::app::{ActiveModal, StudioApp};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb,
};
use ixy_theme::{ButtonVariant, badge_pill, modal_backdrop, section_heading, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let modules = &app.engine.info.loaded_modules;

    let mut list = div()
        .id("plugins-scroll")
        .flex_1()
        .min_h_0()
        .p_4()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(section_heading(
            format!(
                "Loaded OBS Studio Modules ({}) · Encoders ({}) · Inputs ({})",
                modules.len(),
                app.engine.info.encoder_types.len(),
                app.engine.info.input_types.len()
            ),
            &theme,
        ));

    if modules.is_empty() {
        list = list.child(
            div()
                .p_3()
                .text_xs()
                .text_color(theme.text_muted)
                .child("Running in Standalone Engine mode. Launch without --no-obs when OBS Studio 33.0.3 is installed to enumerate all native DLL modules."),
        );
    } else {
        for m in modules {
            list = list.child(
                div()
                    .w_full()
                    .px_2p5()
                    .py_1p5()
                    .rounded(px(5.0))
                    .bg(theme.bg_elevated)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(m.name.clone()),
                            )
                            .child(
                                div()
                                    .text_color(theme.text_muted)
                                    .child(format!("{} — {}", m.file_name, m.description)),
                            ),
                    )
                    .child(badge_pill("Loaded", theme.success, rgb(0xFFFFFF))),
            );
        }
    }

    let footer = studio_button(
        "plugins-close",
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
        "modal-plugins",
        "Plugin Manager",
        740.0,
        520.0,
        list.into_any_element(),
        Some(footer),
        &theme,
        cx.listener(|this, _, _, cx| {
            this.modal = ActiveModal::None;
            cx.notify();
        }),
    )
}
