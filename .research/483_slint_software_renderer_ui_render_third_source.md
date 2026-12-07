# Research 483 — Slint SoftwareRenderer: the UI-render/simd-raster family's third source

**Status:** DISTILLED — pending owner decision

**Source:** github.com/slint-ui/slint — the software renderer crate `internal/renderers/software/` (~11.7k lines: lib.rs 4124, draw_functions.rs 2323, box_shadow.rs 1592, scene.rs 1019, simd.rs 346, fixed.rs 176, fonts.rs 442, path.rs 321, target_pixel.rs 507, api.rs 409). **Pin:** `5be8ace9d017fca5527bf98d444715538b254fc6` (shallow clone `riir-refine/.raw/slint` 2026-12-08, tip == pin at clone, REMOVED at recording; re-clone AT the pin at T0). **License:** triple — GPL-3.0-only / LicenseRef-Slint-Royalty-free-2.0 / LicenseRef-Slint-Software-3.0 — **transcription-only posture** (fixtures are original Rust reproductions; outbound-PR FAIL-CLOSED).

**Verdict:** **YES B− corpus** (1 benchable-content rule + 5 faces + 1 annotation), route `rust_perf` arithmetic/dispatch — NEVER kernel_opt, never shader_perf (WGSL-only domain). **Lane-intel NONE** league-side (CPU 2D UI raster; the game-GUI adoption track stays seal-side per Research 479, unchanged). **Product-coverage YES** — Slint is a top-tier GUI framework; the UI-render/simd-raster family's THIRD source (blit entries_137 → vello entries_138 → slint; the Research-479 accumulation clause named this pool head; pool continues: egui epaint, rxi cached-software-rendering, tiny-skia). **Procedure NO.**

**Verdict gate:** session `b1ae9d3f-64c0-4d65-88af-1df536cb101e` — round 1 REVISE (two dedup misses found by the reviewer reading the corpus directly: the kernel_opt owner-cousin gpu_27 and B426's ownership of R2's merge core, plus the missed textbook names per the 3+ variant law; the failure was in READING the hit lists, not the grep — R296-class), round 2 AGREE with one non-blocking nit (wasm32 u64 variant + runtime pin). Both reviewer claims verified first-hand before round 2.

## Ranked candidates

| # | Pattern | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `swar-byte-scale-lane-mask` | simd.rs `scale_add_words` | **B BENCHABLE lead** (demoted from B+ at gate r2 — win regime narrowed to no-SIMD tier) | Uniform per-byte scale-and-add blend via usize lane masks (`LOW = usize::MAX/0xffff*0xff`, every-other-byte in low 16-bit lanes so products fit), ONE multiply per 4/8 bytes + the div255 shift-add folded in-lane; in-source EXACTNESS test over all 256×256 factor×byte (`scale_add_is_exact`). UPSTREAM: present at pin (their landed decision — never a PR). Regime: the NO-SIMD tier — where the CPU has SIMD the SIMD arm (`scale_add_simd`) is the native-width answer (their own comment: "with SIMD instructions where the CPU has them, and elsewhere in the bytes of a usize"). |
| R2→F5 | scanline active-merge + validity window | scene.rs `next_line`/`update_items_valid_until_line` | **FACE on `merge-returning-batch-sorted-into-aged-queue` (B426)** | The merge core (sort only the newly-arrived side, merge into the kept-sorted list, never a full re-sort) is B426-owned. The face carries the two genuinely-new mechanisms: (a) the `items_valid_until_line` O(1) expiry-window skip (min(next start, min active end) — lines with nothing to do skip whole); (b) the allocation-free in-place processed/valid/tmp/future four-way partition of ONE buffer with the compact-and-sort fallback (their comment: "merge sort doesn't work [without tmp], just bring all items and use a normal sort"). Face prices any future bench against B426's merge, never a naive re-sort strawman. |
| R3 | `sort-key-fn-pointer-shared-instantiation` | scene.rs `sort_items` | **B− suggestion-only NotBenchable-by-model** | `#[inline(never)] fn sort_items(items, key: fn(&ScanlineItem)->u32)` — "Takes the key as a function pointer, so all sorts share one `sort_unstable` instantiation, which costs several KB of code." Binary-size decision content; the validator prices time+allocs, no size axis. |
| R4 | `painter-occlusion-truncate-front-most` | lib.rs render loop | **C+ suggestion-only** | The frontmost opaque full-range span truncates the draw list — everything behind it AND the background fill dropped ("Draw from the frontmost such span and drop the rest"). Composes `existential-witness-early-exit-scan` (owns the ∃-stop-at-first-witness scan); this adds the truncation half — ∃ finds the boundary, the draw list truncates at it. Rendering-specific. |
| R5 | `dirty-region-alignment-over-inflate` | lib.rs `expand_dirty_region_for_alignment` | **C+ suggestion-only** | Inflate by the FULL alignment rather than alignment−1 — "stays a superset after the logical-to-physical rounding and is cheaper than inverse-mapping the snapped physical region back to logical space" — conservative-inflation-over-exact-inverse-mapping. |
| F1 | face on `fixed-point-increment-gradient-fill` (entries_137) | scene.rs `LinearGradientStop::link` | count-neutral | Same per-segment precompute family (delta channels + Q31 `1/distance` factor_step via checked_div + Q22 per-pixel step, clamped ±2^23) with a precision clause worth folding: "The factor's change per pixel... made smaller by one so that rounding can't step past the next stop's color" (`factor_dx - factor_dx.signum()`). |
| F2 | face on `simd-u16-div255-shift-add` (entries_138 R1) | simd.rs `div255` | count-neutral evidence line | `(t + (t >> 8) + 1) >> 8` — positive instance at this pin; their domain note "for t up to 255 * 255" (65025 < 65279) is consistent with the entries_138 T0 lane-width correction. The file IS the rule — kill-as-rule, face-as-evidence. |
| F3 | face on `premultiplied-reciprocal-lut` (entries_138 R2) | scene.rs `PremultipliedGradientStop::factor` | count-neutral | The fixed-point pole: `offset * step + half >> SHIFT` (Q16 position × Q12 step, half-rounded) — the LUT-ALTERNATIVE pole; compose-not-merge both directions. |
| F4 | face on `const-fold-loop-bound` (or the const-eval family owner) | box_shadow.rs `GAUSSIAN_TAIL` | count-neutral | A const-fn-built Q15 lookup table (A&S 7.1.26 erfc approximation + a Taylor-series `exp_neg` restored by four squarings — all in `const fn`); runtime pays one index. 193 entries, `GAUSSIAN_CUTOFF 3 × 64 steps`. |
| AN | `sampled_sigma` aliasing correction | box_shadow.rs | annotation | "(options.blur_sigma().powi(2) + 1./12.).sqrt()" — "Adding the variance of a pixel's box filter, 1/12 px², keeps the edges anti-aliased" for point-sampled shadows. Numerics decision content, NotBenchable. |

**Drops:** `Shifted::sqrt` (std `isqrt` + one remainder compare for round-up — thin), `ArcEdge::coverage` integer AA (`(128 + (distance*normal_x)>>9).clamp(0,255)` — ambient AA vocabulary), rgb565 blend path (target-format-specific; marginal fix-space), `simd_dispatch!` UEFI compile-gate (positive instance of capability dispatch — the blit batch already dropped dispatch! for capability-tier dedup risk), the DirtyRegionAlignment test battery (ambient).

## R1 pre-registered bench (written BEFORE any bench, per the gate)

- **PRIMARY posture:** a genuinely vector-less target — **wasm32-unknown-unknown WITHOUT simd128** — SWAR vs the natural per-byte loop, **win-or-tie required**. On wasm32, `usize` is 32-bit but `i64` is native: the bench includes a **u64-word SWAR variant alongside u32** (else R1 is measured at half its width — gate r2 nit), and the **wasm runtime + version are pinned** in the record (the JIT is part of the timing claim).
- **aarch64/NEON = disclosed control**, carrying the prior evidence: gpu_27's Batch-204 in-PR measured negative — the same u16 lane-widening "measured slower than the generic loop on two independent devices (Apple M5 Pro, Snapdragon 7 Gen 4)". A NEON loss is EXPECTED, disclosed, never claimed against (the per-byte loop auto-vectorizes there — the entries_138 R1 shape).
- **Demote clause:** if the no-SIMD primary loses or ties-losing, R1 demotes to decision-content and the batch folds to C+ per the ungoat law — graded DOWN in the landing commit, never deferred.
- **B− rests on R1 alone.** Faces carry no falsifiers.

## Dedup evidence (both vocabularies; re-run with textbook names at gate r1's order)

- R1: `swar|0x00ff00ff|scale_add` over src/domains → owners `ascii-run-swar-block-skip` (entries_29 — SWAR run-CLASSIFICATION/skip), `swar-digit-chunk-parse` (entries_04 — SWAR arithmetic on DIGIT runs, non-portable STATIC), **`swar-lane-widened-base3-dp4a-dot` (entries_gpu_27 — the lane-isolation owner-cousin: packed-digit decode → dp4a int dot, GPU; found at gate r1)**. None owns uniform per-byte SCALE via lane-interleave masks + in-lane reciprocal — a distinct axis; all three cited compose in-rule.
- R2/F5: `merge-returning-batch-sorted-into-aged-queue` (entries_109, B426) owns sort-the-batch + merge-the-runs. Textbook-name re-run (`sweep.line|active.edge|validity window|valid_until|skip.until`) → no owner of the expiry-window or in-place-partition mechanisms (`k-of-n-sample-sorted-jump-skip` entries_115 = stride jump-skip to k sampled targets — a different skip axis).
- R3/R4/R5 + faces: zero owners (entries_137's "opaque rgb ramp" hit was the gradient rule's own wording; `existential-witness-early-exit-scan` composes R4).
- `div255` = positive instance → kill-as-rule / face-as-evidence (the file IS the rule).

## Honest caveats

- GPL/Royalty-free/commercial triple license — transcription-only; outbound-PR FAIL-CLOSED.
- The crate is actively refactoring (`internal/core/software_renderer.rs` → `internal/renderers/software/`) — the pin is load-bearing.
- UNREAD residue (re-read at T0): draw_texture_line body, path.rs, target_pixel.rs body, api.rs, fonts.rs, minimal_software_window.rs.
- R3–R5 are thin; B− rests on R1 alone (fold clause above).
- Methodology record: the first dedup pass grepped src/domains but read only the rust_perf hit lists — the kernel_opt owner and the textbook names were both missed until gate r1; the R296 vocabulary-translation law was violated in the READING step, not the grep.

**Yield:** 1 rule + 5 faces + 1 annotation after ~50% falsification. **Plan 449 staged** (no batch execution this window — one unit per cycle). Nothing invented: every quote read at the pin this session; every corpus claim a live grep this session.

Session: zed-sweep@m3 (batch-470-fold continuation → housekeeping/mining lane), epoch 1796720000
