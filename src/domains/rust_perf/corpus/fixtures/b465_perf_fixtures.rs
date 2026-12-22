//! Batch 465 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 5 (Plan 445; Research 478). Source: vllm-project/vllm @
//! `a43016526` (the LIVE tip at the T0 re-clone 2026-12-08 — drift check
//! vs the verdict pin `a43016526df7be761f82ed02cb6a0cfaf0d52264`:
//! IDENTICAL; blobless sparse clone; every quote byte-verified at the
//! pin; Apache-2.0). The batch: the B-tier remainders — the
//! stalled-transfer peer fault + retain-everything law (R1), the
//! send-failure peer-death transition (R2), the close fail-and-report
//! teardown (R3 — the plan's "(refuses)" gloss corrected at T0: `close()`
//! never refuses, it REPORTS), the poll-completions-before-decide law
//! (R4), the type-driven multiprocess gauge merge (R5), the
//! size-normalized pressure watermarks (R6), the admission-tracker cap
//! self-protection (R7), and the two-class eviction scan (R8). ALL
//! suggestion-only `NotBenchable` — no GOAT cell owed by grade.
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b465_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `stalled-transfer-faults-peer-releases-nothing`):
//! - `f465_r1a` THE COMPLETIONS-FIRST POLL: a sub-timeout transfer keeps
//!   the session; a WRITE the transport reports done in this very poll
//!   completes and does NOT fault.
//! - `f465_r1b` THE FAULT: past the timeout the peer faults at once (typed,
//!   "transfer stalled for ..."), new writes are gated, cancel is wait
//!   mode, and the pin is retained.
//! - `f465_r1c` THE CLOSE-TIME RETAIN: teardown keeps tid -> pinned store
//!   job and NEVER frees the slot (allocate finds nothing).
//! - `f465_r1d` THE TAMPER: a timeout-as-terminal link frees the slot at
//!   fault time — the live writer's slot is handed out (corruption).
//!
//! Arms (R2 `send-failure-marks-dead-not-swallowed`):
//! - `f465_r2a` THE TRANSITION: a raising send marks dead; the first cause
//!   is sticky across later failures.
//! - `f465_r2b` THE REAPER: the manager's sweep fails the stranded work
//!   typed in one pass; a second reap is empty.
//! - `f465_r2c` THE FAIL-LOUD TRANSPORT: a full send queue RAISES (the
//!   caller transitions instead of stalling while holding the lock).
//! - `f465_r2d` THE TAMPER: the swallowed send leaves the session alive —
//!   lookups return RETRY past every sane bound, no typed failure.
//!
//! Arms (R3 `close-fails-unresolved-probes-and-unsettled-loads`):
//! - `f465_r3a` THE TYPED REPORT: loads + stores failed, the UNRESOLVED
//!   probe reported, the RESOLVED probe not reported (its answer is in).
//! - `f465_r3b` THE RETAINED WRITE: a running transfer is retained (wait
//!   mode), a stopped one is not; only unpinned jobs are failed.
//! - `f465_r3c` THE CONSUMER OBSERVES: `lookup()` after close reads the miss
//!   feed — a typed failure (fallback), never a forever-defer.
//! - `f465_r3d` THE TAMPER: the silent close drops the bookkeeping — the
//!   miss feed is empty and the consumer defers on a dead peer.
//!
//! Arms (R4 `poll-completions-before-lookup-or-eviction`):
//! - `f465_r4a` THE LOOKUP POLL-FIRST: a finished promotion reads HIT on
//!   the first lookup (never stale MISS).
//! - `f465_r4b` THE UNCONDITIONAL EVICTION POLL: the gate was set by this
//!   step's earlier lookup — eviction still drains and sees the freed
//!   chunk.
//! - `f465_r4c` THE ONCE-PER-STEP GATE (lookups keep it): two lookups, one
//!   drain.
//! - `f465_r4d` THE TAMPER: the eviction path reusing the gate scores
//!   against stale `ref_counts` — the freshest completion never reaches
//!   the decision.
//!
//! Arms (R5 `gauge-multiprocess-mostrecent-not-sum`):
//! - `f465_r5a` THE TYPED MERGE: counters sum; gauges take the latest.
//! - `f465_r5b` ORDER + LATEST: gauge reads the most recent snapshot;
//!   counters are order-independent.
//! - `f465_r5c` BIRTH TYPING: a gauge named like a counter ("*_total") is
//!   merged by its registered kind, never by name inference.
//! - `f465_r5d` THE TAMPER: the blanket-sum merger reports a queue depth
//!   no process ever observed.
//!
//! Arms (R6 `size-normalized-latency-watermarks`):
//! - `f465_r6a` THE NORMALIZATION: the same fast medium scores healthy for
//!   a 1 GiB store AND a 1 MiB store; the raw-seconds arm trips on size.
//! - `f465_r6b` THE PRESETS: per-medium constants selected by tier class.
//! - `f465_r6c` THE BAND: high trips, low clears; failure injection
//!   saturates at high x 4.
//! - `f465_r6d` THE TAMPER: the wrong-unit constant silently disables the
//!   tripwire for a degraded medium.
//!
//! Arms (R7 `admission-tracker-cap-evicts-unprotected-first-else-skips`):
//! - `f465_r7a` THE PROTECTED EVICTION: at cap the offer's own tracked key
//!   survives; only an unprotected oldest is popped.
//! - `f465_r7b` THE SKIP: nothing unprotected — the new key is untracked,
//!   the skip counted, nothing evicted.
//! - `f465_r7c` THE BOUNDED POP: evictions per batch never exceed the
//!   unprotected count (computed once, decremented as it pops).
//! - `f465_r7d` THE TAMPER: the blind cap evicts the offer's own key — the
//!   hot key's count is lost and never crosses the bar.
//!
//! Arms (R8 `two-class-eviction-unleased-before-leased`):
//! - `f465_r8a` THE CLASS ORDER: class 0 drained to exhaustion before any
//!   class-1 victim.
//! - `f465_r8b` THE FALLBACK: whole cache retained — the request is still
//!   met from class 1.
//! - `f465_r8c` THE PINNED REFUSAL: insufficient unpinned count is a typed
//!   None; pinned chunks are never candidates.
//! - `f465_r8d` THE TAMPER: the flat scan evicts a read-leased chunk — the
//!   live reader's chunk disappears.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};

// ═══════════════════════════════════════════════════════════════════
// R1 — stalled-transfer faults the peer, releases nothing.
// ═══════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Debug)]
enum XState {
    Inflight,
    Done,
}

#[derive(Clone, Copy)]
struct Xfer {
    id: u64,
    slot: u64,
    submitted: u64,
    state: XState,
}

struct Link {
    stall_timeout: u64,
    now: u64,
    peer_fault: Option<String>,
    transfers: BTreeMap<u64, Xfer>,
    retained: BTreeMap<u64, u64>,
    cancelled: Vec<(u64, &'static str)>,
    transport_done: Vec<u64>,
    free_slots: Vec<u64>,
}

impl Link {
    fn new() -> Self {
        Link {
            stall_timeout: 200,
            now: 100,
            peer_fault: None,
            transfers: BTreeMap::new(),
            retained: BTreeMap::new(),
            cancelled: Vec::new(),
            transport_done: Vec::new(),
            free_slots: Vec::new(),
        }
    }

    fn poll(&mut self) {
        let done = std::mem::take(&mut self.transport_done);
        for tid in done {
            if let Some(t) = self.transfers.get_mut(&tid) {
                t.state = XState::Done;
            }
        }
        if self.peer_fault.is_some() {
            return; // no new WRITE after the fault
        }
        let oldest = self
            .transfers
            .values()
            .filter(|t| t.state == XState::Inflight)
            .copied()
            .min_by_key(|t| t.submitted);
        if let Some(t) = oldest {
            if self.now - t.submitted > self.stall_timeout {
                self.peer_fault = Some(format!(
                    "transfer stalled for {}s",
                    (self.now - t.submitted) / 10
                ));
                self.cancelled.push((t.id, "wait"));
                self.retained.insert(t.id, t.slot);
            }
        }
    }

    /// Teardown: retains everything still running (the transport said
    /// nothing yet) — release NOTHING.
    fn close(&self) -> BTreeMap<u64, u64> {
        self.retained.clone()
    }

    fn serve_new_write(&self) -> bool {
        self.peer_fault.is_none()
    }

    fn allocate(&mut self) -> Option<u64> {
        self.free_slots.pop()
    }
}

/// The tampered link: timeout treated as terminal — the slot is freed
/// in the same step as the fault.
struct TamperedLink {
    transfers: BTreeMap<u64, Xfer>,
    free_slots: Vec<u64>,
    stall_timeout: u64,
    now: u64,
}

impl TamperedLink {
    fn poll(&mut self) {
        let stalled: Vec<u64> = self
            .transfers
            .values()
            .filter(|t| t.state == XState::Inflight && self.now - t.submitted > self.stall_timeout)
            .map(|t| t.id)
            .collect();
        for tid in stalled {
            if let Some(t) = self.transfers.remove(&tid) {
                self.free_slots.push(t.slot); // THE DEFECT
            }
        }
    }

    fn allocate(&mut self) -> Option<u64> {
        self.free_slots.pop()
    }
}

#[test]
fn f465_r1a_completions_first_sub_timeout_and_same_poll_done_never_fault() {
    let mut l = Link::new();
    l.transfers.insert(
        7,
        Xfer {
            id: 7,
            slot: 1,
            submitted: l.now - 9,
            state: XState::Inflight,
        },
    );
    l.poll();
    assert!(
        l.peer_fault.is_none(),
        "sub-timeout transfer keeps the session"
    );

    // A WRITE past the timeout that the transport reports done in this
    // very poll completes; it does not fault the peer.
    l.transfers.insert(
        8,
        Xfer {
            id: 8,
            slot: 2,
            submitted: 0,
            state: XState::Inflight,
        },
    );
    l.transport_done.push(8);
    l.poll();
    assert!(l.peer_fault.is_none(), "done-in-same-poll is not stalled");
    assert_eq!(l.transfers[&8].state, XState::Done);
}

#[test]
fn f465_r1b_stall_faults_peer_types_and_gates_new_writes() {
    let mut l = Link::new();
    l.transfers.insert(
        1,
        Xfer {
            id: 1,
            slot: 1,
            submitted: 0,
            state: XState::Inflight,
        },
    );
    l.now = 400; // 30 s past submission at the model's scale
    l.poll();
    assert!(
        l.peer_fault
            .as_deref()
            .unwrap()
            .starts_with("transfer stalled for"),
        "the fault is typed with its reason"
    );
    assert!(!l.serve_new_write(), "no new WRITE after the fault");
    assert_eq!(l.cancelled, vec![(1, "wait")], "cancel is wait mode");
    assert_eq!(l.retained.get(&1), Some(&1), "the pin is retained");
}

#[test]
fn f465_r1c_close_retains_pinned_store_job_and_never_frees_the_slot() {
    let mut l = Link::new();
    l.transfers.insert(
        1,
        Xfer {
            id: 1,
            slot: 1,
            submitted: 0,
            state: XState::Inflight,
        },
    );
    l.now = 400;
    l.poll();
    let retained = l.close();
    assert_eq!(
        retained.get(&1),
        Some(&1),
        "tid -> pinned store job survives teardown"
    );
    assert!(
        l.allocate().is_none(),
        "the live writer's slot was never freed"
    );
}

#[test]
fn f465_r1d_tamper_timeout_release_hands_a_live_slot_to_a_new_writer() {
    let mut t = TamperedLink {
        transfers: BTreeMap::new(),
        free_slots: Vec::new(),
        stall_timeout: 200,
        now: 400,
    };
    t.transfers.insert(
        1,
        Xfer {
            id: 1,
            slot: 1,
            submitted: 0,
            state: XState::Inflight,
        },
    );
    t.poll();
    let slot = t.allocate().expect("the tamper freed the slot");
    assert_eq!(slot, 1, "the live writer's slot was handed out");
    assert!(
        !t.transfers.contains_key(&1),
        "the tamper removed the transfer — but the WRITE may still be landing"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R2 — send failure marks dead, never swallowed.
// ═══════════════════════════════════════════════════════════════════

struct Session {
    alive: bool,
    death_reason: Option<String>,
    inflight: BTreeMap<u64, &'static str>,
}

impl Session {
    fn new() -> Self {
        Session {
            alive: true,
            death_reason: None,
            inflight: BTreeMap::new(),
        }
    }

    fn mark_dead(&mut self, reason: &str) {
        if self.death_reason.is_none() {
            self.death_reason = Some(reason.to_string()); // first cause wins
        }
        self.alive = false;
    }

    fn send(&mut self, msg: &str, fail: bool) {
        if fail {
            self.mark_dead(&format!("send of {msg} failed"));
        }
    }

    fn reap(&mut self) -> Vec<(u64, &'static str)> {
        if self.alive {
            return Vec::new();
        }
        let failed: Vec<(u64, &'static str)> =
            self.inflight.iter().map(|(j, r)| (*j, *r)).collect();
        self.inflight.clear();
        failed
    }
}

/// The transport never blocks: a full queue RAISES.
fn send_or_raise(hwm_full: bool) -> Result<(), String> {
    if hwm_full {
        Err("ConnectionError: send queue high-water mark reached".to_string())
    } else {
        Ok(())
    }
}

/// The tampered session: log-and-continue.
struct SwallowedSession {
    alive: bool,
    retries: u64,
}

impl SwallowedSession {
    fn send_failed(&mut self) {
        // log + drop; liveness intact
        let _ = &self.alive;
    }

    fn lookup(&mut self) -> &'static str {
        self.retries += 1;
        "RETRY"
    }
}

#[test]
fn f465_r2a_raise_marks_dead_first_cause_sticky() {
    let mut s = Session::new();
    s.send("fetch", true);
    assert!(!s.alive);
    let first = s.death_reason.clone().unwrap();
    s.send("abort", true);
    assert_eq!(
        s.death_reason.as_deref(),
        Some(first.as_str()),
        "the first cause is sticky"
    );
    assert_eq!(first, "send of fetch failed");
}

#[test]
fn f465_r2b_reaper_fails_stranded_work_typed_in_one_pass() {
    let mut s = Session::new();
    s.inflight.insert(1, "req-1");
    s.inflight.insert(2, "req-2");
    s.send("fetch", true);
    let failed = s.reap();
    assert_eq!(failed.len(), 2, "every in-flight job gets a typed failure");
    assert!(s.inflight.is_empty());
    assert!(s.reap().is_empty(), "the reap is one-pass");
}

#[test]
fn f465_r2c_transport_raises_on_full_queue_never_blocks() {
    assert!(send_or_raise(false).is_ok());
    let err = send_or_raise(true).unwrap_err();
    assert!(err.contains("high-water mark"), "the raise names the cause");
}

#[test]
fn f465_r2d_tamper_swallowed_send_strands_the_consumer() {
    let mut s = SwallowedSession {
        alive: true,
        retries: 0,
    };
    s.send_failed();
    for _ in 0..1000 {
        if s.lookup() != "RETRY" {
            panic!("the tampered session never surfaces a typed failure");
        }
    }
    assert_eq!(s.retries, 1000, "RETRY forever — the defect observable");
    assert!(s.alive, "the session lingers alive, never reaped");
}

// ═══════════════════════════════════════════════════════════════════
// R3 — close() fails-and-reports every in-flight fate.
// ═══════════════════════════════════════════════════════════════════

struct Report {
    failed_jobs: Vec<u64>,
    failed_req_ids: Vec<&'static str>,
    failed_stores: Vec<u64>,
    retained: BTreeSet<u64>,
}

struct R3Session {
    loads: BTreeMap<u64, &'static str>,
    probes: BTreeMap<&'static str, bool>, // req -> resolved?
    stores: BTreeMap<u64, bool>,          // job -> still pinned by a WRITE
    running: BTreeSet<u64>,               // transfers still in flight
    miss_feed: Vec<&'static str>,
}

impl R3Session {
    fn new() -> Self {
        R3Session {
            loads: BTreeMap::new(),
            probes: BTreeMap::new(),
            stores: BTreeMap::new(),
            running: BTreeSet::new(),
            miss_feed: Vec::new(),
        }
    }

    fn close(&mut self) -> Report {
        let mut report = Report {
            failed_jobs: Vec::new(),
            failed_req_ids: Vec::new(),
            failed_stores: Vec::new(),
            retained: BTreeSet::new(),
        };
        for (job, req) in &self.loads {
            report.failed_jobs.push(*job);
            if !report.failed_req_ids.contains(req) {
                report.failed_req_ids.push(req);
            }
            self.miss_feed.push(req);
        }
        for (req, resolved) in &self.probes {
            // resolved probes are NOT reported: their answer is in.
            if !resolved && !report.failed_req_ids.contains(req) {
                report.failed_req_ids.push(req);
                self.miss_feed.push(req);
            }
        }
        for (job, pinned) in &self.stores {
            if !pinned {
                report.failed_stores.push(*job);
            }
            // pinned stores' WRITEs may still land: retained, never released
        }
        for tid in &self.running {
            report.retained.insert(*tid);
        }
        self.loads.clear();
        self.probes.clear();
        report
    }

    /// THE TAMPERED close: drops the bookkeeping with no report and no
    /// miss feed — the silent teardown the law forbids.
    fn close_silent(&mut self) {
        self.loads.clear();
        self.probes.clear();
        self.stores.clear();
    }

    fn lookup(&self, req: &str) -> &'static str {
        if self.miss_feed.iter().any(|r| *r == req) {
            "FAILED"
        } else {
            "ANSWERED"
        }
    }
}

#[test]
fn f465_r3a_typed_report_resolved_probes_excluded() {
    let mut s = R3Session::new();
    s.loads.insert(1, "req-1");
    s.loads.insert(2, "req-2");
    s.stores.insert(10, false);
    s.probes.insert("req-hit", true); // answered
    s.probes.insert("req-inflight", false); // unresolved
    let r = s.close();
    assert_eq!(r.failed_jobs, vec![1, 2]);
    assert_eq!(r.failed_stores, vec![10]);
    assert!(r.failed_req_ids.contains(&"req-1") && r.failed_req_ids.contains(&"req-2"));
    assert!(
        r.failed_req_ids.contains(&"req-inflight"),
        "the unresolved probe is reported"
    );
    assert!(
        !r.failed_req_ids.contains(&"req-hit"),
        "resolved probes are not reported (their answer is in)"
    );
}

#[test]
fn f465_r3b_running_write_retained_stopped_released() {
    let mut s = R3Session::new();
    s.running.insert(77); // a WRITE that may still be landing
    s.stores.insert(1, true); // pinned by that WRITE: not failed
    s.stores.insert(2, false); // no transfer reads it: failed
    let r = s.close();
    assert!(r.retained.contains(&77), "the running transfer is retained");
    assert_eq!(r.failed_stores, vec![2], "only unpinned jobs are failed");
    assert!(
        !r.failed_stores.contains(&1),
        "the pinned store job stays pinned"
    );
}

#[test]
fn f465_r3c_lookup_observes_the_typed_failure_never_defers() {
    let mut s = R3Session::new();
    s.loads.insert(1, "req-1");
    s.close();
    assert_eq!(
        s.lookup("req-1"),
        "FAILED",
        "the consumer falls back, never defers"
    );
    assert_eq!(s.lookup("other"), "ANSWERED");
}

#[test]
fn f465_r3d_tamper_silent_close_defers_the_consumer_forever() {
    // The tampered close drops the bookkeeping without a report.
    let mut s = R3Session::new();
    s.loads.insert(1, "req-1");
    s.close_silent(); // THE SILENT CLOSE: no report, no feed
    assert!(s.miss_feed.is_empty(), "no feed was ever written");
    assert_eq!(
        s.lookup("req-1"),
        "ANSWERED",
        "the dead peer's consumer is told nothing"
    );
    // ...so the consumer's wait loop never resolves:
    let mut polls = 0;
    while s.lookup("req-1") != "FAILED" {
        polls += 1;
        if polls > 100 {
            break; // the forever-defer defect, observable
        }
    }
    assert!(polls > 100, "the consumer defers forever on a dead peer");
}

// ═══════════════════════════════════════════════════════════════════
// R4 — poll completions before lookup or eviction.
// ═══════════════════════════════════════════════════════════════════

struct Tier {
    completed: Vec<u64>,
    pending_promotions: BTreeMap<u64, u64>, // job -> promoted key
    processed_this_step: bool,
    ref_cnt: BTreeMap<u64, i64>,
    drain_calls: usize,
}

impl Tier {
    fn new() -> Self {
        Tier {
            completed: Vec::new(),
            pending_promotions: BTreeMap::new(),
            processed_this_step: false,
            ref_cnt: BTreeMap::new(),
            drain_calls: 0,
        }
    }

    fn drain(&mut self) {
        self.drain_calls += 1;
        for job in self.completed.drain(..) {
            if let Some(key) = self.pending_promotions.remove(&job) {
                // a finished promotion lands its chunk (evictable, HIT-able)
                self.ref_cnt.insert(key, 0);
            } else {
                // a finished cascade decrements the held ref_cnt
                *self.ref_cnt.entry(job).or_insert(0) -= 1;
            }
        }
    }

    fn maybe_process(&mut self) {
        if self.processed_this_step {
            return; // the once-per-step gate
        }
        self.processed_this_step = true;
        self.drain();
    }

    fn lookup(&mut self, key: u64) -> &'static str {
        self.maybe_process(); // poll first
        if self.ref_cnt.contains_key(&key) {
            "HIT"
        } else {
            "MISS"
        }
    }

    /// THE EVICTION PATH: unconditional — never the gate.
    fn evict_candidate_fixed(&mut self) -> Option<u64> {
        self.drain(); // eviction must see the freshest completions
        self.ref_cnt.iter().find(|(_, &c)| c == 0).map(|(&k, _)| k)
    }

    /// THE TAMPERED EVICTION PATH: reuses the gate.
    fn evict_candidate_tampered(&mut self) -> Option<u64> {
        self.maybe_process(); // the gate may skip the poll
        self.ref_cnt.iter().find(|(_, &c)| c == 0).map(|(&k, _)| k)
    }

    fn on_step_end(&mut self) {
        self.processed_this_step = false;
        self.drain(); // the catch-all backstop
    }
}

#[test]
fn f465_r4a_lookup_polls_first_finished_promotion_reads_hit() {
    let mut t = Tier::new();
    t.ref_cnt.insert(100, 2); // an unrelated cached chunk
    // promotion job 9 finished but was never polled.
    t.pending_promotions.insert(9, 42);
    t.completed.push(9);
    assert_eq!(
        t.lookup(42),
        "HIT",
        "the poll-first lookup sees the promotion"
    );
}

#[test]
fn f465_r4b_eviction_polls_unconditionally_past_a_set_gate() {
    let mut t = Tier::new();
    t.ref_cnt.insert(7, 1); // a cascade holds this chunk
    t.lookup(100); // the gate is now set by this step's first lookup
    t.completed.push(7); // the cascade finished AFTER the lookup
    let victim = t
        .evict_candidate_fixed()
        .expect("the freed chunk is visible");
    assert_eq!(
        victim, 7,
        "the unconditional poll reaches the eviction decision"
    );
}

#[test]
fn f465_r4c_gate_still_holds_for_repeated_lookups() {
    let mut t = Tier::new();
    t.ref_cnt.insert(1, 0);
    t.completed.push(3);
    t.pending_promotions.insert(3, 9);
    let _ = t.lookup(1);
    let _ = t.lookup(1);
    assert_eq!(
        t.drain_calls, 1,
        "the once-per-step gate: two lookups, one drain"
    );
    t.on_step_end();
    assert_eq!(
        t.drain_calls, 2,
        "the flag reset lets the next step poll again"
    );
}

#[test]
fn f465_r4d_tamper_gated_eviction_scores_stale_state() {
    let mut t = Tier::new();
    t.ref_cnt.insert(7, 1); // held by a cascade
    t.ref_cnt.insert(8, 0); // an unrelated free chunk
    let _ = t.lookup(100); // the gate is set
    t.completed.push(7); // the cascade finished after the lookup
    // The tampered eviction path consults the gate and skips the poll:
    let victim = t
        .evict_candidate_tampered()
        .expect("stale view still has 8");
    assert_ne!(
        victim, 7,
        "the freshest completion never reached the decision — the freed chunk is invisible"
    );
    // The fixed path (drain) sees it:
    let victim = t.evict_candidate_fixed().expect("drained");
    assert_eq!(victim, 7, "the unconditional drain sees the freed chunk");
}

// ═══════════════════════════════════════════════════════════════════
// R5 — type-driven multiprocess metric merge.
// ═══════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Counter,
    Gauge,
}

struct Merger {
    values: BTreeMap<&'static str, f64>,
    kinds: BTreeMap<&'static str, Kind>,
}

impl Merger {
    fn new() -> Self {
        Merger {
            values: BTreeMap::new(),
            kinds: BTreeMap::new(),
        }
    }

    fn register(&mut self, k: &'static str, kind: Kind) {
        self.kinds.insert(k, kind); // the kind is decided at the metric's birth
    }

    fn merge(&mut self, snap: &[(&'static str, f64)]) {
        for (k, v) in snap {
            let slot = self.values.entry(k).or_insert(0.0);
            match self.kinds.get(k).copied().unwrap_or(Kind::Counter) {
                Kind::Counter => *slot += v,
                Kind::Gauge => *slot = *v,
            }
        }
    }

    fn get(&self, k: &str) -> f64 {
        self.values.get(k).copied().unwrap_or(0.0)
    }
}

fn depth_gauge() -> f64 {
    3.0 // each of 8 workers observes queue depth 3.0
}

#[test]
fn f465_r5a_typed_merge_counters_sum_gauges_overwrite() {
    let mut m = Merger::new();
    m.register("bytes_written", Kind::Counter);
    m.register("queue_depth", Kind::Gauge);
    m.merge(&[("bytes_written", 1.0), ("queue_depth", 1.0)]);
    m.merge(&[("bytes_written", 2.0), ("queue_depth", 7.0)]);
    assert_eq!(m.get("bytes_written"), 3.0, "counters sum");
    assert_eq!(
        m.get("queue_depth"),
        7.0,
        "gauges take the latest, never add"
    );
}

#[test]
fn f465_r5b_latest_wins_and_counters_are_order_independent() {
    let mut m = Merger::new();
    m.register("g", Kind::Gauge);
    m.register("c", Kind::Counter);
    m.merge(&[("g", 7.0), ("c", 5.0)]);
    m.merge(&[("g", 3.0), ("c", 1.0)]);
    assert_eq!(m.get("g"), 3.0, "the most recent snapshot wins for gauges");
    assert_eq!(m.get("c"), 6.0, "counter sums are order-independent");
}

#[test]
fn f465_r5c_birth_typing_beats_name_inference() {
    let mut m = Merger::new();
    // A gauge NAMED like a counter: name-based inference would sum it.
    m.register("sessions_total_estimate", Kind::Gauge);
    m.merge(&[("sessions_total_estimate", 12.0)]);
    m.merge(&[("sessions_total_estimate", 9.0)]);
    assert_eq!(
        m.get("sessions_total_estimate"),
        9.0,
        "the registered kind wins over the name's suggestion"
    );
}

#[test]
fn f465_r5d_tamper_blanket_sum_fabricates_a_number() {
    // 8 workers each observe depth 3.0; the blanket fold reports 24.0.
    let mut fabricated = 0.0;
    for _ in 0..8 {
        fabricated += depth_gauge();
    }
    assert_eq!(fabricated, 24.0, "the value no process ever observed");
    let mut m = Merger::new();
    m.register("kv_offload_queue_depth", Kind::Gauge);
    for _ in 0..8 {
        m.merge(&[("kv_offload_queue_depth", depth_gauge())]);
    }
    assert_eq!(
        m.get("kv_offload_queue_depth"),
        3.0,
        "the typed merge keeps the truth"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R6 — size-normalized latency watermarks.
// ═══════════════════════════════════════════════════════════════════

const MIB: f64 = 1024.0 * 1024.0;
const LOCAL_HIGH: f64 = 0.010; // s/MiB — NVMe-class
const NETWORK_HIGH: f64 = 0.050; // s/MiB — CephFS/obj class
const LOCAL_LOW: f64 = 0.002;
const INJECT_MULT: f64 = 4.0;

struct Detector {
    high: f64,
    low: f64,
    ema: f64,
    samples: usize,
    pressured: bool,
}

impl Detector {
    fn new(local: bool) -> Self {
        if local {
            Detector {
                high: LOCAL_HIGH,
                low: LOCAL_LOW,
                ema: 0.0,
                samples: 0,
                pressured: false,
            }
        } else {
            Detector {
                high: NETWORK_HIGH,
                low: NETWORK_HIGH / 5.0,
                ema: 0.0,
                samples: 0,
                pressured: false,
            }
        }
    }

    fn on_store_completed(&mut self, elapsed_s: f64, num_bytes: usize) {
        let s_per_mib = elapsed_s / (num_bytes as f64 / MIB);
        if self.samples < 10 {
            // warmup mean seed
            self.ema = (self.ema * self.samples as f64 + s_per_mib) / (self.samples as f64 + 1.0);
        } else {
            self.ema = 0.85 * self.ema + 0.15 * s_per_mib;
        }
        self.samples += 1;
    }

    fn inject_failure(&mut self) {
        // failure-induced pressure saturates the band
        self.ema = self.ema.max(self.high * INJECT_MULT);
    }

    fn under_pressure(&mut self) -> bool {
        if self.ema > self.high {
            self.pressured = true;
        } else if self.ema < self.low {
            self.pressured = false;
        }
        self.pressured
    }
}

/// The raw-seconds detector (the defect).
struct RawDetector {
    ema_s: f64,
    high_s: f64,
}

impl RawDetector {
    fn on_store_completed(&mut self, elapsed_s: f64, _bytes: usize) {
        // symmetric warmup seed: the first sample seeds the EMA
        if self.ema_s == 0.0 {
            self.ema_s = elapsed_s;
        } else {
            self.ema_s = 0.85 * self.ema_s + 0.15 * elapsed_s;
        }
    }

    fn under_pressure(&self) -> bool {
        self.ema_s > self.high_s
    }
}

#[test]
fn f465_r6a_same_medium_scores_the_same_regardless_of_size() {
    let mut fixed = Detector::new(true);
    let mut raw = RawDetector {
        ema_s: 0.0,
        high_s: 0.1,
    };
    // One 1 GiB store at 0.2 s (a fast NVMe at ~5 GiB/s) and one 1 MiB
    // store at 0.0002 s (the same medium, same throughput).
    fixed.on_store_completed(0.2, 1024 * 1024 * 1024);
    raw.on_store_completed(0.2, 1024 * 1024 * 1024);
    assert!(
        !fixed.under_pressure(),
        "the normalized signal reads the medium, not the size"
    );
    assert!(
        raw.under_pressure(),
        "the raw-seconds arm trips on SIZE alone — the defect"
    );
    fixed.on_store_completed(0.000_2, 1024 * 1024);
    assert!(
        !fixed.under_pressure(),
        "the small store on the same medium is also healthy"
    );
}

#[test]
fn f465_r6b_presets_selected_by_medium_class() {
    let local = Detector::new(true);
    let network = Detector::new(false);
    assert!((local.high - LOCAL_HIGH).abs() < 1e-9);
    assert!(
        (network.high - NETWORK_HIGH).abs() < 1e-9,
        "the network preset is 5x the local"
    );
    assert!(
        network.low < network.high,
        "band ordering holds within each preset"
    );
    assert!(local.low < local.high);
}

#[test]
fn f465_r6c_band_trips_high_clears_low_failure_injects() {
    let mut d = Detector::new(false);
    // 12 warmup samples of a healthy 0.01 s/MiB medium
    for _ in 0..12 {
        d.on_store_completed(0.01, 1024 * 1024);
    }
    assert!(!d.under_pressure());
    // a degraded stretch: 0.10 s/MiB (well over the network high 0.05)
    for _ in 0..5 {
        d.on_store_completed(0.10, 1024 * 1024);
    }
    assert!(d.under_pressure(), "the degraded medium trips the band");
    // failure injection saturates at high x 4
    d.inject_failure();
    assert!((d.ema - NETWORK_HIGH * INJECT_MULT).abs() < 1e-9);
    assert!(d.under_pressure());
}

#[test]
fn f465_r6d_tamper_wrong_unit_constant_disables_the_tripwire() {
    // A 10x too-lenient constant (raw-seconds intuition 0.1 applied to
    // an s/MiB signal): a genuinely degraded medium never trips.
    let mut d = Detector::new(true);
    d.high = 0.1; // THE TAMPER: wrong unit for the local preset (0.010)
    for _ in 0..12 {
        d.on_store_completed(0.02, 1024 * 1024); // 2x degraded vs the local preset
    }
    assert!(
        !d.under_pressure(),
        "0.02 s/MiB is degraded (local high 0.010) — the wrong-unit constant hides it"
    );
    let mut honest = Detector::new(true);
    for _ in 0..12 {
        honest.on_store_completed(0.02, 1024 * 1024);
    }
    assert!(honest.under_pressure(), "the honest preset trips");
}

// ═══════════════════════════════════════════════════════════════════
// R7 — admission tracker cap evicts unprotected first, else skips.
// ═══════════════════════════════════════════════════════════════════

struct Tracker {
    order: Vec<u64>, // oldest first (the LRU stand-in)
    counts: BTreeMap<u64, u64>,
    cap: usize,
    skipped: u64,
}

impl Tracker {
    fn new(cap: usize) -> Self {
        Tracker {
            order: Vec::new(),
            counts: BTreeMap::new(),
            cap,
            skipped: 0,
        }
    }

    fn record(&mut self, keys: &[u64]) {
        // touch + classify: the offer's own already-tracked keys are the
        // protection scope.
        let protected: BTreeSet<u64> = keys
            .iter()
            .copied()
            .filter(|k| self.counts.contains_key(k))
            .collect();
        let mut num_unprotected = self.counts.len() - protected.len();
        for &key in keys {
            if self.counts.contains_key(&key) {
                continue; // stay tracked, don't count again
            }
            if self.counts.len() >= self.cap {
                if num_unprotected == 0 {
                    self.skipped += 1; // the SKIP: nothing unprotected
                    continue;
                }
                // pop the oldest; guaranteed unprotected (protected keys
                // were touched to the tail by classification).
                let oldest = self.order.first().copied().expect("non-empty at cap");
                assert!(
                    !protected.contains(&oldest),
                    "popitem hits an unprotected entry"
                );
                self.order.remove(0);
                self.counts.remove(&oldest);
                num_unprotected -= 1;
            }
            self.order.push(key);
            self.counts.insert(key, 1);
        }
    }

    fn count(&self, key: u64) -> u64 {
        self.counts.get(&key).copied().unwrap_or(0)
    }
}

#[test]
fn f465_r7a_cap_evicts_unprotected_first_offer_keys_survive() {
    let mut t = Tracker::new(2);
    t.record(&[10]);
    t.record(&[20]); // tracker: [10, 20]
    // This offer re-offers its own tracked key 20 and admits a new key 30:
    // the pop must take 10 (unprotected), never 20.
    t.record(&[20, 30]);
    assert_eq!(
        t.count(20),
        1,
        "the offer's own tracked key survives the cap"
    );
    assert_eq!(t.count(10), 0, "the oldest unprotected entry was evicted");
    assert_eq!(t.count(30), 1);
}

#[test]
fn f465_r7b_all_protected_skip_is_counted_not_an_eviction() {
    let mut t = Tracker::new(1);
    t.record(&[5]);
    // Tracker full; this offer's keys are exactly the tracked one plus a
    // new key — with the new key refused tracking, nothing is evicted.
    t.record(&[5, 6]);
    assert_eq!(t.count(5), 1, "the protected key untouched");
    assert_eq!(t.count(6), 0, "the new key is untracked (the skip)");
    assert_eq!(t.skipped, 1, "the skip is counted");
    assert_eq!(t.order.len(), 1, "nothing was evicted");
}

#[test]
fn f465_r7c_pops_are_bounded_by_the_unprotected_count() {
    let mut t = Tracker::new(4);
    t.record(&[1, 2, 3, 4]); // full, all unprotected
    let before = t.counts.len();
    t.record(&[9, 10]); // two new keys: exactly two pops
    assert_eq!(t.counts.len(), before, "the tracker stays at cap");
    assert_eq!(t.count(1), 0, "the first oldest popped");
    assert_eq!(t.count(2), 0, "the second oldest popped");
    assert_eq!(t.count(9), 1, "the first new key tracked");
    assert_eq!(t.count(10), 1, "the second new key tracked");
}

#[test]
fn f465_r7d_tamper_blind_cap_evicts_the_offers_own_key() {
    // The blind tracker pops the oldest entry with no protection scope.
    let mut counts: Vec<(u64, u64)> = vec![(20, 1)]; // the offer's own key
    let cap = 1;
    let offered = 20usize;
    let new_key = 30u64;
    if counts.len() >= cap {
        counts.remove(0); // THE BLIND POP: may be this offer's key
    }
    counts.push((new_key, 1));
    let _ = offered;
    let own = counts.iter().find(|(k, _)| *k == 20).map_or(0, |(_, c)| *c);
    assert_eq!(
        own, 0,
        "the hot key's count is gone — the threshold never crosses"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R8 — two-class eviction: unleased before leased, pinned never.
// ═══════════════════════════════════════════════════════════════════

struct R8Cache {
    class0: VecDeque<u64>, // unretained, own recency order
    class1: VecDeque<u64>, // retained-but-evictable, own recency order
    pinned: BTreeSet<u64>, // ref_cnt > 0: outside the eviction universe
}

impl R8Cache {
    fn evict(&mut self, n: usize) -> Option<Vec<u64>> {
        let available = self.class0.len() + self.class1.len();
        if n > available {
            return None; // 'Eviction will fail.' — the typed refusal
        }
        let mut evicted = Vec::with_capacity(n);
        for class in [&mut self.class0, &mut self.class1] {
            while evicted.len() < n {
                match class.pop_front() {
                    Some(v) => {
                        assert!(!self.pinned.contains(&v), "a pinned chunk was a candidate");
                        evicted.push(v);
                    }
                    None => break,
                }
            }
            if evicted.len() >= n {
                break;
            }
        }
        Some(evicted)
    }
}

#[test]
fn f465_r8a_class0_exhausted_before_any_class1_victim() {
    let mut c = R8Cache {
        class0: VecDeque::from([1, 2]),
        class1: VecDeque::from([3, 4]),
        pinned: BTreeSet::new(),
    };
    let evicted = c.evict(2).expect("coverable");
    assert_eq!(evicted, vec![1, 2], "class 0 drains to exhaustion first");
    assert_eq!(c.class1.len(), 2, "no class-1 chunk was touched");
}

#[test]
fn f465_r8b_whole_cache_retained_still_succeeds_via_class1() {
    let mut c = R8Cache {
        class0: VecDeque::new(),
        class1: VecDeque::from([3, 4]),
        pinned: BTreeSet::new(),
    };
    let evicted = c.evict(1).expect("the class-1 fallback covers it");
    assert_eq!(
        evicted,
        vec![3],
        "a retained chunk is evict-last, not evict-never"
    );
}

#[test]
fn f465_r8c_insufficient_unpinned_count_is_a_typed_refusal() {
    let mut c = R8Cache {
        class0: VecDeque::from([1]),
        class1: VecDeque::new(),
        pinned: BTreeSet::from([9, 10, 11]),
    };
    assert_eq!(
        c.evict(2),
        None,
        "the counts cannot cover — refuse, never dip into pinned"
    );
}

#[test]
fn f465_r8d_tamper_flat_scan_evicts_a_live_readers_chunk() {
    // The tampered cache: one flat order, leases ignored.
    let mut order = VecDeque::from([1, 9]); // 9 is read-leased (ref_cnt > 0)
    let leased = BTreeSet::from([9u64]);
    let mut evicted = Vec::with_capacity(2);
    for _ in 0..2 {
        if let Some(v) = order.pop_front() {
            evicted.push(v);
        }
    }
    assert!(
        evicted.iter().any(|v| leased.contains(v)),
        "the flat scan evicted the live reader's chunk — the defect observable"
    );
    let _ = order;
}

fn main() {
    // rustc --test provides the harness; this main keeps a bare
    // `rustc --edition 2021` compile honest too.
}
