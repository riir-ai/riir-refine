# Issue 281 — the div255 GOAT cell B (shift-add vs runtime-magic) is VOID on amo: the margin sits inside the box's posture band, so the binary falsifier false-reds and false-passes by regime

**Status:** OPEN — filed 2026-12-13 from the i280 fix lane (zed-e0261735@amo) after four timing-template designs measured the same comparison on one binary, one day, one box (amo, M5 Ultra, AC): the verdict flips REGIME by box posture. This is NOT load sensitivity (that class is closed by the i280 template fix) — it is a margin-below-noise-band falsifier: a binary `slower_count == 0` gate deciding a ~0%-margin comparison whose read swings ±12-15% with the box's DVFS/posture state.
**Claimed:** zed-e0261735@amo, 1797104587, expires 2026-12-15T19:41:00Z

## The measured table (all on amo, all `batch470_simd_div255_goat_cells`-derived, 2026-12-13)

| template | posture | cell A (const-div) | cell B (runtime-magic) |
|---|---|---|---|
| sequential (pre-i280, 4-disclosure record) | load | PASS (solo) / RED under load (the B475-B478 disclosures) | — |
| fixed-order interleaved pairs | solo quiet | ties 1.00 ×4 | ties 1.01-1.04 ×4 (PASS) |
| fixed-order interleaved pairs | load ~14 draining | ties | **Slower 1/4** (n=4096, 0.92) — FALSIFIER FIRED |
| position-balanced per-arm medians | solo quiet | **Slower 1/4** (0.92) | ParetoDominated 4/4 — FIRED |
| median-of-pair-ratios (landed i280 form) | load 15.8-28.4 | ties 1.00 ×4 | ties 1.00-1.01 ×4 (PASS) |
| median-of-pair-ratios (landed i280 form) | clean solo 2.98 | ties 1.00 ×4 | **ParetoDominated 4/4, 0.85-0.88** — FIRED |
| median-of-pair-ratios (landed i280 form) | solo (several) | ties | bimodal: 0.86-0.97 at large sizes across runs |

Cell A never flips — its two arms are the same store-bandwidth-bound shape, true ratio ≈ 1.00 with sub-noise drift. Cell B flips regime: under load both arms collapse onto the bandwidth limit (ties); at clean boost the runtime-magic baseline reads 12-15% ahead of the shift-add at large n. **Inference (labeled, unprobed): the two regimes differ in which arm is ALU-bound vs bandwidth-bound — at boost clocks the baseline's codegen wins the ALU regime; the deciding read needs the asm probe, not more timing.**

## What this issue owns

1. **The asm probe** (the B469 landing's own discipline): dump the generated cell-B crate's `run_buggy`/`run_fixed` loops (NEON, release) and classify — does the shift-add loop vectorize on this toolchain? Does the runtime-magic baseline fold to constant magic (`d` is declared "black-boxed so it is NOT constant-folded" — verify the trick holds at this rustc)? Name the codegen winner per regime.
2. **A cross-box read** (bmo + 4090, one run each, quiet posture): is the regime flip arch-conditional (NEON-specific) or universal codegen drift (a newer rustc changed the balance since the B470 landing)?
3. **The verdict**, per the calibration-gate law: if arch-conditional → arch-conditional handling of the falsifier (dual classification, never a silent re-pin); if codegen drift → re-adjudicate the rule's claim honestly (a MEASURED NEGATIVE on this toolchain class kills the cell-B falsifier's premise and the rule's benchable record changes — the B469 record cites "the asm probe assembly-confirmed the baseline vectorizes"; the same probe now owes the FIXED arm's answer).
4. On the verdict: un-ignore `batch470_simd_div255_goat_cell_b_runtime_magic` (tests_06.rs) with the classified posture/arch gate — the ignore is the LOUD void, never a permanent pass.

## Non-goals

- No timing-template work: i280 landed the median-of-pair-ratios form; more template tuning cannot decide a within-band margin.
- No weakening of cell A's falsifier (stable in every posture measured — it stays live).
- No tolerance band on the cell-B assert (the band is the defect's habitat, not its cure).

Filed from the session: zed-e0261735@amo, 1797103229 (the i280 claim). The i280 acceptance disclosure: "full suite green under a contended box" met twice (4209/0 at loadavg 17.9→28.4); "solo green" met only with cell B voided — the honest state until this lane lands.
