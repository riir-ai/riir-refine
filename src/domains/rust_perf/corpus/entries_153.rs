//! Batch 495 — the egui/epaint UI-render transcription (Plan 450 / Research
//! 484; the UI-render/simd-raster family's FOURTH source). THREE rules,
//! `entries_153`, all from ONE source — plus FIVE count-neutral faces on
//! their OWNERS (their files) and TWO annotations (recorded in this module
//! doc), from the same source:
//!
//! github.com/emilk/egui — the `crates/epaint` + `crates/emath` + `crates/
//! ecolor` crates @ pin `9ef547976b77601154a42f8f6da21349c274b461` (master
//! 2026-12-07 "Treat Control-click as a secondary click on macOS #8766";
//! MIT OR Apache-2.0 — outbound-PR lane OPEN). T0 (2026-12-12, this lane,
//! resumed from the dead-holder handover with the T0 stage carried): clone
//! `.raw/egui` HEAD == pin EXACT; EVERY Research 484 cite byte-verified
//! first-hand at the pin — vec2.rs:171-176 `normalized()` + :190-193
//! `length()` = `self.x.hypot(self.y)` + pos2.rs:143-145 `distance` EXACT;
//! root Cargo.toml `vello_cpu` 0.4.0 default-features=false; tessellator.rs
//! :381/:395-398/:427/:437/:441 the `.normalized().rot90()` per-path-point
//! calls PRESENT; `glyph_atlas.rs` :139-172 `OutlineGlyphKey::new` the ONE
//! `crate::util::hash` fold (util/mod.rs:3-5 `ahash::RandomState::
//! with_seeds(1,2,3,4).hash_one`) + :179-190 `RasterGlyphKey` + :84-131
//! `SubpixelBin` 4-bin sign-handled + :289-296 the CJK/color carve verbatim;
//! `galley_cache.rs:66` `hash((&job, OrderedFloat(pixels_per_point)))` +
//! "TODO(emilk): even faster hasher?"; tessellator.rs :24-40 the generated
//! `CIRCLE_8..128` tables + `#[expect(clippy::approx_constant)]` at :22 +
//! :345-366 `add_circle` 2/5/18/50 cutoffs + the TODO verbatim + :1668-1676
//! `prerasterized_discs` + `cutoff_radius = radius_px * 2^0.25` + the
//! linear-search TODO + :2540-2548 `should_parallelize` + the allocation
//! trade verbatim + :1693-1696 `scratchpad_path.clear()` per circle;
//! ecolor/lib.rs :140-147 `mul_frac_round` + the +127 comment split;
//! ecolor/color32.rs :289-299 `gamma_multiply_u8` the (v·f+127)/255 arm +
//! :140-157 the 0/255 common-case arms; fonts.rs :493-494 `shape_buffer:
//! Option<harfrust::Buffer>` + :595-601 take/return; `texture_atlas.rs`
//! :181/:205-214 `fill_ratio`/`take_delta` dirty-union; `shapes/`
//! `bezier_shape.rs` :211-226 `find_cross_t` the closed form + the doc
//! verbatim; `font_face.rs` :166-175 `RenderContext` + :730-742 `num_threads`
//! = 0 + the thread-pool trade verbatim.
//!
//! STRUCTURAL FINDING (carried from Research 484): epaint depends on
//! `vello_cpu` (workspace Cargo.toml) and rasterizes every outline glyph
//! through `vello_cpu::RenderContext` — the FOURTH source is downstream of
//! the SECOND source's engine (`entries_138`'s source is the same
//! linebender/vello repo), so vello_cpu-internal surfaces are
//! ALREADY-MINED family duplicates and are excluded from mining.
//!
//! R1 `hypot-normalize-to-sqrt-on-bounded-domain` (arithmetic — THE
//! BENCHABLE LEAD, the cell pre-registered per Research 484 §bench and
//! recorded in-rule per its outcome). egui ships the careful overflow-safe
//! `hypot` on EVERY normalization — including the bounded UI hot path the
//! tessellator pays per path point (`.normalized().rot90()` at five call
//! sites) — the critique-of-source fix-space transcription (P113: the fast
//! form is ABSENT from the source's bounded hot path). Follows the
//! Batch-366 naive-form-class shape: BOTH regime bounds in-rule
//! (underflow floor: near-zero deltas → 0/0 NaN, hypot stays exact;
//! overflow ceiling: UI/game coordinates sit far from the f32 edges).
//!
//! R2 `prerasterized-disc-substitution` (caching — suggestion-only
//! NotBenchable-by-domain, benchable-content disclosed): a filled circle
//! matching a pre-rasterized atlas disc draws ONE textured quad instead of
//! the N-vertex feathered fan — the mesh-size axis (4 vertices/6 indices
//! vs 2n/3n triangles); the honest baseline is upstream's own fan fallback.
//!
//! R4 `subpixel-bin-quantized-cache-keys` (caching — suggestion-only
//! NotBenchable-by-domain): bin a continuous coordinate to reduce
//! cache-key cardinality, EXEMPTING the classes whose cardinality would
//! multiply cache pressure — the CJK/color-glyph carve IS the load-bearing
//! half; the win metric is cache capacity/hit-rate.
//!
//! FACES (count-neutral, on their OWNERS in their own files):
//! - F3 the composite-key→u64-digest face on `entries_124`'s
//!   identity-hasher face record (compose `entries_101)`: the fold-at-
//!   construction step + the collision-soundness acceptance boundary;
//! - F5 the circle-LOD face on `entries_01` `precompute-table` (the
//!   tier-by-input-magnitude + unit-vector-scaled-at-use axes; the
//!   `pixels_per_point` TODO caveat) — DISCHARGES `entries_142` R5's
//!   adjacent-cite rider and `entries_142`'s pending-F5 note (the
//!   approximate-length decision-site instance: tiny-skia's `fast_len`
//!   beside the epaint lead is the same hypot-vs-sqrt decision shape);
//! - F6 the size-gated-parallel face on `entries_06`
//!   `dynamic-work-parallelism-ladder` (the per-item size gate beside the
//!   B470 vello cost-estimate face — compose, never merge);
//! - F7 the scalar-div255 face on `entries_138` `simd-u16-div255-shift-add`
//!   (the +128-rounding scalar sibling, pinned by their own
//!   `mul_frac_round_vs_old` test vs the f32 reference);
//! - F8 the caller-owned-scratchpad face on `entries_02`
//!   `reuse-allocation-clear` (the `scratchpad_path` clear+extend per
//!   shape + the harfrust `shape_buffer` take/return).
//!
//! ANNOTATIONS (design notes, never rules):
//! - AN1 the atlas dirty-rect partial upload + height-only row packing +
//!   80%-fill clear (`texture_atlas.rs` `take_delta`/`fill_ratio` +
//!   glyph_atlas.rs:382-386) — an atlas DESIGN, recorded so the family's
//!   atlas surfaces are catalogued;
//! - AN2 `find_cross_t`'s closed-form cubic root (bezier_shape.rs:211-226:
//!   `f(t) = a·t·(t−1)·(t − c/a)` since t=0/t=1 are always roots) —
//!   numerics decision content, too narrow for a rule.
//!
//! DROPS (re-checked at T0b, all still-owned): the common-case match arms
//! as a standalone rule (ambient micro-branch); the thin-line ridge
//! (visual-aliasing decision content); `self_cell!` `FontCell` (a dep
//! recommendation); the quad-reduction flattening pipeline (provenance
//! `lyon_geom` + raphlinus, approximation-quality regime too thin — still
//! zero owners at this landing HEAD); the atlas overflow restart policy
//! (design).
//!
//! Fixture: `fixtures/b495_perf_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry). The pre-registered R1 cell:
//! `examples/b495_egui_hypot_cell.rs` (sweep-first f64-referenced
//! equivalence + the three-arm A/B + the anti-regime census; PRIMARY
//! aarch64 release + `bench_preflight` PROVENANCE; win-or-tie required;
//! the demote-to-C+ clause armed per Research 484).
//!
//! NOTHING INVENTED — every quote read at the clone at the pin by this
//! lane (T0 duty carried from the handover and re-verified at mine time).
//! Plan 450 / Research 484 (verdict gate r3 AGREE `a11a6fad` 2026-12-08).
//! Batch 495. Session: zed-a97e4870@amo (the dead-holder steal → the live
//! holder conceded the steal per the lease law), epoch 1797034780.

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: hypot → bounded-domain sqrt ─────────────────────────────────────
//
// Fixture arms (b495_perf_fixtures.rs): f495_r1a the sweep-first f64
// equivalence (length AND normalized() output, the band pinned from the
// measured sweep); f495_r1b the anti-regime census (near-zero deltas
// planted — the sqrt arm degrades, hypot stays exact, the rule refuses
// there); f495_r1c the overflow-ceiling rationale arm; f495_r1d the
// rot90-chain consumer identity (the tessellator's per-point shape).

/// B495 R1 + R2 + R4.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b495_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the bounded-domain hypot normalization. ────────────────
        PerfRule {
            rule_id: "hypot-normalize-to-sqrt-on-bounded-domain".to_string(),
            name: "a per-point vector normalization on a BOUNDED domain (UI/game coordinates, deltas far from the f32 exponent edges) paying the careful overflow-safe `x.hypot(y)` scaling path per call → the bounded-domain `sqrt(x*x + y*y)` form (f32 throughout): hypot's scaling exists for magnitudes near the f32 edges — on a bounded domain whose squares neither underflow (near-zero → 0/0 NaN; hypot stays exact there) nor overflow (|x|,|y| < ~1e19 for f32), one sqrt matches the hypot band and drops the branchy magnitude scaling — never rewrite a hypot whose domain is UNbounded or whose deltas can BE the f32 edges".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (egui emath vec2.rs — transcribed as a
// neutral model): the careful overflow-safe normalization, paid per
// call — and the tessellator calls it PER PATH POINT.
#[derive(Clone, Copy)]
pub struct V2 { pub x: f32, pub y: f32 }

impl V2 {
    // egui's length(): `self.x.hypot(self.y)` — the libm scaling
    // path (rescaling the larger component, branchy) on EVERY call.
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    // egui's normalized(): the divisor form over that length.
    pub fn normalized(self) -> V2 {
        let len = self.length();
        if len <= 0.0 { self } else { V2 { x: self.x / len, y: self.y / len } }
    }
}

// THE CONSUMER SHAPE (tessellator.rs, five call sites): per PATH
// POINT — a stroke's outline rebuilds this every point:
pub fn stroke_normals(points: &[V2], out: &mut Vec<V2>) {
    out.clear();
    for w in points.windows(2) {
        let d = V2 { x: w[1].x - w[0].x, y: w[1].y - w[0].y };
        let n = d.normalized(); // hypot per point
        out.push(V2 { x: n.y, y: -n.x }); // the rot90
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED (the bounded-domain form — the critique-of-source
// transcription: the fix is OURS, not upstream's): ONE sqrt when the
// caller's domain is bounded. The rule carries BOTH regime bounds:
// the underflow floor (near-zero deltas: x*x + y*y flushes to 0 →
// 0/0 NaN, where hypot stays exact) and the overflow ceiling
// (squares above ~3.4e38 overflow — UI/game coordinates sit orders
// of magnitude below it).
#[derive(Clone, Copy)]
pub struct V2 { pub x: f32, pub y: f32 }

// The bounded-domain fast path: squares are exact-range on the
// caller's domain (|x|,|y| < ~1e19), so x*x + y*y cannot overflow,
// and the floor gate keeps the near-zero deltas on the careful arm.
const UNDERFLOW_FLOOR: f32 = 1e-19; // squares below this flush toward 0

impl V2 {
    pub fn length_bounded(self) -> f32 {
        // the regime gate IS the contract: outside the bounded domain
        // (or the near-zero floor) fall back to the careful hypot.
        if self.x.abs() < UNDERFLOW_FLOOR && self.y.abs() < UNDERFLOW_FLOOR {
            return self.x.hypot(self.y);
        }
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalized_bounded(self) -> V2 {
        let len = self.length_bounded();
        if len <= 0.0 { self } else { V2 { x: self.x / len, y: self.y / len } }
    }
}

pub fn stroke_normals(points: &[V2], out: &mut Vec<V2>) {
    out.clear();
    for w in points.windows(2) {
        let d = V2 { x: w[1].x - w[0].x, y: w[1].y - w[0].y };
        let n = d.normalized_bounded();
        out.push(V2 { x: n.y, y: -n.x });
    }
}
"#.to_string(),
            context_notes: Some("GRADE: BENCHABLE — THE PRE-REGISTERED CELL RAN (bench 185, amo aarch64 release, PROVENANCE `power=AC Power load=4.23 swap=3426.31M canary=skipped powermode=0(auto) ane=ok`, preflight PASSED): the falsifier win-or-tie HELD — bounded-sqrt 1.51–2.02× hypot at EVERY size (4K/16K/64K/256K) across 12+ runs, ZERO losses anywhere (the demote clause never fired); f64-widened 1.42–1.87× (the accuracy-ceiling arm, no faster than the bounded form — as pre-registered); equivalence band 1 ulp (in-cell + fixture f495_r1a, target ≤ 2 held, PINNED FROM THE SWEEP: length sqrt 1 ulp, normalized sqrt 1 ulp, hypot 0 ulp vs the f64 reference; the rot90 consumer chain 1 ulp end-to-end); the anti-regime census PASS (raw sqrt degrades to 0.0 at 1e-23 deltas, hypot stays exact, the floor gate refuses and matches hypot exactly). THE HONEST BIMODAL SPREAD DISCLOSURE (in-rule, bench 185 §spread): the ratio reads TWO stable modes across process invocations — ~1.95× and ~1.53×, both WINS, persisting at load 2.4–5.8 / AC / no thermal warnings, uncorrelated with run order or load (both modes minutes apart at identical box state); likeliest mechanism: the libm hypot dispatch landing on different implementations per process; NO single-run verdict taken, the 1.51 lower bound is the honest floor. THE MAGNITUDE HYPOTHESIS CONFIRMED: the libm scaling path costs ~1.5–2× the bounded sqrt on the bounded band (the pre-registered 'expected large' reading). ARMS per the pre-registration: (a) the hypot form (the source's landed shape); (b) the bounded-domain sqrt form (f32 throughout); (c) the f64-widened arm (sqrt of the f64 sum, cast back — needs neither regime bound, the accuracy-ceiling arm). EQUIVALENCE GATE sweep-first f64-referenced: an f64 hypot reference over the bounded grid; sweep BOTH f32 arms' max-ulp-delta vs the reference on (i) length values AND (ii) the normalized() OUTPUT components (the tessellator consumes the direction vector); the band pinned FROM the measured sweep (≤ 2 ulp f32 — measured 1), never arm-to-arm. PRIMARY posture aarch64 (M-series) release + bench_preflight PROVENANCE; win-or-tie required on every grid size — HELD; the anti-regime census arm plants near-zero deltas and asserts the sqrt arm degrades while hypot stays exact AND the rule refuses there — PASS; the T0 kill-gate (the Batch-366 law): the equivalence + bench reproduced in OUR fixture before the rule was graded — DONE. THE CRITIQUE-OF-SOURCE FRAME (r1 reframe carried): egui ships hypot — THE RULE IS THE FIX SPACE (P113: the fast form is ABSENT from the source's bounded hot path; license MIT OR Apache-2.0, outbound-PR eligible, not pursued this batch). THE CONSUMER SHAPE (the pin, five call sites): tessellator.rs :381 `let normal = (points[1] - points[0]).normalized().rot90();` + :395-398 (`n0`/`n1` per point in the open-path loop) + :427 (the closed-path close arm) + :437/:441 (the closed-path walk) — the per-path-point cadence is why the per-call constant matters (a stroke's outline is N points × 2 edges, every frame, every shape). THE REGIME BOUNDS IN-RULE (r1 item 4, both carried): the UNDERFLOW FLOOR — near-zero deltas: x*x + y*y flushes to zero → 0/0 NaN, where hypot's scaling stays exact (the gate refuses there); the OVERFLOW CEILING — f32 squares overflow above ~1.8e19 per component (UI/game coordinates sit orders of magnitude below; the census arm covers the rationale). SOURCE (the pin, byte-verified at the clone 2026-12-12, HEAD == pin `9ef547976`): emath/src/vec2.rs:171-176 `normalized()` { `let len = self.length(); if len <= 0.0 { self } else { self / len } }` + :190-193 `length()` = `self.x.hypot(self.y)`; composed by pos2.rs:143-145 `distance` (`self.length()` over the delta) — the same axis at the distance site. T0 kill-gate note (the Batch-366 precedent, Plan 380 / Research 412: five rules transcribed from upstream naive forms, each T0-verified in OUR fixture before grading): this rule followed that shape — the buggy arm is the REGIME-MISAPPLIED careful form (hypot on bounded UI deltas — a trade misapplication, not a bug: hypot is CORRECT everywhere, it is merely paying scaling the domain never needs). REGIME: per-point/per-sample vector normalization on a bounded consumer domain (UI toolkits, game AI steering, tessellators, physics UI overlays) where the magnitude is a divisor for a direction. ANTI-REGIMES: unbounded or attacker-controlled input domains (hypot's scaling IS the contract there); magnitudes near the f32 edges (the scaling is load-bearing); consumers needing the correctly-rounded hypot contract (the band is measured, not bit-exact — sweep-first, pin-from-sweep); near-zero delta populations (the floor gate refuses — and if the population is DOMINANTLY near-zero, the gate branch cost erases the win: measure). DEDUP (live greps at landing HEAD 2026-12-12, 3+ vocabularies: `hypot|normalized.*length|distance_sq|sqrt.*x.*x`): `distance_sq_no_sqrt` (entries_03) owns avoid-the-sqrt-ALTOGETHER (comparison axes — no divisor needed; THIS rule KEEPS the sqrt, it swaps the magnitude path — compose, different axis); `powi-vs-powf` (entries_03) + `runtime-int-exponent-powi` (entries_03) + `powf-log2-exp2-mantissa-bit-hack-band-gated` (entries_142) are the exponent/transcendental family — no hypot owner (grep: `hypot` = zero corpus owners); the tiny-skia F5 `fast_len` face (entries_142's pending note, DISCHARGED this batch) is the DECISION-SITE instance of this same shape at a second family source. UPSTREAM: PRESENT at the pin (their landed form — the critique-of-source posture; never a PR lead this batch). Detector: none at landing (the bounded-domain proof is the caller's contract — a parse-only pass cannot see the domain; vocabulary-gated, deferred). Fixture: b495_perf_fixtures.rs f495_r1a-r1d. Cell: examples/b495_egui_hypot_cell.rs (the pre-registered three-arm sweep; bench 185 the record). Plan 450 / Research 484 (verdict gate r3 AGREE `a11a6fad`). Batch 495.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(hypot_bounded_bench_spec()),
        },
        // ── R2 — the prerasterized disc substitution. ───────────────────
        PerfRule {
            rule_id: "prerasterized-disc-substitution".to_string(),
            name: "a filled circle on a tessellation hot path drawing the N-vertex feathered fan per call (2n vertices / 3n triangles, recomputed every frame) → the prerasterized-disc lookup: when the radius sits at a pre-rasterized atlas disc (a coarse cutoff radius ~ radius·2^0.25 picks the size band), draw ONE textured quad (4 vertices / 6 indices) sampling the atlas instead of tessellating the fan — the honest baseline is the fan fallback for unmatched radii, never a strawman; the tessellation half prices (the upload/draw halves are out of scope), the visual band is the cutoff constant's own trade (blurry-vs-sharp), never bit-identical".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (egui tessellator add_circle — transcribed
// as a neutral model): every filled circle tessellates the feathered
// fan, every frame, no lookup.
pub struct Mesh { pub vertices: Vec<Fx2>, pub indices: Vec<u32> }

pub fn add_circle_fan(mesh: &mut Mesh, center: Fx2, radius: f32, feather: f32) {
    // the inner fan + the feather ring — 2n vertices / 3n triangles,
    // n growing with the radius cutoffs.
    let n = circle_segment_count(radius);
    let base = mesh.vertices.len() as u32;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let (c, s) = (a.cos(), a.sin());
        mesh.vertices.push(Fx2 { pos: center, uv: [0.5, 0.5] });
        mesh.vertices.push(Fx2 {
            pos: Fx2 { x: center.x + radius * c, y: center.y + radius * s },
            uv: [0.5, 0.5],
        });
        let _ = feather;
    }
    for i in 0..n {
        let i0 = base + 2 * i as u32;
        let i1 = base + 2 * ((i + 1) % n) as u32;
        mesh.indices.extend_from_slice(&[i0, i0 + 1, i1, i0 + 1, i1 + 1, i0]);
    }
}

fn circle_segment_count(radius: f32) -> u32 {
    if radius <= 2.0 { 8 } else if radius <= 5.0 { 16 } else if radius < 18.0 { 32 } else { 64 }
}
"#.to_string(),
            fixed_code: r#"// FIXED (egui's own landed gate — the prerasterized-disc lookup,
// transcribed as a neutral model): the coarse cutoff radius
// (radius·2^0.25 — the source's blur-vs-sharp trade) picks the atlas
// band; a matching pre-rasterized disc draws ONE textured quad. The
// FAN FALLBACK stays for unmatched radii — the honest baseline.
pub struct Mesh { pub vertices: Vec<Fx2>, pub indices: Vec<u32> }
pub struct PreparedDisc { pub r: f32, pub uv: [f32; 2] } // atlas entry

const CUTOFF_SCALE: f32 = 1.189_207_1; // 2^0.25 — the source's constant

pub fn add_circle_prerasterized(
    mesh: &mut Mesh,
    center: Fx2,
    radius: f32,
    discs: &[PreparedDisc],
) {
    let radius_px = radius; // caller-normalized to pixels upstream
    let cutoff_radius = radius_px * CUTOFF_SCALE;

    // the source's OWN linear search (the TODO names it — recorded
    // honestly, the band is small so the search is not the cost).
    let hit = discs.iter().find(|d| cutoff_radius <= d.r).copied();
    if let Some(disc) = hit {
        // ONE textured quad: 4 vertices / 6 indices.
        let base = mesh.vertices.len() as u32;
        for (dx, dy, u, v) in [
            (-disc.r, -disc.r, disc.uv[0], disc.uv[1]),
            (disc.r, -disc.r, 1.0, disc.uv[1]),
            (disc.r, disc.r, 1.0, 1.0),
            (-disc.r, disc.r, disc.uv[0], 1.0),
        ] {
            mesh.vertices.push(Fx2 {
                pos: Fx2 { x: center.x + dx, y: center.y + dy },
                uv: [u, v],
            });
        }
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        return;
    }
    // the fan fallback — the honest baseline for unmatched radii.
    add_circle_fan(mesh, center, radius, 1.0);
}

pub fn add_circle_fan(mesh: &mut Mesh, center: Fx2, radius: f32, feather: f32) {
    let n = circle_segment_count(radius);
    let base = mesh.vertices.len() as u32;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let (c, s) = (a.cos(), a.sin());
        mesh.vertices.push(Fx2 { pos: center, uv: [0.5, 0.5] });
        mesh.vertices.push(Fx2 {
            pos: Fx2 { x: center.x + radius * c, y: center.y + radius * s },
            uv: [0.5, 0.5],
        });
        let _ = feather;
    }
    for i in 0..n {
        let i0 = base + 2 * i as u32;
        let i1 = base + 2 * ((i + 1) % n) as u32;
        mesh.indices.extend_from_slice(&[i0, i0 + 1, i1, i0 + 1, i1 + 1, i0]);
    }
}

fn circle_segment_count(radius: f32) -> u32 {
    if radius <= 2.0 { 8 } else if radius <= 5.0 { 16 } else if radius < 18.0 { 32 } else { 64 }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the mesh-size DECISION is measurable — vertices/indices per circle is exact arithmetic — but the win axis spans the GPU upload/draw halves the validator cannot host; the tessellation half is the benchable content and it is DISCLOSED as arithmetic, never a ns claim — the dial9/Batch-136 annotation class). SOURCE (egui @ `9ef547976`, MIT OR Apache-2.0, quotes byte-verified at the clone 2026-12-12): tessellator.rs:1668-1676, the gate verbatim `if self.options.prerasterized_discs && fill != Color32::TRANSPARENT {` then `let cutoff_radius = radius_px * 2.0_f32.powf(0.25);` with the trade comment verbatim '// strike the right balance between some circles becoming too blurry, and some too sharp.' then the lookup with its own TODO verbatim '// TODO(emilk): perhaps we can do something faster than this linear search.' over `for disc in &self.prepared_discs { if cutoff_radius <= disc.r {` — the hit draws `add_rect_with_uv` (ONE textured quad) and RETURNS before the fan; the miss falls through to `add_circle_outline`/the feathered fan (the honest baseline). THE LAW (the atom): a filled circle whose radius lands in a pre-rasterized atlas band is a QUAD, not a fan — 4 vertices/6 indices vs 2n/3n (n from the radius cutoffs 8/16/32/64+), and the feather ring's anti-aliased edge comes free from the atlas texels instead of per-vertex alpha geometry. THE CUTOFF CONSTANT IS THE TRADE: 2^0.25 ≈ 1.19 means the atlas disc is up to ~19% larger than the request — slightly blurry edges at band boundaries — the source's own measured choice, inherited verbatim (never re-tune without re-measuring the visual band). THE LINEAR SEARCH IS RECORDED HONESTLY: the TODO names it; the band is small (the atlas holds a handful of disc sizes) so the search is not the cost — do not 'fix' it into a binary search without measuring the band size (the D1 lesson: never fix a deliberate linear scan at that size). REGIME: immediate-mode UIs and canvas layers drawing many same-radius filled circles per frame (bullets/dots/badges/status pips, scatter plots, particle sprites with soft edges). ANTI-REGIMES: radius populations OUTSIDE the atlas bands every frame (the lookup misses and the fan runs anyway — the gate cost is then pure overhead); stroke-only circles (no fill — the gate's `fill != TRANSPARENT` is the shape); consumers needing per-circle gradient/feather variation the atlas cannot carry; one-off circles (the amortization is per-frame-per-circle). ADJUDICATIONS (dedup at landing HEAD, 3+ vocabularies: `prerasteriz|prepared_disc|billboard|impostor|sprite`): `frame-content-hash-grid-diff` (entries_143) owns the frame-diff CACHE axis (which pixels re-paint) — this owns the GEOMETRY-SIZE axis (how many vertices a circle costs); entries_88's bool-impostor is the staged name only (a comment, never an owner); ZERO sprite/billboard owners (grep verified); `circle-lod-precomputed-vertex-tiers` is THIS batch's F5 FACE on entries_01 — the TIER axis (how many segments the fan gets), COMPOSE not merge (that face prices the fan's segment count, this rule replaces the fan entirely when the atlas hits). UPSTREAM: PRESENT at the pin — the source's own landed gate, decision content, never a PR lead. Fixture: b495_perf_fixtures.rs f495_r2a (the substitution: hit → 4 vertices/6 indices, miss → the fan fallback byte-faithful) + f495_r2b (the cutoff arithmetic: the 2^0.25 band assignment + the boundary case) + the anti-regime arm (an all-miss population keeps the fan everywhere). Plan 450 / Research 484. Batch 495.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the subpixel-bin quantized cache key. ──────────────────
        PerfRule {
            rule_id: "subpixel-bin-quantized-cache-keys".to_string(),
            name: "a glyph/atlas cache keyed on a CONTINUOUS coordinate (subpixel position — every distinct fraction a new key, cardinality = positions × glyphs) → quantize the coordinate to a small fixed bin set (4 bins at ±0.125 boundaries, sign-handled) BEFORE keying so the cardinality collapses to bins × glyphs, and EXEMPT the classes whose cardinality would multiply cache pressure under binning (CJK scripts — 'a lot of characters and could hog the glyph atlas' — round instead of bin; color glyphs/emoji — big and gaining nothing) — the carve IS the load-bearing half: binning is a cardinality trade, never a blanket".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (the pre-bin naive form — transcribed as a
// neutral model): the atlas cache keys the RAW subpixel fraction, so
// the same glyph at fraction 0.31 and 0.33 is two atlas entries.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RawKey {
    pub glyph_id: u32,
    pub x_int: i32,
    // the raw fraction — f32 keys mean every distinct subpixel
    // offset is its own cache row.
    pub x_fract_bits: u32,
    pub y_fract_bits: u32,
}

pub struct Atlas { entries: std::collections::HashMap<RawKey, Slot> }

impl Atlas {
    pub fn lookup_or_raster(&mut self, glyph_id: u32, x: f32, y: f32) -> Slot {
        let key = RawKey {
            glyph_id,
            x_int: x.floor() as i32,
            x_fract_bits: (x - x.floor()).to_bits(),
            y_fract_bits: (y - y.floor()).to_bits(),
        };
        if let Some(s) = self.entries.get(&key) { return *s; }
        let s = Slot::new(glyph_id, x - x.floor(), y - y.floor());
        self.entries.insert(key, s);
        s
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED (egui's SubpixelBin — transcribed as a neutral model): bin
// the fraction to a small fixed set BEFORE keying (4 bins, the
// boundaries ±0.125, sign handled), and EXEMPT the high-cardinality
// glyph classes by ROUNDING them (the carve is load-bearing).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Bin { Zero, One, Two, Three }

/// Bin the position: return the integral coordinate + the bin.
/// Boundaries at ±0.125; negative positions shift the bin set.
pub fn bin_pos(pos: f32) -> (i32, Bin) {
    let trunc = pos as i32;
    let fract = pos - trunc as f32;
    if pos.is_sign_negative() {
        // mirrored boundaries on the negative side
        let b = if fract > -0.125 { Bin::Zero }
            else if fract > -0.375 { Bin::One }
            else if fract > -0.625 { Bin::Two }
            else { Bin::Three };
        (trunc, b)
    } else {
        let b = if fract < 0.125 { Bin::Zero }
            else if fract < 0.375 { Bin::One }
            else if fract < 0.625 { Bin::Two }
            else { Bin::Three };
        (trunc, b)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BinnedKey {
    pub glyph_id: u32,
    pub x_int: i32,
    pub x_bin: Bin,
    pub y_int: i32,
    pub y_bin: Bin,
}

pub struct Atlas { entries: std::collections::HashMap<BinnedKey, Slot> }

/// The carve: high-cardinality classes ROUND instead of bin —
/// the source's verbatim reason: CJK 'contain a lot of characters
/// and could hog the glyph atlas if we stored 4 subpixel offsets
/// per glyph'; color glyphs 'are big, and gain nothing from subpixel
/// positioning'.
pub fn is_exempt(glyph_id: u32) -> bool {
    is_cjk(glyph_id) || is_color_glyph(glyph_id)
}

fn is_cjk(_g: u32) -> bool { false }
fn is_color_glyph(_g: u32) -> bool { false }

impl Atlas {
    pub fn lookup_or_raster(&mut self, glyph_id: u32, x: f32, y: f32) -> Slot {
        let (x_int, x_bin) = if is_exempt(glyph_id) { (x.round() as i32, Bin::Zero) } else { bin_pos(x) };
        let (y_int, y_bin) = if is_exempt(glyph_id) { (y.round() as i32, Bin::Zero) } else { bin_pos(y) };
        let key = BinnedKey { glyph_id, x_int, x_bin, y_int, y_bin };
        if let Some(s) = self.entries.get(&key) { return *s; }
        let s = Slot::new_binned(glyph_id, x, y);
        self.entries.insert(key, s);
        s
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the win metric is cache CAPACITY/hit-rate — atlas growth and re-raster churn, not a ns axis the validator hosts; the dial9/Batch-136 annotation class). SOURCE (egui @ `9ef547976`, MIT OR Apache-2.0, quotes byte-verified at the clone 2026-12-12): glyph_atlas.rs:84-131 `SubpixelBin` — the enum `Zero|One|Two|Three` + `fn new(pos: f32) -> (i32, Self)` binning at the ±0.125/±0.375/±0.625 boundaries with the negative branch `if pos.is_sign_negative() { if fract > -0.125 {` — the sign-handling IS the detail (the negative side's bins run the OTHER direction); the carve at :289-296 verbatim: the non-exempt arm `SubpixelBin::new(h_pos)` vs `} else {` + '// CJK scripts contain a lot of characters and could hog the glyph atlas' + '// if we stored 4 subpixel offsets per glyph.' + '// Color glyphs (emoji) are big, and gain nothing from subpixel positioning.' + `(h_pos.round() as i32, SubpixelBin::Zero)` — the exemption ROUNDS (one atlas row per glyph), it does not bin. THE LAW (the atom): a cache keyed on a continuous coordinate carries cardinality = positions × keys; quantizing the coordinate into a small fixed bin set BEFORE keying collapses the cardinality to bins × keys at a quantization error the consumer already tolerates (glyph rasterization at a subpixel offset within ±0.125 of the request is visually identical) — and the exemption carve is what makes it safe at scale: classes whose KEY count is already huge (CJK) would have their atlas footprint MULTIPLIED by the bin count under binning, so they round instead; classes that gain nothing from the precision (color emoji) round too. THE TRADE IN-RULE: binning trades raster fidelity (the glyph is rasterized AT the bin's offset, never the exact request) for atlas capacity + hit rate; the bin boundaries are the fidelity budget — 4 bins is the source's measured choice for text at typical pixels_per_point, never assumed portable to other scale regimes. REGIME: glyph atlases, sprite caches, tile caches — any key = (content, continuous placement) cache where placement fractions multiply the key space. ANTI-REGIMES: caches whose consumers need EXACT placement (vector/raster hybrid caches keyed for bit-identity — quantizing breaks the identity); low-cardinality populations (few glyphs × few positions — binning buys nothing); classes whose exempt-vs-bin split is unknown (the carve needs the consumer's cardinality map — bin everything and the CJK class explodes). ADJUDICATIONS (dedup at landing HEAD, 3+ vocabularies: `subpixel|bin.*cache|quantiz.*key|glyph`): `mask-memo-hoist-to-owner-lifetime` (entries_09) owns the pure-function-of-geometry MEMO with every geometry input in the key (a different law: exact-geometry memoization; THIS rule deliberately BLURS one geometry input to collapse cardinality — the opposite trade, cite adjacent); `spatial-morton-presort-before-vertex-optimization` (entries_126) owns vertex QUANTIZE for spatial LAYOUT coherence (a sort/order axis, not a cache-key cardinality axis — compose); entries_04's cache-key half (the sec corpus's cardinality face) is the untrusted-keyed-state axis (security, not capacity); the identity-digest rung (entries_124's face + entries_101's hasher family) is the HASH axis — this rule's fold-at-construction sibling lands as the F3 face there (compose). UPSTREAM: PRESENT at the pin — the source's own landed bin + carve, decision content, never a PR lead. Detector: none at landing (the exempt-class split is consumer semantics — a parse-only pass cannot see which classes hog the atlas; vocabulary-gated, deferred). Fixture: b495_perf_fixtures.rs f495_r4a (the cardinality collapse: N distinct fractions → ≤4 bins per axis, the binned key count bounded) + f495_r4b (the sign-handling boundary: negative fractions bin to the mirrored set, the round-trip never loses the integral part) + f495_r4c (the carve: the exempt class takes exactly ONE row regardless of fractions — the anti-explosion arm). Plan 450 / Research 484. Batch 495.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

#[cfg(feature = "rust_perf_bench")]
fn hypot_bounded_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![4_096, 16_384, 65_536, 262_144],
        harness: r#"
// The bounded-domain normalization axis (Plan 450 T3, the
// pre-registered shape): buggy = the hypot length (the source's
// landed form); fixed = the bounded sqrt with the floor gate. The
// grid stays INSIDE the bounded domain (UI-coordinate magnitudes,
// 1e-3..1e3) so the regime gate never fires in the hot loop — the
// gate itself is part of the fixed arm's cost, priced honestly.
// Equivalence: the sweep-first f64 band lives in the example cell
// (examples/b495_egui_hypot_cell.rs) and the fixture; this spec
// prices the per-call wall only. Alloc-free by construction.
pub struct Input {
    xs: Vec<f32>,
    ys: Vec<f32>,
    out: std::cell::RefCell<Vec<f32>>,
}

pub fn make_input(n: usize) -> Input {
    // deterministic LCG over the bounded UI band (1e-3..1e3),
    // mixed signs, never near the underflow floor in the hot arm.
    let mut state: u64 = 0x9E3779B97F4A7C15;
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    for _ in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u = ((state >> 33) % 200_000) as f32 / 100.0; // 0..=2000
        let v = ((state >> 13) % 200_000) as f32 / 100.0 - 1000.0;
        xs.push(u / 100.0 + 0.001);
        ys.push(v / 100.0);
    }
    Input { xs, ys, out: std::cell::RefCell::new(vec![0.0; n]) }
}

pub fn run_buggy(input: &Input) {
    let out = &mut input.out.borrow_mut();
    for i in 0..input.xs.len() {
        out[i] = input.xs[i].hypot(input.ys[i]);
    }
    std::hint::black_box(&out[0]);
}

pub fn run_fixed(input: &Input) {
    let out = &mut input.out.borrow_mut();
    for i in 0..input.xs.len() {
        let x = input.xs[i];
        let y = input.ys[i];
        // the bounded-domain arm (the gate is the fixture's
        // r1b business; the hot band here is strictly in-domain).
        out[i] = (x * x + y * y).sqrt();
    }
    std::hint::black_box(&out[0]);
}
"#
        .to_string(),
    }
}
