//! Interactive architectural Studio Glass controls:
//! - [`studio_button`] / [`studio_button_min_w`] (`30 px` height, `6 px` chamfer)
//! - [`studio_toggle`] (single-convention `|` / `○` rocker with clean crystal actuator)
//! - [`studio_slider`] (calibrated 5-tick studio fader)
//! - [`studio_segment`] (`30 px` chamfered bay with gliding refractive crystal prism)
//! - [`studio_picker`] (`30 px` trigger + `Order::Popup` gliding prism dropdown)
//! - [`studio_text_input`] / [`studio_search_input`] / [`studio_password_input`] (`30 px` chamfered inputs)
//! - [`studio_badge`], [`studio_info_button`], and [`studio_palette_swatches`]

use crate::theme::{
    StudioPalette, active_palette, anim_tuning, draw_prism_catchlight, palette,
    studio_glass_frost, studio_glass_material, studio_liquidity,
};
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
    let rect = ui.allocate_fixed(vec2(width.max(120.0), CONTROL_HEIGHT));
    let response = ui.interact(id, rect, Sense::Click);
    let unassigned = !recording && value.is_empty();
    let label = match (recording, value.is_empty()) {
        (true, true) => "Press keys…",
        (false, true) => "Unassigned",
        _ => value,
    };
    if response.hovered {
        ui.ctx.cursor = Cursor::Pointer;
        let hint = if recording {
            "Click or press Esc to cancel recording"
        } else {
            "Click to record a new shortcut"
        };
        studio_tooltip(ui.ctx, id, rect, &format!("{label} · {hint}"));
    }
    let hover = ui
        .ctx
        .animate_bool(id.with("hover"), response.hovered, anim_tuning(0.10));
    let press = ui
        .ctx
        .animate_bool(id.with("press"), response.held, anim_tuning(0.08));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let rec_col = Color::hex(0xE8605C);
    let accent = if recording { rec_col } else { pal.accent };
    if recording {
        ui.ctx.request_repaint();
    }
    let pulse = if recording {
        0.55 + 0.45 * ((ui.ctx.time as f32) * 5.2).sin().abs()
    } else {
        1.0
    };

    let fg = ui.surface.text_color();
    let val_col = if recording {
        rec_col
    } else if unassigned {
        ui.surface.secondary_color().fade(0.58)
    } else {
        fg
    };
    let val_style = TextStyle::new(11.6).weight(if unassigned {
        Weight::Regular
    } else {
        Weight::Semibold
    });
    let act_style = TextStyle::new(11.2).weight(Weight::Medium);
    let action = ui.layout_text(if recording { "Cancel" } else { "Record" }, &act_style);
    let split = rect.max.x - action.size.x - 27.0;
    let text = ui.layout_text(label, &val_style.truncate((split - rect.min.x - 14.0).max(1.0)));
    let center = rect.center().y;
    let draw_r = if press > 0.01 {
        rect.shrink(0.45 * press)
    } else {
        rect
    };

    let fill = if recording {
        rec_col.alpha(if dark { 0.14 } else { 0.11 })
    } else {
        pal.surface_tint.alpha(if dark {
            0.052 + 0.042 * hover
        } else {
            0.046 + 0.036 * hover
        })
    };
    let border = if recording {
        rec_col.alpha(0.68 + 0.22 * pulse)
    } else {
        pal.border_tint.alpha(if dark {
            0.14 + 0.14 * hover
        } else {
            0.16 + 0.14 * hover
        })
    };

    let mut p = ui.painter();
    p.fill(draw_r, 6.0, fill);
    p.stroke(draw_r, 6.0, if recording { 1.25 } else { 1.0 }, border);
    let spec = Rect::from_min_size(
        vec2(draw_r.min.x + 7.0, draw_r.min.y + 0.6),
        vec2((draw_r.width() - 14.0).max(0.0), 1.0),
    );
    p.fill(spec, 0.0, pal.spec_tint.alpha(if dark { 0.13 + 0.10 * hover } else { 0.65 }));
    p.fill(
        Rect::from_min_size(vec2(split, center - 7.5), vec2(1.0, 15.0)),
        0.0,
        pal.border_tint.alpha(if dark { 0.18 } else { 0.16 }),
    );
    p.text(
        vec2(draw_r.min.x + 9.0, center - text.size.y * 0.5),
        &text,
        val_col,
    );
    let dot_r = Rect::from_center_size(vec2(split + 9.5, center), vec2(5.5, 5.5));
    if recording {
        p.shadow(dot_r.expand(2.0), Corner::Capsule, 5.0, rec_col.alpha(0.55 * pulse));
    }
    p.fill(dot_r, Corner::Capsule, accent.alpha(if recording { pulse } else { 0.85 }));
    p.text(
        vec2(split + 17.5, center - action.size.y * 0.5),
        &action,
        fg.fade(if recording { 0.96 } else { 0.78 + 0.20 * hover }),
    );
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
        let draw_r = if press > 0.01 {
            rect.shrink(0.55 * press)
        } else {
            rect
        };
        let mut p = ui.painter();
        if style == StudioBtn::Primary {
            p.shadow(
                draw_r.expand(1.0),
                6.0,
                7.0,
                pal.accent.alpha(if dark { 0.22 + 0.12 * hov } else { 0.16 + 0.08 * hov }),
            );
        }
        p.fill(draw_r, 6.0, fill);
        p.stroke(draw_r, 6.0, 1.0, border);
        let spec = Rect::from_min_size(
            vec2(draw_r.min.x + 6.0, draw_r.min.y + 0.6),
            vec2((draw_r.width() - 12.0).max(0.0), 1.0),
        );
        p.fill(spec, 0.0, pal.spec_tint.alpha(spec_a));
        p.text_centered(draw_r, &layout, text_col, 1.0);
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
        studio_tooltip(ui.ctx, id, rect, hover_tip);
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

/// Compact crisp vector icon micro-button with hover halo and press compression springs.
#[allow(clippy::too_many_arguments)]
pub fn studio_icon_button_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    icon: Icon,
    size: f32,
    active: bool,
    tint: Option<Color>,
    tooltip: &str,
) -> Response {
    let id = ui.make_id(("studio-ico-btn", id_key));
    let sz = size.max(24.0);
    let rect = ui.allocate_fixed(vec2(sz, sz));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }
    if r.hovered && !tooltip.is_empty() {
        studio_tooltip(ui.ctx, id, rect, tooltip);
    }

    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered || active, anim_tuning(0.11));
    let press = ui
        .ctx
        .animate_bool(id.with("p"), r.held, anim_tuning(0.08));
    let on_t = ui
        .ctx
        .animate_bool(id.with("on"), active, anim_tuning(0.12));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let base_tint = tint.unwrap_or(pal.accent);
    let draw_r = if press > 0.01 {
        rect.shrink(0.5 * press)
    } else {
        rect
    };

    let ico_col = if let Some(tcol) = tint {
        tcol.fade(0.84 + 0.16 * hov)
    } else {
        ui.surface
            .secondary_color()
            .fade(0.76 + 0.24 * hov)
            .lerp(base_tint, on_t)
    };
    let mut p = ui.painter();
    if hov > 0.01 || on_t > 0.01 {
        let fill = pal
            .surface_tint
            .alpha(if dark { 0.085 * hov } else { 0.065 * hov })
            .lerp(base_tint.alpha(if dark { 0.16 } else { 0.13 }), on_t);
        p.fill(draw_r, 6.0, fill);
        if on_t > 0.05 {
            p.stroke(draw_r, 6.0, 1.0, base_tint.alpha(0.45 * on_t));
        }
    }
    p.icon(draw_r.center(), (sz * 0.48).clamp(11.0, 16.0), icon, ico_col);
    r
}

/// Sizing policy for [`studio_segment_sized_id`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentSizing {
    /// Uniform equal-width cells (automatically falls back to [`Self::AutoFit`] if any label
    /// would be squeezed tighter than comfortable padding!).
    #[default]
    Equal,
    /// Intrinsic proportional cell widths sized to each label + consistent horizontal padding,
    /// with smooth spring-animated prism width morphing.
    AutoFit,
}

/// Compute `(cell_left_x, cell_width)` offsets inside `inner_w` according to [`SegmentSizing`].
pub fn compute_segment_cells(
    label_widths: &[f32],
    inner_w: f32,
    sizing: SegmentSizing,
) -> Vec<(f32, f32)> {
    let n = label_widths.len();
    if n == 0 {
        return Vec::new();
    }
    let min_pad = 12.0f32;
    let equal_w = inner_w / n as f32;
    let any_squished = label_widths.iter().any(|&lw| lw + min_pad > equal_w);
    let use_autofit = sizing == SegmentSizing::AutoFit || any_squished;
    if !use_autofit {
        return (0..n).map(|i| (equal_w * i as f32, equal_w)).collect();
    }
    let base: Vec<f32> = label_widths.iter().map(|&lw| (lw + 18.0).max(26.0)).collect();
    let base_sum: f32 = base.iter().sum::<f32>().max(1.0);
    let mut cells = Vec::with_capacity(n);
    let mut x = 0.0f32;
    if base_sum <= inner_w {
        let extra_each = (inner_w - base_sum) / n as f32;
        for &bw in &base {
            let cw = bw + extra_each;
            cells.push((x, cw));
            x += cw;
        }
    } else {
        let scale = inner_w / base_sum;
        for &bw in &base {
            let cw = bw * scale;
            cells.push((x, cw));
            x += cw;
        }
    }
    cells
}

/// Chamfered Glass Prism Selector (`30 px` tall, `6 px` chamfer) with a spring-gliding
/// refractive crystal prism and glowing bottom accent rail.
pub fn studio_segment(ui: &mut Ui, selected: &mut usize, labels: &[&str], width: f32) -> bool {
    let id = ui.next_id();
    studio_segment_inner(ui, id, selected, labels, width, SegmentSizing::Equal)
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
    studio_segment_inner(ui, id, selected, labels, width, SegmentSizing::Equal)
}

/// Keyed variant of [`studio_segment`] with explicit [`SegmentSizing`] (`Equal` or `AutoFit`).
pub fn studio_segment_sized_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    selected: &mut usize,
    labels: &[&str],
    width: f32,
    sizing: SegmentSizing,
) -> bool {
    let id = ui.make_id(("studio-segment", id_key));
    studio_segment_inner(ui, id, selected, labels, width, sizing)
}

#[derive(Clone, Copy, Debug, Default)]
struct SegmentMotion {
    pos: Spring,
    width_sp: Spring,
    lift: Spring,
    chase: Spring,
    initialized: bool,
    dragging: bool,
    drag_offset: f32,
    press_screen_x: f32,
    started_on_active: bool,
    drag_idx: usize,
    option_count: usize,
}

fn studio_segment_inner(
    ui: &mut Ui,
    id: Id,
    selected: &mut usize,
    labels: &[&str],
    width: f32,
    sizing: SegmentSizing,
) -> bool {
    if labels.is_empty() {
        return false;
    }
    let n = labels.len();
    let reset = *selected >= n;
    if reset {
        *selected = 0;
    }

    // Measure every label first so `AutoFit` (and anti-squish `Equal`) gives every item
    // balanced horizontal padding and smooth spring-morphed prism widths!
    let layouts: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            let st_txt = TextStyle::new(12.0).weight(if i == *selected {
                Weight::Semibold
            } else {
                Weight::Medium
            });
            ui.layout_text(lbl, &st_txt)
        })
        .collect();
    let label_ws: Vec<f32> = layouts.iter().map(|l| l.size.x).collect();
    let h = CONTROL_HEIGHT;
    let pad = 3.0;
    let min_natural_w = label_ws.iter().map(|&lw| lw + 18.0).sum::<f32>() + pad * 2.0;
    let actual_w = if sizing == SegmentSizing::AutoFit {
        width.max(min_natural_w)
    } else {
        width
    };
    let rect = ui.allocate_fixed(vec2(actual_w, h));
    let r = ui.interact(id, rect, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let ox = rect.min.x + pad;
    let inner_w = (actual_w - pad * 2.0).max(1.0);
    let cells = compute_segment_cells(&label_ws, inner_w, sizing);
    let center_for = |idx: usize| {
        let (cx0, cw) = cells[idx.min(n - 1)];
        cx0 + cw * 0.5
    };
    let width_for = |idx: usize| cells[idx.min(n - 1)].1;
    let nearest = |lx: f32| {
        for (i, &(cx0, cw)) in cells.iter().enumerate() {
            if lx < cx0 + cw {
                return i;
            }
        }
        n - 1
    };
    let lo = center_for(0);
    let hi = center_for(n - 1);

    let mut st: SegmentMotion = ui.ctx.get(id.with("segm"));
    if !st.initialized || reset || st.option_count != n {
        st.pos = Spring::new(center_for(*selected));
        st.width_sp = Spring::new(width_for(*selected));
        st.lift = Spring::new(0.0);
        st.chase = Spring::new(0.0);
        st.dragging = false;
        st.drag_idx = *selected;
        st.initialized = true;
        st.option_count = n;
    }

    let before = *selected;
    let mut drag_target: Option<f32> = None;
    if r.held {
        if let Some(pt) = r.pointer {
            let local_x = pt.x - ox;
            if r.pressed {
                st.press_screen_x = pt.x;
                st.dragging = false;
                st.started_on_active = (local_x - st.pos.value).abs() < st.width_sp.value * 0.52;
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
                let over = (raw - clamped).clamp(-9.0, 9.0) * 0.26;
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
    if changed && st.lift.value < 0.30 {
        st.lift.value = 0.32;
    }

    let dt = ui.ctx.dt;
    let target_x = drag_target.unwrap_or_else(|| center_for(*selected));
    let target_w = width_for(*selected);
    let follow = if drag_target.is_some() {
        anim_tuning(0.075)
    } else {
        anim_tuning(0.15)
    };
    let mut moving = st.pos.step_within(target_x, follow, dt, 0.05);
    moving |= st.width_sp.step_within(target_w, anim_tuning(0.14), dt, 0.1);
    let far = (st.pos.value - target_x).abs() > target_w * 0.14;
    let want_lift = st.dragging || (far && st.lift.value > 0.20);
    moving |= st
        .lift
        .step(want_lift as u32 as f32, anim_tuning(0.13), dt);

    let liq = studio_liquidity(ui.ctx);
    moving |= st
        .chase
        .step_within(st.pos.velocity.abs(), Tuning::new(0.20 + 0.14 * liq, 1.0), dt, 2.0);
    if moving {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id.with("segm"), st);

    let lift = st.lift.value.clamp(0.0, 1.0);
    let vel_norm = (st.pos.velocity.abs() / 560.0).clamp(0.0, 1.0);
    let drag_stretch = if st.dragging {
        let accel = st.chase.velocity / 1050.0;
        (0.04 + 0.09 * liq) * (accel / 1.6).tanh() * lift
    } else {
        0.0
    };
    let glide_stretch = (0.03 + 0.10 * liq) * vel_norm * (0.45 + 0.55 * lift);
    let sx = (1.0 + drag_stretch + glide_stretch).clamp(0.94, 1.13);
    let sy = (1.0 / sx.sqrt()).clamp(0.94, 1.04);

    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;
    let prism_w = ((st.width_sp.value - 2.0).max(8.0) * (1.0 + 0.02 * lift) * sx).min(inner_w);
    let prism_h = (h - pad * 2.0) * (1.0 + 0.05 * lift) * sy;
    let prism_rect = Rect::from_center_size(
        vec2(ox + st.pos.value, rect.center().y),
        vec2(prism_w, prism_h),
    );

    let hover_idx = if r.hovered && !r.held {
        r.pointer.map(|pt| nearest(pt.x - ox))
    } else {
        None
    };

    {
        let mut p = ui.painter();
        p.fill(
            rect,
            6.0,
            pal.surface_tint.alpha(if dark { 0.042 } else { 0.056 }),
        );
        p.stroke(
            rect,
            6.0,
            1.0,
            pal.border_tint.alpha(if dark { 0.095 } else { 0.11 }),
        );
        if let Some(hi_i) = hover_idx
            && hi_i != *selected
        {
            let (hx0, hw) = cells[hi_i];
            let hr = Rect::from_min_size(vec2(ox + hx0, rect.min.y + pad), vec2(hw, h - pad * 2.0));
            p.fill(hr, 4.5, pal.surface_tint.alpha(if dark { 0.045 } else { 0.042 }));
        }
    }

    let mat = studio_glass_material(ui.ctx, 14.0, 7.0, lift, vel_norm);
    ui.glass(id.with("g"), prism_rect, 4.5, mat, false);

    let text_col = ui.surface.text_color();
    let quiet_col = ui.surface.secondary_color().fade(0.76);
    let mut p = ui.painter();
    p.stroke(
        prism_rect,
        4.5,
        0.9,
        if dark {
            accent.alpha(0.28 + 0.16 * lift)
        } else {
            pal.border_tint.alpha(0.15 + 0.08 * lift)
        },
    );
    let top_spec = Rect::from_min_size(
        vec2(prism_rect.min.x + 6.0, prism_rect.min.y + 0.6),
        vec2((prism_rect.width() - 12.0).max(0.0), 1.0),
    );
    p.fill(
        top_spec,
        0.0,
        Color::WHITE.alpha(if dark { 0.22 } else { 0.86 }),
    );
    let line_w = (prism_rect.width() * 0.38).clamp(14.0, 30.0);
    let rail_r = Rect::from_center_size(
        vec2(prism_rect.center().x, prism_rect.max.y - 1.8),
        vec2(line_w, 1.8),
    );
    if dark {
        p.shadow(rail_r.expand(1.2), 1.0, 4.5, accent.alpha(0.45));
        p.fill(rail_r, 0.9, accent);
    } else {
        p.fill(rail_r, 0.9, accent.alpha(0.82));
    }

    for (i, layout) in layouts.iter().enumerate() {
        let (cx0, cw) = cells[i];
        let cell = Rect::from_min_size(vec2(ox + cx0, rect.min.y + pad), vec2(cw, h - pad * 2.0));
        let col = if i == *selected {
            text_col
        } else if hover_idx == Some(i) {
            text_col.fade(0.84)
        } else {
            quiet_col
        };
        let scale = if i == *selected { 1.0 + 0.04 * lift } else { 1.0 };
        p.text_centered(cell, layout, col, scale);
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

        let frost = studio_glass_frost(ui.ctx);
        let panel_mat = Material {
            refraction: 18.0,
            depth: 10.0,
            dispersion: 0.42,
            blur: 5.0 + frost * 12.0,
            haze: 0.08 + frost * 0.36,
            rim: 0.84,
            rim_width: 0.95,
            shadow: 0.22,
            shadow_radius: 18.0,
            shadow_y: 8.0,
            tint: Some(if dark {
                pal.bg_top.alpha(0.68 + frost * 0.24)
            } else {
                Color::WHITE.alpha(0.76 + frost * 0.18)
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
        let rect = ui.allocate_fixed(vec2(46.0, CONTROL_HEIGHT));
        let r = ui.interact(id, rect, Sense::Click);
        if r.hovered || r.held {
            ui.ctx.cursor = Cursor::Pointer;
        }
        if r.hovered {
            studio_tooltip(ui.ctx, id, rect, theme.label());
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
/// clickable & draggable spring-gliding refractive crystal prism — ideal for screen
/// corner/edge home positions (Top-Left, Top, Top-Right, Bottom-Left, Bottom, Bottom-Right).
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
    let r = ui.interact(id, rect, Sense::Drag);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;

    let cell_w = ((rect.width() - pad * 2.0 - gap * 2.0) / 3.0).max(24.0);
    let cell_h = ((rect.height() - pad * 2.0 - gap) / 2.0).max(16.0);

    let cell_rect = |idx: usize| -> Rect {
        let row = idx / 3;
        let col = idx % 3;
        Rect::from_min_size(
            vec2(
                rect.min.x + pad + col as f32 * (cell_w + gap),
                rect.min.y + pad + row as f32 * (cell_h + gap),
            ),
            vec2(cell_w, cell_h),
        )
    };
    let nearest_cell = |pt: Vec2| -> usize {
        let lx = (pt.x - (rect.min.x + pad)).max(0.0);
        let ly = (pt.y - (rect.min.y + pad)).max(0.0);
        let col = ((lx / (cell_w + gap)).floor() as usize).min(2);
        let row = ((ly / (cell_h + gap)).floor() as usize).min(1);
        row * 3 + col
    };

    let before = (*selected).min(5);
    let mut drag_pos: Option<Vec2> = None;
    let mut hovered_idx: Option<usize> = None;
    if r.held {
        if let Some(pt) = r.pointer {
            let idx = nearest_cell(pt);
            *selected = idx;
            let local = pt - rect.min;
            let cx = local.x.clamp(pad + cell_w * 0.5, rect.width() - pad - cell_w * 0.5);
            let cy = local.y.clamp(pad + cell_h * 0.5, rect.height() - pad - cell_h * 0.5);
            drag_pos = Some(vec2(cx, cy));
        }
    } else if r.hovered
        && let Some(pt) = r.pointer
    {
        hovered_idx = Some(nearest_cell(pt));
    }

    let sel = (*selected).min(5);
    let changed = sel != before;
    let target = drag_pos.unwrap_or_else(|| cell_rect(sel).center() - rect.min);
    let follow = if drag_pos.is_some() {
        anim_tuning(0.075)
    } else {
        anim_tuning(0.15)
    };

    let mut sx: Spring = ui
        .ctx
        .try_get(id.with("gx"))
        .unwrap_or_else(|| Spring::new(target.x));
    let mut sy: Spring = ui
        .ctx
        .try_get(id.with("gy"))
        .unwrap_or_else(|| Spring::new(target.y));
    let mut lift_sp: Spring = ui
        .ctx
        .try_get(id.with("glift"))
        .unwrap_or_else(|| Spring::new(0.0));
    if changed && lift_sp.value < 0.35 {
        lift_sp.value = 0.38;
    }
    let moving_x = sx.step_within(target.x, follow, ui.ctx.dt, 0.05);
    let moving_y = sy.step_within(target.y, follow, ui.ctx.dt, 0.05);
    let moving_l = lift_sp.step(r.held as u32 as f32, anim_tuning(0.13), ui.ctx.dt);
    if moving_x || moving_y || moving_l {
        ui.ctx.request_repaint();
    }
    ui.ctx.set(id.with("gx"), sx);
    ui.ctx.set(id.with("gy"), sy);
    ui.ctx.set(id.with("glift"), lift_sp);

    let lift = lift_sp.value.clamp(0.0, 1.0);
    let liq = studio_liquidity(ui.ctx);
    let vx = (sx.velocity.abs() / 520.0).clamp(0.0, 1.0);
    let vy = (sy.velocity.abs() / 360.0).clamp(0.0, 1.0);
    let vel_norm = vx.hypot(vy).clamp(0.0, 1.0);
    let scale_x = (1.0 + (0.04 + 0.10 * liq) * (vx - vy * 0.45) + 0.03 * lift).clamp(0.92, 1.14);
    let scale_y = (1.0 + (0.04 + 0.10 * liq) * (vy - vx * 0.45) + 0.03 * lift).clamp(0.92, 1.14);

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
        vec2(cell_w * scale_x, cell_h * scale_y),
    );
    let mat = studio_glass_material(ui.ctx, 14.0, 7.0, lift, vel_norm);
    ui.glass(id.with("prism"), prism_rect, 4.5, mat, false);

    let layouts: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, lbl)| {
            let st_txt = TextStyle::new(10.5).weight(if i == sel {
                Weight::Semibold
            } else {
                Weight::Medium
            });
            ui.layout_text(lbl, &st_txt)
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
            if dark {
                pal.spec_tint.alpha(0.24)
            } else {
                pal.border_tint.alpha(0.16)
            },
        );
        // Subtle crisp edge indicator showing whether Top or Bottom anchor is active
        let rail_y = if sel < 3 {
            prism_rect.min.y + 1.4
        } else {
            prism_rect.max.y - 2.4
        };
        let rail_w = (cell_w * 0.40).clamp(14.0, 24.0);
        let rail = Rect::from_min_size(
            vec2(prism_rect.center().x - rail_w * 0.5, rail_y),
            vec2(rail_w, 1.8),
        );
        if dark {
            p.shadow(rail.expand(1.2), 1.0, 4.0, accent.alpha(0.45));
            p.fill(rail, 0.9, accent);
        } else {
            p.fill(rail, 0.9, accent.alpha(0.82));
        }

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

/// Viewport-adaptive wrapping glass tooltip that scales its wrap width relative to the
/// window size (never covering a small floating window and never clipping past any edge).
pub fn studio_tooltip(ctx: &mut Context, id: Id, anchor: Rect, text: &str) {
    if text.trim().is_empty() || ctx.input.down {
        return;
    }
    let key = id.with("studio-tip");
    #[derive(Clone, Copy, Default)]
    struct HoverSince {
        t: f64,
        frame: u64,
    }
    let mut s: HoverSince = ctx.get(key);
    if s.frame + 1 < ctx.frame {
        s.t = ctx.time;
    }
    s.frame = ctx.frame;
    ctx.set(key, s);

    let wait = 0.32;
    let since = ctx.time - s.t - wait;
    if since <= 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64((0.001 - since).max(0.01)));
        return;
    }
    let t = (since / 0.14).min(1.0) as f32;
    if t < 1.0 {
        ctx.request_repaint();
    }
    let e = t * t * (3.0 - 2.0 * t);

    let rect = compute_adaptive_tooltip_rect(ctx, anchor, text);
    let pad_x = 10.0f32;
    let pad_y = 7.0f32;
    let text_max_w = (rect.width() - pad_x * 2.0).max(80.0);
    let style = TextStyle::new(11.6).weight(Weight::Medium).wrap(text_max_w);
    let layout = ctx.text.layout(text, &style);

    let dark = ctx.theme.dark;
    let pal = active_palette(ctx);
    let frost = studio_glass_frost(ctx);
    let anim_r = rect.scale_from_center(0.95 + 0.05 * e, 0.95 + 0.05 * e);
    let layer = ctx.layer(Id::new("studio-tooltip-layer"), rust_glass::context::Order::Tooltip);

    let mat = Material {
        refraction: 10.0,
        depth: 6.0,
        dispersion: 0.16,
        blur: 6.0 + frost * 8.0,
        haze: 0.14 + frost * 0.24,
        rim: 0.80,
        rim_width: 0.9,
        shadow: if dark { 0.26 } else { 0.12 },
        shadow_radius: 14.0,
        shadow_y: 5.0,
        tint: Some(if dark {
            pal.bg_top.alpha(0.90)
        } else {
            Color::WHITE.alpha(0.92)
        }),
        ..Material::CLEAR
    };
    let mut g = Glass::new(anim_r, 8.0, mat).presence(e);
    g.darkness = Some(if dark { 1.0 } else { 0.0 });
    let fg = if dark {
        Color::WHITE.fade(0.94 * e)
    } else {
        Color::hex(0x14171C).fade(0.94 * e)
    };

    let mut p = ctx.painter(layer, ctx.screen);
    p.opacity = e;
    p.shadow(
        anim_r.expand(0.8),
        8.0,
        12.0,
        Color::BLACK.alpha(if dark { 0.42 } else { 0.12 }),
    );
    p.glass(&g);
    p.stroke(
        anim_r,
        8.0,
        1.0,
        pal.border_tint.alpha(if dark { 0.18 } else { 0.14 }),
    );
    p.text(vec2(anim_r.min.x + pad_x, anim_r.min.y + pad_y), &layout, fg);
}

/// Compute the clamped, viewport-safe bounding rectangle for [`studio_tooltip`].
/// Caps tooltip width at `min(340, screen_w * 0.44)` so small floating windows are never
/// obscured, flips below the anchor when near the top edge, and clamps inside all four edges.
pub fn compute_adaptive_tooltip_rect(ctx: &mut Context, anchor: Rect, text: &str) -> Rect {
    let screen = ctx.screen;
    let margin = 10.0f32;
    let max_text_w = (screen.width() * 0.44)
        .clamp(160.0, 320.0)
        .min((screen.width() - margin * 2.0 - 20.0).max(110.0));
    let style = TextStyle::new(11.6).weight(Weight::Medium).wrap(max_text_w);
    let layout = ctx.text.layout(text, &style);
    let pad = vec2(20.0, 14.0);
    let size = vec2(
        (layout.size.x + pad.x).min((screen.width() - margin * 2.0).max(100.0)),
        (layout.size.y + pad.y).min((screen.height() - margin * 2.0).max(28.0)),
    );

    let above_y = anchor.min.y - 8.0 - size.y;
    let below_y = anchor.max.y + 8.0;
    let fits_above = above_y >= screen.min.y + margin;
    let fits_below = below_y + size.y <= screen.max.y - margin;
    let y = if fits_above {
        above_y
    } else if fits_below {
        below_y
    } else if (screen.max.y - anchor.max.y) >= (anchor.min.y - screen.min.y) {
        (below_y).min(screen.max.y - margin - size.y).max(screen.min.y + margin)
    } else {
        above_y.max(screen.min.y + margin)
    };
    let x = (anchor.center().x - size.x * 0.5).clamp(
        screen.min.x + margin,
        (screen.max.x - margin - size.x).max(screen.min.x + margin),
    );
    Rect::from_min_size(vec2(x, y), size)
}

/// Label with an interactive hover tooltip and subtle dotted underline cue so first-time users
/// immediately notice plain-English explanations are available for technical terms.
pub fn studio_label_tip(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    text: &str,
    style: TextStyle,
    col: Color,
    tip: &str,
) -> Response {
    let layout = ui.layout_text(text, &style);
    let rect = ui.allocate_fixed(vec2(layout.size.x + 2.0, layout.size.y.max(20.0)));
    let id = ui.make_id(("studio-label-tip", id_key));
    let r = ui.interact(id, rect, Sense::Hover);
    if r.hovered && !tip.is_empty() {
        studio_tooltip(ui.ctx, id, rect, tip);
    }
    let hov = ui.ctx.animate_bool(id.with("h"), r.hovered, anim_tuning(0.10));
    let text_r = Rect::from_min_size(
        vec2(rect.min.x, rect.center().y - layout.size.y * 0.5),
        layout.size,
    );
    let mut p = ui.painter();
    p.text_centered(text_r, &layout, col, 1.0);
    if !tip.is_empty() {
        let uy = (text_r.max.y + 1.5).min(rect.max.y - 0.5);
        let mut x = text_r.min.x;
        let dot_col = col.alpha(0.24 + 0.34 * hov);
        while x + 2.0 < text_r.max.x {
            p.fill(Rect::from_min_size(vec2(x, uy), vec2(2.0, 1.0)), 0.0, dot_col);
            x += 4.5;
        }
    }
    r
}

/// Real-time segmented audio level & peak-hold meter (`30 px` height aligned, `6 px` chamfer)
/// for microphone testing and acoustic calibration.
pub fn studio_level_meter(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    level: f32,
    peak: f32,
    active: bool,
    width: f32,
) {
    let id = ui.make_id(("studio-level-meter", id_key));
    let w = width.max(72.0);
    let rect = ui.allocate_fixed(vec2(w, CONTROL_HEIGHT));
    let target_lvl = if active { level.clamp(0.0, 1.0) } else { 0.0 };
    let target_pk = if active { peak.clamp(0.0, 1.0) } else { 0.0 };

    let mut sm_lvl: f32 = ui.ctx.try_get(id.with("lvl")).unwrap_or(0.0);
    let mut sm_pk: f32 = ui.ctx.try_get(id.with("pk")).unwrap_or(0.0);
    let dt = ui.ctx.dt.clamp(0.001, 0.05);
    let rise = (dt * 24.0).min(1.0);
    let fall = (dt * 8.0).min(1.0);
    sm_lvl += (target_lvl - sm_lvl) * if target_lvl > sm_lvl { rise } else { fall };
    sm_pk = if target_pk >= sm_pk {
        target_pk
    } else {
        (sm_pk - dt * 0.45).max(target_pk)
    };
    ui.ctx.set(id.with("lvl"), sm_lvl);
    ui.ctx.set(id.with("pk"), sm_pk);
    if active || sm_lvl > 0.005 || sm_pk > 0.005 {
        ui.ctx.request_repaint();
    }

    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let pad_x = 8.0f32;
    let bar_h = 8.0f32;
    let inner_w = (w - pad_x * 2.0).max(20.0);
    let track = Rect::from_center_size(rect.center(), vec2(inner_w, bar_h));

    let mut p = ui.painter();
    p.fill(
        rect,
        6.0,
        pal.surface_tint.alpha(if dark { 0.044 } else { 0.048 }),
    );
    p.stroke(
        rect,
        6.0,
        1.0,
        pal.border_tint.alpha(if dark { 0.11 } else { 0.12 }),
    );

    let segs = 18usize;
    let gap = 2.0f32;
    let seg_w = ((inner_w - gap * (segs - 1) as f32) / segs as f32).max(2.0);
    for i in 0..segs {
        let frac = (i as f32 + 0.5) / segs as f32;
        let sx = track.min.x + i as f32 * (seg_w + gap);
        let sr = Rect::from_min_size(vec2(sx, track.min.y), vec2(seg_w, bar_h));
        let lit = sm_lvl >= frac * 0.96 && sm_lvl > 0.015;
        let is_peak = active && sm_pk > 0.03 && ((sm_pk * segs as f32).floor() as usize).min(segs - 1) == i;
        let seg_col = if frac > 0.84 {
            Color::hex(0xEF4444)
        } else if frac > 0.64 {
            Color::hex(0xF59E0B)
        } else {
            Color::hex(0x34D399)
        };
        let fill = if lit || is_peak {
            seg_col.alpha(if lit { 0.92 } else { 0.65 })
        } else {
            pal.surface_tint.alpha(if dark { 0.09 } else { 0.10 })
        };
        p.fill(sr, 2.0, fill);
    }
}

/// Unified chamfered/capsule progress bar with subtle prismatic highlight sheen.
pub fn studio_progress_bar(ui: &mut Ui, progress: f32, width: f32, height: f32, accent: Color) {
    let w = width.max(24.0);
    let h = height.max(4.0);
    let track = ui.allocate_fixed(vec2(w, h));
    let frac = progress.clamp(0.0, 1.0);
    let fill_w = if frac > 0.0 {
        (w * frac).max(h)
    } else {
        0.0
    };
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let mut p = ui.painter();
    p.fill(
        track,
        Corner::Capsule,
        pal.surface_tint.alpha(if dark { 0.10 } else { 0.11 }),
    );
    if fill_w > 0.5 {
        let fill = Rect::from_min_size(track.min, vec2(fill_w, h));
        p.fill(fill, Corner::Capsule, accent);
        draw_prism_catchlight(&mut p, fill, h * 0.4, false, 0.32);
    }
}

/// Single plotted model/candidate point for [`studio_pareto_chart`].
#[derive(Clone, Debug)]
pub struct ParetoPoint {
    /// Display name shown in hover tooltip.
    pub label: String,
    /// Concise secondary metadata line (e.g. `"3.99% WER · 496 MB · 14.0× RT"`).
    pub subtitle: String,
    /// Horizontal metric (e.g. download MB or log-size; lower = further left).
    pub x: f32,
    /// Vertical error metric (e.g. WER %; lower = better = lower on chart).
    pub y: f32,
    /// True if this point lies on the Pareto-optimal frontier.
    pub on_frontier: bool,
    /// True if this point is currently active/selected.
    pub active: bool,
    /// True if this model is installed locally.
    pub installed: bool,
    /// True if this model supports native live streaming.
    pub streaming: bool,
}

/// Layout and axis configuration for [`studio_pareto_chart`].
#[derive(Clone, Debug)]
pub struct ParetoChartConfig<'a> {
    pub x_label: &'a str,
    pub y_label: &'a str,
    pub height: f32,
    /// When `true`, lower X is better (e.g. Download Size). When `false`, higher X is better (e.g. Speed × RT).
    pub lower_x_better: bool,
    /// Use log10 scaling on X axis (ideal for model sizes spanning 30 MB..2000 MB).
    pub log_x: bool,
}

/// Interactive Studio Glass Pareto Frontier scatter & staircase chart (`ui.painter()`).
///
/// Plots model tradeoffs (size or speed vs. WER error rate), highlights the Pareto-optimal
/// curve with Murmur's prismatic accent sheen, shows rich hover tooltips, and returns
/// `Some(index)` if the user clicks a point to inspect/select it.
pub fn studio_pareto_chart(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    points: &[ParetoPoint],
    cfg: &ParetoChartConfig<'_>,
) -> Option<usize> {
    let id = ui.make_id(("studio-pareto-chart", id_key));
    let w = ui.available_width().max(260.0);
    let h = cfg.height.clamp(160.0, 340.0);
    let rect = ui.allocate_fixed(vec2(w, h));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let accent = pal.accent;
    let sec = pal.secondary;

    let pad_l = 44.0f32;
    let pad_r = 18.0f32;
    let pad_t = 18.0f32;
    let pad_b = 30.0f32;
    let plot = Rect {
        min: vec2(rect.min.x + pad_l, rect.min.y + pad_t),
        max: vec2((rect.max.x - pad_r).max(rect.min.x + pad_l + 40.0), (rect.max.y - pad_b).max(rect.min.y + pad_t + 40.0)),
    };

    let map_x_val = |v: f32| -> f32 {
        if cfg.log_x {
            v.max(1.0).log10()
        } else {
            v
        }
    };

    let mut x_min = f32::INFINITY;
    let mut x_max = f32::NEG_INFINITY;
    let mut y_min = f32::INFINITY;
    let mut y_max = f32::NEG_INFINITY;
    for pt in points {
        let xv = map_x_val(pt.x);
        x_min = x_min.min(xv);
        x_max = x_max.max(xv);
        y_min = y_min.min(pt.y);
        y_max = y_max.max(pt.y);
    }
    if !x_min.is_finite() || !y_min.is_finite() {
        x_min = 0.0;
        x_max = 1.0;
        y_min = 0.0;
        y_max = 20.0;
    }
    let x_span = (x_max - x_min).max(0.15);
    let y_span = (y_max - y_min).max(1.5);
    let x_lo = x_min - x_span * 0.08;
    let x_hi = x_max + x_span * 0.08;
    let y_lo = (y_min - y_span * 0.12).max(0.0);
    let y_hi = y_max + y_span * 0.12;

    let to_screen = |x: f32, y: f32| -> Vec2 {
        let nx = ((map_x_val(x) - x_lo) / (x_hi - x_lo)).clamp(0.0, 1.0);
        // Lower Y (WER) = better = visually higher on chart when inverted? Keep standard
        // engineering Pareto convention: Y goes UP (lower WER at bottom, "better" corner clearly labeled).
        let ny = ((y - y_lo) / (y_hi - y_lo)).clamp(0.0, 1.0);
        vec2(
            plot.min.x + nx * plot.width(),
            plot.max.y - ny * plot.height(),
        )
    };

    let screen_pts: Vec<Vec2> = points.iter().map(|pt| to_screen(pt.x, pt.y)).collect();

    // Compute the mathematically strict monotonic Pareto lower-envelope over the plotted points:
    // - `lower_x_better = true` (e.g. Size MB): sweep ascending X, keep strictly decreasing Y.
    // - `lower_x_better = false` (e.g. Speed ×RT): sweep descending X, keep strictly decreasing Y.
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|&a, &b| {
        let cmp_x = if cfg.lower_x_better {
            points[a]
                .x
                .partial_cmp(&points[b].x)
                .unwrap_or(std::cmp::Ordering::Equal)
        } else {
            points[b]
                .x
                .partial_cmp(&points[a].x)
                .unwrap_or(std::cmp::Ordering::Equal)
        };
        cmp_x.then_with(|| {
            points[a]
                .y
                .partial_cmp(&points[b].y)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    let mut envelope_indices: Vec<usize> = Vec::new();
    let mut in_envelope = vec![false; points.len()];
    let mut best_y = f32::INFINITY;
    for idx in order {
        if points[idx].y < best_y - 1e-4 {
            best_y = points[idx].y;
            envelope_indices.push(idx);
            in_envelope[idx] = true;
        }
    }
    envelope_indices.sort_by(|&a, &b| {
        screen_pts[a]
            .x
            .partial_cmp(&screen_pts[b].x)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Hit-test nearest point within 14 px for hover callout & click selection.
    let resp = ui.interact(id, plot, Sense::Click);
    let mut hovered_idx: Option<usize> = None;
    if let Some(ptr) = resp.pointer
        && plot.expand(12.0).contains(ptr)
    {
        let mut best_d = 15.0f32;
        for (i, &sp) in screen_pts.iter().enumerate() {
            let d = (ptr.x - sp.x).hypot(ptr.y - sp.y);
            if d < best_d {
                best_d = d;
                hovered_idx = Some(i);
            }
        }
    }
    if hovered_idx.is_some() {
        ui.ctx.cursor = Cursor::Pointer;
    }
    let clicked_idx = if resp.clicked { hovered_idx } else { None };
    if let Some(hi) = hovered_idx {
        let pt = &points[hi];
        let sp = screen_pts[hi];
        let tag = if in_envelope[hi] {
            "Pareto Frontier"
        } else if pt.on_frontier {
            "Curated specialist"
        } else {
            "Catalog"
        };
        let stream_s = if pt.streaming { " · Live streaming" } else { " · Non-streaming" };
        studio_tooltip(
            ui.ctx,
            id.with(("tip", hi)),
            Rect::from_center_size(sp, vec2(16.0, 16.0)),
            &format!("{} ({tag}{stream_s})\n{}", pt.label, pt.subtitle),
        );
    }

    // Prepare axis & corner labels before taking painter borrow.
    let lbl_style = TextStyle::new(9.8).weight(Weight::Medium);
    let y_top_l = ui.layout_text(&format!("{y_hi:.0}%"), &lbl_style);
    let y_mid_l = ui.layout_text(&format!("{:.0}%", (y_lo + y_hi) * 0.5), &lbl_style);
    let y_bot_l = ui.layout_text(&format!("{y_lo:.0}%"), &lbl_style);
    let x_axis_l = ui.layout_text(cfg.x_label, &lbl_style);
    let y_axis_l = ui.layout_text(cfg.y_label, &lbl_style);
    let corner_note = if cfg.lower_x_better {
        "↙ Smaller & more accurate"
    } else {
        "↘ Faster & more accurate"
    };
    let corner_l = ui.layout_text(corner_note, &TextStyle::new(9.8).weight(Weight::Semibold));

    let quiet_dot = ui.surface.secondary_color().fade(0.45);
    let axis_col = ui.surface.secondary_color().fade(0.68);
    let mut p = ui.painter();
    p.fill(
        rect,
        10.0,
        pal.surface_tint.alpha(if dark { 0.036 } else { 0.040 }),
    );
    p.stroke(
        rect,
        10.0,
        1.0,
        pal.border_tint.alpha(if dark { 0.11 } else { 0.12 }),
    );
    draw_prism_catchlight(&mut p, rect, 14.0, false, if dark { 0.16 } else { 0.10 });

    // Calibrated subtle grid lines
    let grid_col = pal.border_tint.alpha(if dark { 0.075 } else { 0.085 });
    for step in 0..=4 {
        let frac = step as f32 / 4.0;
        let gy = plot.min.y + frac * plot.height();
        p.line(vec2(plot.min.x, gy), vec2(plot.max.x, gy), 1.0, grid_col);
        let gx = plot.min.x + frac * plot.width();
        p.line(vec2(gx, plot.min.y), vec2(gx, plot.max.y), 1.0, grid_col);
    }

    // Strict monotonic Pareto frontier polyline connecting non-dominated optimal models
    if envelope_indices.len() >= 2 {
        for pair in envelope_indices.windows(2) {
            let a = screen_pts[pair[0]];
            let b = screen_pts[pair[1]];
            p.line(a, b, 2.0, accent.alpha(if dark { 0.72 } else { 0.65 }));
        }
    }

    // Plot points: dominated muted dots first, then specialists & true Pareto frontier on top.
    for (i, pt) in points.iter().enumerate() {
        let sp = screen_pts[i];
        let is_hov = hovered_idx == Some(i);
        let is_env = in_envelope[i];
        let r_dot = if pt.active {
            6.5
        } else if is_hov {
            6.0
        } else if is_env {
            5.0
        } else if pt.on_frontier {
            4.2
        } else {
            3.4
        };
        let dot_col = if pt.active {
            accent
        } else if is_env {
            if pt.streaming { sec } else { accent.fade(0.88) }
        } else if pt.on_frontier {
            if pt.streaming {
                sec.fade(0.68)
            } else {
                accent.fade(0.55)
            }
        } else {
            quiet_dot
        };
        if pt.active || is_hov {
            let halo = Rect::from_center_size(sp, vec2(r_dot * 3.0, r_dot * 3.0));
            p.shadow(halo, Corner::Capsule, 8.0, dot_col.alpha(0.55));
            p.stroke(
                Rect::from_center_size(sp, vec2(r_dot * 2.5, r_dot * 2.5)),
                Corner::Capsule,
                1.2,
                dot_col.alpha(0.70),
            );
        }
        p.fill(
            Rect::from_center_size(sp, vec2(r_dot * 2.0, r_dot * 2.0)),
            Corner::Capsule,
            dot_col,
        );
        if pt.installed && !pt.active {
            p.stroke(
                Rect::from_center_size(sp, vec2(r_dot * 2.0 + 3.0, r_dot * 2.0 + 3.0)),
                Corner::Capsule,
                1.0,
                pal.spec_tint.alpha(if dark { 0.62 } else { 0.78 }),
            );
        }
    }

    p.text(vec2(rect.min.x + 8.0, plot.min.y - 5.0), &y_top_l, axis_col);
    p.text(
        vec2(rect.min.x + 8.0, plot.center().y - y_mid_l.size.y * 0.5),
        &y_mid_l,
        axis_col,
    );
    p.text(
        vec2(rect.min.x + 8.0, plot.max.y - y_bot_l.size.y + 2.0),
        &y_bot_l,
        axis_col,
    );
    p.text(vec2(plot.min.x + 4.0, rect.min.y + 4.0), &y_axis_l, axis_col);
    p.text(
        vec2(plot.center().x - x_axis_l.size.x * 0.5, rect.max.y - 18.0),
        &x_axis_l,
        axis_col,
    );
    let corner_x = if cfg.lower_x_better {
        plot.min.x + 6.0
    } else {
        (plot.max.x - corner_l.size.x - 6.0).max(plot.min.x + 6.0)
    };
    p.text(
        vec2(corner_x, plot.max.y - corner_l.size.y - 4.0),
        &corner_l,
        sec.fade(0.86),
    );

    clicked_idx
}

/// Format an `[r, g, b]` triplet as uppercase `#RRGGBB`.
pub fn format_hex_rgb(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

/// Parse `#RRGGBB` or `RRGGBB` (or 3-digit `#RGB`) into `[r, g, b]`.
pub fn parse_hex_rgb(raw: &str) -> Option<[u8; 3]> {
    let s = raw.trim().trim_start_matches('#');
    if s.len() == 6 {
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some([r, g, b])
    } else if s.len() == 3 {
        let r = u8::from_str_radix(&s[0..1], 16).ok()?;
        let g = u8::from_str_radix(&s[1..2], 16).ok()?;
        let b = u8::from_str_radix(&s[2..3], 16).ok()?;
        Some([r * 17, g * 17, b * 17])
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ColorPickerState {
    open_t: Spring,
    h: f32,
    s: f32,
    v: f32,
    last_rgb: u32,
    opened_frame: u64,
    initialized: bool,
}

/// Pure-Rust Studio Glass HSV Color Picker (`30 px` chamfered swatch + hex capsule opening
/// an `Order::Popup` 2D Saturation/Brightness spectrum, 6-stop Hue slider, `#RRGGBB` hex input,
/// and 8 curated quick-pick swatches). Returns `true` whenever `rgb` changes.
pub fn studio_color_picker_id(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    rgb: &mut [u8; 3],
    hex_buf: &mut String,
    active: bool,
) -> bool {
    let id = ui.make_id(("studio-color-picker", id_key));
    let rect = ui.allocate_fixed(vec2(114.0, CONTROL_HEIGHT));
    let r = ui.interact(id, rect, Sense::Click);
    if r.hovered || r.held {
        ui.ctx.cursor = Cursor::Pointer;
    }

    let mut is_open = ui.ctx.popup_open(id);
    let mut st: ColorPickerState = ui.ctx.get(id.with("st"));
    let packed = ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32);
    if !st.initialized || st.last_rgb != packed {
        let c = Color::rgb(
            rgb[0] as f32 / 255.0,
            rgb[1] as f32 / 255.0,
            rgb[2] as f32 / 255.0,
        );
        let (h, s, v) = c.to_hsv();
        if !st.initialized || s > 0.01 {
            st.h = h;
        }
        if !st.initialized || v > 0.01 {
            st.s = s;
        }
        st.v = v;
        st.last_rgb = packed;
        st.initialized = true;
        if !is_open || hex_buf.is_empty() {
            *hex_buf = format_hex_rgb(*rgb);
        }
    }

    if r.clicked {
        is_open = !is_open;
        ui.ctx.set_popup(id, is_open);
        if is_open {
            st.opened_frame = ui.ctx.frame;
            *hex_buf = format_hex_rgb(*rgb);
        }
    }

    let hov = ui
        .ctx
        .animate_bool(id.with("h"), r.hovered || is_open || active, anim_tuning(0.11));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let cur_col = Color::rgb(
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
    );
    let hex_disp = format_hex_rgb(*rgb);
    let hex_l = ui.layout_text(&hex_disp, &TextStyle::new(11.4).weight(Weight::Medium));
    let txt_col = ui.surface.text_color().fade(0.86 + 0.14 * hov);
    let ico_col = ui.surface.secondary_color().fade(0.65 + 0.30 * hov);

    {
        let mut p = ui.painter();
        let fill = if active || is_open {
            pal.accent.alpha(if dark { 0.14 } else { 0.11 })
        } else {
            pal.surface_tint.alpha(if dark {
                0.048 + 0.036 * hov
            } else {
                0.044 + 0.034 * hov
            })
        };
        let border = if active || is_open {
            pal.accent.alpha(0.68)
        } else {
            pal.border_tint.alpha(0.12 + 0.10 * hov)
        };
        p.fill(rect, 6.0, fill);
        p.stroke(rect, 6.0, if active || is_open { 1.2 } else { 1.0 }, border);
        let spec = Rect::from_min_size(
            vec2(rect.min.x + 6.0, rect.min.y + 0.6),
            vec2((rect.width() - 12.0).max(0.0), 1.0),
        );
        p.fill(
            spec,
            0.0,
            pal.spec_tint.alpha(if dark { 0.13 + 0.08 * hov } else { 0.62 }),
        );
        let sw = Rect::from_center_size(vec2(rect.min.x + 16.0, rect.center().y), vec2(15.0, 15.0));
        p.shadow(sw, Corner::Capsule, 5.0, cur_col.alpha(0.42));
        p.fill(sw, Corner::Capsule, cur_col);
        p.stroke(sw, Corner::Capsule, 1.0, Color::WHITE.alpha(0.38));
        p.text(
            vec2(rect.min.x + 30.0, rect.center().y - hex_l.size.y * 0.5),
            &hex_l,
            txt_col,
        );
        p.icon(
            vec2(rect.max.x - 12.0, rect.center().y),
            11.0,
            Icon::Palette,
            ico_col,
        );
    }

    let dt = ui.ctx.dt;
    if st
        .open_t
        .step_within(if is_open { 1.0 } else { 0.0 }, anim_tuning(0.13), dt, 0.005)
    {
        ui.ctx.request_repaint();
    }
    let open_v = st.open_t.value.clamp(0.0, 1.0);
    let mut changed = false;

    if is_open || open_v > 0.02 {
        let pw = 240.0f32;
        let ph = 248.0f32;
        let room_below = ui.ctx.screen.max.y - rect.max.y - 12.0;
        let open_above = room_below < ph && rect.min.y > ph + 16.0;
        let px = rect
            .min
            .x
            .clamp(ui.ctx.screen.min.x + 10.0, (ui.ctx.screen.max.x - pw - 10.0).max(10.0));
        let anim_h = (ph * (0.76 + 0.24 * open_v)).max(40.0);
        let py = if open_above {
            rect.min.y - 6.0 - anim_h
        } else {
            rect.max.y + 6.0
        };
        let panel_r = Rect::from_min_size(vec2(px, py), vec2(pw, anim_h));
        let pop_layer = ui
            .ctx
            .layer(id.with("cp-pop"), rust_glass::context::Order::Popup);

        if is_open && ui.ctx.frame > st.opened_frame {
            let outside = ui.ctx.pressed_outside(panel_r)
                && !ui.ctx.input.pointer.is_some_and(|pt| rect.contains(pt));
            if ui.ctx.input.take_key(rust_glass::input::Key::Escape) || outside {
                is_open = false;
                ui.ctx.set_popup(id, false);
            }
        }

        let pad_r = Rect::from_min_size(vec2(panel_r.min.x + 12.0, panel_r.min.y + 12.0), vec2(216.0, 122.0));
        let hue_r = Rect::from_min_size(vec2(panel_r.min.x + 12.0, pad_r.max.y + 10.0), vec2(216.0, 18.0));
        let sw_y = hue_r.max.y + 10.0;
        let hex_r = Rect::from_min_size(vec2(panel_r.min.x + 12.0, sw_y + 28.0), vec2(216.0, 30.0));
        const QUICK: [[u8; 3]; 8] = [
            [56, 189, 248],
            [52, 211, 153],
            [168, 85, 247],
            [244, 114, 182],
            [251, 146, 60],
            [250, 204, 21],
            [248, 113, 113],
            [232, 235, 240],
        ];

        if is_open {
            let _ = ui.ctx.interact(
                id.with("cp-catch"),
                panel_r,
                ui.ctx.screen,
                pop_layer,
                Sense::Hover,
            );
            let sv_resp = ui.ctx.interact(id.with("cp-sv"), pad_r, panel_r, pop_layer, Sense::Drag);
            if sv_resp.hovered || sv_resp.held {
                ui.ctx.cursor = Cursor::Pointer;
            }
            if sv_resp.held
                && let Some(pt) = sv_resp.pointer
            {
                st.s = ((pt.x - pad_r.min.x) / pad_r.width()).clamp(0.0, 1.0);
                st.v = 1.0 - ((pt.y - pad_r.min.y) / pad_r.height()).clamp(0.0, 1.0);
                let c = Color::from_hsv(st.h, st.s, st.v);
                *rgb = [
                    (c.r * 255.0).round() as u8,
                    (c.g * 255.0).round() as u8,
                    (c.b * 255.0).round() as u8,
                ];
                *hex_buf = format_hex_rgb(*rgb);
                changed = true;
            }

            let hue_resp = ui.ctx.interact(id.with("cp-hue"), hue_r, panel_r, pop_layer, Sense::Drag);
            if hue_resp.hovered || hue_resp.held {
                ui.ctx.cursor = Cursor::Pointer;
            }
            if hue_resp.held
                && let Some(pt) = hue_resp.pointer
            {
                st.h = ((pt.x - hue_r.min.x) / hue_r.width()).clamp(0.0, 0.999);
                let c = Color::from_hsv(st.h, st.s.max(0.15), st.v.max(0.15));
                *rgb = [
                    (c.r * 255.0).round() as u8,
                    (c.g * 255.0).round() as u8,
                    (c.b * 255.0).round() as u8,
                ];
                *hex_buf = format_hex_rgb(*rgb);
                changed = true;
            }

            for (qi, &qrgb) in QUICK.iter().enumerate() {
                let qx = panel_r.min.x + 12.0 + qi as f32 * 27.5;
                let qr = Rect::from_min_size(vec2(qx, sw_y), vec2(20.0, 20.0));
                let qresp = ui.ctx.interact(id.with(("q", qi)), qr, panel_r, pop_layer, Sense::Click);
                if qresp.hovered {
                    ui.ctx.cursor = Cursor::Pointer;
                }
                if qresp.clicked {
                    *rgb = qrgb;
                    let c = Color::rgb(
                        qrgb[0] as f32 / 255.0,
                        qrgb[1] as f32 / 255.0,
                        qrgb[2] as f32 / 255.0,
                    );
                    let (nh, ns, nv) = c.to_hsv();
                    st.h = nh;
                    st.s = ns;
                    st.v = nv;
                    *hex_buf = format_hex_rgb(*rgb);
                    changed = true;
                }
            }
        }

        // Paint glass popover, 2D SV spectrum, 6-stop hue slider & quick swatches
        let frost = studio_glass_frost(ui.ctx);
        let pop_mat = Material {
            refraction: 18.0,
            depth: 10.0,
            dispersion: 0.36,
            blur: (5.0 + frost * 10.0).max(3.2),
            haze: 0.10 + frost * 0.30,
            rim: 0.84,
            rim_width: 0.95,
            shadow: 0.24,
            shadow_radius: 18.0,
            shadow_y: 8.0,
            tint: Some(if dark {
                pal.bg_top.alpha(0.92)
            } else {
                Color::WHITE.alpha(0.94)
            }),
            ..Material::CLEAR
        };
        let mut pop_glass = Glass::new(panel_r, 10.0, pop_mat);
        pop_glass.darkness = Some(if dark { 1.0 } else { 0.0 });

        let screen = ui.ctx.screen;
        {
            let mut p = ui.ctx.painter(pop_layer, screen);
            p.opacity = open_v;
            p.shadow(
                panel_r.expand(1.0),
                10.0,
                18.0,
                Color::BLACK.alpha(if dark { 0.52 } else { 0.18 }),
            );
            p.glass(&pop_glass);
            p.stroke(
                panel_r,
                10.0,
                1.0,
                pal.border_tint.alpha(if dark { 0.18 } else { 0.15 }),
            );

            if open_v > 0.35 {
                let base_hue = Color::from_hsv(st.h, 1.0, 1.0);
                p.fill(pad_r, 8.0, base_hue);
                p.gradient(pad_r, 8.0, Color::WHITE, Color::white(0.0), vec2(1.0, 0.0));
                p.gradient(pad_r, 8.0, Color::black(0.0), Color::BLACK, vec2(0.0, 1.0));
                p.stroke(pad_r, 8.0, 1.0, Color::WHITE.alpha(0.24));

                let dot_pt = vec2(
                    pad_r.min.x + st.s * pad_r.width(),
                    pad_r.min.y + (1.0 - st.v) * pad_r.height(),
                );
                let dot_r = Rect::from_center_size(dot_pt, vec2(14.0, 14.0));
                p.shadow(dot_r, Corner::Capsule, 5.0, Color::BLACK.alpha(0.55));
                p.fill(dot_r, Corner::Capsule, cur_col);
                p.stroke(dot_r, Corner::Capsule, 2.0, Color::WHITE);

                // 6-stop smooth hue bar
                let track = hue_r.shrink2(vec2(0.0, 4.0));
                let seg_w = track.width() / 6.0;
                for i in 0..6 {
                    let sr = Rect::from_min_size(
                        vec2(track.min.x + seg_w * i as f32, track.min.y),
                        vec2(seg_w + 0.6, track.height()),
                    );
                    let ca = Color::from_hsv(i as f32 / 6.0, 0.95, 1.0);
                    let cb = Color::from_hsv(((i + 1) % 6) as f32 / 6.0, 0.95, 1.0);
                    p.gradient(sr, if i == 0 || i == 5 { 4.0 } else { 0.0 }, ca, cb, vec2(1.0, 0.0));
                }
                p.stroke(track, Corner::Capsule, 0.9, Color::WHITE.alpha(0.24));
                let hcap = Rect::from_center_size(
                    vec2(hue_r.min.x + st.h * hue_r.width(), hue_r.center().y),
                    vec2(12.0, 16.0),
                );
                p.shadow(hcap, 4.0, 4.0, Color::BLACK.alpha(0.45));
                p.fill(hcap, 4.0, Color::WHITE);
                p.stroke(hcap, 4.0, 1.0, base_hue);

                for (qi, &qrgb) in QUICK.iter().enumerate() {
                    let qx = panel_r.min.x + 12.0 + qi as f32 * 27.5;
                    let qr = Rect::from_min_size(vec2(qx, sw_y), vec2(20.0, 20.0));
                    let qc = Color::rgb(
                        qrgb[0] as f32 / 255.0,
                        qrgb[1] as f32 / 255.0,
                        qrgb[2] as f32 / 255.0,
                    );
                    p.fill(qr, Corner::Capsule, qc);
                    p.stroke(
                        qr,
                        Corner::Capsule,
                        if *rgb == qrgb { 2.0 } else { 1.0 },
                        if *rgb == qrgb {
                            Color::WHITE
                        } else {
                            Color::WHITE.alpha(0.28)
                        },
                    );
                }
            }
        }

        // Interactive Hex text input inside the popover (`#RRGGBB`)
        if is_open && open_v > 0.65 {
            let mut pop_ui = Ui::new(ui.ctx, pop_layer, id.with("hex-ui"), hex_r);
            pop_ui.clip = panel_r;
            let before_hex = hex_buf.clone();
            let _ = studio_text_input(&mut pop_ui, hex_buf, "#RRGGBB (e.g. #38BDF8)", 216.0);
            if *hex_buf != before_hex
                && let Some(parsed) = parse_hex_rgb(hex_buf)
            {
                *rgb = parsed;
                let c = Color::rgb(
                    parsed[0] as f32 / 255.0,
                    parsed[1] as f32 / 255.0,
                    parsed[2] as f32 / 255.0,
                );
                let (nh, ns, nv) = c.to_hsv();
                st.h = nh;
                st.s = ns;
                st.v = nv;
                changed = true;
            }
        }
    }

    st.last_rgb = ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32);
    ui.ctx.set(id.with("st"), st);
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

    #[test]
    fn glass_frost_and_liquidity_visibly_modulate_studio_material() {
        let mut ctx = Context::new();
        crate::theme::sync_studio_theme(&mut ctx, StudioPalette::Monochrome, true, 0.0, 0.0, 1.0);
        let clear_mat = studio_glass_material(&ctx, 14.0, 7.0, 0.8, 0.8);
        crate::theme::sync_studio_theme(&mut ctx, StudioPalette::Monochrome, true, 1.0, 1.0, 1.0);
        let frosted_mat = studio_glass_material(&ctx, 14.0, 7.0, 0.8, 0.8);
        assert!(frosted_mat.blur > clear_mat.blur + 4.0);
        assert!(clear_mat.blur >= 3.0, "blur must stay >= 3.0 to avoid 64-step iGPU shader cliff");
        assert!(frosted_mat.haze > clear_mat.haze + 0.20);
        assert!(frosted_mat.refraction > clear_mat.refraction + 4.0);
        assert!(frosted_mat.dispersion > clear_mat.dispersion + 0.20);
        // Light mode stays optically transparent (no solid-white opaque sticker wash).
        crate::theme::sync_studio_theme(&mut ctx, StudioPalette::Monochrome, false, 0.30, 0.72, 1.0);
        let light_mat = studio_glass_material(&ctx, 14.0, 7.0, 0.0, 0.0);
        assert!(light_mat.tint.unwrap().a <= 0.30, "light glass tint too opaque: {:?}", light_mat.tint);
    }

    #[test]
    fn adaptive_tooltip_never_clips_or_covers_narrow_windows() {
        let long_tip = "Assign a dedicated model per language (e.g. Parakeet for English and TinyASR for Arabic). When Auto language detection hears that language, Murmur routes straight to your chosen model.";
        for (sw, sh) in [(480.0f32, 360.0f32), (760.0, 520.0), (1440.0, 900.0)] {
            let mut ctx = Context::new();
            ctx.begin_frame(vec2(sw, sh), 1.0, 0.0, &[]);
            // Anchor right against the top-right edge to stress horizontal & vertical clamping!
            let anchor = Rect::from_min_size(vec2(sw - 36.0, 12.0), vec2(28.0, 24.0));
            let r = compute_adaptive_tooltip_rect(&mut ctx, anchor, long_tip);
            assert!(r.min.x >= 8.0, "left clipped on {sw}x{sh}: {r:?}");
            assert!(r.max.x <= sw - 8.0, "right clipped on {sw}x{sh}: {r:?}");
            assert!(r.min.y >= 8.0, "top clipped on {sw}x{sh}: {r:?}");
            assert!(r.max.y <= sh - 8.0, "bottom clipped on {sw}x{sh}: {r:?}");
            assert!(r.width() <= sw * 0.56, "tooltip too wide for {sw}px window: {}", r.width());
            ctx.end_frame();
        }
    }

    #[test]
    fn split_rail_nav_and_level_meter_render_cleanly() {
        let mut ctx = Context::new();
        ctx.begin_frame(vec2(520.0, 360.0), 1.0, 0.0, &[]);
        let screen = ctx.screen;
        region(&mut ctx, "nav-test", screen, |ui| {
            let mut sel = 1usize;
            let items = [
                crate::nav::SplitRailItem { num: "01", label: "Dictation", badge_dot: false },
                crate::nav::SplitRailItem { num: "02", label: "Appearance", badge_dot: false },
                crate::nav::SplitRailItem { num: "03", label: "About", badge_dot: true },
            ];
            assert!(!crate::nav::split_rail_nav(ui, "rail", &mut sel, &items));
            studio_level_meter(ui, "mic", 0.55, 0.82, true, 160.0);
        });
        ctx.end_frame();
    }

    #[test]
    fn pareto_chart_and_helper_primitives_render_cleanly() {
        let mut ctx = Context::new();
        ctx.begin_frame(vec2(520.0, 360.0), 1.0, 0.0, &[]);
        let screen = ctx.screen;
        let pts = vec![
            ParetoPoint {
                label: "TinyASR EN".into(),
                subtitle: "13.8% WER · 31 MB · 35× RT".into(),
                x: 31.0,
                y: 13.8,
                on_frontier: true,
                active: true,
                installed: true,
                streaming: true,
            },
            ParetoPoint {
                label: "Parakeet 0.6B".into(),
                subtitle: "3.99% WER · 496 MB · 14× RT".into(),
                x: 496.0,
                y: 3.99,
                on_frontier: true,
                active: false,
                installed: true,
                streaming: true,
            },
        ];
        let cfg = ParetoChartConfig {
            x_label: "Download size (MB, log scale)",
            y_label: "Error rate (WER %)",
            height: 200.0,
            lower_x_better: true,
            log_x: true,
        };
        region(&mut ctx, "pareto-test", screen, |ui| {
            let clicked = studio_pareto_chart(ui, "p1", &pts, &cfg);
            assert!(clicked.is_none());
            studio_label_tip(
                ui,
                "tip1",
                "WER",
                TextStyle::new(12.0),
                Color::WHITE,
                "Word Error Rate — lower means fewer mistakes.",
            );
            studio_progress_bar(ui, 0.65, 180.0, 5.0, Color::WHITE);
        });
        ctx.end_frame();
    }

    #[test]
    fn segment_autofit_gives_longer_labels_proportional_room_and_hex_parses() {
        let cells = compute_segment_cells(&[26.0, 22.0, 54.0], 180.0, SegmentSizing::AutoFit);
        assert_eq!(cells.len(), 3);
        assert!(cells[2].1 > cells[0].1 + 20.0, "Compact must get wider cell than Grid: {cells:?}");
        let total: f32 = cells.iter().map(|c| c.1).sum();
        assert!((total - 180.0).abs() < 0.05);

        assert_eq!(parse_hex_rgb("#38BDF8"), Some([56, 189, 248]));
        assert_eq!(parse_hex_rgb("f0a"), Some([255, 0, 170]));
        assert_eq!(parse_hex_rgb("nope"), None);
        assert_eq!(format_hex_rgb([56, 189, 248]), "#38BDF8");
    }
}
