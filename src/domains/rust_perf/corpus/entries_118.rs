//! Entries slice — Batch 446 (2026-12-02): the turso VDBE/mvcc/io transcription
//! (Plan 435, Research 468). THREE own `rust_perf` rules from
//! tursodatabase/turso @ `453b59dcc6e3e78c4904c221abbd9579a8b7738b` (MIT;
//! tip == pin at the batch T0 re-clone 2026-12-02 — `rev-list --count
//! pin..HEAD` = 0, merge-base ancestor PASS, NO two-pin diff owed; every
//! Research-468 quote re-verified byte-exact at the same sha). The source:
//! the SQLite-compatible SQL database in Rust — one VDBE bytecode core whose
//! hot loop executes millions of opcode-function calls per query, an
//! `io_uring` Linux lane, and an MVCC group-commit coordinator. Route:
//! `rust_perf` (allocation/layout + io + concurrency) — NOT `kernel_opt`
//! (zero GPU content, the routing trap grep named in the verdict), NOT sec
//! (the SQL parser is the engine's own domain; the consumer-side rusqlite
//! lane is plan 306's staged scope, coordinate-not-collide).
//!
//! - R1 `hot-per-call-return-stays-register-class` (allocation/layout, the
//!   BENCHABLE GOAT LEAD — box the error arm + fieldless variants so a
//!   per-call `Result` stays in the two-register return class; the two
//!   verdict authoring conditions folded: the ABI scope stated, clippy's
//!   `result_large_err`/`large_enum_variant` named)
//! - R2 `sq-overflow-lane-drains-before-next-submit` (io — the submission
//!   queue overflow parks app-side and drains BEFORE the next push;
//!   NotBenchable-by-platform: `io_uring` is Linux)
//! - R4 `mvcc-group-commit-coordinator-batches-concurrent-committers`
//!   (concurrency — the cross-THREAD committer batching axis;
//!   NotBenchable-by-domain: the win metric is a contention shape)
//!
//! R3 (the `RL_MEMLOCK` registered arena + zero-index fast path + the
//! `register_probe` POSIX fallback) lands as the F2 FACE on
//! `entries_06::bounded-batch-buffer-pool` count-neutral (the kernel-side
//! fourth enforcement form beside that rule's `io_uring` twin annotation);
//! its `IovecPool` is the F1 FACE on the same owner (the preallocated
//! fixed-shape arrays positive instance). R5 (passive-checkpoint staged
//! root-map publish) lands as the F5 FACE on `gpu_162`'s
//! `version-snapshot-reader-before-next-publisher`. R6 (the `OrOverflow`
//! drop-glue skip) lands as the F6 FACE on `entries_01`'s `ok-or-else`.
//! F3 (`io_check` outer/inner loop split) lands on `entries_08`'s
//! `deferred-command-flush-hoist-out-of-batch-loop`; F4 (`suspend_on_io`
//! single-slot park + the poll-checks-finished-before-waker order) lands on
//! `gpu_170`'s `wake-without-complete-fault-resolves-at-waiter-poll`.
//!
//! GOAT: R1 benchable — `bench_spec` pre-registered; the standard ~50%
//! coordinator falsification applies (the ungoat law: a ParetoDominated/Tie
//! G2 cell DEMOTES in the landing commit, never defers). R2/R4
//! suggestion-only `NotBenchable` first-class with exact binary semantics.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── R1: hot-per-call-return-stays-register-class ─────────────────
        PerfRule {
            rule_id: "hot-per-call-return-stays-register-class".to_string(),
            name: "a `Result` returned on a per-call hot path (an interpreter step loop, a state-machine tick, any fn-pointer dispatch) stays in the machine's small-return class: the error arm is BOXED so the whole `Result` fits the ≤ 2-word return limit on SysV x86_64 / AAPCS64 — a 40-byte error by value would copy through memory on EVERY call — and the ok arm's enum stays FIELDLESS with a word-sized discriminant, because one pointer-payload variant alongside byte-sized others pushes the same `Result` through memory on every call; the pair is one law (keep the per-call return in registers), never two independent tweaks".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: the hot per-call return goes through memory on
//! EVERY dispatch — twice over: the error arm carries its payload
//! by value (an enum whose largest variant is 40 bytes widens the
//! whole Result), and one pointer-payload ok variant alongside
//! byte-sized others widens the ok enum itself.
//!
//! ORIGINAL machinery (never source paste); the law it demonstrates
//! is cited to turso in the rule's context_notes.

#[derive(Debug)]
pub enum StepError {
    /// 40-byte payload by value (a formatted message + kind word)
    Corrupt(String, u32, u64, [u8; 8]),
    /// pointer payload beside byte-sized variants below
    Pending(*const Insn),
    Halt,
    Continue,
}

/// The ok enum: ONE pointer variant forces the rest to pad
pub enum Step {
    Pending(*const Insn),
    Done,
    Io,
    Row,
}

pub struct Insn {
    pub op: u8,
    pub a: u16,
}

/// THE DEFECT: `Result<Step, StepError>` is far wider than two
/// words — every one of the millions of step calls returns it
/// through a hidden out-pointer (sret) instead of registers.
pub type StepFn = fn(&Insn) -> Result<Step, StepError>;

pub fn step_halt(_insn: &Insn) -> Result<Step, StepError> {
    Err(StepError::Corrupt(
        "unresolved branch target".to_string(),
        0,
        0,
        [0u8; 8],
    ))
}

pub fn step_continue(insn: &Insn) -> Result<Step, StepError> {
    Ok(Step::Pending(insn as *const Insn))
}

pub fn run(insns: &[Insn], dispatch: StepFn) -> u64 {
    let mut taken = 0u64;
    for insn in insns {
        match dispatch(insn) {
            Ok(_) => taken += 1,
            Err(e) => panic!("{e:?}"),
        }
    }
    taken
}
"#.to_string(),
            fixed_code: r#"// FIXED: the error arm is BOXED (a `Box<StepError>` is one
// pointer — the error is constructed boxed at the point of
// creation, and `?` boxes automatically via `From`), and the ok
// enum is FIELDLESS with a `#[repr(u64)]` word-sized
// discriminant (no pointer variant — the pending state rides the
// machine, not the return). The whole `Result` is now
// `Result<Step, Box<StepError>>` — two words — and the ABI
// returns it in two registers (SysV x86_64 / AAPCS64) instead of
// an sret memory round-trip on every dispatch.
#[derive(Debug)]
pub enum StepError {
    Corrupt(String, u32, u64, [u8; 8]),
    Halt,
    Continue,
}

/// Fieldless + word-sized discriminant: the ok arm is one register
#[repr(u64)]
pub enum Step {
    Done,
    Io,
    Row,
    Interrupt,
}

pub struct Insn {
    pub op: u8,
    pub a: u16,
}

/// THE FIX: boxed error — constructed boxed at creation (the
/// explicit `Err` sites box; `?` boxes via `From`).
pub type StepFn = fn(&Insn) -> Result<Step, Box<StepError>>;

#[cold]
#[inline(never)]
fn step_halt_slow(target: u64) -> Box<StepError> {
    Box::new(StepError::Corrupt(
        format!("unresolved branch target: {target}"),
        0,
        0,
        [0u8; 8],
    ))
}

pub fn step_continue(_insn: &Insn) -> Result<Step, Box<StepError>> {
    // the pending state rides machine state, not the return value
    Ok(Step::Io)
}

pub fn run(insns: &[Insn], dispatch: StepFn) -> u64 {
    let mut taken = 0u64;
    for insn in insns {
        match dispatch(insn) {
            Ok(_) => taken += 1,
            Err(e) => panic!("{e:?}"),
        }
    }
    taken
}
"#.to_string(),
            context_notes: Some("BENCHABLE GOAT LEAD — bench_spec pre-registered (the plan's falsifier binds the fixture; if the G2 cell lands ParetoDominated/Tie the rule DEMOTES in the landing commit — the B416 ungoat law). SOURCE, verbatim at the pin (tursodatabase/turso @ 453b59dcc6e3e78c4904c221abbd9579a8b7738b, MIT, tip == pin at the batch T0 2026-12-02, NO two-pin diff owed; decision-content transcription, original fixtures): core/vdbe/execute.rs:229-233 — 'Errors are boxed so an op's whole return value stays small: a LimboError is 40 bytes and would otherwise be copied through memory on every executed instruction. `?` boxes automatically via `From`; explicit `Err` sites box at the point the error is created.' + the type row `pub type InsnResult = Result<InsnFunctionStepResult, Box<LimboError>>`; execute.rs:269-279 verbatim — 'with a pointer payload in this variant and a byte in the others, `InsnResult` went through memory on every call of an opcode function. Fieldless with a word-sized discriminant, the `Result` is returned in two registers.' + `#[repr(u64)]` on `InsnFunctionStepResult` (Done/IO/Row/Step/Interrupt — five fieldless variants) confirmed at the pin; the cold-path boxing pattern rides `#[cold] #[inline(never)] fn unresolved_branch_target(...) -> Box<LimboError>` (execute.rs:237-239). TWO SUB-LAWS, ONE RULE: (a) box the error arm so the hot return stays register-class (the 40-byte-by-value widening); (b) keep the ok enum fieldless (one pointer-payload variant beside byte-sized others widens the ok arm the same way). ⛔ AUTHORING CONDITION 1 (verdict round 1, folded): the ABI scope is stated — '≤ 2 words on SysV x86_64 / AAPCS64', NEVER universal 'register-class'; the G2 cell NAMES its measured ABI (the fleet validator is aarch64-darwin, where usize == u64 and the two-word result returns in x0/x1). ⛔ AUTHORING CONDITION 2 (folded): clippy's `result_large_err` (128-byte default threshold — a 40-byte LimboError never trips it) and `large_enum_variant` are the nearest OUTSIDE neighbours, named both directions: the rule's axis is the PER-CALL cost against the two-register return limit, a threshold an order of magnitude below clippy's default, and clippy's checks lint the DECLARATION once while this law governs the CALL-SITE ABI of a per-call hot path; they compose (a codebase adopting this rule makes `result_large_err`'s default moot on these paths, never the reverse). ADJUDICATION: `repr-u8-enum` (entries_01) owns the SIZE axis (a fieldless enum's 1-byte compactness in storage/structs — the same fieldless advisement at a different consumption site); THIS owns the CALL-PATH ABI axis (the two-register return of a `Result` dispatched millions of times per query) — compose both directions, size vs call-path; `dyn-to-enum` (entries_01) owns the vtable-erasure shape (dispatch through an enum instead of a trait object), not the return-width discipline; `hot_byval_move_memcpy_threshold_bench_spec` (entries_03) owns the by-value ARGUMENT passing threshold, the mirror direction (params, not returns) — compose. The pair's counter-shape is recorded: a C-ABI boundary CANNOT box (the caller owns the layout) — there the fix is a handle/word out-param, disclosed as the rule's known edge. REGIME: interpreter/VM step loops (SQL engines, bytecode VMs, emulator dispatch), state-machine ticks, any fn-pointer table whose per-call `Result` crosses the two-word boundary a million times per unit of work. ANTI-REGIME: cold paths (construction cost dominates, boxing buys nothing); APIs whose error carries the payload CONTRACTUALLY (a parsed diagnostic handed to the caller by value); C-ABI surfaces (the caller owns the layout — box there is a breaking wire change). Falsifier (pre-registered, binding): the fixture's hot-per-call shape MUST reproduce — a step loop over insn-function-shaped calls, the payload-error + pointer-variant arm measured against the boxed-error + fieldless arm, alloc axis steady-state flat (boxing is heap-on-error-only: the hot ok path allocates ZERO — an ok-path allocation in either arm = the harness is broken); any ok-path allocation or a ParetoDominated/Tie cell = the rule dies at landing (the ungoat law). The measured magnitude class: one memory round-trip per executed instruction (the source's own motivation sentence). Fixture: fixtures/b446_perf_fixtures.rs f446_r1a-r1c. Plan 435 / Research 468. Batch 446 (nominal; re-derives at landing HEAD).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(hot_per_call_return_bench_spec()),
        },
        // ── R2: sq-overflow-lane-drains-before-next-submit ──────────────
        PerfRule {
            rule_id: "sq-overflow-lane-drains-before-next-submit".to_string(),
            name: "a hardware submission queue (io_uring SQ, any bounded HW doorbell ring) whose push can fail when FULL parks the entry in an APP-SIDE overflow lane instead of dropping or spinning, DRAINS the overflow lane back into the ring BEFORE the next push (so a parked entry never waits behind fresh work it preceded), and counts in-flight from RING PUSHES ONLY (the parked copies are not in flight until they re-enter the ring) — the urgent arm parks at the FRONT (pre-empts the queue order), the normal arm parks at the BACK".to_string(),
            category: "io".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: the SQ push failure DROPS the entry (work loss
//! under burst) or SPINS on the ring (burning the submit thread
//! while completions drain), and in-flight is counted from the
//! caller's submit attempts — so a dropped entry's completion
//! never arrives and the pending count drifts high forever.

pub struct Ring {
    slots: VecDeque<u32>,
    cap: usize,
    pending_ops: usize,
}

impl Ring {
    pub fn submit(&mut self, entry: u32) -> Result<(), &'static str> {
        if self.slots.len() == self.cap {
            // THE DEFECT: full = the work is LOST; the caller's
            // timeout never fires because the completion never
            // comes — and pending_ops already counted it.
            return Err("ring full");
        }
        self.slots.push_back(entry);
        self.pending_ops += 1;
        Ok(())
    }

    pub fn complete(&mut self, entry: u32) {
        self.slots.retain(|e| *e != entry);
        self.pending_ops = self.pending_ops.saturating_sub(1);
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: push failure PARKS the entry in an overflow lane
// (back = normal order, front = urgent pre-emption), the lane
// drains BEFORE the next push, and pending_ops counts only
// entries that re-entered the ring — a parked entry is not in
// flight until the drain puts it back.
use std::collections::VecDeque;

pub struct Ring {
    slots: VecDeque<u32>,
    cap: usize,
    overflow: VecDeque<u32>,
    pending_ops: usize,
}

impl Ring {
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

    pub fn submit(&mut self, entry: u32) {
        // THE FIX: drain first — a parked entry never waits behind
        // work that arrived after it.
        self.flush_overflow();
        if self.slots.len() == self.cap {
            self.overflow.push_back(entry); // normal arm: back of the lane
        } else {
            self.slots.push_back(entry);
            self.pending_ops += 1; // RING PUSHES ONLY
        }
    }

    /// The urgent arm (a cancel must not queue behind fresh work):
    /// parks at the FRONT.
    pub fn submit_urgent(&mut self, entry: u32) {
        if self.slots.len() == self.cap {
            self.overflow.push_front(entry);
        } else {
            self.slots.push_back(entry);
            self.pending_ops += 1;
        }
    }

    pub fn complete(&mut self, entry: u32) {
        self.slots.retain(|e| *e != entry);
        self.pending_ops = self.pending_ops.saturating_sub(1);
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (io_uring is Linux; the fleet validators run macOS/aarch64-darwin — the B425 annotation class; the win metric is burst-drop behavior a non-Linux validator cannot host, not a latency bar). SOURCE, verbatim at the pin (tursodatabase/turso @ 453b59dcc6e3e78c4904c221abbd9579a8b7738b, MIT, tip == pin at the batch T0): core/io/io_uring.rs:119-137 `SubmissionQueue::submit_entry` — `self.flush_overflow(ring);` BEFORE the push, `sq.push(entry).is_ok()` decides, `if pushed { self.pending_ops += 1 } else { self.overflow.push_back(entry.clone()); }` — the parked copy is NOT counted in flight; the urgent twin `submit_cancel_urgent` (:139-155) parks at the FRONT (`push_front`) on failure while the normal arm parks at the BACK; `flush_overflow` (:104-115) re-pushes front-to-back and stops at the first full ring (`push_front` + `break` — the parked-before-fresh order is preserved, never rewritten). THE LAW, three conjuncts, all load-bearing: (1) park-not-drop-or-spin (a dropped entry's completion never arrives — work loss; a spin burns the submit thread the completions need to drain); (2) drain-BEFORE-next-push (an overflow entry that waited for the ring to empty must not then wait behind entries submitted after it — FIFO across the boundary); (3) count-in-flight-from-ring-pushes-only (a parked copy counted as pending drifts the completion accounting high forever — the caller waits on a completion that will never fire). REGIME: any bounded hardware/doorbell submission ring with a completion-driven drain (io_uring SQ, NIC tx rings, GPU command queues driven app-side), bursty producers over a drained consumer. ANTI-REGIME: unbounded channels (std mpsc never refuses a push — the lane IS the queue); rings with kernel-side overflow (io_uring's provided-buffer groups park IN the kernel — the entries_06 kernel-twin annotation's surface, compose not compete); single-producer in-process queues where the producer can block safely (a blocking push is simpler and correct there). ADJUDICATION: `bounded-batch-buffer-pool` (entries_06) owns the buffer RECYCLE cap (objects returned and reused — a different lane: buffers, not work entries; compose on a producer that pools its entry objects); `bounded-channel-backpressure`-class rules own the PUSH-side block/backpressure decision (this ring cannot block — the thread is the drain pump); `write-vectored-capability-flag` (entries_06) is the same io_uring file's capability axis. The clone in `entry.clone()` is the parked copy's materialization — bounded by the ring capacity, never unbounded growth (the lane's length is capped by the burst the consumer drains). Fixture: fixtures/b446_perf_fixtures.rs f446_r2a-r2b (drop-loses-work + count-drift arms, the drain-before-push order arm). Plan 435 / Research 468. Batch 446.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4: mvcc-group-commit-coordinator-batches-concurrent-committers ──
        PerfRule {
            rule_id: "mvcc-group-commit-coordinator-batches-concurrent-committers".to_string(),
            name: "concurrent committers of one durable log batch through a COORDINATOR instead of serializing on a per-commit lock: each committer enqueues its record and receives a TICKET, then awaits the coordinator's durable-through watermark (past its ticket = the whole batch's sync is done, one fsync amortized across the group); a retry ticket re-checks the watermark BEFORE rebuilding any work (the batch may have covered it while it was parked); exclusive transactions keep the un-batched direct path (the group is the CONCURRENT-writer arm, never the single-writer one)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: every committer takes the log lock, syncs, and
//! releases — N concurrent commits = N serialized fsyncs, the
//! latency adds instead of amortizing.

use std::sync::Mutex;

pub struct Log {
    inner: Mutex<Vec<u64>>,
    durable_through: u64,
}

impl Log {
    /// THE DEFECT: per-commit sync under the lock — the N-writer
    /// latency is N × sync_time, and the sync time is the floor.
    pub fn commit(&self, record: u64, sync: impl FnOnce()) -> u64 {
        let mut inner = self.inner.lock().unwrap();
        inner.push(record);
        let ts = inner.len() as u64;
        sync(); // one fsync PER COMMIT, serialized
        self.durable_through = ts;
        ts
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: committers ENQUEUE + take a ticket; the coordinator
// batches the queue into one group sync and advances the
// durable-through watermark; each committer awaits the watermark
// PAST ITS TICKET — one sync amortized across the group. The
// retry arm re-checks the watermark BEFORE rebuilding work (the
// batch may have covered it while parked). Exclusive writers
// keep the direct path.
use std::sync::Mutex;

pub struct GroupBatch {
    tickets: Vec<(u64, u64)>, // (ticket, record)
    next_ticket: u64,
}

pub struct Log {
    coordinator: Mutex<GroupBatch>,
    durable_through: u64,
    synced_through: std::sync::atomic::AtomicU64,
}

impl Log {
    pub fn commit(&self, record: u64, sync_group: impl FnOnce(&[(u64, u64)])) -> u64 {
        let mut c = self.coordinator.lock().unwrap();
        let ticket = c.next_ticket;
        c.next_ticket += 1;
        c.tickets.push((ticket, record));
        // ONE sync for the whole batch under the coordinator; the
        // watermark advances past every ticket in the group.
        let through = c.tickets.last().unwrap().0;
        if self.synced_through.load(std::sync::atomic::Ordering::Acquire) < through {
            sync_group(&c.tickets);
            self.synced_through.store(through, std::sync::atomic::Ordering::Release);
        }
        self.durable_through = self
            .durable_through
            .max(self.synced_through.load(std::sync::atomic::Ordering::Acquire));
        ticket
    }

    /// The await arm: past-my-ticket = my record is durable; the
    /// retry re-checks BEFORE rebuilding (the group may have
    /// covered this ticket while it was parked).
    pub fn durable_past(&self, ticket: u64) -> bool {
        self.synced_through.load(std::sync::atomic::Ordering::Acquire) >= ticket
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the win metric is a CONTENTION shape — N-writer commit latency amortization under a real storage stack's fsync; a microbench validator hosts neither the durability primitive nor the contention floor honestly — the dial9 metric-class annotation, never the pattern-weak class). SOURCE, verbatim at the pin (tursodatabase/turso @ 453b59dcc6e3e78c4904c221abbd9579a8b7738b, MIT, tip == pin at the batch T0): core/mvcc/database/mod.rs:70-71 `mod group_commit; pub(crate) use group_commit::{CommitCoordinator, GroupBatch, GroupWork};` + mod.rs:2213 `fn step_await_group_commit(...)` — `if self.commit_coordinator.durable_through() >= ticket { self.state = CommitState::EndCommitLogicalLog { end_ts }; return Ok(TransitionResult::Continue); } if self.commit_coordinator.take_retry(ticket) { self.rebuild_log_record(mvcc_store, end_ts)?; ... }` — the watermark re-check BEFORE the rebuild is the load-bearing order (work the group already synced is never rebuilt); mod.rs:3591-3630 the enqueue arm — `if !is_exclusive && self.commit_coordinator.group_commit_enabled() { let ticket = self.commit_coordinator.enqueue(self.tx_id, log_record, self.sync_mode); self.state = CommitState::AwaitGroupCommit { end_ts, ticket }; }` — the EXCLUSIVE transaction keeps the direct un-batched path (the group is the concurrent-writer arm). THE AXIS: cross-THREAD committer BATCHING — entries_08's `deferred-command-flush-hoist-out-of-batch-loop` owns single-writer loop-hoisting (one writer, flush amortized across a loop), entries_101's `group-flush-barrier-latch-skip-synced-segment-barrier` owns redundant-barrier ELIMINATION within one flush group (both directions named: neither owns the multi-writer coordination this rule adds — they compose on a log that does both); group-commit's classical form (PostgreSQL/SQLite WAL) is the provenance family, the Rust spelling with the ticket/watermark state machine is the decision content. REGIME: multi-writer durable logs (MVCC stores, WAL engines, embedded databases with concurrent committers), any commit path whose per-commit sync serializes N writers. ANTI-REGIME: single-writer logs (the direct path IS optimal — the coordinator adds a park for nobody); in-memory logs with no sync primitive to amortize; committers that cannot tolerate a park (the exclusive arm exists for a reason). Falsifier (pre-registered): the ticket order must never rewrite commit visibility (watermark-past-ticket ⇒ durable, in ticket order); a watermark jump past an un-synced ticket = the rule's fixture fails. Fixture: fixtures/b446_perf_fixtures.rs f446_r4a-r4b (watermark-recheck-before-rebuild + exclusive-direct-path arms). Plan 435 / Research 468. Batch 446.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// Bench spec for `hot-per-call-return-stays-register-class`: an
/// interpreter step loop dispatching insn-function-shaped calls through a
/// fn-pointer table — the buggy arm returns the widened `Result` (payload
/// error by value + one pointer-payload ok variant), the fixed arm returns
/// the boxed-error + fieldless `Result`. The hot ok path allocates ZERO in
/// both arms (boxing is heap-on-error-only — the falsifier's alloc gate).
/// Measured ABI: aarch64-darwin (the fleet validator), usize == u64; the
/// ≤ 2-word result class returns in registers there.
#[cfg(feature = "rust_perf_bench")]
fn hot_per_call_return_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![1_000, 10_000, 100_000],
        harness: r#"
pub struct Insn {
    pub op: u8,
    pub a: u16,
}

// ── buggy: the widened return — payload error by value + one
// pointer-payload ok variant beside byte-sized others ──
mod buggy {
    use super::Insn;

    #[derive(Debug)]
    pub enum StepError {
        /// a formatted message + kind word + ids — 40-byte class by value
        Corrupt(String, u32, u64, [u8; 8]),
        Pending(*const Insn),
        Halt,
        Continue,
    }

    pub enum Step {
        /// THE pointer variant that widens the ok arm
        Pending(*const Insn),
        Done,
        Io,
        Row,
    }

    pub type StepFn = fn(&Insn) -> Result<Step, StepError>;

    pub fn step_continue(insn: &Insn) -> Result<Step, StepError> {
        Ok(Step::Pending(insn as *const Insn))
    }
}

// ── fixed: boxed error + fieldless #[repr(u64)] ok enum ──
mod fixed {
    use super::Insn;

    #[derive(Debug)]
    pub enum StepError {
        Corrupt(String, u32, u64, [u8; 8]),
        Halt,
        Continue,
    }

    #[repr(u64)]
    pub enum Step {
        Done,
        Io,
        Row,
        Interrupt,
    }

    pub type StepFn = fn(&Insn) -> Result<Step, Box<StepError>>;

    pub fn step_continue(_insn: &Insn) -> Result<Step, Box<StepError>> {
        // the pending state rides machine state, not the return
        Ok(Step::Io)
    }
}

/// one fn-pointer dispatch table entry per arm, the same loop shape
pub fn make_input(n: usize) -> Vec<Insn> {
    let mut s = 0x9E3779B97F4A7C15u64;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            Insn { op: (s >> 60) as u8, a: (s >> 16) as u16 }
        })
        .collect()
}

pub fn run_buggy(input: &[Insn]) {
    let dispatch: buggy::StepFn = buggy::step_continue;
    let mut taken = 0u64;
    for insn in input {
        // the per-call hot path: every dispatch returns the widened
        // Result through memory (sret) in this arm
        match dispatch(insn) {
            Ok(_) => taken += 1,
            Err(e) => {
                std::hint::black_box(e);
            }
        }
    }
    std::hint::black_box(taken);
}

pub fn run_fixed(input: &[Insn]) {
    let dispatch: fixed::StepFn = fixed::step_continue;
    let mut taken = 0u64;
    for insn in input {
        // the same loop: the Result is two words, returned in registers
        match dispatch(insn) {
            Ok(_) => taken += 1,
            Err(e) => {
                std::hint::black_box(e);
            }
        }
    }
    std::hint::black_box(taken);
}
"#
        .to_string(),
    }
}
