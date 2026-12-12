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

## Probe record — item 1 DONE (2026-12-13, zed-e0261735@amo, rustc 1.99.0-aarch64-apple-darwin, opt-level 3, no custom target-cpu = the validator's exact posture)

Method: the validator's generated cell-B crate reconstructed byte-exactly (harness + TIMING_LOOP + ALLOCATOR_BLOCK extracted mechanically from `bench.rs`/`tests_06.rs`; stem `3ac32e4d8809f57a` = blake3(key)[:16], key = `simd-u16-div255-shift-add-vs-runtime-magic|<harness>|4_096, 16_384, 65_536, 262_144,`), compiled `--emit asm`, plus standalone-arm and main-shaped probes; x86_64 cross-probe via `--target x86_64-pc-windows-msvc --emit asm` (same toolchain).

Findings:

1. **NEITHER arm vectorizes in the real cell** — both arms compile out-of-line (the generated main calls `bl run_buggy` / `bl run_fixed`; LLVM refused to inline either), and the out-of-line bodies are SCALAR:
   - `run_fixed` (shift-add): `ldrh; add w,w,w lsr #8; add #1; ubfx w,w,#8,#8; strh` — 4 ops/elem, scalar.
   - `run_buggy` (runtime-magic): `ldrh; umull; add w,x,x lsr #32; lsr #1; lsr x,x12; strh` — 5 ops/elem, scalar, variable-shift + widen-multiply on the chain.
   - Cell A's baseline (const-div) is also scalar: `ldrh; mul w,w,#32897-folded; lsr #23; strh` — 2 ops/elem.
2. **The black-box trick HOLDS**: the magic is computed at runtime per call (clz/udiv/msub block in-function; `umull` against the magic register; no constant magic immediates in the loop; `d==255` never folded) — on BOTH arches (`imulq %r10` on x86).
3. **The vectorization blocker is the shared `&Input` signature at the out-of-line boundary**, not the RefCell/bounds shape: the SAME body vectorizes to 32 u16 lanes/iter (`ushr.8h/mvn.16b/sub.8h` — the `x+1` folded to `-(~x)`) once inlined into a main-shaped driver, where the aliasing between the `out` stores and the `input` locals is provable. Out-of-line, the opaque `&Input` defeats the no-alias proof, the bounds checks re-load per iteration, and the vectorizer declines. **The cell therefore measures the SCALAR ALU regime, not the SIMD lane regime the rule claims.** The B469 record's vectorization evidence (bare-snippet context) stands for the rule's claim — it was never reachable by the generated harness.
4. **The scalar-regime comparison sits inside the posture band by construction** (4 vs 5 ops/elem aarch64; 5 vs 4 ops/elem x86 — the op-count ordering FLIPS by arch, both within ±15%): this explains the bimodal flip without any load-sensitivity residue (the i280 class stays closed).
5. **The remedy de-risked (compile-only)**: `#[inline(always)]` on the harness arms forces inlining into the timing loop → both arms vectorize (fixed: 32-lane ushr/mvn/sub; buggy: `umull.2d/umull2.2d` widen + `uzp2.4s` high-half + `uhadd.8h` halving + `uzp1.8h` narrow — a genuine NEON widen-ladder) → the cell measures the SIMD regime the rule claims, inside the current validator contract (no template change).

Cross-box reads (item 2): bmo `01a26bd0` (aarch64 same-arch) + 4090 `01a26bd0-b3bb` (x86_64) queued exclusive — empirical rows on the OLD harness pending; the verdict (item 3) adjudicates classification + remedy on the full table.

## What this issue owns

1. **The asm probe** (the B469 landing's own discipline): dump the generated cell-B crate's `run_buggy`/`run_fixed` loops (NEON, release) and classify — does the shift-add loop vectorize on this toolchain? Does the runtime-magic baseline fold to constant magic (`d` is declared "black-boxed so it is NOT constant-folded" — verify the trick holds at this rustc)? Name the codegen winner per regime. **→ DONE, see the probe record above.**
2. **A cross-box read** (bmo + 4090, one run each, quiet posture): is the regime flip arch-conditional (NEON-specific) or universal codegen drift (a newer rustc changed the balance since the B470 landing)?
3. **The verdict**, per the calibration-gate law: if arch-conditional → arch-conditional handling of the falsifier (dual classification, never a silent re-pin); if codegen drift → re-adjudicate the rule's claim honestly (a MEASURED NEGATIVE on this toolchain class kills the cell-B falsifier's premise and the rule's benchable record changes — the B469 record cites "the asm probe assembly-confirmed the baseline vectorizes"; the same probe now owes the FIXED arm's answer).
4. On the verdict: un-ignore `batch470_simd_div255_goat_cell_b_runtime_magic` (tests_06.rs) with the classified posture/arch gate — the ignore is the LOUD void, never a permanent pass.

## Non-goals

- No timing-template work: i280 landed the median-of-pair-ratios form; more template tuning cannot decide a within-band margin.
- No weakening of cell A's falsifier (stable in every posture measured — it stays live).
- No tolerance band on the cell-B assert (the band is the defect's habitat, not its cure).

Filed from the session: zed-e0261735@amo, 1797103229 (the i280 claim). The i280 acceptance disclosure: "full suite green under a contended box" met twice (4209/0 at loadavg 17.9→28.4); "solo green" met only with cell B voided — the honest state until this lane lands.
