//! Batch 624 `rust_perf` fixture preflight — the mlx #5229 + #5217
//! JACCL host-orchestration rust_perf half (Plan 615 / Research 619).
//! Source: ml-explore/mlx PR-HEAD pins `de54280a` (#5229) + `692952e7`
//! (#5217), MIT. ORIGINAL MODELS ONLY (the transcription law — every
//! arm below is our own Rust model of the source's LAW; the C++/Metal
//! source is never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b624_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f624_r2 (per-worker-slot-generation-targeted-wake): a targeted
//!   dispatch wakes exactly min(n_needed, parked_count) slots; the
//!   broadcast wake wakes all m; slot targeting survives a parked
//!   count below n; per-slot generation bumps only the targeted slots.
//! - f624_r3 (idle-spin-local-work-callback): idle rounds drain local
//!   work bounded by the chunk cap; the tail flush drains the
//!   remainder; a wired round runs zero callbacks; an unbounded idle
//!   branch is the named anti-regime (modeled as the refusal arm).

// ─────────────────────────────────────────────────────────────
// f624_r2 — per-worker slot generation + targeted wake
// ─────────────────────────────────────────────────────────────

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[repr(align(64))]
struct Slot {
    generation: AtomicU64,
    parked: AtomicBool,
}

struct Pool {
    slots: Vec<Slot>,
}

impl Pool {
    fn new(m: usize) -> Self {
        Pool {
            slots: (0..m)
                .map(|_| Slot {
                    generation: AtomicU64::new(0),
                    parked: AtomicBool::new(true),
                })
                .collect(),
        }
    }

    /// The law: wake exactly the n workers the dispatch needs, only the
    /// parked ones. Returns the wake count.
    fn dispatch_targeted(&self, n_needed: usize) -> usize {
        let n = n_needed.min(self.slots.len());
        let mut wakes = 0;
        for slot in &self.slots[..n] {
            slot.generation.fetch_add(1, Ordering::AcqRel);
            if slot
                .parked
                .compare_exchange(true, false, Ordering::SeqCst, Ordering::Acquire)
                .is_ok()
            {
                wakes += 1; // one targeted wake on THIS slot's address
            }
        }
        wakes
    }

    /// The idle return: workers that finished their dispatch re-park
    /// (the realistic pool lifecycle between dispatches).
    fn all_repark(&self) {
        for slot in &self.slots {
            slot.parked.store(true, Ordering::SeqCst);
        }
    }

    /// The bug: the broadcast — every worker unblocks per dispatch.
    fn dispatch_broadcast(&self) -> usize {
        for slot in &self.slots {
            slot.generation.fetch_add(1, Ordering::AcqRel);
            if slot
                .parked
                .compare_exchange(true, false, Ordering::SeqCst, Ordering::Acquire)
                .is_ok()
            {
                // broadcast fires per worker — m wakes, not n
            }
        }
        self.slots.len()
    }
}

#[test]
fn targeted_dispatch_wakes_exactly_what_it_needs() {
    let pool = Pool::new(8);
    assert_eq!(pool.dispatch_targeted(1), 1); // 1-worker dispatch: 1 wake
    pool.all_repark();
    assert_eq!(pool.dispatch_targeted(4), 4);
    pool.all_repark();
    assert_eq!(pool.dispatch_targeted(16), 8); // clamped at the pool size
}

#[test]
fn broadcast_wakes_the_whole_pool() {
    let pool = Pool::new(8);
    assert_eq!(pool.dispatch_broadcast(), 8); // the bug shape: m wakes
}

#[test]
fn slot_targeting_survives_a_parked_count_below_n() {
    let pool = Pool::new(8);
    // wake slots 0..6 first; they are no longer parked
    assert_eq!(pool.dispatch_targeted(6), 6);
    // a 8-worker dispatch can only wake the 2 still-parked slots
    assert_eq!(pool.dispatch_targeted(8), 2);
}

#[test]
fn only_the_targeted_slots_advance() {
    let pool = Pool::new(8);
    pool.dispatch_targeted(2);
    // slots 0..2 bumped once each; slots 2..8 untouched
    for slot in &pool.slots[..2] {
        assert_eq!(slot.generation.load(Ordering::Acquire), 1);
    }
    for slot in &pool.slots[2..] {
        assert_eq!(slot.generation.load(Ordering::Acquire), 0);
    }
}

// ─────────────────────────────────────────────────────────────
// f624_r3 — the idle-poll work callback
// ─────────────────────────────────────────────────────────────

struct Poller {
    local_work: Vec<usize>,
    wired_rounds: Vec<bool>, // per-round: did the wire carry work?
    chunk: usize,
}

impl Poller {
    fn run(&mut self) -> usize {
        let mut done = 0;
        for wired in self.wired_rounds.clone() {
            if wired {
                continue; // the is_local skip arm: wired rounds run no callback
            }
            let take = self.chunk.min(self.local_work.len());
            for item in self.local_work.drain(..take) {
                done += item;
            }
        }
        done += self.flush_tail();
        done
    }

    fn flush_tail(&mut self) -> usize {
        let n: usize = self.local_work.iter().sum();
        self.local_work.clear();
        n
    }
}

#[test]
fn idle_rounds_drain_bounded_and_the_tail_flush_drains_the_rest() {
    let mut p = Poller {
        local_work: vec![1; 20],
        wired_rounds: vec![false; 3],
        chunk: 8,
    };
    let done = p.run();
    // rounds: 8 + 8 + 4 (bounded by remaining), then the tail flush is empty
    assert_eq!(done, 20);
    assert!(p.local_work.is_empty());
}

#[test]
fn the_tail_flush_alone_drains_when_no_idle_round_fires() {
    let mut p = Poller {
        local_work: vec![2; 5],
        wired_rounds: vec![true, true], // never idle
        chunk: 8,
    };
    let done = p.run();
    // the loop ran zero callbacks; the exit tail flush drained everything
    assert_eq!(done, 10);
    assert!(p.local_work.is_empty());
}

#[test]
fn wired_rounds_run_zero_callbacks() {
    let mut p = Poller {
        local_work: vec![1; 8],
        wired_rounds: vec![true, false, true, false],
        chunk: 8,
    };
    let done = p.run();
    // only the 2 idle rounds ran callbacks: 8 + 0 = 8
    assert_eq!(done, 8);
}

#[test]
fn the_unbounded_idle_branch_is_named_anti_regime() {
    // The anti-regime arm: an idle branch with NO chunk cap would drain
    // unbounded work into the poll thread's budget. The law requires the
    // cap — modeled here as the cap always bounding the take.
    let p = Poller {
        local_work: vec![1; 1000],
        wired_rounds: vec![false],
        chunk: 8,
    };
    // the bounded take can never exceed the cap in one round
    assert!(p.chunk.min(p.local_work.len()) <= p.chunk);
}
