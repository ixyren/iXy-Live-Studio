# iXy Live Studio `v2.0.0`

**Complete OBS Studio 33.0.3 Interface Rewrite in Pure Rust + GPUI**

Reemplazo completo y optimización absoluta de la interfaz de [OBS Studio](https://github.com/obsproject/obs-studio) (`v33.0.3`) reescrita en **Rust (Edition 2024)** y renderizada nativamente en GPU mediante **GPUI 0.3.0 (DirectX 11)**, eliminando el árbol de widgets C++/Qt6 para ofrecer renderizado fluido a 60–120 FPS, consumo mínimo de CPU/RAM y enlace dinámico FFI con `libobs` (`obs.dll`).

> **Version Continuity (`v1.1.0` → `v2.0.0`)**: Continues the `ixyren/iXy-Live-Studio` release series (`v0.1.0`..`v1.1.0` → **`v2.0.0`**) as a clean architectural reboot built directly around OBS Studio's `libobs` 33.0.3 ABI and GPUI.

---

## Architecture

```text
iXy Live Studio v2.0.0 (Cargo Workspace)
├── crates/ixy-core    — Domain model, 8-section OBS Settings, Scene Graph, Transforms,
│                        Undo/Redo stack (50 steps), Atomic JSON persistence & OBS JSON importer
├── crates/ixy-obs     — Dynamic libobs 33.0.3 FFI loader (obs.dll), raw BGRA video callback,
│                        lock-free atomic stereo volmeters (OBS ballistics), fallback BGRA compositor
├── crates/ixy-theme   — 7 built-in themes (iXy Obsidian, OBS Yami, Dark, Rachni, Acri, Grey, Light)
│                        + GPUI component primitives (dock frames, toggles, studio buttons, modals)
└── crates/ixy-app     — Native GPUI 0.3.0 desktop application (`ixy-live-studio`)
```

---

## Feature Parity & GPU Optimizations

- **Menu Bar & Keyboard Shortcuts**: `File`, `Edit` (Undo/Redo `Ctrl+Z`/`Ctrl+Y`, Copy/Paste/Edit Transform, Fit `Ctrl+F`, Stretch `Ctrl+S`, Center `Ctrl+D`, Reset `Ctrl+R`, Advanced Audio), `View` (Studio Mode `Ctrl+T`, Safe Areas 90%/80%, Rule-of-Thirds Grid, Multiview, Stats), `Docks`, `Profile`, `Scene Collection` (including **OBS Studio `.json` Scene Collection Importer**), `Tools` (Auto-Configuration Wizard, Plugin Manager, Virtual Camera), `Help` (Log Viewer, About).
- **Program Canvas & Studio Mode**:
  - Live GPU-textured `RenderImage` viewport with automatic `window.drop_image()` lifecycle management (zero DirectX 11 texture atlas leaks).
  - Studio Mode split view (Editable Preview + interactive Transition / T-Bar panel + Live Program).
  - Interactive vector source bounding boxes with 8 resize handles, drag-to-move with magnetic edge/center snapping, Safe Area guides, and Rule-of-Thirds grid.
- **Dynamic Source Context Toolbar**: Contextual actions (`Properties`, `Filters`, `Transform`, visibility/lock toggles, Media playback controls, Browser cache refresh, Color swatch, Capture cursor toggle).
- **6 Studio Docks**:
  1. **Scenes** — List & Grid view toggle, Add/Remove/Duplicate/Reorder, live `PGM`/`PVW` badges.
  2. **Sources** — Category badges, color tag stripes, visibility/lock toggles, Add/Remove/Properties/Filters/Reorder.
  3. **Audio Mixer** — Horizontal & Vertical layout toggle, 60 FPS GPU-painted stereo dBFS meters (`-60..0 dB` green/yellow/red + 1.5s peak hold), interactive faders, mute, mono & monitoring badges.
  4. **Scene Transitions** — Cut, Fade, Swipe, Slide, Stinger, Fade to Color, Luma Wipe, duration stepper, Fade to Black.
  5. **Controls** — Streaming, Recording (+ Pause), Replay Buffer (+ Save Replay), Virtual Camera, Studio Mode, Settings, Exit.
  6. **Stats** — Real-time CPU %, process RAM, free disk GB, Active FPS, Render Time ms, Missed/Skipped/Dropped frames, Output Bitrate + GPU sparkline.
- **All 12 OBS Modals**:
  - **8-Tab Settings** (`General`, `Stream`, `Output` Simple/Advanced, `Audio`, `Video`, `Hotkeys`, `Accessibility`, `Advanced`)
  - **Advanced Audio Properties** (Volume, Mono, Balance, Sync Offset, Monitoring, Tracks 1–6)
  - **Categorized Add Source Picker** (all 16 OBS 33.0.3 input IDs)
  - **Source Properties**, **Audio/Video & Effect Filters**, **Edit Transform**
  - **Windowed Multiview**, **Remux Recordings (MKV/FLV → MP4 via FFmpeg)**, **Auto-Configuration Wizard**, **Plugin Manager**, **Session Log Viewer**, **About**

---

## Build & Run (Windows 11 x64)

### Prerequisites
- **Rust** `1.100+` (`x86_64-pc-windows-msvc`) + MSVC Build Tools 2022
- *(Optional for live `libobs` backend)* **OBS Studio 33.0.3** installed at `C:\Program Files\obs-studio\` (or pass `--obs-path <dir>` / `OBS_STUDIO_PATH`)

### Commands
```powershell
# Run full unit & integration test suite
cargo test --workspace

# Build optimized release binary
cargo build --release

# Check version
.\target\release\ixy-live-studio.exe --version

# Run headless engine + OBS 33.0.3 FFI self-check
.\target\release\ixy-live-studio.exe --self-check

# Launch the GPUI Studio UI
.\target\release\ixy-live-studio.exe
```

---

## Changelog

- **v2.0.0** — Complete rewrite of the OBS Studio 33.0.3 frontend in Rust + GPUI (`ixy-core`, `ixy-obs`, `ixy-theme`, `ixy-app`).
- **v1.1.0** — Legacy wgpu/egui studio release.

## License
`GPL-2.0-or-later` (matching OBS Studio / `libobs`).
