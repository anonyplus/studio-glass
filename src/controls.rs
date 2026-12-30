//! Interactive architectural Studio Glass controls:
//! - [`studio_button`] / [`studio_button_min_w`] (`30 px` height, `6 px` chamfer)
//! - [`studio_toggle`] (single-convention `|` / `○` rocker with clean crystal actuator)
//! - [`studio_slider`] (calibrated 5-tick studio fader)
//! - [`studio_segment`] (`30 px` chamfered bay with gliding refractive crystal prism)
//! - [`studio_picker`] (`30 px` trigger + `Order::Popup` gliding prism dropdown)
//! - [`studio_text_input`] / [`studio_search_input`] / [`studio_password_input`] (`30 px` chamfered inputs)
//! - [`studio_badge`], [`studio_info_button`], and [`studio_palette_swatches`]

use crate::theme::{StudioPalette, active_palette, anim_tuning, palette};
use rust_glass::context::{Cursor, Sense};
use rust_glass::prelude::*;

/// A single keyboard shortcut target. Clicking the binding or its action
/// starts recording, or cancels while listening. The host owns key capture.
/// Pass an empty value for an unset binding or before the first key arrives.
pub fn studio_shortcut_id(
    ui: &mut Ui,
    key: impl std::hash::Hash,
    value: &str,
    recording: bool,
    width: f32,
) -> Response {
    let id = ui.make_id(("studio-shortcut", key));
    let rect = ui.allocate_fixed(vec2(width.max(100.0), CONTROL_HEIGHT));
    let response = ui.interact(id, rect, Sense::Click);
    let label = match (recording, value.is_empty()) {
        (true, true) => "Press keys…",
        (false, true) => "Unassigned",
        _ => value,
    };
    if response.hovered {
        ui.ctx.cursor = Cursor::Pointer;
        let hint = if recording { "Cancel recording (Esc)" } else { "Click to record a shortcut" };
        tooltip(ui.ctx, id, rect, &format!("{label} · {hint}"));
    }
    let hover = ui.ctx.animate_bool(id.with("hover"), response.hovered, anim_tuning(0.1));
    let palette = active_palette(ui.ctx);
    let accent = if recording { Color::hex(0xE8605C) } else { palette.accent };
    let fg = ui.surface.text_color();
    let style = TextStyle::new(11.5).weight(Weight::Semibold);
    let action = ui.layout_text(if recording { "Cancel" } else { "Record" }, &style);
    let split = rect.max.x - action.size.x - 31.0;
    let text = ui.layout_text(label, &style.truncate((split - rect.min.x - 16.0).max(1.0)));
    let center = rect.center().y;
    let mut p = ui.painter();
    p.fill(rect, 6.0, palette.surface_tint.alpha(0.055 + 0.045 * hover));
    p.stroke(rect, 6.0, 1.0, accent.alpha(if recording { 0.8 } else { 0.2 + 0.24 * hover }));
    p.fill(Rect::from_min_size(vec2(split, center - 8.0), vec2(1.0, 16.0)), 0.0, palette.border_tint.alpha(0.24));
    p.text(vec2(rect.min.x + 9.0, center - text.size.y * 0.5), &text, fg);
    p.fill(Rect::from_center_size(vec2(split + 11.0, center), vec2(6.0, 6.0)), Corner::Capsule, accent);
    p.text(vec2(split + 20.0, center - action.size.y * 0.5), &action, fg);
    response
}

/// Standard architectural control height (`30 px`) shared across buttons, segments, pickers,
/// and single-line text/search inputs so toolbar rows align pixel-for-pixel.
pub const CONTROL_HEIGHT: f32 = 30.0;

/// Architectural Studio Glass button style variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioBtn {
    Quiet,
    Primary,
    Danger,
}

/// Crisp `6 px`-chamfered Studio Glass button (`30 px` tall) with subtle top Fresnel catchlight.
pub fn studio_button(ui: &mut Ui, label: &str, style: StudioBtn) -> Response {
    studio_button_min_w(ui, label, style, 34.0)
}

/// Fixed minimum-width variant of [`studio_button`] so dynamic labels keep a rock-solid width.
pub fn studio_button_min_w(ui: &mut Ui, label: &str, style: StudioBtn, min_w: f32) -> Response {
    let id = ui.next_id();
    studio_button_inner(ui, id, label, style, min_w)
}

/// Keyed variant of [`studio_button_min_w`] whose hover/press spring state stays intact
/// when conditional sibling widgets mount or unmount in the same row.
pub fn studio_button_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    label: &str,
    style: StudioBtn,
    min_w: f32,
) -> Response {
    let id = ui.make_id(("studio-btn", id_key));
    studio_button_inner(ui, id, label, style, min_w)
}

fn studio_button_inner(
    ui: &mut Ui,
    id: Id,
    label: &str,
    style: StudioBtn,
    min_w: f32,
) -> Response {
    let txt_style = TextStyle::new(12.0).weight(if style == StudioBtn::Primary {
        Weight::Semibold
    } else {
        Weight::Medium
    });
    let layout = ui.layout_text(label, &txt_style);
    let w = (layout.size.x + 24.0).max(min_w);
    let h = CONTROL_HEIGHT;
    let rect = ui.allocate_fixed(vec2(w, h));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered, anim_tuning(0.12));
    let press = ui
        .ctx
        .animate_bool(id.with("p"), r.held, anim_tuning(0.09));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let danger = Color::hex(0xDF5855);

    let (fill, border, text_col, spec_a) = match style {
        StudioBtn::Quiet => (
            pal.surface_tint.alpha(if dark {
                0.055 + 0.045 * hov - 0.015 * press
            } else {
                0.045 + 0.040 * hov + 0.015 * press
            }),
            pal.border_tint.alpha(if dark {
                0.12 + 0.10 * hov
            } else {
                0.13 + 0.10 * hov
            }),
            ui.surface.text_color().fade(0.84 + 0.16 * hov),
            if dark { 0.10 + 0.06 * hov } else { 0.55 },
        ),
        StudioBtn::Primary => (
            pal.accent.alpha(if dark {
                0.86 + 0.12 * hov - 0.10 * press
            } else {
                0.90 + 0.08 * hov - 0.08 * press
            }),
            pal.spec_tint.alpha(if dark { 0.28 + 0.18 * hov } else { 0.22 }),
            if dark { Color::hex(0x0B0C0E) } else { Color::WHITE },
            0.28,
        ),
        StudioBtn::Danger => (
            danger.alpha(if dark {
                0.20 + 0.14 * hov - 0.05 * press
            } else {
                0.14 + 0.12 * hov
            }),
            danger.alpha(0.45 + 0.22 * hov),
            if dark {
                Color::hex(0xFCA5A5)
            } else {
                Color::hex(0xB91C1C)
            },
            0.10,
        ),
    };

    {
        let mut p = ui.painter();
        if style == StudioBtn::Primary {
            p.shadow(
                rect.expand(1.0),
                6.0,
                7.0,
                pal.accent.alpha(if dark { 0.22 + 0.10 * hov } else { 0.16 }),
            );
        }
        p.fill(rect, 6.0, fill);
        p.stroke(rect, 6.0, 1.0, border);
        let spec = Rect::from_min_size(
            vec2(rect.min.x + 6.0, rect.min.y + 0.6),
            vec2((rect.width() - 12.0).max(0.0), 1.0),
        );
        p.fill(spec, 0.0, pal.spec_tint.alpha(spec_a));
        p.text_centered(rect, &layout, text_col, 1.0);
    }

    r
}

/// Compact chamfered `?` / Info button (`30×30 px`) with hover tooltip and active accent state
/// for progressive disclosure of explanations without cluttering pages.
pub fn studio_info_button(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    active: bool,
    hover_tip: &str,
) -> Response {
    let id = ui.make_id(("studio-info-btn", id_key));
    let rect = ui.allocate_fixed(vec2(CONTROL_HEIGHT, CONTROL_HEIGHT));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }
    if r.hovered && !hover_tip.is_empty() {
        tooltip(ui.ctx, id, rect, hover_tip);
    }

    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered || active, anim_tuning(0.11));
    let on_t = ui
        .ctx
        .animate_bool(id.with("on"), active, anim_tuning(0.12));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let style = TextStyle::new(12.2).weight(Weight::Semibold);
    let layout = ui.layout_text("?", &style);
    let fg = ui
        .surface
        .secondary_color()
        .fade(0.75 + 0.25 * hov)
        .lerp(accent, on_t);

    let mut p = ui.painter();
    let base_fill = pal.surface_tint.alpha(if dark {
        0.048 + 0.042 * hov
    } else {
        0.040 + 0.036 * hov
    });
    let fill = base_fill.lerp(accent.alpha(if dark { 0.16 } else { 0.13 }), on_t);
    let border = pal
        .border_tint
        .alpha(if dark { 0.12 + 0.09 * hov } else { 0.13 + 0.09 * hov })
        .lerp(accent.alpha(0.58), on_t);
    p.fill(rect, 6.0, fill);
    p.stroke(rect, 6.0, 1.0, border);
    let spec = Rect::from_min_size(
        vec2(rect.min.x + 6.0, rect.min.y + 0.6),
        vec2((rect.width() - 12.0).max(0.0), 1.0),
    );
    p.fill(spec, 0.0, pal.spec_tint.alpha(if dark { 0.11 } else { 0.55 }));
    p.text_centered(rect, &layout, fg, 1.0);
    r
}

/// Crisp chamfered micro-badge (`20 px` tall, `6 px` radius).
pub fn studio_badge(ui: &mut Ui, text: &str, tint: Color) {
    let style = TextStyle::new(10.4).weight(Weight::Semibold);
    let layout = ui.layout_text(text, &style);
    let rect = ui.allocate_fixed(vec2(layout.size.x + 14.0, 20.0));
    let mut p = ui.painter();
    p.fill(rect, 6.0, tint.alpha(0.15));
    p.stroke(rect, 6.0, 1.0, tint.alpha(0.32));
    p.text_centered(rect, &layout, tint, 1.0);
}

/// Illuminated Glass Rocker Switch (`46×22 px`, `5 px` chamfer):
/// - Recessed channel with clean international **`|`** (ON, left) and **`○`** (OFF, right) indices
/// - Smooth bevelled crystal sliding actuator cap (no duplicate vertical bar inside the knob!)
pub fn studio_toggle(ui: &mut Ui, on: &mut bool) -> bool {
    let id = ui.next_id();
    studio_toggle_inner(ui, id, on)
}

/// Keyed variant of [`studio_toggle`] whose animation state stays intact even when
/// sibling controls conditionally mount or unmount before it in the same row.
pub fn studio_toggle_id(ui: &mut Ui, id_key: impl std::hash::Hash, on: &mut bool) -> bool {
    let id = ui.make_id(("studio-toggle", id_key));
    studio_toggle_inner(ui, id, on)
}

fn studio_toggle_inner(ui: &mut Ui, id: Id, on: &mut bool) -> bool {
    let rect = ui.allocate_fixed(vec2(46.0, 22.0));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }
    let mut changed = false;
    if r.clicked {
        *on = !*on;
        changed = true;
    }

    let t = ui.ctx.animate_bool(id.with("t"), *on, anim_tuning(0.13));
    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered, anim_tuning(0.12));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let off_fill = pal.surface_tint.alpha(if dark {
        0.055 + 0.03 * hov
    } else {
        0.075 + 0.03 * hov
    });
    let on_fill = accent.alpha(if dark { 0.28 } else { 0.24 });
    let ch_fill = off_fill.lerp(on_fill, t);
    let ch_border = pal
        .border_tint
        .alpha(if dark {
            0.13 + 0.07 * hov
        } else {
            0.16 + 0.07 * hov
        })
        .lerp(accent.alpha(0.62), t);

    let pad = 3.0;
    let knob_w = 20.0;
    let knob_h = rect.height() - pad * 2.0;
    let x_off = rect.min.x + pad;
    let x_on = rect.max.x - pad - knob_w;
    let kx = x_off + (x_on - x_off) * t;
    let knob_rect = Rect::from_min_size(vec2(kx, rect.min.y + pad), vec2(knob_w, knob_h));

    {
        let mut p = ui.painter();
        p.fill(rect, 5.0, ch_fill);
        p.stroke(rect, 5.0, 1.0, ch_border);

        // Single clean track convention: luminous `|` on left (ON), etched `○` on right (OFF)
        if t > 0.02 {
            let slit_r = Rect::from_center_size(
                vec2(rect.min.x + 11.5, rect.center().y),
                vec2(1.8, 7.6),
            );
            p.fill(slit_r, 0.9, accent.alpha(0.92 * t));
        }
        if t < 0.98 {
            let dot_r = Rect::from_center_size(
                vec2(rect.max.x - 11.5, rect.center().y),
                vec2(5.2, 5.2),
            );
            p.stroke(
                dot_r,
                Corner::Capsule,
                1.1,
                pal.border_tint
                    .alpha((if dark { 0.28 } else { 0.34 }) * (1.0 - t)),
            );
        }

        // Smooth bevelled crystal actuator block (clean tactile surface — no duplicate `|`!)
        p.shadow(
            knob_rect.expand(0.5),
            3.5,
            5.0,
            Color::BLACK.alpha(if dark { 0.34 } else { 0.14 }),
        );
        let cap_top = if dark {
            pal.surface_tint
                .alpha(0.30 + 0.12 * t + 0.06 * hov)
                .lerp(accent.alpha(0.38), t * 0.25)
        } else {
            Color::WHITE.alpha(0.98)
        };
        let cap_bot = if dark {
            pal.surface_tint.alpha(0.15 + 0.08 * t + 0.04 * hov)
        } else {
            pal.bg_bot.alpha(0.94)
        };
        p.gradient(knob_rect, 3.5, cap_top, cap_bot, vec2(0.0, 1.0));
        p.stroke(
            knob_rect,
            3.5,
            0.9,
            if dark {
                pal.spec_tint.alpha(0.32 + 0.24 * t)
            } else {
                pal.border_tint.alpha(0.20)
            },
        );
        // Subtle 1 px top Fresnel catchlight on the pure smooth crystal actuator cap
        let spec = Rect::from_min_size(
            vec2(knob_rect.min.x + 3.0, knob_rect.min.y + 0.7),
            vec2(knob_rect.width() - 6.0, 1.0),
        );
        p.fill(spec, 0.0, pal.spec_tint.alpha(if dark { 0.44 } else { 0.90 }));
    }

    changed
}

/// Calibrated Studio Glass Fader — recessed precision groove with 5 calibration micro-ticks
/// and a vertical chamfered crystal fader cap etched with a luminous index hairline.
pub fn studio_slider(
    ui: &mut Ui,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    tint: Color,
) -> bool {
    let id = ui.next_id();
    studio_slider_inner(ui, id, val, range, width, tint)
}

/// Keyed variant of [`studio_slider`] whose hover/drag animation stays intact even when
/// sibling controls mount or unmount before it in the same row.
pub fn studio_slider_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    tint: Color,
) -> bool {
    let id = ui.make_id(("studio-slider", id_key));
    studio_slider_inner(ui, id, val, range, width, tint)
}

fn studio_slider_inner(
    ui: &mut Ui,
    id: Id,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    tint: Color,
) -> bool {
    let rect = ui.allocate_fixed(vec2(width, 26.0));
    let r = ui.interact(id, rect, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let min_v = *range.start();
    let max_v = *range.end();
    let span = (max_v - min_v).max(1e-6);
    let pad_x = 7.0;
    let track_l = rect.min.x + pad_x;
    let track_r = rect.max.x - pad_x;
    let track_w = (track_r - track_l).max(1.0);

    let mut changed = false;
    if (r.held || r.pressed)
        && let Some(pt) = r.pointer
    {
        let norm = ((pt.x - track_l) / track_w).clamp(0.0, 1.0);
        let next = min_v + norm * span;
        if (next - *val).abs() > 1e-4 {
            *val = next;
            changed = true;
        }
    }

    let norm = ((*val - min_v) / span).clamp(0.0, 1.0);
    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered || r.held, anim_tuning(0.12));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let cy = rect.center().y - 2.0;

    let cap_w = 11.0 + 1.2 * hov;
    let cap_h = 19.0 + 1.4 * hov;
    let cx = track_l + track_w * norm;
    let cap_rect = Rect::from_center_size(vec2(cx, cy), vec2(cap_w, cap_h));

    {
        let mut p = ui.painter();
        let groove = Rect::from_min_size(vec2(track_l, cy - 1.8), vec2(track_w, 3.6));
        p.fill(
            groove,
            2.0,
            pal.surface_tint.alpha(if dark { 0.09 } else { 0.11 }),
        );
        let fill_w = (track_w * norm).max(0.0);
        if fill_w > 0.5 {
            let fill_r = Rect::from_min_size(vec2(track_l, cy - 1.8), vec2(fill_w, 3.6));
            p.shadow(fill_r.expand(1.5), 2.0, 5.5, tint.alpha(0.30));
            p.fill(fill_r, 2.0, tint.alpha(0.88));
        }
        for i in 0..=4 {
            let frac = i as f32 * 0.25;
            let tx = track_l + track_w * frac;
            let major = i == 0 || i == 2 || i == 4;
            let tick_h = if major { 4.0 } else { 2.5 };
            let tick_r = Rect::from_min_size(vec2(tx - 0.5, cy + 4.5), vec2(1.0, tick_h));
            p.fill(
                tick_r,
                0.0,
                pal.border_tint.alpha(if dark {
                    if major { 0.20 } else { 0.11 }
                } else if major {
                    0.22
                } else {
                    0.12
                }),
            );
        }

        p.shadow(
            cap_rect.expand(0.6),
            3.5,
            6.0,
            Color::BLACK.alpha(if dark { 0.36 } else { 0.15 }),
        );
        let cap_top = if dark {
            pal.surface_tint.alpha(0.30 + 0.10 * hov)
        } else {
            Color::WHITE.alpha(0.96)
        };
        let cap_bot = if dark {
            pal.surface_tint.alpha(0.15 + 0.06 * hov)
        } else {
            pal.bg_bot.alpha(0.96)
        };
        p.gradient(cap_rect, 3.5, cap_top, cap_bot, vec2(0.0, 1.0));
        p.stroke(
            cap_rect,
            3.5,
            0.9,
            if dark {
                pal.spec_tint.alpha(0.34 + 0.22 * hov)
            } else {
                pal.border_tint.alpha(0.22)
            },
        );
        let idx_line = Rect::from_center_size(cap_rect.center(), vec2(1.6, cap_h - 8.0));
        p.fill(idx_line, 0.8, tint);
    }

    changed
}

/// Chamfered Glass Prism Selector (`30 px` tall, `6 px` chamfer) with a spring-gliding
/// refractive crystal prism and glowing bottom accent rail.
pub fn studio_segment(ui: &mut Ui, selected: &mut usize, labels: &[&str], width: f32) -> bool {
    let id = ui.next_id();
    studio_segment_inner(ui, id, selected, labels, width)
}

/// Keyed variant of [`studio_segment`] whose gliding prism keeps its spring state even
/// when sibling controls conditionally appear or disappear in the same row.
pub fn studio_segment_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    selected: &mut usize,
    labels: &[&str],
    width: f32,
) -> bool {
    let id = ui.make_id(("studio-segment", id_key));
    studio_segment_inner(ui, id, selected, labels, width)
}

fn studio_segment_inner(
    ui: &mut Ui,
    id: Id,
    selected: &mut usize,
    labels: &[&str],
    width: f32,
) -> bool {
    if labels.is_empty() {
        return false;
    }
    let n = labels.len();
    let reset = *selected >= n;
    if reset {
        *selected = 0;
    }
    let h = CONTROL_HEIGHT;
    let pad = 3.0;
    let rect = ui.allocate_fixed(vec2(width, h));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let inner_w = (width - pad * 2.0).max(1.0);
    let item_w = inner_w / n as f32;
    let before = *selected;

    if r.clicked
        && let Some(pt) = r.pointer
    {
        let idx = (((pt.x - (rect.min.x + pad)) / item_w).floor().max(0.0) as usize).min(n - 1);
        *selected = idx;
    }

    let changed = *selected != before;
    let target_x = item_w * (*selected as f32 + 0.5);
    let mut pos: Spring = ui
        .ctx
        .try_get(id.with("pos"))
        .unwrap_or_else(|| Spring::new(target_x));
    if reset {
        pos = Spring::new(target_x);
    }
    if pos.step_within(target_x, anim_tuning(0.15), ui.ctx.dt, 0.05) {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id.with("pos"), pos);

    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;
    let prism_rect = Rect::from_center_size(
        vec2(rect.min.x + pad + pos.value, rect.center().y),
        vec2((item_w - 2.0).max(8.0), h - pad * 2.0),
    );

    {
        let mut p = ui.painter();
        p.fill(
            rect,
            6.0,
            pal.surface_tint.alpha(if dark { 0.042 } else { 0.050 }),
        );
        p.stroke(
            rect,
            6.0,
            1.0,
            pal.border_tint.alpha(if dark { 0.095 } else { 0.11 }),
        );
    }

    let mat = Material {
        refraction: 14.0,
        depth: 7.0,
        dispersion: 0.30,
        blur: 1.8,
        haze: 0.0,
        rim: 0.76,
        rim_width: 0.85,
        shadow: 0.09,
        shadow_radius: 6.0,
        shadow_y: 2.0,
        tint: Some(if dark {
            pal.surface_tint.alpha(0.10)
        } else {
            Color::WHITE.alpha(0.68)
        }),
        ..Material::CLEAR
    };
    ui.glass(id.with("g"), prism_rect, 4.5, mat, false);

    let layouts: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            let st = TextStyle::new(12.0).weight(if i == *selected {
                Weight::Semibold
            } else {
                Weight::Medium
            });
            ui.layout_text(lbl, &st)
        })
        .collect();

    let text_col = ui.surface.text_color();
    let quiet_col = ui.surface.secondary_color().fade(0.76);
    let mut p = ui.painter();
    p.stroke(prism_rect, 4.5, 0.9, accent.alpha(0.30));
    let line_w = (prism_rect.width() * 0.42).clamp(14.0, 34.0);
    let rail_r = Rect::from_center_size(
        vec2(prism_rect.center().x, prism_rect.max.y - 1.5),
        vec2(line_w, 2.0),
    );
    p.shadow(rail_r.expand(1.5), 1.0, 5.0, accent.alpha(0.55));
    p.fill(rail_r, 1.0, accent);

    for (i, layout) in layouts.iter().enumerate() {
        let cell = Rect::from_min_size(
            vec2(rect.min.x + pad + item_w * i as f32, rect.min.y + pad),
            vec2(item_w, h - pad * 2.0),
        );
        let col = if i == *selected { text_col } else { quiet_col };
        p.text_centered(cell, layout, col, 1.0);
    }

    changed
}

#[derive(Clone, Copy, Debug, Default)]
struct PickerMotion {
    open_t: Spring,
    highlight_y: Spring,
    scroll: Spring,
    scroll_target: f32,
    initialized: bool,
    opened_frame: u64,
    kb_idx: usize,
    option_count: usize,
}

/// Gliding Glass Picker (`30 px` chamfered trigger + `Order::Popup` glass dropdown with
/// gliding prism highlight, keyboard navigation, and smooth zero-scrollbar wheel scrolling).
pub fn studio_picker(ui: &mut Ui, selected: &mut usize, options: &[&str], width: f32) -> bool {
    let id = ui.next_id();
    studio_picker_inner(ui, id, selected, options, width)
}

/// Keyed variant of [`studio_picker`] whose open/highlight state persists even when
/// sibling controls conditionally mount or unmount before it.
pub fn studio_picker_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    selected: &mut usize,
    options: &[&str],
    width: f32,
) -> bool {
    let id = ui.make_id(("studio-picker", id_key));
    studio_picker_inner(ui, id, selected, options, width)
}

fn studio_picker_inner(
    ui: &mut Ui,
    id: Id,
    selected: &mut usize,
    options: &[&str],
    width: f32,
) -> bool {
    if options.is_empty() {
        if ui.ctx.popup_open(id) {
            ui.ctx.set_popup(id, false);
        }
        ui.ctx.set(id.with("motion"), PickerMotion::default());
        return false;
    }
    if *selected >= options.len() {
        *selected = 0;
    }

    let h = CONTROL_HEIGHT;
    let rect = ui.allocate_fixed(vec2(width, h));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let mut is_open = ui.ctx.popup_open(id);
    let mut st: PickerMotion = ui.ctx.get(id.with("motion"));
    // Downloads and filters can remove rows while the popup has keyboard focus.
    // Never apply an Enter press to the old row number in the replacement list.
    if st.initialized && st.option_count != options.len() {
        if is_open {
            ui.ctx.set_popup(id, false);
            is_open = false;
        }
        st = PickerMotion::default();
    }
    if !st.initialized {
        st.option_count = options.len();
        st.open_t = Spring::new(0.0);
        st.highlight_y = Spring::new(*selected as f32 * 30.0);
        st.scroll = Spring::new(0.0);
        st.scroll_target = 0.0;
        st.kb_idx = *selected;
        st.initialized = true;
    }

    if r.clicked {
        is_open = !is_open;
        ui.ctx.set_popup(id, is_open);
        if is_open {
            st.opened_frame = ui.ctx.frame;
            st.kb_idx = *selected;
            let row_h = 30.0f32;
            let target_row_y = *selected as f32 * row_h;
            st.highlight_y = Spring::new(target_row_y);
            let max_vis = 240.0f32;
            let total_h = options.len() as f32 * row_h;
            if total_h > max_vis {
                let centered = (target_row_y - max_vis * 0.4).clamp(0.0, total_h - max_vis);
                st.scroll_target = centered;
                st.scroll = Spring::new(centered);
            } else {
                st.scroll_target = 0.0;
                st.scroll = Spring::new(0.0);
            }
        }
    }

    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered || is_open, anim_tuning(0.11));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let sel_text = options[*selected];
    let txt_style = TextStyle::new(12.2)
        .weight(Weight::Medium)
        .truncate((width - 36.0).max(24.0));
    let txt_layout = ui.layout_text(sel_text, &txt_style);
    let txt_col = ui.surface.text_color().fade(0.90 + 0.10 * hov);
    let chev_col = ui
        .surface
        .secondary_color()
        .lerp(accent, if is_open { 0.85 } else { 0.25 * hov });

    {
        let mut p = ui.painter();
        let fill = pal.surface_tint.alpha(if dark {
            0.048 + 0.036 * hov + if is_open { 0.025 } else { 0.0 }
        } else {
            0.042 + 0.030 * hov + if is_open { 0.020 } else { 0.0 }
        });
        let border = if is_open {
            accent.alpha(0.54)
        } else {
            pal.border_tint.alpha(if dark {
                0.11 + 0.09 * hov
            } else {
                0.12 + 0.09 * hov
            })
        };
        p.fill(rect, 6.0, fill);
        p.stroke(rect, 6.0, 1.0, border);
        let spec = Rect::from_min_size(
            vec2(rect.min.x + 8.0, rect.min.y + 0.6),
            vec2((rect.width() - 16.0).max(0.0), 1.0),
        );
        p.fill(
            spec,
            0.0,
            pal.spec_tint.alpha(if dark { 0.12 } else { 0.62 }),
        );
        p.text(
            vec2(rect.min.x + 11.0, rect.center().y - txt_layout.size.y * 0.5),
            &txt_layout,
            txt_col,
        );
        p.icon(
            vec2(rect.max.x - 14.0, rect.center().y),
            12.0,
            if is_open {
                Icon::ChevronUp
            } else {
                Icon::ChevronDown
            },
            chev_col,
        );
    }

    let dt = ui.ctx.dt;
    let target_open = if is_open { 1.0 } else { 0.0 };
    if st
        .open_t
        .step_within(target_open, anim_tuning(0.13), dt, 0.005)
    {
        ui.ctx.request_repaint();
    }
    let open_v = st.open_t.value.clamp(0.0, 1.0);
    let mut changed = false;

    if is_open || open_v > 0.02 {
        let row_h = 30.0f32;
        let pad = 5.0f32;
        let total_rows_h = options.len() as f32 * row_h;
        let max_list_h = 240.0f32;
        let list_h = total_rows_h.min(max_list_h);
        let full_h = list_h + pad * 2.0;
        let panel_w = width.max(200.0).min(ui.ctx.screen.width() - 24.0);

        let room_below = ui.ctx.screen.max.y - rect.max.y - 12.0;
        let open_above = room_below < full_h && rect.min.y > full_h + 16.0;

        let panel_x = rect.min.x.clamp(
            ui.ctx.screen.min.x + 10.0,
            (ui.ctx.screen.max.x - panel_w - 10.0).max(10.0),
        );
        let anim_h = (full_h * (0.72 + 0.28 * open_v)).max(24.0);
        let panel_y = if open_above {
            rect.min.y - 5.0 - anim_h
        } else {
            rect.max.y + 5.0
        };
        let panel_rect = Rect::from_min_size(vec2(panel_x, panel_y), vec2(panel_w, anim_h));
        let list_rect = Rect::from_min_size(
            vec2(panel_rect.min.x + pad, panel_rect.min.y + pad),
            vec2(panel_w - pad * 2.0, (anim_h - pad * 2.0).max(1.0)),
        );

        let pop_layer = ui
            .ctx
            .layer(id.with("picker-pop"), rust_glass::context::Order::Popup);

        if is_open && ui.ctx.frame > st.opened_frame {
            let outside_click = ui.ctx.pressed_outside(panel_rect)
                && !ui.ctx.input.pointer.is_some_and(|pt| rect.contains(pt));
            if ui.ctx.input.take_key(rust_glass::input::Key::Escape) || outside_click {
                is_open = false;
                ui.ctx.set_popup(id, false);
            } else if ui.ctx.input.take_key(rust_glass::input::Key::Down) {
                st.kb_idx = (st.kb_idx + 1).min(options.len() - 1);
                let row_y = st.kb_idx as f32 * row_h;
                if row_y + row_h > st.scroll_target + list_h {
                    st.scroll_target = (row_y + row_h - list_h).max(0.0);
                }
                ui.ctx.request_repaint();
            } else if ui.ctx.input.take_key(rust_glass::input::Key::Up) {
                st.kb_idx = st.kb_idx.saturating_sub(1);
                let row_y = st.kb_idx as f32 * row_h;
                if row_y < st.scroll_target {
                    st.scroll_target = row_y;
                }
                ui.ctx.request_repaint();
            } else if ui.ctx.input.take_key(rust_glass::input::Key::Enter) {
                if *selected != st.kb_idx {
                    *selected = st.kb_idx;
                    changed = true;
                }
                is_open = false;
                ui.ctx.set_popup(id, false);
            }
        }

        let max_scroll = (total_rows_h - list_h).max(0.0);
        if is_open && max_scroll > 0.5 {
            let wheel = ui.ctx.scroll_area_axes(
                id.with("picker-scroll"),
                panel_rect,
                pop_layer,
                false,
                true,
            );
            if wheel.y != 0.0 {
                st.scroll_target = (st.scroll_target - wheel.y).clamp(0.0, max_scroll);
                ui.ctx.request_repaint();
            }
        }
        st.scroll_target = st.scroll_target.clamp(0.0, max_scroll);
        if st
            .scroll
            .step_within(st.scroll_target, Tuning::new(0.14, 1.0), dt, 0.25)
        {
            ui.ctx.request_repaint();
        }
        let scroll_y = st.scroll.value;

        let mut hovered_row: Option<usize> = None;
        let mut clicked_row: Option<usize> = None;
        if is_open {
            let _ = ui.ctx.interact(
                id.with("panel-catch"),
                panel_rect,
                ui.ctx.screen,
                pop_layer,
                Sense::Hover,
            );
            for idx in 0..options.len() {
                let ry = list_rect.min.y + idx as f32 * row_h - scroll_y;
                if ry + row_h < list_rect.min.y - 2.0 || ry > list_rect.max.y + 2.0 {
                    continue;
                }
                let row_r =
                    Rect::from_min_size(vec2(list_rect.min.x, ry), vec2(list_rect.width(), row_h));
                let row_resp = ui.ctx.interact(
                    id.with(("row", idx)),
                    row_r,
                    list_rect,
                    pop_layer,
                    Sense::Click,
                );
                if row_resp.hovered {
                    hovered_row = Some(idx);
                    st.kb_idx = idx;
                    ui.ctx.cursor = Cursor::Pointer;
                }
                if row_resp.clicked {
                    clicked_row = Some(idx);
                }
            }
        }

        if let Some(pick) = clicked_row {
            if *selected != pick {
                *selected = pick;
                changed = true;
            }
            ui.ctx.set_popup(id, false);
        }

        let focus_idx = hovered_row.unwrap_or(st.kb_idx.min(options.len() - 1));
        let target_hy = focus_idx as f32 * row_h;
        if st
            .highlight_y
            .step_within(target_hy, anim_tuning(0.11), dt, 0.25)
        {
            ui.ctx.request_repaint();
        }

        let panel_mat = Material {
            refraction: 18.0,
            depth: 10.0,
            dispersion: 0.42,
            blur: 8.0,
            haze: 0.16,
            rim: 0.84,
            rim_width: 0.95,
            shadow: 0.22,
            shadow_radius: 18.0,
            shadow_y: 8.0,
            tint: Some(if dark {
                pal.bg_top.alpha(0.84)
            } else {
                Color::WHITE.alpha(0.88)
            }),
            ..Material::CLEAR
        };
        let mut panel_glass = Glass::new(panel_rect, 8.0, panel_mat);
        panel_glass.darkness = Some(if dark { 1.0 } else { 0.0 });

        let hi_y = list_rect.min.y + st.highlight_y.value - scroll_y;
        let hi_rect =
            Rect::from_min_size(vec2(list_rect.min.x, hi_y), vec2(list_rect.width(), row_h));
        let hi_mat = Material {
            refraction: 20.0,
            depth: 9.0,
            dispersion: 0.85,
            across_dispersion: 0.45,
            blur: 2.0,
            haze: 0.0,
            rim: 0.88,
            rim_width: 0.9,
            shadow: 0.10,
            shadow_radius: 8.0,
            shadow_y: 2.0,
            tint: Some(if dark {
                pal.surface_tint.alpha(0.11)
            } else {
                Color::WHITE.alpha(0.76)
            }),
            ..Material::CLEAR
        };
        let mut hi_glass = Glass::new(hi_rect, 6.0, hi_mat);
        hi_glass.darkness = Some(if dark { 1.0 } else { 0.0 });

        let row_layouts: Vec<(usize, Rect, _)> = (0..options.len())
            .filter_map(|idx| {
                let ry = list_rect.min.y + idx as f32 * row_h - scroll_y;
                if ry + row_h < list_rect.min.y - 2.0 || ry > list_rect.max.y + 2.0 {
                    return None;
                }
                let row_r =
                    Rect::from_min_size(vec2(list_rect.min.x, ry), vec2(list_rect.width(), row_h));
                let l_style = TextStyle::new(12.0)
                    .weight(if idx == *selected || idx == focus_idx {
                        Weight::Semibold
                    } else {
                        Weight::Regular
                    })
                    .truncate((list_rect.width() - 34.0).max(24.0));
                let layout = ui.layout_text(options[idx], &l_style);
                Some((idx, row_r, layout))
            })
            .collect();

        let text_primary = ui.surface.text_color();
        let text_quiet = ui.surface.secondary_color().fade(0.84);
        let screen = ui.ctx.screen;

        {
            let mut p = ui.ctx.painter(pop_layer, screen);
            p.opacity = open_v;
            p.shadow(
                panel_rect.expand(1.0),
                8.0,
                16.0,
                Color::BLACK.alpha(if dark { 0.48 } else { 0.16 }),
            );
            p.glass(&panel_glass);
            p.stroke(
                panel_rect,
                8.0,
                1.0,
                pal.border_tint.alpha(if dark { 0.16 } else { 0.14 }),
            );
            let spec = Rect::from_min_size(
                vec2(panel_rect.min.x + 12.0, panel_rect.min.y + 0.6),
                vec2((panel_rect.width() - 24.0).max(0.0), 1.0),
            );
            p.fill(
                spec,
                0.0,
                pal.spec_tint.alpha(if dark { 0.22 } else { 0.90 }),
            );
        }

        {
            let mut p = ui.ctx.painter(pop_layer, list_rect);
            p.opacity = open_v;

            if hi_rect.max.y >= list_rect.min.y && hi_rect.min.y <= list_rect.max.y {
                p.glass(&hi_glass);
                p.stroke(hi_rect, 6.0, 0.9, accent.alpha(0.38));
                let rail = Rect::from_center_size(
                    vec2(hi_rect.min.x + 3.0, hi_rect.center().y),
                    vec2(2.4, 15.0),
                );
                p.shadow(rail.expand(1.5), Corner::Capsule, 5.0, accent.alpha(0.55));
                p.fill(rail, Corner::Capsule, accent);
            }

            for (idx, row_r, layout) in &row_layouts {
                let is_sel = *idx == *selected;
                let is_hi = *idx == focus_idx;
                let col = if is_sel || is_hi {
                    text_primary
                } else {
                    text_quiet
                };
                p.text(
                    vec2(row_r.min.x + 12.0, row_r.center().y - layout.size.y * 0.5),
                    layout,
                    col,
                );
                if is_sel {
                    p.icon(
                        vec2(row_r.max.x - 14.0, row_r.center().y),
                        12.0,
                        Icon::Check,
                        accent,
                    );
                }
            }
        }
    }

    ui.ctx.set(id.with("motion"), st);
    if changed {
        ui.ctx.request_relayout();
    }
    changed
}

fn studio_input_inner(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    width: f32,
    is_search: bool,
    is_password: bool,
) -> Response {
    let id = ui.next_id();
    let h = CONTROL_HEIGHT;
    let rect = ui.allocate_fixed(vec2(width.max(72.0), h));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let show_clear = is_search && !text.is_empty();
    let left_pad = if is_search { 30.0 } else { 11.0 };
    let right_pad = if show_clear { 26.0 } else { 10.0 };
    let inner_w = (rect.width() - left_pad - right_pad).max(32.0);
    let inner_rect = Rect::from_min_size(
        vec2(rect.min.x + left_pad, rect.min.y + 1.0),
        vec2(inner_w, h - 2.0),
    );

    let prev_focused: bool = ui.ctx.try_get(id.with("foc")).unwrap_or(false);
    let pointer_in = ui
        .ctx
        .input
        .pointer
        .is_some_and(|pt| rect.contains(pt));
    let hov = ui
        .ctx
        .animate_bool(id.with("h"), pointer_in || prev_focused, anim_tuning(0.11));

    let search_icon_col = ui
        .surface
        .secondary_color()
        .fade(0.62 + 0.25 * hov)
        .lerp(accent, if prev_focused { 0.72 } else { 0.0 });
    // Paint recessed chamfered Studio Glass bay FIRST so frameless text renders cleanly on top.
    {
        let mut p = ui.painter();
        let fill = pal.surface_tint.alpha(if dark {
            0.044 + 0.024 * hov + if prev_focused { 0.018 } else { 0.0 }
        } else {
            0.040 + 0.022 * hov + if prev_focused { 0.016 } else { 0.0 }
        });
        p.fill(rect, 6.0, fill);
        if is_search {
            p.icon(
                vec2(rect.min.x + 15.0, rect.center().y),
                13.5,
                Icon::Search,
                search_icon_col,
            );
        }
    }

    let prev_ctrl_h = ui.ctx.theme.control_height;
    ui.ctx.theme.control_height = h - 2.0;
    let mut edit_resp = ui.in_rect(id.with("in"), inner_rect, |ui| {
        let mut te = TextEdit::new(text)
            .frameless()
            .style(TextStyle::new(12.2))
            .hint(hint)
            .width(inner_w);
        if is_password {
            te = te.password();
        }
        ui.add(te)
    });
    ui.ctx.theme.control_height = prev_ctrl_h;

    if show_clear {
        let cr = Rect::from_center_size(
            vec2(rect.max.x - 14.0, rect.center().y),
            vec2(18.0, 18.0),
        );
        let x = ui.interact(id.with("clr"), cr, Sense::Click);
        if x.hovered {
            ui.ctx.cursor = Cursor::Pointer;
        }
        let xh = ui.ctx.animate_bool(id.with("xh"), x.hovered, anim_tuning(0.10));
        let x_col = ui
            .surface
            .secondary_color()
            .lerp(ui.surface.text_color(), xh);
        let mut p = ui.painter();
        if xh > 0.01 {
            p.fill(cr, Corner::Capsule, pal.surface_tint.alpha(0.12 * xh));
        }
        p.icon(cr.center(), 10.5, Icon::Close, x_col);
        if x.clicked {
            text.clear();
            edit_resp.changed = true;
            ui.ctx.set_focus(Some(edit_resp.id));
        }
    }

    ui.ctx.set(id.with("foc"), edit_resp.focused);

    // Paint crisp 6 px border & focus highlight AFTER TextEdit so focus rings have zero 1-frame lag!
    {
        let mut p = ui.painter();
        let border = if edit_resp.focused {
            accent.alpha(0.72)
        } else {
            pal.border_tint.alpha(if dark {
                0.11 + 0.09 * hov
            } else {
                0.12 + 0.09 * hov
            })
        };
        p.stroke(rect, 6.0, if edit_resp.focused { 1.25 } else { 1.0 }, border);
        let spec = Rect::from_min_size(
            vec2(rect.min.x + 8.0, rect.min.y + 0.6),
            vec2((rect.width() - 16.0).max(0.0), 1.0),
        );
        p.fill(
            spec,
            0.0,
            pal.spec_tint.alpha(if dark { 0.11 } else { 0.58 }),
        );
    }

    edit_resp.rect = rect;
    edit_resp
}

/// Crisp `30 px` tall, `6 px`-chamfered single-line Studio Glass text input that aligns
/// pixel-for-pixel with [`studio_button`], [`studio_segment`], and [`studio_picker`].
pub fn studio_text_input(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    studio_input_inner(ui, text, hint, width, false, false)
}

/// Crisp `30 px` tall, `6 px`-chamfered Studio Glass search input with leading magnifier icon
/// and inline clear `×` button.
pub fn studio_search_input(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    studio_input_inner(ui, text, hint, width, true, false)
}

/// Crisp `30 px` tall, `6 px`-chamfered Studio Glass password/secret input.
pub fn studio_password_input(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    studio_input_inner(ui, text, hint, width, false, true)
}

/// Tactile chamfered color-palette swatch selector for [`StudioPalette`].
pub fn studio_palette_swatches(ui: &mut Ui, selected: &mut StudioPalette, dark: bool) -> bool {
    let mut changed = false;
    for &theme in StudioPalette::ALL {
        let active = *selected == theme;
        let pal = palette(theme, dark);
        let id = ui.make_id(("studio-pal-swatch", theme.index()));
        let rect = ui.allocate_fixed(vec2(46.0, 28.0));
        let r = ui.interact(id, rect, Sense::Click);
        if r.hovered || r.held {
            ui.ctx.cursor = Cursor::Pointer;
        }
        if r.hovered {
            tooltip(ui.ctx, id, rect, theme.label());
        }
        if r.clicked && !active {
            *selected = theme;
            changed = true;
        }
        let on_t = ui
            .ctx
            .animate_bool(id.with("on"), active, anim_tuning(0.13));
        let hov = ui
            .ctx
            .animate_bool(id.with("h"), r.hovered, anim_tuning(0.12));

        let mut p = ui.painter();
        if on_t > 0.05 {
            p.shadow(
                rect.expand(1.0),
                6.0,
                7.0,
                pal.accent.alpha(if dark { 0.30 } else { 0.22 } * on_t),
            );
        }
        p.gradient(rect, 6.0, pal.bg_top, pal.bg_bot, vec2(0.2, 1.0));
        let border = pal
            .border_tint
            .alpha(if dark {
                0.16 + 0.14 * hov
            } else {
                0.18 + 0.14 * hov
            })
            .lerp(pal.accent.alpha(0.92), on_t);
        p.stroke(rect, 6.0, if active { 1.4 } else { 1.0 }, border);

        let spec = Rect::from_min_size(
            vec2(rect.min.x + 6.0, rect.min.y + 0.7),
            vec2(rect.width() - 12.0, 1.0),
        );
        p.fill(
            spec,
            0.0,
            pal.spec_tint.alpha(if dark { 0.20 } else { 0.75 }),
        );

        let cy = rect.center().y - if active { 1.0 } else { 0.0 };
        let d1 = Rect::from_center_size(vec2(rect.center().x - 7.5, cy), vec2(9.5, 9.5));
        let d2 = Rect::from_center_size(vec2(rect.center().x + 7.5, cy), vec2(7.5, 7.5));
        p.fill(d1, Corner::Capsule, pal.accent);
        p.fill(d2, Corner::Capsule, pal.secondary);

        if on_t > 0.05 {
            let rail = Rect::from_center_size(
                vec2(rect.center().x, rect.max.y - 2.0),
                vec2(18.0 * on_t, 2.0),
            );
            p.fill(rail, 1.0, pal.accent);
        }
    }
    changed
}

/// Architectural 2×3 Glass Anchor Matrix (`52 px` tall, `6 px` chamfer) with a 2D
/// spring-gliding refractive crystal prism — ideal for screen corner/edge home positions
/// (Top-Left, Top, Top-Right, Bottom-Left, Bottom, Bottom-Right).
pub fn studio_anchor_grid(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    selected: &mut usize,
    labels: &[&str; 6],
    width: f32,
) -> bool {
    let id = ui.make_id(("studio-anchor-grid", id_key));
    let h = 52.0f32;
    let pad = 4.0f32;
    let gap = 3.0f32;
    let rect = ui.allocate_fixed(vec2(width.max(156.0), h));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let cell_w = ((rect.width() - pad * 2.0 - gap * 2.0) / 3.0).max(24.0);
    let cell_h = ((rect.height() - pad * 2.0 - gap) / 2.0).max(16.0);

    let cell_rect = |idx: usize| -> Rect {
        let r = idx / 3;
        let c = idx % 3;
        Rect::from_min_size(
            vec2(
                rect.min.x + pad + c as f32 * (cell_w + gap),
                rect.min.y + pad + r as f32 * (cell_h + gap),
            ),
            vec2(cell_w, cell_h),
        )
    };

    let mut changed = false;
    let mut hovered_idx: Option<usize> = None;
    for idx in 0..6 {
        let cr = cell_rect(idx);
        let resp = ui.interact(id.with(("cell", idx)), cr, Sense::Click);
        if resp.hovered || resp.held {
            ui.ctx.cursor = Cursor::Pointer;
            hovered_idx = Some(idx);
        }
        if resp.clicked && *selected != idx {
            *selected = idx;
            changed = true;
        }
    }

    let sel = (*selected).min(5);
    let target = cell_rect(sel).center() - rect.min;
    let mut sx: Spring = ui
        .ctx
        .try_get(id.with("gx"))
        .unwrap_or_else(|| Spring::new(target.x));
    let mut sy: Spring = ui
        .ctx
        .try_get(id.with("gy"))
        .unwrap_or_else(|| Spring::new(target.y));
    let moving_x = sx.step_within(target.x, anim_tuning(0.15), ui.ctx.dt, 0.05);
    let moving_y = sy.step_within(target.y, anim_tuning(0.15), ui.ctx.dt, 0.05);
    if moving_x || moving_y {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id.with("gx"), sx);
    ui.ctx.set(id.with("gy"), sy);

    // Outer recessed architectural bay with subtle horizontal midpoint screen-horizon rule
    {
        let mut p = ui.painter();
        p.fill(
            rect,
            6.0,
            pal.surface_tint.alpha(if dark { 0.042 } else { 0.048 }),
        );
        p.stroke(
            rect,
            6.0,
            1.0,
            pal.border_tint.alpha(if dark { 0.11 } else { 0.13 }),
        );
        let mid_y = rect.center().y;
        p.line(
            vec2(rect.min.x + 8.0, mid_y),
            vec2(rect.max.x - 8.0, mid_y),
            1.0,
            pal.border_tint.alpha(if dark { 0.055 } else { 0.065 }),
        );
        if let Some(hi) = hovered_idx
            && hi != sel
        {
            p.fill(
                cell_rect(hi),
                4.5,
                pal.surface_tint.alpha(if dark { 0.05 } else { 0.045 }),
            );
        }
    }

    // 2D spring-gliding refractive glass prism matching `studio_segment` & `top_glass_nav`
    let prism_rect = Rect::from_center_size(
        rect.min + vec2(sx.value, sy.value),
        vec2(cell_w, cell_h),
    );
    let mat = Material {
        refraction: 14.0,
        depth: 7.0,
        dispersion: 0.30,
        blur: 1.8,
        haze: 0.0,
        rim: 0.78,
        rim_width: 0.85,
        shadow: 0.10,
        shadow_radius: 6.0,
        shadow_y: 2.0,
        tint: Some(if dark {
            pal.surface_tint.alpha(0.11)
        } else {
            Color::WHITE.alpha(0.72)
        }),
        ..Material::CLEAR
    };
    ui.glass(id.with("prism"), prism_rect, 4.5, mat, false);

    let layouts: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            let st = TextStyle::new(10.5).weight(if i == sel {
                Weight::Semibold
            } else {
                Weight::Medium
            });
            ui.layout_text(lbl, &st)
        })
        .collect();

    let text_active = ui.surface.text_color();
    let text_muted = ui.surface.secondary_color();
    {
        let mut p = ui.painter();
        p.stroke(
            prism_rect,
            4.5,
            0.9,
            pal.spec_tint.alpha(if dark { 0.24 } else { 0.55 }),
        );
        // Subtle glowing edge indicator showing whether Top or Bottom anchor is active
        let rail_y = if sel < 3 {
            prism_rect.min.y + 1.4
        } else {
            prism_rect.max.y - 2.4
        };
        let rail_w = (cell_w * 0.42).clamp(14.0, 26.0);
        let rail = Rect::from_min_size(
            vec2(prism_rect.center().x - rail_w * 0.5, rail_y),
            vec2(rail_w, 1.8),
        );
        p.shadow(rail.expand(1.5), 1.0, 4.0, accent.alpha(0.45));
        p.fill(rail, 0.9, accent);

        for (i, layout) in layouts.iter().enumerate() {
            let cr = cell_rect(i);
            let col = if i == sel {
                text_active
            } else if hovered_idx == Some(i) {
                text_active.fade(0.82)
            } else {
                text_muted.fade(0.66)
            };
            p.text_centered(cr, layout, col, 1.0);
        }
    }

    changed
}

#[cfg(test)]
mod dynamic_list_tests {
    use super::*;

    #[test]
    fn changing_or_emptying_an_open_list_clears_the_keyboard_row() {
        let mut ctx = Context::new();
        ctx.begin_frame(vec2(360.0, 240.0), 1.0, 0.0, &[]);
        let screen = ctx.screen;
        region(&mut ctx, "test", screen, |ui| {
            for (i, options) in [&["one"][..], &[][..]].into_iter().enumerate() {
                let id = ui.make_id(("studio-picker", i));
                ui.ctx.set_popup(id, true);
                ui.ctx.set(id.with("motion"), PickerMotion {
                    initialized: true,
                    option_count: 5,
                    kb_idx: 4,
                    ..Default::default()
                });
                let mut selected = 4;
                assert!(!studio_picker_id(ui, i, &mut selected, options, 160.0));
                assert!(!ui.ctx.popup_open(id));
                let motion: PickerMotion = ui.ctx.get(id.with("motion"));
                assert_eq!(motion.kb_idx, 0);
                if !options.is_empty() { assert_eq!(selected, 0); }
            }
        });
        ctx.end_frame();
    }

    #[test]
    fn filtering_segments_recovers_without_reporting_a_click() {
        let mut ctx = Context::new();
        ctx.begin_frame(vec2(320.0, 180.0), 1.0, 0.0, &[]);
        let screen = ctx.screen;
        region(&mut ctx, "test", screen, |ui| {
            let mut selected = 3;
            assert!(!studio_segment_id(ui, "mode", &mut selected, &["One", "Two"], 160.0));
            assert_eq!(selected, 0);
        });
        ctx.end_frame();
    }
}
