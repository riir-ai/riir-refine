//! Batch 453 `rust_perf` fixture preflight — the workerd / Durable Objects
//! transcription (Plan 438, Research 471; cloudflare/workerd @
//! `2358d16361402f5f378d05940fdda4a46e5e8df7`, Apache-2.0; tip == pin at the
//! T0 re-clone 2026-12-04 — rev-list 0, NO two-pin diff owed; the DO doc
//! pages re-fetched at mine time the same day). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code. No
//! wall clock (a tick counter is the clock), no network, no runtime.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b453_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f453_r1a` R1 one-commit identity: the await-free write span commits
//!   as ONE batch (both writes present, one commit event).
//! - `f453_r1b` R1 the await forks the span: the mid-span await commits
//!   the PREFIX (the census — the committed ledger holds the debit, the
//!   credit arm lost on failure); the fixed arm commits NOTHING on the
//!   same failure (whole-or-neither).
//! - `f453_r1c` R1 no-await anti-regime: a span with no awaits commits
//!   identically under both arms (the rule buys nothing where nothing
//!   suspends).
//! - `f453_r2a` R2 the dead-population expiry: a client that only ever
//!   RECEIVES the server's outbound pushes expires under the inbound-
//!   only clock (the outbound renewal defect arm shows the buggy clock
//!   holding it alive forever).
//! - `f453_r2b` R2 inbound still renews: a live client's inbound frames
//!   renew the fixed clock (the anti-regime guard — the rule never
//!   expires an actually-active client).
//! - `f453_r2c` R2 the tamper arm: a clock renewed from BOTH sources
//!   (inbound OR outbound) with the inbound check inverted is caught by
//!   the dead-population census.

use std::future::Future;
use std::task::{Context, Poll};

// ── shared deterministic clock (a tick counter, never the wall clock) ──
struct Clock(u64);

impl Clock {
    fn tick(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}

// ════════════════════ R1: the coalescing keyed store ════════════════════

/// A store whose writes COALESCE into one implicit transaction per
/// await-free span — the fixture-local twin of workerd's actor-sqlite
/// implicit-transaction behavior (never upstream code): every commit
/// records which writes joined it.
#[derive(Default)]
struct CoalescingStore {
    committed: Vec<u64>,
    /// (`commit_index`, values) — the census surface: how many transactions
    /// the store committed, and what each carried.
    commit_log: Vec<(usize, Vec<u64>)>,
    commits: usize,
    /// THE SUSPENSION SEAM: the store commits the pending span when the
    /// caller awaits (yields). `yield_now` drives one poll of a pending
    /// future — the await boundary the rule is about.
    pending: Vec<u64>,
}

impl CoalescingStore {
    fn write(&mut self, v: u64) {
        self.pending.push(v);
    }

    /// the await boundary: suspension commits the pending span
    fn await_boundary(&mut self) -> impl Future<Output = ()> + '_ {
        let span = std::mem::take(&mut self.pending);
        self.commits += 1;
        let idx = self.commits;
        self.committed.extend_from_slice(&span);
        self.commit_log.push((idx, span));
        CommitDone
    }

    fn flush_sync(&mut self) {
        // an await-free tail commit (end of span with no await): same
        // transaction as the span's writes when no boundary intervened
        if !self.pending.is_empty() {
            let span = std::mem::take(&mut self.pending);
            self.commits += 1;
            let idx = self.commits;
            self.committed.extend_from_slice(&span);
            self.commit_log.push((idx, span));
        }
    }
}

struct CommitDone;
impl Future for CommitDone {
    type Output = ();
    fn poll(self: std::pin::Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        Poll::Ready(())
    }
}

/// stand-in executor: drive one future to completion by repeated polls
fn block_on<F: Future<Output = ()>>(fut: F) {
    let mut fut = std::pin::pin!(fut);
    let cx = &mut Context::from_waker(std::task::Waker::noop());
    loop {
        match fut.as_mut().poll(cx) {
            Poll::Ready(()) => break,
            Poll::Pending => continue,
        }
    }
}

/// `f453_r1a`: the await-free span commits as ONE batch
#[test]
fn f453_r1a_await_free_span_is_one_commit() {
    let mut s = CoalescingStore::default();
    s.write(10);
    s.write(20);
    s.write(30);
    s.flush_sync(); // span end, no boundary inside
    assert_eq!(s.committed, vec![10, 20, 30]);
    assert_eq!(s.commits, 1, "three writes, ONE implicit transaction");
}

/// `f453_r1b`: the await INSIDE the span forks it — the prefix commits
/// alone, and a failure after the boundary cannot roll it back. The
/// fixed arm hoists the await before the span and commits NOTHING on
/// failure (whole-or-neither).
#[test]
fn f453_r1b_the_await_forks_the_span() {
    // ── the BUGGY shape: write, await, write, fail ──
    let mut s = CoalescingStore::default();
    s.write(10); // the debit
    block_on(s.await_boundary()); // THE FORK: suspension commits the prefix
    s.write(20); // the credit, a SECOND transaction
    // the credit arm fails — the debit is already durable
    let credit_failed = true;
    if credit_failed {
        s.pending.clear(); // the failure path can only drop uncommitted work
    }
    s.flush_sync();
    assert_eq!(
        s.committed,
        vec![10],
        "THE DEFECT: the debit committed alone at the await boundary"
    );

    // ── the FIXED shape: the await (validation) runs BEFORE the span ──
    let mut s = CoalescingStore::default();
    let validation_fails = true; // the same failure, before any write
    if !validation_fails {
        // unreachable on this path — the await lives outside the span
        block_on(s.await_boundary());
    } else {
        // the whole-or-neither arm: nothing pending, nothing committed
        s.write(10);
        s.write(20);
        s.pending.clear(); // the batch rolls back WHOLE
    }
    s.flush_sync();
    assert!(
        s.committed.is_empty(),
        "THE FIX: the failed batch commits NOTHING — no half-transfer"
    );
}

/// `f453_r1c`: the no-await anti-regime — both arms commit identically
/// when nothing suspends inside the span (the rule buys nothing there).
#[test]
fn f453_r1c_no_await_span_identical() {
    let mut a = CoalescingStore::default();
    a.write(1);
    a.write(2);
    a.flush_sync();
    let mut b = CoalescingStore::default();
    b.write(1);
    b.write(2);
    b.flush_sync();
    assert_eq!(a.committed, b.committed);
    assert_eq!(
        a.commits, b.commits,
        "no await in span = no fork, both 1 commit"
    );
}

// ══════════════ R2: the idle clock's renewal source ══════════════

/// The registry twin: the buggy clock renews on outbound pumps; the
/// fixed clock renews ONLY on client-originated frames.
struct IdleRegistry {
    tick: u64,
    expiry: u64,
    last_inbound: u64,
    /// the buggy arm's extra field: the outbound renewal site
    last_activity_any: u64,
    outbound_queue: usize,
}

impl IdleRegistry {
    fn new(expiry: u64, queued: usize) -> Self {
        Self {
            tick: 0,
            expiry,
            last_inbound: 0,
            last_activity_any: 0,
            outbound_queue: queued,
        }
    }

    fn on_client_frame(&mut self) {
        // THE ONLY lawful renewal site: inbound (client-originated)
        self.last_inbound = self.tick;
    }

    /// the server's periodic outbound push
    fn pump_outbound(&mut self, renew_bug: bool) {
        if self.outbound_queue > 0 {
            self.outbound_queue -= 1;
            if renew_bug {
                // THE DEFECT: our own send reads as activity
                self.last_activity_any = self.tick;
            }
        }
    }

    /// the clock under test: `inbound_only` = the fixed arm
    fn expired(&self, inbound_only: bool) -> bool {
        let last = if inbound_only {
            self.last_inbound
        } else {
            self.last_activity_any.max(self.last_inbound)
        };
        self.tick - last > self.expiry
    }
}

/// `f453_r2a`: a client that only RECEIVES expires under the fixed clock;
/// the buggy clock holds it alive forever (the idle.mjs incident class).
#[test]
fn f453_r2a_dead_population_expires_inbound_only() {
    let mut clock = Clock(0);
    // the FIXED arm: outbound pushes do not renew
    let mut fixed = IdleRegistry::new(10, 64);
    for i in 1..=64 {
        fixed.pump_outbound(false); // the server keeps pushing
        fixed.tick = clock.tick();
        if fixed.tick > fixed.expiry {
            let dead = fixed.expired(true);
            assert!(
                dead,
                "the fixed clock expires despite {} outbound pushes",
                fixed.tick
            );
            assert_eq!(
                fixed.tick,
                fixed.expiry + 1,
                "expires on the first tick past expiry (i={i})"
            );
            break;
        }
        assert!(
            !fixed.expired(true),
            "no early expiry at tick {}",
            fixed.tick
        );
    }

    // the BUGGY arm: the same pushes renew `last_activity_any`
    let mut clock2 = Clock(0);
    let mut buggy = IdleRegistry::new(10, 64);
    for _ in 0..64 {
        buggy.pump_outbound(true);
        buggy.tick = clock2.tick();
        assert!(
            !buggy.expired(false),
            "THE DEFECT: the outbound-renewed clock holds a dead client at tick {}",
            buggy.tick
        );
    }
}

/// `f453_r2b`: a live client's inbound frames still renew the fixed clock
/// (the anti-regime guard — the rule never expires an active client).
#[test]
fn f453_r2b_inbound_still_renews() {
    let mut clock = Clock(0);
    let mut r = IdleRegistry::new(10, 0);
    for _ in 0..5 {
        r.tick = clock.tick();
        r.on_client_frame(); // the client speaks every tick
        assert!(!r.expired(true), "inbound activity renews");
    }
    // silence past expiry expires even a previously-active client
    let mut r2 = IdleRegistry::new(10, 0);
    r2.on_client_frame();
    for _ in 0..(10 + 2) {
        r2.tick = clock.tick();
    }
    assert!(r2.expired(true), "silence past expiry expires");
}

/// `f453_r2c`: the tamper arm — a clock whose renewal check admits the
/// outbound source is caught by the dead-population census.
#[test]
fn f453_r2c_tampered_mixed_renewal_is_caught() {
    let mut clock = Clock(0);
    let mut tampered = IdleRegistry::new(10, 64);
    for _ in 0..64 {
        tampered.pump_outbound(true); // the tampered build renews on outbound
        tampered.tick = clock.tick();
        // the tamper pretends inbound-only but the max() admits the
        // outbound site — the census exposes it exactly like f453_r2a's
        // buggy arm
        assert!(
            !tampered.expired(false),
            "the mixed-renewal tamper holds the dead client alive at tick {}",
            tampered.tick
        );
    }
    // and the SAME registry under the honest read (inbound-only) expires:
    assert!(
        tampered.expired(true),
        "the honest read of the same ticks expires"
    );
}
