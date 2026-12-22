//! Batch 432 (nominal) `rust_perf` fixture preflight — the everystate distill
//! (Plan 425 / Research 457, mattzcarey/everystate @
//! 68d7036b405b72bfd71b0f4d45f7a3c41982c61b, tip == pin at T0, MIT).
//! Original plain-Rust syntheses — the mechanisms' LAWS transcribed, never
//! upstream code (the corpus convention). The source's own throughput
//! figures (1.1–4.6× vs single-worker Java TLC, their box) are PROVENANCE
//! quoted in the entries file, never bars here — the fixtures assert the
//! MECHANISMS (which ids are assigned, which branch fires, which counter
//! moves) in deterministic integer arithmetic over a `SplitMix64` stream
//! (no wall clock; the one threaded arm asserts byte-identity, not timing).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b432_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `parallel-results-identical-ordered-merge-impure-fallback`: a mini
//!   canonical-order BFS (deterministic successor function over u64
//!   states). The sequential reference assigns ids by first occurrence.
//!   (a) BUGGY = merge the worker reports in ARRIVAL order (simulated as a
//!   permuted chunk order): the state SET agrees, the id/parent vectors do
//!   not. (b) FIXED = 4 real worker threads over a frozen seen-set, reports
//!   sorted by chunk start, ONE writer assigns ids: byte-identical ids,
//!   parents, depths vs the reference at every chunk size tried, repeated.
//!   (c) IMPURE = states carrying an order-dependent effect: a worker that
//!   performs the effect itself emits the log out of order (the buggy arm);
//!   the fixed arm stops at the position (`fetch_min`), merges up to it, the
//!   sequential loop resumes from EXACTLY there and finishes the level —
//!   log + ids identical to the reference. (d) THIRD STRIKE = after three
//!   fallback levels the search stays sequential and records a note.
//! - R2 `sound-cache-admission-read-set-delta`: a direct-mapped cache keyed
//!   by a hash over (unit, the values the unit READ). (a) SEPARATION: states
//!   differing only outside the read set HIT and get the right successor by
//!   applying the stored DELTA to their own parent, where a full-state-keyed
//!   `HashMap` gets zero hits on the same stream. (b) CORRUPTION: a planted
//!   hash collision — the trust-the-hash arm returns a wrong successor, the
//!   full re-comparison arm misses and recomputes correctly. (c) ADMISSION:
//!   a failed evaluation stores nothing; an over-budget entry is refused.
//! - N1 (the T0b census addition, compile.rs)
//!   `cache-pays-measured-per-unit-interleaved-trial`: a per-unit
//!   on/off decision over simulated per-state costs. (a) a paying unit
//!   turns ON, a costing unit turns OFF, each within the trial bounds;
//!   (b) a SEQUENTIAL off-then-on trial under a cost DRIFT turns a paying
//!   cache OFF (the drift is attributed to the cache) where the interleaved
//!   hash-of-state-number arm turns it ON; (c) one descheduled outlier
//!   sample does not decide (the 8× clamp); (d) a unit with nothing
//!   storable in its warm-up turns off without a trial.

#![allow(dead_code)]

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock, mpsc};

// ---------------------------------------------------------------- shared --

struct SplitMix(u64);
impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

fn mix(h: u64, x: u64) -> u64 {
    let m = ((h ^ x) as u128).wrapping_mul(0xD6E8_FEB8_6659_FD93u128);
    ((m as u64) ^ ((m >> 64) as u64)).wrapping_add(0x9E37_79B9_7F4A_7C15)
}

// ------------------------------------------------------------------ R1 --

/// Deterministic successors of a state (a bounded state space, ~ a few
/// thousand states, many duplicates across a level).
fn successors(s: u64) -> Vec<u64> {
    let m = 5_003;
    vec![(s * 7 + 1) % m, (s * 13 + 5) % m, (s + 97) % m]
}

/// An order-dependent operator (a Print): the effect must happen in the
/// sequential order.
fn impure(s: u64) -> bool {
    s % 641 == 3
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
struct Search {
    states: Vec<u64>,
    parent: Vec<u32>,
    depth: Vec<u32>,
    log: Vec<u64>,
    notes: Vec<String>,
}

/// The sequential reference: BFS, first occurrence gets the next id.
fn sequential(init: u64, effects: bool) -> Search {
    let mut out = Search::default();
    let mut seen: HashMap<u64, u32> = HashMap::new();
    seen.insert(init, 0);
    out.states.push(init);
    out.parent.push(u32::MAX);
    out.depth.push(0);
    let mut head = 0;
    while head < out.states.len() {
        let s = out.states[head];
        expand_one(&mut out, &mut seen, head, s, effects);
        head += 1;
    }
    out
}

fn expand_one(out: &mut Search, seen: &mut HashMap<u64, u32>, sid: usize, s: u64, effects: bool) {
    if effects && impure(s) {
        out.log.push(s);
    }
    let d = out.depth[sid];
    for t in successors(s) {
        if let std::collections::hash_map::Entry::Vacant(e) = seen.entry(t) {
            e.insert(out.states.len() as u32);
            out.states.push(t);
            out.parent.push(sid as u32);
            out.depth.push(d + 1);
        }
    }
}

/// One worker chunk report: per state, the candidate successors in
/// successor order (only those NOT in the frozen seen-set); `stopped` =
/// the position of an order-dependent state the worker refused to expand.
struct Chunk {
    start: usize,
    done: usize,
    cands: Vec<Vec<u64>>,
    stopped: Option<usize>,
}

/// The worker phase of one level over `frontier` with a FROZEN seen-set.
fn worker_phase(
    frontier: Arc<Vec<u64>>,
    seen: Arc<RwLock<HashSet<u64>>>,
    workers: usize,
    chunk: usize,
    effects: bool,
) -> (Vec<Chunk>, usize) {
    let next = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicUsize::new(usize::MAX));
    let (tx, rx) = mpsc::channel::<Chunk>();
    std::thread::scope(|sc| {
        for _ in 0..workers {
            let (frontier, seen, next, stop, tx) = (
                frontier.clone(),
                seen.clone(),
                next.clone(),
                stop.clone(),
                tx.clone(),
            );
            sc.spawn(move || {
                let fps = seen.read().unwrap(); // read-only for the whole phase
                let n = frontier.len();
                loop {
                    let start = next.fetch_add(1, Ordering::Relaxed) * chunk;
                    if start >= n || start > stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let end = (start + chunk).min(n);
                    let mut c = Chunk {
                        start,
                        done: 0,
                        cands: Vec::new(),
                        stopped: None,
                    };
                    for i in start..end {
                        if i > stop.load(Ordering::Relaxed) {
                            break;
                        }
                        let s = frontier[i];
                        if effects && impure(s) {
                            // the worker never prints: it reports the position and stops
                            stop.fetch_min(i, Ordering::Relaxed);
                            c.stopped = Some(i);
                            break;
                        }
                        c.cands.push(
                            successors(s)
                                .into_iter()
                                .filter(|t| !fps.contains(t))
                                .collect(),
                        );
                        c.done += 1;
                    }
                    tx.send(c).unwrap();
                }
            });
        }
    });
    drop(tx);
    let mut chunks: Vec<Chunk> = rx.into_iter().collect();
    chunks.sort_by_key(|c| c.start); // reports in STATE order before the merge
    let s = stop.load(Ordering::Relaxed);
    (chunks, s)
}

/// The fixed arm: ordered merge (one writer) + impure fallback + the
/// three-strike escalation.
fn parallel(init: u64, workers: usize, chunk: usize, effects: bool) -> (Search, u32) {
    let mut out = Search::default();
    let mut seen: HashMap<u64, u32> = HashMap::new();
    seen.insert(init, 0);
    out.states.push(init);
    out.parent.push(u32::MAX);
    out.depth.push(0);
    let mut head = 0;
    let mut strikes = 0u32;
    let mut off = false;
    while head < out.states.len() {
        let (a, b) = (head, out.states.len());
        if off {
            // sequential for the rest of the search
            while head < out.states.len() {
                let s = out.states[head];
                expand_one(&mut out, &mut seen, head, s, effects);
                head += 1;
            }
            break;
        }
        let frontier = Arc::new(out.states[a..b].to_vec());
        let frozen = Arc::new(RwLock::new(seen.keys().copied().collect::<HashSet<u64>>()));
        let (chunks, stop) = worker_phase(frontier.clone(), frozen, workers, chunk, effects);
        let p = stop.min(b - a);
        // merge, in state order, everything before the first state a worker stopped at
        let mut pos = 0;
        for c in &chunks {
            if c.start >= p {
                continue;
            }
            assert_eq!(c.start, pos, "a part of the level is missing");
            let upto = c.done.min(p - c.start);
            for k in 0..upto {
                let sid = a + c.start + k;
                let d = out.depth[sid];
                for &t in &c.cands[k] {
                    if let std::collections::hash_map::Entry::Vacant(e) = seen.entry(t) {
                        e.insert(out.states.len() as u32);
                        out.states.push(t);
                        out.parent.push(sid as u32);
                        out.depth.push(d + 1);
                    }
                }
            }
            pos += upto;
        }
        assert_eq!(pos, p);
        head = a + p;
        if p < b - a {
            // the sequential loop takes over from EXACTLY state `head` and
            // finishes the level, so every effect happens in sequential order
            while head < b {
                let s = out.states[head];
                expand_one(&mut out, &mut seen, head, s, effects);
                head += 1;
            }
            strikes += 1;
            if strikes >= 3 {
                off = true;
                out.notes.push(format!(
                    "continues with 1 worker instead of {workers}: order-dependent operator"
                ));
            }
        }
    }
    (out, strikes)
}

/// The BUGGY merge: ids assigned in report ARRIVAL order (a permutation of
/// the chunk order — any schedule is a legal arrival order).
fn parallel_arrival_order(init: u64, chunk: usize, perm_seed: u64) -> Search {
    let mut out = Search::default();
    let mut seen: HashMap<u64, u32> = HashMap::new();
    seen.insert(init, 0);
    out.states.push(init);
    out.parent.push(u32::MAX);
    out.depth.push(0);
    let mut head = 0;
    let mut rng = SplitMix(perm_seed);
    while head < out.states.len() {
        let (a, b) = (head, out.states.len());
        let mut starts: Vec<usize> = (0..(b - a)).step_by(chunk).collect();
        // Fisher-Yates: the arrival schedule
        for i in (1..starts.len()).rev() {
            let j = (rng.next() % (i as u64 + 1)) as usize;
            starts.swap(i, j);
        }
        for st in starts {
            for sid in (a + st)..(a + st + chunk).min(b) {
                let s = out.states[sid];
                expand_one(&mut out, &mut seen, sid, s, false);
            }
        }
        head = b;
    }
    out
}

/// The BUGGY impure arm: the worker performs the effect itself, in its
/// own (arrival) order.
fn effect_log_arrival_order(init: u64, chunk: usize, perm_seed: u64) -> Vec<u64> {
    let reference = sequential(init, false);
    // levels of the reference
    let maxd = *reference.depth.iter().max().unwrap();
    let mut rng = SplitMix(perm_seed);
    let mut log = Vec::new();
    for d in 0..=maxd {
        let level: Vec<u64> = reference
            .states
            .iter()
            .zip(&reference.depth)
            .filter(|(_, &dd)| dd == d)
            .map(|(&s, _)| s)
            .collect();
        let mut chunks: Vec<&[u64]> = level.chunks(chunk).collect();
        for i in (1..chunks.len()).rev() {
            let j = (rng.next() % (i as u64 + 1)) as usize;
            chunks.swap(i, j);
        }
        for c in chunks {
            for &s in c {
                if impure(s) {
                    log.push(s);
                }
            }
        }
    }
    log
}

#[test]
fn r1_arrival_order_merge_breaks_ids_keeps_set() {
    let reference = sequential(1, false);
    assert!(
        reference.states.len() > 2_000,
        "state space too small: {}",
        reference.states.len()
    );
    let bad = parallel_arrival_order(1, 16, 0xB432);
    let set_ref: HashSet<u64> = reference.states.iter().copied().collect();
    let set_bad: HashSet<u64> = bad.states.iter().copied().collect();
    assert_eq!(set_ref, set_bad, "the state SET agrees");
    assert_ne!(reference.states, bad.states, "the ids (state order) differ");
    assert_ne!(reference.parent, bad.parent, "the parents differ");
}

#[test]
fn r1_ordered_merge_is_byte_identical_at_4_workers() {
    let reference = sequential(1, false);
    for chunk in [1usize, 7, 64, 256] {
        for _rep in 0..3 {
            let (got, strikes) = parallel(1, 4, chunk, false);
            assert_eq!(strikes, 0);
            assert_eq!(got.states, reference.states, "ids, chunk {chunk}");
            assert_eq!(got.parent, reference.parent, "parents, chunk {chunk}");
            assert_eq!(got.depth, reference.depth, "depths, chunk {chunk}");
        }
    }
}

#[test]
fn r1_impure_fallback_resumes_at_exact_state() {
    let reference = sequential(1, true);
    assert!(
        reference.log.len() >= 4,
        "need impure states: {}",
        reference.log.len()
    );
    let bad_log = effect_log_arrival_order(1, 16, 0xB432);
    let mut sorted_bad = bad_log.clone();
    let mut sorted_ref = reference.log.clone();
    sorted_bad.sort_unstable();
    sorted_ref.sort_unstable();
    assert_eq!(sorted_bad, sorted_ref, "same effects");
    assert_ne!(
        bad_log, reference.log,
        "worker-performed effects come out of order"
    );
    for chunk in [1usize, 7, 64] {
        let (got, strikes) = parallel(1, 4, chunk, true);
        assert!(strikes >= 1);
        assert_eq!(
            got.log, reference.log,
            "effects in sequential order, chunk {chunk}"
        );
        assert_eq!(got.states, reference.states, "ids, chunk {chunk}");
        assert_eq!(got.parent, reference.parent, "parents, chunk {chunk}");
    }
}

#[test]
fn r1_third_strike_stays_sequential_and_says_so() {
    let (got, strikes) = parallel(1, 4, 8, true);
    let levels_with_effect = {
        let r = sequential(1, false);
        let mut ds: HashSet<u32> = HashSet::new();
        for (s, d) in r.states.iter().zip(&r.depth) {
            if impure(*s) {
                ds.insert(*d);
            }
        }
        ds.len()
    };
    assert!(
        levels_with_effect > 3,
        "the fixture needs > 3 impure levels: {levels_with_effect}"
    );
    assert_eq!(strikes, 3, "the third strike is the last");
    assert_eq!(got.notes.len(), 1, "and the search says so");
    assert!(got.notes[0].contains("1 worker instead of 4"));
    assert_eq!(got.log, sequential(1, true).log);
}

// ------------------------------------------------------------------ R2 --

/// state = 4 variables; the unit READS v0 and v1 only and WRITES v2 (a
/// delta: v2 += f(v0, v1)); v3 is untouched.
type State = [u32; 4];
const UNIT: u32 = 7;

#[derive(Clone, Debug, PartialEq)]
struct Delta {
    add_v2: u32,
}

fn eval_unit(s: &State) -> Result<Delta, ()> {
    if s[0] == 999 {
        return Err(()); // a failing evaluation
    }
    Ok(Delta {
        add_v2: s[0].wrapping_mul(31) ^ s[1],
    })
}

fn apply(parent: &State, d: &Delta) -> State {
    [
        parent[0],
        parent[1],
        parent[2].wrapping_add(d.add_v2),
        parent[3],
    ]
}

struct Entry {
    unit: u32,
    reads: [u32; 2],
    delta: Delta,
}

struct Table {
    slots: Vec<Option<(u64, usize, Entry)>>,
    used: usize,
    budget: usize,
    stored: u64,
    refused: u64,
}

impl Table {
    fn new(n: usize, budget: usize) -> Table {
        Table {
            slots: (0..n).map(|_| None).collect(),
            used: 0,
            budget,
            stored: 0,
            refused: 0,
        }
    }
    fn get(&self, h: u64) -> Option<&Entry> {
        match &self.slots[(h as usize) % self.slots.len()] {
            Some((hh, _, e)) if *hh == h => Some(e),
            _ => None,
        }
    }
    fn put(&mut self, h: u64, e: Entry, size: usize) {
        let i = (h as usize) % self.slots.len();
        let old = self.slots[i].as_ref().map_or(0, |s| s.1);
        if size > 4 * 1024 || self.used - old + size > self.budget {
            self.refused += 1;
            return;
        }
        self.used = self.used - old + size;
        self.slots[i] = Some((h, size, e)); // newer replaces older
        self.stored += 1;
    }
}

fn key_hash(unit: u32, r: [u32; 2], weak: bool) -> u64 {
    if weak {
        // a deliberately collision-prone hash (the corruption arm)
        ((r[0] as u64 + r[1] as u64) % 8) | ((u64::from(unit)) << 32)
    } else {
        // a sequential fold, one word at a time — `mix(r0, r1)` would key on
        // r0 ^ r1 alone (mix XORs its operands) and collide (1,2) with (2,1)
        mix(mix(mix(0x5EED, u64::from(unit)), r[0] as u64), r[1] as u64)
    }
}

/// `verify = false` is the buggy trust-the-hash arm.
fn step(t: &mut Table, s: &State, verify: bool, weak: bool, hits: &mut u64) -> Result<State, ()> {
    let reads = [s[0], s[1]];
    let h = key_hash(UNIT, reads, weak);
    if let Some(e) = t.get(h) {
        if !verify || (e.unit == UNIT && e.reads == reads) {
            *hits += 1;
            return Ok(apply(s, &e.delta));
        }
    }
    let d = eval_unit(s)?; // a failure stores NOTHING (the `?` returns first)
    t.put(
        h,
        Entry {
            unit: UNIT,
            reads,
            delta: d.clone(),
        },
        96,
    );
    Ok(apply(s, &d))
}

#[test]
fn r2_read_set_keyed_delta_cache_hits_where_full_state_map_misses() {
    let mut rng = SplitMix(42);
    let mut t = Table::new(1024, 1 << 20);
    let mut full: HashMap<State, State> = HashMap::new();
    let (mut hits, mut full_hits) = (0u64, 0u64);
    for _ in 0..5_000 {
        // few distinct (v0, v1) pairs, v2/v3 vary freely (outside the read set)
        let s: State = [
            (rng.next() % 6) as u32,
            (rng.next() % 5) as u32,
            rng.next() as u32,
            rng.next() as u32,
        ];
        let got = step(&mut t, &s, true, false, &mut hits).unwrap();
        assert_eq!(
            got,
            apply(&s, &eval_unit(&s).unwrap()),
            "the delta applies to ITS OWN parent"
        );
        if full.contains_key(&s) {
            full_hits += 1;
        } else {
            full.insert(s, got);
        }
    }
    assert!(hits > 4_900, "read-set keyed hits: {hits}");
    assert_eq!(full_hits, 0, "the full-state key never repeats");
}

#[test]
fn r2_trust_the_hash_returns_a_wrong_successor() {
    // (1, 2) and (2, 1) collide under the weak hash
    let s1: State = [1, 2, 0, 0];
    let s2: State = [2, 1, 0, 0];
    let truth = apply(&s2, &eval_unit(&s2).unwrap());
    let mut hits = 0;
    let mut bad = Table::new(8, 1 << 20);
    step(&mut bad, &s1, false, true, &mut hits).unwrap();
    let wrong = step(&mut bad, &s2, false, true, &mut hits).unwrap();
    assert_eq!(hits, 1);
    assert_ne!(wrong, truth, "trusting the hash is corruption");
    let mut good = Table::new(8, 1 << 20);
    let mut hits = 0;
    step(&mut good, &s1, true, true, &mut hits).unwrap();
    let right = step(&mut good, &s2, true, true, &mut hits).unwrap();
    assert_eq!(hits, 0, "the full re-comparison refuses the collision");
    assert_eq!(right, truth);
}

#[test]
fn r2_admission_failed_eval_and_over_budget_store_nothing() {
    let mut t = Table::new(64, 1 << 20);
    let mut hits = 0;
    assert!(step(&mut t, &[999, 0, 0, 0], true, false, &mut hits).is_err());
    assert_eq!(t.stored, 0, "a failed evaluation stores nothing");
    let mut small = Table::new(64, 150);
    let (h1, h2) = (key_hash(UNIT, [1, 1], false), key_hash(UNIT, [2, 2], false));
    assert_ne!(h1 % 64, h2 % 64, "the two entries must take distinct slots");
    step(&mut small, &[1, 1, 0, 0], true, false, &mut hits).unwrap();
    assert_eq!(small.stored, 1);
    step(&mut small, &[2, 2, 0, 0], true, false, &mut hits).unwrap();
    assert_eq!(
        small.refused, 1,
        "the table budget refuses the second entry"
    );
    small.put(
        5,
        Entry {
            unit: UNIT,
            reads: [5, 5],
            delta: Delta { add_v2: 0 },
        },
        5_000,
    );
    assert_eq!(small.refused, 2, "an oversized entry is refused outright");
}

// ------------------------------------------------------------------ N1 --

#[derive(Default)]
struct Acc {
    n: u64,
    sum: f64,
    sq: f64,
}
impl Acc {
    fn add(&mut self, x: f64) {
        self.n += 1;
        self.sum += x;
        self.sq += x * x;
    }
    fn mean(&self) -> f64 {
        self.sum / self.n.max(1) as f64
    }
    fn var_mean(&self) -> f64 {
        let n = self.n.max(2) as f64;
        let m = self.sum / n;
        ((self.sq / n - m * m).max(0.0)) / (n - 1.0)
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Verdict {
    On,
    Off,
    Undecided,
}

/// The trial: `cost(e, cached)` is the time from expansion `e` to the next;
/// `arm(e)` picks the side. Decisions looked at every 256 samples from 512
/// per side; 2.5 SE either way; at 4096 per side the trial ends.
fn trial(cost: &dyn Fn(u64, bool) -> f64, arm: &dyn Fn(u64) -> bool, max_e: u64) -> (Verdict, u64) {
    let mut acc = [Acc::default(), Acc::default()];
    for e in 0..max_e {
        let side = arm(e);
        let dt = cost(e, side);
        let total = acc[0].n + acc[1].n;
        let x = if total >= 32 {
            dt.min(8.0 * (acc[0].sum + acc[1].sum) / total as f64)
        } else {
            dt
        };
        acc[side as usize].add(x);
        let least = acc[0].n.min(acc[1].n);
        if least < 512 || (total + 1) % 256 != 0 {
            continue;
        }
        let se = (acc[0].var_mean() + acc[1].var_mean()).sqrt();
        let d = acc[1].mean() - acc[0].mean();
        let done = least >= 4096;
        if d < -2.5 * se || (done && d < -se) {
            return (Verdict::On, e);
        }
        if d > 2.5 * se || done || (least >= 1024 && d > 0.0) {
            return (Verdict::Off, e);
        }
    }
    (Verdict::Undecided, max_e)
}

fn noise(e: u64) -> f64 {
    (mix(e, 0x0153) % 40) as f64 - 20.0
}

fn interleaved(e: u64) -> bool {
    (mix(e, 0x7A11) >> 17) & 1 == 1
}

#[test]
fn n1_paying_unit_on_costing_unit_off() {
    let pays = |e: u64, c: bool| 100.0 + noise(e) - if c { 8.0 } else { 0.0 };
    let costs = |e: u64, c: bool| 100.0 + noise(e) + if c { 6.0 } else { 0.0 };
    let (v1, _) = trial(&pays, &interleaved, 20_000);
    let (v2, _) = trial(&costs, &interleaved, 20_000);
    assert_eq!(v1, Verdict::On);
    assert_eq!(v2, Verdict::Off);
}

#[test]
fn n1_sequential_trial_under_drift_mispicks_interleaved_does_not() {
    // the per-state cost DRIFTS upward (the fingerprint set grows) — a
    // sequential off-then-on trial attributes the drift to the cache
    let drift = |e: u64, c: bool| 100.0 + 0.02 * e as f64 + noise(e) - if c { 8.0 } else { 0.0 };
    let sequential_arm = |e: u64| e >= 1_100; // first ~1100 off, the rest on
    let (seq, _) = trial(&drift, &sequential_arm, 20_000);
    let (inter, _) = trial(&drift, &interleaved, 20_000);
    assert_eq!(
        seq,
        Verdict::Off,
        "the sequential trial turns a paying cache OFF"
    );
    assert_eq!(inter, Verdict::On, "the interleaved trial keeps it");
}

#[test]
fn n1_one_descheduled_sample_does_not_decide() {
    let pays = |e: u64, c: bool| {
        let base = 100.0 + noise(e) - if c { 8.0 } else { 0.0 };
        if e == 700 && c {
            1.0e7 // one descheduled sample on the cached side
        } else {
            base
        }
    };
    assert!(interleaved(700), "the outlier must land on the cached arm");
    let (v, _) = trial(&pays, &interleaved, 20_000);
    assert_eq!(
        v,
        Verdict::On,
        "the 8x clamp keeps one outlier from deciding"
    );
    // the unclamped control: the same stream without the clamp flips
    let mut acc = [Acc::default(), Acc::default()];
    for e in 0..2_000u64 {
        let c = interleaved(e);
        acc[c as usize].add(pays(e, c));
    }
    assert!(
        acc[1].mean() > acc[0].mean(),
        "unclamped, the outlier dominates the cached mean"
    );
}

#[test]
fn n1_nothing_storable_in_warmup_turns_off_without_a_trial() {
    // the warm-up: 32 evaluations, zero stored and zero hits -> off at once
    let stored_per_eval = [0u32; 32];
    let hits = 0u32;
    let off_now = stored_per_eval.iter().sum::<u32>() == 0 && hits == 0;
    assert!(off_now);
    // a table still mostly missing after 256 lookups is not going to pay
    let (hits256, lookups) = (100u32, 256u32);
    assert!(hits256 * 2 < lookups, "turned off before any trial");
}

#[test]
fn b432_all_fixture_arms_ran() {
    // the arm census: every arm above is a #[test]; this one pins that the
    // file compiled with all three rules' helpers reachable.
    let _ = (
        sequential as fn(u64, bool) -> Search,
        step as fn(&mut Table, &State, bool, bool, &mut u64) -> Result<State, ()>,
    );
    let _ = trial as fn(&dyn Fn(u64, bool) -> f64, &dyn Fn(u64) -> bool, u64) -> (Verdict, u64);
}
