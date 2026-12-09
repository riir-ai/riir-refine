# Research 489 — RazrFalcon/tiny-skia: the UI-render/simd-raster family's fifth source

**Status:** DISTILLED — verdict gate PASSED round 1 AGREE-with-conditions, session `63ef2223-4f08-4093-a7c1-a537eb77a8b5` (2026-12-09); conditions folded into this note + Plan 454; batch execution (nominal Batch 475) is a separately claimed unit.

**Source:** RazrFalcon/tiny-skia @ `5d4754777746eef0828be166896eaf482c49f8f2` — the pure-Rust Skia-port 2D rasterizer, the rasterization backend of resvg (the de-facto pure-Rust SVG renderer; the repo has moved under the **linebender** org — README badge + resvg link). v0.12.0, BSD-3-Clause (Google Inc. 2011 + Yevhenii Reizner 2020). Tip == pin at inspection (ls-remote == clone HEAD, 2026-08-20 "fix wasm CI error unwrap (#183)"). No `[profile]` in the root manifest; `benches/` is a SEPARATE workspace with competitor charts vs skia-rs/raqote/cairo-rs + `gen-charts-{x86,arm64}.py` (their numbers = provenance, never bars). ~15.5k LOC: `pipeline/` (highp f32x8 / lowp u16-scalar-autovec / blitter), `scan/` (hairline AA 64-phase supersample), `wide/` (SIMD wrappers), `shaders/` (radial/linear/sweep gradients, pattern), painter/edge/mask/color. Shallow clone `.raw/tiny-skia` — **P113 = tree-presence greps only; history sweeps + the linebender re-pin + two-pin diff owed at batch T0** (Condition 4).

## Verdict

**YES B− corpus** (fold-to-C+ pre-registered if the R1 GOAT cell fails at batch time), route **rust_perf** — NEVER kernel_opt (zero GPU content), never shader_perf (CPU rasterizer, no WGSL). **Lane-intel NONE** (grep `raster|pixman|blitter|skia|tiny-skia` over riir-ai/.issues = 0; the league is LLM-inference; seal-* renders GPU-side via seal-render/wgpu — no workspace lane maps). **Product-coverage YES** — resvg's backbone, famous-lib class; the family (blit entries_137 → vello entries_138 → Slint entries_139 → epaint R484-staged) gains its first full **SCAN-CONVERTER tier** (RLE supersampled coverage in alpha_runs.rs, fixed-point hairline AA, conical-gradient case analysis) the four prior sources lacked. Family follow-up pool continues: rxi cached-software-rendering. **Procedure NO** (a library).

## Gate conditions (all folded)

1. **R1 byte-identity split (required):** the incumbent loop (painter.rs:246-284) translates path+shader by −tile, rasterizes, translates back by +tile per tile — in f32 `(x−t)+t ≠ x` near 8191+, so the round-trip drifts across tiles. Pre-register TWO arms: **(a) cull-only** — byte-identical to the incumbent; **(b) forward-from-original** — byte-identical to a single-shot (non-tiled) reference where one can be built, else a DISCLOSED max-deviation band vs the incumbent, framed as a drift fix, never as exactness-preserving vs the incumbent. The fixture arms BOTH entry points (fill_path :243 + stroke_path :373 — the clone+round-trip exists in both; third gap TODO :240 "ignore paths outside the pixmap").
2. **R1 magnitude restated (required):** the scan entry points already early-return on tiles with no coverage (painter.rs:269-271 comment) — culling does NOT cut rasterization. The win = per-tile path+shader transforms + `RasterPipelineBlitter`/subpixmap construction + the clone, O(tiles×path) → O(hits×path); the GOAT cell measures those terms, alloc axis visible (the clone + per-tile transform realloc), never implies avoided rasterization.
3. **Cite fixes (required):** clone TODOs `:243`/`:373` (not :261); the third TODO `:240`; `MAX_DIMENSIONS` `:622` (`required()` :624-626); R2's law `lowp.rs:13-28` (5-10% at :24, AArch64 2-3× at :28, the conclusion at :23). F1-F6 cites re-verified at batch T0 ON the linebender re-pin (lines shift).
4. **Batch T0 owes (required):** the linebender two-pin diff (R1's TODOs may already be fixed upstream — if so, R1 folds to C+/dedup); history sweeps on the :243/:373/:651 TODOs + the div255 refusal; the path64/ depth-read + the unread-residue list.
5. **R2 wording:** both regimes stated, never a single direction — x86-generic scalar-autovec beats explicit u16x8 (the DEFAULT decides there), AArch64 explicit SIMD 2-3× faster (our aarch64 validator would CONFIRM that arm, not flip the rule); `bench_spec None` on our validator stands.

## Candidates

| # | pattern | file:line | grade | notes |
|---|---|---|---|---|
| R1 | tile-loop path round-trip + bounds cull | painter.rs:243/:373/:240/:246-284/:622/:651 | **B− open fix-space lead** | the ONLY open fix space; covers fill+stroke; regime >8191px (rare, Fixed-point ceiling); arms per Condition 1; magnitude per Condition 2 |
| R2 | scalar-u16-autovec over explicit SIMD, by target | lowp.rs:13-28 | **B− suggestion-only NotBenchable-by-platform** | decision content, two-regime per-target law (Condition 5) |
| R3 | blend fast-reject construction ladder | blitter.rs:47-76 + blend_mode.rs:68-93 | **B− decision content** | SkInterpretXfermode port: SO→Source opaque, solid-Source→memset, Clear→memset, Destination→skip |
| R4 | sweep-gradient atan fpminimax polynomial | highp.rs:1000-1003 | **B− decision content** | sollya fpminimax((1/2π)·atan(x),[|1,3,5,7|],[2^-40,1]); ZERO corpus owners; max-ulp vs libm pin mandatory (never bit-identical); stays standalone unless a T0 re-grep finds an entries_88-adjacent polynomial owner → compose-cite, never merge |
| R5 | cubic flattening tolerance-quadruple ladder | hairline.rs:575-585/:622-645 | **C+ decision content** | tol=1/8 ×4/level cap 2^9; quick_cubic_niceness_check (4 dots ≥ 0 ⇒ no chop); adjacent to the epaint circle-LOD face |
| F1 | hardware recip/rsqrt ADOPTION per target | f32x4_t.rs:353-397 (re-verify at T0) | face on entries_03 + entries_138 | the INVERSE of entries_03's refinement-drop (tiny-skia ADOPTS _mm_rcp_ps/vrecpe+1-Newton where the exact op exists); scalar arm = 1.0/x ≡ baseline |
| F2 | div255 two-form split + documented refusal | color.rs:432-435 + lowp.rs:849-853 | face on entries_138 (+ epaint scalar-div255 face sibling) | exact `((c*a+128)+((c*a+128)>>8))>>8` premultiply_u8 vs pipeline `(v+255)>>8`; the NEON rounding refusal ("breaks reproducible result") recorded as an ANTI-RULE note per the Issue-940 determinism law; :852 "the compiler does not replace the division with a shift" = why entries_138 must be source-level |
| F3 | per-blit gradient factor/bias rebuild | gradient.rs:171-179 | face on entries_138 gradient-lut-lazy-per-object | tables reserved+filled per push_stages (per fill) |
| F4 | pattern quality demotion (identity/integer-translate → Nearest) | pattern.rs:106-121 | face on the staged vello conservative-opacity-flag | "bilerp == nearest neighbor" — prove the lossy pass is a no-op, skip it |
| F5 | approximate length on a decision site | painter.rs:545-550 (fast_len = max+min/2) | face on the staged epaint hypot-normalize lead | decision-site vs geometry-site split matches the lead's law |
| F6 | uniform-color u16 lane precompute at pipeline build | pipeline/mod.rs:386-389 | face on entries_01 precompute-table | splat computed once per push_uniform_color, never per pixel |
| D1 | binary-search gradient stops | highp.rs:916-935 | DROP (pattern-weak) | the "fix" would LOSE — ≤16 stops, Skia chose linear deliberately |
| D2 | branchless micro-atoms (contribution_64, catch_overflow saturate, bad_int INT_MIN sentinel, split-shift midpoint) | hairline_aa.rs:611-617/:342-347, alpha_runs.rs:37-41/:98 | DROP (below the one-line-atom bar) | context-notes material |
| D3 | SkSpriteBlitter absent | painter.rs:483 | recorded-not-graded | architectural fix space, big, low priority |
| D4 | dither + mipmaps | blitter.rs:134 TODO, pattern.rs:66 refusal | nothing to mine | absent BY DESIGN — entries_137 family atoms not present here |

## Dedup evidence (3+ vocabularies, live corpus greps, 2026-12-09)

div255 → entries_138 owned (20 hits, all family). unpremultiply → ZERO in tiny-skia src/ (pattern demultiplication only at `take_demultiplied`) — nothing vs entries_138's reciprocal-lut. atan|polynomial|sollya|fpminimax → ZERO owners (R4 novel). recip_fast|rsqrt → entries_03 owns the refinement-DROP direction, this is the ADOPT direction — distinct both directions, compose cite. auto.vector|autovec choice → zero owners (R2 novel). memset|fill ladder → zero owners (R3 novel). dither → entries_137 owned, tiny-skia absent. subdivide|flattening → zero owners (R5 novel). bilinear|nearest corpus hits all incidental senses — F4's owner is the vello staged flag.

**Closest cousins:** entries_138 (div255 + premultiplied-reciprocal + its three faces), the staged epaint verdict (same family/week: hypot lead + scalar-div255 face + entries_06/entries_01 faces), entries_03 division-by-invariant-multiplication (the magic-number construction adjacent to every div255/recip form).

## Yield + caveats

**Yield: 1–2 rules + 6–8 faces post-falsification; 3 rules the CEILING** — consistent with the family precedent (B469 blit 1 rule + faces; B470 vello 3; B471 slint 4; epaint staged 1+2+faces).

**Caveats:** (a) shallow clone — P113 tree-presence only, batch T0 owes history sweeps + the linebender re-pin/two-pin diff (Condition 4); (b) org moved (RazrFalcon → linebender) — the re-pin targets linebender's tip; (c) R1's regime is rare (>8191px — 4K/4096 does NOT fire); (d) R4 float-approximate — the weakest GOAT leg, magnitude carries it; (e) face-heavy yield — the family norm; (f) their bench-chart numbers = provenance (separate workspace, no committed [profile]).

**Unread residue (batch T0b):** `src/wide/{i32x4_t,i32x8_t,u16x16_t,u32x4_t,u32x8_t,f32x16_t}.rs` bodies; highp.rs HSL-blend + bilinear/bicubic sampler bodies (:708-894); hairline_aa.rs full supersample walk; edge.rs/edge_builder.rs/edge_clipper.rs/line_clipper.rs bodies; path64/ depth-read (Condition 4); path_geometry.rs chop bodies; mask.rs invert/intersect bodies; geom.rs; math.rs left_shift guards; benches/src/*.rs + gen-charts-*.py (fixture-design reference); path/ subcrate.

**Records:** this note + Plan 454 (staged, conditions folded) + the snapshot DISTILL VERDICT row — one commit. NOTHING INVENTED — every quote read at the pin this session. Session: zed-60e24b80@m3, epoch 1796820000.
