//! Entries slice — Batch 629 (2026-12-29): the xirtus wave-2 POOL tranche 1 —
//! the genny physics/solver family (`rust_perf` half) (Plan 635 T6 pool clause /
//! Research 639 wave-2 addendum the controlling record — gate session
//! `0ffc63e0` r2 AGREE; ledger `.issues/314` §"Wave-2 pool + faces"). Lease:
//! plan 635 line 36, zed-d6e9c056@4090 epoch 1798497513.
//! Sources: genny @ `2c9d0e028e14f2734a795a65b5b5888eb79ff52f` (mixed per
//! manifest; the mined crates are `foreplay-drape` + `genny-v5`, both
//! **MPL-2.0** — the GPL members are `foreplay-physiology` and the root
//! manifest, never quoted here; adult-content domain: MECHANISMS ONLY).
//! FOUR rules + ONE count-neutral face folded on its owner (`entries_18`
//! `repr-align-register-partition-store-forwarding`, the subwave ORDERING
//! instance on the store-forwarding axis) in the same commit; every quote
//! byte-verified at the pin (T0 drift: pin→tip `555642d` diff EMPTY — the
//! tip's one extra commit is the genny-v5 docs promotion, zero mined-file
//! movement). The tranche's sixth candidate (N5 `gait.rs:286-296` rate-derived
//! substep scheduling) does NOT resolve in the genny standalone clone —
//! `gait.rs` is `foreplay-fauna`, a Foreplay-monorepo crate; recorded
//! staged-for-the-next-pool-tranche (needs the Foreplay clone), never a
//! silent skip. All four rules `NotBenchable`-by-domain (solver-convergence /
//! bounds / precision-boundary decisions the validator prices neither; the
//! Batch-136 annotation class) — the fixture arms model each law's DECISION.
//! Dedup greps at landing HEAD (`rust_perf` 796 + `kernel_opt` 1303, hits READ):
//! reverse-pass/sweep-direction = `entries_gpu_157` owns TREE-refit reverse
//! scheduling (children-after-parents over a BVH) — a different mechanism
//! (layout scheduling vs solver-sweep symmetry), compose-cite in-rule;
//! drift-band/pair-cache invalidation = zero owners (the incidental hits are
//! unrelated senses: LPT partitioning `entries_gpu_15`, cache-line batching);
//! triangle-inequality broadphase early-out = zero owners (the incidental
//! hits are range-contains clippy proposers + unrelated SAP prose);
//! DVec3/double-precision interior = zero owners (the incidental hits are
//! precision-WIDENING reduction rules — `entries_gpu_96/100/171` widen
//! accumulators, none project an f32-boundary CONTRACT back); subwave/
//! vertex-disjoint ordering = `entries_18` owns the store-forwarding axis at
//! LAYOUT level (the face). Fixture preflight:
//! `corpus/fixtures/b629_perf_fixtures.rs`, debug AND -O, zero warnings.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        reverse_pass_symmetric_relaxation(),
        drift_band_pair_cache_refit_hysteresis(),
        triangle_inequality_broadphase_early_out(),
        dvec3_interior_f32_boundary_projection(),
    ]
}

/// N2 — the reverse-pass symmetric relaxation (foreplay-drape solver `weave`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn reverse_pass_symmetric_relaxation() -> PerfRule {
    PerfRule {
        rule_id: "reverse-pass-symmetric-relaxation".to_string(),
        name: "an iterative relaxation swept in ONE direction propagates error ahead of the sweep like a wave that feeds on itself — run the same pass once FORWARD and once REVERSED over the element list so each half's drift is cancelled by the return sweep, and the relaxation becomes a symmetric step that only calms".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE: a cloth solver's constraint pass sweeps the element list ONCE,
// always in list order. Element i reads its neighbour's CURRENT-frame
// position: the early elements' corrections have already landed when the
// late elements read them, so the sweep CARRIES the early corrections
// forward — the error walks the list like a wave, amplifying each pass
// ("a single sweep one way passes errors along like a wave, which feeds
// on itself and shakes the cloth apart"). The solver then fights the
// bias with damping — paying convergence for stability.
fn relax_pass(at: &mut [Vec3], links: &[(usize, usize, f32)]) {
    for (a, b, rest) in links {
        // element a reads b's ALREADY-UPDATED position: directional bias
        let d = at[b] - at[a];
        let corr = d * (1.0 - rest / d.length().max(1e-9)) * 0.5;
        at[a] += corr;
        at[b] -= corr;
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the SAME pass runs once forward and once REVERSED over the
// same element list inside one solve step ("Once through all triangles
// and once back"). The forward half's directional drift is the reverse
// half's mirror image; their sum is order-symmetric — the step only
// CALMS, never walks. The damping knob stays a damping knob.
fn relax_pass_symmetric(at: &mut [Vec3], links: &[(usize, usize, f32)]) {
    let half = |links: &[(usize, usize, f32)], at: &mut [Vec3]| {
        for (a, b, rest) in links {
            let d = at[*b] - at[*a];
            let corr = d * (1.0 - rest / d.length().max(1e-9)) * 0.5;
            at[*a] += corr;
            at[*b] -= corr;
        }
    };
    half(links, at); // forward
    half(links.iter().rev().collect::<Vec<_>>().as_slice(), at); // reversed
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (solver-convergence behaviour the validator prices neither; the decision content is the SWEEP-SYMMETRY law, stated by the source's own comment and load-bearing for stability, not a wall-clock win). ⛔ THE LAW, verbatim (crates/foreplay-drape/src/solver.rs:410-413, byte-verified at pin 2c9d0e028e14f2734a795a65b5b5888eb79ff52f): 'Once through all triangles and once back: a single sweep one way passes errors along like a wave, which feeds on itself and shakes the cloth apart, while there and back again is a symmetric step that only calms.' THE SHAPE (solver.rs:414-443 `weave`): the per-element closure runs over `self.weave.iter()` FORWARD, then `self.bend(h)` rides BETWEEN the halves (the relaxation's actual staging — the mid-step bend pass is the weave's own second phase, not part of this law), then the SAME iteration runs `.rev()` — the REVERSE half over the same list, one solve step. The reverse half is not a second constraint set: same triangles, opposite traversal. WHY IT CANCELS: a one-directional sweep lets element i read an already-visited neighbour's mid-step state — the visited prefix's corrections leak into the suffix's reads with a constant sign along the sweep direction; reversing the traversal flips the leak's sign, and the symmetric sum is bias-free (the classic forward-backward sweep). THE REGIME: iterative position/field relaxations where later elements READ earlier elements' mid-step results (cloth/weave constraints, ordered Gauss-Seidel, SOR-class passes). ANTI-REGIMES: Jacobi-class passes reading only the PREVIOUS step's state (no mid-step leak — the reverse pass is pure double work); a solver whose iteration order already alternates direction per step; shapes converged after one pass (the second sweep cannot pay for itself). THE COST SHAPE: the reverse pass doubles per-step element work — the win is CONVERGENCE-PER-DAMPING (fewer iterations at the same damping, or less damping at the same stability), never wall-clock per pass. DEDUP (greps at landing HEAD, hits READ): kernel_opt `entries_gpu_157` owns the REVERSE-REFIT law — ONE reverse pass over a BVH's nodes, children AFTER parents, boxes refit bottom-up (ThreeRT units.rs; the face 628e landed there rides the SAME scheduling law) — the SHARED WORD is 'reverse pass', the MECHANISM is different: gpu_157's pass exploits a tree-LAYOUT invariant (children stored after parents) to SCHEDULE a refit; THIS rule's pass exploits SWEEP SYMMETRY to cancel a solver's directional bias. Tree-layout scheduling vs solver-sweep symmetry — compose-cite both directions, never merge (a tree refit has no error wave to cancel; a solver sweep has no layout invariant to schedule by). The entries_18 store-forwarding kin is the register-level cousin of the same 'early writes leak into later reads' shape — its lever is a LAYOUT attribute, this rule's lever is the TRAVERSAL ORDER (see the face this batch folds there). FIXTURES ORIGINAL (f629_n2: the wave-amplification arm [one-direction drift grows over iterations, symmetric drift does not], the cancellation arm [reverse traversal flips the leak's sign at first order], the anti-regime arm [Jacobi reads: the reverse pass changes nothing but cost]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/foreplay-drape/src/solver.rs:410-443 (the `weave` fn: the law comment + the forward/bend/reverse staging), MPL-2.0. Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N3 — the drift-band pair-cache invalidation (foreplay-drape solver `look`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn drift_band_pair_cache_refit_hysteresis() -> PerfRule {
    PerfRule {
        rule_id: "drift-band-pair-cache-refit-hysteresis".to_string(),
        name: "a neighbour-pair cache rebuilt every step costs two BVH builds per frame for cloth that barely moved — keep the trees and REFIT them, and recompute from scratch only when the WHOLE cloud's drift leaves its slack band (the mean shift plus any single point's deviation past the band), so a drifting cloud buys refits and a teleported cloud buys one honest rebuild".to_string(),
        category: "caching".to_string(),
        buggy_code: r#"// NAIVE: the neighbour search rebuilds its pair cache (and the two
// bounding-volume trees behind it) EVERY step — even when the cloth
// moved a fraction of a millimetre. Two tree builds per step at N
// triangles is the solver's fixed overhead, paid whether the mesh
// drifted or stood still.
fn look(&mut self) -> Vec<Touch> {
    // rebuild both trees from scratch, every step, no matter what
    let mut corners = Tree::new(self.tris.len(), |t| bounds(tri_corners(t, &self.at), 0.0));
    let mut sides = Tree::new(self.edges.len(), |e| bounds(edge_ends(e, &self.at), 0.0));
    // ... then query them for touching pairs
    self.pairs = query_pairs(&corners, &sides, &self.at);
    // ...
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: keep the PREVIOUS positions; when the cache is warm, measure
// the cloud's drift — the MEAN shift plus whether ANY single point left
// the slack band — and only then rebuild. Inside the band the trees
// REFIT in place (shape preserved); past it (or cold) they are rebuilt.
fn look(&mut self) -> Vec<Touch> {
    let n = self.at.len();
    let slack = 0.35 * self.span; // the band, scaled to the cloth's size
    let warm = self.seen.len() == n;
    // mean shift of the whole cloud since the cache was built
    let all = if warm {
        self.at.iter().zip(&self.seen).map(|(a, b)| *a - *b).sum::<Vec3>() / n as f32
    } else {
        Vec3::ZERO
    };
    // any single point beyond a quarter of the band's square leaves it
    let drifted = !warm
        || self
            .at
            .iter()
            .zip(&self.seen)
            .any(|(a, b)| (*a - *b - all).length_squared() > slack * slack * 0.25);
    if drifted {
        let at = &self.at;
        let tri = |t: u32| bounds(&self.tris[t as usize].map(|i| at[i as usize]), 0.0);
        let side = |e: u32| bounds(&self.edges[e as usize].map(|i| at[i as usize]), 0.0);
        if warm {
            // shape-preserving refit: same leaves, updated boxes
            self.corners.refit(tri);
            self.sides.refit(side);
        } else {
            self.corners = Tree::new(self.tris.len(), tri);
            self.sides = Tree::new(self.edges.len(), side);
        }
        self.seen = self.at.clone();
    }
    self.pairs = query_pairs(&self.corners, &self.sides, &self.at);
    // ...
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither the pair-count axis nor a tree-refit wall on a foreign solver; the decision content is the BAND-KEYED INVALIDATION law). ⛔ THE LAW (crates/foreplay-drape/src/solver.rs:534-589 `look`, byte-verified at the pin, the code-shape law — the source carries no prose comment here, the mechanism IS the comment): the pair cache's invalidation predicate is the WHOLE-CLOUD DRIFT BAND, not per-point movement and not a frame counter. THREE legs, all in-source: (a) THE MEAN TERM — `self.at.iter().zip(&self.seen).map(|(a, b)| *a - *b).sum::<Vec3>() / n as f32` — the cloud's mean shift since the cache was built, subtracted from every point's delta BEFORE the band test so a uniform translate never invalidates (`(*a - *b - all)`); (b) THE BAND TERM — `(*a - *b - all).length_squared() > slack * slack * 0.25` — ANY single point whose post-mean deviation leaves a QUARTER of the band's square (slack = 0.35 · span, the band scaled to the cloth's own size) flips the rebuild bit; (c) THE WARM/REFIT SPLIT — inside the band the taken trees are `refit`-ed IN PLACE ('A tree keeps its shape, for cloth keeps its neighbours', the in-source comment, verbatim) and OUTSIDE (or cold, `self.seen.len() != n`) they are `Tree::new`-ed from scratch; the cache bookkeeping is `self.seen = self.at.clone()` — ONE clone per invalidation, never per step. THE SHAPE-PRESERVING CARRY: `std::mem::take(&mut self.corners)` moves the trees out, refits or rebuilds them against local closures, and moves them back — the warm path never reallocates the tree nodes. WHY NOT PER-POINT: a per-point dirty set would invalidate on ONE vertex twitch while the cloud is otherwise still — the band keys on the CLOUD's coherence, the thing the pair cache's correctness actually needs (the pairs are between ALL points; one outlier's new neighbours can be served by the refit, which updates every box). WHY NOT A FRAME COUNTER: cloth rests — a counter rebuilds a standing cloth every N steps for nothing; the band rebuilds it never, until something actually moves. THE REGIME: broad-phase pair caches over deforming point/triangle clouds whose motion is mostly small and coherent (cloth self-collision, particle neighbours, soft-body contact sets). ANTI-REGIMES: fully teleported populations every step (the band fires every step — the rebuild IS the posture; the hysteresis cannot help); static clouds (the band never fires — correct, and a frame counter would still be rebuilding); consumers needing EXACT pair identity across steps (the refit changes tree SHAPE, not pair correctness — but a consumer keying pairs by tree-node identity would break; the source re-derives pairs fresh every step from the trees, the cache is the TREES not the pair list). THE MEAN-SUBTRACT CARRY: the mean-shift subtraction is the load-bearing half of the band test — a whole-cloud translate (the camera moves, the cloth rides) leaves the RELATIVE shape untouched and must not invalidate; the deviation is measured AGAINST the mean, never raw. DEDUP (greps at landing HEAD, hits READ): the corpus's invalidation family owns EVENT-keyed and EPOCH-keyed invalidation (kernel_opt gpu_07's generation counters, entries_127's config-shadow epochs) — THIS rule keys invalidation on a MEASURED DRIFT BAND of the cached data itself (a continuous geometric predicate, not an event or an epoch); `entries_gpu_157`'s refit-slack rule keys refit-vs-rebuild on a COST slack over a tree's ray proxy — cousin shape (measured admission with hysteresis), different measurement (ray-cost proxy vs cloud-drift band), compose-cite both directions. FIXTURES ORIGINAL (f629_n3: the band-holds arm [a coherent small drift keeps the cache, seen advances], the mean-translate arm [a uniform translate invalidates nothing], the outlier-fires arm [one point past the band rebuilds + refits], the cold arm [empty seen = rebuild from scratch]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/foreplay-drape/src/solver.rs:534-589 (the `look` fn: the band predicate + the refit/rebuild split + the seen bookkeeping), MPL-2.0. Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N4 — the triangle-inequality broadphase early-out (`genny-v5` `wiggy_xpbd`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn triangle_inequality_broadphase_early_out() -> PerfRule {
    PerfRule {
        rule_id: "triangle-inequality-broadphase-early-out".to_string(),
        name: "a self-collision broadphase sorts and pairs every step even when no body can possibly touch — the triangle inequality prices the skip: every non-excluded pair starts at least 2.25 contact-radii apart by construction, so when the frame's maximum displacement is under 0.35 of the radius the sort and pair generation are provably dead work and are skipped whole".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE: the self-collision pass runs its SAP sort + pair generation
// EVERY frame — the sort is O(n log n) and the pair scan O(n·k) — even
// when every vertex moved less than a fraction of the contact radius,
// so no new contact is geometrically possible and the whole pass
// recomputes pairs that cannot exist.
fn detect_self_contacts(&mut self) {
    // sort by axis + sweep + generate candidate pairs — every frame,
    // regardless of whether anything could have come close
    self.contacts = self.detect_self_contacts_sap();
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the triangle inequality prices the skip. Every non-excluded
// pair of vertices starts at least 2.25 * r apart (the build guarantees
// it — r = contact_radius). If the frame's maximum displacement is
// under 0.35 * r, the closed distance can shrink by at most 2 * 0.35r
// = 0.7r, and 2.25r - 0.7r = 1.55r > 2r (two radii) — no pair can
// come within contact range. The sort + pair scan are SKIPPED WHOLE.
fn detect_self_contacts(&mut self, max_disp_sq: f32, thresh_sq: f32) {
    // the skip is priced by the triangle inequality, not by a frame count
    let safe_r = self.contact_radius * 0.35;
    if max_disp_sq > safe_r * safe_r {
        self.contacts = self.detect_self_contacts_sap();
    } else {
        self.contacts.clear();
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a contact-count axis nor an n-log-n sort wall on a foreign XPBD body; the decision content is the LAYERED PRICED-SKIP gate — the shape, with the constants carried as the source's own calibration, never re-derived by us). ⛔ THE LAW (crates/genny-v5/src/wiggy_xpbd.rs:1324-1335, byte-verified at the pin): the source's own comment IS the gate, verbatim: 'Triangle-inequality SAP early-out: every non-excluded pair starts >= 2.25*r apart, so skip `sort_sap` + self-collision pairs when `max_disp < 0.35 * r` or there are no active movers.' THE SHAPE IS THREE LAYERED GATES (the inference-check discipline — callers and constants traced, the contract stated as the source makes it): (1) THE CALL-SITE FRAME GATE — `has_active_movers && max_disp_sq > (contact_radius * 0.35).powi(2)` runs the SAP pass, else `self.contacts.clear()`; `has_active_movers` is a FOUR-SIGNAL census (max_vel_sq, max_target_speed_sq, total_acc, ext_imp — any one past thresh_sq arms the pass); (2) THE PASS'S OWN MOVED CENSUS — inside `detect_self_contacts_sap` a second gate flags each vertex moved from REST past `contact_radius * 0.125` and returns early when `moved_count == 0` (rest-relative, cheaper census inside the pass); (3) THE REGISTER DISTANCE — pairs register at `min_dist = contact_radius * 2.0` in the SAP sweep, against the build-time rest-overlap exclusion at `contact_radius * 2.25` (line 589: pairs closer than 2.25r at rest are excluded from self-collision). THE CONSTANT DISCLOSURE (honest): the comment's derivation premise (2.25r start, 0.35r per-vertex displacement, triangle-inequality closure cap) is the source's OWN CALIBRATION — a naive closure reading (2.25r − 2·0.35r = 1.55r against the 2r register) does not alone forbid registration, so the 0.35 constant is carried as the source-calibrated frame gate riding its internal 0.125r rest census and its own pair predicate, NEVER re-derived or re-typed by us; the transferable law is the SHAPE — a measured per-frame displacement bound gates an O(n log n + n·k) pass, the skip arm CLEARS the contact set (never serves stale), and the constants ride the source's contact model (re-derive against YOUR model before adopting the numbers). THE REGIME: broad-phase self-collision/pair passes over XPBD-class meshes with a rest-pose reference (the moved census needs it) and a build-time minimum-separation constant. ANTI-REGIMES: no rest-pose reference (the 0.125r census has no premise); no minimum-separation build guarantee (the comment's premise is empty — the gate would be guessing); consumers serving STALE pairs from the skip (the cleared-else is the law). THE COST SHAPE: the skipped pass is sort + scan → the skip arm is O(n) for the displacement census; the win concentrates at rest and slow-motion frames (most frames in an interactive sim). DEDUP (greps at landing HEAD, hits READ): zero owners — the incidental hits are clippy's manual_range_contains proposers and unrelated SAP prose; the corpus's broad-phase surface is EMPTY (kernel_opt gpu_31/gpu_40's hits are grid-partition dispatch prose, different axes); the early-exit family (entries_06 bounded-batch, entries_72 pool) prices skips by QUEUE state, never by a geometric displacement bound over the WORK ITSELF. The distance-squared axis (distance_sq_no_sqrt, entries_05) is the meter this rule's census reads — compose-cite, distinct. FIXTURES ORIGINAL (f629_n4: the gated-run arm [movers + disp past 0.35r runs the pass], the disp-skip arm [disp under the bound skips even with movers], the no-movers arm [all four signals quiet → skip even at disp], the clear arm [the skip arm EMPTIES the contact set, never serves stale], the rest-census arm [0.125r rest-relative moved census gates inside the pass]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/genny-v5/src/wiggy_xpbd.rs:1324-1335 (the call-site gate + the in-source derivation comment + the four-signal mover census) + :1928-1945 (the pass's own 0.125r moved census + early return) + :589 (the 2.25r build-time rest-overlap exclusion), MPL-2.0. Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N7 — the DVec3-interior / f32-boundary projection (foreplay-drape near.rs).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn dvec3_interior_f32_boundary_projection() -> PerfRule {
    PerfRule {
        rule_id: "dvec3-interior-f32-boundary-projection".to_string(),
        name: "a closest-point direction computed wholly in f32 drifts across a gap a hundredth of a millimetre wide — widen the INTERIOR arithmetic to f64 where the direction must hold to the end of a whole triangle, and project back to f32 only at the boundary where the result is consumed, so the precision is bought exactly where the drift matters and never stored wider than the wire".to_string(),
        category: "arithmetic".to_string(),
        buggy_code: r#"// NAIVE: the closest-point-on-triangle weights and the offset direction
// are computed end-to-end in f32 — the barycentric weights subtract
// nearly-equal vectors, the normalization divides a tiny numerator by a
// tiny denominator, and across a contact gap of ~0.01 mm the direction
// vector's error is a visible fraction of the gap itself.
fn on_triangle_f32(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    let w = weights_f32(p, a, b, c); // f32 barycentric weights
    let q = a * w.x + b * w.y + c * w.z;
    (w, (p - q).normalize_or_zero()) // f32 subtract + normalize: drifts
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: widen at the ENTRY, compute in f64, project back at the EXIT.
// The interior arithmetic (weights, the closest point, the direction)
// runs in double precision — across a hundredth-of-a-millimetre gap the
// direction must hold for a whole triangle — and the RESULT is projected
// back to f32 at the boundary where the consumer reads it. Nothing wider
// than f32 is ever stored or returned: the precision is bought inside
// the fn and paid for exactly once.
fn on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, Vec3) {
    let [p, a, b, c] = [p, a, b, c].map(Vec3::as_dvec3); // widen at entry
    let w = weights(p, a, b, c); // f64 interior: weights + closest point
    (
        w.as_vec3(), // project weights back at the boundary
        (p - (a * w.x + b * w.y + c * w.z)).as_vec3(), // direction, f64 → f32
    )
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a direction-drift axis nor a f64-interior wall on a foreign geometry kernel; the decision content is the PRECISION-DOMAIN law: widen the interior, project at the boundary, never store wider). ⛔ THE LAW (crates/foreplay-drape/src/near.rs:5-16, byte-verified at the pin): the module doc states the domain contract verbatim: 'The closest points are worked out in double precision: across a gap of a hundredth of a millimetre the direction must hold for a whole triangle.' THE SHAPE (near.rs:14-20 `on_triangle`): `let [p, a, b, c] = [p, a, b, c].map(Vec3::as_dvec3)` — the widen at ENTRY; the weights + the closest point + the direction all compute in DVec3 (f64); `(w.as_vec3(), (...).as_vec3())` — BOTH results project back to f32 at the RETURN. Nothing f64 ever escapes the fn: the storage wire stays f32, the precision is a LOCAL computation domain. WHY INTERIOR-ONLY: the f32 error that matters is the SUBTRACTION of nearly-equal positions (p − closest-point) and the NORMALIZATION of the tiny remainder — both are interior steps whose relative error explodes as the gap shrinks; the f64 interior makes the direction hold across a 0.01 mm gap for the whole triangle span, and the f32 boundary projection's rounding is one ulp of the RESULT, not an accumulation of the whole pipeline. WHY BOUNDARY-PROJECTION: the consumers (contact solve, friction) read f32 wires; storing f64 everywhere doubles the cache footprint of the whole solver state for precision only two fns need. THE REGIME: closest-point/direction/ray-hit kernels over SMALL gaps (contact offsets, epsilon-scale geometry) whose inputs and outputs are f32 wires but whose interior subtractions are cancellation-prone. ANTI-REGIMES: whole-pipeline f64 storage (the precision is bought where it is not needed and the wire doubles); f32 end-to-end with a normalization epsilon band (the drift is hidden, not removed — the direction still biases at the smallest gaps); integer/fixed-point domains (different law entirely). THE MIXED-ARITHMETIC CARRY: the f32→f64 widen is EXACT (as_dvec3 is lossless); the f64→f32 projection rounds ONCE per component at the exit — the error budget is one rounding, never a chain. DEDUP (greps at landing HEAD, hits READ): the corpus's precision family owns WIDENING-for-accuracy in REDUCTIONS (entries_gpu_96/100/171 widen accumulators against cancellation in long sums; the Issue-940 fold-order law pins reduction ORDER) — THIS rule widens a GEOMETRY KERNEL's interior against CANCELLATION IN A DIRECTION VECTOR across a measured gap, and — the distinguishing half — PROJECTS BACK to the narrow wire at the boundary (the reduction rules keep the wide accumulator to the final store; here the wide type is a LOCAL computation domain that never reaches storage). kernel_opt's exact-accumulation-via-operand-mantissa-bound (entries_88 / Batch 418) bounds mantissas so ANY reduction order is exact — a different mechanism (operand bounding vs local domain widening), compose-cite. FIXTURES ORIGINAL (f629_n7: the gap-holds arm [at a 0.01 mm gap the f64-interior direction matches an f64 oracle to <1e-6, the f32 end-to-end direction misses visibly], the boundary arm [the returned types are f32 — the wire never widens], the exact-widen arm [as_dvec3 of an f32 input reads back bit-exact], the cancellation arm [a near-degenerate triangle where the f32 weights drift, the f64 weights hold]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/foreplay-drape/src/near.rs:5-20 (the module doc's domain contract + the `on_triangle` widen/compute/project shape), MPL-2.0. Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
