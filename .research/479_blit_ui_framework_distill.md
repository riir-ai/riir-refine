# Research 479 — blit (nicoburniske/blit) — UI-framework mining verdict: YES B− (rust_perf), 1 rule + 1 rider face yield

**Status:** RECORD — batch LANDED 2026-12-08 (Batch 469, entries_137, rust_perf 558 → 559: fixed-point-increment-gradient-fill [layout BENCHABLE — ParetoDominant 4/0/0 TWO-RUN stable, 2.85-4.20× at 1024/4096/16384/65536 pixels, allocs 0→0, the pre-registered win-or-tie falsifier held; the fixture contract EXACT vs an independent integer reference + the f32 arm’s ≤ 1 LSB band in the header; the en-route harness record: the absent-work fold + the clone-diluted axis both caught by the cell] + the box-blur sliding-ring-stack RIDER FACE on entries_01 prefix-sum-2d [compose-not-merge adjudicated: the streaming pole, never a rule]; fixtures b469_perf 5/5 standalone debug AND -O; PROVENANCE AC Power powermode-2 load 2.86-8.03 disclosed — the batch record rides entries_137’s header + Plan 446). The adoption GOAT-candidate track is seal-side — mmorpg-remake Research 003 / sprint#376 — and does not gate this corpus batch

**Provenance:** `nicoburniske/blit` @ `ac403cfde73fbcfedb279151d74ebdbdcedb7b9b` (shallow clone at `riir-ai/.raw/blit`, READ-ONLY, MIT, created 2026-07-20, last push 2026-12-04 — clone REMOVED at filing 2026-12-07; every quote re-checked at the pin; RE-CLONE + RE-PIN at the batch T0 — 0.1.0 single-maintainer repo, the pin is load-bearing, quotes re-verified at mine time). Article: pasttheboonies.com/jots/blit/ (2026-12-01). User ask 2026-12-07: dual research+distill on blit as a game-GUI GOAT candidate. Verdict gate: request_verdict session `1a0ce2bb-761c-46bb-b7b6-077cc691c338` — round 1 REVISE (five items), round 2 AGREE, round 3 closing confirmation. Inspection date: 2026-12-07 (m3).

## What the source is

A young `no_std`-core Rust UI framework (13-crate workspace: blit core, executor, gui + widget/cpu/gpu/text-parley, tui, util, widget, profile, desktop). Module-level grading applied: the CPU renderer (`gui/cpu/src/pixel.rs`, 1293 lines + 2213 test lines) is COMPLETE and mineable; the repo overall is experimental.

## Verdict

**YES B− corpus** — route `rust_perf` (NOT kernel_opt: CPU SIMD, no GPU kernels; NOT shader_perf: the WGSL is clean/thin — 393-line shader.wgsl + clip + present, well-written instanced rect/image/gradient UI shaders, no fix patterns to mine). No league-lane mapping (the league is inference-perf; blit is UI-render). Product-coverage: the corpus has NO UI-render/wgpu/simd-raster family — blit SEEDS it (family priority set by this gap).

**Yield: 1 rule + 1 rider face** after ~50% coordinator falsification (corrected at verdict round 1 — the original "1-2 rules" miscounted the box-blur candidate, which has a family owner; see dedup below).

## Dedup-gate evidence (grep over src/domains/rust_perf/corpus/ live at the verdict, 2026-12-07; verdict round 1 corrected the vocabulary — recorded as the lesson)

First-pass vocabulary `gradient|box.blur|sliding.window|dither|scanline|damage|display.list|frame.arena|bump|track_caller` read "zero owners" — WRONG for the window-sum family: the family's own names are the ones below. Corrected dedup record, every term with its disposition:

- `prefix-sum` → **OWNED**: `entries_01.rs:441` rule_id `prefix-sum-2d` — the 2D-window-sum family owner, carrying the Batch 316 box-filter area-average RIDER (pbakaus/impeccable @ `02523aec`). The rider target for candidate 2.
- `integral` → same entry's integral-image vocabulary (build once, 4 corner lookups).
- `box-filter` → the Batch 316 rider ON prefix-sum-2d (the family's existing box-filter face).
- `fixed-point` → kernel_opt `fixed-point-parity-needs-reference-rounding` (`entries_gpu_32.rs:45`, ivanfioravanti/ds4-metal @ `ffd85d42`, Batch 125) — the exactness family's reference-rounding law; the tolerance-plan citation for candidate 1.
- `gradient` / `dither` / `scanline` / `damage.region` / `display.list` → zero owners (first-pass hits were unrelated mechanisms: entries_09 sliding-window = attention-mask cache-the-invariant; entries_03/06 bump = counter bump; entries_78 damaged = file integrity).
- Adjacent families named for the drops: the capability-tier/dispatch family (dispatch! macro dedup risk), branch-hint/cold-fn (thermite precedent graded C), `dense-id-domain-hashmap-to-slot-array` (FACE target for the SoA-tree candidate).

## Ranked candidates

| pattern | source (at the pin) | grade | notes |
|---|---|---|---|
| `fixed-point-increment-gradient-fill` | gui/cpu/src/pixel.rs — the 12.20 fixed-point opaque RGB ramp with the four-pixel rounding pattern + the gradient dispatch arms | **B — BENCHABLE GOAT lead** | per-pixel float lerp+round → fixed-point channel increments + a chunked rounding pattern; exact integer math (bit-deterministic). FIXTURE CONTRACT (round-1 item 2, citing `fixed-point-parity-needs-reference-rounding`'s reference-rounding approach): the fixture re-implements the ramp's documented rule as an INTEGER reference and the fast arm gates EXACT against it; the float-lerp slow arm carries the ≤ 1 LSB divergence note IN THE FIXTURE HEADER (so the validator's arm-equivalence check reads honestly — the slow-vs-fast equivalence is the ≤ 1 LSB band, never a false exact claim). Magnitude: mul+shift per channel vs 4-6 float ops per pixel per channel. Regime: horizontal/linear gradient fills (UI-common). UPSTREAM: present at the pin — blit's own landed implementation, decision content, never a PR lead |
| rolling-sum-windowed-mean | pixel.rs box blur — `pass::<_, N, true/false>` sliding stack (i32x8 running sums) | **RIDER FACE on `prefix-sum-2d`** (round-1 item 1 — NOT a standalone rule) | mechanism diff, one read: the corpus rider's form is an INTEGRAL TABLE (build once, corner lookups, wins when MANY window sums cover ONE image, anti-regime = a one-off small shrink); blit's is a 1D STREAMING RUNNING SUM (add entering / subtract leaving, no table, separable passes, small radius). Same window-sum family, different technique + regime → rider face; a separate rule survives ONLY if it beats the rider at mine time (compose-not-merge gate) |
| damage-region-repaint | gui/cpu render.rs — DisplayList + `Compare` + Region | suggestion-only, caching-family seed | architectural fix-space (rxi "Cached Software Rendering" prior art); two-regime decision content: static UI → damage wins; full-frame animation → culling overhead loses |
| DROPS | dispatch! runtime-dispatch macro (dedup risk vs the capability-tier family); `#[cold]` out-of-line rare path (branch-hint adjacent); SoA slot-array tree walk (FACE on `dense-id-domain-hashmap-to-slot-array`, not a rule); **shader_perf NONE**; **kernel_opt NONE** (CPU only) | — | — |

**GOAT lead check (candidate 1):** benchable on the rust_perf Pareto validator (time axis; alloc axis neutral) ✓ · exact semantics achievable with the pre-stated contract ✓ · magnitude story (per-pixel float rounding vs integer increments) ✓ · deterministic ✓.

## Product-coverage axis

The corpus's first UI-render/simd-raster family seed. **Follow-up source pool (accumulation clause — pool sources read before the batch window fold into the same batch):** vello_cpu (Linebender, SIMD CPU raster), Slint SoftwareRenderer (MCU), egui epaint, rxi "Cached Software Rendering" post (rxi.github.io), tiny-skia; ecosystem angle: fearless_simd (Linebender) usage patterns.

## Lane-intel axis

No numeric league-lane mapping — recorded as a cross-artifact pointer instead: the game-GUI lane follow-up (adoption GOAT candidate) is OWNED by seal-side sprint#376 + mmorpg-remake Research 003, filed the same day, independent of this batch.

## Honest caveats

- 0.1.0 experimental single-maintainer repo — re-clone + re-pin + quote re-verification at the batch T0.
- Fixtures MUST be original Rust reproductions (MIT hygiene — never paste blit source into buggy_code/fixed_code).
- blit's renderer depends on fearless_simd — OUR fixtures use std SIMD spellings (chunks_exact + manual lanes) or the corpus's existing simd vocabulary, never the dep.
- The WGPU/terminal/widget modules were NOT mined this verdict (architectural; the batch T0 may sweep them for the family).

## Queue slot

Plan 446 (`riir-refine/.plans/446_blit_mining_batch.md`), nominal Batch 467 — staged, plan-first; execution waits for the Plan-445 lanes to release (live-state verified 2026-12-07: Plan-445 Batch 4 claim active by zed-m3-riir-refine-idle@m3). Queue line + this note + Plan 446 = one commit (2026-12-07).
