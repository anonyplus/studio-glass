//! Feedback & confirmation primitives:
//! - [`studio_confirm_bar`]: non-blocking inline destructive action confirmation banner
//! - [`draw_undo_toast_bar`]: floating bottom-center countdown Undo popup bar

use crate::controls::{StudioBtn, studio_button_min_w};
use crate::layout::{studio_row, studio_surface_id};
use crate::theme::{active_palette, anim_tuning};
use rust_glass::context::{Cursor, Sense};
use rust_glass::prelude::*;

/// Result returned by [`studio_confirm_bar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmOutcome {
    None,
    Confirm,
    Cancel,
}

/// Inline architectural confirmation banner for destructive actions (zero jarring modal lock).
pub fn studio_confirm_bar(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    message: &str,
    confirm_label: &str,
    cancel_label: &str,
) -> ConfirmOutcome {
    let mut outcome = ConfirmOutcome::None;
    studio_surface_id(ui, ("studio-confirm", id_key), vec2(14.0, 10.0), |ui| {
        let avail_w = ui.available_width();
        let btn_cancel_w = (cancel_label.len() as f32 * 7.2 + 26.0).max(74.0);
        let btn_confirm_w = (confirm_label.len() as f32 * 7.2 + 28.0).max(106.0);
        let msg_max_w = (avail_w - btn_cancel_w - btn_confirm_w - 42.0).max(140.0);

        studio_row(ui, 30.0, |ui| {
            ui.spacing = 10.0;
            let dot = ui.allocate_fixed(vec2(8.0, 8.0));
            let warn_col = Color::hex(0xF59E0B);
            {
                let mut p = ui.painter();
                p.shadow(dot.expand(2.0), Corner::Capsule, 5.0, warn_col.alpha(0.55));
                p.fill(dot, Corner::Capsule, warn_col);
            }
            ui.styled_text(
                message,
                TextStyle::new(11.8)
                    .weight(Weight::Medium)
                    .truncate(msg_max_w),
                ui.surface.text_color().fade(0.94),
            );
            ui.spacer();
            if studio_button_min_w(ui, cancel_label, StudioBtn::Quiet, btn_cancel_w).clicked() {
                outcome = ConfirmOutcome::Cancel;
            }
            if studio_button_min_w(ui, confirm_label, StudioBtn::Danger, btn_confirm_w).clicked() {
                outcome = ConfirmOutcome::Confirm;
            }
        });
    });
    outcome
}

/// Action returned by [`draw_undo_toast_bar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UndoBarAction {
    None,
    Undo,
    Dismiss,
}

/// Floating bottom-center `Order::Popup` Undo banner with a live animated countdown track.
pub fn draw_undo_toast_bar(
    ctx: &mut Context,
    id: Id,
    label: &str,
    remaining_frac: f32,
    remaining_secs: u32,
) -> UndoBarAction {
    let frac = remaining_frac.clamp(0.0, 1.0);
    let dark = ctx.theme.dark;
    let pal = active_palette(ctx);
    let accent = pal.accent;
    let screen = ctx.screen;
    let layer = ctx.layer(id, rust_glass::context::Order::Popup);

    let bar_w = (screen.width() - 48.0).clamp(320.0, 480.0);
    let bar_h = 46.0f32;
    let bar_rect = Rect::from_center_size(
        vec2(screen.center().x, screen.max.y - bar_h * 0.5 - 18.0),
        vec2(bar_w, bar_h),
    );

    let close_r = Rect::from_center_size(
        vec2(bar_rect.max.x - 19.0, bar_rect.center().y - 1.0),
        vec2(24.0, 24.0),
    );
    let undo_r = Rect::from_center_size(
        vec2(close_r.min.x - 42.0, bar_rect.center().y - 1.0),
        vec2(68.0, 28.0),
    );

    let _ = ctx.interact(id.with("bg"), bar_rect, screen, layer, Sense::Hover);
    let undo_resp = ctx.interact(id.with("undo"), undo_r, screen, layer, Sense::Click);
    let close_resp = ctx.interact(id.with("close"), close_r, screen, layer, Sense::Click);
    if undo_resp.hovered || close_resp.hovered {
        ctx.cursor = Cursor::Pointer;
    }
    let uh = ctx.animate_bool(id.with("uh"), undo_resp.hovered, anim_tuning(0.10));
    let ch = ctx.animate_bool(id.with("ch"), close_resp.hovered, anim_tuning(0.10));

    let lbl_style = TextStyle::new(12.2)
        .weight(Weight::Medium)
        .truncate((undo_r.min.x - bar_rect.min.x - 52.0).max(80.0));
    let sec_style = TextStyle::new(10.8).weight(Weight::Semibold);
    let undo_style = TextStyle::new(12.0).weight(Weight::Semibold);
    let lbl_layout = ctx.text.layout(label, &lbl_style);
    let sec_layout = ctx.text.layout(&format!("{remaining_secs}s"), &sec_style);
    let undo_layout = ctx.text.layout("Undo", &undo_style);

    let glass_mat = Material {
        refraction: 16.0,
        depth: 9.0,
        dispersion: 0.36,
        blur: 8.0,
        haze: 0.14,
        rim: 0.80,
        rim_width: 0.9,
        shadow: 0.24,
        shadow_radius: 18.0,
        shadow_y: 8.0,
        tint: Some(if dark {
            pal.bg_top.alpha(0.88)
        } else {
            Color::WHITE.alpha(0.92)
        }),
        ..Material::CLEAR
    };
    let mut glass = Glass::new(bar_rect, 10.0, glass_mat);
    glass.darkness = Some(if dark { 1.0 } else { 0.0 });

    let text_col = if dark {
        Color::WHITE.fade(0.94)
    } else {
        Color::hex(0x14171C)
    };
    let sec_col = if dark {
        Color::WHITE.fade(0.58)
    } else {
        Color::hex(0x14171C).fade(0.58)
    };

    {
        let mut p = ctx.painter(layer, screen);
        p.shadow(
            bar_rect.expand(1.0),
            10.0,
            16.0,
            Color::BLACK.alpha(if dark { 0.48 } else { 0.16 }),
        );
        p.glass(&glass);
        p.stroke(
            bar_rect,
            10.0,
            1.0,
            pal.border_tint.alpha(if dark { 0.18 } else { 0.15 }),
        );

        let prog_margin = 10.0f32;
        let track_w = (bar_w - prog_margin * 2.0).max(20.0);
        let track_y = bar_rect.max.y - 3.5;
        let track_r = Rect::from_min_size(
            vec2(bar_rect.min.x + prog_margin, track_y),
            vec2(track_w, 2.2),
        );
        p.fill(track_r, 1.1, pal.surface_tint.alpha(0.10));
        let fill_r = Rect::from_min_size(
            vec2(bar_rect.min.x + prog_margin, track_y),
            vec2((track_w * frac).max(2.0), 2.2),
        );
        p.fill(fill_r, 1.1, accent);

        let cy = bar_rect.center().y - 1.0;
        p.text(
            vec2(bar_rect.min.x + 14.0, cy - lbl_layout.size.y * 0.5),
            &lbl_layout,
            text_col,
        );
        p.text_centered(
            Rect::from_center_size(vec2(undo_r.min.x - 18.0, cy), sec_layout.size),
            &sec_layout,
            sec_col,
            1.0,
        );

        p.fill(undo_r, 6.0, accent.alpha(0.88 + 0.12 * uh));
        p.stroke(undo_r, 6.0, 0.9, pal.spec_tint.alpha(0.28));
        let undo_fg = if dark {
            Color::hex(0x0B0C0E)
        } else {
            Color::WHITE
        };
        p.text_centered(undo_r, &undo_layout, undo_fg, 1.0);

        if ch > 0.01 {
            p.fill(close_r, Corner::Capsule, pal.surface_tint.alpha(0.10 * ch));
        }
        p.icon(
            close_r.center(),
            11.5,
            Icon::Close,
            sec_col.lerp(text_col, ch),
        );
    }

    if undo_resp.clicked {
        UndoBarAction::Undo
    } else if close_resp.clicked {
        UndoBarAction::Dismiss
    } else {
        UndoBarAction::None
    }
}
