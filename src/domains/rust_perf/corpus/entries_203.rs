//! Entries slice — Batch 604 (2026-12-24): the `future-agi/trajectdb`
//! scoped distill batch (Plan 597 / Research 602 — verdict YES B− corpus
//! SCOPED to the edge/agent modules, never the engine/codec core; gate
//! session `f198f1df` r1 REVISE (citation fix: replay lives in
//! seal-remake `src/harness.rs` NOT scenelab; the three branch-by-recompute
//! conditions; boundary split; skill-today; R5 fold) → r2). THE
//! `rust_perf` HALF: FOUR rules:
//!
//! - `trigger-gated-recorder-ring-pre-post-clip-merge` (io, the lead) —
//!   an always-on observation ring bounded by BOTH `max_ring_bytes` AND
//!   `max_ring_duration_ms` in O(1) amortized time; the expensive clip
//!   capture `[t_trigger − pre, t_trigger + post]` fires only on a
//!   trigger whose policy is versioned checksummed DATA with
//!   anti-rollback + cooldown + rate limits + `DoS` depth caps; overlapping
//!   triggers MERGE with priority promotion and zero frame duplication.
//! - `prolly-tree-key-hash-delta-sync` (io) — replica sync carries
//!   history-independent namespaced `(key, hash)` entries so a delta
//!   computed at any point merges identically and re-syncing never
//!   duplicates.
//! - `compaction-ledger-rehydration-at-turn-n` (caching) — a compaction
//!   chain rehydrates by deterministic ITERATION with cycle+depth guards
//!   (`<= 1024`), in the consumer's chosen view mode (`ExactLlmView` /
//!   `FullLossless` / `AtTurn(N)`), one O(|V|) walk serving all three.
//! - `cow-branch-fork-structural-sharing` (allocation) — a branch from
//!   any past point copies ZERO segment bytes: the fork pins the
//!   ancestor segments (Merkle lineage) and carries only a lightweight
//!   overlay delta; O(|base| + |overlay|) view resolution.
//!
//! Source: `future-agi/trajectdb` pin
//! `9b7ff1a96ddf279cfa58acbcebea02cca4e0d761` (Apache-2.0, v1.12.0;
//! read-only clone `.raw/trajectdb`, checkout verified at the pin this
//! batch — HEAD == pin EXACT). Batch scope: `src/edge_flight_recorder.rs`,
//! `src/edge_compaction.rs`, `src/storage/branching.rs` ONLY — never the
//! engine/codec core (it overlaps the already-mined DB families: turso /
//! hydra-db / relate / ajika / codegraph). Every quote byte-verified at
//! the pin this session; every fix-shaped row is PRESENT at the pin —
//! decision content, never an outbound-PR lead. All rules suggestion-only
//! NotBenchable-by-domain (a bandwidth-saved-% / fork-cost / rehydrate-walk
//! axis has no CPU validator host — the Batch-136 annotation class; the
//! source's own self-reported figures (96.6% smaller deltas, <1 ms /
//! 0-bytes forks) are PROVENANCE, never adoptable targets per the
//! verdict's honesty note). Fixtures:
//! `corpus/fixtures/b604_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O. Dedup greps re-run at authoring HEAD
//! `b3daf150`; results recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── io: the trigger-gated observation recorder ──
        PerfRule {
            rule_id: "trigger-gated-recorder-ring-pre-post-clip-merge".to_string(),
            name: "an always-on recorder ring is bounded by both bytes and duration, and the expensive capture fires only on a versioned-data trigger whose overlapping windows merge with priority promotion and zero frame duplication".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: keep every observation forever (the "we might need it"
// ring has no bound), and when a trigger fires, re-buffer the
// pre/post window by copying frames out of an unbounded log —
// two triggers that fire within the same window each copy their
// OWN copy, so overlapping captures duplicate frames; the trigger
// thresholds are hard-coded constants edited per release.
use std::vec::Vec;

struct Recorder {
    log: Vec<(u64, Vec<u8>)>, // unbounded: OOMs on long runs
}

impl Recorder {
    fn observe(&mut self, ts: u64, frame: Vec<u8>) {
        self.log.push((ts, frame)); // never evicted
    }

    // each trigger copies its own window; overlap = duplicate frames
    fn capture(&self, t: u64, pre: u64, post: u64) -> Vec<(u64, Vec<u8>)> {
        self.log.iter()
            .filter(|(ts, _)| *ts >= t.saturating_sub(pre) && *ts <= t + post)
            .cloned()
            .collect()
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the always-on ring is CHEAP and bounded on TWO axes —
// bytes AND duration (a low-rate stream may not pin stale frames
// forever; a burst may not OOM the SoC) — evicting oldest-first in
// O(1) amortized time. The capture is a ZERO-COPY slice over the
// ring (Arc-shared frames), overlapping triggers merge into ONE
// clip with priority promotion and zero frame duplication, and the
// trigger policy is VERSIONED DATA: checksummed, anti-rollback,
// per-rule cooldown, hourly rate limit, bounded condition-tree
// depth. Nothing expensive runs until a policy fires.
use std::collections::VecDeque;
use std::sync::Arc;

const MAX_RING_BYTES: usize = 64 * 1024 * 1024;
const MAX_RING_DURATION_MS: i64 = 60_000;
const MAX_CONDITION_DEPTH: usize = 8; // DoS guard on policy trees
const MAX_POLICY_RULES: usize = 512;

#[derive(Clone)]
struct Frame {
    ts_ms: i64,
    bytes: usize,
    payload: Arc<[u8]>,
}

struct Recorder {
    ring: VecDeque<Arc<Frame>>,
    ring_bytes: usize,
}

impl Recorder {
    fn observe(&mut self, f: Frame) {
        let f = Arc::new(f);
        self.ring.push_back(Arc::clone(&f));
        self.ring_bytes += f.bytes;
        self.evict(f.ts_ms);
    }

    // BOTH bounds enforced in one O(1) amortized walk, oldest first.
    fn evict(&mut self, newest_ts: i64) {
        let duration_cutoff = newest_ts.saturating_sub(MAX_RING_DURATION_MS);
        while self.ring_bytes > MAX_RING_BYTES
            || self.ring.front().is_some_and(|f| f.ts_ms < duration_cutoff)
        {
            match self.ring.pop_front() {
                Some(f) => self.ring_bytes -= f.bytes,
                None => break,
            }
        }
    }
}

/// One capture window; overlapping triggers promote to the union.
struct Clip {
    lo: i64,
    hi: i64,
    priority: u8,
    frames: Vec<Arc<Frame>>, // shared, never duplicated
}

fn merge_into(clips: &mut Vec<Clip>, lo: i64, hi: i64, priority: u8, ring: &[Arc<Frame>]) {
    if let Some(c) = clips.iter_mut().find(|c| lo <= c.hi && hi >= c.lo) {
        c.lo = c.lo.min(lo);
        c.hi = c.hi.max(hi);
        c.priority = c.priority.min(priority); // P0 wins the merged clip
        return;
    }
    let frames = ring.iter()
        .filter(|f| f.ts_ms >= lo && f.ts_ms <= hi)
        .cloned()
        .collect();
    clips.push(Clip { lo, hi, priority, frames });
}
"#.to_string(),
            context_notes: Some(r#"Grade B lead, suggestion-only NotBenchable-by-domain (the win metric is bandwidth/bytes-saved % and the avoided OOM/capture-duplication correctness class — never ns; a recorder ring has no CPU validator host; bench_spec None; the fixture arms are the counted G1). SOURCE: future-agi/trajectdb pin 9b7ff1a96ddf279cfa58acbcebea02cca4e0d761 (Apache-2.0, v1.12.0; clone `.raw/trajectdb`, checkout verified HEAD == pin EXACT THIS batch) — src/edge_flight_recorder.rs module doc verbatim at the pin: 'Zero-copy `VecDeque<Arc<RecorderFrame>>` strictly enforcing BOTH `max_ring_bytes` and `max_ring_duration_ms` in `O(1)` amortized time so embedded SoCs never OOM' + 'Captures rolling `[t_trigger - pre_trigger_ms, t_trigger + post_trigger_ms]` clips, merging overlapping triggers with priority promotion and zero frame duplication' + the policy half: 'Versioned, BLAKE3-checksummed (and optionally HMAC-SHA256 fleet-signed) OTA policies with anti-rollback version guards, max nesting depth `8` DoS protection, per-rule cooldown, and hourly rate limiting'. The config fields carry the strict-horizon semantics (edge_flight_recorder.rs:227-229): `max_ring_duration_ms` = 'Strict rolling retention horizon in milliseconds (`newest_ts - oldest_ts <= max_ring_duration_ms`)' — the duration bound is a HORIZON on the ring's own span, not a per-frame TTL, and the evict walk cuts at `newest_ts.saturating_sub(self.config.max_ring_duration_ms)` (:2387). THE LAW: an always-on observation recorder pays a CHEAP bounded ring (both bounds — a bytes-only bound lets a low-rate stream pin stale frames forever, a duration-only bound lets a burst OOM) and reserves every expensive act (clip sealing, encryption, upload) behind a trigger whose POLICY IS DATA: versioned + checksummed + anti-rollback (an old policy file cannot re-arm a retired trigger), with per-rule cooldown and hourly rate limits (one flapping rule cannot flood capture) and a condition-tree depth cap (MAX_TRIGGER_CONDITION_DEPTH 8 / MAX_TRIGGER_CONDITION_NODES 256 / MAX_POLICY_RULES 512 — the DoS guards are part of the policy FORMAT, enforced at parse). Overlapping trigger windows MERGE into one clip — union of the time ranges, the HIGHEST priority (lowest number) owns the merged clip, and frames are Arc-shared so the union duplicates nothing; non-overlapping triggers produce separate clips. RUST SHAPE: VecDeque<Arc<Frame>> ring + a running byte counter; evict = one amortized pop_front walk under the two bounds; capture = a filter over the ring into Arc-cloned windows; merge = range-intersect find + promote; the upload queue (see the F1 face on entries_133) drains byte-budgeted with idempotent acks. REGIME: observation/telemetry recorders on long-lived processes (flight/voice/game-session recorders, debug-trace belts, e2e capture lanes), any always-on ring whose consumer is an occasional expensive export. ANTI-REGIMES: rings whose consumer reads every frame every tick (the hot path IS the consumer — bound differently); capture-free pure metrics (nothing expensive to gate); policies edited per release in code (that is the defect, not a regime). COMPOSE-CITES (adjudicated in-rule, never merge): kernel_opt ring family gpu_05 `append-cache-rewind-overwrite-in-place` / gpu_110 `mtp-ring-rebase-covers-rollback-window` / gpu_142 `ring-scan-grouped-load-ahead` / gpu_205 `kv-ring-growth-slack` own the STATE-ring axes (inference-state rebase/scan/resize where the ring IS the working state) — THIS owns the OBSERVATION-recorder pattern (cheap always-on ring, expensive capture on a signed trigger, the ring is a VIEW of the past, never the working state); gpu_105 `lazy-rollback-journaled-window-replay` owns the rollback DATA shape (the branch-by-recompute cousin — the owner-ask lane intel, recorded in Research 602); entries_133 `two-class-eviction-unleased-before-leased` owns the eviction-CLASS law (the F1 face below folds the priority-class instance there); entries_03/02 VecDeque ring rules are the trivial complexity axis (cited, different laws). DEDUP (re-run at authoring HEAD b3daf150, 3+ vocabularies over src/): grep `flight.recorder|prolly|cow.branch|prefix.dedup|trigger.gated` → ZERO owners; `reciprocal.rank|rrf` → one unrelated eval-metric hit (draft/tpr_t6a_counterfactual.rs:178 — a rank metric, not a rule); `rehydrat|at.turn|exactllm` → ZERO rule owners. UPSTREAM: PRESENT at the pin (their landed edge module) — decision content, never a PR. FIXTURE: corpus/fixtures/b604_perf_fixtures.rs f604_r1_ring_dual_bound (over-byte evicts oldest, over-duration evicts stale, the low-rate stream does not pin stale frames) + f604_r1_clip_merge_priority (overlapping triggers capture once, the merged clip carries the union and the P0 priority, frame count == union length) + f604_r1_policy_guards (anti-rollback refusal, depth cap, cooldown, hourly rate limit) + the tamper arm (capture-by-rebuffer duplicating overlapping frames — the defect class). Batch 604 / Plan 597 / Research 602."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: history-independent delta sync ──
        PerfRule {
            rule_id: "prolly-tree-key-hash-delta-sync".to_string(),
            name: "replica sync carries history-independent namespaced (key, hash) entries so the delta any peer computes merges identically and a re-sync never duplicates".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: sync replicas by shipping the append-only event log
// (or the latest N log entries) each round. The delta depends on
// HISTORY: two replicas that received events in different orders
// hold different logs, a replayed sync re-applies events that
// already landed, and "which entries do you have?" needs the whole
// log to answer.
#[derive(Clone)]
struct SyncLog {
    events: Vec<(u64, String)>, // (seq, payload) — order IS the state
}

impl SyncLog {
    /// ships the tail since `peer_seq` — but a peer that merged
    /// out-of-order has events the seq math double-counts.
    fn delta_since(&self, peer_seq: u64) -> Vec<(u64, String)> {
        self.events.iter()
            .filter(|(seq, _)| *seq > peer_seq)
            .cloned()
            .collect()
    }

    fn apply(&mut self, delta: &[(u64, String)]) {
        self.events.extend_from_slice(delta); // duplicates on re-sync
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the sync unit is the (key, hash) ENTRY SET, not the log.
// Keys are namespaced (`cturn:` / `cedge:`) so record classes share
// one tree without colliding; the set is HISTORY-INDEPENDENT — it
// depends only on CONTENT, never insertion order — so the delta is
// a set difference computed by either peer, it merges identically
// under any receive order, and a re-sync after a merge finds an
// empty delta (no duplicates, no seq bookkeeping).
use std::collections::BTreeMap;

const NS_TURN: &str = "cturn:";
const NS_EDGE: &str = "cedge:";

/// content hash of the record the key names (64-bit folding is a
/// stand-in for the real digest; the law only needs EQUALITY).
fn hash_record(payload: &str) -> u64 {
    payload.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

#[derive(Default)]
struct SyncTree {
    // key -> (hash, payload); BTreeMap keeps the set canonical.
    entries: BTreeMap<String, (u64, String)>,
}

impl SyncTree {
    fn put(&mut self, ns: &str, id: &str, payload: &str) {
        self.entries.insert(format!("{ns}{id}"), (hash_record(payload), payload.to_string()));
    }

    /// the entries THIS side holds that the peer's (key, hash) index
    /// does not — computable from a peer index alone, in any history.
    fn delta_vs(&self, peer_index: &BTreeMap<String, u64>) -> Vec<(String, String)> {
        self.entries.iter()
            .filter(|(k, (h, _))| peer_index.get(k) != Some(h))
            .map(|(k, (_, p))| (k.clone(), p.clone()))
            .collect()
    }

    /// applying the same delta twice is a no-op: same key, same hash.
    fn apply(&mut self, delta: &[(String, String)]) {
        for (k, p) in delta {
            let h = hash_record(p);
            if self.entries.get(k).map(|(eh, _)| *eh) != Some(h) {
                self.entries.insert(k.clone(), (h, p.clone()));
            }
        }
    }
}
"#.to_string(),
            context_notes: Some(r#"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the win axis is sync bytes + merge determinism — no CPU validator host; bench_spec None; the source's own '96.6% smaller than O(N)' figure is PROVENANCE, never a bar — the verdict's honesty note restates it). SOURCE: future-agi/trajectdb pin 9b7ff1a96ddf279cfa58acbcebea02cca4e0d761 (Apache-2.0; clone `.raw/trajectdb` at the pin THIS batch) — src/edge_compaction.rs module doc verbatim: 'History-independent Prolly-Tree `(key, hash)` sync entries (`cturn:`, `cedge:`) and delta merge'. The namespaces are consts at the pin (:87-89): `EDGE_PROLLY_NAMESPACE_TURN: &str = "cturn:"` / `EDGE_PROLLY_NAMESPACE_EDGE: &str = "cedge:"` — namespaced keys keep the two record classes separable inside ONE sync tree. THE LAW: a sync between replicas/peers whose records are content-addressed carries HISTORY-INDEPENDENT (key, hash) entries — the entry set depends only on CONTENT, never insertion order or seq numbers — so (a) the delta is a SET DIFFERENCE either peer can compute from the other's (key, hash) index alone, (b) the same delta merges identically under ANY receive order (convergence is structural, not protocol), and (c) a re-sync after a merge computes an empty delta (replay can never duplicate). The namespace prefix is part of the key: two record classes (turns, edges) share one tree, and a delta can be scoped per class by prefix. THE ANTI-SHAPE the rule replaces: append-log/seq-tail sync — its delta depends on receive history, replay duplicates, and 'what do you have' is unanswerable without the whole log. RUST SHAPE: BTreeMap<namespaced key, (hash, payload)>; delta = filter over the map against the peer's (key, hash) index; apply = insert-if-hash-differs (idempotent by construction). REGIME: peer/replica sync of content-addressed records (agent-trajectory sync, KG triple replication, checkpoint manifests, corpus shards, offline-first app state). ANTI-REGIMES: genuinely ORDERED streams where position IS semantics (an op-log whose replay order matters — sequence numbers are the state); single-writer queues (no merge to converge); records mutated in place without a content hash (nothing to compare). COMPOSE-CITES: kernel_opt ring family gpu_05/110/142/205 cited through the batch lead's adjudication (the sync surface ABOVE a state ring — different layer); entries_133's family owns the eviction/queue axes of the same sync pipeline (the F1 face); sec entries_02's flag law unrelated. DEDUP (re-run at authoring HEAD b3daf150): grep `prolly|content.defined.chunk|rolling.hash` → ZERO owners in src/; `reciprocal.rank|rrf` → the unrelated eval metric only; the delta-sync axis (set-difference sync) has no prior owner — the closest cousin is kernel gpu_105's journaled replay (the ROLLBACK half, cited in the batch lead). UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b604_perf_fixtures.rs f604_r2_delta_sync (two replicas receiving the same records in DIFFERENT orders converge to identical trees; a re-sync after merge computes an EMPTY delta; the tamper arm — seq-tail sync — duplicates on replay). Batch 604 / Plan 597 / Research 602."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the compaction chain rehydration ──
        PerfRule {
            rule_id: "compaction-ledger-rehydration-at-turn-n".to_string(),
            name: "a compaction chain rehydrates by deterministic iteration under cycle+depth guards, in the consumer's chosen view mode, one O(|V|) walk serving exact, lossless and at-turn views".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE: rehydrate a compaction chain by RECURSION (compactions
// of compactions), with no cycle guard and no depth bound — a
// corrupt or adversarial chain (a compaction edge that points at
// its own ancestor) overflows the stack or loops forever, and the
// only view is FULL LOSSLESS: the consumer that wanted "the world
// as of turn N" walks the entire history anyway.
struct Ledger {
    // compacted_range -> (summary, parent_range); edges chain.
    edges: std::collections::HashMap<(usize, usize), (String, (usize, usize))>,
}

impl Ledger {
    // recursion + no cycle check + no depth cap: stack overflow
    // on a deep chain, infinite loop on a cyclic one.
    fn rehydrate(&self, range: (usize, usize), out: &mut Vec<String>) {
        match self.edges.get(&range) {
            Some((summary, parent)) => {
                self.rehydrate(*parent, out);
                out.push(summary.clone());
            }
            None => out.push(format!("turn {}", range.0)),
        }
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the chain walk is ITERATIVE (stack-safe at any legal
// depth), guarded by BOTH a cycle set and a depth cap at the
// chain's own configured limit (their `<= 1024`), with a hard cap
// on total rehydrated turns — and the walk serves the CONSUMER'S
// VIEW MODE in the same pass: exact-LLM-view, full-lossless, or
// At-Turn(N) (stop expanding past turn N). One O(|V|) walk; the
// guards fire before any expansion.
use std::collections::{HashMap, HashSet};

const MAX_CHAIN_DEPTH: usize = 1024;
const MAX_REHYDRATED_TURNS: usize = 262_144;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    ExactLlmView,
    FullLossless,
    AtTurn(usize),
}

struct Ledger {
    edges: HashMap<(usize, usize), (String, (usize, usize))>,
}

impl Ledger {
    /// Err(reason) on a guard trip — the caller refuses, never guesses.
    fn rehydrate(
        &self,
        range: (usize, usize),
        view: View,
        out: &mut Vec<String>,
    ) -> Result<(), String> {
        let (mut cursor, mut depth, mut seen) = (range, 0usize, HashSet::new());
        let stop_at = match view {
            View::AtTurn(n) => Some(n),
            _ => None,
        };
        loop {
            if !seen.insert(cursor) {
                return Err("compaction chain cycle".into());
            }
            if depth >= MAX_CHAIN_DEPTH {
                return Err("compaction chain depth exceeded".into());
            }
            if out.len() >= MAX_REHYDRATED_TURNS {
                return Err("rehydrated-turn cap exceeded".into());
            }
            match self.edges.get(&cursor) {
                Some((summary, parent)) => {
                    // At-Turn(N): the leaf turn N is the cut — everything
                    // past it stays compacted away.
                    if stop_at.is_some_and(|n| cursor.1 <= n) {
                        out.push(format!("turn {}", cursor.0));
                        return Ok(());
                    }
                    out.push(summary.clone());
                    cursor = *parent;
                    depth += 1;
                }
                None => {
                    out.push(format!("turn {}", cursor.0));
                    return Ok(());
                }
            }
        }
    }
}
"#.to_string(),
            context_notes: Some(r#"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the win axis is the avoided stack overflow / non-termination / wasted-full-walk classes plus the O(|V|) single-pass shape — a rehydrate walk has no CPU validator host; bench_spec None). SOURCE: future-agi/trajectdb pin 9b7ff1a96ddf279cfa58acbcebea02cca4e0d761 (Apache-2.0; clone `.raw/trajectdb` at the pin THIS batch) — src/edge_compaction.rs module doc verbatim: 'Multi-round local compaction recording with iterative cycle & depth guards (`<= 1024`)' + 'Stack-safe iterative `O(|V|)` rehydration in `ExactLlmView`, `FullLossless`, and `AtTurn(N)` modes'. The guards are named consts at the pin: `EDGE_MAX_COMPACTION_CHAIN_DEPTH: usize = 1024` (the doc comment: 'Hard safety limit on nested compaction depth (matches cloud `MAX_COMPACTION_CHAIN_DEPTH`)') and `MAX_REHYDRATED_TURNS: usize = 262_144` ('Hard safety limit on total turns emitted during trajectory rehydration expansion'); the view enum is `EdgeRehydrateMode { ExactLlmView, FullLossless, AtTurn(usize) }` (:956-963). THE LAW: a ledger of COMPACTIONS-OF-COMPACTIONS is a chain whose length an adversary or a bug controls, so the walk that expands it must (a) be ITERATIVE — recursion at chain depth is a stack-overflow DoS the data controls, (b) guard BOTH directions — a cycle set (an edge pointing at its own ancestor loops forever) AND a depth cap (a legitimately deep chain must refuse loudly, not walk), (c) bound the EXPANSION OUTPUT (the rehydrated-turn cap), and (d) serve the CONSUMER'S VIEW in the same single O(|V|) pass: the exact-LLM view (what the model saw), the full-lossless view (everything), and the At-Turn(N) view (stop expanding once the leaf reaches turn N — the summary past N stays compacted away). The guards REFUSE with a typed reason — a tripped guard is a data-integrity verdict, never a truncated silent answer. RUST SHAPE: a (cursor, depth, seen) loop; the cycle set is a HashSet of visited ranges; the mode enum selects the cut predicate inline; Err(String) typed refusals. REGIME: compaction/summarization ledgers over growing histories (agent-trajectory compaction, log-structured summaries, incremental snapshot chains, KG roll-ups). ANTI-REGIMES: flat one-level caches (no chain to walk); chains whose depth is provably bounded by construction at WRITE time (still keep the READ-side guard — the two are the same law at different tiers, this rule owns the read-side walk); views where partial answers are acceptable silently (the typed-refusal law is load-bearing). COMPOSE-CITES: kernel_opt gpu_105 `lazy-rollback-journaled-window-replay` (the rollback-replay DATA shape over a journaled window — the same view-the-past family, compose); entries_133/129's vLLM offload family owns the eviction/custody axes of the same storage plane (cited); entries_09 `wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve` owns the WRITE-side checkpoint cadence — THIS owns the READ-side chain walk (the two tiers of one ledger law, compose cite). DEDUP (re-run at authoring HEAD b3daf150): grep `rehydrat|at.turn|exactllm` → ZERO rule owners; `chain.*depth|depth.*cap` → the sec-family wall-clock/depth rows own DoS-depth for PARSERS (B330 nested-archive-unbounded-depth, B351 regex-bounded) — different sinks (this is a storage-chain walk, not input parsing; compose cite, never merge). UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b604_perf_fixtures.rs f604_r3_iterative_guards (a 5000-deep chain refuses at the 1024 depth cap BEFORE overflowing, a cyclic chain refuses on the cycle set, AtTurn(N) returns only the leaf turns ≤ N while ExactLlmView/FullLossless expand the summaries, the output cap trips typed). Batch 604 / Plan 597 / Research 602."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── allocation: the zero-copy branch fork ──
        PerfRule {
            rule_id: "cow-branch-fork-structural-sharing".to_string(),
            name: "a branch from any past point copies zero base bytes — it pins the ancestor segments with their lineage and carries only a lightweight overlay, reads falling through to the pinned base".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// NAIVE: fork a trajectory/scene/document by deep-copying the
// base into the new branch. Every fork pays O(|base|); nested
// forks re-copy the whole chain; the memory doubles per branch
// and the fork latency grows with the base, so experiments on a
// large base are priced out of existence.
struct Snapshot {
    segments: Vec<Vec<u8>>, // the whole world, copied per fork
    name: String,
}

impl Snapshot {
    fn fork(&self, name: &str) -> Snapshot {
        Snapshot {
            // the ENTIRE base cloned — 0 structural sharing
            segments: self.segments.iter()
                .map(|s| s.clone())
                .collect(),
            name: name.to_string(),
        }
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the fork copies ZERO base bytes. The new branch PINS
// the parent's segments (ancestor pins + a lineage root so the
// chain is auditable) and carries ONLY its own overlay delta;
// writes land in the overlay (with per-branch caps), reads
// resolve O(|base| + |overlay|) by falling through to the pinned
// base. Fork cost is O(overlay), independent of the base.
use std::collections::HashMap;
use std::sync::Arc;

const MAX_OVERLAY_ROWS: usize = 100_000;
const MAX_BRANCHES: usize = 256;

struct Base {
    segments: Vec<Arc<[u8]>>, // immutable, Arc-shared
    merkle_root: [u8; 32],
}

struct Branch<'a> {
    name: String,
    parent: Option<&'a Branch<'a>>, // nested forks chain ancestor pins
    pinned_base: &'a Base,          // ZERO bytes copied
    overlay: HashMap<String, Vec<u8>>, // this branch's own delta
    lineage_root: [u8; 32],
}

impl<'a> Branch<'a> {
    /// Err on the reserved root name, the cap, or an oversized overlay.
    fn fork<'b>(&'b self, name: &str) -> Result<Branch<'b>, String> {
        if name == "main" {
            return Err("cannot create reserved root branch 'main'".into());
        }
        if self.overlay.len() >= MAX_OVERLAY_ROWS {
            return Err("branch overlay cap reached".into());
        }
        Ok(Branch {
            name: name.to_string(),
            parent: Some(self),
            pinned_base: self.pinned_base,
            overlay: HashMap::new(),
            lineage_root: self.pinned_base.merkle_root,
        })
    }

    /// O(|overlay|) write; the base is never mutated.
    fn write(&mut self, key: &str, value: Vec<u8>) -> Result<(), String> {
        if self.overlay.len() >= MAX_OVERLAY_ROWS {
            return Err("overlay row cap reached".into());
        }
        self.overlay.insert(key.to_string(), value);
        Ok(())
    }

    /// O(|base| + |overlay|) read: overlay first, pinned base falls through.
    fn read<'b>(&'b self, key: &str, base_getter: impl Fn(&'b Base, &str) -> Option<&'b [u8]>) -> Option<&'b [u8]> {
        if let Some(v) = self.overlay.get(key) {
            return Some(&v[..]);
        }
        let mut cur = Some(self);
        while let Some(b) = cur {
            if let Some(v) = b.overlay.get(key) {
                return Some(&v[..]);
            }
            cur = b.parent;
        }
        base_getter(self.pinned_base, key)
    }
}

// the registry cap is part of the same law: forking is cheap, so
// an unbounded branch count is the new exhaustion surface.
struct Registry<'a> {
    branches: HashMap<String, &'a Branch<'a>>,
}

impl<'a> Registry<'a> {
    fn register<'b>(&mut self, b: &'b Branch<'b>) -> Result<(), String> {
        if self.branches.len() >= MAX_BRANCHES {
            return Err("branch limit reached; drop unused branches first".into());
        }
        self.branches.insert(b.name.clone(), b);
        Ok(())
    }
}
"#.to_string(),
            context_notes: Some(r#"Grade B−, decision content, suggestion-only NotBenchable-by-domain (the win axis is fork cost/bytes — an allocation-shape law with no CPU validator host; bench_spec None; the source's own '< 1 ms / 0 bytes of segment data copied' and the 22 µs figure from the verdict are PROVENANCE, never adoptable targets). SOURCE: future-agi/trajectdb pin 9b7ff1a96ddf279cfa58acbcebea02cca4e0d761 (Apache-2.0; clone `.raw/trajectdb` at the pin THIS batch) — src/storage/branching.rs doc comment at `create_branch` verbatim: 'Create a zero-copy Copy-on-Write branch in `< 1 ms` (**0 bytes of segment data copied!**)' + 'Supports branching from `"main"` (when `parent` is `None` or `Some("main")`) OR nested branching from another branch (`parent = Some("exp-a")` -> `"exp-a-v2"`), chaining ancestor segment pins, Merkle lineage, and lightweight overlay deltas cleanly.' The view-resolution contract is the module doc: '**`O(|base| + |overlay|)` View Resolution:** `resolve_branch_view` overlays branch' state over the pinned base; the per-branch overlay caps are named consts (:76-82, 'Maximum overlay spans (live + tombstones) allowed per branch (`100,000`)' and the evaluation-score and custom-table twins), and the registry carries `MAX_BRANCHES` with the typed refusal 'branch limit reached (MAX_BRANCHES = {MAX_BRANCHES}); drop unused branches first' plus the reserved-name refusal 'cannot create reserved root branch `main` (it always exists)'. THE LAW: a fork of a large immutable base costs O(1)-in-base — the child PINS the parent's segments (ancestor segment pins, Merkle lineage for auditability) and owns only a lightweight OVERLAY delta with per-branch row caps; writes land in the overlay (the base is never mutated), reads resolve by falling through overlay-to-base in O(|base| + |overlay|), and nested forks chain their ancestor pins so any depth of experiment shares the SAME base bytes. Because forking is cheap, the fork-count itself becomes the exhaustion surface — the registry cap + per-tenant counting + the reserved-root refusal are part of the same law, not bolt-ons. RUST SHAPE: Arc-shared immutable segments + a parent-chained overlay HashMap + lineage root pins; the O(|base| + |overlay|) resolver walks parent overlays before the base; typed refusals on the caps. REGIME: branch/fork semantics over large immutable bases (agent-trajectory experiments, what-if sims, scene snapshots, document drafts, config variants, the owner-ask vibe-tracing branch-at-tick use — recorded as lane intel in Research 602, the seal branch-by-RECOMPUTE conditions ride the issue-072 promote). ANTI-REGIMES: bases that mutate after fork (CoW pages/cells are the right tool there — this rule owns the PIN-AND-OVERLAY shape for immutable bases); tiny bases where the copy is cheaper than the indirection; write-heavy forks whose overlay would outgrow the base (fork-and-rebuild instead). COMPOSE-CITES (adjudicated in-rule, never merge): entries_83 `restore-via-cow-clone-not-copy` owns the RESTORE-into-a-consumer axis (capability-gated clone-first when a consumer must own writable bytes) — THIS owns the FORK axis (the branch is a persistent object, nobody restores into it); gpu_105 `lazy-rollback-journaled-window-replay` owns the branch-by-RECOMPUTE alternative for deterministic sims (the verdict's own condition: a recomputable stream needs pins, not copies — the two are the fork-vs-recompute pair over the same what-if axis); entries_133/entries_129's retention family owns the offload-custody axes (cited). DEDUP (re-run at authoring HEAD b3daf150): grep `cow.branch|overlay|fork` over src/ → ZERO rule owners (entries_83 is the restore axis, adjudicated above; the sec-family clonefile row is the filesystem-clone transport, cited in entries_83's own notes). UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b604_perf_fixtures.rs f604_r4_zero_copy_fork (the fork carries no base bytes — the overlay is the only owned storage, nested forks chain ancestor pins, writes land in the overlay with the cap refusing, the reserved name and branch-cap refuse typed, reads fall through overlay-chain-to-base). Batch 604 / Plan 597 / Research 602."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
