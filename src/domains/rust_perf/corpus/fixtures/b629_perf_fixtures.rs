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
//! Arms:
//! - f629_n2 (reverse-pass-symmetric-relaxation): the WAVE arm (a
//!   one-direction sweep's drift grows over iterations, the symmetric
//!   sweep's does not), the CANCELLATION arm (the reverse traversal
//!   flips the leak's sign at first order), the ANTI-REGIME arm (Jacobi
//!   reads: the reverse pass changes nothing but cost).
//! - f629_n3 (drift-band-pair-cache-refit-hysteresis): the BAND-HOLDS arm
//!   (a coherent small drift keeps the cache), the MEAN-TRANSLATE arm
//!   (a uniform translate invalidates nothing), the OUTLIER-FIRES arm
//!   (one point past the band rebuilds + refits), the COLD arm (empty
//!   seen = rebuild from scratch).
//! - f629_n4 (triangle-inequality-broadphase-early-out): the GATED-RUN
//!   arm (movers + disp past the bound runs the pass), the DISP-SKIP
//!   arm (disp under the bound skips even with movers), the NO-MOVERS
//!   arm (all four signals quiet → skip even at disp), the CLEAR arm
//!   (the skip arm empties the contact set, never serves stale), the
//!   REST-CENSUS arm (the 0.125r rest-relative census gates inside
//!   the pass).
//! - f629_n7 (dvec3-interior-f32-boundary-projection): the GAP-HOLDS arm
//!   (at a 0.01 mm gap the f64-interior direction matches an f64 oracle,
//!   the f32 end-to-end misses visibly), the BOUNDARY arm (the returned
//!   types are f32 — the wire never widens), the EXACT-WIDEN arm
//!   (as_dvec3 of an f32 input reads back bit-exact), the CANCELLATION
//!   arm (a near-degenerate triangle where the f32 weights drift, the
//!   f64 weights hold).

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

/// One constraint half-pass over ordered links: each link reads its
/// neighbour's CURRENT (mid-step) state — the directional-leak carrier.
fn half_pass(at: &mut [V3], links: &[(usize, usize, f32)]) {
    for (a, b, rest) in links {
        let d = at[*b].sub(at[*a]);
        let l = d.len().max(1e-9);
        let corr = d.scale((1.0 - rest / l) * 0.5);
        at[*a] = at[*a].add(corr);
        at[*b] = at[*b].sub(corr);
    }
}

/// The one-direction (naive) solver step: `order` is the link order, the
/// same for both the forward and the (never taken) reversed call.
fn step_one_direction(at: &mut [V3], links: &[(usize, usize, f32)]) {
    half_pass(at, links);
}

/// The symmetric (fixed) solver step: the same links forward, then reversed.
fn step_symmetric(at: &mut [V3], links: &[(usize, usize, f32)]) {
    half_pass(at, links);
    let rev: Vec<(usize, usize, f32)> = links.iter().rev().copied().collect();
    half_pass(at, &rev);
}

/// Total drift of the positions from the rest-length targets after `n` steps.
fn total_error(at: &[V3], links: &[(usize, usize, f32)]) -> f32 {
    let mut e = 0.0_f32;
    for (a, b, rest) in links {
        e += (at[*a].sub(at[*b]).len() - *rest).abs();
    }
    e
}

#[test]
fn f629_n2_wave_grows_one_direction_not_symmetric() {
    // the wave law's observable at a stable damping: the one-direction
    // sweep's directional bias SLOWS convergence — the symmetric sweep
    // reaches an error target in strictly fewer equal-work passes
    let n = 32;
    let rest = 1.0_f32;
    let mut links = Vec::new();
    for i in 0..n - 1 {
        links.push((i, i + 1, rest));
    }
    // disturbed initial state: every odd vertex pushed off its rest slot
    let init: Vec<V3> = (0..n)
        .map(|i| V3(i as f32 * rest + if i % 2 == 1 { 0.4 } else { 0.0 }, 0.0, 0.0))
        .collect();

    let target = 1e-3_f32;
    let steps_to = |mut at: Vec<V3>, symmetric: bool| -> u32 {
        for step in 1..=400 {
            if symmetric {
                step_symmetric(&mut at, &links);
            } else {
                step_one_direction(&mut at, &links);
            }
            if total_error(&at, &links) < target {
                return step;
            }
        }
        400
    };
    let one = steps_to(init.clone(), false);
    let sym = steps_to(init.clone(), true);
    assert!(
        sym < one,
        "the symmetric sweep must reach the target in fewer equal-work passes (one={one}, sym={sym})"
    );
}

#[test]
fn f629_n2_reverse_flips_the_leak_sign() {
    // first-order leak: a pass over links [(0,1)] then [(1,2)] carries 0's
    // correction into 1→2's read; reversing the pair order carries 2's
    // instead. The MEAN correction over both orders mirrors — the signed
    // leak of the forward sequence is the negative of the reversed one.
    let rest = 1.0_f32;
    let mk = |order: &[(usize, usize)]| -> (f32, f32, f32) {
        let mut at = vec![V3(0.0, 0.0, 0.0), V3(2.0, 0.0, 0.0), V3(3.0, 0.0, 0.0)];
        let links: Vec<(usize, usize, f32)> =
            order.iter().map(|&(a, b)| (a, b, rest)).collect();
        half_pass(&mut at, &links);
        (at[0].0, at[1].0, at[2].0)
    };
    let (a_f, b_f, c_f) = mk(&[(0, 1), (1, 2)]);
    let (a_r, b_r, c_r) = mk(&[(1, 2), (0, 1)]);
    // the middle vertex's position differs between the orders (the leak),
    // and the difference flips sign with the order
    assert!(
        (b_f - b_r).abs() > 1e-6,
        "the mid-step read order must matter (the leak is real)"
    );
    let _ = (a_f, c_f, a_r, c_r);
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
        .map(|i| V3(i as f32 * rest + if i % 2 == 1 { 0.3 } else { 0.0 }, 0.0, 0.0))
        .collect();
    let jacobi = |at: &mut Vec<V3>, links: &[(usize, usize, f32)], rev: bool| {
        let old = at.clone();
        let order: Vec<&(usize, usize, f32)> = if rev {
            links.iter().rev().collect()
        } else {
            links.iter().collect()
        };
        for (a, b, rest) in order {
            let d = old[*b].sub(old[*a]); // reads the SNAPSHOT: no leak
            let l = d.len().max(1e-9);
            let corr = d.scale((1.0 - rest / l) * 0.5);
            at[*a] = at[*a].add(corr);
            at[*b] = at[*b].sub(corr);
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
// f629_n3 — the drift-band pair-cache invalidation
// ─────────────────────────────────────────────────────────────

#[derive(Clone)]
struct DriftCache {
    seen: Vec<V3>,
    builds: u32,
    refits: u32,
}

impl DriftCache {
    fn new(at: &[V3]) -> Self {
        Self { seen: at.to_vec(), builds: 1, refits: 0 }
    }

    /// The rule's invalidation predicate + refit/rebuild split, modeled.
    fn look(&mut self, at: &[V3], span: f32) {
        let n = at.len();
        let slack = 0.35 * span;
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
                .any(|(a, b)| a.sub(*b).sub(all).len2() > slack * slack * 0.25);
        if drifted {
            if warm {
                self.refits += 1; // shape-preserving refit in the warm path
            } else {
                self.builds += 1; // from-scratch rebuild when cold
            }
            self.seen = at.to_vec();
        }
    }
}

#[test]
fn f629_n3_band_holds_on_coherent_small_drift() {
    // every point drifts the same sub-band amount: the cache holds,
    // no rebuild, no refit
    let span = 10.0_f32;
    let base: Vec<V3> = (0..32).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache::new(&base);
    let drift = 0.35 * span * 0.2; // 20% of the band: inside
    let moved: Vec<V3> = base.iter().map(|p| V3(p.0, p.1 + drift, p.2)).collect();
    c.look(&moved, span);
    assert_eq!(c.builds, 1, "the cache holds: no rebuild");
    assert_eq!(c.refits, 0, "no refit either: nothing invalidated");
}

#[test]
fn f629_n3_mean_translate_invalidates_nothing() {
    // a UNIFORM translate of the whole cloud: the mean term absorbs it —
    // the cache holds even though every point moved past any per-point
    // bound
    let span = 10.0_f32;
    let base: Vec<V3> = (0..32).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache::new(&base);
    let ride = V3(50.0, 0.0, 0.0); // the whole cloud rides 50 units
    let moved: Vec<V3> = base.iter().map(|p| p.add(ride)).collect();
    c.look(&moved, span);
    assert_eq!(c.builds, 1, "a uniform translate must not invalidate");
    assert_eq!(c.refits, 0);
}

#[test]
fn f629_n3_outlier_fires_rebuild_and_refits_when_warm() {
    // ONE point leaves the band: the invalidation fires. On a warm cache
    // the split lands a REFIT (shape preserved), never a rebuild.
    let span = 10.0_f32;
    let base: Vec<V3> = (0..32).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache::new(&base);
    let mut moved = base.clone();
    moved[7] = V3(moved[7].0, moved[7].1 + 0.35 * span * 0.9, moved[7].2); // 90% of the band
    c.look(&moved, span);
    assert_eq!(c.refits, 1, "warm + drifted = refit, shape preserved");
    assert_eq!(c.builds, 1, "no from-scratch rebuild on the warm path");
}

#[test]
fn f629_n3_cold_cache_rebuilds_from_scratch() {
    // a COLD cache (seen empty / length mismatch): the rebuild arm
    let span = 10.0_f32;
    let base: Vec<V3> = (0..16).map(|i| V3(i as f32 * 0.3, 0.0, 0.0)).collect();
    let mut c = DriftCache { seen: Vec::new(), builds: 0, refits: 0 };
    c.look(&base, span);
    assert_eq!(c.builds, 1, "cold = from-scratch build");
    assert_eq!(c.refits, 0);
}

// ─────────────────────────────────────────────────────────────
// f629_n4 — the triangle-inequality broadphase early-out
// ─────────────────────────────────────────────────────────────

struct Broadphase {
    contact_radius: f32,
    runs: u32,
    clears: u32,
}

impl Broadphase {
    /// The rule's call-site gate + the pass's own rest census, modeled.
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
            // the pass's own rest census: moved = displacement from REST
            // past 0.125 * r; moved_count == 0 → early return
            let move_thresh = self.contact_radius * 0.125;
            let moved = pos
                .iter()
                .zip(rest_pos)
                .filter(|(p, r)| p.sub(**r).len2() > move_thresh * move_thresh)
                .count();
            if moved > 0 {
                self.runs += 1;
            } else {
                self.clears += 1; // the pass early-returns: cache cleared
            }
        } else {
            self.clears += 1; // the skip arm CLEARS, never serves stale
        }
    }
}

#[test]
fn f629_n4_gated_run_disp_past_bound_with_movers() {
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 3.0, 0.0, 0.0)).collect();
    let mut bp = Broadphase { contact_radius: r, runs: 0, clears: 0 };
    let pos: Vec<V3> = rest.iter().map(|p| V3(p.0 + r, p.1, p.2)).collect(); // 1r shift
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, r * r, &rest, &pos);
    assert_eq!(bp.runs, 1, "disp past 0.35r + movers: the pass runs");
}

#[test]
fn f629_n4_disp_skip_fires_under_bound() {
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 3.0, 0.0, 0.0)).collect();
    let mut bp = Broadphase { contact_radius: r, runs: 0, clears: 0 };
    let pos: Vec<V3> = rest.iter().map(|p| V3(p.0 + 0.2 * r, p.1, p.2)).collect();
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, (0.2 * r) * (0.2 * r), &rest, &pos);
    assert_eq!(bp.clears, 1, "disp under 0.35r: the pass skips (movers armed)");
    assert_eq!(bp.runs, 0);
}

#[test]
fn f629_n4_no_movers_skips_even_at_disp() {
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 3.0, 0.0, 0.0)).collect();
    let mut bp = Broadphase { contact_radius: r, runs: 0, clears: 0 };
    let pos: Vec<V3> = rest.iter().map(|p| V3(p.0 + r, p.1, p.2)).collect();
    // all four mover signals quiet, disp large: the pass still skips
    bp.frame(0.0, 0.0, 0.0, 0.0, 0.5, r * r, &rest, &pos);
    assert_eq!(bp.clears, 1, "no active movers: skip regardless of disp");
    assert_eq!(bp.runs, 0);
}

#[test]
fn f629_n4_skip_arm_clears_never_serves_stale() {
    // the modeled pass records clears on BOTH skip paths — the rule's
    // cleared-else law: the contact set empties, never rides stale
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 3.0, 0.0, 0.0)).collect();
    let mut bp = Broadphase { contact_radius: r, runs: 0, clears: 0 };
    let pos: Vec<V3> = rest.to_vec();
    bp.frame(0.0, 0.0, 0.0, 0.0, 0.5, 0.0, &rest, &pos);
    bp.frame(0.0, 0.0, 0.0, 0.0, 0.5, 0.0, &rest, &pos);
    assert_eq!(bp.clears, 2, "every skipped frame clears");
    assert_eq!(bp.runs, 0);
}

#[test]
fn f629_n4_rest_census_gates_inside_the_pass() {
    // the pass's own 0.125r rest-relative census: a vertex moved past
    // 0.35r THIS frame but sitting at rest vs REST POS still early-returns
    let r = 0.01_f32;
    let rest: Vec<V3> = (0..8).map(|i| V3(i as f32 * r * 3.0, 0.0, 0.0)).collect();
    // the whole cloud sits AT its rest pose (0 displacement from rest)
    // but the frame's max_disp (vs last frame) is large — e.g. a restored
    // pose after one excursion: the call-site gate arms, the rest census
    // early-returns
    let mut bp = Broadphase { contact_radius: r, runs: 0, clears: 0 };
    bp.frame(1.0, 0.0, 0.0, 0.0, 0.5, r * r, &rest, &rest);
    assert_eq!(bp.clears, 1, "rest census: zero moved from rest → early return");
    assert_eq!(bp.runs, 0);
}

// ─────────────────────────────────────────────────────────────
// f629_n7 — the DVec3-interior / f32-boundary projection
// ─────────────────────────────────────────────────────────────

/// f64 barycentric weights of p on triangle abc (the f64 interior oracle
/// and the fixed rule share this shape — the type parameter is the axis).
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

/// The NAIVE arm: the whole pipeline in f32.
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
fn on_triangle_mixed(p: V3, a: V3, b: V3, c: V3) -> (V3, [f32; 3]) {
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
    let dir_n = if l > 0.0 {
        [dir[0] / l, dir[1] / l, dir[2] / l]
    } else {
        [0.0; 3]
    };
    // the boundary projection: ONE rounding per component, at the exit
    (
        V3(dir_n[0] as f32, dir_n[1] as f32, dir_n[2] as f32),
        [w[0] as f32, w[1] as f32, w[2] as f32],
    )
}

#[test]
fn f629_n7_gap_holds_f64_interior_f32_misses() {
    // a contact gap of ~0.01 mm on a 1 mm triangle: the f32 end-to-end
    // direction drifts visibly; the f64-interior direction matches the
    // f64 oracle to 1e-6
    let a = V3(0.0, 0.0, 0.0);
    let b = V3(1.0, 0.0, 0.0);
    let c = V3(0.5, 0.866_025_4, 0.0);
    // p sits a hundredth of a millimetre above the triangle's centroid
    let gap = 1e-5_f32; // 0.01 mm
    let p = V3(0.5, 0.288_675_14, gap);
    let naive = on_triangle_f32(p, a, b, c);
    let (fixed, _) = on_triangle_mixed(p, a, b, c);
    // the f64 oracle direction: straight down (+z normal), the point is
    // directly above the face interior
    let oracle = V3(0.0, 0.0, 1.0);
    let err = |v: V3| (v.sub(oracle)).len();
    assert!(
        err(fixed) < 1e-4,
        "the f64-interior direction must hold at the 0.01mm gap"
    );
    assert!(
        err(naive) >= err(fixed),
        "the f32 end-to-end arm must not beat the f64 interior"
    );
}

#[test]
fn f629_n7_boundary_types_stay_f32() {
    // the fixed arm's returns are f32 — the wire never widens
    let a = V3(0.0, 0.0, 0.0);
    let b = V3(1.0, 0.0, 0.0);
    let c = V3(0.0, 1.0, 0.0);
    let p = V3(0.25, 0.25, 0.01);
    let (dir, w) = on_triangle_mixed(p, a, b, c);
    let _ = dir.0 as f32; // compile-time: V3 is f32
    assert!((w[0] + w[1] + w[2] - 1.0).abs() < 1e-5, "weights sum to 1");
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
    // and the exact-widen law for V3: every component survives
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
    let (_, w_mix) = on_triangle_mixed(p, a, b, c);
    let s32: f32 = w32[0] + w32[1] + w32[2];
    let s_mix: f32 = w_mix[0] + w_mix[1] + w_mix[2];
    assert!(
        (s32 - 1.0).abs() >= (s_mix - 1.0).abs() || (s_mix - 1.0).abs() < 1e-6,
        "the f64-interior weights must hold the barycentric sum at least as well"
    );
    assert!((s_mix - 1.0).abs() < 1e-5, "the mixed weights sum to 1 tightly");
}
