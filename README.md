<div align="center">

  <img src="docs/images/logo.png" alt="studio-glass logo" width="96" height="96" />

  <h1>studio-glass</h1>

  <p>
    <strong>Monochrome black-and-white architectural GPU glass UI primitives for Rust.</strong>
  </p>

  <p>
    <a href="https://github.com/anonyplus/studio-glass/actions/workflows/ci.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/anonyplus/studio-glass/ci.yml?style=flat-square&logo=github&label=CI" alt="CI Status" />
    </a>
    <a href="https://github.com/anonyplus/studio-glass/releases">
      <img src="https://img.shields.io/github/v/tag/anonyplus/studio-glass?style=flat-square&label=version&color=111111" alt="Latest Tag" />
    </a>
    <a href="Cargo.toml">
      <img src="https://img.shields.io/badge/Rust-2024%20Edition-111111?style=flat-square&logo=rust" alt="Rust 2024" />
    </a>
    <a href="https://crates.io/crates/rust-glass">
      <img src="https://img.shields.io/badge/backend-rust--glass%200.5%20(wgpu)-262626?style=flat-square" alt="rust-glass backend" />
    </a>
    <a href="LICENSE-MIT">
      <img src="https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-333333?style=flat-square" alt="MIT / Apache-2.0" />
    </a>
  </p>

  <p>
    <a href="#real-time-gpu-glass--refraction">GPU Refraction</a> &bull;
    <a href="#monochrome-workspace-gallery">Gallery</a> &bull;
    <a href="#component-previews">Components</a> &bull;
    <a href="#installation">Install</a> &bull;
    <a href="#quick-start">Quick Start</a> &bull;
    <a href="#license">License</a>
  </p>

</div>

---

Extracted from [Murmur](https://github.com/anonyplus/Murmur), **`studio-glass`** pairs **high-contrast black-and-white monochrome surfaces** with **real-time GPU screen-space glass shaders** (`wgpu` + `winit` via [`rust-glass`](https://crates.io/crates/rust-glass)): live optical edge refraction, prismatic spectral dispersion, controlled backdrop diffusion, Fresnel rims, and disciplined `30 px` / `6 px`-chamfered desktop controls.

---

## Real-Time GPU Glass & Refraction

`studio-glass` ships three calibrated optical presets — **`GlassOptics::CRYSTAL`**, **`GlassOptics::PRISM`**, and **`GlassOptics::FROSTED`** — that bend, blur, and prism-split typography and geometry directly underneath floating panels, navigation decks, and dropdown pickers in both **Dark Obsidian** and **Pure Chalk Light**.

### Dark Monochrome (Black & White)

![GPU Glass Refraction — Dark Monochrome](docs/images/glass_refraction_dark.png)

### Light Monochrome (Black & White)

![GPU Glass Refraction — Light Monochrome](docs/images/glass_refraction_light.png)

```rust
use studio_glass::prelude::*;

// Paint any geometry or scrolling content underneath, then float refractive glass above it:
studio_glass_panel(ui, "inspector", panel_rect, GlassOptics::PRISM, vec2(16.0, 14.0), |ui| {
    ui.styled_text("Prismatic Lens", TextStyle::new(14.0).weight(Weight::Semibold), ui.surface.text_color());
    let _ = studio_button(ui, "Inspect", StudioBtn::Primary);
});

// Or render a pure optical glass lens directly (`CRYSTAL`, `PRISM`, `FROSTED`):
studio_glass_lens(ui, "lens", lens_rect, GlassOptics::CRYSTAL);
```

---

## Monochrome Workspace Gallery

| Dark Monochrome | Light Monochrome |
| --- | --- |
| ![studio-glass monochrome dark](docs/images/gallery_dark.png) | ![studio-glass monochrome light](docs/images/gallery_light.png) |

---

## Component Previews

Every control obeys a strict architectural grid: **`30 px` interactive height**, **`6 px` control chamfers**, **`8 px` refractive menus**, **`10 px` cards**, and `Order::Background` exact-height card backings that eliminate 1-frame expand/collapse flicker.

### Gliding Refractive Pickers, Segmented Controls & Chamfered Inputs

If a filter or background download changes the option count, the open picker closes and clears its previous keyboard position. A nonempty picker or segmented control resets an invalid selection to the first item without reporting a user click.

The open `studio_picker` floats directly above live content, refracting and blurring underlying typography through its glass surface while its active row glides smoothly.

![Segmented selectors, chamfered inputs, and refractive gliding picker](docs/images/segments_pickers_inputs.png)

```rust
studio_row(ui, 30.0, |ui| {
    ui.spacing = 8.0;
    studio_search_input(ui, &mut query, "Filter packs & terms...", 220.0);
    studio_segment(ui, &mut mode_idx, &["Smart", "Fixed", "Off"], 196.0);
    studio_picker(ui, &mut selected, &["Option A", "Option B", "Option C"], 240.0);
});
```

### Gliding Glass Navigation Deck & Split-Rail Index

Horizontal `Material::BLOB` gliding refractive prism deck (click to glide or hold & drag with velocity stretch and subtle label magnification) plus numbered split-rail tabs.

![Top glass navigation bar and split-rail index](docs/images/nav_and_rail.png)

```rust
top_glass_nav(ui, &mut page_idx, &["History", "Models", "Vocabulary", "Settings"], 96.0);

split_rail_item(ui, "prefs", 0, "01", "Dictation", &mut tab, false);
split_rail_item(ui, "prefs", 1, "02", "Appearance", &mut tab, false);
split_rail_item(ui, "prefs", 3, "04", "System", &mut tab, has_update);
```

### Single-Convention Rocker Switches & 5-Tick Calibrated Faders

Unambiguous track markings (`|` ON on the left, `○` OFF on the right) paired with a pure bevelled crystal actuator cap, plus 5-tick studio faders.

![Rocker toggles and calibrated faders](docs/images/toggles_sliders.png)

```rust
pref_row(ui, "Hardware acceleration", |ui| {
    studio_toggle(ui, &mut enabled);
});
hairline(ui);
pref_row(ui, "Glass frost", |ui| {
    let accent = ui.ctx.theme.accent;
    studio_slider(ui, &mut frost, 0.0..=1.0, 200.0, accent);
});
```

### Shortcut recording

Click anywhere on a binding to record a new shortcut. During capture, the same control shows the live keys and a Cancel action. Keep manual text entry separate. The host handles keyboard events, validation and Escape.

```rust
if studio_shortcut_id(ui, "toggle", &binding, recording, 224.0).clicked() {
    recording = !recording;
}
```

### Buttons, Info Disclosure & Badges

![Buttons, info disclosure button, and badges](docs/images/buttons_badges.png)

```rust
studio_row(ui, 30.0, |ui| {
    ui.spacing = 8.0;
    let _ = studio_button(ui, "Quiet Action", StudioBtn::Quiet);
    let _ = studio_button(ui, "Primary Action", StudioBtn::Primary);
    let _ = studio_button(ui, "Delete Item", StudioBtn::Danger);
    let _ = studio_info_button(ui, "help", info_open, "Show details");
    studio_badge(ui, "Active · 30 px", accent_secondary(ui.ctx));
});
```

### 2D Gliding Anchor Matrix & Spring Collapsible Sections

A 2×3 glass anchor matrix (`studio_anchor_grid`) with a 2D spring-gliding refractive prism, paired with smooth height-clipped `studio_collapsible` disclosures and keyed `studio_toggle_id` switches that never lose spring animation when siblings appear or disappear.

![2D gliding glass anchor grid and collapsible disclosure](docs/images/anchor_and_collapsible.png)

```rust
pref_row_h(ui, 54.0, "Floating home anchor", |ui| {
    studio_anchor_grid(ui, "home", &mut anchor, &["TL", "Top", "TR", "BL", "Bot", "BR"], 196.0);
});
pref_row(ui, "Show advanced options", |ui| {
    studio_toggle_id(ui, "adv-toggle", &mut open);
});
studio_collapsible(ui, "adv-section", open, |ui| {
    pref_row(ui, "Hide from screen capture", |ui| {
        studio_toggle_id(ui, "hide-ss", &mut hide_ss);
    });
});
```

### Adaptive glass notifications

![Success and warning messages over black, white and striped backgrounds](docs/images/adaptive_toasts.png)

Use `draw_status_toast` for a single-line message. Pass the color of the panel behind the toast or a representative backdrop sample. A translucent fill over the refracted interior keeps the text readable when the actual pixels vary across the label. The host controls position and timeout.

```rust
use rust_glass::prelude::*;
use studio_glass::{ToastKind, draw_status_toast};

fn draw_saved(ctx: &mut Context, panel: Color) {
    let rect = Rect::from_center_size(ctx.screen.center(), vec2(240.0, 40.0));
    draw_status_toast(ctx, Id::new("saved"), rect, "Changes saved", panel, ToastKind::Success);
}
```

For a native overlay, `ToastColors::for_backdrop(panel, ToastKind::Warning)` returns the translucent `surface` and opaque `foreground` in sRGB. Use one sample per notification. The library does no screen capture or GPU readback.

### Inline Confirmation & Refractive Countdown Undo Bar

![Inline confirmation bar and countdown undo toast](docs/images/surfaces_and_feedback.png)

Long confirmation messages wrap above the actions. Confirm and Cancel keep stable IDs when neighboring controls appear or disappear.

```rust
match studio_confirm_bar(
    ui,
    "clear-confirm",
    "Delete 24 unstarred entries? 6 starred items stay protected.",
    "Clear Unstarred",
    "Cancel",
) {
    ConfirmOutcome::Confirm => { /* perform reversible delete */ }
    ConfirmOutcome::Cancel => { /* dismiss banner */ }
    ConfirmOutcome::None => {}
}

match draw_undo_toast_bar(ctx, Id::new("undo"), "Cleared 24 entries", 0.64, 3) {
    UndoBarAction::Undo => { /* restore entries */ }
    UndoBarAction::Dismiss => { /* finalize deletion */ }
    UndoBarAction::None => {}
}
```

### Monochrome Default + Optional Accent Palettes

**Monochrome** (Obsidian Dark & Pure Chalk Light) is the default design system, with three optional accent palettes (`StudioAmber`, `MineralJade`, `Rosewood`) exposed via `studio_palette_swatches`.

![Built-in palettes in Dark and Light](docs/images/palettes.png)

---

## Installation

Add `studio-glass` alongside `rust-glass` in your `Cargo.toml`:

```toml
[dependencies]
rust-glass = "0.5.1"
studio-glass = { git = "https://github.com/anonyplus/studio-glass", tag = "v0.3.2" }
```

## Quick Start

```rust
use rust_glass::prelude::*;
use studio_glass::prelude::*;

struct Demo {
    dark: bool,
    enabled: bool,
    query: String,
}

impl App for Demo {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        sync_studio_theme(ctx, StudioPalette::Monochrome, self.dark, 0.36, 0.72, 1.0);
        draw_studio_canvas(ctx);

        region(ctx, "root", ctx.screen.shrink(24.0), |ui| {
            centered_workspace(ui, 920.0, |ui| {
                studio_surface(ui, vec2(16.0, 14.0), |ui| {
                    micro_section_label(ui, "Monochrome Studio Workspace");
                    studio_row(ui, 30.0, |ui| {
                        studio_search_input(ui, &mut self.query, "Search...", 240.0);
                        ui.spacer();
                        studio_toggle(ui, &mut self.enabled);
                        let _ = studio_button(ui, "Apply", StudioBtn::Primary);
                    });
                });
            });
        });
    }
}
```

### Interactive Gallery & Headless Screenshot Capture

```bash
cargo run --example gallery
cargo run --example gallery -- --capture docs/images
```

---

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
