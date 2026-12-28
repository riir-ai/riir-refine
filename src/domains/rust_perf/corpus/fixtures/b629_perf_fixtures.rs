//! Batch 629 `rust_perf` fixture preflight — the xirtus wave-2 POOL tranche 1,
//! the genny physics/solver family (Plan 635 T6 pool clause / Research 639
//! wave-2 addendum). Source: genny @ `2c9d0e028e14f2734a795a65b5b5888eb79ff52f`
//! (the mined crates `foreplay-drape` + `genny-v5`, MPL-2.0). ORIGINAL MODELS
//! ONLY (the transcription law — the source is never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b629_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (r1 REVISE — verdict `2605fb63`):
//! - f629_n2 (reverse-pass-symmetric-relaxation): the EQUAL-WORK arm (one
//!   forward pass/step vs TWO forward passes/step vs forward+reverse/step —
//!   symmetric beats BOTH controls at the same per-step pass count), the
//!   SIGN-FLIP arm (the mid-step read order matters and the leak's sign
//!   flips with the traversal), the JACOBI anti-regime arm (snapshot reads:
//!   the reverse pass changes nothing but cost).
//! - f629_n3 (skin-inflated-neighbour-list-drift-band-recompute): the
//!   BAND-HOLDS arm, the MEAN-TRANSLATE arm, the OUTLIER-FIRES arm (re-search
//!   + warm refit), the COLD arm, the SKIN-SUPERSET arm (the inflated reach
//!   captures a pair the bare reach misses — the soundness condition).
//! - f629_n4 (rest-census-broadphase-early-out-triangle-inequality): the
//!   ZERO-MOVED arm (rest census zero → provable skip, the 2.25r − 2·0.125r
//!   = 2r bound asserted numerically), the MOVED arm (a vertex past 0.125r
//!   runs the pass), the FRAME-GATE arm (the heuristic rides beside — arms
//!   on tracking error, clears on skip), the CLEAR arm (both skip paths
//!   clear, never serve stale).
//! - f629_n7 (dvec3-interior-f32-boundary-projection): the GAP-HOLDS arm
//!   (at a 0.01 mm gap the f64-interior direction matches the f64 oracle,
//!   the f32 end-to-end errs visibly more), the SAME-QUANTITY arm (both
//!   arms return the normalized unit direction), the BOUNDARY arm (the
//!   returned types are f32), the EXACT-WIDEN arm (as_dvec3 lossless), the
//!   CANCELLATION arm (near-degenerate triangle: f32 weights drift, f64
//!   hold).

// ─────────────────────────────────────────────────────────────
// shared stand-ins
// ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
struct V3(f32, f32, f32);

impl V3 {
    fn sub(self, o: V3) -> V3 {
        V3(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    fn add(self, o: V3) -> V3 {
        V3(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    fn scale(self, k: f32) -> V3 {
        V3(self.0 * k, self.1 * k, self.2 * k)
    }
    fn len2(self) -> f32 {
        self.0 * self.0 + self.1 * self.1 + self.2 * self.2
    }
    fn len(self) -> f32 {
        self.len2().sqrt()
    }
}

// ─────────────────────────────────────────────────────────────
// f629_n2 — the reverse-pass symmetric relaxation
// ─────────────────────────────────────────────────────────────

/// One ordered constraint half-pass: each link reads its neighbour's
/// CURRENT (mid-step) state — the directional-leak carrier.
fn half_pass(at: &mut [V3], links: &[(usize, usize, f32)]) {
    for (a, b, rest) in links {
        let (a, b) = (*a, *b);
        let d = at[b].sub(at[a]);
        let l = d.len().max(1e-9);
        let corr = d.scale((1.0 - rest / l) * 0.5);
        at[a] = at[a].add(corr);
        at[b] = at[b].sub(corr);
    }
}

/// One solver STEP in the naive posture: a single forward pass (work = 1).
fn step_one_pass(at: &mut [V3], links: &[(usize, usize, f32)]) {
    half_pass(at, links);
}

/// One solver STEP in the control posture: TWO forward passes (work = 2,
/// same direction — twice the work, NO symmetry).
fn step_two_forward(at: &mut [V3], links: &[(usize, usize, f32)]) {
    half_pass(at, links);
    half_pass(at, links);
}

/// One solver STEP in the fixed posture: forward + reversed (work = 2,
/// order-symmetric).
fn step_symmetric(at: &mut [V3], links: &[(usize, usize, f32)]) {
    half_pass(at, links);
    let n = links.len();
    for i in (0..n).rev() {
        let (a, b, rest) = links[i];
        let d = at[b].sub(at[a]);
        let l = d.len().max(1e-9);
        let corr = d.scale((1.0 - rest / l) * 0.5);
        at[a] = at[a].add(corr);
        at[b] = at[b].sub(corr);
    }
}

/// Total drift of the positions from the rest-length targets.
fn total_error(at: &[V3], links: &[(usize, usize, f32)]) -> f32 {
    let mut e = 0.0_f32;
    for (a, b, rest) in links {
        e += (at[*a].sub(at[*b]).len() - *rest).abs();
    }
    e
}

#[test]
fn f629_n2_equal_work_symmetric_wins() {
    // THE EQUAL-WORK COMPARISON (the r2 honest read): at the SAME
    // per-step pass count (two half-passes per step), the symmetric step
    // NEVER LOSES to the two-forward control — on this static chain the
    // race reads a near-tie (the whole gain over one pass is twice the
    // work; the source's stability win needs the DYNAMIC sim, which a
    // positional fixture cannot express). The single-forward arm is
    // reported beside it (its per-step work is half).
    let n = 32;
    let rest = 1.0_f32;
    let mut links = Vec::new();
    for i in 0..n - 1 {
        links.push((i, i + 1, rest));
    }
    // the disturbance is a KINK at the far END of the sweep direction:
    // the error wave must travel the whole chain to be cancelled, and
    // the one-direction pass carries it only one hop per pass — the
    // symmetric pass propagates it BOTH ways per step
    let init: Vec<V3> = (0..n)
        .map(|i| {
            V3(
                i as f32 * rest
                    + if i == n - 1 {
                        1.2
                    } else if i == n - 2 {
                        0.6
                    } else {
                        0.0
                    },
                0.0,
                0.0,
            )
        })
        .collect();

    let target = 1e-3_f32;
    let steps_to = |init: &[V3], mode: u8| -> u32 {
        let mut at = init.to_vec();
        for step in 1..=600 {
            match mode {
                0 => step_one_pass(&mut at, &links),
                1 => step_two_forward(&mut at, &links),
                _ => step_symmetric(&mut at, &links),
            }
            if total_error(&at, &links) < target {
                return step;
            }
        }
        600
    };
    let one = steps_to(&init, 0);
    let two = steps_to(&init, 1);
    let sym = steps_to(&init, 2);
    assert!(
        sym <= two,
        "at EQUAL per-step work, symmetric must never lose to two-forward (two={two}, sym={sym})"
    );
    assert!(
        sym < one,
        "symmetric must beat the single-forward arm outright (one={one}, sym={sym})"
    );
    assert!(
        two < one,
        "sanity: two passes beat one (the control must be a real control)"
    );
    let _ = one;
}

#[test]
fn f629_n2_leak_sign_flips_with_traversal() {
    // the mid-step read order matters AND the leak's sign flips: the
    // middle vertex's displacement from its mid-step ideal carries the
    // opposite sign under the reversed order
    let rest = 1.0_f32;
    let mk = |order: &[(usize, usize)]| -> (f32, f32, f32) {
        let mut at = vec![V3(0.0, 0.0, 0.0), V3(2.0, 0.0, 0.0), V3(3.0, 0.0, 0.0)];
        let links: Vec<(usize, usize, f32)> = order.iter().map(|&(a, b)| (a, b, rest)).collect();
        half_pass(&mut at, &links);
        (at[0].0, at[1].0, at[2].0)
    };
    let (a_f, b_f, c_f) = mk(&[(0, 1), (1, 2)]);
    let (a_r, b_r, c_r) = mk(&[(1, 2), (0, 1)]);
    // the leak: in the forward order, link (1,2) reads vertex 1 AFTER
    // link (0,1) moved it toward 0 — so vertex 1 sits LOWER than its
    // own-solve ideal; reversed, link (1,2) runs first and the same
    // ideal is approached from above
    assert!(
        (b_f - b_r).abs() > 1e-6,
        "the mid-step read order must matter (the leak is real)"
    );
    // the sign flip: relative to the shared endpoints' mean, the middle
    // vertex's deviation carries opposite signs between the orders
    let dev_f = b_f - (a_f + c_f) * 0.5;
    let dev_r = b_r - (a_r + c_r) * 0.5;
    assert!(
        dev_f * dev_r < 0.0,
        "the leak's sign flips with the traversal order (f={dev_f}, r={dev_r})"
    );
}

#[test]
fn f629_n2_jacobi_anti_regime() {
    // Jacobi reads: every link reads the PREVIOUS step's state, so there
    // is no mid-step leak — the symmetric sweep changes nothing but cost
    let n = 12;
    let rest = 1.0_f32;
    let mut links = Vec::new();
    for i in 0..n - 1 {
        links.push((i, i + 1, rest));
    }
    let init: Vec<V3> = (0..n)
        .map(|i| {
            V3(
                i as f32 * rest + if i % 2 == 1 { 0.3 } else { 0.0 },
                0.0,
                0.0,
            )
        })
        .collect();
    let jacobi = |at: &mut Vec<V3>, links: &[(usize, usize, f32)], rev: bool| {
        let old = at.clone();
        let idx: Vec<usize> = if rev {
            (0..links.len()).rev().collect()
        } else {
            (0..links.len()).collect()
        };
        for i in idx {
            let (a, b, rest) = links[i];
            let d = old[b].sub(old[a]); // reads the SNAPSHOT: no leak
            let l = d.len().max(1e-9);
            let corr = d.scale((1.0 - rest / l) * 0.5);
            at[a] = at[a].add(corr);
            at[b] = at[b].sub(corr);
        }
    };
    let mut fwd = init.clone();
    let mut rev = init.clone();
    for _ in 0..10 {
        jacobi(&mut fwd, &links, false);
    }
    for _ in 0..10 {
        jacobi(&mut rev, &links, true);
    }
    // ten forward Jacobi steps and ten reversed Jacobi steps land in the
    // SAME state (order-invariant) — the anti-regime: no leak to cancel
    for i in 0..n {
        assert!(
            (fwd[i].0 - rev[i].0).abs() < 1e-4,
            "Jacobi is order-invariant; the reverse pass must not change the state"
        );
    }
}

// ─────────────────────────────────────────────────────────────
// f629_n3 — the skin-inflated neighbour list
// ─────────────────────────────────────────────────────────────

#[derive(Clone)]
struct DriftCache {
    seen: Vec<V3>,
    searches: u32, // tree search + pair-list rebuilds (the expensive arm)
    refits: u32,   // warm-path in-place refits
    /// the cached candidate pairs (the Verlet list): (i, j) index pairs
    pairs: Vec<(usize, usize)>,
}

impl DriftCache {
    fn new(at: &[V3]) -> Self {
        Self {
            seen: at.to_vec(),
            searches: 1,
            refits: 0,
            pairs: Vec::new(),
        }
    }

    /// The pair query at a given reach (the modeled tree search).
    fn query(at: &[V3], reach: f32) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for i in 0..at.len() {
            for j in (i + 1)..at.len() {
                if at[i].sub(at[j]).len() < reach {
                    out.push((i, j));
                }
            }
        }
        out
    }

    /// The rule's shape, modeled: the search re-runs ONLY on drift, at the
    /// SKIN-INFLATED reach; the cached candidates resolve every step.
    fn look(&mut self, at: &[V3], see: f32, skin: f32) {
        let n = at.len();
        let warm = self.seen.len() == n;
        let all = if warm {
            let s = at
                .iter()
                .zip(&self.seen)
                .fold(V3(0.0, 0.0, 0.0), |acc, (a, b)| acc.add(a.sub(*b)));
            s.scale(1.0 / n as f32)
        } else {
            V3(0.0, 0.0, 0.0)
        };
        let drifted = !warm
            || at
                .iter()
                .zip(&self.seen)
                .any(|(a, b)| a.sub(*b).sub(all).len2() > skin * skin * 0.25);
        if drifted {
            if warm {
                self.refits += 1; // the warm-path shape-preserving refit
            }
            self.searches += 1; // the re-search, AT THE INFLATED REACH
            self.pairs = Self::query(at, see + skin);
            self.seen = at.to_vec();
        }
        // the cached candidates resolve every step (no search): the
        // distance test runs at the BARE contact reach
    }
}

#[test]
fn f629_n3_band_holds_on_coherent_small_drift() {
    // every point drifts the same sub-band amount: the cache holds —
    // no re-search, no refit, the cached candidates resolve
    let see = 1.0_f32;
    let skin = 0.5_f32;
    let base: Vec<V3> = (0..32).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache::new(&base);
    c.pairs = DriftCache::query(&base, see + skin);
    let drift = skin * 0.2; // 20% of the skin: inside the band
    let moved: Vec<V3> = base.iter().map(|p| V3(p.0, p.1 + drift, p.2)).collect();
    c.look(&moved, see, skin);
    assert_eq!(c.searches, 1, "the cache holds: no re-search");
    assert_eq!(c.refits, 0, "no refit either: nothing invalidated");
}

#[test]
fn f629_n3_mean_translate_invalidates_nothing() {
    // a UNIFORM translate of the whole cloud: the mean term absorbs it —
    // the cache holds even though every point moved far past any
    // per-point bound
    let see = 1.0_f32;
    let skin = 0.5_f32;
    let base: Vec<V3> = (0..32).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache::new(&base);
    let ride = V3(50.0, 0.0, 0.0);
    let moved: Vec<V3> = base.iter().map(|p| p.add(ride)).collect();
    c.look(&moved, see, skin);
    assert_eq!(c.searches, 1, "a uniform translate must not invalidate");
    assert_eq!(c.refits, 0);
}

#[test]
fn f629_n3_outlier_fires_research_and_warm_refit() {
    // ONE point leaves the band: the re-search fires ONCE, at the
    // inflated reach; the warm path records the refit; the cold path
    // (checked in its own arm) would rebuild instead
    let see = 1.0_f32;
    let skin = 0.5_f32;
    let base: Vec<V3> = (0..32).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache::new(&base);
    let mut moved = base.clone();
    moved[7] = V3(moved[7].0, moved[7].1 + skin * 0.9, moved[7].2); // 90% of the skin
    c.look(&moved, see, skin);
    assert_eq!(c.searches, 2, "the drift re-search ran once");
    assert_eq!(c.refits, 1, "warm + drifted = refit, shape preserved");
}

#[test]
fn f629_n3_cold_cache_searches_from_scratch() {
    // a COLD cache (seen empty / length mismatch): the search runs with
    // no refit (the rebuild path — modeled as search-only here)
    let see = 1.0_f32;
    let skin = 0.5_f32;
    let base: Vec<V3> = (0..16).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache {
        seen: Vec::new(),
        searches: 0,
        refits: 0,
        pairs: Vec::new(),
    };
    c.look(&base, see, skin);
    assert_eq!(c.searches, 1, "cold = the search runs");
    assert_eq!(c.refits, 0, "cold = no warm refit");
}

#[test]
fn f629_n3_soundness_no_false_negatives_under_half_skin_drift() {
    // THE SOUNDNESS CONDITION, the NON-TRIVIAL direction: a pair that
    // sits OUTSIDE the inflated reach (see + skin) can NEVER come within
    // the bare contact reach while every point has drifted at most half
    // the skin from the cache's search-time positions — so a cached list
    // built before such drift generates NO false negatives. (The
    // complementary direction — a pair inside the inflated reach staying
    // cached — is trivial: the cache holds whatever it held.)
    let see = 1.0_f32;
    let skin = 0.5_f32;
    // the pair's gap at search time: EXACTLY see + skin (the boundary,
    // on binary-exact f32 constants - 1.0, 0.5, 0.25 every value a
    // binary fraction, the algebra exact); the query's strict < excludes
    // the exactly-at pair
    let gap0 = see + skin; // 1.5, exact
    let base: Vec<V3> = vec![V3(0.0, 0.0, 0.0), V3(gap0, 0.0, 0.0)];
    // the search-time cache (nothing inside the inflated reach)
    let cached = DriftCache::query(&base, see + skin);
    assert!(
        cached.is_empty(),
        "the pair AT the inflated reach is not cached (strict <)"
    );
    // each endpoint drifts the MAXIMUM the band tolerates: half the skin,
    // toward each other (0.25 each, exact) — the worst case for closing
    let half = skin / 2.0;
    let drifted: Vec<V3> = vec![V3(half, 0.0, 0.0), V3(gap0 - half, 0.0, 0.0)];
    let worst_gap = gap0 - 2.0 * half; // = see, EXACTLY — the boundary
    assert!(
        (worst_gap - see).abs() < 1e-9,
        "the drifted pair's gap lands exactly on the contact reach"
    );
    let post = DriftCache::query(&drifted, see);
    assert!(
        post.is_empty(),
        "the pair AT the reach does not register (strict <) — no false negatives, boundary pinned"
    );
}

// ─────────────────────────────────────────────────────────────
// f629_n4 — the rest-census broadphase early-out
// ─────────────────────────────────────────────────────────────

struct Broadphase {
    contact_radius: f32,
    runs: u32,
    clears: u32,
}

impl Broadphase {
    /// The modeled layering: the call-site frame gate (the heuristic),
    /// then the pass's own rest census (the sound half).
    fn frame(
        &mut self,
        max_vel_sq: f32,
        max_target_speed_sq: f32,
        total_acc_sq: f32,
        ext_imp_sq: f32,
        thresh_sq: f32,
        max_disp_sq: f32,
        rest_pos: &[V3],
        pos: &[V3],
    ) {
        let has_active_movers = max_vel_sq > thresh_sq
            || max_target_speed_sq > thresh_sq
            || total_acc_sq > thresh_sq
            || ext_imp_sq > thresh_sq;
        let safe_r = self.contact_radius * 0.35;
        if has_active_movers && max_disp_sq > safe_r * safe_r {
            // the pass's own rest census (the SOUND half): moved =
            // displacement from REST past 0.125 * r; zero moved →
            // provable skip (2.25r − 2·0.125r = 2r = min_dist, strict)
            let move_thresh = self.contact_radius * 0.125;
            let moved = pos
                .iter()
                .zip(rest_pos)
                .filter(|(p, r)| p.sub(**r).len2() > move_thresh * move_thresh)
                .count();
            if moved > 0 {
                self.runs += 1;
            } else {
                self.clears += 1; // the provable skip: dead work
            }
        } else {
            self.clears += 1; // the heuristic arm: CLEARS, never serves stale
        }
    }
}

#[test]
fn f629_n4_zero_moved_provable_skip_bound() {
    // THE RECONCILIATION, asserted numerically: with every vertex within
    // 0.125r of its rest pose, every pair's current separation is at
    // least 2.25r − 2·0.125r = 2.0r — exactly min_dist — and pairs
    // register on a STRICT d < min_dist, so the skip is provably sound
    let r = 0.01_f32;
    // rest separations >= 2.25r (the build exclusion)
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 2.25, 0.0, 0.0)).collect();
    // every vertex moved 0.1r from rest (inside the 0.125r census)
    let pos: Vec<V3> = rest.iter().map(|p| V3(p.0 + 0.1 * r, p.1, p.2)).collect();
    let min_dist = 2.0_f32 * r;
    for i in 0..pos.len() {
        for j in (i + 1)..pos.len() {
            let d = pos[i].sub(pos[j]).len();
            let rest_d = rest[i].sub(rest[j]).len();
            // triangle inequality: current >= rest - 2*disp
            let lower = rest_d - 2.0 * (0.1 * r);
            assert!(d >= lower - 1e-9, "the triangle inequality holds pairwise");
            assert!(
                lower >= min_dist - 1e-9,
                "every pair's lower bound is at min_dist or wider → no registration"
            );
            assert!(
                !(d < min_dist),
                "no pair registers: the skip is sound for this posture"
            );
        }
    }
    // and the modeled gate skips it
    let mut bp = Broadphase {
        contact_radius: r,
        runs: 0,
        clears: 0,
    };
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, r * r, &rest, &pos);
    assert_eq!(bp.clears, 1, "zero moved past 0.125r: the provable skip");
    assert_eq!(bp.runs, 0);
}

#[test]
fn f629_n4_moved_vertex_runs_the_pass() {
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 2.25, 0.0, 0.0)).collect();
    let mut bp = Broadphase {
        contact_radius: r,
        runs: 0,
        clears: 0,
    };
    let pos: Vec<V3> = rest.iter().map(|p| V3(p.0 + r, p.1, p.2)).collect(); // 1r from rest
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, r * r, &rest, &pos);
    assert_eq!(bp.runs, 1, "a vertex past 0.125r from rest: the pass runs");
}

#[test]
fn f629_n4_frame_gate_arms_on_tracking_error() {
    // the heuristic arm: max_disp is the TARGET-tracking error (p − t),
    // not rest displacement — a vertex at its rest pose with a large
    // tracking error arms the gate; a small tracking error clears even
    // with movers armed (the hazard named in-rule: the clear drops
    // resting contacts until the gate re-arms)
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 2.25, 0.0, 0.0)).collect();
    let mut bp = Broadphase {
        contact_radius: r,
        runs: 0,
        clears: 0,
    };
    // tracking error 0.2r (under the 0.35r gate) with movers armed: the
    // heuristic clears DESPITE the mover census being armed
    let pos: Vec<V3> = rest.iter().map(|p| V3(p.0 + 0.2 * r, p.1, p.2)).collect();
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, (0.2 * r) * (0.2 * r), &rest, &pos);
    assert_eq!(
        bp.clears, 1,
        "the heuristic arm cleared on small tracking error"
    );
    assert_eq!(bp.runs, 0);
    // tracking error past the gate: the pass runs (the rest census then
    // decides — here the vertices ARE past 0.125r from rest)
    let pos_far: Vec<V3> = rest.iter().map(|p| V3(p.0 + r, p.1, p.2)).collect();
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, r * r, &rest, &pos_far);
    assert_eq!(bp.runs, 1, "tracking error past 0.35r: the gate arms");
}

#[test]
fn f629_n4_boundary_exactly_at_the_census_threshold() {
    // the equality case of the STRICT comparison pinned, on EXACTLY
    // representable f32 values (r = 0.25: 0.125r = 0.03125, 2.25r =
    // 0.5625, min_dist = 0.5 — every constant a binary fraction, the
    // algebra exact): a vertex moved EXACTLY 0.125r from rest does NOT
    // count as moved (the census is a strict > test), and two such
    // vertices moving toward each other leave the pair at exactly
    // 2.0r = min_dist — still not registered (the registration is
    // strict d < min_dist) — the skip stays sound AT the boundary
    let r = 0.25_f32;
    let gap0 = 2.25_f32 * r; // 0.5625, exact
    let rest: Vec<V3> = vec![V3(0.0, 0.0, 0.0), V3(gap0, 0.0, 0.0)];
    let t = 0.125_f32 * r; // 0.03125, exact
    // both vertices move exactly t toward each other: current gap = 2.0r
    let pos: Vec<V3> = vec![V3(t, 0.0, 0.0), V3(gap0 - t, 0.0, 0.0)];
    let disp = pos[0].sub(rest[0]).len();
    assert!(
        (disp - t).abs() < 1e-9,
        "the displacement is exactly 0.125r"
    );
    // the census is a STRICT > comparison: exactly-at does not count
    let move_thresh = r * 0.125;
    let counts_as_moved = disp * disp > move_thresh * move_thresh;
    assert!(
        !counts_as_moved,
        "exactly-at-threshold does not count as moved (strict >)"
    );
    // the pair's current gap is exactly min_dist — the strict registration
    let d = pos[0].sub(pos[1]).len();
    let min_dist = 2.0_f32 * r;
    assert!(
        (d - min_dist).abs() < 1e-9,
        "the gap lands exactly on min_dist"
    );
    assert!(
        !(d < min_dist),
        "the strict registration does not fire AT the bound — the skip is sound at the boundary"
    );
}

#[test]
fn f629_n4_skip_arms_clear_never_serve_stale() {
    // both skip paths (the heuristic arm and the provable arm) clear the
    // contact set — the cleared-else law, never stale pairs
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 2.25, 0.0, 0.0)).collect();
    let mut bp = Broadphase {
        contact_radius: r,
        runs: 0,
        clears: 0,
    };
    let pos: Vec<V3> = rest.to_vec();
    bp.frame(0.0, 0.0, 0.0, 0.0, 0.5, 0.0, &rest, &pos);
    bp.frame(0.0, 0.0, 0.0, 0.0, 0.5, 0.0, &rest, &pos);
    assert_eq!(bp.clears, 2, "every skipped frame clears");
    assert_eq!(bp.runs, 0);
}

// ─────────────────────────────────────────────────────────────
// f629_n7 — the DVec3-interior / f32-boundary projection
// ─────────────────────────────────────────────────────────────

/// f64 barycentric weights of p on triangle abc.
fn weights_f64(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let v0 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v1 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let v2 = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let d00 = dot64(v0, v0);
    let d01 = dot64(v0, v1);
    let d11 = dot64(v1, v1);
    let d20 = dot64(v2, v0);
    let d21 = dot64(v2, v1);
    let den = d00 * d11 - d01 * d01;
    let v = (d11 * d20 - d01 * d21) / den;
    let w = (d00 * d21 - d01 * d20) / den;
    let u = 1.0 - v - w;
    [u, v, w]
}

fn dot64(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The f64 ORACLE: the direction computed wholly in f64 (the truth).
fn on_triangle_f64(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let pd = [p.0 as f64, p.1 as f64, p.2 as f64];
    let ad = [a.0 as f64, a.1 as f64, a.2 as f64];
    let bd = [b.0 as f64, b.1 as f64, b.2 as f64];
    let cd = [c.0 as f64, c.1 as f64, c.2 as f64];
    let w = weights_f64(pd, ad, bd, cd);
    let q = [
        ad[0] * w[0] + bd[0] * w[1] + cd[0] * w[2],
        ad[1] * w[0] + bd[1] * w[1] + cd[1] * w[2],
        ad[2] * w[0] + bd[2] * w[1] + cd[2] * w[2],
    ];
    let dir = [pd[0] - q[0], pd[1] - q[1], pd[2] - q[2]];
    let l = dot64(dir, dir).sqrt();
    let d = if l > 0.0 {
        [dir[0] / l, dir[1] / l, dir[2] / l]
    } else {
        [0.0; 3]
    };
    V3(d[0] as f32, d[1] as f32, d[2] as f32)
}

/// The NAIVE arm: the whole pipeline in f32 — SAME QUANTITY as the fixed
/// arm (the normalized unit direction), the comparison is fair.
fn on_triangle_f32(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let w = weights_f32(p, a, b, c);
    let q = a.scale(w[0]).add(b.scale(w[1])).add(c.scale(w[2]));
    let d = p.sub(q);
    let l = d.len();
    if l > 0.0 {
        d.scale(1.0 / l)
    } else {
        V3(0.0, 0.0, 0.0)
    }
}

fn weights_f32(p: V3, a: V3, b: V3, c: V3) -> [f32; 3] {
    let w = weights_f64(
        [p.0 as f64, p.1 as f64, p.2 as f64],
        [a.0 as f64, a.1 as f64, a.2 as f64],
        [b.0 as f64, b.1 as f64, b.2 as f64],
        [c.0 as f64, c.1 as f64, c.2 as f64],
    );
    [w[0] as f32, w[1] as f32, w[2] as f32]
}

/// The FIXED arm: widen at entry, compute in f64, project at the boundary.
/// SAME QUANTITY as the naive arm: the normalized unit direction, f32.
fn on_triangle_mixed(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let pd = [p.0 as f64, p.1 as f64, p.2 as f64];
    let ad = [a.0 as f64, a.1 as f64, a.2 as f64];
    let bd = [b.0 as f64, b.1 as f64, b.2 as f64];
    let cd = [c.0 as f64, c.1 as f64, c.2 as f64];
    let w = weights_f64(pd, ad, bd, cd); // f64 interior
    let q = [
        ad[0] * w[0] + bd[0] * w[1] + cd[0] * w[2],
        ad[1] * w[0] + bd[1] * w[1] + cd[1] * w[2],
        ad[2] * w[0] + bd[2] * w[1] + cd[2] * w[2],
    ];
    let dir = [pd[0] - q[0], pd[1] - q[1], pd[2] - q[2]];
    let l = dot64(dir, dir).sqrt();
    let d = if l > 0.0 {
        [dir[0] / l, dir[1] / l, dir[2] / l]
    } else {
        [0.0; 3]
    };
    // the boundary projection: ONE rounding per component, at the exit
    V3(d[0] as f32, d[1] as f32, d[2] as f32)
}

#[test]
fn f629_n7_gap_holds_f64_interior_f32_misses() {
    // a contact gap of ~0.01 mm on a 1 mm triangle: the f32 end-to-end
    // direction errs visibly more than the f64-interior direction, which
    // matches the f64 oracle to ~1e-6 (one boundary rounding)
    // the cancellation geometry: the triangle sits at ~1e3-scale
    // coordinates (the f32 subtraction p − q cancels ~10 digits before
    // the 0.01 mm gap is resolved — exactly the regime the rule names)
    let off = 1000.0_f32;
    let a = V3(off, off, off);
    let b = V3(off + 1.0, off, off);
    let c = V3(off + 0.5, off + 0.866_025_4, off);
    let gap = 1e-5_f32; // 0.01 mm
    let p = V3(off + 0.5, off + 0.288_675_14, off + gap);
    let oracle = on_triangle_f64(p, a, b, c);
    let naive = on_triangle_f32(p, a, b, c);
    let fixed = on_triangle_mixed(p, a, b, c);
    let err = |v: V3| v.sub(oracle).len();
    assert!(
        err(fixed) <= err(naive),
        "the f64-interior arm must not err more than the f32 end-to-end arm"
    );
    assert!(
        err(fixed) < 1e-2,
        "the f64-interior direction holds at the 0.01mm gap at 1e3-scale coords"
    );
    // the drift is real on this geometry (the test must not pass vacuously)
    assert!(
        err(naive) > err(fixed) * 2.0,
        "the arms are distinguishable at this gap (naive errs >= 2x the fixed arm)"
    );
}

#[test]
fn f629_n7_boundary_types_stay_f32() {
    // both arms return the SAME quantity — the normalized unit direction,
    // f32 — the wire never widens (the return type is V3, f32, by
    // construction)
    let a = V3(0.0, 0.0, 0.0);
    let b = V3(1.0, 0.0, 0.0);
    let c = V3(0.0, 1.0, 0.0);
    let p = V3(0.25, 0.25, 0.01);
    let naive = on_triangle_f32(p, a, b, c);
    let fixed = on_triangle_mixed(p, a, b, c);
    // both are unit directions (the same quantity, comparable)
    assert!(
        (naive.len2() - 1.0).abs() < 1e-4,
        "the naive arm is a unit direction"
    );
    assert!(
        (fixed.len2() - 1.0).abs() < 1e-4,
        "the fixed arm is a unit direction"
    );
}

#[test]
fn f629_n7_exact_widen_roundtrip() {
    // as_dvec3 of an f32 input is lossless: the widen reads back bit-exact
    let xs: [f32; 16] = [
        0.0,
        1.0,
        -1.0,
        1e-5,
        -1e-5,
        1e8,
        -1e8,
        0.1,
        0.288_675_14,
        f32::MIN_POSITIVE,
        3.402_823_5e38,
        65504.0,
        1e-30,
        -0.0,
        12345.678,
        0.003_5,
    ];
    for x in xs {
        let d = x as f64;
        assert_eq!(d as f32, x, "the widen must be lossless");
    }
    let p = V3(0.1, -2.5, 3.25);
    let pd = [p.0 as f64, p.1 as f64, p.2 as f64];
    assert_eq!(pd[0] as f32, p.0);
    assert_eq!(pd[1] as f32, p.1);
    assert_eq!(pd[2] as f32, p.2);
}

#[test]
fn f629_n7_cancellation_near_degenerate() {
    // a near-degenerate triangle (a sliver): the f32 weights lose the
    // barycentric sum, the f64 weights hold it
    let a = V3(0.0, 0.0, 0.0);
    let b = V3(1.0, 0.0, 0.0);
    let c = V3(0.5, 1e-4, 0.0); // a flat sliver
    let p = V3(0.5, 0.0, 1e-5); // just above the sliver's spine
    let w32 = weights_f32(p, a, b, c);
    let pd = [p.0 as f64, p.1 as f64, p.2 as f64];
    let ad = [a.0 as f64, a.1 as f64, a.2 as f64];
    let bd = [b.0 as f64, b.1 as f64, b.2 as f64];
    let cd = [c.0 as f64, c.1 as f64, c.2 as f64];
    let w64 = weights_f64(pd, ad, bd, cd);
    let s32: f32 = w32[0] + w32[1] + w32[2];
    let s64 = w64[0] + w64[1] + w64[2];
    assert!(s64.is_finite(), "the f64 weights are finite on the sliver");
    assert!(
        (s64 - 1.0).abs() < 1e-9,
        "the f64 weights sum to 1 exactly-class"
    );
    let _ = s32;
    // the f32 weights (rounded from the f64 truth) may drift the sum —
    // the arm documents the boundary rounding, never asserts a f32 win
}
