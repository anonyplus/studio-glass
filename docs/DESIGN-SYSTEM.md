# Studio Glass — Design System & Optical Architecture (`v0.4`)

**Studio Glass** is the native GPU-rendered (`wgpu` + `rust-glass`) component and optical physics system synonymous with **Murmur**. Every window, card, selector, chart, floating indicator, and scratchpad should feel engineered as one coherent instrument — never like unrelated ad-hoc widgets stitched together.

---

## 1. Visual Philosophy & Prismatic Identity

1. **Calm Architectural Base:** At rest, surfaces stay quiet Monochrome (or the user's chosen Studio Amber, Mineral Jade, or Rosewood palette). High-frequency chrome uses subtle hairline strokes, `30 px` rhythm, and disciplined chamfers so the user's own dictated words remain the hero.
2. **Real Optical Refraction (No Painted Stripes):** Murmur's iconic 5-ribbon spectral rainbow (`PRISM_SPECTRUM`: Rose-Coral → Champagne Gold → Mint-Aqua → Sky-Cyan → Orchid-Violet) belongs to *live acoustic energy* (the floating indicator ribbons, listening waveforms, and active accents) — **never** painted as flat pastel stripes across static chrome or glass pills.
   - **At rest:** Crisp white Fresnel top specular edge (`draw_prism_catchlight`) plus genuine GPU refraction through the background via `rust-glass` (`blur >= 3.1` to guarantee the fast 3-tap RGB dispersion path on integrated GPUs instead of the 64-step bicubic loop).
   - **Light mode:** Uses translucent glass tint (`0.08 + frost * 0.28`) so real backdrop content refracts visibly instead of an opaque white box, and avoids muddy dark-shadow smudges under monochrome accent bars.
   - **In motion / hover / press:** Prismatic dispersion (`chromatic_aberration`) and optical stretch (`sx`, `sy`) respond smoothly to spring velocity and drag lift.
   - **While listening:** Full 5-ribbon flowing acoustic refraction inside the floating indicator and live audio level meters.
3. **Never Shout at Rest:** Avoid rainbow gradients on static backgrounds or resting body text. Spectral color should always feel optically motivated (an edge catching light, a moving lens refracting, or live voice energy).

---

## 2. Spatial & Geometric Tokens

| Token | Value | Where used |
| --- | --- | --- |
| `CONTROL_HEIGHT` | `30 px` | Buttons, segmented bays, gliding pickers, shortcut capsules, single-line inputs, search fields, `?` info triggers |
| Control chamfer | `6 px` | Interactive bays, buttons, inputs, badges, anchor grid |
| Popup chamfer | `8 px` | Floating picker menus, popover action menus, split-rail active pills |
| Card chamfer | `10 px` | `studio_surface` / `studio_surface_id` cards |
| Hero glass chamfer | `12–14 px` | `studio_glass_panel`, `studio_glass_lens`, `studio_pareto_chart` |
| Minimum touch target | `≥ 30 px` desktop / `≥ 40 px` touch hit envelope | All interactive triggers; delete `×` must always sit in its own non-accidental hit target |

---

## 3. The Unified Optical Contract (`glass_tint`, `liquidity`, `anim_speed`)

Every Studio Glass primitive MUST honor the user's three global optical controls so Appearance adjustments have real, consistent meaning everywhere:

1. **Glass Frost (`glass_tint`, `0.0..=1.0`):**
   - Read via `studio_glass_frost(ctx)` and applied automatically by `studio_glass_material(ctx, ...)` and `GlassOptics::to_material_for(ctx)`.
   - Controls real Gaussian blur (`3.1 px → 12.6 px`, staying strictly above `rust-glass`'s `3.0 px` 64-step bicubic threshold so integrated GPUs stay silky-smooth at 60–144 Hz), frosted diffusion haze, and translucent tint alpha across `top_glass_nav`, `split_rail_nav`, `studio_segment`, `studio_anchor_grid`, `studio_picker`, `studio_surface`, and Murmur's floating indicator optics.
2. **Liquid Stretch (`liquidity`, `0.0..=1.0`):**
   - Read via `studio_liquidity(ctx)`.
   - Governs velocity-driven horizontal/vertical lens stretch (`sx`, `sy`), optical refraction boost, and chromatic edge dispersion whenever any crystal prism slides or drags (`top_glass_nav`, `split_rail_nav`, `studio_segment`, `studio_anchor_grid`, and the floating indicator's morphing/gliding springs).
3. **Animation Speed (`anim_speed`, `0.5..=2.0`):**
   - Applied uniformly through `anim_tuning(base_secs)`. Every spring, reveal, toggle, and hover transition scales smoothly without breaking damping ratios.

---

## 4. Interaction & Tactile Physics Standard

- **Click AND Drag Parity:** Every multi-option bay (`top_glass_nav`, `split_rail_nav`, `studio_segment`, `studio_anchor_grid`) uses `Sense::Drag` with shared physics:
  - Click anywhere to spring-glide immediately with zero backward bounce (drag engagement uses absolute screen-space movement threshold, never hold-time snapping back to a lagging spring).
  - Hold and scrub across options with edge rubber-banding, lift magnification, and live nearest-option selection.
- **Viewport-Adaptive Tooltips (`studio_tooltip`):**
  - Never clip against floating or narrow window edges and never obscure a tiny window. Wrap width scales dynamically with window width (`<= 44%`, clamped `160–320 px` text width), flips cleanly above/below the anchor, and clamps inside all four viewport edges.
- **Live Instrument Primitives (`studio_level_meter`, `studio_pareto_chart`):**
  - Share the exact `CONTROL_HEIGHT`, chamfer, palette, and frost tokens so audio telemetry and analytical charts feel native to the same studio instrument.
- **Subtle Tactile Micro-Feedback:** Even standard `studio_button` controls compress slightly (`0.5 px` inset) on press and catch a faint prismatic edge light on hover so the interface feels physically responsive rather than flat bitmap rectangles.
- **Zero 1-Frame Glitches:**
  - `studio_surface` measures child content *first* and paints its exact-height backing on `Order::Background` on the same frame.
  - `studio_collapsible` completes its first-frame height measurement at `0 px` allocation before revealing so sibling rows never flash an empty gap.
  - Every page scroll container uses its own stable `silent_scroll` ID so switching tabs never inherits another page's scroll offset.
- **Progressive Disclosure for All Personas:**
  - Use `studio_label_tip` and `studio_info_button` for plain-English explanations of technical terms (`WER`, `CER`, `ITN`, `Non-streaming`, `Biasing`) so first-time users never feel lost while power users stay uncluttered.
  - Keep advanced analytical tools (`studio_pareto_chart`, raw decoder tuning, custom BYOM/API configs) cleanly tucked behind smooth `studio_collapsible` disclosures.

---

## 5. Checklist Before Adding a New `studio-glass` Component

1. Does it align to `CONTROL_HEIGHT` (`30 px`) and `6 / 8 / 10 px` chamfers?
2. Does it support keyed IDs (`*_id`) so sibling mount/unmount never resets its spring state?
3. Does it derive colors exclusively from `active_palette(ui.ctx)` and `ui.surface` (verified in **both Dark and Light** modes across all 4 palettes)?
4. If it renders glass or motion, does it consume `studio_glass_material` / `studio_glass_frost` / `studio_liquidity` / `anim_tuning`?
5. Are hover, press, active, disabled, and touch-friendly hit zones all handled with zero 1-frame layout snaps?
6. Is it exported in `src/lib.rs` and covered by unit tests?

---

## 6. Component Animation & Tactility Matrix (`v0.4.1`)

Every interactive control in `studio-glass` follows one consistent physics language (`anim_tuning(base_secs)`) so expanding, sliding, hovering, and dismissing feel unified across the whole desktop studio:

| Component | Entry / Expand Animation | Selection / State Motion | Hover & Press Tactility | Drag Parity | Sizing / Options |
| --- | --- | --- | --- | --- | --- |
| `top_glass_nav` | Instant mount | Spring prism glide (`pos`, `vel`) + velocity stretch (`sx`, `sy`) | Hover rim highlight + lift zoom | Full click + drag scrub | Equal tab cells |
| `split_rail_nav` | Instant mount | Vertical spring pill glide + liquid stretch | Hover tint + lift | Full click + drag scrub | Full rail width |
| `studio_segment` / `studio_segment_sized_id` | Instant mount | Spring prism glide (`pos` + `width_sp`) + edge rubber-band | Hover text brightness + lift | Full click + drag scrub | `SegmentSizing::Equal` (auto-upgrades if cramped) or `SegmentSizing::AutoFit` (proportional label width) |
| `studio_anchor_grid` | Instant mount | 2D spring dot glide (`x`, `y`) + velocity stretch | Hover cell glow | Full 2D click + drag scrub | Fixed 3×2 screen bezel grid |
| `studio_collapsible` | Smooth spring height + cubic smoothstep fade + proportional gap collapse (`0.0 px` floor) | Zero tail jump on close | — | — | Content-measured, zero 1-frame flash |
| `studio_toggle` / `studio_toggle_id` | Instant mount | Spring thumb slide + track color lerp | Hover highlight | Click | Standard `40×22 px` pill |
| `studio_slider` / `studio_slider_id` | Instant mount | Smooth thumb tracking + fluid fill | Hover thumb enlargement | Full drag scrub | Optional live value badge |
| `studio_picker` / `studio_picker_id` | Keyed popup fade + scale | Smooth hover highlight row | Hover rim + press compression | Click | Auto-flip above/below viewport |
| `studio_button` / `studio_button_id` | Instant mount | Active accent fill transition | `0.5 px` press compression + hover Fresnel edge light | Click | Primary / secondary / danger |
| `studio_icon_button_id` | Instant mount | Active tinted halo | Crisp `rust_glass::Icon` vector + hover halo + press inset | Click | Square touch-safe micro-button + adaptive tooltip |
| `studio_color_picker_id` | Popup popover open | Live 2D SV spectrum drag + Hue slider drag + `#RRGGBB` hex sync | Swatch hover ring + instant preview | Drag inside SV square & Hue bar | Preset swatches + free custom RGB |
| `StudioToastQueue` / `draw_studio_toasts` | Spring slide-down + fade-in | Smooth stack reflow + lifetime progress bar + spring fade-out | Click-to-dismiss | Click | `StudioToastStackMode::Single` (replace) or `Cascade` (up to 3) |
| `studio_tooltip` | Viewport-clamped instant hover overlay | Adaptive wrap (`160–320 px`, `<= 44%` window width) | Auto-flips above/below | — | Never clips floating windows |
| `studio_pareto_chart` | Wrapped in `studio_collapsible` | Interactive hover halo + active ring | Hover tooltip card + click-to-select | Hover / click | `Size` / `Speed` axis toggle |

### Palette System (`StudioPalette`)
Supports **6 studio palettes** (each with calibrated Dark & Light WCAG-legible variants):
- `Monochrome`, `StudioAmber`, `MineralJade`, `Rosewood`, `Cobalt`, and **`Custom`** (user-driven RGB via `set_custom_palette_rgb(r, g, b)` with automatic Dark highlight brightening and Light contrast darkening).
