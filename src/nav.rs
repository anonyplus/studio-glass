//! Navigation primitives:
//! - [`top_glass_nav`]: horizontal gliding refractive glass prism deck (click or drag)
//! - [`split_rail_nav`]: vertical gliding glass split-rail navigation matching [`top_glass_nav`]
//! - [`split_rail_item`]: standalone numbered split-rail row (backwards compatible)

use crate::theme::{active_palette, anim_tuning, studio_glass_material, studio_liquidity};
use rust_glass::Painter;
use rust_glass::context::{Cursor, Sense};
use rust_glass::paint::Feather;
use rust_glass::prelude::*;

const SPRING_POINTS: f32 = 0.01;

#[derive(Clone, Copy, Debug, Default)]
struct TopNavMotion {
    pos: Spring,
    lift: Spring,
    chase: Spring,
    initialized: bool,
    dragging: bool,
    drag_offset: f32,
    press_screen_x: f32,
    started_on_active: bool,
    drag_idx: usize,
}

/// Horizontal gliding refractive glass navigation deck with velocity stretch,
/// iGPU-fast 3-tap optical dispersion, and real Light/Dark glass calibration.
/// Click to glide directly, or hold and scrub smoothly across tabs.
pub fn top_glass_nav(ui: &mut Ui, selected: &mut usize, labels: &[&str], item_w: f32) -> bool {
    if labels.is_empty() {
        return false;
    }
    let before = *selected;
    let n = labels.len();
    *selected = (*selected).min(n - 1);
    let track_pad = 4.0f32;
    let pill_h = 30.0f32;
    let track_h = pill_h + track_pad * 2.0;
    let track_w = item_w * n as f32 + track_pad * 2.0;

    let track_rect = ui.allocate_fixed(vec2(track_w, track_h));
    let id = ui.make_id("top-glass-nav");
    let r = ui.interact(id, track_rect, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let ox = track_rect.min.x + track_pad;
    let center_for = |idx: usize| item_w * (idx as f32 + 0.5);
    let nearest = |cx: f32| ((cx / item_w).floor().max(0.0) as usize).min(n - 1);

    let mut st: TopNavMotion = ui.ctx.get(id);
    if !st.initialized {
        st.pos = Spring::new(center_for(*selected));
        st.lift = Spring::new(0.0);
        st.chase = Spring::new(0.0);
        st.drag_idx = *selected;
        st.initialized = true;
    }

    let lo = center_for(0);
    let hi = center_for(n - 1);

    let mut drag_target: Option<f32> = None;
    if r.held {
        if let Some(pt) = r.pointer {
            let local_x = pt.x - ox;
            if r.pressed {
                st.press_screen_x = pt.x;
                st.dragging = false;
                st.started_on_active = (local_x - st.pos.value).abs() < item_w * 0.52;
                st.drag_offset = if st.started_on_active {
                    local_x - st.pos.value
                } else {
                    0.0
                };
                let clicked_idx = nearest(local_x);
                *selected = clicked_idx;
                st.drag_idx = clicked_idx;
            } else {
                let moved = (pt.x - st.press_screen_x).abs();
                let threshold = if st.started_on_active { 4.5 } else { 11.0 };
                if !st.dragging && moved >= threshold {
                    st.dragging = true;
                    if !st.started_on_active {
                        st.drag_offset = 0.0;
                    }
                }
            }
            if st.dragging {
                let raw = local_x - st.drag_offset;
                let clamped = raw.clamp(lo, hi);
                let over = (raw - clamped).clamp(-12.0, 12.0) * 0.28;
                drag_target = Some(clamped + over);
                st.drag_idx = nearest(clamped);
                *selected = st.drag_idx;
            }
        }
    } else if st.dragging {
        st.dragging = false;
        *selected = st.drag_idx.min(n - 1);
    }

    let changed = before != *selected;
    if changed && st.lift.value < 0.34 {
        st.lift.value = 0.36;
    }

    let dt = ui.ctx.dt;
    let target = drag_target.unwrap_or_else(|| center_for(*selected));
    let follow = if drag_target.is_some() {
        anim_tuning(0.075)
    } else {
        anim_tuning(0.16)
    };
    let mut moving = st.pos.step_within(target, follow, dt, SPRING_POINTS);

    let far = (st.pos.value - target).abs() > item_w * 0.16;
    let want_lift = st.dragging || (far && st.lift.value > 0.22);
    moving |= st
        .lift
        .step(want_lift as u32 as f32, anim_tuning(0.14), dt);

    let liquidity = studio_liquidity(ui.ctx);
    let chase_tuning = Tuning::new(0.22 + 0.14 * liquidity, 1.0);
    moving |= st
        .chase
        .step_within(st.pos.velocity.abs(), chase_tuning, dt, 2.0);

    if moving {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id, st);

    let lift = st.lift.value.clamp(0.0, 1.0);
    let vel_norm = (st.pos.velocity.abs() / 680.0).clamp(0.0, 1.0);
    let drag_stretch = if st.dragging {
        let accel = st.chase.velocity / 1100.0;
        (0.05 + 0.10 * liquidity) * (accel / 1.6).tanh() * lift
    } else {
        0.0
    };
    let glide_stretch = (0.03 + 0.11 * liquidity) * vel_norm * (0.45 + 0.55 * lift);
    let stretch = drag_stretch + glide_stretch;
    let sx = (1.0 + stretch).clamp(0.93, 1.15);
    let sy = (1.0 / sx.sqrt()).clamp(0.93, 1.05);

    let drop_size = vec2(
        item_w * (1.0 + 0.025 * lift) * sx,
        pill_h * (1.0 + 0.07 * lift) * sy,
    );
    let drop_center = vec2(ox + st.pos.value, track_rect.center().y);
    let drop_rect = Rect::from_center_size(drop_center, drop_size);

    let dark = ui.surface.darkness();
    let is_dark = dark > 0.5;
    let pal = active_palette(ui.ctx);
    let text_col = ui.surface.text_color();
    let quiet_col = ui.surface.secondary_color();
    let accent = pal.accent;

    // Recessed architectural glass track
    {
        let mut p = ui.painter();
        p.shadow(
            track_rect.expand(0.5),
            8.0,
            if is_dark { 10.0 } else { 7.0 },
            Color::BLACK.alpha(if is_dark { 0.28 } else { 0.055 }),
        );
        p.fill(
            track_rect,
            8.0,
            if is_dark {
                pal.surface_tint.alpha(0.048)
            } else {
                // Soft recessed light track so clear optical glass pill catches real depth & bevels
                pal.surface_tint.alpha(0.055)
            },
        );
        let top_spec = Rect::from_min_size(
            vec2(track_rect.min.x + 10.0, track_rect.min.y + 0.6),
            vec2((track_rect.width() - 20.0).max(0.0), 1.0),
        );
        p.fill(
            top_spec,
            0.0,
            pal.spec_tint.alpha(if is_dark { 0.14 } else { 0.72 }),
        );
    }

    // Fast 3-tap GPU refractive glass material (no 64-step iGPU lag, clear optical Light mode!)
    let mut rest_mat = studio_glass_material(ui.ctx, 17.0, 9.0, lift, vel_norm);
    rest_mat.light_range = (0.14, 1.0);
    rest_mat.dark_range = (0.06, 0.94);
    rest_mat.edge_sides = if is_dark { 0.28 } else { 0.40 };
    let mut blob_mat = studio_glass_material(ui.ctx, 22.0, 10.5, 1.0, vel_norm.max(0.55));
    blob_mat.pinch = 2.6 + 1.8 * liquidity;
    blob_mat.pinch_width = 13.0;
    blob_mat.dispersion = 0.36 + 0.34 * liquidity;
    blob_mat.across_dispersion = 0.18 + 0.22 * liquidity;

    rest_mat = rest_mat.lerp(&blob_mat, lift);
    let mut lens = Glass::new(drop_rect, 6.0, rest_mat);
    lens.darkness = Some(dark);
    lens.light_bend = (st.pos.velocity / 1600.0).clamp(-0.35, 0.35);
    lens.brightness = if is_dark { 0.05 * lift } else { 0.03 * lift };
    if r.held
        && let Some(pt) = r.pointer
    {
        lens = lens.glow(pt, 0.22 * lift);
    }

    let layouts: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let st_txt = TextStyle::new(12.5).weight(if i == *selected {
                Weight::Semibold
            } else {
                Weight::Medium
            });
            ui.layout_text(label, &st_txt)
        })
        .collect();

    let hover_idx = if r.hovered && !r.held {
        r.pointer.map(|pt| nearest(pt.x - ox))
    } else {
        None
    };

    let mut p = ui.painter();
    p.stroke(
        track_rect,
        8.0,
        1.0,
        pal.border_tint.alpha(if is_dark { 0.09 } else { 0.11 }),
    );
    if let Some(hi_i) = hover_idx
        && hi_i != *selected
    {
        let hr = Rect::from_min_size(
            vec2(ox + item_w * hi_i as f32, track_rect.min.y + track_pad),
            vec2(item_w, pill_h),
        );
        p.fill(
            hr,
            6.0,
            pal.surface_tint.alpha(if is_dark { 0.055 } else { 0.042 }),
        );
    }

    let draw_labels = |p: &mut Painter, col: Color, scale: f32| {
        for (i, layout) in layouts.iter().enumerate() {
            let tr = Rect::from_min_size(
                vec2(ox + item_w * i as f32, track_rect.min.y + track_pad),
                vec2(item_w, pill_h),
            );
            p.text_centered(tr, layout, col, scale);
        }
    };

    let outside = p.add_mask(drop_rect, 6.0, true, Feather::default());
    p.with_mask(outside, |p| draw_labels(p, quiet_col.fade(0.84), 1.0));

    p.glass(&lens);
    // Crisp optical top rim hairline + clean edge definition (zero painted rainbow stripes!)
    p.stroke(
        drop_rect,
        6.0,
        0.9,
        if is_dark {
            pal.spec_tint.alpha(0.20 + 0.16 * lift)
        } else {
            pal.border_tint.alpha(0.14 + 0.08 * lift)
        },
    );
    let drop_spec = Rect::from_min_size(
        vec2(drop_rect.min.x + 8.0, drop_rect.min.y + 0.7),
        vec2((drop_rect.width() - 16.0).max(0.0), 1.0),
    );
    p.fill(
        drop_spec,
        0.0,
        Color::WHITE.alpha(if is_dark { 0.24 + 0.18 * lift } else { 0.88 }),
    );

    // Subtle crisp active indicator bar — glow ONLY in dark mode or on bright chromatic accents
    // so Light Monochrome never casts a muddy charcoal smudge!
    let rail_w = (drop_rect.width() * 0.34).clamp(16.0, 30.0);
    let rail_r = Rect::from_center_size(
        vec2(drop_rect.center().x, drop_rect.max.y - 2.0),
        vec2(rail_w, 1.8),
    );
    if is_dark {
        p.shadow(rail_r.expand(1.2), 1.0, 5.0, accent.alpha(0.45));
        p.fill(rail_r, 0.9, accent);
    } else {
        p.fill(rail_r, 0.9, accent.alpha(0.82));
    }

    let inside = p.add_mask(drop_rect, 6.0, false, Feather::default());
    p.with_mask(inside, |p| draw_labels(p, text_col, 1.0 + 0.06 * lift));

    if changed {
        ui.ctx.request_relayout();
    }
    changed
}

/// Entry descriptor for [`split_rail_nav`].
#[derive(Clone, Copy, Debug)]
pub struct SplitRailItem<'a> {
    pub num: &'a str,
    pub label: &'a str,
    pub badge_dot: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct SplitRailMotion {
    pos_y: Spring,
    lift: Spring,
    initialized: bool,
    dragging: bool,
    drag_offset: f32,
    press_screen_y: f32,
    started_on_active: bool,
    drag_idx: usize,
    item_count: usize,
}

/// Unified vertical gliding glass split-rail navigation matching [`top_glass_nav`].
/// Clicking or scrubbing vertically glides the refractive glass highlight and left
/// luminous accent rail smoothly between sections with critically damped spring physics.
pub fn split_rail_nav(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    selected: &mut usize,
    items: &[SplitRailItem<'_>],
) -> bool {
    if items.is_empty() {
        return false;
    }
    let n = items.len();
    let before = *selected;
    if *selected >= n {
        *selected = 0;
    }

    let w = ui.available_width().max(120.0);
    let row_h = 36.0f32;
    let gap = 5.0f32;
    let stride = row_h + gap;
    let total_h = n as f32 * row_h + (n.saturating_sub(1)) as f32 * gap;
    let rect = ui.allocate_fixed(vec2(w, total_h));
    let id = ui.make_id(("split-rail-nav", id_key));
    let r = ui.interact(id, rect, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let center_for = |idx: usize| idx as f32 * stride + row_h * 0.5;
    let nearest = |ly: f32| ((ly / stride).floor().max(0.0) as usize).min(n - 1);
    let lo = center_for(0);
    let hi = center_for(n - 1);

    let mut st: SplitRailMotion = ui.ctx.get(id.with("motion"));
    if !st.initialized || st.item_count != n {
        st.pos_y = Spring::new(center_for(*selected));
        st.lift = Spring::new(0.0);
        st.dragging = false;
        st.drag_idx = *selected;
        st.item_count = n;
        st.initialized = true;
    }

    let mut drag_target: Option<f32> = None;
    if r.held {
        if let Some(pt) = r.pointer {
            let local_y = pt.y - rect.min.y;
            if r.pressed {
                st.press_screen_y = pt.y;
                st.dragging = false;
                st.started_on_active = (local_y - st.pos_y.value).abs() < row_h * 0.55;
                st.drag_offset = if st.started_on_active {
                    local_y - st.pos_y.value
                } else {
                    0.0
                };
                let clicked = nearest(local_y);
                *selected = clicked;
                st.drag_idx = clicked;
            } else {
                let moved = (pt.y - st.press_screen_y).abs();
                let threshold = if st.started_on_active { 4.5 } else { 11.0 };
                if !st.dragging && moved >= threshold {
                    st.dragging = true;
                    if !st.started_on_active {
                        st.drag_offset = 0.0;
                    }
                }
            }
            if st.dragging {
                let raw = local_y - st.drag_offset;
                let clamped = raw.clamp(lo, hi);
                let over = (raw - clamped).clamp(-8.0, 8.0) * 0.25;
                drag_target = Some(clamped + over);
                st.drag_idx = nearest(clamped);
                *selected = st.drag_idx;
            }
        }
    } else if st.dragging {
        st.dragging = false;
        *selected = st.drag_idx.min(n - 1);
    }

    let changed = *selected != before;
    if changed && st.lift.value < 0.34 {
        st.lift.value = 0.36;
    }

    let dt = ui.ctx.dt;
    let target_y = drag_target.unwrap_or_else(|| center_for(*selected));
    let follow = if drag_target.is_some() {
        anim_tuning(0.075)
    } else {
        anim_tuning(0.15)
    };
    let mut moving = st.pos_y.step_within(target_y, follow, dt, 0.05);
    let far = (st.pos_y.value - target_y).abs() > row_h * 0.14;
    let want_lift = st.dragging || (far && st.lift.value > 0.20);
    moving |= st.lift.step(want_lift as u32 as f32, anim_tuning(0.13), dt);
    if moving {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id.with("motion"), st);

    let lift = st.lift.value.clamp(0.0, 1.0);
    let vel_norm = (st.pos_y.velocity.abs() / 560.0).clamp(0.0, 1.0);
    let liq = studio_liquidity(ui.ctx);
    let stretch_y = (1.0 + (0.03 + 0.09 * liq) * vel_norm * (0.45 + 0.55 * lift)).clamp(0.95, 1.12);
    let stretch_x = (1.0 / stretch_y.sqrt()).clamp(0.96, 1.03);

    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let hover_idx = if r.hovered && !r.held {
        r.pointer.and_then(|pt| {
            let ly = pt.y - rect.min.y;
            let idx = nearest(ly);
            let row_top = idx as f32 * stride;
            (ly >= row_top && ly <= row_top + row_h).then_some(idx)
        })
    } else {
        None
    };

    // Hover backing on inactive rows
    if let Some(hi_idx) = hover_idx
        && hi_idx != *selected
    {
        let hr = Rect::from_min_size(
            vec2(rect.min.x, rect.min.y + hi_idx as f32 * stride),
            vec2(w, row_h),
        );
        ui.painter()
            .fill(hr, 8.0, pal.surface_tint.alpha(if dark { 0.042 } else { 0.045 }));
    }

    // Gliding refractive glass capsule
    let pill_rect = Rect::from_center_size(
        vec2(rect.center().x, rect.min.y + st.pos_y.value),
        vec2(w * stretch_x, row_h * stretch_y),
    );
    let mut mat = studio_glass_material(ui.ctx, 15.0, 8.0, lift, vel_norm);
    mat.tint = Some(if dark {
        accent.alpha(0.10 + 0.04 * lift)
    } else {
        Color::WHITE.alpha(0.20 + 0.16 * crate::theme::studio_glass_frost(ui.ctx))
    });
    ui.glass(id.with("g"), pill_rect, 8.0, mat, false);

    // Pre-layout text for every row
    let layouts: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_sel = i == *selected;
            let num_style = TextStyle::new(10.5).weight(Weight::Semibold);
            let lbl_style = TextStyle::new(13.0).weight(if is_sel {
                Weight::Semibold
            } else {
                Weight::Regular
            });
            (
                ui.layout_text(item.num, &num_style),
                ui.layout_text(item.label, &lbl_style),
            )
        })
        .collect();

    let text_active = ui.surface.text_color();
    let text_muted = ui.surface.secondary_color();

    let mut p = ui.painter();
    p.stroke(
        pill_rect,
        8.0,
        1.0,
        if dark {
            accent.alpha(0.30 + 0.16 * lift)
        } else {
            pal.border_tint.alpha(0.15 + 0.08 * lift)
        },
    );
    let top_spec = Rect::from_min_size(
        vec2(pill_rect.min.x + 10.0, pill_rect.min.y + 0.7),
        vec2((pill_rect.width() - 20.0).max(0.0), 1.0),
    );
    p.fill(
        top_spec,
        0.0,
        Color::WHITE.alpha(if dark { 0.20 } else { 0.85 }),
    );

    // Gliding left accent bar riding inside the moving glass capsule
    let bar_r = Rect::from_center_size(
        vec2(pill_rect.min.x + 3.0, pill_rect.center().y),
        vec2(2.6, 18.0 * stretch_y),
    );
    if dark {
        p.shadow(bar_r.expand(1.5), Corner::Capsule, 5.0, accent.alpha(0.45));
        p.fill(bar_r, Corner::Capsule, accent);
    } else {
        p.fill(bar_r, Corner::Capsule, accent.alpha(0.86));
    }

    for (i, ((num_l, lbl_l), item)) in layouts.iter().zip(items.iter()).enumerate() {
        let row_r = Rect::from_min_size(
            vec2(rect.min.x, rect.min.y + i as f32 * stride),
            vec2(w, row_h),
        );
        let is_sel = i == *selected;
        let is_hov = hover_idx == Some(i);
        let num_col = if is_sel {
            accent
        } else if is_hov {
            text_muted.fade(0.72)
        } else {
            text_muted.fade(0.48)
        };
        let lbl_col = if is_sel {
            text_active
        } else if is_hov {
            text_active.fade(0.88)
        } else {
            text_muted.fade(0.78)
        };
        let cy = row_r.center().y;
        p.text_centered(
            Rect::from_min_size(vec2(row_r.min.x + 14.0, cy - num_l.size.y * 0.5), num_l.size),
            num_l,
            num_col,
            1.0,
        );
        p.text_centered(
            Rect::from_min_size(vec2(row_r.min.x + 38.0, cy - lbl_l.size.y * 0.5), lbl_l.size),
            lbl_l,
            lbl_col,
            1.0,
        );
        if item.badge_dot {
            let dot_r = Rect::from_center_size(vec2(row_r.max.x - 14.0, cy), vec2(6.5, 6.5));
            if dark {
                p.shadow(dot_r.expand(2.0), Corner::Capsule, 5.0, accent.alpha(0.55));
            }
            p.fill(dot_r, Corner::Capsule, accent);
        }
    }

    if changed {
        ui.ctx.request_relayout();
    }
    changed
}

/// Numbered architectural split-rail navigation item (`01`, `02`, ...) with refractive active
/// highlight, luminous left accent bar, and optional status badge dot.
pub fn split_rail_item(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    idx: usize,
    num: &str,
    label: &str,
    selected: &mut usize,
    badge_dot: bool,
) -> bool {
    let active = *selected == idx;
    let w = ui.available_width();
    let rect = ui.allocate_fixed(vec2(w, 36.0));
    let id = ui.make_id(("split-rail-item", id_key, idx));
    let resp = ui.interact(id, rect, Sense::Click);
    if resp.hovered {
        ui.ctx.cursor = Cursor::Pointer;
    }
    let mut changed = false;
    if resp.clicked && *selected != idx {
        *selected = idx;
        changed = true;
        ui.ctx.request_relayout();
    }

    let on_t = ui
        .ctx
        .animate_bool(id.with("on"), active, anim_tuning(0.14));
    let hov_t = ui
        .ctx
        .animate_bool(id.with("hov"), resp.hovered, anim_tuning(0.12));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    if on_t > 0.04 {
        let mut mat = studio_glass_material(ui.ctx, 14.0, 7.0, 0.25 * on_t, 0.0);
        mat.rim *= on_t;
        mat.shadow *= on_t;
        mat.tint = Some(if dark {
            accent.alpha(0.10 * on_t)
        } else {
            Color::WHITE.alpha(0.24 * on_t)
        });
        ui.glass(id.with("g"), rect, 8.0, mat, false);
    }

    let num_style = TextStyle::new(10.5).weight(Weight::Semibold);
    let lbl_style = TextStyle::new(13.0).weight(if active {
        Weight::Semibold
    } else {
        Weight::Regular
    });
    let num_layout = ui.layout_text(num, &num_style);
    let lbl_layout = ui.layout_text(label, &lbl_style);

    let num_col = ui
        .surface
        .secondary_color()
        .fade(0.45 + 0.20 * hov_t)
        .lerp(accent, on_t);
    let lbl_col = ui
        .surface
        .secondary_color()
        .fade(0.76 + 0.20 * hov_t)
        .lerp(ui.surface.text_color(), on_t);

    let mut p = ui.painter();
    if !active && hov_t > 0.01 {
        p.fill(rect, 8.0, pal.surface_tint.alpha(0.042 * hov_t));
    }
    if on_t > 0.04 {
        p.stroke(
            rect,
            8.0,
            1.0,
            if dark {
                accent.alpha(0.30 * on_t)
            } else {
                pal.border_tint.alpha(0.15 * on_t)
            },
        );
        let bar_h = 18.0 * on_t;
        let bar_r =
            Rect::from_center_size(vec2(rect.min.x + 2.5, rect.center().y), vec2(2.6, bar_h));
        if dark {
            p.shadow(
                bar_r.expand(2.0),
                Corner::Capsule,
                5.0,
                accent.alpha(0.45 * on_t),
            );
        }
        p.fill(bar_r, Corner::Capsule, accent.alpha(if dark { 1.0 } else { 0.85 }));
    }

    let cy = rect.center().y;
    p.text_centered(
        Rect::from_min_size(
            vec2(rect.min.x + 14.0, cy - num_layout.size.y * 0.5),
            num_layout.size,
        ),
        &num_layout,
        num_col,
        1.0,
    );
    p.text_centered(
        Rect::from_min_size(
            vec2(rect.min.x + 38.0, cy - lbl_layout.size.y * 0.5),
            lbl_layout.size,
        ),
        &lbl_layout,
        lbl_col,
        1.0,
    );

    if badge_dot {
        let dot_r = Rect::from_center_size(vec2(rect.max.x - 14.0, cy), vec2(6.5, 6.5));
        if dark {
            p.shadow(dot_r.expand(2.0), Corner::Capsule, 5.0, accent.alpha(0.55));
        }
        p.fill(dot_r, Corner::Capsule, accent);
    }

    changed
}
