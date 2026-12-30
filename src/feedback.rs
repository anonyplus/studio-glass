//! Feedback & confirmation primitives:
//! - [`draw_status_toast`]: readable floating notice over light, dark or mixed glass
//! - [`studio_confirm_bar`]: non-blocking inline destructive action confirmation banner
//! - [`draw_undo_toast_bar`]: floating bottom-center countdown Undo popup bar

use crate::controls::{StudioBtn, studio_button_id};
use crate::layout::{studio_row, studio_surface_id};
use crate::theme::{active_palette, anim_tuning};
use rust_glass::context::{Cursor, Sense};
use rust_glass::prelude::*;

/// Presentation of a [`draw_status_toast`] message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Warning,
}

/// sRGB colors for glass positioned over arbitrary content. The surface is a
/// translucent fill drawn after refraction, so even a high-contrast pattern
/// behind the label cannot wash out the foreground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToastColors {
    pub surface: Color,
    pub foreground: Color,
}

impl ToastColors {
    /// Pass the approximate opaque color under the message, sampled once by
    /// the host or taken from the local panel. No framebuffer read is needed.
    pub fn for_backdrop(backdrop: Color, kind: ToastKind) -> Self {
        let (surface, foreground) = match (backdrop.luma() < 0.5, kind) {
            (true, ToastKind::Success) => (0x101114, 0xFAFAFA),
            (false, ToastKind::Success) => (0xF6F7F8, 0x17181A),
            (true, ToastKind::Warning) => (0x2B1014, 0xFFF0ED),
            (false, ToastKind::Warning) => (0xFFF1EE, 0x781724),
        };
        Self {
            surface: Color::hex(surface).alpha(0.76),
            foreground: Color::hex(foreground),
        }
    }
}

/// Paint a single-line, non-interactive glass notification at a caller-supplied
/// rectangle. Use a stable ID per notice. The host controls placement and lifetime.
pub fn draw_status_toast(
    ctx: &mut Context,
    id: Id,
    rect: Rect,
    message: &str,
    backdrop: Color,
    kind: ToastKind,
) {
    if rect.width() < 48.0 || rect.height() < 24.0 {
        return;
    }
    let colors = ToastColors::for_backdrop(backdrop, kind);
    let radius = (rect.height() * 0.5).min(14.0);
    let mut glass = Glass::new(
        rect,
        radius,
        Material {
            refraction: 14.0,
            depth: 7.0,
            blur: 6.0,
            rim: 0.74,
            shadow: 0.22,
            shadow_radius: 12.0,
            shadow_y: 4.0,
            ..Material::CLEAR
        },
    );
    glass.darkness = Some(if colors.surface.luma() < 0.5 {
        1.0
    } else {
        0.0
    });
    let text = ctx.text.layout(
        message,
        &TextStyle::new(12.2)
            .weight(Weight::Medium)
            .truncate(rect.width() - 46.0),
    );
    let layer = ctx.layer(id, rust_glass::context::Order::Popup);
    let mut p = ctx.painter(layer, ctx.screen);
    p.glass(&glass);
    p.fill(rect.shrink(1.5), radius - 1.5, colors.surface);
    let icon = match kind {
        ToastKind::Success => Icon::Check,
        ToastKind::Warning => Icon::Warning,
    };
    p.icon(
        vec2(rect.min.x + 18.0, rect.center().y),
        14.0,
        icon,
        colors.foreground,
    );
    p.text(
        vec2(rect.min.x + 33.0, rect.center().y - text.size.y * 0.5),
        &text,
        colors.foreground,
    );
}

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
    studio_surface_id(ui, ("studio-confirm", &id_key), vec2(14.0, 10.0), |ui| {
        let avail_w = ui.available_width();
        let style = TextStyle::new(12.0).weight(Weight::Medium);
        let btn_cancel_w = (ui.layout_text(cancel_label, &style).size.x + 24.0).max(74.0);
        let btn_confirm_w = (ui.layout_text(confirm_label, &style).size.x + 24.0).max(106.0);
        let msg_max_w = avail_w - btn_cancel_w - btn_confirm_w - 42.0;
        let msg_style = TextStyle::new(11.8).weight(Weight::Medium);
        let wrap = ui.layout_text(message, &msg_style).size.x > msg_max_w;
        if wrap {
            ui.styled_text(
                message,
                msg_style.wrap(avail_w.max(1.0)),
                ui.surface.text_color(),
            );
        }

        studio_row(ui, 30.0, |ui| {
            ui.spacing = 10.0;
            let dot = ui.allocate_fixed(vec2(8.0, 8.0));
            let warn_col = Color::hex(0xF59E0B);
            {
                let mut p = ui.painter();
                p.shadow(dot.expand(2.0), Corner::Capsule, 5.0, warn_col.alpha(0.55));
                p.fill(dot, Corner::Capsule, warn_col);
            }
            if !wrap {
                ui.styled_text(message, msg_style, ui.surface.text_color().fade(0.94));
            }
            ui.spacer();
            if studio_button_id(
                ui,
                (&id_key, "cancel"),
                cancel_label,
                StudioBtn::Quiet,
                btn_cancel_w,
            )
            .clicked()
            {
                outcome = ConfirmOutcome::Cancel;
            }
            if studio_button_id(
                ui,
                (&id_key, "confirm"),
                confirm_label,
                StudioBtn::Danger,
                btn_confirm_w,
            )
            .clicked()
            {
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

    let bar_w = (screen.width() - 24.0).clamp(1.0, 480.0);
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
        .truncate((undo_r.min.x - bar_rect.min.x - 52.0).max(1.0));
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
        Color::WHITE.fade(0.82)
    } else {
        Color::hex(0x14171C).fade(0.82)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        fn linear(x: f32) -> f32 {
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
    }

    #[test]
    fn foreground_contrast_survives_mixed_backdrops() {
        for kind in [ToastKind::Success, ToastKind::Warning] {
            for sample in [
                Color::BLACK,
                Color::WHITE,
                Color::gray(0.49),
                Color::gray(0.51),
            ] {
                let colors = ToastColors::for_backdrop(sample, kind);
                let fg = luminance(colors.foreground);
                // The actual pixels under the text can be opposite the sample.
                for pixel in [Color::BLACK, Color::WHITE] {
                    let bg = luminance(pixel.lerp(colors.surface, colors.surface.a));
                    let ratio = (fg.max(bg) + 0.05) / (fg.min(bg) + 0.05);
                    assert!(ratio >= 4.5, "{kind:?} on {pixel:?}: {ratio}");
                }
            }
        }
    }
}
