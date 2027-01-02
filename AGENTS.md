# Studio Glass — Agent & Contributor Guidelines

Follow [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/DESIGN-SYSTEM.md](docs/DESIGN-SYSTEM.md).

- Keep all components **cohesive, reusable, GPU-fast on iGPUs, and Dark+Light verified**.
- Never fake light-mode glass with heavy opaque fills, painted rainbow bars, or muddy dark drop-shadows under dark monochrome accents; calibrate real `rust-glass` optical parameters cleanly.
- Every new or changed control must pass `cargo test` and `cargo clippy --all-targets -- -D warnings`, support keyed IDs (`*_id`), and be visually verified inside Murmur's `--capture-demo` Dark and Light renders.
- Use Conventional Commits referencing exact `studio-glass` issues (`Refs #N` / `Closes #N`).
