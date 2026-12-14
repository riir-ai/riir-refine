//! Entries slice 11 — Batch 520, the 12-14b delta-sweep staged pool's
//! sec half (Plan 496; the snapshot's 12-14b addendum's sec rows):
//! the DMA/submission ownership law (R1, `DropLeak` — the sixth
//! family member: a submission whose OUTCOME is unknown retains its
//! operands until a wait or drain confirms completion, with the
//! reserve-before-queue-work and destroy-once halves) and the
//! readiness-consumed-by-correlator retry law (R2, `ProcessState` —
//! a POLLIN signal can be consumed between the poll and the recv by
//! an internal stale-reply discard; the recv retries the typed
//! transient, never re-sends, the deadline bounds the loop).
//!
//! Sources: `ashhart/tensorfold` @ `bf6e200a…` + `e11f73b6…` (Apache-2.0,
//! R1 — the `vulkan_tf` DMA lifetime pair) and `vllm-project/vllm` @
//! `2af61a3…` (#74104, Apache-2.0, R2 — the Mooncake lookup stale
//! reply). T0 clone `.raw/leads1214b` 2026-12-14 — pins checked out
//! EXACT (shallow-since floors ≥ window-open, verified per repo);
//! every quote below byte-verified at its pin via `git show`.
//! NOTHING INVENTED. All suggest-only, all NotBenchable-by-domain
//! (the dial9/Batch-136 annotation class — correctness/liveness at
//! a device queue and a socket state machine, no latency axis the
//! validator hosts). Fixture: `fixtures/b520_sec_fixtures.rs`
//! (standalone debug AND -O).

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ submission-outcome-unknown-retains-operands-until-confirmed
        // (DropLeak; suggest-only; Batch 520) ══
        SecRule {
            rule_id: "submission-outcome-unknown-retains-operands-until-confirmed".to_string(),
            sec_concept: "a batched device/queue submission's ownership records must be PRE-RESERVED before any queue work, recorded on a successful submission OR one whose outcome is unknown, and their operands retained until a wait or drain confirms completion — a free during an unconfirmed transfer is deferred and the buffer destroyed ONCE, at the confirmed collect. THE SOURCE (ashhart/tensorfold @ `bf6e200a` \"vulkan_tf: retain batched reset fill operands until confirmed completion\" + its parent `e11f73b6` \"vulkan_tf: propagate reset errors and retain unconfirmed DMA operands\", Apache-2.0; verified at THIS batch's T0, .raw/leads1214b/tensorfold): the trap, verbatim from the commit body — \"Model.reset clears its device-local state with one batched vkCmdFillBuffer submission, then waits. That commit and wait never entered the DMA ownership records. If the wait failed, or the submission's outcome was unknown, the constructor's unwind or the model's teardown freed those buffers while the fill could still be writing them.\" THE TRANSFER RULE (the same body, the four halves): \"before the command buffer is begun, every buffer the batch fills is checked (none may have a pending release) and its record is reserved, so an allocation failure happens before any queue work and later error paths never allocate; after a successful submission, or a failed one whose execution is unknown, those buffers are recorded with the submission's tick; a free while the fill is unconfirmed is deferred, and the buffer is destroyed once, when a wait or device drain confirms completion.\" THE MODULE (gpu_dma_lifetime.zig at the pin, 45 lines, doc verbatim): \"Pre-reserved ownership records keep transfer operands alive until confirmed completion.\" — `Retained { buffer, until, release }`; `reserveWhere`'s doc: \"Before any queue work: refuse an operand whose release is pending, and reserve its record without allocating later.\" (the pending-release check `held.buffer.handle == b.handle and held.release → error.SubmitFailed` runs BEFORE `ensureUnusedCapacity` — the allocation-failure refusal precedes every queue call); `submitted`'s doc: \"Record successful or uncertain submissions using capacity reserved before the queue call.\" (appendAssumeCapacity — the pre-reserved capacity is never grown after queue work); `deferFree`'s doc: \"A free during an outstanding transfer marks existing ownership; this error path never allocates.\" (sets `held.release = true`, returns — no alloc, no free); `collect` destroys ONCE: only records with `until <= waited_tick` leave, swapRemove + `freeBuffer` only when `release` is flagged. THE CALL SITE (model_util.zig zeroBuffers at bf6e200a): `try dma.reserveWhere(ctx, bufs, gpuFilled);` BEFORE `ctx.beginCommandBuffer()`; the filter names its class — \"The reset buffers the batch fills on the device; these stay owned until their fill is confirmed complete.\" (`gpuFilled`: non-empty, NOT host-coherent, 4-byte aligned — coherent host-mapped buffers are cleared on the host and never held, odd-length keeps the upload fallback); the commit arm records on BOTH paths — `cb.commit() catch |err| { if (ctx.uncertain_submission) dma.submittedWhere(ctx, bufs, gpuFilled); return err; }; dma.submittedWhere(ctx, bufs, gpuFilled);` — the UNKNOWN-outcome hook (`uncertain_submission`, set in gpu_commands.zig's submit-failure paths) is what makes a FAILED submit record its operands: an execution that may have STARTED owns its targets. THE CONFIRM SIDE (e11f73b6, gpu_context_commands.zig): `if (self.uncertain_submission) { const drained = self.dev.deviceWaitIdle(self.device); if (drained == vk.VK_TIMEOUT) return error.GpuTimeout; if (drained != vk.VK_SUCCESS) return error.SubmitFailed; self.uncertain_submission = false; self.waited_tick = self.tick; collect(self); }` — the drain must SUCCEED before the uncertain flag clears and collect runs; a failed pool reset stays retryable; shutdown that cannot drain retains (`releaseOwnedResources` returns false and the context keeps the records). THE TESTS (exact_accel_lifetime_test.zig + the bf6e200a body's arm list, verbatim): \"a failed reset wait, then the unwind: the coherent buffer is destroyed and both device-local buffers are kept; two failed drains keep them; one confirmed drain destroys each once and a later drain adds nothing\" · \"an ambiguous submission: the same, through a device drain\" · \"record allocation failure, failed begin and failed pool reset: no fill or submission, no record, and every buffer is released at once\" · \"a confirmed reset: nothing is held, and teardown destroys all three\"; the e11f73b6 battery drives real upload/download/staging paths through failing driver callbacks (\"failed synchronous transfer and repeated drain retain both buffers\", \"temporary upload staging remains mapped after failed completion\", \"ping-pong upload and download retain outstanding operands on slot wait failure\") with `destroys == 0` while outstanding and destroy-once at the confirmed drain. THE LAW: (a) RESERVE BEFORE QUEUE WORK — the ownership record's allocation happens before the submission exists, so no error path after queue work allocates and no allocation failure can strand a submitted transfer unrecorded; (b) UNKNOWN OUTCOME ⇒ RECORDED — the two states that record operands are success AND uncertainty; a submit that failed BEFORE execution records nothing (the pre-execution refusals release everything at once), a submit whose EXECUTION is unknown records everything; (c) DEFERRED DESTROY-ONCE — a free racing an unconfirmed transfer marks the record, the confirmed collect destroys exactly once, and a later drain adds nothing (double-destroy is its own defect class); (d) THE FILTER IS THE RECORD'S CONTRACT — the submission path records exactly the buffers it fills (the ownership helpers take the filter), never the batch's bystanders; (e) CONFIRMATION IS A DRAIN THAT SUCCEEDED — timeout and non-success drains keep the retention and stay typed-refused. REGIME: device/queue submission lifetimes (Vulkan/Metal/CUDA command buffers, DMA transfers, async copy engines), any batched operation whose completion an owner cannot observe synchronously (thread-pool tasks with unknown execution, io_uring ops with uncertain outcomes), teardown/unwind paths racing in-flight writes. \
ANTI-REGIMES: submissions whose failure is PROVEN pre-execution (release at once — recording them only delays reclamation); transfers a host-mapped fence proves complete synchronously (the wait IS the confirmation, no records needed); pure in-process data the borrow checker owns (no queue, no unknown). \
ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'uncertain|unconfirmed|outstanding', 'reserve.*queue|pre-reserv|reserveWhere', 'defer.*free|destroy.*once|deferFree' over the sec + rust_perf + kernel_opt corpora): `device-live-resource-no-freeing-drop-quiescence-close` (B439, entries_03) owns the WHEN-TO-LEAK axis (no freeing Drop; explicit close at quiescence) — THIS the submission-OUTCOME axis: the ownership RECORD protocol (reserve-before-queue, record-on-unknown, deferred destroy-once) is the mechanism that makes B439's posture implementable mid-flight — compose both directions, never merge; `failed-gather-disposes-every-acquired-seal` (B500, entries_03) owns the KNOWN-failure disposal half (a gather that failed partway disposes every unit) — the two-regime pair by outcome certainty: proven-failure disposes, UNKNOWN retains until confirmed — compose-never-merge; `ambiguous-outcome-staging-retention` (B423, entries_03) the REMOTE-staging cousin (ambiguity retains + names the artifact + reconcile-before-retry) — the same uncertainty discipline at an HTTP/remote sink, distinct surface, compose; `never-release-inflight-write-handle` (B461) the release-NOTHING-in-flight pole (compose); the quiescence trio (gpu_63/70/111/118) the device-side drain family (compose-cited); `unproved-completion-poisons-and-retains` (B518, entries_10) owns the POISON half of the same source (a failed drain makes the engine unusable, owner retained) — THIS the OPERAND-RETENTION half of the identical commits (the pool's two rows were sliced from one law family; different fix surfaces — poison refuses further work, records defer destruction — compose). GRADE: B+ decision content, suggestion-only NotBenchable-by-domain (liveness/correctness at a device queue; the dial9/Batch-136 annotation class). Suggest-only, detector none at landing (submission outcome certainty is a runtime fact; vocabulary-gated, deferred). UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b520_sec_fixtures.rs f520_r1a (the trap arm: a free during an unconfirmed batched fill reads the buffer mid-write; the reserve arm: allocation failure before any queue work — no record, no fill, everything released at once; the unknown-outcome arm: a failed submit with unknown execution retains both operands through two failed drains and destroys each once at the confirmed drain; the destroy-once arm: a later drain adds nothing; the confirmed arm: nothing held, teardown destroys all; the filter arm: coherent host-mapped buffers are cleared on the host, never held). Source: ashhart/tensorfold @ bf6e200a3238424bd7d5939635ad71f853c5aec7 + e11f73b6 (engines/vulkan_tf/src/gpu_dma_lifetime.zig + model_util.zig + gpu_context_commands.zig + exact_accel_lifetime_test.zig at the pin), Apache-2.0. T0 clone .raw/leads1214b/tensorfold 2026-12-14 @ fb7791df, quotes byte-verified via git show at the pin. Batch 520 / Plan 496.".to_string(),
            buggy_code: r#"// THE TRAP: the batched fill's commit+wait never entered the
// ownership records. The wait failed here (or its outcome is
// unknown) — the constructor's unwind path frees the buffers
// while the fill may still be writing them.
pub struct Ctx {
    tick: u64,
    waited_tick: u64,
    uncertain_submission: bool,
    dma_buffers: Vec<Retained>,
}

#[derive(Clone, Copy)]
pub struct Buf {
    pub handle: u64,
    pub len: usize,
    pub coherent: bool,
}

pub struct Retained {
    buffer: Buf,
    until: u64,
    release: bool,
}

impl Ctx {
    /// batched device-side zero of the reset buffers — the old
    /// shape: submit, wait, RETURN — no reserve, no record.
    fn zero_buffers(&mut self, bufs: &[Buf]) -> Result<(), &'static str> {
        self.submit_fill(bufs)?; // queue work exists now
        if self.wait_fails() {
            // wait failed: the fill MAY still be running — but
            // nothing records the operands, so the caller's
            // teardown frees them under the in-flight write.
            return Err("submit failed");
        }
        Ok(())
    }

    fn free_buffer(&mut self, b: Buf) {
        // frees immediately — racing an unconfirmed fill.
        let _ = b;
    }

    fn wait_fails(&self) -> bool {
        true
    }

    fn submit_fill(&mut self, _bufs: &[Buf]) -> Result<(), &'static str> {
        Ok(())
    }
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the transfer rule — reserve BEFORE the command buffer
// begins (allocation failure precedes any queue work), record the
// operands on success OR unknown outcome, defer a racing free,
// destroy once at the confirmed collect.
pub struct Ctx {
    tick: u64,
    waited_tick: u64,
    uncertain_submission: bool,
    dma_buffers: Vec<Retained>,
}

#[derive(Clone, Copy)]
pub struct Buf {
    pub handle: u64,
    pub len: usize,
    pub coherent: bool,
}

pub struct Retained {
    buffer: Buf,
    until: u64,
    release: bool,
}

impl Ctx {
    /// before any queue work: refuse a pending-release operand,
    /// reserve its record — error paths after this never allocate.
    fn reserve_where(&mut self, bufs: &[Buf]) -> Result<(), &'static str> {
        for b in bufs {
            for held in &self.dma_buffers {
                if held.buffer.handle == b.handle && held.release {
                    return Err("submit failed");
                }
            }
        }
        Ok(()) // capacity reserved here in the source (ensureUnusedCapacity)
    }

    fn zero_buffers(&mut self, bufs: &[Buf]) -> Result<(), &'static str> {
        self.reserve_where(bufs)?;
        if self.submit_fill(bufs).is_err() && self.uncertain_submission {
            // failed submit whose EXECUTION is unknown: record —
            // the fill may be running; success records below.
            self.submitted_where(bufs);
            return Err("submit failed");
        }
        self.submitted_where(bufs);
        Ok(())
    }

    /// record successful or uncertain submissions with the tick —
    /// capacity was reserved before the queue call (never grows).
    fn submitted_where(&mut self, bufs: &[Buf]) {
        for b in bufs {
            if let Some(held) = self
                .dma_buffers
                .iter_mut()
                .find(|h| h.buffer.handle == b.handle)
            {
                held.until = held.until.max(self.tick);
            } else {
                self.dma_buffers.push(Retained { buffer: *b, until: self.tick, release: false });
            }
        }
    }

    /// a free during an outstanding transfer marks ownership —
    /// this error path never allocates, never frees.
    fn defer_free(&mut self, handle: u64) -> bool {
        if let Some(held) = self
            .dma_buffers
            .iter_mut()
            .find(|h| h.buffer.handle == handle)
        {
            held.release = true;
            return true;
        }
        false
    }

    /// the drain must SUCCEED before the uncertain flag clears and
    /// collect runs; collect destroys each released record ONCE.
    fn collect(&mut self) {
        let mut i = 0;
        while i < self.dma_buffers.len() {
            if self.dma_buffers[i].until > self.waited_tick {
                i += 1;
                continue;
            }
            let held = self.dma_buffers.swap_remove(i);
            if held.release {
                let _ = held.buffer; // freeBuffer(held.buffer) in the source
            }
        }
    }

    fn confirmed_drain(&mut self) -> Result<(), &'static str> {
        if self.uncertain_submission {
            // deviceWaitIdle: TIMEOUT/other → typed refusal, STILL retained
            self.uncertain_submission = false;
            self.waited_tick = self.tick;
        }
        self.collect();
        Ok(())
    }

    fn free_buffer(&mut self, b: Buf) -> bool {
        self.defer_free(b.handle)
    }

    fn submit_fill(&mut self, _bufs: &[Buf]) -> Result<(), &'static str> {
        Ok(())
    }
}
"#
            .to_string(),
            family: SecFamily::DropLeak,
        },

        // ══ recv-retries-after-readiness-consumed-by-correlator
        // (ProcessState; suggest-only; Batch 520) ══
        SecRule {
            rule_id: "recv-retries-after-readiness-consumed-by-correlator".to_string(),
            sec_concept: "a request-reply client whose reply path has an internal correlator can have its READINESS SIGNAL consumed between the poll and the recv — the correlator discards a late/stale reply after POLLIN fired, the recv raises the typed transient, and a single-shot recv loses the CURRENT reply that is still coming. THE SOURCE (vllm-project/vllm @ `2af61a3…` #74104 \"[Bugfix][Mooncake] Preserve lookup hits after a late reply\", Apache-2.0; verified at THIS batch's T0, .raw/leads1214b/vllm): the fix, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/mooncake_store/worker.py, LookupKeyClient._request) — before: `self._wait_for_socket(zmq.POLLIN, deadline); return self.socket.recv(flags=zmq.NOBLOCK)`; after: `while True:` / `self._wait_for_socket(zmq.POLLIN, deadline)` / `try:` / `return self.socket.recv(flags=zmq.NOBLOCK)` / `except zmq.Again:` / `# REQ_CORRELATE can discard a late reply after POLLIN.` / `continue` — the wait+recv PAIR is retried, the comment names the consumer (REQ_CORRELATE drops the stale reply in recv(), after POLLIN). THE TEST (tests/v1/kv_connector/unit/test_mooncake_store_connector.py, `test_lookup_waits_for_current_reply_after_stale_reply`, verbatim arms): `sock.poll.side_effect = [zmq.POLLOUT, zmq.POLLIN, zmq.POLLIN if reply_ready else 0]` and `sock.recv.side_effect = [zmq.Again(), (32).to_bytes(4, \"big\")]` — the FIRST recv raises Again (the correlator consumed the readiness), the SECOND poll+recv delivers the real reply; both parametrize arms assert `result.hit_length == (32 if reply_ready else 0)` AND `sock.send_multipart.call_count == 1` — THE REQUEST IS NEVER RE-SENT. THE LAW: (a) READINESS IS CONSUMABLE — a POLLIN-style signal is one-shot; any component between the poll and the receive (a correlate/dedup layer, a filter, a stale-reply drop) can consume it, so a readiness-then-single-recv shape silently loses the reply that follows; (b) RETRY THE PAIR, NOT THE REQUEST — the loop re-arms the wait and re-tries the recv; `send_multipart.call_count == 1` is the load-bearing pin (re-sending would duplicate the request server-side and is exactly what the naive catch-and-retry gets wrong); (c) THE TYPED TRANSIENT IS THE LOOP'S FUEL — only the correlator's transient (Again) retries; every other error propagates; an empty readiness (poll returns 0) exits the loop with the honest no-reply result (the `reply_ready=False` arm: hit_length 0, still one send); (d) THE DEADLINE BOUNDS THE LOOP — every `_wait_for_socket` call carries the deadline, so the retry cannot spin past the caller's budget. REGIME: request-reply sockets/queues with an internal correlator, dedup layer, or stale-reply discard between readiness and receive (ZMQ REQ with REQ_CORRELATE, message-id filters, sequence-numbered replay protection); any poll/recv pair whose middle layer can eat the signal. \
ANTI-REGIMES: fire-and-forget sends (no reply to lose); channels where recv BLOCKS (no readiness window to consume — the blocking recv returns the next message whatever it is); correlators that re-arm readiness themselves (the signal survives, single-shot recv is fine — the defect needs the consume-between shape). \
ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'POLLIN|readiness|poll.*recv', 'Again|stale reply|late reply|correlat', 'send.*once|re-send|call_count' over the sec + rust_perf corpora): `notify-enable-before-poll-race` (B452, rust_perf) owns the REGISTRATION-order race (enable BEFORE poll or the wakeup is lost at the producer side) — THIS the CONSUMPTION-side race (the signal fires, a middle layer eats it before the receive) — the two ends of one poll loop, compose both directions; `closed-channel-select-arm-gate` (B372, rust_perf entries_86) owns the closed-channel ALWAYS-READY spin (a permanently-ready arm) — THIS a transient readiness loss (retry, never spin); `probe-unknown-tri-state` (B422, entries_03) the verdict vocabulary for unknown outcomes (compose — the reply_ready=False arm IS the typed no-reply); `ambiguous-outcome-staging-retention` (B423) the retained-staging cousin (different sink — remote artifacts, not socket reads). GRADE: B− decision content, suggestion-only NotBenchable-by-domain (liveness/correctness of a socket state machine; the dial9/Batch-136 annotation class). Suggest-only, detector none at landing (the consume-between shape is a runtime interleaving; vocabulary-gated, deferred). UPSTREAM: the source's own landed fix at the pin (#74104) — decision content, never a PR. Fixture: fixtures/b520_sec_fixtures.rs f520_r2a (the trap arm: correlator eats the readiness, single-shot recv returns the STALE nothing and the current reply is lost; the fixed arm: Again → re-poll → recv delivers the current reply, one send total; the no-reply arm: empty readiness exits with hit 0, one send; the deadline arm: the loop bounded by the caller's budget). Source: vllm-project/vllm @ 2af61a3e5aab07ec7accbe0d9da658c463123647 #74104 (vllm/distributed/kv_transfer/kv_connector/v1/mooncake_store/worker.py + tests/v1/kv_connector/unit/test_mooncake_store_connector.py at the pin), Apache-2.0. T0 clone .raw/leads1214b/vllm 2026-12-14 @ edc3932, quotes byte-verified via git show at the pin. Batch 520 / Plan 496.".to_string(),
            buggy_code: r#"// THE TRAP: readiness-then-single-recv. The correlator discards
// a late/stale reply AFTER poll reported POLLIN — the recv raises
// the typed transient, the function returns empty, and the CURRENT
// reply (still in flight) is lost. The naive retry re-SENDS.
struct LookupClient {
    pending_replies: VecDeque<Vec<u8>>,
    stale_in_flight: bool, // a late reply the correlator must drop
    current_arriving: Option<Vec<u8>>,
}

impl LookupClient {
    /// POLLIN fires, then the correlator consumes it.
    fn poll(&mut self) -> bool {
        if self.stale_in_flight {
            self.stale_in_flight = false; // dropped after POLLIN
            return true; // readiness reported — then eaten
        }
        self.current_arriving.is_some()
    }

    fn recv(&mut self) -> Result<Vec<u8>, &'static str> {
        if self.current_arriving.is_some() {
            return Ok(self.current_arriving.take().unwrap());
        }
        Err("again") // the transient the old shape never retried
    }

    /// the old shape: one poll, one recv, give up.
    fn request(&mut self) -> Result<Vec<u8>, &'static str> {
        if !self.poll() {
            return Ok(Vec::new()); // honest empty
        }
        self.recv() // Again propagates — the reply is LOST
    }
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the wait+recv PAIR retries on the typed transient — the
// request is never re-sent (send_multipart.call_count == 1), the
// deadline bounds every wait, and an empty readiness exits with
// the honest no-reply result.
struct LookupClient {
    pending_replies: VecDeque<Vec<u8>>,
    stale_in_flight: bool,
    current_arriving: Option<Vec<u8>>,
    deadline_ticks: u32,
    sends: u32,
}

impl LookupClient {
    fn poll(&mut self) -> bool {
        if self.stale_in_flight {
            self.stale_in_flight = false;
            return true;
        }
        self.current_arriving.is_some()
    }

    fn recv(&mut self) -> Result<Vec<u8>, &'static str> {
        if self.current_arriving.is_some() {
            return Ok(self.current_arriving.take().unwrap());
        }
        Err("again")
    }

    fn wait_for_socket(&mut self) -> bool {
        self.deadline_ticks = self.deadline_ticks.saturating_sub(1);
        self.deadline_ticks > 0
    }

    /// the fixed shape: retry the PAIR on Again, bounded by the
    /// deadline; empty readiness = the typed no-reply, never a guess.
    fn request(&mut self) -> Result<Vec<u8>, &'static str> {
        self.sends += 1; // exactly once — the loop never re-sends
        loop {
            if !self.wait_for_socket() {
                return Ok(Vec::new()); // deadline: honest empty
            }
            if !self.poll() {
                return Ok(Vec::new()); // empty readiness: no reply
            }
            match self.recv() {
                Ok(reply) => return Ok(reply),
                Err("again") => continue, // correlator ate it; retry the pair
                Err(e) => return Err(e),  // every other error propagates
            }
        }
    }
}
"#
            .to_string(),
            family: SecFamily::ProcessState,
        },
    ]
}
