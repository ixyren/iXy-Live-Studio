use ixy_core::{Scene, SourceKind, StudioState};

/// Fast zero-allocation software BGRA preview renderer (`[B, G, R, A]`) for GPUI `RenderImage`.
/// Used when `libobs` is running in standalone mode or before `obs.dll` outputs its first frame.
pub fn render_scene_bgra(
    state: &StudioState,
    scene: &Scene,
    width: u32,
    height: u32,
    tick: u64,
    out_bgra: &mut Vec<u8>,
) {
    let total_bytes = (width as usize) * (height as usize) * 4;
    if out_bgra.len() != total_bytes {
        out_bgra.resize(total_bytes, 0);
    }

    // Clear canvas to deep studio black (#0A0C12)
    for px in out_bgra.chunks_exact_mut(4) {
        px[0] = 0x12; // B
        px[1] = 0x0C; // G
        px[2] = 0x0A; // R
        px[3] = 0xFF; // A
    }

    if state.fade_to_black {
        return;
    }

    let canvas_w = state.settings.video.base_width.max(1) as f32;
    let canvas_h = state.settings.video.base_height.max(1) as f32;
    let sx = width as f32 / canvas_w;
    let sy = height as f32 / canvas_h;

    // Render back-to-front (items[0] is top-most in OBS UI list)
    for item in scene.items.iter().rev() {
        if !item.visible || item.kind.is_audio_only() {
            continue;
        }
        let x0 = ((item.transform.pos_x * sx).round() as i32).clamp(0, width as i32);
        let y0 = ((item.transform.pos_y * sy).round() as i32).clamp(0, height as i32);
        let w = (item.transform.effective_width() * sx).round() as i32;
        let h = (item.transform.effective_height() * sy).round() as i32;
        let x1 = (x0 + w).clamp(0, width as i32);
        let y1 = (y0 + h).clamp(0, height as i32);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }

        match item.kind {
            SourceKind::ColorSource => {
                let hex = item.property_color().unwrap_or(0x1E1B4B);
                let r = ((hex >> 16) & 0xFF) as u8;
                let g = ((hex >> 8) & 0xFF) as u8;
                let b = (hex & 0xFF) as u8;
                fill_rect_bgra(out_bgra, width, x0, y0, x1, y1, [b, g, r, 0xFF]);
            }
            SourceKind::MonitorCapture
            | SourceKind::WindowCapture
            | SourceKind::GameCapture => {
                render_capture_pattern(out_bgra, width, x0, y0, x1, y1, tick, item.kind);
            }
            SourceKind::VideoCaptureDevice => {
                render_webcam_card(out_bgra, width, x0, y0, x1, y1, tick);
            }
            SourceKind::BrowserSource => {
                render_glass_card(out_bgra, width, x0, y0, x1, y1, [0x42, 0x26, 0x1A, 0xEE], [0xF5, 0x9E, 0x0B, 0xFF]);
            }
            SourceKind::MediaSource | SourceKind::ImageSlideShow | SourceKind::ImageSource => {
                render_gradient_card(out_bgra, width, x0, y0, x1, y1, tick);
            }
            SourceKind::TextGdiPlus | SourceKind::TextFreetype2 => {
                let hex = item.property_color().unwrap_or(0xFFFFFF);
                let r = ((hex >> 16) & 0xFF) as u8;
                let g = ((hex >> 8) & 0xFF) as u8;
                let b = (hex & 0xFF) as u8;
                render_text_banner(out_bgra, width, x0, y0, x1, y1, [b, g, r, 0xFF]);
            }
            _ => {
                fill_rect_bgra(out_bgra, width, x0, y0, x1, y1, [0x30, 0x28, 0x24, 0xFF]);
            }
        }
    }
}

fn fill_rect_bgra(
    buf: &mut [u8],
    stride_px: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    bgra: [u8; 4],
) {
    for y in y0..y1 {
        let row = (y as usize) * (stride_px as usize) * 4;
        for x in x0..x1 {
            let idx = row + (x as usize) * 4;
            buf[idx..idx + 4].copy_from_slice(&bgra);
        }
    }
}

fn render_capture_pattern(
    buf: &mut [u8],
    stride_px: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    tick: u64,
    kind: SourceKind,
) {
    let w = (x1 - x0).max(1) as f32;
    let h = (y1 - y0).max(1) as f32;
    let scan_y = ((tick as i32 * 4) % (y1 - y0).max(1)) + y0;

    let accent = match kind {
        SourceKind::GameCapture => (40.0_f32, 160.0_f32, 230.0_f32),
        SourceKind::WindowCapture => (90.0, 200.0, 140.0),
        _ => (70.0, 140.0, 245.0),
    };

    for y in y0..y1 {
        let ny = (y - y0) as f32 / h;
        let row = (y as usize) * (stride_px as usize) * 4;
        let is_scan = (y - scan_y).abs() <= 1;
        for x in x0..x1 {
            let nx = (x - x0) as f32 / w;
            let grid = ((x - x0) % 48 == 0) || ((y - y0) % 48 == 0);
            let mut r = (18.0 + nx * 24.0 + ny * 18.0) as u8;
            let mut g = (22.0 + ny * 30.0) as u8;
            let mut b = (34.0 + nx * 42.0) as u8;
            if grid {
                r = r.saturating_add(16);
                g = g.saturating_add(20);
                b = b.saturating_add(30);
            }
            if is_scan {
                r = (r as f32 * 0.6 + accent.0 * 0.4) as u8;
                g = (g as f32 * 0.6 + accent.1 * 0.4) as u8;
                b = (b as f32 * 0.6 + accent.2 * 0.4) as u8;
            }
            let idx = row + (x as usize) * 4;
            buf[idx] = b;
            buf[idx + 1] = g;
            buf[idx + 2] = r;
            buf[idx + 3] = 0xFF;
        }
    }
}

fn render_webcam_card(
    buf: &mut [u8],
    stride_px: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    tick: u64,
) {
    let w = (x1 - x0).max(1) as f32;
    let h = (y1 - y0).max(1) as f32;
    let pulse = (((tick as f32) * 0.08).sin() * 0.5 + 0.5) * 18.0;
    for y in y0..y1 {
        let ny = (y - y0) as f32 / h;
        let row = (y as usize) * (stride_px as usize) * 4;
        let border = y < y0 + 2 || y >= y1 - 2;
        for x in x0..x1 {
            let nx = (x - x0) as f32 / w;
            let idx = row + (x as usize) * 4;
            if border || x < x0 + 2 || x >= x1 - 2 {
                buf[idx] = 0xF5;
                buf[idx + 1] = 0x9E;
                buf[idx + 2] = 0x3B;
                buf[idx + 3] = 0xFF;
            } else {
                // Studio silhouette glow
                let dx = nx - 0.5;
                let dy = ny - 0.42;
                let dist = (dx * dx + dy * dy).sqrt();
                let glow = (1.0 - dist * 1.4).clamp(0.0, 1.0);
                buf[idx] = (48.0 + glow * 80.0 + pulse) as u8;
                buf[idx + 1] = (34.0 + glow * 52.0) as u8;
                buf[idx + 2] = (30.0 + glow * 45.0) as u8;
                buf[idx + 3] = 0xFF;
            }
        }
    }
}

fn render_glass_card(
    buf: &mut [u8],
    stride_px: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    fill: [u8; 4],
    border: [u8; 4],
) {
    for y in y0..y1 {
        let row = (y as usize) * (stride_px as usize) * 4;
        let is_y_border = y < y0 + 2 || y >= y1 - 2;
        for x in x0..x1 {
            let idx = row + (x as usize) * 4;
            let is_border = is_y_border || x < x0 + 2 || x >= x1 - 2;
            buf[idx..idx + 4].copy_from_slice(if is_border { &border } else { &fill });
        }
    }
}

fn render_gradient_card(
    buf: &mut [u8],
    stride_px: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    tick: u64,
) {
    let w = (x1 - x0).max(1) as f32;
    let h = (y1 - y0).max(1) as f32;
    let shift = ((tick as f32) * 0.03).sin() * 20.0;
    for y in y0..y1 {
        let ny = (y - y0) as f32 / h;
        let row = (y as usize) * (stride_px as usize) * 4;
        for x in x0..x1 {
            let nx = (x - x0) as f32 / w;
            let idx = row + (x as usize) * 4;
            buf[idx] = (75.0 + nx * 110.0 + shift).clamp(0.0, 255.0) as u8;
            buf[idx + 1] = (28.0 + ny * 60.0).clamp(0.0, 255.0) as u8;
            buf[idx + 2] = (54.0 + (1.0 - nx) * 90.0).clamp(0.0, 255.0) as u8;
            buf[idx + 3] = 0xFF;
        }
    }
}

fn render_text_banner(
    buf: &mut [u8],
    stride_px: u32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    accent: [u8; 4],
) {
    let bar_h = ((y1 - y0) / 5).max(4);
    for y in y0..y1 {
        let row = (y as usize) * (stride_px as usize) * 4;
        let is_accent = y - y0 < bar_h;
        for x in x0..x1 {
            let idx = row + (x as usize) * 4;
            if is_accent && (x - x0) < ((x1 - x0) * 2 / 3) {
                buf[idx..idx + 4].copy_from_slice(&accent);
            } else {
                buf[idx] = 0x26;
                buf[idx + 1] = 0x1E;
                buf[idx + 2] = 0x18;
                buf[idx + 3] = 0xE6;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_expected_bgra_frame_size() {
        let state = StudioState::default_studio();
        let scene = state.program_scene().unwrap();
        let mut buf = Vec::new();
        render_scene_bgra(&state, scene, 320, 180, 12, &mut buf);
        assert_eq!(buf.len(), 320 * 180 * 4);
        assert_eq!(buf[3], 0xFF);
    }
}
