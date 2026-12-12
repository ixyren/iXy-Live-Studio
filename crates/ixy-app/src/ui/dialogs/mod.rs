pub mod about;
pub mod add_source;
pub mod adv_audio;
pub mod auto_config;
pub mod filters;
pub mod log_viewer;
pub mod multiview;
pub mod plugins;
pub mod properties;
pub mod remux;
pub mod settings;
pub mod transform;

use crate::app::{ActiveModal, StudioApp};
use gpui::{AnyElement, Context, IntoElement};

pub fn render_active_modal(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    match app.modal {
        ActiveModal::None => gpui::div().into_any_element(),
        ActiveModal::Settings(tab) => settings::render(app, tab, cx).into_any_element(),
        ActiveModal::AddSource => add_source::render(app, cx).into_any_element(),
        ActiveModal::Properties(id) => properties::render(app, id, cx).into_any_element(),
        ActiveModal::Filters(id) => filters::render(app, id, cx).into_any_element(),
        ActiveModal::Transform(id) => transform::render(app, id, cx).into_any_element(),
        ActiveModal::AdvAudio => adv_audio::render(app, cx).into_any_element(),
        ActiveModal::Multiview => multiview::render(app, cx).into_any_element(),
        ActiveModal::Remux => remux::render(app, cx).into_any_element(),
        ActiveModal::AutoConfig(step) => auto_config::render(app, step, cx).into_any_element(),
        ActiveModal::Plugins => plugins::render(app, cx).into_any_element(),
        ActiveModal::LogViewer => log_viewer::render(app, cx).into_any_element(),
        ActiveModal::About => about::render(app, cx).into_any_element(),
    }
}
