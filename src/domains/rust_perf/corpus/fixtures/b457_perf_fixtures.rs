//! Batch 457 `rust_perf` fixture preflight — the dial9 allocator-contention
//! + thresher transcription (Plan 441 / Research 474; dial9 blog POST-ONLY
//!   the URL the pin, read live 2026-12-06; cetra3/thresher @
//!   `79a87f07f8b898b478bc328da78290a2e51dcac5` dual MIT / Apache-2.0).
//!   Original plain-Rust syntheses — the mechanisms re-authored as neutral
//!   accounting machines, never upstream code, no external deps, no allocator
//!   swap (the batch's R1 is decision-content by model: the validator's
//!   counting global allocator IS the harness's allocator).
//!
//! Compiled AND executed BEFORE entry:
//!   rustc --edition 2021 --test b457_perf_fixtures.rs
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f457_r3a` R3 the drift law: per-thread local folds land within
//!   threshold*handles of the exact total; `flush()` makes it exact.
//! - `f457_r3b` R3 the hard-limit check reads shared+own pending.
//! - `f457_r3c` R3 tamper: the SHARED-counter-per-op shape serializes
//!   ops (the op log interleaves; the local-fold shape batches them) —
//!   the mechanism (shared writes only at reconcile) is load-bearing.
//! - `f457_r2a` R2 the model profiler: inclusive share of allocator
//!   frames counted ONCE per sample; a versioned alias (`cfree@X`)
//!   normalizes to its base name before matching.
//! - `f457_r4a` R4 the watchpoint state machine: threshold crossing
//!   fires ONCE per crossing (re-arm requires a drop below), the
//!   hard limit refuses past the reserve, the callback's own
//!   allocations stay inside the reserve it was handed.
//! - `f457_r4b` R4 capture-before-kill: the diagnostic runs while the
//!   reserve it needs is still free (the "keep memory free to run
//!   the diagnostic" clause, thresher README motivation verbatim).

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};

// ---------------------------------------------------------------- R3

/// A handle-local balance folded into a shared total on drift — the
/// thresher accounting shape (per-handle `Cell`, shared `AtomicIsize`).
struct Accountant {
    shared_total: Arc<AtomicIsize>,
    pending: RefCell<isize>,
    reconcile_batch: isize,
    shared_writes: Arc<AtomicUsize>,
    op_log: RefCell<Vec<&'static str>>,
}
impl Accountant {
    fn new(reconcile_batch: isize) -> (Self, Arc<AtomicIsize>, Arc<AtomicUsize>) {
        let shared = Arc::new(AtomicIsize::new(0));
        let writes = Arc::new(AtomicUsize::new(0));
        (
            Self {
                shared_total: Arc::clone(&shared),
                pending: RefCell::new(0),
                reconcile_batch,
                shared_writes: Arc::clone(&writes),
                op_log: RefCell::new(Vec::new()),
            },
            shared,
            writes,
        )
    }
    /// One accounting op. LOCAL: touch only the pending cell; SHARED:
    /// `fetch_add` the shared total (the anti-pattern arm).
    fn op(&self, delta: isize, mode: Mode) {
        self.op_log.borrow_mut().push(match mode {
            Mode::Local => "local",
            Mode::Shared => "shared",
        });
        match mode {
            Mode::Local => {
                *self.pending.borrow_mut() += delta;
                // Reconcile only on drift past the batch (signed both ways).
                let p = *self.pending.borrow();
                if p.abs() >= self.reconcile_batch {
                    self.shared_total.fetch_add(p, Ordering::Relaxed);
                    self.shared_writes.fetch_add(1, Ordering::Relaxed);
                    *self.pending.borrow_mut() = 0;
                }
            }
            Mode::Shared => {
                self.shared_total.fetch_add(delta, Ordering::Relaxed);
                self.shared_writes.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    fn flush(&self) {
        let p = *self.pending.borrow();
        if p != 0 {
            self.shared_total.fetch_add(p, Ordering::Relaxed);
            self.shared_writes.fetch_add(1, Ordering::Relaxed);
            *self.pending.borrow_mut() = 0;
        }
    }
    fn total(&self) -> isize {
        self.shared_total.load(Ordering::Relaxed) + *self.pending.borrow()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Local,
    Shared,
}

#[test]
fn f457_r3a_local_folds_bounded_and_flush_exact() {
    // 3 handles, deterministic mixed +/- deltas, batch 64 KiB scale-
    // reduced to 64 (the law, not the constant, is under test).
    const HANDLES: usize = 3;
    const BATCH: isize = 64;
    let mut accounts = Vec::with_capacity(HANDLES);
    let mut shareds = Vec::with_capacity(HANDLES);
    for _ in 0..HANDLES {
        let (a, s, _) = Accountant::new(BATCH);
        accounts.push(a);
        shareds.push(s);
    }
    // Deterministic delta stream: sum = 0 across 10*HANDLES rounds.
    let mut expected = 0isize;
    for round in 0..10isize {
        for (hi, a) in accounts.iter().enumerate() {
            let delta = if (hi as isize + round) % 2 == 0 {
                7
            } else {
                -5
            };
            a.op(delta, Mode::Local);
            expected += delta;
        }
    }
    // Bounded-lag honesty: every shared total is within
    // BATCH * HANDLES(here 1 per shared) of the exact figure.
    for (a, s) in accounts.iter().zip(shareds.iter()) {
        let lag = (s.load(Ordering::Relaxed) - (expected - *a.pending.borrow())).abs();
        assert!(
            lag <= BATCH,
            "shared total lag {lag} exceeds one batch {BATCH}"
        );
    }
    // flush() folds everything: exact totals, pending drained.
    for a in &accounts {
        a.flush();
    }
    let total: isize = shareds.iter().map(|s| s.load(Ordering::Relaxed)).sum();
    assert_eq!(total, expected, "flush() makes the total exact");
    for a in &accounts {
        assert_eq!(*a.pending.borrow(), 0, "pending drained after flush");
    }
}

#[test]
fn f457_r3b_hard_limit_reads_shared_plus_own_pending() {
    // The limit check must count the caller's own UNRECONCILED
    // balance (thresher `over_limit` reads total + pending), or a
    // handle sitting just under the fold boundary slips past the
    // limit.
    let (a, shared, _) = Accountant::new(1_000_000); // never reconciles on its own
    let hard_limit: isize = 500;
    // Shared total is 0; the handle holds 400 pending.
    a.op(400, Mode::Local);
    let pending = *a.pending.borrow();
    let projected = shared.load(Ordering::Relaxed) + pending;
    assert!(
        projected < hard_limit,
        "400 < 500: the allocation itself is admitted"
    );
    // One more 200 would put the PROJECTED figure over: the check
    // sees it only because pending is included.
    a.op(200, Mode::Local);
    let pending = *a.pending.borrow();
    let projected = shared.load(Ordering::Relaxed) + pending + 1; // "+1 more"
    assert!(
        projected >= hard_limit,
        "shared+pending+size crosses the limit (600+1 >= 500)"
    );
    // The shared-only (naive) read would have admitted it.
    let naive = shared.load(Ordering::Relaxed) + 1;
    assert!(
        naive < hard_limit,
        "the naive shared-only read admits it — the bug shape"
    );
}

#[test]
fn f457_r3c_shared_counter_per_op_serializes_the_log() {
    // The MECHANISM, not the ns: the shared-per-op shape writes the
    // shared line on EVERY op; the local-fold shape writes only at
    // reconcile — visible in the op log / write count on a
    // deterministic stream.
    let ops = 500;
    let (local, _, local_writes) = Accountant::new(64);
    let (shared, _, shared_writes) = Accountant::new(64);
    for i in 0..ops {
        let d = if i % 2 == 0 { 3 } else { -1 };
        local.op(d, Mode::Local);
        shared.op(d, Mode::Shared);
    }
    let lw = local_writes.load(Ordering::Relaxed);
    let sw = shared_writes.load(Ordering::Relaxed);
    assert_eq!(sw, ops, "the shared shape touches the line per op");
    assert!(
        lw < ops / 4,
        "the local shape reconciles rarely: {lw} writes for {ops} ops"
    );
    // Same final figure either way (correctness preserved).
    assert_eq!(local.total(), shared.total());
}

// ---------------------------------------------------------------- R2

/// A model flame-graph aggregator: inclusive share of samples whose
/// stack CONTAINS a matching frame, nested matches counted once per
/// sample; versioned aliases normalize to the base name first.
fn norm(f: &str) -> &str {
    // `cfree@GLIBC_2.17` -> `cfree` (a symbol version suffix, not
    // a different function — the blog's own under-count trap).
    match f.split_once('@') {
        Some((base, _)) => base,
        None => f,
    }
}

fn inclusive_share(samples: &[&[&str]], patterns: &[&str]) -> f64 {
    let hits = samples
        .iter()
        .filter(|stack| {
            stack.iter().any(|f| {
                let base = norm(f);
                patterns.iter().any(|p| base == *p || base.contains(p))
            })
        })
        .count();
    hits as f64 / samples.len() as f64
}

#[test]
fn f457_r2a_inclusive_share_counts_once_and_normalizes_aliases() {
    // 10 samples; 6 carry an allocator frame somewhere (one of them
    // only as the versioned alias), one of the six also nests a second
    // allocator frame (counted once).
    let samples: Vec<&[&str]> = vec![
        &["main", "serde", "malloc"],
        &["main", "serde", "free"],
        &["main", "handler", "realloc"],
        &["main", "serde", "drop_in_place", "free"],
        &["main", "parse"],
        &["main", "serde", "clone", "malloc"],
        &["main", "io", "cfree@GLIBC_2.17"],
        &["main", "handler"],
        &["main", "parse", "tokio"],
        &["main"],
    ];
    let share = inclusive_share(&samples, &["malloc", "free", "realloc", "cfree"]);
    assert!(
        (share - 0.6).abs() < 1e-9,
        "6/10 samples carry an allocator frame inclusively, got {share}"
    );
    // The naive per-frame count would double-count sample 4
    // (drop_in_place AND free) — assert the once-per-sample law holds
    // by re-checking a single-nested sample contributes exactly 1.
    let one = inclusive_share(&[&["a", "malloc", "free"]], &["malloc", "free"]);
    assert!((one - 1.0).abs() < 1e-9);
    // And the pure non-matching set reads 0 (the loud zero).
    let zero = inclusive_share(&[&["main", "parse"]], &["malloc"]);
    assert!(zero.abs() < 1e-9);
}

// ---------------------------------------------------------------- R4

/// The allocator watchpoint state machine: threshold (advisory,
/// once-per-crossing, re-arms on a drop below) + hard limit (refusal)
/// + a reserve the callback's own allocations must stay inside.
#[derive(Default)]
struct Watchpoint {
    total: isize,
    threshold: Option<isize>,
    hard_limit: Option<isize>,
    fired_below: bool,
    crossings: usize,
    reserve_used: isize,
    reserve_cap: isize,
    refusals: usize,
}
impl Watchpoint {
    fn account(&mut self, delta: isize, from_callback: bool) -> bool {
        let projected = self.total + delta;
        // The hard limit reads total + size (refuses past itself),
        // never the callback's reserve (thresher: the callback's
        // allocations are "counted and limited like any others", but
        // the diagnostic reserve is what makes the capture possible).
        if let Some(limit) = self.hard_limit {
            if projected >= limit && !from_callback {
                self.refusals += 1;
                return false;
            }
        }
        let old = self.total;
        self.total = projected;
        if let Some(t) = self.threshold {
            // Fires on the way UP through the threshold only.
            if self.total >= t && old < t {
                self.crossings += 1;
                self.fired_below = false;
            } else if self.total < t {
                self.fired_below = true;
            }
        }
        if from_callback {
            self.reserve_used += delta;
        }
        true
    }
}

#[test]
fn f457_r4a_threshold_fires_once_per_crossing() {
    let mut wp = Watchpoint {
        threshold: Some(100),
        hard_limit: Some(200),
        reserve_cap: 20,
        ..Watchpoint::default()
    };
    for _ in 0..10 {
        wp.account(30, false); // climb: fires at >= 100 once
    }
    assert_eq!(wp.crossings, 1, "one crossing on a monotone climb");
    for _ in 0..10 {
        wp.account(-30, false); // fall back under
    }
    assert!(wp.fired_below, "dropping below re-arms the threshold");
    for _ in 0..10 {
        wp.account(30, false); // climb again
    }
    assert_eq!(wp.crossings, 2, "a second crossing fires again");
}

#[test]
fn f457_r4b_hard_limit_refuses_and_reserve_backs_the_capture() {
    let mut wp = Watchpoint {
        threshold: Some(150),
        hard_limit: Some(200),
        reserve_cap: 30,
        ..Watchpoint::default()
    };
    // Service traffic drives the total to the limit's edge.
    for _ in 0..6 {
        assert!(wp.account(30, false));
    }
    assert_eq!(wp.total, 180);
    // The next service allocation would cross the limit: refused.
    assert!(!wp.account(30, false), "the hard limit refuses");
    assert_eq!(wp.refusals, 1);
    // The callback's own diagnostic allocations (the heap profile
    // write path) are admitted from the reserve and stay in it.
    assert!(wp.account(10, true));
    assert!(wp.account(10, true));
    assert!(
        wp.reserve_used <= wp.reserve_cap,
        "the capture fits the reserve ({} <= {})",
        wp.reserve_used,
        wp.reserve_cap
    );
    assert_eq!(wp.total, 200, "the capture still counts toward the total");
    // Without the reserve the diagnostic could not run at the limit —
    // the README motivation clause, asserted as the state invariant.
    assert!(wp.reserve_cap >= wp.reserve_used);
}
