use crate::settings::ObsSettings;
use crate::state::{
    AudioChannel, DockVisibility, PreviewSettings, Scene, SceneItem, SourceKind, StudioState,
    Transform, TransitionItem, TransitionKind,
};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct StoragePaths {
    pub root: PathBuf,
    pub settings_file: PathBuf,
    pub profiles_dir: PathBuf,
    pub collections_dir: PathBuf,
}

impl StoragePaths {
    pub fn default_appdata() -> Self {
        let base = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("iXyLiveStudio");
        Self::from_root(base)
    }

    pub fn from_root(root: PathBuf) -> Self {
        Self {
            settings_file: root.join("global.json"),
            profiles_dir: root.join("profiles"),
            collections_dir: root.join("scene_collections"),
            root,
        }
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        fs::create_dir_all(&self.root)?;
        fs::create_dir_all(&self.profiles_dir)?;
        fs::create_dir_all(&self.collections_dir)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileData {
    pub name: String,
    pub settings: ObsSettings,
    pub docks: DockVisibility,
    pub preview: PreviewSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneCollectionData {
    pub name: String,
    pub scenes: Vec<Scene>,
    pub program_scene_id: Uuid,
    pub preview_scene_id: Uuid,
    pub audio_channels: Vec<AudioChannel>,
    pub transitions: Vec<TransitionItem>,
    pub active_transition_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GlobalConfig {
    active_profile: String,
    active_collection: String,
    settings: ObsSettings,
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path).or_else(|_| {
        fs::copy(&tmp, path)?;
        fs::remove_file(&tmp)
    })?;
    Ok(())
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn save_settings(paths: &StoragePaths, state: &StudioState) -> Result<()> {
    paths.ensure_dirs()?;
    let global = GlobalConfig {
        active_profile: state.active_profile.clone(),
        active_collection: state.active_collection.clone(),
        settings: state.settings.clone(),
    };
    let json = serde_json::to_vec_pretty(&global)?;
    atomic_write(&paths.settings_file, &json)?;
    save_profile(paths, state)?;
    save_scene_collection(paths, state)?;
    Ok(())
}

pub fn save_profile(paths: &StoragePaths, state: &StudioState) -> Result<()> {
    paths.ensure_dirs()?;
    let profile = ProfileData {
        name: state.active_profile.clone(),
        settings: state.settings.clone(),
        docks: state.docks.clone(),
        preview: state.preview.clone(),
    };
    let path = paths
        .profiles_dir
        .join(format!("{}.json", sanitize_filename(&state.active_profile)));
    atomic_write(&path, &serde_json::to_vec_pretty(&profile)?)?;
    Ok(())
}

pub fn save_scene_collection(paths: &StoragePaths, state: &StudioState) -> Result<()> {
    paths.ensure_dirs()?;
    let col = SceneCollectionData {
        name: state.active_collection.clone(),
        scenes: state.scenes.clone(),
        program_scene_id: state.program_scene_id,
        preview_scene_id: state.preview_scene_id,
        audio_channels: state.audio_channels.clone(),
        transitions: state.transitions.clone(),
        active_transition_id: state.active_transition_id,
    };
    let path = paths.collections_dir.join(format!(
        "{}.json",
        sanitize_filename(&state.active_collection)
    ));
    atomic_write(&path, &serde_json::to_vec_pretty(&col)?)?;
    Ok(())
}

pub fn load_or_default_state(paths: &StoragePaths) -> StudioState {
    let mut state = StudioState::default_studio();
    let Ok(raw_global) = fs::read_to_string(&paths.settings_file) else {
        return state;
    };
    if let Ok(global) = serde_json::from_str::<GlobalConfig>(&raw_global) {
        state.active_profile = global.active_profile;
        state.active_collection = global.active_collection;
        state.settings = global.settings;
    }

    let profile_path = paths
        .profiles_dir
        .join(format!("{}.json", sanitize_filename(&state.active_profile)));
    if let Ok(raw_profile) = fs::read_to_string(profile_path)
        && let Ok(profile) = serde_json::from_str::<ProfileData>(&raw_profile)
    {
        state.settings = profile.settings;
        state.docks = profile.docks;
        state.preview = profile.preview;
    }

    let col_path = paths.collections_dir.join(format!(
        "{}.json",
        sanitize_filename(&state.active_collection)
    ));
    if let Ok(raw_col) = fs::read_to_string(col_path)
        && let Ok(col) = serde_json::from_str::<SceneCollectionData>(&raw_col)
        && !col.scenes.is_empty()
    {
        state.scenes = col.scenes;
        state.program_scene_id = col.program_scene_id;
        state.preview_scene_id = col.preview_scene_id;
        if !col.audio_channels.is_empty() {
            state.audio_channels = col.audio_channels;
        }
        if !col.transitions.is_empty() {
            state.transitions = col.transitions;
            state.active_transition_id = col.active_transition_id;
        }
        state.selected_item_id = state
            .editable_scene()
            .and_then(|s| s.items.first().map(|i| i.id));
    }

    state
}

/// Imports an official OBS Studio `scene_collections/*.json` file into `SceneCollectionData`.
pub fn import_obs_scene_collection_json(raw_json: &str) -> Result<SceneCollectionData> {
    let root: Value =
        serde_json::from_str(raw_json).context("Invalid OBS Studio scene collection JSON")?;
    let col_name = root
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Imported OBS Collection")
        .to_string();

    let sources = root
        .get("sources")
        .and_then(|v| v.as_array())
        .context("Missing 'sources' array in OBS collection JSON")?;

    let mut source_lookup: HashMap<String, &Value> = HashMap::new();
    for src in sources {
        if let Some(name) = src.get("name").and_then(|v| v.as_str()) {
            source_lookup.insert(name.to_string(), src);
        }
    }

    let mut scenes = Vec::new();
    let mut audio_channels = Vec::new();

    for src in sources {
        let id_str = src.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if id_str == "scene" {
            let scene_name = src
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("Scene")
                .to_string();
            let mut scene = Scene::new(scene_name);
            if let Some(items) = src
                .get("settings")
                .and_then(|s| s.get("items"))
                .and_then(|v| v.as_array())
            {
                for item in items.iter().rev() {
                    let item_name = item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Source");
                    let visible = item.get("visible").and_then(|v| v.as_bool()).unwrap_or(true);
                    let locked = item.get("locked").and_then(|v| v.as_bool()).unwrap_or(false);
                    let pos = item.get("pos");
                    let scale = item.get("scale");
                    let bounds = item.get("bounds");
                    let crop = item.get("crop");
                    let src_meta = source_lookup.get(item_name);
                    let kind = src_meta
                        .and_then(|m| m.get("id").and_then(|v| v.as_str()))
                        .map(SourceKind::from_obs_id)
                        .unwrap_or(SourceKind::ImageSource);

                    let transform = Transform {
                        pos_x: pos
                            .and_then(|p| p.get("x"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0) as f32,
                        pos_y: pos
                            .and_then(|p| p.get("y"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0) as f32,
                        width: bounds
                            .and_then(|b| b.get("x"))
                            .and_then(|v| v.as_f64())
                            .filter(|&w| w > 1.0)
                            .unwrap_or(1280.0) as f32,
                        height: bounds
                            .and_then(|b| b.get("y"))
                            .and_then(|v| v.as_f64())
                            .filter(|&h| h > 1.0)
                            .unwrap_or(720.0) as f32,
                        scale_x: scale
                            .and_then(|s| s.get("x"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(1.0) as f32,
                        scale_y: scale
                            .and_then(|s| s.get("y"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(1.0) as f32,
                        rotation: item.get("rot").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        crop_left: crop
                            .and_then(|c| c.get("left"))
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        crop_right: crop
                            .and_then(|c| c.get("right"))
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        crop_top: crop
                            .and_then(|c| c.get("top"))
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        crop_bottom: crop
                            .and_then(|c| c.get("bottom"))
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        ..Default::default()
                    };

                    let mut scene_item = SceneItem::new(item_name, kind, transform);
                    scene_item.visible = visible;
                    scene_item.locked = locked;
                    scene.items.push(scene_item);
                }
            }
            scenes.push(scene);
        } else {
            let kind = SourceKind::from_obs_id(id_str);
            if kind.has_audio() {
                let name = src
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or(kind.display_name());
                let muted = src.get("muted").and_then(|v| v.as_bool()).unwrap_or(false);
                let mut ch = AudioChannel::new(name, kind);
                ch.muted = muted;
                audio_channels.push(ch);
            }
        }
    }

    if scenes.is_empty() {
        scenes.push(Scene::new("Scene"));
    }
    if audio_channels.is_empty() {
        audio_channels.push(AudioChannel::new(
            "Desktop Audio",
            SourceKind::AudioOutputCapture,
        ));
        audio_channels.push(AudioChannel::new("Mic/Aux", SourceKind::AudioInputCapture));
    }

    let current_name = root.get("current_scene").and_then(|v| v.as_str());
    let program_scene_id = current_name
        .and_then(|n| scenes.iter().find(|s| s.name == n))
        .unwrap_or(&scenes[0])
        .id;
    let preview_scene_id = root
        .get("current_preview_scene")
        .and_then(|v| v.as_str())
        .and_then(|n| scenes.iter().find(|s| s.name == n))
        .map(|s| s.id)
        .unwrap_or(program_scene_id);

    let t_cut = TransitionItem::new("Cut", TransitionKind::Cut, 0);
    let t_fade = TransitionItem::new("Fade", TransitionKind::Fade, 300);
    let active_transition_id = t_fade.id;

    Ok(SceneCollectionData {
        name: col_name,
        scenes,
        program_scene_id,
        preview_scene_id,
        audio_channels,
        transitions: vec![t_cut, t_fade],
        active_transition_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::UndoStack;
    use tempfile::TempDir;

    #[test]
    fn settings_and_state_roundtrip() {
        let dir = TempDir::new().unwrap();
        let paths = StoragePaths::from_root(dir.path().to_path_buf());
        let mut state = StudioState::default_studio();
        state.settings.video.base_width = 2560;
        state.settings.video.base_height = 1440;
        state.settings.output.simple_video_bitrate_kbps = 9000;
        state.docks.stats = true;

        save_settings(&paths, &state).unwrap();
        let loaded = load_or_default_state(&paths);
        assert_eq!(loaded.settings.video.base_width, 2560);
        assert_eq!(loaded.settings.video.base_height, 1440);
        assert_eq!(loaded.settings.output.simple_video_bitrate_kbps, 9000);
        assert!(loaded.docks.stats);
        assert_eq!(loaded.scenes.len(), state.scenes.len());
    }

    #[test]
    fn import_official_obs_scene_collection() {
        let sample = r#"{
            "name": "OBS 33 Test",
            "current_scene": "Main",
            "sources": [
                { "name": "Mic/Aux", "id": "wasapi_input_capture", "muted": true },
                { "name": "Screen", "id": "monitor_capture" },
                {
                    "name": "Main",
                    "id": "scene",
                    "settings": {
                        "items": [
                            {
                                "name": "Screen",
                                "visible": true,
                                "locked": false,
                                "pos": { "x": 10.0, "y": 20.0 },
                                "scale": { "x": 1.0, "y": 1.0 },
                                "bounds": { "x": 1920.0, "y": 1080.0 },
                                "crop": { "left": 5, "right": 5, "top": 0, "bottom": 0 }
                            }
                        ]
                    }
                }
            ]
        }"#;
        let col = import_obs_scene_collection_json(sample).unwrap();
        assert_eq!(col.name, "OBS 33 Test");
        assert_eq!(col.scenes.len(), 1);
        assert_eq!(col.scenes[0].items.len(), 1);
        assert_eq!(col.scenes[0].items[0].kind, SourceKind::MonitorCapture);
        assert_eq!(col.scenes[0].items[0].transform.pos_x, 10.0);
        assert!(col.audio_channels.iter().any(|a| a.name == "Mic/Aux" && a.muted));
    }

    #[test]
    fn undo_redo_and_transforms() {
        let mut state = StudioState::default_studio();
        let mut stack = UndoStack::new(50);
        let initial_count = state.scenes.len();

        stack.push("Add Scene", &state);
        state.add_scene("New Scene");
        assert_eq!(state.scenes.len(), initial_count + 1);
        assert!(stack.can_undo());

        stack.undo(&mut state).unwrap();
        assert_eq!(state.scenes.len(), initial_count);
        assert!(stack.can_redo());

        stack.redo(&mut state).unwrap();
        assert_eq!(state.scenes.len(), initial_count + 1);

        let mut tf = Transform {
            width: 1280.0,
            height: 720.0,
            ..Default::default()
        };
        tf.fit_to_screen(1920.0, 1080.0);
        assert!((tf.scale_x - 1.5).abs() < 0.01);
        tf.rotate_90_cw();
        assert_eq!(tf.rotation, 90.0);
        tf.flip_horizontal();
        assert!(tf.scale_x < 0.0);
    }
}
