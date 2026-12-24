//! Entries slice — Batch 456 (2026-12-06): the stateright transcription
//! (Plan 440, Research 473; stateright/stateright @
//! `ab8c8be9341505e0f71edbe5dd88ed275bd976a4`, MIT, v0.31.0).
//! TWO `rust_perf` rules: R2 `bounded-overshoot-shared-liveness-check`
//! (staged at filing) + M2 `no-op-transition-refusal-under-invariant-contract`
//! (the T0.3 depth-read's NEW candidate). Dispositions of the other staged
//! candidates (fidelity verdict `2fd28943`, AGREE round 1 — the landing
//! recorded none; these are the repair's records): the identity-hasher
//! observation → the FACE in R2's notes below (owner: `entries_101`'s
//! `hasher-choice-by-key-provenance-not-habit`); R3
//! `canonical-representative-dedup-key` NOT executed at landing (no reason
//! recorded) — re-queued as a candidate (Research 473 carries its two
//! in-source soundness conditions); R4 `pinned-seed-stable-hasher` dropped
//! as forecast; F1/F2 faces not landed — count-neutral face backlog.
//! ALL suggestion-grade `NotBenchable` `bench_spec: None`.
//!
//! T0.4 dedup re-runs (landing HEAD, this batch's claim commit
//! 18001487): `NoHashHasher|prehashed` zero rule owners — the
//! identity-hasher observation (bfs.rs:30/:192 + dfs.rs:28/:187 +
//! `on_demand.rs:32/:257` + simulation.rs:246) rides as the FACE note on
//! `entries_101`'s family owner, inside R2's notes; `Cow::Borrowed` —
//! `entries_07` owns deserialization field typing (a different phase
//! from M2's structural sharing); `variant_order|canonical-sort` —
//! zero owners (the canonical-order pin folds into M2's notes).
//!
//! Fixtures: `corpus/fixtures/b456_perf_fixtures.rs` — compiled AND
//! executed standalone (rustc --edition 2021 --test, debug AND -O)
//! BEFORE entry, 7/7 green both postures, zero warnings.

use crate::domains::rust_perf::PerfRule;

/// Batch 456 — the stateright transcription `rust_perf` rules.
#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b456_rules() -> Vec<PerfRule> {
    vec![
        r2_bounded_overshoot_shared_liveness_check(),
        m2_noop_transition_refusal_under_invariant_contract(),
    ]
}

// ---------------------------------------------------------------------------
// R2 — bounded-overshoot-shared-liveness-check
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r2_bounded_overshoot_shared_liveness_check() -> PerfRule {
    let name = "a worker loop checks a SHARED termination/liveness predicate only every BLOCK iterations — the explicit block constant names the worst-case overshoot (items processed between checks); per-item predicates that gate CORRECTNESS stay exact".to_string();
    let notes = "DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win is a CONTENTION trade on a shared atom and the magnitude is the overshoot bound itself — no validator-shaped microbench prices a staleness bound; the Batch-136 dial9 annotation class). SOURCE (stateright/stateright @ ab8c8be9341505e0f71edbe5dd88ed275bd976a4, MIT, v0.31.0 — verified at the .raw pin this batch; re-clone .raw/stateright at the pin if gone): checker/bfs.rs:139 + checker/dfs.rs:135 + checker/on_demand.rs:196 verbatim '1500,' — the check_block drain constant, identical at all three checkers — with the shared check right after (bfs.rs:143-146): the block drains up to 1500 generated states before the next `finish_when.matches(...)` / `discoveries.len() == property_count` shared-termination check fires shutdown. THE ATOM (verdict round 1 REFRAME carried): an explicit block constant is the STALENESS BOUND of shared liveness checks — per-item shared checks are contention waste (every loop iteration pays an atomic); unbounded batching delays termination by the whole remaining queue; the constant names the worst case so the overshoot is a TUNED TRADE, never an accident. TWO-REGIME: stale-tolerant liveness/termination checks may batch (worker pools, scan loops, retry ladders — anything whose contract reads 'stops within N more items'); correctness predicates that gate the ITEM's verdict stay per item (the source keeps the discoveries check exact — the map is tiny; simulation.rs's per-trace-end check :181-187 is a different cadence, per trace not per block, and stays exact the same way). THE IDENTITY-HASHER FACE (recorded here per the face-or-rule decision, never a rule — a proposer cannot see key provenance): every visited-set in the same checkers keys u64 fingerprints on `BuildHasherDefault<NoHashHasher<u64>>` (bfs.rs:30/:192 + dfs.rs:28/:187 + on_demand.rs:32/:257 + the per-trace set simulation.rs:246) — keys that ARE internally-computed 64-bit digests skip the second hash entirely (~20 ns SipHash vs ~1 ns identity per probe); this is the identity-hasher TERMINAL rung of `hasher-choice-by-key-provenance-not-habit` (entries_101 B414, whose own doc names the compose) with the HashDoS anti-regime load-bearing (identity hashing on ADVERSARIAL keys is a collision-attack surface — internal digests only). ADJUDICATIONS (dedup at landing HEAD): `reactive-memory-gate-needs-hard-backstop` (entries_99 B413) owns the PAIRED-GATE shape (sampled reactive bound + hard backstop) — compose: the block constant IS the sampling interval, the drain-empty break is the hard arm; `stat-once-per-path-consumers-share-the-result` (entries_103 B416) owns HOIST-ONCE for immutable per-item facts — a different cadence axis (this REPEATS the check, less often); `adaptive-yield-consecutive-ready` (entries_06 B172) owns yield-side poll batching on instantly-ready items — the scheduler-side cousin, distinct. REGIME: shared liveness/termination flags polled by worker loops whose per-iteration atomic cost is measurable against the item work; scan/retry ladders with a bounded-latency stop contract. ANTI-REGIMES: per-item correctness gates (stay exact); single-threaded consumers (the atom is uncontended — batching buys nothing); loops whose item work is O(1) so the atomic IS the loop (the block hides the only cost). UPSTREAM: present at the pin by construction (their landed decision). FACE (Batch 495, Plan 450 / Research 484, count-neutral — the composite-key→u64-digest CONSTRUCTION instance, egui @ `9ef547976` MIT OR Apache-2.0, quotes byte-verified at the clone 2026-12-12): epaint/text/glyph_atlas.rs:139-172 `OutlineGlyphKey(u64)` folds (face_key, glyph_id, pixels_per_point.to_bits(), px_scale_factor.to_bits(), bin, location_hash) through ONE `crate::util::hash` (util/mod.rs:3-5: `ahash::RandomState::with_seeds(1, 2, 3, 4).hash_one(value)`) AT CONSTRUCTION, then `IntMap<OutlineGlyphKey, _>` (nohash) lookups never re-hash — and :179-190 `RasterGlyphKey` the same shape — the fold-at-construction STEP this instance adds to the terminal rung above: composite keys are folded to the digest ONCE where they are BORN, so every later lookup rides the identity rung. THE COLLISION-SOUNDNESS ACCEPTANCE BOUNDARY (the second axis this face carries): a content-hash collision serves the WRONG cached artifact — acceptable for visual caches (a wrong glyph is a visible glitch, retried next frame), unacceptable for correctness-bearing caches (a wrong dedup verdict or memoized decision is a silent wrong answer); the boundary is the consumer's, the face records it so the rung is never applied blindly. THE COST-SIDE sibling: galley_cache.rs:66 `hash((&job, OrderedFloat(pixels_per_point)))` + the TODO verbatim '// TODO(emilk): even faster hasher?' — the galley cache still pays ahash per lookup with composite key construction at hash time, the pole where the fold-at-construction step has NOT yet been applied. FACE ADJUDICATIONS (landing HEAD): `hasher-choice-by-key-provenance-not-habit` (entries_101 B414) owns the HASHER CHOICE by key provenance — this face is the CONSTRUCTION-SITE instance of its terminal rung (compose); `subpixel-bin-quantized-cache-keys` (entries_153 R4) owns the CARDINALITY axis (bin BEFORE keying) — compose: binning shrinks the key space, the digest fold cheapens each lookup. FACE REGIME: composite cache keys (glyph atlases, mesh caches, shader caches); FACE ANTI-REGIMES: correctness-bearing caches (the collision boundary); keys already identity-width (nothing to fold). Plan 450 / Research 484. Batch 495 face. Fixture b456 F1 f456_r2a-r2c: the block law (flag read ONCE per block, trip-counter asserted), the empty-queue park bound (checks until the bound, then exits — the check is the loop's exit, never skipped), the per-item tamper (N reads — the mechanism is load-bearing). Plan 440 / Research 473. Batch 456.".to_string();
    PerfRule {
        rule_id: "bounded-overshoot-shared-liveness-check".to_string(),
        name,
        category: "concurrency".to_string(),
        buggy_code: r#"// NAIVE: the shared "should we stop?" flag is checked EVERY
// iteration — on a busy shared pool that atomic load per item
// is the loop's own contention tax.
fn drain(queue: &Queue, shutdown: &AtomicBool) {
    loop {
        if shutdown.load(Ordering::Relaxed) { break; }
        let Some(item) = queue.pop() else { break };
        process(item);
    }
}"#
        .to_string(),
        fixed_code: r#"// FIXED: one shared check per block; the constant NAMES the
// worst-case overshoot (items processed after the stop decision).
const OVERSHOOT_BLOCK: usize = 1500;
fn drain(queue: &Queue, shutdown: &AtomicBool) {
    loop {
        for _ in 0..OVERSHOOT_BLOCK {
            let Some(item) = queue.pop() else { break };
            process(item);
        }
        // termination delayed by <= OVERSHOOT_BLOCK items — the bound
        // is IN THE CONSTANT, never implicit.
        if shutdown.load(Ordering::Relaxed) { break; }
    }
}"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// M2 — no-op-transition-refusal-under-invariant-contract
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)]
fn m2_noop_transition_refusal_under_invariant_contract() -> PerfRule {
    let name = "a transition step that can PROVE nothing changed (handler wrote no state, emitted nothing) refuses to materialize the identical next state (returns None / skips the publish) — sound ONLY where downstream invariants do not count EVENTS, and the invariant-side test rides the refusal".to_string();
    let notes = "SUGGESTION-ONLY, honestly NotBenchable-by-domain (the win is workload-dependent state-space/clone reduction — a fake-actor mutation-rate sweep would measure OUR fixture, not a hostable regime; the Batch-136 annotation class). SOURCE (stateright/stateright @ ab8c8be, MIT, v0.31.0 — verified at the pin): src/actor/model.rs:420-422 verbatim 'if is_no_op(&state, &out) && !matches!(self.init_network, Network::Ordered(_)) { return None;' — a delivery whose handler neither mutated actor state nor emitted output refuses the ENTIRE next state instead of materializing an identical clone; the SOUNDNESS CONDITION is in-source at :439-442 (the skip is 'safe only if invariants do not relate to the existence of envelopes on the network') — the contract clause is LOAD-BEARING: a no-op refusal that silently drops an event downstream invariants count (delivery counters, wire-envelope audits, log-line presence) corrupts the verdict, so the rule carries the invariant-side test as part of the refusal, never as a comment. THE ENABLING SUBSTRATE rides the same file (:415 + :443 + :446-447): per-actor state in `Arc` + `Cow::Borrowed(last_actor_state)` — the system clone is SHALLOW over the Arcs, only the mutated actor republishes a fresh Arc ('if let Cow::Owned(next_actor_state) = state { next_sys_state.actor_states[index] = Arc::new(next_actor_state); }') — structural sharing so the no-op test is cheap and the refusal saves the whole-system clone. THE CANONICAL-ORDER PIN (second instance, same generation-seam law, folded per the face-or-rule decision — zero corpus owner at landing HEAD): model.rs:342-345 verbatim 'Action indices based `Path` construction relies on the consistent ordering of the returned actions. Some iterators like `HashableHashSet` do not guarantee a stable order. For simplicity, we sort actions here.' + :347-354 the `variant_order` discriminator — INDEX-ENCODED artifacts (path-by-action-index, replay logs, golden fixtures) are portable across runs/machines only when the generation seam pins a CANONICAL order (variant discriminator first, then field order); 'sorted' without a pinned comparator is not canonical. ADJUDICATIONS (dedup at landing HEAD): entries_116's admission-contract family + the gpu identity-guarded-atomic-elision rule own fast-path ADMISSION identity (bytes-level), not EVENT-existence semantics — distinct; `cow-conditional-alloc` (entries_07-adjacent family) owns the RETURN-TYPE Cow axis — THIS owns the TRANSITION-refusal + shallow-clone substrate; `clone-before-mutating-loop-borrow-appeasement` (B356) is the negative pole (a clone whose only purpose is borrow appeasement) — the refusal is the POSITIVE pole: don't take the clone at all when the delta is empty; entries_03's history entries own container CHOICE. REGIME: state machines / struct graphs where most transitions are deltas of one field (actor systems, ECS command application, config re-publish, cache revalidation) AND a cheap no-op proof exists (output emptiness, value equality on the mutated field). ANTI-REGIMES: invariants that count events (the refusal lies); no cheap no-op proof (equality costs as much as the clone); every delivery mutates (the Cow discriminant is pure overhead). UPSTREAM: present at the pin. Fixture b456 F2 f456_m2a-m2d: the no-op refusal under the event-blind contract (no publish, trip 0), the event-counting contract BLOCKS the refusal (the clause fires), the Cow sharing arm (untouched actors keep Arc identity, only the mutated one republishes), and the canonical-order pin (two generation orders -> identical index encoding). Plan 440 / Research 473. Batch 456.".to_string();
    PerfRule {
        rule_id: "no-op-transition-refusal-under-invariant-contract".to_string(),
        name,
        category: "allocation".to_string(),
        buggy_code: r#"// NAIVE: every delivery materializes the next system state,
// even when the handler changed nothing — a whole-clone tax for
// a zero delta.
fn deliver(i: usize, handled: ActorState, last: &SystemState, out: &Sink) {
    let mut next = last.clone();
    next.actor_states[i] = Arc::new(handled);
    out.publish(next); // identical when the msg was a no-op
}"#
        .to_string(),
        fixed_code: r#"// FIXED: Cow-borrow the actor state, refuse the no-op under
// the named contract, republish only the mutated actor.
fn deliver(i: usize, msg: &Msg, last: &SystemState, out: &Sink) -> Option<SystemState> {
    let mut state = Cow::Borrowed(&last.actor_states[i]);
    let mut emitted = Vec::new();
    handle(msg, state.to_mut(), &mut emitted);
    let no_op = matches!(state, Cow::Borrowed(_)) && emitted.is_empty();
    // CONTRACT: refusable only where invariants do not count events.
    if no_op && !INVARIANTS_COUNT_EVENTS {
        return None;
    }
    let mut next = last.clone(); // shallow over Arcs
    if let Cow::Owned(actor_state) = state {
        next.actor_states[i] = Arc::new(actor_state);
    }
    out.publish(next.clone());
    Some(next)
}"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
