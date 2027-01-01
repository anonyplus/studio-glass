# Studio Glass — Design System & Optical Architecture (`v0.4`)

**Studio Glass** is the native GPU-rendered (`wgpu` + `rust-glass`) component and optical physics system synonymous with **Murmur**. Every window, card, selector, chart, floating indicator, and scratchpad should feel engineered as one coherent instrument — never like unrelated ad-hoc widgets stitched together.

---

## 1. Visual Philosophy & Prismatic Identity

1. **Calm Architectural Base:** At rest, surfaces stay quiet Monochrome (or the user's chosen Studio Amber, Mineral Jade, or Rosewood palette). High-frequency chrome uses subtle hairline strokes, `30 px` rhythm, and disciplined chamfers so the user's own dictated words remain the hero.
2. **Prismatic Light as Motion & Voice Energy:** Murmur's iconic 5-ribbon spectral rainbow (`PRISM_SPECTRUM`: Rose-Coral → Champagne Gold → Mint-Aqua → Sky-Cyan → Orchid-Violet) represents *refraction through crystal glass* and *live acoustic energy*.
   - **At rest:** Subtle `1.25 px` edge catchlights on active crystal prisms (`top_glass_nav`, `studio_segment`, `studio_anchor_grid`, `split_rail_item`).
   - **In motion / hover / press:** Prismatic dispersion and edge catchlights brighten smoothly proportionally to `lift` and spring velocity.
   - **While listening:** Full 5-ribbon flowing acoustic refraction inside the floating indicator and subtle active-recording pulse accents across History, Top Bar, and Quick Note.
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
   - Controls real Gaussian blur (`1.4 px → 12 px`), frosted diffusion haze (`0 → 0.44`), and surface/card frost alpha across `top_glass_nav`, `studio_segment`, `studio_anchor_grid`, `split_rail_item`, `studio_picker`, `studio_surface`, and Murmur's floating indicator optics.
2. **Liquid Stretch (`liquidity`, `0.0..=1.0`):**
   - Read via `studio_liquidity(ctx)`.
   - Governs velocity-driven horizontal/vertical lens stretch (`sx`, `sy`), optical refraction boost, and chromatic edge dispersion whenever any crystal prism slides or drags (`top_glass_nav`, `studio_segment`, `studio_anchor_grid`, and the floating indicator's morphing/gliding springs).
3. **Animation Speed (`anim_speed`, `0.5..=2.0`):**
   - Applied uniformly through `anim_tuning(base_secs)`. Every spring, reveal, toggle, and hover transition scales smoothly without breaking damping ratios.

---

## 4. Interaction & Tactile Physics Standard

- **Click AND Drag Parity:** Every multi-option bay (`top_glass_nav`, `studio_segment`, `studio_anchor_grid`) uses `Sense::Drag` with shared physics:
  - Click anywhere to spring-glide immediately.
  - Hold and scrub across options with edge rubber-banding, lift magnification, and live nearest-option selection.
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
