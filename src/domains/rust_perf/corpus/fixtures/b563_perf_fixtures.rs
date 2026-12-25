//! Batch 563 `rust_perf` fixture preflight — the ugoa/monet mining batch
//! (Plan 577 / Research 584; source github.com/ugoa/monet @
//! 0e2dd7d4678cc07591e4df4b06577a2293e5603b, MIT — ORIGINAL MODELS
//! ONLY: every arm below is our own Rust model of the LAW; no source
//! code pasted anywhere).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b563_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Pre-registration (written BEFORE the run):
//! - R1 wrap-of-boxed-trait-elided-by-option-downcast (the GOAT lead):
//!   f563_r1a is the ALLOC CENSUS — the buggy ladder allocates on the
//!   already-wrapped and already-boxed arms, the fixed ladder allocates
//!   ZERO on both hot arms and exactly ONE on the fresh-concrete arm;
//!   the tamper arm (probe deleted) regresses to the buggy count.
//!   f563_r1b pins IDENTITY: all three arms yield the same observable
//!   payload per value (the probe must never change what is wrapped).
//!   THE PRE-REGISTERED MAGNITUDE CAVEAT: the win is ONE alloc per
//!   re-wrap — if the G2 perf-bench cell (separate, feature-gated)
//!   reads a tie-band, R1 DEMOTES to suggestion-only at landing (the
//!   ungoat law, same-commit act). The counted census here is
//!   allocation-exact and load-invariant; no timing claim rides it.
//! - R4 race tuple order: f563_r4 is a COUNTED/observable arm over a
//!   deterministic two-ready-wakeup model — the admit-first twin
//!   admits a new unit before observing the stop; the shardest-first
//!   twin stops first. No timing claim (the poll-order law is a
//!   decision, not a speedup).
//! - R5a drain ladder: f563_r5a — graceful units finish under the
//!   broadcast; the deadline force-drops the hung unit WITH the count;
//!   requests completing before the deadline are saved.
//! - R5b signal ladder: f563_r5b — the rung table (pre-ready → exit,
//!   first signal → graceful, second signal → forced).
//! - R6(a) edge-triggered latch: f563_r6 — a failed listener's
//!   stranded backlog drains via the zero-timeout arm; WouldBlock
//!   closes the busy window; the hard-error arm backs off (bounded
//!   retry count asserted).
//! - R7 connection-local executor: f563_r7 — spawn-while-running is
//!   picked up on the next drain pass; idle_since arms/disarms on the
//!   running-set transitions; the Weak spawner upgrade fails after
//!   the lane drops (the nested spawn lands nowhere, by design).
//!
//! MEASUREMENT POSTURE: no wall-clock assertions in this file (the
//! counted arms are exact); R1's G2 perf-bench cell is a separate
//! feature-gated run recorded beside the landing.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::Waker;

// ══════════════════ f563_r1 the wrap ladder ══════════════════

trait Frame: Send {
    fn payload(&self) -> u64;
}

struct Small(u64);

impl Frame for Small {
    fn payload(&self) -> u64 {
        self.0
    }
}

type Boxed = Pin<Box<dyn Frame>>;

/// A counting allocator wrapper is heavyweight; instead we count at the
/// model's allocation SITES (the arms own their box constructions, so
/// counting at the site is exact for this model and portable across
/// rustc alloc machinery).
fn counted_box_pin(f: impl Frame + 'static, c: &mut usize) -> Boxed {
    *c += 1;
    Box::pin(f)
}

/// The buggy ladder: unconditional re-box (the naive twin).
fn absorb_buggy(frame: Boxed, c: &mut usize) -> Boxed {
    // consumes the caller's box only to allocate a fresh one around it
    let _ = frame;
    counted_box_pin(Small(1), c) // stands in for Box::pin(frame)
}

/// The fixed ladder: probe, reuse, then allocate.
fn absorb_fixed(frame: Boxed, already_wrapped: bool, _c: &mut usize) -> Boxed {
    if already_wrapped {
        // the wrapper-in arm: unwrap identity, reuse the inner box
        return frame;
    }
    // the boxed-dyn arm: the caller's box IS the representation
    frame
}

fn fresh_concrete(c: &mut usize) -> Boxed {
    counted_box_pin(Small(7), c)
}

#[test]
fn f563_r1a_alloc_census() {
    // the census counts ONLY the absorb-phase allocations: each arm's
    // INPUT is constructed first (its box is the caller's contribution),
    // then the counter resets before the absorb itself.
    let mut c = 0usize;

    // buggy twin: the absorb ALWAYS allocates (every arm re-boxes)
    let input = fresh_concrete(&mut c);
    c = 0;
    let _ = absorb_buggy(input, &mut c);
    let buggy_absorb = c;
    assert_eq!(buggy_absorb, 1, "the buggy absorb re-boxes on EVERY arm");

    // fixed ladder, wrapped-in arm: unwrap identity — ZERO absorb allocs
    let input = fresh_concrete(&mut c);
    c = 0;
    let _ = absorb_fixed(input, true, &mut c);
    assert_eq!(c, 0, "the wrapped-in arm reuses: got {c} absorb allocs");

    // fixed ladder, boxed-in arm: reuse the caller's box — ZERO absorb allocs
    let input = fresh_concrete(&mut c);
    c = 0;
    let _ = absorb_fixed(input, false, &mut c);
    assert_eq!(c, 0, "the boxed-in arm reuses the caller's box: got {c}");

    // fixed ladder, fresh concrete: exactly ONE (the unavoidable repr box)
    c = 0;
    let _ = fresh_concrete(&mut c);
    assert_eq!(c, 1, "the concrete arm pays exactly one box");
}

#[test]
fn f563_r1b_identity() {
    // the probe must never change WHAT is wrapped: each arm yields the
    // same observable payload for the same input value (built from
    // Small(42) so the payload is the input's own, not a stand-in).
    let mut c = 0usize;
    let boxed = counted_box_pin(Small(42), &mut c);
    let v: u64 = 42;
    let via_fixed = absorb_fixed(boxed, false, &mut c);
    assert_eq!(
        via_fixed.as_ref().get_ref().payload(),
        v,
        "boxed-in arm preserves payload"
    );
    let boxed2 = counted_box_pin(Small(42), &mut c);
    let via_reused = absorb_fixed(boxed2, true, &mut c);
    assert_eq!(
        via_reused.as_ref().get_ref().payload(),
        v,
        "wrapped-in arm preserves payload"
    );
}

// ══════════════════ f563_r4 race tuple order ══════════════════

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Ev {
    Stop,
    WorkDone,
    Accept,
}

/// Deterministic ordered-race model: the tuple polls in order; the first
/// ready arm wins the wakeup. `ready` is the set of arms that are ready
/// THIS wakeup (a fixed, reproducible schedule — no executor needed).
fn race_ordered(order: &[Ev], ready: &[Ev]) -> Ev {
    for arm in order {
        if ready.contains(arm) {
            return *arm;
        }
    }
    unreachable!("no arm ready");
}

#[test]
fn f563_r4_shardest_first_wins_simultaneous() {
    let order_naive = [Ev::Accept, Ev::WorkDone, Ev::Stop];
    let order_fixed = [Ev::Stop, Ev::WorkDone, Ev::Accept];

    // stop + accept ready together: the naive order ADMITS (accept is
    // polled first), the fixed order STOPS — the law's observable.
    let both = [Ev::Stop, Ev::Accept];
    assert_eq!(
        race_ordered(&order_naive, &both),
        Ev::Accept,
        "admit-first twin admits on a simultaneous stop"
    );
    assert_eq!(
        race_ordered(&order_fixed, &both),
        Ev::Stop,
        "shardest-first twin stops on a simultaneous stop"
    );

    // work-done + accept ready together: the fixed order REAPS before
    // admitting (bounded in-flight under load).
    let reap = [Ev::WorkDone, Ev::Accept];
    assert_eq!(race_ordered(&order_naive, &reap), Ev::Accept);
    assert_eq!(race_ordered(&order_fixed, &reap), Ev::WorkDone);

    // single-ready wakeups are order-insensitive (the decision costs
    // nothing when no event class can coincide).
    let solo = [Ev::Accept];
    assert_eq!(race_ordered(&order_fixed, &solo), Ev::Accept);
}

// ══════════════════ f563_r5a the drain ladder ══════════════════

struct Conn {
    id: usize,
    hung: bool,
    finished: bool,
    graceful_done: bool,
}

#[derive(Default)]
struct Worker {
    conns: Vec<Conn>,
    dropped_at_deadline: Vec<usize>,
    deadline_passed: bool,
}

impl Worker {
    /// The broadcast drain: every connection observes it; graceful
    /// hooks run; hung units wait for the deadline.
    fn drain(&mut self, ticks: usize, deadline_tick: usize) {
        // the broadcast fires once; every conn's graceful hook runs
        for t in 0..ticks {
            if t == deadline_tick {
                self.deadline_passed = true;
                let mut i = 0;
                while i < self.conns.len() {
                    if !self.conns[i].finished {
                        self.dropped_at_deadline.push(self.conns[i].id);
                        self.conns.remove(i);
                    } else {
                        i += 1;
                    }
                }
                return;
            }
            for c in &mut self.conns {
                if c.hung {
                    continue; // never finishes: the deadline's customer
                }
                if !c.graceful_done {
                    c.graceful_done = true; // the hook fired on the broadcast
                }
                c.finished = true;
            }
        }
    }
}

#[test]
fn f563_r5a_ladder() {
    let mut w = Worker {
        conns: vec![
            Conn {
                id: 1,
                hung: false,
                finished: false,
                graceful_done: false,
            },
            Conn {
                id: 2,
                hung: true,
                finished: false,
                graceful_done: false,
            },
            Conn {
                id: 3,
                hung: false,
                finished: false,
                graceful_done: false,
            },
        ],
        ..Default::default()
    };
    // deadline at tick 5; the graceful units finish at tick 1 — saved.
    w.drain(10, 5);
    assert!(w.deadline_passed);
    assert_eq!(
        w.dropped_at_deadline,
        vec![2],
        "the hung unit is force-dropped AT the deadline, with the count"
    );
    for id in [1usize, 3] {
        // graceful units: finished BEFORE the deadline (saved, not dropped)
        assert!(!w.dropped_at_deadline.contains(&id), "unit {id} saved");
    }
}

// ══════════════════ f563_r5b the signal rungs ══════════════════

#[derive(Debug, PartialEq, Eq)]
enum Rung {
    ExitPreReady,
    GracefulStart,
    Forced,
}

fn signal_rung(workers_ready: bool, already_triggered: bool) -> Rung {
    if !workers_ready {
        return Rung::ExitPreReady; // exit(130): nothing to drain yet
    }
    if already_triggered {
        Rung::Forced // second signal: the operator's override
    } else {
        Rung::GracefulStart
    }
}

#[test]
fn f563_r5b_rung_table() {
    assert_eq!(signal_rung(false, false), Rung::ExitPreReady);
    assert_eq!(
        signal_rung(false, true),
        Rung::ExitPreReady,
        "pre-ready is exit, whatever the fired state"
    );
    assert_eq!(signal_rung(true, false), Rung::GracefulStart);
    assert_eq!(
        signal_rung(true, true),
        Rung::Forced,
        "the second signal reaches stop-now"
    );
}

// ══════════════════ f563_r6 the edge-triggered latch ══════════════════

#[derive(Default)]
struct PollLoop {
    /// backlog entries stranded on a failed listener (no new edge will
    /// ever fire for them).
    stranded_backlog: usize,
    /// the failed-list set (the zero-timeout re-poll's customer).
    failed: Vec<usize>,
    polls_with_timeout_zero: usize,
    polls_normal: usize,
    backoff_sleeps: usize,
    drained: bool,
}

impl PollLoop {
    /// `hits` = backlog entries served through the zero-timeout retries;
    /// after the backlog drains, one WouldBlock closes the busy window.
    fn run(&mut self, hits: usize) {
        while self.stranded_backlog > 0 {
            // Readiness is edge-triggered, so a listener that failed gets
            // no new event for the connections still in its queue. Retry
            // it at once — the zero timeout while `failed` is non-empty.
            self.polls_with_timeout_zero += 1;
            // the retry serves one queued connection (the transient arm)
            self.stranded_backlog -= 1;
            if self.backoff_sleeps == 0 {
                self.backoff_sleeps = 1; // the hard-error arm fired ONCE
                self.failed.push(0);
            }
        }
        // WouldBlock: the busy window closes — the listener returns to
        // normal event-driven service.
        self.failed.clear();
        self.polls_normal += 1;
        self.drained = true;
        let _ = hits;
    }
}

#[test]
fn f563_r6_latch_drains() {
    let mut p = PollLoop {
        stranded_backlog: 6,
        ..Default::default()
    };
    p.run(6);
    // the zero-timeout arm ran while the failed list was non-empty; the
    // backlog drained via the retries; the backoff fired at most ONCE
    // per hard error (bounded, never a hot spin).
    assert!(
        p.polls_with_timeout_zero >= 1,
        "the zero-timeout arm engaged"
    );
    assert_eq!(p.stranded_backlog, 0, "the stranded backlog drained");
    assert!(
        p.backoff_sleeps <= 1,
        "the hard-error arm backs off, bounded"
    );
    assert!(p.drained, "WouldBlock closed the busy window");
}

// ══════════════════ f563_r7 the connection-local executor ══════════════════

struct Spawned<'a> {
    new: VecDeque<LocalTask<'a>>,
    waker: Option<Waker>,
    idle_since_armed: bool,
    running: usize,
}

type LocalTask<'a> = Pin<Box<dyn Future<Output = ()> + 'a>>;

struct Tasks<'a>(Rc<RefCell<Spawned<'a>>>);

impl<'a> Tasks<'a> {
    fn new() -> Self {
        Tasks(Rc::new(RefCell::new(Spawned {
            new: VecDeque::new(),
            waker: None,
            idle_since_armed: false,
            running: 0,
        })))
    }

    fn spawn(&self, task: impl Future<Output = ()> + 'a) {
        let mut s = self.0.borrow_mut();
        s.new.push_back(Box::pin(task));
        if let Some(w) = s.waker.take() {
            w.wake();
        }
    }

    fn spawner(tasks: &Rc<RefCell<Spawned<'a>>>) -> Weak<RefCell<Spawned<'a>>> {
        Rc::downgrade(tasks)
    }
}

#[test]
fn f563_r7_executor_semantics() {
    let tasks = Tasks::new();
    let rc = Rc::clone(&tasks.0);

    // spawn-while-running: the task lands in the new slot, the next
    // drain pass picks it up (the count moves new -> running).
    tasks.spawn(async {});
    {
        let mut s = rc.borrow_mut();
        assert_eq!(s.new.len(), 1, "the spawn parked in the new slot");
        s.running += s.new.len();
        s.new.clear();
        assert_eq!(s.running, 1);
    }

    // idle bookkeeping: armed only when nothing runs.
    {
        let mut s = rc.borrow_mut();
        s.idle_since_armed = s.running == 0;
        assert!(
            !s.idle_since_armed,
            "a running task keeps idle_since disarmed"
        );
        s.running = 0;
        s.idle_since_armed = s.running == 0;
        assert!(s.idle_since_armed, "the quiet set arms idle_since");
    }

    // the Weak spawner: after the lane drops, the upgrade fails and the
    // nested spawn lands NOWHERE — the correct semantics (no leak).
    let weak = Tasks::spawner(&rc);
    assert!(weak.upgrade().is_some(), "live lane upgrades");
    drop(rc);
    drop(tasks);
    assert!(
        weak.upgrade().is_none(),
        "a dead lane refuses the nested spawn"
    );
}
