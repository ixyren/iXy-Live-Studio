pub mod audio_mixer;
pub mod controls;
pub mod scenes;
pub mod sources;
pub mod stats;
pub mod transitions;

use crate::app::StudioApp;
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};

pub fn render_dock_strip(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let docks = &app.state.docks;
    let mut row = div().h(px(262.0)).w_full().flex().gap_1p5();

    if docks.scenes {
        row = row.child(div().w(px(210.0)).h_full().child(scenes::render(app, cx)));
    }
    if docks.sources {
        row = row.child(div().w(px(265.0)).h_full().child(sources::render(app, cx)));
    }
    if docks.audio_mixer {
        row = row.child(div().flex_1().min_w(px(280.0)).h_full().child(audio_mixer::render(app, cx)));
    }
    if docks.transitions {
        row = row.child(div().w(px(210.0)).h_full().child(transitions::render(app, cx)));
    }
    if docks.controls {
        row = row.child(div().w(px(225.0)).h_full().child(controls::render(app, cx)));
    }
    if docks.stats {
        row = row.child(div().w(px(240.0)).h_full().child(stats::render(app, cx)));
    }

    row
}
