mod app;
mod ui;

use app::StudioApp;
use gpui::{App, AppContext, Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use ixy_core::{StoragePaths, load_or_default_state};
use ixy_obs::ObsEngine;
use std::path::PathBuf;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

struct CliArgs {
    show_version: bool,
    self_check: bool,
    force_standalone: bool,
    obs_path: Option<PathBuf>,
}

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut out = CliArgs {
        show_version: false,
        self_check: false,
        force_standalone: false,
        obs_path: None,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => out.show_version = true,
            "--self-check" => out.self_check = true,
            "--no-obs" => out.force_standalone = true,
            "--obs-path" => {
                if let Some(p) = args.next() {
                    out.obs_path = Some(PathBuf::from(p));
                }
            }
            _ => {}
        }
    }
    out
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = parse_args();
    if cli.show_version {
        println!("iXy Live Studio v{APP_VERSION}");
        return;
    }

    let storage = StoragePaths::default_appdata();
    let mut state = load_or_default_state(&storage);

    if cli.self_check {
        let mut engine = ObsEngine::initialize(&state, cli.obs_path.as_deref(), cli.force_standalone);
        let report = engine.self_check(&mut state);
        println!(
            "{}",
            serde_json::to_string_pretty(&report).unwrap_or_else(|_| format!("{report:?}"))
        );
        engine.shutdown();
        return;
    }

    let obs_path = cli.obs_path.clone();
    let force_standalone = cli.force_standalone;

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1480.0), px(920.0)), cx);
        let title = format!("iXy Live Studio v{APP_VERSION}");

        let obs_path_inner = obs_path.clone();
        let storage_inner = storage.clone();

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                focus: true,
                show: true,
                ..Default::default()
            },
            move |window, cx| {
                let engine = ObsEngine::initialize(
                    &state,
                    obs_path_inner.as_deref(),
                    force_standalone,
                );
                cx.new(|cx| StudioApp::new(state, engine, storage_inner, window, cx))
            },
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
