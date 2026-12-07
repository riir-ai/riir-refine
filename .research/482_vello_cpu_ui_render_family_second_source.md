# Research 482 — linebender/vello (`vello_cpu` + `vello_common`) distill — the UI-render/simd-raster family's second source

**Status:** RECORD — batch LANDED 2026-12-08 (commits 72d54a098 corpus+fixtures+wiring / 7d22ae92e harness RefCell fixups / 66b47601d count web; rust_perf 559 → 562; plan 448 T0-T5 done, T6/T7 closing). THE T0 CORRECTION (first-hand at the pin): the exact form's domain is LANE-WIDTH-dependent — the source's own functions are U16-LANE with `debug_assert!(val < 65280)` (the u16 sum wraps at 65280: 65280+255+1 = 65536 → 0, vs the true 256), while the staged "0..=65534, one miss at 65535" pin is the WIDE-LANE reading (values held in u32 lanes); both verified exhaustively in the fixture (f470_r1b u16-lane, f470_r1c wide-lane with exactly one miss at 65535, f470_r1d the wrap hazard). This correction is carried in the rule text + the fixture header. INTERIM CELL RESULTS (m3, contended — the quiet-box amo re-read pending, jobs 01a25223-ee4a + -fdfd): R2 reciprocal-lut ParetoDominant 4/0/0 (~2.0-2.1x, allocs 0→0); R3 all-in ParetoDominant 4/0/0 (~10.2-12.4x — the flag LANDS as a rule); R1 SIMD cells TIE-flavored vs BOTH baselines (cell A const-div vectorized: 4x Tie + intermittent 1 Faster/1 Slower noise cells under load; cell B runtime-magic: 4x Tie + 1 Faster; cell C scalar: the documented tie-or-loss HELD — 0-1 Slower cells, never a win). The falsifier bar (win-or-tie EVERY size) is noise-sensitive at m3's load 5-15/16 — the quiet-box verdict decides whether the R1 bar amends to the measured-tie law or the rule dies; NOT adjudicated on the contended cells. Status pre-batch: DISTILLED — pending owner decision (verdict gate session `9901f2d5-10f6-4932-bf8f-6bd06784153c`: round 1 REVISE — five items, the load-bearing one the lead's baseline [const-divisor `x / 255` never emits a hardware divide; the scope narrows to SIMD u16 lanes]; round 2 AGREE; the arithmetic re-verified first-hand by 65k-cell sweeps before round 2). Batch: Plan 448 (nominal Batch 470). Claim: `17ec6904` (zed-sweep@m3, epoch 1796704500).

## Source

`linebender/vello` @ `0243e85fae9b258be40b20df120e61a4da5e29f5` (Apache-2.0 OR MIT; crates.io `vello_cpu` 0.5.0; last commit 2026-12-07 — active; T0 shallow clone at `riir-refine/.raw/vello` 2026-12-08, HEAD == pin EXACT, no drift; clone removed at filing — the pin is the quote authority, quotes re-verified at mine time per the drift law). The CPU rasterizer workspace: `vello_cpu` (the fine/coarse/dispatch pipeline) + `vello_common` (strip generation, encode, pixmap, the SIMD utils). The GPU siblings (`vello_gpu`, `vello_gpu_shaders`, the research compute renderer) are OUT of scope — CPU only, never kernel_opt.

**Family context:** the SECOND source of the UI-render/simd-raster family seeded by B469 (`fixed-point-increment-gradient-fill`, entries_137, nicoburniske/blit). The Research-479 follow-up pool carries the accumulation clause; this source is the pool's first-named member. Pool continues: Slint `SoftwareRenderer`, egui epaint, rxi cached-software-rendering, tiny-skia.

## Verdict

**YES B− corpus · route `rust_perf` arithmetic/layout · lane-intel NONE · product-coverage YES (family continuation) · procedure NO.**

- **Corpus** — 2 rules expected to land (the SIMD-scoped lead + the reciprocal LUT) + 1 conditional (the opacity flag: a rule only if the all-in bench shows a net win, else a face), plus 3 faces. ~11 candidates inspected, 5 drops (ambient/intrinsic-specific/thin).
- **Lane-intel NONE** — no workspace lane maps: the league is LLM inference; grep of `riir-ai/.issues`, `riir-shader` docs, `seal-sprints/optimize-game` found no vello/software-rasterizer reference beyond binary build artifacts. The seal-side UI track (sprint#376-class) is editor-side and independent, never this lane's gate.
- **Product-coverage YES** — vello is the linebender/wgpu ecosystem's 2D renderer; B469 seeded the family, this is its second source; the corpus's UI-render family now has a first-class continuation lane with the pool above.
- **Procedure NO** — library source; no agent-executable procedure to transcribe.

## The verdict gate's revisions (folded — round 1 REVISE items, round 2 AGREE)

1. **The lead's baseline was wrong (the blocking fix).** `x / 255` with a constant divisor never emits a hardware divide — LLVM strength-reduces it to a multiply-high + shift, exactly the `division-by-invariant-multiplication` (entries_03) construction. The rule is therefore renamed and SCOPED: **`simd-u16-div255-shift-add`** — the shift-add ÷255 for SIMD u16 lanes, where no integer divide exists (vello's own comment, `vello_cpu/src/util.rs:21`: "Integer divisions are usually not available in SIMD"). Baselines: (a) the compiler's constant-divisor `x / 255` — the multiply-high form, measured BOTH scalar and as the compiler's actual vectorized output; (b) the entries_03 runtime construction. Scalar and SIMD cells run separately; the scalar cell's expected tie-or-loss is written into the rule ahead of time (a scalar constant division needs no new form). **Reviewer Note 1 (into the plan):** "no integer divide in SIMD" does not mean no fast alternative — LLVM auto-vectorizes a constant u16 divide via multiply-high (`pmulhuw` on x86; `umull` + narrowing shift on NEON). The SIMD baseline cell must be the compiler's REAL vectorized output, assembly-confirmed on both architectures; a cell that silently fell back to scalar is rejected loudly (an absent-work-class baseline).
2. **The exact form's domain pinned.** `(x + (x >> 8) + 1) >> 8` == `x / 255` for `0..=65534` ONLY — at 65535 it yields 256 (true: 257). Verified by exhaustive sweep (65536 cells, exactly one failure). The rule and fixture header carry the pin, symmetric with the approximate form's `< 65280` bound; the regime note names the containment that makes vello's own usage safe (products of two u8 values ≤ 65025).
3. **The approximate form named for what it computes.** `(x + 255) >> 8` is `ceil(x/256)` — never undershoots `x/255`, overshoots by at most +1 for `x < 65280` (verified exhaustively: zero ceil-identity violations, zero overshoot>1, zero undershoot). The one-directional error is in the rule text so tolerant consumers see the error direction.
4. **Candidate 2's setup pre-registered.** Renamed `premultiplied-reciprocal-lut`. Reference = round-to-nearest(`rgb·255/alpha`) (the `(x + 128) >> 8` div_256 rounding — round-to-nearest, never floor); domain = the premultiplied-valid cells `rgb ≤ alpha, alpha ≥ 1` (~32.6k of the 64k — impossible inputs excluded so the band is not inflated); expected verdict = a BAND (8 fractional fixed-point bits → expect inexact at large rgb; exactness would be a surprise, recorded if measured, never claimed in advance). **Reviewer Note 2 (into the plan):** the band is recorded as TWO numbers — the largest error and the count of off-by-one cells — one number alone hides how widespread the error is.
5. **Candidate 3 pays its own way.** The bench cell prices BOTH the skip win and the flag-maintenance cost (the recompute duty after raw `data_mut` access, amortized over the skip window); a skip-only cell is the absent-work trap and is the pre-registered falsifier. Dedup greps widened: `dirty|is_opaque|conservative flag|sticky|may_have` — the novelty is the "conservative default + re-proof duty after raw access" CONTRACT, not the flag's existence.

**Yield: 1–2 rules + 3 faces** (three candidates at ~50% falsification).

## Ranked candidates

| # | pattern | source (at pin) | grade | notes |
|---|---|---|---|---|
| 1 | `simd-u16-div255-shift-add` | `vello_cpu/src/util.rs:8-57` + `vello_common/src/util.rs:52-124` (Div255Ext + normalized_mul_u8) | **B BENCHABLE lead** | two forms: `ceil` `(x+255)>>8` = ceil(x/256), ≤+1 below 65280 · `exact` `(x+(x>>8)+1)>>8` == x/255 on 0..=65534. Baselines (a) const-divisor `/255` (compiler multiply-high, assembly-confirmed vectorized cell) + (b) entries_03 construction; scalar + u16-SIMD cells separate; scalar tie-or-loss pre-documented. UPSTREAM: present — their landed decision, never a PR |
| 2 | `premultiplied-reciprocal-lut` | `vello_common/src/pixmap.rs:584-614` + `util.rs:448-510` | B decision-content, BENCHABLE | per-pixel VARIABLE divisor (unpremultiply = rgb·255/alpha, "difficult … because the divisor varies for each pixel") → const 256-entry u16 reciprocal table (8 fractional bits, build-time round-to-nearest via round_factor = alpha/2) → one mul + div_256 per pixel. Fixture: RN reference, rgb≤α∧α≥1 domain, banded verdict (largest error + off-by-one count). UPSTREAM: present |
| 3 | `conservative-opacity-flag-skips-lossy-pass` | `vello_common/src/pixmap.rs:36-133, 424-449` | B− conditional | the sticky `may_have_transparency` flag: created true (conservative), false only on proven-opaque sources, set true on non-255 mutation, `recompute` owed after raw access, `take_rgba8(Alpha)`/`try_take_rgb8` skip the whole unpremultiply pass. Rule ONLY if the all-in bench (skip win − flag upkeep) nets a win; else FACE. UPSTREAM: present |
| F1 | FACE `retain-vec-clear-pool` | `vello_common/src/util.rs:276-333` (Pool + RetainVec) | face | on the buffer-reuse family (entries_06-class): Pool<Vec<T>> clear_on_submit + RetainVec resize-retains inner elements; the per-object scratch-pool pole, compose-not-merge |
| F2 | FACE `gradient-lut-lazy-per-object` | `vello_common/src/encode.rs:823-840` + `vello_cpu/src/fine/lowp/gradient.rs` | face | on range-table-page-memoization/precompute-table: the 256-entry gradient LUT via OnceCell get_or_init per gradient + 16-lane t_vals batching; the per-INSTANCE lazy-LUT pole |
| F3 | FACE `work-cost-threshold-task-batching` | `vello_cpu/src/dispatch/multi_threaded/cost.rs` | face | on the dispatch family: COST_THRESHOLD 250.0 estimated-work batching + task-cost weights (LAYER_COST 10, FAST_PATH_SPEEDUP 5); NotBenchable-by-domain, provenance-flagged constants ("not much science behind this constant") |

**DROPS (recorded):** the lowp/highp dual-kernel split (ambient architecture; sec's decay-gate-precision family owns the numerics side); `splat_4th` zip_high chains (intrinsic-specific); `f32_to_u8` unzip deinterleave (intrinsic-specific, endian-gated); the solid-fill copy-vs-composite fast path + the `!has_cmds && SrcOver` region skip (thin special-casing); t_vals chunked lane batching (too local).

## Dedup evidence (live greps at HEAD 2026-12-08, 3+ vocabularies)

- `div_255|val + 255|approximate division|>> 8.*255` → ZERO corpus owners. Nearest neighbor: `division-by-invariant-multiplication` (entries_03, MEASURED ParetoDominant) owns the runtime magic-multiplier construction for ARBITRARY d — this is the FIXED-divisor shift-add special case + the approximate/exact two-form contract; adjacent, compose-cited never merged. Baseline (b) makes the kinship measured, not rhetorical.
- `reciprocal|unpremultiply|per-value divisor|255 / alpha` → zero owners. `precompute-table` owns const LUTs over the whole key DOMAIN for lookup; THIS is division-elimination over a variable divisor's small domain — different mechanism, same LUT-word.
- `may_have_transparency|opacity flag|skip.*pass` → zero owners; the widened reviewer set `dirty|is_opaque|conservative flag|sticky` re-runs at T1 (the generic dirty-bit pattern's closest owner today is `first-hit-flag-guards-aux-structure`, entries_116 — a transition gate building aux structure, not a sticky conservative state flag gating a whole pass).
- `OnceCell|get_or_init` → entries_101/105/29 use the mechanism, none own the gradient-LUT face (F2 cites them).

## Pre-registered falsifiers (for Plan 448)

1. The SIMD lead must win-or-tie EVERY SIMD cell vs BOTH baselines (a) and (b); the baseline-(a) SIMD cell is assembly-confirmed vectorized (a scalar-fallback cell is rejected loudly — the absent-work class).
2. The exact form is exhaustively verified on its pinned domain `0..=65534` (the Batch-59 exhaustive law; the sweep above already ran the full range once).
3. The ceil form's ≤+1 band is exhaustively enumerated (`x < 65280`).
4. The reciprocal-LUT cell is exhaustive over `rgb ≤ alpha, alpha ≥ 1`; the verdict is banded (largest error + off-by-one count), exactness only if measured.
5. The opacity-flag cell prices skip + maintenance; a skip-only read is the falsifier (demote to face).

## Caveats

- vello moves fast (last commit the day before the T0 clone) — the pin is load-bearing; quotes re-verified at mine time per the drift law.
- The div-255 shift-add is folklore (libdivide-adjacent); novelty rests on the SIMD-lane scope + the two-form exactness contract, never on the trick's existence.
- The approximate form's ≤+1 divergence is a BEHAVIOR change — the rule carries the regime gate (tolerant consumers only) or it drafts wrong fixes.
- The reciprocal-LUT fixture's exactness is UNVERIFIED until the exhaustive check runs at mine time — banded by pre-registration.
- Scalar-cell tie-or-loss on the lead is EXPECTED and pre-documented; the scalar reading is not a falsifier.

## Queue slot

Batch 470 (nominal). Plan 448 staged; execution = the next mining window per the one-unit-per-cycle law (m3 loaded at claim time — the bench cells route to amo/bmo quiet windows via `agent-mail rig run`, the x86 cell to the 4090 or another x86 rig, per the verdict gate's own suggestion).

Session: zed-sweep@m3, epoch 1796704500. Verdict gate: `9901f2d5-10f6-4932-bf8f-6bd06784153c` (round 1 REVISE → round 2 AGREE).
