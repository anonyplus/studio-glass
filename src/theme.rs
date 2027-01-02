//! Color palettes, global animation-speed scaling, theme synchronization, and atmospheric canvas.

use rust_glass::prelude::*;
use std::sync::atomic::{AtomicU8, AtomicU16, AtomicU32, Ordering};

static ACTIVE_PALETTE: AtomicU8 = AtomicU8::new(0);
static ACTIVE_ANIM_SPEED_X100: AtomicU16 = AtomicU16::new(100);
static CUSTOM_ACCENT_RGB: AtomicU32 = AtomicU32::new(0x38BDF8);

/// Curated studio color palettes supporting both Dark and Light appearances,
/// plus a user-defined [`Self::Custom`] accent palette via [`set_custom_palette_rgb`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StudioPalette {
    /// Neutral architectural graphite & crisp white/obsidian accents.
    #[default]
    Monochrome = 0,
    /// Warm studio amber with seafoam quartz secondary accent.
    StudioAmber = 1,
    /// Mineral jade with glacier sky secondary accent.
    MineralJade = 2,
    /// Dusty rosewood with muted champagne gold secondary accent.
    Rosewood = 3,
    /// Deep architectural cobalt with ice-cyan secondary accent.
    Cobalt = 4,
    /// User-chosen custom accent RGB configured via [`set_custom_palette_rgb`].
    Custom = 5,
}

impl StudioPalette {
    /// Built-in curated palettes in stable display order.
    pub const ALL: &'static [Self] = &[
        Self::Monochrome,
        Self::StudioAmber,
        Self::MineralJade,
        Self::Rosewood,
        Self::Cobalt,
    ];

    /// Zero-based index.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Map an index back to a [`StudioPalette`], defaulting to [`Self::Monochrome`].
    pub fn from_index(i: usize) -> Self {
        match i {
            1 => Self::StudioAmber,
            2 => Self::MineralJade,
            3 => Self::Rosewood,
            4 => Self::Cobalt,
            5 => Self::Custom,
            _ => Self::Monochrome,
        }
    }

    /// Human-readable display name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Monochrome => "Monochrome",
            Self::StudioAmber => "Studio Amber",
            Self::MineralJade => "Mineral Jade",
            Self::Rosewood => "Rosewood",
            Self::Cobalt => "Cobalt",
            Self::Custom => "Custom",
        }
    }
}

/// Configure the user-chosen RGB accent for [`StudioPalette::Custom`].
pub fn set_custom_palette_rgb(r: u8, g: u8, b: u8) {
    let packed = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
    CUSTOM_ACCENT_RGB.store(packed, Ordering::Relaxed);
}

/// Return the currently configured RGB accent for [`StudioPalette::Custom`].
pub fn custom_palette_rgb() -> (u8, u8, u8) {
    let v = CUSTOM_ACCENT_RGB.load(Ordering::Relaxed);
    (((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8)
}

fn custom_palette_spec(dark: bool) -> PaletteSpec {
    let (r, g, b) = custom_palette_rgb();
    let raw = Color::rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let (h, s, v) = raw.to_hsv();
    // Normalize value/saturation per theme so user-picked accents remain WCAG-legible
    // on both Obsidian Dark and Chalk Light surfaces without washing out!
    let accent = if dark {
        Color::from_hsv(h, s.clamp(0.10, 0.92), v.clamp(0.68, 0.98))
    } else {
        Color::from_hsv(h, s.clamp(0.14, 0.96), v.clamp(0.28, 0.72))
    };
    let sec_h = (h + 0.11).fract();
    let secondary = if dark {
        Color::from_hsv(sec_h, (s * 0.85).clamp(0.15, 0.86), v.clamp(0.64, 0.94))
    } else {
        Color::from_hsv(sec_h, (s * 0.88).clamp(0.18, 0.90), v.clamp(0.32, 0.68))
    };
    if dark {
        let bg_top = Color::hex(0x090A0D).lerp(accent, 0.035);
        let bg_bot = Color::hex(0x111318).lerp(accent, 0.048);
        let pool_top = Color::from_hsv(h, s.clamp(0.22, 0.78), 0.42).alpha(0.24);
        let pool_br = Color::from_hsv(sec_h, s.clamp(0.20, 0.72), 0.36).alpha(0.20);
        let pool_bl = Color::from_hsv((h + 0.88).fract(), s.clamp(0.18, 0.65), 0.28).alpha(0.18);
        let br = ((bg_bot.r * 255.0) as u32).clamp(24, 72);
        let bg_g = ((bg_bot.g * 255.0) as u32).clamp(24, 72);
        let bb = ((bg_bot.b * 255.0) as u32).clamp(24, 72);
        PaletteSpec {
            accent,
            secondary,
            bg_top,
            bg_bot,
            pool_top,
            pool_br,
            pool_bl,
            surface_tint: Color::hex(0xF4F6FA).lerp(accent, 0.06),
            border_tint: Color::hex(0xE8ECF4).lerp(accent, 0.08),
            spec_tint: Color::WHITE.lerp(accent, 0.14),
            dwm_border_bgr: (bb << 16) | (bg_g << 8) | br,
        }
    } else {
        let bg_top = Color::hex(0xF4F5F8).lerp(accent, 0.032);
        let bg_bot = Color::hex(0xE9ECF1).lerp(accent, 0.044);
        let pool_top = Color::from_hsv(h, s.clamp(0.24, 0.68), 0.90).alpha(0.24);
        let pool_br = Color::from_hsv(sec_h, s.clamp(0.20, 0.62), 0.88).alpha(0.19);
        let pool_bl = Color::from_hsv((h + 0.88).fract(), s.clamp(0.16, 0.55), 0.86).alpha(0.14);
        PaletteSpec {
            accent,
            secondary,
            bg_top,
            bg_bot,
            pool_top,
            pool_br,
            pool_bl,
            surface_tint: Color::hex(0x161920).lerp(accent, 0.10),
            border_tint: Color::hex(0x161920).lerp(accent, 0.12),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x00DA_D8D5,
        }
    }
}

/// Complete studio-glass color specification for a `(StudioPalette, dark_mode)` pair.
#[derive(Clone, Copy, Debug)]
pub struct PaletteSpec {
    pub accent: Color,
    pub secondary: Color,
    pub bg_top: Color,
    pub bg_bot: Color,
    pub pool_top: Color,
    pub pool_br: Color,
    pub pool_bl: Color,
    pub surface_tint: Color,
    pub border_tint: Color,
    pub spec_tint: Color,
    /// Windows `DWMWA_BORDER_COLOR` (`0x00BB_GGRR`) matching the active theme.
    pub dwm_border_bgr: u32,
}

/// Set the active global palette used by `studio-glass` widgets.
pub fn set_active_palette(theme: StudioPalette) {
    ACTIVE_PALETTE.store(theme.index() as u8, Ordering::Relaxed);
}

/// Return the active global [`StudioPalette`].
pub fn active_palette_kind() -> StudioPalette {
    StudioPalette::from_index(ACTIVE_PALETTE.load(Ordering::Relaxed) as usize)
}

/// Set the global animation speed multiplier (`0.5` relaxed .. `2.0` snappy, default `1.0`).
pub fn set_anim_speed(speed: f32) {
    let clamped = speed.clamp(0.5, 2.0);
    ACTIVE_ANIM_SPEED_X100.store((clamped * 100.0).round() as u16, Ordering::Relaxed);
}

/// Return the active global animation speed multiplier (`0.5..=2.0`).
pub fn active_anim_speed() -> f32 {
    (ACTIVE_ANIM_SPEED_X100.load(Ordering::Relaxed) as f32 / 100.0).clamp(0.5, 2.0)
}

/// Critically-damped studio spring tuning scaled by [`active_anim_speed`].
pub fn anim_tuning(base_secs: f32) -> Tuning {
    Tuning::new((base_secs / active_anim_speed()).clamp(0.035, 0.55), 1.0)
}

/// Compute the [`PaletteSpec`] for a `(StudioPalette, dark)` pair.
pub fn palette(theme: StudioPalette, dark: bool) -> PaletteSpec {
    match (theme, dark) {
        (StudioPalette::StudioAmber, true) => PaletteSpec {
            accent: Color::hex(0xE59A4E),
            secondary: Color::hex(0x4ECDC4),
            bg_top: Color::hex(0x0B0A0C),
            bg_bot: Color::hex(0x131114),
            pool_top: Color::hex(0x7A4417).alpha(0.24),
            pool_br: Color::hex(0x123C3B).alpha(0.20),
            pool_bl: Color::hex(0x3B2112).alpha(0.18),
            surface_tint: Color::hex(0xFFF6EC),
            border_tint: Color::hex(0xFFF2E2),
            spec_tint: Color::hex(0xFFE7C7),
            dwm_border_bgr: 0x002A_221C,
        },
        (StudioPalette::StudioAmber, false) => PaletteSpec {
            accent: Color::hex(0xC46D1E),
            secondary: Color::hex(0x1B8E87),
            bg_top: Color::hex(0xF4F0E9),
            bg_bot: Color::hex(0xEAE4DB),
            pool_top: Color::hex(0xF2B880).alpha(0.24),
            pool_br: Color::hex(0x8FD5CE).alpha(0.18),
            pool_bl: Color::hex(0xE7C8A8).alpha(0.14),
            surface_tint: Color::hex(0x2B2118),
            border_tint: Color::hex(0x2B2118),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x00D8_D3CE,
        },
        (StudioPalette::MineralJade, true) => PaletteSpec {
            accent: Color::hex(0x38D39F),
            secondary: Color::hex(0x66BDF6),
            bg_top: Color::hex(0x070B0D),
            bg_bot: Color::hex(0x0F161A),
            pool_top: Color::hex(0x105A47).alpha(0.26),
            pool_br: Color::hex(0x113B5E).alpha(0.22),
            pool_bl: Color::hex(0x0E3230).alpha(0.20),
            surface_tint: Color::hex(0xECFBF6),
            border_tint: Color::hex(0xDDF6EE),
            spec_tint: Color::hex(0xB7F2DF),
            dwm_border_bgr: 0x0024_2D27,
        },
        (StudioPalette::MineralJade, false) => PaletteSpec {
            accent: Color::hex(0x0E8C66),
            secondary: Color::hex(0x236EA8),
            bg_top: Color::hex(0xEEF3F5),
            bg_bot: Color::hex(0xE1EAEF),
            pool_top: Color::hex(0x7FE2C2).alpha(0.24),
            pool_br: Color::hex(0x94CCF0).alpha(0.20),
            pool_bl: Color::hex(0xB7DFD3).alpha(0.14),
            surface_tint: Color::hex(0x14262A),
            border_tint: Color::hex(0x14262A),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x00DA_E1E3,
        },
        (StudioPalette::Rosewood, true) => PaletteSpec {
            accent: Color::hex(0xE47B97),
            secondary: Color::hex(0xE6B16A),
            bg_top: Color::hex(0x0D090C),
            bg_bot: Color::hex(0x161015),
            pool_top: Color::hex(0x6D2641).alpha(0.25),
            pool_br: Color::hex(0x5B3D1A).alpha(0.20),
            pool_bl: Color::hex(0x36192C).alpha(0.18),
            surface_tint: Color::hex(0xFDF0F4),
            border_tint: Color::hex(0xF8E4EC),
            spec_tint: Color::hex(0xFFD6E4),
            dwm_border_bgr: 0x002B_1F28,
        },
        (StudioPalette::Rosewood, false) => PaletteSpec {
            accent: Color::hex(0xB83D64),
            secondary: Color::hex(0xB46B22),
            bg_top: Color::hex(0xF5EFF2),
            bg_bot: Color::hex(0xEBE1E6),
            pool_top: Color::hex(0xF0A6BE).alpha(0.24),
            pool_br: Color::hex(0xEBC494).alpha(0.18),
            pool_bl: Color::hex(0xDFC4D0).alpha(0.14),
            surface_tint: Color::hex(0x2D1922),
            border_tint: Color::hex(0x2D1922),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x00E0_D5DA,
        },
        (StudioPalette::Cobalt, true) => PaletteSpec {
            accent: Color::hex(0x52A8FF),
            secondary: Color::hex(0x38E2C8),
            bg_top: Color::hex(0x070A10),
            bg_bot: Color::hex(0x0F1520),
            pool_top: Color::hex(0x16427C).alpha(0.28),
            pool_br: Color::hex(0x104A56).alpha(0.22),
            pool_bl: Color::hex(0x1A284A).alpha(0.20),
            surface_tint: Color::hex(0xEDF4FF),
            border_tint: Color::hex(0xDCE8FF),
            spec_tint: Color::hex(0xC2DCFF),
            dwm_border_bgr: 0x0033_251A,
        },
        (StudioPalette::Cobalt, false) => PaletteSpec {
            accent: Color::hex(0x1D68C4),
            secondary: Color::hex(0x0E8E88),
            bg_top: Color::hex(0xEEF2F7),
            bg_bot: Color::hex(0xE1E8F1),
            pool_top: Color::hex(0x8AC0FA).alpha(0.24),
            pool_br: Color::hex(0x87DED4).alpha(0.18),
            pool_bl: Color::hex(0xB3CCF0).alpha(0.15),
            surface_tint: Color::hex(0x142033),
            border_tint: Color::hex(0x142033),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x00E4_DDD6,
        },
        (StudioPalette::Custom, dark) => custom_palette_spec(dark),
        (StudioPalette::Monochrome, true) => PaletteSpec {
            accent: Color::hex(0xE8EBF0),
            secondary: Color::hex(0x9BA4B4),
            bg_top: Color::hex(0x08090B),
            bg_bot: Color::hex(0x111317),
            pool_top: Color::hex(0x4E5460).alpha(0.18),
            pool_br: Color::hex(0x2D323C).alpha(0.16),
            pool_bl: Color::hex(0x23272E).alpha(0.15),
            surface_tint: Color::hex(0xF5F7FA),
            border_tint: Color::hex(0xE8ECF2),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x002A_2826,
        },
        (StudioPalette::Monochrome, false) => PaletteSpec {
            accent: Color::hex(0x1B1E24),
            secondary: Color::hex(0x525B6B),
            bg_top: Color::hex(0xF5F6F8),
            bg_bot: Color::hex(0xEAECEF),
            pool_top: Color::hex(0xC8CDD6).alpha(0.22),
            pool_br: Color::hex(0xBCC3CF).alpha(0.16),
            pool_bl: Color::hex(0xD2D6DE).alpha(0.14),
            surface_tint: Color::hex(0x14171C),
            border_tint: Color::hex(0x14171C),
            spec_tint: Color::WHITE,
            dwm_border_bgr: 0x00DC_D9D6,
        },
    }
}

/// Active [`PaletteSpec`] derived from the global palette and `ctx.theme.dark`.
pub fn active_palette(ctx: &Context) -> PaletteSpec {
    palette(active_palette_kind(), ctx.theme.dark)
}

/// Active system-wide glass frost factor (`0.0` crystal clear .. `1.0` dense frosted glass).
pub fn studio_glass_frost(ctx: &Context) -> f32 {
    ctx.theme.glass_tint.clamp(0.0, 1.0)
}

/// Active system-wide liquid stretch factor (`0.0` crisp/taut .. `1.0` fluid liquid stretch).
pub fn studio_liquidity(ctx: &Context) -> f32 {
    ctx.theme.blob.liquidity.clamp(0.0, 1.0)
}

/// Five-band prismatic light spectrum matching Murmur's floating indicator refraction ribbons:
/// rose-coral, champagne gold, mint-aqua, sky-cyan, and orchid-violet.
pub const PRISM_SPECTRUM: [Color; 5] = [
    Color::rgb(1.00, 0.28, 0.46),
    Color::rgb(1.00, 0.80, 0.20),
    Color::rgb(0.20, 0.94, 0.68),
    Color::rgb(0.20, 0.76, 1.00),
    Color::rgb(0.68, 0.34, 1.00),
];

/// Paint a delicate optical Fresnel specular catchlight along the top or bottom edge
/// of a glass surface. Resting UI stays calm Monochrome/Studio — never painting blocky
/// flat color stripes over light-mode glass.
pub fn draw_prism_catchlight(
    p: &mut rust_glass::Painter,
    rect: Rect,
    inset: f32,
    bottom: bool,
    intensity: f32,
) {
    let a = intensity.clamp(0.0, 1.0);
    if a <= 0.01 {
        return;
    }
    let span = (rect.width() - inset * 2.0).max(0.0);
    if span < 8.0 {
        return;
    }
    let y = if bottom { rect.max.y - 1.2 } else { rect.min.y + 0.6 };
    let line = Rect::from_min_size(vec2(rect.min.x + inset, y), vec2(span, 1.0));
    p.fill(line, 0.5, Color::WHITE.alpha(a * 0.55));
}

/// Build a unified [`Material`] for gliding glass prisms (`top_glass_nav`, `studio_segment`,
/// `studio_anchor_grid`, `split_rail_nav`) that:
/// 1. Keeps Light mode optically transparent with crisp glass bevels and Fresnel rims
///    (never washing out refraction with opaque white paint).
/// 2. Keeps `blur >= 3.1` so `rust-glass`'s WGSL shader always uses the fast 3-tap RGB
///    chromatic dispersion branch instead of the 64-step bicubic supersampling cliff that
///    stalls integrated GPUs (e.g. Intel UHD 620).
/// 3. Visibly responds to both `glass_tint` ("Glass frost") and `liquidity` ("Liquid stretch").
pub fn studio_glass_material(
    ctx: &Context,
    base_refraction: f32,
    base_depth: f32,
    lift: f32,
    velocity_norm: f32,
) -> Material {
    let dark = ctx.theme.dark;
    let pal = active_palette(ctx);
    let frost = studio_glass_frost(ctx);
    let liq = studio_liquidity(ctx);
    let energy = (lift.clamp(0.0, 1.0) * 0.70 + velocity_norm.clamp(0.0, 1.0) * 0.55).clamp(0.0, 1.0);

    // Stay >= 3.1 px blur so `glass.wgsl` runs the fast 3-channel RGB dispersion path (O(1)
    // fetches per pixel) rather than the 64-iteration bicubic loop, keeping 60-144 FPS on iGPUs.
    let blur = ((3.2 + frost * 9.4) * (1.0 - 0.06 * energy)).max(3.1);
    let haze = frost * (if dark { 0.40 } else { 0.28 });
    let tint_alpha = if dark {
        0.045 + frost * 0.19 + 0.025 * energy
    } else {
        // Keep Light mode glass genuinely translucent so the optical lens & backdrop shine through!
        0.08 + frost * 0.28 + 0.04 * energy
    };
    let tint_col = if dark {
        pal.surface_tint.alpha(tint_alpha.clamp(0.04, 0.32))
    } else {
        Color::WHITE.alpha(tint_alpha.clamp(0.06, 0.42))
    };

    Material {
        refraction: base_refraction + (4.5 + 8.5 * liq) * energy,
        depth: base_depth + (1.5 + 2.5 * liq) * energy,
        outer_refraction: 2.2 + 1.4 * energy,
        outer_depth: 2.2 + 1.0 * energy,
        dispersion: 0.18 + (0.28 + 0.42 * liq) * energy,
        across_dispersion: 0.08 + (0.18 + 0.24 * liq) * energy,
        blur,
        haze,
        saturation: if dark { 1.16 + 0.08 * energy } else { 1.08 + 0.06 * energy },
        rim: if dark { 0.78 + 0.18 * energy } else { 0.92 + 0.08 * energy },
        rim_width: 0.92,
        rim_base: if dark { 0.24 + 0.08 * frost } else { 0.34 + 0.08 * frost },
        dark_edge: if dark { 0.18 } else { 0.16 },
        inner_glow: if dark { 0.16 + 0.10 * frost } else { 0.26 + 0.10 * frost },
        inner_shadow: if dark { 0.06 } else { 0.08 },
        shadow: (if dark { 0.12 } else { 0.07 }) + 0.05 * energy,
        shadow_radius: 7.0 + 4.5 * energy,
        shadow_y: 2.0 + 2.0 * energy,
        tint: Some(tint_col),
        glass_tint_response: 0.42,
        ..Material::CLEAR
    }
}

/// Secondary accent color for the active palette.
pub fn accent_secondary(ctx: &Context) -> Color {
    active_palette(ctx).secondary
}

/// Exact 8-bit RGB triplet of a palette's primary accent (useful for native OS surfaces).
pub fn palette_accent_rgb(theme: StudioPalette, dark: bool) -> (u8, u8, u8) {
    let c = palette(theme, dark).accent;
    (
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

/// Synchronize `rust_glass::Context` theme and material parameters for `studio-glass`.
pub fn sync_studio_theme(
    ctx: &mut Context,
    theme: StudioPalette,
    dark_mode: bool,
    glass_tint: f32,
    liquidity: f32,
    anim_speed: f32,
) {
    set_active_palette(theme);
    set_anim_speed(anim_speed);
    let pal = palette(theme, dark_mode);
    let tint = glass_tint.clamp(0.0, 1.0);
    let liq = liquidity.clamp(0.0, 1.0);

    ctx.theme.dark = dark_mode;
    ctx.theme.glass_tint = tint;
    ctx.theme.reduce_motion = false;
    ctx.theme.accent = pal.accent;
    ctx.theme.regular = Material {
        dispersion: 0.24,
        liquidity: liq,
        ..Material::REGULAR
    };
    ctx.theme.thick = Material {
        dispersion: 0.30,
        liquidity: liq,
        ..Material::THICK
    };
    ctx.theme.lens = Material {
        dispersion: 0.38,
        liquidity: liq,
        ..Material::LENS
    };
    ctx.theme.blob = Material {
        dispersion: 1.28,
        liquidity: liq,
        ..Material::BLOB
    };
}

/// Paint the atmospheric Studio Glass background gradient + optical refraction pools and
/// register the `Order::Background` card-backing layer used by [`crate::studio_surface`].
pub fn draw_studio_canvas(ctx: &mut Context) {
    let screen = ctx.screen.expand(48.0);
    let pal = active_palette(ctx);
    {
        let mut bg = ctx.background();
        bg.gradient(screen, 0.0, pal.bg_top, pal.bg_bot, vec2(0.25, 1.0));
        bg.shadow(
            Rect::from_center_size(
                vec2(screen.min.x + screen.width() * 0.50, screen.min.y + 38.0),
                vec2(screen.width() * 0.42, 140.0),
            ),
            Corner::Capsule,
            140.0,
            pal.pool_top,
        );
        bg.shadow(
            Rect::from_center_size(
                vec2(
                    screen.min.x + screen.width() * 0.84,
                    screen.min.y + screen.height() * 0.80,
                ),
                vec2(screen.width() * 0.36, screen.height() * 0.32),
            ),
            Corner::Capsule,
            165.0,
            pal.pool_br,
        );
        bg.shadow(
            Rect::from_center_size(
                vec2(
                    screen.min.x + screen.width() * 0.14,
                    screen.min.y + screen.height() * 0.84,
                ),
                vec2(screen.width() * 0.30, screen.height() * 0.28),
            ),
            Corner::Capsule,
            150.0,
            pal.pool_bl,
        );
    }
    let _ = ctx.layer(
        Id::new("page-card-backings"),
        rust_glass::context::Order::Background,
    );
}
