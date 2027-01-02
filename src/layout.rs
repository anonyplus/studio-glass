//! Layout & surface primitives:
//! - [`studio_surface`] / [`studio_surface_id`]: zero-glitch exact-height card containers
//! - [`studio_row`], [`pref_row`], [`pref_row_h`]: single-pass non-wrapping horizontal rows
//! - [`centered_workspace`]: balanced max-width centering for maximized/ultrawide windows
//! - [`silent_scroll`]: spring-damped zero-scrollbar scroll area with soft edge dissolution
//! - [`hairline`], [`micro_section_label`], and [`fixed_width_label`]

use crate::theme::{active_palette, anim_tuning, studio_glass_frost};
use rust_glass::paint::Feather;
use rust_glass::prelude::*;

const SPRING_POINTS: f32 = 0.01;

/// Hairline horizontal divider tuned for whisper-quiet editorial hierarchy.
pub fn hairline(ui: &mut Ui) {
    let w = ui.available_width();
    let r = ui.allocate_min(vec2(w, 1.0), vec2(20.0, 1.0));
    let pal = active_palette(ui.ctx);
    let c = pal
        .border_tint
        .alpha(if ui.ctx.theme.dark { 0.075 } else { 0.080 });
    ui.painter().fill(r, 0.0, c);
}

/// Restrained uppercase tracked section micro-heading.
pub fn micro_section_label(ui: &mut Ui, text: &str) {
    let style = TextStyle::new(10.5).weight(Weight::Semibold);
    let col = ui
        .ctx
        .theme
        .accent
        .fade(if ui.ctx.theme.dark { 0.82 } else { 0.88 });
    ui.styled_text(&text.to_uppercase(), style, col);
}

/// Fixed-width left-aligned label so adjacent controls never shift horizontally when digits change.
pub fn fixed_width_label(ui: &mut Ui, text: &str, width: f32, style: TextStyle, col: Color) {
    let layout = ui.layout_text(text, &style.truncate(width));
    let rect = ui.allocate_fixed(vec2(width, layout.size.y.max(18.0)));
    let text_r = Rect::from_min_size(
        vec2(rect.min.x, rect.center().y - layout.size.y * 0.5),
        layout.size,
    );
    ui.painter().text_centered(text_r, &layout, col, 1.0);
}

/// Single-pass non-wrapping fixed-height horizontal row (`wrap: false`, exact `min.x`).
/// Never wraps or flashes a 1-frame layout glitch when children toggle or change labels.
pub fn studio_row<R>(ui: &mut Ui, height: f32, f: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.next_id();
    let w = ui.available_width();
    let r = ui.allocate_min(vec2(w, height), vec2(w.min(120.0), height));
    ui.row_in_rect(id, r, f)
}

/// Clean borderless preference row (left crisp text label, right interactive control).
pub fn pref_row(ui: &mut Ui, label: &str, right: impl FnOnce(&mut Ui)) {
    pref_row_h(ui, 32.0, label, right);
}

/// Height-configurable variant of [`pref_row`].
pub fn pref_row_h(ui: &mut Ui, height: f32, label: &str, right: impl FnOnce(&mut Ui)) {
    studio_row(ui, height, |ui| {
        ui.spacing = 10.0;
        let style = TextStyle::new(13.0).weight(Weight::Regular);
        ui.styled_text(label, style, ui.surface.text_color().fade(0.92));
        ui.spacer();
        right(ui);
    });
}

/// Center workspace content up to `max_width` so maximized or ultrawide windows never stretch
/// cards and form controls across awkward voids.
pub fn centered_workspace<R>(ui: &mut Ui, max_width: f32, f: impl FnOnce(&mut Ui) -> R) -> R {
    let avail = ui.available_width();
    let pad_x = ((avail - max_width) * 0.5).max(0.0);
    if pad_x > 1.0 {
        ui.padded(vec2(pad_x, 0.0), f)
    } else {
        f(ui)
    }
}

/// Subtle elevated translucent card surface with zero-glitch exact-height layout.
pub fn studio_surface<R>(ui: &mut Ui, pad: Vec2, f: impl FnOnce(&mut Ui) -> R) -> R {
    let id = ui.next_id();
    studio_surface_inner(ui, id, pad, f)
}

/// Keyed variant of [`studio_surface`] whose ID remains stable across conditional siblings.
pub fn studio_surface_id<R>(
    ui: &mut Ui,
    key: impl std::hash::Hash,
    pad: Vec2,
    f: impl FnOnce(&mut Ui) -> R,
) -> R {
    let id = ui.make_id(key);
    studio_surface_inner(ui, id, pad, f)
}

fn studio_surface_inner<R>(ui: &mut Ui, id: Id, pad: Vec2, f: impl FnOnce(&mut Ui) -> R) -> R {
    let w = ui.available_width();
    let gap = if ui.used().height() > 0.0 {
        ui.spacing
    } else {
        0.0
    };
    let start = vec2(ui.cursor.x, ui.cursor.y + gap);
    let inner_max = Rect {
        min: start + pad,
        max: vec2(
            (start.x + w - pad.x).max(start.x + pad.x + 1.0),
            start.y + 1.0e5,
        ),
    };
    // Measure and lay out content FIRST so the exact backing height is known on this frame!
    let (out, used) = ui.in_rect_sized(id.with("body"), inner_max, f);
    let total_h = (used.y + pad.y * 2.0).max(20.0);
    let bg_rect = ui.allocate_min(vec2(w, total_h), vec2(w.min(120.0), total_h));

    let bg_layer = ui
        .ctx
        .layer(Id::new("page-card-backings"), rust_glass::context::Order::Background);
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let frost = studio_glass_frost(ui.ctx);
    // Subtly couple card surface opacity & specular crispness to system-wide Glass Frost
    // so every card shares the same material family as gliding glass prisms.
    let fill_col = pal.surface_tint.alpha(if dark {
        0.024 + frost * 0.038
    } else {
        0.022 + frost * 0.034
    });
    let stroke_col = pal.border_tint.alpha(if dark {
        0.072 + frost * 0.048
    } else {
        0.072 + frost * 0.045
    });
    let top_spec = pal.spec_tint.alpha(if dark {
        0.09 + frost * 0.08
    } else {
        0.48 + frost * 0.24
    });
    let clip = ui.clip;
    let mask = ui.mask;
    let opacity = ui.opacity;
    {
        let mut p = ui.ctx.painter(bg_layer, clip);
        p.opacity = opacity;
        p.with_mask(mask, |p| {
            p.fill(bg_rect, 10.0, fill_col);
            p.stroke(bg_rect, 10.0, 1.0, stroke_col);
            let spec_r = Rect::from_min_size(
                vec2(bg_rect.min.x + 12.0, bg_rect.min.y + 0.5),
                vec2((bg_rect.width() - 24.0).max(0.0), 1.0),
            );
            p.fill(spec_r, 0.0, top_spec);
        });
    }
    out
}

#[derive(Clone, Copy, Default)]
struct SilentScrollState {
    offset: Spring,
    target: f32,
    content_h: f32,
}

/// Spring-damped vertical scroll container with soft top/bottom `Feather` dissolution and
/// zero visible browser-style scrollbar rail.
pub fn silent_scroll<R>(
    ui: &mut Ui,
    id_salt: &'static str,
    fade_top: f32,
    fade_bottom: f32,
    inset_top: f32,
    inset_bottom: f32,
    f: impl FnOnce(&mut Ui) -> R,
) -> R {
    let id = ui.make_id(id_salt);
    let w = ui.available_width();
    let h = ui.available_height();
    let view = ui.allocate_min(vec2(w, h), vec2(w.min(120.0), h.min(80.0)));

    let mut st: SilentScrollState = ui.ctx.get(id);
    let max_scroll = (st.content_h - h).max(0.0);

    let area = view.intersect(ui.clip);
    let wheel = ui.ctx.scroll_area_axes(id, area, ui.layer, false, true);
    let dt = ui.ctx.dt;

    if wheel.y != 0.0 {
        st.target -= wheel.y;
        ui.ctx.add_scroll_energy(wheel.y * 0.004);
    }

    let end = st.target.clamp(0.0, max_scroll);
    let over = st.target - end;
    if over != 0.0 {
        if wheel.y != 0.0 {
            let lim = if ui.ctx.theme.reduce_motion { 0.5 } else { 36.0 };
            let damp = over.signum() * (1.0 - (-over.abs() / lim).exp()) * lim;
            st.target = end + damp;
        } else {
            let next = over * (-dt * 42.0).exp();
            st.target = end + if next.abs() < 0.35 { 0.0 } else { next };
        }
        ui.ctx.request_repaint();
    }

    if st
        .offset
        .step_within(st.target, Tuning::new(0.16, 1.0), dt, SPRING_POINTS)
    {
        ui.ctx.request_repaint();
    }

    let off = st.offset.value;
    let shown = (off * ui.ctx.pixels_per_point).round() / ui.ctx.pixels_per_point;

    let (old_clip, old_mask) = (ui.clip, ui.mask);
    let clip_rect = Rect {
        min: vec2(view.min.x - 24.0, view.min.y),
        max: vec2(view.max.x + 24.0, view.max.y),
    };
    ui.clip = ui.clip.intersect(clip_rect);

    let edge = |o: f32, m: f32| (o / 22.0).clamp(0.0, 1.0) * if m > 0.5 { 1.0 } else { 0.0 };
    let feather = Feather {
        left: 0.0,
        right: 0.0,
        top: fade_top * edge(off, max_scroll),
        bottom: fade_bottom * edge(max_scroll - off, max_scroll),
    };
    if feather.top > 0.5 || feather.bottom > 0.5 {
        ui.mask = ui.painter().add_mask(clip_rect, 0.0, false, feather);
    }

    let body = Rect {
        min: vec2(view.min.x, view.min.y - shown + inset_top),
        max: vec2(view.max.x, view.min.y - shown + inset_top + 1.0e5),
    };
    let (out, used) = ui.in_rect_sized(id.with("body"), body, f);

    ui.clip = old_clip;
    ui.mask = old_mask;

    let total_h = used.y + inset_top + inset_bottom;
    if (total_h - st.content_h).abs() > 0.5 {
        st.content_h = total_h;
        st.target = st.target.clamp(0.0, (total_h - h).max(0.0));
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id, st);
    out
}

/// Spring-animated expandable / collapsible section (`0 px` when closed, silky clipped height,
/// proportional spacing collapse, and smoothstep opacity reveal — zero final-frame pop!).
pub fn studio_collapsible(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    open: bool,
    f: impl FnOnce(&mut Ui),
) {
    let id = ui.make_id(("studio-collapsible", id_key));
    let mut sp: Spring = ui
        .ctx
        .try_get(id.with("sp"))
        .unwrap_or_else(|| Spring::new(if open { 1.0 } else { 0.0 }));
    let target = if open { 1.0 } else { 0.0 };
    if sp.step_within(target, anim_tuning(0.15), ui.ctx.dt, 0.001) {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id.with("sp"), sp);

    let t = sp.value.clamp(0.0, 1.0);
    if !open && t <= 0.002 {
        return;
    }

    let w = ui.available_width();
    let gap = if ui.used().height() > 0.0 {
        ui.spacing
    } else {
        0.0
    };
    let eff_gap = if t >= 0.996 { gap } else { gap * t };
    let start_y = ui.cursor.y + eff_gap;
    let body_max = Rect {
        min: vec2(ui.cursor.x, start_y),
        max: vec2((ui.cursor.x + w).max(ui.cursor.x + 1.0), start_y + 1.0e5),
    };

    let prev_h: f32 = ui.ctx.try_get(id.with("h")).unwrap_or(0.0);
    let measuring_first_frame = prev_h <= 1.0 && t < 0.996;
    let clip_h = if t >= 0.996 {
        1.0e5
    } else if measuring_first_frame {
        0.0
    } else {
        (prev_h * t).max(0.0)
    };

    let old_clip = ui.clip;
    let old_opacity = ui.opacity;
    if clip_h < 1.0e4 {
        let clip_r = Rect::from_min_size(vec2(ui.cursor.x - 16.0, start_y), vec2(w + 32.0, clip_h));
        ui.clip = ui.clip.intersect(clip_r);
    }
    let smooth_alpha = t * t * (3.0 - 2.0 * t);
    ui.opacity = if measuring_first_frame {
        0.0
    } else {
        (old_opacity * smooth_alpha).clamp(0.0, 1.0)
    };

    let (_, used) = ui.in_rect_sized(id.with("body"), body_max, f);

    ui.clip = old_clip;
    ui.opacity = old_opacity;

    let full_h = used.y.max(0.0);
    if (full_h - prev_h).abs() > 0.5 {
        ui.ctx.set(id.with("h"), full_h);
        if measuring_first_frame {
            ui.ctx.request_repaint();
        }
    }
    let alloc_h = if measuring_first_frame {
        0.0
    } else if t >= 0.996 {
        full_h
    } else {
        (full_h * t).max(0.0)
    };
    if alloc_h > 0.01 {
        // Scale the outer vertical spacing smoothly alongside height so closing glides to
        // exact 0 px with ZERO abrupt jump when the collapsible unmounts!
        if gap > 0.0 && t < 0.996 {
            ui.cursor.y -= gap - eff_gap;
        }
        let _ = ui.allocate_min(vec2(w, alloc_h), vec2(w.min(120.0), alloc_h));
    }
}
