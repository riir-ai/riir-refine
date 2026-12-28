//! Entries slice — Batch 441 (2026-12-02): the open-daytona sandbox-pool
//! control-plane transcription (Plan 428, Research 460). FIVE own `rust_perf`
//! rules from andylizf/open-daytona @ tip `1cccac41371c3d37f80f111ba10eb005dfc44bc6`
//! (Apache-2.0; the verdict pin `6c4dfd13` verified ANCESTOR at the batch T0
//! re-clone — 40 commits in one day on the young repo; the mined surfaces
//! re-quoted at the TIP, the two-pin diff in Research 460's Status line: R2's
//! module-doc anchor holds verbatim; R3's latch release conditions EVOLVED
//! (the released-memory guard now fires under HALF the limit per `281d8bb`,
//! plus the all-accounted-for HELD arm per `37625d2`) — the law unchanged
//! and richer; R1's park/resume module doc holds; R4's "Pinned retries once
//! kept one bad node's creates failing on it for an hour" holds verbatim;
//! R5's reconcile guard holds verbatim). The source: a self-hosted sandbox
//! pool for agent RL on Slurm clusters (rootless gVisor sandboxes, a
//! Python-stdlib gateway + daemon) whose design doc carries a MEASURED
//! INCIDENT for every control-plane decision — all SELF-REPORTED
//! (provenance, never bars). Route: `rust_perf` (concurrency + dispatch +
//! io) — NOT `kernel_opt` (zero GPU surface), NOT sec (the surface is honest;
//! the extraction symlink containment is a B328 positive instance, recorded
//! never landed).
//!
//! - R1 `queued-timeout-parks-place-for-idempotent-retry` (concurrency,
//!   the B LEAD — the park/resume admission-fairness law, both falsifier
//!   directions + the SDK-regime counter-fixture pre-registered and
//!   fixture-pinned)
//! - R2 `deadline-enforcer-runs-out-of-process` (concurrency — the
//!   enforcement monitor's process boundary + the parent-liveness exit)
//! - R3 `enforcement-effect-latch-blocks-retrigger-until-release`
//!   (dispatch — SEPARATE from R2 per the verdict rider; the derived
//!   release threshold)
//! - R4 `idempotency-pin-released-on-route-failure` (dispatch)
//! - R5 `polled-counter-reconciles-only-post-write-rounds` (io)
//!
//! R6 lands as the F-R6 FACE on `entries_55`'s connection-hygiene family
//! (the exactly-once stale-pooled retry, count-neutral); R7 (floor-epsilon)
//! recorded DROP at authoring (vocabulary translation greps: `entries_62`'s
//! EPSILON is a variance guard, `gpu_65`'s 1e-6 is a division-defined floor —
//! neither owns the floor-of-float-division atom; a one-line arithmetic
//! correctness atom below the corpus bar). F1–F4 land count-neutral on
//! their OWNERS in the same landing commit (`entries_58`/`entries_100`/`entries_64` + `gpu_150`).
//!
//! GOAT: NONE benchable — every candidate fails criterion 1 by METRIC CLASS
//! (fairness/liveness/correctness outcomes; no latency-alloc axis a perf
//! validator hosts — the Batch-136 dial9 domain-annotation class, not the
//! pattern-weak class). All five rules suggestion-only `NotBenchable`
//! first-class with exact binary semantics + deterministic original Rust
//! fixtures + bounded fix-spaces.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── R1: queued-timeout-parks-place-for-idempotent-retry ──────────
        PerfRule {
            rule_id: "queued-timeout-parks-place-for-idempotent-retry".to_string(),
            name: "an admission queue whose entries carry client retries treats a queue TIMEOUT as a PARK, not a dequeue: the entry keeps its original queue position for a bounded retry grace, admission SKIPS parked entries (a parked entry holds up nobody), a retry carrying the same request id resumes AT THE ORIGINAL POSITION — the position order is never rewritten — and an entry nobody retries in grace is dropped; the two-regime boundary is the source's own: only the retrying client contract parks (a contract whose timeout deletes the create is not parked), and one slot per job keeps the queue free of head-of-line blocking by large requests".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"//! ANTI-PATTERN: a queue timeout DEQUEUES — the client that retries
//! (the normal behavior for a 503-with-retry-after) enters at the BACK
//! and waits a second time; FIFO admission order is broken for every
//! retried request, and the wait tail stretches.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to open-daytona in the rule's context_notes.

pub struct Queue {
    /// (request_id, enqueue_order)
    waiting: Vec<(&'static str, u64)>,
    next_order: u64,
}

impl Queue {
    /// THE DEFECT: timeout = remove; the retry re-enqueues at the back
    pub fn on_timeout_remove(&mut self, rid: &str) {
        self.waiting.retain(|(r, _)| *r != rid);
    }

    pub fn enqueue(&mut self, rid: &'static str) {
        self.waiting.push((rid, self.next_order));
        self.next_order += 1;
    }

    pub fn head(&self) -> Option<&'static str> {
        self.waiting.iter().min_by_key(|(_, o)| *o).map(|(r, _)| *r)
    }
}
"
            .to_string(),
            fixed_code: r#"//! THE LAW: timeout PARKS (skipped by admission, position kept for the
//! grace); a same-request-id retry resumes AT THE ORIGINAL POSITION; an
//! un-retried park drops; the non-retrying contract regime does not park.
//!
//! ORIGINAL machinery; the law is cited to open-daytona in the rule's
//! context_notes.

#[derive(Clone, Copy, PartialEq)]
enum State { Queued, Parked { until: u64 }, Expired }

pub struct Queue {
    entries: Vec<(&'static str, u64, State)>,
    next_order: u64,
    now: u64,
    grace: u64,
}

impl Queue {
    /// timeout: PARK the /v1-regime entry (the position order is untouched)
    pub fn on_timeout_park(&mut self, rid: &str) {
        for e in self.entries.iter_mut() {
            if e.0 == rid {
                e.2 = State::Parked { until: self.now + self.grace };
            }
        }
    }

    /// a same-id retry within grace resumes AT THE ORIGINAL POSITION
    pub fn retry(&mut self, rid: &str) -> bool {
        for e in self.entries.iter_mut() {
            if e.0 == rid {
                if let State::Parked { .. } = e.2 {
                    e.2 = State::Queued;
                    return true;
                }
            }
        }
        false
    }

    /// admission: queued entries in order, parked SKIPPED, expired dropped
    pub fn admit_next(&mut self) -> Option<&'static str> {
        for e in self.entries.iter_mut() {
            if let State::Parked { until } = e.2 {
                if self.now > until {
                    e.2 = State::Expired;
                }
            }
        }
        self.entries
            .iter()
            .filter(|e| e.2 == State::Queued)
            .min_by_key(|e| e.1)
            .map(|e| e.0)
    }
}

#[test]
fn park_resume_keeps_fifo_and_the_park_holds_up_nobody() {
    let mut q = Queue { entries: vec![("a", 0, State::Queued), ("b", 1, State::Queued)], next_order: 2, now: 10, grace: 120 };
    assert_eq!(q.admit_next(), Some("a"));
    q.on_timeout_park("b");
    assert_eq!(q.admit_next(), None, "the parked entry holds up nobody — and nobody is behind it here");
    q.enqueue("c");
    assert_eq!(q.admit_next(), Some("c"), "c (queued later) is admitted past the parked b");
    q.now = 50;
    assert!(q.retry("b"));
    assert_eq!(q.admit_next(), Some("b"), "the retry resumes AT THE ORIGINAL position, ahead of c");
}
"#
            .to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the tip (andylizf/open-daytona @ `1cccac41371c3d37f80f111ba10eb005dfc44bc6`, Apache-2.0; the verdict pin `6c4dfd13` verified ANCESTOR, quotes re-verified at the tip — the park module doc holds at gateway/admission.py:14-17): 'A /v1 create whose queue timeout runs out gets its 503 but keeps its place in the queue for --queue-retry-grace (\"parked\": skipped by admission, so it holds up nobody): a retry with the same request_id within that window resumes at the original position, so a client that retries does not wait at the back a second time. An entry nobody retries in time is dropped. Daytona-SDK creates are not parked: their timeouts mean the create is deleted, as those SDKs document, and they do not retry it.'; admission.py:5-7 the one-slot-per-job companion atom: 'Each running sandbox takes one slot whatever it requested: the measured threshold is per sandbox, and counting keeps the queue strictly FIFO with no head-of-line blocking by large requests.'; the MEASURED INCIDENT (design doc, SELF-REPORTED provenance): 'Without this, every client that retried after a timeout waited at the back a second time, which broke FIFO order and stretched the wait tail in a 1,536-sandbox validation run.'; the GPU-passthrough arm (admission.py:213 'FIFO, except that a GPU create no node can take now is passed over') — the bounded bypass beside the strict order. PRE-REGISTERED FALSIFIERS BOTH DIRECTIONS (the verdict rider, fixture-pinned): (a) a retry within grace resumes THE ORIGINAL POSITION (a fresh waiter cannot leapfrog it); (b) an entry nobody retries in grace is dropped AND never held up admission while parked; (c) the SDK-regime counter-fixture — not parked, no resume. THE TWO-REGIME BOUNDARY IS DECISION CONTENT: park only where the client contract retries; a delete-on-timeout contract gets no park (the position is meaningless to it). GRADE: suggestion-only NotBenchable-by-domain — the win metric is admission FAIRNESS (queue-order fidelity under retries), a liveness/correctness outcome no latency-alloc validator hosts; the Batch-136 dial9 domain-annotation class, not a demotion. ADJUDICATION (dedup re-run at landing HEAD, 3+ vocabularies): `pool-wait-bounded-bypass-later-fitting-goes-first` (gpu_102, E-class admission fairness) owns the BYPASS axis — a head waiter that blocks only what was admitted before it, later fitting requests go first; THIS owns the PARK-AND-RESUME axis — the timed-out entry keeps its PLACE against later entries on retry; both are fairness laws over waiting queues with different mechanisms (bypass-forward vs park-in-place), adjudicated both directions, compose on a queue that has both; `parked` grep hits = entries_02's thread-park/unpark (a scheduler plane, not admission); `bounded-channel-backpressure` (entries_02) owns PRODUCER suspension — THIS never blocks the producer, it parks the QUEUE ENTRY in place and drops stale; `arrival-order-turnstile-lane` (entries_55, B316) owns arrival-order SERIALIZATION of state mutations — THIS owns admission-queue FAIRNESS under retry; compose (both preserve order, different media); the dial9 bounded-fanout drop precedent cites the drop arm. REGIME: any admission queue whose clients retry after timeout with an idempotency key (job schedulers, sandbox/compute pools, work queues with 503-retry contracts). ANTI-REGIMES: queues whose timeout contract DELETES (the SDK regime — park is dead weight); at-most-once submission (no retries, no park); queues without an idempotency key (a retry is indistinguishable from a new entry — the resume cannot be keyed). UPSTREAM: present at the tip by construction (their landed decision; outbound-PR empty). Fixture: `corpus/fixtures/b441_perf_fixtures.rs` F-R1 (all three pre-registered arms + the requeue-at-back measured-defect arm; standalone debug AND -O). Batch 441 / Plan 428 / Research 460."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2: deadline-enforcer-runs-out-of-process ─────────────────────
        PerfRule {
            rule_id: "deadline-enforcer-runs-out-of-process".to_string(),
            name: "a deadline-critical enforcement monitor (a memory limiter, a watchdog that must kill past a limit, a lease expirer) runs as its OWN PROCESS with a parent-liveness exit — never as a thread or task on the supervised runtime's own scheduler: the supervised system CAN starve its shared pool exactly when enforcement matters (every thread busy on the workload that is breaching the limit), and a restarted supervisor's fresh enforcer takes over cleanly because the stale one exited when the parent's pid died".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"//! ANTI-PATTERN: the enforcement monitor shares the supervised
//! runtime's scheduler — a spawn/task on the same pool it polices.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to open-daytona in the rule's context_notes.

pub struct Runtime {
    pool: Vec<Worker>,
}

struct Worker { job: Job }

impl Runtime {
    /// THE DEFECT: the enforcer is one more task on the runtime's pool
    pub fn spawn_enforcer_on_pool(&mut self) -> impl FnMut() -> bool + '_ {
        let pool = &self.pool;
        move || {
            // this closure runs ONLY when a pool worker is free —
            // saturation delays the enforcement check indefinitely
            let over = pool.iter().any(|w| w.job.bytes > LIMIT);
            over // the kill decision the pool may starve
        }
    }
}

struct Worker { job: Job }
struct Job { bytes: u64 }
const LIMIT: u64 = 1 << 30;
"
            .to_string(),
            fixed_code: r#"//! THE LAW: the enforcer is a PROCESS of its own (its own scheduler,
//! uninterruptible by the supervised workload) with a parent-liveness
//! exit — the stale enforcer cannot outlive its supervisor, and a
//! restarted supervisor's fresh enforcer takes over without a takeover
//! protocol.
//!
//! ORIGINAL machinery; the law is cited to open-daytona in the rule's
//! context_notes.

/// the enforcer process: spawned and restarted BY the supervisor, outside
/// the supervised scheduler; exits when the parent's pid is gone.
pub struct EnforcerProcess {
    parent_pid: u32,
    exited: bool,
}

impl EnforcerProcess {
    /// one enforcement tick — runs on the OS scheduler, immune to the
    /// supervised pool's saturation
    pub fn tick(&mut self, parent_alive: bool, over_limit: &[bool]) -> bool {
        if !parent_alive {
            self.exited = true; // the parent-liveness exit
            return false;
        }
        over_limit.iter().any(|&over| over) // the kill decision, never starved
    }
}

#[test]
fn the_process_boundary_enforces_through_saturation_and_exits_with_the_parent() {
    let saturated_beyond_help = vec![true; 300]; // every worker busy
    let mut e = EnforcerProcess { parent_pid: 4242, exited: false };
    // the pool is saturated; the tick still runs and still decides
    assert!(e.tick(true, &saturated_beyond_help));
    // the supervisor restarts: the pid is gone, the STALE enforcer exits
    assert!(!e.tick(false, &saturated_beyond_help));
    assert!(e.exited, "the parent-liveness exit — the fresh daemon's enforcer takes over");
}
"#
            .to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the tip (andylizf/open-daytona @ `1cccac41371c3d37f80f111ba10eb005dfc44bc6`, Apache-2.0; the verdict pin ANCESTOR-verified — this quote is UNCHANGED at the tip, sbxd/memenforce.py:2-4 module doc): 'Per-sandbox memory limit of one daemon, in its own process (started and restarted by sbxd.py...) It is a process, not a thread of sbxd: a daemon serving ~300 sandboxes starved a thread, and a few sandboxes ran to 16-84 GB against 2-3 GB limits before a kill landed, taking their nodes down with them.'; the parent-liveness exit + the takeover are the same doc's 'started and restarted by sbxd.py' contract (the stale process exits on the parent's death, the fresh daemon starts its own — no takeover protocol, no stale-enforcer split-brain). THE MECHANISM CLASS: enforcement monitors are POLLED AGAINST THE SUPERVISED SYSTEM's own scheduler when they share it — and the supervised system saturates exactly in the breach scenarios the monitor exists for (every thread busy on the allocation that is running past the limit), so the monitor's poll interval degrades precisely when its deadline matters. The process boundary buys: (1) an OS scheduler slot that no userland pool can starve, (2) a crash/isolation boundary, (3) the parent-liveness exit that makes restart-takeover trivial. GRADE: suggestion-only NotBenchable-by-domain — the win metric is enforcement LIVENESS under adversarial load (whether the kill lands before the node dies), unhostable in a latency-alloc validator; the Batch-136 class. ADJUDICATION (dedup re-run at landing HEAD, vocabularies out-of-process|watchdog|monitor+process — 'out of process' grep = 0 owners): `watchdog-deadline-moves-on-command-progress` (B270/entries_41) owns the deadline-MOVES-on-PROGRESS axis (when the deadline resets) — THIS owns WHERE the monitor RUNS (the scheduler boundary); compose (a progress-aware deadline on an out-of-process monitor is the strong form of both); `spawn-blocking-queue-wait-split-from-compute` (entries_78) owns the measurement-ATTRIBUTION axis (queue-wait stamped before the spawn) — a different axis entirely; `ready-and-liveness-first-deadline-bounded` kin (entries_99's readiness arm) owns the wait-loop's liveness check order — adjacent discipline, different law; the kernel_opt out-of-process family (gpu lane) owns GPU-watchdog processes — same genus on a different medium, cite-not-merge. REGIME: any enforcement monitor whose deadline is adversarial — memory limiters, OOM killers, lease/timeout expirers, rate-limit enforcers, circuit-breaker pollers supervising their own host. ANTI-REGIMES: monitors whose failure is merely informative (a metrics sampler may share the pool); systems where a separate process is unavailable (embedded/no-fork targets — then a dedicated INTERRUPT-safe thread + a priority pin is the honest degraded form, disclosed); monitors that must share address state with the supervised runtime every tick (the boundary costs an IPC — price it). UPSTREAM: present at the tip by construction. Fixture: `corpus/fixtures/b441_perf_fixtures.rs` F-R2 (the shared-pool starvation defect arm, the process-boundary-through-saturation arm, the parent-liveness exit + the takeover arm; standalone debug AND -O). Batch 441 / Plan 428 / Research 460. RIDER FACE (Batch 453 / Plan 438 / Research 471 — the HOSTED-ACTOR wedge class, count-neutral; cloudflare/workerd @ 2358d163 + the DO limits page fetched live 2026-12-04): the platform PRICES the single-actor wedge — CPU per request 30 s default, and EACH incoming HTTP request or WebSocket MESSAGE resets the remaining CPU time (the limits page's own footnote: 'each new network request resetting the timer'), the actor is single-threaded, and no clean close is guaranteed — so a loop that wedges inside one actor starves every client on that actor while the per-message reset keeps feeding it; the workerd source's output-gate exception precedence (worker-entrypoint.c++ L572-602: an output-gate failure takes precedence over the handler failure) is the runtime's own boundary against half-served responses. This face names the hosted-actor regime beside the law above; the fix space stays the process/monitor boundary — the actor runtime cannot host it from inside."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3: enforcement-effect-latch-blocks-retrigger-until-release ──
        PerfRule {
            rule_id: "enforcement-effect-latch-blocks-retrigger-until-release".to_string(),
            name: "after an enforcement action (a kill, an eviction, a cancel) the subject is NOT re-judged until the action's EFFECT is observed — a latch set by the action, released by one of the effect conditions derived from what the action should have done (the charge back under a line the action implies — the source derives it as half the limit — or the charge measurably stopped falling, or every live process accounted for holds less than the limit) — because the poller's next tick arrives long before the victim's resources finish draining, and re-judging on a timer kills bystanders through the whole process tree; one action in flight per subject (the busy flag) and the poller WITHOUT the latch kills more than one process per breach".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r"//! ANTI-PATTERN: the poller re-judges the breach every tick while the
//! previous action's effect is still draining — the kill cascades.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to open-daytona in the rule's context_notes.

struct Poller { charge_mb: u64, limit_mb: u64 }

impl Poller {
    /// THE DEFECT: every tick re-judges the same breach
    fn tick_should_kill(&self) -> bool {
        self.charge_mb > self.limit_mb // the victim's pages are still draining!
    }
}
"
            .to_string(),
            fixed_code: r#"//! THE LAW: the action latches; the release conditions are DERIVED from
//! the action's expected effect (the source's: back under HALF the limit
//! — the victim is gone —, or the charge stopped falling, or every
//! accounted-for process holds less than the limit). One action in
//! flight per subject.
//!
//! ORIGINAL machinery; the law is cited to open-daytona in the rule's
//! context_notes.

struct Enforcer { latched: bool, busy: bool, charge_mb: u64, release_line_mb: u64 }

impl Enforcer {
    fn may_act(&self) -> bool { !self.busy && !self.latched }

    fn act(&mut self) { self.busy = true; self.latched = true; }

    /// the post-action observation loop
    fn observe(&mut self, charge_mb: u64, falling: bool, all_accounted_held: u64, limit_mb: u64) {
        self.charge_mb = charge_mb;
        let released = charge_mb <= self.release_line_mb
            || !falling
            || all_accounted_held * 100 < limit_mb; // HELD_SHARE
        if released {
            self.latched = false;
        }
        self.busy = false;
    }
}

#[test]
fn one_action_per_breach_the_cascade_is_the_falsifier() {
    let mut e = Enforcer { latched: false, busy: false, charge_mb: 16_000, release_line_mb: 500 };
    let mut kills = 0;
    for _ in 0..20 {
        if e.may_act() && e.charge_mb > e.release_line_mb {
            e.act();
            kills += 1;
            // the victim's pages drain over the next second: still above
            // the line, still falling → the latch holds through 20 ticks
            e.observe(16_000, true, 0, 1_000);
        }
    }
    assert_eq!(kills, 1, "one enforcement action per breach — the latch holds while draining");
}
"#
            .to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the tip (andylizz/open-daytona @ `1cccac41371c3d37f80f111ba10eb005dfc44bc6`, Apache-2.0; the verdict pin ANCESTOR-verified — the latch law is UNCHANGED, the release conditions EVOLVED richer at the tip; sbxd/memenforce.py:33-39 module doc, the two-pin diff in Research 460's Status): 'No other victim is chosen until this one has left the process table (or is a zombie) and the charge has stopped falling, or the charge is back under the limit, as the kernel picks no new victim while one is still exiting. A SIGKILL lands only when the victim's current system call returns, so a process inside one large read() keeps filling memory for seconds after it is killed, and judging again on a timer would kill a bystander. For the same reason nothing is killed while the live processes' VmRSS together is under HELD_SHARE of the limit and every one is accounted for (read now, or idle and read before): the charge is then memory of a process that exited (an allocator that finished while its victim was being chosen), not yet released.'; the DERIVED THRESHOLD evolved at the tip (commit 281d8bb): the released-memory guard fires under HALF THE LIMIT, not under the limit — 'a choice at the limit rereads idle processes before naming nobody' (the verdict's 'down by HALF the victim's RSS' refined to a limit-relative line; the derivation law is unchanged: the release line encodes what the action should have achieved, never a tuned constant); the busy flag (the verdict's per-sandbox concurrent-kill bar) rides the same state. THE MEASURED INCIDENT (SELF-REPORTED provenance): the 50 ms poller without the latch 'would kill a bystander' — the cascade through the exiting victim's process tree. GRADE: suggestion-only NotBenchable-by-domain — the win metric is enforcement CORRECTNESS (bystanders killed per breach), no validator hosts it; the Batch-136 class. ADJUDICATION (dedup re-run at landing HEAD, vocabularies effect-latch|re-trigger|retrigger — the `latch` hits are entries_101's `group-flush-barrier-latch-skip-synced-segment-barrier`, a SYNCED-latch eliminating REDUNDANT durability barriers: opposite duty — THAT skips work proven already done, THIS blocks re-JUDGMENT until an effect lands; distinct, cite both ways): `watchdog-deadline-moves-on-command-progress` (B270) owns the deadline-moves axis — compose (the latch is the enforcement-side twin of progress-aware deadlines); `in-use-state-retry-under-serving-mark-keyed-on-refusal-cause` (entries_45) owns refusal-cause-keyed RETRY of an admission decision — THIS owns post-ACTION re-trigger suppression; R2 is the COMPLEMENT HALF (the verdict rider: they stay SEPARATE rules — R2's process boundary without R3's latch still cascades kills; R3's latch on a starved in-pool monitor still never fires; each fails without the other). REGIME: any polled enforcement loop whose actions take longer to take effect than the poll interval (OOM killers, eviction loops, cancel paths, rate-limit resets, replica reconcilers). ANTI-REGIMES: actions whose effect is synchronous and observable in the same tick (no latch needed — but price the observation); subjects with no bystander hazard (a re-trigger wastes work but harms nothing — still latch it for the waste); one-shot enforcers (no poller to re-judge). UPSTREAM: present at the tip by construction. Fixture: `corpus/fixtures/b441_perf_fixtures.rs` F-R3 (the latch-holds-while-draining arm, the release-line arm, the removed-latch cascade falsifier 20-kills-per-breach, the busy flag; standalone debug AND -O). Batch 441 / Plan 428 / Research 460. MARKET-NEWS EDGE-TRIGGER FACE (Batch 628d — Plan 635 T5 / Research 639, count-neutral — eris @ `0b5ffbd644d1` MPL-2.0, foreplay-eris/src/living/market.rs:202-246, quotes byte-verified at the pin 2026-12-29; the destination corrected — the rule lives in THIS file, rust_perf entries_117, not sec; the taxonomy CORRECTED at verdict 71294e91 r1 — an EDGE-TRIGGERED COUSIN of the latch law, not the latch itself): the weekly wage adjustment re-prices every town/trade each pass, but the PaysMore news note fires only on the UP-CROSSING of a visible threshold: '(new * 10.0 + 0.01).floor() > (old * 10.0 + 0.01).floor() && new > 1.05' (:238-239) — a new tenth-band entered (the +0.01 guards the exact-band edge) AND the rise is worth reporting — with the routing condition beside it (the note goes to the empty post's firm boss, the actor the news is ABOUT, :240-241). Between news the adjustment keeps working (pull clamped [-0.03, +0.05] :234, mean-reversion toward 1.0, the whole wage bracketed [0.75, 1.5] :235). THE HONEST TAXONOMY (corrected): this is a STATELESS upward-crossing trigger — no latch state, no in-flight marker, no release condition; a wage oscillating across a band edge re-fires on EACH up-crossing (and the 0.1-band and 1.05 constants are TUNED thresholds, not derived from an action's intent — unlike the source's kill-latch lines, which derive the release from what the action should achieve); a down-crossing then re-rise fires again, correctly for news (prices falling then rising IS new news). What it still shares with this rule's law: the NOTIFICATION is decoupled from the ADJUSTMENT cadence — re-pricing every pass never re-notifies every pass; the trigger fires on an OBSERVED change in the world's visible state (the band step), not on the pass clock. Compose, never merge: the enforcement latch owns the SAFETY plane (latched re-judgment until the effect drains — state, release lines, one-action-in-flight); this owns the ATTENTION plane's edge-trigger end of the family (stateless, re-arms on every up-crossing, the observer's budget spared the no-change ticks) — cousins on the notify-only-on-effect idea, opposite state machines, never merge."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4: idempotency-pin-released-on-route-failure ─────────────────
        PerfRule {
            rule_id: "idempotency-pin-released-on-route-failure".to_string(),
            name: "an idempotency pin (a request-id-to-route binding that keeps a retried request on its first node, so an in-flight or finished request is never made twice) guards ONLY the concurrent-retry window: ANY failed attempt releases the pin, because the pin's guarantee is never-made-twice on the SUCCESS path, never route affinity for retries after failure — a pin held across a route failure keeps sending every retry to the node that is failing, for as long as the pin lives (the measured incident: one hour)".to_string(),
            category: "dispatch".to_string(),
            buggy_code: r"//! ANTI-PATTERN: the pin survives failure — every retry is forced back
//! to the failing node until the pin expires on its own.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to open-daytona in the rule's context_notes.

pub struct Router {
    sticky: HashMap<String, &'static str>,
}

impl Router {
    /// THE DEFECT: the pin is unconditional once set
    pub fn route(&self, rid: &str) -> Option<&'static str> {
        self.sticky.get(rid).copied()
    }

    pub fn pin(&mut self, rid: &str, node: &'static str) {
        self.sticky.insert(rid.to_string(), node);
    }

    // settle(): no failure arm — the pin never releases
}
"
            .to_string(),
            fixed_code: r#"//! THE LAW: pin on first route; unpin on ANY failed attempt (the retry
//! may route anywhere); the pin's guarantee lives only on the success
//! path (never made twice), never as post-failure affinity.
//!
//! ORIGINAL machinery; the law is cited to open-daytona in the rule's
//! context_notes.

pub struct Router {
    sticky: HashMap<String, &'static str>,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Outcome { Ok, Failed }

impl Router {
    /// a sticky live node takes the retry; else route fresh + pin
    pub fn route(&mut self, rid: &str, fresh: &'static str) -> &'static str {
        self.sticky.get(rid).copied().unwrap_or_else(|| {
            self.sticky.insert(rid.to_string(), fresh);
            fresh
        })
    }

    pub fn settle(&mut self, rid: &str, outcome: Outcome) {
        if outcome == Outcome::Failed {
            // a failed attempt does not pin the request: its retry may go
            // to another node
            self.sticky.remove(rid);
        }
    }
}

#[test]
fn failure_unpins_and_success_keeps_the_never_made_twice_guarantee() {
    let mut r = Router { sticky: HashMap::new() };
    let first = r.route("req-1", "node-a");
    let second = r.route("req-1", "node-b"); // the concurrent retry pins
    assert_eq!(first, second, "the pin holds the concurrent window");
    r.settle("req-1", Outcome::Failed);
    let _ = r.route("req-1", "node-b"); // the retry routes FRESH (pin gone)
    assert!(!r.sticky.contains_key("req-1"), "the failure released the pin");
    r.settle("req-1", Outcome::Ok);
    assert!(r.sticky.contains_key("req-1"), "success keeps the pin: never made twice");
}
"#
            .to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the tip (andylizf/open-daytona @ `1cccac41371c3d37f80f111ba10eb005dfc44bc6`, Apache-2.0; the verdict pin ANCESTOR-verified, quotes re-verified at the tip — gateway/gateway.py:401-404): 'a failed attempt does not pin the request: its retry may go to another node (pinning exists so an in-flight or finished create is never made twice). Pinned retries once kept one bad node's creates failing on it for an hour.' (the self.sticky.pop(rid, None) on st >= 400); gateway.py:19-20 the pin's contract 'A request_id is sticky to the node it was first sent to, so a retried create returns [to the node that may already have made it]'; the cap arm (gateway.py:378-379 'while len(self.sticky) > 100000: popitem(last=False)') — the pin map is FIFO-capped, the pin is a SHORT-LIVED concurrency guard, never durable state. THE MECHANISM CLASS: an idempotency/affinity pin has TWO windows and the guarantee belongs to exactly one — the CONCURRENT window (the same request in flight twice: the pin dedupes) and the AFTER-FAILURE window (the retry after a failed attempt: affinity here is a LIABILITY — the failing route keeps failing). The release trigger is the attempt's OUTCOME (any failure unpins), not a TTL: the failure IS the signal the route is bad. GRADE: suggestion-only NotBenchable-by-domain — the win metric is retry-routing correctness under partial failure (requests served at all vs stuck on a bad node), no validator hosts it; the Batch-136 class. ADJUDICATION (dedup re-run at landing HEAD, vocabularies sticky|affinity|request-id — 56 hits, all prose-adjacent; the named kin read): entries_54's `pending-claim-registry-take-consumes-drop-clears`-family request-id maps (the B308 vllm pending-claim law: request-id-keyed pending state with terminal drains) — THAT owns the pending-claim LIFECYCLE (take consumes, drop clears, exhaustion typed); THIS owns the ROUTE-AFFINITY release trigger (failure unpins); compose on a router that keeps both maps (the claim lifecycle for dedup, the affinity release for routing); `snapshot-state-kv-prefix-consistency-drop-invalid` (entries_89) is the consistency-vs-staleness axis — different; `certifying-identity-token-revalidation-skip` (entries_49) owns input-unchanged certification — different. REGIME: any router/gateway with idempotency-keyed affinity (create APIs, RPC fan-out with retries, job submission, multi-node storage frontends). ANTI-REGIMES: pins whose retry-after-failure MUST return to the same node (a session pinned to stateful storage — then the failure path is node repair, not rerouting; say so); at-most-once systems with no retries (no pin window); pins on IDEMPOTENT-FREE operations (never-made-twice is moot — the pin is pure affinity and should be a TTL cache). UPSTREAM: present at the tip by construction. Fixture: `corpus/fixtures/b441_perf_fixtures.rs` F-R4 (the concurrent-pin arm, the failure-unpins arm, the measured hour-loop defect arm, the success-unpin tamper arm; standalone debug AND -O). Batch 441 / Plan 428 / Research 460."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5: polled-counter-reconciles-only-post-write-rounds ─────────
        PerfRule {
            rule_id: "polled-counter-reconciles-only-post-write-rounds".to_string(),
            name: "a local fast-path counter corrected by POLLED remote snapshots reconciles ONLY from a probe round that STARTED AFTER the counter's last local write — the round's start time (not its end) is the watermark, because a snapshot that began before a local write predates it and would write the stale count back — and the reconcile takes max(remote_sum, local_in_flight) so creates the snapshot cannot see yet are never dropped; a round without the watermark guard resurrects just-freed state and double-admits".to_string(),
            category: "io".to_string(),
            buggy_code: r"//! ANTI-PATTERN: the polled reconcile is unconditional — whatever the
//! last health snapshot saw becomes the truth, even when it predates a
//! local write that is newer.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to open-daytona in the rule's context_notes.

pub struct Counters {
    running: u64,
}

impl Counters {
    pub fn local_free(&mut self) {
        self.running -= 1; // the slot is freed locally
    }

    /// THE DEFECT: every health round rewrites the local count
    pub fn reconcile_unconditional(&mut self, nodes_sum: u64) {
        self.running = nodes_sum; // a snapshot in flight since BEFORE the
        // free writes the stale count back — the freed slot double-admits
    }
}
"
            .to_string(),
            fixed_code: r#"//! THE LAW: reconcile only from a round that STARTED after the last
//! local write; the watermark is the round's START; the reconciled value
//! is max(remote_sum, in-flight-local) so unseen creates never drop.
//!
//! ORIGINAL machinery; the law is cited to open-daytona in the rule's
//! context_notes.

pub struct Counters {
    running: u64,
    changed_at: u64,   // the time of the last LOCAL write
    creating: u64,     // locally accepted, not yet visible to the nodes
}

impl Counters {
    pub fn local_write(&mut self, delta: i64, now: u64) {
        self.running = (self.running as i64 + delta).max(0) as u64;
        self.changed_at = now;
    }

    /// called after a FULL probe round; round_started is when it BEGAN
    pub fn reconcile(&mut self, nodes_sum: u64, round_started: u64) {
        if round_started > self.changed_at {
            self.running = nodes_sum.max(self.creating);
        }
    }
}

#[test]
fn the_watermark_is_the_round_start_and_creates_survive() {
    let mut c = Counters { running: 10, changed_at: 100, creating: 2 };
    c.reconcile(8, 90); // the round began BEFORE the write watermark
    assert_eq!(c.running, 10, "the stale snapshot never clobbers the local write");
    c.reconcile(8, 110); // a round that started after: it reconciles
    assert_eq!(c.running, 8.max(2), "max(remote, in-flight) — the unseen creates never drop");
}
"#
            .to_string(),
            context_notes: Some(
                "THE LAW, verbatim at the tip (andylizf/open-daytona @ `1cccac41371c3d37f80f111ba10eb005dfc44bc6`, Apache-2.0; the verdict pin ANCESTOR-verified, quotes re-verified at the tip — gateway/admission.py:88-95): reconcile 'Called by the gateway after a full probe round' + the guard `if round_started > self.changed_at:` + the guard value `self.running = max(used, creating)`; the watermark's OTHER half (admission.py:6-8 'The running count is kept here and corrected from the nodes' health: after a probe round that began after the last local change, it is set to the nodes' sum of (sandboxes + starting - stopped), which also catches sandboxes the nodes reaped by idle TTL and nodes that went away.'); the writer side `_changed` stamps changed_at at every local delta. THE MECHANISM CLASS: a locally-authoritative counter with a POLLED reconciler has a snapshot-ordering hazard — a probe round is a TIME-SPANNING snapshot, so the comparison timestamp is the round's START (the oldest data it could carry), never its end (when it applied); without the guard the reconcile is a lost-update machine (every in-flight snapshot clobbers newer local writes). The max() arm closes the second window: local creates accepted but not yet visible to node health are the LOCAL truth above the remote sum. GRADE: suggestion-only NotBenchable-by-domain — the win metric is counter CORRECTNESS under concurrent snapshots (double-admission vs lost slots), no validator hosts it; the Batch-136 class. ADJUDICATION (dedup re-run at landing HEAD, vocabularies reconcile|changed_at|round_started — round_started = 0 owners; the reconcile hits are unrelated prose): `snapshot-state-kv-prefix-consistency-drop-invalid` (entries_89, B376) owns the CONSISTENCY axis (a snapshot whose tokens are no longer a prefix is INVALID and DROPPED — a cache-validity law); THIS owns the ORDERING axis (a VALID snapshot that merely PREDATES a local write is deferred, never applied — freshness ordering, not validity); compose (an invalid snapshot drops; a valid-but-stale one defers by the watermark); `wal-watermark-pinned-before-snapshot` (entries_81) owns the READ-ORDER invariant on the DURABLE side (capture the WAL id BEFORE pinning the snapshot) — the same start-mark principle on a different plane, cite both ways; `polled-counter` grep = 0 other owners. REGIME: any local-authoritative count reconciled from polled remote state (capacity counters, connection gauges, quota tallies, replicated indexes with a fast local path). ANTI-REGIMES: remote-authoritative counters (the local value is a cache — overwrite freely, no watermark needed); single-threaded write paths with synchronous reads (no snapshot window); snapshots that carry their own monotone version (compare versions, not wall clocks). UPSTREAM: present at the tip by construction. Fixture: `corpus/fixtures/b441_perf_fixtures.rs` F-R5 (the watermark arms both directions, the max-with-creating arm, the unconditional-reconcile double-admission tamper; standalone debug AND -O). Batch 441 / Plan 428 / Research 460."
            .to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
