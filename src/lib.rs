//! # studio-glass
//!
//! Architectural desktop UI components built on top of [`rust_glass`].
//!
//! Every interactive control shares a disciplined desktop specification:
//! - Consistent **`30 px`** control height across buttons, segmented selectors, gliding pickers,
//!   and chamfered text/search inputs
//! - Crisp **`6 px`** control chamfers, **`8 px`** floating popups, and **`10 px`** cards
//! - Zero-glitch exact-height card backings painted onto `Order::Background` *after* layout
//! - Single-convention illuminated rocker switches (`|` / `○`), calibrated 5-tick faders,
//!   horizontal gliding crystal navigation bars, numbered split-rail items, responsive centered
//!   workspaces, inline confirmation bars, and countdown undo toast popups
//! - Four built-in studio color palettes (`Monochrome`, `StudioAmber`, `MineralJade`, `Rosewood`)
//!   in both Dark and Light modes, with a global animation-speed multiplier.

pub mod controls;
pub mod feedback;
pub mod glass;
pub mod layout;
pub mod nav;
pub mod theme;

pub use controls::{
    ParetoChartConfig, ParetoPoint, SegmentSizing, StudioBtn, compute_adaptive_tooltip_rect,
    compute_segment_cells, format_hex_rgb, parse_hex_rgb, studio_anchor_grid, studio_badge,
    studio_button, studio_button_id, studio_button_min_w, studio_color_picker_id,
    studio_icon_button_id, studio_info_button, studio_label_tip, studio_level_meter,
    studio_palette_swatches, studio_pareto_chart, studio_password_input, studio_picker,
    studio_picker_id, studio_progress_bar, studio_search_input, studio_segment, studio_segment_id,
    studio_segment_sized_id, studio_shortcut_id, studio_slider, studio_slider_id,
    studio_text_input, studio_toggle, studio_toggle_id, studio_tooltip,
};
pub use feedback::{
    ConfirmOutcome, StudioToastItem, StudioToastQueue, StudioToastStackMode, ToastColors,
    ToastKind, UndoBarAction, draw_status_toast, draw_studio_toasts, draw_undo_toast_bar,
    studio_confirm_bar,
};
pub use glass::{GlassOptics, draw_monochrome_optical_target, studio_glass_lens, studio_glass_panel};
pub use layout::{
    centered_workspace, fixed_width_label, hairline, micro_section_label, pref_row, pref_row_h,
    silent_scroll, studio_collapsible, studio_row, studio_surface, studio_surface_id,
};
pub use nav::{SplitRailItem, split_rail_item, split_rail_nav, top_glass_nav};
pub use theme::{
    PRISM_SPECTRUM, PaletteSpec, StudioPalette, accent_secondary, active_anim_speed,
    active_palette, active_palette_kind, anim_tuning, custom_palette_rgb, draw_prism_catchlight,
    draw_studio_canvas, palette, palette_accent_rgb, set_active_palette, set_anim_speed,
    set_custom_palette_rgb, studio_glass_frost, studio_glass_material, studio_liquidity,
    sync_studio_theme,
};

/// Re-exports the complete `studio-glass` component surface.
pub mod prelude {
    pub use crate::controls::*;
    pub use crate::feedback::*;
    pub use crate::glass::*;
    pub use crate::layout::*;
    pub use crate::nav::*;
    pub use crate::theme::*;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_round_trip_and_produce_valid_colors() {
        for (i, &p) in StudioPalette::ALL.iter().enumerate() {
            assert_eq!(p.index(), i);
            assert_eq!(StudioPalette::from_index(i), p);
            for dark in [true, false] {
                let spec = palette(p, dark);
                assert!(spec.accent.a > 0.0);
                assert!(spec.secondary.a > 0.0);
                assert!(spec.bg_top.a > 0.0);
                let (r, g, b) = palette_accent_rgb(p, dark);
                assert!((r as u16 + g as u16 + b as u16) > 0);
            }
        }
        assert_eq!(StudioPalette::from_index(999), StudioPalette::Monochrome);
    }

    #[test]
    fn anim_speed_clamps_safely() {
        set_anim_speed(0.1);
        assert!((active_anim_speed() - 0.5).abs() < 1e-3);
        set_anim_speed(9.0);
        assert!((active_anim_speed() - 2.0).abs() < 1e-3);
        set_anim_speed(1.0);
        assert!((active_anim_speed() - 1.0).abs() < 1e-3);
        let t = anim_tuning(0.14);
        assert!(t.response >= 0.035 && t.response <= 0.55);
    }
}
