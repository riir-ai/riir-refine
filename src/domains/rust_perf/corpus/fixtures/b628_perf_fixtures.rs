//! Batch 628 `rust_perf` fixture preflight — the xirtus tranche-C geometry
//! half (Plan 635 T4 / Research 639). Source: rockforge @ `432a41dfc682`
//! (MPL-2.0; the R4 anchor lives in Foreplay `foreplay-quarry` — Foreplay
//! owns that pin per the research attribution correction). ORIGINAL MODELS
//! ONLY (the transcription law — the source is never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b628_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f628_r1 (surface-crossing-groups-asymptotic-decider): the SADDLE
//!   PARITY arm (the determinant sign flips the connectivity), the
//!   DETERMINISM arm (union-by-min-root: the faces reversed order never
//!   changes the groups), the PATCH-SEPARATION arm (unjoined crossings
//!   stay distinct), and the SEAM arm (two cells sharing an ambiguous
//!   face — the lower cell's z=1 face vs the upper cell's z=0 face — read
//!   the same four physical corners through each side's canonical
//!   orientation and resolve to the same PHYSICAL edge pairing).
//! - f628_r3 (bounded-weathering-cap-preserves-radial-bracket): the CAP
//!   arm (stacked layers stop at the severity cap), the NORMALIZATION
//!   arm (erosion reads 1.0 at the gentle cap), the STRIP arm (fresh
//!   abrasion halves patina + clamps coatings), and the SEVERITY-WIDEN
//!   arm (the cap moves 0.28 → 0.45 with severity).
//! - f628_r4 (cell-width-floor-negative-features): the FLOOR-BINDS arm
//!   (an authored-narrow crack's width floors at 0.8 of the GRID CELL
//!   EDGE), the FLOOR-PASS arm (a wide crack is untouched), and the
//!   GRID-vs-DEPTH arm (the floor's model carries no depth term; the
//!   same shape carves differently on two grids — the correction of
//!   record, verdict ec8208ce r1).

// ─────────────────────────────────────────────────────────────
// f628_r1 — the crossing groups + asymptotic decider
// ─────────────────────────────────────────────────────────────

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

fn crossing_groups_ordered(
    values: &[f32; 8],
    crossings: &[Option<usize>; 12],
    faces: &[([usize; 4], [usize; 4])],
) -> [usize; 12] {
    let mut parents = std::array::from_fn(|i| i);
    let mut join = |a: usize, b: usize| {
        let a = group_root(&parents, a);
        let b = group_root(&parents, b);
        parents[b.max(a)] = b.min(a);
    };
    for &(corners, edges) in faces {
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

fn crossing_groups(values: &[f32; 8], crossings: &[Option<usize>; 12]) -> [usize; 12] {
    crossing_groups_ordered(values, crossings, &CUBE_FACES)
}

#[test]
fn f628_r1_saddle_parity_follows_the_determinant() {
    // one ambiguous face, four crossings, two parities: flipping ONE
    // corner of the a/c diagonal flips det = a*c - b*d and the pairing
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
fn f628_r1_union_order_never_changes_the_groups() {
    // determinism: the same crossings resolved over the faces in REVERSED
    // order produce the SAME groups — the partition is the transitive
    // closure of the joins (order-free) and union-by-min-root makes every
    // component's root its minimum (order-free)
    let mut crossings: [Option<usize>; 12] = std::array::from_fn(|_| None);
    // a saddle face (0,5,1,4) + a two-crossing face sharing edge 0
    for e in [0usize, 5, 1, 4, 9] {
        crossings[e] = Some(e);
    }
    // face 0 corners [0,1,3,2]: det = 2*1 - 1*1 = 1 > 0
    let values = [2.0_f32, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let mut reversed = CUBE_FACES;
    reversed.reverse();
    let forward = crossing_groups_ordered(&values, &crossings, &CUBE_FACES);
    let backward = crossing_groups_ordered(&values, &crossings, &reversed);
    assert_eq!(forward, backward, "face order never changes the groups");
    // the partition itself: {0,5,9} root 0, {1,4} root 1, untouched identity
    assert_eq!(forward[0], 0);
    assert_eq!(forward[5], 0);
    assert_eq!(forward[9], 0);
    assert_eq!(forward[1], 1);
    assert_eq!(forward[4], 1);
    assert_eq!(forward[3], 3);
}

#[test]
fn f628_r1_unjoined_crossings_stay_distinct() {
    // edges 2 and 11 share NO cube face (2: faces 1-2; 11: faces 3,5)
    let crossings: [Option<usize>; 12] = std::array::from_fn(|e| (e == 2 || e == 11).then_some(e));
    let groups = crossing_groups(&[0.0; 8], &crossings);
    assert_ne!(groups[2], groups[11]);
    assert_eq!(groups[3], 3);
}

#[test]
fn f628_r1_shared_face_groups_identically_from_both_tiles() {
    // the seam law: two cells sharing an ambiguous face — the z=1 face of
    // the LOWER cell (face 1, corners [4,5,7,6], edges [2,7,3,6]) and the
    // z=0 face of the UPPER cell (face 0, corners [0,1,3,2], edges
    // [0,5,1,4]) — read the SAME four physical corners through each side's
    // canonical orientation, so both sides compute the same determinant
    // and the same PHYSICAL edge pairing (the group ids differ: each cell
    // numbers its own edges; the physical mapping is A2=B0, A7=B5,
    // A3=B1, A6=B4)
    for shared in [[2.0_f32, 1.0, 1.0, 1.0], [-2.0_f32, 1.0, 1.0, 1.0]] {
        // canonical face order (a,b,c,d) = the shared tuple; det = a*c - b*d
        let a_vals = [
            9.0, 8.0, 7.0, 6.0, shared[0], shared[1], shared[3], shared[2],
        ];
        // A[4..8] in canonical order [4,5,7,6] = (shared[0..4])
        let b_vals = [
            shared[0], shared[1], shared[3], shared[2], 3.0, 2.0, 1.0, 0.0,
        ];
        // B's canonical face-0 order [0,1,3,2] reads the same tuple
        let mut a_cross: [Option<usize>; 12] = std::array::from_fn(|_| None);
        for e in [2usize, 7, 3, 6] {
            a_cross[e] = Some(e);
        }
        let mut b_cross: [Option<usize>; 12] = std::array::from_fn(|_| None);
        for e in [0usize, 5, 1, 4] {
            b_cross[e] = Some(e);
        }
        let ga = crossing_groups(&a_vals, &a_cross);
        let gb = crossing_groups(&b_vals, &b_cross);
        if shared[0] * shared[2] - shared[1] * shared[3] >= 0.0 {
            // det > 0: the same physical pairing from both sides —
            // A(2,7)+(3,6) is B(0,5)+(1,4)
            assert_eq!(ga[2], ga[7]);
            assert_eq!(ga[3], ga[6]);
            assert_ne!(ga[2], ga[3]);
            assert_eq!(gb[0], gb[5]);
            assert_eq!(gb[1], gb[4]);
            assert_ne!(gb[0], gb[1]);
        } else {
            // det < 0: A(6,2)+(7,3) is B(4,0)+(5,1)
            assert_eq!(ga[6], ga[2]);
            assert_eq!(ga[7], ga[3]);
            assert_ne!(ga[6], ga[7]);
            assert_eq!(gb[4], gb[0]);
            assert_eq!(gb[5], gb[1]);
            assert_ne!(gb[4], gb[5]);
        }
    }
}

// ─────────────────────────────────────────────────────────────
// f628_r3 — the bounded weathering cap
// ─────────────────────────────────────────────────────────────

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
    removal: f32,
}

fn weather_bounded(state: &mut WeatherState, layers: &[Layer], size: f32, severity: f32) {
    let cap = size * (0.28 + (0.45 - 0.28) * severity);
    for layer in layers {
        state.removal_m += layer.wear_depth * layer.removal;
        let stripping = layer.removal.clamp(0.0, 1.0);
        state.patina *= 1.0 - 0.5 * stripping;
        for c in &mut state.coatings {
            *c = (*c * (1.0 - stripping)).min(1.0);
        }
    }
    // Preserve solid cores and a valid radial bracket for the mesh extraction.
    state.removal_m = state.removal_m.min(cap);
    state.erosion = (state.removal_m / (size * 0.28)).min(1.0);
}

#[test]
fn f628_r3_stacked_layers_stop_at_the_cap() {
    let mut state = WeatherState::default();
    let layers: Vec<Layer> = (0..8)
        .map(|_| Layer {
            wear_depth: 0.2,
            removal: 0.9,
        })
        .collect();
    weather_bounded(&mut state, &layers, 1.0, 0.0);
    assert_eq!(state.removal_m, 0.28);
    assert_eq!(state.erosion, 1.0);
}

#[test]
fn f628_r3_severity_widens_the_cap_and_abrasion_strips() {
    let mut state = WeatherState {
        patina: 1.0,
        coatings: [1.0; 3],
        ..Default::default()
    };
    let layers = [Layer {
        wear_depth: 0.05,
        removal: 1.0,
    }];
    weather_bounded(&mut state, &layers, 1.0, 1.0); // cap 0.45
    assert_eq!(state.removal_m, 0.05);
    assert!((state.patina - 0.5).abs() < 1e-6);
    assert_eq!(state.coatings[0], 0.0);
    let mut state2 = WeatherState::default();
    let big = [Layer {
        wear_depth: 5.0,
        removal: 1.0,
    }; 4];
    weather_bounded(&mut state2, &big, 1.0, 1.0);
    assert_eq!(state2.removal_m, 0.45);
    // the normalization clamps at 1.0 (the source's own .min(1.0)) — the
    // widened cap's 0.45/0.28 = 1.607 would read past full erosion
    assert_eq!(state2.erosion, 1.0);
}

// ─────────────────────────────────────────────────────────────
// f628_r4 — the cell-width floor (0.8 of the GRID CELL EDGE, Grid::h —
// the correction of record, verdict ec8208ce r1: never the depth)
// ─────────────────────────────────────────────────────────────

fn carve_floored(grid_h: f32, open: f32, wide: f32, narrow: f32) -> f32 {
    let w = (open * wide * narrow).max(grid_h * 0.8);
    -w
}

#[test]
fn f628_r4_floor_binds_on_authored_narrow_cracks() {
    // authored width 0.02 on a 0.1 m grid: the floor 0.08 binds — the
    // crack widened to a resolvable width instead of staying sub-cell
    let w = (0.02_f32).max(0.1_f32 * 0.8);
    assert!((w - 0.08).abs() < 1e-6);
    let carve = carve_floored(0.1, 0.02, 1.0, 1.0);
    assert!((carve - -0.08).abs() < 1e-6);
}

#[test]
fn f628_r4_floor_passes_on_wide_cracks() {
    // authored width 0.5 on a 0.01 m grid: the floor 0.008 stays well
    // under the authored shape
    let w = (0.5_f32).max(0.01_f32 * 0.8);
    assert!((w - 0.5).abs() < 1e-6);
    let carve = carve_floored(0.01, 0.5, 1.0, 1.0);
    assert!((carve - -0.5).abs() < 1e-6);
}

#[test]
fn f628_r4_floor_keys_on_the_grid_never_the_depth() {
    // the R1 correction pinned (verdict ec8208ce r1): the floor keys on
    // the GRID CELL EDGE (Grid::h), never the feature's depth — the
    // model's signature carries no depth term at all, so the floor
    // CANNOT read a depth (a depth-based floor is unrepresentable here),
    // and the same shape carves differently on two grids (grid-relative)
    let authored = 0.05_f32;
    let floor_coarse = 0.1_f32 * 0.8;
    let floor_fine = 0.01_f32 * 0.8;
    assert!(
        authored < floor_coarse,
        "the floor binds on the coarse grid"
    );
    assert!((carve_floored(0.1, authored, 1.0, 1.0) + floor_coarse).abs() < 1e-6);
    assert!(authored > floor_fine, "the fine grid's floor never binds");
    assert!((carve_floored(0.01, authored, 1.0, 1.0) + authored).abs() < 1e-6);
    assert!(
        floor_coarse - floor_fine > 0.01,
        "the floor follows the cell edge"
    );
}
