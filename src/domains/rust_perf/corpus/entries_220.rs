//! Entries slice — Batch 629 (2026-12-29): the xirtus wave-2 POOL tranche 1 —
//! the genny physics/solver family (`rust_perf` half) (Plan 635 T6 pool clause /
//! Research 639 wave-2 addendum the controlling record — gate session
//! `0ffc63e0` r2 AGREE; ledger `.issues/314` §"Wave-2 pool + faces"). Lease:
//! plan 635 line 36, zed-d6e9c056@4090 epoch 1798497513, folded at landing.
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
//! Dedup greps at landing HEAD (`rust_perf` 796 + `kernel_opt` 1303, hits
//! READ, re-grepped at r1 with symmetric-Gauss-Seidel / Verlet / skin /
//! neighbour-list vocabulary — zero additional owners): reverse-pass /
//! sweep-direction = `entries_gpu_157` owns TREE-refit reverse scheduling
//! (children-after-parents over a BVH) — a different mechanism (layout
//! scheduling vs solver-sweep symmetry), compose-cite in-rule; drift-band /
//! pair-cache invalidation = zero owners (the incidental hits are unrelated
//! senses: LPT partitioning `entries_gpu_15`, cache-line batching);
//! broadphase displacement early-out = zero owners (the incidental hits are
//! range-contains clippy proposers + unrelated SAP prose); `DVec3` /
//! double-precision interior = zero owners (the incidental hits are
//! precision-WIDENING reduction rules — `entries_gpu_96/100/171` widen
//! accumulators, none project an f32-boundary CONTRACT back); subwave /
//! vertex-disjoint ordering = `entries_18` owns the store-forwarding axis at
//! LAYOUT level (the face). Fixture preflight:
//! `corpus/fixtures/b629_perf_fixtures.rs`, debug AND -O, zero warnings.
//! r1 REVISE (verdict session `2605fb63`): HISTORY.md's conflict-marker
//! corruption repaired (the file rebuilt from `5c4641a88` + this batch's
//! single section); N4's law re-anchored on the PASS's rest census (the
//! triangle-inequality reconciliation 2.25r − 2·0.125r = 2.0r = the strict
//! registration distance is the SOUND half — the 0.35r call-site gate is a
//! target-tracking heuristic with a clear-on-skip hazard, disclosed); N3's
//! `fixed_code` re-shaped to the source's skin-inflated Verlet neighbour list
//! (candidates cached at `reach = see + slack`, consumed every step,
//! re-searched only on drift — the first draft re-queried stale trees with
//! no skin); N2's `fixed_code` rewritten over iterators (the first draft did
//! not type-check and allocated per step) with the equal-work fixture control
//! (two forward passes vs forward+reverse).

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        reverse_pass_symmetric_relaxation(),
        skin_inflated_neighbour_list_drift_band_recompute(),
        rest_census_broadphase_early_out_triangle_inequality(),
        dvec3_interior_f32_boundary_projection(),
    ]
}

/// N2 — the reverse-pass symmetric relaxation (foreplay-drape solver `weave`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn reverse_pass_symmetric_relaxation() -> PerfRule {
    PerfRule {
        rule_id: "reverse-pass-symmetric-relaxation".to_string(),
        name: "the source's stability law: an iterative relaxation swept in ONE direction propagates error ahead of the sweep like a wave that feeds on itself — run the same pass once FORWARD and once REVERSED over the element list (symmetric Gauss-Seidel) so each half's directional drift is cancelled by the return sweep, and the relaxation becomes a symmetric step that only calms".to_string(),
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
        let (a, b) = (*a, *b);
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
// CALMS, never walks. The half-pass takes an ITERATOR over links so the
// reversed call is `links.iter().rev()` — ONE closure, both traversals,
// zero allocation. The damping knob stays a damping knob.
fn relax_pass_symmetric(at: &mut [Vec3], links: &[(usize, usize, f32)]) {
    fn half<'a>(
        order: impl Iterator<Item = &'a (usize, usize, f32)>,
        at: &mut [Vec3],
    ) {
        for (a, b, rest) in order {
            let (a, b) = (*a, *b);
            let d = at[b] - at[a];
            let corr = d * (1.0 - rest / d.length().max(1e-9)) * 0.5;
            at[a] += corr;
            at[b] -= corr;
        }
    }
    half(links.iter(), at); // forward
    half(links.iter().rev(), at); // the reverse sweep, ZERO allocation
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (solver-convergence behaviour the validator prices neither; the decision content is the SWEEP-SYMMETRY law — the symmetric Gauss-Seidel / SGS forward-backward sweep — stated by the source's own comment and load-bearing for stability, not a wall-clock win). ⛔ THE LAW, verbatim (crates/foreplay-drape/src/solver.rs:410-413, byte-verified at pin 2c9d0e028e14f2734a795a65b5b5888eb79ff52f): 'Once through all triangles and once back: a single sweep one way passes errors along like a wave, which feeds on itself and shakes the cloth apart, while there and back again is a symmetric step that only calms.' THE SHAPE (solver.rs:414-443 `weave`): the per-element closure runs over `self.weave.iter()` FORWARD, then `self.bend(h)` rides BETWEEN the halves (the relaxation's actual staging — the mid-step bend pass is the weave's own second phase, not part of this law), then the SAME iteration runs `.rev()` — the REVERSE half over the same list, one solve step. The reverse half is not a second constraint set: same triangles, opposite traversal. WHY IT CANCELS: a one-directional sweep lets element i read an already-visited neighbour's mid-step state — the visited prefix's corrections leak into the suffix's reads with a constant sign along the sweep direction; reversing the traversal flips the leak's sign, and the symmetric sum is bias-free (the classic forward-backward sweep, SGS). THE REGIME: iterative position/field relaxations where later elements READ earlier elements' mid-step results (cloth/weave constraints, ordered Gauss-Seidel, SOR-class passes). ANTI-REGIMES: Jacobi-class passes reading only the PREVIOUS step's state (no mid-step leak — the reverse pass is pure double work); a solver whose iteration order already alternates direction per step; shapes converged after one pass (the second sweep cannot pay for itself). THE EVIDENCE POSTURE (the r2 verdict's honest reframe): the SOURCE'S law is a STABILITY law — the error wave 'feeds on itself and shakes the cloth apart' in the DYNAMIC sim; a static positional-chain fixture has no momentum for a wave to feed on, so OUR fixture does not show the symmetry win at equal work (it measures a near-tie: 283 vs 284 steps to target vs the two-forward control — the whole gain over one pass is twice the work) — the stability claim is STATED BY THE SOURCE, not shown by our fixture; what the fixture DOES pin is the honest shape: the symmetric step never loses at equal work, the sign-flip arm proves the directional leak is real and order-flipped, and the Jacobi arm proves the anti-regime. DEDUP (greps at landing HEAD + the r1 re-grep with symmetric-Gauss-Seidel/SGS vocabulary, hits READ): kernel_opt `entries_gpu_157` owns the REVERSE-REFIT law — ONE reverse pass over a BVH's nodes, children AFTER parents, boxes refit bottom-up (ThreeRT units.rs; the face 628e landed there rides the SAME scheduling law) — the SHARED WORD is 'reverse pass', the MECHANISM is different: gpu_157's pass exploits a tree-LAYOUT invariant (children stored after parents) to SCHEDULE a refit; THIS rule's pass exploits SWEEP SYMMETRY to cancel a solver's directional bias. Tree-layout scheduling vs solver-sweep symmetry — compose-cite both directions, never merge (a tree refit has no error wave to cancel; a solver sweep has no layout invariant to schedule by). The entries_18 store-forwarding kin is the register-level cousin of the same 'early writes leak into later reads' shape — its lever is a LAYOUT attribute, this rule's lever is the TRAVERSAL ORDER (see the face this batch folds there). FIXTURES ORIGINAL (f629_n2: the EQUAL-WORK arm [one forward pass vs two forward passes vs forward+reverse per step — the honest read is a near-TIE at equal work on the static chain (283 vs 284 steps; the assertion pins never-lose, the stability win is the source's own), the sign-flip arm [the mid-step read order matters and the leak's sign flips with the traversal — asserted], the Jacobi anti-regime arm [snapshot reads: the reverse pass changes nothing but cost]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/foreplay-drape/src/solver.rs:410-443 (the `weave` fn: the law comment + the forward/bend/reverse staging), MPL-2.0. Batch 629 r1 REVISE (verdict 2605fb63: the first draft's reversed traversal collected into a Vec per step — did not type-check and allocated; rewritten over the index-reversed slice, zero allocation; the fixture re-registered at equal work). Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N3 — the skin-inflated neighbour list (foreplay-drape solver `look`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn skin_inflated_neighbour_list_drift_band_recompute() -> PerfRule {
    PerfRule {
        rule_id: "skin-inflated-neighbour-list-drift-band-recompute".to_string(),
        name: "a neighbour-pair search that rebuilds its candidate list every step pays two broad-phase traversals per frame for cloth that barely moved — cache the candidate pairs at a SKIN-INFLATED reach (Verlet-list shape: query radius = contact reach + the drift skin), consume the cached candidates every step without re-searching, and re-run the search only when the cloud's drift leaves its slack band (the mean shift absorbed + any single point past half the skin), refitting the trees in place on the warm path".to_string(),
        category: "caching".to_string(),
        buggy_code: r#"// NAIVE: the neighbour search rebuilds its candidate pair lists (and
// the two bounding-volume trees behind them) EVERY step — two tree
// traversals per frame at N triangles, paid whether the mesh drifted
// or stood still — and the consumer queries at the bare contact reach
// with no skin, so any drift between build and read misses pairs.
fn look(&mut self) -> Vec<Touch> {
    // rebuild both trees + the pair lists from scratch, every step
    let mut corners = Tree::new(self.tris.len(), |t| bounds(tri_corners(t, &self.at), 0.0));
    let mut sides = Tree::new(self.edges.len(), |e| bounds(edge_ends(e, &self.at), 0.0));
    self.faces_near = query_pairs(&corners, &self.at, SEE * self.span);
    self.sides_near = query_pairs(&sides, &self.at, SEE * self.span);
    // ... then resolve every candidate into touches, every step
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the Verlet-list shape. The candidate pairs are cached at a
// SKIN-INFLATED reach (query radius = the contact reach + the drift
// skin), consumed every step WITHOUT re-searching, and the search
// re-runs only when the cloud's drift leaves its slack band: the MEAN
// shift is absorbed from every point's delta (a uniform translate never
// invalidates), and any single point past half the skin's square flips
// the recompute. On the warm path the taken trees are REFIT in place
// (shape preserved); only a cold cache rebuilds from scratch.
fn look(&mut self) -> Vec<Touch> {
    let n = self.at.len();
    let see = SEE * self.span; // the contact reach
    let slack = 0.35 * self.span; // the drift skin, scaled to the cloth
    let warm = self.seen.len() == n;
    let all = if warm {
        self.at.iter().zip(&self.seen).map(|(a, b)| *a - *b).sum::<Vec3>() / n as f32
    } else {
        Vec3::ZERO
    };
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
            self.corners.refit(tri); // shape-preserving refit on the warm path
            self.sides.refit(side);
        } else {
            self.corners = Tree::new(self.tris.len(), tri);
            self.sides = Tree::new(self.edges.len(), side);
        }
        // re-search ONCE, at the SKIN-INFLATED reach — the cached lists
        // stay valid until the drift exceeds the skin
        let reach = see + slack;
        self.faces_near = query_pairs(&self.corners, at, reach);
        self.sides_near = query_pairs(&self.sides, at, reach);
        self.seen = self.at.clone();
    }
    // the cached candidate lists resolve into touches EVERY step —
    // no search, no tree traversal, the skin absorbs the drift
    resolve_touches(&self.faces_near, &self.sides_near, &self.at, see)
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a pair-count axis nor a tree-refit wall on a foreign solver; the decision content is the SKIN-INFLATED CANDIDATE-CACHE law). ⛔ THE LAW (crates/foreplay-drape/src/solver.rs:534-589 `look`, byte-verified at the pin): what gets cached is the CANDIDATE PAIR LISTS (`faces_near`/`sides_near`, the struct fields at :131-132) — a VERLET NEIGHBOUR LIST WITH SKIN: the search runs at `reach = see + slack` (the inflated radius, see = the contact reach, slack = the drift skin, :551 'let reach = see + slack'), the cached candidates are CONSUMED every step (the resolution loops at :596-607 read the lists OUTSIDE the drift gate), and the search re-runs ONLY when the drift leaves its band. THREE legs, all in-source: (a) THE MEAN TERM — the cloud's mean shift since the cache was built, subtracted from every point's delta BEFORE the band test (`(*a - *b - all)`) so a uniform translate never invalidates; (b) THE BAND TERM — `(*a - *b - all).length_squared() > slack * slack * 0.25` — ANY single point whose post-mean deviation leaves a QUARTER of the skin's square (half the skin, linear) flips the recompute — the classic skin rule: rebuild once any point has moved half the skin, so a pair is never missed while it stays inside the cached radius; (c) THE WARM/REFIT SPLIT — inside the band nothing re-runs; on a BAND EXIT the taken trees are `refit`-ed IN PLACE ('A tree keeps its shape, for cloth keeps its neighbours', the in-source comment, verbatim) and only a COLD cache (`self.seen.len() != n`) builds from scratch; the cache bookkeeping is `self.seen = self.at.clone()` — ONE clone per invalidation, never per step. THE SKIN-MARGIN SOUNDNESS CONDITION (the transferable contract): a cached pair list is sound while every point has moved less than half the skin since the search ran — the mean absorption handles coherent translation, the half-skin census handles divergence; re-searching at reach + skin guarantees every TRUE contact pair is still inside the cached candidate set (contacts may register at up to the skin's width early — a harmless superset, resolved by the per-pair distance test). WHY NOT PER-POINT: a per-point dirty set invalidates on ONE vertex twitch while the cloud is otherwise still; the band keys on the CLOUD's coherence. WHY NOT A FRAME COUNTER: cloth rests — a counter re-searches a standing cloth every N steps for nothing. THE REGIME: broad-phase candidate caches over deforming point/triangle clouds whose motion is mostly small and coherent (cloth self-collision, particle neighbours, soft-body contact sets). ANTI-REGIMES: fully teleported populations every step (the band fires every step — the re-search IS the posture); static clouds (the band never fires — correct); consumers needing EXACT pair identity across steps (the refit changes tree SHAPE, not pair correctness; a consumer keying candidates by tree-node identity would break). THE MEAN-SUBTRACT CARRY: the mean-shift subtraction is the load-bearing half of the band test — a whole-cloud translate (the camera moves, the cloth rides) leaves the RELATIVE shape untouched and must not invalidate. DEDUP (greps at landing HEAD, hits READ + the r1 re-grep with Verlet/skin/neighbour-list vocabulary — zero hits corpus-wide): the corpus's invalidation family owns EVENT-keyed and EPOCH-keyed invalidation (kernel_opt gpu_07's generation counters, entries_127's config-shadow epochs) — THIS rule keys invalidation on a MEASURED DRIFT BAND of the cached data itself (a continuous geometric predicate, not an event or an epoch); `entries_gpu_157`'s refit-slack rule keys refit-vs-rebuild on a COST slack over a tree's ray proxy — cousin shape (measured admission with hysteresis), different measurement (ray-cost proxy vs cloud-drift band), compose-cite both directions. FIXTURES ORIGINAL (f629_n3: the band-holds arm [a coherent small drift keeps the cache — no re-search, no refit], the mean-translate arm [a uniform translate invalidates nothing], the outlier-fires arm [one point past half the skin re-searches + refits warm], the cold arm [empty seen = rebuild from scratch], the skin-superset arm [the inflated reach captures a pair the bare reach would miss — the soundness condition]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/foreplay-drape/src/solver.rs:534-589 (the `look` fn: the skin-inflated search, the drift-band gate, the refit/rebuild split, the cached-list consumption :596-607) + :131-132 (the cached list fields), MPL-2.0. Batch 629 r1 REVISE (verdict 2605fb63: the first draft re-queried stale trees every step with no skin — the fixed shape now matches the source's cached-candidates-at-inflated-reach law; renamed with Verlet/skin vocabulary for the future dedup). Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N4 — the rest-census broadphase early-out (`genny-v5` `wiggy_xpbd`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn rest_census_broadphase_early_out_triangle_inequality() -> PerfRule {
    PerfRule {
        rule_id: "rest-census-broadphase-early-out-triangle-inequality".to_string(),
        name: "a self-collision broadphase sorts and pairs every step even when the mesh is standing still — the pass's own rest census prices the skip: a vertex counts as moved only past 0.125 of the contact radius FROM REST, every non-excluded pair starts at least 2.25 radii apart at rest, so zero moved vertices means every current pair sits at 2.25r − 2·0.125r = 2.0r or wider by the triangle inequality — exactly the strict registration distance — and the sort plus pair generation are provably dead work, returned early".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE: the self-collision pass runs its SAP sort + pair generation
// EVERY frame — the sort is O(n log n) and the pair scan O(n*k) — even
// when every vertex sits at its rest pose (nothing has moved from rest
// past the census threshold), so no pair is anywhere near registration
// range and the whole pass recomputes pairs that cannot exist.
fn detect_self_contacts(&mut self) {
    // sort by axis + sweep + generate candidate pairs — every frame,
    // regardless of whether anything has moved from rest at all
    self.contacts = self.detect_self_contacts_sap();
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the pass's own rest census + the triangle inequality price
// the skip. INSIDE the pass: a vertex counts as moved only when its
// distance FROM REST exceeds 0.125 * r (r = contact_radius); if NO
// vertex moved that far, every pair's current separation is at least
// (2.25r - 2 * 0.125r) = 2.0r by the triangle inequality — exactly the
// registration distance min_dist = 2r (pairs register on a STRICT d <
// min_dist comparison) — so the sort + pair scan are provably dead
// work and return early. The call-site frame gate (see the disclosure)
// rides BESIDE it as a temporal-coherence heuristic.
fn detect_self_contacts_sap(&mut self) {
    self.contacts.clear();
    let n = self.vertex_count;
    if n < 4 {
        return;
    }
    let move_thresh = self.contact_radius * 0.125;
    let move_thresh_sq = move_thresh * move_thresh;
    let mut moved_count = 0_usize;
    for i in 0..n {
        let m = (self.pos[i] - self.rest_pos[i]).length_squared() > move_thresh_sq;
        self.sap_moved[i] = m as u8;
        moved_count += m as usize;
    }
    if moved_count == 0 {
        return; // every pair >= 2.25r - 2*0.125r = 2.0r = min_dist: dead work
    }
    // ... the SAP sort + sweep + pair scan (pairs register at d < 2r)
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a contact-count axis nor an n-log-n sort wall on a foreign XPBD body; the decision content is the REST-CENSUS-priced skip, with the constants carried as the source's calibration and the reconciliation stated). ⛔ THE LAW (crates/genny-v5/src/wiggy_xpbd.rs:1928-1945, byte-verified at the pin): the pass's own census makes a vertex count as moved ONLY when `(pos - rest_pos).length_squared() > (contact_radius * 0.125)^2` — a REST-relative displacement, cheaper than a per-pair check and sound by the triangle inequality: non-excluded pairs start at least 2.25r apart at rest (the build-time rest-overlap exclusion, wiggy_xpbd.rs:589 — pairs closer than 2.25r at rest are excluded from self-collision), so with zero vertices past the 0.125r census the CURRENT separation of every pair is at least 2.25r − 2·0.125r = 2.0r; pairs register only on a STRICT `d < min_dist` comparison at `min_dist = contact_radius * 2.0` (the sweep's own constant) — the bound lands EXACTLY on the registration distance, so the early return is provably sound right up to the boundary. THE CALL-SITE GATE IS A DIFFERENT BEAST (disclosed per the inference-check discipline — this rule's first draft attributed it to the triangle inequality and was WRONG): the frame gate `has_active_movers && max_disp_sq > (contact_radius * 0.35)^2` (wiggy_xpbd.rs:1324-1335, the source comment names it 'Triangle-inequality SAP early-out' but the arithmetic premise does NOT reconcile by naive closure — 2.25r − 2·0.35r = 1.55r < the 2r register) is a TEMPORAL-COHERENCE HEURISTIC: `max_disp_sq` is `(p - t).length_squared()` — the vertex's distance from its TARGET this frame (tracking error, wiggy_xpbd.rs:1197), not displacement from rest and not displacement since the last pass; its skip arm CLEARS the contacts, so a resting contact under slow tracking error is DROPPED until the gate re-arms — a stale-contact hazard the consumer accepts (their contact solve re-forms contacts from the impulse fields). The transferable law is the REST CENSUS half: a measured rest-relative displacement bound + the build-time minimum-separation premise + the strict-registration constant close to an EXACT triangle-inequality proof; the 0.35r target-tracking gate is recorded as the heuristic cousin with its hazard named, never re-derived. THE LAYERED SHAPE (all three gates in-rule): call-site frame gate (heuristic, clear-on-skip) → the pass's rest census (provable, 0.125r) → the sweep's registration distance (2r strict). THE REGIME: broad-phase self-collision/pair passes over XPBD-class meshes with a rest-pose reference (the census needs it) and a build-time minimum-separation constant. ANTI-REGIMES: no rest-pose reference (the census has no premise); no minimum-separation build guarantee (the 2.25r premise is empty); consumers that cannot tolerate the heuristic arm's clear-on-skip (they must run the pass unconditionally or re-form contacts themselves). THE COST SHAPE: the skipped pass is sort + scan → the skip arm is O(n) for the census; the win concentrates at rest and slow-motion frames. DEDUP (greps at landing HEAD, hits READ + the r1 re-grep with Verlet/skin vocabulary): zero owners — the corpus's broad-phase surface is EMPTY; the early-exit family (entries_06 bounded-batch, entries_72 pool) prices skips by QUEUE state, never by a displacement bound over the WORK ITSELF. FIXTURES ORIGINAL (f629_n4: the zero-moved arm [rest census zero → provable skip, the 2.25r−2·0.125r = 2r bound asserted numerically], the moved arm [a vertex past 0.125r runs the pass], the frame-gate arm [the heuristic rides beside — arms on tracking error, clears on skip], the clear arm [both skip paths clear, never serve stale]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/genny-v5/src/wiggy_xpbd.rs:1928-1945 (the rest census + the strict registration premise) + :589 (the 2.25r build-time rest-overlap exclusion) + :1197 (the max_disp tracking-error definition the heuristic gate reads) + :1324-1335 (the call-site frame gate), MPL-2.0. Batch 629 r1 REVISE (verdict 2605fb63: the 0.35r gate was misattributed to the triangle inequality — the rest census is the sound half, the heuristic named with its hazard). Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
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
fn on_triangle_f32(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let w = weights_f32(p, a, b, c); // f32 barycentric weights
    let q = a * w[0] + b * w[1] + c * w[2];
    let d = p - q;
    let l = d.length();
    if l > 0.0 {
        d / l // f32 subtract + normalize: drifts at the smallest gaps
    } else {
        Vec3::ZERO
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: widen at the ENTRY, compute in f64, project back at the EXIT.
// The interior arithmetic (weights, the closest point, the direction)
// runs in double precision — across a hundredth-of-a-millimetre gap the
// direction must hold for a whole triangle — and the RESULT is projected
// back to f32 at the boundary where the consumer reads it. Nothing wider
// than f32 is ever stored or returned: the precision is bought inside
// the fn and paid for exactly once. The return quantity is the SAME as
// the naive arm's: the normalized unit direction, f32.
fn on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let [p, a, b, c] = [p, a, b, c].map(Vec3::as_dvec3); // widen at entry
    let w = weights(p, a, b, c); // f64 interior: weights + closest point
    let q = a * w.x + b * w.y + c * w.z;
    // normalize_or_zero: a point ON the face (zero gap) returns zero, never NaN
    (p - q).normalize_or_zero().as_vec3() // projected once at the boundary
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a direction-drift axis nor a f64-interior wall on a foreign geometry kernel; the decision content is the PRECISION-DOMAIN law: widen the interior, project at the boundary, never store wider). ⛔ THE LAW (crates/foreplay-drape/src/near.rs:5-20, byte-verified at the pin): the module doc states the domain contract verbatim (:5-11): 'The closest points are worked out in double precision: across a gap of a hundredth of a millimetre the direction must hold for a whole triangle.' THE SHAPE (near.rs:14-20 `on_triangle`): `let [p, a, b, c] = [p, a, b, c].map(Vec3::as_dvec3)` — the widen at ENTRY; the weights + the closest point + the direction all compute in DVec3 (f64); the result projects back to f32 at the RETURN. Nothing f64 ever escapes the fn: the storage wire stays f32, the precision is a LOCAL computation domain. WHY INTERIOR-ONLY: the f32 error that matters is the SUBTRACTION of nearly-equal positions (p − closest-point) and the NORMALIZATION of the tiny remainder — both are interior steps whose relative error explodes as the gap shrinks; the f64 interior makes the direction hold across a 0.01 mm gap for the whole triangle span, and the f32 boundary projection's rounding is one ulp of the RESULT, not an accumulation of the whole pipeline. WHY BOUNDARY-PROJECTION: the consumers (contact solve, friction) read f32 wires; storing f64 everywhere doubles the cache footprint of the whole solver state for precision only two fns need. THE ANTI-REGIME THE NUMERICS FAMILY NAMES: batched SIMD kernels where f64 HALVES the lane count — a GEMM or a reduction over wide rows pays 2× the register pressure and loses half the throughput; the widen-interior law is for SMALL geometry kernels (a handful of lanes per call, the cost dominated by correctness at epsilon gaps), never for batched numeric throughput paths (those own the separate widening-for-accuracy rules). THE MIXED-ARITHMETIC CARRY: the f32→f64 widen is EXACT (as_dvec3 is lossless); the f64→f32 projection rounds ONCE per component at the exit — the error budget is one rounding, never a chain. THE REGIME: closest-point/direction/ray-hit kernels over SMALL gaps (contact offsets, epsilon-scale geometry) whose inputs and outputs are f32 wires but whose interior subtractions are cancellation-prone. ANTI-REGIMES: whole-pipeline f64 storage (the precision is bought where it is not needed and the wire doubles); f32 end-to-end with a normalization epsilon band (the drift is hidden, not removed — the direction still biases at the smallest gaps); batched SIMD numeric paths (the f64 lane-count halving is the cost this law's narrow-kernel regime does not pay). DEDUP (greps at landing HEAD, hits READ): the corpus's precision family owns WIDENING-for-accuracy in REDUCTIONS (entries_gpu_96/100/171 widen accumulators against cancellation in long sums; the Issue-940 fold-order law pins reduction ORDER) — THIS rule widens a GEOMETRY KERNEL's interior against CANCELLATION IN A DIRECTION VECTOR across a measured gap, and — the distinguishing half — PROJECTS BACK to the narrow wire at the boundary (the reduction rules keep the wide accumulator to the final store; here the wide type is a LOCAL computation domain that never reaches storage). kernel_opt's exact-accumulation-via-operand-mantissa-bound (entries_88 / Batch 418) bounds mantissas so ANY reduction order is exact — a different mechanism (operand bounding vs local domain widening), compose-cite. FIXTURES ORIGINAL (f629_n7: the gap-holds arm [at a 0.01 mm gap the f64-interior direction matches the f64 oracle to <1e-4, the f32 end-to-end direction errs visibly more], the SAME-QUANTITY arm [both arms return the normalized unit direction — the comparison is fair by construction], the boundary arm [the returned types are f32 — the wire never widens], the exact-widen arm [as_dvec3 of an f32 input reads back bit-exact], the cancellation arm [a near-degenerate triangle where the f32 weights drift, the f64 weights hold]). CITE: xirtus/genny @ 2c9d0e028e14f2734a795a65b5b5888eb79ff52f -- crates/foreplay-drape/src/near.rs:5-20 (the module doc's domain contract :5-11 + the `on_triangle` widen/compute/project shape :14-20), MPL-2.0. Batch 629 / Plan 635 T6 pool clause / Research 639 wave-2 addendum.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
