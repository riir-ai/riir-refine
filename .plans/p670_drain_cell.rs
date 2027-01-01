//! Plan 670 T3: the S1 cell, `outdated-pool-drain-period`.
//!
//! A pool that was outgrown gives its pages back as they empty. Something
//! has to look for the empty ones. Arms, over the same reservations:
//!   every   walk the outdated pages on every reservation (upstream's shape)
//!   period  walk them once every 256 reservations (konyok's patch)
//!   change  walk them when a handle of an outdated page was dropped
//!           (reported only, no bar: it is not in the source)
//!
//! The walk is real work, never a count: each page looks for free
//! neighbours to merge, asks whether every slice is free, and moves between
//! two vectors, as `SlicedPool::release_empty` does at the pin
//! (oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696). Every outdated
//! page holds one allocation that lives as long as the sequence, so no walk
//! in the timed part frees anything. Original model, no source copied.
//!
//! BARS, written before the first run. The cell passes when all four hold:
//!   B1 identical: the three arms hand out the same addresses, and after an
//!      explicit cleanup hold the same pages.
//!   B2 gain: every / period >= 2.0 at 64 retained pages or more.
//!   B3 vanish: every / period within 0.95..=1.05 with no retained page.
//!   B4 cost: no emptied page waits more than 256 reservations while
//!      reservations continue.
//! Also reported, no bar: the mean wait, the peak of empty bytes held, and
//! what stays held when the reservations stop.
//!
//! Run: `rustc --edition 2021 -C opt-level=3 .plans/p670_drain_cell.rs -o
//! /tmp/p670_cell && /tmp/p670_cell`. Timing needs a quiet, isolated box.

use std::collections::VecDeque;
use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const PERIOD: u64 = 256;
const PAGE_BYTES: u64 = 8 << 20;
const SLICES: usize = 8;
/// A multiple of `PERIOD`, so each timed chunk holds the same walks.
const CHUNK: u64 = 4096;
const ROUNDS: usize = 31;
const RETAINED: [usize; 7] = [0, 1, 4, 16, 64, 256, 1024];

/// What a caller holds. Dropping it frees the slice and says so.
struct Handle {
    _slice: Arc<u64>,
    dropped: Arc<AtomicU64>,
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.dropped.fetch_add(1, Ordering::Relaxed);
    }
}

struct Slice {
    alive: Arc<u64>,
    size: u64,
}

impl Slice {
    fn is_free(&self) -> bool {
        Arc::strong_count(&self.alive) == 1
    }
}

struct Page {
    slices: Vec<Slice>,
}

impl Page {
    fn new(base: u64, slices: usize, size: u64) -> Page {
        Page {
            slices: (0..slices as u64)
                .map(|i| Slice {
                    alive: Arc::new(base + i * size),
                    size,
                })
                .collect(),
        }
    }

    /// Merge each run of free neighbours into one slice.
    fn coalesce(&mut self) {
        let mut i = 0;
        while i + 1 < self.slices.len() {
            if self.slices[i].is_free() && self.slices[i + 1].is_free() {
                let next = self.slices.remove(i + 1);
                self.slices[i].size += next.size;
            } else {
                i += 1;
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.slices.iter().all(Slice::is_free)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm {
    Every,
    Period,
    Change,
}

const ARMS: [Arm; 3] = [Arm::Every, Arm::Period, Arm::Change];

struct Pool {
    arm: Arm,
    /// Fixed 256-byte slices, first free one wins.
    current: Vec<Page>,
    current_dropped: Arc<AtomicU64>,
    outdated: Vec<(Page, u64)>,
    outdated_tmp: Vec<(Page, u64)>,
    outdated_dropped: Arc<AtomicU64>,
    seen_dropped: u64,
    reservations: u64,
    last_drain: u64,
    /// Page ids given back, with the reservation that did it.
    returned: Vec<(u64, u64)>,
}

impl Pool {
    fn new(arm: Arm, retained: usize) -> (Pool, Vec<Option<Handle>>) {
        let outdated_dropped = Arc::new(AtomicU64::new(0));
        let mut held = Vec::new();
        let mut outdated = Vec::new();
        for id in 0..retained as u64 {
            let page = Page::new(id << 32, SLICES, PAGE_BYTES / SLICES as u64);
            // One long-lived allocation in the middle of the page.
            held.push(Some(Handle {
                _slice: page.slices[SLICES / 2].alive.clone(),
                dropped: outdated_dropped.clone(),
            }));
            outdated.push((page, id));
        }
        let pool = Pool {
            arm,
            current: (0..4)
                .map(|i| Page::new((1 << 48) + (i << 20), 64, 256))
                .collect(),
            current_dropped: Arc::new(AtomicU64::new(0)),
            outdated,
            outdated_tmp: Vec::new(),
            outdated_dropped,
            seen_dropped: 0,
            reservations: 0,
            last_drain: 0,
            returned: Vec::new(),
        };
        (pool, held)
    }

    fn reserve(&mut self) -> (u64, Handle) {
        self.reservations += 1;
        self.cleanup(false);
        for page in &self.current {
            for slice in &page.slices {
                if slice.is_free() {
                    let handle = Handle {
                        _slice: slice.alive.clone(),
                        dropped: self.current_dropped.clone(),
                    };
                    return (*slice.alive, handle);
                }
            }
        }
        panic!("the current pool is sized for the workload");
    }

    fn cleanup(&mut self, explicit: bool) {
        let due = explicit
            || match self.arm {
                Arm::Every => true,
                Arm::Period => self.reservations.wrapping_sub(self.last_drain) >= PERIOD,
                Arm::Change => self.outdated_dropped.load(Ordering::Relaxed) != self.seen_dropped,
            };
        if due {
            self.last_drain = self.reservations;
            self.seen_dropped = self.outdated_dropped.load(Ordering::Relaxed);
            self.drain();
        }
    }

    fn drain(&mut self) {
        for (mut page, id) in self.outdated.drain(..) {
            page.coalesce();
            if page.is_empty() {
                self.returned.push((id, self.reservations));
            } else {
                self.outdated_tmp.push((page, id));
            }
        }
        std::mem::swap(&mut self.outdated, &mut self.outdated_tmp);
    }
}

/// `n` reservations with the 24 newest alive, and a fold of the addresses.
fn run(pool: &mut Pool, live: &mut VecDeque<Handle>, n: u64) -> u64 {
    let mut fold = 0u64;
    for _ in 0..n {
        let (address, handle) = pool.reserve();
        fold = fold.rotate_left(5) ^ address;
        live.push_back(handle);
        if live.len() > 24 {
            live.pop_front();
        }
    }
    fold
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Nanoseconds per reservation of each arm, and the median of the paired
/// every / period ratios.
fn timed(retained: usize) -> ([f64; 3], f64, bool) {
    let mut state: Vec<_> = ARMS
        .iter()
        .map(|&arm| {
            let (pool, held) = Pool::new(arm, retained);
            (pool, held, VecDeque::new())
        })
        .collect();
    for (pool, _, live) in &mut state {
        black_box(run(pool, live, CHUNK));
    }
    let mut ns = [const { Vec::new() }; 3];
    let mut same = true;
    for round in 0..ROUNDS {
        let mut folds = [0u64; 3];
        for step in 0..3 {
            let i = (round + step) % 3;
            let (pool, _, live) = &mut state[i];
            let start = Instant::now();
            folds[i] = black_box(run(pool, live, CHUNK));
            ns[i].push(start.elapsed().as_nanos() as f64 / CHUNK as f64);
        }
        same &= folds[0] == folds[1] && folds[0] == folds[2];
    }
    same &= state
        .iter()
        .all(|(pool, ..)| pool.outdated.len() == retained);
    let ratio = median(ns[0].iter().zip(&ns[1]).map(|(a, b)| a / b).collect());
    (ns.map(median), ratio, same)
}

struct Held {
    mean_wait: f64,
    max_wait: u64,
    peak_empty_bytes: u64,
    after_stop_bytes: u64,
    left_after_explicit: usize,
}

/// 64 outdated pages. `drop_at[i]` is the reservation after which page `i`
/// empties, and the reservations stop at `stop`.
fn held(arm: Arm, drop_at: &[u64], stop: u64) -> Held {
    let (mut pool, mut handles) = Pool::new(arm, drop_at.len());
    let mut live = VecDeque::new();
    let mut emptied = vec![None; drop_at.len()];
    let mut peak = 0;
    for now in 0..=stop {
        if now > 0 {
            run(&mut pool, &mut live, 1);
        }
        for (i, &at) in drop_at.iter().enumerate() {
            if at == now {
                handles[i] = None;
                emptied[i] = Some(now);
            }
        }
        let empty = emptied.iter().flatten().count() - pool.returned.len();
        peak = peak.max(empty as u64);
    }
    let waits: Vec<u64> = pool
        .returned
        .iter()
        .map(|&(id, at)| at - emptied[id as usize].expect("an emptied page"))
        .collect();
    let after_stop = emptied.iter().flatten().count() - pool.returned.len();
    pool.cleanup(true);
    Held {
        mean_wait: waits.iter().sum::<u64>() as f64 / waits.len().max(1) as f64,
        max_wait: waits.iter().copied().max().unwrap_or(0),
        peak_empty_bytes: peak * PAGE_BYTES,
        after_stop_bytes: after_stop as u64 * PAGE_BYTES,
        left_after_explicit: pool.outdated.len(),
    }
}

fn main() {
    let (mut same, mut gain, mut vanish) = (true, true, true);
    println!("| retained pages | every ns | period ns | change ns | every / period |");
    println!("|---|---|---|---|---|");
    for retained in RETAINED {
        let (ns, ratio, identical) = timed(retained);
        println!(
            "| {retained} | {:.1} | {:.1} | {:.1} | {ratio:.2} |",
            ns[0], ns[1], ns[2]
        );
        same &= identical;
        match retained {
            0 => vanish = (0.95..=1.05).contains(&ratio),
            64.. => gain &= ratio >= 2.0,
            _ => {}
        }
    }

    // Spread: one page empties every 97 reservations. Burst: all of them
    // right after a walk. Stop: a burst, then only 100 more reservations.
    let spread: Vec<u64> = (0..64).map(|i| 300 + i * 97).collect();
    let burst = vec![PERIOD; 64];
    let mut bounded = true;
    println!("\n| case | arm | mean wait | max wait | peak empty MiB | held after the stop MiB |");
    println!("|---|---|---|---|---|---|");
    for (name, drops, stop) in [
        ("spread", &spread, 8192),
        ("burst", &burst, 8192),
        ("stop", &burst, PERIOD + 100),
    ] {
        for arm in ARMS {
            let h = held(arm, drops, stop);
            println!(
                "| {name} | {arm:?} | {:.1} | {} | {} | {} |",
                h.mean_wait,
                h.max_wait,
                h.peak_empty_bytes >> 20,
                h.after_stop_bytes >> 20
            );
            bounded &= h.max_wait <= PERIOD;
            same &= h.left_after_explicit == 0;
        }
    }
    println!("\nB1 identical {same} | B2 gain {gain} | B3 vanish {vanish} | B4 cost {bounded}");
    println!(
        "CELL {}",
        if same && gain && vanish && bounded {
            "PASS"
        } else {
            "FAIL"
        }
    );
}
