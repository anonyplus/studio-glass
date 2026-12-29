# studio-glass

Architectural desktop UI component library for [`rust-glass`](https://crates.io/crates/rust-glass) (GPU-rendered immediate-mode GUI via `wgpu` + `winit`), extracted from [Murmur](https://github.com/anonyplus/Murmur).

Every interactive control follows a unified desktop geometry:
- **`30 px` standard control height** across buttons, segmented selectors, gliding dropdown pickers, and single-line inputs
- **`6 px` control chamfers**, **`8 px` popups**, and **`10 px` surfaces**
- **Zero-glitch exact-height surfaces** (`studio_surface` / `studio_surface_id`) painted onto `Order::Background` *after* content measurement
- **Four built-in palettes** (`Monochrome`, `StudioAmber`, `MineralJade`, `Rosewood`) in Dark & Light modes, plus a global animation speed multiplier (`0.5×`–`2.0×`)

---

## Gallery

| Dark (`StudioAmber`) | Light (`Monochrome`) |
| --- | --- |
| ![studio-glass gallery dark](docs/images/gallery_dark.png) | ![studio-glass gallery light](docs/images/gallery_light.png) |

---

## Component Previews

### Buttons, Info Disclosure & Badges

![Buttons, info disclosure button, and badges](docs/images/buttons_badges.png)

```rust
use studio_glass::prelude::*;

studio_row(ui, 30.0, |ui| {
    ui.spacing = 8.0;
    if studio_button(ui, "Quiet Action", StudioBtn::Quiet).clicked() { /* ... */ }
    if studio_button(ui, "Primary Action", StudioBtn::Primary).clicked() { /* ... */ }
    if studio_button(ui, "Delete Item", StudioBtn::Danger).clicked() { /* ... */ }
    if studio_info_button(ui, "help", info_open, "Show details").clicked() {
        info_open = !info_open;
    }
    studio_badge(ui, "Active · 30 px", accent_secondary(ui.ctx));
});
```

---

### Rocker Switches & Calibrated 5-Tick Faders

Single-convention track markings (`|` ON on the left, `○` OFF on the right) paired with a clean bevelled crystal actuator cap, plus 5-tick studio faders.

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

---

### Segmented Selectors, Chamfered Inputs & Gliding Glass Pickers

Pixel-aligned `30 px` chamfered search/text/password inputs (`TextEdit::frameless()` inside a focus-reactive Studio Glass bay), segmented prism selectors, and `Order::Popup` gliding pickers with keyboard navigation and wheel scrolling.

![Segmented selectors, chamfered inputs, and open gliding picker](docs/images/segments_pickers_inputs.png)

```rust
studio_row(ui, 30.0, |ui| {
    ui.spacing = 8.0;
    studio_search_input(ui, &mut query, "Filter packs & terms...", 220.0);
    studio_segment(ui, &mut mode_idx, &["Smart", "Fixed", "Off"], 196.0);
    studio_picker(ui, &mut selected, &["Option A", "Option B", "Option C"], 240.0);
});
```

---

### Gliding Navigation Bar & Split-Rail Index

Horizontal `Material::BLOB` gliding navigation deck (click to glide or hold & drag with velocity stretch) and numbered vertical index rail items with optional notification badges.

![Top glass navigation bar and split-rail index](docs/images/nav_and_rail.png)

```rust
top_glass_nav(ui, &mut page_idx, &["History", "Models", "Vocabulary", "Settings"], 96.0);

split_rail_item(ui, "prefs", 0, "01", "Dictation", &mut tab, false);
split_rail_item(ui, "prefs", 1, "02", "Appearance", &mut tab, false);
split_rail_item(ui, "prefs", 3, "04", "System", &mut tab, has_update);
```

---

### Surfaces, Inline Confirmation & Countdown Undo Bar

Non-blocking inline confirmation banner (`studio_confirm_bar`) and floating bottom-center `Order::Popup` countdown undo toast (`draw_undo_toast_bar`), plus `centered_workspace` for balanced maximized/ultrawide layouts and `silent_scroll` for spring-damped zero-scrollbar scrolling.

![Inline confirmation bar and countdown undo toast](docs/images/surfaces_and_feedback.png)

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

---

### Built-In Palettes (Dark & Light)

Four studio palettes (`Monochrome`, `StudioAmber`, `MineralJade`, `Rosewood`) in both Dark and Light appearances, selectable interactively with `studio_palette_swatches`.

![Built-in palettes in Dark and Light](docs/images/palettes.png)

---

## Installation

Add `studio-glass` alongside `rust-glass` in your `Cargo.toml`:

```toml
[dependencies]
rust-glass = "0.5.1"
studio-glass = { git = "https://github.com/anonyplus/studio-glass", tag = "v0.1.0" }
```

### Quick Start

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
        sync_studio_theme(ctx, StudioPalette::StudioAmber, self.dark, 0.50, 0.55, 1.0);
        draw_studio_canvas(ctx);

        region(ctx, "root", ctx.screen.shrink(24.0), |ui| {
            centered_workspace(ui, 920.0, |ui| {
                studio_surface(ui, vec2(16.0, 14.0), |ui| {
                    micro_section_label(ui, "Studio Workspace");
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

### Running the Gallery & Regenerating Previews

```bash
cargo run --example gallery
cargo run --example gallery -- --capture docs/images
```

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
