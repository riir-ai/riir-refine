//! Batch 431 GOAT cells (Plan 424 T5) — interleaved A/B, black_box both
//! ends, release. Cell 1 = R1 packed range-search vs decode-per-entry on
//! the range-search mix (G2 Pareto bar ≥1.05x) with the G3 raw-scan
//! control interleaved. Cell 2 = R2 sort+coalesce vs per-visit hash on
//! the ≥8x hub mix + the 0%-dup falsifier arm. Cell 3 = R3 jump vs
//! full-scan (census k vs N, wall secondary). One process = one arm
//! set, interleaved chunk pairs, median across pairs (the sequential-AB
//! law: two sequential arms measure the BOX; interleaved pairs measure
//! the code). Box state (amo 2026-12-01T21:34 ICT): PROVENANCE power=AC
//! Power load=0.54 swap=6804.25M canary=skipped powermode=0(auto)
//! ane=ok — CONCURRENT CONSUMERS DISCLOSED: the riir-ai i1263 dist tail
//! (GPU backend, 1 core) + the sibling i066-jdi laya harness (CPU);
//! cells are CPU-only integer work, interleaved pairs absorb shared
//! load by design; any ambiguous cell re-runs alone.

use std::hint::black_box;
use std::time::Instant;

// ── R1 machinery (mirrors the fixture's law arm) ─────────────────────────
const TS_BITS: u32 = 40;
const WEIGHT_BITS: u32 = 8;
const SIGN_MASK: u64 = 1u64 << (TS_BITS - 1);

#[inline]
fn ordered(v: i64) -> u64 {
    let clamped = v.clamp(-(1i64 << 39), (1i64 << 39) - 1);
    ((clamped as u64) & ((1u64 << TS_BITS) - 1)) ^ SIGN_MASK
}
#[inline]
fn pack(ts: i64, weight: u8) -> u64 {
    (ordered(ts) << WEIGHT_BITS) | weight as u64
}
#[inline]
fn unpack_ts(key: u64) -> i64 {
    let raw = (key >> WEIGHT_BITS) & ((1u64 << TS_BITS) - 1);
    let signed = raw ^ SIGN_MASK;
    if signed & SIGN_MASK != 0 {
        (signed as i64) - (1i64 << TS_BITS)
    } else {
        signed as i64
    }
}
#[inline]
fn encode_upper(ts: i64) -> u64 {
    (ordered(ts) << WEIGHT_BITS) | ((1u64 << WEIGHT_BITS) - 1)
}

fn build_keys(n: usize) -> Vec<u64> {
    let mut keys: Vec<u64> = (0..n as i64)
        .map(|i| pack(i / 3 - (n as i64 / 6), (i % 5) as u8))
        .collect();
    keys.sort_unstable();
    keys
}

/// A: the packed arm — upper-bound partition_point per cut, raw compares.
fn range_packed(keys: &[u64], cuts: &[i64]) -> usize {
    let mut acc = 0usize;
    for &cut in cuts {
        let upper = encode_upper(cut);
        acc += keys.partition_point(|&k| k <= upper);
    }
    acc
}

/// B: the decode-per-entry arm — every comparison pays a decode.
fn range_decode(keys: &[u64], cuts: &[i64]) -> usize {
    let mut acc = 0usize;
    for &cut in cuts {
        acc += keys.iter().filter(|&&k| unpack_ts(k) <= cut).count();
    }
    acc
}

/// C: the raw-scan control — linear scan over RAW packed keys (no
/// decode, no binary search): the "encoding only, no search" baseline.
fn range_raw_scan(keys: &[u64], cuts: &[i64]) -> usize {
    let mut acc = 0usize;
    for &cut in cuts {
        let upper = encode_upper(cut);
        acc += keys.iter().filter(|&&k| k <= upper).count();
    }
    acc
}

// ── R2 machinery ─────────────────────────────────────────────────────────
#[inline]
fn parse_cost(storage_key: u64) -> u64 {
    let mut x = storage_key.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 29;
    x = x.wrapping_add(storage_key >> 17);
    x ^= x << 31;
    x
}

/// A (buggy class): per-visit hash dedup + per-visit parse.
fn visits_per_entry(visit_keys: &[u64], out: &mut Vec<u64>) {
    let mut seen = std::collections::HashSet::with_capacity(64);
    out.clear();
    for &k in visit_keys {
        if seen.insert(k) {
            out.push(parse_cost(k));
        }
    }
}

/// B (fixed): one sort into adjacency runs, parse-once-per-run,
/// reverse-permute restore (caller order).
fn visits_sorted_runs(visit_keys: &[u64], out: &mut Vec<u64>) {
    let mut order: Vec<u32> = (0..visit_keys.len() as u32).collect();
    order.sort_by_key(|&i| (visit_keys[i as usize], i));
    let mut parsed = vec![0u64; visit_keys.len()];
    let mut last_key: Option<u64> = None;
    let mut last_parsed = 0u64;
    for &i in &order {
        let k = visit_keys[i as usize];
        if Some(k) != last_key {
            last_parsed = parse_cost(k);
            last_key = Some(k);
        }
        parsed[i as usize] = last_parsed;
    }
    *out = parsed;
}

fn hub_mix(n: usize) -> Vec<u64> {
    (0..n)
        .map(|i| (((i * 7919) % 64) as u64) * 13 + 5)
        .collect()
}
fn unique_mix(n: usize) -> Vec<u64> {
    (0..n).map(|i| 1_000_003 + i as u64 * 7).collect()
}

// ── R3 machinery ─────────────────────────────────────────────────────────
/// A: full scan sample.
fn scan_sample(seg_keys: &[u64], sample: &[usize]) -> Vec<u64> {
    let set: std::collections::HashSet<usize> = sample.iter().copied().collect();
    seg_keys
        .iter()
        .enumerate()
        .filter(|(i, _)| set.contains(i))
        .map(|(_, &k)| k)
        .collect()
}
/// B: sorted jump sample.
fn jump_sample(seg_keys: &[u64], mut sample: Vec<usize>) -> Vec<u64> {
    sample.sort_unstable();
    let mut out = Vec::with_capacity(sample.len());
    let mut current = 0usize;
    for t in sample {
        if t >= current && t < seg_keys.len() {
            out.push(seg_keys[t]);
            current = t;
        }
    }
    out
}

// ── the interleaved harness ──────────────────────────────────────────────
struct Cell {
    a_ns: f64,
    b_ns: f64,
}

fn interleave<F, G>(rounds: usize, chunks: usize, mut arm_a: F, mut arm_b: G) -> Cell
where
    F: FnMut(),
    G: FnMut(),
{
    let mut a_ts: Vec<f64> = Vec::with_capacity(rounds);
    let mut b_ts: Vec<f64> = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t = Instant::now();
        for _ in 0..chunks {
            arm_a();
        }
        a_ts.push(t.elapsed().as_secs_f64() * 1e9 / chunks as f64);
        let t = Instant::now();
        for _ in 0..chunks {
            arm_b();
        }
        b_ts.push(t.elapsed().as_secs_f64() * 1e9 / chunks as f64);
    }
    a_ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
    b_ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let med = |v: &[f64]| v[v.len() / 2];
    Cell {
        a_ns: med(&a_ts),
        b_ns: med(&b_ts),
    }
}

fn main() {
    // ── Cell 1: R1 range-search mix at 1K / 16K / 262K ──
    for n in [1_000usize, 16_000, 262_144] {
        let keys = build_keys(n);
        let cuts: Vec<i64> = (0..64).map(|j| (j as i64 - 32) * (n as i64 / 40)).collect();
        let (rounds, chunks) = if n >= 100_000 { (15, 4) } else { (41, 16) };
        let cell = interleave(
            rounds,
            chunks,
            || {
                let a = range_packed(&keys, &cuts);
                black_box(a);
            },
            || {
                let b = range_decode(&keys, &cuts);
                black_box(b);
            },
        );
        // the G3 raw-scan control, interleaved against the packed arm
        let ctrl = interleave(
            rounds,
            chunks,
            || {
                let a = range_packed(&keys, &cuts);
                black_box(a);
            },
            || {
                let c = range_raw_scan(&keys, &cuts);
                black_box(c);
            },
        );
        println!(
            "R1 n={n} packed={:.1}ns decode={:.1}ns ratio={:.3}x rawscan={:.1}ns ctrl_ratio(packed/rawscan)={:.3}x",
            cell.a_ns,
            cell.b_ns,
            cell.b_ns / cell.a_ns,
            ctrl.b_ns,
            ctrl.a_ns / ctrl.b_ns
        );
    }

    // ── Cell 2: R2 hub mix (≥8x duplication) + 0%-dup falsifier ──
    for (label, visits) in [
        ("hub8x", hub_mix(16_000)),
        ("hub8x_big", hub_mix(262_144)),
        ("dup0", unique_mix(16_000)),
    ] {
        let mut out_a = Vec::with_capacity(visits.len());
        let mut out_b = Vec::with_capacity(visits.len());
        let (rounds, chunks) = if visits.len() >= 100_000 {
            (15, 4)
        } else {
            (41, 16)
        };
        let v = visits.clone();
        let cell = interleave(
            rounds,
            chunks,
            || {
                visits_per_entry(&v, &mut out_a);
                black_box(&out_a);
            },
            || {
                visits_sorted_runs(&v, &mut out_b);
                black_box(&out_b);
            },
        );
        // same-arm sanity: the fixed arm's output length equals the
        // visit count (every position restored) — the fixture owns the
        // cross-arm identity laws (the buggy arm DEDUPS by design, so
        // the two arms' outputs are different laws, not different bugs)
        assert_eq!(
            out_b.len(),
            visits.len(),
            "{label}: fixed arm must restore every position"
        );
        println!(
            "R2 {label} n={} buggy={:.1}ns sorted={:.1}ns ratio(buggy/sorted)={:.3}x",
            visits.len(),
            cell.a_ns,
            cell.b_ns,
            cell.a_ns / cell.b_ns
        );
    }

    // ── Cell 3: R3 sample ──
    let n = 262_144usize;
    let seg_keys: Vec<u64> = (0..n as u64)
        .map(|i| i.wrapping_mul(0x517C_C1B7_2722_0A95))
        .collect();
    let k = 512usize;
    let sample: Vec<usize> = (0..k).map(|j| (j * (n / k)) % n).collect();
    let mut scan_out = Vec::new();
    let mut jump_out = Vec::new();
    let s2 = sample.clone();
    let cell = interleave(
        21,
        8,
        || {
            scan_out = scan_sample(&seg_keys, &sample);
            black_box(&scan_out);
        },
        || {
            jump_out = jump_sample(&seg_keys, s2.clone());
            black_box(&jump_out);
        },
    );
    assert_eq!(scan_out.len(), jump_out.len());
    println!(
        "R3 n={n} k={k} scan={:.1}ns jump={:.1}ns ratio={:.3}x",
        cell.a_ns,
        cell.b_ns,
        cell.a_ns / cell.b_ns
    );
    println!("DONE");
}
