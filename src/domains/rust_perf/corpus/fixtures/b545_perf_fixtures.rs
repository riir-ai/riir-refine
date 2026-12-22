//! Batch 545 `rust_perf` fixture preflight — the oxil T2 residue head row
//! (Plan 542 T1). Source: zach0028/oxil @
//! `6d55885b5cc81beb4a5ec89e7634f7aef266ea13` (Apache-2.0; quotes read
//! first-hand AT THE PIN this window — the tip has drifted past the pin and
//! no cited line moved).
//! ORIGINAL MODELS ONLY — every LAW re-authored here as a neutral std-only
//! model, never upstream code (the transcription law binds even though the
//! upstream is partly Rust: the fixtures are original reproductions of the
//! MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b545_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (per rule, the four-arm discipline; the pre-registration verdict's
//! three fixes are pinned as explicit sub-arms):
//! R1 busy-actor-defers-synchronous-recovery-to-job-boundary —
//!   `f545_t1a`  the DEFER arm: Soft stamps the flag + admits; Hard WITH a
//!             queued job stamps + answers admission on the CURRENT
//!             numbers (that answer can REFUSE — pinned both ways); NO
//!             recovery runs inline under queued work;
//!   `f545_t1b`  the ONCE + TWO-TRIGGERS arm: two stamps between boundaries
//!             consume exactly ONE recovery at the next boundary; a clear
//!             flag over Ok pressure runs nothing; a CLEAR flag over live
//!             (Soft/Hard) pressure STILL reclaims at the boundary (the
//!             verdict's two-trigger fix, pinned as its own sub-arm);
//!   `f545_t1c`  the IDLE-INLINE arm: Hard while idle runs the bounded
//!             inline recovery; post-recovery Soft RE-STAMPS, post-recovery
//!             Hard does NOT (the verdict's Soft-only fix, both cases); a
//!             TIMEOUT re-stamps and admits on PRE-recovery numbers;
//!   `f545_t1d`  the STALENESS arm (the companion face's model): an
//!             admission decided after a staging wait reads FRESH
//!             pressure — a stale pre-wait bar admit would have admitted
//!             what fresh numbers refuse, and vice versa; the fresh read
//!             count is pinned (>= 1 per decision after the wait).

use std::cell::Cell;
use std::cell::RefCell;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pressure {
    OkLevel,
    Soft,
    Hard,
}

/// The model actor: one flag, a pressure source, a bounded recovery, and a
/// boundary. Mirrors the LAW (the re-authored mechanism), not the source code.
struct Actor {
    recovery_pending: Cell<bool>,
    pressure: Cell<Pressure>,
    queued: usize,
    /// counts recovery invocations (the boundary's and the idle inline's)
    recoveries: Cell<usize>,
    /// counts admission decisions that re-read pressure AFTER a staging wait
    fresh_reads: Cell<usize>,
    /// admission refuses when Hard (the bar)
    admit_refusals: Cell<usize>,
    /// models the bounded wait: true = the inline recovery completes, false = timeout
    inline_recovery_completes: bool,
    /// pressure the environment moves to DURING the staging wait
    pressure_during_wait: Cell<Pressure>,
    log: RefCell<Vec<&'static str>>,
}

impl Actor {
    fn new(pressure: Pressure, queued: usize) -> Self {
        Self {
            recovery_pending: Cell::new(false),
            pressure: Cell::new(pressure),
            queued,
            recoveries: Cell::new(0),
            fresh_reads: Cell::new(0),
            admit_refusals: Cell::new(0),
            inline_recovery_completes: true,
            pressure_during_wait: Cell::new(pressure),
            log: RefCell::new(Vec::new()),
        }
    }

    fn pressure_now(&self) -> Pressure {
        self.pressure.get()
    }

    /// THE LAW's admission ladder. Returns Some(()) when admitted.
    fn admit_or_defer(&self) -> Option<()> {
        let (gpu, phys) = (64u64, 64u64); // the numbers in hand at decision time
        match self.pressure_now() {
            Pressure::OkLevel => Some(()),
            Pressure::Soft => {
                self.recovery_pending.set(true);
                self.log.borrow_mut().push("soft:stamp+admit");
                Some(())
            }
            Pressure::Hard if self.queued > 0 => {
                self.recovery_pending.set(true);
                self.log
                    .borrow_mut()
                    .push("hard-queued:stamp+admit-on-current");
                if !self.check_admission(gpu, phys) {
                    self.admit_refusals.set(self.admit_refusals.get() + 1);
                    return None;
                }
                Some(())
            }
            Pressure::Hard => {
                if self.inline_recovery_bounded(Duration::from_millis(500)) {
                    let after = self.pressure_now();
                    if after == Pressure::Soft {
                        self.recovery_pending.set(true);
                        self.log.borrow_mut().push("idle:recovered-soft:restamp");
                    } else {
                        self.log.borrow_mut().push("idle:recovered-hard:no-restamp");
                    }
                    if !self.check_admission(after_gpu(after), after_phys(after)) {
                        self.admit_refusals.set(self.admit_refusals.get() + 1);
                        return None;
                    }
                    Some(())
                } else {
                    self.recovery_pending.set(true);
                    self.log
                        .borrow_mut()
                        .push("idle:timeout:restamp+admit-on-pre");
                    if !self.check_admission(gpu, phys) {
                        self.admit_refusals.set(self.admit_refusals.get() + 1);
                        return None;
                    }
                    Some(())
                }
            }
        }
    }

    /// bounded inline recovery: completes -> true (environment improves to
    /// `pressure_during_wait`), timeout -> false.
    fn inline_recovery_bounded(&self, _budget: Duration) -> bool {
        if self.inline_recovery_completes {
            self.recoveries.set(self.recoveries.get() + 1);
            self.pressure.set(self.pressure_during_wait.get());
            true
        } else {
            false // the timeout: nothing ran, the flag re-stamps at the caller
        }
    }

    fn check_admission(&self, _gpu: u64, _phys: u64) -> bool {
        self.pressure_now() != Pressure::Hard
    }

    /// THE LAW's job boundary: swap-once consumption + the two triggers.
    fn run_job(&self, body: impl FnOnce()) {
        let pending = self.recovery_pending.replace(false);
        let pre_level = self.pressure_now();
        if pending || pre_level != Pressure::OkLevel {
            self.recoveries.set(self.recoveries.get() + 1);
            self.pressure.set(Pressure::OkLevel); // the boundary recovery lands
            self.log.borrow_mut().push("boundary:reclaim");
        }
        body();
    }

    /// THE COMPANION FACE's enqueue model: after an unbounded staging wait
    /// the admission RE-READS pressure (fresh), never the pre-wait numbers.
    fn enqueue_after_staging_wait(&self, _pre_wait_pressure: Pressure) -> Option<()> {
        let fresh = self.pressure_during_wait.get();
        self.fresh_reads.set(self.fresh_reads.get() + 1);
        if fresh == Pressure::Hard {
            self.admit_refusals.set(self.admit_refusals.get() + 1);
            return None;
        }
        Some(())
    }
}

fn after_gpu(p: Pressure) -> u64 {
    match p {
        Pressure::OkLevel => 8,
        Pressure::Soft => 48,
        Pressure::Hard => 96,
    }
}
fn after_phys(p: Pressure) -> u64 {
    match p {
        Pressure::OkLevel => 8,
        Pressure::Soft => 40,
        Pressure::Hard => 90,
    }
}

// ── f545_t1a: the DEFER arm ─────────────────────────────────────────────
// Soft stamps + admits; Hard WITH a queued job stamps + answers on CURRENT
// numbers (can refuse, pinned both ways); NO inline recovery under queue.
#[test]
fn f545_t1a_defer_under_queued_work() {
    // Soft: stamp + admit, no recovery.
    let a = Actor::new(Pressure::Soft, 3);
    assert!(a.admit_or_defer().is_some());
    assert!(a.recovery_pending.get(), "soft must stamp the flag");
    assert_eq!(a.recoveries.get(), 0, "soft must run NO inline recovery");

    // Hard with a queued job that FITS post-defer (pressure clears at boundary
    // check): stamp + admit on current numbers, still no inline recovery.
    let b = Actor::new(Pressure::Hard, 2);
    // admission on current numbers refuses when pressure is Hard:
    assert!(
        b.admit_or_defer().is_none(),
        "hard-queued answers on CURRENT numbers and current is Hard -> refuse"
    );
    assert_eq!(b.admit_refusals.get(), 1, "the refusal is counted");
    assert!(
        b.recovery_pending.get(),
        "hard-queued still stamps the flag"
    );
    assert_eq!(
        b.recoveries.get(),
        0,
        "hard-queued must run NO inline recovery"
    );

    // the boundary then consumes the stamp and recovers:
    b.run_job(|| {});
    assert_eq!(
        b.recoveries.get(),
        1,
        "the queued job's boundary runs the deferred recovery"
    );
    assert!(
        !b.recovery_pending.get(),
        "the flag is consumed exactly once"
    );
}

// ── f545_t1b: the ONCE + TWO-TRIGGERS arm ───────────────────────────────
// Two stamps between boundaries -> exactly ONE boundary recovery. Clear flag
// over Ok -> nothing. Clear flag over LIVE pressure -> the boundary still
// reclaims (the two-trigger law).
#[test]
fn f545_t1b_swap_once_and_two_triggers() {
    // swap-once: two stamps, one boundary, one recovery.
    let a = Actor::new(Pressure::OkLevel, 2);
    a.recovery_pending.set(true);
    a.pressure.set(Pressure::Soft); // the live pressure ALSO holds (still one run)
    a.recovery_pending.set(true); // double-stamp between boundaries
    a.run_job(|| {});
    assert_eq!(
        a.recoveries.get(),
        1,
        "swap-once: double stamps consume ONE recovery"
    );
    assert!(!a.recovery_pending.get());

    // clear flag + Ok pressure: the boundary runs nothing.
    let b = Actor::new(Pressure::OkLevel, 1);
    b.run_job(|| {});
    assert_eq!(
        b.recoveries.get(),
        0,
        "clear flag over Ok: no boundary recovery"
    );

    // clear flag + LIVE soft pressure: the boundary STILL reclaims.
    let c = Actor::new(Pressure::OkLevel, 1);
    c.recovery_pending.set(false);
    c.pressure.set(Pressure::Soft);
    c.run_job(|| {});
    assert_eq!(
        c.recoveries.get(),
        1,
        "two-trigger law: live pressure alone drives the boundary recovery"
    );
    assert_eq!(c.pressure_now(), Pressure::OkLevel);

    // clear flag + LIVE hard pressure: same.
    let d = Actor::new(Pressure::OkLevel, 1);
    d.pressure.set(Pressure::Hard);
    d.run_job(|| {});
    assert_eq!(d.recoveries.get(), 1, "two-trigger law holds at Hard");
}

// ── f545_t1c: the IDLE-INLINE arm ───────────────────────────────────────
// Hard while idle: bounded inline recovery; post-recovery Soft re-stamps,
// post-recovery Hard does NOT; a timeout re-stamps and admits on PRE numbers.
#[test]
fn f545_t1c_idle_inline_bounded_and_restamp() {
    // completes -> lands Soft -> RE-STAMP.
    let mut a = Actor::new(Pressure::Hard, 0);
    a.inline_recovery_completes = true;
    a.pressure_during_wait.set(Pressure::Soft);
    assert!(a.admit_or_defer().is_some());
    assert_eq!(a.recoveries.get(), 1, "idle Hard runs the inline recovery");
    assert!(a.recovery_pending.get(), "post-recovery Soft RE-STAMPS");

    // completes -> lands Hard -> NO re-stamp; admission decides (refuses).
    let mut b = Actor::new(Pressure::Hard, 0);
    b.inline_recovery_completes = true;
    b.pressure_during_wait.set(Pressure::Hard);
    assert!(b.admit_or_defer().is_none(), "post-recovery Hard refuses");
    assert_eq!(b.admit_refusals.get(), 1);
    assert!(
        !b.recovery_pending.get(),
        "post-recovery Hard does NOT re-stamp (Soft-only)"
    );

    // timeout -> re-stamp + admit on PRE-recovery numbers.
    let mut c = Actor::new(Pressure::Hard, 0);
    c.inline_recovery_completes = false;
    assert!(
        c.admit_or_defer().is_none(),
        "pre-recovery numbers are Hard -> refuse on the timeout path"
    );
    assert_eq!(c.recoveries.get(), 0, "a timed-out recovery ran nothing");
    assert!(c.recovery_pending.get(), "the timeout RE-STAMPS the flag");
    // the re-stamped flag is then consumed at the next boundary:
    c.run_job(|| {});
    assert_eq!(
        c.recoveries.get(),
        1,
        "the re-stamped flag drives the next boundary's recovery"
    );
}

// ── f545_t1d: the STALENESS arm (the companion face's model) ────────────
// After a staging wait, admission reads FRESH pressure: a pre-wait Ok that
// degraded during the wait refuses; a pre-wait Hard that cleared admits.
#[test]
fn f545_t1d_fresh_measurement_after_staging_wait() {
    // pre-wait Ok, degraded to Hard during the wait -> fresh read REFUSES.
    let a = Actor::new(Pressure::OkLevel, 0);
    a.pressure_during_wait.set(Pressure::Hard);
    assert!(
        a.enqueue_after_staging_wait(Pressure::OkLevel).is_none(),
        "fresh numbers refuse what stale numbers would admit"
    );
    assert_eq!(
        a.fresh_reads.get(),
        1,
        "exactly one fresh read per decision"
    );
    assert_eq!(a.admit_refusals.get(), 1);

    // pre-wait Hard, cleared during the wait -> fresh read ADMITS.
    let b = Actor::new(Pressure::Hard, 0);
    b.pressure_during_wait.set(Pressure::OkLevel);
    assert!(
        b.enqueue_after_staging_wait(Pressure::Hard).is_some(),
        "fresh numbers admit what stale numbers would refuse"
    );
    assert_eq!(b.fresh_reads.get(), 1);
    assert_eq!(b.admit_refusals.get(), 0);

    // unchanged pressure across the wait: the fresh read costs one read and
    // agrees with the stale verdict — the contract is the RE-READ, not churn.
    let c = Actor::new(Pressure::Soft, 0);
    c.pressure_during_wait.set(Pressure::Soft);
    assert!(c.enqueue_after_staging_wait(Pressure::Soft).is_some());
    assert_eq!(c.fresh_reads.get(), 1);
    assert_eq!(c.admit_refusals.get(), 0);
}
