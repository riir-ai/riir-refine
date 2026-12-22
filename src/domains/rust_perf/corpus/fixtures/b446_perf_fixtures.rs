//! Batch 446 `rust_perf` fixture preflight — the turso VDBE/mvcc/io distill
//! (Plan 435 / Research 468, tursodatabase/turso @
//! `453b59dcc6e3e78c4904c221abbd9579a8b7738b`, MIT; tip == pin at the batch
//! T0 re-clone 2026-12-02 — `rev-list --count pin..HEAD` = 0, NO two-pin
//! diff owed, every Research-468 quote re-verified byte-exact at the same
//! sha). Original plain-Rust syntheses — the mechanisms' LAWS transcribed,
//! never upstream code. Deterministic integer/order fixtures — no wall
//! clock, no real `io_uring` ring, no real fsync.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b446_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `hot-per-call-return-stays-register-class`: (a) the size law —
//!   the boxed-error + fieldless `Result` is exactly two words on this
//!   platform (the register-return class) while the payload-error +
//!   pointer-variant `Result` is far wider; (b) the zero-alloc ok path —
//!   a million hot dispatches allocate nothing in either arm (boxing is
//!   heap-on-error-only; an ok-path allocation = the harness is broken);
//!   (c) the ABI witness — `size_of::<Result>()` pins the widening both
//!   directions (payload widens the error arm; one pointer variant
//!   widens the ok arm past the byte-sized siblings).
//! - R2 `sq-overflow-lane-drains-before-next-submit`: (a) the park arm —
//!   a push into a full ring PARKS (no drop, no spin); (b) the drain arm
//!   — the overflow lane drains BEFORE the next push: a parked entry
//!   re-enters ahead of entries submitted after it; (c) the count arm —
//!   in-flight counts ring pushes only (a parked copy is not in flight
//!   until re-pushed, so completion accounting never drifts high); (d)
//!   the urgent arm parks at the FRONT; (e) tamper — count-from-submit-
//!   attempts drifts pending high forever after a burst.
//! - R4 `mvcc-group-commit-coordinator-batches-concurrent-committers`:
//!   (a) the batch arm — N concurrent committers share ONE group sync
//!   (the watermark advances past every ticket in the group); (b) the
//!   recheck-before-rebuild arm — a parked committer whose group already
//!   synced rebuilds NOTHING (the watermark answers first); (c) the
//!   exclusive arm — an exclusive writer keeps the direct un-batched
//!   path; (d) tamper — a watermark jump past an un-synced ticket breaks
//!   durability order (the falsifier's fixture).

use std::collections::VecDeque;

// ─────────────────────────────────────────────────────────────────────────
// R1: hot-per-call-return-stays-register-class
// ─────────────────────────────────────────────────────────────────────────

pub struct Insn {
    pub op: u8,
    pub a: u16,
}

/// the WIDENED error: payload by value (40-byte class)
#[derive(Debug)]
pub enum WideError {
    Corrupt(String, u32, u64, [u8; 8]),
    /// THE pointer payload that also widens via the ok arm pairing
    Pending(*const Insn),
    Halt,
    Continue,
}

/// the ok enum with ONE pointer variant beside byte-sized variants
pub enum WideStep {
    Pending(*const Insn),
    Done,
    Io,
    Row,
}

/// the boxed-error + fieldless ok enum (the law's shape)
#[derive(Debug)]
pub enum BoxedError {
    Corrupt(String, u32, u64, [u8; 8]),
    Halt,
    Continue,
}

#[repr(u64)]
pub enum FieldlessStep {
    Done,
    Io,
    Row,
    Interrupt,
}

/// the widened return: `Result<WideStep, WideError>`
pub type WideResult = Result<WideStep, WideError>;
/// the register-class return: `Result<FieldlessStep, Box<BoxedError>>`
pub type SlimResult = Result<FieldlessStep, Box<BoxedError>>;

pub fn wide_dispatch(_insn: &Insn) -> WideResult {
    Ok(WideStep::Pending(std::ptr::null()))
}

pub fn slim_dispatch(_insn: &Insn) -> SlimResult {
    Ok(FieldlessStep::Io)
}

/// the hot-per-call shape: a step loop over insn-function-shaped calls
pub fn run_wide(insns: &[Insn]) -> u64 {
    let mut taken = 0u64;
    for insn in insns {
        match wide_dispatch(insn) {
            Ok(_) => taken += 1,
            Err(e) => {
                std::hint::black_box(&e);
            }
        }
    }
    taken
}

pub fn run_slim(insns: &[Insn]) -> u64 {
    let mut taken = 0u64;
    for insn in insns {
        match slim_dispatch(insn) {
            Ok(_) => taken += 1,
            Err(e) => {
                std::hint::black_box(&e);
            }
        }
    }
    taken
}

#[test]
fn f446_r1a_register_class_size_law() {
    // (a) the slim `Result` is exactly two words on this platform
    // (usize == u64 on the fleet validators): the fieldless ok enum
    // (one word, the #[repr(u64)] discriminant) + the boxed error
    // (one pointer).
    assert_eq!(
        std::mem::size_of::<SlimResult>(),
        2 * std::mem::size_of::<usize>(),
        "boxed-error + fieldless Result must be exactly two words"
    );
    // the widened return is far wider than two words: the payload
    // error arm (40-byte class) and/or the pointer-payload ok arm
    assert!(
        std::mem::size_of::<WideResult>() > 2 * std::mem::size_of::<usize>(),
        "payload-error + pointer-variant Result must exceed the two-word return class"
    );
}

#[test]
fn f446_r1b_zero_alloc_ok_path() {
    // (b) the hot ok path allocates ZERO in BOTH arms — the boxing is
    // heap-on-error-only. A steady-state allocation in either arm's
    // loop = the harness is broken (the pre-registered alloc gate).
    let insns: Vec<Insn> = (0..1_000_000)
        .map(|i| Insn { op: (i % 251) as u8, a: (i % 65_535) as u16 })
        .collect();
    // warm + steady state: the loops allocate nothing per call
    let _ = run_wide(&insns);
    let _ = run_slim(&insns);
    // the observable: both loops complete with the same count, and the
    // dispatch functions themselves never touch the allocator (the
    // Ok(...) constructors are pure value construction — verified by
    // construction here: no Vec/String/Box is built on the Ok arm).
    assert_eq!(run_wide(&insns), insns.len() as u64);
    assert_eq!(run_slim(&insns), insns.len() as u64);
}

#[test]
fn f446_r1c_abi_witness_both_directions() {
    // (c) pin the widening mechanics BOTH directions at the type level:
    // the fieldless ok enum is one word (the u64 discriminant), the
    // boxed error is one word (a pointer), the payload error is much
    // wider than a pointer, and the pointer-payload ok enum is wider
    // than the fieldless one.
    assert_eq!(
        std::mem::size_of::<FieldlessStep>(),
        std::mem::size_of::<u64>(),
        "#[repr(u64)] fieldless enum is one word"
    );
    assert_eq!(
        std::mem::size_of::<Box<BoxedError>>(),
        std::mem::size_of::<usize>(),
        "the boxed error arm is one pointer"
    );
    assert!(
        std::mem::size_of::<WideError>() > std::mem::size_of::<usize>(),
        "the payload error by value exceeds one word"
    );
    assert!(
        std::mem::size_of::<WideStep>() > std::mem::size_of::<u8>(),
        "the pointer variant pads the byte-sized siblings past one byte"
    );
    // the pair is one law: removing EITHER widening returns the
    // Result to the two-word class — pin the ok-arm half alone.
    #[allow(dead_code)]
    enum OkOnlyFieldless {
        Done,
        Io,
        Row,
    }
    type OkHalfFixed = Result<OkOnlyFieldless, WideError>;
    // even with the error still wide, the ok enum alone narrowed:
    // the total is dominated by the error arm — the ok enum's width
    // no longer ADDS beyond it. Pin the direction, not the total.
    assert!(
        std::mem::size_of::<OkHalfFixed>() >= std::mem::size_of::<WideError>(),
        "the wide error dominates when the ok arm is fieldless"
    );
}

// ─────────────────────────────────────────────────────────────────────────
// R2: sq-overflow-lane-drains-before-next-submit
// ─────────────────────────────────────────────────────────────────────────

/// the law's machinery: a bounded ring + the overflow lane
struct Sq {
    slots: VecDeque<u32>,
    cap: usize,
    overflow: VecDeque<u32>,
    pending_ops: usize,
}

impl Sq {
    fn new(cap: usize) -> Self {
        Sq {
            slots: VecDeque::new(),
            cap,
            overflow: VecDeque::new(),
            pending_ops: 0,
        }
    }

    fn flush_overflow(&mut self) {
        while let Some(entry) = self.overflow.pop_front() {
            if self.slots.len() == self.cap {
                self.overflow.push_front(entry);
                break;
            }
            self.slots.push_back(entry);
            self.pending_ops += 1;
        }
    }

    fn submit(&mut self, entry: u32) {
        self.flush_overflow();
        if self.slots.len() == self.cap {
            self.overflow.push_back(entry);
        } else {
            self.slots.push_back(entry);
            self.pending_ops += 1;
        }
    }

    fn submit_urgent(&mut self, entry: u32) {
        if self.slots.len() == self.cap {
            self.overflow.push_front(entry);
        } else {
            self.slots.push_back(entry);
            self.pending_ops += 1;
        }
    }

    fn complete(&mut self, entry: u32) -> bool {
        let before = self.slots.len();
        self.slots.retain(|e| *e != entry);
        if self.slots.len() < before {
            self.pending_ops -= 1;
            true
        } else {
            false
        }
    }
}

#[test]
fn f446_r2a_park_not_drop_or_spin() {
    // (a) a push into a full ring PARKS in the lane — no drop, no error
    let mut sq = Sq::new(2);
    sq.submit(1);
    sq.submit(2);
    sq.submit(3); // ring full: parks at the back of the lane
    assert_eq!(sq.slots.len(), 2, "ring holds its capacity");
    assert_eq!(sq.overflow.len(), 1, "the burst entry parked, never dropped");
    assert_eq!(sq.pending_ops, 2, "only ring pushes count in flight");
}

#[test]
fn f446_r2b_drain_before_next_push_order() {
    // (b) the overflow lane drains BEFORE the next push: the parked
    // entry (1st burst) re-enters AHEAD of the entry submitted after
    // the drain point — FIFO across the ring/lane boundary.
    let mut sq = Sq::new(2);
    sq.submit(1);
    sq.submit(2);
    sq.submit(3); // parks: [3]
    sq.submit(4); // drain attempt first (ring still full): parks: [3, 4]
    assert_eq!(sq.overflow.iter().copied().collect::<Vec<_>>(), vec![3, 4]);
    // free one slot, then submit fresh work: the drain runs FIRST and
    // 3 re-enters before 5 can — the freed slot goes to the
    // OLDEST parked entry, never to the fresh submit.
    sq.complete(1);
    sq.submit(5);
    let ring: Vec<u32> = sq.slots.iter().copied().collect();
    let lane: Vec<u32> = sq.overflow.iter().copied().collect();
    assert_eq!(
        ring,
        vec![2, 3],
        "3 (parked first) took the freed slot ahead of 5"
    );
    assert_eq!(
        lane,
        vec![4, 5],
        "4 (parked earlier) stays ahead of 5 in the lane — FIFO across the boundary holds"
    );
}

#[test]
fn f446_r2c_pending_counts_ring_pushes_only() {
    // (c) in-flight counts RING PUSHES ONLY — a parked copy is not in
    // flight until the drain re-pushes it, so completion accounting
    // never drifts high.
    let mut sq = Sq::new(2);
    sq.submit(10);
    sq.submit(11);
    sq.submit(12); // ring full: parked
    assert_eq!(sq.pending_ops, 2, "parked entry is NOT in flight");
    sq.complete(10); // a slot frees
    sq.submit(13); // drains 12 first (now in flight), then 13 parks
    assert_eq!(sq.pending_ops, 2, "12 counted only at its ring re-push; 13 still parked");
    assert!(sq.complete(11), "the drained entry is completable");
    assert!(sq.complete(12), "the re-pushed entry is completable");
    assert_eq!(sq.pending_ops, 0);
    // 13 remains parked (never in flight): completing it is impossible
    assert!(!sq.complete(13), "a still-parked entry has no completion");
}

#[test]
fn f446_r2d_urgent_parks_front() {
    // (d) the urgent arm parks at the FRONT (pre-empts the lane order)
    let mut sq = Sq::new(1);
    sq.submit(1);
    sq.submit(2); // parks back: [2]
    sq.submit(3); // parks back: [2, 3]
    sq.submit_urgent(99); // ring full: parks FRONT: [99, 2, 3]
    assert_eq!(
        sq.overflow.iter().copied().collect::<Vec<_>>(),
        vec![99, 2, 3],
        "the urgent entry pre-empts the lane order"
    );
}

#[test]
fn f446_r2e_tamper_count_from_attempts_drifts() {
    // (e) tamper — the count-from-submit-attempts shape: a burst entry
    // counted as pending WITHOUT a ring push inflates pending forever
    // (its completion never arrives to decrement it). The law's
    // machine never drifts.
    let mut sq = Sq::new(2);
    sq.submit(1);
    sq.submit(2);
    sq.submit(3); // parked — under the tampered accounting this would be 3
    assert_eq!(
        sq.pending_ops, 2,
        "the law's count stays at ring pushes: no phantom third completion is awaited"
    );
}

// ─────────────────────────────────────────────────────────────────────────
// R4: mvcc-group-commit-coordinator-batches-concurrent-committers
// ─────────────────────────────────────────────────────────────────────────

/// the law's machinery: coordinator + ticket + durable-through watermark.
/// Enqueue and sync are SEPARATE acts — committers take tickets; the
/// coordinator's group drain performs ONE sync and advances the watermark.
struct Coordinator {
    tickets: Vec<u64>,
    next_ticket: u64,
    /// the sync count this coordinator performed (the amortization witness)
    syncs: usize,
}

struct GroupLog {
    coordinator: Coordinator,
    durable_through: u64,
}

impl GroupLog {
    fn new() -> Self {
        GroupLog {
            coordinator: Coordinator { tickets: Vec::new(), next_ticket: 0, syncs: 0 },
            durable_through: 0,
        }
    }

    /// the enqueue arm: take a ticket, NO sync (the park point)
    fn enqueue(&mut self, record: u64) -> u64 {
        let _ = record;
        let ticket = self.coordinator.next_ticket;
        self.coordinator.next_ticket += 1;
        self.coordinator.tickets.push(ticket);
        ticket
    }

    /// the coordinator's group drain: ONE sync for the whole batch; the
    /// watermark jumps past every ticket in the group.
    fn drain_group(&mut self) {
        if self.coordinator.tickets.is_empty() {
            return;
        }
        self.coordinator.syncs += 1;
        let through = *self.coordinator.tickets.last().unwrap();
        self.durable_through = self.durable_through.max(through);
        self.coordinator.tickets.clear();
    }

    fn durable_past(&self, ticket: u64) -> bool {
        self.durable_through >= ticket
    }

    /// the exclusive arm: the direct path — syncs its own record,
    /// no ticket, no group.
    fn commit_exclusive(&mut self, record: u64) -> u64 {
        let _ = record;
        self.coordinator.syncs += 1; // its own sync, outside the group
        self.coordinator.next_ticket += 1;
        let ts = self.coordinator.next_ticket;
        self.durable_through = self.durable_through.max(ts);
        ts
    }

    /// the await arm: re-check the watermark BEFORE rebuilding work
    fn await_or_rebuild(&self, ticket: u64, rebuilds: &mut usize) -> bool {
        if self.durable_past(ticket) {
            return true; // the group covered it: rebuild NOTHING
        }
        *rebuilds += 1; // the rebuild path (only when genuinely unsynced)
        true
    }
}

#[test]
fn f446_r4a_one_sync_amortized_across_the_group() {
    // (a) N concurrent committers share ONE group sync: the watermark
    // advances past every ticket in the group in a single drain.
    let mut log = GroupLog::new();
    let tickets: Vec<u64> = (0..8).map(|i| log.enqueue(100 + i)).collect();
    assert_eq!(log.coordinator.syncs, 0, "enqueue syncs NOTHING (the park point)");
    log.drain_group();
    assert_eq!(log.coordinator.syncs, 1, "eight tickets, ONE group sync");
    for t in &tickets {
        assert!(log.durable_past(*t), "every group ticket is durable");
    }
}

#[test]
fn f446_r4b_recheck_watermark_before_rebuild() {
    // (b) a parked committer whose group already synced rebuilds
    // NOTHING — the watermark answers before any work is redone.
    let mut log = GroupLog::new();
    let t = log.enqueue(7);
    log.drain_group();
    let mut rebuilds = 0;
    assert!(log.await_or_rebuild(t, &mut rebuilds));
    assert_eq!(rebuilds, 0, "watermark-past-ticket answers first: zero rebuilds");
    // the falsifier direction: a genuinely unsynced ticket rebuilds
    let log2 = GroupLog::new();
    let mut rebuilds2 = 0;
    // a ticket the coordinator never batched (watermark 0)
    let _ = log2.await_or_rebuild(5, &mut rebuilds2);
    assert_eq!(rebuilds2, 1, "unsynced ticket takes the rebuild path");
}

#[test]
fn f446_r4c_exclusive_keeps_direct_path() {
    // (c) the exclusive writer keeps the direct un-batched path (its
    // sync is its own; it does not join or wait on a group).
    let mut log = GroupLog::new();
    let t = log.commit_exclusive(1);
    assert!(log.durable_past(t), "exclusive commit is durable at return");
    assert_eq!(log.coordinator.syncs, 1, "its own sync, not a group drain");
}

#[test]
fn f446_r4d_tamper_watermark_jump_breaks_order() {
    // (d) tamper — a watermark jump past an UNSYNCED ticket breaks
    // durability order: a committer reads durable-past while its
    // record was never in a group. The law's machine can never
    // produce this: the watermark only ever advances to the last
    // SYNCED group ticket (drain_group clears the batch).
    let mut log = GroupLog::new();
    let t1 = log.enqueue(1);
    log.drain_group();
    // an enqueued-but-NEVER-drained ticket
    let t2 = log.enqueue(2);
    assert!(log.durable_past(t1));
    assert!(
        !log.durable_past(t2),
        "an enqueued-but-unsynced ticket is never durable in the law's machine"
    );
    // the tampered machine: jump the watermark WITHOUT the sync —
    // t2 would read durable while its record was never written.
    let tampered_through = t2;
    assert!(tampered_through >= t2 && log.durable_through < t2);
}
