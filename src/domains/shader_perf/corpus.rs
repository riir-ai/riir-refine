//! The `shader_perf` seed corpus (Plan 134 T1.2/T1.3).
//!
//! The original nine rules: one bounded (loop-guard, proposer-backed), one two-regime
//! (explicit-LOD, suggest-only v1 — the LOD is reconstructible only in the
//! screen-space-uniform class), one decision (branch-divergent-select,
//! suggest-only forever by the DL3059 refusal), one suggest-lean
//! (const-fold), three Class B annotations, one corpus-only entry
//! (`invariant-recompute-to-varying` — not line-expressible in v1; the
//! fixture pair exists for retrieval, the scanner pattern waits for a real
//! buggy file to widen it, the `wgsl_scan` precedent), and one numerics
//! annotation (`pow-square-undefined-negative-base` — the WGSL
//! pow(negative-base) indeterminacy class; Batch 450 R1, the glsl-studies
//! distill lead, Plan 437 / Research 470).
//!
//! ## Dedup ledger (T1.1, checked against the LIVE corpora 2026-09-16)
//!
//! - `uniform-struct-tail-pad` (Proposal 014's seed candidate) did NOT
//!   ship as a new entry: `kernel_opt`'s `pad-uniform-pod` family owns the
//!   uniform-layout territory (compute-side authored, render-side shapes
//!   are the same layout question) — the citation/rider disposition the
//!   proposal predicted.
//! - `render-adjacent-compute-workgroup-size` (Proposal 014's Class B
//!   candidate) did NOT ship: `kernel_opt`'s
//!   `row-dot-split-inner-axis-block-reduce` already fires on
//!   `@workgroup_size(1…)` — a second pattern on the same textual tell
//!   would double-cite every post-process pass. The kernel scanner's
//!   findings stand; this domain adds nothing there.
//! - RECORDED-NOT-GRADED (Batch 501 slice 2 annotation, Research 507's
//!   faces pool, webgpu-virtual-mesh @ 563e2b04): the WORKGROUP-UNIFORM
//!   direct storage load (SGPR scalarization) — vis_tri_cull.wgsl:144-145
//!   '// Direct workgroup-uniform scalar load into SGPRs -> saves 1
//!   `workgroupBarrier()` + 24 VGPRs!' + 'let vis = tVisible[visIdx];'
//!   (a `var<storage, read>` load at a workgroup-uniform address, one
//!   lane's read scalarized for the whole workgroup). No rule: the win
//!   is BACKEND-SPECIFIC (the research note's own caveat — per-backend
//!   re-verification IS the decision content: Metal/AMD-class scalar
//!   paths differ from NVIDIA's), the source marks nothing per-backend,
//!   and no fleet validator hosts the register/barrier counter that
//!   would price it. A rule lands the day a backend-verified cell
//!   exists.
//!
//! ## The `shader_concept` field carries the two-regime annotations
//!
//! The `context_notes` machinery (Bench 013) reaches the consumer through
//! `ShaderRule`'s concept text — every suggest-only rule's concept names
//! the regime in which the fix would be WRONG, so the annotation rides the
//! citation itself (the `HealEntry::context_notes` default of `None` is
//! correct here: these rules are unconditional *findings*, and the DECISION
//! text is the payload).

use super::{ShaderFamily, ShaderRule};

/// The seed corpus (BLAKE3-committable, freeze/thaw-ready — the shared
/// `Corpus<ShaderPerfDomain>` substrate).
#[derive(Debug, Clone)]
pub struct ShaderSeedCorpus {
    /// The entries.
    pub entries: Vec<ShaderRule>,
}

/// Positional shorthand (the docker/dist convention — the dashboard's
/// count needle is the four-space-indented `rule(` call).
/// ⛔ Never quote the needle VERBATIM in a comment: the corpus-stats
/// source-walk counts raw substring matches, so a comment carrying the
/// literal four-spaces-then-`rule(` counts itself (the 09-23 doc-sync
/// finding — walked 9 vs runtime 8 until this reword).
#[allow(clippy::too_many_arguments)]
fn rule(
    rule_id: &str,
    shader_concept: &str,
    buggy_code: &str,
    fixed_code: &str,
    family: ShaderFamily,
) -> ShaderRule {
    ShaderRule {
        rule_id: rule_id.to_string(),
        shader_concept: shader_concept.to_string(),
        buggy_code: buggy_code.to_string(),
        fixed_code: fixed_code.to_string(),
        family,
    }
}

/// Build the seed corpus.
#[must_use]
#[allow(clippy::too_many_lines)] // the corpus is data — the length IS the content
pub fn build_shader_seed_corpus() -> ShaderSeedCorpus {
    ShaderSeedCorpus {
        entries: vec![
            // ── Class A: bounded-fix core ────────────────────────────────
            rule(
                "unbounded-render-loop-guard",
                "A loop/while(true) in a @vertex/@fragment function with NO break token is provably unbounded at the text level — the TDR (timeout-detection-recovery) class that hangs the GPU on a driver-bounced iteration count, and the mint gate's 'loop caps' verbatim. Bounded fix: an iteration-count guard that breaks BEFORE the u32 wrap (a wrapping counter un-bounds the loop again at 2^32).",
                "@fragment\nfn march(uv: vec2<f32>) -> vec4<f32> {\n  loop {\n    let p = sample_scene(uv);\n    if (p.w < 0.001) { }\n    uv = uv + vec2<f32>(0.01, 0.0);\n  }\n  return vec4<f32>(uv, 0.0, 1.0);\n}",
                "@fragment\nfn march(uv: vec2<f32>) -> vec4<f32> {\n  var guard: u32 = 0u;\n  loop {\n    guard = guard + 1u;\n    if (guard >= 256u) { break; }\n    let p = sample_scene(uv);\n    if (p.w < 0.001) { }\n    uv = uv + vec2<f32>(0.01, 0.0);\n  }\n  return vec4<f32>(uv, 0.0, 1.0);\n}",
                ShaderFamily::LoopBoundedness,
            ),
            rule(
                "loop-carried-sample-to-explicit-lod",
                "textureSample inside a potentially-unbounded loop in a @fragment function: implicit derivatives are implementation-defined WGSL where the trip count is non-uniform (per-pixel divergence). TWO-REGIME — explicit-LOD (textureSampleLevel) is semantics-preserving ONLY where the LOD is reconstructible (the screen-space-uniform / fullscreen-quad class, LOD 0); everywhere else the substitution GUESSES the LOD and is a visual break wearing a perf fix's clothes. v1 ships the citation with this annotation; the bounded proposer is refused on the non-reconstructible shapes (the guessed-lod-substitution refusal). FACE (Batch 503 slice 1, Plan 481 / Research 509 SP3, count-neutral — the PINNED-MARCH-MIP twin, SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, quotes byte-verified at the pin 2026-12-13): when the loop's samples ARE explicit-LOD (this annotation's advice followed) and the loop's steps COMPARE samples against each other (solidity latches, span tests), read the whole marched field at ONE PINNED level computed ONCE outside the loop — march.wgsl 'm.march_lod = floor(m.lod + 0.5);', every in-loop depth/coverage fetch passing it — while the EXACT level goes only to the fetches whose value is consumed directly (the winning texel's albedo/normal, 'out.a = textureSampleLevel(atlas_albedo, atlas_sampler, auv, m.layer, m.lod)'). THE AXIS THIS FACE ADDS: the owner flags implicit-vs-explicit LOD under the derivative hazard; the face adds the CONSISTENCY + derivation-count axis — one pinned level is one cache working set and one derivation (computed once outside the loop, never re-derived per fetch); mixed-mip corruption of cross-step comparisons (a coarse read unlatching a fine read's solid) is the INFERRED mechanism, unmeasured in the source — the source's only level experiment says the OPPOSITE direction is safe ('moving it a level either way changed nothing measurable on the opaque crowns', RESULTS-march.md, i.e. the pinned level's rounding is not picture-bearing, which is what makes the pin FREE), and the discipline lands as decision content, not a measured defect class. GRADE NOTE (verdict r1, recorded): the standalone-rule promotion was REFUSED at the batch verdict — the plan's T1 conditional ('mechanically distinct at the body read') was met by inference alone, the write-down law holds, and SP3 ships as THIS face only. FACE (Batch 626a, Plan 635 T2 / Research 639 wave-2, count-neutral — the REFRACTION-FOOTPRINT instance, the uvea foreplay-eyes eye stack @ 34699c2f2e6b MPL-2.0, quotes byte-verified at the pin 2026-12-28): a sample through a REFRACTING/curved interface picks its level ANALYTICALLY from the ray's own footprint stretch, never a guessed constant (this owner's refused substitution class refined) and never implicit derivatives — which the conditional sample has already made undefined ('if (o.clear <= 0.0) { return o; }' — eye.wgsl:59, the branch-divergent-sample-select shape; the iris sample sits behind it at :63-66). Verbatim, eye.wgsl:62: 'let level = max(log2(px / fall * size / (2.0 * wide)), 0.0);' — px the pixel's width at the dome (the caller passes it, :33 'px: a pixel's width there'), fall the refracted ray's z-fall ('let fall = max(-t.z, 0.08);' :61 — a grazing refracted ray spreads the pixel footprint by 1/fall, and the 0.08 floor caps the stretch demand at 12.5x), size the texture dimension, 2.0*wide the iris map's world span — texel size = span/size, footprint = px/fall, level = log2 of the ratio, max-clamped at 0 (never finer than mip 0). THE FACE'S AXES: (a) the level's footprint source is the SAMPLING SURFACE's geometry the shader already computed — the direct read beside it carries NO stretch ('max(log2(px * size / 6.3), 0.0)' — the white of the eye, :52), the refracted read carries the ÷fall form — not the screen-space derivative (undefined here) and not a constant; (b) the companion slope taps ride the SAME level's texel size ('let e = exp2(level) / size;' :64 — one level derivation serves the color read AND both offset normal taps, no mip mixing between them). Compose: the owner owns explicit-vs-implicit legality; branch-divergent-sample-select owns the conditional-sample hazard that FORCES explicit here; this face names WHERE the correct level value comes from when the geometry, not the screen, owns the footprint. Batch 626a.",
                "@fragment\nfn glow(t: texture_2d<f32>, s: sampler, uv: vec2<f32>) -> vec4<f32> {\n  var acc = vec4<f32>(0.0);\n  var i = 0u;\n  loop {\n    i = i + 1u;\n    if (i >= 64u) { break; }\n    let off = f32(i) * 0.003;\n    acc = acc + textureSample(t, s, uv + vec2<f32>(off, 0.0));\n  }\n  return acc / 64.0;\n}",
                "@fragment\nfn glow(t: texture_2d<f32>, s: sampler, uv: vec2<f32>) -> vec4<f32> {\n  var acc = vec4<f32>(0.0);\n  var i = 0u;\n  loop {\n    i = i + 1u;\n    if (i >= 64u) { break; }\n    let off = f32(i) * 0.003;\n    // explicit LOD 0: valid ONLY in the screen-space-uniform class —\n    // annotate + verify the scene is a fullscreen quad before taking.\n    acc = acc + textureSampleLevel(t, s, uv + vec2<f32>(off, 0.0), 0.0);\n  }\n  return acc / 64.0;\n}",
                ShaderFamily::SampleBudget,
            ),
            // ── Batch 503 slice 1 (Plan 481 / Research 509, the
            // SmartImposter impostor family @ a7097fd79) ─────────────────
            rule(
                "march-coverage-once-per-crossing",
                "THE DECISION SOURCE (Research 509 SP2, SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, quotes byte-verified at the pin 2026-12-12): a parallax/occlusion march that tests COVERAGE (an occupancy texel against an acceptance threshold) decides it ONCE PER CROSSING — one per-pixel threshold drawn per frame, and the coverage read spent only at the BINARY-REFINED hit — never per march step. Per-step testing biases to the max-along-path (every step that grazes foliage passes, so crowns read too dense and shadows read solid) AND costs a fetch per step; the source measured the deterministic alternative REJECTED: m16_nochance (heaviest frame + coverage over a half instead of chance) changed the picture by 3.37 against m09 and was NO faster (RESULTS-march.md). Verbatim, forest/march.wgsl — the ONE threshold per pixel per frame: 'm.thr = mix(0.03, 0.97, rnd01(hash2(px) ^ pcg(frame.counters.x * 7919u + plant * 104729u)));' and the ONCE-PER-CROSSING spend — the coverage read runs only at the refined hit of a front-crossing latch ('if (coverage_at(m, cell, sc.xy) > m.thr) { return Hit(true, hi, sc.xy); }' inside march_frame, after the 6-halving refinement, under 'front-crossings-only (empty→solid latch)' from the file header). THE AXIS THIS RULE OWNS: WHERE the coverage fetch is spent (once per crossing, at the refined surface) and HOW the accept/reject threshold is drawn (one stochastic per-pixel value per frame — temporal accumulation averages the draw) — a sampling-COUNT + statistics axis, NOT the loop-carried-sample-to-explicit-lod owner's derivative/LOD-safety axis (the march here already samples explicit LODs) and NOT the fragment-sample-budget per-fn count. ANTI-REGIME: a march whose per-step quantity is the DISTANCE FIELD itself (SDF/depth stepping — every step IS the measurement; this rule governs the binary coverage QUESTION asked about a candidate hit); single-frame renders with no accumulation (a stochastic threshold flickers frame to frame — blend or fix the threshold there); fields where a per-step occupancy answer feeds integration (transmittance accumulation IS the per-step work). Suggest-only (quality+perf decision content — no validator hosts the picture-difference axis, the dial9/Batch-136 annotation class); no scanner pattern (march-architecture rule, corpus + fixtures authoritative — the B501s2 R12 precedent). Plan 481 / Research 509. Batch 503 slice 1.",
                "// THE DEFECT: coverage tested at EVERY march step — a fetch
// per step, and the max-along-path bias (every foliage-grazing step
// passes): crowns too dense, shadows solid.
fn march(m: Ctx, cell: vec2f, A: vec3f, B: vec3f, t0: f32, t1: f32) -> Hit {
  let steps = 24;
  let dt = (t1 - t0) / f32(steps);
  for (var i = 0; i < steps; i++) {
    let t = t0 + dt * f32(i);
    let s = A + B * t;
    // per-step coverage question — wrong statistics AND a fetch/step:
    if (coverage_at(m, cell, s.xy) > m.thr) { return Hit(true, t, s.xy); }
  }
  return Hit(false, 0.0, vec2f(0.0));
}
// ...and a FIXED threshold (0.5): deterministic, no per-frame draw.
let thr = 0.5;",
                "// THE FIX: front-crossing latch + binary refinement, coverage
// asked ONCE at the refined hit; ONE per-pixel threshold drawn per
// frame (temporal accumulation averages the draw).
fn march(m: Ctx, cell: vec2f, A: vec3f, B: vec3f, t0: f32, t1: f32) -> Hit {
  let steps = 24;
  let dt = (t1 - t0) / f32(steps);
  var t_prev = t0;
  var inside = false;
  for (var i = 0; i <= steps; i++) {
    let t = t0 + dt * f32(i);
    let sol = solid(m, cell, A + B * t);
    if (inside || i == 0) { inside = sol; t_prev = t; continue; }
    if (sol) {
      var lo = t_prev; var hi = t;
      for (var k = 0; k < 6; k++) { // refine the crossing
        let mid = 0.5 * (lo + hi);
        if (solid(m, cell, A + B * mid)) { hi = mid; } else { lo = mid; }
      }
      let sc = A + B * hi;
      // ONE coverage read, at the refined hit, against the frame's draw:
      if (coverage_at(m, cell, sc.xy) > m.thr) { return Hit(true, hi, sc.xy); }
      inside = true;
    }
    t_prev = t;
  }
  return Hit(false, 0.0, vec2f(0.0));
}
// one stochastic threshold per pixel per frame, drawn outside the loop:
let thr = mix(0.03, 0.97, rnd01(hash2(px) ^ pcg(frameCount * 7919u + plant * 104729u)));",
                ShaderFamily::SampleBudget,
            ),
            rule(
                "march-slab-clamp-step-range",
                "THE DECISION SOURCE (Research 509 SP4, SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, quotes byte-verified at the pin 2026-12-12): a march over a bounded span whose SAMPLE DOMAIN carries a second, TIGHTER bound — per-cell/per-frame bounds data — clamps the LOOP INDICES to the sub-slab before stepping (exact i_first/i_last from the ray∩sub-box interval, ±1 step margin for the filtered reads at the boundary) instead of marching [0, N] and testing containment per step; the perpendicular axes EARLY-OUT (ray parallel to an axis outside the slab = no hit, one comparison) instead of relying on per-sample rejection. The outer span (ray∩domain) stays the analytical-span-bound owner's (volume-march-analytical-span-bound — compose, never merge: that owner computes tNear/tFar once; THIS clamps the already-bounded march to the data-driven sub-domain at step-index granularity). Verbatim, forest/march.wgsl march_frame — the sub-box slab solve then the index clamp: 'near = max(near, min(ta, tb)); far = min(far, max(ta, tb));' + 'if (!(near <= far)) { return Hit(false, ...); }' + 'i_first = max(i32(floor((near - t0) / dt)) - 1, 0); i_last = min(i32(ceil((far - t0) / dt)) + 1, steps);' (the ±1 margin because the bounds/coverage reads are filtered — the texel's support reaches past the box edge) — then the loop runs 'for (var i = i_first; i <= i_last; i++)'. The parallel-axis containment ('if (abs(B[k]) < 1e-9) { if (A[k] + B[k]*t0 < fb.lo[k] || ...) return miss; }') kills ray-parallel misses in one compare. Measured: the bounds skip family held hits byte-identical — m05/m07/m09 all '0.00 against m02', and m17's counters price the class: depth reads −15 to −17%, march steps −21 to −24%, hits identical (RESULTS-march.md). ANTI-REGIME: no sub-domain data exists (the outer span is all the march has — the span-bound owner's shape); unfiltered point lookups at the boundary (drop the ±1 margin only with PROOF the lookup is point-exact); sub-domain finer than a step (the clamp degenerates to the loop itself). Suggest-only (no validator hosts step counts — the dial9/Batch-136 annotation class); no scanner pattern (needs the bounds-data relationship, corpus + fixtures authoritative). Plan 481 / Research 509. Batch 503 slice 1.",
                "// THE DEFECT: the march walks the FULL [0, N] range and lets
// per-sample tests reject the empty outside-slab steps.
fn march_frame(m: Ctx, cell: vec2f, A: vec3f, B: vec3f, t0: f32, t1: f32) -> Hit {
  let steps = clamp(i32(ceil(depthSpan / (0.8 * SHELL))), 6, 40);
  let dt = (t1 - t0) / f32(steps);
  for (var i = 0; i <= steps; i++) {           // every step, in or out
    let t = t0 + dt * f32(i);
    let s = A + B * t;
    if (!inDomain(s)) { continue; }            // rejection per sample
    if (solid(m, cell, s)) { return Hit(true, t, s.xy); }
  }
  return Hit(false, 0.0, vec2f(0.0));
}
// ray-parallel axes fall out of the per-sample test (no early-out).",
                "// THE FIX: solve the ray∩sub-box slab, clamp the indices
// (±1 margin for filtered reads), early-out the parallel axes.
fn march_frame(m: Ctx, cell: vec2f, A: vec3f, B: vec3f, t0: f32, t1: f32) -> Hit {
  let steps = clamp(i32(ceil(depthSpan / (0.8 * SHELL))), 6, 40);
  let dt = (t1 - t0) / f32(steps);
  let fb = frameBox(m, cell);
  var near = t0; var far = t1;
  for (var k = 0; k < 3; k++) {
    if (abs(B[k]) < 1e-9) {                    // parallel: containment once
      if (A[k] + B[k] * t0 < fb.lo[k] || A[k] + B[k] * t0 > fb.hi[k]) {
        return Hit(false, 0.0, vec2f(0.0));
      }
    } else {
      let ta = (fb.lo[k] - A[k]) / B[k];
      let tb = (fb.hi[k] - A[k]) / B[k];
      near = max(near, min(ta, tb));
      far = min(far, max(ta, tb));
    }
  }
  if (!(near <= far)) { return Hit(false, 0.0, vec2f(0.0)); }
  let i0 = max(i32(floor((near - t0) / dt)) - 1, 0);  // ±1: filtered reads
  let i1 = min(i32(ceil((far - t0) / dt)) + 1, steps);
  for (var i = i0; i <= i1; i++) {
    let t = t0 + dt * f32(i);
    if (solid(m, cell, A + B * t)) { return Hit(true, t, (A + B * t).xy); }
  }
  return Hit(false, 0.0, vec2f(0.0));
}",
                ShaderFamily::Raymarch,
            ),
            rule(
                "march-handover-shared-random-channel",
                "THE DECISION SOURCE (Research 509 SP5, SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, quotes byte-verified at the pin 2026-12-12): when two LOD bands HAND A PLANT OVER per pixel (mesh pass → impostor march, impostor → far-field stand-in), BOTH passes consult the SAME per-pixel random channel with the same seed so the per-pixel answer flips representation exactly once — a dissolve where one band's shader answers and the other's discards, with no pixel double-drawn and none dropped. Sharing the channel (same hash inputs: pixel, plant id, channel index) is what makes the handover invisible; per-pass random numbers make the flip flicker (band A shows mesh where band B drew impostor in the same frame and vice versa — the seam swims). Verbatim, forest/march.wgsl — the march discards where the mesh pass took the pixel, on the SAME channel-1 number the mesh pass used: '// the mesh copy shows here (the mesh pass's own test, the same number)' + 'if (v.misc.z > 0.0 && plant_lod_rand(px, plant, 1u) < v.misc.z) { discard; }' — and the pick threshold rides channel 3 of the same plant-keyed generator ('let xi = plant_lod_rand(px, plant, 3u);' feeding pick_frame). The file header pins the contract: 'leaves the plants inside the mesh distance to the meshes by the desktop's dissolve (channel 1 of the plant's random numbers, the same number the mesh pass uses)'. Measured: the alternative shape LOST — h06_px8_far2_band (dissolve by chance per pixel over a ±25% band instead of the shared-number switch) scored the SAME picture difference 0.15 as the hard switch and was SLOWER ('Loses: with averaged frames a hard switch shows no seam to dissolve', RESULTS-march.md) — with temporal accumulation the hard, shared-number switch is the right shape, and the band adds cost for nothing. ANTI-REGIME: bands resolved per OBJECT (whole-plant switching — no per-pixel seam exists to coordinate); single-pass pipelines (no handover, nothing to share); pipelines without temporal accumulation AND with visible per-pixel switching seams (there a genuine dissolve band may pay — measure; the source's evidence says it does not, under accumulation). Suggest-only (cross-pass decision content — no validator hosts seam visibility); no scanner pattern (needs the two passes' relationship, corpus + fixtures authoritative). Plan 481 / Research 509. Batch 503 slice 1. FACE ×2 (Batch 628d — Plan 635 T5 / Research 639, count-neutral; flora @ `71137ee97745`, license per its PROVENANCE — quotes byte-verified at the pin 2026-12-29): (1) THE BLUE-NOISE LOD TRANSITION (src/splat.rs:548-559) — the plant LOD handover inside a transition band consults ONE per-pixel R2 channel consumed identically by the CPU reference and its WGSL twin ('/// Blue-noise stochastic transition predicate (`start_m..end_m`), matching WGSL.' :548; 'let t = ((dist_m - start_m) / (end_m - start_m).max(1e-3)).clamp(0.0, 1.0); t > r2_blue_noise(px_x, px_y);' :557-558, with r2 the fixed rank-1 offsets 'v = (px_x as f32) * 0.754_877_7 + (px_y as f32) * 0.569_840_3; v - v.floor()' :543-546): the same pixel draws the same side of the band in both the CPU preview and the shader — the shared-channel half is this rule's law verbatim (same hash inputs: pixel), and the BAND half is this rule's anti-regime carve made concrete (the bounded start_m..end_m dissolve the carve names for pipelines where the band pays — flora prices it as the product's LOD feel, the carve's 'measure' clause exercised). (2) THE DITHER-FADE PARTITION PAIR (src/shaders/draw.wgsl:208-212 + :536 + :588-592 + :623-627; the threshold mechanics CORRECTED at verdict 71294e91 r1 — the impostor's info.y already carries 1−fade, so its test is the SAME threshold with the comparison inverted, never a 1−fade threshold) — the mesh-side fade discards where 'hash21(floor(pos.xy)) > fade' (dither_out, :208-212, short-circuited at fade >= 0.999) so the mesh draws hash ≤ fade; the impostor passes carry the COMPLEMENT in their varying ('o.info = vec4<f32>(f32(a.layer), 1.0 - ff.x, …)' :536 — info.y = 1 − fade) and consult the SAME hash21(floor(in.clip.xy)) channel with the comparison inverted: 'if (hash21(floor(in.clip.xy)) < 1.0 - in.info.y) { discard; }' (:590-591) — 1.0 − info.y IS fade, so the impostor discards hash < fade and draws hash ≥ fade. THE PARTITION: mesh draws hash ≤ fade, impostor draws hash ≥ fade — every pixel shows exactly one representation (up to the shared boundary value, measure-zero for an f32 hash), the cross-fade sweeping the split across the screen as fade moves; the source's own comment states the pairing: '// complement of the mesh's dither: drawn exactly where the mesh is not' (:588-589). The shared-channel + inverted-comparison pairing is the new fact (the takeover side flips the COMPARISON on the same threshold, not the threshold value — a port reading '1 − fade threshold' here would overlap-or-gap the two representations at every fade ≠ 0.5). The staging label corrected: the dither atom is flora's (draw.wgsl), never Tessera's — the plan's Tessera T5-dither tag (quoted thus at staging) misattributed the repo; this face is the corrected landing.",
                "// THE DEFECT: each pass flips representation on its OWN
// random number — the seam swims (A draws mesh where B drew
// impostor in the same frame, and vice versa).
// mesh pass:
if (rnd01(hash(px, plant) ^ meshSeed) < meshShare) { drawMesh(); }
// impostor pass (different seed, different channel):
if (rnd01(hash(px, plant) ^ marchSeed) < meshShare) { discard; }",
                "// THE FIX: ONE shared per-pixel channel, same seed both
// sides — the flip happens in exactly one pass per pixel.
// mesh pass:
if (plantRand(px, plant, 1u) < meshShare) { drawMesh(); }
// impostor pass: the SAME channel-1 number, the mesh pass's own test:
if (plantRand(px, plant, 1u) < meshShare) { discard; }
// (the march's own pick threshold rides a DIFFERENT channel: 3u)
let xi = plantRand(px, plant, 3u);",
                ShaderFamily::BranchCoherence,
            ),
            rule(
                "march-stochastic-view-pick-not-blend",
                "THE DECISION SOURCE (Research 509 SP1, SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, quotes byte-verified at the pin 2026-12-12): a per-pixel multi-view atlas sample (the N nearest atlas frames around a ray) PICKS ONE frame stochastically — weights SHARPENED to the fourth power, normalized, the draw spent against the cumulative weights — and lets TEMPORAL ACCUMULATION average the choice across frames, never blending the views in one frame. Blending N misaligned parallax views smears (each view's depth field disagrees with its neighbors' — the blended surface is a ghost of three surfaces at once); the sharpened-weights draw keeps every pixel on ONE view per frame while the per-pixel draw varies smoothly across the screen (neighboring pixels pick adjacent views), so accumulation converges to the weighted blend WITHOUT ever paying N fetches per frame. Verbatim, forest/march.wgsl pick_frame — the sharpened weights and the stochastic draw: 'w = w * w; w = w * w; w = w / (w.x + w.y + w.z);' (the w⁴ sharpening) then 'if (xi < w.x) { return c0; } if (xi < w.x + w.y) { return base + vec2f(1.0, 0.0); } return base + vec2f(0.0, 1.0);' — ONE frame returned per pixel per frame, xi the plant's per-pixel random channel 3 ('let xi = plant_lod_rand(px, plant, 3u);'); the file header: 'picks one frame by chance from the three around the ray, with weights to the fourth power' + 'While the camera is still the frames are averaged, as the desktop averages them' (the accumulation is the blender). Measured: the deterministic alternative LOST — m16_nochance (the heaviest frame + coverage over a half instead of chance) scored 3.37 picture difference against m09 AND was no faster (RESULTS-march.md); the accepted port sits at opaque-crown albedo 1.24 against the desktop's own frame-to-frame noise 1.03. ANTI-REGIME: single-frame renders with no accumulation (a stochastic pick flickers — blend or snap to the max-weight view there); views that agree perfectly (billboards with no parallax — blending is free of ghosting); analytic blending where the weights ARE the surface (screen-space blends with no depth field). Suggest-only (quality+perf decision content — no validator hosts ghosting, the dial9/Batch-136 annotation class); no scanner pattern (needs the atlas-frame relationship, corpus + fixtures authoritative — the B501s2 R12 precedent). Plan 481 / Research 509. Batch 503 slice 1.",
                "// THE DEFECT: the three nearest atlas frames BLENDED per pixel
// in one frame — three misaligned depth fields superimposed: the
// surface ghosts, and the cost is 3x the fetches.
fn pickWeighted(gp: vec2f, n: f32) -> vec2f {
  let b = min(floor(gp), vec2f(n - 2.0));
  let fr = gp - b;
  var w = vec3f(1.0 - fr.x - fr.y, fr.x, fr.y);
  if (fr.x + fr.y >= 1.0) { w = vec3f(fr.x + fr.y - 1.0, 1.0 - fr.y, 1.0 - fr.x); }
  let c0 = sampleView(b);      let c1 = sampleView(b + vec2f(1.0, 0.0));
  let c2 = sampleView(b + vec2f(0.0, 1.0));
  return marchFrame(c0) * w.x + marchFrame(c1) * w.y + marchFrame(c2) * w.z;
}",
                "// THE FIX: sharpen the weights (w⁴), draw ONE view per pixel
// per frame against the cumulative weights; temporal accumulation
// is the blender.
fn pickFrame(gp: vec2f, n: f32, xi: f32) -> vec2f {
  let b = min(floor(gp), vec2f(n - 2.0));
  let fr = gp - b;
  var c0 = b;
  var w = vec3f(1.0 - fr.x - fr.y, fr.x, fr.y);
  if (fr.x + fr.y >= 1.0) {
    c0 = b + vec2f(1.0, 1.0);
    w = vec3f(fr.x + fr.y - 1.0, 1.0 - fr.y, 1.0 - fr.x);
  }
  w = w * w;
  w = w * w;
  w = w / (w.x + w.y + w.z);
  if (xi < w.x) { return c0; }
  if (xi < w.x + w.y) { return b + vec2f(1.0, 0.0); }
  return b + vec2f(0.0, 1.0);
}
// xi = the per-pixel random channel; march only the returned frame.",
                ShaderFamily::SampleBudget,
            ),
            // ── Class A: decision rules (suggest-only FOREVER — the DL3059
            //    refusal table pins that no proposer ever rewrites these) ──
            rule(
                "branch-divergent-sample-select",
                "An if/else in a @fragment function where EXACTLY ONE arm contains textureSample: sampling on one arm makes the implicit derivatives divergent across the warp where the branch is non-uniform; hoisting the sample above the branch (both-arms) restores uniform derivatives at the cost of a wasted fetch on the not-taken path. A GENUINE DECISION (divergence cost vs bandwidth), never a one-sided rewrite — select() of two samples or a hoisted sample changes what is fetched AND the derivative semantics. Annotated citation only. FACE (Batch 558, Plan 572 / Research 578 — the coldwave engine transcription, count-neutral — the UNIFORMITY-ENFORCEMENT instance, Coldwave-Engine/coldwave @ 3b7ef0aeff2dcfa2c81be47e9258709f6439642f, quotes byte-verified at the pin): where the dialect's uniformity analysis is ENFORCED, the one-arm sample is a legality axis, not a cost decision — the source's main fragment hoists every picture sample above the pixel-divergent flow with the law verbatim ('a sample under a branch that differs between pixels is not allowed', main.wgsl:38-39), and the second site names the WHY (occlusion.wgsl:92-93: 'a browser refuses the whole module when a material that calls fwidth or dpdx is called under an if' — the enforcement posture); where enforcement is absent, the owner's divergence-cost-vs-bandwidth decision frame stands unchanged. Compose, never merge — the owner owns the decision, the face the enforced-legality pole.",
                "@fragment\nfn detail(t: texture_2d<f32>, s: sampler, uv: vec2<f32>, k: f32) -> vec4<f32> {\n  if (k > 0.5) {\n    return textureSample(t, s, uv * 4.0);\n  } else {\n    return vec4<f32>(k, k, k, 1.0);\n  }\n}",
                "// decision, not a rewrite — the author picks per effect:\n// @fragment\nfn detail(t: texture_2d<f32>, s: sampler, uv: vec2<f32>, k: f32) -> vec4<f32> {\n  // hoist (uniform derivatives, +1 fetch on the not-taken path):\n  let hi = textureSample(t, s, uv * 4.0);\n  if (k > 0.5) {\n    return hi;\n  } else {\n    return vec4<f32>(k, k, k, 1.0);\n  }\n}",
                ShaderFamily::BranchCoherence,
            ),
            rule(
                "discard-variant-mip-flicker-split-by-mask-and-samples",
                "A fragment module that can discard and a module that cannot shade differently enough that derivative-based sampling (mip level selection) may differ between neighbouring pixels of small triangles ACROSS FRAMES — even when no pixel discards — so on at least one Apple GPU class a maskless part drawn through the discard-capable module flickers at leaf-scale geometry (a few hundred pixels). The landed split: parts with NO mask draw by a never-discard module; a masked part at 4 samples draws by alpha-to-coverage, which discards nothing; ONLY a 1-sample masked part draws by the discard variant — and the variant is BUILT when the first masked mesh goes on the device (the warm list), never mid-frame, so a game with no masked meshes builds none. THE LEAD (grade B honestly: the flicker mechanism is the source's own Apple-hardware observation, not re-measurable headlessly — the fixture models the split DECISION only, disclosed in the fixture header). SOURCE: Coldwave-Engine/coldwave @ 3b7ef0aeff2dcfa2c81be47e9258709f6439642f (Coldwave License — transcription-only; masks.rs:2-9 verbatim: 'A graphics card may shade a fragment function that can discard by another road than one that cannot, whether or not a pixel is discarded: on an Apple card the levels of a picture read between neighbouring pixels of two small triangles then differ from one frame to the next of the same draws, in a few hundred pixels of a tree of leaves.'; the warm-list timing masks.rs:9-11 verbatim: 'Made as the first masked mesh is put on the device (the warm list, warm.rs), so a game with none builds none and none is made while a frame is drawn.'; the specialization stage.rs:216/235 const MASK + raster.rs Mode.mask 'Cut a masked part by its cutoff (const MASK): the one lit module that can discard' + mesh.rs alpha_to_coverage_enabled: mode.coverage + the shader-side gating 'if MASK && !COVERAGE && paint.glow.w > 0.0 && alpha < paint.glow.w { discard; }' — all verified at the pin). DECISION, NOT REWRITE: the pass planner picks the module per (masked, samples); the fixture pins the decision table + the warm-list timing (never mid-frame, none without a masked mesh, none at samples > 1). Lane intel recorded at the landing (NOT filed by this batch): the mmorpg-render ambient sprite lane draws with 'opaque + alpha discard + ordered dither fade' on mipmapped atlases — a concrete instance of this hazard class on Apple GPUs; the mitigation menu is the split, a never-discard variant, or lod-0 sampling. REGIME: any renderer with masked cutout geometry and mipmapped sampling on GPUs whose derivative behavior differs between discard-capable and non-discard module variants. ANTI-REGIMES: lod-0-only sampling pipelines (no derivative selection to flicker); unmasked-everything scenes (the plain module serves); GPUs where the driver does not specialize discard-capable variants differently. LIVE INSTANCE CENSUS (the T7 lane intel, verified this landing): the mmorpg-render ink-mask cutout fragment samples `ink_sheet` with implicit-LOD textureSample + discard in one module (bevy_canvas.rs:507-510) beside the canvas's full mip chains (bevy_canvas.rs:1609+) — the watch row lives in `.research/578` (NOT filed; the optimize-game or mmorpg-render lane owns it). Fixture: fixtures/b558_fixtures.rs (rust_perf corpus fixtures dir) f558_r1_split. Plan 572 / Research 578. Batch 558.",
                "// ANTI-PATTERN: one lit fragment module serves every part, and it can\n// discard (the masked cutout path) — so maskless geometry is shaded\n// through the discard-capable road too, and the GPU may compute mip\n// levels differently there frame to frame.\nfn fragment(world: vec3<f32>, n: vec3<f32>, uv: vec2<f32>, painted: vec4<f32>) -> vec4<f32> {\n  let albedo = textureSample(base_picture, base_sampler, uv);\n  let shade = lighting(world, n, albedo);\n  if (painted.a < cut) { discard; }\n  return shade;\n}",
                "// decision, not a rewrite — the pass planner picks per part:\n// const MASK (per-pass specialization): the discard lives ONLY in the\n// 1-sample masked module; 4-sample masked parts draw by coverage\n// (alpha_to_coverage_enabled), which discards nothing; unmasked parts\n// draw by a module with no discard at all. The discard variant is\n// built when the first masked mesh goes on the device (the warm\n// list), never mid-frame.\nfn fragment(world: vec3<f32>, n: vec3<f32>, uv: vec2<f32>, painted: vec4<f32>) -> vec4<f32> {\n  let albedo = textureSample(base_picture, base_sampler, uv);\n  let shade = lighting(world, n, albedo);\n  if (MASK && !COVERAGE && painted.a < cut) { discard; }\n  return shade;\n}",
                ShaderFamily::SampleBudget,
            ),
            rule(
                "workgroup-uniform-load-broadcasts-barrier-reach-bound",
                "A compute loop bound read from storage per-lane breaks barrier reach proofs: WGSL storage reads are not uniform values, so when lanes' views of the bound disagree, lanes run different trip counts and the scan barriers inside the loop see partial arrivals — a browser's uniformity analysis cannot prove every lane reaches every barrier, and a real device may mis-scan or wedge. The landed form: one lane writes the bound to workgroup storage, EVERY lane reads it back through workgroupUniformLoad (the broadcast), and the loop is bounded by that uniform value — one trip count for the whole workgroup, every barrier provably reached. SOURCE: Coldwave-Engine/coldwave @ 3b7ef0aeff2dcfa2c81be47e9258709f6439642f (Coldwave License — transcription-only; cull.wgsl:31-33 verbatim: 'Storage reads are not uniform in WGSL. Broadcast the loop bound explicitly so browsers can prove every lane reaches every scan barrier.' — let count = workgroupUniformLoad(&run_count); the guarded loop + four workgroup barriers verified at the pin). ADVISORY: the fix is mechanical (read the bound once through the broadcast), but whether the surrounding scan NEEDS the proof is engine knowledge. REGIME: any WGSL compute kernel whose loop contains barriers and whose bound is read from storage — scan/compaction kernels, bucketed dispatch, per-block reduction ladders. ANTI-REGIMES: loop bounds from uniform buffers or constants (already uniform); barrier-free loops (nothing to prove); CUDA-style kernels (different uniformity vocabulary — cooperative launch handles it). Fixture: fixtures/b558_fixtures.rs (rust_perf corpus fixtures dir) f558_r3_uniform (per-lane views break barrier reach; the broadcast keeps every lane in lockstep). Plan 572 / Research 578. Batch 558.",
                "// ANTI-PATTERN: each lane reads the loop bound from storage and\n// iterates its own view — disagreeing views break barrier reach.\n@compute @workgroup_size(64)\nfn cull() {\n  var prefix: array<u32, 64>;\n  for (var base = 0u; base < run_counts[lane]; base += 64u) {\n    prefix[lane] = 0u;\n    workgroupBarrier();\n    // ... stride-doubling scan with more barriers ...\n  }\n}",
                "// optimized: one lane writes the bound, every lane loads the\n// BROADCAST value — one trip count, every barrier provably reached.\n@compute @workgroup_size(64)\nfn cull() {\n  if (lane == 0u) { run_count = plan[27u + run * 2u]; }\n  workgroupBarrier();\n  let count = workgroupUniformLoad(&run_count);\n  var prefix: array<u32, 64>;\n  for (var base = 0u; base < count; base += 64u) {\n    prefix[lane] = 0u;\n    workgroupBarrier();\n    // ... stride-doubling scan with more barriers ...\n  }\n}",
                ShaderFamily::LoopBoundedness,
            ),
            rule(
                "const-fold-loop-bound",
                "A render-stage loop whose condition reads a field of a var<uniform>: the bound is constant for the pipeline's lifetime, so the driver cannot unroll or specialize without a runtime check every iteration. Const-specializing trades per-invocation loads for shader permutations (pipeline recompiles per bound value) — a decision on permutation cost vs iteration cost, suggest-lean by design.",
                "var<uniform> params : Params;\n@fragment\nfn accumulate(uv: vec2<f32>) -> vec4<f32> {\n  var acc = vec4<f32>(0.0);\n  for (var i = 0; i < params.steps; i++) {\n    acc = acc + tap(uv, i);\n  }\n  return acc;\n}",
                "var<uniform> params : Params;\n// @fragment — specialization decision, applied via a pipeline override\n// constant or a generated permutation, never by editing the uniform:\nfn accumulate(uv: vec2<f32>) -> vec4<f32> {\n  var acc = vec4<f32>(0.0);\n  const STEPS = 16; // the specialized permutation's bound\n  for (var i = 0; i < STEPS; i++) {\n    acc = acc + tap(uv, i);\n  }\n  return acc;\n}",
                ShaderFamily::LoopBoundedness,
            ),
            // ── Class B: annotations (suggest-only) ──────────────────────
            rule(
                "fragment-sample-budget-annotation",
                "A @fragment function with >= 10 texture-fetch calls per invocation — the EXCESS class above what hero-verified ports carry (measured port max: 9, three-tsl/surface; flare-composite 7 legitimately): every fetch is a memory round trip per pixel, and the mobile bandwidth class multiplies fill-rate cost. Annotation only: which fetches are load-bearing is effect knowledge.",
                "@fragment\nfn composite(t1: texture_2d<f32>, t2: texture_2d<f32>, t3: texture_2d<f32>, s: sampler, uv: vec2<f32>) -> vec4<f32> {\n  let a = textureSample(t1, s, uv);\n  let b = textureSample(t2, s, uv);\n  let c = textureSample(t3, s, uv);\n  let d = textureSample(t2, s, uv * 2.0);\n  let e = textureSample(t3, s, uv * 4.0);\n  return a * 0.4 + b * 0.2 + c * 0.2 + d * 0.1 + e * 0.1;\n}",
                "// review the taps: adjacent-scale fetches of the same texture are\n// mipmap-ladder candidates (one textureSampleLevel chain), and t2/t3\n// repeats may collapse into single fetches with swizzled use:\n// @fragment\nfn composite(t1: texture_2d<f32>, t2: texture_2d<f32>, t3: texture_2d<f32>, s: sampler, uv: vec2<f32>) -> vec4<f32> {\n  let a = textureSample(t1, s, uv);\n  let b = textureSample(t2, s, uv);\n  let c = textureSample(t3, s, uv);\n  let d = textureSampleLevel(t2, s, uv * 2.0, 1.0);\n  let e = textureSampleLevel(t3, s, uv * 4.0, 2.0);\n  return a * 0.4 + b * 0.2 + c * 0.2 + d * 0.1 + e * 0.1;\n}",
                ShaderFamily::SampleBudget,
            ),
            rule(
                "vertex-stage-texture-fetch-annotation",
                "A texture fetch inside a @vertex function: vertex texture fetches run through a scalar/limited texture path on many GPUs (no derivative hardware in the vertex stage — textureSample is invalid there, which naga owns) and each fetch stalls the vertex pipeline where the fetch is not latency-hidden by more vertices. Annotation only: displacement/look-ahead fetches are often load-bearing.",
                "@vertex\nfn displace(hmap: texture_2d<f32>, s: sampler, pos: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {\n  let h = textureSampleLevel(hmap, s, uv, 0.0).r;\n  let h2 = textureLoad(hmap, vec2<i32>(0), 0).r;\n  return pos + vec3<f32>(0.0, h + h2, 0.0);\n}",
                "// review the fetch pair: h2 reads a CONSTANT texel (0,0) every\n// invocation — hoist it to a uniform (or bake it) instead of fetching\n// per-vertex; h is the load-bearing displacement fetch:\n// @vertex\nfn displace(hmap: texture_2d<f32>, s: sampler, pos: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {\n  let h = textureSampleLevel(hmap, s, uv, 0.0).r;\n  return pos + vec3<f32>(0.0, h + baked_zero, 0.0);\n}",
                ShaderFamily::StageTraffic,
            ),
            rule(
                "derivative-in-nonuniform-flow",
                "dpdx/dpdy/fwidth inside a loop or branch in a @fragment function: derivatives are computed by differencing neighboring invocations, so their value in non-uniform control flow is quad-dependent garbage that naga's uniformity analysis only partially rejects (the analysis is conservative both ways). The advisory fires pre-render on the shapes validation still lets through. Annotation only — the correct restructuring (hoist the derivative, or restructure the branch) is effect knowledge.",
                "@fragment\nfn edge(n: vec3<f32>, k: f32) -> f32 {\n  var w = 0.0;\n  if (k > 0.5) {\n    w = fwidth(n.x);\n  } else {\n    w = 0.5 * dpdy(n.y);\n  }\n  return w;\n}",
                "// hoist the derivative above the branch — computed unconditionally,\n// selected after (one extra derivative op, uniform quad math):\n// @fragment\nfn edge(n: vec3<f32>, k: f32) -> f32 {\n  let wx = fwidth(n.x);\n  let wy = 0.5 * dpdy(n.y);\n  var w = 0.0;\n  if (k > 0.5) {\n    w = wx;\n  } else {\n    w = wy;\n  }\n  return w;\n}",
                ShaderFamily::DerivativeSafety,
            ),
            rule(
                "pow-square-undefined-negative-base",
                "pow(base, 2.0) is INDETERMINATE in WGSL when the base is negative — the spec leaves every x < 0 undefined and the real backends disagree (NaN on SwiftShader/DX, value-or-NaN on Metal), so a squared signed expression silently poisons the pixel (the black-ring NaN class the glsl-studies repo measured across 147+ WebGL2 studies). The exact square is one fmul: bit-identical for a non-negative base and DEFINED for a negative one. For non-square exponents the guard form is pow(max(base, 1e-6), y). The scanner shape is textually unambiguous: a pow( call whose balanced on-line base carries no max/abs/clamp/sign/saturate guard and whose exponent is the literal 2 — guarded, vec-exponent, non-2 literal-exponent, and pure-literal-base shapes do not fire, and a Rust host `.pow(`/`powf(`/`powi(` never matches. Batch 450 R1 (the glsl-studies distill, Plan 437 / Research 470 §R1): fires at home on mmorpg-render's fire heat-twister (bevy_canvas_fire.rs, the vfx-tornado twistedCylinder port) and on eight adjudicated lines across riir-shader's port corpus (the negative-control rows).",
                "@fragment\nfn heat_twister(uv: vec2<f32>, t: f32) -> @location(0) vec4<f32> {\n  // uv.y spans the billboard, so the base goes negative below the apex.\n  var radius = pow(1.2 * (uv.y - 0.25), 2.0) + 0.18;\n  radius = radius + sin((uv.y - t) * 20.0) * 0.05;\n  return vec4<f32>(vec3<f32>(radius), 1.0);\n}",
                "@fragment\nfn heat_twister(uv: vec2<f32>, t: f32) -> @location(0) vec4<f32> {\n  // The exact square: defined for every y, one fmul — no pow semantics.\n  let p = 1.2 * (uv.y - 0.25);\n  var radius = p * p + 0.18;\n  radius = radius + sin((uv.y - t) * 20.0) * 0.05;\n  return vec4<f32>(vec3<f32>(radius), 1.0);\n}",
                ShaderFamily::Numerics,
            ),
            // ── Corpus-only (not line-expressible in v1) ─────────────────────
            rule(
                "invariant-recompute-to-varying",
                "A value recomputed per-fragment that is invariant across the primitive (depends only on builtin/interpolated inputs, not on fragment-dependent state) burns ALU in every fragment where the vertex stage would compute it 3 times per triangle and interpolate for free. The StageTraffic family lead. NOT LINE-EXPRESSIBLE in v1: the discriminator needs dataflow from the vertex outputs (which inputs are varying vs derived), which the text does not carry — the fixture pair exists for retrieval; the scanner pattern waits for a real buggy file to widen it (the wgsl_scan precedent). FACE (Batch 501 slice 2, Plan 479 / Research 507, count-neutral — the MARCH-LOOP PRE-BAKE pole, ericflo/webgpu-virtual-mesh @ 563e2b04 Apache-2.0, quotes byte-verified at the T0 clone 2026-12-12): volumetric_light.wgsl:69 '// Pre-bake orthographic shadow UV + depth step ONCE outside the 28-step march loop!' — the shadow-map sampling coordinates AND the march step size are computed once before the loop when the light's projection is orthographic (linear depth, constant texel footprint), instead of re-deriving the UV + step per march iteration inside it. THE AXIS THIS FACE ADDS: the owner hoists values INVARIANT ACROSS THE PRIMITIVE (vertex-side computation, interpolate for free); the face hoists values invariant ACROSS THE LOOP ITERATIONS of one fragment's march (per-fragment pre-bake outside the march) — the loop-count analog at fragment granularity — gated on the orthographic projection (a perspective light's step varies with depth, the pre-bake is wrong). The companion linear-error algebra rides the same source site: virtual_mesh_scene.wgsl:702-703 '// Exact orthographic directional shadow projection: screen error = worldErr * maxScale * orthoScale (0 sphere loads!)' + 'parentErrPx = parentErrRaw * sc * projScale;' — the ortho error path is LINEAR (one multiply) vs the perspective branch's sphere-transform path. Compose, never merge. Batch 501 slice 2.",
                "@vertex\nfn vs(uv: vec2<f32>) -> VOut {\n  var o: VOut;\n  o.uv = uv;\n  o.pos = vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);\n  return o;\n}\n// @fragment — recomputes the SAME spherical normal per fragment:\nfn fs(i: VOut) -> @location(0) vec4<f32> {\n  let z = sqrt(1.0 - i.uv.x * i.uv.x - i.uv.y * i.uv.y);\n  let n = vec3<f32>(i.uv.x, i.uv.y, z);\n  return vec4<f32>(n * 0.5 + 0.5, 1.0);\n}",
                "// @vertex — computed 3x per triangle, interpolated for free:\nfn vs(uv: vec2<f32>) -> VOut {\n  var o: VOut;\n  o.uv = uv;\n  let z = sqrt(1.0 - uv.x * uv.x - uv.y * uv.y);\n  o.n = vec3<f32>(uv.x, uv.y, z);\n  o.pos = vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);\n  return o;\n}\n// @fragment\nfn fs(i: VOut) -> @location(0) vec4<f32> {\n  return vec4<f32>(i.n * 0.5 + 0.5, 1.0);\n}",
                ShaderFamily::StageTraffic,
            ),
            // ── Batch 450 remainder (Plan 437 / Research 470, the
            // glsl-studies distill R2-R8 @ eedc89ba) ─────────────────────
            rule(
                "fragment-local-array-spill-top-k-recompute",
                "A @fragment fn declares several indexable local arrays sized >= 8 holding candidate sites/results for a neighborhood scan — large dynamically-indexed fragment locals go to scratch (the 2.01x spill class measured by the source study) and every element the scan does not finally read was stored for nothing. The fix shape (15_fracture.glsl's own form, quoted verbatim in Research 470 R2): keep a small rolling top-K (3 candidates per level, the bk/bi/bS/bH slot-insert ladder) and recompute a site's exact data on the fly when it wins. Annotation-lean: the spill cliff is hardware-dependent, but the array count/size shape is static and the rewrite is mechanical.",
                "@fragment
fn fracture_scan(p: vec3<f32>) -> f32 {
  var sites: array<vec3<f32>, 27>;
  var keys: array<f32, 27>;
  var n = 0u;
  for (var l = 0; l < 3; l++) {
    for (var k = -1; k <= 1; k++) {
      for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
          let site = site_at(vec3<f32>(f32(i), f32(j), f32(k)));
          sites[n] = site;
          keys[n] = distance(p, site);
          n = n + 1u;
        }
      }
    }
  }
  var best = 1e9;
  for (var i = 0u; i < 27u; i++) { best = min(best, keys[i]); }
  return best;
}",
                "@fragment
fn fracture_scan(p: vec3<f32>) -> f32 {
  // rolling top-3 per level + exact recompute of the winner —
  // nothing but 9 keys + 3 slots ever lives in locals:
  var bk = vec3<f32>(1e9, 1e9, 1e9);
  var best = 1e9;
  for (var l = 0; l < 3; l++) {
    for (var k = -1; k <= 1; k++) {
      for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
          let site = site_at(vec3<f32>(f32(i), f32(j), f32(k)));
          let key = distance(p, site);
          if (key < bk.z) {
            bk = vec3<f32>(key, bk.x, bk.y);
            best = min(best, key);
          }
        }
      }
    }
  }
  return best;
}",
                ShaderFamily::Raymarch,
            ),
            rule(
                "exact-lower-bound-prune-includes-blend-radius",
                "A smooth-min (polynomial/k-metric) SDF field is pruned by a lower bound: the bound is only EXACT when it includes the smooth-min blend radius k around every contributing site — a bound tightened to the raw site distance culls geometry the blend still reaches, and folding the runner-up distance into the primary early exit breaks the runner-up tracking the bevel/gap passes need (the source's measured maxDiff = 219 artifact; prompt.md §2.B 'never break runner-up distance tracking'). Two-regime decision content: land the exact bound (thr = rmr + 2*me, squared once, tightened as me improves — 00_common.glsl's own form) and keep the runner-up lanes intact; a heuristic bound is out of the rule's regime.",
                "@fragment
fn sdf_field(p: vec3<f32>) -> f32 {
  // prune to the raw site distance; runner-up folded into the exit:
  var md = 1e9;
  for (var i = 0; i < 27; i++) {
    let site = site_at(f32(i));
    let d = distance(p, site);
    if (d > 1.0) { continue; } // heuristic bound — culls blend-reached shells
    md = min(md, d);
  }
  return md;
}",
                "@fragment
fn sdf_field(p: vec3<f32>) -> f32 {
  // exact bound incl. the blend radius (thr = rmr + 2*me, tightened as
  // me improves); runner-up distance returned beside the primary:
  var md = 1e9;
  var rmr = 0.0;
  var me = 1e9;
  var thr2 = 4.0e9;
  for (var i = 0; i < 27; i++) {
    let site = site_at(f32(i));
    let d = distance(p, site);
    let cand = d - 0.5;
    if (cand < me) {
      me = cand;
      rmr = sqrt(md);
      thr2 = (rmr + 2.0 * me) * (rmr + 2.0 * me);
    }
    if (d * d > thr2) { continue; } // exact, blend-radius-aware
    md = min(md, d);
  }
  return md;
}",
                ShaderFamily::Raymarch,
            ),
            rule(
                "squared-distance-compare-sign-guard",
                "A squared-distance culling rewrite (`length(v) > thr` -> `dot(v,v) > thr*thr`) written WITHOUT a positivity guard on the threshold: squaring flips the predicate for thr <= 0 and culls valid geometry (the source's Pitfall E: 'Always write if (thr > 0. && dot(v,v) > thr*thr) continue;'). The rule fires the unguarded squared compare so the author adds the sign guard (or proves the threshold non-negative at the definition site and says so).",
                "@fragment
fn march(p: vec3<f32>, dir: vec3<f32>, thr: f32) -> bool {
  let v = nearest(p, dir);
  // unguarded rewrite: thr <= 0 flips this predicate
  return dot(v, v) > thr * thr;
}",
                "@fragment
fn march(p: vec3<f32>, dir: vec3<f32>, thr: f32) -> bool {
  let v = nearest(p, dir);
  // the sign guard: identical semantics to length(v) > thr for every thr
  if (thr <= 0.0) { return false; }
  return dot(v, v) > thr * thr;
}",
                ShaderFamily::Numerics,
            ),
            rule(
                "volume-march-analytical-span-bound",
                "A volumetric march loop that steps a fixed dt through the volume's whole domain instead of computing the ray's analytical entry/exit span first (the ray-sphere/quadratic tNear/tFar, empty span skip included — volumes/lib/00_common.glsl volumeSpan's own form: `h <= 0.` returns an inverted-empty span and the caller skips the loop entirely). Every march step outside the span is a full density evaluation wasted; the analytical bound is one dot-product triple.",
                "@fragment
fn volume_march(o: vec3<f32>, d: vec3<f32>) -> vec4<f32> {
  var acc = vec4<f32>(0.0);
  for (var i = 0; i < 64; i++) {
    let t = f32(i) * 0.05;
    let p = o + d * t;
    acc = acc + vec4<f32>(density(p), 0.0, 0.0, 1.0) * 0.05;
  }
  return acc;
}",
                "@fragment
fn volume_march(o: vec3<f32>, d: vec3<f32>) -> vec4<f32> {
  // analytical ray-volume span first; empty span skips the loop:
  let e = domain_extent();
  let a = o / e;
  let b = d / e;
  let v = dot(a, b);
  let q = dot(b, b);
  let h = v * v - q * (dot(a, a) - 1.0);
  if (h <= 0.0) { return vec4<f32>(0.0); }
  let span = (-v + vec2<f32>(-1.0, 1.0) * sqrt(h)) / q;
  var acc = vec4<f32>(0.0);
  let t0 = max(span.x, 0.0);
  let steps = f32(i32((span.y - t0) / 0.05));
  for (var i = 0.0; i < steps; i++) {
    let p = o + d * (t0 + i * 0.05);
    acc = acc + vec4<f32>(density(p), 0.0, 0.0, 1.0) * 0.05;
  }
  return acc;
}",
                ShaderFamily::Raymarch,
            ),
            rule(
                "distance-only-query-split-from-attribute-path",
                "A SDF march step that recomputes the full attribute path (tangents, atan/azimuth frames, colour/texture lookups) at every distance query when only the scalar distance drives the step — the source's measured 1.17x on 01_feather. The fix shape: a distance-only variant of the field + a need-attribute flag, attributes evaluated once on the winning hit / at shading. Decision content (annotation class): whether the attribute work is skippable is effect knowledge.",
                "@fragment
fn sdf_full(p: vec3<f32>) -> SdfHit {
  // distance AND attributes computed on every march query:
  let d = field_distance(p);
  let n = field_normal(p);
  let uv = field_uv(p);
  let tint = palette(uv);
  return SdfHit(d, n, tint);
}
@fragment
fn march(p0: vec3<f32>, dir: vec3<f32>) -> vec4<f32> {
  var p = p0;
  for (var i = 0; i < 48; i++) {
    let hit = sdf_full(p);
    if (hit.d < 0.001) { return hit.tint; }
    p = p + dir * hit.d;
  }
  return vec4<f32>(0.0);
}",
                "@fragment
fn sdf_distance(p: vec3<f32>) -> f32 {
  // distance-only: no tangent/uv/palette work per step
  return field_distance(p);
}
@fragment
fn march(p0: vec3<f32>, dir: vec3<f32>) -> vec4<f32> {
  var p = p0;
  for (var i = 0; i < 48; i++) {
    let d = sdf_distance(p);
    if (d < 0.001) {
      let hit = sdf_full(p); // attributes ONCE, on the winning hit
      return hit.tint;
    }
    p = p + dir * d;
  }
  return vec4<f32>(0.0);
}",
                ShaderFamily::Raymarch,
            ),
            rule(
                "sdf-numeric-step-and-normal-scaling",
                "Two SDF numeric-scaling hazards in one annotation (Research 470 R8, prompt.md §5.H.2+H.3): (a) tetrahedral normals built by multiplying the unit-sign weight vector by eps a SECOND time — the eps^2 product underflows f32 precision and the normal goes stepwise; the form is `normalize(k.xyy * map(p + k.xyy * e) + ...)` with k = vec2(1,-1) and e applied exactly once. (b) a clamped step whose minStep exceeds the surface hit epsilon slices curved SDFs into concentric depth rings — keep minStep < 0.5 * hitThreshold, use a conservative step factor (0.30-0.55) on displaced/non-Lipschitz fields, and bisect 4-5 steps between tPrev and t whenever d < 0.",
                "@fragment
fn tetra_normal(p: vec3<f32>, e: f32) -> vec3<f32> {
  let k = vec2<f32>(1.0, -1.0);
  // WRONG: e squared via the second k.xyy*e multiply inside map()
  let n = normalize(
    k.xyy * map(p + k.xyy * e * e) +
    k.yyx * map(p + k.yyx * e * e) +
    k.xyx * map(p + k.xyx * e * e) +
    k.yxx * map(p + k.yxx * e * e));
  return n;
}
fn step_len(d: f32) -> f32 {
  return clamp(d * 0.9, 0.05, 1.0); // minStep 0.05 vs hit eps 0.001: rings
}",
                "@fragment
fn tetra_normal(p: vec3<f32>, e: f32) -> vec3<f32> {
  let k = vec2<f32>(1.0, -1.0);
  // unit-sign weights, e applied exactly once per offset
  let n = normalize(
    k.xyy * map(p + k.xyy * e) +
    k.yyx * map(p + k.yyx * e) +
    k.xyx * map(p + k.xyx * e) +
    k.yxx * map(p + k.yxx * e));
  return n;
}
fn step_len(d: f32, hit_eps: f32) -> f32 {
  // minStep below half the hit epsilon; conservative factor
  return clamp(d * 0.45, hit_eps * 0.4, 1.0);
}",
                ShaderFamily::Raymarch,
            ),
            rule(
                "tile-list-deferred-resolve",
                "THE DECISION SOURCE (Research 507 R12, webgpu-virtual-mesh @ 563e2b04, Apache-2.0, quotes byte-verified at the pin 2026-12-12): a tile-shading resolve without tile memory and without per-tile dispatches — a classify compute pass scans the visibility buffer ONE PIXEL PER THREAD (8x8 tiles, the source header says 16x16 but the code shifts >> 3u and multiplies * 8u — the header drift is recorded here, the code is 8x8), ORs asset bits into a single-workgroup atomic mask, and appends each touched tile PACKED as (tx << 16) | ty into a per-asset tile list while incrementing that asset's instanceCount INSIDE the DrawIndirectArgs-shaped struct — so the material pass draws ONLY touched tiles as instanced quad-patches driven by the append count, and the fragment stage DISCARDS on vis-pixel mismatch instead of shading every pixel of every asset's full-screen pass. Verbatim: vis_classify.wgsl:41 '// 8x8 tiles: 1 pixel per thread (ZERO inner loop!) -> 2x faster classify + 2.5x fewer discarded pixels in fs_vis_tile!' + :61-63 'let slot = atomicAdd(&tileIndirect[lidx].instanceCount, 1u);' / 'tileList[lidx * tileStride + slot] = (wid.x << 16u) | wid.y;' + virtual_mesh_scene.wgsl:1700-1701 the fragment mismatch guard 'if (visRaw == 0u || ((visRaw >> 27u) - 1u) != groupIdx) {'. THE STAGE SPLIT (the routing content): classify + reset are @compute (kernel_opt territory), but the DECIDING half is render-stage — the material pass is @vertex (vs_vis_tile unpacks the packed tile per instance and emits a 6-vertex quad) + @fragment (fs_vis_tile discards on mismatch), so the rule lands HERE. The append-consume pattern (atomicAdd INSIDE the indirect-args struct) is kernel_opt entries_gpu_194 R5's firstInstance-bucketing sibling (instanceCount counted on the device, compose-cite); the discard-on-mismatch shape is the per-pixel authority (no per-tile dispatch exists to mis-gate). ANTI-REGIME: one asset covering most of the screen (the per-tile list + discard overhead buys nothing over a plain full-screen pass); very few assets (the mask/list machinery dominates); GPUs with real tile memory or per-tile dispatch (the native path exists — this is the substitute for its absence). Suggest-only: the tile size and packing are tuned per pipeline; no scanner pattern (pipeline-shape rule, corpus + fixtures authoritative — the B450 R3 deferred-shape precedent). Plan 479 / Research 507. Batch 501 slice 2.",
                "// THE DEFECT: every asset draws a FULL-SCREEN material pass and\n// shades every pixel; the visibility buffer is consulted only after\n// shading.\n@fragment\nfn fs_material(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {\n  let vis = textureLoad(visBuf, vec2<i32>(pos.xy), 0);\n  if decodeGroup(vis) != myGroup {\n    // shaded then thrown away — the whole cost is the waste\n    return shadeFullSurface(pos);\n  }\n  return shadeFullSurface(pos);\n}",
                "// THE FIX: the classify pass appends touched 8x8 tiles per asset\n// ((tx << 16) | ty, instanceCount incremented inside the indirect\n// args); the material pass draws ONLY those tiles as instanced\n// quads, and the fragment discards on vis-pixel mismatch.\n@compute @workgroup_size(8, 8)\nfn classify(pix: vec3<u32>) {\n  let vis = textureLoad(visBuf, vec2<i32>(pix.xy), 0);\n  let g = decodeGroup(vis);\n  atomicOr(&wgAssetMask, 1u << g);\n  if g == myGroup {\n    let slot = atomicAdd(&tileIndirect[g].instanceCount, 1u);\n    tileList[g * tileStride + slot] = (pix.x >> 3u) << 16u | (pix.y >> 3u);\n  }\n}\n@vertex fn vs_tile(...) { /* unpack the packed tile, emit the 6-vertex quad */ }\n@fragment\nfn fs_tile(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {\n  let vis = textureLoad(visBuf, vec2<i32>(pos.xy), 0);\n  if vis == 0u || decodeGroup(vis) != myGroup {\n    discard; // the vis pixel, not the tile guess, decides\n  }\n  return shadeSurface(pos);\n}",
                ShaderFamily::StageTraffic,
            ),
            rule(
                "analytic-homogeneous-barycentric-resolve",
                "THE DECISION SOURCE (Research 507 R13, webgpu-virtual-mesh @ 563e2b04, Apache-2.0, quotes byte-verified at the pin 2026-12-12; the reader CORRECTED the routing premise — the pass is @fragment, not compute, which STRENGTHENS the rule: WGSL fragment inputs carry no barycentrics/SV_Barycentrics equivalent, so the analytic reconstruction is the canonical shape): a fragment pass reconstructing per-vertex attributes from a visibility buffer derives the barycentrics ANALYTICALLY in homogeneous space — q_i = c_i.xy − ndc·c_i.w — and is EXACT in ONE division (the invS select guards s == 0 instead of branching twice), then applies the derivative identity db.x + db.y + db.z == 0 to cut one third of the derivative FMAs (dUv/dx needs only db.y and db.z terms), and applies the model/normal matrices ONCE per pixel after the barycentric mix instead of once per vertex before it. Verbatim: virtual_mesh_scene.wgsl:1755-1758 '// Exact analytical homogeneous barycentrics + screen-space derivatives in ONE division' + 'let q0 = c0.xy - ndc * c0.w;' (q_i = c_i.xy − ndc·c_i.w exactly) + :1763 'let invS = select(0.0, 1.0 / s, abs(s) > 1e-12);' + :1797-1800 '// Barycentric derivative identity (db.x + db.y + db.z == 0): cuts 1/3 of derivative FMAs!' with dUvDx reading ONLY db_dx.y and db_dx.z + :1781-1786 '// Post-barycentric world transforms: apply inst.model & inst.normalMat ONCE instead of 3x' + the worldPos mix after the b-mix. The post-clamp renorm (:1779 'b = b / max(b.x + b.y + b.z, 1e-6);') is a NUMERICAL guard after the exact reconstruction, not part of it — do not count it as a second division (recorded so a future reader does not 'fix' the rule to two divisions). ANTI-REGIME: stages where the rasterizer supplies barycentrics natively (the hardware path wins — this is the no-interpolator substitute); attributes whose gradients the hardware already interpolates exactly; pixels where the vis buffer is empty (the early-out owns it). Numerics family: the exact-algebra class (the one-division reconstruction + the derivative identity) beside pow-square's spec-semantics pole. Suggest-only; no scanner pattern (dataflow-shape rule, corpus + fixtures authoritative). Plan 479 / Research 507. Batch 501 slice 2.",
                "// THE DEFECT: attribute reconstruction from the vis buffer via\n// per-vertex screen-space division chains — three divisions and a\n// full derivative FMAs set per pixel, model transforms applied per\n// vertex (3x) before the mix.\nfn reconstruct(vis: VisRecord, ndc: vec2<f32>) -> Surface {\n  let w0 = 1.0 / c0.w;  let w1 = 1.0 / c1.w;  let w2 = 1.0 / c2.w;\n  let b = screenBarycentric(vis, ndc);\n  let nrm = normalize(mat3(model0) * n0 * b.x + mat3(model1) * n1 * b.y + mat3(model2) * n2 * b.z);\n  let duvdx = duv1 * dbDx.x + duv2 * dbDx.y + duv3 * dbDx.z; // full set\n  ...\n}",
                "// THE FIX: homogeneous analytic barycentrics, ONE guarded\n// division, the derivative identity cutting the third term, model\n// matrices applied ONCE after the mix.\nfn reconstruct(vis: VisRecord, ndc: vec2<f32>) -> Surface {\n  // q_i = c_i.xy - ndc * c_i.w: exact barycentric system in one\n  // division (the s == 0 select, not a branch pair)\n  let s = baryDenominator(c0, c1, c2, ndc);\n  let invS = select(0.0, 1.0 / s, abs(s) > 1e-12);\n  var b = solveBaryHomogeneous(c0, c1, c2, ndc, invS);\n  // numerical post-clamp guard AFTER the exact reconstruction\n  b = b / max(b.x + b.y + b.z, 1e-6);\n  // db.x + db.y + db.z == 0: the third term is derivable — two FMAs\n  let duvDx = duv1 * dbDx.y + duv2 * dbDx.z;\n  // model transform ONCE per pixel, after the mix\n  let localPos = c0p * b.x + c1p * b.y + c2p * b.z;\n  let worldPos = (model * vec4<f32>(localPos, 1.0)).xyz;\n  ...\n}",
                ShaderFamily::Numerics,
            ),
            rule(
                "exact-pot-hiz-single-dispatch-lds-cascade",
                "THE DECISION SOURCE (Research 507 faces pool, webgpu-virtual-mesh @ 563e2b04, Apache-2.0, quotes byte-verified at the pin 2026-12-12): a conservative max-depth Hi-Z pyramid built so mip 0 covers the EXACT full-res depth footprint of each power-of-two texel (inclusive sx0..sx1/sy0..sy1 source-window max-reduce, not a single-texel sample), and every subsequent mip reduced in ONE dispatch through workgroup-shared memory — a 4-mip LDS cascade (16x16 -> 8x8 -> 4x4 -> 2x2 -> 1x1) with a fallback 1-mip tail for <8px mips — instead of one dispatch (or worse, one blur pass) per mip level. Verbatim: hiz_build.wgsl:1-4 '// Exact Power-of-Two Conservative Max-Depth Hierarchical-Z Pyramid Builder (WebGPU [0, 1] depth)' + '// Mip 0 conservatively covers the exact full-res depth footprint of each PoT texel;' + '// subsequent mips use single-pass 4-mip LDS reduction (16x16 -> 8x8 -> 4x4 -> 2x2 -> 1x1)' + '// with fallback 1-mip tail reduction for <8px mips (100% bit-exact, 60% fewer GPU barriers!).' + build_mip0 :27-31 the inclusive footprint max-reduce + reduce_mip4 :64-109 (4 mip stores dstMipTex..dstMipTex4 in one dispatch, 3 workgroupBarrier()s at :79/:91/:103). For consumer selection see kernel_opt depth-pyramid-per-query-class. A nearest-depth trace and a farthest-depth cull need different reductions. THE EXACTNESS CLAUSE is load-bearing: a plain downsampled mip0 (nearest or averaged) is NOT a conservative bound — a cull pass reading it can pass a fragment whose true max depth is nearer — so the mip0 footprint max-reduce is what makes the pyramid BOTH conservative AND cheap. ANTI-REGIME: non-power-of-two targets without the exact-footprint handling (the PoT assumption breaks — handle the tail explicitly as the source does); tiny mip chains (1-2 mips: the cascade's barrier savings are the point, two mips owe one dispatch); engines already running async-compute pyramid builds overlapping the frame (the dispatch-count win stands but the latency win may hide — measure). Suggest-only; no scanner pattern (pipeline-shape rule). Plan 479 / Research 507. Batch 501 slice 2.",
                "// THE DEFECT: mip 0 sampled at texel centers (NOT the footprint\n// max — a nearer fragment hides between samples and the cull mis-\n// passes it), and each mip built by its OWN dispatch + barrier\n// chain.\n@compute @workgroup_size(8, 8)\nfn build_mip0(depth: texture_2d<f32>, out: texture_storage_2d<r32float, write>) {\n  let d = textureLoad(depth, vec2<i32>(gid.xy), 0); // center sample only\n  textureStore(out, gid.xy, vec4<f32>(d));\n}\n@compute @workgroup_size(8, 8)\nfn build_mip1(...) { /* full dispatch per mip, barrier per level */ }\n@compute @workgroup_size(8, 8)\nfn build_mip2(...) { /* ... */ }",
                "// THE FIX: mip 0 max-reduces the EXACT inclusive footprint of\n// each PoT texel; mips 1..4 reduced in ONE dispatch via workgroup\n// LDS with 3 barriers; <8px tail mips fall back to a 1-mip step.\n@compute @workgroup_size(8, 8)\nfn build_mip0(depth: texture_2d<f32>, out: texture_storage_2d<r32float, write>) {\n  // inclusive source window for this PoT texel\n  let sx0 = gid.x * 2u; let sx1 = sx0 + 1u;\n  let sy0 = gid.y * 2u; let sy1 = sy0 + 1u;\n  var m = max(textureLoad(depth, vec2<i32>(sx0, sy0), 0),\n              textureLoad(depth, vec2<i32>(sx1, sy1), 0));\n  m = max(m, max(textureLoad(depth, vec2<i32>(sx0, sy1), 0),\n                 textureLoad(depth, vec2<i32>(sx1, sy0), 0)));\n  textureStore(out, gid.xy, vec4<f32>(m)); // conservative bound\n}\n@compute @workgroup_size(16, 16)\nfn reduce_mip4(mips: texture_storage_2d<r32float, write>) {\n  // 4 mip stores in ONE dispatch; 3 workgroupBarrier()s between\n  // stages; the <8px tail falls back to a 1-mip reduction\n}",
                ShaderFamily::StageTraffic,
            ),
            rule(
                "uniform-scale-similarity-distance-fast-path",
                "THE DECISION SOURCE (Research 507 faces pool, webgpu-virtual-mesh @ 563e2b04, Apache-2.0, quotes byte-verified at the pin 2026-12-12): error/distance math under a per-instance transform branches on a UNIFORM-SCALE flag and takes the similarity-transform identity — for a uniform scale sc (reflections included), ||M·p − E|| == sc · ||p − M⁻¹·E|| — so the world-space distance reads off the LOCAL coordinates with two dot products and NO mat4x4 multiplies, and the camera point folds through the inverse-scale factors computed once per instance. Verbatim: virtual_mesh_scene.wgsl:689 'let isUniformScale = !isShadow && (instances[instIdx].instInfo.z > 0.5);' + :709-710 '// Exact similarity transform (uniform scale, including reflections): ||M*p - E|| == sc * ||p - M^-1*E|| -> 0 mat4x4 muls!' + 'let dist = max(length(vec3<f32>(psX, psY, psZ) - lCam) - psW, 0.08 / sc);' + :691-694 the lCam fold (dot(model[i].xyz, camD) * invSc2 — no inverse matrix) vs the else-branch's transformSphereMat + projectError (:712-721). THE EXACTNESS CLAUSE: reflections keep the identity exact because the norm cancels the det sign — the fast path does NOT need an orientation branch. ANTI-REGIME: non-uniform scale (the identity is FALSE — shear breaks it; the else-branch general path owns it); per-fragment transforms changing every call (the once-per-instance fold amortizes only when the transform is static per instance); error math needing the world-space DIRECTION (the identity gives magnitudes — direction work goes through the general path). Suggest-only; no scanner pattern (dataflow-shape rule). Plan 479 / Research 507. Batch 501 slice 2.",
                "// THE DEFECT: the error projection runs the FULL matrix path\n// for every instance — mat4x4 multiplies per sphere, inverse-matrix\n// work for the camera fold — whether or not the scale is uniform.\nfn projectError(model: mat4x4<f32>, invModel: mat4x4<f32>, sphere: vec4<f32>, camWorld: vec3<f32>) -> f32 {\n  let centerW = (model * vec4<f32>(sphere.xyz, 1.0)).xyz;\n  let e = camWorld - centerW;\n  let err = length(e) - sphere.w;\n  return err;\n}",
                "// THE FIX: the uniform-scale branch folds the camera through\n// invScale factors (no inverse matrix, no mat4x4 mul) — the\n// similarity identity ||M*p - E|| == sc * ||p - M^-1*E|| keeps\n// reflections exact.\nfn projectErrorFast(model: mat4x4<f32>, sc: f32, invSc: f32, invSc2: f32,\n                    sphereLocal: vec4<f32>, camD: vec4<f32>) -> f32 {\n  // camera in local space via dots with the model rows (no inverse)\n  let lCam = vec3<f32>(dot(model[0].xyz, camD.xyz),\n                       dot(model[1].xyz, camD.xyz),\n                       dot(model[2].xyz, camD.xyz)) * invSc2;\n  let ps = sphereLocal.xyz * sc;\n  let dist = max(length(ps - lCam) - sphereLocal.w * sc, 0.08 / sc);\n  return dist;\n}",
                ShaderFamily::Numerics,
            ),
            rule(
                "pass-sharing-classified-by-invalidation",
                "Plan 528 S3, gokayfem/glsl-studies @ fbd8580b, MIT, prompt.md L84–101. Classify each render pass by what invalidates it. Share immutable density across views, regenerate simulation fields on state changes and discard view history on camera cuts or disocclusion. When fill rate dominates, quarter width and height for smooth scattering gives 1/16 as many rays at divisible dimensions. Keep silhouettes, depth and critical refraction at full resolution. Reconstruct against full-resolution depth and fall back on disagreement. Measure the reconstruction and bandwidth cost, especially at thin edges. The fragment example assumes a host-produced low-resolution field of scattering and linear depth in rg, with matching view and scene revisions. Suggest only. UPSTREAM: present-by-construction.",
                "@group(0) @binding(0) var field: texture_2d<f32>;
@group(0) @binding(1) var depths: texture_2d<f32>;
@fragment
fn scatter(@builtin(position) p: vec4<f32>) -> @location(0) f32 {
    let z = textureLoad(depths, vec2<i32>(p.xy), 0).x;
    return 1.0 - exp(-0.1 * z);
}",
                "@group(0) @binding(0) var field: texture_2d<f32>;
@group(0) @binding(1) var depths: texture_2d<f32>;
@fragment
fn scatter(@builtin(position) p: vec4<f32>) -> @location(0) f32 {
    let z = textureLoad(depths, vec2<i32>(p.xy), 0).x;
    let coarse = textureLoad(field, vec2<i32>(p.xy * 0.25), 0).rg;
    if abs(z - coarse.y) <= 0.001 * z {
        return coarse.x;
    }
    return 1.0 - exp(-0.1 * z);
}",
                ShaderFamily::StageTraffic,
            ),
            rule(
                "sine-hash-portability",
                "Plan 528 S8, gokayfem/shader-skills @ 6b5b79a6, MIT, glsl_tools.py L350–354. A fract(sin(...)*43758.5453) noise hash amplifies device differences in transcendental results and loses precision for large inputs. Mix unsigned lattice coordinates with wrapping integer operations and scale the high 24 bits into [0,1). Retain the value-noise interpolation and compare rendered samples because the pattern changes. Preserve a deliberately authored pattern when compatibility matters. Suggest only. UPSTREAM: present-by-construction.",
                "@fragment
fn noise(@builtin(position) p: vec4<f32>) -> @location(0) f32 {
    return fract(sin(dot(floor(p.xy), vec2<f32>(12.9898, 78.233))) * 43758.5453);
}",
                "@fragment
fn noise(@builtin(position) p: vec4<f32>) -> @location(0) f32 {
    let cell = vec2<u32>(p.xy);
    var h = (cell.x * 0x9e3779b9u) ^ (cell.y * 0x85ebca6bu);
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h = h ^ (h >> 16u);
    return f32(h >> 8u) / 16777216.0;
}",
                ShaderFamily::Numerics,
            ),
            rule(
                "smoothstep-ordered-edges",
                "Plan 528 S8, gokayfem/shader-skills @ 6b5b79a6, MIT, glsl_tools.py L365–367. A descending smoothstep mask needs strictly increasing edges and an explicit complement. Equal edges require a defined hard-step policy. Prove computed edge order separately and check precision after conversion. When porting quantized thresholds also check rounding at half ties and signed zero. Suggest only. UPSTREAM: present-by-construction.",
                "@fragment
fn fade(@location(0) t: f32) -> @location(0) f32 {
    return smoothstep(1.0, 0.0, t);
}",
                "@fragment
fn fade(@location(0) t: f32) -> @location(0) f32 {
    return 1.0 - smoothstep(0.0, 1.0, t);
}",
                ShaderFamily::Numerics,
            ),
            // ── Batch 626a (Plan 635 T2 / Research 639 wave-2, the xirtus
            //    stack shader half — MapSynth R1/R2, uvea U1, neptune N1;
            //    uvea U2 landed as the refraction-footprint FACE on
            //    loop-carried-sample-to-explicit-lod above) ───────────────
            rule(
                "px-fade-detail-keep",
                "THE DECISION SOURCE (Research 639 wave-2, Tuanzi/MapSynth @ 8b407c5f54c6 MPL-2.0, quotes byte-verified at the pin 2026-12-28): a procedurally-shaded surface's high-frequency detail terms (wood fibre, growth rings, pores, ray flecks — each a noise/fbm evaluation) are gated by the PIXEL FOOTPRINT: the term's feature width w (world units) divides the pixel's world width px (passed in, 'px: f32,        // width of a pixel there, metres' — solid.wgsl:45) and the ratio drives a smoothstep fade with a 1–3 px window — 'fn solid_keep(w: f32, px: f32) -> f32 { return solid_ss(1.0, 3.0, w / max(px, 1e-6)); }' (tools.wgsl:39, the max(px, 1e-6) guard killing the div-by-zero at a degenerate px) — and most fine terms carry their own keep (the streak the source leaves ungated, no reason given). THE AXIS THIS RULE OWNS: per-pixel detail ADMISSION — a term whose width falls under ~1 px cannot land in the pixel (its oscillations alias or average away), so the fade kills it before the alias starts AND marks the evaluation a branch may skip where the gate saturates (WGSL evaluates the multiply regardless — the skip is the author's branch on the same gate value). THE CONDITION THE SHAPES ENCODE — and the source's own sites split THREE ways: fading to zero is picture-safe ONLY for ZERO-MEAN terms (a symmetric modulation around the base — the surface keeps its brightness); a ONE-SIDED term must fade to its MEAN or the surface changes brightness with distance. (1) ZERO-MEAN, fade-to-zero: the fibre (solid_noise is SIGNED) inside the '1.0 + 0.085 * fibre' multiplier — 'solid_noise(...) * solid_keep(0.0007, px)' + '... * solid_keep(0.0024, px)' (solid.wgsl:115-116): at keep 0 the multiplier reads exactly 1.0, the mean. (2) ONE-SIDED, fade-to-MEAN (the source enforcing the clause via mix): the growth rings 'late = mix(w.band * 0.42, late, solid_keep(w.ring, px))' :111 — fading toward the flat band colour; the pores tube 'mix(0.22 * row * w.pores, tube, kp)' :125 — fading toward the constant 0.22 dim. (3) ONE-SIDED, faded-to-ZERO IN THE SOURCE — the drift case the clause warns about, recorded honestly: the tick dim '... * row * w.pores * solid_keep(0.0011, px)' :127 (solid_ss-clamped to [0,1], applied as '1.0 - 0.26 * tick' — darkens only) and the ray flecks '... * w.rays * solid_keep(0.0007, px)' :132 (solid_ss-clamped, mixed toward one colour) both fade to zero — a small brightness-with-distance drift the source accepts; FADE-TO-MEAN FOR THESE IS THIS RULE'S STRICTER ADVICE, not a claim the source applies throughout. The streak (:117) the source leaves ungated and gives no reason (its ~130 cycles/m features run ~8 mm and go sub-pixel past px ≈ 8 mm — an unexplained omission, never cited as a resolvability argument). ANTI-REGIME: a term the shader gates but whose gate never falls below ~1 at every view distance the pipeline serves (the skip never fires — the unconditional evaluation is cheaper than the branch); px computed at a different scale than the pixel rasterizes with (the gate must read the SAME footprint — a wrong px mis-fades); a one-sided term faded to zero (the brightness-with-distance drift — the fade-to-mean clause is load-bearing, the tick/fleck drift the in-source demonstration); detail fixed at bake time (a pre-baked texture carries no shading-path gate — the rule belongs to the procedural path). Suggest-only (quality+perf decision content — no validator hosts the picture-difference axis, the dial9/Batch-136 annotation class); no scanner pattern (needs the width-vs-footprint relationship, corpus + fixtures authoritative). Plan 635 T2 / Research 639 wave-2. Batch 626a. FACE (Batch 628f — Plan 635 T6 / Research 639, count-neutral — fauna @ `1f215315b611` MPL-2.0, crates/foreplay-fauna/shaders/fur.wgsl:14-22 (`fur_lock`) + fur.rs:38-39 (the lock-mesh geometry: 7 vertices / 5 triangles per lock, `FUR_WGSL` included as the material shader), quotes byte-verified at the pin 2026-12-29; T0b — the collapse direction is pinned by the source's own comment 'far away the bundle is one pointed shape' :19 and the `seen` parameter is documented 'how much of `across` a pixel covers' :12, so the ratio grows as the pixel footprint exceeds the lock's span; the across axis spans −1..1 (2 units), so the 0.08–0.24 threshold band is a pixel covering ~4–12% of the lock's width): the fur instance — a FOURTH fade shape beside the rule's three: fade-to-AGGREGATE-SHAPE. The lock's per-hair procedural detail (4-8 hairs per lock via `many = 4.0 + floor(luck * 4.0)`, per-hair luck/bend/ends/wet terms) collapses through `far = smoothstep(0.08, 0.24, seen / max(edge, 0.1))` :20 — when a pixel covers ~4-12% of the lock's width the bundle stops shading hairs and reads the aggregate pointed shape (`open → 1`, `side → 0`, shade → the far constant 0.92) — the same sub-pixel condition as the rule's gate (the term below the pixel scale), the ratio inverted (pixel-coverage/term-span growing, vs the rule's term-width/pixel-width shrinking), the same smoothstep-over-a-window form. THE TAXONOMY NOTE (honest): the collapsed state is neither zero nor the term's mean — it is the bundle's own authored far-silhouette, a REPLACEMENT shape (deliberate: the collapse keeps a shape rather than the flat wash a fade-to-mean would give, because the aggregate silhouette is the author's far answer); the rule's fade-to-mean advice for one-sided terms does not transfer here because the fade target is a SHAPE, not a scalar — the gate axis is this rule's, the target taxonomy gains the fourth class. Compose, never merge. Batch 628f.",
                "// THE DEFECT: every fine detail term evaluates unconditionally —
// at a pixel whose footprint is 4x the term's width the oscillations
// alias (or average to a flat wash the shader paid full noise cost for).
@fragment
fn shade_wood(p: vec3<f32>, px: f32) -> vec4<f32> {
  var c = base(p);
  // fibre at 0.0007 m width, pores at 0.0005 m — every pixel pays both:
  let fibre = noise(p * 1500.0);
  c *= 1.0 + 0.085 * fibre;
  let pores = noise(p * 2600.0);
  c *= 1.0 - 0.52 * pores;
  return vec4<f32>(c, 1.0);
}",
                "// THE FIX: each term carries its own px gate in one of two shapes —
// zero-mean modulations fade to zero (the mean is the flat multiplier);
// one-sided terms fade to their MEAN (a fade-to-zero here brightens the
// surface with distance); where the gate saturates, the term's evaluation
// is skippable and the mean arm stands in.
fn keep(w: f32, px: f32) -> f32 {
  let t = clamp((w / max(px, 1e-6) - 1.0) / 2.0, 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
fn detail01(x: f32) -> f32 { // the source's solid_ss shape: a [0,1]
  // threshold of the signed noise — one-sided detail terms are NOT raw
  let t = clamp((x - 0.16) / 0.30, 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
@fragment
fn shade_wood(p: vec3<f32>, px: f32) -> vec4<f32> {
  var c = base(p);
  let kf = keep(0.0007, px);
  if (kf > 1e-3) {
    let fibre = noise(p * 1500.0); // SIGNED, zero-mean: fades to the flat 1.0
    c *= 1.0 + 0.085 * fibre * kf;
  }
  let kp = keep(0.0005, px);
  if (kp > 1e-3) {
    let pores = detail01(noise(p * 2600.0)); // [0,1]: one-sided
    c *= 1.0 - 0.52 * mix(0.22, pores, kp);  // fades to the MEAN dim
  } else {
    c *= 1.0 - 0.52 * 0.22; // the mean dim, no noise evaluation
  }
  return vec4<f32>(c, 1.0);
}",
                ShaderFamily::PixelFootprint,
            ),
            rule(
                "variance-absorbed-roughness-mip",
                "THE DECISION SOURCE (Research 639 wave-2, Tuanzi/MapSynth @ 8b407c5f54c6 MPL-2.0, quotes byte-verified at the pin 2026-12-28): a traced surface's normal+roughness mip chain absorbs the SUB-LEVEL SLOPE VARIANCE into the coarser level's roughness — at every downscale (the bake's four-look texel pass AND each halve) the roughness fourth moment and the slope energy accumulate together and the mean-slope energy is subtracted: 'let a = t.rough * t.rough; al += (a * a + dot(t.slope, t.slope)) * 0.25;' / 'al -= dot(slope, slope);' / 'return pack(c, edge, slope, sqrt(sqrt(clamp(al, 0.0001, 1.0))), open, h);' (trace_bake.wgsl:33-36) — and the halve repeats the same identity over the 2×2: 'let s = -n / sqrt(max(1.0 - dot(n, n), 0.02));' + 'al += (a * a + dot(s, s)) * 0.25;' / 'al -= dot(slope, slope);' / 'vec4f(sqrt(sqrt(clamp(al, 0.0001, 1.0))), rest.yzw)' (trace_mips.wgsl:13-27) — the E[X²]−E[X]² identity splitting the accumulated second moment into mean-slope (removed; it stays in the averaged normal 'normalize(vec3f(-slope, 1.0))') and variance (kept; folded into the mip's roughness through the fourth-root store). THE AXIS THIS RULE OWNS: mip-chain ENERGY accounting — a plain-mean roughness downscale loses the sub-texel slope-variance mass, so distance shading reads sharper than the geometry it represents (specular sparkle/aliasing at the coarse levels); the absorbing form keeps every level ≥ its OWN plain mean (E[r⁴]^¼ ≥ E[r] by the power-mean inequality, plus Var[s] ≥ 0 — the kept variance mass only pushes a level up from its own mean; from a UNIFORM parent a second halving provably never decreases the store), at one dot + one sqrt of extra ALU per texel ONCE at bake. THE HONEST BOUND: vs the MEAN, never vs every fine input — a skewed block {0.1, 0.1, 0.1, 0.9} stores ≈0.636 < 0.9 (the L4 mean trails the max; the fixture pins both arms). the halve's slope decode carries its own floor ('max(1.0 - dot(n, n), 0.02)' — the denominator floor keeping the decode finite at near-hemispherical normals) and the store clamps ('clamp(al, 0.0001, 1.0)'). ANTI-REGIME: chains whose coarse levels feed non-specular shading only (no specular energy to conserve — plain means serve); mip generation by the GPU's own box filter (the hook is the custom bake/halve pass, not an autogenerate mip chain); scalar roughness with no normal companion (no slope variance exists to absorb). Suggest-only (quality+perf decision content — the win is the picture at distance; no validator hosts it, the dial9/Batch-136 annotation class); no scanner pattern (pipeline-shape rule, corpus + fixtures authoritative — the B501s2 R12 precedent). Plan 635 T2 / Research 639 wave-2. Batch 626a.",
                "// THE DEFECT: the mip halve plain-means the roughness and the
// normal — the sub-texel slope variance vanishes, so the coarse level
// shades SHARPER than the geometry it represents (sparkle at distance).
@fragment
fn halve(v: Corner) -> Maps {
  let at = vec2i(v.at.xy) * 2;
  var rough = 0.0; var slope = vec2f(0.0);
  for (var k = 0; k < 4; k++) {
    let q = at + vec2i(k & 1, k >> 1u);
    rough += textureLoad(rest, q, 0).x * 0.25;
    let n = textureLoad(norm, q, 0).xy * 2.0 - 1.0;
    slope += -n * 0.25; // mean slope only — the variance mass is dropped
  }
  return Maps(rough, slope);
}",
                "// THE FIX: accumulate the roughness fourth moment BESIDE the slope
// energy, subtract the mean-slope energy, store the fourth root — the
// variance rides INTO the mip's roughness (monotone rougher).
@fragment
fn halve(v: Corner) -> Maps {
  let at = vec2i(v.at.xy) * 2;
  var slope = vec2f(0.0); var al = 0.0;
  for (var k = 0; k < 4; k++) {
    let q = at + vec2i(k & 1, k >> 1u);
    let r = textureLoad(rest, q, 0).x;
    let n = textureLoad(norm, q, 0).xy * 2.0 - 1.0;
    let s = -n / sqrt(max(1.0 - dot(n, n), 0.02));
    slope += s * 0.25;
    let a = r * r;
    al += (a * a + dot(s, s)) * 0.25;
  }
  al -= dot(slope, slope); // E[x²+y²] − |E[x,y]|² = the variance kept
  let n = normalize(vec3f(-slope, 1.0));
  // packed [0,1] — the next halve decodes with *2.0 - 1.0
  return Maps(sqrt(sqrt(clamp(al, 0.0001, 1.0))), n.xy * 0.5 + 0.5);
}",
                ShaderFamily::Numerics,
            ),
            rule(
                "dilation-invariant-feature-coordinate",
                "THE DECISION SOURCE (Research 639 wave-2, the uvea foreplay-eyes eye stack @ 34699c2f2e6b MPL-2.0, quotes byte-verified at the pin 2026-12-28): a surface whose ANATOMICAL STATE changes at runtime (the pupil dilates) keeps its authored maps valid by defining every feature in the DILATION-NORMALIZED coordinate — rho = (r − pupil_edge) / (iris_radius − pupil_edge), '0 at the pupil margin, 1 at the root' — verbatim, anatomy.rs:211-217: '/// Normalised iris coordinate: 0 at the pupil margin, 1 at the root.' + '/// Features are defined in this coordinate so dilation stretches the' + '/// stroma radially instead of scaling it.' + 'pub fn iris_rho(&self, r: f32, th: f32) -> f32 { let edge = self.pupil_edge(th); if self.veil <= 0.0 { return (r - edge) / (self.iris_radius() - edge); }' (the veil arm's nearest-opening form the second half). The mesh vertices re-derive per state by INVERTING the same coordinate ('let edge = self.pupil_edge(th); let r = edge + (ri - edge) * rho;' — iris_mesh, anatomy.rs:371-373), the baked maps ride the polar grid ('the iris uses polar (u = angle / 2pi, v = rho)' — the EyeMesh.uvs doc :327-329), and the map module's own contract repeats it ('Because features live in rho, pupil dilation stretches the stroma instead of scaling the picture.' — iris.rs:20-21; the collarette's position is rho-native, 'Collarette position in rho (0 pupil .. 1 root), about 0.3.' :111). THE AXIS THIS RULE OWNS: map-space parameterization — features keyed to the STATE-RELATIVE coordinate (one bake serves every state; the stretch IS the animation) vs features keyed to absolute space (a state change rescales or re-bakes the picture: the collarette drifts off the stroma, texel density breaks, or a per-state texture set ships). ANTI-REGIME: features that genuinely live in absolute space (a fixed highlight, a scar at a world position — normalizing moves them); state ranges where the state-relative frame folds (the normalization denominator → 0 at edge == radius — refuse loud, never divide); consumers needing world-space reads beside the map (keep both coordinates; the map samples the normalized one). Suggest-only (decision content — the win is one bake + the correct stretch; no validator hosts either axis); no scanner pattern (parameterization-shape rule, corpus + fixtures authoritative). Plan 635 T2 / Research 639 wave-2. Batch 626a.",
                "// THE DEFECT: the collarette keyed to ABSOLUTE radius — dilation
// rescales the picture around it (or forces a per-state re-bake).
fn feature_radius(pupil_edge: f32, iris_radius: f32) -> f32 {
  // absolute: 30% of the iris radius, pupil-independent
  0.3 * iris_radius
}
fn sample_map(r: f32, pupil_edge: f32, iris_radius: f32) -> f32 {
  // lookup keyed to absolute r — the map slides under the feature
  let u = r / iris_radius;
  tex_sample(u)
}",
                "// THE FIX: features live in the dilation-normalized coordinate —
// rho = (r − edge) / (radius − edge); the mesh inverts it per state,
// the one baked map serves every pupil width, the stretch IS the state.
fn iris_rho(r: f32, pupil_edge: f32, iris_radius: f32) -> f32 {
  (r - pupil_edge) / (iris_radius - pupil_edge)
}
fn feature_radius(pupil_edge: f32, iris_radius: f32) -> f32 {
  // rho 0.3 rides the margin: the collarette tracks the pupil
  pupil_edge + 0.3 * (iris_radius - pupil_edge)
}
fn sample_map(r: f32, pupil_edge: f32, iris_radius: f32) -> f32 {
  let rho = iris_rho(r, pupil_edge, iris_radius);
  tex_sample(rho)
}",
                ShaderFamily::MapSpace,
            ),
            rule(
                "cdlod-zero-crack-border-morph",
                "THE DECISION SOURCE (Research 639 wave-2, the neptune ocean stack @ b58d15aecd8e MPL-2.0, quotes byte-verified at the pin 2026-12-28): a tiled LOD grid erases the cracks at coarse/fine tile borders by MORPHING THE ODD-GRID VERTICES toward the even positions the coarser neighbor shares — the vertex stage reads the tile's ring box ('let box_center = tile_patch.ring_box_center_half.xy; let half_extent = tile_patch.ring_box_center_half.z; let morph_width = tile_patch.ring_box_center_half.w;' — ocean_render.rs vs_ocean_cdlod :925-927), ramps the morph by edge distance ('morph = 1.0 - smoothstep(0.02 * tile_size, morph_width, d_edge);' :933 — at the outermost rim d_edge ≤ 0.02·tile_size saturates the morph at 1, and that FULLY-SNAPPED rim is what closes the crack; beyond morph_width the smoothstep reads 1 and the fine interior stays unmorphed), moves ONLY the odd lattice points ('let vx_i = u32(round(local_grid.x)); let vz_i = u32(round(local_grid.y)); let odd_xz = vec2<f32>(f32(vx_i & 1u), f32(vz_i & 1u)); let rest_xz = raw_xz - odd_xz * (morph * d_fine);' :936-939 — at morph 1 an odd vertex lands exactly on the even neighbor's rest position, which the coarser mesh also samples: zero crack by construction, no stitching strips), and feeds the displaced-LOD selection the COARSENED spacing ('let d_eff = d_fine * (1.0 + morph);' :941 — the FFT cascade LOD tracks the morphed grid density, so displacement sampling stays consistent with the geometry the morph creates). THE DISARM GUARD IS LOAD-BEARING: the source computes the morph under 'var morph = 0.0; if (morph_width > 1e-4) { ... }' (:929-934) because the host sets morph_width = 0 on the outermost ring ('let morph_width = select(0.58 * tile_size, 0.0, ring + 1u >= ring_count);' :511) — a guard-less smoothstep(0.02·tile_size, 0.0, d_edge) has REVERSED edges (WGSL leaves edge0 ≥ edge1 undefined) whose naive formula collapses the whole ring to morph 1, the opposite of disarm. THE HOST HALF: the band width derives per patch (:511 — a fraction of tile size, ZERO on the outermost ring where no coarser neighbor exists, so the morph arms only where a seam can open; the patch row docs the contract '/// `[ring_box_center_x, ring_box_center_z, ring_half_extent_m, morph_width_m]`' :296-297). THE AXIS THIS RULE OWNS: vertex-stage LOD continuity — the parity-snapped morph (odd→even) makes two grids of different spacing agree exactly on shared vertices WITHOUT a separate stitch pass or index trick; the morph band + the d_eff coupling keep the displacement's LOD read on the same density the vertices now sample. ANTI-REGIME: continuous vertex position feeds (skin/skeletal deformation — the morph belongs to grid/terrain/patch LOD); index schemes that already stitch (reduced-triangle neighbors — the morph double-animates their shared edge); displacement read at a fixed LOD beside a morphed grid (the d_eff coupling IS the consistency clause — skip it and the fine displacement pops at the band). Suggest-only (decision content — the win is zero cracks at LOD borders; no validator hosts seam visibility); no scanner pattern (pipeline-shape rule, corpus + fixtures authoritative — the B501s2 R12 precedent). Plan 635 T2 / Research 639 wave-2. Batch 626a.",
                "// THE DEFECT: two adjacent tiles at different grid spacing share a
// border the coarse mesh samples only at its own vertices — the fine
// tile's odd vertices carry no matching coarse vertex: T-junction cracks.
@vertex
fn vs_tile(local_grid: vec2<f32>, tile: Tile) -> VsOut {
  let d_fine = tile.size / tile.grid_n;
  let raw_xz = tile.origin + local_grid * d_fine;
  let disp = sample_disp(raw_xz, d_fine); // every vertex displaced at the
  return place(raw_xz + disp);            // SAME fine lod — cracks open
}",
                "// THE FIX: the border band morphs the ODD vertices toward the even
// positions the coarse neighbor shares; the LOD read coarsens with it.
// The disarm guard is load-bearing — morph_width = 0 on the outermost
// ring makes the smoothstep edges REVERSED (WGSL-undefined), and the
// naive formula would collapse the whole ring to morph 1.
@vertex
fn vs_tile(local_grid: vec2<f32>, tile: Tile) -> VsOut {
  let d_fine = tile.size / tile.grid_n;
  let raw_xz = tile.origin + local_grid * d_fine;
  var morph = 0.0;
  if (tile.morph_width > 1e-4) {
    let d_edge = tile.half_extent - max(abs(raw_xz.x - tile.box_center.x),
                                        abs(raw_xz.y - tile.box_center.y));
    morph = 1.0 - smoothstep(0.02 * tile.size, tile.morph_width, d_edge);
  }
  let vx = u32(round(local_grid.x)); let vz = u32(round(local_grid.y));
  let odd = vec2<f32>(f32(vx & 1u), f32(vz & 1u));
  let rest_xz = raw_xz - odd * (morph * d_fine); // odd→even: zero crack
  let d_eff = d_fine * (1.0 + morph);            // the LOD read follows
  let disp = sample_disp(rest_xz, d_eff);
  return place(rest_xz + disp);
}",
                ShaderFamily::StageTraffic,
            ),
            // ── Batch 649 (Plan 650, renumbered 646→649 at landing — 646
            // was the mr-boxington landing's number): the ravine split
            // batch's shader half. diffusionstudio/
            // procedural-webgpu-vegitation @ 0aa45e9d, MIT.
            rule(
                "two-phase-wrapped-advection",
                "THE DECISION SOURCE (Research 653, diffusionstudio/procedural-webgpu-vegitation @ 0aa45e9ddb3008472da2518be7f75d680aa9022c MIT, quotes byte-verified at the pin — fresh T0 clone 2027-01-01): a texture pattern DRIFTED by a velocity (uv − vel·t) breaks at the time wrap or the velocity change — the coordinate grows without bound and every re-wrap shears the sampled field. The source wraps EACH pattern in TWO PHASE-HALF-PERIOD-APART samples and mixes by the phase position, waves.wgsl:1-9, verbatim: '// Wrap each drifting pattern in two phases so the velocity field can turn' / '// without shearing texture coordinates further every second.' then 'fn transport(st:vec2f,vel:vec2f,t:f32,scale:vec2f,layer:i32,level:f32)->vec4f{ let a=fract(t)-0.5; let b=fract(t+0.5)-0.5; let first=lod((st-vel*a)*scale,layer,level); let second=lod((st-vel*b)*scale+0.5,layer,level); return mix(first,second,abs(a)*2.); }' — a ∈ [−0.5, 0.5), b the half-period-later phase; the mix weight abs(a)·2 crossfades from `first` (weight 0 at a≈0) to `second` (weight 1 at |a|→0.5), so the wrap discontinuity of each phase's own fract falls exactly where its weight is zero and the sampled coordinate offset −vel·a stays bounded (|a| ≤ ½) forever. THE IN-RULE CLAUSES: (1) each phase's weight is zero when it wraps — the crossfade IS the continuity mechanism (a single-phase form needs either an unbounded coordinate or a shear at every wrap); (2) the SECOND sample carries the half-offset AFTER scaling — `+0.5` rides outside the `*scale` — decorrelating the two phases' texel grids (quote it exactly; the offset is one half-texel at the scaled granularity, valid ONLY where the two samples are exchangeable views of stochastic/noise-like content — a half-texel shift of structured art IS a visible change); (3) both samples read the SAME level/layer (the LOD arg passes through unchanged — the scheme never mixes mips). THE AXIS THIS RULE OWNS: bounded-coordinate drift — the two-phase crossfade keeps the sampling coordinate in a fixed window across unbounded time and arbitrary velocity changes, at the price of TWO samples per pattern instead of one. ANTI-REGIMES: zero/static velocity (both samples identical — the second is dead work); consumers needing ONE continuous coordinate chain (feedback/sim textures that write back — a two-phase read of a self-writing field double-counts); structured art (the exchangeability clause); single-frame or explicitly-bounded time (nothing wraps, the scheme is overhead). Suggest-only (quality+perf decision content — no validator hosts the picture-difference axis, the dial9/Batch-136 annotation class); no scanner pattern (corpus + fixtures authoritative — the B501s2 R12 precedent). Plan 650 / Research 653. FACE (count-neutral, folded HERE — the media-boundary clamp, wind.wgsl:10-17, quotes byte-verified at the pin): the same vegetation shader bounds a sample coordinate a SECOND way before its interpolation kernel — the wind gusts are a volume texture straddling the water line, and a filtered sample whose footprint crosses the media boundary blends aquatic agitation into dry-bank plants unless the coordinate is clamped into its medium first: 'fn windUVW(p:vec3f,aquatic:bool)->vec3f{ // Do not leak surface agitation into a dry bank through the // interpolation kernel when a plant straddles the water line. let centre=g.windOrigin.w*0.5; let y=select(max(centre,p.y),min(-centre,p.y),aquatic); let extent=vec3f(textureDimensions(gustNow))*g.windOrigin.w; return (vec3f(p.x,y,p.z)-g.windOrigin.xyz)/extent; }' — the clamp is on the COORDINATE (pre-kernel, a half-space select keyed by the plant's aquatic flag), never on the sampled value (post-sample clamping cannot undo a blend that already happened). THE AXIS THE FACE ADDS beside the owner's phase-wrap: both are coordinate guards placed BEFORE the filter — wrap (this rule) vs clamp (this face) — the guard position is the shared law, the mechanism is per-boundary (a periodic domain wraps, a media boundary clamps). Batch 649.",
                "// THE DEFECT: one drifting sample. The coordinate offset
// vel*t grows without bound; each time wrap or velocity change
// shears the sampled field (the pattern jumps or smears).
fn drift(st: vec2<f32>, vel: vec2<f32>, t: f32, tex: texture_2d<f32>,
         s: sampler, level: f32) -> vec4<f32> {
  let uv = (st - vel * t);
  return textureSampleLevel(tex, s, uv, level);
}",
                "// FIXED: two phases half a period apart, mixed by the phase
// position; each phase's fract-wrap falls where its weight is zero,
// so the coordinate offset stays bounded and no wrap shears.
// NOTE: the +0.5 half-offset rides AFTER the scale, and the two
// samples must be exchangeable (stochastic content).
fn drift(st: vec2<f32>, vel: vec2<f32>, t: f32, tex: texture_2d<f32>,
         s: sampler, level: f32) -> vec4<f32> {
  let a = fract(t) - 0.5;
  let b = fract(t + 0.5) - 0.5;
  let first = textureSampleLevel(tex, s, st - vel * a, level);
  let second = textureSampleLevel(tex, s, st - vel * b + 0.5, level);
  return mix(first, second, abs(a) * 2.0);
}",
                ShaderFamily::SampleBudget,
            ),
            rule(
                "analytic-cubic-bspline-two-linear-taps",
                "THE DECISION SOURCE (Research 653, diffusionstudio/procedural-webgpu-vegitation @ 0aa45e9ddb3008472da2518be7f75d680aa9022c MIT, quotes byte-verified at the pin — fresh T0 clone 2027-01-01): a bicubic texture reconstruction (a 4×4-texel support: 16 taps through hardware bilinear, or a gather ladder) is replaced by FOUR linear taps at analytically offset positions — per axis with px the sample position in texel-center units, i = floor(px), u = fract(px): a = (1−u)³/6, d = u³/6, s = B₁(u) = (4−6u²+3u³)/6, then a LEFT tap at (base − a/s)/size covering texels {i−1, i} and a RIGHT tap at (base+1 + d/(1−s))/size covering {i+1, i+2}, blended s / 1−s — and the separable corner form reproduces the uniform cubic B-spline EXACTLY. waves.wgsl:30-52, verbatim (the reason is load-bearing, carried in-rule): '// Cubic reconstruction of both wave bands. Slope continuity matters' / '// for the reflection because the glitter path magnifies tiny tilts.' then 'let base=floor(px)+vec2f(0.5,3072.5); let size=vec2f(textureDimensions(torrent)); let lo=(base-a/s)/size; let hi=(base+1.+d/(1.-s))/size; let bl=textureSampleLevel(torrent,linearClamp,lo,0.); let br=textureSampleLevel(torrent,linearClamp,vec2f(hi.x,lo.y),0.); let tl=textureSampleLevel(torrent,linearClamp,vec2f(lo.x,hi.y),0.); let tr=textureSampleLevel(torrent,linearClamp,hi,0.); return mix(mix(tr,tl,s.x),mix(br,bl,s.x),s.y)*fade;' — MEASURED: this batch's fixture sweeps 320 positions against the direct 4-center-tap B-spline sum and pins max|Δ| = 0 (the identity is exact; Catmull-Rom diverges 0.92 — the scheme is the B-spline, not any cubic). THE IN-RULE CLAUSES: (1) LINEAR sampling only — the trick builds on the hardware bilinear weights (a nearest/point sampler breaks the identity); (2) the tap offsets are a/s and d/(1−s) (note the code's s = a + B₁(u) — the partition-of-unity pair sum), provably within [0, 1/5] for all u (left ≤ 1/5 at u→0, → 0 at u→1; right → 1/5 as u→1, 0 at u→0) so each tap never leaves its texel pair; (3) clamp addressing at the borders (the source's linearClamp — edge texels duplicate, and the caller's fade ramp to zero at the region edges makes the border band invisible); (4) the blend factor is s (left/low weight) — the mix argument order is the identity's sign, a swap silently moves half a texel of weight. THE AXIS THIS RULE OWNS: sample-count — 16 → 4 taps for exact bicubic, the win bought with two adds, a divide pair and the analytic weights. ANTI-REGIMES: content that does not need cubic (bilinear is the right budget where slope continuity is not consumed — the reason clause cuts both ways); mip-mapped reads needing the derivative chain (the taps read ONE level, level 0 in-source — an implicit-LOD consumer needs the loop-carried-sample owner's analysis first); non-clamp addressing near borders without the fade guard. Suggest-only (decision content — no validator hosts the picture axis; the identity itself is CPU-fixture-pinned); no scanner pattern (corpus + fixtures authoritative). COMPOSE: kernel_opt `deterministic-moe-accumulate-fixed-point-atomic` entries_gpu_208's neptune face (the P2G quadratic-B-spline SPLAT — the write-side scatter twin: that face splats weights to a grid, this rule reconstructs from one; same analytic-B-spline-weight family, read side vs write side — compose-cite, never merge). Plan 650 / Research 653. Batch 649.",
                "// THE DEFECT: bicubic the naive way — 16 bilinear taps (one per
// support texel), each row cubic-blended by hand. 16 fetches + 12 blends.
fn bicubic(tex: texture_2d<f32>, s: sampler, px: vec2<f32>, size: vec2<f32>)
          -> vec4<f32> {
  let base = floor(px) - 1.0;
  var acc = vec4<f32>(0.0);
  for (var y = 0; y < 4; y = y + 1) {
    for (var x = 0; x < 4; x = x + 1) {
      let w = bspline_weight(px - (base + vec2<f32>(f32(x), f32(y))));
      acc = acc + w * textureSampleLevel(tex, s,
            (base + vec2<f32>(f32(x), f32(y))) / size, 0.0);
    }
  }
  return acc;
}",
                "// FIXED: four linear taps at analytic offsets reproduce the
// cubic B-spline exactly (fixture-pinned): per axis, left tap at
// base - a/s covers {i-1, i}, right tap at base+1 + d/(1-s) covers
// {i+1, i+2}, blended s / (1-s). LINEAR sampling only; clamp at borders.
fn bicubic(tex: texture_2d<f32>, s: sampler, px: vec2<f32>, size: vec2<f32>)
          -> vec4<f32> {
  let i = floor(px);
  let u = fract(px);
  let v = 1.0 - u;
  let a = v * v * v / 6.0;
  let d = u * u * u / 6.0;
  let bs = a + (4.0 - 6.0 * u * u + 3.0 * u * u * u) / 6.0;
  let base = i + 0.5;
  let lo = (base - a / bs) / size;
  let hi = (base + 1.0 + d / (1.0 - bs)) / size;
  let bl = textureSampleLevel(tex, s, lo, 0.0);
  let br = textureSampleLevel(tex, s, vec2<f32>(hi.x, lo.y), 0.0);
  let tl = textureSampleLevel(tex, s, vec2<f32>(lo.x, hi.y), 0.0);
  let tr = textureSampleLevel(tex, s, hi, 0.0);
  return mix(mix(tr, tl, bs.x), mix(br, bl, bs.x), bs.y);
}",
                ShaderFamily::SampleBudget,
            ),
        ],
    }
}

#[test]
fn plan528_shader_pairs_preserve_interfaces() {
    let corpus = build_shader_seed_corpus();
    for id in [
        "pass-sharing-classified-by-invalidation",
        "sine-hash-portability",
        "smoothstep-ordered-edges",
    ] {
        let row = corpus.entries.iter().find(|r| r.rule_id == id).unwrap();
        let check = super::verify::tier0_verdict(&row.buggy_code, &row.fixed_code);
        assert!(
            check.parses && check.entry_points_intact && check.bindings_unchanged,
            "{id}"
        );
        assert!(
            row.shader_concept
                .contains("UPSTREAM: present-by-construction")
        );
        #[cfg(feature = "shader_verify")]
        assert_eq!(
            super::verify::validate_naga(&row.fixed_code),
            Ok(Some(true)),
            "{id}"
        );
    }
}
