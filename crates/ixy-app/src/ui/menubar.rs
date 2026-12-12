use crate::app::{ActiveModal, OpenMenu, SettingsTab, StudioApp};
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, rgba,
};
use ixy_theme::StudioTheme;

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let items = [
        ("File", OpenMenu::File),
        ("Edit", OpenMenu::Edit),
        ("View", OpenMenu::View),
        ("Docks", OpenMenu::Docks),
        ("Profile", OpenMenu::Profile),
        ("Scene Collection", OpenMenu::SceneCollection),
        ("Tools", OpenMenu::Tools),
        ("Help", OpenMenu::Help),
    ];

    let mut bar = div()
        .h(px(26.0))
        .w_full()
        .px_2()
        .flex()
        .items_center()
        .gap_1()
        .bg(theme.bg_surface)
        .border_b_1()
        .border_color(theme.border_subtle);

    for (idx, (label, kind)) in items.into_iter().enumerate() {
        let active = app.open_menu == kind;
        let bg = if active {
            theme.accent_subtle
        } else {
            rgba(0x00000000)
        };
        let fg = if active {
            theme.text_primary
        } else {
            theme.text_secondary
        };
        let hover = theme.bg_hover;

        bar = bar.child(
            div()
                .id(("menubar-item", idx))
                .h(px(20.0))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(4.0))
                .bg(bg)
                .text_xs()
                .text_color(fg)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.open_menu = if this.open_menu == kind {
                        OpenMenu::None
                    } else {
                        kind
                    };
                    cx.notify();
                }))
                .child(label),
        );
    }

    bar
}

fn menu_row(
    id: &'static str,
    label: impl Into<SharedString>,
    shortcut: &'static str,
    theme: &StudioTheme,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<Div> {
    let hover = theme.accent_subtle;
    div()
        .id(id)
        .w_full()
        .h(px(26.0))
        .px_2p5()
        .flex()
        .items_center()
        .justify_between()
        .rounded(px(4.0))
        .text_xs()
        .text_color(theme.text_primary)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(on_click)
        .child(label.into())
        .child(
            div()
                .text_xs()
                .text_color(theme.text_muted)
                .child(shortcut),
        )
}

fn menu_sep(theme: &StudioTheme) -> Div {
    div()
        .w_full()
        .h(px(1.0))
        .my_1()
        .bg(theme.border_subtle)
}

pub fn render_dropdown(app: &StudioApp, cx: &mut Context<StudioApp>) -> AnyElement {
    let theme = app.theme;
    let left_offset = match app.open_menu {
        OpenMenu::File => 8.0,
        OpenMenu::Edit => 46.0,
        OpenMenu::View => 84.0,
        OpenMenu::Docks => 126.0,
        OpenMenu::Profile => 176.0,
        OpenMenu::SceneCollection => 232.0,
        OpenMenu::Tools => 342.0,
        OpenMenu::Help => 388.0,
        OpenMenu::None => 8.0,
    };

    let mut panel = div()
        .id("menu-dropdown-panel")
        .w(px(250.0))
        .p_1()
        .flex()
        .flex_col()
        .bg(theme.bg_elevated)
        .border_1()
        .border_color(theme.border)
        .rounded(px(6.0))
        .shadow_xl()
        .on_click(|_, _, cx| cx.stop_propagation());

    match app.open_menu {
        OpenMenu::File => {
            panel = panel
                .child(menu_row(
                    "m-file-rec",
                    "Show Recordings Folder",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.status_message = format!(
                            "Recordings path: {}",
                            this.state.settings.output.simple_recording_path
                        );
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-file-remux",
                    "Remux Recordings...",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::Remux;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-file-settings",
                    "Settings",
                    "Ctrl+,",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_settings(SettingsTab::General);
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-file-exit",
                    "Exit",
                    "Alt+F4",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.persist();
                        cx.quit();
                    }),
                ));
        }
        OpenMenu::Edit => {
            let undo_txt = app
                .undo
                .undo_label()
                .map(|l| format!("Undo: {l}"))
                .unwrap_or_else(|| "Undo".to_string());
            let redo_txt = app
                .undo
                .redo_label()
                .map(|l| format!("Redo: {l}"))
                .unwrap_or_else(|| "Redo".to_string());
            panel = panel
                .child(menu_row(
                    "m-edit-undo",
                    undo_txt,
                    "Ctrl+Z",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.perform_undo();
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-edit-redo",
                    redo_txt,
                    "Ctrl+Y",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.perform_redo();
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-edit-copy-tf",
                    "Copy Transform",
                    "Ctrl+Shift+C",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        if let Some(item) = this.state.selected_item() {
                            this.state.copied_transform = Some(item.transform.clone());
                            this.state.status_message = "Copied source transform.".to_string();
                        }
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-edit-paste-tf",
                    "Paste Transform",
                    "Ctrl+Shift+V",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        if let Some(copied) = this.state.copied_transform.clone() {
                            this.push_undo("Paste Transform");
                            if let Some(item) = this.state.selected_item_mut() {
                                item.transform = copied;
                            }
                            this.persist();
                        }
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-edit-tf-dialog",
                    "Edit Transform...",
                    "Ctrl+E",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        if let Some(id) = this.state.selected_item_id {
                            this.modal = ActiveModal::Transform(id);
                        }
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-edit-fit",
                    "Fit to Screen",
                    "Ctrl+F",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.transform_selected("Fit to Screen", |t, w, h| t.fit_to_screen(w, h));
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-edit-stretch",
                    "Stretch to Screen",
                    "Ctrl+S",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.transform_selected("Stretch to Screen", |t, w, h| {
                            t.stretch_to_screen(w, h)
                        });
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-edit-center",
                    "Center to Screen",
                    "Ctrl+D",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.transform_selected("Center to Screen", |t, w, h| {
                            t.center_to_screen(w, h)
                        });
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-edit-reset",
                    "Reset Transform",
                    "Ctrl+R",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.transform_selected("Reset Transform", |t, _, _| t.reset());
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-edit-adv-audio",
                    "Advanced Audio Properties",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::AdvAudio;
                        cx.notify();
                    }),
                ));
        }
        OpenMenu::View => {
            let studio_lbl = if app.state.preview.studio_mode {
                "✓ Studio Mode"
            } else {
                "  Studio Mode"
            };
            let prev_lbl = if app.state.preview.preview_enabled {
                "✓ Enable Preview"
            } else {
                "  Enable Preview"
            };
            let safe_lbl = if app.state.settings.general.show_safe_areas {
                "✓ Safe Areas (90% / 80%)"
            } else {
                "  Safe Areas (90% / 80%)"
            };
            let grid_lbl = if app.state.settings.general.show_grid {
                "✓ Rule of Thirds Grid"
            } else {
                "  Rule of Thirds Grid"
            };
            panel = panel
                .child(menu_row(
                    "m-view-studio",
                    studio_lbl,
                    "Ctrl+T",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.preview.studio_mode = !this.state.preview.studio_mode;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-view-preview",
                    prev_lbl,
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.preview.preview_enabled = !this.state.preview.preview_enabled;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-view-safe",
                    safe_lbl,
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.settings.general.show_safe_areas =
                            !this.state.settings.general.show_safe_areas;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-view-grid",
                    grid_lbl,
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.settings.general.show_grid =
                            !this.state.settings.general.show_grid;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-view-multiview",
                    "Multiview (Windowed)",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::Multiview;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-view-stats",
                    "Stats",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.stats = !this.state.docks.stats;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ));
        }
        OpenMenu::Docks => {
            let check = |on: bool, name: &str| {
                if on {
                    format!("✓ {name}")
                } else {
                    format!("  {name}")
                }
            };
            panel = panel
                .child(menu_row(
                    "m-dock-lock",
                    check(app.state.docks.docks_locked, "Lock Docks"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.docks_locked = !this.state.docks.docks_locked;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-dock-scenes",
                    check(app.state.docks.scenes, "Scenes"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.scenes = !this.state.docks.scenes;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-dock-sources",
                    check(app.state.docks.sources, "Sources"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.sources = !this.state.docks.sources;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-dock-mixer",
                    check(app.state.docks.audio_mixer, "Audio Mixer"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.audio_mixer = !this.state.docks.audio_mixer;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-dock-trans",
                    check(app.state.docks.transitions, "Scene Transitions"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.transitions = !this.state.docks.transitions;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-dock-ctrl",
                    check(app.state.docks.controls, "Controls"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.controls = !this.state.docks.controls;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-dock-stats",
                    check(app.state.docks.stats, "Stats"),
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks.stats = !this.state.docks.stats;
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ))
                .child(menu_sep(&theme))
                .child(menu_row(
                    "m-dock-reset",
                    "Reset Docks",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.docks = Default::default();
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ));
        }
        OpenMenu::Profile => {
            for (idx, p) in app.state.profiles.iter().enumerate() {
                let p_name = p.clone();
                let label = if p == &app.state.active_profile {
                    format!("● {p}")
                } else {
                    format!("  {p}")
                };
                let id: &'static str = match idx {
                    0 => "m-prof-0",
                    1 => "m-prof-1",
                    _ => "m-prof-2",
                };
                panel = panel.child(menu_row(
                    id,
                    label,
                    "",
                    &theme,
                    cx.listener(move |this, _, _, cx| {
                        this.state.active_profile = p_name.clone();
                        this.state.status_message = format!("Switched profile to {p_name}");
                        this.open_menu = OpenMenu::None;
                        this.persist();
                        cx.notify();
                    }),
                ));
            }
            panel = panel.child(menu_sep(&theme)).child(menu_row(
                "m-prof-new",
                "+ New Profile (Clone Current)",
                "",
                &theme,
                cx.listener(|this, _, _, cx| {
                    let n = format!("Custom Profile {}", this.state.profiles.len() + 1);
                    this.state.profiles.push(n.clone());
                    this.state.active_profile = n;
                    this.open_menu = OpenMenu::None;
                    this.persist();
                    cx.notify();
                }),
            ));
        }
        OpenMenu::SceneCollection => {
            for (idx, c) in app.state.collections.iter().enumerate() {
                let c_name = c.clone();
                let label = if c == &app.state.active_collection {
                    format!("● {c}")
                } else {
                    format!("  {c}")
                };
                let id: &'static str = match idx {
                    0 => "m-col-0",
                    1 => "m-col-1",
                    _ => "m-col-n",
                };
                panel = panel.child(menu_row(
                    id,
                    label,
                    "",
                    &theme,
                    cx.listener(move |this, _, _, cx| {
                        this.state.active_collection = c_name.clone();
                        this.open_menu = OpenMenu::None;
                        this.persist();
                        cx.notify();
                    }),
                ));
            }
            panel = panel.child(menu_sep(&theme)).child(menu_row(
                "m-col-import",
                "Import OBS Scene Collection...",
                "",
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.import_sample_obs_collection();
                    this.open_menu = OpenMenu::None;
                    cx.notify();
                }),
            ));
        }
        OpenMenu::Tools => {
            panel = panel
                .child(menu_row(
                    "m-tools-autoconfig",
                    "Auto-Configuration Wizard",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::AutoConfig(0);
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-tools-plugins",
                    "Plugin Manager",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::Plugins;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-tools-vcam",
                    "Virtual Camera Output",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.engine.toggle_virtual_cam(&mut this.state);
                        this.open_menu = OpenMenu::None;
                        cx.notify();
                    }),
                ));
        }
        OpenMenu::Help => {
            panel = panel
                .child(menu_row(
                    "m-help-logs",
                    "View Current Log",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::LogViewer;
                        cx.notify();
                    }),
                ))
                .child(menu_row(
                    "m-help-about",
                    "About iXy Live Studio",
                    "",
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.open_menu = OpenMenu::None;
                        this.modal = ActiveModal::About;
                        cx.notify();
                    }),
                ));
        }
        OpenMenu::None => {}
    }

    div()
        .absolute()
        .top(px(60.0))
        .left(px(left_offset))
        .child(panel)
        .into_any_element()
}
