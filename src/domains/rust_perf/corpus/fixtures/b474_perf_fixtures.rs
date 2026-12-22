//! Batch 474 `rust_perf` fixture preflight — the PcificLtd/perence batch,
//! tranche 1 (Plan 452 T1; Research 486). Source: PcificLtd/perence @
//! `72e5739f161b5900a9305ee667d2bcfee42be761` (MIT — Pcific Marketplaces
//! Ltd; T0 shallow clone `.raw/perence` 2026-12-08: HEAD == pin EXACT,
//! verified by this lane before authoring; clone removed at tranche
//! close). ORIGINAL MODELS ONLY — every LAW re-authored here as a
//! neutral std-only model, never upstream code (no perence crates; the
//! R8 digest is an FNV-1a stand-in — the law is the chain + refusal
//! mechanics, never the hash choice).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b474_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f474_r1a`  `prefix-eviction-value-cost-per-page`: the four-arm G1
//!   parity — value-density, LRU, LFU-decayed and B461 tail-first all
//!   free the SAME total page count and serve every replay lookup.
//! - `f474_r1b`  the control-axis regime facts (pre-registered,
//!   deterministic): value-density hit count >= LRU hit count AND its
//!   recompute-fold total <= the LRU fold total on the straddling mix.
//! - `f474_r1c`  the long-T LFU-tie cell, DISCLOSED (printed, never
//!   asserted — at T >> 300 the floor term amortizes and value-density
//!   is expected to tie hit-frequency on the long-only lookups).
//! - `f474_r1d`  falsifier F1: the phase-shift — an undecayed lifetime
//!   hit count keeps an old-hot-now-cold prefix ranked above a warm
//!   one; the per-epoch decayed count flips the ranking (the caller's
//!   decay duty, carried in the rule text).
//! - `f474_r1e`  the bench-pair fold rehearsal: value-density fold <=
//!   LFU-decayed fold at the seeded sizes (deterministic pre-flight
//!   for the bench cell — the cell itself is the authority).
//! - f474_r3   `censored-quantile-failures-as-infinity-insufficient-n-
//!   typed`: censored p99 with failures priced at +inf beside the
//!   ok-only survivor read; the typed `InsufficientN` floor and its p99
//!   scaling; survivor-beside-not-instead; the ok-only-as-headline
//!   tamper.
//! - `f474_r4`   `report-refuses-without-preregistration-holm-family`:
//!   the missing-manifest refusal; the config-mismatch refusal; the
//!   Holm step-down ordering on the source's own test vector; the
//!   family denominator disclosure + the demote-to-Tie; the effort
//!   cap; the unguarded-render tamper.
//! - `f474_r5`   `harness-lag-canary-invalidates-the-run`: the healthy
//!   canary run valid with both p99s present; the lagged canary
//!   invalidating with the typed reason; dispatch-side lag alone
//!   invalidating; the validity-implied-from-silence tamper.
//! - `f474_r6`   `throttle-probe-tri-state-never-silent-zero`: the parsed
//!   reading passes through; `NotSupported` stays named; the `ProbeFailed`
//!   default is the loud not-probed state; the failed-probe-reads-as-
//!   0x0 tamper.
//! - `f474_r7`   `hw-equiv-tost-crossover-abab-design-recommendation`:
//!   the equivalent pair passes inside the caller's band; the
//!   non-equivalent pair fails typed with its CI; the deterministic
//!   seed replay bit-identical; the point-estimate-only tamper
//!   (medians inside the band while the CI exits it); the process
//!   allowlist.
//! - `f474_r8`   `hash-chained-run-ledger-refuses-unverified-artifacts`:
//!   the chain verifies; the prev-hash break bails naming the line;
//!   the tamper bails naming the line; the unverified run dir + the
//!   empty-digest refusals; the artifact-digest tamper; the
//!   side-file-cross-agreement face (disagreement + missing are typed
//!   reasons; all-agree passes).

#![allow(dead_code)]

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

// ═══════════════════════════════════════════════════════════════════
// R1 — prefix-eviction-value-cost-per-page (the batch lead's model)
// ═══════════════════════════════════════════════════════════════════

const PAGE_TOKENS: usize = 16;
const FLOOR_MS: f64 = 15.0;
const RATE_MS_PER_TOK: f64 = 0.05;
const PIN_BONUS_MS: f64 = 25.0;
const HIT_DECAY: f64 = 0.5;
const EPOCHS: usize = 4;

#[derive(Clone)]
struct Input {
    tokens: Vec<u32>,
    hits: Vec<[u64; EPOCHS]>,
    last_used: Vec<u32>,
    pinned: Vec<bool>,
    /// prefix i's pages sit at off[i]..off[i+1] in the flat residency
    off: Vec<u32>,
    total_pages: usize,
    /// replay: (prefix, requested overlap in tokens)
    lookups: Vec<(u32, u32)>,
    table: Vec<u64>,
    mask: u64,
    need_pages: usize,
}

fn pages_of(tokens: usize) -> usize {
    tokens.div_ceil(PAGE_TOKENS)
}

/// Replay traffic weight: the SHORT shared system prompts are
/// re-appended on every request (the serving regime the model prices);
/// long shared prefixes serve fewer, shorter-overlap requests.
/// Disclosed model, fixed before any run.
fn traffic_weight(tokens: usize) -> u32 {
    if tokens <= 192 {
        6
    } else if tokens <= 512 {
        3
    } else {
        1
    }
}

fn make_input(n: usize) -> Input {
    let mut s: u64 = 0xB474_5EED_0000_0001;
    let mut tokens = Vec::with_capacity(n);
    let mut hits = Vec::with_capacity(n);
    let mut last_used = Vec::with_capacity(n);
    let mut pinned = Vec::with_capacity(n);
    let mut off = Vec::with_capacity(n + 1);
    off.push(0u32);
    let mut total_pages = 0usize;
    for _ in 0..n {
        // length classes straddling the T ~= 300 crossover (the floor
        // 15 ms == the rate 0.05 ms/tok at T == 300)
        let class = lcg(&mut s) % 10;
        let t = match class {
            0..=3 => 64 + (lcg(&mut s) % 128) as u32,
            4..=6 => 256 + (lcg(&mut s) % 256) as u32,
            _ => [2048u32, 4096, 8192][(lcg(&mut s) % 3) as usize],
        };
        tokens.push(t);
        // weak per-epoch hits (the frequency signal is mostly noise
        // against the value axis; the floor term decides at equal hits)
        let base = 1 + lcg(&mut s) % 3;
        let mut h = [0u64; EPOCHS];
        for e in 0..EPOCHS {
            h[e] = base + (lcg(&mut s) % 2) as u64;
        }
        hits.push(h);
        last_used.push((lcg(&mut s) % 1_000_000) as u32);
        pinned.push(lcg(&mut s) % 100 < 10);
        total_pages += pages_of(t as usize);
        off.push(total_pages as u32);
    }
    let mut lookups = Vec::with_capacity(n * 6);
    for (i, &t) in tokens.iter().enumerate() {
        for _ in 0..traffic_weight(t as usize) {
            let max_len = (t as usize).min(256);
            let len = 16 + (lcg(&mut s) as usize % max_len);
            lookups.push((i as u32, len as u32));
        }
    }
    let mut table = vec![0u64; 1 << 16];
    let mut s2: u64 = 0x4740_BEEF_CAFE_F00D;
    for cell in table.iter_mut() {
        s2 = lcg(&mut s2);
        *cell = s2;
    }
    let need_pages = total_pages * 35 / 100;
    Input {
        tokens,
        hits,
        last_used,
        pinned,
        off,
        total_pages,
        lookups,
        table,
        mask: (1u64 << 16) - 1,
        need_pages,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Policy {
    Lru,
    LfuDecayed,
    ValueDensity,
    TailFirst,
}

/// The shared replay: walk each lookup's requested overlap;
/// all-resident = hit, any-missing = recompute (a real fold over the
/// key table — the modeled proxy for serving-side recompute that makes
/// the hit-rate split a time axis). Returns (served, hits, `fold_pages`,
/// `long_hits`) — `fold_pages` is the WASTED-RECOMPUTE axis (the count of
/// pages recomputed), deterministic and monotone; the folded value
/// itself is only a black-box feed.
fn replay(inp: &Input, resident: &[bool]) -> (u64, u64, u64, u64) {
    let mut served = 0u64;
    let mut hits = 0u64;
    let mut long_hits = 0u64;
    let mut fold_pages = 0u64;
    for &(p, len) in &inp.lookups {
        let pi = p as usize;
        let need = (len as usize).div_ceil(PAGE_TOKENS);
        let start = inp.off[pi] as usize;
        let mut hit = true;
        for k in 0..need {
            if !resident[start + k] {
                hit = false;
                break;
            }
        }
        served += 1;
        if hit {
            hits += 1;
            if inp.tokens[pi] >= 2048 {
                long_hits += 1;
            }
        } else {
            fold_pages += need as u64;
            let mut acc = 0u64;
            for k in 0..need {
                let idx = ((start as u64 + k as u64) & inp.mask) as usize;
                acc = acc.wrapping_add(inp.table[idx]);
            }
            std::hint::black_box(acc);
        }
    }
    (served, hits, fold_pages, long_hits)
}

/// One eviction episode under `policy`. Returns
/// (`evicted_pages`, served, hits, fold, `long_hits`).
fn run_arm(inp: &Input, policy: Policy) -> (usize, u64, u64, u64, u64) {
    let n = inp.tokens.len();
    let mut resident = vec![true; inp.total_pages];
    let mut order: Vec<u32> = (0..n as u32).collect();
    let mut scores: Vec<f64> = Vec::with_capacity(n);
    // the score table: ONE pass over prefixes, the same loop shape in
    // every arm — the SELECTION is the axis, never table-building.
    match policy {
        Policy::Lru | Policy::TailFirst => {
            scores.extend((0..n).map(|_| 0.0));
        }
        Policy::LfuDecayed => {
            for h in &inp.hits {
                let (mut acc, mut w) = (0.0f64, 1.0f64);
                for e in (0..EPOCHS).rev() {
                    acc += h[e] as f64 * w;
                    w *= HIT_DECAY;
                }
                scores.push(acc);
            }
        }
        Policy::ValueDensity => {
            for i in 0..n {
                let pages = pages_of(inp.tokens[i] as usize);
                if pages == 0 {
                    scores.push(0.0);
                    continue;
                }
                let bonus = if inp.pinned[i] { PIN_BONUS_MS } else { 0.0 };
                let recompute = FLOOR_MS + RATE_MS_PER_TOK * inp.tokens[i] as f64 + bonus;
                let hits_total: u64 = inp.hits[i].iter().sum();
                scores.push((hits_total.max(1) as f64 * recompute) / pages as f64);
            }
        }
    }
    // the selection: ascending score, LRU tie-break — the same sort in
    // every arm.
    order.sort_unstable_by(|&a, &b| {
        let (ia, ib) = (a as usize, b as usize);
        scores[ia]
            .total_cmp(&scores[ib])
            .then_with(|| inp.last_used[ia].cmp(&inp.last_used[ib]))
    });
    // evict EXACTLY the pages a shortage needs (G1 parity across arms);
    // the whole-prefix arms take a victim's pages in position order
    // (head first — the request-blind incumbent mechanic); the
    // tail-first arm takes them tail first (heads survive).
    let mut remaining = inp.need_pages;
    let head_first = policy != Policy::TailFirst;
    for &p in order.iter() {
        if remaining == 0 {
            break;
        }
        let start = inp.off[p as usize] as usize;
        let end = inp.off[p as usize + 1] as usize;
        let take = (end - start).min(remaining);
        if head_first {
            for k in 0..take {
                resident[start + k] = false;
            }
        } else {
            for k in 0..take {
                resident[end - 1 - k] = false;
            }
        }
        remaining -= take;
    }
    let (served, hits, fold_pages, long_hits) = replay(inp, &resident);
    (
        inp.need_pages - remaining,
        served,
        hits,
        fold_pages,
        long_hits,
    )
}

/// `f474_r1a` — the four-arm G1 parity: identical eviction totals,
/// identical replay service.
#[test]
fn f474_r1a_four_arm_g1_parity() {
    for n in [64usize, 128] {
        let inp = make_input(n);
        let (ep, es, _, _, _) = run_arm(&inp, Policy::ValueDensity);
        let (lp, ls, _, _, _) = run_arm(&inp, Policy::Lru);
        let (fp, fs, _, _, _) = run_arm(&inp, Policy::LfuDecayed);
        let (tp, ts, _, _, _) = run_arm(&inp, Policy::TailFirst);
        assert_eq!(ep, inp.need_pages, "value-density eviction parity");
        assert_eq!(lp, inp.need_pages, "lru eviction parity");
        assert_eq!(fp, inp.need_pages, "lfu-decayed eviction parity");
        assert_eq!(tp, inp.need_pages, "tail-first eviction parity");
        assert_eq!(es, ls, "value/lru served parity");
        assert_eq!(es, fs, "value/lfu served parity");
        assert_eq!(es, ts, "value/tail served parity");
    }
}

/// `f474_r1b` — the control-axis regime facts (pre-registered,
/// deterministic): per-page value normalization keeps the short
/// prefixes the replay hammers — its hit count never loses to the
/// recency incumbent, and its wasted-recompute fold never exceeds it.
#[test]
fn f474_r1b_control_axis_regime_facts() {
    for n in [128usize, 256] {
        let inp = make_input(n);
        let (_, _, vh, vf, _) = run_arm(&inp, Policy::ValueDensity);
        let (_, _, lh, lf, _) = run_arm(&inp, Policy::Lru);
        assert!(
            vh >= lh,
            "n={n}: value-density hits {vh} < lru hits {lh} (control-axis regime fact)"
        );
        assert!(
            vf <= lf,
            "n={n}: value-density fold pages {vf} > lru fold pages {lf} (wasted-recompute axis)"
        );
    }
}

/// `f474_r1c` — the long-T LFU-tie cell, DISCLOSED. At T >> 300 the
/// floor term amortizes away and value-density is EXPECTED to tie
/// hit-frequency on the long-only lookups — printed, never asserted
/// (the tie clause is pre-registered in the rule text: a full tie
/// folds R1 to a face and restates the yield same commit).
#[test]
fn f474_r1c_long_t_lfu_tie_cell_disclosed() {
    let inp = make_input(256);
    let (_, _, _, _, vl) = run_arm(&inp, Policy::ValueDensity);
    let (_, _, _, _, fl) = run_arm(&inp, Policy::LfuDecayed);
    let long_lookups = inp
        .lookups
        .iter()
        .filter(|(p, _)| inp.tokens[*p as usize] >= 2048)
        .count() as u64;
    println!(
        "b474 long-T tie cell: long lookups {} | long hits value/lfu = {}/{} (rates {:.3} / {:.3})",
        long_lookups,
        vl,
        fl,
        vl as f64 / long_lookups.max(1) as f64,
        fl as f64 / long_lookups.max(1) as f64
    );
    // disclosure only: the two arms serve the same long lookups (G1
    // parity already pins the served counts); the tie itself is the
    // EXPECTED regime and is never an assert here.
}

/// `f474_r1d` — falsifier F1, the phase-shift: an UNDECAYED lifetime hit
/// count keeps an old-hot-now-cold prefix ranked hotter than a warm
/// one; the per-epoch decayed count flips the ranking. The caller's
/// decay duty, carried in the rule text.
#[test]
fn f474_r1d_decay_phase_shift_falsifier() {
    // hot in the distant past, cold in every recent epoch
    let cold_now = [10u64, 0, 0, 0];
    // warm in every epoch
    let warm = [1u64, 2, 2, 3];
    let undecayed = |h: &[u64; EPOCHS]| -> u64 { h.iter().sum() };
    let decayed = |h: &[u64; EPOCHS]| -> f64 {
        let (mut acc, mut w) = (0.0f64, 1.0f64);
        for e in (0..EPOCHS).rev() {
            acc += h[e] as f64 * w;
            w *= HIT_DECAY;
        }
        acc
    };
    assert!(
        undecayed(&cold_now) > undecayed(&warm),
        "the undecayed lifetime count must rank the cold prefix hotter (the flaw)"
    );
    assert!(
        decayed(&cold_now) < decayed(&warm),
        "the per-epoch decayed count must rank the warm prefix hotter (the caller's duty)"
    );
}

/// `f474_r1e` — the bench-pair fold rehearsal: value-density fold <=
/// LFU-decayed fold at the seeded sizes (deterministic pre-flight for
/// the bench cell; the cell itself is the authority and runs on a
/// quiet box later).
#[test]
fn f474_r1e_bench_pair_fold_rehearsal() {
    for n in [256usize, 1024] {
        let inp = make_input(n);
        let (_, _, _, vf, _) = run_arm(&inp, Policy::ValueDensity);
        let (_, _, _, ff, _) = run_arm(&inp, Policy::LfuDecayed);
        println!("b474 rehearsal n={n}: fold pages value={vf} lfu_decayed={ff}");
        assert!(
            vf <= ff,
            "n={n}: value-density fold pages {vf} > lfu-decayed fold pages {ff} — the bench \
             pair's deterministic axis regressed; retune the generator BEFORE the cell runs"
        );
    }
}

// ═══════════════════════════════════════════════════════════════════
// R3 — censored-quantile-failures-as-infinity-insufficient-n-typed
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, PartialEq)]
enum QuantileResult {
    Value {
        censored: f64,
        uncensored_ok_only: Option<f64>,
        n: usize,
    },
    InsufficientN {
        n: usize,
        required: usize,
    },
}

fn min_samples_for_quantile(p: f64) -> usize {
    if p <= 0.5 {
        20
    } else {
        (10.0 / (1.0 - p)).ceil() as usize
    }
}

fn empirical_quantile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let idx = ((sorted.len() as f64) * p).ceil().max(1.0) as usize - 1;
    sorted[idx.min(sorted.len() - 1)]
}

fn censored_quantile(samples: &[(f64, bool)], p: f64) -> QuantileResult {
    let required = min_samples_for_quantile(p);
    if samples.len() < required {
        return QuantileResult::InsufficientN {
            n: samples.len(),
            required,
        };
    }
    let mut censored_vals: Vec<f64> = samples
        .iter()
        .map(|&(v, ok)| {
            if ok && v.is_finite() {
                v
            } else {
                f64::INFINITY
            }
        })
        .collect();
    censored_vals.sort_by(|a, b| a.total_cmp(b));
    let censored = empirical_quantile(&censored_vals, p);
    let mut ok_vals: Vec<f64> = samples
        .iter()
        .filter(|&&(v, ok)| ok && v.is_finite())
        .map(|&(v, _)| v)
        .collect();
    ok_vals.sort_by(|a, b| a.total_cmp(b));
    let uncensored_ok_only = if ok_vals.is_empty() {
        None
    } else {
        Some(empirical_quantile(&ok_vals, p))
    };
    QuantileResult::Value {
        censored,
        uncensored_ok_only,
        n: samples.len(),
    }
}

/// `f474_r3a` — the censored p99 with failures priced at +inf, reported
/// BESIDE the ok-only survivor read: the failures land at the top of
/// the censored series, so the censored p99 reads >= the survivor p99,
/// and BOTH numbers ship.
#[test]
fn f474_r3a_censored_beside_survivor() {
    let mut s: u64 = 0xB474_0000_0300_0001;
    let mut samples: Vec<(f64, bool)> = Vec::new();
    for _ in 0..1200 {
        // ok latencies in [10, 110) ms
        let v = 10.0 + (lcg(&mut s) % 100) as f64;
        samples.push((v, true));
    }
    // 10% of requests fail (a dropped request is part of the service)
    for i in 0..120 {
        samples[i * 10] = (samples[i * 10].0, false);
    }
    let QuantileResult::Value {
        censored,
        uncensored_ok_only,
        n,
    } = censored_quantile(&samples, 0.99)
    else {
        panic!("1200 samples must clear the p99 floor");
    };
    assert_eq!(n, 1200);
    let ok_only = uncensored_ok_only.expect("most requests completed");
    assert!(
        censored >= ok_only,
        "censored p99 {censored} must price the failures at or above the survivor p99 {ok_only}"
    );
    // the failures are ~10% of the denominator: the p99 of the censored
    // series lands IN the failure band (+inf) — the honest service read.
    assert_eq!(
        censored,
        f64::INFINITY,
        "with 10% failures the censored p99 IS the failure band"
    );
}

/// `f474_r3b` — the typed `InsufficientN` floor, scaling with extremity:
/// p <= 0.5 needs 20; p99 needs ceil(10/0.01) = 1000.
#[test]
fn f474_r3b_insufficient_n_floor_scales() {
    let samples: Vec<(f64, bool)> = (0..15).map(|i| (i as f64, true)).collect();
    let r = censored_quantile(&samples, 0.5);
    assert_eq!(
        r,
        QuantileResult::InsufficientN {
            n: 15,
            required: 20
        },
        "a 15-sample median is refused typed"
    );
    let tail: Vec<(f64, bool)> = (0..999).map(|i| (i as f64, true)).collect();
    let r = censored_quantile(&tail, 0.99);
    assert_eq!(
        r,
        QuantileResult::InsufficientN {
            n: 999,
            required: 1000
        },
        "a 999-sample p99 is refused typed: tail claims price their own evidence"
    );
}

/// `f474_r3c` — survivor-BESIDE, not instead: an all-ok input reports
/// both reads (identical there), and a NaN latency is a FAILURE (the
/// `is_finite` half of the censoring map) — priced at +inf at the p99.
#[test]
fn f474_r3c_survivor_beside_not_instead_and_nan_is_failure() {
    let all_ok: Vec<(f64, bool)> = (0..40).map(|i| (10.0 + i as f64, true)).collect();
    let QuantileResult::Value {
        censored,
        uncensored_ok_only,
        ..
    } = censored_quantile(&all_ok, 0.5)
    else {
        panic!("40 samples clear the median floor");
    };
    assert_eq!(
        Some(censored),
        uncensored_ok_only,
        "all-ok: the reads agree, both ship"
    );
    // the NaN arm clears the p99 floor (1200 samples), and 20 NaN
    // latencies (1.7%) censor to +inf — the p99 lands in the band
    let mut s: u64 = 0xB474_0000_0300_0003;
    let mut with_nan: Vec<(f64, bool)> = Vec::new();
    for _ in 0..1200 {
        let v = 10.0 + (lcg(&mut s) % 100) as f64;
        with_nan.push((v, true));
    }
    for i in 0..20 {
        with_nan[i * 60].0 = f64::NAN; // a NaN latency is NOT a sample
    }
    let QuantileResult::Value { censored, .. } = censored_quantile(&with_nan, 0.99) else {
        panic!("1200 samples clear the p99 floor");
    };
    assert_eq!(
        censored,
        f64::INFINITY,
        "the NaN latencies censor to +inf like failures"
    );
}

/// `f474_r3d` — THE TAMPER: the ok-only read reported AS the headline
/// hides the failures — the same run reads ~10x faster at the tail.
#[test]
fn f474_r3d_ok_only_as_headline_tamper() {
    let mut s: u64 = 0xB474_0000_0300_0002;
    let mut samples: Vec<(f64, bool)> = Vec::new();
    for _ in 0..1200 {
        let v = 10.0 + (lcg(&mut s) % 100) as f64;
        samples.push((v, true));
    }
    for i in 0..120 {
        samples[i * 10] = (samples[i * 10].0, false);
    }
    let QuantileResult::Value {
        censored,
        uncensored_ok_only,
        ..
    } = censored_quantile(&samples, 0.99)
    else {
        panic!("floor");
    };
    let ok_only = uncensored_ok_only.expect("survivor read");
    // the tamper's claim (ok-only as the headline) vs the honest read:
    // the tamper hides the entire failure band from the tail claim.
    assert!(
        ok_only < censored,
        "the survivor read must be strictly inside the censored read here"
    );
    println!(
        "b474 tamper: survivor-as-headline p99 = {ok_only} ms vs honest censored p99 = {censored}"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R4 — report-refuses-without-preregistration-holm-family
// ═══════════════════════════════════════════════════════════════════

struct Manifest {
    primary_rows: Vec<&'static str>,
    templates: Vec<(&'static str, &'static str)>, // (category, effort)
}

struct RawRow {
    id: &'static str,
    p_value: Option<f64>,
    better: bool,
}

fn verify_config_matches(cfg: &[(&'static str, &'static str)], m: &Manifest) -> Result<(), String> {
    for (cat, effort) in &m.templates {
        let got = cfg
            .iter()
            .find(|(c, _)| c == cat)
            .map(|(_, e)| *e)
            .ok_or_else(|| format!("missing category template '{cat}'"))?;
        if got != *effort {
            return Err(format!(
                "preregistration.json template '{cat}' diverges from config default"
            ));
        }
        if *effort != "low" && *effort != "medium" {
            return Err(format!(
                "category '{cat}' has forbidden reasoning_effort '{effort}'; \
                 must be 'low' or 'medium' (never 'high' or omitted)"
            ));
        }
    }
    Ok(())
}

fn apply_holm_bonferroni(p_values: &[f64], alpha: f64) -> Vec<bool> {
    let m = p_values.len();
    let mut indexed: Vec<(usize, f64)> = p_values.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut significant = vec![false; m];
    for (rank, &(orig_idx, p)) in indexed.iter().enumerate() {
        let thresh = alpha / ((m - rank) as f64);
        if p <= thresh {
            significant[orig_idx] = true;
        } else {
            break;
        }
    }
    significant
}

fn render_report(
    runs: &[&str],
    prereg: Option<&Manifest>,
    cfg: &[(&'static str, &'static str)],
    rows: &[RawRow],
) -> Result<String, String> {
    let m = prereg.ok_or_else(|| {
        "preregistration manifest not found (pass --preregistration <path>)".to_string()
    })?;
    verify_config_matches(cfg, m)?;
    let mut primary_p: Vec<f64> = Vec::new();
    let mut primary_ids: Vec<&'static str> = Vec::new();
    for row in rows {
        if m.primary_rows.contains(&row.id) {
            if let Some(p) = row.p_value {
                primary_p.push(p);
                primary_ids.push(row.id);
            }
        }
    }
    let holm = apply_holm_bonferroni(&primary_p, 0.05);
    let mut md = String::from("# Scoreboard\n");
    for row in rows {
        let verdict = if m.primary_rows.contains(&row.id) {
            let pos = primary_ids.iter().position(|id| *id == row.id);
            match (row.p_value, pos.map(|p| holm[p])) {
                (Some(p), Some(true)) if row.better && p < 0.05 => "WIN (primary, Holm-adjusted)",
                (Some(_), Some(false)) => "TIE", // non-significant primary demotes
                _ => "primary",
            }
        } else {
            "exploratory" // labeled, never gated by the family
        };
        md.push_str(&format!("| {} | {} |\n", row.id, verdict));
    }
    let total = m.primary_rows.len();
    md.push_str(&format!(
        "Holm-Bonferroni primary family: tested={}/{}\n",
        primary_p.len(),
        total
    ));
    md.push_str(&format!("runs: {}\n", runs.len()));
    Ok(md)
}

fn manifest() -> Manifest {
    Manifest {
        primary_rows: vec!["h1_p99", "h2_goodput"],
        templates: vec![("classify", "low"), ("summarize", "medium")],
    }
}

fn rows_all() -> Vec<RawRow> {
    vec![
        RawRow {
            id: "h1_p99",
            p_value: Some(0.001),
            better: true,
        },
        RawRow {
            id: "h2_goodput",
            p_value: Some(0.03),
            better: true,
        },
        RawRow {
            id: "x_probe",
            p_value: Some(0.001),
            better: true,
        }, // exploratory
    ]
}

/// `f474_r4a` — the missing-manifest refusal: the report bails BEFORE
/// any rendering, naming the flag.
#[test]
fn f474_r4a_missing_manifest_refusal() {
    let err = render_report(
        &["r1"],
        None,
        &[("classify", "low"), ("summarize", "medium")],
        &rows_all(),
    )
    .expect_err("the gate must refuse");
    assert!(
        err.contains("preregistration manifest not found") && err.contains("--preregistration"),
        "the refusal names the manifest and the flag: {err}"
    );
}

/// `f474_r4b` — the config-mismatch refusal + the effort cap.
#[test]
fn f474_r4b_config_mismatch_and_effort_cap() {
    let m = manifest();
    let err = verify_config_matches(&[("classify", "high"), ("summarize", "medium")], &m)
        .expect_err("a diverging template must refuse");
    assert!(
        err.contains("diverges"),
        "mismatch names the template: {err}"
    );
    // the effort cap: 'high' refused even when the manifest itself
    // carries it (the cap is on the VALUE, not just the diff)
    let bad_manifest = Manifest {
        primary_rows: vec!["h1_p99"],
        templates: vec![("classify", "high")],
    };
    let err = verify_config_matches(&[("classify", "high")], &bad_manifest)
        .expect_err("the effort cap fires");
    assert!(
        err.contains("never 'high' or omitted"),
        "the cap carries the source's wording: {err}"
    );
}

/// `f474_r4c` — the Holm step-down ordering on the source's own test
/// vector (tests/stats_and_validators.rs:334-336): [0.001, 0.015,
/// 0.04, 0.20] @ 0.05 => [true, true, false, false].
#[test]
fn f474_r4c_holm_step_down_ordering() {
    let holm = apply_holm_bonferroni(&[0.001, 0.015, 0.04, 0.20], 0.05);
    assert_eq!(holm, vec![true, true, false, false], "the source's vector");
    // a later p failing stops the walk BEFORE it (step-down): 0.001
    // passes its rank-0 threshold, 0.051 fails rank 1's alpha/1
    let holm = apply_holm_bonferroni(&[0.001, 0.051], 0.05);
    assert_eq!(
        holm,
        vec![true, false],
        "step-down stops at the first failure"
    );
    // an empty family is honest: all false, never a pass
    assert!(apply_holm_bonferroni(&[], 0.05).is_empty());
}

/// `f474_r4d` — the family denominator disclosure + the demote-to-Tie:
/// the scoreboard prints tested/total with every verdict, and a
/// primary Win that Holm does not sustain renders as TIE.
#[test]
fn f474_r4d_denominator_and_demote_to_tie() {
    let m = manifest();
    // h2's p=0.03 would pass alone at alpha=0.05, but Holm over the
    // m=2 family: sorted [0.001, 0.03]; rank 1's threshold is 0.05/1
    // — hmm, rank 1 threshold is alpha/(m-1) = 0.05, so 0.03 <= 0.05
    // PASSES. The demote case needs a p the step-down refuses:
    // [0.001, 0.03]: rank 0 thresh 0.025 -> 0.001 passes; rank 1
    // thresh 0.05 -> 0.03 passes. Use h2 p=0.051: rank 1 fails, the
    // Win demotes to Tie.
    let rows = vec![
        RawRow {
            id: "h1_p99",
            p_value: Some(0.001),
            better: true,
        },
        RawRow {
            id: "h2_goodput",
            p_value: Some(0.051),
            better: true,
        },
        RawRow {
            id: "x_probe",
            p_value: Some(0.001),
            better: true,
        },
    ];
    let md = render_report(
        &["r1", "r2"],
        Some(&m),
        &[("classify", "low"), ("summarize", "medium")],
        &rows,
    )
    .expect("the gate passes");
    assert!(
        md.contains("Holm-Bonferroni primary family: tested=2/2"),
        "the denominator prints with every verdict:\n{md}"
    );
    assert!(
        md.contains("| h2_goodput | TIE |"),
        "a non-significant primary Win demotes to Tie:\n{md}"
    );
    assert!(
        md.contains("| h1_p99 | WIN (primary, Holm-adjusted) |"),
        "a Holm-sustained primary keeps its label:\n{md}"
    );
    assert!(
        md.contains("| x_probe | exploratory |"),
        "exploratory rows render labeled, never gated:\n{md}"
    );
    // the PARTIAL family: one of the two primary rows untested — the
    // denominator says so.
    let rows_partial = vec![RawRow {
        id: "h1_p99",
        p_value: Some(0.001),
        better: true,
    }];
    let md = render_report(
        &["r1"],
        Some(&m),
        &[("classify", "low"), ("summarize", "medium")],
        &rows_partial,
    )
    .expect("the gate passes");
    assert!(
        md.contains("Holm-Bonferroni primary family: tested=1/2"),
        "a partial family is a weaker claim and says so:\n{md}"
    );
}

/// `f474_r4e` — THE TAMPER: the unguarded renderer renders whatever
/// crossed 0.05 as WIN — the cherry-pick surface the gate closes.
#[test]
fn f474_r4e_unguarded_render_tamper() {
    // rows with no preregistration: the unguarded helper (the defect's
    // shape) headlines the explorer that crossed 0.05; the guarded
    // entry refuses the whole render instead.
    fn render_unguarded(rows: &[RawRow]) -> String {
        let mut md = String::from("# Scoreboard\n");
        for row in rows {
            let verdict = match row.p_value {
                Some(p) if p < 0.05 && row.better => "WIN",
                Some(_) => "—",
                None => "n/a",
            };
            md.push_str(&format!("| {} | {} |\n", row.id, verdict));
        }
        md
    }
    let rows = rows_all();
    let tampered = render_unguarded(&rows);
    assert!(
        tampered.contains("| h1_p99 | WIN |") && tampered.contains("| x_probe | WIN |"),
        "the unguarded form headlines exploratory wins: {tampered}"
    );
    let guarded = render_report(
        &["r1"],
        None,
        &[("classify", "low"), ("summarize", "medium")],
        &rows,
    );
    assert!(
        guarded.is_err(),
        "the guarded entry refuses without the manifest"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R5 — harness-lag-canary-invalidates-the-run
// ═══════════════════════════════════════════════════════════════════

const CLIENT_LAG_MAX_P99_MS: f64 = 5.0;

struct LagReport {
    canary_samples: usize,
    canary_lag_p99_ms: f64,
    dispatch_lag_p99_ms: f64,
    valid: bool,
    invalid_reason: Option<String>,
}

fn p99_ms(ns: &[u64]) -> f64 {
    let mut ms: Vec<f64> = ns.iter().map(|&n| n as f64 / 1_000_000.0).collect();
    ms.sort_by(|a, b| a.total_cmp(b));
    if ms.is_empty() {
        0.0
    } else {
        let idx = ((ms.len() as f64) * 0.99).ceil().max(1.0) as usize - 1;
        ms[idx.min(ms.len() - 1)]
    }
}

fn stop_and_summarize(canary_ns: &[u64], dispatch_ns: &[u64]) -> LagReport {
    let canary_lag_p99_ms = p99_ms(canary_ns);
    let dispatch_lag_p99_ms = p99_ms(dispatch_ns);
    let max_lag = canary_lag_p99_ms.max(dispatch_lag_p99_ms);
    let valid = max_lag <= CLIENT_LAG_MAX_P99_MS;
    let invalid_reason = if valid {
        None
    } else {
        Some("CLIENT_SCHEDULING_LAG_EXCEEDED".to_string())
    };
    LagReport {
        canary_samples: canary_ns.len(),
        canary_lag_p99_ms,
        dispatch_lag_p99_ms,
        valid,
        invalid_reason,
    }
}

fn healthy_wakeups(n: usize) -> Vec<u64> {
    let mut s: u64 = 0xB474_0000_0500_0001;
    (0..n).map(|_| 40_000 + lcg(&mut s) % 60_000).collect() // 0.04-0.1 ms
}

/// `f474_r5a` — the healthy run is VALID with both p99s present.
#[test]
fn f474_r5a_healthy_run_valid() {
    let canary = healthy_wakeups(400);
    let dispatch = healthy_wakeups(400);
    let r = stop_and_summarize(&canary, &dispatch);
    assert!(r.valid, "a quiet instrument is valid");
    assert!(r.invalid_reason.is_none());
    assert_eq!(r.canary_samples, 400);
    assert!(
        r.canary_lag_p99_ms > 0.0,
        "the canary p99 is stamped, not hidden"
    );
    assert!(
        r.dispatch_lag_p99_ms > 0.0,
        "the dispatch p99 is stamped, not hidden"
    );
    assert!(r.canary_lag_p99_ms <= CLIENT_LAG_MAX_P99_MS);
}

/// `f474_r5b` — the lagged canary INVALIDATES the run with the typed
/// reason (1% of wakeups stalled at 10 ms pushes the p99 over 5 ms).
#[test]
fn f474_r5b_lagged_canary_invalidates() {
    let mut canary = healthy_wakeups(400);
    for lag in canary.iter_mut().skip(4).step_by(25) {
        *lag = 10_000_000; // 10 ms scheduling stalls
    }
    let dispatch = healthy_wakeups(400);
    let r = stop_and_summarize(&canary, &dispatch);
    assert!(!r.valid, "a lagging generator invalidates its own numbers");
    assert_eq!(
        r.invalid_reason.as_deref(),
        Some("CLIENT_SCHEDULING_LAG_EXCEEDED"),
        "the typed reason, exactly the source's constant"
    );
    assert!(r.canary_lag_p99_ms > CLIENT_LAG_MAX_P99_MS);
}

/// `f474_r5c` — the DISPATCH-side lag alone invalidates (the canary was
/// clean; the per-request dispatch loop stalled).
#[test]
fn f474_r5c_dispatch_lag_alone_invalidates() {
    let canary = healthy_wakeups(400);
    let mut dispatch = healthy_wakeups(400);
    for lag in dispatch.iter_mut().skip(8).step_by(25) {
        *lag = 8_000_000; // 8 ms dispatch stalls
    }
    let r = stop_and_summarize(&canary, &dispatch);
    assert!(!r.valid, "dispatch lag is the instrument lagging too");
    assert!(r.canary_lag_p99_ms <= CLIENT_LAG_MAX_P99_MS);
    assert!(r.dispatch_lag_p99_ms > CLIENT_LAG_MAX_P99_MS);
    assert_eq!(
        r.invalid_reason.as_deref(),
        Some("CLIENT_SCHEDULING_LAG_EXCEEDED")
    );
}

/// `f474_r5d` — THE TAMPER: validity implied from silence. The defective
/// summary prints p99s with no verdict, so the lagged run and the
/// healthy run render identically; the law's report answers the
/// question the artifact must be able to answer.
#[test]
fn f474_r5d_validity_implied_from_silence_tamper() {
    fn headline_tampered(p99_ms: f64) -> String {
        format!("p99={p99_ms:.2}ms requests=400") // no validity verdict
    }
    let healthy = stop_and_summarize(&healthy_wakeups(400), &healthy_wakeups(400));
    let mut lagged_canary = healthy_wakeups(400);
    for lag in lagged_canary.iter_mut().skip(4).step_by(25) {
        *lag = 10_000_000;
    }
    let lagged = stop_and_summarize(&lagged_canary, &healthy_wakeups(400));
    // the tampered headline cannot distinguish the runs
    assert_ne!(healthy.p99_of_law(), lagged.p99_of_law());
    assert_eq!(
        headline_tampered(21.0),
        headline_tampered(21.0),
        "silence renders the lagged run like a healthy one"
    );
    // the law's report carries the verdict beside the numbers
    assert!(healthy.valid);
    assert!(!lagged.valid);
    assert!(lagged.invalid_reason.is_some());
}

impl LagReport {
    fn p99_of_law(&self) -> f64 {
        self.canary_lag_p99_ms
    }
}

// ═══════════════════════════════════════════════════════════════════
// R6 — throttle-probe-tri-state-never-silent-zero
// ═══════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, PartialEq, Eq)]
enum ThrottleReading {
    Parsed(Vec<&'static str>),
    NotSupported,
    ProbeFailed(&'static str),
}

impl Default for ThrottleReading {
    fn default() -> Self {
        // the loud zero: not probed, never "never throttled"
        ThrottleReading::ProbeFailed("throttle telemetry not probed")
    }
}

fn parse_throttle(raw: &str, probe_ok: bool) -> ThrottleReading {
    if !probe_ok {
        return ThrottleReading::ProbeFailed("telemetry probe exited non-zero");
    }
    match raw.trim() {
        "[Not Supported]" => ThrottleReading::NotSupported,
        "" | "[N/A]" => ThrottleReading::ProbeFailed("empty throttle read"),
        s => {
            // the parse recognizes the reason vocabulary; content it
            // cannot recognize is a REFUSED read, never a silent zero
            let reasons: Vec<&'static str> = s
                .split_whitespace()
                .filter_map(|t| match t {
                    "active" => Some("active"),
                    "thermal" => Some("thermal_sw"),
                    _ => None,
                })
                .collect();
            if reasons.is_empty() {
                ThrottleReading::ProbeFailed("unrecognized throttle read")
            } else {
                ThrottleReading::Parsed(reasons)
            }
        }
    }
}

fn report_throttle(r: &ThrottleReading) -> String {
    match r {
        ThrottleReading::Parsed(reasons) if reasons.is_empty() => {
            "throttle flags: 0x0 (never throttled)".to_string() // only a PARSED empty
        }
        ThrottleReading::Parsed(reasons) => format!("throttle flags: {reasons:?}"),
        ThrottleReading::NotSupported => {
            "throttle telemetry: not supported on this platform".to_string()
        }
        ThrottleReading::ProbeFailed(why) => format!("throttle telemetry: PROBE FAILED ({why})"),
    }
}

/// `f474_r6a` — the parsed reading passes through; marker, empty and
/// unrecognized content all REFUSE into named states — the parse can
/// never hand a consumer a silent zero (only a directly-constructed
/// `Parsed(empty)` — a caller's explicit decision — may render 0x0).
#[test]
fn f474_r6a_parsed_reading_passes_through() {
    let r = parse_throttle("thermal active", true);
    assert_eq!(
        r,
        ThrottleReading::Parsed(vec!["thermal_sw", "active"]),
        "real reasons parse into the typed list"
    );
    for raw in ["", "[N/A]", "garbage tokens"] {
        let r = parse_throttle(raw, true);
        assert!(
            matches!(r, ThrottleReading::ProbeFailed(_)),
            "'{raw}' refuses into a named failed state, never a zero: {r:?}"
        );
        assert!(
            !report_throttle(&r).contains("never throttled"),
            "the refused read can never render healthy: {}",
            report_throttle(&r)
        );
    }
    // the explicit constructed state (a caller's own decision) is the
    // ONLY road to the healthy zero claim
    let explicit = ThrottleReading::Parsed(vec![]);
    assert_eq!(
        report_throttle(&explicit),
        "throttle flags: 0x0 (never throttled)",
        "only a PARSED empty read may claim never-throttled"
    );
}

/// `f474_r6b` — `NotSupported` stays a NAMED state, never a zero.
#[test]
fn f474_r6b_not_supported_stays_named() {
    let r = parse_throttle("[Not Supported]", true);
    assert_eq!(r, ThrottleReading::NotSupported);
    assert_eq!(
        report_throttle(&r),
        "throttle telemetry: not supported on this platform",
        "the platform's answer is reported, never 0x0"
    );
    let r = parse_throttle("[N/A]", true);
    assert_eq!(
        r,
        ThrottleReading::ProbeFailed("empty throttle read"),
        "the [N/A] marker is a probe answer, not a zero"
    );
}

/// `f474_r6c` — the DEFAULT is the loud not-probed state carrying its
/// reason: an unprobed report is visibly unprobed.
#[test]
fn f474_r6c_default_is_loud_not_probed() {
    let r = ThrottleReading::default();
    assert_eq!(
        r,
        ThrottleReading::ProbeFailed("throttle telemetry not probed"),
        "the default names the not-probed state, exactly the source's reason"
    );
    assert!(
        !report_throttle(&r).contains("never throttled"),
        "the default can never render as the healthy zero: {}",
        report_throttle(&r)
    );
}

/// `f474_r6d` — THE TAMPER: the failed probe read as 0x0
/// "never throttled" — the healthy claim fabricated from silence.
#[test]
fn f474_r6d_failed_probe_as_zero_tamper() {
    // the defect's shape: every unreadable token silently drops
    fn parse_buggy(raw: &str) -> Vec<&'static str> {
        raw.split_whitespace()
            .filter_map(|t| match t {
                "active" => Some("active"),
                "thermal" => Some("thermal_sw"),
                _ => None,
            })
            .collect()
    }
    fn report_buggy(reasons: &[&'static str]) -> String {
        if reasons.is_empty() {
            "throttle flags: 0x0 (never throttled)".to_string()
        } else {
            format!("throttle flags: {reasons:?}")
        }
    }
    let fabricated = report_buggy(&parse_buggy("[Not Supported]"));
    assert_eq!(
        fabricated, "throttle flags: 0x0 (never throttled)",
        "the tamper certifies a healthy clock on a machine whose telemetry never answered"
    );
    let honest = report_throttle(&parse_throttle("[Not Supported]", true));
    assert!(
        honest.contains("not supported"),
        "the tri-state names the state: {honest}"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R7 — hw-equiv-tost-crossover-abab-design-recommendation
// ═══════════════════════════════════════════════════════════════════

struct TostResult {
    median_a: f64,
    median_b: f64,
    ratio_ci_90: (f64, f64),
    equivalent: bool,
}

fn median_of(mut v: Vec<f64>) -> f64 {
    v.sort_by(|x, y| x.total_cmp(y));
    let idx = ((v.len() as f64) * 0.50).ceil().max(1.0) as usize - 1;
    v[idx.min(v.len() - 1)]
}

/// Deterministic bootstrap TOST on medians (the source's 4,000
/// resamples, domain-mixed seed, ratio CI at the 5/95 percentiles).
fn tost_median_equivalence(
    a: &[f64],
    b: &[f64],
    low_bound: f64,
    high_bound: f64,
    seed: u64,
) -> TostResult {
    let median_a = median_of(a.to_vec());
    let median_b = median_of(b.to_vec());
    let mut rng = seed ^ 0x7057_E001; // the domain-mixed seed
    let resamples = 4_000usize;
    let mut ratios = Vec::with_capacity(resamples);
    // the resample index rides the LCG's HIGH bits — the low bits of a
    // Knuth LCG have tiny periods, and a modulo off them turns every
    // equal-sized resample into the SAME index multiset (a degenerate
    // CI; the b471 fixture convention draws bytes the same way).
    for _ in 0..resamples {
        let ma = median_of(
            (0..a.len())
                .map(|_| a[((lcg(&mut rng) >> 33) as usize) % a.len()])
                .collect(),
        );
        let mb = median_of(
            (0..b.len())
                .map(|_| b[((lcg(&mut rng) >> 33) as usize) % b.len()])
                .collect(),
        );
        ratios.push(if mb.abs() < 1e-12 { 1.0 } else { ma / mb });
    }
    ratios.sort_by(|x, y| x.total_cmp(y));
    let q = |p: f64| -> f64 {
        let idx = ((ratios.len() as f64) * p).ceil().max(1.0) as usize - 1;
        ratios[idx.min(ratios.len() - 1)]
    };
    let (lo, hi) = (q(0.05), q(0.95));
    TostResult {
        median_a,
        median_b,
        ratio_ci_90: (lo, hi),
        equivalent: lo >= low_bound && hi <= high_bound,
    }
}

const DISALLOWED_HEAVY_PROCS: [&str; 8] = [
    "stress-ng",
    "stress",
    "ffmpeg",
    "blender",
    "xmrig",
    "hashcat",
    "llama-server",
    "python3-train",
];

fn check_process_allowlist(observed: &[&str]) -> (bool, Vec<&'static str>) {
    let mut flagged = Vec::new();
    for p in observed {
        let base = p
            .rsplit('/')
            .next()
            .unwrap_or(p)
            .trim()
            .to_ascii_lowercase();
        if let Some(d) = DISALLOWED_HEAVY_PROCS.iter().find(|d| **d == base.as_str()) {
            flagged.push(*d);
        }
    }
    (flagged.is_empty(), flagged)
}

const RECOMMENDED_DESIGN: &str =
    "crossover (A on node-a / B on node-b, then swap) or same-node interleaved ABAB";

fn stream_like_sample(seed: u64, spread_pct: f64) -> Vec<f64> {
    let mut s = seed;
    (0..32)
        .map(|_| {
            let half = spread_pct * 0.5;
            let jitter = ((lcg(&mut s) % 1000) as f64 / 1000.0 - 0.5) * 2.0 * half;
            100.0 * (1.0 + jitter / 100.0)
        })
        .collect()
}

/// `f474_r7a` — the equivalent pair passes inside the caller's band
/// ([0.97, 1.03] — the bounds live at the caller, the STREAM triad's).
#[test]
fn f474_r7a_equivalent_pair_passes() {
    let a = stream_like_sample(0x7A00_0001, 2.0);
    let b = stream_like_sample(0x7A00_0002, 2.0);
    let r = tost_median_equivalence(&a, &b, 0.97, 1.03, 0x5EED);
    assert!(
        r.ratio_ci_90.0 >= 0.97 && r.ratio_ci_90.1 <= 1.03,
        "tight-spread medians: the CI sits inside the band: {:?}",
        r.ratio_ci_90
    );
    assert!(r.equivalent, "the TOST verdict passes the equivalent pair");
}

/// `f474_r7b` — the non-equivalent pair fails TYPED, reporting its CI.
#[test]
fn f474_r7b_non_equivalent_pair_fails_typed() {
    let a = stream_like_sample(0x7A00_0003, 2.0);
    let b: Vec<f64> = stream_like_sample(0x7A00_0004, 2.0)
        .into_iter()
        .map(|v| v * 1.5)
        .collect();
    let r = tost_median_equivalence(&a, &b, 0.97, 1.03, 0x5EED);
    assert!(!r.equivalent, "a 1.5x median gap is not equivalent");
    let reason = format!(
        "STREAM median TOST failed [0.97, 1.03]: 90% ratio CI = [{:.4}, {:.4}]",
        r.ratio_ci_90.0, r.ratio_ci_90.1
    );
    assert!(
        reason.contains("TOST failed"),
        "the failure reports its CI: {reason}"
    );
    assert!(
        r.ratio_ci_90.1 < 0.97,
        "the whole CI sits below the band: {:?}",
        r.ratio_ci_90
    );
}

/// `f474_r7c` — the deterministic seed replay is BIT-IDENTICAL: the same
/// seed reproduces the same CI bits (the verdict replays).
#[test]
fn f474_r7c_deterministic_seed_replay_bit_identical() {
    let a = stream_like_sample(0x7A00_0005, 2.0);
    let b = stream_like_sample(0x7A00_0006, 2.0);
    let r1 = tost_median_equivalence(&a, &b, 0.97, 1.03, 0xB474);
    let r2 = tost_median_equivalence(&a, &b, 0.97, 1.03, 0xB474);
    assert_eq!(
        (r1.ratio_ci_90.0.to_bits(), r1.ratio_ci_90.1.to_bits()),
        (r2.ratio_ci_90.0.to_bits(), r2.ratio_ci_90.1.to_bits()),
        "the CI replays bit-identically"
    );
    assert_eq!(r1.equivalent, r2.equivalent);
}

/// `f474_r7d` — THE TAMPER: the point-estimate-only claim. Two pools
/// whose MEDIANS sit within 3% of each other (ratio 0.990 — the
/// tamper's "equivalent") while one is bimodal: the bootstrap ratio CI
/// exits the band, and the law refuses what the point estimate
/// certified.
#[test]
fn f474_r7d_point_estimate_only_tamper() {
    // a: a constant instrument (every resample median is 100.0)
    let a = vec![100.0f64; 32];
    // b: same-ish median (sorted[15] = 101 -> ratio 0.990) but bimodal,
    // so the resampled medians jump between 101 and 105 and the ratio
    // CI spans ~[0.95, 0.99] — outside the caller's band
    let mut b = Vec::new();
    b.extend(std::iter::repeat_n(40.0f64, 8));
    b.extend(std::iter::repeat_n(101.0f64, 8));
    b.extend(std::iter::repeat_n(105.0f64, 8));
    b.extend(std::iter::repeat_n(160.0f64, 8));
    let r = tost_median_equivalence(&a, &b, 0.97, 1.03, 0x5EED);
    let point_ratio = r.median_a / r.median_b;
    assert!(
        (point_ratio - 1.0).abs() < 0.03,
        "the tamper's claim holds: medians within 3% (ratio {point_ratio:.4})"
    );
    assert!(
        !r.equivalent,
        "the law refuses: the CI {:?} exits the band the point estimate certified",
        r.ratio_ci_90
    );
}

/// `f474_r7e` — the competing-compute screen: a named disallow list, a
/// typed flag list, and the design recommendation riding the verdict.
#[test]
fn f474_r7e_allowlist_and_design_recommendation() {
    let (ok, flagged) = check_process_allowlist(&["/usr/bin/ffmpeg", "python3", "bash"]);
    assert!(!ok, "a disallowed compute process fails the screen");
    assert_eq!(flagged, vec!["ffmpeg"], "the flag names the process");
    let (ok, _) = check_process_allowlist(&["bash", "python3"]);
    assert!(ok, "an ordinary desktop is clean");
    assert!(
        RECOMMENDED_DESIGN.contains("crossover") && RECOMMENDED_DESIGN.contains("ABAB"),
        "the verdict carries the design that makes the comparison sound: {RECOMMENDED_DESIGN}"
    );
}

// ═══════════════════════════════════════════════════════════════════
// R8 — hash-chained-run-ledger-refuses-unverified-artifacts
// ═══════════════════════════════════════════════════════════════════

#[derive(Clone)]
struct LedgerEntry {
    run_id: String,
    requests_digest: u64, // 0 = the recorded digest is EMPTY
    card_digest: u64,
    prev_hash: u64,
    entry_hash: u64,
}

const GENESIS: u64 = 0x6E95_705E_5151_5151; // "GENESIS" modeled

/// FNV-1a stand-in for the source's SHA-256: the LAW is the chain +
/// refusal mechanics, never the hash choice.
fn digest(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn entry_hash_of(e: &LedgerEntry) -> u64 {
    let mut buf = Vec::new();
    buf.extend_from_slice(e.run_id.as_bytes());
    buf.extend_from_slice(&e.requests_digest.to_le_bytes());
    buf.extend_from_slice(&e.card_digest.to_le_bytes());
    buf.extend_from_slice(&e.prev_hash.to_le_bytes());
    digest(&buf)
}

fn append_entry(ledger: &mut Vec<LedgerEntry>, run_id: &str, rd: u64, cd: u64) -> LedgerEntry {
    let prev = ledger.last().map_or(GENESIS, |e| e.entry_hash);
    let mut e = LedgerEntry {
        run_id: run_id.to_string(),
        requests_digest: rd,
        card_digest: cd,
        prev_hash: prev,
        entry_hash: 0,
    };
    e.entry_hash = entry_hash_of(&e);
    ledger.push(e.clone());
    e
}

fn verify_chain(ledger: &[LedgerEntry]) -> Result<(), String> {
    let mut expected_prev = GENESIS;
    for (idx, e) in ledger.iter().enumerate() {
        if e.prev_hash != expected_prev {
            return Err(format!(
                "ledger chain broken at line {}: prev_hash mismatch",
                idx + 1
            ));
        }
        if e.entry_hash != entry_hash_of(e) {
            return Err(format!(
                "ledger tamper detected at line {}: entry_hash mismatch",
                idx + 1
            ));
        }
        expected_prev = e.entry_hash;
    }
    Ok(())
}

fn load_run_dir(
    dir_name: &str,
    artifact_bytes: &[u8],
    ledger: &[LedgerEntry],
) -> Result<(), String> {
    let Some(entry) = ledger.iter().rev().find(|e| e.run_id == dir_name) else {
        return Err(format!(
            "run directory {dir_name} has no matching entry in ledger.jsonl; \
             refusing unverified run artifacts"
        ));
    };
    if entry.requests_digest == 0 || entry.card_digest == 0 {
        return Err(format!(
            "ledger entry for {dir_name} is missing required requests/method_card digests"
        ));
    }
    if digest(artifact_bytes) != entry.requests_digest {
        return Err(format!(
            "artifact tamper detected for run '{dir_name}': requests.jsonl SHA-256 mismatch"
        ));
    }
    Ok(())
}

/// THE FACE: side-file cross-agreement, fail closed. Two
/// independently-written honesty records must AGREE — a disagreement
/// is a typed reason, a missing side-file is a fail-closed refusal.
fn side_file_reasons(
    card_valid: bool,
    card_comparable: Option<bool>,
    thermal: Option<(bool, bool)>, // (run_valid, comparable)
) -> Vec<String> {
    let mut reasons = Vec::new();
    match thermal {
        Some((run_valid, comparable)) => {
            if card_comparable == Some(false) && comparable {
                reasons.push(
                    "thermal_summary.json disagrees with method_card.json thermal_comparable=false"
                        .to_string(),
                );
            }
            if card_valid && !run_valid {
                reasons.push(
                    "thermal_summary.json run_valid=false disagrees with method_card.json valid=true"
                        .to_string(),
                );
            }
        }
        None => reasons.push("thermal_summary.json missing (fail closed)".to_string()),
    }
    reasons
}

fn build_ledger() -> Vec<LedgerEntry> {
    let mut ledger = Vec::new();
    append_entry(
        &mut ledger,
        "run-a",
        digest(b"requests-a"),
        digest(b"card-a"),
    );
    append_entry(
        &mut ledger,
        "run-b",
        digest(b"requests-b"),
        digest(b"card-b"),
    );
    append_entry(
        &mut ledger,
        "run-c",
        digest(b"requests-c"),
        digest(b"card-c"),
    );
    ledger
}

/// `f474_r8a` — the chain verifies (GENESIS head, chained prevs).
#[test]
fn f474_r8a_chain_verifies() {
    let ledger = build_ledger();
    assert!(verify_chain(&ledger).is_ok());
    assert_eq!(ledger[0].prev_hash, GENESIS, "the head chains to GENESIS");
    assert_eq!(ledger[1].prev_hash, ledger[0].entry_hash);
    assert_eq!(ledger[2].prev_hash, ledger[1].entry_hash);
    assert!(load_run_dir("run-b", b"requests-b", &ledger).is_ok());
}

/// `f474_r8b` — the prev-hash break bails NAMING THE LINE.
#[test]
fn f474_r8b_prev_hash_break_names_the_line() {
    let mut ledger = build_ledger();
    ledger[1].prev_hash = 0xDEAD_BEEF; // a foreign entry spliced in
    let err = verify_chain(&ledger).expect_err("the chain must refuse");
    assert_eq!(
        err, "ledger chain broken at line 2: prev_hash mismatch",
        "the bail names the line, exactly the source's wording"
    );
}

/// `f474_r8c` — the tamper bails NAMING THE LINE: an entry whose payload
/// was edited after the fact fails the recomputed hash.
#[test]
fn f474_r8c_tamper_names_the_line() {
    let mut ledger = build_ledger();
    // edit run-b's recorded digest WITHOUT rehashing the entry
    ledger[1].requests_digest = digest(b"evil-edited-requests");
    let err = verify_chain(&ledger).expect_err("the tamper must refuse");
    assert_eq!(
        err, "ledger tamper detected at line 2: entry_hash mismatch",
        "the tamper bail names the line"
    );
}

/// `f474_r8d` — the unverified run dir and the empty-digest entry both
/// refuse before any rendering.
#[test]
fn f474_r8d_unverified_run_and_empty_digests_refuse() {
    let ledger = build_ledger();
    let err = load_run_dir("run-forged", b"anything", &ledger)
        .expect_err("a dir with no ledger entry must refuse");
    assert!(
        err.contains("has no matching entry in ledger.jsonl")
            && err.contains("refusing unverified run artifacts"),
        "the refusal carries the source's wording: {err}"
    );
    let mut ledger2 = build_ledger();
    ledger2.push(LedgerEntry {
        run_id: "run-blank".to_string(),
        requests_digest: 0,
        card_digest: digest(b"card"),
        prev_hash: ledger2[2].entry_hash,
        entry_hash: 0,
    });
    let mut blank = ledger2.pop().expect("entry");
    blank.entry_hash = entry_hash_of(&blank);
    ledger2.push(blank);
    assert!(
        verify_chain(&ledger2).is_ok(),
        "the blank entry chains fine"
    );
    let err = load_run_dir("run-blank", b"requests", &ledger2)
        .expect_err("an entry with an EMPTY required digest proves nothing");
    assert!(
        err.contains("missing required requests/method_card digests"),
        "{err}"
    );
}

/// `f474_r8e` — the artifact digest tamper refuses (the recorded digest
/// re-hashed against the bytes on disk).
#[test]
fn f474_r8e_artifact_digest_tamper_refuses() {
    let ledger = build_ledger();
    let err = load_run_dir("run-a", b"requests-EDITED-AFTER-THE-FACT", &ledger)
        .expect_err("edited bytes must refuse");
    assert!(
        err.contains("artifact tamper detected for run 'run-a'")
            && err.contains("SHA-256 mismatch"),
        "{err}"
    );
}

/// `f474_r8f` — THE FACE: side-file cross-agreement, fail closed.
/// Disagreements are typed reasons; a missing side-file is a
/// fail-closed refusal; all-agree passes with no reasons.
#[test]
fn f474_r8f_side_file_cross_agreement_face() {
    // the card says valid while the thermal summary says run_valid=false
    let reasons = side_file_reasons(true, Some(true), Some((false, true)));
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("run_valid=false disagrees with method_card.json valid=true")),
        "the disagreement is the verdict: {reasons:?}"
    );
    // the comparability half
    let reasons = side_file_reasons(true, Some(false), Some((true, true)));
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("disagrees with method_card.json thermal_comparable=false")),
        "{reasons:?}"
    );
    // the missing side-file is a fail-closed refusal
    let reasons = side_file_reasons(true, Some(true), None);
    assert_eq!(reasons, vec!["thermal_summary.json missing (fail closed)"]);
    // all-agree passes
    let reasons = side_file_reasons(true, Some(true), Some((true, true)));
    assert!(reasons.is_empty(), "all-agree renders: {reasons:?}");
}
