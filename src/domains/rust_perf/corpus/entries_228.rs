//! Entries slice 228 — Batch 622 (Plan 614): the HKV (`HorizonKV`)
//! transcription's ONE rule — the T1 gate (`.plans/614_hkv_mining_batch/
//! r2_gate_fixture.rs`) PASSED 2026-12-28, so the batch carries exactly one
//! rule (`cross-tier-membership-cut-one-owner-per-position`, `rust_perf`
//! caching, correctness-bearing); the face roster lands count-neutral on
//! their owners (`entries_37`, sec `entries_03`, `gpu_158`, `gpu_121`, the ane
//! capability-probe rule, `gpu_34`, `gpu_159`, `entries_129`, `entries_101` — see
//! the batch plan's T2 line); R3/R4 DROPPED drop-lean at T3 (recorded in
//! the plan + research 618). F7 (the gated-delta kernels) also dropped —
//! their own trained model's internals, the GDN corpus owns the space.
//! SOURCE: github.com/ashhart/HKV @ PIN
//! `29b30469a6405ccbc18466fe9efe968bd89a033c` (MIT; T0 re-verified
//! 2026-12-26 — remote tip == local HEAD == the pin, the v0.2.0 release
//! commit; the kept `.raw/HKV` clone re-read at T2 authoring). Python/MLX
//! source ⇒ transcription law, ORIGINAL Rust fixtures everywhere.
//! Dedup greps re-run at landing HEAD (`61eabd189`): `membership.cut |
//! one.owner.per | dedupe_cut | cross.tier` and `spill.filter | tier.spill |
//! evicted.*spill` hit only DISTINCT laws (`entries_42/81/90/54/132/179` +
//! `gpu_185/gpu_15` — claim-registry lifetime, serializer sink-cap,
//! restore-point-chain, cache teardown, election cleanup, watermark
//! compaction, barrier latching, base-invariance — none owns the
//! cross-tier one-owner-per-position JOIN law keyed on identity);
//! `eviction-excludes-keys-of-the-same-offer` (`entries_129`) is the nearest
//! batch-exclusion kin, cited in-rule. Suggestion-only, `bench_spec: None`
//! (the win metric is OUTPUT CORRECTNESS — a duplicated key changes the
//! softmax — NotBenchable-by-domain, the Batch-136 dial9 annotation
//! class). Fixture preflight: `corpus/fixtures/b622_perf_fixtures.rs`,
//! debug AND -O, zero warnings; the T1 gate fixture is the
//! failing-then-passing precedent.

use crate::domains::rust_perf::PerfRule;

pub(super) fn entries() -> Vec<PerfRule> {
    vec![cross_tier_membership_cut_one_owner_per_position()]
}

/// R2 — the batch's only rule path (the T1 gate GO'd it).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn cross_tier_membership_cut_one_owner_per_position() -> PerfRule {
    PerfRule {
        rule_id: "cross-tier-membership-cut-one-owner-per-position".to_string(),
        name: "when one logical item can live in multiple cache tiers, exactly one tier owns it keyed on identity — the spill membership cut (eligibility boundary ∧ not live in the destination tier ∧ first-write-wins seen-set) runs before evicted rows join, because a duplicated key changes the softmax".to_string(),
        category: "caching".to_string(),
        buggy_code: r#"// BUGGY: the eviction path appends the evicted batch VERBATIM. No
// membership check runs, so a position that is still live in the
// destination tier, a position below the sink cutoff, and a position
// that appears twice in one eviction batch all join as EXTRA rows. In
// an attention cache the rows feed a softmax: a duplicated key doubles
// its mass and shifts every other weight — the output drifts WITHOUT
// any error being raised. (Sorting by position, as below, does NOT
// dedupe: the duplicates sort adjacent and both survive.)
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Row {
    pos: i64,
    score: f32,
    value: f32,
}

struct TieredCache {
    sink_cutoff: i64,
    spill: Vec<Row>,
}

impl TieredCache {
    fn evict(&mut self, evicted: &[Row]) {
        // the bug: everything joins; ownership is never checked
        self.spill.extend_from_slice(evicted);
    }

    /// softmax weights over live rows + spill rows
    fn attend(&self, live_rows: &[Row]) -> Vec<f32> {
        let mut rows: Vec<Row> = live_rows.to_vec();
        rows.extend_from_slice(&self.spill);
        rows.sort_by_key(|r| r.pos); // adjacent duplicates both survive
        let max = rows
            .iter()
            .map(|r| r.score)
            .fold(f32::NEG_INFINITY, f32::max);
        let mut weights = Vec::with_capacity(rows.len());
        let mut sum = 0.0f32;
        for r in &rows {
            let w = (r.score - max).exp();
            sum += w;
            weights.push(w);
        }
        for w in weights.iter_mut() {
            *w /= sum;
        }
        weights
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the spill membership cut runs BEFORE the evicted rows join.
// `live_l2` is the destination tier's POST-eviction ownership set (the
// positions its stores still hold — the caller builds it, filtered to
// the cutoff, exactly as the engine does). A row is kept only when ALL
// THREE hold: (a) spill-ELIGIBLE — its position is at or above the sink
// cutoff (positions below the cutoff belong to the pinned sink tier and
// never spill); (b) NOT LIVE — no store of the destination tier still
// owns the position (an owner keeps its row; the evicted copy is a
// stale snapshot — eviction never duplicates ownership); (c) FIRST in
// this batch — the seen-set keeps the first occurrence
// (first-write-wins), so a position arriving twice in one eviction
// batch spills once. Kept rows join the spill tier (their positions
// were already evicted from the destination tier); refused rows are
// discarded — the owners keep their rows. The attention set is
// invariant — every position is attended exactly once — so the softmax
// stays the single-owner ground truth bit-for-bit.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    pos: i64,
    score: f32,
    value: f32,
}

struct TieredCache {
    /// positions at or above this cutoff are spill-eligible
    sink_cutoff: i64,
    /// rows the spill tier owns, in spill order
    spill: Vec<Row>,
}

impl TieredCache {
    /// the membership cut: eligibility ∧ not-live ∧ first-write-wins
    fn spill_filter(&self, live_l2: &std::collections::HashSet<i64>, evicted: &[Row]) -> Vec<Row> {
        let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
        evicted
            .iter()
            .filter(|r| {
                r.pos >= self.sink_cutoff
                    && !live_l2.contains(&r.pos)
                    && seen.insert(r.pos)
            })
            .copied()
            .collect()
    }

    /// kept rows join the spill tier; refused rows' owners keep theirs
    fn spill(&mut self, live_l2: &std::collections::HashSet<i64>, evicted: &[Row]) {
        let kept = self.spill_filter(live_l2, evicted);
        self.spill.extend(kept);
    }

    /// softmax weights over live rows + spill rows: the joined set must
    /// carry every position EXACTLY ONCE
    fn attend(&self, live_rows: &[Row]) -> Vec<f32> {
        let mut rows: Vec<Row> = live_rows.to_vec();
        rows.extend_from_slice(&self.spill);
        let max = rows
            .iter()
            .map(|r| r.score)
            .fold(f32::NEG_INFINITY, f32::max);
        let mut weights = Vec::with_capacity(rows.len());
        let mut sum = 0.0f32;
        for r in &rows {
            let w = (r.score - max).exp();
            sum += w;
            weights.push(w);
        }
        for w in weights.iter_mut() {
            *w /= sum;
        }
        weights
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− LEAD — the batch's only rule path, correctness-bearing, suggestion-only (the win metric is OUTPUT CORRECTNESS: a duplicated key changes the softmax — NotBenchable-by-domain, `bench_spec: None`, the Batch-136 dial9 annotation class). SOURCE: github.com/ashhart/HKV (HorizonKV) @ `29b30469a6405ccbc18466fe9efe968bd89a033c` (MIT; T0 verified 2026-12-26 — remote tip == local HEAD == the pin; re-read at T2 authoring). THE LAW, atom by atom (all anchors re-verified at the pin this landing): (1) the invariant is stated in-source at engine.py:1229 — the spill archive is '100% disjoint from L0/L1/L2' — and ENFORCED by the membership cut at :1246, whose keep predicate is `pos_v >= self.SINK and pos_v not in live_l2 and pos_v not in seen_sp and not seen_sp.add(pos_v)` (the Python idiom: the seen-set's `add` returns False for a duplicate, so the same conjunction doubles as first-write-wins); (2) `live_l2` is the DESTINATION-TIER ownership set, built at :1232-1236 from the positions still held by the episodic and heavy-hitter stores at or above the sink cutoff — a position can appear in the eviction candidate lists while ANOTHER store of the same tier still owns it; (3) the candidate lists are TWO (episodic evictions, heavy-hitter evictions — :1239-1244), so the within-batch duplicate arm fires across lists, not just within one; (4) the softmax consequence is the rule's whole point: the attention set joins live rows + spilled rows, and a duplicated key doubles its mass and shrinks every other weight — the T1 gate fixture measured the drift at 0.039475 max-abs on an 8-lane toy (a duplicated pos-4 row entering twice plus a below-sink row), while the cut restores the single-owner output BIT-EXACTLY (0.000000, `assert_eq` on the value vectors); (5) tier-ownership semantics: a KEPT row transfers (the live tier drops the position, the spill tier gains it — ownership moves, membership count is invariant); a REFUSED row is discarded, never transferred (the live owner keeps its row; the evicted copy is a stale snapshot — the destination tier's row is the authoritative one). DECISION CONTENT: (a) run the cut BEFORE the join, never after — a post-join dedupe re-orders or re-picks payloads and still perturbs the fold; (b) key on LOGICAL identity (the position/token id), never byte equality — two distinct logical items with equal bytes are not duplicates; (c) the eligibility boundary is the PINNED tier's protection (positions below the cutoff never spill even when an eviction list carries one); (d) first-write-wins is the pinned tie rule — a seen-set that keeps the LAST occurrence silently swaps which payload survives; (e) the attention set is invariant under eviction: every position attended exactly once, ownership reorganized. ANTI-REGIMES: single-tier caches (no cross-tier duplication surface — the cut is dead weight); deliberate key repetition as DATA (batch-dim repeats are logical items in their own right — this law governs the cache-membership plane, not the payload plane); dedupe-by-sort (adjacent duplicates both survive — the buggy arm's shape); set-membership without the tie rule (keep-last silently swaps payloads); byte-keyed dedupe across logical items (merges distinct items). KINSHIPS (both directions, re-grepped at landing HEAD `61eabd189`): compose `snapshot-state-kv-prefix-consistency-drop-invalid` (entries_89, B376 — THAT owns the PREFIX-CONSISTENCY drop law at restore: a snapshot whose tokens are no longer a prefix of the live state is invalid and dropped; THIS owns the CROSS-TIER one-owner-per-position law at spill join — restore-time vs spill-time, compose never merge); compose `protected-tier-score-gated-admission` (gpu_155, B526 — THAT owns TWO logical owners contending for ONE slot, score-gated; THIS owns ONE logical item surfacing in TWO tiers, identity-cut); kin `eviction-excludes-keys-of-the-same-offer` (entries_129, B465 — the batch-eviction exclusion set: an eviction pass must not evict keys belonging to the offer it is processing; the same refuse-to-double-handle instinct at the eviction-input plane); distinct (T1b-verified) from entries_42 (claim-registry lifetime), entries_81 (wal watermark), entries_90 (restore-point chain), entries_54 (serializer sink-cap), entries_132 (election/barrier lifecycle), entries_179 (monotone-generation invalidation) — none owns the join law. FACES this batch land on the owners: F_NOCACHE write arm → entries_37; the silent probe swallow → sec `probe-unknown-tri-state`; the DC-Box uncertified negative instance → gpu_158; the quantize-side outward rounding → gpu_121; the process-once latch → the ane capability-probe rule; heterogeneous-tier inline dequant → gpu_34; the fused one-barrier decode structure → gpu_159; the permanent sink-pinned class → entries_129; the short-write hole → entries_101's torn-tail rule. R3 (age-keyed working-set reuse) DROPPED drop-lean — the in-repo premise is broken (promotion clears `_l4_cache` at engine.py:1142 and eval runs `decode_slack=16`, so promotion fires ~every 17 steps and the 32-step age gate is never reached), and its surviving promotion-invalidation half is generic cache invalidation (entries_89-adjacent, crowded axis); R4 (fork/deepcopy safety) DROPPED as a rule — the SHORT-WRITE atom lands as the count-neutral face on entries_101's torn-tail rule; F7 (the gated-delta Metal kernels) DROPPED — their own trained PALIMPSEST model's internals, the GDN corpus (90 files) owns the mechanisms. Detector: none at landing (the join shape needs the tier model in scope — the B412 posture). Fixture: `fixtures/b622_perf_fixtures.rs` (a1 the raw-join softmax-change arm; a2 the cut-restores-ground-truth bit-exact arm; a3 the three cut arms individually + the first-write-wins payload tie rule; a4 the ownership-transfer/set-invariant arm; a5 the three MUTATION arms — each deleted cut predicate demonstrably reopens the divergence). T1 gate: `.plans/614_hkv_mining_batch/r2_gate_fixture.rs` (the failing-then-passing precedent, executed debug AND -O 2026-12-28). Batch 622 / Plan 614 / Research 618 (verdict gate r2 AGREE + r3 close — session `4e4b6c28-2707-4551-9a12-c54a92f55550`).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
    }
}
