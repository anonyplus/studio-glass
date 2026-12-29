//! Navigation primitives: horizontal gliding glass prism deck ([`top_glass_nav`]) and
//! numbered architectural split-rail index items ([`split_rail_item`]).

use crate::theme::{active_palette, anim_tuning};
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
    press_x: f32,
    press_time: f64,
    started_on_active: bool,
}

/// Horizontal gliding refractive glass navigation deck (`Material::BLOB` + velocity stretch +
/// prism dispersion across labels). Click to glide directly, or hold and drag smoothly.
pub fn top_glass_nav(ui: &mut Ui, selected: &mut usize, labels: &[&str], item_w: f32) -> bool {
    if labels.is_empty() {
        return false;
    }
    let before = *selected;
    let n = labels.len();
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
        st.initialized = true;
    }

    let lo = center_for(0);
    let hi = center_for(n - 1);

    let mut drag_target: Option<f32> = None;
    if r.held {
        if let Some(pt) = r.pointer {
            let local_x = pt.x - ox;
            if r.pressed {
                st.press_x = local_x;
                st.press_time = ui.ctx.time;
                st.dragging = false;
                st.started_on_active = (local_x - st.pos.value).abs() < item_w * 0.52;
                st.drag_offset = if st.started_on_active {
                    local_x - st.pos.value
                } else {
                    0.0
                };
                *selected = nearest(local_x);
            } else {
                let moved = (local_x - st.press_x).abs();
                let held_secs = ui.ctx.time - st.press_time;
                let threshold = if st.started_on_active { 3.5 } else { 7.5 };
                if !st.dragging && (moved >= threshold || held_secs >= 0.18) {
                    st.dragging = true;
                    st.drag_offset = if st.started_on_active {
                        st.drag_offset
                    } else {
                        0.0
                    };
                }
            }
            if st.dragging {
                let raw = local_x - st.drag_offset;
                let clamped = raw.clamp(lo, hi);
                let over = (raw - clamped).clamp(-14.0, 14.0) * 0.30;
                drag_target = Some(clamped + over);
                *selected = nearest(clamped);
            }
        }
    } else if st.dragging {
        st.dragging = false;
        *selected = nearest(st.pos.value);
    }

    let changed = before != *selected;
    if changed && st.lift.value < 0.36 {
        st.lift.value = 0.40;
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
    let want_lift = st.dragging || (far && st.lift.value > 0.24);
    let lift_tuning = if want_lift {
        anim_tuning(0.14)
    } else {
        anim_tuning(0.16)
    };
    moving |= st.lift.step(want_lift as u32 as f32, lift_tuning, dt);

    let liquidity = ui.ctx.theme.blob.liquidity.clamp(0.0, 1.0);
    let chase_tuning = Tuning::new(0.24 + 0.14 * liquidity, 1.0);
    moving |= st
        .chase
        .step_within(st.pos.velocity.abs(), chase_tuning, dt, 2.0);

    if moving {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id, st);

    let lift = st.lift.value.clamp(0.0, 1.0);
    let stretch = if !st.dragging {
        0.0
    } else {
        let accel = st.chase.velocity / 1350.0;
        (0.06 + 0.08 * liquidity) * (accel / 1.8).tanh() * lift
    };
    let sx = (1.0 + stretch).clamp(0.92, 1.12);
    let sy = (1.0 / sx.sqrt()).clamp(0.95, 1.06);

    let drop_size = vec2(
        item_w * (1.0 + 0.03 * lift) * sx,
        pill_h * (1.0 + 0.08 * lift) * sy,
    );
    let drop_center = vec2(ox + st.pos.value, track_rect.center().y);
    let drop_rect = Rect::from_center_size(drop_center, drop_size);

    let dark = ui.surface.darkness();
    let pal = active_palette(ui.ctx);
    let text_col = ui.surface.text_color();
    let quiet_col = ui.surface.secondary_color();
    let accent = pal.accent;

    {
        let mut p = ui.painter();
        p.shadow(
            track_rect.expand(1.0),
            8.0,
            10.0,
            Color::BLACK.alpha(if dark > 0.5 { 0.30 } else { 0.09 }),
        );
        p.fill(
            track_rect,
            8.0,
            if dark > 0.5 {
                pal.surface_tint.alpha(0.048)
            } else {
                Color::WHITE.alpha(0.62)
            },
        );
        let top_spec = Rect::from_min_size(
            vec2(track_rect.min.x + 10.0, track_rect.min.y + 0.6),
            vec2((track_rect.width() - 20.0).max(0.0), 1.0),
        );
        p.fill(
            top_spec,
            0.0,
            pal.spec_tint.alpha(if dark > 0.5 { 0.14 } else { 0.85 }),
        );
    }

    let mut rest_mat = Material {
        refraction: 20.0,
        depth: 11.0,
        outer_refraction: 3.0,
        outer_depth: 3.0,
        dispersion: 0.48,
        blur: 1.8,
        haze: 0.0,
        saturation: 1.24,
        light_range: (0.14, 1.0),
        dark_range: (0.06, 0.94),
        rim: 0.82,
        rim_width: 0.95,
        rim_base: 0.28,
        dark_edge: 0.24,
        edge_sides: 0.3,
        inner_glow: 0.20,
        shadow: 0.12,
        shadow_radius: 9.0,
        shadow_y: 3.0,
        tint: Some(if dark > 0.5 {
            pal.surface_tint.alpha(0.095)
        } else {
            Color::WHITE.alpha(0.64)
        }),
        glass_tint_response: 0.35,
        ..Material::CLEAR
    };
    let mut blob_mat = ui.ctx.theme.blob;
    blob_mat.refraction = 28.0;
    blob_mat.depth = 12.0;
    blob_mat.pinch = 4.2;
    blob_mat.pinch_width = 14.0;
    blob_mat.dispersion = 1.28;
    blob_mat.across_dispersion = 0.65;
    blob_mat.rim = 0.90;
    blob_mat.shadow = 0.16;
    blob_mat.shadow_radius = 12.0;
    blob_mat.shadow_y = 4.0;

    rest_mat = rest_mat.lerp(&blob_mat, lift);
    let mut lens = Glass::new(drop_rect, 6.0, rest_mat);
    lens.darkness = Some(dark);
    lens.light_bend = (st.pos.velocity / 1600.0).clamp(-0.35, 0.35);
    lens.brightness = 0.06 * lift;
    if r.held
        && let Some(pt) = r.pointer
    {
        lens = lens.glow(pt, 0.28 * lift);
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
        pal.border_tint.alpha(if dark > 0.5 { 0.09 } else { 0.10 }),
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
            pal.surface_tint.alpha(if dark > 0.5 { 0.055 } else { 0.048 }),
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

    let rail_w = (drop_rect.width() * 0.38).clamp(18.0, 36.0);
    let rail_r = Rect::from_center_size(
        vec2(drop_rect.center().x, drop_rect.max.y - 1.5),
        vec2(rail_w, 2.0),
    );
    p.shadow(rail_r.expand(1.5), 1.0, 6.0, accent.alpha(0.60));
    p.fill(rail_r, 1.0, accent);

    let inside = p.add_mask(drop_rect, 6.0, false, Feather::default());
    p.with_mask(inside, |p| draw_labels(p, text_col, 1.0 + 0.08 * lift));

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
        let mat = Material {
            refraction: 14.0,
            depth: 7.0,
            dispersion: 0.28,
            blur: 2.5,
            haze: 0.0,
            rim: 0.65 * on_t,
            rim_width: 0.85,
            shadow: 0.08 * on_t,
            shadow_radius: 8.0,
            shadow_y: 2.0,
            tint: Some(accent.alpha(if dark { 0.12 } else { 0.10 } * on_t)),
            ..Material::CLEAR
        };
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
        p.stroke(rect, 8.0, 1.0, accent.alpha(0.32 * on_t));
        let bar_h = 18.0 * on_t;
        let bar_r =
            Rect::from_center_size(vec2(rect.min.x + 2.5, rect.center().y), vec2(2.6, bar_h));
        p.shadow(
            bar_r.expand(2.0),
            Corner::Capsule,
            6.0,
            accent.alpha(0.55 * on_t),
        );
        p.fill(bar_r, Corner::Capsule, accent);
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
        p.shadow(dot_r.expand(2.0), Corner::Capsule, 5.0, accent.alpha(0.60));
        p.fill(dot_r, Corner::Capsule, accent);
    }

    changed
}
