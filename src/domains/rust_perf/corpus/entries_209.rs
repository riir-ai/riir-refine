//! Entries slice — Batch 563 (2026-12-25): the ugoa/monet mining batch
//! (Plan 577 — Research 584 the controlling record, verdict gate session
//! `0b4ef8f9-2d14-4818-b979-f8319a3c2614` r1 REVISE → r2 AGREE; the T1
//! dedup re-verification recorded in the plan at claim HEAD `38a49823`
//! by zed-32b06a68@amo, inherited; re-run clean at this batch's
//! authoring HEAD `7b618b79` — the four zero-owner arms and the two
//! adjacent-axis arms unchanged). Source: github.com/ugoa/monet @
//! `0e2dd7d4678cc07591e4df4b06577a2293e5603b` (MIT per Cargo.toml +
//! README; no LICENSE file at root — the manifest field is the carrier;
//! clone `.raw/monet` KEPT until landing, rm at landing per the .raw
//! law, T8). The web-serving family seed: `rust_perf` io/concurrency/
//! allocation rules beside the sec S1/S2 pair (authored beside this
//! slice), plus 7 count-neutral faces on their OWNERS same landing
//! commit (`entries_152`, `entries_119`, B337, B465, B329, B374, B153
//! hosts).
//! Fixtures: `corpus/fixtures/b563_perf_fixtures.rs` — ORIGINAL
//! syntheses only (never paste source), standalone-compiled AND
//! executed debug AND -O. Quote discipline: every provenance quote
//! below read byte-exact at the pin (body.rs:87, compio.rs:20-24/
//! :33/:236-246, worker.rs:338-341, http2.rs:5-8/:71-87, control.rs,
//! cors.rs, compression.rs, `serve_dir.rs`).

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![
        r1_wrap_of_boxed_trait_elided_by_option_downcast(),
        r2_iouring_coop_taskrun_worker_completions_batched_to_enter(),
        r3_managed_buffer_pool_empty_falls_back_to_private_buffer(),
        r4_event_loop_race_polls_stop_before_work_before_accept(),
        r5a_drain_ladder_broadcast_graceful_then_deadline_forced(),
        r5b_double_signal_escalates_graceful_to_forced(),
        r6a_edge_triggered_failed_listener_retries_at_zero_timeout(),
        r7_connection_local_executor_for_non_send_tasks(),
    ]
}

// ---------------------------------------------------------------------------
// R1 — wrap-of-boxed-trait-elided-by-option-downcast (rust_perf, allocation;
// DEMOTED to suggestion-only at landing — the G2 cell read the pre-registered
// tie-band, the ungoat law same-commit act)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r1_wrap_of_boxed_trait_elided_by_option_downcast() -> PerfRule {
    PerfRule {
        rule_id: "wrap-of-boxed-trait-elided-by-option-downcast".to_string(),
        name: "a newtype over a boxed trait object probes what it is handed BEFORE it boxes: an already-wrapped value is unwrapped and moved (identity, zero allocations), an already-boxed dyn value has its box REUSED (zero allocations), and only a fresh concrete value pays the one allocation — the `Some(k)`/`downcast_mut::<Option<T>>`/`take()` probe decides all three arms on the stack, so the naive always-rebox wrap pays one avoidable Box per wrap on every hot path that re-wraps or hands over an already-boxed payload".to_string(),
        category: "allocation".to_string(),
        buggy_code: r##"// NAIVE: the envelope unconditionally allocates. Both hot re-wrap
// shapes pay a box they never needed: passing an Envelope back through
// absorb re-boxes it (the Pin<Box<dyn Frame>> it already owns is dropped
// and a fresh one allocated around the same payload), and the
// boxed-dyn arm re-boxes too (the caller's box is consumed only to
// allocate another one around it — one dead indirection layer per value).
pub struct Envelope {
    inner: Pin<Box<dyn Frame>>,
}

pub fn absorb(frame: impl Into<Envelope>) -> Envelope {
    frame.into()
}

impl<S: Frame + 'static> From<S> for Envelope {
    fn from(frame: S) -> Self {
        // fires for EVERY S, including S == Envelope itself:
        // no probe, one fresh box each time
        Envelope { inner: Box::pin(frame) }
    }
}

impl From<Pin<Box<dyn Frame>>> for Envelope {
    fn from(frame: Pin<Box<dyn Frame>>) -> Self {
        // the boxed-dyn arm re-boxed: Envelope { inner: Box::pin(frame) }
        Envelope { inner: Box::pin(frame) }
    }
}"##.to_string(),
        fixed_code: r##"// OPT: the wrap ladder probes before it allocates. try_reuse runs
// the type identity test on the STACK (Some(k) moved into the
// downcast slot, taken back out on both arms) — no allocation on any
// probe arm. Concrete types still pay exactly one box (unavoidable —
// that is the wrapper's representation); the two hot re-wrap shapes
// now pay zero.
pub struct Envelope {
    inner: Pin<Box<dyn Frame>>,
}

pub fn absorb(frame: impl Into<Envelope>) -> Envelope {
    frame.into()
}

impl<S: Frame + 'static> From<S> for Envelope {
    fn from(frame: S) -> Self {
        // ALREADY-WRAPPED: S is Envelope itself — unwrap and move the
        // value; its box is kept as-is (identity, 0 allocations)
        if let Ok(env) = try_reuse::<Envelope, _>(frame) {
            return env;
        }
        // ALREADY-BOXED: S is the boxed dyn form — the caller's box
        // IS the representation; reuse it (0 allocations)
        if let Ok(boxed) = try_reuse::<Pin<Box<dyn Frame>>, _>(frame) {
            return Envelope { inner: boxed };
        }
        // CONCRETE: fresh construction pays its one unavoidable box
        Envelope { inner: Box::pin(frame) }
    }
}

/// Stack-only type identity probe: does `K` secretly hold a `T`?
/// The Option move trick — nothing here allocates on either arm.
fn try_reuse<T: 'static, K: 'static>(k: K) -> Result<T, K> {
    let mut k = Some(k);
    if let Some(t) = <dyn std::any::Any>::downcast_mut::<Option<T>>(&mut k) {
        Ok(t.take().unwrap())
    } else {
        Err(k.unwrap())
    }
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content (allocation) — MEASURED at the standalone fixture (the G1 census: the buggy absorb allocates per re-wrap, the fixed ladder allocates ZERO on the already-wrapped and already-boxed arms and exactly one on the concrete arm, the tamper arm re-boxes when the probe is deleted) AND the G2 perf-bench cell (release, 3 rounds, 1M absorb-only ops/round, counting allocator: buggy 1 alloc/op + 8 B/op at 5.4-5.6 ns/op; fixed 0 alloc/op + 0 B/op at 5.2-6.2 ns/op — the counted axes strictly better and stable, the TIME axis a tie). THE PRE-REGISTERED TIE-BAND CLAUSE FIRED (note 584 priced it before authoring): the win is ONE 8-byte malloc per re-wrap — on a per-request body path that is one malloc of a pinned trailer per request, real but small — so R1 DEMOTES to suggestion-only decision content at landing, the ungoat law same-commit act, grade struck, queue line updated (the Batch 136 fallback the plan pre-registers). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT; clone .raw/monet, rm at landing) — monet/src/body.rs:87 the try_downcast body (byte-verified at the pin: `let mut k = Some(k); if let Some(k) = <dyn std::any::Any>::downcast_mut::<Option<T>>(&mut k) { Ok(k.take().unwrap()) } else { Err(k.unwrap()) }`), :28-31 Body::new the two-arm ladder `try_downcast(body).unwrap_or_else(|body| Self(boxed(body)))`, :82-90 boxed the second ladder arm over the boxed-dyn form. UPSTREAM PROVENANCE (note 584): the trick ships in axum's body layer too — a widely-deployed instance; monet's is an independent implementation at the pin; decision content only, never a PR. REGIME: hot wrap paths where values RE-ENTER the wrapper or arrive pre-boxed — per-request HTTP bodies, per-frame codec payloads, per-message envelopes in actor mailboxes, task spawning into a boxed-executor representation. The re-wrap arm is the common live one: layered middleware re-wraps bodies/requests per layer, and each naive layer boundary is one dead malloc. ANTI-REGIMES: cold paths (setup-time wrapping — the probe's branch cost buys nothing); generic monomorphized pipelines where the concrete type is known at compile time and the dyn box never forms (the probe is dead weight over a direct move — if both arms inline to the same move, delete the ladder); single-consumption flows where a value is wrapped exactly once and never re-enters (the concrete arm is the only one that fires — keep the plain constructor, the probe adds a branch per wrap for nothing); when the probe would need a clone-based fallback (the trick is move-only — a probe that copies is worse than re-boxing). THE MECHANISM'S TWO HALVES: (a) the identity test is STACK-ONLY — `Some(k)` is moved into the Option slot, `downcast_mut::<Option<T>>` succeeds only when K IS T exactly (dyn Any's TypeId check), `take()` moves the payload back out; no allocation on either arm, so the ladder's overhead is two branches; (b) the representation reuse — a `Pin<Box<dyn Trait>>` handed in is ALREADY the wrapper's repr, so reusing it is a field assignment, not an allocation; the naive twin consumes the caller's box only to allocate a fresh one around it (a double-box coerced down is one dead indirection layer per value). COMPOSE-CITES (adjudicated, never merge): `mem-take` (the single move primitive this probe composes around — the take() half); `reuse-allocation-clear` (ONE caller-owned scratch across calls — a different lane: caller-owned and-mut, no ownership transfer, no type probe); `vec-reuse-across-lifetime-change` (ONE buffer hoisted across a lifetime barrier — no boxing, no identity test); `bounded-batch-buffer-pool` (pooled recycle with a cap — a pool of boxes, not a wrap-ladder; compose on a serving stack that pools AND wraps). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): `downcast_mut::<Option|try_downcast` → ZERO owners in src/domains/ (unchanged from the plan's 38a49823 recording — this rule is the batch's own landing); the allocation-family greps above → the named kin only, none owns a wrap-ladder or a boxed-repr reuse. FIXTURE: corpus/fixtures/b563_perf_fixtures.rs f563_r1a alloc census (buggy/fixed/tamper arms, counted), f563_r1b identity (all three arms return the same observable payload), the G2 perf-bench cell rides the same file. Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R2 — io_uring-coop-taskrun-worker-completions-batched-to-enter (rust_perf,
// io; suggestion-tier, NotBenchable-by-platform — Linux 5.19+, no Linux
// runner on this fleet)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r2_iouring_coop_taskrun_worker_completions_batched_to_enter() -> PerfRule {
    PerfRule {
        rule_id: "io_uring-coop-taskrun-worker-completions-batched-to-enter".to_string(),
        name: "on a Linux 5.19+ io_uring worker thread, opt the ring into COOP_TASKRUN (+TASKRUN_FLAG) so completion-side kernel task work defers to the worker's next io_uring_enter instead of interrupting the worker per completed operation — each deferred delivery stops costing a kernel-entry switch — and build the plain ring as the explicit fallback, because kernels before 5.19 refuse the flag and the capability-probe-plus-fallback IS the decision, not a config afterthought".to_string(),
        category: "io".to_string(),
        buggy_code: r##"// NAIVE: the ring is built with defaults. On Linux >= 5.19 the
// kernel delivers each completed operation's task work to the worker
// with an inter-processor interrupt — one kernel-entry switch per
// completion, paid on top of the syscall the worker was about to
// make anyway. Under a completion-heavy load (small ops, many per
// second) the interrupt stream is pure overhead the flag removes.
pub fn build_worker_ring() -> Ring {
    let builder = RingBuilder::new(); // no coop flag: default delivery
    Ring::new(builder).expect("ring")
}

// and the naive twin has no fallback arm at all: on a pre-5.19
// kernel the flag-setting call FAILS the whole build instead of
// degrading to the plain ring
pub fn build_worker_ring_strict() -> Ring {
    let builder = RingBuilder::new().coop_taskrun(); // refused < 5.19
    Ring::new(builder).expect("ring") // panic on old kernels
}"##.to_string(),
        fixed_code: r##"// OPT: arm the cooperative delivery AND keep the plain ring as the
// fallback. Two builders, one decision: the flagged build is tried
// first (5.19+ takes it — completions batch to the next enter), the
// unflagged build is the or_else arm (older kernels refuse the flag
// and still get a working ring). The probe is once at startup; the
// steady-state delivery mode is the win.
pub fn build_worker_ring() -> Ring {
    Ring::new(RingBuilder::new().coop_taskrun().taskrun_flag())
        .or_else(|_| Ring::new(RingBuilder::new()))
        .expect("ring")
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-platform (io_uring is Linux; the fleet validators run macOS/aarch64-darwin — the B446/B537 annotation class; the win metric is completion-delivery switch count, a quantity a non-Linux validator cannot host). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — monet/src/runtime/compio.rs:20-24, the worker ring build, verbatim: "Without `coop_taskrun`, the kernel interrupts the worker to finish each completed operation, and each interrupt costs a switch into the kernel. With it, that work waits for the worker's next `io_uring_enter`. Linux before 5.19 refuses the flag, so the default ring is the fallback." The fallback arm is IN the decision (:33 verbatim): `.or_else(|_| compio::runtime::Runtime::new())` — the flagged builder first, the plain runtime when the build refuses. REGIME: io_uring completion-heavy workers on Linux >= 5.19 — small-ops servers (many reads/writes/connects per second per worker) where per-completion IPIs are measurable against the work itself; the deferral batches ALL the cycle's completions into the enter the worker makes anyway. ANTI-REGIMES: kernels < 5.19 (the flag is refused — the fallback arm IS the rule's other half, never a build failure); pre-emptive workloads where the worker sleeps long between enters and latency-of-delivery matters more than switch count (deferred task work waits for the enter — a worker that rarely enters delays its own completions); rings driven in polling mode (SQPOLL — the kernel side submits without the worker, the delivery trade is different); single-op request/response shapes where completions are rare (nothing to batch). COMPOSE-CITES: `write-vectored-capability-flag` (entries_06 — the same capability-flag axis, the probe-then-degrade posture; compose on a Linux io lane); the entries_06 kernel-twin annotation (`bounded-batch-buffer-pool`'s io_uring provided-buffer family — the same file's pool form, different axis: buffer admission vs completion delivery; compose, never merge); entries_118's SQ-overflow law (the submission side of the same ring — this rule is the completion side). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): `coop_taskrun|taskrun|io_uring_enter|buffer_pool` → entries_06.rs:538 + :1334 ONLY (`bounded_batch_buffer_pool` + its bench_spec fn — the adjudicated adjacent axis, batch-transient pooling, no io_uring flag surface; unchanged from the plan's 38a49823 recording) — zero owners of the coop-delivery decision. UPSTREAM: PRESENT at the pin (their landed default-on path) — decision content only, never a PR. FIXTURE: no platform fixture possible (NotBenchable-by-platform); the decision content carries the regime gate in-rule. Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R3 — managed-buffer-pool-empty-falls-back-to-private-buffer (rust_perf, io;
// the T1b adjudicated rule — outcome (a): RULE; suggestion-tier,
// NotBenchable-by-platform — Linux io_uring)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r3_managed_buffer_pool_empty_falls_back_to_private_buffer() -> PerfRule {
    PerfRule {
        rule_id: "managed-buffer-pool-empty-falls-back-to-private-buffer".to_string(),
        name: "a kernel-managed receive buffer pool admits via a typed empty signal — when the pool is exhausted the kernel hands back ENOBUFS (surfaced as ResourceBusy) and the data STAYS IN THE SOCKET, so the correct arm is a fallback that takes a PRIVATE buffer for that one read and keeps the data path alive, never a retry-then-fail: the pool hit is the fast path, the private buffer is the cold path, and the two are one enum with the same read semantics — fallback-not-fail at the buffer plane".to_string(),
        category: "io".to_string(),
        buggy_code: r##"// NAIVE (two symmetric failure shapes):
//
// (a) FAIL-ON-EMPTY: the empty pool propagates as an error. The
// caller's retry re-enters the SAME empty pool (nothing was freed),
// so under burst the connection stalls until a buffer returns —
// data waits in the socket while the pool has capacity to serve
// it privately.
pub async fn recv_strict(socket: &Socket) -> io::Result<Bytes> {
    match socket.read_managed(READ_LEN).await {
        Ok(buf) => Ok(buf),
        Err(e) if e.kind() == io::ErrorKind::ResourceBusy => Err(e), // stall
        Err(e) => Err(e),
    }
}

// (b) SPIN-AND-WAIT: a retry loop over the same empty pool burns the
// worker while other connections' data sits unread — the retry
// cannot succeed until some OTHER task returns a buffer, which it
// cannot do while this worker spins.
pub async fn recv_spin(socket: &Socket) -> io::Result<Bytes> {
    loop {
        match socket.read_managed(READ_LEN).await {
            Ok(buf) => return Ok(buf),
            Err(e) if e.kind() == io::ErrorKind::ResourceBusy => continue, // spin
            Err(e) => return Err(e),
        }
    }
}"##.to_string(),
        fixed_code: r##"// OPT: the empty-pool signal routes to a private-buffer read of the
// same socket — ONE read, the data path never stalls, the pool is
// re-entered on the NEXT receive when buffers have returned. The
// enum keeps both shapes so the caller (the copy-out loop) treats
// them identically.
pub enum Chunk {
    Pool(ManagedBuf),  // the fast path: a pool buffer, returned after use
    Own(Vec<u8>),      // the cold path: a private buffer for this read
}

pub async fn recv(socket: &Socket) -> io::Result<Option<Chunk>> {
    match socket.read_managed(READ_LEN).await {
        Ok(buf) => Ok(buf.filter(|buf| !buf.is_empty()).map(Chunk::Pool)),
        // ENOBUFS, an empty pool, surfaced as ResourceBusy: take a
        // private buffer instead of failing or spinning
        Err(e) if e.kind() == io::ErrorKind::ResourceBusy => {
            let mut buf = Vec::with_capacity(READ_LEN);
            let n = socket.read(&mut buf).await?;
            Ok((n > 0).then_some(Chunk::Own(buf)))
        }
        Err(e) => Err(e),
    }
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-platform (Linux io_uring managed buffers; the fleet validators run macOS — the B446 annotation class). T1B ADJUDICATION (recorded in plan 577 before any corpus edit, outcome (a): RULE): entries_06.rs:536's annotation declares io_uring kernel-provided buffer groups "the third enforcement form … annotation only: the bounded fix-space law stops at the first two" — that scope is the POOL-ENFORCEMENT design space (how a recycle pool is capped). Monet's pattern is NOT a pool-enforcement variant: it is the EMPTY-GROUP FALLBACK behavior — when the kernel-provided group has no free buffer (ENOBUFS/`ResourceBusy` mapped at the compio seam), the worker receives into a PRIVATE buffer and the data path stays alive (fallback-not-fail), with the pool sizing quote riding the same entry. That is an admission-and-fallback DECISION at the buffer plane — the entries_118 SQ-overflow law's cousin (park-not-drop) at the buffer plane — and a bounded fix of its own the annotation does not cover. SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — monet/src/runtime/compio.rs:236-246 receive(), verbatim: "Receives into a buffer from the worker's pool. When the pool is empty, the data stays in the socket, so a retry would fail at once: this read takes a private buffer instead." + the match arm :242-246: "compio reports ENOBUFS, an empty pool, as `ResourceBusy`." → `Err(e) if e.kind() == io::ErrorKind::ResourceBusy` → debug-log + `Vec::with_capacity(READ_LEN)` private read via the plain read arm. The pool sizing rides the same entry (compio.rs:26-29, verbatim: "The buffers that the worker's connections receive into once data arrives: 1 MiB per worker. The ring hands them out in turn, so a small pool stays in the CPU cache." — 128 × 8 KiB READ_LEN). THE DATA-STAYS-IN-SOCKET HALF is what makes retry/spin wrong: an empty managed pool does not consume the readiness — the bytes remain readable, so a retry hits the SAME empty pool (nothing was freed by the retry) and a spin burns the one worker every connection's drain needs. THE ENUM-UNIFYING HALF: Chunk::Pool/Chunk::Own deref identically (compio.rs:163-173) — the copy-out loop downstream is written once against the enum; the cold path's cost is one Vec allocation per read UNDER BURST ONLY, self-healing as pool buffers return. REGIME: kernel-managed/advised buffer pools (io_uring provided buffers, registered recv pools) under bursty admission where pool exhaustion is transient; any API that surfaces pool exhaustion as a typed error with the data unconsumed. ANTI-REGIMES: exhaustion that is NOT transient (a pool sized below steady-state demand — the fix is sizing, the private-buffer arm would mask a misprovisioned pool forever; the sizing quote IS the sizing law: working set in cache, not DRAM); errors where the data is CONSUMED on failure (a real read error — the ResourceBusy match must be exact-kind, a broad match would double-read); pools whose empty signal does not leave the data in place (managed APIs that consume on attempt — there the retry IS the correct arm and this rule does not apply). COMPOSE-CITES: `bounded-batch-buffer-pool` (entries_06 — the pool-enforcement family whose annotation this rule extends with the fallback DECISION; the sizing half composes with its cap law); entries_118's SQ-overflow law (the work-plane cousin: park-not-drop on the submission ring vs fallback-not-fail on the receive pool — both keep the data path alive at a bounded-resource seam, never merged); `write-vectored-capability-flag` (entries_06 — the same compio/io_uring file family, capability axis). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): `ProvideBuffers|buf_group|BUFFER_SELECT|provided-buffer` → entries_06.rs:536 (the annotation decision, expected) + entries_118.rs:273 (the adjudicated CITATION inside the SQ-overflow anti-regime note — compose-not-compete, no overlap of fix-space; unchanged from the plan's 38a49823 recording) — zero owners of the empty-pool fallback decision. UPSTREAM: PRESENT at the pin — decision content only, never a PR. FIXTURE: no platform fixture (NotBenchable-by-platform); the decision content carries the ResourceBusy-exact-kind gate in-rule. Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R4 — event-loop-race-polls-stop-before-work-before-accept (rust_perf,
// concurrency; suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r4_event_loop_race_polls_stop_before_work_before_accept() -> PerfRule {
    PerfRule {
        rule_id: "event-loop-race-polls-stop-before-work-before-accept".to_string(),
        name: "an ordered-futures event multiplex (race/select over a tuple) polls its arms in TUPLE ORDER on every wakeup, so the sharpest event must sit FIRST: shutdown over in-flight work completion over new-work admission — an accept-first or work-first ordering lets the loop admit a new connection (or run another work tick) in the same wakeup where a stop or a finished unit sat already-ready one slot later, delaying the decisive event by a whole admission/tick per wakeup while the naive order looks equally correct".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r##"// NAIVE: the multiplex polls in admission-friendly order. race()
// polls its futures IN TUPLE ORDER on every wakeup: accept is polled
// first, so when a stop signal AND a new connection are both ready
// in the same wakeup, the loop admits the connection FIRST and only
// observes the stop one wakeup later — under a connection storm the
// drain-start is delayed by one admission per wakeup, and each
// admitted connection then needs its own graceful close.
enum Event { Stop, WorkDone, Accept }

async fn next_event_naive(
    stop: impl Future<Output = Event>,
    work: impl Future<Output = Event>,
    accept: impl Future<Output = Event>,
) -> Event {
    // accept first: the wakeup spends itself on admission
    (accept, work, stop).race().await
}"##.to_string(),
        fixed_code: r##"// OPT: shardest-first tuple order — the stop arm is polled first,
// then in-flight work completion, then admission. When stop and
// accept are ready together, the stop WINS the wakeup (the loop
// starts draining before admitting one more); when work-done and
// accept are ready together, the finished unit is reaped before a
// new one is admitted (bounded in-flight under load). Same events,
// same futures — only the tuple order moved.
enum Event { Stop, WorkDone, Accept }

async fn next_event(
    stop: impl Future<Output = Event>,
    work: impl Future<Output = Event>,
    accept: impl Future<Output = Event>,
) -> Event {
    // "race polls in order, so a stop wins, and the work that the
    // worker has goes before a new connection."
    (stop, work, accept).race().await
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-domain (a poll-ordering decision — no metric a fixture can host honestly; the observable is drain latency and admission discipline under simultaneous readiness). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — monet/src/worker.rs:338-341 next_event, the doc comment verbatim: "`race` polls in order, so a stop wins, and the work that the worker has goes before a new connection." + the body verbatim: `(stop, connections, tasks, accept).race().await` — the four-arm worker loop: stop (shutdown/forced/deadline), connections (a connection closed), tasks (a task completed), accept (a new connection). THE MECHANISM: futures-concurrency's race polls the tuple IN ORDER each wakeup and takes the first Ready — poll order IS priority when events coincide; the ordering is a zero-cost decision (same futures, same wakers, one permutation) that decides whether a simultaneous stop+ready wakeup spends itself on admission or on the stop. The WORK-BEFORE-ACCEPT half is load-shedding by reap-order: a finished unit is reaped before a new one is admitted, so the in-flight set is bounded by completions first under load. REGIME: ordered-race/select event loops over heterogeneous control/data/admission events — server worker loops (stop > work > accept), supervisor loops (halt > reap > spawn), batch loops (cancel > drain > ingest). ANTI-REGIMES: single-event loops (nothing to order); fairness-required multiplexes (a priority order STARVES the low arms under sustained high-priority readiness — accept under a stop-storm stays honest here because stop is one-shot, but a persistent high-priority arm would starve admission; if admission must progress under load, the order is wrong for that loop); executors that already order deterministically at a lower layer (a poll queue with its own priority — composing two priority layers double-orders); loops where the arms are truly simultaneous-indifferent (the decision costs a comment, not a permutation — do not cargo-cult the order where no event class can coincide). COMPOSE-CITES: entries_118's SQ-overflow law (the drain-BEFORE-next-push conjunct — the same ordering discipline at a resource boundary: what is already held is resolved before what is new is admitted; adjacent, never merged); entries_81's existential-witness law (the stop-the-scan shape — kinship in decisive-event-first, different surface entirely). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): `polls in order|race priority` → ZERO owners (unchanged from the plan's 38a49823 recording) — this rule is the batch's own landing. UPSTREAM: PRESENT at the pin (their landed four-arm order) — decision content only, never a PR. FIXTURE: corpus/fixtures/b563_perf_fixtures.rs f563_r4 (a deterministic two-ready-wakeup simulation — the admit-first twin admits before draining, the shardest-first twin stops first; count/observable arms, no timing claim). Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R5a — drain-ladder-broadcast-graceful-then-deadline-forced (rust_perf,
// concurrency; suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r5a_drain_ladder_broadcast_graceful_then_deadline_forced() -> PerfRule {
    PerfRule {
        rule_id: "drain-ladder-broadcast-graceful-then-deadline-forced".to_string(),
        name: "a graceful drain is a BROADCAST every in-flight unit observes and a DEADLINE the drainer enforces: the stop signal fans out through a shareable one-shot (cloned per connection) so every unit's own graceful hook fires — finish what is in flight, then close — and the drainer bounds the whole ladder, dropping whatever is left AT the deadline with a loud count, never waiting on a hung unit forever; the naive twins (wait indefinitely for connections to close on their own, or hard-exit losing every in-flight request) are both wrong at opposite ends of the same ladder".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r##"// NAIVE (two twins, both wrong):
//
// (a) INDEFINITE-WAIT: stop accepting, then wait for connections to
// close on their own. A client that holds its connection open (a
// websocket, a hung request, a slow download) pins the worker
// forever — the process cannot exit until every peer is done, and
// peers are not obliged to finish.
async fn run_worker(stop: impl Future, conns: Connections) {
    stop.await;              // stop accepting
    conns.join_all().await;  // no hook, no deadline: one hung peer pins us
}

// (b) HARD-EXIT: on stop, drop everything and exit. Every in-flight
// request is lost — the graceful half of the ladder never runs.
async fn run_worker_hard(stop: impl Future, conns: Connections) {
    stop.await;
    drop(conns); // in-flight requests die mid-response
}"##.to_string(),
        fixed_code: r##"// OPT: the ladder's three conjuncts, all load-bearing:
//
// (1) BROADCAST — the stop signal is a shareable one-shot; every
// connection clones the receiver, so ALL of them observe the drain
// the moment it fires (no per-connection polling of a control
// flag, no missed observer).
// (2) PER-CONNECTION GRACEFUL HOOK — observing the drain asks the
// connection to finish what is in flight and then close; the
// connection keeps serving until its own work is done.
// (3) DEADLINE → FORCED — the drainer bounds the ladder; at the
// deadline whatever is left is dropped LOUDLY with counts. A hung
// peer cannot pin the process past the deadline.
async fn run_worker(stop: Drain, conns: Connections, timeout: Duration) {
    let accept_stop = pin!(stop);
    // accept loop ends on the drain; every live connection already
    // holds a clone of the same receiver
    accept_stop.await;
    conns.drain_with(|conn| conn.graceful_shutdown()).await;
    if timeout_reached(timeout, &conns) {
        warn!(
            "drain timeout passed: dropping {} connection(s) and {} task(s)",
            conns.len(),
            conns.tasks()
        );
        conns.force_drop();
    }
}

/// The per-connection wrapper: run until close; once the drain
/// resolves, ask the connection to finish in flight, then await it.
async fn until_drained<C: Future>(
    conn: C,
    drain: impl Future,
    graceful_shutdown: impl FnOnce(Pin<&mut C>),
) -> C::Output {
    let mut conn = pin!(conn);
    match select(conn.as_mut(), pin!(drain)).await {
        Either::Left((result, _)) => result,
        Either::Right(_) => {
            graceful_shutdown(conn.as_mut());
            conn.await
        }
    }
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-domain (a shutdown-liveness decision; the observable is drain completion vs hang vs lost requests — no honest metric fixture). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — worker.rs:242-244 verbatim the broadcast spine: `let (drain_tx, drain_rx) = oneshot::channel::<()>(); ... let drain = drain_rx.shared();` (futures Shared — one send, every cloned receiver resolves); :297-308 the acceptor-stop broadcast verbatim `"worker {id} is draining {} connection(s) and {} task(s)" ... if let Some(drain_tx) = drain_tx.take() { let _ = drain_tx.send(()); } deadline = Some(Box::pin(runtime::sleep(timeout)));` (the broadcast AND the deadline arm TOGETHER); :453 verbatim the per-connection hook `until_drained(conn, drain, |conn| conn.graceful_shutdown())`; :523-534 until_drained's body (the select + graceful_shutdown + await); :325-329 the deadline's forced-drop warn verbatim: `"The shutdown timeout has passed: dropping {} connection(s) and {} task(s)"`. THE THREE CONJUNCTS ARE INDIVISIBLE: broadcast without hooks = connections observe the drain but nothing tells them to wind down; hooks without deadline = one hung peer pins the worker (the naive twin (a)); deadline without broadcast/hook = the forced drop kills requests the graceful arm would have saved (the naive twin (b) at the deadline). THE SHARED-ONESHOT SHAPE is the cheap broadcast: one channel, N receivers via .shared(), each connection races its service loop against `drain.clone()` (worker.rs:377 verbatim: `let (io, protocol) = match (connect, drain.clone().map(|_| None)).race().await {`) — no global flag polling, no conditional variable, one allocation total. REGIME: any server/connection supervisor draining in-flight units on stop — HTTP workers, DB pools draining checked-out connections, batch runners draining in-flight tasks. ANTI-REGIMES: stateless request handlers (nothing in flight to save — a hard exit at accept-stop is honest); single-connection tools; drains whose deadline is unpriceable (the timeout IS a product decision — set it from the slowest acceptable request, never from the ladder). COMPOSE-CITES: R5b this batch (the CONTROL-PLANE arms — which signal escalation forces the same ladder; this rule is the WORKER-plane ladder it drives); entries_118's SQ-overflow law (the same bounded-drain discipline at a submission ring — resolve what is held before what is new; adjacent, never merged). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): `sticky|has_fired|Shared<oneshot` → unrelated kernel/sec hits only (the plan's recorded arm, unchanged) — zero owners of the broadcast-drain ladder. UPSTREAM: PRESENT at the pin — decision content only, never a PR. FIXTURE: corpus/fixtures/b563_perf_fixtures.rs f563_r5a (a modeled connection set: graceful units finish, a hung unit is dropped AT the deadline with the count logged, in-flight requests that finish before the deadline are saved — count/observable arms). Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R5b — double-signal-escalates-graceful-to-forced (rust_perf, concurrency;
// suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r5b_double_signal_escalates_graceful_to_forced() -> PerfRule {
    PerfRule {
        rule_id: "double-signal-escalates-graceful-to-forced".to_string(),
        name: "the shutdown signal is a LADDER, not a switch: the first signal starts the graceful drain, a SECOND signal while the graceful stop is already in flight escalates to forced (drop everything now — the operator's explicit override), and a signal arriving BEFORE any worker is ready exits the process immediately (130) instead of arming a graceful stop that would wait on an app factory that may never return — every signal maps to exactly one rung, and the naive single-action handler strands the operator at one of the rungs FACE (count-neutral, the save-boundary instance, Batch 623 / Plan 616 / Research 620 — permalloy @ 1f2713804, MIT): 'Waits to be told to end, and ends the server with its conversations saved. A Ctrl-C after that ends it at once: a save cut short leaves the file before it' (main.zig:360-361) — the 1 s insist grace carries a SAVE boundary, not just a deadline; multi-signal dedup ('One end can bring several signals: a terminal window that closes sends SIGHUP from its shell and from the system', os.zig:380-385); the hangup-aware queue + 30 s send patience + dual-clock shutdown 1 s/5 s (http.zig:25-38/272-327) — the ladder's graceful rung doing durable work before the forced rung.".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r##"// NAIVE: every signal does the same graceful thing. The second
// Ctrl-C is a no-op while the drain crawls (a hung peer holds the
// deadline), and the operator has no forced rung at all. Worse: a
// signal that arrives BEFORE the workers are ready arms a graceful
// stop that then waits on an app factory still mid-construction —
// the factory may never return, so the process hangs on a signal
// that meant 'stop NOW'.
fn handle_signal(control: &Control) {
    control.trigger_shutdown(); // every signal: the same rung
    // no escalation, no pre-ready guard
}

// and the pre-ready arm of the naive twin:
fn handle_early_signal(factory: impl Future) {
    // arm graceful shutdown; the factory is still building...
    spawn(async move {
        let app = factory.await; // may hang forever
        app.shutdown_gracefully().await;
    });
}"##.to_string(),
        fixed_code: r##"// OPT: the ladder reads the CURRENT state and picks the rung —
// graceful start, forced escalation, or pre-ready exit. Each signal
// advances exactly one rung; the operator can always reach 'now'.
fn handle_os_signal(ready: &[Control]) {
    if ready.is_empty() {
        // a graceful stop would wait for an app factory that may
        // never return: exit immediately with the conventional code
        std::process::exit(130);
    }
    for control in ready {
        if control.is_shutdown_triggered() {
            // second signal while graceful stop is in flight: force
            warn!("stopping now");
            control.force_shutdown();
        } else {
            // first signal: start the graceful drain
            info!("stopping gracefully; signal again to stop now");
            control.trigger_shutdown();
        }
    }
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-domain (an operator-control decision; the observable is 'the operator can always reach stop-now in one signal' — no metric fixture). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — control.rs:226-243 handle_os_signal, verbatim: `if ready_servers.is_empty() { std::process::exit(130); }` with the doc 'The registered servers whose workers have all started. A signal before then ends the process, as a graceful stop would wait for an app factory that may never return.' + the escalation ladder verbatim: `if control.is_shutdown_triggered() { warn!("stopping now"); control.force_shutdown(); } else { info!("stopping gracefully; signal again to stop now"); control.trigger_shutdown(); }` + force_shutdown verbatim `self.0.shutdown_forced.fire(); self.trigger_shutdown();` (a SECOND fireable state, not a flag flip — the forced signal is its own channel the worker loop races at :294-300, so the escalation is observable by every worker immediately). THE THREE RUNGS are exhaustive over the process's lifecycle: pre-ready (exit 130 — the conventional SIGINT code, honest about 'nothing was serving'), first-signal (graceful — R5a's ladder drives), in-flight-signal (forced — the operator's override; the warn is the audit line). THE PRE-READY RUNG is the non-obvious half: a signal before workers are ready must NOT arm graceful shutdown, because the graceful path waits on a factory future that may be permanently wedged — the process would hang in a state where neither serving nor stopping progresses; exit(130) tells the supervisor the truth. REGIME: any signal-driven process with a graceful-stop capability and a nontrivial startup (servers, trainers, batch runners under supervisors that re-signal on SLA breach). ANTI-REGIMES: processes where graceful is instant (nothing to escalate past); environments without a second-signal convention (a single SIGTERM under systemd — the escalation rung is dead code, keep the ladder anyway for the pre-ready arm); handlers that cannot distinguish pre-ready (the ready-set registry — control.rs ready_servers — IS the enabling structure; without it the pre-ready rung is guesswork). COMPOSE-CITES: R5a this batch (the ladder this control plane drives — one rule owns the worker-side drain, this owns the signal-side escalation; compose, never merge); R4 this batch (the shardest-first event order — the forced signal races ahead of connection events because the tuple orders it so; the control plane and the poll order agree). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): the plan's recorded `sticky|has_fired|Shared<oneshot` arm covers the Shared-oneshot family (unrelated kernel/sec hits, zero owners); `exit(130)|force_shutdown|signal again` vocabulary → zero owners in src/domains/ (this batch's own landing is the first). UPSTREAM: PRESENT at the pin — decision content only, never a PR. FIXTURE: corpus/fixtures/b563_perf_fixtures.rs f563_r5b (the rung table: pre-ready signal exits 130, first signal arms graceful, second signal forces — observable arms). Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R6(a) — edge-triggered-failed-listener-retries-at-zero-timeout (rust_perf,
// io; suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r6a_edge_triggered_failed_listener_retries_at_zero_timeout() -> PerfRule {
    PerfRule {
        rule_id: "edge-triggered-failed-listener-retries-at-zero-timeout".to_string(),
        name: "under EDGE-triggered readiness a listener socket that errored gets NO new readiness event for the connections still queued in its backlog — the failure is a LATCH, not an event — so the accept loop must carry failed listeners on a retry list and re-poll at a ZERO timeout while that list is non-empty; the zero-timeout retry turns the stranded backlog into a busy drain bounded by the accept error ladder (WouldBlock = drained, back to normal polling; Aborted/Reset/Interrupted = transient, keep going; anything else = log, back off 500 ms, re-queue), and the naive no-timeout poll strands every queued connection behind an error that will never re-fire".to_string(),
        category: "io".to_string(),
        buggy_code: r##"// NAIVE: the poll has no retry arm. Accept errors are handled
// in-place (transient ones ignored, WouldBlock breaks), but a
// listener that hit a REAL error is simply... left alone. Under
// EDGE-triggered registration it will not fire again until a NEW
// connection arrives — but the connections ALREADY in its backlog
// never generate a new edge, so they strand: the client sees a
// connect succeed and then time out, while the poll loop waits
// for an event that never comes.
loop {
    poll.poll(&mut events, None)?; // no zero-timeout arm
    for event in &events {
        let listener = &listeners[event.token()];
        loop {
            match listener.accept() {
                Ok(stream) => dispatch(stream),
                Err(e) if e.kind() == WouldBlock => break,
                Err(e) if is_transient(&e) => {} // keep going
                Err(e) => {
                    error!("accept error: {e}");
                    // the listener is dropped from consideration:
                    // its backlog strands forever
                    break;
                }
            }
        }
    }
}"##.to_string(),
        fixed_code: r##"// OPT: failed listeners ride a retry list; the poll's timeout is
// ZERO while that list is non-empty, so the loop re-enters the
// failed listeners IMMEDIATELY instead of waiting for a new edge.
// The error ladder classifies each retry: drained (WouldBlock)
// releases the listener back to event-driven normal; transient
// errors keep going; hard errors back off 500 ms and re-queue —
// bounded busy-drain, never an infinite spin (the WouldBlock arm
// is what ends the burst).
let mut failed: Vec<usize> = Vec::new();
loop {
    // Readiness is edge-triggered, so a listener that failed gets
    // no new event for the connections still in its queue. Retry
    // it at once.
    let timeout = (!failed.is_empty()).then_some(Duration::ZERO);
    poll.poll(&mut events, timeout)?;
    ready.extend(events.iter().map(|e| e.token().0));
    ready.append(&mut failed); // failed listeners re-enter this cycle
    for key in ready.drain(..) {
        loop {
            match listeners[key].accept() {
                Ok(stream) => { if !dispatch(stream) { return Ok(()); } }
                Err(e) if e.kind() == WouldBlock => break, // drained
                Err(e) if is_transient(&e) => {}           // keep going
                Err(e) => {
                    error!("accept error: {e}");
                    sleep(Duration::from_millis(500));
                    failed.push(key); // bounded backoff, re-queued
                    break;
                }
            }
        }
    }
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-domain (a readiness-model decision; the observable is stranded-backlog drain — no latency bar a fixture can host honestly). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — acceptor.rs:236-238, the comment verbatim: "Readiness is edge-triggered, so a listener that failed gets no new event for the connections still in its queue. Retry it at once." + :239 the latch verbatim: `let timeout = (!failed.is_empty()).then_some(Duration::ZERO);` + the error ladder :260-278 (WouldBlock break — the drained arm that ENDS the busy window; ConnectionAborted/ConnectionReset/Interrupted — the transient arm, no re-queue; else log + `thread::sleep(Duration::from_millis(500))` + `failed.push(key)` — the bounded backoff arm). THE LATCH MECHANISM: epoll/mio edge-triggered registration fires once per state TRANSITION; an accept that errors (EMFILE, protocol error on the queued socket) consumed the edge without draining the backlog, and queued connections generate NO new edge — only the zero-timeout re-poll reaches them. THE FOUR-ARM LADDER is what makes the retry safe: WouldBlock means the backlog is finally drained (the listener re-enters normal event-driven service — the busy window closes); the transient trio keeps the loop alive through the errors every accept loop sees; the 500 ms backoff bounds the hard-error arm (a permanently broken listener retries at 2 Hz, never hot-spins). REGIME: edge-triggered accept loops (mio/epoll — the register-with-Interest::READABLE model) hosting multiple listeners where one listener's error must not strand its backlog. ANTI-REGIMES: level-triggered polling (the event re-fires while the condition holds — the latch does not exist, the zero-timeout arm is dead code); single-listener loops (a failure strands nothing else — exit is honest); EMFILE-class exhaustion (the backoff arm applies but the ROOT fix is fd budget — the ladder buys drain, not capacity). COMPOSE-CITES: entries_109's B424 accept-plane taxonomy (the pre-accept/post-accept failure split this ladder's transient arm implements — compose, the taxonomy names the classes, this rule owns the retry posture); entries_55 (WouldBlock as a signal — the same error class as a DECISION input, there a deadline arm, here the drain terminator); R4 this batch (the worker loop's shardest-first order — the accept half of that multiplex is the loop this ladder arms). DEDUP — THE CENSUS, RE-RUN LITERALLY AT AUTHORING HEAD 7b618b79 (the plan's T1 founding-lesson discipline: literal command + counts, never absence-in-visible-output): `git grep -n -i -E 'wouldblock|edge\.triggered|failed accept|accept.*retry' -- src/domains/` → **51 hits across 29 files** (vs the recorded 49/27 at b4bf5a1fc — the delta fully adjudicated): the recorded groups (a)-(g) all re-confirmed (spec-decode acceptance senses, kernel census strings, the Batch-172 WouldBlock-as-LOOP-END family, O_DIRECT alignment retries, the entries_109 request-plane quarantine family incl. sec entries_03:397 and sec entries_04:567, store-cursor partial-acceptance, the misc spec-sense notes); the NET-NEW hits read line-by-line and all UNRELATED — entries_gpu_222:41 (VA-placement guard: the driver 'accepts' a bad buffer and a reallocation 'retry' cap — placement retry, not a listener latch), entries_gpu_224:245 (GPU-preemption recovery 'retry' ladder — command-buffer re-read, not accept), sec entries_02:469 (the Batch-605 tellus handshake face: the dial side 'times out into the retry path' — outbound dial retry, not a listener backlog); one recorded hit left the census (kernel_opt tests.rs:19046 — the b611 rewording moved the census string); **zero owners — the edge-triggered failed-listener latch is unowned and this rule is its landing**. UPSTREAM: PRESENT at the pin — decision content only, never a PR. FIXTURE: corpus/fixtures/b563_perf_fixtures.rs f563_r6 (a modeled readiness registry: a failed listener's stranded backlog drains via the zero-timeout arm, WouldBlock closes the busy window, the hard-error arm backs off at 2 Hz — count/observable arms). Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R7 — connection-local-executor-for-non-send-tasks (rust_perf, concurrency;
// suggestion-tier decision content)
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn r7_connection_local_executor_for_non_send_tasks() -> PerfRule {
    PerfRule {
        rule_id: "connection-local-executor-for-non-send-tasks".to_string(),
        name: "per-connection tasks that borrow thread-local state (non-Send futures over Rc/RefCell router, state, caches) run on a CONNECTION-LOCAL executor — collected by the connection, polled alongside it, idle detection by in-flight task count — never on the runtime's spawner, which would demand Send + 'static and force an Arc<Mutex> rewrite of every borrowed structure; a Weak spawner handle lets NESTED spawns (a request starting a WebSocket) join the same lane without keeping the connection alive".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r##"// NAIVE: hand the connection's tasks to the runtime's spawner.
// The tasks borrow the worker's router and state (&T, Rc, RefCell)
// — none of it Send. The spawner demands Send + 'static, so the
// naive fix cascade is: clone the router into the task (deep copy
// per request), wrap every shared structure in Arc<Mutex<>> (a lock
// per access on the hot path, contention where there was none), or
// leak the borrows into 'static via mem::forget tricks. Each 'fix'
// buys Send by paying real per-access costs the thread-local
// design never had.
fn handle(req: Request, state: &State) -> Response {
    let state2 = state.clone(); // deep copy: the Send tax
    spawn(async move {
        process(req, &state2).await // Arc<Mutex> inside: lock per access
    });
    Response::accepted()
}"##.to_string(),
        fixed_code: r##"// OPT: the connection IS the executor. Tasks collect into a
// per-connection slot; the connection's poll loop drains the slot
// alongside its own future — same thread, same borrows, zero Send
// bounds. A Weak handle lets a task spawn SUB-tasks (a request
// opening a WebSocket) onto the same lane without pinning the
// connection's lifetime; idle detection reads the in-flight count.
pub struct Tasks<'a>(Rc<RefCell<Spawned<'a>>>);

struct Spawned<'a> {
    new: Vec<LocalBoxFuture<'a, ()>>, // tasks spawned since last drain
    waker: Option<Waker>,             // wakes the drain to pick up new
    idle_since: Option<Instant>,      // since when no task was running
}

impl<'a> Tasks<'a> {
    pub fn spawn(&self, task: impl Future<Output = ()> + 'a) {
        self.0.borrow_mut().new.push(Box::pin(task));
        if let Some(waker) = self.0.borrow_mut().waker.take() {
            waker.wake(); // the connection re-polls and picks it up
        }
    }

    /// The Weak handle: nested spawns without owning the lane.
    pub fn spawner(&self) -> Spawner<'a> {
        Spawner(Rc::downgrade(&self.0))
    }
}"##.to_string(),
        context_notes: Some(
            r#"GRADE: suggestion-tier decision content, NotBenchable-by-domain (an architecture decision; the observable is 'no Send tax on the hot path' — the naive twin's deep-copy/lock-per-access costs are real but shape-dependent, so no universal metric). SOURCE: ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT) — http2.rs:5-8 the module doc verbatim: "monet's handlers aren't `Send` and borrow the worker's router and state, so they can't go to a runtime's spawner. The connection runs them itself instead: [`Tasks`] collects them, and [`Tasks::run`] polls them together with the connection." — plus :9-10 the idle half verbatim: "Each request in flight is a task, so the tasks also tell when a connection is idle, which [`Tasks::idle_for`] waits for." The mechanism, byte-verified at the pin: :71-87 the `Spawner(Rc<Weak<...>>)` verbatim `if let Some(spawned) = self.0.upgrade() { hyper::rt::Executor::execute(&Tasks(spawned), task); }` (nested spawns WITHOUT owning the lane — a request that starts a WebSocket hands its sub-future to the same connection-local slot); :92-124 Tasks::run (the poll_fn drain: extend the running group from the new slot, poll the connection, poll the group to completion, set idle_since only when both are quiet — the spawn-while-running arm re-loops, 'A task may have spawned another one while it ran, which needs a first poll.'); :110-112 the idle bookkeeping verbatim `(true, None) => spawned.idle_since = Some(Instant::now()), (false, Some(_)) => spawned.idle_since = None`; :132-142 idle_for (the re-arm loop: a request that comes and goes mid-wait starts the time anew). THE TWO TAXES THE DESIGN AVOIDS: (a) the Send tax — task-per-runtime-spawner demands Send + 'static, which on borrowed state forces either a deep clone per request or an Arc<Mutex> per shared structure (a lock per access where the thread-local design had an uncontended borrow); (b) the lifetime tax — 'static bounds would force owned state per task; the connection-local slot borrows for 'a (the connection's lifetime) with zero copying. THE WEAK HALF is the subtle one: a strong handle would pin the connection alive as long as any nested spawn exists (a WebSocket task outliving its request would leak the whole lane); the Weak upgrade fails gracefully when the connection is gone — the nested spawn lands nowhere, which is the correct semantics (its lane is dead). REGIME: thread-per-core / current-thread-runtime servers whose request tasks borrow worker-local state (Rc/RefCell routers, per-worker caches, arena allocators); connection-scoped task groups with nested spawn needs (HTTP/2 request tasks, WebSocket upgrades, SSE streams). ANTI-REGIMES: multi-threaded runtimes where tasks genuinely migrate (the borrow is impossible — the Send rewrite is the correct design there, this rule is the wrong tool); tasks that must outlive their connection (offloading to a global queue is the honest shape — do not fake it with a Weak handle that silently drops); single-request connections (the executor machinery outweighs one inline await). COMPOSE-CITES: R2 this batch (the same runtime family — compio's current-thread block_on is what makes the LocalBoxFuture borrows legal; the executor rides that posture); R5a this batch (the drain ladder races this executor's idle_for — 'a draining worker waits for the requests in flight' is the same until_drained shape); entries_118 (the per-connection bounded-slot discipline — adjacent, never merged). DEDUP (re-run at authoring HEAD 7b618b79, literal git grep): `rt::Executor|FutureGroup|non-Send` → ZERO owners (unchanged from the plan's 38a49823 recording) — this rule is the batch's own landing. UPSTREAM: PRESENT at the pin — decision content only, never a PR. FIXTURE: corpus/fixtures/b563_perf_fixtures.rs f563_r7 (a modeled slot: spawn-while-running re-poll, idle_since arming/disarming, the Weak upgrade failing after lane drop — count/observable arms). Batch 563 / Plan 577 / Research 584."#.to_string(),
        ),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
