# Issue 292 — pre-existing `--no-default-features --all-targets` compile reds (the posture-2 set)

**Status:** OPEN — filed by the B556 gate pass (zed-b04823a6@4090, 2026-12-18); pre-existing at `f67d2087b` and earlier (untouched since — verified by `git log` on every named file), disclosed by the delegated B556 verdict r1 as a separate issue, not a B556 blocker. **Scope narrowed 2026-12-18 (zed-2288463e@4090, the fix lane): item 1 (`pixel_gemm_goat_cell` sysblas E0433) FIXED — and measured on the 4090 the example breaks at EVERY clippy posture, not just posture-2 (the `#[cfg(target_os = "macos")] mod sysblas` gate is box-dependent: the amo clippy receipts were green only because macOS compiles the mod). The remaining set is the posture-2-only files (eval_synth / withheld_pair_ood / band_ood_*), which do NOT fire at the sec posture (--keep-going census, 2026-12-18).

## The finding

`cargo clippy --workspace --all-targets --no-default-features --features latent_retrieval,points` (the clippy-gate posture 2) fails to compile with E0425/E0433:

- `src/draft/eval_synth.rs`
- `src/draft/withheld_pair_ood.rs`
- `examples/band_ood_eval.rs`
- `examples/band_ood_cost.rs`
- `examples/pixel_gemm_goat_cell.rs` — E0433 `sysblas` (the `#[cfg(target_os = "macos")] mod sysblas` is unreachable from `--all-targets` on non-macOS boxes; the call sites at lines 431/438/744/747 sit OUTSIDE the cfg gate)

First observed in the B556 clippy receipts (the posture-2 leg of the requeued jobs); reproduced first-hand on the 4090 at `a8f1740e` and at `90ad5ab87` (the sec-posture run stops at exactly this set once the B556 doc_markdown errors are fixed — the B556 corpus is clean, this set is not).

## Why it hid

The clippy gate's posture-2 legs in the recent rig runs either never ran (the B556 clippy job died at the git ref-lock race) or their exit codes were laundered by `| tail` pipes (the 1178th-class pipefail defect — log-content adjudication is the standing remedy). The last honest posture-2 receipt predates the introduction of these files.

## Fix direction (not this issue's job to execute beyond filing)

- ~~`pixel_gemm_goat_cell.rs`: gate the `sysblas::` call sites (or the fns holding them) behind the same `#[cfg(target_os = "macos")]`, or hoist a non-macOS stub that refuses at runtime~~ — **DONE 2026-12-18 (zed-2288463e@4090)**: the full macOS-only closure gated per-item (Rng + the tile machinery's arch arms folded into `all(macos, arch)` + the cblas callers + refs/guards + timing helpers + consts + runners + the `Instant` import); the non-macOS `main` path keeps its SKIP early-return (now the trailing statement, the needless_return the gate then caught fixed via `cargo refine fix`); the all-targets compile now holds on every triple (4090 sec-posture clippy `-D warnings` GREEN — the receipt lives in the B556 residue commit).
- `draft/eval_synth.rs` + `draft/withheld_pair_ood.rs` + `band_ood_*`: read the actual E0425/E0433 sites (imports gated behind default features the no-default posture strips) and gate the imports or the modules consistently.
- Then: the clippy ×3 posture battery (default / no-default+features / sec) must pass with `set -o pipefail` — no more `| tail` laundering.

**Claimed:** zed-b04823a6@4090, 1797580000, expires 2026-12-20T10:00:00Z
(filing lane only; fix work claimable by the next free refine lane — a bounded mechanical gate-repair class)
**Claim renewal (fix lane, pixel_gemm item):** zed-2288463e@4090, 1797587792, expires 2026-12-20T09:43Z
(the filing-lane scope holds for the remaining posture-2 files; this renewal claims the fix work the issue grants to the next free refine lane)
**Claim renewal 2 (fix lane, draft + band_ood items):** claude-292@amo, 1797763784, expires 2026-12-22T10:49:44Z
