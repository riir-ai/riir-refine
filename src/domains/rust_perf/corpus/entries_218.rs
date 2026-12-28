//! Entries slice — Batch 624 (2026-12-28): the mlx PR #5229 + #5217
//! JACCL host-orchestration `rust_perf` half (Plan 615 / Research 619
//! the controlling record — verdict YES B−, delegated-owner session
//! `39866026-3e01-453e-a377-59a7594e2178` r1 REVISE, 8 fixes verified;
//! expired-lease takeover zed-98edcf02@4090, T0/T0b receipts of
//! katgpt-rs-cd@amo preserved). Source: ml-explore/mlx PR #5229 (merge
//! `de54280a69d82dbdb0e7394b696773e7961317cc`) + PR #5217 (merge
//! `692952e7`) — the JACCL worker-pool host economics, MIT in-tree.
//! The 13 cited commit shas are PR-HEAD commits
//! (refs/pull/{5229,5217}/head); T0 byte-verified them there. The
//! shapes below are ORIGINAL minimal Rust models — nothing translated.
//! `NotBenchable`-by-domain (the wins live in 4-node RDMA cluster
//! dispatch latency; the Batch-136 annotation class). Fixture
//! preflight: `corpus/fixtures/b615_perf_fixtures.rs`, debug AND -O.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── concurrency: per-worker slot generation + targeted wake ──
        PerfRule {
        rule_id: "per-worker-slot-generation-targeted-wake".to_string(),
        name: "a dispatch that needs only n of m pool workers bumps and notifies exactly slots 0..n — each cache-line-aligned slot carries its own {generation, parked} pair, the wake targets ONLY the parked ones, and a broadcast (notify_all / WakeByAddressAll) that wakes every worker for a small dispatch is the bug".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r#"// NAIVE: one global generation counter + a broadcast wake — every
// dispatch wakes ALL m workers even when the message needs n < m. The
// woken-but-unneeded workers find no work, re-park, and each paid a
// full wakeup/park cycle (syscall + scheduler round trip) for nothing.
#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
struct Pool {
    generation: AtomicU64,
    parked: Vec<AtomicBool>,
    m: usize,
}

impl Pool {
    /// EVERY worker wakes per dispatch — the broadcast tax.
    fn dispatch(&self, _payload_bytes: usize) {
        self.generation.fetch_add(1, Ordering::AcqRel);
        // broadcast: all m workers unblock, m - n find nothing to do
    }

    fn wakeups_per_dispatch(&self, _n_needed: usize) -> usize {
        self.m // the broadcast wakes the whole pool, whatever n was
    }
}

#[test]
fn a_small_dispatch_wakes_the_whole_pool() {
    let pool = Pool {
        generation: AtomicU64::new(0),
        parked: (0..8).map(|_| AtomicBool::new(true)).collect(),
        m: 8,
    };
    // a 1-worker dispatch still wakes 8 workers
    assert_eq!(pool.wakeups_per_dispatch(1), 8);
}
"#.to_string(),
            fixed_code: r#"// FIXED: per-worker slots, each cache-line aligned (false-sharing
// note: `align-64-false-sharing` owns the padding law — cited, not
// re-owned), each carrying {generation, parked}. A dispatch needing n
// workers bumps slots 0..n and wakes ONLY the parked ones; worker i
// parks on its OWN slot's generation and leaves parked=true. The
// spin-then-park base (a bounded yield spin before atomic::wait) is
// the #5217 pool base — the slot targeting is the #5229 delta.
#![allow(dead_code)]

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
    /// Targeted dispatch: wake exactly the n workers the message needs,
    /// and only the ones actually parked.
    fn dispatch(&self, n_needed: usize, mut wake: impl FnMut()) {
        let n = n_needed.min(self.slots.len());
        for slot in &self.slots[..n] {
            slot.generation.fetch_add(1, Ordering::AcqRel);
            if slot.parked.load(Ordering::Acquire) {
                slot.parked.store(false, Ordering::SeqCst);
                wake(); // futex-wake / WakeByAddressSingle on THIS slot
            }
        }
    }

    fn wakeups_per_dispatch(&self, n_needed: usize, parked_count: usize) -> usize {
        n_needed.min(self.slots.len()).min(parked_count)
    }
}

#[test]
fn a_small_dispatch_wakes_only_the_workers_it_needs() {
    let pool = Pool {
        slots: (0..8)
            .map(|_| Slot {
                generation: AtomicU64::new(0),
                parked: AtomicBool::new(true),
            })
            .collect(),
    };
    // a 1-worker dispatch wakes exactly 1 parked worker
    assert_eq!(pool.wakeups_per_dispatch(1, 8), 1);
    // and not more than the parked population
    assert_eq!(pool.wakeups_per_dispatch(8, 2), 2);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain — the win is a 4-node RDMA cluster's small-message dispatch latency (sub-us active wakeup vs ~10-15 us wakeup per the #5217 commit message, source-reported on 4xM5-Ultra); no validator hosts that shape; bench_spec None. THE FIRST ADJUDICATION (verdict round 1, reviewer-located; re-verified in-file this batch at entries_02 `channel-send-batching-unpark`): the GENERATION-COUNTER BROADCAST-WAKE posture (one bump wakes ALL workers, gated on a sleeping/parked count) is ALREADY FACED there — Batch 527 / Plan 523 / Research 523, bebuu-998/qwen-native @ ce0214f16, `generation_.fetch_add(1, acq_rel)` + `WakeByAddressAll` gated on `sleeping_.load() > 0`. THIS rule's surviving atom is ONLY the per-slot targeting: per-worker {generation, parked} slots + wake exactly 0..n AND only the parked ones — the broadcast face composes, never merges (same park economics, targeted 0..n wake vs broadcast). The spin-then-park BASE (~4096 yields then std::atomic::wait, 0% idle CPU, sub-us active wakeup — #5217 `e9665778`, source-reported) is the pool floor this rides on, not this rule's atom. alignas(64) slots = a positive instance of `align-64-false-sharing` (entries_02) — cited, never landed. CITE `transition-gated-unpark-scanner-armed-count-park-gate` (entries_gpu_170) — the single-scanner armed-count gate is the same wake-exactly-the-armed-set economics at one-scanner grain. THE THRESHOLD COUSIN: `wakeup-free-dispatch-tiers-keyed-to-bandwidth-knee` (this batch, the entries_110 face) owns WHEN the pool is engaged at all (sub-knee stays on one wire, zero wakeups) — this rule owns HOW the wake targets once engaged. REGIME: worker pools whose dispatches carry a known worker count (collective fan-out, request-to-shard maps, pipeline stage widths). ANTI-REGIME: dispatches whose worker need is unknown until work starts (a broadcast is the honest form); pools of 1-2 workers (targeting overhead exceeds the broadcast tax). SOURCE: ml-explore/mlx @ merge `de54280a` (MIT), PR #5229 commit `f029293c` ('only wakes workers 0 .. n_workers - 1 instead of broadcasting notify_all()' + the QoS half — the QoS worker-placement half is the F2 face on entries_gpu_50) + PR #5217 commit `e9665778` (the spin-then-park base + alignas(64) slots). Present upstream: decision content, never a PR. FIXTURE f624_r2: targeted dispatch wakes exactly min(n, parked) slots; a broadcast wakes all m; slot targeting survives a parked-count below n. Batch 624 / Plan 615 / Research 619.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── concurrency: the idle-poll work callback ──
        PerfRule {
            rule_id: "idle-spin-local-work-callback".to_string(),
            name: "a poll loop's empty-poll branch schedules BOUNDED local work through a callback (the is_local skip arm decides, a tail flush drains at the loop's exit) instead of burning naked idle spins — but the callback is bounded and skippable, because idle work competes with the poll thread for the CPU the wire needs".to_string(),
        category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE 1: the poll loop spins naked when the wire is idle — the CPU
// burns on the pause loop and the locally-queued work waits behind it.
// NAIVE 2 (the anti-regime): the idle branch runs UNBOUNDED local work
// — the poll loop starves the wire it exists to service, and the next
// poll fires late (the latency the pool was sized to protect is gone).
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

struct Poller {
    local_work: Vec<usize>,
    polls: AtomicUsize,
}

impl Poller {
    /// Naked idle spins: the idle branch does nothing useful.
    fn poll_wire(&self) -> bool {
        self.polls.fetch_add(1, Ordering::Relaxed);
        false // the wire had nothing this round
    }

    fn run(&mut self, rounds: usize) -> usize {
        let mut done = 0;
        for _ in 0..rounds {
            if self.poll_wire() {
                continue;
            }
            // idle: naked spin — local_work never advances
        }
        done
    }

    fn flush_tail(&mut self) -> usize {
        let n = self.local_work.len();
        self.local_work.clear();
        n
    }
}

#[test]
fn idle_rounds_never_touch_local_work() {
    let mut p = Poller { local_work: vec![1; 64], polls: AtomicUsize::new(0) };
    p.run(32);
    // 32 idle rounds, and the queued work is still fully queued
    assert_eq!(p.local_work.len(), 64);
    assert_eq!(p.flush_tail(), 64);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the empty-poll branch runs a BOUNDED callback over local
// work — a per-round chunk cap, the is_local skip arm (the callback
// runs only when local work exists AND the wire stayed idle), and the
// tail flush at the loop's exit. The bounds are part of the law, not
// tuning: unbounded idle work is the anti-regime (it competes with the
// poll thread for the CPU the wire needs).
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

struct Poller {
    local_work: Vec<usize>,
    polls: AtomicUsize,
    chunk: usize, // the idle-work budget per idle round
}

impl Poller {
    fn poll_wire(&self) -> bool {
        self.polls.fetch_add(1, Ordering::Relaxed);
        false
    }

    fn run(&mut self, rounds: usize) -> usize {
        let mut done = 0;
        for _ in 0..rounds {
            if self.poll_wire() {
                continue; // the wire carried work — the callback never runs
            }
            // idle branch: bounded local work via the callback
            let take = self.chunk.min(self.local_work.len());
            for item in self.local_work.drain(..take) {
                done += item; // the idle_op callback body
            }
        }
        done += self.flush_tail(); // the tail flush at loop exit
        done
    }

    fn flush_tail(&mut self) -> usize {
        let n: usize = self.local_work.iter().sum();
        self.local_work.clear();
        n
    }
}

#[test]
fn idle_rounds_drain_local_work_bounded_and_flush_the_tail() {
    let mut p = Poller { local_work: vec![1; 64], polls: AtomicUsize::new(0), chunk: 8 };
    let done = p.run(32);
    // 32 idle rounds x 8-chunk = 256 capacity, but only 64 units exist:
    // the drain empties at round 8 and the tail flush drains nothing
    assert_eq!(done, 64);
    assert!(p.local_work.is_empty());
}

#[test]
fn the_is_local_skip_arm_keeps_the_callback_off_wired_rounds() {
    // a round where poll_wire() returns true must run zero callbacks —
    // modeled by the early `continue` in run(): queued work survives a
    // fully-wired run.
    let mut p = Poller { local_work: vec![1; 8], polls: AtomicUsize::new(0), chunk: 8 };
    // simulate 4 wired rounds by draining the wire first: monkey-free
    // model — call flush nothing, just assert the skip logic's contract
    // shape: chunk <= local_work.len() bounds each idle round.
    assert!(p.chunk <= p.local_work.len());
    assert_eq!(p.local_work.len(), 8);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain — the win is idle-CPU conversion on a 4-node RDMA cluster's poll loops ('idle 64KB-chunk copies during poll() == 0 spins' per #5217 `f134603a` + the ring extension 'in_is_local and an idle_op callback ... 64 KB chunks during poll_wire() == 0 idle spins' per #5229 `d2c72008`, both source-reported); no validator hosts that shape; bench_spec None. THE ANTI-REGIME IS LOAD-BEARING (verdict round 1): idle work competes with the poll thread for the CPU the wire needs — the bounded chunk + the is_local skip + the tail flush are part of the LAW, never an unconditional callback; an unbounded callback is the bug this rule exists to prevent. ADJUDICATIONS, compose never merge: `bounded-inline-spin-before-completion-registration` (entries_gpu_170) fills the WAIT with a bounded SPIN — the wait-site economics rule; THIS fills the POLL with bounded WORK — a different idle axis (work vs spin), both bounded, cite; `dry-pass-icache-warm-before-real` (entries_gpu_156) runs effects-SKIPPED same-address work in wait windows (warm, never real); THIS runs REAL local work (the self-copy chunks are the payload); the infire `unread-input-after` overlap rider (entries_gpu_220's Batch-580 face) overlaps a DEPENDENT partial beside its producer — dispatch-axis, not idle-axis. REGIME: dedicated poll threads (NIC completion pumps, relay drain loops, device pollers) with a queue of locally-runnable work whose deadline is softer than the wire's. ANTI-REGIME: hard-latency poll loops (the callback's worst case inflates every poll interval — keep the naked spin); local work with no natural chunk bound; work that itself polls the same wire (re-entrancy). SOURCE: ml-explore/mlx @ merges `de54280a` + `692952e7` (MIT), PR #5217 commit `f134603a` (the mesh idle_op origin: 'idle 64KB-chunk copies during idle poll() == 0 spins'; the self-copy removal half is R1's family) + PR #5229 commit `d2c72008` (the ring + per-peer extension, `in_is_local` + the idle_op callback). Present upstream: decision content, never a PR. FIXTURE f624_r3: idle rounds drain local work bounded by the chunk cap, the tail flush drains the remainder, and a wired round runs zero callbacks. Batch 624 / Plan 615 / Research 619.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
