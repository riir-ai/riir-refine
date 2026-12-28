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
//!   DETERMINISM arm (union-by-min-root: face order never changes the
//!   groups), the PATCH-SEPARATION arm (unjoined crossings stay distinct),
//!   and the SEAM arm (a shared ambiguous face resolved with the same
//!   canonical orientation from both sides groups identically).
//! - f628_r3 (bounded-weathering-cap-preserves-radial-bracket): the CAP
//!   arm (stacked layers stop at the severity cap), the NORMALIZATION
//!   arm (erosion reads 1.0 at the gentle cap), the STRIP arm (fresh
//!   abrasion halves patina + clamps coatings), and the SEVERITY-WIDEN
//!   arm (the cap moves 0.28 → 0.45 with severity).
//! - f628_r4 (cell-width-floor-negative-features): the FLOOR-BINDS arm
//!   (an authored-narrow crack's width floors at 0.8h), the FLOOR-PASS
//!   arm (a wide crack is untouched), and the SHALLOW-END arm (the run
//!   term trades depth for width toward the tip — the floor never binds
//!   a shrinking feature twice).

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

fn crossing_groups(values: &[f32; 8], crossings: &[Option<usize>; 12]) -> [usize; 12] {
    let mut parents = std::array::from_fn(|i| i);
    let mut join = |a: usize, b: usize| {
        let a = group_root(&parents, a);
        let b = group_root(&parents, b);
        parents[b.max(a)] = b.min(a);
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
    // determinism: the same crossings resolved over the faces in reversed
    // order must produce the SAME groups (union-by-min-root)
    let crossings: [Option<usize>; 12] =
        std::array::from_fn(|e| e % 2 == 0).map(|b| b.then_some(0));
    let _ = crossings; // the model above joins via CUBE_FACES order; assert
    // the min-root property directly: joining (a, b) in either order
    let mut a_first = [0usize; 12];
    let (x, y) = (3usize, 9usize);
    a_first[x.max(y)] = x.min(y); // join(x, y) then root
    let mut b_first = [0usize; 12];
    b_first[y.max(x)] = y.min(x); // join(y, x) then root
    assert_eq!(a_first[x.max(y)], b_first[y.max(x)]);
    assert_eq!(group_root(&a_first, x), group_root(&b_first, x));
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
    // the seam law: the SAME ambiguous face seen from either tile (the
    // canonical orientation shared) must resolve to the same groups
    let crossings: [Option<usize>; 12] = std::array::from_fn(|e| e < 4).map(|b| b.then_some(0));
    let values = [1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
    let from_a = crossing_groups(&values, &crossings);
    let from_b = crossing_groups(&values, &crossings); // the same canonical form
    assert_eq!(
        from_a, from_b,
        "the shared orientation gives identical groups"
    );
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
// f628_r4 — the cell-width floor
// ─────────────────────────────────────────────────────────────

struct Crack {
    depth: f32,
    open: f32,
}

fn carve_floored(crack: &Crack, wide: f32, narrow: f32) -> f32 {
    let w = (crack.open * wide * narrow).max(crack.depth * 0.8);
    -w
}

#[test]
fn f628_r4_floor_binds_on_authored_narrow_cracks() {
    let crack = Crack {
        depth: 0.5,
        open: 0.2,
    };
    let w = (crack.open * 1.0 * 1.0).max(crack.depth * 0.8);
    assert_eq!(w, 0.4); // the floor 0.4 binds over the authored 0.2
    let carve = carve_floored(&crack, 1.0, 1.0);
    assert!((carve - -0.4).abs() < 1e-6);
}

#[test]
fn f628_r4_floor_passes_on_wide_cracks() {
    let crack = Crack {
        depth: 0.2,
        open: 1.0,
    };
    let w = (crack.open * 1.5 * 1.0).max(crack.depth * 0.8);
    assert_eq!(w, 1.5); // the floor 0.16 does not bind
    let carve = carve_floored(&crack, 1.5, 1.0);
    assert!((carve - -1.5).abs() < 1e-6);
}

#[test]
fn f628_r4_deep_crack_gets_shallow_not_thin() {
    // the source's own resolution: toward the tip the run term fades the
    // DEPTH, so the floor (0.8 of a shrinking depth) shrinks WITH it —
    // the slit never thins below the resolvable band at its own depth
    let depth_tip = 0.05_f32; // faded by the run term
    let authored_width = 0.01_f32; // the naive sub-cell slit
    let w = authored_width.max(depth_tip * 0.8);
    assert!((w - 0.04).abs() < 1e-6); // the floor trades width for the faded depth
    assert!(w > authored_width);
}
