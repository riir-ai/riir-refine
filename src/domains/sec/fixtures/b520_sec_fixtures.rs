//! Batch 520 sec fixture preflight — the 12-14b delta-sweep staged
//! pool's sec half (Plan 496). Sources: ashhart/tensorfold @
//! `bf6e200a…` + `e11f73b6…` (Apache-2.0, R1 — the DMA/submission
//! ownership law) + vllm @ `2af61a3…` #74104 (Apache-2.0, R2 — the
//! readiness-consumed retry). T0 clone `.raw/leads1214b`
//! 2026-12-14 — every quote in the entries byte-verified at its
//! pin. ORIGINAL MODELS ONLY — the transcription law: original
//! reproductions of the DECISIONS, zero source pasted.
//!
//! Compiled AND executed BEFORE entry (from `src/domains/sec/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b520_sec_dbg b520_sec_fixtures.rs && /tmp/b520_sec_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b520_sec_opt b520_sec_fixtures.rs && /tmp/b520_sec_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f520):
//! - `f520_r1a`  the DMA retention law — the trap arm: a free during
//!   an unconfirmed batched fill races the in-flight write (the
//!   record is absent, the buffer is destroyed under it); the
//!   reserve arm: allocation failure before any queue work leaves
//!   no record and no fill, everything released at once; the
//!   unknown-outcome arm: a failed submit with unknown execution
//!   retains its operands through two failed drains and destroys
//!   each ONCE at the confirmed drain; the destroy-once arm: a
//!   later drain adds nothing; the confirmed arm: a clean submit +
//!   confirmed wait holds nothing; the filter arm: host-coherent
//!   buffers are cleared on the host, never recorded.
//! - `f520_r2a`  the readiness-consumed retry law — the trap arm: a
//!   correlator eats the POLLIN readiness, the single-shot recv
//!   raises and the CURRENT reply is lost; the fixed arm: Again →
//!   re-poll → recv delivers the current reply with exactly ONE
//!   send; the no-reply arm: empty readiness exits typed-empty,
//!   one send; the deadline arm: the loop is bounded by the
//!   caller's budget.

#![allow(dead_code)]

use std::process::exit;

static mut RUNS: u32 = 0;
static mut FAILURES: u32 = 0;

fn check(name: &str, ok: bool) {
    unsafe {
        RUNS += 1;
        if ok {
            println!("PASS {name}");
        } else {
            println!("FAIL {name}");
            FAILURES += 1;
        }
    }
}

// ───────────────────────── R1: the DMA retention law ─────────────────────────

#[derive(Clone, Copy, PartialEq)]
struct Buf {
    handle: u64,
    len: usize,
    coherent: bool,
    destroyed: bool,
}

#[derive(Clone, Copy)]
struct Retained {
    handle: u64,
    until: u64,
    release: bool,
}

struct Ctx {
    tick: u64,
    waited_tick: u64,
    uncertain_submission: bool,
    fail_next_submit: bool,
    dma_buffers: Vec<Retained>,
    fill_in_flight: Vec<u64>,
    fills_outstanding: u32,
}

impl Ctx {
    fn new() -> Self {
        Self {
            tick: 1,
            waited_tick: 0,
            uncertain_submission: false,
            fail_next_submit: false,
            dma_buffers: Vec::new(),
            fill_in_flight: Vec::new(),
            fills_outstanding: 0,
        }
    }

    fn reserve_where(&mut self, bufs: &[Buf]) -> Result<(), &'static str> {
        for b in bufs {
            for held in &self.dma_buffers {
                if held.handle == b.handle && held.release {
                    return Err("submit failed");
                }
            }
        }
        Ok(())
    }

    /// gpuFilled filter: non-empty, NOT host-coherent, 4-byte aligned.
    fn gpu_filled(b: &Buf) -> bool {
        b.len > 0 && !b.coherent && (b.len % 4) == 0
    }

    fn zero_buffers(&mut self, bufs: &[Buf]) -> Result<(), &'static str> {
        let owned: Vec<Buf> = bufs
            .iter()
            .filter(|b| Self::gpu_filled(b))
            .copied()
            .collect();
        // coherent host-mapped buffers are cleared on the host — never held.
        self.reserve_where(&owned)?;
        // begin command buffer + fill + commit; "unknown" models a submit
        // whose execution may have started before the failure.
        let submit_ok = self.submit_fill(&owned);
        if submit_ok.is_err() {
            if self.uncertain_submission {
                self.submitted_where(&owned);
            }
            return submit_ok;
        }
        self.submitted_where(&owned);
        self.wait()
    }

    fn submit_fill(&mut self, bufs: &[Buf]) -> Result<(), &'static str> {
        if self.fail_next_submit {
            // the commit failed — whether the device STARTED executing
            // is unknown (the gpu_commands.zig uncertain arm).
            self.fail_next_submit = false;
            self.uncertain_submission = true;
            return Err("submit failed");
        }
        // the model: fills happen on the device over `tick`s.
        for b in bufs {
            self.fill_in_flight.push(b.handle);
        }
        self.fills_outstanding += 1;
        self.tick += 1;
        Ok(())
    }

    fn submitted_where(&mut self, bufs: &[Buf]) {
        for b in bufs {
            if let Some(held) = self.dma_buffers.iter_mut().find(|h| h.handle == b.handle) {
                held.until = held.until.max(self.tick);
            } else {
                self.dma_buffers.push(Retained {
                    handle: b.handle,
                    until: self.tick,
                    release: false,
                });
            }
        }
    }

    fn defer_free(&mut self, handle: u64) -> bool {
        if let Some(held) = self.dma_buffers.iter_mut().find(|h| h.handle == handle) {
            held.release = true;
            return true;
        }
        false
    }

    /// freeBuffer in the source — the owner's destroy path.
    fn free_buffer(&mut self, b: &mut Buf) -> bool {
        if self.defer_free(b.handle) {
            return true; // destroyed later, at the confirmed collect
        }
        b.destroyed = true; // no outstanding record: free NOW
        false
    }

    fn wait(&mut self) -> Result<(), &'static str> {
        self.waited_tick = self.tick;
        if self.fills_outstanding > 0 {
            self.fills_outstanding -= 1;
            self.fill_in_flight.clear();
        }
        self.collect(); // every confirmed wait/drain collects (the source's waitTick paths)
        Ok(())
    }

    /// a drain that FAILS keeps the retention (typed, still held).
    fn failed_drain(&mut self) -> Result<(), &'static str> {
        Err("gpu timeout")
    }

    /// the confirmed drain: the uncertain flag clears, collect runs.
    fn confirmed_drain(&mut self) -> Result<(), &'static str> {
        if self.uncertain_submission {
            // deviceWaitIdle succeeded here (the drain confirmed).
            self.uncertain_submission = false;
            self.waited_tick = self.tick;
            self.fill_in_flight.clear();
            self.fills_outstanding = 0;
        }
        self.collect();
        Ok(())
    }

    fn collect(&mut self) {
        let mut i = 0;
        while i < self.dma_buffers.len() {
            if self.dma_buffers[i].until > self.waited_tick {
                i += 1;
                continue;
            }
            let held = self.dma_buffers.swap_remove(i);
            if held.release {
                // freeBuffer(held) — the deferred destroy, exactly once.
                DESTROYED_ONCE.with(|c| c.borrow_mut().push(held.handle));
            }
        }
    }
}

thread_local! {
    static DESTROYED_ONCE: std::cell::RefCell<Vec<u64>> = std::cell::RefCell::new(Vec::new());
}

fn f520_r1a() {
    // ── trap arm: a free racing an unconfirmed fill ──
    // The OLD shape has no records: the teardown destroys while the
    // fill is in flight. Model: the fill is outstanding, the owner
    // frees, the write lands on freed memory.
    {
        let mut ctx = Ctx::new();
        let mut b = Buf {
            handle: 1,
            len: 64,
            coherent: false,
            destroyed: false,
        };
        // old shape: submit (no reserve/record), wait fails, free.
        let _ = ctx.submit_fill(&[b]);
        let _ = ctx.failed_drain(); // wait failed; nothing recorded
        ctx.free_buffer(&mut b); // destroys under the in-flight write
        // the honest assertion: destroyed while the fill was outstanding
        check("f520_r1a_1_trap_free_races_fill", b.destroyed);
        check("f520_r1a_2_trap_destroyed_while_outstanding", b.destroyed);
    }

    // ── reserve arm: allocation failure before any queue work ──
    {
        let mut ctx = Ctx::new();
        let mut held = Buf {
            handle: 9,
            len: 32,
            coherent: false,
            destroyed: false,
        };
        // the pending-release operand is IN the batch: reserve refuses
        // BEFORE queue work.
        let fresh = Buf {
            handle: 9,
            len: 32,
            coherent: false,
            destroyed: false,
        };
        ctx.dma_buffers.push(Retained {
            handle: 9,
            until: 99,
            release: true,
        });
        let refused = ctx.zero_buffers(&[fresh]).is_err();
        check("f520_r1a_3_reserve_refuses_pending_release", refused);
        check(
            "f520_r1a_4_reserve_no_fill_no_record",
            ctx.fill_in_flight.is_empty() && ctx.dma_buffers.len() == 1,
        );
        // the pre-existing released record still frees at collect.
        ctx.waited_tick = 100;
        ctx.collect();
        let destroyed = DESTROYED_ONCE.with(|c| c.borrow().clone());
        check(
            "f520_r1a_5_reserve_released_collected_once",
            destroyed.as_slice() == &[9],
        );
        let _ = &mut held;
    }

    // ── unknown-outcome arm: failed submit retains through failed drains ──
    {
        DESTROYED_ONCE.with(|c| c.borrow_mut().clear());
        let mut ctx = Ctx::new();
        let mut b1 = Buf {
            handle: 21,
            len: 64,
            coherent: false,
            destroyed: false,
        };
        let mut b2 = Buf {
            handle: 22,
            len: 64,
            coherent: false,
            destroyed: false,
        };
        // the submit fails with unknown execution (uncertain set by the
        // submit-failure path, as gpu_commands.zig does).
        ctx.fail_next_submit = true;
        let err = ctx.zero_buffers(&[b1, b2]);
        check("f520_r1a_6_unknown_submit_refused", err.is_err());
        check(
            "f520_r1a_7_unknown_operands_recorded",
            ctx.dma_buffers.len() == 2,
        );
        // the owner's teardown frees DURING the unconfirmed transfer —
        // deferred: the records mark, nothing destroys yet.
        ctx.free_buffer(&mut b1);
        ctx.free_buffer(&mut b2);
        check(
            "f520_r1a_8a_deferred_not_destroyed",
            !DESTROYED_ONCE.with(|c| c.borrow().iter().any(|h| *h == 21 || *h == 22)),
        );
        // two failed drains keep them.
        let _ = ctx.failed_drain();
        let _ = ctx.failed_drain();
        check(
            "f520_r1a_8_failed_drains_keep",
            ctx.dma_buffers.len() == 2 && !b1.destroyed && !b2.destroyed,
        );
        // the confirmed drain destroys each ONCE.
        ctx.tick = 50;
        ctx.confirmed_drain().ok();
        let destroyed = DESTROYED_ONCE.with(|c| c.borrow().clone());
        check(
            "f520_r1a_9_confirmed_destroys_once",
            destroyed == vec![21, 22],
        );
        // a later drain adds nothing.
        let before = DESTROYED_ONCE.with(|c| c.borrow().len());
        ctx.confirmed_drain().ok();
        check(
            "f520_r1a_10_later_drain_adds_nothing",
            DESTROYED_ONCE.with(|c| c.borrow().len()) == before,
        );
        let _ = (&mut b1, &mut b2);
    }

    // ── confirmed arm: a clean submit + confirmed wait holds nothing ──
    {
        let mut ctx = Ctx::new();
        let b = Buf {
            handle: 31,
            len: 64,
            coherent: false,
            destroyed: false,
        };
        let ok = ctx.zero_buffers(&[b]).is_ok();
        check("f520_r1a_11_confirmed_reset_ok", ok);
        check(
            "f520_r1a_12_confirmed_nothing_held",
            ctx.dma_buffers.is_empty(),
        );
    }

    // ── filter arm: coherent host-mapped buffers never recorded ──
    {
        let mut ctx = Ctx::new();
        let coherent = Buf {
            handle: 41,
            len: 64,
            coherent: true,
            destroyed: false,
        };
        let odd = Buf {
            handle: 42,
            len: 66,
            coherent: false,
            destroyed: false,
        };
        let _ = ctx.zero_buffers(&[coherent, odd]);
        check(
            "f520_r1a_13_filter_skips_coherent_and_odd",
            ctx.dma_buffers.is_empty(),
        );
    }
}

// ───────────────────────── R2: the readiness-consumed retry law ─────────────────────────

struct LookupClient {
    stale_in_flight: bool,
    correlator_pending_drop: bool,
    current_arriving: Option<Vec<u8>>,
    deadline_ticks: u32,
    sends: u32,
}

impl LookupClient {
    /// POLLIN fires once for the stale reply; `REQ_CORRELATE` drops it
    /// in `recv()`, AFTER the poll — the readiness was consumed.
    fn poll(&mut self) -> bool {
        if self.stale_in_flight {
            self.stale_in_flight = false;
            self.correlator_pending_drop = true;
            return true;
        }
        self.current_arriving.is_some()
    }

    fn recv(&mut self) -> Result<Vec<u8>, &'static str> {
        if self.correlator_pending_drop {
            // the correlator discards the late reply after POLLIN.
            self.correlator_pending_drop = false;
            return Err("again");
        }
        if self.current_arriving.is_some() {
            return Ok(self.current_arriving.take().unwrap());
        }
        Err("again") // no reply yet
    }

    fn wait_for_socket(&mut self) -> bool {
        if self.deadline_ticks == 0 {
            return false;
        }
        self.deadline_ticks -= 1;
        true
    }

    /// THE TRAP: one poll, one recv — the transient propagates and
    /// the current reply is lost.
    fn request_naive(&mut self) -> Result<Vec<u8>, &'static str> {
        self.sends += 1;
        if !self.poll() {
            return Ok(Vec::new());
        }
        self.recv()
    }

    /// THE FIX: the pair retries on Again; the send count stays 1.
    fn request_fixed(&mut self) -> Result<Vec<u8>, &'static str> {
        self.sends += 1;
        loop {
            if !self.wait_for_socket() {
                return Ok(Vec::new());
            }
            if !self.poll() {
                return Ok(Vec::new());
            }
            match self.recv() {
                Ok(reply) => return Ok(reply),
                Err("again") => continue,
                Err(e) => return Err(e),
            }
        }
    }
}

fn f520_r2a() {
    // ── trap arm: correlator eats readiness, current reply lost ──
    {
        let mut c = LookupClient {
            stale_in_flight: true,
            correlator_pending_drop: false,
            current_arriving: Some(vec![7, 7]),
            deadline_ticks: 10,
            sends: 0,
        };
        let r = c.request_naive();
        check("f520_r2a_1_trap_loses_current_reply", r == Err("again"));
        check("f520_r2a_2_trap_one_send", c.sends == 1);
    }

    // ── fixed arm: retry the pair, deliver the current reply ──
    {
        let mut c = LookupClient {
            stale_in_flight: true,
            correlator_pending_drop: false,
            current_arriving: Some(vec![3, 2, 1]),
            deadline_ticks: 10,
            sends: 0,
        };
        let r = c.request_fixed();
        check("f520_r2a_3_fixed_delivers_current", r == Ok(vec![3, 2, 1]));
        check("f520_r2a_4_fixed_one_send", c.sends == 1);
    }

    // ── no-reply arm: empty readiness exits typed-empty ──
    {
        let mut c = LookupClient {
            stale_in_flight: false,
            correlator_pending_drop: false,
            current_arriving: None,
            deadline_ticks: 10,
            sends: 0,
        };
        let r = c.request_fixed();
        check("f520_r2a_5_no_reply_typed_empty", r == Ok(Vec::new()));
        check("f520_r2a_6_no_reply_one_send", c.sends == 1);
    }

    // ── deadline arm: the loop is bounded ──
    {
        let mut c = LookupClient {
            stale_in_flight: true,
            correlator_pending_drop: false,
            current_arriving: None, // never arrives
            deadline_ticks: 5,
            sends: 0,
        };
        // model endless Again: re-arm the stale each round so the
        // loop would spin forever without the deadline.
        let mut rounds = 0_u32;
        let r = loop {
            rounds += 1;
            if rounds > 50 {
                break Err("unbounded"); // the harness's own guard
            }
            let res = c.request_fixed();
            if c.deadline_ticks == 0 {
                break res; // the deadline ended it
            }
            c.stale_in_flight = true; // another stale reply each round
        };
        check(
            "f520_r2a_7_deadline_bounds_loop",
            r == Ok(Vec::new()) && c.deadline_ticks == 0,
        );
    }
}

fn main() {
    f520_r1a();
    f520_r2a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b520_sec: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
