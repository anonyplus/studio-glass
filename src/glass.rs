//! Real GPU-refracting glass lenses, frosted floating panels, and monochrome optical targets
//! powered by `rust-glass` shaders (`refraction`, `dispersion`, `blur`, `haze`, and Fresnel rims).

use crate::theme::{active_palette, studio_glass_frost, studio_liquidity};
use rust_glass::prelude::*;

/// Tunable optical glass parameters for [`studio_glass_panel`] and [`studio_glass_lens`].
#[derive(Clone, Copy, Debug)]
pub struct GlassOptics {
    /// Optical bending power (`0.0..=40.0`).
    pub refraction: f32,
    /// Apparent thickness / depth of the glass edge bevel (`0.0..=18.0`).
    pub depth: f32,
    /// Chromatic prism dispersion along bent edges (`0.0..=1.6`).
    pub dispersion: f32,
    /// Cross-axis chromatic dispersion (`0.0..=1.0`).
    pub across_dispersion: f32,
    /// Background Gaussian blur radius (`0.0..=18.0`).
    pub blur: f32,
    /// Frosted diffusion haze (`0.0..=0.85`).
    pub haze: f32,
    /// Fresnel specular rim intensity (`0.0..=1.0`).
    pub rim: f32,
    /// Corner radius in logical points.
    pub corner: f32,
    /// Tint opacity multiplier (`0.0..=1.0`).
    pub tint_alpha: f32,
}

impl GlassOptics {
    /// Razor-clear architectural crystal glass: strong optical bending, minimal blur, crisp rim.
    pub const CRYSTAL: Self = Self {
        refraction: 24.0,
        depth: 12.0,
        dispersion: 0.52,
        across_dispersion: 0.20,
        blur: 1.4,
        haze: 0.0,
        rim: 0.90,
        corner: 12.0,
        tint_alpha: 0.06,
    };

    /// Deep prismatic magnifying lens: dramatic edge refraction & visible spectral dispersion.
    pub const PRISM: Self = Self {
        refraction: 34.0,
        depth: 15.0,
        dispersion: 1.35,
        across_dispersion: 0.72,
        blur: 0.8,
        haze: 0.0,
        rim: 0.95,
        corner: 14.0,
        tint_alpha: 0.05,
    };

    /// Smoked frosted architectural glass: soft background diffusion with crisp specular edge.
    pub const FROSTED: Self = Self {
        refraction: 16.0,
        depth: 10.0,
        dispersion: 0.28,
        across_dispersion: 0.12,
        blur: 11.5,
        haze: 0.32,
        rim: 0.84,
        corner: 12.0,
        tint_alpha: 0.18,
    };

    /// Convert into a `rust_glass::Material` calibrated for `dark` mode and active palette.
    pub fn to_material(self, dark: bool, surface_tint: Color) -> Material {
        let tint = if dark {
            surface_tint.alpha(self.tint_alpha.clamp(0.0, 1.0))
        } else {
            Color::WHITE.alpha((self.tint_alpha * 1.1 + 0.06).clamp(0.0, 0.38))
        };
        Material {
            refraction: self.refraction,
            depth: self.depth,
            outer_refraction: 2.6,
            outer_depth: 2.6,
            dispersion: self.dispersion.min(0.45),
            across_dispersion: self.across_dispersion.min(0.28),
            blur: self.blur.max(3.1),
            haze: self.haze,
            saturation: if dark { 1.16 } else { 1.10 },
            rim: self.rim,
            rim_width: 0.95,
            rim_base: if dark { 0.28 } else { 0.36 },
            dark_edge: if dark { 0.20 } else { 0.16 },
            inner_glow: if dark { 0.18 } else { 0.26 },
            shadow: if dark { 0.20 } else { 0.08 },
            shadow_radius: 14.0,
            shadow_y: 5.0,
            tint: Some(tint),
            ..Material::CLEAR
        }
    }
    /// Convert into a `rust_glass::Material` calibrated for `dark` mode, active palette,
    /// and the current system-wide `glass_tint` ("Glass frost") & `liquidity` settings.
    pub fn to_material_for(self, ctx: &Context) -> Material {
        let dark = ctx.theme.dark;
        let pal = active_palette(ctx);
        let frost = studio_glass_frost(ctx);
        let liq = studio_liquidity(ctx);
        let mut mat = self.to_material(dark, pal.surface_tint);
        mat.blur = (self.blur.max(3.1) + frost * 9.5).clamp(3.1, 20.0);
        mat.haze = (self.haze + frost * (if dark { 0.40 } else { 0.28 })).clamp(0.0, 0.80);
        mat.dispersion = (self.dispersion.min(0.45) + liq * 0.25).clamp(0.0, 0.85);
        mat.refraction = (self.refraction + liq * 5.0).clamp(0.0, 34.0);
        let extra_tint = if dark {
            (self.tint_alpha + frost * 0.16).clamp(0.0, 0.36)
        } else {
            (self.tint_alpha + 0.06 + frost * 0.26).clamp(0.05, 0.42)
        };
        mat.tint = Some(if dark {
            pal.surface_tint.alpha(extra_tint)
        } else {
            Color::WHITE.alpha(extra_tint)
        });
        mat
    }
}

/// Paint a pure GPU-refracting glass lens at `rect` over whatever geometry sits underneath,
/// complete with optical edge rim and specular top catchlight.
pub fn studio_glass_lens(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    rect: Rect,
    optics: GlassOptics,
) {
    let id = ui.make_id(("studio-glass-lens", id_key));
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let mat = optics.to_material_for(ui.ctx);

    let mut glass = Glass::new(rect, optics.corner, mat);
    glass.darkness = Some(if dark { 1.0 } else { 0.0 });
    let mut p = ui.painter();
    p.shadow(
        rect.expand(1.5),
        optics.corner,
        16.0,
        Color::BLACK.alpha(if dark { 0.44 } else { 0.14 }),
    );
    p.glass(&glass);
    p.stroke(
        rect,
        optics.corner,
        1.0,
        pal.border_tint.alpha(if dark { 0.20 } else { 0.18 }),
    );
    let spec = Rect::from_min_size(
        vec2(rect.min.x + optics.corner, rect.min.y + 0.7),
        vec2((rect.width() - optics.corner * 2.0).max(0.0), 1.0),
    );
    p.fill(spec, 0.0, pal.spec_tint.alpha(if dark { 0.34 } else { 0.88 }));
    let _ = id;
}

/// Paint a GPU-refracting floating glass panel at `rect` and lay out child UI cleanly inside it.
pub fn studio_glass_panel<R>(
    ui: &mut Ui,
    id_key: impl std::hash::Hash,
    rect: Rect,
    optics: GlassOptics,
    pad: Vec2,
    f: impl FnOnce(&mut Ui) -> R,
) -> R {
    let id = ui.make_id(("studio-glass-panel", id_key));
    studio_glass_lens(ui, id, rect, optics);
    let inner = Rect {
        min: rect.min + pad,
        max: vec2(
            (rect.max.x - pad.x).max(rect.min.x + pad.x + 1.0),
            (rect.max.y - pad.y).max(rect.min.y + pad.y + 1.0),
        ),
    };
    ui.in_rect(id.with("body"), inner, f)
}

/// Draw a high-contrast monochrome architectural optical grid + typography target inside `rect`
/// so overlying glass panels & lenses visibly showcase live refraction, edge bending, and frost.
pub fn draw_monochrome_optical_target(ui: &mut Ui, rect: Rect) {
    let dark = ui.ctx.theme.dark;
    let pal = active_palette(ui.ctx);
    let fg = if dark { Color::WHITE } else { Color::hex(0x0E1014) };
    let big_style = TextStyle::new(42.0).weight(Weight::Semibold);
    let sub_style = TextStyle::new(13.0).weight(Weight::Medium);
    let big_l = ui.layout_text("STUDIO GLASS  01  REFRACTION", &big_style);
    let sub_l = ui.layout_text("ARCHITECTURAL MONOCHROME  ·  OPTICAL DISPERSION  ·  WGPU", &sub_style);

    let mut p = ui.painter();
    p.gradient(rect, 12.0, pal.bg_top, pal.bg_bot, vec2(0.15, 1.0));
    p.stroke(rect, 12.0, 1.0, pal.border_tint.alpha(0.14));

    // Fine calibrated architectural grid lines (dramatically reveals glass bending!)
    let step = 28.0f32;
    let mut x = rect.min.x + step;
    while x < rect.max.x - 4.0 {
        p.line(
            vec2(x, rect.min.y + 10.0),
            vec2(x, rect.max.y - 10.0),
            1.0,
            fg.alpha(if dark { 0.085 } else { 0.075 }),
        );
        x += step;
    }
    let mut y = rect.min.y + step;
    while y < rect.max.y - 4.0 {
        p.line(
            vec2(rect.min.x + 10.0, y),
            vec2(rect.max.x - 10.0, y),
            1.0,
            fg.alpha(if dark { 0.085 } else { 0.075 }),
        );
        y += step;
    }

    // High-contrast monochrome vertical optical bars (classic lens-bending target!)
    let bar_count = 13usize;
    let usable_w = (rect.width() - 64.0).max(120.0);
    for i in 0..bar_count {
        let bx = rect.min.x + 32.0 + i as f32 * (usable_w / (bar_count - 1) as f32);
        let bw = if i % 3 == 0 { 6.0 } else { 2.5 };
        let alpha = if i % 3 == 0 {
            if dark { 0.34 } else { 0.28 }
        } else if dark {
            0.16
        } else {
            0.14
        };
        let br = Rect::from_min_size(vec2(bx, rect.min.y + 20.0), vec2(bw, rect.height() - 40.0));
        p.fill(br, bw * 0.5, fg.alpha(alpha));
    }

    // High-contrast monochrome geometric rings & disks
    let ring_l = Rect::from_center_size(
        vec2(rect.min.x + rect.width() * 0.20, rect.center().y),
        vec2(96.0, 96.0),
    );
    p.stroke(ring_l, Corner::Capsule, 5.0, fg.alpha(if dark { 0.44 } else { 0.36 }));
    let disk_m = Rect::from_center_size(
        vec2(rect.center().x, rect.center().y),
        vec2(72.0, 72.0),
    );
    p.fill(disk_m, Corner::Capsule, fg.alpha(if dark { 0.26 } else { 0.22 }));
    let ring_r = Rect::from_center_size(
        vec2(rect.min.x + rect.width() * 0.80, rect.center().y),
        vec2(96.0, 96.0),
    );
    p.stroke(ring_r, Corner::Capsule, 5.0, fg.alpha(if dark { 0.44 } else { 0.36 }));

    // Bold monochrome headline typography right behind the glass lenses
    p.text_centered(
        Rect::from_center_size(vec2(rect.center().x, rect.center().y - 10.0), big_l.size),
        &big_l,
        fg.alpha(if dark { 0.82 } else { 0.78 }),
        1.0,
    );
    p.text_centered(
        Rect::from_center_size(vec2(rect.center().x, rect.center().y + 28.0), sub_l.size),
        &sub_l,
        fg.alpha(if dark { 0.46 } else { 0.48 }),
        1.0,
    );
}
