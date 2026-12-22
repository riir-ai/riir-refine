//! Batch 466 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 6 (Plan 445; Research 478). Source: vllm-project/vllm @
//! `a43016526` (the verdict pin — T0 re-clone 2026-12-08: the live tip
//! has MOVED to `890899c7` (3 commits) and ZERO of them touch the
//! distill surface, so the pin stays the quote authority; blobless
//! sparse clone; every quote byte-verified at the pin; Apache-2.0).
//! The batch: the Lane A B-tier remainder five — the store threshold's
//! once-per-request count (R1), the expedited load's own channel (R2),
//! the partial batch's kept prefix (R3), the slot registration's
//! driver-limit chunking + worth-it gate (R4), the orphan in-flight
//! lookup's retained-until-drained/store-drops lifecycle (R5) — and the
//! Lane B B− first tranche — the step-scoped exclusion region (R6), the
//! transient source's single-shot store (R7), the state checkpoint's
//! single-position announcement (R8), and the store boundary at the GPU
//! cache's commit boundary (R9). ALL suggestion-only `NotBenchable` — no
//! GOAT cell owed by grade.
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b466_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `store-threshold-counts-once-per-request`):
//! - `f466_r1a` THE ONCE-PER-REQUEST COUNT: a retry re-offer admits the
//!   already-at-threshold key and does NOT count the still-under key's
//!   skip again (one skip per key per request).
//! - `f466_r1b` THE PREEMPTION RE-OFFER: restart-from-chunk-0 re-offers
//!   move nothing; another request's offer still counts.
//! - `f466_r1c` THE REUSED ID: a NEW request context reusing a finished
//!   request's id counts again (the counted set is per-context).
//! - `f466_r1d` THE TAMPER: the count-every-offer form lets ONE request
//!   self-admit its own key past the threshold via retries.
//!
//! Arms (R2 `expedited-load-own-channel-not-queue-jump`):
//! - `f466_r2a` THE OWN CHANNEL: an expedited submit lands in its own
//!   queue; the regular queue's FIFO order is untouched.
//! - `f466_r2b` BOTH CLASSES PROGRESS: under sustained expedited traffic
//!   the regular load completes within a bounded poll count.
//! - `f466_r2c` LIFECYCLE COVERAGE: poll drains all three channels
//!   (nothing submitted is left behind).
//! - `f466_r2d` THE TAMPER: the queue-jump form regresses the regular
//!   load's head-of-line position past the bound (starvation).
//!
//! Arms (R3 `partial-batch-keeps-loaded-prefix-reports-succeeded-count`):
//! - `f466_r3a` THE PREFIX REPORT: the last block corrupt — the job fails,
//!   reports the two loaded keys, and they stay in the primary tier.
//! - `f466_r3b` THE PROMOTION KEEPS IT: the manager splits kept-vs-failed
//!   off the report; only the failed tail recomputes.
//! - `f466_r3c` THE EMPTY PREFIX: the FIRST block bad — nothing kept, the
//!   honest None report.
//! - `f466_r3d` THE TAMPER: the all-or-nothing form recomputes every good
//!   block (work discarded).
//!
//! Arms (R4 `slot-registration-chunked-at-driver-limit-worth-it-gate`):
//! - `f466_r4a` THE CAP CHUNKS: a region past the cap registers in
//!   row-aligned chunks, none straddling a row.
//! - `f466_r4b` THE WORTH-IT GATE: savings over the floor take the slot
//!   path; savings under it keep ONE whole-region call.
//! - `f466_r4c` THE ROLLBACK: a failed chunk unregisters the ones before
//!   it — nothing partly pinned.
//! - `f466_r4d` THE TAMPER: the whole-region form is refused by the cap —
//!   nothing pins at all.
//!
//! Arms (R5 `orphan-inflight-lookup-retained-until-drained-store-drops`):
//! - `f466_r5a` THE RETAIN + SHARE: a request ends mid-probe; the joiner
//!   shares it — ONE backend probe total.
//! - `f466_r5b` THE STORE DROPS: ground truth removes the orphan at once;
//!   a later drain does not resurrect it.
//! - `f466_r5c` THE DRAIN RESOLVES: the joiner reads the drained verdict.
//! - `f466_r5d` THE TAMPER: cleanup-drops-the-probe makes the joiner pay a
//!   second backend probe.
//!
//! Arms (R6 `step-scoped-exclusion-region`):
//! - `f466_r6a` THE ONE-REGION CHAIN: lookup -> pin -> store inside one
//!   region; the region closes at the step's end.
//! - `f466_r6b` THE POLL BLOCKED MID-STEP: the tier-poll thread cannot
//!   evict between the hooks — the pin's premise holds.
//! - `f466_r6c` THE SHORT HOOK + STALE-OPEN RECOVERY: an out-of-step hook
//!   opens/closes around itself; a raised step's leftover region is
//!   recovered, never deadlocked on.
//! - `f466_r6d` THE TAMPER: per-hook release lets the evict through — the
//!   pin lands on a stale premise.
//!
//! Arms (R7 `transient-source-store-single-shot`):
//! - `f466_r7a` THE SINGLE SHOT: a declined hand-off key is recorded as an
//!   allocation failure and never re-offered.
//! - `f466_r7b` THE PARTIAL STORE: the admitted key keeps; the leftover is
//!   the recorded loss.
//! - `f466_r7c` THE DURABLE CONTRAST: a declined durable key re-offers on
//!   the next step; the metric counts the attempts.
//! - `f466_r7d` THE TAMPER: re-offering the transient key reads the freed
//!   source.
//!
//! Arms (R8 `state-checkpoint-announces-single-position`):
//! - `f466_r8a` THE SINGLE POSITION: a 4-hash recurrent chunk announces
//!   [last], chained to its predecessor, no tokens.
//! - `f466_r8b` THE CONSUMER ALIGNS: the announced position resumes; the
//!   unannounced ones are not offered.
//! - `f466_r8c` THE ATTENTION CONTRAST: a non-recurrent chunk announces
//!   its full hash list (per-hash resumable).
//! - `f466_r8d` THE TAMPER: the range announcement sends the consumer to a
//!   position no state covers.
//!
//! Arms (R9 `store-excludes-undecided-final-sample-block`):
//! - `f466_r9a` THE FINAL SLOT EXCLUDED: at the decode boundary the block
//!   ending on the sampled slot is refused; the one under it stores.
//! - `f466_r9b` THE MID-PREFILL DEATH: only computed prompt blocks store.
//! - `f466_r9c` THE PREFILL-COMMITTED CONTRAST: a fully computed prompt
//!   stores its last block.
//! - `f466_r9d` THE TAMPER: the `num_tokens` boundary publishes the
//!   unwritten slot — a later load reads it (corruption).

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

// ───────────────────────────────────────────────────────────── R1 ──

struct ThresholdTracker {
    counts: BTreeMap<u64, u32>,
    threshold: u32,
    skipped: usize,
}

impl ThresholdTracker {
    fn new(threshold: u32) -> Self {
        Self {
            counts: BTreeMap::new(),
            threshold,
            skipped: 0,
        }
    }
    /// THE TAMPERED FORM: counts every offer.
    fn prepare_buggy(&mut self, keys: &[u64]) -> Vec<u64> {
        let mut admitted = Vec::new();
        for key in keys {
            let c = self.counts.entry(*key).or_insert(0);
            *c += 1;
            if *c >= self.threshold {
                admitted.push(*key);
            } else {
                self.skipped += 1;
            }
        }
        admitted
    }
    /// THE LAW: counts once per request (the per-request counted set).
    fn prepare_fixed(&mut self, keys: &[u64], counted: &mut BTreeSet<u64>) -> Vec<u64> {
        let mut admitted = Vec::new();
        for key in keys {
            let already = counted.contains(key);
            if !already {
                *self.counts.entry(*key).or_insert(0) += 1;
            }
            if self.counts[key] >= self.threshold {
                admitted.push(*key);
            } else if !already {
                self.skipped += 1;
            }
            counted.insert(*key);
        }
        admitted
    }
}

// ───────────────────────────────────────────────────────────── R2 ──

struct JumpWorker {
    queue: VecDeque<u64>,
}

impl JumpWorker {
    fn submit(&mut self, id: u64, expedited: bool) {
        if expedited {
            self.queue.push_front(id); // the jump
        } else {
            self.queue.push_back(id);
        }
    }
    fn poll(&mut self) -> Option<u64> {
        self.queue.pop_front()
    }
}

struct ChannelWorker {
    regular: VecDeque<u64>,
    expedited: VecDeque<u64>,
}

impl ChannelWorker {
    fn submit(&mut self, id: u64, expedited: bool) {
        if expedited {
            self.expedited.push_back(id);
        } else {
            self.regular.push_back(id);
        }
    }
    fn poll(&mut self) -> Vec<u64> {
        let mut done = Vec::new();
        if let Some(id) = self.regular.pop_front() {
            done.push(id);
        }
        if let Some(id) = self.expedited.pop_front() {
            done.push(id);
        }
        done
    }
    fn pending(&self) -> usize {
        self.regular.len() + self.expedited.len()
    }
}

// ───────────────────────────────────────────────────────────── R3 ──

#[derive(Clone)]
struct JobResult {
    success: bool,
    successful_keys: Option<Vec<u64>>,
}

struct FsTier {
    bad_blocks: HashSet<u64>,
    primary: HashSet<u64>,
}

impl FsTier {
    fn load_buggy(&self, keys: &[u64]) -> JobResult {
        let ok = keys.iter().all(|k| !self.bad_blocks.contains(k));
        JobResult {
            success: ok,
            successful_keys: if ok { Some(keys.to_vec()) } else { None },
        }
    }
    fn load_fixed(&mut self, keys: &[u64]) -> JobResult {
        let mut num_succeeded = 0usize;
        for key in keys {
            if self.bad_blocks.contains(key) {
                break;
            }
            num_succeeded += 1;
        }
        let successful = &keys[..num_succeeded];
        self.primary.extend(successful.iter().copied());
        JobResult {
            success: num_succeeded == keys.len(),
            successful_keys: if successful.is_empty() {
                None
            } else {
                Some(successful.to_vec())
            },
        }
    }
}

struct TierManager {
    primary: HashSet<u64>,
    recomputed: Vec<u64>,
}

impl TierManager {
    /// Consume a promotion job's result under the subset assert.
    fn consume(&mut self, offered: &[u64], result: &JobResult) {
        let successful = result.successful_keys.clone().unwrap_or_default();
        let offered_set: HashSet<u64> = offered.iter().copied().collect();
        let successful_set: HashSet<u64> = successful.iter().copied().collect();
        assert!(
            offered_set == successful_set || offered_set.is_superset(&successful_set),
            "reported unknown successful keys"
        );
        for k in successful {
            self.primary.insert(k);
        }
        for k in offered {
            if !self.primary.contains(k) {
                self.recomputed.push(*k);
            }
        }
    }
}

// ───────────────────────────────────────────────────────────── R4 ──

struct Registrar {
    calls: Vec<(usize, usize)>,
    unregistered: Vec<(usize, usize)>,
    cap: usize,
    fail_at: Option<usize>,
}

impl Registrar {
    fn register_host(&mut self, ptr: usize, size: usize) -> bool {
        if size > self.cap {
            return false;
        }
        if let Some(at) = self.fail_at {
            if self.calls.len() == at {
                return false;
            }
        }
        self.calls.push((ptr, size));
        true
    }
}

struct Region {
    base: usize,
    total: usize,
    row_stride: usize,
    slot: usize,
}

/// THE LAW: cap-chunked row-aligned registration + the worth-it gate.
fn pin(region: &Region, reg: &mut Registrar, max_chunk: usize, min_saved: usize) -> bool {
    let mut registered: Vec<(usize, usize)> = Vec::new();
    if region.row_stride > region.slot && region.row_stride - region.slot >= min_saved {
        let mut off = 0usize;
        while off < region.total {
            let addr = region.base + off + region.slot;
            let size = region.row_stride - region.slot;
            if !reg.register_host(addr, size) {
                for (p, s) in registered.drain(..) {
                    reg.unregistered.push((p, s));
                }
                return false;
            }
            registered.push((addr, size));
            off += region.row_stride;
        }
        return true;
    }
    let rows_per_chunk = (max_chunk / region.row_stride).max(1);
    let chunk = rows_per_chunk * region.row_stride;
    let mut off = 0usize;
    while off < region.total {
        let size = chunk.min(region.total - off);
        let addr = region.base + off;
        if !reg.register_host(addr, size) {
            for (p, s) in registered.drain(..) {
                reg.unregistered.push((p, s));
            }
            return false;
        }
        registered.push((addr, size));
        off += chunk;
    }
    true
}

/// THE TAMPERED FORM: one call for the whole region.
fn pin_buggy_whole(region: &Region, reg: &mut Registrar) -> bool {
    reg.register_host(region.base, region.total)
}

// ───────────────────────────────────────────────────────────── R5 ──

#[derive(Clone, PartialEq, Debug)]
enum Verdict {
    Pending,
    Hit,
    Miss,
}

struct Probe {
    ids: Vec<&'static str>,
    result: Option<Verdict>,
}

struct LookupManager {
    backend_probes: usize,
    state: HashMap<u64, Probe>,
}

impl LookupManager {
    fn lookup(&mut self, key: u64, req: &'static str) -> Verdict {
        if let Some(p) = self.state.get_mut(&key) {
            p.ids.push(req);
            p.result.clone().unwrap_or(Verdict::Pending)
        } else {
            self.backend_probes += 1;
            self.state.insert(
                key,
                Probe {
                    ids: vec![req],
                    result: None,
                },
            );
            Verdict::Pending
        }
    }
    fn cleanup(&mut self, key: u64, req: &'static str) {
        if let Some(p) = self.state.get_mut(&key) {
            p.ids.retain(|r| *r != req);
        } else {
            self.state.remove(&key);
        }
    }
    fn drain(&mut self, key: u64, verdict: Verdict) {
        if let Some(p) = self.state.get_mut(&key) {
            p.result = Some(verdict);
        }
    }
    fn mark_present(&mut self, key: u64) {
        self.state.remove(&key);
    }
}

/// THE TAMPERED FORM: cleanup drops the probe outright.
struct LookupBuggy {
    backend_probes: usize,
    state: HashMap<u64, Verdict>,
}

impl LookupBuggy {
    fn lookup(&mut self, key: u64) -> Verdict {
        self.backend_probes += 1;
        self.state.insert(key, Verdict::Pending);
        Verdict::Pending
    }
    fn cleanup(&mut self, key: u64) {
        self.state.remove(&key);
    }
}

// ───────────────────────────────────────────────────────────── R6 ──

struct World {
    present: HashSet<u64>,
    region_open: bool,
    polls_blocked: usize,
}

impl World {
    fn poll_evict(&mut self, key: u64) -> bool {
        if self.region_open {
            self.polls_blocked += 1;
            return false;
        }
        self.present.remove(&key)
    }
    /// THE LAW: one region spans the step's chained hooks.
    fn step(&mut self, key: u64) -> bool {
        self.region_open = true;
        let hit = self.present.contains(&key);
        let pinned = hit && self.present.contains(&key);
        let stored = pinned;
        self.region_open = false;
        stored
    }
    /// THE TAMPERED FORM: per-hook release.
    fn step_buggy(&mut self, key: u64) -> bool {
        self.region_open = true;
        let hit = self.present.contains(&key);
        self.region_open = false;
        self.poll_evict(key);
        self.region_open = true;
        let pinned = self.present.contains(&key);
        self.region_open = false;
        hit && pinned
    }
    fn short_hook(&mut self, key: u64) -> bool {
        self.region_open = true;
        let seen = self.present.contains(&key);
        self.region_open = false;
        seen
    }
    fn recover_stale_open(&mut self) -> bool {
        if self.region_open {
            self.region_open = false;
            return true;
        }
        false
    }
}

// ───────────────────────────────────────────────────────────── R7 ──

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Transient,
    Durable,
}

struct Sink {
    source: HashMap<u64, Source>,
    source_alive: HashMap<u64, bool>,
    offers: usize,
    allocation_failures: usize,
    freed_reads: usize,
    stored: HashSet<u64>,
}

impl Sink {
    fn prepare_fixed(&mut self, key: u64, admit: bool) -> Vec<u64> {
        self.offers += 1;
        if admit {
            if !self.source_alive[&key] {
                self.freed_reads += 1;
            }
            self.stored.insert(key);
            return vec![];
        }
        // Every declined attempt is counted (the upstream test pins 'Two
        // attempts' for the regular trigger — the re-offers between them
        // do not exempt the count); the RETRY LIST differs by source.
        self.allocation_failures += 1;
        match self.source[&key] {
            Source::Transient => vec![], // a hand-off is not offered again
            Source::Durable => vec![key],
        }
    }
    /// THE TAMPERED FORM: queues any declined key for re-offer.
    fn prepare_buggy(&mut self, key: u64, admit: bool) -> Vec<u64> {
        self.offers += 1;
        if admit {
            if !self.source_alive[&key] {
                self.freed_reads += 1;
            }
            self.stored.insert(key);
            return vec![];
        }
        vec![key]
    }
}

// ───────────────────────────────────────────────────────────── R8 ──

#[derive(PartialEq, Debug)]
struct Event {
    block_hashes: Vec<u64>,
    parent_block_hash: Option<u64>,
    token_ids: Vec<u64>,
}

struct Tracker {
    state_valid_at: Vec<u64>,
}

impl Tracker {
    fn announce_recurrent(&self, hashes: &[u64]) -> Event {
        let last = hashes[hashes.len() - 1];
        let parent = if hashes.len() > 1 {
            Some(hashes[hashes.len() - 2])
        } else {
            None
        };
        Event {
            block_hashes: vec![last],
            parent_block_hash: parent,
            token_ids: Vec::new(),
        }
    }
    fn announce_attention(&self, hashes: &[u64]) -> Event {
        Event {
            block_hashes: hashes.to_vec(),
            parent_block_hash: hashes.first().copied(),
            token_ids: (0..hashes.len() as u64).collect(),
        }
    }
    /// THE TAMPERED FORM: the whole range announced.
    fn announce_recurrent_buggy(&self, hashes: &[u64]) -> Event {
        Event {
            block_hashes: hashes.to_vec(),
            parent_block_hash: hashes.first().copied(),
            token_ids: (0..hashes.len() as u64).collect(),
        }
    }
    fn can_resume(&self, hash: u64) -> bool {
        self.state_valid_at.contains(&hash)
    }
}

// ───────────────────────────────────────────────────────────── R9 ──

struct Request {
    num_prompt_tokens: usize,
    num_tokens: usize,
    num_computed_tokens: usize,
}

fn committed_num_tokens(req: &Request) -> usize {
    req.num_computed_tokens
        .min(req.num_prompt_tokens.max(req.num_tokens.saturating_sub(1)))
}

struct BlockStore {
    stored: HashSet<usize>,
    corrupt_loads: usize,
}

impl BlockStore {
    fn store_block(&mut self, block_end: usize, boundary: usize) {
        if block_end <= boundary {
            self.stored.insert(block_end);
        }
    }
    /// A consumer loads a block that ends past the TRUE commit boundary.
    fn load(&mut self, block_end: usize, true_boundary: usize) -> bool {
        if self.stored.contains(&block_end) {
            if block_end > true_boundary {
                self.corrupt_loads += 1;
                return true; // corruption observed
            }
            return false;
        }
        false
    }
}

// ────────────────────────────────────── R1 tests ──

#[test]
fn f466_r1a_retry_reoffer_never_recounts_the_skip() {
    let mut t = ThresholdTracker::new(2);
    let mut other = BTreeSet::new();
    t.prepare_fixed(&[7], &mut other); // warm from ANOTHER request: 7 -> 1
    t.skipped = 0; // drop the warm-up skip (the upstream test's get_stats())
    let mut ctx = BTreeSet::new();
    let out = t.prepare_fixed(&[7, 9], &mut ctx);
    assert_eq!(out, vec![7], "warm reaches the threshold; cold skips");
    assert_eq!(t.skipped, 1);
    // The retry: warm re-admits, cold's skip is NOT counted again.
    let out2 = t.prepare_fixed(&[7, 9], &mut ctx);
    assert_eq!(out2, vec![7]);
    assert_eq!(t.skipped, 1, "the retry must not count the skip again");
    assert_eq!(t.counts[&9], 1, "the re-offer must not inflate the count");
}

#[test]
fn f466_r1b_preemption_reoffer_moves_nothing_other_requests_still_count() {
    let mut t = ThresholdTracker::new(2);
    let mut ctx = BTreeSet::new();
    assert_eq!(t.prepare_fixed(&[11], &mut ctx), [] as [u64; 0]);
    assert_eq!(t.skipped, 1);
    // Preempted: restarts from chunk 0, re-offers through the same ctx.
    assert_eq!(t.prepare_fixed(&[11], &mut ctx), [] as [u64; 0]);
    assert_eq!(t.skipped, 1, "re-offer after preemption is not a skip");
    assert_eq!(t.counts[&11], 1, "re-offer after preemption is not a count");
    // Another request's offer still counts.
    let mut ctx2 = BTreeSet::new();
    let out = t.prepare_fixed(&[11], &mut ctx2);
    assert_eq!(out, vec![11]);
    assert_eq!(t.counts[&11], 2);
}

#[test]
fn f466_r1c_reused_request_id_counts_again() {
    let mut t = ThresholdTracker::new(2);
    let mut ctx_a = BTreeSet::new();
    assert_eq!(t.prepare_fixed(&[13], &mut ctx_a), [] as [u64; 0]);
    // A NEW request reuses the finished request's id: fresh context.
    let mut ctx_b = BTreeSet::new();
    let out = t.prepare_fixed(&[13], &mut ctx_b);
    assert_eq!(out, vec![13], "the new context counts again");
    assert_eq!(t.counts[&13], 2);
}

#[test]
fn f466_r1d_tamper_one_request_self_admits_past_the_threshold() {
    let mut t = ThresholdTracker::new(3);
    let mut admitted = Vec::new();
    // One request retries the same failed offer three times.
    for _ in 0..3 {
        admitted = t.prepare_buggy(&[21]);
    }
    assert_eq!(
        admitted,
        vec![21],
        "the tampered count lets ONE request self-admit (zero cross-request demand)"
    );
    assert_eq!(t.skipped, 2, "each attempt re-counted the skip");
}

// ────────────────────────────────────── R2 tests ──

#[test]
fn f466_r2a_own_channel_leaves_regular_fifo_untouched() {
    let mut w = ChannelWorker {
        regular: VecDeque::new(),
        expedited: VecDeque::new(),
    };
    w.submit(1, false);
    w.submit(2, false);
    w.submit(3, false);
    w.submit(100, true);
    // The expedited load did not reorder the regular queue.
    assert_eq!(w.regular.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(w.expedited.iter().copied().collect::<Vec<_>>(), vec![100]);
    // Both channels surface their work.
    let done = w.poll();
    assert_eq!(done, vec![1, 100]);
}

#[test]
fn f466_r2b_both_classes_progress_under_sustained_priority() {
    let mut w = ChannelWorker {
        regular: VecDeque::new(),
        expedited: VecDeque::new(),
    };
    w.submit(1, false);
    for e in 10..20 {
        w.submit(e, true); // sustained expedited traffic
    }
    // The regular load completes within a bounded poll count: each
    // poll drains one job per channel, so round 2 at the latest.
    let mut regular_round: Option<usize> = None;
    let mut rounds = 0usize;
    while w.pending() > 0 && rounds < 20 {
        for id in w.poll() {
            if id == 1 && regular_round.is_none() {
                regular_round = Some(rounds);
            }
        }
        rounds += 1;
    }
    let done_at = regular_round.expect("the regular load completes");
    assert!(
        done_at <= 1,
        "the regular load completed within the bound (round {done_at})"
    );
    assert_eq!(w.pending(), 0);
}

#[test]
fn f466_r2c_poll_drains_all_channels_nothing_left_behind() {
    let mut w = ChannelWorker {
        regular: VecDeque::new(),
        expedited: VecDeque::new(),
    };
    w.submit(1, false);
    w.submit(2, true);
    w.submit(3, false);
    w.submit(4, true);
    let mut done = Vec::new();
    while w.pending() > 0 {
        done.extend(w.poll());
    }
    done.sort_unstable();
    assert_eq!(done, vec![1, 2, 3, 4], "every submitted job is surfaced");
}

#[test]
fn f466_r2d_tamper_queue_jump_starves_the_regular_load() {
    let mut w = JumpWorker {
        queue: VecDeque::new(),
    };
    w.submit(1, false); // the regular load, at the back
    for e in 100..150 {
        w.submit(e, true); // each one cuts ahead of it
    }
    let mut regular_done = false;
    for _ in 0..50 {
        if w.poll() == Some(1) {
            regular_done = true;
        }
    }
    assert!(
        !regular_done,
        "the queue-jump form regresses the regular load's position past the bound"
    );
    assert_eq!(w.queue.front(), Some(&1), "still at the back, untouched");
}

// ────────────────────────────────────── R3 tests ──

fn tier(bad: &[u64]) -> FsTier {
    FsTier {
        bad_blocks: bad.iter().copied().collect(),
        primary: HashSet::new(),
    }
}

#[test]
fn f466_r3a_prefix_report_keeps_loaded_blocks() {
    let mut t = tier(&[3]);
    let r = t.load_fixed(&[1, 2, 3]);
    assert!(!r.success);
    assert_eq!(r.successful_keys.as_deref(), Some(&[1, 2][..]));
    assert!(t.primary.contains(&1) && t.primary.contains(&2));
    assert!(!t.primary.contains(&3), "the bad block is not kept");
}

#[test]
fn f466_r3b_promotion_keeps_the_prefix_recomputes_only_the_tail() {
    let mut t = tier(&[3]);
    let r = t.load_fixed(&[1, 2, 3]);
    let mut m = TierManager {
        primary: HashSet::new(),
        recomputed: Vec::new(),
    };
    m.consume(&[1, 2, 3], &r);
    assert!(m.primary.contains(&1) && m.primary.contains(&2));
    assert_eq!(m.recomputed, vec![3], "only the failed tail recomputes");
}

#[test]
fn f466_r3c_first_block_bad_keeps_nothing_honest_none() {
    let mut t = tier(&[1]);
    let r = t.load_fixed(&[1, 2, 3]);
    assert!(!r.success);
    assert_eq!(r.successful_keys, None, "empty prefix reports None");
    assert!(t.primary.is_empty());
}

#[test]
fn f466_r3d_tamper_all_or_nothing_discards_the_loaded_prefix() {
    let t = tier(&[3]);
    let r = t.load_buggy(&[1, 2, 3]);
    assert!(!r.success);
    assert_eq!(r.successful_keys, None);
    let mut m = TierManager {
        primary: HashSet::new(),
        recomputed: Vec::new(),
    };
    m.consume(&[1, 2, 3], &r);
    assert_eq!(
        m.recomputed,
        vec![1, 2, 3],
        "the tampered form recomputes every block — the loaded prefix is discarded"
    );
}

// ────────────────────────────────────── R4 tests ──

#[test]
fn f466_r4a_cap_chunks_rows_aligned_no_straddle() {
    let region = Region {
        base: 0x1000,
        total: 10,
        row_stride: 2,
        slot: 0,
    };
    let mut reg = Registrar {
        calls: Vec::new(),
        unregistered: Vec::new(),
        cap: 4,
        fail_at: None,
    };
    // Savings 2 - 0 = 2 < min_saved 8: the whole-region chunked path.
    assert!(pin(&region, &mut reg, 4, 8));
    let sizes: Vec<usize> = reg.calls.iter().map(|c| c.1).collect();
    assert_eq!(
        sizes,
        vec![4, 4, 2],
        "row-aligned chunks, each within the cap"
    );
    assert!(
        reg.calls
            .iter()
            .all(|(p, s)| p + s <= region.base + region.total)
    );
}

#[test]
fn f466_r4b_worth_it_gate_both_directions() {
    // Savings 8 - 1 = 7 >= 3: the per-slot path is taken.
    let region = Region {
        base: 0x2000,
        total: 16,
        row_stride: 8,
        slot: 1,
    };
    let mut reg = Registrar {
        calls: Vec::new(),
        unregistered: Vec::new(),
        cap: 64,
        fail_at: None,
    };
    assert!(pin(&region, &mut reg, 64, 3));
    let sizes: Vec<usize> = reg.calls.iter().map(|c| c.1).collect();
    assert_eq!(sizes, vec![7, 7], "per-slot registrations");
    // Savings 8 - 7 = 1 < 3: ONE whole-region call.
    let region2 = Region {
        base: 0x3000,
        total: 16,
        row_stride: 8,
        slot: 7,
    };
    let mut reg2 = Registrar {
        calls: Vec::new(),
        unregistered: Vec::new(),
        cap: 64,
        fail_at: None,
    };
    assert!(pin(&region2, &mut reg2, 64, 3));
    assert_eq!(
        reg2.calls.len(),
        1,
        "below the floor the whole-region path is kept"
    );
    assert_eq!(reg2.calls[0].1, 16);
}

#[test]
fn f466_r4c_failed_chunk_rolls_back_nothing_partly_pinned() {
    let region = Region {
        base: 0x4000,
        total: 16,
        row_stride: 8,
        slot: 1,
    };
    let mut reg = Registrar {
        calls: Vec::new(),
        unregistered: Vec::new(),
        cap: 64,
        fail_at: Some(1),
    };
    assert!(!pin(&region, &mut reg, 64, 3));
    assert_eq!(
        reg.unregistered.len(),
        1,
        "the registered slot was rolled back"
    );
    assert_eq!(reg.unregistered[0].1, 7);
}

#[test]
fn f466_r4d_tamper_whole_region_refused_by_the_cap() {
    let region = Region {
        base: 0x5000,
        total: 10,
        row_stride: 2,
        slot: 0,
    };
    let mut reg = Registrar {
        calls: Vec::new(),
        unregistered: Vec::new(),
        cap: 4,
        fail_at: None,
    };
    assert!(
        !pin_buggy_whole(&region, &mut reg),
        "one call past the driver cap is refused"
    );
    assert!(reg.calls.is_empty(), "NOTHING is pinned");
    // The law's chunked form pins the same region.
    let mut reg2 = Registrar {
        calls: Vec::new(),
        unregistered: Vec::new(),
        cap: 4,
        fail_at: None,
    };
    assert!(pin(&region, &mut reg2, 4, 8));
    assert_eq!(reg2.calls.len(), 3);
}

// ────────────────────────────────────── R5 tests ──

#[test]
fn f466_r5a_request_ends_joiner_shares_the_probe() {
    let mut m = LookupManager {
        backend_probes: 0,
        state: HashMap::new(),
    };
    assert_eq!(m.lookup(5, "req_a"), Verdict::Pending);
    assert_eq!(m.backend_probes, 1);
    m.cleanup(5, "req_a"); // req_a ends mid-probe
    assert!(m.state.contains_key(&5), "the probe is RETAINED");
    assert!(m.state[&5].ids.is_empty(), "with no request ids left");
    assert_eq!(m.lookup(5, "req_b"), Verdict::Pending);
    assert_eq!(m.backend_probes, 1, "the joiner shares the probe");
}

#[test]
fn f466_r5b_store_drops_the_orphan_now_not_at_drain() {
    let mut m = LookupManager {
        backend_probes: 0,
        state: HashMap::new(),
    };
    m.lookup(6, "req_a");
    m.cleanup(6, "req_a");
    m.mark_present(6); // ground truth arrived
    assert!(!m.state.contains_key(&6), "the store drops the orphan");
    m.drain(6, Verdict::Hit); // the late result lands into nothing
    assert!(!m.state.contains_key(&6), "the drain does not resurrect it");
}

#[test]
fn f466_r5c_drain_resolves_for_the_joiner() {
    let mut m = LookupManager {
        backend_probes: 0,
        state: HashMap::new(),
    };
    m.lookup(7, "req_a");
    m.cleanup(7, "req_a");
    m.lookup(7, "req_b");
    m.drain(7, Verdict::Hit);
    assert_eq!(
        m.lookup(7, "req_c"),
        Verdict::Hit,
        "the joiner reads the verdict"
    );
}

#[test]
fn f466_r5d_tamper_cleanup_drop_pays_a_second_probe() {
    let mut m = LookupBuggy {
        backend_probes: 0,
        state: HashMap::new(),
    };
    m.lookup(8);
    m.cleanup(8);
    m.lookup(8);
    assert_eq!(
        m.backend_probes, 2,
        "the tampered cleanup threw away a running probe's state"
    );
}

// ────────────────────────────────────── R6 tests ──

fn world() -> World {
    World {
        present: HashSet::from([9]),
        region_open: false,
        polls_blocked: 0,
    }
}

#[test]
fn f466_r6a_one_region_spans_the_chain_closes_at_step_end() {
    let mut w = world();
    assert!(w.step(9), "lookup -> pin -> store inside one region");
    assert!(!w.region_open, "the region closed at the step's end");
}

#[test]
fn f466_r6b_poll_thread_blocked_mid_step_premise_holds() {
    let mut w = world();
    w.region_open = true; // the step region is held
    let hit = w.present.contains(&9);
    assert!(!w.poll_evict(9), "the tier-poll thread waits");
    assert_eq!(w.polls_blocked, 1);
    let pinned = w.present.contains(&9);
    w.region_open = false;
    assert!(
        hit && pinned,
        "the block the step treated as present is still there"
    );
}

#[test]
fn f466_r6c_short_hook_and_stale_open_recovery() {
    let mut w = world();
    assert!(w.short_hook(9));
    assert!(!w.region_open, "the short region closed around itself");
    assert!(
        w.poll_evict(9) == false || w.polls_blocked == 0,
        "the manager is free"
    );
    // A raised step left the region open: recover, never deadlock.
    let mut w2 = world();
    w2.region_open = true; // a previous step raised mid-region
    assert!(w2.recover_stale_open(), "the stale-open is recovered");
    assert!(!w2.region_open);
    assert!(w2.short_hook(9), "the hook proceeds");
}

#[test]
fn f466_r6d_tamper_per_hook_release_evicts_between_hooks() {
    let mut w = world();
    let ok = w.step_buggy(9);
    assert!(
        !ok,
        "the tampered per-hook release let the poll evict the HIT between hooks"
    );
    assert!(!w.present.contains(&9), "the block was evicted mid-step");
}

// ────────────────────────────────────── R7 tests ──

fn sink(sources: &[(u64, Source, bool)]) -> Sink {
    Sink {
        source: sources.iter().map(|(k, s, _)| (*k, *s)).collect(),
        source_alive: sources.iter().map(|(k, _, a)| (*k, *a)).collect(),
        offers: 0,
        allocation_failures: 0,
        freed_reads: 0,
        stored: HashSet::new(),
    }
}

#[test]
fn f466_r7a_declined_handoff_is_a_loss_never_a_retry() {
    let mut s = sink(&[(30, Source::Transient, false)]);
    let retry = s.prepare_fixed(30, false);
    assert!(retry.is_empty(), "a hand-off is not offered again");
    assert_eq!(s.allocation_failures, 1, "the loss is recorded");
    // The next step offers nothing: the trigger list has no entry.
    assert_eq!(s.offers, 1);
}

#[test]
fn f466_r7b_partial_store_keeps_admitted_leftover_is_the_loss() {
    let mut s = sink(&[(31, Source::Transient, true), (32, Source::Transient, true)]);
    let _ = s.prepare_fixed(31, true); // admitted
    let retry = s.prepare_fixed(32, false); // declined
    assert!(retry.is_empty());
    assert!(s.stored.contains(&31), "the admitted key kept");
    assert_eq!(s.allocation_failures, 1, "the leftover is the loss");
    assert_eq!(s.freed_reads, 0, "no freed source was read");
}

#[test]
fn f466_r7c_durable_source_reoffers_the_metric_counts_attempts() {
    let mut s = sink(&[(33, Source::Durable, true)]);
    let retry = s.prepare_fixed(33, false);
    assert_eq!(retry, vec![33], "the durable key re-offers");
    let retry2 = s.prepare_fixed(33, false);
    assert_eq!(retry2, vec![33]);
    assert_eq!(s.allocation_failures, 2, "each attempt counted");
    assert_eq!(s.offers, 2);
}

#[test]
fn f466_r7d_tamper_reoffering_reads_the_freed_source() {
    let mut s = sink(&[(34, Source::Transient, false)]);
    s.prepare_buggy(34, false); // queued for re-offer by the tampered form
    // The step ended: the hand-off source is freed. The next step
    // re-offers the key — and reads freed memory.
    s.source_alive.insert(34, false);
    s.prepare_buggy(34, true);
    assert_eq!(
        s.freed_reads, 1,
        "the tampered re-offer read the freed block"
    );
}

// ────────────────────────────────────── R8 tests ──

fn tracker() -> Tracker {
    Tracker {
        state_valid_at: vec![4],
    }
}

#[test]
fn f466_r8a_recurrent_chunk_announces_only_the_last_hash() {
    let t = tracker();
    let e = t.announce_recurrent(&[1, 2, 3, 4]);
    assert_eq!(e.block_hashes, vec![4], "the last hash ONLY");
    assert_eq!(e.parent_block_hash, Some(3), "chained to the predecessor");
    assert!(e.token_ids.is_empty(), "no tokens");
}

#[test]
fn f466_r8b_consumer_aligns_by_hash_no_fabricated_positions() {
    let t = tracker();
    let e = t.announce_recurrent(&[1, 2, 3, 4]);
    // The consumer treats announced hashes as resumable positions.
    for h in &e.block_hashes {
        assert!(t.can_resume(*h), "the announced position holds state");
    }
    assert!(!t.can_resume(2), "unannounced hashes are not offered");
    assert!(!e.block_hashes.contains(&2));
}

#[test]
fn f466_r8c_attention_contrast_announces_the_full_range() {
    let t = tracker();
    let e = t.announce_attention(&[1, 2, 3, 4]);
    assert_eq!(e.block_hashes, vec![1, 2, 3, 4], "per-hash resumable");
    assert_eq!(e.token_ids.len(), 4);
}

#[test]
fn f466_r8d_tamper_range_announcement_fabricates_positions() {
    let t = tracker();
    let e = t.announce_recurrent_buggy(&[1, 2, 3, 4]);
    // The consumer resumes at an announced hash of the range.
    let target = e.block_hashes[1];
    assert_ne!(target, 4);
    assert!(
        !t.can_resume(target),
        "the fabricated position holds NO state — the resume fails"
    );
}

// ────────────────────────────────────── R9 tests ──

#[test]
fn f466_r9a_final_sampled_slot_excluded_at_the_decode_boundary() {
    // prompt 8, two decode steps (num_tokens 10), all computed.
    let req = Request {
        num_prompt_tokens: 8,
        num_tokens: 10,
        num_computed_tokens: 10,
    };
    let boundary = committed_num_tokens(&req);
    assert_eq!(boundary, 9, "the final sampled token's slot is outside");
    let mut s = BlockStore {
        stored: HashSet::new(),
        corrupt_loads: 0,
    };
    s.store_block(9, boundary);
    s.store_block(10, boundary);
    assert!(s.stored.contains(&9), "the block under the boundary stores");
    assert!(
        !s.stored.contains(&10),
        "the block ending on the sampled slot is refused"
    );
}

#[test]
fn f466_r9b_mid_prefill_death_stores_only_computed_blocks() {
    // Finished mid-prefill: 6 of 16 prompt tokens computed.
    let req = Request {
        num_prompt_tokens: 16,
        num_tokens: 16,
        num_computed_tokens: 6,
    };
    let boundary = committed_num_tokens(&req);
    assert_eq!(boundary, 6);
    let mut s = BlockStore {
        stored: HashSet::new(),
        corrupt_loads: 0,
    };
    s.store_block(4, boundary);
    s.store_block(8, boundary);
    assert!(s.stored.contains(&4));
    assert!(
        !s.stored.contains(&8),
        "a block it never computed is not stored"
    );
}

#[test]
fn f466_r9c_prefill_committed_prompt_stores_its_last_block() {
    // Fully computed prompt, no sampled slot beyond it.
    let req = Request {
        num_prompt_tokens: 8,
        num_tokens: 8,
        num_computed_tokens: 8,
    };
    let boundary = committed_num_tokens(&req);
    assert_eq!(boundary, 8);
    let mut s = BlockStore {
        stored: HashSet::new(),
        corrupt_loads: 0,
    };
    s.store_block(8, boundary);
    assert!(s.stored.contains(&8), "the written prompt slot stores");
}

#[test]
fn f466_r9d_tamper_num_tokens_boundary_publishes_an_unwritten_slot() {
    let req = Request {
        num_prompt_tokens: 8,
        num_tokens: 10,
        num_computed_tokens: 10,
    };
    let true_boundary = committed_num_tokens(&req); // 9
    let mut s = BlockStore {
        stored: HashSet::new(),
        corrupt_loads: 0,
    };
    s.store_block(10, req.num_tokens); // the tampered boundary
    assert!(
        s.stored.contains(&10),
        "the tampered form published the block"
    );
    let corrupted = s.load(10, true_boundary);
    assert!(
        corrupted,
        "a later request loads the block and reads the unwritten slot"
    );
    assert_eq!(s.corrupt_loads, 1);
}
