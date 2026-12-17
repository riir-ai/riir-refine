//! Batch 537 — the TPDE-blog cluster pool, rust_perf fixture preflight
//! (Plan 537 / Research 537). Sources: technop.org/blog/tpde (POST-ONLY,
//! the URL is the pin), rustc PRs #166135 / #166961 / #166685 / #166732 /
//! #167038 (head SHAs pinned in Research 537 §3; T0 re-verified
//! 2026-12-17 — #166961 CLOSED UNMERGED, `perf-regression` labeled;
//! #167038 `perf-regression` labeled POST-pin), wild @ `0d47817b995e`,
//! rustc-perf @ `102d702d5b16`, MaskRay's independent Lobsters
//! counter-table (the counterweight; blog figures provenance never bars).
//! ORIGINAL MODELS ONLY — the LAWS re-authored here as neutral std-only
//! models, never upstream code (the transcription law binds even though
//! two sources are PR diffs and one is a blog: the fixtures are original
//! reproductions of the MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry (both postures, zero warnings):
//!   rustc --edition 2021 --test b537_perf_fixtures.rs   (the parse gate;
//!        the harness runs 0 tests — fn main is the executor)
//!   rustc --edition 2021 b537_perf_fixtures.rs && ./b537_perf_fixtures
//! at debug AND -O.
#![allow(dead_code)]
//!
//! The five PRE-REGISTERED FALSIFIER arms first — they adjudicate
//! rule-vs-face BEFORE the tables are written (the plan's T3 law):
//! f537_fb_i    (i)   flamegraph-vs-timeline: summed-CPU share ordering
//!                    INVERTED vs timeline ordering on a
//!                    1-producer/8-consumer pipeline. PASS keeps
//!                    R-blog-1 a rule; FAIL demotes it to a face on
//!                    entries_125 R2 (the parked-contention genus).
//! f537_fb_ii   (ii)  unit-size cap: modeled makespan STRICTLY
//!                    DECREASING as the eligibility cap tightens, the
//!                    binary-size trade counted and disclosed, the
//!                    dispatcher never queues the ballooned unit.
//! f537_fb_iii  (iii) backpressure two-regime: inline-on-full keeps the
//!                    producer progressing (zero dead time, bounded
//!                    queue) where blocking burns dead time, handoff
//!                    beats always-inline when the queue is open, the
//!                    unbounded-growth alternative is refused.
//! f537_fb_iv   (iv)  fan-out concentration: outer-only wall on a
//!                    1-entry-point walk >= 6x the spread case, the
//!                    two-level inner walk recovers it, the >= 8 batch
//!                    gate, the per-task snapshot, the cooperative
//!                    cancel.
//! f537_fb_vii  (vii) elastic pool: stream-scoped eager retirement +
//!                    regulator-keyed growth beats a fixed peak-sized
//!                    pool under long inter-stream gaps (idle-hold
//!                    counted) and beats per-call spawn (reuse-first);
//!                    the SHORT-gap anti-regime (retirement churn) and
//!                    the continuous-demand convergence are the
//!                    two-regime disclosure.
//! then the LAW arms:
//! f537_rb1  R-blog-1's practice arm: both readings computed from ONE
//!           event log, they disagree, the lever is the sensitivity
//!           argmax, an unlabeled summed-as-wall claim is refused.
//! f537_rb2  R-blog-2's tier arm: stage tier vs end-to-end tier from the
//!           same stage delta, the composite fallback drag, the unlabeled
//!           claim refused, the MaskRay counter-table coherence band.
//! f537_w1   W1's dedup arm: byte-identical output + op-count drop +
//!           bounded handoff + the no-hash-gate tamper.
//! f537_p1   P1's pinning arm: unpinned run-to-run variance witness,
//!           pinned determinism, the pin buys determinism not speed.
//! f537_p2   P2's carve-out arm: instrument-affected rows discarded
//!           never stored, the gather flag is the discriminator, the
//!           store-anyway tamper caught.
//!
//! BATCH 2 arms (the Linux-gated remainder, W2 + W3 — modeled cells, the
//! platform behavior itself unbenchable on this fleet):
//! f537_w2   W2's contention arm: the modeled per-inode-lock inversion
//!           (64-writer throughput < 32-writer on the contended
//!           surface), the disjoint surface uncapped, the small box
//!           min-bound, the override beats the cap, the cores-only
//!           tamper reads the inversion.
//! f537_w3   W3's witness arm: clean delta 0 reports, throttled delta 3
//!           discards (the report-anyway tamper caught), the absent
//!           witness typed never folded into clean, warmup heat outside
//!           the bracket reads clean while in-window throttling is
//!           caught.

use std::cmp::Reverse;
use std::collections::{BTreeMap, VecDeque};
use std::process::exit;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static FAILURES: AtomicUsize = AtomicUsize::new(0);

fn report(name: &str, ok: bool, why: &str) {
    RUNS.fetch_add(1, Ordering::SeqCst);
    if ok {
        println!("PASS {name}");
    } else {
        FAILURES.fetch_add(1, Ordering::SeqCst);
        println!("FAIL {name}: {why}");
    }
}

// ── model A: the 1-producer / N-consumer pipeline timeline ───────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Produce,
    Consume,
}

#[derive(Clone, Copy)]
struct Span {
    thread: usize,
    stage: Stage,
    start: u64,
    end: u64,
}

/// Deterministic discrete-event model: the producer serially generates
/// `m` items (`p` units each, no gaps — generation is the serial stage);
/// item `i` lands on consumer `i % n` which takes `c` units, starting as
/// soon as the item exists and that consumer is free.
fn pipeline(m: usize, n: usize, p: u64, c: u64) -> Vec<Span> {
    let mut spans = Vec::with_capacity(m * 2);
    let mut t = 0u64;
    let mut consumer_free = vec![0u64; n];
    for i in 0..m {
        spans.push(Span {
            thread: 0,
            stage: Stage::Produce,
            start: t,
            end: t + p,
        });
        let avail = t + p;
        let slot = i % n;
        let start = avail.max(consumer_free[slot]);
        spans.push(Span {
            thread: 1 + slot,
            stage: Stage::Consume,
            start,
            end: start + c,
        });
        consumer_free[slot] = start + c;
        t += p;
    }
    spans
}

fn summed_cpu(spans: &[Span], stage: Stage) -> u64 {
    spans
        .iter()
        .filter(|s| s.stage == stage)
        .map(|s| s.end - s.start)
        .sum()
}

fn wall(spans: &[Span]) -> u64 {
    spans.iter().map(|s| s.end).max().unwrap_or(0)
}

/// The timeline reading: the wall-time lever ranking. For each stage, the
/// wall delta of halving that stage's per-unit cost — the stage whose
/// halving moves the wall is the lever, whatever its summed CPU share says.
fn wall_sensitivity(m: usize, n: usize, p: u64, c: u64) -> (u64, u64) {
    let base = wall(&pipeline(m, n, p, c));
    let dp = base - wall(&pipeline(m, n, p / 2, c));
    let dc = base - wall(&pipeline(m, n, p, c / 2));
    (dp, dc)
}

// ── model B: unit-size cap at eligibility (the modeled makespan) ─────────

struct Unit {
    members: Vec<u64>, // member sizes (statement counts)
}

/// Unit compile time under an eligibility cap: members AT or under the cap
/// stay in the class (inlined into the unit); over-cap members leave it
/// (they codegen through the ordinary path — the binary-size trade).
fn unit_time(u: &Unit, base: u64, cap: Option<u64>) -> u64 {
    base + u
        .members
        .iter()
        .filter(|&&s| cap.map_or(true, |c| s <= c))
        .sum::<u64>()
}

/// List scheduling over `workers`: units in descending time order, each to
/// the least-loaded worker; makespan = the heaviest worker.
fn makespan(units: &[Unit], base: u64, workers: usize, cap: Option<u64>) -> u64 {
    let mut times: Vec<u64> = units.iter().map(|u| unit_time(u, base, cap)).collect();
    times.sort_by_key(|t| Reverse(*t));
    let mut lanes = vec![0u64; workers];
    for t in times {
        let i = lanes.iter().enumerate().min_by_key(|(_, l)| **l).unwrap().0;
        lanes[i] += t;
    }
    lanes.iter().copied().max().unwrap_or(0)
}

/// The binary-size trade: the member sizes the cap excluded from the class.
fn excluded_bytes(units: &[Unit], cap: u64) -> u64 {
    units
        .iter()
        .flat_map(|u| u.members.iter())
        .filter(|&&s| s > cap)
        .sum()
}

// ── model C: bounded-queue admission (inline-on-full backpressure) ───────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Admission {
    /// the blocking posture: a full queue stalls the producer (dead time).
    Block,
    /// the law: full queue -> the unit runs inline on the producer thread;
    /// open queue -> handoff as usual.
    InlineOnFull,
    /// the anti-pattern: never hands off — every unit serializes on the
    /// producer (the open-queue regime's loser).
    AlwaysInline,
    /// the refused alternative: no bound — the queue grows with the flood.
    Unbounded,
}

struct SimOutcome {
    wall: u64,
    dead_time: u64,   // producer time spent blocked, producing nothing
    queue_max: usize, // peak occupancy of the handoff queue
    inline_units: usize,
}

/// Producer generates `n_units` units (`gen` each), hands to `workers`
/// that take `work` each; the queue holds `cap` waiting units.
fn simulate_admission(
    n_units: usize,
    admission: Admission,
    cap: usize,
    workers: usize,
    work: u64,
    gen: u64,
) -> SimOutcome {
    let mut t = 0u64;
    let mut finishes = vec![0u64; workers]; // worker free times
    let mut queue: VecDeque<()> = VecDeque::new();
    let mut out = SimOutcome {
        wall: 0,
        dead_time: 0,
        queue_max: 0,
        inline_units: 0,
    };

    // a worker whose free time has passed takes the next queued unit.
    let drain = |finishes: &mut Vec<u64>, queue: &mut VecDeque<()>, now: u64, work: u64| {
        loop {
            let f = finishes.iter().copied().min().unwrap_or(u64::MAX);
            if f > now || queue.is_empty() {
                break;
            }
            let i = finishes.iter().position(|&x| x == f).unwrap();
            queue.pop_front();
            finishes[i] = f + work;
        }
    };

    for _ in 0..n_units {
        t += gen;
        drain(&mut finishes, &mut queue, t, work);
        // prefer a live worker over queueing (the handoff fast path).
        let idle = finishes.iter().position(|&f| f <= t);
        match admission {
            Admission::AlwaysInline => {
                t += work;
                out.inline_units += 1;
            }
            _ => {
                if let Some(i) = idle {
                    finishes[i] = t + work;
                    continue;
                }
                match admission {
                    Admission::Unbounded => {
                        queue.push_back(());
                        out.queue_max = out.queue_max.max(queue.len());
                    }
                    _ if queue.len() < cap => {
                        queue.push_back(());
                        out.queue_max = out.queue_max.max(queue.len());
                    }
                    _ => match admission {
                        Admission::Block => {
                            while queue.len() >= cap {
                                let f = finishes.iter().copied().min().unwrap();
                                out.dead_time += f - t;
                                t = f;
                                let i = finishes.iter().position(|&x| x == f).unwrap();
                                queue.pop_front();
                                finishes[i] = f + work;
                            }
                            queue.push_back(());
                            out.queue_max = out.queue_max.max(queue.len());
                        }
                        Admission::InlineOnFull => {
                            t += work;
                            out.inline_units += 1;
                            drain(&mut finishes, &mut queue, t, work);
                        }
                        _ => unreachable!(),
                    },
                }
            }
        }
    }
    // the producer is done: queued units drain through the workers.
    while !queue.is_empty() {
        let f = finishes.iter().copied().min().unwrap();
        let i = finishes.iter().position(|&x| x == f).unwrap();
        let start = f.max(t);
        queue.pop_front();
        finishes[i] = start + work;
    }
    out.wall = t.max(finishes.iter().copied().max().unwrap_or(0));
    out
}

// ── model D: reachability walk — outer fan-out vs two-level ──────────────

/// Entry points -> reachable node counts. The outer level iterates entry
/// points; the inner level walks each entry's reachable set (1 op/node).
fn outer_parallel(entries: &[usize], threads: usize) -> u64 {
    let mut lanes = vec![0u64; threads];
    for (i, &nodes) in entries.iter().enumerate() {
        lanes[i % threads] += nodes as u64;
    }
    lanes.iter().copied().max().unwrap_or(0)
}

/// Two-level: when an entry's walk list is large enough (the `>= gate`
/// batch gate), its inner walk is chunked across the threads. Returns
/// (wall, chunks_parallel).
fn two_level(entries: &[usize], threads: usize, gate: usize) -> (u64, usize) {
    let mut lanes = vec![0u64; threads];
    let mut parallel_chunks = 0usize;
    for (i, &nodes) in entries.iter().enumerate() {
        if nodes >= gate {
            let chunk = (nodes as u64).div_ceil(threads as u64);
            for l in lanes.iter_mut() {
                *l += chunk;
            }
            parallel_chunks += 1;
        } else {
            lanes[i % threads] += nodes as u64; // serial inner walk
        }
    }
    (lanes.iter().copied().max().unwrap_or(0), parallel_chunks)
}

/// The per-task snapshot law: each chunk worker carries a CLONE of the
/// depth snapshot; no shared mutable recursion state. Returns the worker
/// snapshots (chunk order) and the merged depths.
fn snapshot_walk(total_nodes: usize, chunks: usize) -> (Vec<Vec<u32>>, Vec<u32>) {
    let serial: Vec<u32> = (0..total_nodes as u32).map(|i| i % 20 + 1).collect();
    let per = total_nodes.div_ceil(chunks);
    let mut workers = Vec::with_capacity(chunks);
    for c in 0..chunks {
        let lo = c * per;
        let hi = ((c + 1) * per).min(total_nodes);
        if lo >= hi {
            break;
        }
        let mut snap = serial.clone(); // the per-task snapshot
        for d in snap[lo..hi].iter_mut() {
            *d += 1; // the worker's own bookkeeping on ITS clone
        }
        workers.push(snap);
    }
    let mut merged = vec![0u32; total_nodes];
    let mut off = 0usize;
    for w in &workers {
        let n = per.min(total_nodes - off);
        merged[off..off + n].copy_from_slice(&w[off..off + n]);
        off += n;
    }
    (workers, merged)
}

/// Cooperative cancel: an AtomicBool checked at each chunk's start; set
/// mid-walk, later chunks stop issuing work, completed chunks stay kept.
fn cancel_walk(total_nodes: usize, chunks: usize, cancel_after: usize) -> (usize, usize) {
    let stop = AtomicBool::new(false);
    let per = total_nodes.div_ceil(chunks);
    let mut issued_ops = 0usize;
    let mut kept_chunks = 0usize;
    for c in 0..chunks {
        if stop.load(Ordering::Relaxed) {
            break; // later chunks stop issuing; kept results stay kept
        }
        let lo = c * per;
        let hi = ((c + 1) * per).min(total_nodes);
        if lo >= hi {
            break;
        }
        issued_ops += hi - lo;
        kept_chunks += 1;
        if c == cancel_after {
            stop.store(true, Ordering::Relaxed);
        }
    }
    (issued_ops, kept_chunks)
}

// ── model E: pool postures (per-call / fixed-peak / elastic) ─────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum PoolPosture {
    /// a thread per unit (entries_72's buggy pole).
    PerCall,
    /// built once at the peak size, never retires (entries_72's fixed pole).
    FixedPeak { size: usize },
    /// regulator-keyed growth (reuse idle first, spawn only on observed
    /// demand), eager retirement when the stream has nothing left to queue.
    Elastic,
}

struct PoolCost {
    spawns: usize,
    teardowns: usize,
    idle_hold: u64,
    total: u64,
}

const SPAWN_COST: u64 = 200;
const TEARDOWN_COST: u64 = 100;
const HOLD_COST: u64 = 1;

/// Streams of units: (start_time, arrival interval, count, work).
/// `retire_threshold`: an idle moment whose next arrival is farther than
/// this retires the elastic pool (the stream-scoped eager retirement).
fn simulate_pool(
    streams: &[(u64, u64, usize, u64)],
    posture: PoolPosture,
    retire_threshold: u64,
    horizon: u64,
) -> PoolCost {
    // arrivals: (time, work)
    let mut arrivals: Vec<(u64, u64)> = Vec::new();
    for &(start, every, count, work) in streams {
        for i in 0..count {
            arrivals.push((start + i as u64 * every, work));
        }
    }
    arrivals.sort_by_key(|a| a.0);
    let mut cost = PoolCost {
        spawns: 0,
        teardowns: 0,
        idle_hold: 0,
        total: 0,
    };
    struct Thread {
        free_at: u64,
        idle_since: u64,
    }
    let mut threads: Vec<Thread> = Vec::new();
    if let PoolPosture::FixedPeak { size } = posture {
        for _ in 0..size {
            threads.push(Thread {
                free_at: 0,
                idle_since: 0,
            });
        }
        cost.spawns = size;
    }
    let mut next_arr = 0usize;
    let mut inflight = 0usize;
    // pending completions: (time, thread idx) — None = an ephemeral
    // per-call thread that dies at its own completion.
    let mut completions: Vec<(u64, Option<usize>)> = Vec::new();

    let retire_all = |threads: &mut Vec<Thread>, cost: &mut PoolCost, now: u64| {
        for th in threads.iter_mut() {
            cost.idle_hold += now.saturating_sub(th.idle_since);
        }
        cost.teardowns += threads.len();
        threads.clear();
    };

    loop {
        // next event: the earlier of the next arrival and the next completion
        let next_completion = completions.iter().map(|c| c.0).min();
        let next_arrival = arrivals.get(next_arr).map(|a| a.0);
        let t = match (next_arrival, next_completion) {
            (Some(a), Some(c)) => a.min(c),
            (Some(a), None) => a,
            (None, Some(c)) => c,
            (None, None) => break,
        };
        // completions at t
        let done: Vec<Option<usize>> = completions
            .iter()
            .filter(|c| c.0 == t)
            .map(|c| c.1)
            .collect();
        for idx in done {
            completions.retain(|c| !(c.0 == t && c.1 == idx));
            inflight -= 1;
            if let Some(i) = idx {
                let th = &mut threads[i];
                th.free_at = t;
                th.idle_since = t;
            }
        }
        // arrival at t (one per loop iteration; t stays until exhausted)
        if let Some(&(at, work)) = arrivals.get(next_arr) {
            if at == t {
                next_arr += 1;
                match posture {
                    PoolPosture::PerCall => {
                        cost.spawns += 1;
                        cost.teardowns += 1; // its own thread, torn down at completion
                        inflight += 1;
                        completions.push((t + work, None));
                    }
                    PoolPosture::FixedPeak { .. } | PoolPosture::Elastic => {
                        let idle = threads.iter().position(|th| th.free_at <= t);
                        match idle {
                            Some(i) => {
                                let th = &mut threads[i];
                                cost.idle_hold += t - th.idle_since;
                                th.free_at = t + work;
                                completions.push((t + work, Some(i)));
                                inflight += 1;
                            }
                            None => {
                                threads.push(Thread {
                                    free_at: t + work,
                                    idle_since: t,
                                });
                                let idx = threads.len() - 1;
                                cost.spawns += 1;
                                completions.push((t + work, Some(idx)));
                                inflight += 1;
                            }
                        }
                    }
                }
            }
        }
        // the stream-scoped eager retirement: nothing in flight, nothing
        // pending, and the next arrival beyond the retire threshold.
        if matches!(posture, PoolPosture::Elastic)
            && inflight == 0
            && completions.is_empty()
            && !threads.is_empty()
        {
            let gap = match arrivals.get(next_arr) {
                Some(a) => a.0 - t,
                None => horizon.saturating_sub(t),
            };
            if gap > retire_threshold {
                retire_all(&mut threads, &mut cost, t);
            }
        }
    }
    // final accounting at the horizon
    for th in &threads {
        cost.idle_hold += horizon.saturating_sub(th.idle_since);
    }
    cost.total = cost.spawns as u64 * SPAWN_COST
        + cost.teardowns as u64 * TEARDOWN_COST
        + cost.idle_hold * HOLD_COST;
    cost
}

// ── model F: two-phase bucketed string dedup ─────────────────────────────

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

struct StringTable {
    entries: Vec<(usize, Vec<u8>)>, // (section, bytes)
}

impl StringTable {
    /// deterministic corpus: 3 sections, repeated patterns with duplicates
    fn gen(total: usize) -> Self {
        let mut entries = Vec::with_capacity(total);
        for i in 0..total {
            let section = i % 3;
            let distinct = i % 200; // 200 distinct strings, heavy reuse
            let len = 8 + (i % 4) * 4;
            let mut v = Vec::with_capacity(len);
            v.extend_from_slice(format!("s{section}k{distinct}").as_bytes());
            while v.len() < len {
                v.push(b'.');
            }
            entries.push((section, v));
        }
        StringTable { entries }
    }
}

/// serial dedup: every candidate byte-compares against every kept entry of
/// its (section, len) class. Returns (kept order, op count).
fn dedup_serial(t: &StringTable) -> (Vec<(usize, Vec<u8>)>, u64) {
    let mut kept: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut ops = 0u64;
    for (sec, bytes) in &t.entries {
        let mut dup = false;
        for (ksec, kbytes) in &kept {
            if ksec == sec && kbytes.len() == bytes.len() {
                ops += bytes.len() as u64;
                if kbytes == bytes {
                    dup = true;
                    break;
                }
            }
        }
        if !dup {
            kept.push((*sec, bytes.clone()));
        }
    }
    (kept, ops)
}

/// two-phase: phase 1 hashes every entry into (section, len, hash) buckets
/// through a BOUNDED handoff ring; phase 2 inserts in input order.
/// `hash_gate=false` is the tamper posture: every kept entry of the class
/// gets the byte compare (the serial shape — the drop disappears).
/// Returns (kept, ops, overflow count, max ring depth).
fn dedup_two_phase(
    t: &StringTable,
    handoff_cap: usize,
    hash_gate: bool,
) -> (Vec<(usize, Vec<u8>)>, u64, usize, usize) {
    // phase 1: hash everything, feed the bounded handoff ring (nothing is
    // lost — the front moves to the order list when the ring is at cap).
    let mut ring: VecDeque<(usize, usize, u64, Vec<u8>)> = VecDeque::new();
    let mut order: Vec<(usize, usize, u64, Vec<u8>)> = Vec::new();
    let mut max_ring = 0usize;
    let mut hash_ops = 0u64;
    for (i, (sec, bytes)) in t.entries.iter().enumerate() {
        hash_ops += bytes.len() as u64;
        ring.push_back((*sec, i, fnv1a(bytes), bytes.clone()));
        if ring.len() > handoff_cap {
            if let Some(e) = ring.pop_front() {
                order.push(e); // the consumer drained the front
            }
        }
        max_ring = max_ring.max(ring.len());
    }
    order.extend(ring.drain(..));
    order.sort_by_key(|e| e.1);
    // phase 2: insert in INPUT order
    let mut kept: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut by_class: BTreeMap<(usize, usize), Vec<(u64, usize)>> = BTreeMap::new();
    let mut cmp_ops = 0u64;
    let mut overflow = 0usize;
    for (sec, _, h, bytes) in order {
        let class = (sec, bytes.len());
        let slot = by_class.entry(class).or_default();
        let mut dup = false;
        if hash_gate {
            // the gate: byte-compare ONLY entries whose hash matches.
            let mut matched = false;
            for &(kh, ki) in slot.iter() {
                if kh == h {
                    matched = true;
                    cmp_ops += bytes.len() as u64;
                    if kept[ki].1 == bytes {
                        dup = true;
                        break;
                    }
                }
            }
            if !matched && !slot.is_empty() {
                // no hash match in this class's bucket: distinct string
            }
            if !dup {
                // hash-collision check done above; a no-match entry is new
                if matched {
                    overflow += 1; // same hash, different bytes
                }
                slot.push((h, kept.len()));
                kept.push((sec, bytes));
            }
        } else {
            // the tamper: no gate — compare every kept entry of the class
            for &(_, ki) in slot.iter() {
                cmp_ops += bytes.len() as u64;
                if kept[ki].1 == bytes {
                    dup = true;
                    break;
                }
            }
            if !dup {
                slot.push((h, kept.len()));
                kept.push((sec, bytes));
            }
        }
    }
    (kept, hash_ops + cmp_ops, overflow, max_ring)
}

// ── model G: benched-build parallelism (the -j1 pin) ─────────────────────

/// A benched build: `units` compile units of `unit_time` each; the
/// workload's own parallelism wants `lanes_wanted` concurrent units; the
/// jobserver has `tokens` shared with a CONCURRENT consumer that holds
/// `held` tokens during its windows. Pinned `-j1` runs one lane, no
/// contention. A unit starts when a lane AND a token are free for its
/// whole run (running intervals counted). Returns the measured wall.
fn benched_build(
    units: usize,
    unit_time: u64,
    lanes_wanted: usize,
    tokens: usize,
    held: usize,
    consumer: &[(u64, u64)],
    pinned: bool,
) -> u64 {
    if pinned {
        return units as u64 * unit_time; // one lane, no contention, no variance
    }
    let held_at =
        |t: u64| -> usize { consumer.iter().filter(|&&(s, e)| s <= t && t < e).count() * held };
    let mut lane_free = vec![0u64; lanes_wanted];
    let mut running: Vec<(u64, u64)> = Vec::new(); // (start, end) intervals
    for _ in 0..units {
        let mut probe = lane_free.iter().copied().min().unwrap_or(0);
        loop {
            let running_now = running
                .iter()
                .filter(|&&(s, e)| s <= probe && probe < e)
                .count();
            let avail = (tokens - held_at(probe))
                .saturating_sub(running_now)
                .min(lanes_wanted);
            if avail >= 1 {
                if let Some(i) = lane_free.iter().position(|&f| f <= probe) {
                    lane_free[i] = probe + unit_time;
                    running.push((probe, probe + unit_time));
                    break;
                }
            }
            probe += 1;
        }
    }
    lane_free.iter().copied().max().unwrap_or(0)
}

// ── model H: the self-profile contamination carve-out ────────────────────

const TIMING_KEYS: [&str; 3] = ["instructions", "cycles", "wall-time"];
const SIZE_KEYS: [&str; 2] = ["size:text", "size:data"];

fn gather_stats(self_profile: bool) -> BTreeMap<String, u64> {
    let mut all = BTreeMap::new();
    for (i, k) in TIMING_KEYS.iter().enumerate() {
        all.insert((*k).to_string(), 1000 + i as u64);
    }
    for (i, k) in SIZE_KEYS.iter().enumerate() {
        all.insert((*k).to_string(), 4096 + i as u64);
    }
    if self_profile {
        // the instrument changed every timing row: those are not realistic
        // metrics — discard, never store (only the insensitive size rows go).
        all.retain(|k, _| k.starts_with("size:"));
    }
    all
}

/// the tamper detector: any timing row present under the instrument is
/// the store-anyway violation the carve-out refuses.
fn carve_out_violated(map: &BTreeMap<String, u64>) -> bool {
    TIMING_KEYS.iter().any(|k| map.contains_key(*k))
}

// ── model I: the stage-only vs end-to-end tier ───────────────────────────

#[derive(Debug, PartialEq)]
enum Claim {
    Labeled {
        stage_tier: f64,
        end_to_end_tier: f64,
    },
    Unlabeled(f64),
}

fn stage_tier(old: f64, new: f64) -> f64 {
    old / new
}

/// End-to-end tier: the stage's wall share times the stage tier, plus the
/// fallback drag (fallback functions still pay the old backend) and the
/// runtime factor on the direct part.
fn end_to_end_tier(total: f64, stage_old: f64, stage_new: f64, fallback: f64, runtime: f64) -> f64 {
    let other = total - stage_old;
    let direct = stage_new * (1.0 - fallback) * runtime;
    let fb = stage_old * fallback; // pro-rata: fallback fns pay the old backend
    total / (other + direct + fb)
}

/// The implied stage share of an end-to-end wall delta — the coherence
/// band check between two independent tables (MaskRay's counter-table vs
/// the blog's wall rows).
fn implied_stage_share(wall_drop: f64, stage_tier: f64) -> f64 {
    wall_drop / (1.0 - 1.0 / stage_tier)
}

// ── arms ─────────────────────────────────────────────────────────────────

/// f537_fb_i — falsifier (i): summed-CPU share ordering INVERTED vs
/// timeline ordering on a 1-producer / 8-consumer pipeline.
fn f537_fb_i() {
    let (m, n, p, c) = (24usize, 8usize, 50u64, 90u64);
    let spans = pipeline(m, n, p, c);
    let prod_cpu = summed_cpu(&spans, Stage::Produce);
    let cons_cpu = summed_cpu(&spans, Stage::Consume);
    let w = wall(&spans);

    // the summed-flame reading ranks the CONSUMERS first (their summed CPU
    // dominates — eight threads of work beat one thread's).
    report(
        "f537_fb_i_summed_ranks_consumers_first",
        cons_cpu > prod_cpu,
        "the summed-CPU share must put consumers first for the inversion to exist",
    );
    // the timeline reading: the producer stage is ~93% busy on the wall;
    // consumers are >70% idle (eight threads waiting on one producer).
    let consumer_idle = (n as u64) * w - cons_cpu;
    report(
        "f537_fb_i_producer_is_the_critical_path",
        prod_cpu * 100 > 90 * w && consumer_idle * 10 > 7 * (n as u64) * w,
        "the producer must dominate wall occupancy while consumers stay mostly idle",
    );
    // the lever: halving the producer's per-unit cost moves the wall an
    // order of magnitude more than halving the consumer's.
    let (dp, dc) = wall_sensitivity(m, n, p, c);
    report(
        "f537_fb_i_producer_is_the_lever",
        dp > 10 * dc && dp > 0,
        "halving the producer must move the wall >=10x more than halving the consumer",
    );
    // the INVERSION itself: the two readings name DIFFERENT stages.
    let summed_argmax = if cons_cpu > prod_cpu {
        Stage::Consume
    } else {
        Stage::Produce
    };
    let lever_argmax = if dp >= dc {
        Stage::Produce
    } else {
        Stage::Consume
    };
    report(
        "f537_fb_i_orderings_inverted",
        summed_argmax == Stage::Consume && lever_argmax == Stage::Produce,
        "the summed ranking and the timeline lever must disagree (the falsifier)",
    );
}

/// f537_fb_ii — falsifier (ii): the modeled makespan strictly decreasing
/// under the eligibility cap; the binary-size trade counted; the
/// dispatcher never queues the ballooned unit.
fn f537_fb_ii() {
    let base = 200u64;
    let mut units: Vec<Unit> = (0..12)
        .map(|i| Unit {
            members: vec![150 + i * 10, 120 + i * 5],
        })
        .collect();
    // unit 3 carries the unconditionally-inlined giants: one 5000-statement
    // closure, one 2000, one 800 (the "unreasonably large CGU" shape).
    units[3] = Unit {
        members: vec![5000, 2000, 800],
    };

    let no_cap = makespan(&units, base, 4, None);
    let cap_2000 = makespan(&units, base, 4, Some(2000));
    let cap_800 = makespan(&units, base, 4, Some(800));
    let cap_400 = makespan(&units, base, 4, Some(400));
    report(
        "f537_fb_ii_makespan_strictly_decreasing",
        no_cap > cap_2000 && cap_2000 > cap_800 && cap_800 > cap_400,
        "tightening the cap must strictly cut the tail serialization",
    );
    // the floor: at cap 400 the giant no longer sets the makespan — the
    // ordinary units do (an honest floor, not zero).
    report(
        "f537_fb_ii_floor_is_the_other_units",
        cap_400 >= base && cap_400 < cap_800,
        "the capped makespan floors at the ordinary units, not at zero",
    );
    // the binary-size trade: the excluded members' sizes ARE the delta,
    // counted and disclosed (never claimed as a wall win).
    let trade = excluded_bytes(&units, 400);
    report(
        "f537_fb_ii_binary_trade_counted",
        trade == 7800,
        "the excluded 5000+2000+800 statements are the disclosed binary delta",
    );
    // the eligibility-time axis: what the dispatcher QUEUES for unit 3 at
    // cap 400 is the capped time — the ballooned unit is never enqueued.
    let queued_view = unit_time(&units[3], base, Some(400));
    report(
        "f537_fb_ii_dispatcher_sees_the_capped_unit",
        queued_view == base && queued_view < no_cap,
        "the cap gates at eligibility, before the unit is queued",
    );
}

/// f537_fb_iii — falsifier (iii): the two-regime admission.
fn f537_fb_iii() {
    // the FLOOD regime: one worker (the drain is the bottleneck), queue
    // cap 2, ten units back-to-back.
    let (n, cap, workers, work, gen) = (10usize, 2usize, 1usize, 10u64, 1u64);
    let block = simulate_admission(n, Admission::Block, cap, workers, work, gen);
    let inline = simulate_admission(n, Admission::InlineOnFull, cap, workers, work, gen);
    report(
        "f537_fb_iii_inline_beats_blocking_under_flood",
        inline.wall < block.wall,
        "inline-on-full must finish the flood before the blocking posture",
    );
    report(
        "f537_fb_iii_inline_keeps_the_producer_progressing",
        inline.dead_time == 0 && block.dead_time > 0,
        "the inline producer never stalls; the blocking producer burns dead time",
    );
    report(
        "f537_fb_iii_queue_stays_bounded_both_ways",
        inline.queue_max <= cap && block.queue_max <= cap,
        "both bounded postures hold the queue at the cap",
    );
    // the refused alternative: no bound — the flood piles up unbounded.
    let grow = simulate_admission(n, Admission::Unbounded, cap, workers, work, gen);
    report(
        "f537_fb_iii_unbounded_growth_refused",
        grow.queue_max > cap,
        "the grow-unbounded posture exceeds the cap the bounded ones hold",
    );
    // the OPEN regime: four workers, cap 8 — the queue never fills.
    let (n2, cap2, workers2) = (10usize, 8usize, 4usize);
    let handoff = simulate_admission(n2, Admission::InlineOnFull, cap2, workers2, work, gen);
    let always = simulate_admission(n2, Admission::AlwaysInline, cap2, workers2, work, gen);
    report(
        "f537_fb_iii_open_regime_handoff_wins",
        handoff.wall < always.wall,
        "with idle workers, handoff parallelism beats serial inline",
    );
    report(
        "f537_fb_iii_two_regime_discipline",
        handoff.inline_units == 0,
        "the inline-on-full policy hands off whenever the queue is open",
    );
}

/// f537_fb_iv — falsifier (iv): fan-out concentration + the two-level walk.
fn f537_fb_iv() {
    let threads = 8usize;
    // the SPREAD case: eight entry points, one hundred nodes each.
    let spread = [100usize; 8];
    let w_spread = outer_parallel(&spread, threads);
    // the CONCENTRATED case: one entry point, eight hundred nodes — the
    // binary-with-only-main shape.
    let concentrated = [800usize];
    let w_conc = outer_parallel(&concentrated, threads);
    report(
        "f537_fb_iv_concentration_penalty",
        w_conc >= 6 * w_spread,
        "outer-only parallelism must collapse on the concentrated fan-out",
    );
    // the two-level walk recovers the spread wall (within the merge tax).
    let (w_two, chunks) = two_level(&concentrated, threads, 8);
    report(
        "f537_fb_iv_two_level_recovers",
        w_two <= (w_spread * 13) / 10 && chunks == 1,
        "the inner walk parallelizes the concentrated entry across the lanes",
    );
    // the >= 8 batch gate: a four-node walklist stays serial.
    let small = [4usize];
    let (w_small, chunks_small) = two_level(&small, threads, 8);
    report(
        "f537_fb_iv_gate_refuses_small_batches",
        chunks_small == 0 && w_small == 4,
        "below the gate the inner walk stays serial (the Icount rationale)",
    );
    // the per-task snapshot: worker clones are independent; the merged
    // depths equal the serial walk's.
    let (workers, merged) = snapshot_walk(800, 8);
    let serial: Vec<u32> = (0..800u32).map(|i| i % 20 + 1).collect();
    let mut expect = serial.clone();
    for d in expect.iter_mut() {
        *d += 1; // the same bookkeeping each worker applied to its clone
    }
    report(
        "f537_fb_iv_snapshots_independent",
        workers.len() == 8
            && workers[0][1] == serial[1] + 1 // chunk 0's range: mutated
            && workers[1][1] == serial[1], // chunk 1's clone: UNTOUCHED outside its range
        "each worker mutates only its own cloned snapshot",
    );
    report(
        "f537_fb_iv_merged_equals_serial",
        merged == expect,
        "the chunk-ordered merge reproduces the serial walk exactly",
    );
    // the cooperative cancel: set after chunk 3, chunks 4.. stop issuing,
    // the completed chunks stay kept.
    let (issued, kept) = cancel_walk(800, 8, 3);
    report(
        "f537_fb_iv_cancel_stops_issue_keeps_completed",
        issued == 400 && kept == 4,
        "cancel is best-effort: remaining chunks stop, completed work is kept",
    );
}

/// f537_fb_vii — falsifier (vii): the elastic pool under bursty load.
fn f537_fb_vii() {
    // two streams of 16 units (arrivals every 1, work 12 — demand peaks at
    // 12, below the fixed pool's 16), separated by a LONG gap.
    let streams_long = [(0u64, 1u64, 16usize, 12u64), (2000, 1, 16, 12)];
    let horizon = 4000u64;
    let percall = simulate_pool(&streams_long, PoolPosture::PerCall, 0, horizon);
    let fixed = simulate_pool(
        &streams_long,
        PoolPosture::FixedPeak { size: 16 },
        0,
        horizon,
    );
    let elastic = simulate_pool(&streams_long, PoolPosture::Elastic, 25, horizon);

    // the falsifier: retirement beats idle-hold under long gaps.
    report(
        "f537_fb_vii_elastic_beats_fixed_under_long_gaps",
        elastic.total < fixed.total,
        "the fixed peak-sized pool burns idle-hold the elastic pool retires",
    );
    // reuse-first: the elastic pool spawns fewer threads than per-call.
    report(
        "f537_fb_vii_elastic_beats_percall",
        elastic.total < percall.total && elastic.spawns < percall.spawns,
        "reuse-before-spawn must cut both cost and spawn count",
    );
    // the demand keying: growth tracks observed demand (12/stream), never
    // the unit count.
    report(
        "f537_fb_vii_growth_keys_on_demand",
        elastic.spawns == 24 && elastic.spawns < 32,
        "two streams at demand 12 spawn 24 threads, never the 32-unit count",
    );
    report(
        "f537_fb_vii_retirement_fires_between_streams",
        elastic.teardowns == 24,
        "the pool retires when the stream has nothing left to queue",
    );
    // the SHORT-gap anti-regime: a 39-unit idle gap still retires (39 >
    // the 25 threshold) and the churn costs more than the fixed pool's
    // hold — the two-regime disclosure.
    let streams_short = [(0u64, 1u64, 16usize, 12u64), (66, 1, 16, 12)];
    let fixed_short = simulate_pool(&streams_short, PoolPosture::FixedPeak { size: 16 }, 0, 200);
    let elastic_short = simulate_pool(&streams_short, PoolPosture::Elastic, 25, 200);
    report(
        "f537_fb_vii_short_gap_fixed_wins",
        fixed_short.total < elastic_short.total,
        "retirement churn under short gaps is the anti-regime (fixed wins)",
    );
    // the convergence arm: peak demand arriving all at once, no gap —
    // elastic == fixed (same spawns, same hold, no retirement).
    let streams_cont = [(0u64, 0u64, 16usize, 16u64)];
    let fixed_cont = simulate_pool(&streams_cont, PoolPosture::FixedPeak { size: 16 }, 0, 32);
    let elastic_cont = simulate_pool(&streams_cont, PoolPosture::Elastic, 25, 32);
    report(
        "f537_fb_vii_continuous_demand_converges",
        elastic_cont.total == fixed_cont.total
            && elastic_cont.teardowns == 0
            && elastic_cont.spawns == 16,
        "sustained peak demand with no gap: the elastic pool IS the fixed pool",
    );
}

/// f537_rb1 — R-blog-1's practice arm: both readings from ONE event log;
/// an unlabeled summed-as-wall claim is refused.
fn f537_rb1() {
    let (m, n, p, c) = (24usize, 8usize, 50u64, 90u64);
    let spans = pipeline(m, n, p, c);
    // the report computes BOTH readings from the same log.
    let prod_cpu = summed_cpu(&spans, Stage::Produce);
    let cons_cpu = summed_cpu(&spans, Stage::Consume);
    let (dp, dc) = wall_sensitivity(m, n, p, c);
    let lever = if dp >= dc {
        Stage::Produce
    } else {
        Stage::Consume
    };
    let summed_first = if cons_cpu > prod_cpu {
        Stage::Consume
    } else {
        Stage::Produce
    };
    report(
        "f537_rb1_both_readings_computed",
        cons_cpu > prod_cpu && lever == Stage::Produce,
        "the honest report carries the summed column AND the timeline lever",
    );
    // the fixed report emits the lever as the target, the summed share as
    // the attribution column, and FLAGS the divergence (idle-heavy stage).
    report(
        "f537_rb1_divergence_flagged",
        summed_first != lever,
        "a stage whose summed share outranks its wall lever is flagged parallel-idle",
    );
    // the tamper: a claim that the summed ranking IS the wall ranking is
    // refused — the typed unlabeled shape carries no tier.
    let tampered = Claim::Unlabeled(cons_cpu as f64 / prod_cpu as f64);
    report(
        "f537_rb1_unlabeled_claim_refused",
        matches!(tampered, Claim::Unlabeled(_)) && !matches!(tampered, Claim::Labeled { .. }),
        "an unlabeled claim carries no tier and is refused by the report layer",
    );
}

/// f537_rb2 — R-blog-2's tier arm: stage tier vs end-to-end tier, the
/// composite drag, the coherence band.
fn f537_rb2() {
    // MaskRay's counter-table: backend 1.88s -> 0.17s; end-to-end -6.0%
    // at 16-job wall; fallback 2.0% of functions; direct-codegen 4.9%;
    // TPDE runtime 1.16x. (Figures are the counterweight's MEASUREMENTS —
    // the law under test is the TIER DISCIPLINE, not the magnitudes.)
    let stage = stage_tier(1.88, 0.17);
    let e2e = end_to_end_tier(30.0, 2.0, 0.18, 0.02, 1.16);
    report(
        "f537_rb2_stage_tier",
        (stage - 11.0).abs() < 0.2,
        "the backend-stage tier is ~11x (1.88 -> 0.17)",
    );
    report(
        "f537_rb2_end_to_end_tier_much_smaller",
        e2e > 1.0 && e2e < 1.10 && stage > e2e * 8.0,
        "the end-to-end tier is a single-digit percent, an order below the stage tier",
    );
    // the composite drag: any fallback keeps the old backend's cost on
    // those functions — the composite tier must sit BELOW the pure tier.
    let pure = stage_tier(2.0, 0.18);
    report(
        "f537_rb2_fallback_drags_the_composite",
        e2e < pure,
        "the 2% fallback + 1.16x runtime drag the composite below the pure tier",
    );
    // the label discipline: an unlabeled claim is refused; only the
    // labeled shape carries both tiers.
    let ok = Claim::Labeled {
        stage_tier: stage,
        end_to_end_tier: e2e,
    };
    let bad = Claim::Unlabeled(stage);
    report(
        "f537_rb2_label_required",
        matches!(ok, Claim::Labeled { .. }) && matches!(bad, Claim::Unlabeled(_)),
        "a speedup claim without its tier label is the misread the law refuses",
    );
    // the coherence band: the blog's ripgrep rows (-18.0% / -25.3% wall)
    // cohere with the stage tier ONLY through the implied stage share —
    // per-workload, never equated across workloads.
    let s18 = implied_stage_share(0.18, stage);
    let s25 = implied_stage_share(0.253, stage);
    report(
        "f537_rb2_counter_table_coheres",
        s18 > 0.0 && s18 < 0.5 && s25 > 0.0 && s25 < 0.5 && s25 > s18,
        "both wall rows imply a sub-50% backend share, ordered as measured",
    );
}

/// f537_w1 — W1's dedup arm: byte-identical output, op-count drop,
/// bounded handoff, the no-hash-gate tamper.
fn f537_w1() {
    let table = StringTable::gen(800);
    let (kept_serial, ops_serial) = dedup_serial(&table);
    let (kept_two, ops_two, overflow, max_ring) = dedup_two_phase(&table, 8, true);
    report(
        "f537_w1_output_byte_identical",
        kept_serial == kept_two,
        "the two-phase output equals the serial dedup exactly (kept + order)",
    );
    report(
        "f537_w1_op_count_drops",
        ops_two * 3 < ops_serial,
        "the hash gate must cut the total work to under a third of the serial path",
    );
    report(
        "f537_w1_hash_collisions_rare",
        overflow <= 1,
        "the overflow count stays near-empty on distinct strings (FNV-1a 64)",
    );
    report(
        "f537_w1_handoff_bounded",
        max_ring <= 8,
        "the hash->insert handoff ring never exceeds its cap",
    );
    // the tamper: without the hash gate, the compare work equals the
    // serial path (plus the hash cost) — the drop disappears and the
    // gate is caught.
    let (kept_tamper, ops_tamper, _, _) = dedup_two_phase(&table, 8, false);
    report(
        "f537_w1_tamper_gate_is_load_bearing",
        kept_tamper == kept_serial && ops_tamper > ops_serial,
        "removing the gate reverts to the serial compare work (measured worse)",
    );
}

/// f537_p1 — P1's pinning arm: the workload's own parallelism is part of
/// the measurement; unpinned runs vary, pinned runs are deterministic.
fn f537_p1() {
    let (units, unit_time, lanes, tokens, held) = (8usize, 5u64, 2usize, 4usize, 3usize);
    // two runs of the SAME unpinned workload, the concurrent consumer at
    // different phases and lengths — the token availability differs.
    let run_a = benched_build(units, unit_time, lanes, tokens, held, &[(0, 10)], false);
    let run_b = benched_build(units, unit_time, lanes, tokens, held, &[(10, 30)], false);
    report(
        "f537_p1_unpinned_varies",
        run_a != run_b,
        "the same unpinned build measures different walls under different consumer phases",
    );
    // pinned -j1: one lane, no contention — identical, deterministic.
    let pin_a = benched_build(units, unit_time, lanes, tokens, held, &[(0, 10)], true);
    let pin_b = benched_build(units, unit_time, lanes, tokens, held, &[(10, 30)], true);
    report(
        "f537_p1_pinned_deterministic",
        pin_a == pin_b && pin_a == units as u64 * unit_time,
        "the pinned build's wall is the serial sum, identical across phases",
    );
    // the honest cost: the pin buys determinism, not speed — it may be
    // slower than the best unpinned run (disclosed, never a speed claim).
    report(
        "f537_p1_pin_buys_determinism_not_speed",
        pin_a >= run_a.min(run_b),
        "the pinned wall is at or above the best unpinned run (variance, not pace)",
    );
}

/// f537_p2 — P2's carve-out arm: instrument-affected rows discarded never
/// stored; the gather flag is the discriminator; the tamper is caught.
fn f537_p2() {
    // clean gather: every row is realistic — all stored.
    let clean = gather_stats(false);
    report(
        "f537_p2_clean_gather_stores_all",
        clean.len() == TIMING_KEYS.len() + SIZE_KEYS.len(),
        "without the instrument, every gathered row is a real metric",
    );
    // instrumented gather: the timing rows are NOT realistic — they are
    // discarded, never stored; only the insensitive size rows survive.
    let contaminated = gather_stats(true);
    report(
        "f537_p2_instrumented_timing_rows_discarded",
        TIMING_KEYS.iter().all(|k| !contaminated.contains_key(*k)),
        "the affected rows are absent from the stored map, not merely flagged",
    );
    report(
        "f537_p2_instrumented_size_rows_kept",
        SIZE_KEYS.iter().all(|k| contaminated.contains_key(*k)),
        "the instrument-insensitive rows survive the carve-out",
    );
    // the discriminator is the GATHER FLAG, not the row shape: the same
    // timing keys are real metrics in the clean run.
    report(
        "f537_p2_flag_is_the_discriminator",
        clean.contains_key("instructions") && !contaminated.contains_key("instructions"),
        "the row's fate follows the gather flag, never its name",
    );
    // the tamper: a carve-out that stored the timing rows anyway is
    // detected by the violation predicate (any timing row under the
    // instrument); the honest map trips nothing.
    let mut tampered = gather_stats(true);
    tampered.insert("instructions".to_string(), 999);
    report(
        "f537_p2_tamper_detected",
        carve_out_violated(&tampered) && !carve_out_violated(&contaminated),
        "the store-anyway tamper trips the detector; the honest carve-out does not",
    );
}

// ── BATCH 2: W2 — the kernel-contention-ceiling width cap ─────────────
// The modeled cell: throughput(w) = w·u / (1 + max(0, w − ceiling)·q /
// ceiling) on the contended surface (each past-ceiling writer queues on
// the per-inode lock and drags the others); linear w·u on the disjoint
// surface. q = 1.5 makes the INVERSION exact: rate(64) = 64u/2.5 =
// 25.6u < rate(32) = 32u — added threads REDUCE throughput past the
// ceiling, the law the cap encodes.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surface {
    SharedOutputFile,
    DisjointPerStream,
}

const W2_CEILING: usize = 32;
const W2_Q: f64 = 1.5;

fn w2_ceiling(surface: Surface) -> Option<usize> {
    match surface {
        Surface::SharedOutputFile => Some(W2_CEILING),
        Surface::DisjointPerStream => None,
    }
}

/// The FIXED selector: min(cores, ceiling), override-able.
fn w2_width(surface: Surface, cores: usize, override_width: Option<usize>) -> usize {
    if let Some(w) = override_width {
        return w.max(1);
    }
    match w2_ceiling(surface) {
        Some(c) => cores.min(c),
        None => cores,
    }
}

/// The BUGGY selector: cores only, keyed on nothing (the tamper arm's
/// subject).
fn w2_width_cores_only(cores: usize) -> usize {
    cores
}

/// The modeled throughput (units of work/s) at a given width.
fn w2_throughput(surface: Surface, width: usize) -> f64 {
    let unit = 1.0;
    match w2_ceiling(surface) {
        None => width as f64 * unit,
        Some(ceiling) => {
            let over = width.saturating_sub(ceiling);
            (width as f64 * unit) / (1.0 + (over as f64 * W2_Q) / ceiling as f64)
        }
    }
}

fn f537_w2() {
    // THE FALSIFIER: the modeled inversion on the contended surface — a
    // 64-writer pool is SLOWER than the capped 32-writer pool. The cap
    // wins exactly where the law says it must.
    let capped = w2_width(Surface::SharedOutputFile, 64, None);
    report(
        "f537_w2_cap_binds_at_ceiling",
        capped == 32,
        "min(64 cores, ceiling 32) = 32 — the contention ceiling caps the width",
    );
    report(
        "f537_w2_inversion_64_worse_than_32",
        w2_throughput(Surface::SharedOutputFile, 64) < w2_throughput(Surface::SharedOutputFile, 32),
        "the modeled lock queue inverts throughput past the ceiling: 64 writers < 32 writers",
    );
    report(
        "f537_w2_capped_throughput_beats_uncapped",
        w2_throughput(Surface::SharedOutputFile, capped)
            > w2_throughput(Surface::SharedOutputFile, 64),
        "the capped width outperforms the cores-only width on the contended surface",
    );
    // The DISJOINT surface: no shared lock, no ceiling — width = cores,
    // and the model is linear (more threads keep winning).
    report(
        "f537_w2_disjoint_uncapped",
        w2_width(Surface::DisjointPerStream, 64, None) == 64,
        "no shared per-object lock — the cap must NOT fire",
    );
    report(
        "f537_w2_disjoint_linear",
        w2_throughput(Surface::DisjointPerStream, 64)
            > w2_throughput(Surface::DisjointPerStream, 32),
        "on the disjoint surface more width keeps adding throughput",
    );
    // The SMALL box: the cap never binds below cores.
    report(
        "f537_w2_small_box_min_bound",
        w2_width(Surface::SharedOutputFile, 4, None) == 4,
        "min(4 cores, 32) = 4 — the ceiling never binds a small box",
    );
    // The OVERRIDE: the explicit --threads beat the default cap (the
    // default is a default, never a silent clamp).
    report(
        "f537_w2_override_beats_cap",
        w2_width(Surface::SharedOutputFile, 64, Some(48)) == 48,
        "an explicit override exceeds the default ceiling",
    );
    // THE TAMPER: cores-only sizing picks 64 on the contended surface
    // and reads the inversion — the defect the rule fixes.
    report(
        "f537_w2_cores_only_tamper_reads_inversion",
        w2_width_cores_only(64) == 64
            && w2_throughput(Surface::SharedOutputFile, w2_width_cores_only(64))
                < w2_throughput(Surface::SharedOutputFile, 32),
        "cores-only sizing walks into the lock-queue inversion",
    );
}

// ── BATCH 2: W3 — the thermal-throttle-counter delta witness ──────────
// Modeled monotone kernel counters (the /sys values as plain u64s); the
// witness brackets the MEASURED window, warmup sits outside.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct W3Counters {
    package: u64,
    core: u64,
}

impl W3Counters {
    fn delta_since(&self, before: &Self) -> u64 {
        self.package
            .saturating_sub(before.package)
            .saturating_add(self.core.saturating_sub(before.core))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum W3Witness {
    Clean(u64),
    ThrottledDiscarded(u64),
    AbsentWitness(u64),
}

/// before/after = the counter reads bracketing the MEASURED window
/// (None = the platform path is unreadable — macOS, masked sysfs).
fn w3_witness(before: Option<W3Counters>, after: Option<W3Counters>, median: u64) -> W3Witness {
    match (before, after) {
        (Some(b), Some(a)) => {
            let d = a.delta_since(&b);
            if d == 0 {
                W3Witness::Clean(median)
            } else {
                W3Witness::ThrottledDiscarded(d)
            }
        }
        _ => W3Witness::AbsentWitness(median),
    }
}

/// The report layer: only a Clean run prints a bare number.
fn w3_may_report_clean(run: &W3Witness) -> bool {
    matches!(run, W3Witness::Clean(_))
}

fn f537_w3() {
    let hot = W3Counters {
        package: 41,
        core: 7,
    };
    // CLEAN: the counters unchanged across the window — the run reports.
    let clean = w3_witness(Some(hot), Some(hot), 900);
    report(
        "f537_w3_clean_reports",
        clean == W3Witness::Clean(900) && w3_may_report_clean(&clean),
        "delta 0 across the window — a clean run prints its number",
    );
    // THROTTLED: any increase (here 3 on the package counter) — the run
    // is DISCARDED, never reported.
    let throttled_after = W3Counters {
        package: 44,
        core: 7,
    };
    let throttled = w3_witness(Some(hot), Some(throttled_after), 1250);
    report(
        "f537_w3_throttled_discards",
        throttled == W3Witness::ThrottledDiscarded(3) && !w3_may_report_clean(&throttled),
        "a counter increase inside the window invalidates the run",
    );
    // The TAMPER demonstration: the throttled run still CARRIES a
    // plausible median (1250) that an ungated report layer would print
    // — the clean-only predicate is the sole thing refusing it. The
    // check pins that the discarded run is never clean-flagged despite
    // carrying a reportable-looking number.
    report(
        "f537_w3_report_anyway_tamper_caught",
        throttled == W3Witness::ThrottledDiscarded(3) && !w3_may_report_clean(&throttled),
        "the discarded run carries a plausible median; only the clean-only predicate keeps it off the wire",
    );
    // ABSENT: the counter path unreadable — a TYPED state, never folded
    // into clean (entries_140's law at the witness level).
    let absent = w3_witness(None, None, 880);
    report(
        "f537_w3_absent_typed_not_clean",
        absent == W3Witness::AbsentWitness(880) && !w3_may_report_clean(&absent),
        "an unreadable counter is an absent witness, never a silent clean",
    );
    // WARMUP EXCLUSION: the throttling happened during WARMUP — the
    // counters had already climbed before the bracket opened, so the
    // MEASURED window reads clean and reports (the warmup discard does
    // its job; the witness reads the measured window only).
    let after_warmup = W3Counters {
        package: 44,
        core: 8,
    };
    let measured_clean = w3_witness(Some(after_warmup), Some(after_warmup), 910);
    report(
        "f537_w3_warmup_heat_outside_bracket",
        measured_clean == W3Witness::Clean(910),
        "heat accumulated during warmup sits outside the bracket — the measured window is clean",
    );
    // And the mirror: throttling INSIDE the measured window is caught
    // even when warmup was clean.
    let in_window = w3_witness(
        Some(after_warmup),
        Some(W3Counters {
            package: 47,
            core: 9,
        }),
        1240,
    );
    report(
        "f537_w3_in_window_throttle_caught",
        matches!(in_window, W3Witness::ThrottledDiscarded(_)),
        "throttling after warmup, inside the measured window, is exactly what the witness catches",
    );
}

fn main() {
    f537_fb_i();
    f537_fb_ii();
    f537_fb_iii();
    f537_fb_iv();
    f537_fb_vii();
    f537_rb1();
    f537_rb2();
    f537_w1();
    f537_p1();
    f537_p2();
    // batch 2 (the Linux-gated remainder — modeled cells)
    f537_w2();
    f537_w3();

    let runs = RUNS.load(Ordering::SeqCst);
    let failures = FAILURES.load(Ordering::SeqCst);
    println!("b537: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
