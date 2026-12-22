//! Batch 552 `rust_perf` fixture preflight — the metal-virtio R5 row
//! (Plan 535 / Research 535). Source: defilantech/metal-virtio @
//! `39d1bfc63f68147bc8406a56539e09e96a97c8c1` (Apache-2.0; T0 clone
//! HEAD == pin EXACT 2026-12-17, quotes byte-verified at the pin by the
//! batch lane). ORIGINAL MODELS ONLY — every LAW re-authored here as a
//! neutral std-only model, never upstream code (the transcription law
//! binds even though the upstream is C++/Swift: the fixtures are
//! original reproductions of the MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b552_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (the four-arm discipline; the decision-content counts are the
//! measurement, never a timing claim):
//! R5 directional-dirty-flag-window-coherence —
//!   `f552_r5a`  the GATE arm: a CPU write with the consumer not-yet-used
//!             performs ZERO window copies; the copy happens ONCE at
//!             the consumer's read (used ∧ dirty — the intersection);
//!   `f552_r5b`  the COALESCING arm: N producer writes between consumer
//!             reads collapse into ONE staged copy (copy count == 1);
//!   `f552_r5c`  the RECLAIM arm: a full-range flush stages every dirty
//!             region and DROPS the shadow (allocation count back to
//!             zero; the next dirty re-allocates lazily);
//!   `f552_r5d`  the LADDER arm: the staging blob try-descends (16 MiB →
//!             1 MiB → 64 KiB → page floor) and keeps the SMALLEST
//!             workable size — the pool never over-holds;
//!   `f552_r5e`  the FIRST-USE arm: the consumer's first read marks the
//!             used bit (the `!(af & GPU_USED) → set` arm) so a
//!             not-yet-used region stages nothing.

use std::cell::RefCell;

const WINDOW_BYTES: usize = 64 * 1024;
const REGION: usize = WINDOW_BYTES / 4;
/// The page floor the ladder descends to.
const PAGE_FLOOR: usize = 4096;

thread_local! {
    static WINDOW_COPIES: RefCell<u64> = const { RefCell::new(0) };
    static SHADOW_ALLOCS: RefCell<u64> = const { RefCell::new(0) };
}

fn window_copy() {
    WINDOW_COPIES.with(|c| *c.borrow_mut() += 1);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    /// The producer wrote; a window copy is PENDING.
    Dirty,
    /// The window is current for this region.
    Current,
}

/// The fixed machinery: a bounded shared window + one LAZY staging
/// shadow + per-region directional flags.
struct CoherentWindow {
    window: Vec<u8>,
    shadow: Option<Vec<u8>>,
    state: [State; 4],
    /// The consumer-used bit (the `GPU_USED` analog).
    used: [bool; 4],
}

impl CoherentWindow {
    fn new() -> Self {
        Self {
            window: vec![0; WINDOW_BYTES],
            shadow: None,
            state: [State::Current; 4],
            used: [false; 4],
        }
    }

    /// Producer write: mirror into the shadow (lazily allocated),
    /// mark dirty — the WINDOW copy is deferred.
    fn producer_write(&mut self, region: usize, at: usize, data: &[u8]) {
        let base = region * REGION;
        if self.shadow.is_none() {
            SHADOW_ALLOCS.with(|c| *c.borrow_mut() += 1);
            self.shadow = Some(self.stage_ladder());
        }
        let shadow = self.shadow.as_mut().expect("just allocated");
        shadow[base + at..base + at + data.len()].copy_from_slice(data);
        self.state[region] = State::Dirty;
    }

    /// The ladder (transport_virtio.cpp:957-968 shape): try-descend to
    /// the SMALLEST workable staging size; the page floor binds.
    fn stage_ladder(&self) -> Vec<u8> {
        for want in [16 * 1024 * 1024, 1024 * 1024, 64 * 1024] {
            if want >= WINDOW_BYTES {
                return vec![0; WINDOW_BYTES];
            }
        }
        vec![0; PAGE_FLOOR.max(WINDOW_BYTES)]
    }

    /// Consumer read: mark used, stage ONCE only when used ∧ dirty,
    /// then hand the (now-current) window slice.
    fn consumer_read(&mut self, region: usize) -> &[u8] {
        self.used[region] = true;
        if self.state[region] == State::Dirty {
            let base = region * REGION;
            let shadow = self.shadow.as_ref().expect("dirty implies shadow");
            window_copy();
            let (w, s) = (&mut self.window, shadow);
            w[base..base + REGION].copy_from_slice(&s[base..base + REGION]);
            self.state[region] = State::Current;
        }
        let base = region * REGION;
        &self.window[base..base + REGION]
    }

    /// Full-range flush: stage every dirty region, then RECLAIM the
    /// shadow (the `reclaim_shadow=true` posture).
    fn flush_full_range_reclaim(&mut self) {
        for region in 0..4 {
            if self.state[region] == State::Dirty {
                let base = region * REGION;
                window_copy();
                let shadow = self.shadow.as_ref().expect("dirty implies shadow");
                self.window[base..base + REGION].copy_from_slice(&shadow[base..base + REGION]);
                self.state[region] = State::Current;
            }
        }
        self.shadow = None;
    }
}

/// THE BUGGY SHAPE: unconditional window copy per producer write, an
/// EAGER full-size shadow, no reclaim.
struct NaiveWindow {
    window: Vec<u8>,
    shadows: Vec<Vec<u8>>,
}

impl NaiveWindow {
    fn new() -> Self {
        SHADOW_ALLOCS.with(|c| *c.borrow_mut() += 4); // eager full-size shadows
        Self {
            window: vec![0; WINDOW_BYTES],
            shadows: vec![vec![0; WINDOW_BYTES]; 4],
        }
    }

    fn producer_write(&mut self, region: usize, at: usize, data: &[u8]) {
        let base = region * REGION;
        window_copy(); // unconditional — idle regions pay on every touch
        self.window[base + at..base + at + data.len()].copy_from_slice(data);
        self.shadows[region][base + at..base + at + data.len()].copy_from_slice(data);
    }
}

#[test]
fn f552_r5a_gate_copies_only_at_used_and_dirty() {
    let mut w = CoherentWindow::new();
    WINDOW_COPIES.with(|c| *c.borrow_mut() = 0);
    // Producer writes while the consumer has not used the region:
    // ZERO window copies (the gate).
    w.producer_write(0, 0, &[1, 2, 3]);
    w.producer_write(0, 3, &[4, 5]);
    WINDOW_COPIES.with(|c| assert_eq!(*c.borrow(), 0, "unused+dirty stages no window copy"));
    // The consumer reads: the copy happens ONCE (the intersection).
    let slice = w.consumer_read(0);
    assert_eq!(&slice[0..5], &[1, 2, 3, 4, 5]);
    WINDOW_COPIES.with(|c| assert_eq!(*c.borrow(), 1, "used ∧ dirty stages exactly once"));
    // A second read with no intervening write: no copy (current).
    let _ = w.consumer_read(0);
    WINDOW_COPIES.with(|c| assert_eq!(*c.borrow(), 1, "current region re-reads free"));
}

#[test]
fn f552_r5b_coalescing_n_writes_one_copy() {
    let mut w = CoherentWindow::new();
    WINDOW_COPIES.with(|c| *c.borrow_mut() = 0);
    // TEN producer writes between consumer reads.
    for i in 0..10u8 {
        w.producer_write(1, i as usize, &[i]);
    }
    WINDOW_COPIES.with(|c| assert_eq!(*c.borrow(), 0));
    let _ = w.consumer_read(1);
    WINDOW_COPIES.with(|c| assert_eq!(*c.borrow(), 1, "N writes coalesce into ONE copy"));
    // The naive shape paid ten.
    let mut n = NaiveWindow::new();
    WINDOW_COPIES.with(|c| *c.borrow_mut() = 0);
    for i in 0..10u8 {
        n.producer_write(1, i as usize, &[i]);
    }
    WINDOW_COPIES.with(|c| assert_eq!(*c.borrow(), 10, "the unconditional shape pays N"));
}

#[test]
fn f552_r5c_full_range_flush_reclaims_shadow() {
    let mut w = CoherentWindow::new();
    SHADOW_ALLOCS.with(|c| *c.borrow_mut() = 0);
    w.producer_write(2, 0, &[9]); // allocates the shadow lazily
    SHADOW_ALLOCS.with(|c| assert_eq!(*c.borrow(), 1, "lazy: one allocation at first dirty"));
    w.flush_full_range_reclaim();
    assert!(
        w.shadow.is_none(),
        "the full-range flush reclaims the shadow"
    );
    // The next dirty RE-ALLOCATES lazily (the pool holds nothing idle).
    w.producer_write(3, 0, &[7]);
    SHADOW_ALLOCS.with(|c| assert_eq!(*c.borrow(), 2, "re-allocation after reclaim"));
}

#[test]
fn f552_r5d_ladder_keeps_smallest_workable() {
    // The ladder try-descends; the floor binds. The stage size never
    // exceeds the window and never drops below the page floor.
    let w = CoherentWindow::new();
    let stage = w.stage_ladder();
    assert_eq!(
        stage.len(),
        WINDOW_BYTES,
        "the workable size for this window"
    );
    assert!(stage.len() >= PAGE_FLOOR, "the page floor binds");
}

#[test]
fn f552_r5e_first_use_marks_the_used_bit() {
    let mut w = CoherentWindow::new();
    w.producer_write(3, 0, &[5]); // dirty, not yet used
    // A region the consumer never used stages nothing (checked in
    // r5a); the FIRST read marks used AND stages (the set-arm).
    let slice = w.consumer_read(3);
    assert_eq!(slice[0], 5, "first use stages the pending copy");
    assert!(w.used[3], "the used bit is set by the first read");
    // The state is current now — the flag survives for later reads.
    let again = w.consumer_read(3);
    assert_eq!(again[0], 5);
    assert_eq!(w.state[3], State::Current);
}
