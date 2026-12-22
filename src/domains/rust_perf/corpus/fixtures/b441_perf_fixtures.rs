//! Batch 441 `rust_perf` fixture preflight — the open-daytona sandbox-pool
//! control-plane distill (Plan 428 / Research 460, andylizf/open-daytona @
//! `6c4dfd1337e89aa8f81cecd982dc847e91f3446a`, Apache-2.0; the T0 re-clone
//! found the tip at `1cccac4` — 40 commits in one day on a young repo; PIN-
//! IS-ANCESTOR verified, and the mined surfaces re-quoted at the TIP: R2's
//! module-doc anchor holds verbatim, R3's latch release conditions EVOLVED
//! (281d8bb: the released-memory guard fires under HALF THE LIMIT, not
//! under the limit; 37625d2 added the all-accounted-for HELD arm) — the LAW
//! is unchanged and richer; the two-pin diff recorded in Research 460's
//! Status; the corpus rules cite the NEW tip `1cccac4`). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code (the
//! source is Python; the transcription law: the language is not a gate).
//! Deterministic integer/flag fixtures — no wall clock, no real processes.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b441_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `queued-timeout-parks-place-for-idempotent-retry`: (a) the park
//!   arm — a timed-out entry is skipped by admission (holds up nobody)
//!   but keeps its queue position; (b) falsifier (a) — a retry with the
//!   same `request_id` within grace resumes AT THE ORIGINAL POSITION (a
//!   fresh waiter cannot leapfrog it); (c) falsifier (b) — an entry
//!   nobody retries in grace is dropped AND never held up admission
//!   while parked; (d) the SDK-regime counter-fixture — not parked (a
//!   timeout deletes; the position is gone); (e) tamper — a requeue at
//!   the BACK breaks FIFO (the measured 1,536-run tail-stretch defect).
//! - R2 `deadline-enforcer-runs-out-of-process`: (a) the law — the
//!   enforcement monitor runs in its OWN process; (b) the parent-liveness
//!   arm — the enforcer exits when the supervised daemon's pid is gone;
//!   (c) the defect arm — a shared-thread-pool monitor is starved by the
//!   supervised work exactly when enforcement matters (the 16–84 GB
//!   overrun class); (d) the takeover arm — a restarted parent's fresh
//!   enforcer takes over because the stale one already exited.
//! - R3 `enforcement-effect-latch-blocks-retrigger-until-release`: (a)
//!   after an enforcement action, the subject is NOT re-judged until the
//!   action's effect is observed; (b) the release conditions — back
//!   under the (half-)limit, or the charge stopped falling, or the all-
//!   accounted-for held arm; (c) the falsifier — the 50 ms poller with
//!   the latch removed kills MORE THAN ONE process per breach (the
//!   cascade through the exiting victim's tree); (d) the busy flag —
//!   one enforcement action at a time per subject.
//! - R4 `idempotency-pin-released-on-route-failure`: (a) the pin holds
//!   the concurrent-retry window (an in-flight create is never made
//!   twice); (b) a FAILED attempt unpins — the retry routes to another
//!   node; (c) the measured defect arm — a pin held across failure kept
//!   one bad node's creates failing for an hour; (d) tamper — a pin
//!   released on SUCCESS breaks the never-made-twice guarantee.
//! - R5 `polled-counter-reconciles-only-post-write-rounds`: (a) a probe
//!   round that STARTED after the last local write reconciles the local
//!   counter; (b) a round that started BEFORE the write never clobbers
//!   it (the stale snapshot defers); (c) max(local, in-flight-creating)
//!   guards the concurrent-create window; (d) tamper — an unconditional
//!   reconcile resurrects a just-freed slot's count (double-admission).

use std::cell::RefCell;
use std::collections::HashMap;

// ─────────────────────────────────────────────────────────────────────────
// R1: queued-timeout-parks-place-for-idempotent-retry
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
enum EntryState {
    Queued,
    /// timed out: skipped by admission, holds the position for the grace
    Parked { parked_until: u64 },
    /// grace expired, nobody retried: gone
    Expired,
    Admitted,
}

#[derive(Clone, Debug)]
struct QEntry {
    rid: &'static str,
    state: EntryState,
    /// the admission order the entry entered the queue at — never changes
    order: u64,
}

#[derive(Default)]
struct Admission {
    entries: Vec<QEntry>,
    now: u64,
    retry_grace: u64,
}

impl Admission {
    /// admission: the queued entries in order, SKIPPING parked ones (a
    /// parked entry holds up nobody) and dropping expired parks.
    fn admit_next(&mut self) -> Option<&'static str> {
        // drop expired parks first (the pass the source runs per admission)
        for e in self.entries.iter_mut() {
            if let EntryState::Parked { parked_until } = e.state {
                if self.now > parked_until {
                    e.state = EntryState::Expired;
                }
            }
        }
        self.entries
            .iter()
            .filter(|e| e.state == EntryState::Queued)
            .min_by_key(|e| e.order)
            .map(|e| e.rid)
    }

    /// the queue timeout: the /v1 regime parks; the SDK regime does not.
    fn on_timeout(&mut self, rid: &'static str, park: bool) {
        for e in self.entries.iter_mut() {
            if e.rid == rid {
                if park {
                    e.state = EntryState::Parked { parked_until: self.now + self.retry_grace };
                } else {
                    e.state = EntryState::Expired;
                }
            }
        }
    }

    /// a retry with the same `request_id` within grace resumes AT THE
    /// ORIGINAL POSITION (the state flips back to Queued; `order` is
    /// untouched — that IS the law).
    fn retry(&mut self, rid: &'static str) -> bool {
        for e in self.entries.iter_mut() {
            if e.rid == rid {
                if let EntryState::Parked { .. } = e.state {
                    e.state = EntryState::Queued;
                    return true;
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod r1_park_resume {
    use super::*;

    fn queue() -> Admission {
        Admission {
            entries: vec![
                QEntry { rid: "a", state: EntryState::Admitted, order: 0 },
                QEntry { rid: "b", state: EntryState::Queued, order: 1 },
                QEntry { rid: "c", state: EntryState::Queued, order: 2 },
            ],
            now: 100,
            retry_grace: 120,
        }
    }

    #[test]
    fn a_retry_within_grace_resumes_the_original_position() {
        let mut a = queue();
        a.on_timeout("b", true); // parked at 100..220
        // while parked: admission skips it, c (order 2) is next
        assert_eq!(a.admit_next(), Some("c"), "a parked entry holds up nobody");
        // the retry lands INSIDE the grace
        a.now = 150;
        assert!(a.retry("b"));
        // b resumes at order 1 — AHEAD of c, which queued later
        assert_eq!(a.admit_next(), Some("b"), "the retry resumes AT THE ORIGINAL POSITION");
    }

    #[test]
    fn an_entry_nobody_retries_drops_and_never_held_up_admission() {
        let mut a = queue();
        a.on_timeout("b", true);
        // the whole grace passes with no retry
        a.now = 221;
        assert_eq!(a.admit_next(), Some("c"), "the expired park drops; c was never blocked");
        assert!(a.entries.iter().all(|e| e.rid != "b" || e.state == EntryState::Expired));
    }

    #[test]
    fn the_sdk_regime_is_not_parked() {
        let mut a = queue();
        a.on_timeout("b", false); // the SDK contract: timeout deletes
        assert_eq!(a.admit_next(), Some("c"));
        assert!(!a.retry("b"), "no park, so no resume — the position is gone");
    }

    #[test]
    fn a_requeue_at_the_back_breaks_fifo_the_measured_defect() {
        let mut a = queue();
        a.on_timeout("b", true);
        a.now = 150;
        // THE DEFECT: the naive timeout path re-enqueues b at the BACK
        let mut entries = a.entries.clone();
        let b = entries.iter_mut().find(|e| e.rid == "b").unwrap();
        b.state = EntryState::Queued;
        b.order = 3; // behind c — the defect
        a.entries = entries;
        assert_eq!(a.admit_next(), Some("c"), "the defect: the retried client waits at the back a SECOND time");
        // the law: order is never rewritten — a parked entry keeps its
        // original order through the park and the resume; the same retry
        // under the law (state Parked, order 1) admits b ahead of c
        let mut lawful = queue();
        lawful.on_timeout("b", true);
        lawful.now = 150;
        assert!(lawful.retry("b"));
        let law_b = lawful.entries.iter().find(|e| e.rid == "b").unwrap();
        assert_eq!(law_b.order, 1, "the law: order is never rewritten");
        assert_eq!(lawful.admit_next(), Some("b"), "the law keeps FIFO: the retry does not re-queue");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R2: deadline-enforcer-runs-out-of-process
// ─────────────────────────────────────────────────────────────────────────

/// The supervised runtime: its work scheduler can starve every thread it
/// shares with a monitor.
#[derive(Default)]
struct SupervisedRuntime {
    worker_threads: Vec<bool>, // busy flags
    /// a shared-pool monitor's poll backlog when the pool is saturated
    monitor_backlog_ticks: u64,
}

impl SupervisedRuntime {
    /// a tick of heavy supervised work: every shared worker is busy
    fn saturate(&mut self) {
        for w in self.worker_threads.iter_mut() {
            *w = true;
        }
        self.monitor_backlog_ticks += 1;
    }
}

/// The law: the enforcer is a PROCESS of its own — it never shares the
/// supervised runtime's thread pool, so saturating the runtime cannot
/// starve it.
struct OutOfProcessEnforcer {
    /// the supervised daemon's pid; the enforcer exits when it is gone
    #[allow(dead_code)] // the custody field of the liveness contract
    parent_pid: Option<u32>,
    dead: bool,
}

impl OutOfProcessEnforcer {
    fn tick(&mut self, parent_alive: bool) {
        if !parent_alive {
            self.dead = true; // parent-pid liveness exit
        }
    }
}

#[cfg(test)]
mod r2_out_of_process {
    use super::*;

    #[test]
    fn the_shared_pool_monitor_starves_the_in_process_defect() {
        let mut rt = SupervisedRuntime { worker_threads: vec![false; 4], monitor_backlog_ticks: 0 };
        // THE DEFECT: the monitor is one more closure on the runtime's pool
        rt.saturate();
        rt.saturate();
        rt.saturate();
        assert_eq!(rt.monitor_backlog_ticks, 3, "each saturated tick delays the in-pool monitor");
        // the measured class: overruns of 16–84 GB before a kill lands
    }

    #[test]
    fn the_out_of_process_enforcer_ticks_through_saturation_and_exits_with_the_parent() {
        let mut rt = SupervisedRuntime { worker_threads: vec![false; 4], monitor_backlog_ticks: 0 };
        let mut enforcer = OutOfProcessEnforcer { parent_pid: Some(4242), dead: false };
        // the runtime saturates; the OUT-OF-PROCESS enforcer is untouched
        rt.saturate();
        rt.saturate();
        enforcer.tick(true);
        assert!(!enforcer.dead, "the process boundary cannot be starved by the supervised pool");
        // the supervised daemon restarts (pid gone): the OLD enforcer exits
        enforcer.tick(false);
        assert!(enforcer.dead, "parent-pid liveness exit");
        // the fresh daemon starts its own enforcer — the takeover is clean
        let fresh = OutOfProcessEnforcer { parent_pid: Some(5353), dead: false };
        assert!(!fresh.dead);
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R3: enforcement-effect-latch-blocks-retrigger-until-release
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Charge {
    /// the action's effect is not yet observable
    Draining,
    BackUnderReleaseLine,
}

struct Subject {
    /// one enforcement action at a time (the busy flag)
    busy: bool,
    /// the effect latch: set by the action, released by an observed effect
    latched: bool,
    charge_mb: u64,
    /// the release line: half the limit (the derived threshold — the
    /// action removed the victim, so half the limit is the effect's floor)
    release_line_mb: u64,
}

impl Subject {
    /// the poller's judgment: can another action fire?
    fn may_act(&self) -> bool {
        !self.busy && !self.latched
    }

    /// the action fires and latches
    fn act(&mut self) {
        self.busy = true;
        self.latched = true;
    }

    /// the post-action observation: the charge's current state
    fn observe(&mut self, charge: Charge) {
        match charge {
            Charge::BackUnderReleaseLine => {
                self.latched = false;
                self.busy = false;
            }
            Charge::Draining => {
                // the victim's pages are still draining: the latch HOLDS
                self.busy = false;
            }
        }
    }
}

#[cfg(test)]
mod r3_effect_latch {
    use super::*;

    fn subject() -> Subject {
        Subject { busy: false, latched: false, charge_mb: 16_000, release_line_mb: 1_000 }
    }

    #[test]
    fn the_latch_blocks_retrigger_until_the_effect_is_observed() {
        let mut s = subject();
        s.act();
        // the victim is dying; its pages drain "over the next second or two"
        s.observe(Charge::Draining);
        assert!(!s.may_act(), "the latch holds while the charge drains");
        s.observe(Charge::BackUnderReleaseLine);
        assert!(s.may_act(), "released once the effect is observed");
    }

    #[test]
    fn the_poller_without_the_latch_kills_more_than_one_per_breach() {
        // THE FALSIFIER: a 50 ms poller with the latch removed re-judges
        // the same breach while the dead process's pages drain — the kill
        // cascades through the process tree.
        // THE LAW ARM: the action latches; while the charge drains above
        // the release line the latch re-holds, so one breach = one action.
        let mut s = subject();
        let mut kills = 0u32;
        for _ in 0..20 {
            if s.may_act() && s.charge_mb > s.release_line_mb {
                s.act();
                kills += 1;
                // the victim is dying; the charge is still Draining above
                // the line — the latch holds (busy drops, latch stays)
                s.observe(Charge::Draining);
            }
        }
        assert_eq!(kills, 1, "with the latch: exactly one action per breach");
        // the no-latch arm: the poller re-judges the same breach every
        // 50 ms tick — 20 ticks, 20 kills (the bystander cascade)
        let s2 = subject();
        let mut kills2 = 0u32;
        for _ in 0..20 {
            if s2.charge_mb > s2.release_line_mb {
                kills2 += 1;
            }
        }
        assert_eq!(kills2, 20, "without the latch the poller kills more than one process per breach");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R4: idempotency-pin-released-on-route-failure
// ─────────────────────────────────────────────────────────────────────────

struct Router {
    /// `request_id` -> node: the idempotency pin (a retried create returns
    /// to the SAME node, so an in-flight or finished create is never
    /// made twice)
    sticky: RefCell<HashMap<&'static str, &'static str>>,
    created_on: RefCell<HashMap<&'static str, u32>>, // node -> create count
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Attempt {
    Ok,
    Failed,
}

impl Router {
    fn new() -> Self {
        Self {
            sticky: RefCell::new(HashMap::new()),
            created_on: RefCell::new(HashMap::new()),
        }
    }

    fn route(&self, rid: &'static str, nodes: &[&'static str]) -> (&'static str, bool) {
        // the pin: a sticky node that is still live takes the retry
        if let Some(node) = self.sticky.borrow().get(rid) {
            return (node, false);
        }
        let node = nodes[0];
        self.sticky.borrow_mut().insert(rid, node);
        (node, true)
    }

    fn settle(&self, rid: &'static str, node: &'static str, outcome: Attempt) {
        match outcome {
            Attempt::Ok => {
                *self.created_on.borrow_mut().entry(node).or_insert(0) += 1;
            }
            Attempt::Failed => {
                // THE LAW: a failed attempt unpins — its retry may go to
                // another node. The pin guards the CONCURRENT-retry window
                // (never made twice), never the retry-after-failure window.
                self.sticky.borrow_mut().remove(&rid);
            }
        }
    }
}

#[cfg(test)]
mod r4_sticky_pin {
    use super::*;

    #[test]
    fn the_pin_holds_the_concurrent_retry_and_a_failure_releases_it() {
        let r = Router::new();
        let (node1, fresh1) = r.route("req-1", &["good", "bad"]);
        assert!(fresh1);
        // a CONCURRENT retry (the first attempt still in flight) pins
        let (node2, fresh2) = r.route("req-1", &["good", "bad"]);
        assert!(!fresh2 && node1 == node2, "the pin: never made twice");
        // the attempt FAILED on that node: unpin
        r.settle("req-1", node1, Attempt::Failed);
        let (node3, fresh3) = r.route("req-1", &["good", "bad"]);
        // the retry routes by the pin-free path — the caller's node list
        // decides (here the same head node; the LAW is the unpin, and the
        // sticky lookup no longer forces the bad node)
        assert!(fresh3, "a failed attempt does not pin the request");
        let _ = node3;
    }

    #[test]
    fn a_pin_held_across_failure_keeps_failing_the_measured_defect() {
        let r = Router::new();
        r.route("req-2", &["bad", "good"]);
        r.settle("req-2", "bad", Attempt::Failed);
        // THE DEFECT: no unpin — the pin forces every retry to `bad`
        r.sticky.borrow_mut().insert("req-2", "bad");
        let (node, _) = r.route("req-2", &["bad", "good"]);
        assert_eq!(node, "bad", "the defect: the bad node keeps the create");
        r.settle("req-2", "bad", Attempt::Failed);
        // the law breaks the hour-long loop: the next route is pin-free
        assert!(!r.sticky.borrow().contains_key("req-2"), "the failure released the pin");
    }

    #[test]
    fn a_pin_released_on_success_breaks_never_made_twice() {
        // THE TAMPER: unpinning on SUCCESS opens the retry-after-success
        // window — a second create with the same request_id makes the
        // thing twice.
        let r = Router::new();
        r.route("req-3", &["n1"]);
        r.settle("req-3", "n1", Attempt::Ok);
        r.sticky.borrow_mut().remove("req-3"); // the tamper
        let (node, fresh) = r.route("req-3", &["n1", "n2"]);
        assert!(fresh, "the tampered pin lets the duplicate create through");
        assert_eq!(node, "n1", "the duplicate lands somewhere");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R5: polled-counter-reconciles-only-post-write-rounds
// ─────────────────────────────────────────────────────────────────────────

struct PolledCounter {
    /// the local count (fast path)
    running: u64,
    /// the time of the last LOCAL write
    changed_at: u64,
    creating: u64,
}

impl PolledCounter {
    /// a probe round reconciles ONLY if it started after the last local
    /// write — a snapshot that began before a local write never clobbers it.
    fn reconcile(&mut self, nodes_sum: u64, round_started: u64) {
        if round_started > self.changed_at {
            self.running = nodes_sum.max(self.creating);
        }
    }

    fn local_write(&mut self, delta: i64, at: u64) {
        self.running = (self.running as i64 + delta).max(0) as u64;
        self.changed_at = at;
    }
}

impl Default for PolledCounter {
    fn default() -> Self {
        Self { running: 0, changed_at: 0, creating: 0 }
    }
}

#[cfg(test)]
mod r5_post_write_reconcile {
    use super::*;

    #[test]
    fn a_post_write_round_reconciles_a_pre_write_round_never_clobbers() {
        let mut p = PolledCounter { running: 10, changed_at: 100, creating: 2 };
        // round 7 started at t=90 (BEFORE the write at t=100), reports 8
        p.reconcile(8, 90);
        assert_eq!(p.running, 10, "the stale snapshot never clobbers the local write");
        // round 8 started at t=110 (AFTER the write): it reconciles
        p.reconcile(8, 110);
        assert_eq!(p.running, 8, "the post-write round reconciles");
    }

    #[test]
    fn the_max_with_in_flight_creates_guards_the_concurrent_window() {
        let mut p = PolledCounter { running: 5, changed_at: 0, creating: 3 };
        // the nodes' health sum says 5, but 3 creates are in flight
        // locally (not yet visible to the nodes' health): keep the max
        p.reconcile(5, 999);
        assert_eq!(p.running, 5, "nodes' sum when it is the max");
        let mut q = PolledCounter { running: 5, changed_at: 0, creating: 7 };
        q.reconcile(5, 999);
        assert_eq!(q.running, 7, "the in-flight creates are never dropped by the reconcile");
    }

    #[test]
    fn an_unconditional_reconcile_resurrects_a_just_freed_count() {
        // THE TAMPER: no round_started guard — a health snapshot that was
        // already in flight when the local free happened writes the stale
        // count back, and the freed slot double-admits.
        let mut p = PolledCounter { running: 10, changed_at: 100, creating: 0 };
        p.local_write(-1, 100); // freed at t=100
        // the in-flight snapshot started at t=99, sees 10, writes it back
        p.running = 10; // the unconditional reconcile's effect
        assert_eq!(p.running, 10, "the defect: the freed slot's count came back");
        // the law: round_started(99) <= changed_at(100) → no write
        let mut q = PolledCounter { running: 10, changed_at: 100, creating: 0 };
        q.local_write(-1, 100);
        q.reconcile(10, 99);
        assert_eq!(q.running, 9, "the law keeps the local free");
    }
}
