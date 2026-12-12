use crate::app::{CanvasDragState, StudioApp};
use gpui::{
    AnyElement, BorderStyle, Bounds, Context, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Point, RenderImage, Size, Styled, StyledImage, canvas, div, fill, img, outline,
    point, px, quad, rgb, rgba, size,
};
use ixy_core::{PreviewScalingMode, Scene, StudioState};
use ixy_theme::{ButtonVariant, badge_pill, icon_button, studio_button};
use std::sync::Arc;

pub fn render(app: &StudioApp, cx: &mut Context<StudioApp>) -> impl IntoElement {
    let theme = app.theme;
    let studio_mode = app.state.preview.studio_mode;
    let scaling = app.state.preview.scaling_mode;
    let locked = app.state.preview.locked;
    let preview_enabled = app.state.preview.preview_enabled;

    let toolbar = div()
        .h(px(28.0))
        .w_full()
        .px_2()
        .flex()
        .items_center()
        .justify_between()
        .bg(theme.bg_dock_header)
        .border_b_1()
        .border_color(theme.border_subtle)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(if studio_mode {
                            "Studio Mode (Preview | Transition | Program)"
                        } else {
                            "Program Canvas"
                        }),
                )
                .child(badge_pill(
                    format!(
                        "{}x{} @ {}fps",
                        app.state.settings.video.base_width,
                        app.state.settings.video.base_height,
                        app.state.settings.video.fps_num
                    ),
                    theme.accent_subtle,
                    theme.accent_hover,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(studio_button(
                    "prev-scale-cycle",
                    format!("Scale: {}", scaling.label()),
                    ButtonVariant::Ghost,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        let all = PreviewScalingMode::ALL;
                        let idx = all
                            .iter()
                            .position(|&m| m == this.state.preview.scaling_mode)
                            .unwrap_or(0);
                        this.state.preview.scaling_mode = all[(idx + 1) % all.len()];
                        cx.notify();
                    }),
                ))
                .child(icon_button(
                    "prev-safe-toggle",
                    "⊞",
                    app.state.settings.general.show_safe_areas,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.settings.general.show_safe_areas =
                            !this.state.settings.general.show_safe_areas;
                        cx.notify();
                    }),
                ))
                .child(icon_button(
                    "prev-grid-toggle",
                    "#",
                    app.state.settings.general.show_grid,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.settings.general.show_grid =
                            !this.state.settings.general.show_grid;
                        cx.notify();
                    }),
                ))
                .child(icon_button(
                    "prev-lock-toggle",
                    if locked { "🔒" } else { "🔓" },
                    locked,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.preview.locked = !this.state.preview.locked;
                        cx.notify();
                    }),
                ))
                .child(icon_button(
                    "prev-enable-toggle",
                    if preview_enabled { "👁" } else { "⊘" },
                    preview_enabled,
                    &theme,
                    cx.listener(|this, _, _, cx| {
                        this.state.preview.preview_enabled = !this.state.preview.preview_enabled;
                        cx.notify();
                    }),
                )),
        );

    let body: AnyElement = if !preview_enabled {
        div()
            .flex_1()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x07090D))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .text_color(theme.text_muted)
                            .child("Preview Disabled (Low-Overhead Mode)"),
                    )
                    .child(studio_button(
                        "prev-re-enable",
                        "Enable Preview",
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.state.preview.preview_enabled = true;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element()
    } else if studio_mode {
        let preview_scene = app.state.preview_scene().cloned();
        let program_scene = app.state.program_scene().cloned();
        let tbar = app.state.preview.t_bar_position;
        let active_tr_name = app
            .state
            .active_transition()
            .map(|t| format!("{} ({}ms)", t.name, t.duration_ms))
            .unwrap_or_else(|| "Transition".to_string());

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_2()
            .flex()
            .items_stretch()
            .gap_2()
            .bg(rgb(0x07090D))
            .child(render_viewport_pane(
                "preview-pane",
                "PREVIEW (EDITABLE)",
                rgb(0x3B82F6),
                app.preview_image.clone().or_else(|| app.program_image.clone()),
                preview_scene.as_ref(),
                &app.state,
                true,
                cx,
            ))
            .child(
                div()
                    .w(px(136.0))
                    .h_full()
                    .px_2()
                    .py_3()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_2p5()
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(theme.border)
                    .rounded(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text_secondary)
                            .child(active_tr_name),
                    )
                    .child(studio_button(
                        "studio-transition-btn",
                        "Transition →",
                        ButtonVariant::Primary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.state.execute_studio_transition();
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(format!("T-Bar: {:.0}%", tbar * 100.0)),
                    )
                    .child(
                        div()
                            .id("studio-tbar-track")
                            .w(px(18.0))
                            .h(px(120.0))
                            .rounded(px(999.0))
                            .bg(theme.bg_input)
                            .border_1()
                            .border_color(theme.border)
                            .relative()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &gpui::MouseDownEvent, _, cx| {
                                    this.dragging_tbar = true;
                                    // Step T-bar smoothly on click
                                    let next = if this.state.preview.t_bar_position < 0.5 {
                                        0.5
                                    } else {
                                        0.0
                                    };
                                    this.state.preview.t_bar_position = next;
                                    let _ = ev;
                                    cx.notify();
                                }),
                            )
                            .child(
                                div()
                                    .w(px(16.0))
                                    .h(px(14.0))
                                    .rounded(px(4.0))
                                    .bg(theme.accent)
                                    .mt(px(tbar * 102.0)),
                            ),
                    )
                    .child(studio_button(
                        "studio-cut-btn",
                        "Quick Cut",
                        ButtonVariant::Secondary,
                        &theme,
                        cx.listener(|this, _, _, cx| {
                            this.state.program_scene_id = this.state.preview_scene_id;
                            this.state.preview.t_bar_position = 0.0;
                            cx.notify();
                        }),
                    )),
            )
            .child(render_viewport_pane(
                "program-pane",
                "PROGRAM (LIVE)",
                rgb(0xEF4444),
                app.program_image.clone(),
                program_scene.as_ref(),
                &app.state,
                false,
                cx,
            ))
            .into_any_element()
    } else {
        let program_scene = app.state.program_scene().cloned();
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .p_2()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x07090D))
            .child(render_viewport_pane(
                "program-main-pane",
                "PROGRAM",
                rgb(0xEF4444),
                app.program_image.clone(),
                program_scene.as_ref(),
                &app.state,
                true,
                cx,
            ))
            .into_any_element()
    };

    div()
        .flex_1()
        .min_h_0()
        .w_full()
        .flex()
        .flex_col()
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border)
        .rounded(px(6.0))
        .overflow_hidden()
        .child(toolbar)
        .child(body)
}

#[allow(clippy::too_many_arguments)]
fn render_viewport_pane(
    id: &'static str,
    label: &'static str,
    accent: gpui::Rgba,
    frame: Option<Arc<RenderImage>>,
    scene: Option<&Scene>,
    state: &StudioState,
    interactive_edit: bool,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let show_labels = state.preview.studio_mode && state.preview.show_program_labels;
    let scene_name = scene
        .map(|s| s.name.clone())
        .unwrap_or_else(|| "None".to_string());
    let base_w = state.settings.video.base_width.max(1) as f32;
    let base_h = state.settings.video.base_height.max(1) as f32;
    let selected_id = state.selected_item_id;
    let show_safe = state.settings.general.show_safe_areas;
    let show_grid = state.settings.general.show_grid;
    let locked = state.preview.locked;

    let items_snapshot: Vec<_> = scene
        .map(|s| {
            s.items
                .iter()
                .filter(|i| i.visible && !i.kind.is_audio_only())
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    let sel_color = if state.settings.accessibility.custom_colors_enabled {
        rgb(state.settings.accessibility.selection_color)
    } else {
        rgb(0xEF4444)
    };

    // Paint vector bounding boxes, handles, safe areas, and grid in exact pixel bounds
    let overlay_items = items_snapshot.clone();
    let overlay = canvas(
        |bounds, _, _| bounds,
        move |bounds: Bounds<gpui::Pixels>, _, window, _cx| {
            let bw: f32 = bounds.size.width.into();
            let bh: f32 = bounds.size.height.into();
            if bw <= 4.0 || bh <= 4.0 {
                return;
            }
            let (stage_x, stage_y, stage_w, stage_h) = fit_16_9(bounds.origin.x.into(), bounds.origin.y.into(), bw, bh, base_w / base_h);

            // Subtle stage outline
            window.paint_quad(outline(
                Bounds::new(point(px(stage_x), px(stage_y)), size(px(stage_w), px(stage_h))),
                rgba(0xFFFFFF22),
                BorderStyle::Solid,
            ));

            if show_grid {
                for i in 1..3 {
                    let gx = stage_x + stage_w * (i as f32 / 3.0);
                    let gy = stage_y + stage_h * (i as f32 / 3.0);
                    window.paint_quad(fill(
                        Bounds::new(point(px(gx), px(stage_y)), size(px(1.0), px(stage_h))),
                        rgba(0xFFFFFF38),
                    ));
                    window.paint_quad(fill(
                        Bounds::new(point(px(stage_x), px(gy)), size(px(stage_w), px(1.0))),
                        rgba(0xFFFFFF38),
                    ));
                }
            }

            if show_safe {
                for inset in [0.05_f32, 0.10_f32] {
                    let rx = stage_x + stage_w * inset;
                    let ry = stage_y + stage_h * inset;
                    let rw = stage_w * (1.0 - 2.0 * inset);
                    let rh = stage_h * (1.0 - 2.0 * inset);
                    window.paint_quad(outline(
                        Bounds::new(point(px(rx), px(ry)), size(px(rw), px(rh))),
                        rgba(0x38BDF866),
                        BorderStyle::Dashed,
                    ));
                }
            }

            if interactive_edit && !locked {
                for item in &overlay_items {
                    if Some(item.id) != selected_id {
                        continue;
                    }
                    let sx = stage_w / base_w;
                    let sy = stage_h / base_h;
                    let ix = stage_x + item.transform.pos_x * sx;
                    let iy = stage_y + item.transform.pos_y * sy;
                    let iw = item.transform.effective_width() * sx;
                    let ih = item.transform.effective_height() * sy;
                    let item_bounds =
                        Bounds::new(point(px(ix), px(iy)), size(px(iw), px(ih)));

                    window.paint_quad(quad(
                        item_bounds,
                        px(0.0),
                        rgba(0x00000000),
                        px(2.0),
                        sel_color,
                        BorderStyle::Solid,
                    ));

                    // 8 resize handles (4 corners + 4 midpoints)
                    let hs = 7.0_f32;
                    let half = hs * 0.5;
                    let handles = [
                        (ix - half, iy - half),
                        (ix + iw * 0.5 - half, iy - half),
                        (ix + iw - half, iy - half),
                        (ix + iw - half, iy + ih * 0.5 - half),
                        (ix + iw - half, iy + ih - half),
                        (ix + iw * 0.5 - half, iy + ih - half),
                        (ix - half, iy + ih - half),
                        (ix - half, iy + ih * 0.5 - half),
                    ];
                    for (hx, hy) in handles {
                        window.paint_quad(fill(
                            Bounds::new(point(px(hx), px(hy)), size(px(hs), px(hs))),
                            rgb(0xFFFFFF),
                        ));
                    }
                }
            }
        },
    )
    .size_full();

    let hit_items = items_snapshot;
    let mut pane = div()
        .id(id)
        .flex_1()
        .h_full()
        .min_w_0()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(0x05070B))
        .rounded(px(4.0))
        .overflow_hidden();

    if let Some(render_img) = frame {
        pane = pane.child(img(render_img).size_full().object_fit(gpui::ObjectFit::Contain));
    }

    if interactive_edit {
        pane = pane
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &gpui::MouseDownEvent, window, cx| {
                    if this.state.preview.locked {
                        return;
                    }
                    let wb = window.viewport_size();
                    let w_px: f32 = wb.width.into();
                    let h_px: f32 = wb.height.into();
                    let mx: f32 = ev.position.x.into();
                    let my: f32 = ev.position.y.into();
                    // Approximate canvas stage mapping relative to viewport
                    let est_stage_w = (w_px * 0.85).max(320.0);
                    let est_stage_h = (est_stage_w * (base_h / base_w)).min(h_px * 0.55);
                    let _ = est_stage_h;

                    // Select top-most visible item or start dragging selected item
                    if let Some(sel_id) = this.state.selected_item_id
                        && let Some(item) = hit_items.iter().find(|i| i.id == sel_id)
                        && !item.locked
                    {
                        this.drag_item = Some(CanvasDragState {
                            item_id: sel_id,
                            start_mouse_x: mx,
                            start_mouse_y: my,
                            start_pos_x: item.transform.pos_x,
                            start_pos_y: item.transform.pos_y,
                        });
                    } else if let Some(first) = hit_items.first() {
                        this.state.selected_item_id = Some(first.id);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, window, cx| {
                let Some(ref drag) = this.drag_item else {
                    return;
                };
                let wb = window.viewport_size();
                let approx_stage_w = (f32::from(wb.width) * 0.75).max(320.0);
                let base_w = this.state.settings.video.base_width.max(1) as f32;
                let base_h = this.state.settings.video.base_height.max(1) as f32;
                let scale = base_w / approx_stage_w;

                let dx = (f32::from(ev.position.x) - drag.start_mouse_x) * scale;
                let dy = (f32::from(ev.position.y) - drag.start_mouse_y) * scale;
                let mut nx = drag.start_pos_x + dx;
                let mut ny = drag.start_pos_y + dy;

                if this.state.settings.general.source_snapping {
                    let sens = this.state.settings.general.snap_sensitivity;
                    if nx.abs() < sens {
                        nx = 0.0;
                    }
                    if ny.abs() < sens {
                        ny = 0.0;
                    }
                    if let Some(item) = this.state.selected_item() {
                        let iw = item.transform.effective_width();
                        let ih = item.transform.effective_height();
                        if ((nx + iw) - base_w).abs() < sens {
                            nx = base_w - iw;
                        }
                        if ((ny + ih) - base_h).abs() < sens {
                            ny = base_h - ih;
                        }
                        if ((nx + iw * 0.5) - base_w * 0.5).abs() < sens {
                            nx = base_w * 0.5 - iw * 0.5;
                        }
                        if ((ny + ih * 0.5) - base_h * 0.5).abs() < sens {
                            ny = base_h * 0.5 - ih * 0.5;
                        }
                    }
                }

                let item_id = drag.item_id;
                if let Some(scene) = this.state.editable_scene_mut()
                    && let Some(item) = scene.items.iter_mut().find(|i| i.id == item_id)
                {
                    item.transform.pos_x = nx;
                    item.transform.pos_y = ny;
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.drag_item.take().is_some() {
                        this.persist();
                        cx.notify();
                    }
                }),
            );
    }

    pane = pane.child(div().absolute().inset_0().child(overlay));

    if show_labels {
        pane = pane.child(
            div()
                .absolute()
                .top_2()
                .left_2()
                .flex()
                .items_center()
                .gap_1p5()
                .child(badge_pill(label, accent, rgb(0xFFFFFF)))
                .child(badge_pill(scene_name, rgba(0x000000AA), rgb(0xE2E8F0))),
        );
    }

    let _ = Point::<gpui::Pixels>::default();
    let _ = Size::<gpui::Pixels>::default();

    pane.into_any_element()
}

fn fit_16_9(bx: f32, by: f32, bw: f32, bh: f32, aspect: f32) -> (f32, f32, f32, f32) {
    let current = bw / bh.max(1.0);
    if current > aspect {
        let h = bh;
        let w = h * aspect;
        (bx + (bw - w) * 0.5, by, w, h)
    } else {
        let w = bw;
        let h = w / aspect.max(0.1);
        (bx, by + (bh - h) * 0.5, w, h)
    }
}
