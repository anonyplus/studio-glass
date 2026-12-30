//! Interactive Monochrome Glass & Component Gallery + Headless Preview Generator for `studio-glass`.
//!
//! Run interactively:
//! `cargo run --example gallery`
//!
//! Generate high-DPI documentation previews for every component & glass optic preset:
//! `cargo run --example gallery -- --capture docs/images`

use rust_glass::headless::Headless;
use rust_glass::input::Event;
use rust_glass::prelude::*;
use std::path::Path;
use studio_glass::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShowcaseScene {
    FullGallery,
    GlassRefraction,
    ButtonsBadges,
    TogglesSliders,
    SegmentsPickersInputs,
    NavAndRail,
    SurfacesFeedback,
    StatusToasts,
    AnchorCollapsible,
    Palettes,
}

struct GalleryApp {
    scene: ShowcaseScene,
    palette_kind: StudioPalette,
    dark: bool,
    nav_idx: usize,
    rail_idx: usize,
    toggle_a: bool,
    toggle_b: bool,
    slider_a: f32,
    slider_b: f32,
    segment_idx: usize,
    anchor_idx: usize,
    collapsible_open: bool,
    picker_idx: usize,
    search_text: String,
    plain_text: String,
    secret_text: String,
    info_open: bool,
    show_confirm: bool,
    show_undo: bool,
    last_picker_rect: Option<Rect>,
    last_nav_rect: Option<Rect>,
}

impl Default for GalleryApp {
    fn default() -> Self {
        Self {
            scene: ShowcaseScene::FullGallery,
            palette_kind: StudioPalette::Monochrome,
            dark: true,
            nav_idx: 1,
            rail_idx: 1,
            toggle_a: true,
            toggle_b: false,
            slider_a: 0.72,
            slider_b: 0.38,
            segment_idx: 1,
            anchor_idx: 1,
            collapsible_open: true,
            picker_idx: 1,
            search_text: String::new(),
            plain_text: "studio-glass-0.3".into(),
            secret_text: "sk-demo-token".into(),
            info_open: false,
            show_confirm: true,
            show_undo: true,
            last_picker_rect: None,
            last_nav_rect: None,
        }
    }
}

const PICKER_ITEMS: &[&str] = &[
    "Parakeet TDT v3 · Q8_0",
    "Cohere Transcribe · Q5_K",
    "TinyASR Streaming · EN",
    "Whisper Large v3 Turbo",
    "Moonshine Streaming",
];

impl App for GalleryApp {
    fn update(&mut self, ctx: &mut Context, _info: &FrameInfo) {
        sync_studio_theme(ctx, self.palette_kind, self.dark, 0.36, 0.72, 1.0);
        draw_studio_canvas(ctx);

        let screen = ctx.screen;
        match self.scene {
            ShowcaseScene::FullGallery => self.draw_full_gallery(ctx, screen),
            ShowcaseScene::GlassRefraction => self.draw_glass_refraction(ctx, screen),
            ShowcaseScene::ButtonsBadges => self.draw_buttons_badges(ctx, screen),
            ShowcaseScene::TogglesSliders => self.draw_toggles_sliders(ctx, screen),
            ShowcaseScene::SegmentsPickersInputs => self.draw_segments_pickers_inputs(ctx, screen),
            ShowcaseScene::NavAndRail => self.draw_nav_and_rail(ctx, screen),
            ShowcaseScene::StatusToasts => self.draw_status_toasts(ctx, screen),
            ShowcaseScene::SurfacesFeedback => self.draw_surfaces_feedback(ctx, screen),
            ShowcaseScene::AnchorCollapsible => self.draw_anchor_collapsible(ctx, screen),
            ShowcaseScene::Palettes => self.draw_palettes(ctx, screen),
        }
    }
}

impl GalleryApp {
    fn draw_full_gallery(&mut self, ctx: &mut Context, screen: Rect) {
        let top_h = 56.0;
        let top_r = Rect::from_min_size(screen.min, vec2(screen.width(), top_h));
        region(ctx, "gal-top", top_r, |ui| {
            let cy = top_r.center().y;
            let left_r = Rect::from_min_size(vec2(top_r.min.x + 22.0, cy - 12.0), vec2(180.0, 24.0));
            ui.row_in_rect("gal-brand", left_r, |ui| {
                ui.styled_text(
                    "studio-glass",
                    TextStyle::new(14.5).weight(Weight::Semibold),
                    ui.surface.text_color(),
                );
                studio_badge(ui, "v0.3", ui.ctx.theme.accent);
            });

            let nav_w = 88.0 * 4.0 + 8.0;
            let nav_r = Rect::from_center_size(vec2(top_r.center().x, cy), vec2(nav_w, 38.0));
            ui.in_rect("gal-nav", nav_r, |ui| {
                top_glass_nav(
                    ui,
                    &mut self.nav_idx,
                    &["Optics", "Controls", "Layouts", "Themes"],
                    88.0,
                );
            });

            let right_r = Rect::from_min_size(vec2(top_r.max.x - 234.0, cy - 14.0), vec2(212.0, 28.0));
            ui.row_in_rect("gal-pal", right_r, |ui| {
                ui.spacing = 6.0;
                studio_palette_swatches(ui, &mut self.palette_kind, self.dark);
            });
        });

        let body_r = Rect {
            min: vec2(screen.min.x + 22.0, top_r.max.y + 6.0),
            max: vec2(screen.max.x - 22.0, screen.max.y - 16.0),
        };
        region(ctx, "gal-body", body_r, |ui| {
            centered_workspace(ui, 1080.0, |ui| {
                ui.spacing = 12.0;

                // Row 1: Aligned 30px Monochrome Control Bar
                studio_surface_id(ui, "gal-toolbar", vec2(14.0, 12.0), |ui| {
                    ui.spacing = 10.0;
                    micro_section_label(ui, "Aligned 30 px Control Bar");
                    studio_row(ui, 30.0, |ui| {
                        ui.spacing = 8.0;
                        studio_search_input(ui, &mut self.search_text, "Filter components...", 220.0);
                        studio_segment(ui, &mut self.segment_idx, &["Grid", "List", "Compact"], 190.0);
                        studio_picker(ui, &mut self.picker_idx, PICKER_ITEMS, 210.0);
                        ui.spacer();
                        if studio_info_button(ui, "gal-info", self.info_open, "Inspect details").clicked() {
                            self.info_open = !self.info_open;
                        }
                        let _ = studio_button(ui, "Quiet", StudioBtn::Quiet);
                        let _ = studio_button(ui, "Primary", StudioBtn::Primary);
                        let _ = studio_button(ui, "Danger", StudioBtn::Danger);
                    });
                });

                // Row 2: 2-Column split (Left: Toggles + Sliders; Right: Split-Rail + Inputs)
                ui.grid(2, 12.0, |ui, col| {
                    ui.spacing = 12.0;
                    if col == 0 {
                        studio_surface_id(ui, "gal-toggles", vec2(14.0, 12.0), |ui| {
                            ui.spacing = 8.0;
                            micro_section_label(ui, "Rocker Switches & Calibrated Faders");
                            pref_row(ui, "Hardware acceleration", |ui| {
                                studio_toggle(ui, &mut self.toggle_a);
                            });
                            hairline(ui);
                            pref_row(ui, "Background sync", |ui| {
                                studio_toggle(ui, &mut self.toggle_b);
                            });
                            hairline(ui);
                            pref_row(ui, "Glass frost", |ui| {
                                let accent = ui.ctx.theme.accent;
                                fixed_width_label(
                                    ui,
                                    &format!("{:.0}%", self.slider_a * 100.0),
                                    38.0,
                                    TextStyle::new(11.5),
                                    ui.surface.secondary_color(),
                                );
                                studio_slider(ui, &mut self.slider_a, 0.0..=1.0, 168.0, accent);
                            });
                            hairline(ui);
                            pref_row(ui, "Refraction depth", |ui| {
                                let sec = accent_secondary(ui.ctx);
                                fixed_width_label(
                                    ui,
                                    &format!("{:.0}%", self.slider_b * 100.0),
                                    38.0,
                                    TextStyle::new(11.5),
                                    ui.surface.secondary_color(),
                                );
                                studio_slider(ui, &mut self.slider_b, 0.0..=1.0, 168.0, sec);
                            });
                        });
                    } else {
                        studio_surface_id(ui, "gal-rail-card", vec2(14.0, 12.0), |ui| {
                            ui.spacing = 6.0;
                            micro_section_label(ui, "Split-Rail Index & Inputs");
                            ui.grid(2, 12.0, |ui, rcol| {
                                ui.spacing = 6.0;
                                if rcol == 0 {
                                    split_rail_item(ui, "gal", 0, "01", "General", &mut self.rail_idx, false);
                                    split_rail_item(ui, "gal", 1, "02", "Appearance", &mut self.rail_idx, false);
                                    split_rail_item(ui, "gal", 2, "03", "Updates", &mut self.rail_idx, true);
                                } else {
                                    let w = ui.available_width();
                                    studio_text_input(ui, &mut self.plain_text, "Workspace name...", w);
                                    studio_password_input(ui, &mut self.secret_text, "API token...", w);
                                    studio_row(ui, 24.0, |ui| {
                                        ui.spacing = 6.0;
                                        studio_badge(ui, "Monochrome", ui.ctx.theme.accent);
                                        studio_badge(ui, "6 px chamfer", accent_secondary(ui.ctx));
                                    });
                                }
                            });
                        });
                    }
                });

                if self.show_confirm {
                    let out = studio_confirm_bar(
                        ui,
                        "gal-confirm",
                        "Clear 14 unstarred items? 4 starred items remain protected.",
                        "Clear Unstarred",
                        "Cancel",
                    );
                    if out != ConfirmOutcome::None {
                        self.show_confirm = false;
                    }
                }
            });
        });

        if self.show_undo {
            let act = draw_undo_toast_bar(
                ctx,
                Id::new("gal-undo"),
                "Cleared 14 unstarred items (starred kept)",
                0.72,
                4,
            );
            if act != UndoBarAction::None {
                self.show_undo = false;
            }
        }
    }

    /// Hero GPU Refraction & Glass Optics Showcase over a crisp Monochrome architectural target!
    fn draw_glass_refraction(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-refract", screen.shrink(20.0), |ui| {
            ui.spacing = 12.0;
            studio_row(ui, 22.0, |ui| {
                micro_section_label(
                    ui,
                    if self.dark {
                        "GPU Glass Refraction · Black & White (Dark)"
                    } else {
                        "GPU Glass Refraction · Black & White (Light)"
                    },
                );
                ui.spacer();
                studio_badge(ui, "Crystal · Prism · Frosted", ui.ctx.theme.accent);
            });

            let target_w = ui.available_width();
            let target_h = (ui.available_height() - 10.0).max(220.0);
            let target_r = ui.allocate_fixed(vec2(target_w, target_h));

            // 1. Crisp monochrome architectural backdrop (grid, bars, rings, bold typography)
            draw_monochrome_optical_target(ui, target_r);

            // 2. Three live GPU-refracting glass panels floating directly over the backdrop!
            let gap = 18.0;
            let pad_x = 24.0;
            let card_w = ((target_w - pad_x * 2.0 - gap * 2.0) / 3.0).max(160.0);
            let card_h = (target_h * 0.62).clamp(138.0, 178.0);
            let cy = target_r.center().y;

            let specs = [
                (
                    "crystal",
                    "Crystal Clear",
                    "Refraction 24 · Blur 1.4",
                    "Sharp edge bending & Fresnel rim with near-zero haze.",
                    GlassOptics::CRYSTAL,
                ),
                (
                    "prism",
                    "Prismatic Lens",
                    "Refraction 34 · Dispersion 1.35",
                    "Deep optical lens bend with spectral edge dispersion.",
                    GlassOptics::PRISM,
                ),
                (
                    "frosted",
                    "Frosted Glass",
                    "Blur 11.5 · Haze 0.32",
                    "Soft architectural diffusion for floating menus & popups.",
                    GlassOptics::FROSTED,
                ),
            ];

            for (i, (key, title, meta, desc, optics)) in specs.iter().enumerate() {
                let x = target_r.min.x + pad_x + i as f32 * (card_w + gap);
                let y = cy - card_h * 0.5 + if i == 1 { -8.0 } else { 8.0 };
                let r = Rect::from_min_size(vec2(x, y), vec2(card_w, card_h));
                studio_glass_panel(ui, *key, r, *optics, vec2(15.0, 13.0), |ui| {
                    ui.spacing = 6.0;
                    studio_row(ui, 22.0, |ui| {
                        ui.styled_text(
                            title,
                            TextStyle::new(14.0).weight(Weight::Semibold),
                            ui.surface.text_color(),
                        );
                        ui.spacer();
                        studio_badge(ui, &format!("0{}", i + 1), ui.ctx.theme.accent);
                    });
                    ui.styled_text(
                        meta,
                        TextStyle::new(10.8).weight(Weight::Medium),
                        ui.ctx.theme.accent.fade(0.86),
                    );
                    ui.styled_text(
                        desc,
                        TextStyle::new(11.0).wrap((card_w - 30.0).max(120.0)),
                        ui.surface.secondary_color().fade(0.84),
                    );
                    ui.spacer();
                    studio_row(ui, 30.0, |ui| {
                        let _ = studio_button(
                            ui,
                            if i == 1 { "Inspect" } else { "Preview" },
                            if i == 1 {
                                StudioBtn::Primary
                            } else {
                                StudioBtn::Quiet
                            },
                        );
                    });
                });
            }
        });
    }

    fn draw_buttons_badges(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-btn", screen.shrink(22.0), |ui| {
            studio_surface_id(ui, "sc-btn-card", vec2(18.0, 16.0), |ui| {
                ui.spacing = 12.0;
                micro_section_label(ui, "Shortcut recording");
                studio_row(ui, 30.0, |ui| {
                    let _ = studio_shortcut_id(ui, "idle", "Ctrl+Shift+Space", false, 230.0);
                    let _ = studio_shortcut_id(ui, "active", "", true, 230.0);
                });
                hairline(ui);
                micro_section_label(ui, "Buttons · Badges · Info Disclosure");
                studio_row(ui, 30.0, |ui| {
                    ui.spacing = 10.0;
                    let _ = studio_button(ui, "Quiet Action", StudioBtn::Quiet);
                    let _ = studio_button(ui, "Primary Action", StudioBtn::Primary);
                    let _ = studio_button(ui, "Delete Item", StudioBtn::Danger);
                    let _ = studio_info_button(ui, "b1", false, "Collapsed info");
                    let _ = studio_info_button(ui, "b2", true, "Expanded info");
                });
                hairline(ui);
                studio_row(ui, 24.0, |ui| {
                    ui.spacing = 8.0;
                    studio_badge(ui, concat!("v", env!("CARGO_PKG_VERSION")), ui.ctx.theme.accent);
                    studio_badge(ui, "Active · 30 px", accent_secondary(ui.ctx));
                    studio_badge(ui, "Protected", Color::hex(0xF59E0B));
                    studio_badge(ui, "Destructive", Color::hex(0xDF5855));
                });
            });
        });
    }

    fn draw_toggles_sliders(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-ts", screen.shrink(22.0), |ui| {
            studio_surface_id(ui, "sc-ts-card", vec2(18.0, 16.0), |ui| {
                ui.spacing = 10.0;
                micro_section_label(ui, "Single-Convention Rocker Toggles & 5-Tick Faders");
                pref_row(ui, "Active state (| track + smooth bevel cap)", |ui| {
                    studio_toggle(ui, &mut self.toggle_a);
                });
                hairline(ui);
                pref_row(ui, "Inactive state (○ track + smooth bevel cap)", |ui| {
                    studio_toggle(ui, &mut self.toggle_b);
                });
                hairline(ui);
                pref_row(ui, "Primary fader", |ui| {
                    let accent = ui.ctx.theme.accent;
                    fixed_width_label(ui, "72%", 38.0, TextStyle::new(11.5), ui.surface.secondary_color());
                    studio_slider(ui, &mut self.slider_a, 0.0..=1.0, 210.0, accent);
                });
                hairline(ui);
                pref_row(ui, "Secondary fader", |ui| {
                    let sec = accent_secondary(ui.ctx);
                    fixed_width_label(ui, "38%", 38.0, TextStyle::new(11.5), ui.surface.secondary_color());
                    studio_slider(ui, &mut self.slider_b, 0.0..=1.0, 210.0, sec);
                });
            });
        });
    }

    fn draw_segments_pickers_inputs(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-spi", screen.shrink(22.0), |ui| {
            studio_surface_id(ui, "sc-spi-card", vec2(18.0, 16.0), |ui| {
                ui.spacing = 12.0;
                micro_section_label(ui, "Chamfered 30 px Segments, Inputs & Gliding Glass Picker");
                studio_row(ui, 30.0, |ui| {
                    ui.spacing = 10.0;
                    studio_search_input(ui, &mut self.search_text, "Filter packs & terms...", 220.0);
                    studio_segment(ui, &mut self.segment_idx, &["Smart", "Fixed", "Off"], 196.0);
                    let _ = studio_button(ui, "Apply", StudioBtn::Primary);
                });
                studio_row(ui, 30.0, |ui| {
                    ui.spacing = 10.0;
                    let origin = ui.cursor;
                    let pw = 250.0;
                    studio_picker(ui, &mut self.picker_idx, PICKER_ITEMS, pw);
                    self.last_picker_rect = Some(Rect::from_min_size(origin, vec2(pw, 30.0)));
                    studio_text_input(ui, &mut self.plain_text, "Model name...", 190.0);
                });
                // Subtle striped grid underneath so the open floating glass picker visibly refracts!
                let bg_r = ui.allocate_fixed(vec2(ui.available_width(), 126.0));
                draw_monochrome_optical_target(ui, bg_r);
            });
        });
    }

    fn draw_nav_and_rail(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-nav", screen.shrink(22.0), |ui| {
            ui.spacing = 14.0;
            studio_surface_id(ui, "sc-top-nav", vec2(18.0, 14.0), |ui| {
                ui.spacing = 10.0;
                micro_section_label(ui, "Horizontal Gliding Glass Navigation Deck");
                let nav_origin = ui.cursor;
                top_glass_nav(
                    ui,
                    &mut self.nav_idx,
                    &["History", "Models", "Vocabulary", "Settings"],
                    108.0,
                );
                self.last_nav_rect = Some(Rect::from_min_size(nav_origin, vec2(108.0 * 4.0 + 8.0, 38.0)));
            });
            studio_surface_id(ui, "sc-rail", vec2(18.0, 14.0), |ui| {
                ui.spacing = 6.0;
                micro_section_label(ui, "Numbered Split-Rail Index");
                let r = ui.allocate_fixed(vec2(230.0, 158.0));
                ui.in_rect("sc-rail-box", r, |ui| {
                    ui.spacing = 6.0;
                    split_rail_item(ui, "nr", 0, "01", "Dictation", &mut self.rail_idx, false);
                    split_rail_item(ui, "nr", 1, "02", "Appearance", &mut self.rail_idx, false);
                    split_rail_item(ui, "nr", 2, "03", "Privacy", &mut self.rail_idx, false);
                    split_rail_item(ui, "nr", 3, "04", "System", &mut self.rail_idx, true);
                });
            });
        });
    }

    fn draw_status_toasts(&mut self, ctx: &mut Context, screen: Rect) {
        let w = screen.width() / 3.0;
        for (i, backdrop) in [Color::BLACK, Color::WHITE, Color::gray(0.44)].into_iter().enumerate() {
            let tile = Rect::from_min_size(vec2(screen.min.x + i as f32 * w, screen.min.y), vec2(w, screen.height()));
            region(ctx, ("toast-bg", i), tile, |ui| {
                let mut p = ui.painter();
                p.fill(tile, 0.0, backdrop);
                if i == 2 {
                    for col in 0..12 {
                        let strip = Rect::from_min_size(vec2(tile.min.x + col as f32 * w / 12.0, tile.min.y), vec2(w / 24.0, tile.height()));
                        p.fill(strip, 0.0, Color::WHITE);
                    }
                }
            });
            for (j, (kind, message)) in [(ToastKind::Success, "Changes saved"), (ToastKind::Warning, "Microphone unavailable")].into_iter().enumerate() {
                let rect = Rect::from_center_size(vec2(tile.center().x, tile.center().y + (j as f32 - 0.5) * 56.0), vec2(w - 36.0, 40.0));
                draw_status_toast(ctx, Id::new(("toast", i, j)), rect, message, backdrop, kind);
            }
        }
    }

    fn draw_surfaces_feedback(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-fb", screen.shrink(22.0), |ui| {
            ui.spacing = 12.0;
            micro_section_label(ui, "Inline Confirmation Bar & Floating Countdown Undo Toast");
            let _ = studio_confirm_bar(
                ui,
                "sc-fb-confirm",
                "Delete 24 unstarred entries? 6 starred items stay protected (5s Undo available).",
                "Clear Unstarred",
                "Cancel",
            );
        });
        let _ = draw_undo_toast_bar(
            ctx,
            Id::new("sc-fb-undo"),
            "Cleared 24 unstarred entries (starred kept)",
            0.64,
            3,
        );
    }

    fn draw_anchor_collapsible(&mut self, ctx: &mut Context, screen: Rect) {
        region(ctx, "sc-ac", screen.shrink(18.0), |ui| {
            studio_surface_id(ui, "sc-ac-card", vec2(16.0, 14.0), |ui| {
                ui.spacing = 10.0;
                micro_section_label(ui, "2D Gliding Glass Anchor Grid & Collapsible Section");
                pref_row_h(ui, 54.0, "Floating home anchor", |ui| {
                    studio_anchor_grid(
                        ui,
                        "demo-anchor",
                        &mut self.anchor_idx,
                        &["TL", "Top", "TR", "BL", "Bot", "BR"],
                        196.0,
                    );
                });
                hairline(ui);
                pref_row(ui, "Expandable advanced options", |ui| {
                    if studio_toggle_id(ui, "demo-col-tog", &mut self.collapsible_open) {
                        ui.ctx.request_relayout();
                    }
                });
                studio_collapsible(ui, "demo-col", self.collapsible_open, |ui| {
                    ui.spacing = 8.0;
                    hairline(ui);
                    pref_row(ui, "Hide from screenshots & screen shares", |ui| {
                        studio_toggle_id(ui, "demo-hide-ss", &mut self.toggle_a);
                    });
                    pref_row(ui, "Live status caption under indicator", |ui| {
                        studio_toggle_id(ui, "demo-cap-tog", &mut self.toggle_b);
                    });
                });
            });
        });
    }

    fn draw_palettes(&mut self, ctx: &mut Context, screen: Rect) {
        let pad = 16.0;
        let gap = 12.0;
        let cols = 4usize;
        let card_w = (screen.width() - pad * 2.0 - gap * (cols - 1) as f32) / cols as f32;
        let card_h = (screen.height() - pad * 2.0 - gap) * 0.5;

        for (row, dark) in [true, false].iter().enumerate() {
            for (col, &pal_kind) in StudioPalette::ALL.iter().enumerate() {
                let x = screen.min.x + pad + col as f32 * (card_w + gap);
                let y = screen.min.y + pad + row as f32 * (card_h + gap);
                let r = Rect::from_min_size(vec2(x, y), vec2(card_w, card_h));
                let spec = palette(pal_kind, *dark);

                {
                    let mut bg = ctx.background();
                    bg.gradient(r, 10.0, spec.bg_top, spec.bg_bot, vec2(0.2, 1.0));
                    bg.shadow(
                        Rect::from_center_size(vec2(r.center().x, r.min.y + 30.0), vec2(card_w * 0.65, 50.0)),
                        Corner::Capsule,
                        42.0,
                        spec.pool_top,
                    );
                    bg.stroke(r, 10.0, 1.0, spec.border_tint.alpha(if *dark { 0.16 } else { 0.14 }));
                }

                let prev_dark = ctx.theme.dark;
                let prev_accent = ctx.theme.accent;
                set_active_palette(pal_kind);
                ctx.theme.dark = *dark;
                ctx.theme.accent = spec.accent;

                region(ctx, ("pal-cell", row, col), r.shrink(12.0), |ui| {
                    ui.spacing = 8.0;
                    studio_row(ui, 20.0, |ui| {
                        ui.styled_text(
                            pal_kind.label(),
                            TextStyle::new(12.5).weight(Weight::Semibold),
                            ui.surface.text_color(),
                        );
                        ui.spacer();
                        studio_badge(ui, if *dark { "Dark" } else { "Light" }, spec.accent);
                    });
                    let mut on = true;
                    let mut val = 0.68f32;
                    studio_row(ui, 26.0, |ui| {
                        studio_toggle(ui, &mut on);
                        ui.spacer();
                        studio_slider(ui, &mut val, 0.0..=1.0, (card_w - 92.0).max(70.0), spec.accent);
                    });
                    studio_row(ui, 30.0, |ui| {
                        let _ = studio_button(ui, "Quiet", StudioBtn::Quiet);
                        ui.spacer();
                        let _ = studio_button(ui, "Primary", StudioBtn::Primary);
                    });
                });

                ctx.theme.dark = prev_dark;
                ctx.theme.accent = prev_accent;
            }
        }
        set_active_palette(self.palette_kind);
    }
}

fn save_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let w = std::io::BufWriter::new(file);
    let mut enc = png::Encoder::new(w, width, height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    Ok(())
}

fn capture_scene(
    out_dir: &Path,
    filename: &str,
    w_pt: u32,
    h_pt: u32,
    app: &mut GalleryApp,
    open_picker: bool,
) -> Result<(), String> {
    let scale = 2.0f32;
    let pw = (w_pt as f32 * scale) as u32;
    let ph = (h_pt as f32 * scale) as u32;
    let mut host = Headless::new(pw, ph, scale)?;
    host.settle(app, 0.45);
    if open_picker && let Some(pr) = app.last_picker_rect {
        let pt = pr.center();
        host.step(app, 1.0 / 60.0, &[Event::PointerMoved(pt)]);
        host.step(app, 1.0 / 60.0, &[Event::PointerDown]);
        host.step(app, 1.0 / 60.0, &[Event::PointerUp]);
        host.step(
            app,
            1.0 / 60.0,
            &[Event::PointerMoved(vec2(pt.x, pr.max.y + 52.0))],
        );
        host.settle(app, 0.45);
    }
    let px = host.pixels();
    save_png(&out_dir.join(filename), pw, ph, &px)?;
    println!("Captured {} ({}x{})", filename, pw, ph);
    Ok(())
}

fn run_capture(out_dir: &Path) -> Result<(), String> {
    let mut toasts = GalleryApp { scene: ShowcaseScene::StatusToasts, ..Default::default() };
    capture_scene(out_dir, "adaptive_toasts.png", 834, 154, &mut toasts, false)?;

    // 1. Hero GPU Glass Refraction Showcase — Monochrome Black & White (Dark + Light!)
    let mut ref_dark = GalleryApp {
        scene: ShowcaseScene::GlassRefraction,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "glass_refraction_dark.png", 980, 340, &mut ref_dark, false)?;

    let mut ref_light = GalleryApp {
        scene: ShowcaseScene::GlassRefraction,
        palette_kind: StudioPalette::Monochrome,
        dark: false,
        ..Default::default()
    };
    capture_scene(out_dir, "glass_refraction_light.png", 980, 340, &mut ref_light, false)?;

    // 2. Full Gallery — Pure Monochrome Black & White (Dark + Light!)
    let mut g_dark = GalleryApp {
        scene: ShowcaseScene::FullGallery,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "gallery_dark.png", 1040, 520, &mut g_dark, false)?;

    let mut g_light = GalleryApp {
        scene: ShowcaseScene::FullGallery,
        palette_kind: StudioPalette::Monochrome,
        dark: false,
        ..Default::default()
    };
    capture_scene(out_dir, "gallery_light.png", 1040, 520, &mut g_light, false)?;

    // 3. Individual Component Previews — Focused Monochrome Black & White!
    let mut btn = GalleryApp {
        scene: ShowcaseScene::ButtonsBadges,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "buttons_badges.png", 620, 260, &mut btn, false)?;

    let mut ts = GalleryApp {
        scene: ShowcaseScene::TogglesSliders,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "toggles_sliders.png", 620, 272, &mut ts, false)?;

    let mut spi = GalleryApp {
        scene: ShowcaseScene::SegmentsPickersInputs,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "segments_pickers_inputs.png", 660, 330, &mut spi, true)?;

    let mut nr = GalleryApp {
        scene: ShowcaseScene::NavAndRail,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "nav_and_rail.png", 580, 340, &mut nr, false)?;

    let mut fb = GalleryApp {
        scene: ShowcaseScene::SurfacesFeedback,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "surfaces_and_feedback.png", 740, 194, &mut fb, false)?;

    let mut ac = GalleryApp {
        scene: ShowcaseScene::AnchorCollapsible,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "anchor_and_collapsible.png", 640, 276, &mut ac, false)?;

    // 4. Monochrome Default + Optional Tinted Palettes (Dark & Light)
    let mut pal = GalleryApp {
        scene: ShowcaseScene::Palettes,
        palette_kind: StudioPalette::Monochrome,
        dark: true,
        ..Default::default()
    };
    capture_scene(out_dir, "palettes.png", 920, 330, &mut pal, false)?;

    Ok(())
}

fn main() -> Result<(), String> {
    #[cfg(windows)]
    if std::env::var_os("WGPU_BACKEND").is_none() {
        unsafe { std::env::set_var("WGPU_BACKEND", "dx12") };
    }
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--capture") {
        let dir = args
            .get(pos + 1)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("docs/images"));
        return run_capture(&dir);
    }

    let opts = Options {
        title: "studio-glass Component Gallery".into(),
        size: (1080.0, 620.0),
        ..Options::default()
    };
    run(opts, GalleryApp::default())
}
