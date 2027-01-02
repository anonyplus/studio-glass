# Contributing to Studio Glass

**Studio Glass** (`anonyplus/studio-glass`) is the reusable native GPU component library (`wgpu` + `rust-glass`) that powers **Murmur** and future Rust desktop/web applications. We use the same typed GitHub Issue triage and Conventional Commits standard as Murmur.

---

## Daily Triage & Work Views

| Question | Live GitHub view | Action |
| --- | --- | --- |
| What needs triage? | [No priority](https://github.com/anonyplus/studio-glass/issues?q=is%3Aissue+is%3Aopen+-label%3AP0+-label%3AP1+-label%3AP2+-label%3AP3) · [No type](https://github.com/anonyplus/studio-glass/issues?q=is%3Aissue+is%3Aopen+no%3Atype) | Confirm native Type, priority (`P0–P3`), and component area. |
| What is highest priority? | [Open P0/P1](https://github.com/anonyplus/studio-glass/issues?q=is%3Aissue+is%3Aopen+label%3AP0%2CP1) | Fix optics, interaction physics, or performance regressions first. |
| What ships next? | [Milestones](https://github.com/anonyplus/studio-glass/milestones) | Verify Dark + Light renders, tests, and clippy before tagging. |

---

## Issue & Component Conventions

| Question | Source of truth | Policy |
| --- | --- | --- |
| Kind of work | Native Type | `Bug`, `Feature`, or `Task`. |
| Urgency | One priority label | `P0` broken build/crash · `P1` major optical/interaction defect · `P2` routine component/polish · `P3` optional enhancement. |
| Component area | Area labels | `optics`, `controls`, `navigation`, `layout`, `performance`, `documentation`. |
| Exceptions | Exception labels | `needs-hardware-test`, `regression`. |

- **Conventional Commits:** `type(scope): imperative summary` (scopes: `optics`, `controls`, `nav`, `layout`, `theme`, `feedback`, `workflow`, `docs`) with `- ` sentence-case bullets and `Refs/Part of/Closes #N`.
- **Optical & Interaction Contract:** Read [docs/DESIGN-SYSTEM.md](docs/DESIGN-SYSTEM.md). Every component must work in **both Dark and Light modes**, across all palettes, honor `glass_tint` / `liquidity` / `anim_speed`, stay fast on integrated GPUs (Intel UHD / AMD Vega), and include unit tests.

---

## Required Checks

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
```
