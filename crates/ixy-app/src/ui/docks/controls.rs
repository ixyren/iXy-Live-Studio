use crate::app::{SettingsTab, StudioApp};
use gpui::{Context, IntoElement, ParentElement, Styled, div};
use ixy_theme::{ButtonVariant, dock_frame, studio_button};

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let out = &app.state.outputs;
    let studio_mode = app.state.preview.studio_mode;
    let replay_enabled = app.state.settings.output.replay_buffer_enabled;

    let mut body = div().flex_1().p_2().flex().flex_col().gap_1p5();

    body = body.child(studio_button(
        "ctrl-stream",
        if out.streaming {
            "Stop Streaming"
        } else {
            "Start Streaming"
        },
        if out.streaming {
            ButtonVariant::LiveActive
        } else {
            ButtonVariant::Secondary
        },
        &theme,
        cx.listener(|this, _, _, cx| {
            this.engine.toggle_streaming(&mut this.state);
            cx.notify();
        }),
    ));

    let mut rec_row = div().w_full().flex().items_center().gap_1().child(
        div().flex_1().child(studio_button(
            "ctrl-record",
            if out.recording {
                "Stop Recording"
            } else {
                "Start Recording"
            },
            if out.recording {
                ButtonVariant::RecActive
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.engine.toggle_recording(&mut this.state);
                cx.notify();
            }),
        )),
    );
    if out.recording {
        rec_row = rec_row.child(studio_button(
            "ctrl-record-pause",
            if out.record_paused { "▶" } else { "⏸" },
            ButtonVariant::Secondary,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.engine.toggle_record_pause(&mut this.state);
                cx.notify();
            }),
        ));
    }
    body = body.child(rec_row);

    if replay_enabled {
        let mut rpl_row = div().w_full().flex().items_center().gap_1().child(
            div().flex_1().child(studio_button(
                "ctrl-replay",
                if out.replay_buffer {
                    "Stop Replay Buffer"
                } else {
                    "Start Replay Buffer"
                },
                if out.replay_buffer {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.engine.toggle_replay_buffer(&mut this.state);
                    cx.notify();
                }),
            )),
        );
        if out.replay_buffer {
            rpl_row = rpl_row.child(studio_button(
                "ctrl-save-replay",
                if out.replay_saved_flash > 0 {
                    "Saved!"
                } else {
                    "Save"
                },
                ButtonVariant::Primary,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.engine.save_replay(&mut this.state);
                    cx.notify();
                }),
            ));
        }
        body = body.child(rpl_row);
    }

    body = body
        .child(studio_button(
            "ctrl-vcam",
            if out.virtual_cam {
                "Stop Virtual Camera"
            } else {
                "Start Virtual Camera"
            },
            if out.virtual_cam {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.engine.toggle_virtual_cam(&mut this.state);
                cx.notify();
            }),
        ))
        .child(studio_button(
            "ctrl-studio-mode",
            if studio_mode {
                "Studio Mode (ON)"
            } else {
                "Studio Mode"
            },
            if studio_mode {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            &theme,
            cx.listener(|this, _, _, cx| {
                this.state.preview.studio_mode = !this.state.preview.studio_mode;
                cx.notify();
            }),
        ))
        .child(studio_button(
            "ctrl-settings",
            "Settings",
            ButtonVariant::Secondary,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.open_settings(SettingsTab::General);
                cx.notify();
            }),
        ))
        .child(studio_button(
            "ctrl-exit",
            "Exit",
            ButtonVariant::Ghost,
            &theme,
            cx.listener(|this, _, _, cx| {
                this.persist();
                cx.quit();
            }),
        ));

    dock_frame("Controls", None, body.into_any_element(), &theme)
}
