// Batch 458 — the meshoptimizer → rust_perf mesh-processing transcription
// (Plan 442, Research 475). Source: zeux/meshoptimizer @
// `a225a5772c29aef9fc8c182791dcaba048817cf9` (MIT © 2016-2026 Arseny
// Kapoulkine, v1.3-era tip = the PR #1116 `simdtune` merge; T0 re-clone
// 2026-12-06 tip == pin, every Research-475 quote byte-verified at the
// clone: the README pipeline block + 'the order is important!', the
// vcache score-table tuning comment, Giesen's Morton cite + part1By2 +
// the 20-bit masks, the simplifier vertex-kind lattice + its rule-of-
// thumb line, meshoptimizer.h LockBorder + the sloppy API doc, cluster-
// lod.h's simplify_error_factor_sloppy = 2.0, the gltf/ overdraw grep
// EMPTY, and README L120's fetch-on-final-index-buffer law).
//
// FIVE `rust_perf` rules — the mesh-processing family seed (0 prior
// owners; the nearest neighbor is the bevy family). ALL suggestion-grade
// `NotBenchable` `bench_spec: None`:
// R1 NotBenchable-on-wall (the win is GPU post-transform-cache/fetch
// behavior; the pre-registered two-metric modeled axis is asserted by
// the fixture — the validator fallback clause of the verdict FIRED: the
// rust_perf_bench template prices ns/iter + allocs only, a two-metric
// conjunction on modeled renderer behavior is inexpressible, and any
// single-axis expressible arm would be order-blind again — the exact
// defect the verdict rewired away from);
// R2/R3 NotBenchable-by-domain (downstream locality / mesh visual
// quality); R4/R5 measurement-honesty (the error budget / the posture
// gate).
//
// T1 dedup re-runs (landing HEAD, this batch's claim commit a984e73f,
// 3+ vocabularies): `vertex.?cache|forsyth|tipsy|acmr|overdraw|quadric|
// meshlet|simplif|spatial.?sort|morton|stripif|index.?remap|meshopt|
// vertex.?fetch|vertex.?buffer` over `src/**/*.rs` — ZERO mesh-family
// owners (the hits unrelated: entries_38 BDD post-simplify internals;
// clippy proposer internals named `simplify*`; entries_115 the kumo
// storage-order batch law — sort ACCESS BATCHES by storage key, a host
// io axis, not the GPU fetch-reorder axis; entries_100's THP 'kernel
// remap' unrelated). `lod` hits: shader_perf texture-sampling LOD only
// — a different domain sharing only the word. kernel_opt
// entries_popcorn.rs:463's in-rule note 'a simple rectangular tiling
// beat Morton order in practice' re-read and adjudicated in R2's notes
// (device tile traversal vs host vertex layout, compose never merge).
//
// Fixtures: `corpus/fixtures/b458_perf_fixtures.rs` — compiled AND
// executed standalone (rustc --edition 2021 --test, debug AND -O)
// BEFORE entry, 7/7 green both postures, zero warnings. R1's fixture
// carries the REVERSED-ORDER FALSIFIER ARM (the pre-registered
// falsifier: the reversed pipeline passes the ACMR bar and FAILS the
// overfetch bar — proving the single-ACMR axis is order-blind and the
// two-metric pair load-bearing).

use crate::domains::rust_perf::PerfRule;

/// Batch 458 — the meshoptimizer mesh-processing `rust_perf` rules.
#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b458_rules() -> Vec<PerfRule> {
    vec![
        r1_pipeline_order_cache_before_fetch_reorder(),
        r2_spatial_morton_presort_before_vertex_optimization(),
        r3_simplify_locks_seam_border_vertices(),
        r4_sloppy_simplify_fast_path_exact_for_final_tiers(),
        r5_overdraw_reorder_optional_two_regime(),
    ]
}

// ---------------------------------------------------------------------------
// R1 — pipeline-order-cache-before-fetch-reorder
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r1_pipeline_order_cache_before_fetch_reorder() -> PerfRule {
    let name = "when an indexed mesh is optimized for a GPU renderer, the pipeline ORDER is decision content: vertex-cache optimization MUST precede vertex-fetch optimization — the fetch pass renumbers vertices to match the CURRENT triangle order, so running it before the cache pass fits the vertex layout to a triangle order the cache pass is about to destroy (the tuned order is index, vcache, optional overdraw, vfetch, quantize, filter, shadow-index — 'the order is important!')".to_string();
    let notes = "DECISION CONTENT, suggestion-only, NotBenchable-on-wall (the win metric is GPU post-transform-cache/fetch behavior on the RENDERER, not host wall-time — the Batch-136 annotation class; the pre-registered two-metric modeled axis is asserted by the fixture, never by a validator cell — the pre-registration clause below). SOURCE: zeux/meshoptimizer @ `a225a5772c29aef9fc8c182791dcaba048817cf9` (MIT, v1.3-era tip = the PR #1116 merge; T0 re-clone 2026-12-06 tip == pin, every quote byte-verified at the clone). THE PIPELINE LAW, README 'Core pipeline' verbatim: 'When optimizing a mesh, to maximize rendering efficiency you should typically feed it through a set of optimizations (the order is important!)' — 1. Indexing / 2. Vertex cache optimization / 3. (optional) Overdraw optimization / 4. Vertex fetch optimization / 5. Vertex quantization / 6. Index filtering / 7. (optional) Shadow indexing. THE LOAD-BEARING HALF, README verbatim: 'This optimization has to be performed on the final index buffer since the optimal vertex order depends on the triangle order.' — the fetch pass renumbers vertices to match the CURRENT triangle order; run it before the cache pass and the layout is fitted to an order the cache pass is about to destroy. THE CACHE HALF: vcacheoptimizer.cpp cites Tom Forsyth 2006 (Linear-Speed Vertex Cache Optimisation) + Sander/Nehab/Barczak 2007 in-file, and the score tables carry the tuning comment verbatim: 'Tuned to minimize the ACMR of a GPU that has a cache profile similar to NVidia and AMD' (kCacheSizeMax = 16 — the FIFO cache class the README also names for optimizeVertexCacheFifo 'with a recommended cache size of 16'). THE PRE-REGISTERED TWO-METRIC AXIS (verdict round 1 rewiring): a single-ACMR axis is ORDER-BLIND — the REVERSED order (fetch then cache) ties or wins ACMR (the cache pass reorders triangles LAST either way) while REGRESSING fetch overfetch (the vertex layout was fitted to the pre-cache triangle order); the bars are (a) ACMR (modeled 16-entry FIFO miss ratio) non-regression vs naive AND (b) fetch overfetch (bytes fetched / unique vertex bytes under a 64-B cache-line model) improvement vs naive, with the REVERSED-order arm the pre-registered falsifier (it must pass (a) and FAIL (b) — the proof the pair is load-bearing). THE VALIDATOR FALLBACK (pre-registered in Plan 442 T2, FIRED at authoring): the rust_perf_bench template prices ns/iter + alloc counts only — a two-metric conjunction on modeled renderer behavior is inexpressible (the B440 model-FS op-count precedent was consulted and does not transfer: its op count IS expressible as executed work; a modeled cache-miss count expressed as executed work would still price only the primary axis and stay order-blind) — so the rule lands suggestion-only bench_spec None and the fixture IS the executed evidence. DEDUP (T1 at landing HEAD, 3+ vocabularies, in the batch header + here): `vertex.?cache|forsyth|tipsy|acmr|overdraw|quadric|meshlet|simplif|spatial.?sort|morton|stripif|index.?remap|meshopt|vertex.?fetch|vertex.?buffer` over src/**/*.rs — ZERO mesh-family owners (hits unrelated: entries_38 BDD post-simplify internals; clippy proposer internals named simplify*; entries_115 the kumo storage-order law — sort ACCESS BATCHES by storage key for sequential host io, not the GPU fetch-reorder axis; entries_100 THP 'kernel remap' unrelated). REGIME: any mesh-processing pipeline feeding a GPU renderer (asset pipelines, LOD generators, exporters) — the order pair applies whenever BOTH passes run. ANTI-REGIMES: single-pass pipelines (cache-only or fetch-only — no order pair to get wrong; fetch-only still helps host-side bandwidth); CPU-consumed meshes (no post-transform cache in the consumer). UPSTREAM: n/a (their own landed decision — the README documents it; P113 present-at-pin). Fixture b458 F1 (f458_r1a the three-arm two-metric comparison incl. the reversed falsifier; f458_r1b the determinism re-run). Plan 442 / Research 475. Batch 458.".to_string();
    PerfRule {
        rule_id: "pipeline-order-cache-before-fetch-reorder".to_string(),
        name,
        category: "layout".to_string(),
        buggy_code: r"//! ANTI-PATTERN: vertex-fetch optimization runs BEFORE the vertex-cache
//! pass. The fetch pass renumbers vertices to match the CURRENT triangle
//! order; the cache pass then reorders triangles — and the vertex layout
//! is now fitted to an order that no longer exists.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to meshoptimizer in the rule's context_notes.

struct Mesh {
    indices: Vec<u32>,
    vertices: Vec<[f32; 3]>,
}

/// WRONG ORDER: the layout is fitted to the authored triangle order,
/// which the cache pass (running after) immediately reorders away.
fn optimize_pipeline_naive(mesh: &mut Mesh, cache_size: usize) {
    // 4. vertex fetch — renumbers vertices for the CURRENT triangle order
    fetch_reorder(&mut mesh.indices, &mut mesh.vertices);
    // 2. vertex cache — reorders TRIANGLES; the fetch layout is stale now
    cache_reorder(&mut mesh.indices, cache_size);
}"
        .to_string(),
        fixed_code: r"//! THE LAW: cache BEFORE fetch ('the order is important!'). The cache
//! pass produces the FINAL triangle order; the fetch pass then renumbers
//! vertices to match it — post-transform cache behavior AND fetch
//! locality are both optimal at once. Overdraw (optional, posture-gated)
//! sits at step 3, between them.
//!
//! ORIGINAL machinery; the law is cited to meshoptimizer in the rule's
//! context_notes. README: 'the order is important!' and 'This
//! optimization has to be performed on the final index buffer since the
//! optimal vertex order depends on the triangle order.'

fn optimize_pipeline(mesh: &mut Mesh, cache_size: usize) {
    // 2. vertex cache — produces the FINAL triangle order first
    cache_reorder(&mut mesh.indices, cache_size);
    // 3. (optional) overdraw — posture-gated (see the two-regime rule)
    // 4. vertex fetch — renumbers vertices for the FINAL triangle order
    fetch_reorder(&mut mesh.indices, &mut mesh.vertices);
    // 5. quantize / 6. filter / 7. (optional) shadow-index follow
}"
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R2 — spatial-morton-presort-before-vertex-optimization
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r2_spatial_morton_presort_before_vertex_optimization() -> PerfRule {
    let name = "a vertex or attribute stream with no implied traversal order (point clouds, authored buffers) gets a SPATIAL LAYOUT first — quantize each position axis to ~20 bits, Morton-interleave the three keys, sort by the interleaved value — so every downstream pass (compression, cache, fetch) starts from spatially coherent data instead of authored order".to_string();
    let notes = "DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win is downstream-pass locality — compression ratio / cache behavior — priced by the downstream consumer, the Batch-136 annotation class). SOURCE: zeux/meshoptimizer @ `a225a5772c29aef9fc8c182791dcaba048817cf9` (MIT, the T0 pin, tip == pin at the 2026-12-06 re-clone) — spatialorder.cpp:7 cites 'Fabian Giesen. Decoding Morton codes. 2009' in-file; part1By2 carries the shape verbatim: '// \"Insert\" two 0 bits after each of the 20 low bits of x' and the key packs `part1By2(x) | (part1By2(y) << 1) | (part1By2(z) << 2)` over 20-bit-per-axis quantization (the `(1 << 20) - 1` masks drive the recursive split walk); the README (compression section) verbatim: 'The vertex codec tries to take advantage of the inherent locality of sequential vertices and identify bit patterns that repeat in consecutive vertices. Typically, vertex cache + vertex fetch provides a reasonably local vertex traversal order; without an index buffer, it is recommended to sort vertices spatially (via meshopt_spatialSortRemap) to improve the compression ratio.' THE LAW: no-implied-order streams get spatial coherence FIRST, then the downstream passes run on coherent data. THE ADJUDICATION (plan T1, both directions in-rule): kernel_opt entries_popcorn.rs:463 carries the in-rule note 'a simple rectangular tiling beat Morton order in practice. Re-profile after applying' — that is a DEVICE tile-TRAVERSAL data point (a GPU sampler walking a grid, where rectangular tiles beat Morton); THIS rule is a HOST vertex-buffer LAYOUT pre-pass (one sort before the downstream passes run once) — the measured loser there is not the measured winner here; the popcorn note's own 'Re-profile after applying' clause is the compose discipline; cite both directions, never merge. REGIME: point clouds and attribute streams feeding compression; authored vertex buffers entering an optimize pipeline; spatial data in 2-3 dimensions. ANTI-REGIMES: streams with a natural traversal order (an indexed mesh's vertices are ordered by R1's cache/fetch passes — re-presorting AFTER those passes would undo them); one-dimensional data (Morton degenerates to a plain sort); tiny buffers (the sort cost dominates). UPSTREAM: n/a (their landed implementation). Fixture b458 F2 (the interleave bit law on known values + the presort locality improvement on a seeded point cloud — consecutive-neighbor stride shrinks). Plan 442 / Research 475. Batch 458. FACE (Batch 628e — Plan 635 T6 / Research 639, count-neutral — Foreplay @ `2df00741a6de` MPL-2.0, foreplay-render/src/wavefront_restir.rs:423-525 + the sort kernel :1802-1945; T0b verified; verdict a99f6c38 r1 corrections applied): the RAY-SORT instance of this rule's spatial-Morton locality law — the sort key is a fused 8-byte `BounceMortonKey { morton_30bit, ray_index }` where ray_index is a PAYLOAD/BACK-REFERENCE carried through the swap, NOT a tie-break: the workgroup bitonic sort compares only `wg_keys` (`a > b` / `a < b`) and bitonic sort is not stable, so equal keys have no index-defined order (the r1 correction of the 'total order' claim); the sort is LOCAL to a 64-ray workgroup (`var<workgroup> wg_keys: array<u32, 64>`) — no global ray order, only per-workgroup coherence. The code is bounce-ONLY by contract (the module doc pins it verbatim: 'bounce-only 30-bit Morton Z-order ray sorting in var<workgroup> (never on primary rays)' — primary rays are already screen-coherent, sorting them pays without a locality win: the regime clause as a hard boundary), and the encoding is TWO-LEVEL: per axis the 10 bits carry the 5-bit spatial cell HIGH and a 5-bit quantized direction COMPONENT LOW (`(px << 5) | dx`, 32 direction levels per axis — the in-source 'octant' comment is loose; the true octant bin is the separate `RestirPgCell::octant_bin`), so Z-order interleaves position-major/direction-minor — rays in one spatial cell sort adjacent before direction refines within it. Positions quantize to a ±64-unit window at 0.25 stride (clamped 0..31), directions map [0,1)→[0,32) with a 0.999 ceiling keeping the expand in-range. Same law (a spatial Morton key before a locality-sensitive pass), different object (per-workgroup ray coherence, not vertices for a codec/cache).".to_string();
    PerfRule {
        rule_id: "spatial-morton-presort-before-vertex-optimization".to_string(),
        name,
        category: "layout".to_string(),
        buggy_code: r"//! ANTI-PATTERN: an unordered stream (point cloud, authored buffer) fed
//! straight into the downstream pass. Consecutive vertices have no
//! spatial relationship — the compressor finds no repeated bit patterns
//! and every locality-sensitive pass pays authored-order scatter.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to meshoptimizer in the rule's context_notes.

fn encode_point_cloud_naive(points: &[[f32; 3]]) -> Vec<u8> {
    // authored order: spatially incoherent — the encoder's per-vertex
    // delta predictor sees noise, the compression ratio suffers.
    encode_stream(points)
}"
        .to_string(),
        fixed_code: r"//! THE LAW: presort spatially first (Giesen Morton over ~20-bit
//! quantized axes), then run the SAME downstream pass — the encoder's
//! predictor now sees spatial coherence and the locality-sensitive
//! passes start coherent.
//!
//! ORIGINAL machinery; the law is cited to meshoptimizer in the rule's
//! context_notes. README: 'without an index buffer, it is recommended
//! to sort vertices spatially (via meshopt_spatialSortRemap) to improve
//! the compression ratio.'

fn encode_point_cloud(points: &mut Vec<[f32; 3]>) -> Vec<u8> {
    // 0. the spatial presort: quantize to 20 bits/axis, interleave, sort
    morton_presort(points);
    // the SAME downstream pass as before, now over coherent data
    encode_stream(points)
}"
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R3 — simplify-locks-seam-border-vertices
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r3_simplify_locks_seam_border_vertices() -> PerfRule {
    let name = "lossy mesh simplification must respect the vertex-KIND lattice — manifold vertices may collapse onto anything, border/seam only onto their own kind or locked, complex onto complex/locked, fringe only onto fringe ('a rule of thumb is that collapsing kind A into kind B preserves the kind B in the target vertex') — with seam and border vertices locked by default, because an unlocked collapse across a UV or normal seam welds the two attribute wedges of one position into one and cracks the seam".to_string();
    let notes = "DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win metric is mesh visual quality — attribute seams surviving simplification — no validator hosts it; the correctness axis is fixture-asserted). SOURCE: zeux/meshoptimizer @ `a225a5772c29aef9fc8c182791dcaba048817cf9` (MIT, the T0 pin, tip == pin) — simplifier.cpp:23-30 carries the provenance chain in-file (Garland & Heckbert 1997 quadric error metrics; Garland 1999; Lindstrom 2000; Teschner et al. 2003; Van Sandt et al. 2019 interpolation search; Hoppe attribute quadrics 1999/2000); the vertex-KIND lattice names six kinds (Kind_Manifold / Kind_Border / Kind_Seam / Kind_Complex / Kind_Fringe / Kind_Locked — 'on an attribute seam with exactly two attribute seam edges' the seam's own comment) and the collapse table carries the rule of thumb VERBATIM (simplifier.cpp:308-312): 'a rule of thumb is that collapsing kind A into kind B preserves the kind B in the target vertex' with the worked example 'for example, while we could collapse Complex into Manifold, this would mean the target vertex isn't Manifold anymore'; meshoptimizer.h:469 verbatim: 'meshopt_SimplifyLockBorder = 1 << 0' — 'Do not move vertices that are located on the topological border (vertices on triangle edges that don't have a paired triangle). Useful for simplifying portions of the larger mesh.'; the README names both poles: the exact simplifier 'follows the topology of the original mesh in an attempt to preserve attribute seams, borders and overall appearance', and the permissive/locking escape 'provides a balance between simplification quality and attribute preservation, and usually results in higher quality LODs for the same target triangle count (and dramatically higher quality compared to meshopt_simplifySloppy)'. THE LAW: an unlocked collapse across a UV or normal seam welds the two attribute WEDGES of one POSITION into one — the seam cracks (texture stretches, normals average). THE LANE MAPPING (Research 475 lane intel, recorded-not-filed): the seal body-LOD generator (riir-vessel lod.rs) is deterministic vertex clustering — the sloppy class, which does not preserve seams; the quadric ladder's lock surface is the quality upgrade's precondition, and the skinned-mesh cell + determinism receipts are the adopting lane's gates. REGIME: any lossy mesh simplification feeding a renderer with attributes (UV, normals, skin weights). ANTI-REGIMES: position-only output (no attributes to crack — the lattice still governs topology, but the seam rows relax); the documented Permissive trade (meshopt_SimplifyPermissive collapses ACROSS seams only where vertex_lock protects the ones that matter — a stated balance, never the silent default). UPSTREAM: n/a (their landed decision). Fixture b458 F3 (f458_r3a the lattice gate refuses the seam collapse the naive collapse welds — wedge count preserved; f458_r3b the tamper arm — flipping one lattice entry cracks the seam, proving the table load-bearing). Plan 442 / Research 475. Batch 458. FACE (Batch 628e — Plan 635 T6 / Research 639, count-neutral — Foreplay @ `2df00741a6de` MPL-2.0, foreplay-render/src/nanite_cluster_gpu.rs:2302-2368; T0b verified; verdict a99f6c38 r1 correction applied to the flip-gate reading): the COLLAPSE-SAFETY GATE family instance beside this rule's seam/border locks — a QEM edge collapse commits only after three independent refusals: (a) the ABSOLUTE DEGENERATE floor — the merged triangle's cross-product length² ≤ 1e-20 refuses (a zero-area sliver never enters the mesh); (b) the NORMAL-EXISTENCE gate — the flip test `dot(new_normal, old_n) < 0.35` (cos ≈ 69.5°) runs only when a stored normal EXISTS (`old_n.length_squared() > 0.5`): normals are stored `normalize_or_zero` (:2403), so the gate is a zero-vs-unit existence test (any threshold inside (0,1) behaves the same), NOT a sliver measurement — a thin triangle with a valid normal still votes, only the near-zero-area triangle (zero normal) abstains; (c) the PINCHED FIN-FOLD rejection — the collapsed triangle's SORTED vertex triple is compared against every existing sorted triple incident to the target vertex, equality refuses (the collapse would duplicate an existing triangle — a zero-volume fin fold); a collapse failing any gate is skipped, never committed with a repaired normal. Compose: the locks rule owns WHICH vertices may move (the kind lattice); the face adds the WHAT-A-MOVE-MAY-CREATE safety gate on the same simplify pass — the two halves together are the quality contract.".to_string();
    PerfRule {
        rule_id: "simplify-locks-seam-border-vertices".to_string(),
        name,
        category: "complexity".to_string(),
        buggy_code: r#"//! ANTI-PATTERN: the cheapest-edge collapse with NO kind gates — any
//! vertex may collapse onto any target, so a SEAM vertex (two attribute
//! wedges of one position: the front UV and the back UV) collapses
//! across the seam and the two wedges weld into one.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to meshoptimizer in the rule's context_notes.

enum Kind {
    Manifold,
    Border,
    Seam,
    Complex,
    Fringe,
    Locked,
}

/// WRONG: kind-blind — the cheapest edge wins whatever the kinds are.
fn collapse_naive(candidates: &[(usize, usize, f32)]) -> (usize, usize) {
    let (a, b, _) = candidates
        .iter()
        .min_by(|x, y| x.2.total_cmp(&y.2))
        .expect("non-empty");
    (*a, *b) // a seam vertex may land on a manifold target: wedges weld
}"#
        .to_string(),
        fixed_code: r#"//! THE LAW: the kind lattice gates every collapse; seam/border are
//! LOCKED by default (meshopt_SimplifyLockBorder / vertex_lock). The
//! table is the source's own kCanCollapse shape: collapsing A into B
//! must be allowed by the lattice, else typed refusal.
//!
//! ORIGINAL machinery; the law is cited to meshoptimizer in the rule's
//! context_notes. simplifier.cpp: 'a rule of thumb is that collapsing
//! kind A into kind B preserves the kind B in the target vertex.'

const LOCK_BORDER: bool = true;

fn collapse_latticed(
    candidates: &[(usize, usize, f32)],
    kinds: &[Kind],
) -> Result<(usize, usize), Refused> {
    let (a, b, _) = candidates
        .iter()
        .min_by(|x, y| x.2.total_cmp(&y.2))
        .expect("non-empty");
    let (ka, kb) = (kind_of(kinds[*a]), kind_of(kinds[*b]));
    if LOCK_BORDER && matches!(ka, Kind::Border | Kind::Seam) {
        return Err(Refused::LockedKind); // the seam survives simplification
    }
    if can_collapse(ka, kb) {
        Ok((*a, *b))
    } else {
        Err(Refused::Lattice) // kind B is preserved in the target vertex
    }
}"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R4 — sloppy-simplify-fast-path-exact-for-final-tiers
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r4_sloppy_simplify_fast_path_exact_for_final_tiers() -> PerfRule {
    let name = "the fast sloppy simplifier (vertex clustering — 'sacrificing mesh appearance for simplification performance') is admissible ONLY for the final/coarsest LOD tiers, and its result error is AMPLIFIED by a disclosed factor (the cluster-LOD reference ships 2.0: 'scale error up to account for appearance degradation') before the error feeds LOD distance selection — near tiers take the exact quadric path, and a sloppy error booked raw understates the deformation the viewer sees".to_string();
    let notes = "MEASUREMENT-HONESTY (the quality-cost budget), suggestion-only NotBenchable-by-domain (the fast path's win is simplification THROUGHPUT in a mesh pipeline — priced by the pipeline, not a host wall clock; the ERROR honesty is the decision content). SOURCE: zeux/meshoptimizer @ `a225a5772c29aef9fc8c182791dcaba048817cf9` (MIT, the T0 pin, tip == pin) — meshoptimizer.h:571-580, the sloppy API's own doc verbatim: 'Mesh simplifier (sloppy) — Reduces the number of triangles in the mesh, sacrificing mesh appearance for simplification performance. The algorithm doesn't preserve mesh topology but can stop short of the target goal based on target error.'; demo/clusterlod.h:42-43 + :489 verbatim: '// amplify the error of clusters that go through sloppy simplification to account for appearance degradation' + 'float simplify_error_factor_sloppy;' then '*error *= config.simplify_error_factor_sloppy; // scale error up to account for appearance degradation' — the shipped default 2.0 (clusterlod.h:723 'config.simplify_error_factor_sloppy = 2.0f'), armed behind the fallback gate ('use permissive or sloppy simplification but only if regular simplification gets stuck' — clusterlod.h:54-56 'bool simplify_fallback_sloppy'); the README: sloppy 'doesn't follow the topology of the original mesh. This means that it doesn't preserve attribute seams or borders... In general, this algorithm produces meshes with worse geometric quality and poor attribute quality compared to meshopt_simplify.' THE TWO-REGIME: exact quadric for near tiers (quality dominates at close range); sloppy admissible for the FINAL/coarsest tiers where the screen-space cost of the extra deformation is small — with its result_error AMPLIFIED by the disclosed factor before it feeds distance selection, never booked raw. THE HONESTY TOOTH: a raw sloppy error understates the deformation the viewer sees; distance logic reading it raw places the coarse tier too close. THE LANE MAPPING (Research 475): the seal body-LOD generator IS the sloppy class (vertex clustering on a grid); the adopt-or-price decision — swap the core to quadric, or keep clustering and book its error amplified — rides the LOD-generator upgrade issue the adopting lane files (T7), never silent. REGIME: LOD-chain generation with mixed algorithm tiers; any fast/lossy path whose error estimate feeds a downstream decision. ANTI-REGIMES: all-exact pipelines (nothing to budget); sloppy where the result is consumed position-only (no appearance to degrade — the factor is then pure margin, still harmless). UPSTREAM: n/a (their landed decision — the factor is their own shipped constant). Fixture b458 F4 (the budget arithmetic — amplified booked, raw understates — + the near-tier typed refusal). Plan 442 / Research 475. Batch 458.".to_string();
    PerfRule {
        rule_id: "sloppy-simplify-fast-path-exact-for-final-tiers".to_string(),
        name,
        category: "measurement-honesty".to_string(),
        buggy_code: r"//! ANTI-PATTERN: the sloppy fast path for EVERY tier, with its raw
//! result error fed straight to LOD distance selection — the coarse
//! tier's true deformation is understated, so the distance logic places
//! it too close.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to meshoptimizer in the rule's context_notes.

struct LodTier {
    tier: usize,
    target_tris: usize,
}

/// WRONG: one algorithm for all tiers, the error booked raw.
fn build_lod_naive(mesh: &Mesh, t: &LodTier) -> (Vec<u32>, f32) {
    // sloppy everywhere — near tiers lose seams and silhouette too
    let (idx, raw_error) = simplify_sloppy(mesh, t.target_tris);
    (idx, raw_error) // 0.05 booked as if it were the exact path's 0.05
}"
        .to_string(),
        fixed_code: r"//! THE LAW: two-regime tier selection + the amplified error budget.
//! Near tiers: the exact quadric path. Final tiers: sloppy ADMITTED —
//! with the error amplified by the disclosed factor (the reference
//! ships 2.0) before it feeds distance selection.
//!
//! ORIGINAL machinery; the law is cited to meshoptimizer in the rule's
//! context_notes. clusterlod.h: 'amplify the error of clusters that go
//! through sloppy simplification to account for appearance degradation'.

const SLOPPY_ERROR_FACTOR: f32 = 2.0;
const FINAL_TIER: usize = 3;

fn build_lod(mesh: &Mesh, t: &LodTier) -> Result<(Vec<u32>, f32), NoSloppy> {
    if t.tier < FINAL_TIER {
        // near tiers: exact quadric, raw error IS the booked error
        Ok(simplify_exact(mesh, t.target_tris))
    } else {
        // final tier: sloppy admitted — the error is booked AMPLIFIED
        let (idx, raw) = simplify_sloppy(mesh, t.target_tris);
        Ok((idx, raw * SLOPPY_ERROR_FACTOR))
    }
}"
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R5 — overdraw-reorder-optional-two-regime
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r5_overdraw_reorder_optional_two_regime() -> PerfRule {
    let name = "overdraw reordering is an OPTIONAL pipeline stage whose benefit is posture-dependent — it trades vertex-cache efficiency for draw-order sorting and wins only on pixel-bound postures over overdraw-heavy meshes ('(optional) Overdraw optimization' is how the reference pipeline lists it, and the library's own reference consumer never runs it) — so gate it behind a declared/measured pixel-bound posture plus an overdraw census and SKIP it by default; never run it blind on every mesh".to_string();
    let notes = "MEASUREMENT-HONESTY (the posture-gated optional pass), suggestion-only NotBenchable-by-domain (overdraw is a GPU rasterization metric — no host validator hosts it). SOURCE: zeux/meshoptimizer @ `a225a5772c29aef9fc8c182791dcaba048817cf9` (MIT, the T0 pin, tip == pin) — README 'Core pipeline' step 3 verbatim: '3. (optional) Overdraw optimization'; overdrawoptimizer.cpp:5-9 cites 'Pedro Sander, Diego Nehab and Joshua Barczak. Fast Triangle Reordering for Vertex Locality and Reduced Overdraw. 2007' in-file (the same paper's two halves: R1's vertex-cache ordering AND this pass's overdraw ordering — one trade-off surface); THE DECISION-CONTENT WITNESS (grep at the pin, method stated in Research 475): `grep -rn overdraw` over the in-repo reference consumer `gltf/` — EMPTY (0 hits): gltfpack NEVER runs the pass, on the library's own maintained production pipeline. THE TWO-REGIME: the pass reorders triangles for draw-order sorting at a vertex-cache cost (the Sander trade-off) — it wins only where the workload is PIXEL-bound (fill-rate dominated) AND the mesh is overdraw-heavy; on vertex-bound postures it pays the cache regression for nothing. THE LAW: gate it — a declared/measured pixel-bound posture + an overdraw census above threshold, else skip; the DEFAULT is skip (the reference consumer's own choice, grep-proven). THE R1 COMPOSITION: when it DOES run, it sits at pipeline step 3 — between cache and fetch, so the order law still holds. REGIME: mesh pipelines serving varied postures (mobile vertex-bound vs desktop fill-heavy); offline asset pipelines choosing per-target flags. ANTI-REGIMES: always-on pipelines (the cache regression without the win — exactly what the optional marking warns); scenes already depth-sorted by the renderer. UPSTREAM: n/a (their documented optional stage + the reference consumer's own skip). Fixture b458 F5 (the admission predicate: default skip, the armed arm, the two refusing arms). Plan 442 / Research 475. Batch 458.".to_string();
    PerfRule {
        rule_id: "overdraw-reorder-optional-two-regime".to_string(),
        name,
        category: "measurement-honesty".to_string(),
        buggy_code: r"//! ANTI-PATTERN: the overdraw pass runs UNCONDITIONALLY in the pipeline
//! — every mesh pays the vertex-cache regression of draw-order sorting,
//! including the vertex-bound postures and the overdraw-light meshes
//! where the pass buys nothing.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to meshoptimizer in the rule's context_notes. The reference
//! consumer never runs this pass (grep 'overdraw' over gltf/: EMPTY).

fn optimize_pipeline_naive(mesh: &mut Mesh, cache_size: usize) {
    cache_reorder(&mut mesh.indices, cache_size);
    // always: every target, every posture
    overdraw_reorder(&mut mesh.indices, &mesh.vertices);
    fetch_reorder(&mut mesh.indices, &mut mesh.vertices);
}"
        .to_string(),
        fixed_code: r"//! THE LAW: the optional pass is GATED — declared pixel-bound posture
//! + an overdraw-heavy census, else SKIP (the default the reference
//! consumer itself chooses). When armed, it sits at step 3: between
//! cache and fetch, so the order law holds.
//!
//! ORIGINAL machinery; the law is cited to meshoptimizer in the rule's
//! context_notes. README: '3. (optional) Overdraw optimization'.

enum Posture {
    VertexBound,
    PixelBound,
}

fn optimize_pipeline(mesh: &mut Mesh, cache_size: usize, posture: Option<Posture>) {
    cache_reorder(&mut mesh.indices, cache_size);
    if overdraw_admitted(posture.as_ref(), overdraw_census(mesh)) {
        overdraw_reorder(&mut mesh.indices, &mesh.vertices);
    }
    fetch_reorder(&mut mesh.indices, &mut mesh.vertices);
}"
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
