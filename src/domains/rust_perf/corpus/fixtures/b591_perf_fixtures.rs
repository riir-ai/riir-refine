//! Batch 591 `rust_perf` fixture preflight — the vLLM PR #75697
//! reasoning-aware eviction transcription (Plan 591 / Research 597).
//! Source: vLLM PR #75697 DRAFT @
//! `1c17655286c6096fbf3070a3d382099858a05d2f` (Apache-2.0; P113 posture
//! "upstream decision OPEN (draft under review)" — decision content).
//! ORIGINAL MODELS ONLY (the transcription law — every arm below is our own
//! Rust model of the source's LAW; the source is Python, these are Rust
//! illustrations of the decision, never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b591_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - R1 buggy (the pre-aging defect): the prompt state frees early in
//!   decode, so its plain-LRU age runs the whole decode and it evicts
//!   before every younger end-of-output state — while being the predicted
//!   resume point for follow-up traffic that does not replay the output.
//! - R1 fixed: finish-time re-rank keyed on a TYPED prediction (Refresh /
//!   Demote / None, never on how the prediction was produced): the
//!   predicted-resume state moves to the evict-last end of the free queue,
//!   a provably-unreusable state demotes (evicted after uncached blocks,
//!   before normal LRU-cached ones), and a demotion for a state the
//!   finishing request still holds DEFERS (drained later under an
//!   evicted-and-reused identity guard with a 2-step wait bound).
//! - R1 deferred demotion: a same-tick drain leaves a held state
//!   untouched (the pending entry survives, steps decrement); once freed
//!   it demotes; a tracked hash gone from the pool is skipped (evicted
//!   and reused meanwhile); two drains without a free drop the entry
//!   (the bound).
//! - R1 normal-finish gate: a preempted request resumes itself and an
//!   aborted one has no follow-up — neither applies ANY prediction
//!   (byte-identical to plain LRU).
//! - R1 large-block neutral: when blocks are so large the output never
//!   crosses a boundary, the prediction has nothing to re-rank — the
//!   fixed queue equals the plain-LRU queue exactly (the source's
//!   large-block regime, carried as regime condition).
//! - R1/F1 tamper: a policy that demotes the prompt state under
//!   template-implied `always` reuse (trusting the template's claim) moves
//!   the resume point out of the evict-last region; the follow-up that
//!   does not replay the output (an agent client rewrote its history)
//!   recomputes it — the source's measured 16% class. Only PROVABLY-ABSENT
//!   or STRUCTURALLY-PREDICTABLE reuse licenses demotion.
//! - R2 chain base: the chain base is the OLDEST state of the run of
//!   continuations yet the resume point of every later turn that drops
//!   the chain's content; the lineage refreshes it to evict-last at every
//!   finish and NEVER demotes it; the state two turns behind demotes
//!   unless it IS the base; a shared fork point drops to normal LRU.
//! - R2 continuation records: chained block hashes carry the load (equal
//!   hashes of the last full hash block mean an equal prefix); the tail
//!   fold is a CHEAP NON-CRYPTOGRAPHIC reject — a deliberate sum collision
//!   cannot distinguish two tails, and a candidate the fold would admit
//!   while the chained hash refuses is REFUSED (the chain decides); the
//!   base-still-cached requirement refuses a lineage whose base is gone.
//! - R2 stop-token edge: a stop token may render differently on replay
//!   (an end-of-message token instead of end-of-turn), so a stopped
//!   finish's record steps back one token and the follow-up that differs
//!   only there still continues.
//! - R2 tamper: without base protection the base evicts first (the oldest
//!   state) and the content-dropping turn recomputes the whole prompt.
//! - R2 neutral: states no lineage tracks ride plain LRU unchanged.
//!
//! Model note: the fixture records the PROMPT-side token count as the
//! continuation record (the resume-relevant prefix); the source's record
//! covers the request's full token sequence — the record MECHANICS
//! (chained hashes + tail reject + base-cached + the stop-token step-back)
//! are what the fixture pins.

#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};

// ==================== R1: finish-time eviction re-prioritization ====================

/// A cached state's identity is its content hash (the source's block_hash:
/// a slot whose hash no longer matches the recorded one was evicted and
/// reused meanwhile).
type StateHash = u64;

/// The finish-time decision — keyed on ANY typed reuse prediction, never on
/// how the prediction was produced (the source's `reasoning_reuse` policy +
/// the tool-call end probe; the model carries only the DECISION).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prediction {
    /// this state is the predicted resume point: refresh to evict-last
    Refresh,
    /// this state is provably unreusable by the next request: demote
    Demote,
    /// no prediction (unset): no re-rank — byte-identical plain LRU
    NoPrediction,
}

/// Which finishes may apply a prediction at all (the source's
/// `_FINISHED_NORMALLY` gate: only normal finishes; a preempted request
/// resumes itself, an aborted one has no follow-up to predict).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FinishKind {
    Normal,
    Preempted,
    Aborted,
}

/// THE PLAIN-LRU WORLD (the buggy incumbent): one free queue, evict from
/// the front (oldest free first), states enter at the back in the order
/// they became free. No re-rank exists.
#[derive(Default)]
struct PlainLru {
    /// free queue; front = evict-first, back = evict-last
    free: VecDeque<StateHash>,
    held: Vec<StateHash>,
    capacity: usize,
    /// modeled serving-side recompute: prompt tokens a follow-up pays
    /// when its resume state is gone
    recomputed_tokens: u64,
}

impl PlainLru {
    fn new(capacity: usize) -> Self {
        Self {
            free: VecDeque::new(),
            held: Vec::new(),
            capacity,
            recomputed_tokens: 0,
        }
    }

    /// a state becomes free (released or cached): plain LRU, appended at
    /// the back — its age is its entry order, nothing re-ranks it.
    fn make_free(&mut self, hash: StateHash) {
        self.free.push_back(hash);
        self.evict_to_capacity();
    }

    /// a live request holds a state (a finishing request still holds its
    /// decode state) — held states are resident but never evictable.
    fn hold(&mut self, hash: StateHash) {
        self.held.push(hash);
        self.evict_to_capacity();
    }

    fn resident(&self, hash: StateHash) -> bool {
        self.free.contains(&hash) || self.held.contains(&hash)
    }

    fn evict_to_capacity(&mut self) {
        let total = self.free.len() + self.held.len();
        if total <= self.capacity {
            return;
        }
        let need = total - self.capacity;
        for _ in 0..need {
            self.free.pop_front();
        }
    }

    /// a follow-up request resumes from `hash` over `tokens` tokens:
    /// hit iff resident, else it recomputes.
    fn resume(&mut self, hash: StateHash, tokens: usize) -> bool {
        if self.resident(hash) {
            return true;
        }
        self.recomputed_tokens += tokens as u64;
        false
    }
}

/// THE FIXED WORLD: the same pool plus the finish-time re-rank — refresh
/// moves a predicted-resume state to the evict-last END of the free queue
/// ("as if just freed"), demote moves a provably-unreusable state to the
/// demoted region (evicted after uncached blocks, before normal-LRU-cached
/// ones; this fixture carries no uncached traffic, so demoted evicts
/// first), and a demotion for a HELD state defers into a bounded pending
/// list drained per step under an identity guard.
#[derive(Default)]
struct ReRanked {
    /// normal-LRU free region; refreshed states sit at the very back
    free: VecDeque<StateHash>,
    /// demoted states: evicted before the normal-LRU region
    demoted: VecDeque<StateHash>,
    held: Vec<StateHash>,
    /// deferred demotions: (hash, steps_left) — the source appends with a
    /// 2-step bound and decrements per drain until the state is free
    pending: Vec<(StateHash, u32)>,
    capacity: usize,
    recomputed_tokens: u64,
}

impl ReRanked {
    fn new(capacity: usize) -> Self {
        Self {
            free: VecDeque::new(),
            demoted: VecDeque::new(),
            held: Vec::new(),
            pending: Vec::new(),
            capacity,
            recomputed_tokens: 0,
        }
    }

    fn make_free(&mut self, hash: StateHash) {
        self.free.push_back(hash);
        self.evict_to_capacity();
    }

    fn hold(&mut self, hash: StateHash) {
        self.held.push(hash);
        self.evict_to_capacity();
    }

    /// release a held state back to the free queue (the finishing
    /// request's decode state frees when the request is reaped).
    fn release(&mut self, hash: StateHash) {
        if let Some(pos) = self.held.iter().position(|&h| h == hash) {
            self.held.remove(pos);
            self.free.push_back(hash);
            self.evict_to_capacity();
        }
    }

    fn resident(&self, hash: StateHash) -> bool {
        self.free.contains(&hash) || self.demoted.contains(&hash) || self.held.contains(&hash)
    }

    fn evict_to_capacity(&mut self) {
        let total = self.free.len() + self.demoted.len() + self.held.len();
        if total <= self.capacity {
            return;
        }
        let need = total - self.capacity;
        // demoted evict first (after uncached, before normal LRU-cached);
        // held states never evict (a live request owns them)
        for _ in 0..need {
            if self.demoted.pop_front().is_none() {
                self.free.pop_front();
            }
        }
    }

    /// "Move free blocks to the evict-last end of the free queue, as if
    /// just freed." A held or evicted state is left unchanged (the source's
    /// refresh ignores blocks not in the free queue).
    fn refresh(&mut self, hash: StateHash) {
        if let Some(pos) = self.free.iter().position(|&h| h == hash) {
            self.free.remove(pos);
            self.free.push_back(hash);
        }
    }

    /// "Deprioritize cached blocks: now if free, else once their request
    /// has freed them (a finishing request still holds its decode state)."
    fn demote(&mut self, hash: StateHash) {
        if let Some(pos) = self.free.iter().position(|&h| h == hash) {
            self.free.remove(pos);
            self.demoted.push_back(hash);
        } else if self.held.contains(&hash) {
            // defer: bounded at 2 steps (the source's pending entry)
            self.pending.push((hash, 2));
        }
        // an already-evicted state: nothing to demote
    }

    /// the per-step drain of deferred demotions, with the identity guard:
    /// a tracked hash no longer in the pool was evicted and reused
    /// meanwhile — skip; free now -> demote; still held -> decrement the
    /// bound; at the bound's floor the entry drops.
    fn new_step_starts(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        let mut ready = Vec::new();
        for (hash, steps) in pending {
            if !self.resident(hash) {
                continue; // evicted and reused meanwhile
            }
            if self.held.contains(&hash) {
                if steps > 1 {
                    self.pending.push((hash, steps - 1));
                }
                // steps == 1 and still held: the entry drops (the bound)
            } else {
                ready.push(hash);
            }
        }
        for hash in ready {
            if let Some(pos) = self.free.iter().position(|&h| h == hash) {
                self.free.remove(pos);
                self.demoted.push_back(hash);
            }
        }
    }

    /// the finish-time re-rank: only NORMAL finishes apply the prediction;
    /// a preempted request resumes itself and an aborted one has no
    /// follow-up — neither re-ranks anything.
    fn finish(&mut self, kind: FinishKind, decisions: &[(StateHash, Prediction)]) {
        if kind != FinishKind::Normal {
            return;
        }
        for &(hash, pred) in decisions {
            match pred {
                Prediction::Refresh => self.refresh(hash),
                Prediction::Demote => self.demote(hash),
                Prediction::NoPrediction => {}
            }
        }
    }

    fn resume(&mut self, hash: StateHash, tokens: usize) -> bool {
        if self.resident(hash) {
            return true;
        }
        self.recomputed_tokens += tokens as u64;
        false
    }
}

// ── the shared scenario: one request's turn over a small pool ──────────
//
// PROMPT_TOKENS: the prompt state's token count (freed early in decode).
// OUTPUT_TOKENS: the end-of-output state's token count (freed at finish).
const PROMPT_TOKENS: usize = 16;
const OUTPUT_TOKENS: usize = 12;

/// buggy arm — the pre-aging defect: the prompt state enters the free
/// queue at decode start, the output state at finish; plain LRU therefore
/// evicts the PROMPT state first under pressure, yet the prompt state is
/// the resume point for follow-up traffic that does not replay the output.
#[test]
fn r1_buggy_plain_lru_preages_the_prompt_state() {
    let mut pool = PlainLru::new(2);
    // decode start: the prompt state frees (pre-aged by the decode)
    pool.make_free(0xA11CE);
    // decode runs; at finish the output state frees (younger)
    pool.make_free(0xB0B);
    // pressure: the pool's third state forces one eviction
    pool.make_free(0xCAFE);
    // plain LRU evicted the OLDEST free state = the prompt state
    assert!(
        !pool.resident(0xA11CE),
        "plain LRU evicted the prompt state: its age ran the whole decode"
    );
    assert!(pool.resident(0xB0B), "the younger output state survived");
    // the follow-up request that drops the output resumes from the prompt
    assert!(!pool.resume(0xA11CE, PROMPT_TOKENS));
    assert_eq!(
        pool.recomputed_tokens, PROMPT_TOKENS as u64,
        "the follow-up recomputed the prompt the policy could have kept"
    );
}

/// fixed arm — the same turn under the re-rank: the predicted-resume state
/// (the prompt, the content-dropping class: the next prompt drops the
/// output) refreshes to evict-last; the provably-unreusable output state
/// demotes. The SAME pressure evicts the demoted output state first and
/// the follow-up hits.
#[test]
fn r1_fixed_predicted_resume_ends_evict_last_and_demote_evicts_first() {
    let mut pool = ReRanked::new(2);
    pool.make_free(0xA11CE); // prompt state, freed early in decode
    pool.make_free(0xB0B); // output state, freed at finish
    // at finish: refresh the predicted resume point, demote the output
    pool.finish(
        FinishKind::Normal,
        &[(0xA11CE, Prediction::Refresh), (0xB0B, Prediction::Demote)],
    );
    // the prompt state is the LAST entry of the free region (evict-last)
    assert_eq!(
        pool.free.back(),
        Some(&0xA11CE),
        "the predicted-resume state ends evict-last"
    );
    // the output state sits in the demoted region
    assert!(pool.demoted.contains(&0xB0B), "the output state demoted");
    // the same pressure: the demoted state evicts first
    pool.make_free(0xCAFE);
    assert!(
        !pool.resident(0xB0B),
        "the demoted output state paid the eviction, not the resume point"
    );
    assert!(pool.resident(0xA11CE), "the resume point survived");
    assert!(pool.resume(0xA11CE, PROMPT_TOKENS), "the follow-up hits");
    assert_eq!(pool.recomputed_tokens, 0);
}

/// fixed arm — the deferred demotion: the finishing request still HOLDS
/// its decode state, so its demotion defers; the same-tick drain leaves
/// it untouched (steps decrement); once freed it demotes.
#[test]
fn r1_deferred_demotion_survives_same_tick_drain_and_lands_after_free() {
    let mut pool = ReRanked::new(4);
    pool.make_free(0xA11CE);
    pool.hold(0xB0B); // the finishing request still holds its decode state
    pool.finish(FinishKind::Normal, &[(0xB0B, Prediction::Demote)]);
    // the demotion deferred (the state is held, not free)
    assert_eq!(pool.pending, vec![(0xB0B, 2)]);
    assert!(
        !pool.demoted.contains(&0xB0B),
        "a same-tick demotion of a held state is impossible"
    );
    // same-tick drain: still held — the entry survives, steps decrement
    pool.new_step_starts();
    assert_eq!(pool.pending, vec![(0xB0B, 1)]);
    assert!(!pool.demoted.contains(&0xB0B));
    // the request's decode state frees; the next drain lands the demotion
    pool.release(0xB0B);
    pool.new_step_starts();
    assert!(pool.pending.is_empty());
    assert!(
        pool.demoted.contains(&0xB0B),
        "the deferred demotion landed"
    );
}

/// fixed arm — the identity guard: a tracked hash that left the pool was
/// evicted and reused meanwhile; the drain skips it instead of demoting
/// whatever now occupies the region. (A HELD state never evicts, so the
/// guard fires after the request's state frees and dies under pressure
/// before the next drain.)
#[test]
fn r1_drain_skips_a_state_evicted_and_reused_meanwhile() {
    let mut pool = ReRanked::new(3);
    pool.hold(0xB0B);
    pool.finish(FinishKind::Normal, &[(0xB0B, Prediction::Demote)]);
    assert_eq!(pool.pending, vec![(0xB0B, 2)]);
    pool.new_step_starts(); // drain 1: still held, steps 2 -> 1
    assert_eq!(pool.pending, vec![(0xB0B, 1)]);
    // the state frees, then dies under pressure BEFORE the next drain
    pool.release(0xB0B);
    pool.make_free(0xDEAD1);
    pool.make_free(0xDEAD2);
    pool.make_free(0xDEAD3);
    assert!(
        !pool.resident(0xB0B),
        "the freed state was evicted and its slot reused meanwhile"
    );
    let demoted_before = pool.demoted.len();
    pool.new_step_starts();
    assert_eq!(
        pool.demoted.len(),
        demoted_before,
        "the drain skipped the dead identity: nothing demoted"
    );
    assert!(pool.pending.is_empty());
}

/// fixed arm — the 2-step bound: a state that stays held across both
/// drain windows drops its pending entry (the wait is bounded, never a
/// permanent deferral).
#[test]
fn r1_deferred_demotion_bound_drops_after_two_steps() {
    let mut pool = ReRanked::new(4);
    pool.hold(0xB0B);
    pool.finish(FinishKind::Normal, &[(0xB0B, Prediction::Demote)]);
    pool.new_step_starts(); // steps 2 -> 1 (still held)
    pool.new_step_starts(); // steps == 1 and still held: dropped
    assert!(
        pool.pending.is_empty(),
        "the bound dropped the entry: never a permanent deferral"
    );
    assert!(!pool.demoted.contains(&0xB0B));
}

/// fixed arm — the normal-finish gate: a preempted request resumes itself
/// and an aborted one has no follow-up; neither applies ANY prediction, so
/// both postures stay byte-identical to plain LRU.
#[test]
fn r1_only_normal_finishes_apply_the_prediction() {
    let decisions = [(0xA11CE, Prediction::Refresh), (0xB0B, Prediction::Demote)];
    for kind in [FinishKind::Preempted, FinishKind::Aborted] {
        let mut pool = ReRanked::new(4);
        pool.make_free(0xA11CE);
        pool.make_free(0xB0B);
        let plain = [0xA11CE, 0xB0B];
        pool.finish(kind, &decisions);
        let queue: Vec<StateHash> = pool.free.iter().copied().collect();
        assert_eq!(
            queue, plain,
            "{kind:?}: no prediction applied — byte-identical plain LRU"
        );
        assert!(pool.demoted.is_empty() && pool.pending.is_empty());
    }
}

/// fixed arm — the large-block regime is neutral: when blocks are so
/// large the output never crosses a boundary the prediction has nothing
/// to re-rank (the source's large-block numbers: 83% of loops within one
/// block, 3% of outputs crossing a boundary) — the fixed queue equals the
/// plain-LRU queue exactly. The law prices the re-rank, it never reshapes
/// traffic the prediction cannot rank.
#[test]
fn r1_large_block_geometry_is_neutral() {
    let mut pool = ReRanked::new(4);
    pool.make_free(0xA11CE);
    pool.make_free(0xB0B);
    let plain: Vec<StateHash> = pool.free.iter().copied().collect();
    // every decision is NoPrediction: nothing to re-rank
    pool.finish(
        FinishKind::Normal,
        &[
            (0xA11CE, Prediction::NoPrediction),
            (0xB0B, Prediction::NoPrediction),
        ],
    );
    let queue: Vec<StateHash> = pool.free.iter().copied().collect();
    assert_eq!(queue, plain, "no prediction: byte-identical plain LRU");
}

/// tamper arm — the F1 negative: a policy that treats template-implied
/// `always` reuse as license to demote the prompt state once a decode
/// state exists (the source's pre-fix `kept` behavior) moves the resume
/// point out of the evict-last region; the follow-up that does not replay
/// the output (an agent client rewrote its history) then recomputes it —
/// the source's measured 16%-class regression. Template-implied reuse
/// behaves as unset; only PROVABLY-ABSENT (`never`) or
/// STRUCTURALLY-PREDICTABLE (tool-loop) reuse licenses demotion.
#[test]
fn r1_tamper_demoting_on_template_implied_always_recompute_grows() {
    // the honest posture (the fixed arm's numbers, for comparison)
    let mut honest = ReRanked::new(2);
    honest.make_free(0xA11CE);
    honest.make_free(0xB0B);
    honest.finish(
        FinishKind::Normal,
        &[(0xA11CE, Prediction::Refresh), (0xB0B, Prediction::Demote)],
    );
    honest.make_free(0xCAFE);
    honest.resume(0xA11CE, PROMPT_TOKENS);

    // the tamper: the template "always repeats the output", so the policy
    // demotes the prompt state as unreusable
    let mut tampered = ReRanked::new(2);
    tampered.make_free(0xA11CE);
    tampered.make_free(0xB0B);
    tampered.finish(
        FinishKind::Normal,
        &[(0xB0B, Prediction::Refresh), (0xA11CE, Prediction::Demote)],
    );
    // the resume point moved OUT of the evict-last region
    assert_ne!(
        tampered.free.back(),
        Some(&0xA11CE),
        "the tamper moved the resume point out of evict-last"
    );
    assert!(
        tampered.demoted.contains(&0xA11CE),
        "the tamper demoted the prompt state on a template claim"
    );
    tampered.make_free(0xCAFE);
    tampered.resume(0xA11CE, PROMPT_TOKENS);
    assert!(
        tampered.recomputed_tokens > honest.recomputed_tokens,
        "the template-trusting tamper recomputes ({}) where the honest \
         policy recomputes {}",
        tampered.recomputed_tokens,
        honest.recomputed_tokens
    );
}

// ==================== R2: chain-base continuation protection ====================

const HASH_BLOCK: usize = 4; // tokens per hash block

/// THE CHAIN (the load-bearer): each full block's hash folds the previous
/// hash with the block's tokens, so equal hashes of the last full hash
/// block mean an EQUAL PREFIX over the hashed region.
fn block_chain(tokens: &[u64]) -> Vec<u64> {
    let mut out = Vec::new();
    let mut h = 0xcbf29ce484222325u64; // FNV-1a offset basis
    for chunk in tokens.chunks(HASH_BLOCK) {
        for &t in chunk {
            h = (h ^ t).wrapping_mul(0x100000001b3);
        }
        out.push(h);
    }
    out
}

/// THE CHEAP REJECT (deliberately NOT cryptographic — the source's
/// `tail_hash` is the Python hash of the tokens past the last full hash
/// block): an order-insensitive wrapping sum. It cheaply rejects most
/// wrong tails and COLLIDES on rearrangements — the fixture constructs
/// the collision to show it is presented as a reject, never as proof.
fn tail_fold(tokens: &[u64]) -> u64 {
    tokens.iter().fold(0u64, |acc, &t| acc.wrapping_add(t))
}

/// A lineage entry: what the next request of the lineage needs (the
/// source's `_LineageEntry`, keyed by each finished request's newest
/// cached state).
#[derive(Clone, Debug)]
struct LineageEntry {
    /// one-turn rollback fallback (kept in normal LRU)
    prev: Option<StateHash>,
    /// chain base: the first prompt state of the run of continuations —
    /// refreshed at every finish, NEVER demoted
    base: Option<StateHash>,
    /// continuation record: a later request continues this one iff its
    /// prompt starts with the first `num_tokens` tokens
    num_tokens: Option<usize>,
    num_hashed_blocks: usize,
    last_block_hash: Option<u64>,
    tail_hash: u64,
    /// extended once (now a one-turn fallback); a second extension is a
    /// shared fork point, dropped to stay in normal LRU
    extended: bool,
}

/// THE LINEAGE WORLD: the re-ranked pool plus the lineage table. The base
/// is refreshed (evict-last) at every finish in the chain and is never a
/// demotion candidate ("unless that is the chain base"); the state two
/// turns behind demotes; a shared fork point drops from the table.
#[derive(Default)]
struct Lineage {
    pool: ReRanked,
    /// keyed by each finished request's newest cached state
    entries: HashMap<StateHash, LineageEntry>,
    /// the pool's block capacity bounds the lineage (overflow prune)
    block_capacity: usize,
}

/// what a finish does to the lineage table
enum LineageAction {
    /// no parent: record fresh
    Fresh,
    /// the parent extends once: its older fallback goes two turns behind
    Extend { stale: Option<StateHash> },
    /// the parent already extended: shared fork point — pop it
    ForkPop,
}

impl Lineage {
    fn new(block_capacity: usize) -> Self {
        Self {
            pool: ReRanked::new(block_capacity),
            entries: HashMap::new(),
            block_capacity,
        }
    }

    /// `_inherited_base`: the chain base of the lineage entry of the state
    /// the request resumed from, if the request continues that entry's
    /// request and the base is still cached. The continuation is exact:
    /// the candidate prompt must start with the recorded first
    /// `num_tokens` tokens — checked via the chained block hashes (equal
    /// hashes of the last full hash block mean an equal prefix) plus the
    /// cheap tail reject, plus the base-still-cached requirement.
    fn inherited_base(&self, hit: Option<StateHash>, prompt: &[u64]) -> Option<StateHash> {
        let hit = hit?;
        let entry = self.entries.get(&hit)?;
        let num_tokens = entry.num_tokens?;
        if prompt.len() < num_tokens {
            return None;
        }
        let chain = block_chain(prompt);
        if entry.num_hashed_blocks > 0 {
            if chain.len() < entry.num_hashed_blocks {
                return None;
            }
            if chain[entry.num_hashed_blocks - 1] != entry.last_block_hash? {
                return None;
            }
        }
        let start = entry.num_hashed_blocks * HASH_BLOCK;
        // THE CHEAP REJECT: this fold is NOT a cryptographic proof — the
        // fixture's collision arm shows two different tails fold equal.
        // The chain above carries the load; this only cheaply rejects.
        if tail_fold(&prompt[start..num_tokens]) != entry.tail_hash {
            return None;
        }
        let base = entry.base?;
        if !self.pool.resident(base) {
            return None;
        }
        Some(base)
    }

    /// `_update_lineage`: record a finished request's newest state with its
    /// chain base, and deprioritize the state two turns behind it unless
    /// that is the chain base. A stop-token finish steps the record back
    /// one token (a stop token may render differently when the output is
    /// replayed). A shared fork point (a parent already extended once)
    /// pops to stay in normal LRU. The table is pruned against the pool's
    /// block capacity.
    fn finish(
        &mut self,
        hit: Option<StateHash>,
        tip: StateHash,
        num_tokens: usize,
        prompt: &[u64],
        base: Option<StateHash>,
        stopped: bool,
    ) {
        let key = hit.unwrap_or(tip);
        let action = match self.entries.get_mut(&key) {
            Some(parent) if parent.extended => LineageAction::ForkPop,
            Some(parent) => {
                parent.extended = true;
                LineageAction::Extend {
                    stale: parent.prev.take(),
                }
            }
            None => LineageAction::Fresh,
        };
        match action {
            // Shared fork point: stop tracking so it stays in normal LRU.
            LineageAction::ForkPop => {
                self.entries.remove(&key);
            }
            LineageAction::Extend { stale } => {
                if let Some(stale) = stale {
                    // two turns behind: demote — UNLESS it is the base
                    if self.entries.remove(&stale).is_some() && Some(stale) != base {
                        self.pool.demote(stale);
                    }
                }
            }
            LineageAction::Fresh => {}
        }
        self.record_tip(hit, tip, num_tokens, prompt, base, stopped);
        self.prune();
    }

    fn record_tip(
        &mut self,
        hit: Option<StateHash>,
        tip: StateHash,
        num_tokens: usize,
        prompt: &[u64],
        base: Option<StateHash>,
        stopped: bool,
    ) {
        // the continuation record: chained hashes + the cheap tail reject
        let mut num_tokens = num_tokens;
        if stopped {
            // A stop token may be rendered differently when the output is
            // replayed (e.g. an end-of-message token instead of
            // end-of-turn): step back one token.
            num_tokens -= 1;
        }
        let chain = block_chain(prompt);
        let k = chain.len().min(num_tokens / HASH_BLOCK);
        let last_hash = if k > 0 { Some(chain[k - 1]) } else { None };
        let start = k * HASH_BLOCK;
        let tail_hash = tail_fold(&prompt[start..num_tokens]);
        self.entries.insert(
            tip,
            LineageEntry {
                prev: hit,
                base,
                num_tokens: Some(num_tokens),
                num_hashed_blocks: k,
                last_block_hash: last_hash,
                tail_hash,
                extended: false,
            },
        );
    }

    /// the overflow prune: the lineage never exceeds the pool's block
    /// capacity — entries whose state is no longer cached drop.
    fn prune(&mut self) {
        if self.entries.len() <= self.block_capacity {
            return;
        }
        self.entries.retain(|h, _| self.pool.resident(*h));
    }

    /// refresh the base to evict-last at every finish in the chain (the
    /// prediction-keyed half: fires when a reuse prediction names a later
    /// content-dropping turn).
    fn refresh_base(&mut self, base: Option<StateHash>) {
        if let Some(base) = base {
            self.pool
                .finish(FinishKind::Normal, &[(base, Prediction::Refresh)]);
        }
    }
}

// ── the chain scenario ─────────────────────────────────────────────────
//
// A continuation chain: each turn's prompt EXTENDS the previous turn's
// recorded tokens (the source's continuation law — the candidate prompt
// starts with the recorded first `num_tokens` tokens). Turn 1's prompt is
// deliberately NOT block-aligned (18 tokens = 4 full blocks + a 2-token
// tail) so the tail reject is exercised at the first inheritance.
const BLOCK_CAPACITY: usize = 8;

struct ChainTurn {
    prompt: Vec<u64>,
    /// the request's own prompt state (its resume point)
    prompt_state: StateHash,
    /// the request's newest cached state (the lineage key)
    output_state: StateHash,
}

fn extend_turn(prev: &[u64], next_seed: u64, extra: usize) -> ChainTurn {
    // the continuation law: each turn's prompt EXTENDS the previous turn's
    // recorded tokens (equal prefix), with seed-distinct new tokens
    let mut prompt = prev.to_vec();
    prompt.extend((0..extra as u64).map(|i| next_seed * 100 + i));
    // state hashes derive from the content so the identity is real
    let prompt_state = block_chain(&prompt).last().copied().unwrap_or(0) ^ next_seed;
    let output_state = prompt_state ^ 0x00D5;
    ChainTurn {
        prompt,
        prompt_state,
        output_state,
    }
}

/// fixed arm — the base is refreshed at every finish in the chain and is
/// NEVER a demotion candidate; refreshed last, it outlives the request's
/// own newest state under identical pressure.
#[test]
fn r2_chain_base_refreshed_and_never_demoted_across_finishes() {
    let t1 = extend_turn(&[], 1, 18);
    let t2 = extend_turn(&t1.prompt, 2, 4);
    let mut world = Lineage::new(BLOCK_CAPACITY);
    // turn 1 caches its prompt state (the chain base) and finishes
    world.pool.make_free(t1.prompt_state);
    world.pool.make_free(t1.output_state);
    let base = Some(t1.prompt_state);
    world.finish(
        None,
        t1.output_state,
        t1.prompt.len(),
        &t1.prompt,
        base,
        false,
    );
    // the finish's re-rank: the base refreshes to evict-last
    world.refresh_base(base);
    assert_eq!(
        world.pool.free.back(),
        Some(&t1.prompt_state),
        "the base sits evict-last after its finish refresh"
    );
    // turn 2 (a later content-dropping turn) finishes: the base refreshes
    // again and no lineage pass ever demotes it
    world.pool.make_free(t2.output_state);
    world.finish(
        Some(t1.output_state),
        t2.output_state,
        t2.prompt.len(),
        &t2.prompt,
        base,
        false,
    );
    world.refresh_base(base);
    assert!(
        !world.pool.demoted.contains(&t1.prompt_state),
        "the base is never a demotion candidate"
    );
    // pressure: the pool's newer traffic forces evictions
    for i in 0..7u64 {
        world.pool.make_free(0xE000 + i);
    }
    assert!(
        !world.pool.resident(t1.output_state),
        "the request's own newest state paid the pressure"
    );
    assert!(
        world.pool.resident(t1.prompt_state),
        "the chain base survived: refreshed last, it outlives the \
         request's other states"
    );
    assert!(
        !world.pool.demoted.contains(&t1.prompt_state),
        "the base is never demoted, only aged"
    );
}

/// fixed arm — the lineage's keep set after a fourth finish: the newest
/// state and the one-turn fallback stay in normal LRU, the state two
/// turns behind demotes UNLESS it is the base (here the base is turn 1's
/// own prompt state, so the stale OUTPUT state demotes while the base
/// never does).
#[test]
fn r2_two_turns_behind_demotes_unless_it_is_the_base() {
    let t1 = extend_turn(&[], 1, 18);
    let t2 = extend_turn(&t1.prompt, 2, 4);
    let t3 = extend_turn(&t2.prompt, 3, 4);
    let t4 = extend_turn(&t3.prompt, 4, 4);
    let mut world = Lineage::new(BLOCK_CAPACITY);
    // turn 1: base = its own prompt state
    world.pool.make_free(t1.prompt_state);
    world.pool.make_free(t1.output_state);
    let base = Some(t1.prompt_state);
    world.finish(
        None,
        t1.output_state,
        t1.prompt.len(),
        &t1.prompt,
        base,
        false,
    );
    // turn 2 continues turn 1's tokens
    let inherited = world.inherited_base(Some(t1.output_state), &t2.prompt);
    assert_eq!(
        inherited, base,
        "turn 2 continues: the chain + tail + base-cached checks pass"
    );
    world.pool.make_free(t2.output_state);
    world.finish(
        Some(t1.output_state),
        t2.output_state,
        t2.prompt.len(),
        &t2.prompt,
        inherited,
        false,
    );
    // turn 3: the stale state after this finish is O1 (two turns behind);
    // O1 is an output state, NOT the base -> demoted
    let inherited3 = world.inherited_base(Some(t2.output_state), &t3.prompt);
    assert_eq!(inherited3, base);
    world.pool.make_free(t3.output_state);
    world.finish(
        Some(t2.output_state),
        t3.output_state,
        t3.prompt.len(),
        &t3.prompt,
        inherited3,
        false,
    );
    assert!(
        world.pool.demoted.contains(&t1.output_state),
        "the two-turns-behind state (not the base) demoted"
    );
    assert!(
        !world.pool.demoted.contains(&t1.prompt_state),
        "the base never demoted"
    );
    // the unless-the-base case: a chain whose stale state IS the base is
    // guarded — build a two-turn chain whose turn-1 tip is itself the
    // base (a prompt-state-only lineage: the finish's own tip is the
    // resume point), then extend twice and assert the guard
    let s1 = extend_turn(&[], 7, 18);
    let s2 = extend_turn(&s1.prompt, 8, 4);
    let s3 = extend_turn(&s2.prompt, 9, 4);
    let mut w2 = Lineage::new(BLOCK_CAPACITY);
    w2.pool.make_free(s1.output_state);
    // the tip IS the base (the source's `base = inherited or own`)
    w2.finish(
        None,
        s1.output_state,
        s1.prompt.len(),
        &s1.prompt,
        Some(s1.output_state),
        false,
    );
    w2.pool.make_free(s2.output_state);
    w2.finish(
        Some(s1.output_state),
        s2.output_state,
        s2.prompt.len(),
        &s2.prompt,
        Some(s1.output_state),
        false,
    );
    // turn 3's stale state is O1 == the base -> the guard keeps it
    w2.pool.make_free(s3.output_state);
    w2.finish(
        Some(s2.output_state),
        s3.output_state,
        s3.prompt.len(),
        &s3.prompt,
        Some(s1.output_state),
        false,
    );
    assert!(
        !w2.pool.demoted.contains(&s1.output_state),
        "the stale state IS the chain base: never demoted"
    );
    let _ = t4;
}

/// fixed arm — the shared fork point: a second request extending the same
/// parent pops the parent from the lineage so it stays in normal LRU
/// (no refresh, no protection, no demotion from the lineage pass).
#[test]
fn r2_shared_fork_point_drops_to_normal_lru() {
    let t1 = extend_turn(&[], 1, 18);
    let t2 = extend_turn(&t1.prompt, 2, 4);
    let t2s = extend_turn(&t1.prompt, 3, 4); // a sibling of t2
    let mut world = Lineage::new(BLOCK_CAPACITY);
    world.pool.make_free(t1.output_state);
    world.finish(
        None,
        t1.output_state,
        t1.prompt.len(),
        &t1.prompt,
        Some(t1.output_state),
        false,
    );
    // first child extends O1
    world.pool.make_free(t2.output_state);
    world.finish(
        Some(t1.output_state),
        t2.output_state,
        t2.prompt.len(),
        &t2.prompt,
        Some(t1.output_state),
        false,
    );
    assert!(world.entries.contains_key(&t1.output_state));
    // the sibling extends O1 too: shared fork point — O1 pops
    world.pool.make_free(t2s.output_state);
    world.finish(
        Some(t1.output_state),
        t2s.output_state,
        t2s.prompt.len(),
        &t2s.prompt,
        Some(t1.output_state),
        false,
    );
    assert!(
        !world.entries.contains_key(&t1.output_state),
        "the fork point dropped from the lineage"
    );
    assert!(
        !world.pool.demoted.contains(&t1.output_state),
        "the fork point stays in normal LRU (never lineage-demoted)"
    );
}

/// fixed arm — continuation records: (a) the true continuation passes;
/// (b) the CHAIN decides — a candidate whose last full block content
/// differs (a same-sum reorder the fold cannot see) is REFUSED by the
/// chained-hash check; (c) the tail fold is a CHEAP NON-CRYPTOGRAPHIC
/// reject: two different tails fold EQUAL, so the fold alone cannot
/// distinguish them — the block-hash chain carries the load, never the
/// fold; (d) the base-still-cached requirement refuses a lineage whose
/// base is gone.
#[test]
fn r2_continuation_chain_carries_the_load_tail_is_a_cheap_reject() {
    // a recorded turn: 10 tokens = 2 full blocks inside num_tokens + a
    // 2-token tail past them (a third partial block exists in the chain
    // but only k = num_tokens / HASH_BLOCK blocks are recorded)
    let recorded: Vec<u64> = vec![10, 11, 12, 13, 20, 21, 22, 23, 30, 31];
    let num_tokens = 10usize;
    let k = num_tokens / HASH_BLOCK; // 2
    let chain = block_chain(&recorded);
    let last_block_hash = chain[k - 1];
    let tail = &recorded[k * HASH_BLOCK..num_tokens]; // [30, 31]
    let tail_hash = tail_fold(tail);

    // (a) the true continuation: the recorded 10 tokens + an extension
    let mut candidate = recorded.clone();
    candidate.push(99);
    assert_eq!(block_chain(&candidate)[k - 1], last_block_hash);
    assert_eq!(tail_fold(&candidate[k * HASH_BLOCK..num_tokens]), tail_hash);

    // (c) THE CHEAP REJECT DISCLOSED: a different tail that folds EQUAL —
    // the sum is order-insensitive, so [30, 31] and [31, 30] cannot be
    // told apart by the fold. The protocol would admit the rearranged
    // tail: this is exactly why the rule presents tail_hash as a cheap
    // reject, never as cryptographic proof (the Python-hash class).
    let rearranged_tail = [31u64, 30];
    assert_ne!(tail, &rearranged_tail[..]);
    assert_eq!(tail_fold(&rearranged_tail), tail_hash);

    // (b) THE CHAIN DECIDES: a candidate whose last full block content
    // differs (the SAME SUM reordered inside the block — the fold is
    // order-insensitive) while its tail fold matches is REFUSED by the
    // chained-hash check a fold-only protocol would admit.
    let mut block_tampered = recorded.clone();
    block_tampered[4] = 21; // reorder block 2's tokens in place
    block_tampered[5] = 20;
    block_tampered[6] = 23;
    block_tampered[7] = 22;
    assert_eq!(
        tail_fold(&block_tampered[..num_tokens]),
        tail_fold(&recorded[..num_tokens]),
        "the fold alone cannot see the block reorder"
    );
    let tampered_chain = block_chain(&block_tampered);
    assert_ne!(
        tampered_chain[k - 1],
        last_block_hash,
        "the chained hash DOES see it: equal block hashes mean an equal \
         prefix"
    );

    // (d) the base-still-cached requirement: a lineage whose base left
    // the pool refuses the continuation (the record alone is not enough)
    let mut world = Lineage::new(BLOCK_CAPACITY);
    world.pool.make_free(0x5157);
    world.pool.make_free(0xB45E);
    world.finish(
        Some(0xB45E),
        0x71E,
        num_tokens,
        &recorded,
        Some(0x5157),
        false,
    );
    assert_eq!(
        world.inherited_base(Some(0x71E), &candidate),
        Some(0x5157),
        "the true continuation passes while the base is cached"
    );
    // the base dies under pressure; the record survives but refuses
    for i in 0..7u64 {
        world.pool.make_free(0xE000 + i);
    }
    assert!(!world.pool.resident(0x5157), "the base was evicted");
    assert_eq!(
        world.inherited_base(Some(0x71E), &candidate),
        None,
        "a lineage whose base is gone refuses: the base-still-cached \
         requirement"
    );
}

/// fixed arm — the stop-token edge: a stopped finish steps its record
/// back one token, so a follow-up whose prompt differs from the recorded
/// output only in the final token's re-rendering (an end-of-message
/// token instead of end-of-turn) still continues. Without the step-back
/// the same follow-up fails the record and is refused.
#[test]
fn r2_stop_token_step_back_admits_the_rerendered_finish() {
    let prompt: Vec<u64> = vec![1, 2, 3, 4, 5, 6, 7, 8]; // 2 full blocks
    let mut world = Lineage::new(BLOCK_CAPACITY);
    world.pool.make_free(0xC1);
    // stopped at 8 tokens: the record steps back to 7 (the stop token's
    // rendering is not stable across a replay)
    world.finish(None, 0xC1, 8, &prompt, Some(0xC1), true);
    assert_eq!(
        world.entries[&0xC1].num_tokens,
        Some(7),
        "the stopped record stepped back one token"
    );

    // the replayed output renders the stop differently: prompt[..7]
    // matches, the 8th token differs
    let mut replayed = prompt.clone();
    replayed[7] = 0x570C;
    assert_eq!(
        world.inherited_base(Some(0xC1), &replayed),
        Some(0xC1),
        "the step-back admits the re-rendered finish"
    );

    // the tampered posture records all 8 tokens; the same replay FAILS
    let mut world_tampered = Lineage::new(BLOCK_CAPACITY);
    world_tampered.pool.make_free(0xC1);
    world_tampered.finish(None, 0xC1, 8, &prompt, Some(0xC1), false);
    assert_eq!(
        world_tampered.inherited_base(Some(0xC1), &replayed),
        None,
        "without the step-back the re-rendered finish is refused"
    );
}

/// tamper arm — without base protection the chain base is just the oldest
/// normal-LRU state: the same pressure evicts it first and the turn that
/// drops the chain's content (the next question) recomputes the whole
/// prompt. With protection the base survives and the turn hits.
#[test]
fn r2_tamper_unprotected_base_evicts_first_and_recompute_grows() {
    let t1 = extend_turn(&[], 1, 18);
    let t2 = extend_turn(&t1.prompt, 2, 4);

    // the honest posture: the base refreshed to evict-last, never demoted
    let mut world = Lineage::new(4);
    world.pool.make_free(t1.prompt_state);
    world.pool.make_free(t1.output_state);
    let base = Some(t1.prompt_state);
    world.finish(
        None,
        t1.output_state,
        t1.prompt.len(),
        &t1.prompt,
        base,
        false,
    );
    world.refresh_base(base);
    for i in 0..3u64 {
        world.pool.make_free(0xE000 + i);
    }
    world.pool.resume(t1.prompt_state, t2.prompt.len());

    // the tamper: no base protection — the base sits at its plain-LRU age
    let mut tampered = ReRanked::new(4);
    tampered.make_free(t1.prompt_state); // the base, cached first
    tampered.make_free(t1.output_state);
    for i in 0..3u64 {
        tampered.make_free(0xE000 + i);
    }
    tampered.resume(t1.prompt_state, t2.prompt.len());

    assert!(
        world.pool.resident(t1.prompt_state),
        "the protected base survived the same pressure"
    );
    assert!(
        !tampered.resident(t1.prompt_state),
        "the unprotected base evicted first (the oldest state)"
    );
    assert!(
        tampered.recomputed_tokens > world.pool.recomputed_tokens,
        "the content-dropping turn recomputes ({}) where the protected \
         posture recomputes {}",
        tampered.recomputed_tokens,
        world.pool.recomputed_tokens
    );
}

/// neutral arm — states no lineage tracks ride plain LRU: a lineage pass
/// over unrelated states leaves their queue positions byte-identical.
#[test]
fn r2_untracked_states_ride_plain_lru() {
    let mut world = Lineage::new(BLOCK_CAPACITY);
    world.pool.make_free(0xF00D);
    world.pool.make_free(0xF00E);
    let plain: Vec<StateHash> = world.pool.free.iter().copied().collect();
    // a finish of an untracked request: the lineage records it but the
    // demotion pass touches nothing (no parent, no stale state)
    let t = extend_turn(&[], 5, 18);
    world.pool.make_free(t.output_state);
    world.finish(
        None,
        t.output_state,
        t.prompt.len(),
        &t.prompt,
        Some(t.output_state),
        false,
    );
    let mut after: Vec<StateHash> = world.pool.demoted.iter().copied().collect();
    after.extend(world.pool.free.iter().copied());
    let mut expected = plain.to_vec();
    expected.push(t.output_state);
    assert_eq!(
        after, expected,
        "no lineage kin: byte-identical plain-LRU queue, no demotion"
    );
}

/// the overflow prune: the lineage never exceeds the pool's block
/// capacity — entries whose state is no longer cached drop.
#[test]
fn r2_lineage_overflow_pruned_to_cached_entries() {
    let mut world = Lineage::new(2); // tiny pool: states evict fast
    for i in 0..4u64 {
        let t = extend_turn(&[], 10 + i, 18);
        world.pool.make_free(t.output_state);
        world.finish(
            None,
            t.output_state,
            t.prompt.len(),
            &t.prompt,
            Some(t.output_state),
            false,
        );
    }
    assert!(
        world.entries.len() <= world.block_capacity,
        "the lineage pruned against the pool's block capacity"
    );
}

fn main() {
    r1_buggy_plain_lru_preages_the_prompt_state();
    r1_fixed_predicted_resume_ends_evict_last_and_demote_evicts_first();
    r1_deferred_demotion_survives_same_tick_drain_and_lands_after_free();
    r1_drain_skips_a_state_evicted_and_reused_meanwhile();
    r1_deferred_demotion_bound_drops_after_two_steps();
    r1_only_normal_finishes_apply_the_prediction();
    r1_large_block_geometry_is_neutral();
    r1_tamper_demoting_on_template_implied_always_recompute_grows();
    r2_chain_base_refreshed_and_never_demoted_across_finishes();
    r2_two_turns_behind_demotes_unless_it_is_the_base();
    r2_shared_fork_point_drops_to_normal_lru();
    r2_continuation_chain_carries_the_load_tail_is_a_cheap_reject();
    r2_stop_token_step_back_admits_the_rerendered_finish();
    r2_tamper_unprotected_base_evicts_first_and_recompute_grows();
    r2_untracked_states_ride_plain_lru();
    r2_lineage_overflow_pruned_to_cached_entries();
    println!("Batch 591 rust_perf fixtures passed");
}
