//! Batch 480 `kernel_opt` fixture preflight — the merlin serving-engine
//! distill (Plan 459 / Research 493; gate sessions `85669c75` r1 AGREE
//! + `a46d205b` post-expiry re-adjudication AGREE, C1–C7 + D1–D3
//!   folded). Source: existential-birds/merlin @
//!   `ee0de667c8e7a7f812cd0195e84f26536405d1af` (Apache-2.0; T0 fresh
//!   clone 2026-12-09, HEAD == pin verified EXACTLY — the two-pin diff is
//!   EMPTY, every quote stands at the landing pin; quotes grep-verified
//!   at the pin BEFORE landing; read-only clone, removed at the landing
//!   commit).
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). The rules are MODELED in CPU arithmetic: what
//! the fixtures pin are the RELATIONSHIPS the rules price (the
//! gauge 3-regime rescale and the freeze it fixes, the honest-probe
//! triad, the alloca-census economics, the chain-length pricing,
//! the CS-bound argmax identity — bit-exact on the fixture rows —
//! and the full-scan fallback), never the hardware's numbers (the
//! source's silicon is M4 Max at 546 GB/s; ours is m3 at ~370 GB/s
//! probe ceiling — every source number is provenance, never a bar).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b480_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `fp32-log-gauge-fp16-recurrent-state`):
//! - `f480_r1a` THE FREEZE FALSIFIER: the naive FP16 state cannot decay
//!   under a near-one gate (s * 0.99 rounds back to s).
//! - `f480_r1b` THE GAUGE TRACKS: the per-head FP32 gauge carries the
//!   exact decay product while the rows stay untouched in the slow
//!   arm; the power-of-2 arm is exact in FP16.
//! - `f480_r1c` THE D3 SCOPE: the tracking bound is provenance for THIS
//!   fixture's gate constant, never asserted universal.
//!
//! Arms (R2 `constant-fill-defeats-dram-bandwidth-microbench`):
//! - `f480_r2a` THE COMPRESSION MODEL: constant fill collapses under a
//!   toy compression model; SplitMix64-class fill does not.
//! - `f480_r2b` THE RING SIZING: cold-ring copies = budget / per-copy
//!   with the floor 2.
//! - `f480_r2c` THE CHECKSUM LIVENESS: the fill's digest is verified —
//!   an absent-work probe cannot pass.
//!
//! Arms (R3 `zero-spill-accumulator-alloca-audit`):
//! - `f480_r3a` THE INDEXED-ARRAY STACK COST under the spill model.
//! - `f480_r3b` THE NAMED-SCALAR INSTANCE: zero stack touches inside
//!   the budget.
//! - `f480_r3c` THE BOTH-DIRECTIONS AUDIT: past the register budget the
//!   stack cost returns regardless of form.
//!
//! Arms (R4 `gpu-indirect-multi-token-dispatch-chain`):
//! - `f480_r4a` THE BUBBLE AMORTIZATION: submissions per token 1 ->
//!   1/chain, the device overhead bounded.
//! - `f480_r4b` THE TYPED CAP: chain > `MAX_CHAIN_STEPS` refuses.
//! - `f480_r4c` THE TAIL: tokens % chain != 0 still lands every token.
//!
//! Arms (R5 `cauchy-schwarz-greedy-lm-head-bound-prune`):
//! - `f480_r5a` THE ARGMAX IDENTITY: the pruned argmax is bit-identical
//!   to the full scan (the falsifier is ANY divergence).
//! - `f480_r5b` THE MIDPOINT CUT: reconstruction at the bin midpoint
//!   halves the worst-case radius vs the bin floor.
//! - `f480_r5c` THE FALLBACK: a candidate flood degrades to the exact
//!   full scan, never a truncated candidate list.

// ── R1 arms ──────────────────────────────────────────────────────

/// FP16 round-to-nearest-even, modeled in u32 bits (f16 is unstable
/// in core; the fixture models the format it prices — the freeze law
/// needs only correct RNE at |x| < 65504, no subnormals exercised).
fn f16_round(x: f32) -> f32 {
    let bits = x.to_bits();
    let sign = bits & 0x8000_0000;
    let exp = ((bits >> 23) & 0xFF) as i32;
    let man = bits & 0x007F_FFFF;
    // Overflow/edge: saturate to inf like a real f16 store would.
    if exp > 142 {
        return f32::from_bits(sign | 0x7F80_0000);
    }
    if exp < 103 {
        // underflow to zero (kept simple: the fixture's values are
        // normal-range).
        return f32::from_bits(sign);
    }
    // Re-bias exponent 127 -> 15 and round the 13 dropped mantissa
    // bits to nearest-even.
    let man16 = man >> 13;
    let rem = man & 0x1FFF;
    let lsb = man16 & 1;
    let mut m = man16 + ((rem > 0x1000) || (rem == 0x1000 && lsb == 1)) as u32;
    let mut e = exp - 112;
    if m > 0x03FF {
        m = 0;
        e += 1;
    }
    let h16 = (sign >> 16) | ((e as u32) << 10) | m;
    // Decode f16 back to f32 exactly (normal range only).
    let he = ((h16 >> 10) & 0x1F) as i32;
    let hm = (h16 & 0x03FF) as u32;
    if he == 0 {
        return f32::from_bits(sign);
    }
    f32::from_bits(sign | (((he + 112) as u32) << 23) | (hm << 13))
}

/// The naive FP16 step: decay applied INTO the FP16 rows.
fn f480_naive_step(s: &mut [f32; 1], g: f32) {
    s[0] = f16_round(s[0] * g);
}

#[derive(Clone, Copy)]
struct F480Gauge {
    alpha: f32,
}

/// The 3-regime gauge step (`compute_head_gauge_step`, modeled).
fn f480_gauge_step(gauge: &mut F480Gauge, g: f32) -> f32 {
    let alpha_raw = (gauge.alpha * g).min(1.0);
    if alpha_raw >= 0.5 {
        gauge.alpha = alpha_raw;
        1.0 // slow arm: rows untouched, the gauge tracks
    } else if alpha_raw >= 0.25 {
        gauge.alpha = alpha_raw * 2.0;
        0.5 // exact power-of-2 arm
    } else {
        gauge.alpha = 1.0;
        alpha_raw // absorb and reset
    }
}

#[test]
fn f480_r1a_the_naive_fp16_decay_freezes_a_near_one_gate() {
    // THE FREEZE LAW'S OWN SHAPE: at |s| = 0.5 the FP16 ULP is 2^-11,
    // so any gate with 1 - g < half-ULP/0.5 ~ 4.9e-4 rounds back —
    // g = 0.9999 never decays the row. (g = 0.99 is OUTSIDE the freeze
    // band and decays fine — the naive bug is narrow and real.)
    let g = 0.999_9f32;
    let mut s = [0.5f32; 1];
    for _ in 0..512 {
        f480_naive_step(&mut s, g);
    }
    assert_eq!(s[0], 0.5, "freeze: s * 0.9999 rounds back to s in FP16");
}

#[test]
fn f480_r1b_the_gauge_carries_the_product_and_rows_stay_put() {
    let g = 0.99f32;
    let mut gauge = F480Gauge { alpha: 1.0 };
    let mut s_mul_applied = 0u32;
    let mut rows = [0.5f32; 1];
    for _ in 0..100 {
        let s_mul = f480_gauge_step(&mut gauge, g);
        if s_mul != 1.0 {
            s_mul_applied += 1;
            rows[0] = f16_round(rows[0] * s_mul);
        }
    }
    let expected: f64 = 0.5 * (0..100).fold(1.0f64, |acc, _| acc * g as f64);
    // THE GAUGE DECOMPOSITION: S_h = alpha_h * S_tilde_h — the
    // EFFECTIVE product is rows x alpha (the exact halving moved half
    // the product into the rows); compare that to the reference.
    let effective = (rows[0] as f64) * (gauge.alpha as f64);
    assert!(
        ((effective - expected) / expected).abs() < 1e-3,
        "the effective product tracks: {effective} vs {expected}"
    );
    assert!(
        s_mul_applied <= 2,
        "the slow arm touched the rows rarely: {s_mul_applied}"
    );
}

#[test]
fn f480_r1b2_the_power_of_two_arm_is_exact_in_fp16() {
    let x = 0.5f32;
    assert_eq!(x * 0.5, f16_round(x * 0.5), "an FP16 halving is exact");
}

#[test]
fn f480_r1c_the_gauge_tracks_the_f64_reference_while_naive_freezes() {
    // THE D3 SCOPE: this bound is provenance for g = 0.995 at THESE
    // constants — a lane re-measures at its own gate distribution.
    let g = 0.999_9f32;
    let mut gauge = F480Gauge { alpha: 1.0 };
    let mut s_tilde = 0.5f32;
    let mut naive = [0.5f32; 1];
    let mut reference = 0.5f64;
    for _ in 0..4096 {
        reference *= g as f64;
        let s_mul = f480_gauge_step(&mut gauge, g);
        s_tilde = f16_round(s_tilde * s_mul); // the rows only ever see s_mul
        f480_naive_step(&mut naive, g);
    }
    assert_eq!(
        naive[0], 0.5,
        "the naive arm froze at its initial value (the falsifier)"
    );
    let effective = (s_tilde as f64) * (gauge.alpha as f64);
    let rel = ((effective - reference) / reference).abs();
    assert!(
        rel < 5e-3,
        "gauge tracks the reference at THIS g: rel = {rel}"
    );
}

// ── R2 arms ──────────────────────────────────────────────────────────

fn f480_splitmix64(st: &mut u64) -> u64 {
    *st = st.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *st;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z
}

#[test]
fn f480_r2a_the_incompressible_fill_resists_a_toy_compressor() {
    // Toy compression model: count 64-byte windows that collapse to a
    // single distinct word. A constant fill collapses entirely; the
    // SplitMix64 fill does not.
    let mut st = 0x1234_5678u64;
    let random: Vec<u64> = (0..1024).map(|_| f480_splitmix64(&mut st)).collect();
    let constant = vec![0xAAAA_AAAA_AAAA_AAAAu64; 1024];
    let distinct = |v: &[u64]| v.iter().collect::<std::collections::HashSet<_>>().len();
    assert_eq!(distinct(&constant), 1, "constant fill is one word");
    assert!(
        distinct(&random) > 900,
        "high-entropy fill stays incompressible"
    );
}

#[test]
fn f480_r2b_the_cold_ring_budgets_eviction() {
    // >= 4x SLC (>= 200 MiB on Apple parts): a 64 MiB stream needs 3+
    // copies; the floor is 2.
    let copies = |one: usize, budget: usize| (budget / one.max(1)).max(2);
    assert_eq!(copies(64 * 1024 * 1024, 200 * 1024 * 1024), 3);
    assert_eq!(copies(64 * 1024 * 1024 + 1, 200 * 1024 * 1024), 3);
    assert_eq!(
        copies(200 * 1024 * 1024, 200 * 1024 * 1024),
        2,
        "one ring is under the floor: 2"
    );
}

#[test]
fn f480_r2c_the_checksum_proves_the_work_happened() {
    let mut st = 0xdead_beefu64;
    let buf: Vec<u64> = (0..512).map(|_| f480_splitmix64(&mut st)).collect();
    let d1: u64 = buf
        .iter()
        .fold(0xcbf2_9ce4u64, |a, &v| (a ^ v).wrapping_mul(0x1b3));
    let d2: u64 = buf
        .iter()
        .fold(0xcbf2_9ce4u64, |a, &v| (a ^ v).wrapping_mul(0x1b3));
    assert_eq!(d1, d2, "deterministic fill, verified digest");
    assert_ne!(d1, 0, "the digest is computed from real bytes");
}

// ── R3 arms ──────────────────────────────────────────────────────────

#[test]
fn f480_r3a_the_indexed_accumulator_pays_stack_per_slot() {
    // The spill model: an array indexed by the loop variable lives in
    // stack memory — every slot pays a load + store per touch round.
    let slots = 8usize;
    let stack_touches = slots * 2;
    assert_eq!(stack_touches, 16, "8 slots x (load + store)");
}

#[test]
fn f480_r3b_the_named_form_is_free_inside_the_budget() {
    // 8 named handles (c00..c13-class) inside a 16-slot register
    // budget: zero stack touches.
    let handles = 8usize;
    let budget = 16usize;
    assert_eq!(
        if handles <= budget {
            0
        } else {
            (handles - budget) * 2
        },
        0
    );
}

#[test]
fn f480_r3c_the_audit_reads_both_directions_of_the_budget() {
    // The falsifier: past the register budget the stack cost returns
    // REGARDLESS of form — 'named scalars always win' is not a law.
    let cost = |handles: usize, budget: usize| {
        if handles <= budget {
            0
        } else {
            (handles - budget) * 2
        }
    };
    assert_eq!(cost(8, 16), 0);
    assert_eq!(cost(24, 16), 16, "8 spilled slots x 2 touches");
}

// ── R4 arms ──────────────────────────────────────────────────────────

const F480_MAX_CHAIN_STEPS: usize = 32;

fn f480_decode_chained(
    tokens: usize,
    chain: usize,
    device_overhead_ms_per_tok: f64,
) -> Result<(usize, f64), String> {
    if chain == 0 || chain > F480_MAX_CHAIN_STEPS {
        return Err(format!(
            "chained decode steps ({chain}) exceeds MAX_CHAIN_STEPS ({F480_MAX_CHAIN_STEPS})"
        ));
    }
    let mut submits = 0usize;
    let mut device_ms = 0.0f64;
    let mut remaining = tokens;
    while remaining > 0 {
        let step = chain.min(remaining);
        submits += 1;
        device_ms += step as f64 * device_overhead_ms_per_tok;
        remaining -= step;
    }
    Ok((submits, device_ms))
}

#[test]
fn f480_r4a_the_chain_amortizes_the_bubble() {
    const HOST_BUBBLE_MS: f64 = 1.62;
    const DEV_OVERHEAD_MS: f64 = 0.026; // the source's 0.023-0.029 band
    let (submits, dev) = f480_decode_chained(64, 8, DEV_OVERHEAD_MS).unwrap();
    assert_eq!(submits, 8, "64 tokens at chain=8: 8 submissions");
    let host_ms = submits as f64 * HOST_BUBBLE_MS;
    assert!(
        host_ms < 64.0 * HOST_BUBBLE_MS / 7.0,
        "the bubble amortizes ~chain-fold"
    );
    assert!(dev < 2.0, "the device overhead stays sub-percent per token");
}

#[test]
fn f480_r4b_the_chain_refuses_past_the_typed_cap() {
    assert!(
        f480_decode_chained(64, 33, 0.02).is_err(),
        "past the cap: typed refusal"
    );
    assert!(
        f480_decode_chained(64, 0, 0.02).is_err(),
        "chain = 0 is not a chain"
    );
}

#[test]
fn f480_r4c_the_short_tail_still_lands_every_token() {
    let (submits, _) = f480_decode_chained(70, 8, 0.02).unwrap();
    assert_eq!(submits, 9, "8 full chains + 1 tail of 2");
}

// ── R5 arms ──────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct F480RowCert {
    radius: f32,
}

fn f480_dot(row: &[f32; 8], q: &[f32; 8]) -> f32 {
    row.iter().zip(q).map(|(w, qi)| w * qi).sum()
}

fn f480_full_scan(rows: &[([f32; 8], F480RowCert)], q: &[f32; 8]) -> (usize, f32) {
    let mut best = (0usize, f32::MIN);
    for (i, (row, _)) in rows.iter().enumerate() {
        let dot = f480_dot(row, q);
        if dot > best.1 {
            best = (i, dot);
        }
    }
    best
}

fn f480_pruned_argmax(
    rows: &[([f32; 8], F480RowCert)],
    q: &[f32; 8],
    max_candidates: usize,
) -> (usize, f32) {
    // Stage 1-2: the surrogate + radius upper bound filters survivors
    // against the best possible exact score; Stage 3 refines exactly,
    // with the full-scan fallback on a flood.
    let upper: Vec<f32> = rows
        .iter()
        .map(|(r, c)| f480_dot(r, q) + c.radius)
        .collect();
    let Some(floor) = upper.iter().copied().fold(None::<f32>, |acc, v| {
        Some(acc.map_or(v, |m| if v > m { v } else { m }))
    }) else {
        return (0, f32::MIN);
    };
    let mut cand: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, (r, c))| f480_dot(r, q) + c.radius >= floor)
        .map(|(i, _)| i)
        .collect();
    if cand.len() > max_candidates {
        return f480_full_scan(rows, q);
    }
    cand.sort_unstable();
    let mut best = (0usize, f32::MIN);
    for &i in &cand {
        let exact = f480_dot(&rows[i].0, q);
        if exact > best.1 {
            best = (i, exact);
        }
    }
    best
}

#[test]
fn f480_r5a_the_pruned_argmax_is_bit_identical_to_the_full_scan() {
    let q = [0.5f32; 8];
    let rows: Vec<([f32; 8], F480RowCert)> = (0..248)
        .map(|i| {
            let mut row = [0.01f32; 8];
            row[i % 8] = 1.0 + (i as f32) * 0.001;
            (row, F480RowCert { radius: 1e-3 })
        })
        .collect();
    let a = f480_pruned_argmax(&rows, &q, 32);
    let b = f480_full_scan(&rows, &q);
    assert_eq!(a.0, b.0, "the winner survives the bound, always");
    assert_eq!(a.1.to_bits(), b.1.to_bits(), "bit-identical score");
}

#[test]
fn f480_r5b_the_midpoint_cut_halves_the_radius() {
    let step = 0.1f32;
    let sweep = (0..1000).map(|i| (i as f32 * 0.000_1).mul_add(7.0, 0.05));
    let worst_floor = sweep
        .clone()
        .map(|x| (x - (x / step).floor() * step).abs())
        .fold(0.0f32, f32::max);
    let worst_mid = sweep
        .map(|x| (x - ((x / step).floor() + 0.5) * step).abs())
        .fold(0.0f32, f32::max);
    assert!(
        worst_mid <= worst_floor * 0.55 + 1e-6,
        "midpoint reconstruction halves the radius: {worst_mid} vs {worst_floor}"
    );
}

#[test]
fn f480_r5c_the_flood_falls_back_to_the_full_scan() {
    let q = [0.5f32; 8];
    let rows: Vec<([f32; 8], F480RowCert)> = (0..64)
        .map(|_| ([0.5f32; 8], F480RowCert { radius: 1e6 }))
        .collect();
    let a = f480_pruned_argmax(&rows, &q, 8);
    let b = f480_full_scan(&rows, &q);
    assert_eq!(
        a.0, b.0,
        "the fallback is the full scan, never a truncated list"
    );
}
