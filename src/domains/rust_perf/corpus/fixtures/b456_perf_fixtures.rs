//! Batch 456 rust_perf fixture preflight — the stateright transcription
//! (Plan 440 / Research 473, stateright/stateright @
//! `ab8c8be9341505e0f71edbe5dd88ed275bd976a4`, MIT, v0.31.0). Original
//! plain-Rust syntheses — the mechanisms re-authored as neutral
//! posture machines, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//!   rustc --edition 2021 --test b456_perf_fixtures.rs
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - f456_r2a R2 the block law: shared termination flag read ONCE per
//!   block (trip counter), drain bounded by the constant.
//! - f456_r2b R2 the empty-drain arm: an empty block still fires the
//!   check (the loud-zero defence — the check is the LOOP's exit, not
//!   the drain's).
//! - f456_r2c R2 tamper: per-item checking reads the flag N times —
//!   the mechanism (read count == blocks, not items) is load-bearing.
//! - f456_m2a M2 the no-op refusal: identical delivery refuses (no
//!   publish) under an event-blind invariant contract.
//! - f456_m2b M2 the contract clause: an invariant that COUNTS EVENTS
//!   forces the materialization (the refusal must not fire there).
//! - f456_m2c M2 the Cow sharing arm: untouched actors keep Arc
//!   identity, only the mutated actor republishes.
//! - f456_m2d M2 the canonical-order pin: same actions, two generation
//!   orders -> identical index-encoded path (the sort is the seam).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

// ---------------------------------------------------------------- R2

/// The shared termination controller: one atomic flag, one trip counter
/// that counts FLAG READS (not items), and a bounded-park counter.
struct Termination {
    flag: AtomicBool,
    reads: AtomicUsize,
    park_spins: AtomicUsize,
}
impl Termination {
    fn new() -> Self {
        Self {
            flag: AtomicBool::new(false),
            reads: AtomicUsize::new(0),
            park_spins: AtomicUsize::new(0),
        }
    }
    /// The shared check — counts reads.
    fn should_stop(&self) -> bool {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.flag.load(Ordering::Relaxed)
    }
}

const OVERSHOOT_BLOCK: usize = 8;

/// The block-bounded drain: pops up to OVERSHOOT_BLOCK items between
/// shared checks; an empty block falls through to the check.
fn drain_worker(queue: &mut VecDeque<u64>, term: &Termination, out: &mut Vec<u64>) {
    loop {
        let mut drained = 0;
        for _ in 0..OVERSHOOT_BLOCK {
            match queue.pop_front() {
                Some(item) => {
                    out.push(item * 2);
                    drained += 1;
                }
                None => break,
            }
        }
        if drained == 0 && queue.is_empty() {
            // Empty queue with the flag unset: the worker parks — model
            // it as a bounded spin so the test stays hermetic.
            if term.park_spins.fetch_add(1, Ordering::Relaxed) > 4 {
                break;
            }
        }
        if drained == 0 && !queue.is_empty() {
            continue; // unreachable guard: a non-empty queue always drains
        }
        if term.should_stop() {
            break;
        }
    }
}

#[test]
fn f456_r2a_block_bounds_reads_and_drain() {
    let mut queue: VecDeque<u64> = (0..50).collect();
    let term = Termination::new();
    let mut out = Vec::with_capacity(50);
    drain_worker(&mut queue, &term, &mut out);
    // 50 items at block 8: 7 blocks consumed them; after the queue is
    // empty the worker parks at the bound (5 more empty-block checks)
    // before breaking out — reads = 7 consuming blocks + 5 park checks.
    assert_eq!(out.len(), 50);
    assert!(out.iter().all(|v| v % 2 == 0));
    let reads = term.reads.load(Ordering::Relaxed);
    assert_eq!(reads, 12, "7 consuming blocks + 5 park-bound checks");
}

#[test]
fn f456_r2b_empty_block_still_checks() {
    // An empty queue: the drain consumes nothing, the check fires, the
    // worker exits — the check is the loop's exit, never skipped.
    let mut queue: VecDeque<u64> = VecDeque::new();
    let term = Termination::new();
    let mut out = Vec::new();
    drain_worker(&mut queue, &term, &mut out);
    assert_eq!(out.len(), 0);
    assert_eq!(
        term.reads.load(Ordering::Relaxed),
        5,
        "empty queue: checks until the park bound"
    );
    assert!(
        term.park_spins.load(Ordering::Relaxed) >= 5,
        "the park bound fired"
    );
}

#[test]
fn f456_r2c_per_item_checking_is_the_bug_shape() {
    // The tamper arm: a per-iteration check reads the flag ITEMS times,
    // not BLOCKS times — the block law is load-bearing.
    let mut queue: VecDeque<u64> = (0..50).collect();
    let term = Termination::new();
    let mut out = Vec::new();
    while let Some(item) = queue.pop_front() {
        out.push(item * 2);
        let _ = term.should_stop(); // per item
    }
    assert_eq!(term.reads.load(Ordering::Relaxed), 50, "per-item: N reads");
}

// ---------------------------------------------------------------- M2

/// Neutral actor-system stand-in: three actors behind Arcs, a Cow-style
/// borrowed/owned state, an event-blind vs event-counting invariant.
#[derive(Debug, Clone, PartialEq)]
struct ActorState {
    balance: u64,
}
type SharedState = Vec<Arc<ActorState>>;

#[derive(Debug, Clone, PartialEq)]
enum Action {
    Credit { amount: u64 },
    Noop,
}

#[derive(Debug, Default)]
struct Emit {
    events: Vec<String>,
}
impl Emit {
    fn is_no_op(&self) -> bool {
        self.events.is_empty()
    }
}

/// The invariant contract: does the consumer count EVENTS (wire
/// envelopes) or only STATE?
#[derive(Clone, Copy, PartialEq)]
enum Invariant {
    EventBlind,
    EventCounting,
}

/// One delivery: Cow-borrows the actor's state, applies the action,
/// republishes ONLY if owned + not refused.
fn deliver(
    actors: &SharedState,
    idx: usize,
    action: &Action,
    inv: Invariant,
    published: &mut Vec<SharedState>,
) -> Option<SharedState> {
    let last_actor_state: &ActorState = &actors[idx];
    let mut state = std::borrow::Cow::Borrowed(last_actor_state);
    let mut out = Emit::default();
    match action {
        Action::Credit { amount } => {
            let owned = state.to_mut();
            owned.balance += amount;
            out.events.push(format!("credit {}", amount));
        }
        Action::Noop => {}
    }
    let no_op = matches!(state, std::borrow::Cow::Borrowed(_)) && out.is_no_op();
    // M2: the refusal fires ONLY under the event-blind contract.
    if no_op && matches!(inv, Invariant::EventBlind) {
        return None;
    }
    let mut next = actors.clone(); // shallow over Arcs
    if let std::borrow::Cow::Owned(next_actor_state) = state {
        next[idx] = Arc::new(next_actor_state);
    }
    published.push(next.clone());
    Some(next)
}

#[test]
fn f456_m2a_noop_refuses_under_event_blind() {
    let actors: SharedState = (0..3)
        .map(|i| Arc::new(ActorState { balance: i }))
        .collect();
    let mut published = Vec::new();
    let next = deliver(
        &actors,
        1,
        &Action::Noop,
        Invariant::EventBlind,
        &mut published,
    );
    assert!(
        next.is_none(),
        "no-op delivery refused: no state materialized"
    );
    assert!(published.is_empty(), "nothing published");
}

#[test]
fn f456_m2b_event_counting_contract_blocks_the_refusal() {
    // The contract clause: an invariant that counts envelopes must see
    // the transition even when the state delta is empty.
    let actors: SharedState = (0..3)
        .map(|i| Arc::new(ActorState { balance: i }))
        .collect();
    let mut published = Vec::new();
    let next = deliver(
        &actors,
        1,
        &Action::Noop,
        Invariant::EventCounting,
        &mut published,
    );
    assert!(
        next.is_some(),
        "event-counting invariant forces materialization"
    );
    assert_eq!(published.len(), 1);
}

#[test]
fn f456_m2c_cow_republishes_only_the_mutated_actor() {
    let actors: SharedState = (0..3)
        .map(|i| Arc::new(ActorState { balance: i }))
        .collect();
    let mut published = Vec::new();
    let next = deliver(
        &actors,
        1,
        &Action::Credit { amount: 5 },
        Invariant::EventBlind,
        &mut published,
    )
    .expect("credit is a real transition");
    // Untouched actors keep Arc identity (structural sharing).
    assert!(Arc::ptr_eq(&actors[0], &next[0]), "actor 0 Arc unchanged");
    assert!(Arc::ptr_eq(&actors[2], &next[2]), "actor 2 Arc unchanged");
    assert!(!Arc::ptr_eq(&actors[1], &next[1]), "actor 1 republished");
    assert_eq!(next[1].balance, 6);
}

// ------------------------------------------------- M2 canonical order

/// The canonical-order pin: actions generated in unstable order must
/// index-encode identically after the variant-discriminator sort.
#[derive(Debug, Clone, PartialEq)]
enum ModelAction {
    Crash(u32),
    Deliver(u32),
    Timeout(u32),
}
fn variant_order(a: &ModelAction) -> u8 {
    match a {
        ModelAction::Crash(_) => 0,
        ModelAction::Deliver(_) => 1,
        ModelAction::Timeout(_) => 2,
    }
}
fn canonical_sort(actions: &mut [ModelAction]) {
    actions.sort_by(|a, b| variant_order(a).cmp(&variant_order(b)));
}

#[test]
fn f456_m2d_canonical_order_pins_index_encoding() {
    let gen_a = vec![
        ModelAction::Timeout(1),
        ModelAction::Crash(2),
        ModelAction::Deliver(3),
    ];
    let gen_b = vec![
        ModelAction::Deliver(3),
        ModelAction::Timeout(1),
        ModelAction::Crash(2),
    ];
    let mut ca = gen_a;
    let mut cb = gen_b;
    canonical_sort(&mut ca);
    canonical_sort(&mut cb);
    assert_eq!(ca, cb, "both generation orders canonicalize identically");
    // The index encoding is stable: Crash=0, Deliver=1, Timeout=2.
    let idxs: Vec<usize> = (0..ca.len()).collect();
    assert_eq!(idxs.len(), 3);
    assert_eq!(ca[0], ModelAction::Crash(2));
    assert_eq!(ca[1], ModelAction::Deliver(3));
    assert_eq!(ca[2], ModelAction::Timeout(1));
}

// Silence the unused-import lint under -O: RefCell/Rc carry the
// no-alloc-std posture for future arms.
#[allow(dead_code)]
struct Posture {
    _cell: RefCell<()>,
    _rc: Rc<()>,
}
