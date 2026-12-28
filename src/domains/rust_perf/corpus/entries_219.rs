//! Entries slice — Batch 628 (2026-12-29): the xirtus tranche-C `rust_perf`
//! geometry half (Plan 635 T4 / Research 639 the controlling record — distill
//! program verdict gate session `e807c7a8` r2 AGREE; ledger `.issues/314`).
//! Sources: rockforge @ `432a41dfc682` (per-file licenses: runtime crates
//! MPL-2.0 — the mined files are `foreplay-core`, MPL-2.0; the R4 anchor
//! lives in Foreplay `foreplay-quarry` — the standalone rockforge clone has
//! NO quarry crate, Foreplay owns the pin per the research attribution
//! correction). THREE rules + ONE count-neutral face folded on its owner
//! (`entries_217` `state-diff-partial-rebake-returns-upload-rects`, the 3D
//! voxel halo instance) in the same commit; every quote byte-verified at the
//! pins. T4's fifth candidate (Tessera `T2` perceptual-epsilon + `changed_since`)
//! is PRIOR COVERAGE — `.raw/Tessera/ground/src/lib.rs` is the Foreplay
//! ground carrying copy (`use foreplay_ground::` verbatim in its own doc),
//! both its atoms owned by Batch 627's `per-reader-tile-watermark-cursor`
//! (`entries_gpu_231`) — recorded here, never landed again. All three rules
//! `NotBenchable`-by-domain (topology/bounds correctness the validator
//! prices neither; the Batch-136 annotation class). Dedup greps at landing
//! HEAD: marching/union-find/voxel/surface-net/asymptotic-decider = ZERO
//! owners in `rust_perf` AND `kernel_opt`; halo = `entries_217` owns the 2D
//! texture genus (the face); weathering/erosion/removal-clamp = zero
//! (the hits are CAS-retry erosion, different sense); cell-width floor =
//! zero. Fixture preflight: `corpus/fixtures/b628_perf_fixtures.rs`, debug
//! AND -O.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        surface_crossing_groups_asymptotic_decider(),
        bounded_weathering_cap_preserves_radial_bracket(),
        cell_width_floor_negative_features(),
    ]
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn surface_crossing_groups_asymptotic_decider() -> PerfRule {
    PerfRule {
        rule_id: "surface-crossing-groups-asymptotic-decider".to_string(),
        name: "ambiguous grid faces resolve their edge crossings into groups with ONE shared union-find per cell (union-by-min-root) + the O(1) asymptotic decider for bilinear saddles — the dual-contouring patch topology is decided per face, not by a case table, and disconnected patches keep distinct vertices".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE: every grid crossing becomes its own vertex and the face
// topology is resolved by an enumerated case table (or worse: saddle
// faces get welded arbitrarily). A bilinear saddle (opposite corners
// above, the other two below) has TWO valid connectivities — a fixed
// case table picks ONE globally, so diagonally-adjacent ambiguous faces
// that belong to the same sheet weld across it, and genuinely separate
// patches merge into one non-manifold blob.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq)]
struct Crossing {
    edge: usize,
}

/// the naive resolver: one vertex per crossing, faces decided by a
/// fixed table — no grouping, no saddle disambiguation
fn resolve_naive(crossings: &[Option<Crossing>]) -> usize {
    crossings.iter().filter(|c| c.is_some()).count()
    // every crossing its own vertex; the consumer's case table welds
    // them by face orientation alone
}

#[test]
fn ref_saddle_faces_weld_across_separate_patches() {
    // two diagonal ambiguous faces of one sheet + two of another, all
    // saddles: the naive count merges every crossing into one vertex set
    let crossings: Vec<Option<Crossing>> =
        (0..12).map(|e| (e % 3 == 0).then_some(Crossing { edge: e })).collect();
    let vertices = resolve_naive(&crossings);
    assert_eq!(vertices, 4);
    // nothing distinguishes patch A's crossings from patch B's — the
    // consumer's table welds them into one blob
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: per cell, ONE union-find over the 12 edge crossings joins the
// crossings each quad connects; a 2-crossing face joins trivially, a
// 4-crossing saddle joins by the asymptotic decider — the sign of the
// bilinear determinant a*c - b*d picks the connectivity CONSISTENT with
// the sheet's own curvature, so diagonally-adjacent faces agree and
// disconnected patches stay separate (distinct vertices per patch).
#![allow(dead_code)]

const CUBE_FACES: [([usize; 4], [usize; 4]); 6] = [
    ([0, 1, 3, 2], [0, 5, 1, 4]),
    ([4, 5, 7, 6], [2, 7, 3, 6]),
    ([0, 1, 5, 4], [0, 9, 2, 8]),
    ([2, 3, 7, 6], [1, 11, 3, 10]),
    ([0, 2, 6, 4], [4, 10, 6, 8]),
    ([1, 3, 7, 5], [5, 11, 7, 9]),
];

fn group_root(roots: &[usize; 12], mut e: usize) -> usize {
    while roots[e] != e {
        e = roots[e];
    }
    e
}

/// resolve the face's crossings into groups: union-find + the asymptotic
/// decider (values = the 8 corner samples, crossings = which edges cross)
fn crossing_groups(values: &[f32; 8], crossings: &[Option<usize>; 12]) -> [usize; 12] {
    let mut parents = std::array::from_fn(|i| i);
    let mut join = |a: usize, b: usize| {
        let a = group_root(&parents, a);
        let b = group_root(&parents, b);
        parents[b.max(a)] = b.min(a); // union-by-min-root: deterministic
    };
    for (corners, edges) in CUBE_FACES {
        let mut present = [0usize; 4];
        let mut count = 0;
        for edge in edges {
            if crossings[edge].is_some() {
                present[count] = edge;
                count += 1;
            }
        }
        if count == 2 {
            join(present[0], present[1]);
        } else if count == 4 {
            // the asymptotic decider: the sign of the bilinear saddle's
            // determinant picks the consistent connectivity — O(1), no table
            let [a, b, c, d] = corners.map(|i| f64::from(values[i]));
            let determinant = a * c - b * d;
            if determinant >= 0.0 {
                join(edges[0], edges[1]);
                join(edges[2], edges[3]);
            } else {
                join(edges[3], edges[0]);
                join(edges[1], edges[2]);
            }
        }
    }
    std::array::from_fn(|edge| group_root(&parents, edge))
}

#[test]
fn opt_saddle_connectivity_follows_the_determinant() {
    // one ambiguous face, four crossings: flipping ONE corner of the a/c
    // diagonal flips det = a*c - b*d and the pairing (negating ALL corners
    // leaves the determinant unchanged — the first authoring's error)
    let mut crossings: [Option<usize>; 12] = std::array::from_fn(|_| None);
    for e in [0usize, 5, 1, 4] {
        crossings[e] = Some(e);
    }
    // face ([0,1,3,2], [0,5,1,4]): corners a=0, b=1, c=3, d=2
    let det_pos = [2.0_f32, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]; // 2*1 - 1*1 = 1 > 0
    let det_neg = [-2.0_f32, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]; // -2 - 1 = -3 < 0
    let pos = crossing_groups(&det_pos, &crossings);
    let neg = crossing_groups(&det_neg, &crossings);
    assert_eq!(pos[0], pos[5], "det > 0 joins edges[0]-edges[1]");
    assert_eq!(pos[1], pos[4], "det > 0 joins edges[2]-edges[3]");
    assert_eq!(neg[0], neg[4], "det < 0 joins edges[3]-edges[0]");
    assert_eq!(neg[1], neg[5], "det < 0 joins edges[1]-edges[2]");
    assert_ne!(pos[0], pos[1], "the parities differ");
    assert_ne!(neg[0], neg[1]);
}

#[test]
fn opt_disconnected_patches_keep_distinct_groups() {
    // crossings that NO cube face joins stay in their own groups —
    // separate patches never merge (edges 2 and 11 share no face;
    // the first authoring's 2/7 share face 1 and JOIN)
    let crossings: [Option<usize>; 12] =
        std::array::from_fn(|e| (e == 2 || e == 11).then_some(e));
    let groups = crossing_groups(&[0.0; 8], &crossings);
    assert_ne!(groups[2], groups[11]); // no shared face joins them
    assert_eq!(groups[3], 3); // untouched edges stay themselves
}
"#
        .to_string(),
        context_notes: Some("THE FAMILY SEED (the corpus's first SDF-to-mesh topology owner — dedup greps at landing HEAD: marching, union-find, disjoint-set, voxel, surface net, dual contour, asymptotic decider = ZERO owners across rust_perf AND kernel_opt; the B537 Vulkan-TPDE cluster family is host orchestration, different). THE LAW (rockforge sdf_caves.rs:405-441, re-verified at the pin 2026-12-28): ambiguous grid faces (a bilinear saddle: opposite corners above the iso, the other two below) resolve their edge-crossing groups per cell with ONE shared union-find — 'Resolve ambiguous grid faces in a common orientation for both cells. Separate disconnected patches get distinct vertices within the dual cell.' (the fn doc, :405-406) — two-crossing faces join trivially, four-crossing saddles join by 'the asymptotic decider for a bilinear saddle. The tie uses the first corner from the shared canonical face orientation.' (:427-428): the determinant a*c - b*d over the face's four corners picks the connectivity consistent with the sheet's curvature; the union is union-by-MIN-ROOT ('parents[b.max(a)] = b.min(a)' :412) so the grouping is deterministic regardless of face order, and path-walking (crossing_group_root :398-403) resolves each crossing's group at emit. WHY NOT THE ALTERNATIVES: a fixed per-face case table commits ONE global connectivity, so diagonally-adjacent ambiguous faces that belong to one sheet weld across it and genuinely separate patches merge non-manifoldly; unwelded crossings (a vertex per crossing) fracture smooth sheets into strips. The tie-breaking corner convention is load-bearing: both cells sharing an ambiguous face must see the SAME canonical orientation or their groups disagree at the tile seam. CATEGORY: the win is topology CORRECTNESS (watertight, patch-separating meshes) at O(alpha) grouping cost — NotBenchable-by-domain (the validator prices no mesh-topology axis; the Batch-136 class), the fix is decision content for any grid-to-mesh extractor (Surface Nets / dual contouring / manifold dual grid). REGIME: SDF/heightfield-to-mesh extraction over grid samples where ambiguous faces occur (organic surfaces, caves, terrain overhangs); any dual-grid mesher choosing per-face connectivity. ANTI-REGIME: surfaces with no ambiguous faces (the grouping joins nothing — plain Surface Nets needs no decider); extractors whose downstream cannot express per-patch vertices (a welded-mesh consumer undoes the separation). THE TILE-SEAM HALF (the same file's companion law, :458-474): tiled extraction evaluates shared corners in ONE integer grid frame ('Adjacent tiles evaluate shared corners and vertices in the same integer grid frame. Only the tile owning an edge emits its quad.' :459-460) — global addressing with a one-cell lower halo, so neighbouring tiles agree bit-for-bit on shared vertices and exactly one tile emits each boundary quad (never duplicated, never missed); the seam law composes with this rule (same disambiguation inside each tile, single ownership across tiles). UPSTREAM: present at the pin (their landed decision; the 102-test suite pins the topology). Source: rockforge @ 432a41dfc682 (MPL-2.0, foreplay-core) — crates/foreplay-core/src/sdf_caves.rs:389-441 (CUBE_FACES + the union-find + the decider), :458-474 (the tile-seam companion) — every quote byte-verified at the pin 2026-12-28. Plan 635 T4 / Research 639. Batch 628.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn bounded_weathering_cap_preserves_radial_bracket() -> PerfRule {
    PerfRule {
        rule_id: "bounded-weathering-cap-preserves-radial-bracket".to_string(),
        name: "a procedural-removal accumulator caps at the radius fraction the mesh extraction requires — state.removal_m.min(size * mix(0.28, 0.45, severity)) — so ordered weathering layers can never over-erode the solid core and the radial SDF bracket (surface .. cap) stays valid for extraction; fresh abrasion strips older deposits instead of adding past the cap".to_string(),
        category: "arithmetic".to_string(),
        buggy_code: r#"// NAIVE: every weathering layer adds its removal straight onto the
// accumulator — a stack of intense layers (or a long-running sim)
// removes MORE than the rock's radius, the SDF's radial bracket
// inverts (the surface passes the core), and mesh extraction produces
// an inside-out or empty shell.
#![allow(dead_code)]

#[derive(Default)]
struct WeatherState {
    removal_m: f32, // how much of the radius has been removed
}

struct Layer {
    wear_depth: f32,
    removal: f32,
}

fn weather_unbounded(state: &mut WeatherState, layers: &[Layer], radius: f32) {
    for layer in layers {
        state.removal_m += layer.wear_depth * layer.removal; // unbounded
    }
    let _ = radius; // never consulted — the cap does not exist
}

#[test]
fn ref_stacked_layers_over_erode_the_core() {
    let mut state = WeatherState::default();
    let layers: Vec<Layer> = (0..8)
        .map(|_| Layer { wear_depth: 0.2, removal: 0.9 })
        .collect();
    weather_unbounded(&mut state, &layers, 1.0);
    assert!(state.removal_m > 1.0, "removal passed the radius");
    // the radial bracket (surface at r, core at 0) is INVERTED:
    // extraction reads a negative solid thickness
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the accumulator caps at the extraction-safe fraction of the
// radius; erosion normalizes against the FIXED 0.28 floor (never the
// severity-widened cap — the widened cap's ratio exceeds 1 and the
// clamp's own .min(1.0) absorbs it); fresh abrasion strips older
// deposits (patina, coatings) instead of pushing removal past the cap.
#![allow(dead_code)]

#[derive(Default)]
struct WeatherState {
    removal_m: f32,
    patina: f32,
    coatings: [f32; 3],
    erosion: f32,
}

#[derive(Clone, Copy)]
struct Layer {
    wear_depth: f32,
    removal: f32, // already clamped 0..=1 by the kind arm
}

fn weather_bounded(state: &mut WeatherState, layers: &[Layer], size: f32, severity: f32) {
    // the severity-widened removal cap
    let cap = size * (0.28 + (0.45 - 0.28) * severity); // mix(0.28, 0.45, severity)
    for layer in layers {
        state.removal_m += layer.wear_depth * layer.removal;
        let stripping = layer.removal.clamp(0.0, 1.0);
        // fresh abrasion strips older deposits — never adds past the cap
        state.patina *= 1.0 - 0.5 * stripping;
        for c in &mut state.coatings {
            *c = (*c * (1.0 - stripping)).min(1.0);
        }
    }
    // Preserve solid cores and a valid radial bracket for the mesh extraction.
    state.removal_m = state.removal_m.min(cap);
    // erosion normalizes against the FIXED 0.28 floor (not the severity cap)
    state.erosion = (state.removal_m / (size * 0.28)).min(1.0);
}

#[test]
fn opt_stacked_layers_cap_at_the_extraction_safe_fraction() {
    let mut state = WeatherState::default();
    let layers: Vec<Layer> = (0..8)
        .map(|_| Layer { wear_depth: 0.2, removal: 0.9 })
        .collect();
    weather_bounded(&mut state, &layers, 1.0, 0.0); // severity 0: cap 0.28
    assert_eq!(state.removal_m, 0.28); // capped, never past the bracket
    assert_eq!(state.erosion, 1.0); // erosion normalized against its own floor cap
}

#[test]
fn opt_severity_widens_the_cap_and_fresh_abrasion_strips_patina() {
    let mut state = WeatherState { patina: 1.0, coatings: [1.0; 3], ..Default::default() };
    let layers = [Layer { wear_depth: 0.05, removal: 1.0 }];
    weather_bounded(&mut state, &layers, 1.0, 1.0); // severity 1: cap 0.45
    assert_eq!(state.removal_m, 0.05);
    assert!((state.patina - 0.5).abs() < 1e-6); // 1.0 * (1 - 0.5 * 1.0)
    assert_eq!(state.coatings[0], 0.0); // stripped to zero, clamped at 1.0
    // the cap itself: a huge wear pile still stops at 0.45
    let mut state2 = WeatherState::default();
    let big = [Layer { wear_depth: 5.0, removal: 1.0 }; 4];
    weather_bounded(&mut state2, &big, 1.0, 1.0);
    assert_eq!(state2.removal_m, 0.45);
}
"#
        .to_string(),
        context_notes: Some("THE LAW (rockforge recipe.rs:615-624, re-verified at the pin 2026-12-28): the weathering accumulator caps at the radius fraction mesh extraction requires — verbatim 'Preserve solid cores and a valid radial bracket for the mesh extraction.' + 'state.removal_m = state.removal_m.min(size * mix(0.28, 0.45, peak_severity));' + 'state.erosion = (state.removal_m / (size * 0.28)).min(1.0);' (:622-624) — the two constants are the CAP LADDER: 0.28 of the radius is the erosion NORMALIZATION floor (erosion 1.0 = fully eroded at the gentle cap), and peak_severity (the max intensity-driven severity across the ordered layers, :543) widens the cap toward 0.45 for the violent regimes; the ordering half is in the same loop — 'Re-evaluate the surface treatments in order. Earlier wetting can promote dissolution and freeze-thaw, while fresh abrasion removes older deposits.' (:557-558) with 'state.patina *= 1.0 - 0.5 * stripping;' + 'state.coatings = state.coatings.map(|value| (value * (1.0 - stripping)).min(1.0));' (:617-620) — fresh abrasion STRIPS deposits multiplicatively and clamps coatings at 1.0, it never adds past the cap. THE FAILURE THE CAP PREVENTS: an unbounded removal accumulator lets stacked intense layers (or a long sim) remove past the radius — the radial SDF bracket (surface at r, core at 0) inverts, and the extractor reads a negative solid thickness (inside-out or empty shells). WHY A CAP AND NOT A REFUSAL: weathering is a smooth aesthetic accumulator, not a transaction — the cap ABSORBS excess (the visual weathering saturates) where a refusal would wedge the sim. CATEGORY arithmetic: the law is two clamps + a normalization; the decision content is WHERE the constants come from (the extraction bracket at 0.28, the severity widening to 0.45, the erosion floor normalization) — NotBenchable-by-domain (the validator prices no SDF-bracket axis; the Batch-136 class). REGIME: layered procedural-weathering accumulators over radial SDF bodies (rock/terrain/cloud eroders), any multi-pass removal stack feeding mesh extraction or a distance-field bracket. ANTI-REGIME: removal accumulators with no downstream bracket consumer (clamp freely without the extraction constant); additive GROWTH accumulators (deposition adds detail — this law is for REMOVAL past a core). KINSHIP: the bounded-accumulator shape kinships with rust_perf's capacity families (the cap absorbs excess by design); the severity-widened cap composes with the recipe's intensity ramp (never re-derived here). UPSTREAM: present at the pin (their landed decision; the suite pins the bracket). Source: rockforge @ 432a41dfc682 (MPL-2.0, foreplay-core) — crates/foreplay-core/src/rock_forge/recipe.rs:516-626 (the weather fn: the ordered loop :530-620, the severity ramp :541-543, the kind arms :559-612, the strip pair :616-620, the cap pair :622-624) — every quote byte-verified at the pin 2026-12-28. Plan 635 T4 / Research 639. Batch 628.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn cell_width_floor_negative_features() -> PerfRule {
    PerfRule {
        rule_id: "cell-width-floor-negative-features".to_string(),
        name: "a negative SDF feature's width floors at 0.8x the GRID CELL EDGE at field time — w.max(h * 0.8) where h is Grid::h, the cell size in metres — because a slit thinner than one cell breaks up into a row of holes at mesh time; the authoring-side floor means the extractor never samples a sub-cell feature".to_string(),
        category: "layout".to_string(),
        buggy_code: r#"// NAIVE: the crack's width is authored free-form — narrow stretches
// can dip below one grid cell. At mesh time the extractor samples the
// field per cell: a sub-cell slit reads as scattered iso-hits down its
// length, and the mesh renders it as a ROW OF HOLES (the slit's walls
// are never connected). The failure depends on the GRID, not the
// feature alone: the same 0.02 m slit is fine on a 0.01 m grid and
// broken on a 0.1 m grid.
#![allow(dead_code)]

struct Crack {
    width: f32, // authored, unconstrained
}

#[test]
fn ref_the_same_slit_breaks_only_on_the_coarse_grid() {
    let crack = Crack { width: 0.02 };
    // fine grid 0.01 m: the slit spans 2 cells — resolvable
    assert!(crack.width >= 0.01 * 0.8);
    // coarse grid 0.1 m: the slit is 1/5 of a cell — sub-cell, holes
    assert!(crack.width < 0.1 * 0.8, "sub-cell on the coarse grid");
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the width floors at 0.8x the GRID CELL EDGE at field time —
// h is Grid::h (the cell size in metres), not the feature's depth — so
// the deepest stretch still carries a resolvable width on the grid it
// will be meshed at, and the extractor never sees a sub-cell feature.
#![allow(dead_code)]

struct Grid {
    /// Edge of a cell, metres. (Grid::h, grid.rs:10)
    h: f32,
}

struct Crack {
    open: f32,  // the mouth opening
}

/// the carve width: authored shape, FLOORED at 0.8 of the cell edge
fn carve_floored(grid_h: f32, open: f32, wide: f32, narrow: f32) -> f32 {
    let w = (open * wide * narrow).max(grid_h * 0.8);
    -w
}

#[test]
fn opt_shallow_crack_on_a_coarse_grid_the_floor_binds() {
    // authored width 0.02 on a 0.1 m grid: the floor 0.08 binds — the
    // crack widened to a resolvable width instead of staying sub-cell
    let w = (0.02_f32).max(0.1_f32 * 0.8);
    assert!((w - 0.08).abs() < 1e-6, "the floor bound the carve width");
    let carve = carve_floored(0.1, 0.02, 1.0, 1.0);
    assert!((carve - -0.08).abs() < 1e-6);
}

#[test]
fn opt_deep_crack_on_a_fine_grid_the_floor_does_not_bind() {
    // authored width 0.5 on a 0.01 m grid: the floor 0.008 stays well
    // under the authored shape — deep cracks are untouched on fine grids
    let w = (0.5_f32).max(0.01_f32 * 0.8);
    assert_eq!(w, 0.5);
    let carve = carve_floored(0.01, 0.5, 1.0, 1.0);
    assert!((carve - -0.5).abs() < 1e-6);
}
"#
        .to_string(),
        context_notes: Some("THE LAW (Foreplay foreplay-quarry stone.rs:678, re-verified at the pin 2026-12-28 — the standalone rockforge clone has NO quarry crate, Foreplay owns the pin per the research attribution correction): the crack's width floors at 0.8x the GRID CELL EDGE — verbatim 'let w = (open * wide * narrow).max(h * 0.8);' (:678) where 'let h = g.h;' (:656) and Grid::h is documented 'Edge of a cell, metres.' (grid.rs:10) — the 0.8 floor is relative to the MESHING GRID's resolution, never to the feature's own depth (depth is the separate variable 'let depth = l * r.range(0.06, 0.20)' :658). The comment names the failure verbatim: 'It ends by getting shallow, not thin: a slit thinner than a cell would break up into a row of holes.' (:672-673) — a sub-cell slit reads as scattered iso-hits down its length, the samples straddle it, the walls never connect. WHY FIELD TIME AND NOT MESH TIME: once a sub-cell slit reaches the sampler its walls cannot connect; flooring at authoring time means the extractor never sees the case, and the floor scales WITH the grid the feature will be meshed at (a crack authored on a fine grid survives refinement; the same shape on a coarse grid widens instead of shattering). CORRECTIONS OF RECORD (verdict ec8208ce r1 — the first authoring taught the wrong law): h is the CELL EDGE, not the depth — a depth floor over-widens deep cracks AND still allows sub-cell slits on shallow ones, the exact opposite of the law; the first fixed_code also carried an invented '.min(cell * 1.2)' upper clamp the source does not have (it would clamp legitimately wide cracks) — removed; the '0.8 measured headroom' and 'depth trades for width through the floor' claims carried no source support — struck. CATEGORY layout: the law binds a spatial dimension (width) to the SAMPLING GRID (cell edge) — the decision content is WHERE the floor lives (field/authoring time, not extraction time) and that the floor's constant is grid-relative. NotBenchable-by-domain (the validator prices no meshing-artifact axis; the Batch-136 class). REGIME: procedural SDF carving with negative features (cracks, slits, scratches, engraving) over a grid-sampled field; any authoring DSL whose users can author sub-cell geometry. ANTI-REGIME: dense fields (cell << feature scale — the floor never binds); volumetric-only consumers that never mesh (the artifact is a meshing artifact); depth-based floors (the first authoring's error — the wrong constant bound). KINSHIP: composes with the surface-crossing-groups family seed (entries_219, this batch — the extractor side of the same grid-resolution contract: the authoring floor guarantees resolvable features, the crossing groups guarantee correct topology for the features that exist). UPSTREAM: present at the pin (their landed decision). Source: Foreplay @ 2df00741a6de (MPL-2.0) — crates/foreplay-quarry/src/stone.rs:656 (let h = g.h), :658 (the depth variable), :672-678 (the comment + the floor) + crates/foreplay-quarry/src/grid.rs:10 (the Grid::h doc) — every quote byte-verified at the pin 2026-12-28. Plan 635 T4 / Research 639. Batch 628.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
