use crate::ui;
use gpui::{
    Context, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    RenderImage, StatefulInteractiveElement, Styled, Window, div,
};
use image::{Frame, ImageBuffer, Rgba};
use ixy_core::{
    ObsSettings, SourceKind, StoragePaths, StudioState, ThemeId, Transform, UndoStack,
    import_obs_scene_collection_json, save_settings,
};
use ixy_obs::{LogLevel, ObsEngine, PreviewFrame};
use ixy_theme::StudioTheme;
use smallvec::smallvec;
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Stream,
    Output,
    Audio,
    Video,
    Hotkeys,
    Accessibility,
    Advanced,
}

impl SettingsTab {
    pub const ALL: &'static [SettingsTab] = &[
        SettingsTab::General,
        SettingsTab::Stream,
        SettingsTab::Output,
        SettingsTab::Audio,
        SettingsTab::Video,
        SettingsTab::Hotkeys,
        SettingsTab::Accessibility,
        SettingsTab::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Stream => "Stream",
            SettingsTab::Output => "Output",
            SettingsTab::Audio => "Audio",
            SettingsTab::Video => "Video",
            SettingsTab::Hotkeys => "Hotkeys",
            SettingsTab::Accessibility => "Accessibility",
            SettingsTab::Advanced => "Advanced",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMenu {
    None,
    File,
    Edit,
    View,
    Docks,
    Profile,
    SceneCollection,
    Tools,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Settings(SettingsTab),
    AddSource,
    Properties(Uuid),
    Filters(Uuid),
    Transform(Uuid),
    AdvAudio,
    Multiview,
    Remux,
    AutoConfig(u8),
    Plugins,
    LogViewer,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFilter {
    All,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct CanvasDragState {
    pub item_id: Uuid,
    pub start_mouse_x: f32,
    pub start_mouse_y: f32,
    pub start_pos_x: f32,
    pub start_pos_y: f32,
}

pub struct StudioApp {
    pub state: StudioState,
    pub engine: ObsEngine,
    pub theme: StudioTheme,
    pub storage: StoragePaths,
    pub undo: UndoStack,
    pub focus_handle: FocusHandle,
    pub open_menu: OpenMenu,
    pub modal: ActiveModal,
    pub settings_draft: ObsSettings,
    pub show_stream_key: bool,
    pub log_filter: LogFilter,
    pub remux_input_path: String,
    pub remux_output_path: String,
    pub remux_status: String,
    pub auto_config_goal: u8,
    pub program_image: Option<Arc<RenderImage>>,
    pub preview_image: Option<Arc<RenderImage>>,
    pub last_program_seq: u64,
    pub last_preview_seq: u64,
    pub pending_drop_images: Vec<Arc<RenderImage>>,
    pub drag_item: Option<CanvasDragState>,
    pub dragging_tbar: bool,
}

impl StudioApp {
    pub fn new(
        state: StudioState,
        engine: ObsEngine,
        storage: StoragePaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let theme = StudioTheme::from_id(state.settings.general.theme);
        let settings_draft = state.settings.clone();
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let mut app = Self {
            state,
            engine,
            theme,
            storage,
            undo: UndoStack::new(50),
            focus_handle,
            open_menu: OpenMenu::None,
            modal: ActiveModal::None,
            settings_draft,
            show_stream_key: false,
            log_filter: LogFilter::All,
            remux_input_path: String::new(),
            remux_output_path: String::new(),
            remux_status: "Select an MKV/FLV recording to remux losslessly to MP4.".to_string(),
            auto_config_goal: 0,
            program_image: None,
            preview_image: None,
            last_program_seq: 0,
            last_preview_seq: 0,
            pending_drop_images: Vec::new(),
            drag_item: None,
            dragging_tbar: false,
        };

        app.refresh_video_textures();

        // 60 Hz background refresh loop for audio meters, live video frames, and telemetry.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let keep_going = this.update(cx, |app, cx| {
                    app.engine.tick(&mut app.state);
                    app.refresh_video_textures();
                    cx.notify();
                });
                if keep_going.is_err() {
                    break;
                }
            }
        })
        .detach();

        app
    }

    fn frame_to_render_image(frame: &PreviewFrame) -> Option<Arc<RenderImage>> {
        if frame.width == 0 || frame.height == 0 || frame.bgra.is_empty() {
            return None;
        }
        let buf: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_raw(frame.width, frame.height, frame.bgra.clone())?;
        let img_frame = Frame::new(buf);
        Some(Arc::new(RenderImage::new(smallvec![img_frame])))
    }

    pub fn refresh_video_textures(&mut self) {
        if !self.state.preview.preview_enabled {
            return;
        }
        let (p_seq, p_frame) = self.engine.latest_program_frame();
        if p_seq != self.last_program_seq
            && let Some(new_img) = Self::frame_to_render_image(&p_frame)
        {
            if let Some(old) = self.program_image.replace(new_img) {
                self.pending_drop_images.push(old);
            }
            self.last_program_seq = p_seq;
        }

        if self.state.preview.studio_mode {
            let (pv_seq, pv_frame) = self.engine.latest_preview_frame();
            if pv_seq != self.last_preview_seq
                && let Some(new_img) = Self::frame_to_render_image(&pv_frame)
            {
                if let Some(old) = self.preview_image.replace(new_img) {
                    self.pending_drop_images.push(old);
                }
                self.last_preview_seq = pv_seq;
            }
        }
    }

    pub fn persist(&mut self) {
        if let Err(err) = save_settings(&self.storage, &self.state) {
            self.engine
                .push_log(LogLevel::Error, format!("Failed saving state: {err:#}"));
        }
    }

    pub fn set_theme(&mut self, id: ThemeId) {
        self.state.settings.general.theme = id;
        self.theme = StudioTheme::from_id(id);
        self.persist();
    }

    pub fn push_undo(&mut self, label: impl Into<String>) {
        self.undo.push(label, &self.state);
    }

    pub fn perform_undo(&mut self) {
        if let Some(label) = self.undo.undo(&mut self.state) {
            self.state.status_message = format!("Undo: {label}");
            self.engine.sync_meters_from_state(&self.state);
            self.persist();
        }
    }

    pub fn perform_redo(&mut self) {
        if let Some(label) = self.undo.redo(&mut self.state) {
            self.state.status_message = format!("Redo: {label}");
            self.engine.sync_meters_from_state(&self.state);
            self.persist();
        }
    }

    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_draft = self.state.settings.clone();
        self.open_menu = OpenMenu::None;
        self.modal = ActiveModal::Settings(tab);
    }

    pub fn apply_settings_draft(&mut self) {
        self.state.settings = self.settings_draft.clone();
        self.theme = StudioTheme::from_id(self.state.settings.general.theme);
        self.state.status_message = "Settings applied.".to_string();
        self.engine
            .push_log(LogLevel::Info, "Studio settings saved.");
        self.persist();
    }

    pub fn add_scene_auto(&mut self) {
        let next_num = self.state.scenes.len() + 1;
        let name = format!("Scene {next_num}");
        self.push_undo(format!("Add Scene '{name}'"));
        self.state.add_scene(name);
        self.persist();
    }

    pub fn remove_active_scene(&mut self) {
        let id = self.state.editable_scene_id();
        self.push_undo("Remove Scene");
        if self.state.remove_scene(id) {
            self.persist();
        }
    }

    pub fn add_source(&mut self, kind: SourceKind) {
        let count = self
            .state
            .editable_scene()
            .map(|s| s.items.iter().filter(|i| i.kind == kind).count())
            .unwrap_or(0)
            + 1;
        let name = if count == 1 {
            kind.display_name().to_string()
        } else {
            format!("{} {count}", kind.display_name())
        };
        self.push_undo(format!("Add {name}"));
        self.state.add_source_to_active_scene(name, kind);
        self.engine.sync_meters_from_state(&self.state);
        self.modal = ActiveModal::None;
        self.persist();
    }

    pub fn remove_selected_source(&mut self) {
        if let Some(id) = self.state.selected_item_id {
            self.push_undo("Remove Source");
            if self.state.remove_item(id) {
                self.engine.sync_meters_from_state(&self.state);
                self.persist();
            }
        }
    }

    pub fn transform_selected(&mut self, label: &str, f: impl FnOnce(&mut Transform, f32, f32)) {
        let bw = self.state.settings.video.base_width as f32;
        let bh = self.state.settings.video.base_height as f32;
        if self.state.selected_item().is_some() {
            self.push_undo(label);
            if let Some(item) = self.state.selected_item_mut() {
                f(&mut item.transform, bw, bh);
            }
            self.persist();
        }
    }

    pub fn import_sample_obs_collection(&mut self) {
        let sample = r#"{
            "name": "OBS Imported Broadcast",
            "current_scene": "Main Stream",
            "sources": [
                { "name": "Desktop Audio", "id": "wasapi_output_capture", "muted": false },
                { "name": "Studio Mic", "id": "wasapi_input_capture", "muted": false },
                { "name": "Game Capture", "id": "game_capture" },
                { "name": "Webcam", "id": "dshow_input" },
                {
                    "name": "Main Stream",
                    "id": "scene",
                    "settings": {
                        "items": [
                            {
                                "name": "Game Capture",
                                "visible": true,
                                "locked": false,
                                "pos": { "x": 0.0, "y": 0.0 },
                                "scale": { "x": 1.0, "y": 1.0 },
                                "bounds": { "x": 1920.0, "y": 1080.0 }
                            },
                            {
                                "name": "Webcam",
                                "visible": true,
                                "locked": false,
                                "pos": { "x": 1440.0, "y": 720.0 },
                                "scale": { "x": 1.0, "y": 1.0 },
                                "bounds": { "x": 440.0, "y": 320.0 }
                            }
                        ]
                    }
                }
            ]
        }"#;
        if let Ok(col) = import_obs_scene_collection_json(sample) {
            self.push_undo("Import OBS Scene Collection");
            self.state.active_collection = col.name.clone();
            if !self.state.collections.contains(&col.name) {
                self.state.collections.push(col.name.clone());
            }
            self.state.scenes = col.scenes;
            self.state.program_scene_id = col.program_scene_id;
            self.state.preview_scene_id = col.preview_scene_id;
            self.state.audio_channels = col.audio_channels;
            self.state.transitions = col.transitions;
            self.state.active_transition_id = col.active_transition_id;
            self.state.selected_item_id = self
                .state
                .editable_scene()
                .and_then(|s| s.items.first().map(|i| i.id));
            self.engine.sync_meters_from_state(&self.state);
            self.state.status_message = format!("Imported collection '{}'", col.name);
            self.persist();
        }
    }

    pub fn handle_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.to_lowercase();
        let ctrl = ev.keystroke.modifiers.control;

        if key == "escape" {
            self.open_menu = OpenMenu::None;
            self.modal = ActiveModal::None;
            cx.notify();
            return;
        }

        if ctrl && key == "z" {
            self.perform_undo();
        } else if ctrl && key == "y" {
            self.perform_redo();
        } else if ctrl && key == "," {
            self.open_settings(SettingsTab::General);
        } else if ctrl && key == "e" {
            if let Some(id) = self.state.selected_item_id {
                self.modal = ActiveModal::Transform(id);
            }
        } else if ctrl && key == "f" {
            self.transform_selected("Fit to Screen", |t, w, h| t.fit_to_screen(w, h));
        } else if ctrl && key == "s" {
            self.transform_selected("Stretch to Screen", |t, w, h| t.stretch_to_screen(w, h));
        } else if ctrl && key == "d" {
            self.transform_selected("Center to Screen", |t, w, h| t.center_to_screen(w, h));
        } else if ctrl && key == "r" {
            self.transform_selected("Reset Transform", |t, _, _| t.reset());
        } else if ctrl && key == "t" {
            self.state.preview.studio_mode = !self.state.preview.studio_mode;
        } else if key == "delete" || key == "backspace" {
            if self.modal == ActiveModal::None {
                self.remove_selected_source();
            }
        } else if key == "space" && self.state.preview.studio_mode && self.modal == ActiveModal::None {
            self.state.execute_studio_transition();
        }
        cx.notify();
    }
}

impl Render for StudioApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Safely release replaced GPU texture frames inside the window render pass
        for old in self.pending_drop_images.drain(..) {
            let _ = window.drop_image(old);
        }

        let theme = self.theme;
        let show_toolbar = self.state.docks.context_toolbar;
        let show_status = self.state.docks.status_bar;

        let mut root = div()
            .id("ixy-studio-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_click(cx.listener(|this, _, _, cx| {
                if this.open_menu != OpenMenu::None {
                    this.open_menu = OpenMenu::None;
                    cx.notify();
                }
            }))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(theme.bg_base)
            .text_color(theme.text_primary)
            .child(ui::titlebar::render(self, cx))
            .child(ui::menubar::render(self, cx));

        if show_toolbar {
            root = root.child(ui::context_toolbar::render(self, cx));
        }

        // Main Workspace: Preview Viewport + Dock Grid
        root = root
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .p_1p5()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(ui::preview::render(self, cx))
                    .child(ui::docks::render_dock_strip(self, cx)),
            );

        if show_status {
            root = root.child(ui::status_bar::render(self));
        }

        if self.open_menu != OpenMenu::None {
            root = root.child(ui::menubar::render_dropdown(self, cx));
        }

        if self.modal != ActiveModal::None {
            root = root.child(ui::dialogs::render_active_modal(self, cx));
        }

        root
    }
}
