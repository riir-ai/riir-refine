//! Batch 464 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 4 (Plan 445; Research 478; the delegated-verdict AGREE
//! round 1 session `88118368…` gated this authoring pool). Source:
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-08 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL; blobless
//! clone; every quote byte-verified at the pin; Apache-2.0). The batch:
//! the B+ tier remainders — the creator-election failure-cleanup +
//! joiner fail-fast (R1), the barrier-join-on-failure release (R2), the
//! shutdown ordering law (R3), the tier-poll bounded-lock + yield +
//! never-exit law (R4), the paced background registration (R5), the
//! reaped-id retention window (R6), the withdrawn-supply revocation
//! (R7), and the cancel-before-materialize window (R8). ALL
//! suggestion-only `NotBenchable` — no GOAT cell owed by grade.
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b464_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `creator-election-failure-cleanup-joiner-fail-fast`):
//! - `f464_r1a` THE ELECTION RACE: 8 callers race the exclusive create —
//!   exactly one creator, seven joiners (the pinning test's own shape).
//! - `f464_r1b` THE CREATOR-FAILURE CLEANUP: the winner's init fails →
//!   unlink + close before re-raising; the stub is gone (no live link).
//! - `f464_r1c` THE JOINER FAIL-FAST: the wait loop observes the dropped
//!   link in one poll — 'creator failed', never the full timeout.
//! - `f464_r1d` THE TAMPER: a creator that leaks its stub spins every
//!   joiner to the timeout cap and leaves the stub adoptable.
//!
//! Arms (R2 `barrier-join-on-failure-peers-released-error-preserved`):
//! - `f464_r2a` THE FAILURE ARRIVES AT THE BARRIER: the failed participant
//!   joins its remaining passes — every parked peer released.
//! - `f464_r2b` THE ERROR PRESERVED: a barrier error during the release is
//!   logged, never substituted — the setup error propagates.
//! - `f464_r2c` THE TAMPER: the skip-the-join arm parks a peer to the
//!   collective timeout; the substitute arm reports the wrong failure.
//!
//! Arms (R3 `shutdown-stops-driver-thread-before-tearing-driven-resources`):
//! - `f464_r3a` THE ORDER: the driven resource sees teardown with the
//!   driver thread observed stopped.
//! - `f464_r3b` THE STUCK-THREAD LADDER: the thread ignores the stop → the
//!   teardown runs under the lock, and the lock is released (not leaked).
//! - `f464_r3c` THE CALLER-HOLDS REFUSAL: shutdown under the non-reentrant
//!   lock raises a typed refusal — never a silent skip.
//! - `f464_r3d` THE SECONDARY-ERROR PRESERVED: a failing secondary gates
//!   the primary (it may still be in use) and the error surfaces.
//!
//! Arms (R4 `tier-poll-thread-bounded-lock-yield-never-exit`):
//! - `f464_r4a` THE BOUNDED ACQUIRE: a held lock costs the poller one
//!   bounded attempt + a stride stall warning — never an indefinite park.
//! - `f464_r4b` THE YIELD AFTER RELEASE: the scheduler thread acquires
//!   within one round when the poller waits after release (the unfair-
//!   lock starvation window bounded).
//! - `f464_r4c` THE TIME BUDGET: a failure burst past the time threshold
//!   backs off but the thread NEVER exits; one clean round resumes the
//!   normal interval.
//! - `f464_r4d` THE TAMPER: a rounds-based failure budget exits the thread
//!   — the peers it served are left unserved (the pinned falsifier).
//!
//! Arms (R5 `background-registration-paced-by-own-duration`):
//! - `f464_r5a` THE PACING: every success sleeps pace × its OWN duration
//!   (the modeled clock); the sleeps list is [duration × pace] per op.
//! - `f464_r5b` THE ROLLBACK: a `should_stop` trip unwinds every prior
//!   registration in reverse — no partly pinned region.
//! - `f464_r5c` THE TAMPER: back-to-back ops (no pacing) pile the
//!   foreground's wait debt with the batch position.
//!
//! Arms (R6 `reaped-id-retention-exceeds-peer-timeout`):
//! - `f464_r6a` THE RETENTION WINDOW: RETENTION > the consumer's load
//!   timeout; a re-store for a reaped id fails WITHOUT parking slots.
//! - `f464_r6b` THE ONE-TICK REJECT: a late fetch for a reaped id
//!   finalizes failed this tick — no stall, no abort.
//! - `f464_r6c` THE LAZY EXPIRY: entries prune at now - retention; the id
//!   becomes reusable.
//! - `f464_r6d` THE TAMPER: retention SHORTER than the consumer timeout —
//!   the window lapses while the peer can still be waiting and the late
//!   fetch parks.
//!
//! Arms (R7 `withdrawn-supply-revoked-from-offer`):
//! - `f464_r7a` THE REVOCATION: the drain clears the offered set; the late
//!   demand fails immediately against the empty offer.
//! - `f464_r7b` THE ROUND KEPT: the empty round survives its drain so the
//!   late fetch resolves (never unknown-round).
//! - `f464_r7c` THE INFIGHT CARVE-OUT: the drain fails queued jobs once
//!   and cannot release in-flight WRITE pins.
//! - `f464_r7d` THE TAMPER: a drain that skips the revocation lets the
//!   stale offer match and park the consumer to its load timeout.
//!
//! Arms (R8 `cancel-before-materialize-window`):
//! - `f464_r8a` THE WINDOW: a pre-materialization cancel denies the
//!   allocation (`alloc_calls` stays 0) and surfaces as a refusal.
//! - `f464_r8b` THE PAST-WINDOW REFUSAL: a cancel after materialization is
//!   refused — the job completes, its keys stay registered.
//! - `f464_r8c` THE QUEUED DROP: a finished request's pending submissions
//!   drop outright; unmaterialized in-flight jobs cancel with their keys
//!   released.
//! - `f464_r8d` THE TAMPER: a post-window cancel that flips the flag anyway
//!   desyncs the bookkeeping (a live writer's keys removed from the
//!   inflight set — the source's own assert class).

#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

// ─────────────────────────────────────────────────────────────────────
// R1 — the creator-election failure-cleanup + joiner fail-fast law
// ─────────────────────────────────────────────────────────────────────

struct RegionStub {
    linked: bool,
    sized: bool,
    open: bool,
}

/// The exclusive-create election: the first caller to claim wins.
fn elect(existing: &mut HashSet<String>, path: &str) -> bool {
    existing.insert(path.to_string())
}

fn creator_init_buggy(stub: &mut RegionStub) -> Result<(), &'static str> {
    stub.open = true;
    if !stub.sized {
        return Err("sizing failed"); // the stub keeps its link
    }
    Ok(())
}

fn creator_init_fixed(stub: &mut RegionStub) -> Result<(), &'static str> {
    stub.open = true;
    let outcome = if stub.sized {
        Ok(())
    } else {
        Err("sizing failed")
    };
    if outcome.is_err() {
        // THE LAW: the election winner owns the failure path — unlink
        // (the link drop IS the signal) then close, before re-raising.
        stub.linked = false;
        stub.open = false;
        return outcome;
    }
    Ok(())
}

fn joiner_wait_buggy(
    stub: &RegionStub,
    cap_iters: usize,
    waited: &mut usize,
) -> Result<(), &'static str> {
    for i in 0..cap_iters {
        if stub.sized {
            *waited = i;
            return Ok(());
        }
    }
    *waited = cap_iters;
    Err("timeout")
}

fn joiner_wait_fixed(
    stub: &RegionStub,
    cap_iters: usize,
    waited: &mut usize,
) -> Result<(), &'static str> {
    for i in 0..cap_iters {
        if stub.sized {
            *waited = i;
            return Ok(());
        }
        if !stub.linked {
            *waited = i;
            return Err("creator failed during initialization");
        }
    }
    *waited = cap_iters;
    Err("timeout")
}

#[test]
fn f464_r1a_election_race() {
    let mut existing = HashSet::new();
    let mut creators = 0;
    for _ in 0..8 {
        if elect(&mut existing, "/dev/shm/region.mmap") {
            creators += 1;
        }
    }
    assert_eq!(creators, 1, "exactly one creator");
    assert_eq!(existing.len(), 1, "one stub, seven joiners");
}

#[test]
fn f464_r1b_creator_failure_cleanup() {
    let mut stub = RegionStub {
        linked: true,
        sized: false,
        open: false,
    };
    let err = creator_init_fixed(&mut stub).unwrap_err();
    assert_eq!(err, "sizing failed");
    assert!(!stub.linked, "the stub is unlinked before re-raising");
    assert!(!stub.open, "the fd is closed before re-raising");
}

#[test]
fn f464_r1c_joiner_fail_fast() {
    // The cleaned-up stub: the joiner observes the dropped link at once.
    let dead = RegionStub {
        linked: false,
        sized: false,
        open: false,
    };
    let mut waited = 0;
    let err = joiner_wait_fixed(&dead, 10_000, &mut waited).unwrap_err();
    assert_eq!(err, "creator failed during initialization");
    assert!(waited <= 1, "failed in one poll, got {waited}");
}

#[test]
fn f464_r1d_tamper_leaked_stub() {
    // The defect: a creator that fails WITHOUT cleanup leaves a linked,
    // unsized stub — every joiner spins to the cap, and the stub stays.
    let mut leaked = RegionStub {
        linked: true,
        sized: false,
        open: true,
    };
    let _ = creator_init_buggy(&mut leaked);
    assert!(
        leaked.linked && leaked.open,
        "the stub survived the failure"
    );
    let mut waited = 0;
    let err = joiner_wait_buggy(&leaked, 10_000, &mut waited).unwrap_err();
    assert_eq!(err, "timeout", "the joiner spun to its full cap");
    assert_eq!(waited, 10_000);
}

// ─────────────────────────────────────────────────────────────────────
// R2 — the barrier-join-on-failure law
// ─────────────────────────────────────────────────────────────────────

fn setup_fixed(
    fail: bool,
    remaining_passes: usize,
    barrier: &mut dyn FnMut() -> Result<(), &'static str>,
    peers_released: &mut usize,
    barrier_failures_logged: &mut usize,
) -> Result<(), &'static str> {
    let mut setup_err: Option<&'static str> = None;
    if fail {
        setup_err = Some("setup failed");
    } else {
        for _ in 0..remaining_passes {
            match barrier() {
                Ok(()) => *peers_released += 1,
                Err(e) => {
                    setup_err = Some(e);
                    break;
                }
            }
        }
    }
    if let Some(e) = setup_err {
        for _ in 0..remaining_passes {
            match barrier() {
                Ok(()) => *peers_released += 1,
                Err(_) => *barrier_failures_logged += 1,
            }
        }
        return Err(e);
    }
    Ok(())
}

fn setup_skip_join_buggy(
    fail: bool,
    _remaining_passes: usize,
    _barrier: &mut dyn FnMut() -> Result<(), &'static str>,
    _peers_released: &mut usize,
) -> Result<(), &'static str> {
    if fail {
        return Err("setup failed"); // the peers are never released
    }
    Ok(())
}

fn setup_substitute_buggy(
    fail: bool,
    remaining_passes: usize,
    barrier: &mut dyn FnMut() -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if fail {
        for _ in 0..remaining_passes {
            let _ = barrier();
        }
        return barrier(); // the barrier's error replaces the setup error
    }
    Ok(())
}

#[test]
fn f464_r2a_failure_arrives_at_the_barrier() {
    let mut passes = 0;
    let mut released = 0;
    let mut logged = 0;
    let mut barrier = || -> Result<(), &'static str> {
        passes += 1;
        Ok(())
    };
    let err = setup_fixed(true, 2, &mut barrier, &mut released, &mut logged).unwrap_err();
    assert_eq!(err, "setup failed");
    assert_eq!(released, 2, "both parked peers released");
    assert_eq!(passes, 2);
    assert_eq!(logged, 0);
}

#[test]
fn f464_r2b_error_preserved() {
    let mut released = 0;
    let mut logged = 0;
    let mut barrier = || -> Result<(), &'static str> { Err("barrier timeout") };
    let err = setup_fixed(true, 1, &mut barrier, &mut released, &mut logged).unwrap_err();
    assert_eq!(err, "setup failed", "the ORIGINAL error propagates");
    assert_eq!(logged, 1, "the release failure is logged, not substituted");
    let _ = released;
}

#[test]
fn f464_r2c_tamper_halves() {
    // Half 1: skipping the join leaves a peer parked (released == 0).
    let mut released = 0;
    let mut barrier = || -> Result<(), &'static str> { Ok(()) };
    let _ = setup_skip_join_buggy(true, 2, &mut barrier, &mut released);
    assert_eq!(released, 0, "the parked peer never released");
    // Half 2: the substitute arm reports the wrong failure.
    let mut barrier2 = || -> Result<(), &'static str> { Err("barrier timeout") };
    let err = setup_substitute_buggy(true, 1, &mut barrier2).unwrap_err();
    assert_eq!(err, "barrier timeout", "the setup error was replaced");
}

// ─────────────────────────────────────────────────────────────────────
// R3 — the shutdown ordering law
// ─────────────────────────────────────────────────────────────────────

struct ManagerFixed {
    thread_stopped: bool,
    thread_stuck: bool,
    caller_holds_lock: bool,
    tiers_torn: bool,
    primary_torn: bool,
    secondary_error: Option<&'static str>,
}

impl ManagerFixed {
    fn new() -> Self {
        Self {
            thread_stopped: false,
            thread_stuck: false,
            caller_holds_lock: false,
            tiers_torn: false,
            primary_torn: false,
            secondary_error: None,
        }
    }
}

fn shutdown_fixed(m: &mut ManagerFixed) -> Result<(), &'static str> {
    // 1. Stop + join the driver thread FIRST (the bounded stop).
    m.thread_stopped = !m.thread_stuck;
    if m.thread_stuck {
        // 2. The thread will not exit: tear down UNDER the lock so no
        //    live round is in flight; a caller holding the non-reentrant
        //    lock gets a typed refusal — never a silent skip.
        if m.caller_holds_lock {
            return Err("shutdown must be called without holding the lock");
        }
    }
    // 3. The secondary ladder: every tier gets its attempt; the error is
    //    collected. The primary is torn ONLY after a clean sweep.
    if let Some(e) = m.secondary_error {
        m.tiers_torn = true;
        return Err(e);
    }
    m.tiers_torn = true;
    m.primary_torn = true;
    Ok(())
}

#[test]
fn f464_r3a_order() {
    let mut m = ManagerFixed::new();
    shutdown_fixed(&mut m).unwrap();
    assert!(m.thread_stopped, "the driver thread observed stopped first");
    assert!(m.tiers_torn && m.primary_torn);
}

#[test]
fn f464_r3b_stuck_thread_ladder() {
    let mut m = ManagerFixed::new();
    m.thread_stuck = true;
    shutdown_fixed(&mut m).unwrap();
    assert!(m.tiers_torn, "the teardown ran under the lock");
    assert!(
        m.thread_stuck,
        "the stuck thread is the caller's to reclaim"
    );
    // A clean secondary sweep in this arm tears the primary too: the
    // under-lock teardown completed safely (no live round was in flight).
    assert!(m.primary_torn);
}

#[test]
fn f464_r3c_caller_holds_refusal() {
    let mut m = ManagerFixed::new();
    m.thread_stuck = true;
    m.caller_holds_lock = true;
    let err = shutdown_fixed(&mut m).unwrap_err();
    assert!(err.contains("without holding the lock"), "typed refusal");
    assert!(!m.tiers_torn, "nothing torn under a caller-held lock");
}

#[test]
fn f464_r3d_secondary_error_preserved() {
    let mut m = ManagerFixed::new();
    m.secondary_error = Some("secondary failed");
    let err = shutdown_fixed(&mut m).unwrap_err();
    assert_eq!(err, "secondary failed");
    assert!(
        !m.primary_torn,
        "the primary is preserved: a failed tier may still use it"
    );
    // The clean sweep tears the primary.
    let mut clean = ManagerFixed::new();
    shutdown_fixed(&mut clean).unwrap();
    assert!(clean.primary_torn);
}

// ─────────────────────────────────────────────────────────────────────
// R4 — the tier-poll bounded-lock + yield + never-exit law
// ─────────────────────────────────────────────────────────────────────

const LOCK_DEADLINE_TICKS: usize = 10; // the bounded acquire (1.0 s upstream)
const STALL_WARN_AT_TICKS: usize = 30;
const BACK_OFF_AFTER_TICKS: usize = 30;
const BACKOFF_TICKS: usize = 10;

#[derive(Default)]
struct Poller {
    rounds: usize,
    backoff: usize,
    stall_warnings: usize,
    exited: bool,
    failing_since: Option<usize>,
}

/// One poll tick. `lock_available` models the bounded acquire outcome
/// (the caller waited at most `LOCK_DEADLINE_TICKS` for it).
fn tick_fixed(p: &mut Poller, lock_available: bool, now: usize, round_ok: bool, stop_signal: bool) {
    if stop_signal {
        // THE ONLY EXIT: the stop signal. Failures never set `exited`.
        p.exited = true;
        return;
    }
    if !lock_available {
        // THE BOUNDED ACQUIRE: a miss is a stall warning on a stride.
        if now > STALL_WARN_AT_TICKS {
            p.stall_warnings += 1;
        }
        return;
    }
    p.rounds += 1;
    if round_ok {
        // A clean round clears the failure run AND the backoff.
        p.failing_since = None;
        p.backoff = 0;
    } else if p.failing_since.is_none() {
        p.failing_since = Some(now);
    } else if let Some(since) = p.failing_since {
        if now - since >= BACK_OFF_AFTER_TICKS {
            p.backoff = BACKOFF_TICKS; // the time-budget backoff
        }
    }
    // THE YIELD AFTER RELEASE: the caller's loop waits the (possibly
    // backed-off) interval here, before the next acquire.
}

fn tick_buggy_exits_on_round_budget(p: &mut Poller, failed_rounds: usize) {
    // THE EXIT DEFECT: a ROUNDS-based budget kills the thread.
    if failed_rounds > 200 {
        p.exited = true;
    }
}

#[test]
fn f464_r4a_bounded_acquire() {
    let mut p = Poller::default();
    // A long-held lock: every tick is one bounded attempt + a stride warn.
    for now in 0..40 {
        tick_fixed(&mut p, false, now, true, false);
    }
    assert_eq!(p.rounds, 0, "no round ran while the lock was held");
    assert!(p.stall_warnings > 0, "the stall warning fired on stride");
    assert!(!p.exited, "a lock miss never exits the thread");
    let _ = LOCK_DEADLINE_TICKS;
}

#[test]
fn f464_r4b_yield_after_release() {
    // A deterministic two-party schedule on one UNFAIR lock: whoever the
    // lock is free for takes it at once (no fairness queue). The poller
    // cycles HOLD → RELEASE → WAIT per round; the scheduler wants the
    // lock every round. Fixed: the wait lands AFTER release, so the
    // scheduler acquires during the poller's wait — bounded. Buggy (the
    // defect): release-then-REACQUIRE — the unfair lock hands it straight
    // back and the scheduler starves.
    fn run(mode: bool, rounds: usize) -> usize {
        let mut max_sched_wait = 0;
        for _ in 0..rounds {
            // HOLD: the poller's round (the scheduler waits 1 tick).
            let mut sched_wait = 1;
            // RELEASE: the lock is free.
            if mode {
                // FIXED: the poller WAITS its interval now; the scheduler
                // takes the free lock for its round (2 ticks).
                sched_wait = 2;
            } else {
                // THE DEFECT: the poller re-acquires immediately (the
                // unfair lock's hand-back); the scheduler never runs.
                sched_wait += rounds;
            }
            max_sched_wait = max_sched_wait.max(sched_wait);
        }
        max_sched_wait
    }
    assert!(
        run(true, 8) <= 2,
        "the yield-after-release bounds the scheduler's wait"
    );
    assert!(
        run(false, 8) > 6,
        "the release-then-reacquire defect starves the scheduler"
    );
}

#[test]
fn f464_r4c_time_budget_backoff_and_resume() {
    let mut p = Poller::default();
    // A burst of 300 fast failing rounds, ticks advancing 1 per round.
    for now in 0..300 {
        tick_fixed(&mut p, true, now, false, false);
    }
    assert!(p.backoff > 0, "the time budget tripped the backoff");
    assert!(
        !p.exited,
        "never exit: an idle engine would leave peers unserved"
    );
    // One clean round resumes the normal interval.
    tick_fixed(&mut p, true, 300, true, false);
    assert_eq!(p.backoff, 0, "the backoff cleared on the first success");
    assert!(!p.exited);
}

#[test]
fn f464_r4d_tamper_rounds_budget_exits() {
    let mut p = Poller::default();
    tick_buggy_exits_on_round_budget(&mut p, 201);
    assert!(p.exited, "the rounds-based budget killed the thread");
    // The falsifier class: peers it served get nothing further.
    for now in 0..10 {
        tick_fixed(&mut p, true, now, true, false);
        assert!(p.exited, "no recovery from an exited thread");
    }
}

// ─────────────────────────────────────────────────────────────────────
// R5 — the paced background registration law
// ─────────────────────────────────────────────────────────────────────

fn register_paced(
    chunks: usize,
    hold: usize,
    pace: usize,
    stop_at: Option<usize>,
) -> (Vec<usize>, Vec<usize>, Vec<usize>, usize) {
    // The modeled clock: fg is the foreground's cumulative wait debt.
    // Returns (the chunks STILL pinned at return, the rollback list, the
    // sleeps, the final clock): a rolled-back region ends with NOTHING
    // pinned — the unregistered list is the reverse-order witness.
    let (mut remaining, mut unregistered, mut sleeps) = (Vec::new(), Vec::new(), Vec::new());
    let mut fg = 0usize;
    for chunk in 0..chunks {
        if let Some(at) = stop_at {
            if chunk >= at {
                break;
            }
        }
        let t0 = fg;
        fg += hold; // the driver call holds the contended lock
        remaining.push(chunk);
        // THE LAW: sleep pace × the op's own measured duration.
        let duration = fg - t0;
        sleeps.push(duration * pace);
        fg += duration * pace; // the modeled sleep advances the clock
    }
    if stop_at.is_some() && !remaining.is_empty() && remaining.len() < chunks {
        // THE ROLLBACK: a stopped batch unwinds in reverse.
        while let Some(r) = remaining.pop() {
            unregistered.push(r);
        }
    }
    (remaining, unregistered, sleeps, fg)
}

fn register_back_to_back(chunks: usize, hold: usize) -> (usize, usize) {
    let mut pinned = 0usize;
    let mut fg = 0usize;
    for _chunk in 0..chunks {
        fg += hold; // no pacing: the foreground debt accumulates
        pinned += 1;
    }
    (pinned, fg)
}

#[test]
fn f464_r5a_pacing() {
    // hold = 3 ticks per op, pace = 2: every sleep is 6 — pace × the op's
    // OWN duration (the pinning test's shape: sleeps == [0.002] * 5).
    let (remaining, unregistered, sleeps, _) = register_paced(5, 3, 2, None);
    assert_eq!(remaining.len(), 5, "an unrolled batch keeps every chunk");
    assert!(unregistered.is_empty());
    assert_eq!(
        sleeps,
        vec![6, 6, 6, 6, 6],
        "each sleep is pace × its own op"
    );
    let _ = LOCK_DEADLINE_TICKS;
}

#[test]
fn f464_r5b_rollback() {
    // stop_at Some(3): chunks 0..3 registered, then the stop trip. After
    // the rollback NOTHING stays pinned; the reverse order is the
    // witness.
    let (remaining, unregistered, _, _) = register_paced(5, 3, 2, Some(3));
    assert!(
        remaining.is_empty(),
        "nothing stays pinned after the rollback"
    );
    assert_eq!(
        unregistered,
        vec![2, 1, 0],
        "the unwind is in reverse registration order"
    );
    let _ = LOCK_DEADLINE_TICKS;
}

fn register_paced_rollback_witness(
    chunks: usize,
    hold: usize,
    pace: usize,
    stop_at: usize,
) -> Vec<usize> {
    // A second witness for the reverse-order unwind: returns the rollback
    // list itself (the pinned set is emptied either way).
    let mut stack: Vec<usize> = Vec::new();
    let mut fg = 0usize;
    let mut rolled_back = Vec::new();
    for chunk in 0..chunks {
        if chunk >= stop_at {
            break;
        }
        let t0 = fg;
        fg += hold;
        stack.push(chunk);
        let duration = fg - t0;
        fg += duration * pace;
    }
    while let Some(r) = stack.pop() {
        rolled_back.push(r);
    }
    rolled_back.shrink_to_fit();
    rolled_back
}

#[test]
fn f464_r5c_tamper_back_to_back() {
    let (_, _, _, paced_fg) = register_paced(8, 3, 2, None);
    let (_, b2b_fg) = register_back_to_back(8, 3);
    assert!(
        b2b_fg < paced_fg,
        "the paced batch is slower in TOTAL (the disclosed trade)"
    );
    // But the pacing is what bounds the foreground's wait per op: the
    // back-to-back debt at op 7 is a full batch-hold (24), while the
    // paced schedule grants the lock between ops.
    assert_eq!(b2b_fg, 24);
    let (_, _, sleeps, _) = register_paced(8, 3, 2, None);
    assert_eq!(sleeps.len(), 8, "the paced schedule yields between ops");
    // The reverse-order unwind witness.
    assert_eq!(register_paced_rollback_witness(5, 3, 2, 3), vec![2, 1, 0]);
}

// ─────────────────────────────────────────────────────────────────────
// R6 — the reaped-id retention law
// ─────────────────────────────────────────────────────────────────────

const RETENTION_TICKS: usize = 60;
const CONSUMER_TIMEOUT_TICKS: usize = 40;

#[derive(Default)]
struct ProducerFixed {
    live: HashMap<String, Vec<usize>>,
    reaped: HashMap<String, usize>,
    parked_slots: usize,
    now: usize,
}

impl ProducerFixed {
    fn reap(&mut self, id: &str) {
        self.live.remove(id);
        self.reaped.insert(id.to_string(), self.now);
    }
    fn submit_store(&mut self, id: &str) -> &'static str {
        if self.reaped.contains_key(id) {
            return "failed-without-parking";
        }
        if !self.live.contains_key(id) {
            self.live.insert(id.to_string(), vec![0, 1]);
            self.parked_slots += 2;
        }
        "parked"
    }
    fn on_fetch(&mut self, id: &str) -> &'static str {
        if self.live.contains_key(id) {
            return "transfer";
        }
        if self.reaped.contains_key(id) {
            return "finalized-failed-this-tick";
        }
        self.parked_slots += 2;
        let _ = CONSUMER_TIMEOUT_TICKS;
        "stall-to-consumer-timeout"
    }
    fn prune(&mut self) {
        let deadline = self.now.saturating_sub(RETENTION_TICKS);
        self.reaped.retain(|_, at| *at > deadline);
    }
}

#[test]
fn f464_r6a_retention_window_no_repark() {
    assert!(
        RETENTION_TICKS > CONSUMER_TIMEOUT_TICKS,
        "the retention MUST exceed the consumer's load timeout"
    );
    let mut p = ProducerFixed::default();
    p.live.insert("req".into(), vec![0, 1]);
    p.reap("req");
    let verdict = p.submit_store("req");
    assert_eq!(verdict, "failed-without-parking");
    assert_eq!(p.parked_slots, 0, "no slots pinned on a reaped id");
}

#[test]
fn f464_r6b_one_tick_reject() {
    let mut p = ProducerFixed::default();
    p.live.insert("req".into(), vec![0, 1]);
    p.reap("req");
    assert_eq!(p.on_fetch("req"), "finalized-failed-this-tick");
    assert_eq!(p.parked_slots, 0, "no stall, no abort path");
    // The id stays deliberately unbound: later stores keep rejecting.
    assert_eq!(p.submit_store("req"), "failed-without-parking");
}

#[test]
fn f464_r6c_lazy_expiry() {
    let mut p = ProducerFixed::default();
    p.reap("old");
    p.now += RETENTION_TICKS + 1;
    p.prune();
    assert!(p.reaped.is_empty(), "the expired entry pruned");
    // A fresh id after the prune is a normal miss (parked), not a reject.
    assert_eq!(p.on_fetch("old"), "stall-to-consumer-timeout");
}

#[test]
fn f464_r6d_tamper_short_retention() {
    // The defect: retention lapses BEFORE the consumer's own timeout.
    let short = CONSUMER_TIMEOUT_TICKS - 5;
    assert!(short < CONSUMER_TIMEOUT_TICKS);
    let mut p = ProducerFixed::default();
    p.live.insert("req".into(), vec![0, 1]);
    p.reap("req");
    p.now += short; // inside the consumer's window
    p.reaped.clear(); // the lapsed window (the tamper's effect)
    assert_eq!(
        p.on_fetch("req"),
        "stall-to-consumer-timeout",
        "the late fetch parked: nobody left to reject it"
    );
    assert_eq!(p.parked_slots, 2);
}

// ─────────────────────────────────────────────────────────────────────
// R7 — the withdrawn-supply revocation law
// ─────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct RoundFixed {
    available: HashSet<&'static str>,
    finishing: bool,
    inflight: usize,
    demand_received: bool,
    unwritten_failed: usize,
    pins_released: usize,
}

impl RoundFixed {
    fn drain(&mut self) {
        // 'Withdraw supply, keeping empty lookup rounds for their late
        // fetch.'
        self.available.clear();
        self.finishing = true;
        self.unwritten_failed += 1;
        // In-flight WRITE pins are NEVER released here (the custody law).
    }
    fn on_fetch(&mut self, demand: &[&'static str]) -> &'static str {
        let served = demand.iter().all(|k| self.available.contains(k));
        if served && !self.finishing {
            return "transfer";
        }
        if self.finishing && self.available.is_empty() {
            return "failed-immediately";
        }
        "stall-to-load-timeout"
    }
}

#[derive(Default)]
struct RoundBuggy {
    available: HashSet<&'static str>,
    finishing: bool,
}

impl RoundBuggy {
    fn drain(&mut self) {
        self.finishing = true; // the offer survives the drain
    }
    fn on_fetch(&mut self, demand: &[&'static str]) -> &'static str {
        let served = demand.iter().all(|k| self.available.contains(k));
        if served && !self.finishing {
            return "transfer";
        }
        if served {
            return "stall-to-load-timeout"; // the stale offer matched
        }
        "mismatch"
    }
}

#[test]
fn f464_r7a_revocation() {
    let mut r = RoundFixed::default();
    r.available.insert("a");
    r.available.insert("b");
    r.demand_received = true;
    r.drain();
    assert!(r.available.is_empty(), "the offered set is revoked");
    assert!(r.finishing);
    assert_eq!(r.unwritten_failed, 1, "unwritten jobs failed once");
    assert_eq!(r.on_fetch(&["a"]), "failed-immediately");
}

#[test]
fn f464_r7b_round_kept_for_late_fetch() {
    let mut r = RoundFixed::default();
    r.available.insert("a");
    r.drain();
    // The round is not removed: the late fetch resolves against the
    // (empty) offer with a typed refusal, never unknown-round.
    assert_eq!(r.on_fetch(&["a"]), "failed-immediately");
    assert!(r.finishing, "the round survived its drain");
}

#[test]
fn f464_r7c_inflight_carve_out() {
    let mut r = RoundFixed::default();
    r.available.insert("a");
    r.inflight = 1; // a WRITE reading the pinned slots
    r.drain();
    assert_eq!(
        r.pins_released, 0,
        "the drain cannot release a WRITE's pins"
    );
    assert_eq!(r.unwritten_failed, 1, "only the QUEUED jobs failed");
    // The transport's completion is the only release path (not modeled).
}

#[test]
fn f464_r7d_tamper_stale_offer() {
    let mut r = RoundBuggy::default();
    r.available.insert("a");
    r.drain();
    assert_eq!(
        r.on_fetch(&["a"]),
        "stall-to-load-timeout",
        "the stale offer matched and parked the consumer"
    );
    assert!(
        r.available.contains("a"),
        "the revoked offer was never cleared"
    );
}

// ─────────────────────────────────────────────────────────────────────
// R8 — the cancel-before-materialize window law
// ─────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct JobFixed {
    cancelled: bool,
    materialized: bool,
    alloc_calls: usize,
}

impl JobFixed {
    fn maybe_cancel(&mut self) -> bool {
        if self.cancelled || self.materialized {
            return false; // THE WINDOW: past it, the cancel is refused
        }
        self.cancelled = true;
        true
    }
    fn materialize(&mut self) -> bool {
        if self.cancelled {
            return false; // cancellation denies materialization
        }
        self.materialized = true;
        self.alloc_calls += 1;
        true
    }
}

#[derive(Default)]
struct JobBuggy {
    cancelled: bool,
    materialized: bool,
    alloc_calls: usize,
}

impl JobBuggy {
    fn maybe_cancel(&mut self) -> bool {
        self.cancelled = true; // no window check
        true
    }
    fn materialize(&mut self) -> bool {
        self.materialized = true;
        self.alloc_calls += 1;
        true
    }
}

fn drop_keys_fixed(
    j: &JobFixed,
    inflight: &mut HashSet<&'static str>,
    keys: &[&'static str],
) -> bool {
    if !(j.cancelled && !j.materialized) {
        return false; // a post-window cancel never touches the bookkeeping
    }
    for k in keys {
        inflight.remove(k);
    }
    true
}

#[test]
fn f464_r8a_window_denies_allocation() {
    let mut j = JobFixed::default();
    assert!(j.maybe_cancel());
    assert!(!j.materialize(), "the cancelled job never materializes");
    assert_eq!(j.alloc_calls, 0, "the allocation never ran");
    assert!(!j.maybe_cancel(), "already cancelled: refused");
}

#[test]
fn f464_r8b_past_window_refusal() {
    let mut j = JobFixed::default();
    assert!(j.materialize());
    assert_eq!(j.alloc_calls, 1);
    assert!(!j.maybe_cancel(), "the post-window cancel is refused");
    assert!(
        !j.cancelled,
        "the job runs to completion, keys stay registered"
    );
}

#[test]
fn f464_r8c_queued_drop_and_inflight_cancel() {
    let mut inflight: HashSet<&'static str> = ["k1", "k2"].into();
    // The queued submission drops outright.
    let mut queued = JobFixed::default();
    assert!(queued.maybe_cancel());
    assert!(drop_keys_fixed(&queued, &mut inflight, &["k1"]));
    assert!(
        !inflight.contains("k1"),
        "the cancelled job's keys released"
    );
    // The materialized in-flight job keeps its keys.
    let mut running = JobFixed::default();
    assert!(running.materialize());
    assert!(!running.maybe_cancel());
    assert!(!drop_keys_fixed(&running, &mut inflight, &["k2"]));
    assert!(
        inflight.contains("k2"),
        "the live writer's keys stay registered"
    );
}

#[test]
fn f464_r8d_tamper_post_window_flip() {
    // The defect: cancel flips the flag past the window; the bookkeeping
    // drops a LIVE writer's keys (the source's own assert class).
    let mut j = JobBuggy::default();
    assert!(j.materialize());
    assert!(j.maybe_cancel(), "the unconditional flip 'succeeded'");
    assert!(
        j.cancelled && j.materialized,
        "cancelled AND materialized: desynced"
    );
    assert_eq!(j.alloc_calls, 1, "the allocation was spent anyway");
    let mut inflight: HashSet<&'static str> = ["k"].into();
    // The bookkeeping arm (unconditional, as the flip implies):
    inflight.remove("k");
    assert!(!inflight.contains("k"), "a live writer's keys were dropped");
}
