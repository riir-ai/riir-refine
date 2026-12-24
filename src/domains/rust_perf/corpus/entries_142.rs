//! Batch 475 — the `RazrFalcon`/linebender tiny-skia `rust_perf` transcription
//! (Plan 454 / Research 489; the UI-render/simd-raster family's FIFTH source
//! and its FIRST SCAN-CONVERTER tier). FIVE rules, `entries_142`, all from ONE
//! source — plus R6, the Batch-476 follow-up (Plan 455) landing the T0b
//! staged finding `approx_powf` in this same file:
//!
//! github.com/tiny-skia/tiny-skia (`RazrFalcon` org → **linebender** org) @ pin
//! `5d4754777746eef0828be166896eaf482c49f8f2` (v0.12.0, BSD-3-Clause — Google
//! Inc. 2011 + Yevhenii Reizner 2020; the pure-Rust Skia-port 2D rasterizer,
//! the rasterization backbone of resvg). T0 (2026-12-09, this lane): the org
//! moved `RazrFalcon` → linebender as a GITHUB TRANSFER — both URLs serve the
//! same history, the `RazrFalcon` URL 301-redirects to linebender/tiny-skia,
//! and the **linebender tip == the verdict pin byte-exactly** (`5d475477`
//! "fix wasm CI error unwrap (#183)"): the two-pin diff is EMPTY, the
//! pre-registered R1 fold-to-C+ branch does NOT fire, and every cite
//! re-verifies AT THE PIN (F3/F4 paths corrected to `shaders/`; R2's doc
//! lines :26/:27/:31 vs the verdict's :23/:24/:28 — the content byte-exact).
//! Full history available (unshallow re-clone `.raw/tiny-skia`): the
//! history sweeps are CLEAN — the tiler clone TODOs (:243/:373/:422), the
//! tile-iteration TODO (:651) and the rect TODOs (:192/:194) all born in ONE
//! commit `3024856` "Support rendering on pixmaps larger than 8191x8191
//! pixels" (2021-08-25) and NEVER touched since (single-commit `-S` hits);
//! the :240 ignore-paths TODO text moved through `94f95e2` (Mask rewrite) +
//! `ee69689` (memset optimization); the div255 NEON refusal born `82a517b`
//! "Use `AArch64` Neon SIMD for u16x16" (2022-08-27), never touched. The
//! path64/ depth-read: 850 LOC of f64 `SkPathOpsTypes` machinery used by
//! exactly ONE call site (`cubic_dchop_at_intercept`, `path_geometry.rs:249`)
//! — depth recorded, nothing to mine.
//!
//! R1 `tile-loop-path-round-trip-bounds-cull` (complexity — THE BENCHABLE
//! LEAD): the >8191px tile loop clones the path once, then per tile
//! translates path+shader by −tile, rasterizes, translates BACK by +tile —
//! in f32 `(x−t)+t ≠ x` near 8191+, so the round-trip drifts across tiles;
//! every tile pays 2×O(path) transforms + O(path) bounds reads +
//! edge-building + blitter/subpixmap construction whether or not the path
//! touches it (the scan entries early-return on no-coverage tiles — the work
//! is spent and discarded). Fix: cull per tile against the CONSERVATIVE
//! bounds (O(1) — an axis-aligned bounds translate is exact) + transform
//! forward FROM THE ORIGINAL on hit tiles only (no back-translate). TWO
//! arms per the gate Condition 1: (a) cull-only — byte-identical to the
//! incumbent; (b) cull + forward-from-original — the drift fix, a
//! DISCLOSED max-deviation band vs the incumbent (no single-shot reference
//! exists in the tiling regime — the Fixed-point ceiling IS why the tiler
//! exists, `MAX_DIMENSIONS = 8191` painter.rs:622).
//!
//! R2 `scalar-u16-lanes-autovec-over-explicit-simd-by-target` (simd —
//! suggestion-only NotBenchable-by-platform): the lowp pipeline's
//! scalar-u16x16-by-default law, BOTH regimes in-rule (gate Condition 5).
//!
//! R3 `blend-fast-reject-construction-ladder` (complexity — decision
//! content): the `SkInterpretXfermode` port at `RasterPipelineBlitter::new`.
//!
//! R4 `sweep-gradient-atan-fpminimax-polynomial` (arithmetic — decision
//! content): the sollya fpminimax atan polynomial + octant completion,
//! max-ulp band vs libm pinned by the fixture (never bit-identical).
//!
//! R5 `cubic-flattening-tolerance-quadruple-ladder` (complexity — decision
//! content): `compute_cubic_segments`' tol=1/8 ×4-per-level ladder capped at
//! 2^9 + `quick_cubic_niceness_check`'s zero-chop fast accept.
//!
//! R6 `powf-log2-exp2-mantissa-bit-hack-band-gated` (arithmetic — suggestion-
//! only NotBenchable-by-model, LANDED by Batch 476 / Plan 455 as the T0b
//! staged finding's conversion): the machinedlearnings log2/exp2 mantissa
//! bit-hack powf (math.rs:30-56, the Skia cite in-source at :31), consumed
//! by the sRGB gamma conversions (color.rs:484-515) and shipped a SECOND
//! time vectorized (wide/f32x8_t.rs:251-282 `f32x8::powf`, the per-pixel
//! gamma stages highp.rs:1163-1222 — and lowp's gamma slots are `null_fn`
//! with `is_lowp_compatible` forcing highp, pipeline/mod.rs:409-414, so
//! gamma fills ALWAYS run the f32x8 tier). The corners the two ports
//! re-derived differently (scalar `f32::round` half-away vs every vector
//! round path nearest-even — admitted in-code wide/f32x8_t.rs:195-198;
//! u32-vs-i32 exponent bitcast off-domain) are measured by the fixture,
//! never assumed; the band vs the f64 oracle is pinned per consumer
//! sub-domain as one-way ceilings; the u8-grid leg proves the band fits
//! inside one quantization code on the consumer's real input (0..=255).
//!
//! THE T0b STAGED FINDING (recorded 2026-12-09 by the Batch-475 lane, never
//! forced — the Batch-421 precedent): `math.rs` carries `approx_powf`
//! (math.rs:30-56) — the Skia-cited machinedlearnings fast log2/exp2
//! bit-hack powf, consumed by the sRGB gamma conversions (color.rs:484-515).
//! ZERO corpus owners of the fast-log/exp bit-hack family (greps at landing
//! HEAD). STAGED for a follow-up batch (the family pool row), not authored
//! in B475 — the verdict gate approved R1–R5 + the face stack; a sixth rule
//! expanded the approved scope. CONVERTED: Batch 476 / Plan 455 landed it as
//! R6 above (claim `12b28b89c`, verdict gate r1 AGREE session `85f18d91`).
//! Also staged: F5's second in-source instance (`cheap_distance`,
//! edge.rs:521 — the approximate-length decision site beside `fast_len`)
//! — DISCHARGED Batch 495 (Plan 450 landed): the decision-site face rode
//! the epaint hypot lead's landing (see `entries_153` R1 + the
//! `entries_01/142` cross-record below; the edge.rs:521 second instance
//! recorded in the landed face's note).
//!
//! DROPS (recorded, never landed): D1 binary-search gradient stops (the fix
//! would LOSE — ≤16 stops, Skia chose linear deliberately; rides R4's
//! notes as the anti-regime); D2 branchless micro-atoms (`contribution_64`
//! `alpha_mul`, `bad_int` `INT_MIN` sentinel, split-shift midpoint — below the
//! one-line-atom bar); D3 `SkSpriteBlitter` absent (painter.rs:483 —
//! architectural fix space, big, low priority); D4 dither + mipmaps
//! (blitter.rs:134 TODO + pattern.rs:66 refusal — absent BY DESIGN, the
//! `entries_137` family atoms not present here).
//!
//! FACES (count-neutral, on their OWNERS in their own files): F1 the
//! hardware recip/rsqrt per-target ADOPTION face on `entries_03` · F2 the
//! div255 two-form + NEON-refusal ANTI-RULE face on `entries_138` · F3 the
//! per-blit gradient factor/bias rebuild face on `entries_138` · F4 the
//! pattern quality demotion face on `entries_138`'s conservative-flag rule ·
//! F6 the uniform-color u16 splat precompute face on `entries_01`. F5
//! (`fast_len` approximate length on a decision site) was the PENDING
//! face — its host (plan 450's hypot-normalize lead) LANDED as
//! `entries_153` R1 (Batch 495): the decision-site instance is recorded in
//! `entries_153`'s R1 notes + the pending note above is discharged.
//!
//! NOTHING INVENTED — every quote read at the clone at the pin `5d475477`
//! by this lane (T0 duty, 2026-12-09). Plan 454 / Research 489. Batch 475.
//! Session: zed-60e24b80@m3 (continuation), epoch 1796820000.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b475_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the tile-loop round-trip + bounds cull (the BENCHABLE
        // lead). ─────────────────────────────────────────────────────────
        PerfRule {
            rule_id: "tile-loop-path-round-trip-bounds-cull".to_string(),
            name: "a tiled raster loop that CLONES a path once and then per tile translates it by −tile, renders, and translates BACK by +tile — every tile paying 2×O(path) transforms + O(path) bounds reads + edge-building + blitter/subpixmap construction whether or not the path touches it, and the f32 round-trip `(x−t)+t` drifting near 8191+ so the path degrades tile over tile → cull each tile FIRST against the path's CONSERVATIVE bounds (O(1): an axis-aligned bounds translate is exact — new_bounds = old_bounds + t, never a per-point rescan), and on hit tiles transform FORWARD FROM AN IMMUTABLE ORIGINAL (no back-translate, no accumulated round-trip drift); the cull must use the same conservative rounding the scan uses (a tight rounded rect skips AA-fringe-only tiles and loses coverage), and a skipped no-coverage tile is byte-identical to the incumbent's early-return — the win is the per-tile transform/clone/construction overhead O(tiles×path) → O(hits×path), NEVER avoided rasterization".to_string(),
            category: "complexity".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (tiny-skia painter.rs fill_path, transcribed as a
// neutral model): when the pixmap exceeds 8191 px the DrawTiler splits it
// into <=8191 tiles; the loop clones the path ONCE, then per tile:
//   translate the whole path by -tile (f32, a fresh allocation),
//   re-scan the translated bounds (O(path)),
//   "rasterize" (the scan early-returns when the tile has no coverage —
//    but the transform + bounds + edge-build work is already spent),
//   translate BACK by +tile (f32, another fresh allocation).
// The round-trip restores the path for the next tile, but in f32
// (x - t) + t != x near 8191+, so the coordinates drift tile over tile —
// a path crossing many tiles accumulates sub-pixel error that shows up
// as tile-dependent AA artifacts. And every no-coverage tile pays the
// full per-tile overhead for nothing.
#[derive(Clone)]
pub struct Path {
    pub pts: Vec<(f32, f32)>,
}

impl Path {
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        // O(path) scan on every call — no cache in the model, like the source.
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &self.pts {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
        (minx, miny, maxx, maxy)
    }

    // f32 translate: a fresh Vec every call (the per-tile allocation).
    pub fn translated(&self, tx: f32, ty: f32) -> Path {
        Path {
            pts: self.pts.iter().map(|&(x, y)| (x + tx, y + ty)).collect(),
        }
    }
}

pub struct Tile {
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
}

/// The incumbent loop: EVERY tile translates + re-scans + "rasterizes".
/// `rasterize` models the scan's coverage gate — it early-returns on a
/// no-coverage tile exactly like the source's edge builder, AFTER the
/// per-tile transform and bounds work are spent.
pub fn fill_tiled_incumbent(path: &Path, tiles: &[Tile], out: &mut u64) {
    let mut work = path.clone();
    for tile in tiles {
        // translate BACK from the previous tile first (the round-trip).
        work = work.translated(tile.ox, tile.oy);
        // translate forward by -tile (a fresh alloc per tile).
        let local = work.translated(-tile.ox, -tile.oy);
        let (bx, by, bx2, by2) = local.bounds();
        // the "scan": only a tile the (translated) bounds overlap does work.
        if bx2 >= tile.ox && bx <= tile.ox + tile.w && by2 >= tile.oy && by <= tile.oy + tile.h {
            // rasterize: fold every point (models the edge build + blit).
            for &(x, y) in &local.pts {
                *out = out.wrapping_add((x as i64 as u64) ^ (y as i64 as u64));
            }
        }
        // the model's round-trip back happens at the NEXT tile's head
        // (the incumbent's translate-back, folded into one hop here).
    }
}"#.to_string(),
            fixed_code: r"// THE FIX (two arms, both pre-registered):
//  (a) CULL-ONLY — byte-identical to the incumbent: skip tiles whose
//      CONSERVATIVE bounds do not intersect the tile before paying the
//      transform; the skipped tiles are exactly the ones whose scan run
//      would early-return, so the output pixels are unchanged.
//  (b) CULL + FORWARD-FROM-ORIGINAL — the drift fix: translate each HIT
//      tile directly from the immutable original (one transform per hit,
//      no back-translate), so the coordinates never accumulate
//      round-trip error. The pixel output vs the incumbent is a
//      DISCLOSED max-deviation band (measured in the fixture), framed
//      as a drift fix — never claimed as exactness-preserving.
//
// The cull key: an axis-aligned bounds translate is EXACT in f32
// (new_bounds = old_bounds + t per edge), so the conservative bounds of
// the translated path are derivable in O(1) from the original bounds —
// the O(path) re-scan per tile disappears too.
#[derive(Clone)]
pub struct Path {
    pub pts: Vec<(f32, f32)>,
    bounds: (f32, f32, f32, f32), // the ORIGINAL's conservative bounds
}

impl Path {
    pub fn new(pts: Vec<(f32, f32)>) -> Path {
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in &pts {
            minx = minx.min(x);
            miny = miny.min(y);
            maxx = maxx.max(x);
            maxy = maxy.max(y);
        }
        Path { pts, bounds: (minx, miny, maxx, maxy) }
    }
}

pub struct Tile {
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
}

pub fn fill_tiled_fixed(path: &Path, tiles: &[Tile], out: &mut u64) {
    let (minx, miny, maxx, maxy) = path.bounds;
    for tile in tiles {
        // O(1) conservative bounds of the TRANSLATED path (exact per edge).
        let (bx, by, bx2, by2) = (minx - tile.ox, miny - tile.oy, maxx - tile.ox, maxy - tile.oy);
        // the cull: conservative overlap test in the tile's local frame.
        let hit = bx2 >= 0.0 && bx <= tile.w && by2 >= 0.0 && by <= tile.h;
        if !hit {
            continue; // byte-identical skip: the scan would have returned early
        }
        // forward-from-original: ONE transform per hit tile, no round-trip.
        for &(x, y) in &path.pts {
            let (lx, ly) = (x - tile.ox, y - tile.oy);
            *out = out.wrapping_add((lx as i64 as u64) ^ (ly as i64 as u64));
        }
    }
}".to_string(),
            context_notes: Some("C+ DECISION CONTENT, NotBenchable-class (the fold demoted the modeled bench) — THE PRE-REGISTERED FOLD FIRED (the R1 GOAT cell, plan 454 T4, m3 --release, load 6.8-48 declining window, 2026-12-09): the REAL-library A/B (tiny-skia 5d475477 vs the same tree with painter.rs's fill_path tile loop patched — the conservative-bounds cull + forward-from-original per hit tile incl. the shader transform from the original) measured TIE at THREE geometries with PIXEL-IDENTICAL outputs every run (pixsum-equal: 9-tile 24576²/200k-pt confined, 64-tile 65528²/300-pt sparse diagonal, 4-tile 16384²/50k): ratios 1.00x/0.98x/1.00x (min-of-two interleaved; the cell posture: --release, m3, box-state recorded in .benchmarks/454_r1_goat_cell.md, bench_preflight-class box state disclosed) — the falsifier 'the cull never loses' HELD (no clean loss; the sub-1.0 reads were load noise, the paired re-run tied), but NO win above the ±4% noise floor at ANY practical geometry, so the pre-registered fold-to-C+ fired and the modeled bench_spec was RETRACTED (the modeled 4.5x was the ISOLATED-overhead-axis artifact — the harness priced transforms+allocs while the real fill's raster dominates by design). THE MEASURED STRUCTURE (the cell's probe, the record of this fold): the empty-tile overhead the cull removes is 0.5 ms/tile at 200k points (8 empty tiles = 4.1 ms of a 36.4 ms fill, 11%) and ~3 µs/tile at 300 points (0.03%) — the hit tile's edge build+sort (N·log N) + row-span walk dominates every practical fill, exactly the gate Condition 2 framing ('culling does NOT cut rasterization') made quantitative; the win share = E·c₁·N / (H·(c₂·N·log N + c₃·rows) + E·c₁·N) is bounded ~3-11% and shrinks as the path grows. THE VALUE THAT REMAINS (why the rule still lands, not a drop): (1) the DRIFT FIX is a correctness property — the incumbent's f32 round-trip (x−t)+t ≠ x near 8191 accumulates per tile (measured non-zero in the fixture on the planted band; the forward-from-original arm is zero-drift by construction), and a path crossing many tiles renders with tile-dependent AA artifacts; (2) the cull is byte-identical (the skipped tiles are exactly the scan's early-return tiles — proven at the model AND at the real library, pixsum-equal at three geometries); (3) the empty-tile work IS removed (the instrumentation counted 8 culled / 1 rastered per fill) — a real if sub-noise saving that scales with tile count. REGIME/ANTI-REGIMES unchanged. SOURCES/cites/history/T0 unchanged (below). UPSTREAM: the TODOs remain upstream's own open fix space — an outbound PR would carry the drift fix + cull as a CORRECTNESS change (their TODO :240/:651 name the gap), not a perf claim; the pr skill gates it. Fixture: b475_perf_fixtures.rs f475_r1a-r1d (the cull-only byte-identity, the drift measurement + the disclosed band, both entry points, the conservative-bounds tamper) + the GOAT-cell record here (the cell numbers above). Plan 454 / Research 489. Batch 475. ORIGINAL GATE RECORD (superseded grades noted): GATE (Plan 454 verdict session 63ef2223-4f08-4093-a7c1-a537eb77a8b5, round 1 AGREE with 5 conditions, ALL folded). T0 EXECUTED 2026-12-09 by this lane: the org moved RazrFalcon → linebender as a GITHUB TRANSFER (301 redirect, history preserved) — the linebender tip == the verdict pin byte-exactly (5d475477 'fix wasm CI error unwrap (#183)'), the two-pin diff EMPTY, the pre-registered fold-to-C+ branch on UPSTREAM FIXES does NOT fire (no upstream commits since the pin); full-history sweeps CLEAN: the tiler clone TODOs :243/:373/:422 + the tile-iteration TODO :651 born in ONE commit 3024856 'Support rendering on pixmaps larger than 8191x8191 pixels' (2021-08-25), NEVER touched since (single-commit -S hits); the :240 ignore-paths TODO through 94f95e2 + ee69689; the div255 NEON refusal born 82a517b (2022-08-27). THE LAW, verbatim at the pin: painter.rs:240 'TODO: ignore paths outside the pixmap' (the third gap); :243 (fill) + :373 (stroke) 'let mut path = path.clone(); // TODO: avoid cloning'; the loop :246-284 — per tile a translate→render→translate-back pair over path+shader, TWO O(path) transforms + two shader transforms per tile, plus the O(path) bounds read inside scan::path::fill_path (conservative_round_to_int(&path.bounds()), scan/path.rs:30) and the edge build; :651 'TODO: iterate only over tiles that actually affected by the shape' (INSIDE DrawTiler::next — the tiler is shape-agnostic, the cull belongs at the painter); :422 'TODO: avoid clone' (the stroke path's non-tiler transform arm); :622 'const MAX_DIMENSIONS: u32 = 8192 - 1' + required() :624-626. THE REGIME: pixmaps wider or taller than 8191 px (DrawTiler::required) — 4K/4096 does NOT fire, 8K+ does; the Fixed-point ceiling (8191 << 2 supersample == 32768) is WHY the tiler exists, so NO single-shot reference exists in the regime. THE TWO ARMS (gate Condition 1, both pre-registered): (a) cull-only — byte-identical to the incumbent (the skipped tiles are exactly the ones whose scan run early-returns on no coverage — scan/path.rs:30/:112/:122) with the disclosed divergence: the incumbent ABORTS the whole draw on a mid-loop transform failure ('None => return' at :250/:282) while the cull arm never transforms a skipped tile — strictly more drawn, disclosed, pathological-only; (b) cull + forward-from-original — the drift fix. THE CONSERVATIVE-BOUNDS REQUIREMENT: the cull must use the same conservative rounding the scan uses (conservative_round_to_int, the CONSERVATIVE_ROUND_BIAS 0.5 + 1.5/fdot6::ONE slop) — a tight rounded rect skips tiles whose only coverage is the AA fringe and loses pixels; the fixture's tamper arm proves it. REGIME: any tiled raster/scanline loop over a shape-agnostic tile grid (large-canvas rasterizers, tiled compositors, batched blitters). ANTI-REGIMES: small pixmaps (the tiler never arms — DrawTiler::required false below 8192); paths covering every tile (no cull win, the forward-from-original half still wins the drift); fixed-point or integer-coordinate pipelines (no f32 round-trip to fix — the cull half stands). DEDUP (live greps at landing HEAD 2026-12-09, 3+ vocabularies): 'cull|bounds.*tile|tile.*bounds' — kernel_opt grid/tile family owns GPU TILE-GEOMETRY dispatch (gpu_14 chunk tier, gpu_166 whole-tile hoist — kernel launch geometry, not a host raster loop's shape-agnostic tile iteration); 'round.trip|translate back' ZERO owners; 'conservative.*bounds|bounds.*cull' ZERO owners (the edge-clipper quick_reject is the source's own clip-side cousin, inside the same source); entries_29's SWAR skip owns CLASS-PURITY RUN SKIP over bytes — different unit; 'clone.*path|path.*clone' ZERO owners. Fixture + cell: b475_perf_fixtures.rs f475_r1a-r1d; the GOAT cell (the patched-tree A/B) recorded here + in .benchmarks/454_r1_goat_cell.md (the cell numbers + the probe structure). Plan 454 / Research 489. Batch 475.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the scalar-u16 autovec-by-target law. ──────────────────
        PerfRule {
            rule_id: "scalar-u16-lanes-autovec-over-explicit-simd-by-target".to_string(),
            name: "a u16-lane pixel pipeline choosing its execution tier BY TARGET, not by taste: on generic x86 use SCALAR u16 lanes and rely on rustc/LLVM auto-vectorization (explicit hand-SIMD u16x8 measured SLOWER than the scalar form — no native u16 divide exists so explicit lanes force load/store-heavy scalar-inside-SIMD code the compiler does worse), while on AArch64/NEON use EXPLICIT SIMD (measured 2–3× FASTER there) — both regimes stated, never one direction; the decision is per-target measured, not a global style rule, and the fallback tier must exist so a target without either win keeps the scalar form".to_string(),
            category: "simd".to_string(),
            buggy_code: r"// NAIVE: one explicit-SIMD spelling for every target — the u16 lanes
// are hand-unrolled into a fixed-width vector type with per-target
// intrinsics, so a target where the explicit form loses (generic x86:
// no native u16 SIMD divide, the lanes degenerate to scalar-inside-SIMD
// with extra load/store) pays the worse tier everywhere.
pub fn blend_row_explicit_everywhere(dst: &mut [u16], src: &[u16], alpha: u16) {
    // the explicit-lane shape (a stand-in for the hand-written SIMD body):
    // 16 lanes processed through widened arithmetic per group.
    let mut i = 0;
    while i + 16 <= dst.len() {
        for j in 0..16 {
            // widened u32 math + narrow per lane — the explicit tier's cost
            // shape: the widen/narrow ladder the scalar form never pays.
            let d = dst[i + j] as u32;
            let s = src[i + j] as u32;
            dst[i + j] = ((d * (255 - alpha as u32) + s * alpha as u32) / 255) as u16;
        }
        i += 16;
    }
    while i < dst.len() {
        let d = dst[i] as u32;
        let s = src[i] as u32;
        dst[i] = ((d * (255 - alpha as u32) + s * alpha as u32) / 255) as u16;
        i += 1;
    }
}".to_string(),
            fixed_code: r#"// THE LAW: the tier is a per-TARGET decision with BOTH regimes stated.
// Generic x86: the SCALAR loop — rustc/LLVM auto-vectorizes it, and the
// explicit u16x8 form measured SLOWER there (no native u16 divide: the
// explicit lanes run scalar math inside SIMD with extra load/store).
// AArch64/NEON: the EXPLICIT form measured 2-3x FASTER. The dispatch is
// compile-time by target; the scalar form is also the fallback tier for
// a target with neither win.
pub fn blend_row_by_target(dst: &mut [u16], src: &[u16], alpha: u16) {
    #[cfg(target_arch = "aarch64")]
    {
        // the explicit-SIMD regime (2-3x faster, measured in-source) —
        // modeled here as the widened loop; the real lane body is the
        // source's u16x16_t wrappers.
        blend_row_explicit(dst, src, alpha);
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        // the scalar-autovec regime (5-10% behind Skia generic, vs the
        // explicit u16x8 form 30-40% behind AND slower than scalar).
        blend_row_scalar(dst, src, alpha);
    }
}

fn blend_row_scalar(dst: &mut [u16], src: &[u16], alpha: u16) {
    // plain scalar loop — LLVM auto-vectorizes the uniform body.
    for (d, &s) in dst.iter_mut().zip(src) {
        let d = *d as u32;
        let s = s as u32;
        let a = alpha as u32;
        *d = ((d * (255 - a) + s * a) / 255) as u16;
    }
}

fn blend_row_explicit(dst: &mut [u16], src: &[u16], alpha: u16) {
    let mut i = 0;
    while i + 16 <= dst.len() {
        for j in 0..16 {
            let d = dst[i + j] as u32;
            let s = src[i + j] as u32;
            let a = alpha as u32;
            dst[i + j] = ((d * (255 - a) + s * a) / 255) as u16;
        }
        i += 16;
    }
    if i < dst.len() {
        blend_row_scalar(&mut dst[i..], &src[i..], alpha);
    }
}"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (gate Condition 5: the validator's host is ONE target — a native x86 baseline auto-vectorizes and a scalar-fallback spec would be absent-work rigging; the slint swar-byte-scale-lane-mask precedent, bench_spec None). SOURCE: RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause; T0 verified tip == pin, the org now linebender). THE LAW, verbatim at the pin (pipeline/lowp.rs module doc :13-31; the verdict's cites corrected at T0 — the content byte-exact): 'Skia uses u16x8 (128bit) types for a generic CPU and u16x16 (256bit) for modern x86 CPUs. But instead of explicit SIMD instructions, it mainly relies on clang's vector extensions. And since they are unavailable in Rust, we have to do everything manually.' + 'According to our benchmarks, a SIMD-accelerated u16x8 in Rust is almost 2x slower than in Skia. Not sure why. For example, there are no div instruction for u16x8, so we have to use a basic scalar version. Which means unnecessary load/store. No idea what clang does in this case. Surprisingly, a SIMD-accelerated u16x8 is even slower than a scalar one. Again, not sure why.' (:22-24) + ':23-25' THE CONCLUSION (:26): 'Therefore we are using scalar u16x16 by default and relying on rustc/llvm auto vectorization instead.' + the generic-x86 regime (:27-30): 'When targeting a generic CPU, we are just 5-10% slower than Skia. While u16x8 is 30-40% slower. And while `-C target-cpu=haswell` boosts our performance by around 25%, we are still 40-60% behind Skia built for Haswell.' + the AArch64 regime (:31, gate Condition 5's second arm): 'On ARM AArch64 the story is different and explicit SIMD make our code up to 2-3x faster.' THE BOTH-REGIMES WORDING (Condition 5, load-bearing): x86-generic scalar-autovec BEATS explicit u16x8 (the DEFAULT decides there); AArch64 explicit SIMD 2-3× faster (our aarch64 validator would CONFIRM that arm, not flip the rule) — the rule states BOTH directions and keys the tier BY TARGET; it is never a 'scalar always' or 'SIMD always' pedantry. THE MECHANISM: no native u16 SIMD divide exists on x86, so explicit u16 lanes force scalar-math-inside-SIMD with extra load/store (the source's own 'unnecessary load/store' note); LLVM auto-vectorizes the uniform scalar loop to the SAME effective width without the hand-lane overhead; on NEON the explicit wrappers (wide/u16x16_t) pay off — the target's SIMD u16 support changes the trade. REGIME: u16-lane byte-graphics pipelines (blend/premultiply/color) compiled for MULTIPLE targets. ANTI-REGIMES: f32 lanes (the hardware-op trade differs — entries_03); u64/SWAR word-packed scalar forms (entries_139's swar-byte-scale-lane-mask — a different lane model); one-target-only code (no by-target decision to carry). DEDUP (live greps at landing HEAD 2026-12-09): 'auto.vectoriz|explicit SIMD|scalar.*SIMD' hits are entries_29 (SWAR block skip), entries_137 (fixed-point lattice), entries_138 (div255 pair — the FIXED-DIVISOR arithmetic axis; R2 is the EXECUTION-TIER-BY-TARGET axis, compose-cite), entries_52 (order-preserving windows), entries_03 (basic rules) — NONE owns the per-target tier decision; 'u16x8|u16x16' ZERO owners; 'target-cpu haswell' ZERO owners. UPSTREAM: PRESENT at the pin — the source's own landed default (decision content, never a PR lead). Fixture: b475_perf_fixtures.rs f475_r2a (the by-target dispatch: both regimes represented, the cfg-selected arm asserted, the fallback tier exercised). Plan 454 / Research 489. Batch 475.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the blend fast-reject construction ladder. ─────────────
        PerfRule {
            rule_id: "blend-fast-reject-construction-ladder".to_string(),
            name: "a compositing/blending op built through a generic pipeline construction → a fast-reject LADDER over (blend mode × shader opacity × solid-color × mask presence) before any pipeline is built: Destination keeps the pixmap unchanged → return None (nothing to do); DestinationIn with an opaque solid shader → nothing survives → None; SourceOver with an opaque shader and no mask → strength-reduce to Source; a solid Source color → the whole op is a memset of the premultiplied color; Clear without AA or mask → a transparent memset; every other combination falls through to the generic pipeline — the ladder runs at CONSTRUCTION time (once per op), never per pixel, and each rung's guard is load-bearing (dropping the opacity/solid/mask guard silently corrupts)".to_string(),
            category: "complexity".to_string(),
            buggy_code: r"// NAIVE: every fill goes through the generic pipeline construction —
// even a Destination-mode draw (which by definition changes nothing) or
// a solid-color Source draw (which is just a memset) pays the full
// build: stage enumeration, context allocation, per-pixel dispatch.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlendMode { Source, SourceOver, Destination, DestinationIn, Clear }

#[derive(Clone)]
pub struct Paint {
    pub blend_mode: BlendMode,
    pub color: (u8, u8, u8, u8), // the solid-color stand-in
    pub is_solid: bool,
    pub opaque: bool,
    pub anti_alias: bool,
    pub masked: bool,
}

pub struct Pipeline;

/// The generic builder: EVERY call constructs the pipeline.
pub fn build_blitter_generic(paint: &Paint) -> Option<Pipeline> {
    // stage selection, context boxing, the whole graph —
    // built even for the modes that cannot change a pixel.
    let _ = paint;
    Some(Pipeline)
}

/// The draw entry: builds, then runs.
pub fn draw_generic(pixmap: &mut [u8], paint: &Paint) -> bool {
    let _pipeline = build_blitter_generic(paint)?;
    // per-pixel dispatch over the whole surface...
    for px in pixmap.iter_mut() {
        *px = px.wrapping_add(1); // stand-in work
    }
    true
}".to_string(),
            fixed_code: r"// THE LADDER (the SkInterpretXfermode port, transcribed): fast-reject
// and strength-reduce BEFORE construction, each rung's guard complete.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlendMode { Source, SourceOver, Destination, DestinationIn, Clear }

#[derive(Clone)]
pub struct Paint {
    pub blend_mode: BlendMode,
    pub color: (u8, u8, u8, u8),
    pub is_solid: bool,
    pub opaque: bool,
    pub anti_alias: bool,
    pub masked: bool,
}

pub enum Outcome {
    /// Nothing to do — the pixmap must stay unchanged.
    Skip,
    /// Memset the whole surface with this premultiplied color.
    Memset((u8, u8, u8, u8)),
    /// The generic pipeline (built only when no rung fired).
    Pipeline,
}

pub fn classify(paint: &Paint) -> Outcome {
    // Destination keeps the pixmap unchanged. Nothing to do here.
    if paint.blend_mode == BlendMode::Destination {
        return Outcome::Skip;
    }
    // DestinationIn with an opaque solid source: everything survives,
    // the destination is untouched — nothing to do.
    if paint.blend_mode == BlendMode::DestinationIn && paint.opaque && paint.is_solid {
        return Outcome::Skip;
    }
    // Strength-reduce SourceOver into Source when the shader is opaque
    // and there is no mask (the mask would need per-pixel blending).
    let mut mode = paint.blend_mode;
    if paint.opaque && mode == BlendMode::SourceOver && !paint.masked {
        mode = BlendMode::Source;
    }
    // A constant color in Source mode without a mask is a memset.
    if paint.is_solid && mode == BlendMode::Source && !paint.masked {
        return Outcome::Memset(premultiply(paint.color));
    }
    // Clear without AA or mask is a transparent memset.
    if mode == BlendMode::Clear && !paint.anti_alias && !paint.masked {
        return Outcome::Memset((0, 0, 0, 0));
    }
    Outcome::Pipeline
}

pub fn draw_laddered(pixmap: &mut [u8], paint: &Paint) -> bool {
    match classify(paint) {
        Outcome::Skip => true, // zero work, correct by definition
        Outcome::Memset(c) => {
            let [r, g, b, a] = c;
            pixmap.chunks_exact_mut(4).for_each(|px| {
                px[0] = r;
                px[1] = g;
                px[2] = b;
                px[3] = a;
            });
            true
        }
        Outcome::Pipeline => {
            for px in pixmap.iter_mut() {
                *px = px.wrapping_add(1);
            }
            true
        }
    }
}

fn premultiply(c: (u8, u8, u8, u8)) -> (u8, u8, u8, u8) {
    let (r, g, b, a) = c;
    let pm = |v: u8| ((v as u16 * a as u16 + 127) / 255) as u8;
    (pm(r), pm(g), pm(b), a)
}".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (construction-lattice decision content — the win is skipped pipeline construction per op, a shape no validator-hostable time axis isolates from the pipeline itself; the dial9/Batch-136 annotation class). SOURCE: RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause; T0 verified tip == pin). THE LAW, verbatim at the pin (pipeline/blitter.rs:49-76): '// Fast-reject. / // This is basically SkInterpretXfermode().' then 'BlendMode::Destination => return None' ('Destination keep the pixmap unchanged. Nothing to do here.'), 'BlendMode::DestinationIn if paint.shader.is_opaque() && paint.is_solid_color() => return None', the strength-reduce 'if paint.shader.is_opaque() && blend_mode == BlendMode::SourceOver && mask.is_none() { blend_mode = BlendMode::Source; }' ('We can strength-reduce SourceOver into Source when opaque.'), the memset arm 'if paint.is_solid_color() && blend_mode == BlendMode::Source && mask.is_none() { ... memset2d_color = Some(color.premultiply().to_color_u8()); }' ('When we are drawing a constant color in Source mode, we can sometimes just memset.' + 'Unlike Skia, our shader cannot be constant. Therefore there is no need to run a raster pipeline to get shader's color.'), and the Clear arm 'if blend_mode == BlendMode::Clear && !paint.anti_alias && mask.is_none() { blend_mode = BlendMode::Source; memset2d_color = Some(PremultipliedColorU8::TRANSPARENT); }' ('Clear is just a transparent color memset.'). The blend_mode.rs:68-93 should_pre_scale_coverage table (the painter's per-mode pre-scale decision) is the same mode×property lattice at the painter tier — cited, not re-landed. THE ATOM: a mode×property lattice decides CHEAPLY at construction what the expensive path would decide wastefully per pixel — Destination draws are semantically no-ops, solid Source fills are memsets, and each fast arm's guard (opaque + solid + no-mask + no-AA) is load-bearing: dropping any guard silently corrupts (the fixture's tamper arm drops the mask guard on the memset rung and corrupts a masked draw). REGIME: compositing stacks, region compositors, any fill/blit API with a mode enum over a generic pixel pipeline. ANTI-REGIMES: shaders that cannot be constant (the source's own caveat — the solid-color test is the gate, never assumed); masked/AA draws (the generic path must stay reachable — the ladder REFUSES the fast arms, never approximates). DEDUP (live greps at landing HEAD 2026-12-09): 'memset' hits are entries_80 (probe crossover/monotone marker/spawn timing — incidental senses), entries_03/97/138 — NONE owns a blend/mode construction ladder; 'fast.reject|strength.reduce|blend mode' ZERO owners in rust_perf (kernel_opt gpu_44's fixed-launch-envelope is a launch-geometry cliff, different axis); 'SkInterpretXfermode' ZERO owners. UPSTREAM: PRESENT at the pin — the source's own landed ladder, decision content, never a PR lead. Fixture: b475_perf_fixtures.rs f475_r3a (the ladder: Destination skip, DestinationIn+opaque+solid skip, SO+opaque reduce, solid-Source memset, Clear memset, the fall-through arms) + f475_r3b (the tamper: the memset rung without the mask guard corrupts a masked draw; the ladder WITH guards stays correct). Plan 454 / Research 489. Batch 475.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the sweep-gradient atan fpminimax polynomial. ──────────
        PerfRule {
            rule_id: "sweep-gradient-atan-fpminimax-polynomial".to_string(),
            name: "a per-sample transcendental (atan for angle mapping) on a hot pixel lane → a sollya fpminimax ODD polynomial over the reduced domain [2^-40, 1] (degree 1/3/5/7, ~4 mad ops) replacing libm atan, followed by the EXACT octant completion (the |x|<|y| quarter-turn blend + the negative-x reflection) so the full atan2 range is covered by the reduced-domain polynomial — the polynomial is a FIDELITY TRADE accepted at a measured max-ulp band vs libm (pinned by a fixture, never claimed bit-identical), and the reduction must carry the domain guard (slope = min/max of |x|,|y| stays in [0,1]) rather than trusting inputs".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r"// NAIVE: libm atan per gradient sample — the sweep-gradient angle map
// calls the full-precision transcendental per pixel lane, when the
// consumer is a color ramp whose fidelity band is far coarser than
// f32 ulp-exactness and the polynomial form is ~4 fused ops.
fn angle_unit_libm(x: f32, y: f32) -> f32 {
    // the full atan2 over 2pi — the per-lane transcendental.
    x.atan2(y) * std::f32::consts::FRAC_1_PI / 2.0
}".to_string(),
            fixed_code: r"// THE POLYNOMIAL (tiny-skia's xy_to_unit_angle, transcribed): sollya
// fpminimax((1/(2*Pi))*atan(x), [|1,3,5,7|], [2^-40, 1], relative) over
// the REDUCED domain — slope = min(|x|,|y|)/max(|x|,|y|) in [0,1] —
// then the exact octant completion (the quarter-turn blend when |x| < |y|
// and the reflection when x < 0). The max-ulp band vs libm is PINNED by
// the fixture (measured, never claimed bit-identical).
fn angle_unit_poly(x: f32, y: f32) -> f32 {
    let x_abs = x.abs();
    let y_abs = y.abs();
    let slope = x_abs.min(y_abs) / x_abs.max(y_abs);
    let s = slope * slope;
    // 7th-degree odd polynomial, the constants as published:
    // P1 = fpminimax((1/(2*Pi))*atan(x), [|1,3,5,7|], [2^(-40), 1], relative)
    let phi = slope
        * (0.159_121_17f32
            + s * (-5.185_397e-2f32
                + s * (2.476_101_9e-2f32 + s * (-7.054_738e-3f32))));
    // octant completion: the quarter-turn when |x| < |y|.
    let phi = if x_abs < y_abs { 0.25 - phi } else { phi };
    // the reflection when x < 0.
    let phi = if x < 0.0 { 0.5 - phi } else { phi };
    phi
}".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain — the DECISION is adopting the polynomial at a fidelity band (the source's own measured choice inherited from Skia); the latency axis is obvious-but-unpre-registered (the fixture pins FIDELITY, the plan's T3 names the ulp band the deliverable, never a ns cell). SOURCE: RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause; T0 verified tip == pin). THE LAW, verbatim at the pin (pipeline/highp.rs xy_to_unit_angle, :999-1024): 'fn xy_to_unit_angle(p: &mut Pipeline) { let x = p.r; let y = p.g; let x_abs = x.abs(); let y_abs = y.abs(); let slope = x_abs.min(y_abs) / x_abs.max(y_abs); let s = slope * slope; // Use a 7th degree polynomial to approximate atan. / // This was generated using sollya.gforge.inria.fr. / // A float optimized polynomial was generated using the following command. / // P1 = fpminimax((1/(2*Pi))*atan(x),[|1,3,5,7|],[|24...|],[2^(-40),1],relative);' — then the four splat constants (0.15912117063999176025390625 / -5.185396969318389892578125e-2 / 2.476101927459239959716796875e-2 / -7.0547382347285747528076171875e-3) and the octant completion: 'let phi = x_abs.cmp_lt(y_abs).blend(f32x8::splat(0.25) - phi, phi); let phi = x.cmp_lt(f32x8::splat(0.0)).blend(f32x8::splat(0.5) - phi, phi);'. THE MAGNITUDE: slope*s + 3 mad = ~4 ops vs libm atan's branchy range reduction — the win is Skia-inherited (the transcribed constants ARE the optimized polynomial), so the corpus content is the DECISION SHAPE (reduce to a bounded domain + fpminimax odd polynomial + exact octant completion + a measured max-ulp pin), never a hand-rolled approximation. THE FIDELITY PIN (plan T3, the fixture's job): max-ulp vs f64-referenced atan over the domain grid, measured then pinned with margin — never bit-identical, never invented. D1 (the recorded drop, rides here as the ANTI-REGIME): the binary-search gradient-stops idea would LOSE — tiny-skia's gradient stop search is linear over <=16 stops BY DESIGN (Skia chose linear deliberately; a binary search pays branch mispredicts on a cache-resident 16-row scan); never 'fix' a deliberate linear scan at that size. REGIME: per-sample transcendentals on bounded consumer fidelity (gradient angle maps, phase encodings, normalized directions). ANTI-REGIMES: consumers needing exact atan parity (the fidelity band is the contract — measure it, never assume); unbounded input domains (the reduction guard IS the domain proof); integer/fixed-point lanes (a different polynomial class). DEDUP (live greps at landing HEAD 2026-12-09): 'atan|fpminimax|sollya|polynomial' — ZERO rust_perf owners (the kernel_opt activation-LUT family B189/B436 owns float-domain exact LUTs and no-float integer LUTs — different instruments, cited); 'xy_to_unit_angle|unit_angle' ZERO owners. UPSTREAM: PRESENT at the pin — the source's own constants, decision content, never a PR lead. Fixture: b475_perf_fixtures.rs f475_r4a (the full xy_to_unit_angle incl. octants vs the f64 atan2 reference over the domain grid — the measured max-ulp band pinned in the header) + the D1 anti-regime recorded in-notes. Plan 454 / Research 489. Batch 475. FACE (Batch 476, in-file): the transcendental-band family's powf instance — R6 `powf-log2-exp2-mantissa-bit-hack-band-gated` below carries the SAME decision shape at a different mechanism (float-bits log2/exp2 mantissa reinterpretation, not a fpminimax polynomial; the exact small-x piecewise arms kept exact like THIS rule's octant completion is exact; the measured band pinned one-way; the quantized-consumer gate). Compose-cite, never merge — the atan reduction guards its domain by min/max, the powf hack by the consumer's piecewise arm.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the cubic flattening tolerance ladder. ─────────────────
        PerfRule {
            rule_id: "cubic-flattening-tolerance-quadruple-ladder".to_string(),
            name: "a curve flattened to line segments for scan conversion → a tolerance-QUADRUPLE ladder over a control-point deviation bound: start at tol = 1/8 px, and per level where the max deviation of the interior control points from the endpoints' lerp stays above tol, return 2^level segments while tol quadruples — the deviation bound is computed ONCE (max |P1 − lerp(P0,P3,⅓)| and |P2 − lerp(P0,P3,⅔)| components) and the ladder caps at a fixed maximum level (2^9 segments), so a flat-ish curve exits at 1 segment and only genuinely curvy ones climb; beside it, a ZERO-COST niceness pre-check (four dot products of the off-curve points against the endpoint pivots, all ≥ 0 ⇒ the curve never bends past its endpoints) accepts without any chop — both are pure arithmetic on the control points, no per-segment work".to_string(),
            category: "complexity".to_string(),
            buggy_code: r"// NAIVE: flatten every cubic by a FIXED subdivision count (or a
// per-level recursion with no measured tolerance) — flat-ish curves pay
// the full segment count, and the hairline scanner burns the extra
// edges whether or not the curve needed them.
pub struct Pt(f32, f32);

/// Fixed 16-segment flattening for every cubic, flat or not.
pub fn flatten_cubic_fixed(p: &[Pt; 4], out: &mut Vec<(f32, f32)>) {
    for i in 0..=16 {
        let t = i as f32 / 16.0;
        out.push(cubic_at(p, t));
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn cubic_at(p: &[Pt; 4], t: f32) -> (f32, f32) {
    let one = 1.0 - t;
    let w0 = one * one * one;
    let w1 = 3.0 * one * one * t;
    let w2 = 3.0 * one * t * t;
    let w3 = t * t * t;
    (
        w0 * p[0].0 + w1 * p[1].0 + w2 * p[2].0 + w3 * p[3].0,
        w0 * p[0].1 + w1 * p[1].1 + w2 * p[2].1 + w3 * p[3].1,
    )
}".to_string(),
            fixed_code: r"// THE LADDER (tiny-skia's compute_cubic_segments + the niceness check,
// transcribed): the deviation bound computed ONCE, the tolerance
// quadruples per level, the cap at 2^9 — and the zero-chop niceness
// pre-check accepts flat-enough curves without any subdivision.
pub struct Pt(f32, f32);

const MAX_CUBIC_SUBDIVIDE_LEVEL: u8 = 9;

/// Deviation of the interior control points from the endpoints' lerp,
/// as ONE max component — the ladder's input, computed once.
fn cubic_deviation(p: &[Pt; 4]) -> f32 {
    let d13x = p[1].0 - lerp(p[0].0, p[3].0, 1.0 / 3.0);
    let d13y = p[1].1 - lerp(p[0].1, p[3].1, 1.0 / 3.0);
    let d23x = p[2].0 - lerp(p[0].0, p[3].0, 2.0 / 3.0);
    let d23y = p[2].1 - lerp(p[0].1, p[3].1, 2.0 / 3.0);
    d13x
        .abs()
        .max(d13y.abs())
        .max(d23x.abs())
        .max(d23y.abs())
}

/// The tolerance-quadruple ladder: 2^level segments where the deviation
/// first fits tol, tol starting at 1/8 px and quadrupling per level,
/// capped at 2^9.
pub fn cubic_segments(p: &[Pt; 4]) -> usize {
    let diff = cubic_deviation(p);
    let mut tol = 1.0 / 8.0;
    for i in 0..MAX_CUBIC_SUBDIVIDE_LEVEL {
        if diff < tol {
            return 1 << i;
        }
        tol *= 4.0;
    }
    1 << MAX_CUBIC_SUBDIVIDE_LEVEL
}

/// The zero-chop pre-check: four dot products against the endpoint
/// pivots — all >= 0 means the curve never bends past its endpoints,
/// so the hairline scanner accepts it without chopping.
pub fn cubic_is_nice(p: &[Pt; 4]) -> bool {
    lt_90(&p[1], &p[0], &p[3]) && lt_90(&p[2], &p[0], &p[3])
        && lt_90(&p[1], &p[3], &p[0]) && lt_90(&p[2], &p[3], &p[0])
}

fn lt_90(p0: &Pt, pivot: &Pt, p2: &Pt) -> bool {
    (p0.0 - pivot.0) * (p2.0 - pivot.0) + (p0.1 - pivot.1) * (p2.1 - pivot.1) >= 0.0
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (flattening-ladder decision content — the win is skipped subdivision on flat-ish curves inside a scan converter, priced by the consumer's edge count not a standalone time axis). SOURCE: RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause; T0 verified tip == pin). THE LAW, verbatim at the pin (scan/hairline.rs): 'const MAX_CUBIC_SUBDIVIDE_LEVEL: u8 = 9' (:27) + 'const MAX_POINTS: usize = (1 << MAX_CUBIC_SUBDIVIDE_LEVEL) + 1' (:601) + compute_cubic_segments (:621-645): 'let diff = (p1 - p13).abs().max((p2 - p23).abs()).max_component(); let mut tol = 1.0 / 8.0; for i in 0..MAX_CUBIC_SUBDIVIDE_LEVEL { if diff < tol { return 1 << i; } tol *= 4.0; } 1 << MAX_CUBIC_SUBDIVIDE_LEVEL' — the one-third/two-thirds lerp points p13/p23 ('let p13 = one_third * p3 + two_thirds * p0; let p23 = one_third * p0 + two_thirds * p3;') and the deviation as the max component of BOTH interior control points' offsets. The niceness check (:577-589): '// The off-curve points are inside the limits of the on-curve points.' + 'fn quick_cubic_niceness_check(points: &[Point; 4]) -> bool { lt_90(points[1], points[0], points[3]) && lt_90(points[2], points[0], points[3]) && lt_90(points[1], points[3], points[0]) && lt_90(points[2], points[3], points[0]) }' with 'fn lt_90(p0: Point, pivot: Point, p2: Point) -> bool { (p0 - pivot).dot(p2 - pivot) >= 0.0 }' — four dot products, zero chops. THE LADDER SHAPE: tol 1/8 → 1/2 → 2 → 8 → 32 → 128 → 512 → 2048 → 8192 across levels 0..8, segment counts 1/2/4/.../512/cap — a curve with deviation < 1/8 px flattens to ONE segment, a genuinely curvy one climbs to the cap; the entry point is the hairline scanner's flat-curve fast path (the deviation bound rides the control points, no per-segment work). NOTE (the fixed_code honesty): the transcribed lt_90 carries the source's dot-product semantics; the landed fixture re-authors it cleanly (the buggy/fixed strings must both parse — see the fixture gate). REGIME: curve flattening for scan conversion, stroke outlines, tessellation LOD. ANTI-REGIMES: consumers needing uniform segment counts (the ladder's variable count is the point); high-precision geometry pipelines (the 1/8-px tolerance is a raster-grade band — tighter consumers pick their own tol, the LADDER SHAPE still applies); quadratics (chopQuadAtExtrema's extrema split is a different mechanism — the source's chop_quad_at_x/y_extrema family). ADJACENT (the verdict's kin): the epaint circle-LOD face (plan 450) — LANDED Batch 495 as the F5 FACE on entries_01 `precompute-table` (the tier-by-input-magnitude idea on the circle side; the discharge note lives there + in entries_153's module doc). DEDUP (live greps at landing HEAD 2026-12-09): 'subdivid|flatten.*cubic|flattening' hits are entries_69/72/33/63 — all incidental senses (WAL + slot arrays + adjacency masks + interleave), NONE owns a flattening tolerance ladder; 'tolerance.*ladder|1.0 / 8.0' ZERO owners; 'niceness|lt_90' ZERO owners. UPSTREAM: PRESENT at the pin — the source's own ladder, decision content, never a PR lead. Fixture: b475_perf_fixtures.rs f475_r5a (the ladder: planted deviations hitting each rung's segment count + the cap arm) + the niceness check's no-chop arm + the tamper (an UNBOUNDED ladder without the cap blows the segment count on a degenerate control-point set). Plan 454 / Research 489. Batch 475.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the powf mantissa bit-hack (the B475 T0b staged finding's
        // conversion — Batch 476; verdict gate r1 AGREE session 85f18d91). ──
        PerfRule {
            rule_id: "powf-log2-exp2-mantissa-bit-hack-band-gated".to_string(),
            name: "a non-integer f32 powf on a hot lane whose consumer quantizes → the float-bits-as-log2/exp2 mantissa bit-hack (the machinedlearnings constants Skia and tiny-skia both ship), gated by a MEASURED max-ulp band on the consumer's actual sub-domain (fixture-pinned one-way ceilings, never bit-identity), with the exact small-x piecewise arm kept exact and the special-case arms (0, 1, underflow→0, overflow→inf) carried per consumer — upstream ships the SAME hack twice (scalar + 8-lane vector) with re-derived corners, so a port re-measures, never copies trust, and no speed claim rides this rule (the latency axis is upstream's stated reason, never a number this corpus measured)".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r"// NAIVE: libm powf per sample on the gamma-expand stage — the
// full-precision libm call per lane, when the consumer is an 8-bit
// color pipeline whose quantization step (1/255 ≈ 3.9e-3) is orders
// of magnitude coarser than the band the bit-hack gives up (measured
// here: max_rel ≈ 3e-4 on the consumer's actual sub-domains).
// (tiny-skia's OWN highp gamma stages never run libm — they run the
// hack's vectorized port, wide/f32x8_t.rs powf, highp.rs:1163-1222.)
fn gamma_expand_22_naive(x: f32) -> f32 {
    x.powf(2.2) // the libm pow call per sample
}".to_string(),
            fixed_code: r"// THE BIT-HACK (tiny-skia math.rs:30-56 approx_powf, transcribed;
// the constants are the machinedlearnings derivation the source cites):
//   http://www.machinedlearnings.com/2011/06/fast-approximate-logarithm-exponential.html
fn approx_powf(x: f32, y: f32) -> f32 {
    if x == 0.0 || x == 1.0 {
        return x;
    }
    let e = x.to_bits() as f32 * (1.0f32 / ((1 << 23) as f32));
    let m = f32::from_bits((x.to_bits() & 0x007fffff) | 0x3f000000);
    let log2_x =
        e - 124.225514990f32 - 1.498030302f32 * m - 1.725879990f32 / (0.3520887068f32 + m);
    let x = log2_x * y;
    let f = x - x.floor();
    let mut a = x + 121.274057500f32;
    a -= f * 1.490129070f32;
    a += 27.728023300f32 / (4.84252568f32 - f);
    a *= (1 << 23) as f32;
    if a < f32::INFINITY.to_bits() as f32 {
        if a > 0.0 {
            f32::from_bits(a.round() as u32)
        } else {
            0.0
        }
    } else {
        f32::INFINITY
    }
}

// THE CONSUMER SHAPE (color.rs): the piecewise small-x arm stays EXACT —
// only the exp arm crosses the band. The band is the contract: measured
// on the consumer's actual sub-domain, pinned with margin (see the
// fixture header), never assumed portable to another consumer.
fn expand_channel_full_srgb(x: f32) -> f32 {
    if x <= 0.04045 {
        x / 12.92 // exact, never approximated
    } else {
        approx_powf((x + 0.055) / 1.055, 2.4)
    }
}".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-model — the DECISION is adopting the approximation at a measured fidelity band (the regime is 'error stays inside band B on sub-domain D', never 'a speed win': the latency axis is upstream's stated reason, NOT a number this corpus measured; bench_spec None, sibling R4's exact posture). SOURCE: linebender/tiny-skia (ex RazrFalcon) @ 5d475477 (BSD-3-Clause — Google 2011 + Reizner 2020; T0 verified tip == pin AGAIN this lane 2026-12-09, EMPTY two-pin diff, upstream unmoved since the B475 morning check; birth `cc61168` 'Add gamma correction passes', single-commit `-S` sweep never touched). THE LAW, verbatim at the pin (math.rs:30-56, the cite in-source at :31 — 'Skia cites http://www.machinedlearnings.com/2011/06/fast-approximate-logarithm-exponential.html'): the log2 side 'let e = x.to_bits() as f32 * (1.0f32 / ((1 << 23) as f32)); let m = f32::from_bits((x.to_bits() & 0x007fffff) | 0x3f000000); let log2_x = e - 124.225514990f32 - 1.498030302f32 * m - 1.725879990f32 / (0.3520887068f32 + m);' then exp2×y through the mirrored constants (121.274057500 / 1.490129070 / 27.728023300 / 4.84252568), the a>0 else 0.0 underflow arm and the INFINITY.to_bits() bits-compare overflow arm. THE CONSUMERS (color.rs:484/490/509/515): SimpleSRGB expand approx_powf(x, 2.2) + compress approx_powf(x, 0.45454545); FullSRGBGamma the piecewise arms — expand 'if x <= 0.04045 { x / 12.92 } else { approx_powf((x + 0.055) / 1.055, 2.4) }' and compress 'if x <= 0.0031308 { x * 12.92 } else { approx_powf(x, 0.416666666) * 1.055 - 0.055 }' — the SMALL-X ARMS STAY EXACT, the approximation only ever sees the bounded sub-domain. THE WIDTH PAIRING (the Batch-476 T0b finding): the SAME hack is implemented a SECOND time, vectorized — wide/f32x8_t.rs:251-282 f32x8::powf carries the identical constants and serves the PER-PIXEL gamma stages (pipeline/highp.rs:1163-1222 gamma_expand_22/compress_22 + srgb_expand/srgb_compress over f32x8); upstream ships it TWICE, re-derived per tier — decision content, never a PR lead. THE CORNERS THE PORTS RE-DERIVED DIFFERENTLY: (1) ROUNDING — scalar f32::round is half-away-from-zero; the vector's round_int() is nearest-even by HARDWARE SEMANTICS on every target (x86 _mm256_cvtps_epi32/CVTPS2DQ; AArch64 vcvtnq_s32_f32 + vrndnq_f32; the plain-scalar fallback the classic nearest-even bit trick) and the source ADMITS it in-code (wide/f32x8_t.rs:195-198: 'These technically don't have the same semantics for NaN and out of range values, but it doesn't seem to matter as Skia does it the same way.'); the fixture MEASURED the on-domain disagreement count between a half-away scalar port and a nearest-even lane port: ZERO over 500k swept points (the corner only lands at exact .5 reconstructions — by construction possible, measured absent on-domain, never claimed impossible); the parity arm models the nearest-even rounding as round_ties_even — tiny-skia's own AVX/NEON binaries were NOT executed by the fixture. (2) EXPONENT ESTIMATE — scalar u32→f32 (always positive) vs vector i32→f32 (negative for x<0): divergent OFF-domain; sRGB never feeds x<0 (NormalizedF32 is clamped [0,1]). (3) SPECIAL CASES — scalar early-exits x==0/1 BEFORE the math (that early-exit is why pow(1.0,y) is EXACTLY 1.0 — the raw math gives ~1.0-but-not-bit-exact) and carries explicit underflow/overflow arms; the vector computes every lane then clamps a to [0, INFINITY_bits] and blends the 0/1 skip — equivalent on these domains (fixture-verified), divergent in the NaN corner by the admission above. THE MEASURED BAND (b476_perf_fixtures.rs f476_r1a, 500k points/domain, debug AND -O bit-identical, m3 aarch64 rustc 1.99.0): vs the f64 oracle max-ulp 4102 / 4411 / 1360 / 1310 and max-rel 2.824e-4 / 3.025e-4 / 1.060e-4 / 1.019e-4 per consumer sub-domain (y=2.2 [0,1]; y=2.4 mapped (0.09165,1]; y=0.45454545 [0,1]; y=0.416666666 (0.0031308,1]), pinned as ONE-WAY CEILINGS slightly above (4400/4700/1500/1450; 3.2e-4/3.3e-4/1.2e-4/1.15e-4); vs f32::powf identical counts. THE CONSUMER-TOLERANCE PROOF (f476_r1d, the verdict's required shape): for EVERY 8-bit input code k in 0..=255 (x=k/255 — the consumer's actual input) both results quantized with round(v·255) differ by AT MOST 1 CODE (measured worst exactly 1, at x≈0.612 y=2.2) — the band fits inside one u8 quantization step on the real grid. FACE (Batch 611, Plan 604 / Research 609, count-neutral — the DIRECT-EXP member: vixhal-baraiya/microgpt-blood @ `4047c5838a7f32e91960b852d9f0c366e0990090` MIT, Blood 0.0.22, quotes at the pin — the SAME bits-space exp shape as THIS rule's exp2 side, no log2 half: `priv fn fast_exp(x: f32) -> f32 { std.f32.from_bits(((x * EXP_SCALE).to_i32() + EXP_BIAS).to_u32()) }` with EXP_SCALE 12102203.1615614 (2²³·log₂e) + EXP_BIAS 1065353216 (2²³·127) (src/microgpt.blood L204-209), and the 4-lane twin fast_exp4 L655-664; their test pins ratio ∈ (0.99, 1.07) (microgpt_tests.blood, the softmax-vs-exp sweep) — the ratio band IS the accepted contract, never our bar (our fixture re-derives on pinned inputs). FOUR CLAUSES fold in: (i) RELATIVE-WEIGHT-ONLY REGIME — their own training split is the witness (fast_exp in the attention softmax path; REAL `exp` in the loss softmax, src/microgpt.blood L219/L360): approx where only relative weights matter (attention mixing, sampling draws), never where absolute probabilities feed a loss/NLL — the same regime law THIS rule's consumer-shape clause carries, second instance. (ii) OVERFLOW GUARD — Blood `@overflow(wrap)` WRAPS the add; Rust `as i32` SATURATES (the entries_48 saturation law at the exponent side): the port pins the domain guard |x·scale| < 2³¹ (their own test sweeps to −20: (−20)·12102203 ≈ −2.4e8, inside i32; unguarded, a large negative x silently becomes 0-by-saturation instead of the wrap the constants assume). (iii) COMPOSE-ADJUDICATION vs `entries_03 newton-refinement-vs-hardware-transcendental` — the bit-trick does NOT die on that rule: it is not the approx+REFINE pattern that rule kills (no refinement step; the band IS the accepted contract), and its consumer class is relative-weight-only where correctly-rounded exp is not required (that rule's own annotation scopes it to precision-required divs). (iv) HOUSE-TIER DISTINCTION — the house ships `katgpt-types::simd/activations.rs` `fast_exp = cephes_exp_scalar` (~1 ULP) as the serving softmax default tier; the 7%-band member arms only BELOW it (relative-weight paths that accept the band). The GPU twin cross-cite rides entries_gpu_38 (the emmy ~2ulp knob). Fixture: b611_perf_fixtures.rs (the band re-derivation + the saturation-vs-wrap arm). Plan 604 / Research 609. Batch 611. THE TIER FACT: lowp's gamma slots are null_fn (pipeline/lowp.rs:145-152) and RasterPipelineBuilder forces the highp pipeline when ANY stage is null (pipeline/mod.rs:409-414 is_lowp_compatible) — a gamma-corrected fill ALWAYS runs the f32x8 tier; the approximation's home is the hot path. REGIME: a non-integer f32 powf on a hot lane where the consumer quantizes or bounds fidelity (8-bit color pipelines, LUT construction for quantized consumers) AND the domain is bounded positive (the small-x arm exact, x>0 always). ANTI-REGIMES: consumers needing exact libm parity (the band is the contract — measure it, never assume); unbounded or negative x domains (the exponent-estimate bitcast and the log2 of x<=0 are off-contract); f64 lanes (a different band, re-measure); ITERATIVE error-compounding chains (the band is per-call — K dependent calls can accumulate toward K× the band, measure the composed pipeline); consumers whose output is HASHED or bit-compared across machines (sync/replay determinism — the scalar and vector ports already disagree with each other at the edges, so the hack is never the reduction path for anything synced). DEDUP (live greps at landing HEAD 2026-12-09, 3+ vocabularies 'powf|log2|exp2|mantissa|bit-hack|machinedlearnings|gamma|srgb'): ZERO owners of the bit-hack mechanism; entries_03 powi-vs-powf is the EXACT constant-integer-exponent lowering — a different instrument (exact, this rule the lossy non-integer arm; the face rides there); entries_142 R4 sweep-gradient-atan-fpminimax-polynomial is the transcendental-band sibling (same decision shape, different mechanism — fpminimax polynomial, not bits reinterpretation; the face rides here in-file); kernel_opt B189 exact-bf16-domain-activation-lut + B436 sigmoid-lut-integer-domain-no-float-env are the LUT class (float-domain exact tables / no-float integer tables — cited, never merged); entries_33/103 log2/exp2 hits are incidental senses (perfect-hash names, n·log2 k comparisons). UPSTREAM: PRESENT at the pin — the source's own hack, shipped TWICE, decision content, never a PR lead. Fixture: b476_perf_fixtures.rs f476_r1a (the band ceilings per sub-domain) + f476_r1b (0/1/underflow/overflow + the lanes-port skip corners) + f476_r1c (the parity exact-count pin, the modeling caveat in its header) + f476_r1d (the u8-grid ≤1-code leg) + f476_r1e (the tamper: the reconstruction constant runtime+black_boxed shifted −1.0 blows the band to 8,392,676 ulp vs the clean 4102 — an order of magnitude, not a nudge). Plan 455 / Research 489 (the staged row) / Batch 476; verdict gate r1 AGREE-with-conditions session 85f18d91-1f83-43a0-82ac-2270210c292b (all folded: the r1d range + consumer-output shape, the r1c modeled-path naming, the one-way ceiling pins, the no-speed-claim wording, the sync/replay anti-regime).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
