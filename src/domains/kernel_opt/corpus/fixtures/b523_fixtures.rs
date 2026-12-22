//! Batch 523 fixtures — the dunno-engine follow-up slice (Plan 499).
//! ORIGINAL deterministic models of each rule's decision — never source
//! text. Standalone: `rustc --edition 2021 --test b523_fixtures.rs`
//! (debug AND `-C opt-level=3`), zero deps, zero warnings under `-D
//! warnings` at the standalone gate; embedded in the corpus gates via
//! the `tests.rs` include chain.
//!
//! F1 (S1, vmm-usage-counter-charges-physical-not-mappings): the ledger
//!     follows PHYSICAL lifetime — charge once at create, mappings touch
//!     nothing, failed releases stay counted, shared pages charge to the
//!     first holder and transfer as counted orphan bytes.
//! F2 (S2, adaptive-block-scale-evaluates-declared-candidates-by-mae):
//!     the declared adaptive scale rule evaluates both candidate
//!     divisors per block, picks strictly-lower block MAE, ties keep the
//!     legacy rule, and the warp-quad form is uniform across lanes.
//! F3 (S3 face, `gpu_77` per-pair specials fallback): the paired
//!     placement decode stays exhaustive over all 256 codes — either
//!     lane a special routes the pair through the exact decoder; both
//!     arms agree bit-for-bit everywhere.

#![allow(dead_code)]
#![deny(warnings)]

use std::collections::HashMap;

// ─────────────────────────────── F1 (S1) ───────────────────────────────

#[derive(Default)]
struct UsageLedger {
    device_bytes: usize,
}

struct PhysicalCharge;

impl PhysicalCharge {
    /// reserve is a permission check; finish(allocated=false) discards a
    /// failed create without ever entering the counter.
    fn reserve(ledger: &mut UsageLedger, bytes: usize) -> Result<(), &'static str> {
        if ledger.device_bytes.saturating_add(bytes) > (1 << 40) {
            return Err("no headroom");
        }
        Ok(())
    }

    fn finish(ledger: &mut UsageLedger, bytes: usize, allocated: bool) {
        if allocated {
            ledger.device_bytes += bytes;
        }
    }

    /// release only on a successful free — a failed release keeps the
    /// bytes counted because the bytes still exist.
    fn release(ledger: &mut UsageLedger, bytes: usize, free_ok: bool, warned: &mut usize) {
        if free_ok {
            ledger.device_bytes = ledger.device_bytes.saturating_sub(bytes);
        } else {
            *warned += 1;
        }
    }
}

struct Vmm {
    ledger: UsageLedger,
    mapped: usize,
}

impl Vmm {
    /// the physical allocation is charged ONCE here, never at map.
    fn alloc_physical(&mut self, bytes: usize, create_ok: bool) -> Result<(), &'static str> {
        PhysicalCharge::reserve(&mut self.ledger, bytes)?;
        // errdefer shape: a failed create releases the reservation
        // through finish(allocated=false) — the counter never sees it.
        let created = create_ok;
        PhysicalCharge::finish(&mut self.ledger, bytes, created);
        if created {
            Ok(())
        } else {
            Err("cuMemCreate failed")
        }
    }

    fn map_physical(&mut self) {
        self.mapped += 1; // NO counter touch — mapping is aliasing
    }

    fn free_physical(&mut self, bytes: usize, release_ok: bool, warned: &mut usize) {
        PhysicalCharge::release(&mut self.ledger, bytes, release_ok, warned);
    }
}

#[derive(Clone, Copy)]
struct Page {
    snaps: u32,
    owner: u32,
    bytes: usize,
}

#[derive(Default)]
struct Pool {
    pages: Vec<Page>,
    orphan_bytes: usize,
}

impl Pool {
    /// returns the bytes THIS snapshot is charged (0 for a later holder)
    fn snapshot(&mut self, page_idx: usize, id: u32) -> usize {
        let page = &mut self.pages[page_idx];
        page.snaps += 1;
        if page.snaps == 1 {
            page.owner = id;
            page.bytes
        } else {
            0
        }
    }

    /// the charged holder drops: the bytes transfer to the cache's own
    /// counted spare (`orphan_bytes`) — never off the books.
    fn charged_holder_dropped(&mut self, page_idx: usize) -> usize {
        let page = &mut self.pages[page_idx];
        page.owner = 0;
        if page.snaps > 0 {
            self.orphan_bytes += page.bytes;
        }
        page.bytes
    }
}

#[test]
fn f1_one_physical_charge_three_mappings_one_mib() {
    let warned = 0usize;
    let mut vmm = Vmm {
        ledger: UsageLedger::default(),
        mapped: 0,
    };
    vmm.alloc_physical(1 << 20, true).expect("create");
    for _ in 0..3 {
        vmm.map_physical();
    }
    assert_eq!(
        vmm.ledger.device_bytes,
        1 << 20,
        "the counter follows the physical allocation"
    );
    assert_eq!(vmm.mapped, 3);
    assert_eq!(warned, 0);
}

#[test]
fn f1_failed_create_never_enters_the_counter() {
    let mut vmm = Vmm {
        ledger: UsageLedger::default(),
        mapped: 0,
    };
    assert!(vmm.alloc_physical(4096, false).is_err());
    assert_eq!(
        vmm.ledger.device_bytes, 0,
        "reserve discarded by finish(allocated=false)"
    );
}

#[test]
fn f1_failed_release_keeps_the_bytes_counted() {
    let mut warned = 0usize;
    let mut vmm = Vmm {
        ledger: UsageLedger::default(),
        mapped: 0,
    };
    vmm.alloc_physical(1 << 20, true).expect("create");
    vmm.free_physical(1 << 20, false, &mut warned);
    assert_eq!(warned, 1, "the failed release is loud");
    assert_eq!(
        vmm.ledger.device_bytes,
        1 << 20,
        "resident bytes stay on the books"
    );
    vmm.free_physical(1 << 20, true, &mut warned);
    assert_eq!(vmm.ledger.device_bytes, 0);
}

#[test]
fn f1_shared_page_charges_to_first_holder_and_transfers_on_drop() {
    let mut pool = Pool {
        pages: vec![Page {
            snaps: 0,
            owner: 0,
            bytes: 65536,
        }],
        orphan_bytes: 0,
    };
    let s1 = pool.snapshot(0, 11);
    let s2 = pool.snapshot(0, 12);
    let s3 = pool.snapshot(0, 13);
    assert_eq!(s1, 65536, "the first holder carries the charge");
    assert_eq!(s2, 0, "a later holder adds only the refcount");
    assert_eq!(s3, 0);
    assert_eq!(pool.orphan_bytes, 0);
    pool.charged_holder_dropped(0);
    assert_eq!(
        pool.orphan_bytes, 65536,
        "the bytes transfer to the counted spare"
    );
    assert_eq!(pool.pages[0].owner, 0);
    assert_eq!(
        pool.pages[0].snaps, 3,
        "the surviving holders keep their refcounts"
    );
}

// ─────────────────────────────── F2 (S2) ───────────────────────────────

/// e2m1 magnitude ladder: code -> value (the format's own table).
fn e2m1_mag(mag_code: u32) -> f32 {
    const LADDER: [f32; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0];
    LADDER[(mag_code & 7) as usize]
}

/// quantize one value under a scale multiplier and dequantize it back
/// (nearest e2m1 magnitude code, saturating at 6; ties keep the lower
/// rung — deterministic first-best; sign handled by caller since MAE
/// reads absolute values).
fn round_trip(a: f32, mul: f32, deq: f32) -> f32 {
    let q = (a * mul).clamp(0.0, 6.0);
    let mut best = (f32::MAX, 0u32);
    for c in 0..8u32 {
        let d = (q - e2m1_mag(c)).abs();
        if d < best.0 {
            best = (d, c);
        }
    }
    e2m1_mag(best.1) * deq
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Scale {
    sf8: u32,
    mul: f32,
}

/// the shared candidate scorer: divisor is a parameter.
fn block_scale_with_inv_max(amax: f32, g: f32, inv_max: f32, sf_out: &mut f32) -> Scale {
    // simplified e4m3 byte: clamped linear proxy, monotone in the input
    let sf8 = ((g * amax * inv_max).max(0.0) as u32).min(448);
    let sf = sf8 as f32;
    *sf_out = sf;
    Scale {
        sf8,
        mul: if sf > 0.0 { g / sf } else { 0.0 },
    }
}

/// the legacy member of the candidate set.
fn block_scale_legacy(amax: f32, g: f32) -> Scale {
    block_scale_with_inv_max(amax, g, 1.0 / 6.0, &mut 0.0)
}

/// the declared adaptive selection (16 values, one holder).
fn block_scale_fouroversix_16(block: &[f32; 16], amax: f32, g: f32) -> Scale {
    let mut sf6 = 0.0f32;
    let mut sf4 = 0.0f32;
    let sc6 = block_scale_with_inv_max(amax, g, 1.0 / 6.0, &mut sf6);
    if !(amax > 0.0) || !(g > 0.0) {
        return sc6; // degenerate inputs keep the legacy rule
    }
    let sc4 = block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut sf4);
    if sc4.sf8 == sc6.sf8 || !(sf4 > 0.0) {
        return sc6; // same byte or invalid candidate: no selection to make
    }
    let inv_g = 1.0 / g;
    let (deq6, deq4) = (sf6 * inv_g, sf4 * inv_g);
    let (mut mae6, mut mae4) = (0.0f32, 0.0f32);
    for v in block {
        let a = v.abs();
        mae6 += (a - round_trip(a, sc6.mul, deq6)).abs();
        mae4 += (a - round_trip(a, sc4.mul, deq4)).abs();
    }
    if mae4 < mae6 { sc4 } else { sc6 } // ties keep amax/6
}

/// the warp-quad form: every lane computes BOTH candidates over its own
/// 4 values (an invalid lane contributes ZERO — never an early return),
/// the per-lane MAEs cross-reduce through the xor tree so every lane
/// holds the SAME warp total, and ONE uniform select follows — the
/// uniformity is a correctness property of the shuffle, not a style note.
fn block_scale_fouroversix_quad_warp(
    lanes: &[[f32; 4]; 4],
    amax: f32,
    g: f32,
    lane_valid: &[bool; 4],
) -> (Scale, [f32; 4], [f32; 4]) {
    let mut sf6 = 0.0f32;
    let mut sf4 = 0.0f32;
    let sc6 = block_scale_with_inv_max(amax, g, 1.0 / 6.0, &mut sf6);
    let sc4 = block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut sf4);
    // the candidate-validity guard is WARP-level (the bytes are warp
    // shared); a lane's own invalidity kills only its partial.
    let warp_valid = amax > 0.0 && g > 0.0 && sf4 > 0.0 && sc4.sf8 != sc6.sf8;
    let inv_g = if warp_valid { 1.0 / g } else { 0.0 };
    let (deq6, deq4) = (sf6 * inv_g, sf4 * inv_g);
    let mut m6 = [0.0f32; 4];
    let mut m4 = [0.0f32; 4];
    for (l, vals) in lanes.iter().enumerate() {
        // NO early return on an invalid lane — it computes and adds zero.
        if warp_valid && lane_valid[l] {
            for v in vals {
                let a = v.abs();
                m6[l] += (a - round_trip(a, sc6.mul, deq6)).abs();
                m4[l] += (a - round_trip(a, sc4.mul, deq4)).abs();
            }
        }
    }
    // the xor-tree total (shfl_xor 1 + 2): every lane holds the SAME sum
    let m6_total: f32 = m6.iter().sum();
    let m4_total: f32 = m4.iter().sum();
    let pick = if warp_valid && m4_total < m6_total {
        sc4
    } else {
        sc6
    };
    (pick, m6, m4)
}

#[test]
fn f2_adaptive_selection_picks_the_lower_mae_candidate() {
    // rung-aligned mixed block: every value is an exact multiple of
    // amax/4's half-steps (0,1,2,3,4,6,8 over sf4=2) but the legacy
    // byte (floor(8/6)=1) parks the two amax values at ladder rung 6 —
    // mae4 = 0 < mae6 = 2 → the adaptive rule moves off the legacy byte.
    let amax = 8.0f32;
    let mut block = [0.0f32; 16];
    for (i, v) in block.iter_mut().enumerate() {
        *v = match i {
            0..=3 => 1.0,
            4..=7 => 2.0,
            8..=11 => 3.0,
            12..=13 => 4.0,
            _ => 8.0,
        };
    }
    let g = 1.0f32;
    let picked = block_scale_fouroversix_16(&block, amax, g);
    let legacy = block_scale_legacy(amax, g);
    assert_ne!(
        picked.sf8, legacy.sf8,
        "the adaptive rule moved off the legacy byte"
    );
    assert_eq!(
        picked,
        block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut 0.0)
    );
}

#[test]
fn f2_ties_and_guards_keep_the_legacy_rule() {
    let g = 1.0f32;
    // degenerate amax: the adaptive path never arms
    let picked0 = block_scale_fouroversix_16(&[0.0; 16], 0.0, g);
    assert_eq!(picked0, block_scale_legacy(0.0, g));
    // zero g: same refusal
    let pickedg = block_scale_fouroversix_16(&[1.0; 16], 4.0, 0.0);
    assert_eq!(
        pickedg,
        block_scale_with_inv_max(4.0, 0.0, 1.0 / 6.0, &mut 0.0)
    );
}

#[test]
fn f2_selection_is_deterministic_and_legacy_on_ties() {
    let g = 1.0f32;
    let block = [3.0f32; 16];
    let a = block_scale_fouroversix_16(&block, 3.0, g);
    let b = block_scale_fouroversix_16(&block, 3.0, g);
    assert_eq!(a, b, "same input, same pick");
    // tiny amax: both divisors floor to the SAME proxy byte (0) — the
    // same-byte guard keeps the legacy rule (no churn on ties)
    let tiny = block_scale_fouroversix_16(&[0.000_1; 16], 0.000_1, g);
    let legacy_tiny = block_scale_legacy(0.000_1, g);
    assert_eq!(tiny, legacy_tiny, "same sf8 byte: legacy kept");
}

#[test]
fn f2_warp_quad_select_is_uniform_across_lanes() {
    let g = 1.0f32;
    let amax = 8.0f32;
    // 4 lanes x 4 values = 16; lanes 1 and 3 carry the two amax values
    // (the only values whose MAE differs between candidates — lanes 0/2
    // read zero under both) — the xor-tree totals still select ONE scale.
    let lanes = [
        [1.0f32, 2.0, 3.0, 4.0],
        [2.0f32, 3.0, 4.0, 8.0],
        [1.0f32, 2.0, 3.0, 4.0],
        [2.0f32, 3.0, 4.0, 8.0],
    ];
    let all_valid = [true; 4];
    let (pick, m6, m4) = block_scale_fouroversix_quad_warp(&lanes, amax, g, &all_valid);
    assert_eq!(
        pick,
        block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut 0.0),
        "the warp total picks the lower-MAE candidate"
    );
    assert_eq!(
        m6.iter().sum::<f32>(),
        4.0,
        "lanes 1+3 carry the legacy's amax error (2.0 each)"
    );
    assert_eq!(
        m4.iter().sum::<f32>(),
        0.0,
        "the adaptive candidate reconstructs exactly"
    );
}

#[test]
fn f2_warp_quad_invalid_lane_contributes_zero_and_stays_uniform() {
    let g = 1.0f32;
    let amax = 8.0f32;
    let lanes = [
        [1.0f32, 2.0, 3.0, 4.0],
        [2.0f32, 3.0, 4.0, 8.0],
        [1.0f32, 2.0, 3.0, 4.0],
        [2.0f32, 3.0, 4.0, 8.0],
    ];
    let mut lane_valid = [true; 4];
    lane_valid[2] = false;
    let (pick, m6, m4) = block_scale_fouroversix_quad_warp(&lanes, amax, g, &lane_valid);
    assert_eq!(
        m6[2], 0.0,
        "the invalid lane contributes zero — no panic, no early return"
    );
    assert_eq!(m4[2], 0.0);
    assert_eq!(
        pick,
        block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut 0.0),
        "the invalid lane never forks the select"
    );
}

#[test]
fn f2_e2m1_ladder_is_the_error_metrics_own_table() {
    // the reconstruction values the MAE reads through are the format's
    assert_eq!(e2m1_mag(0), 0.0);
    assert_eq!(e2m1_mag(1), 0.5);
    assert_eq!(e2m1_mag(3), 1.5);
    assert_eq!(e2m1_mag(5), 3.0);
    assert_eq!(e2m1_mag(7), 6.0);
    assert_eq!(
        e2m1_mag(0x0F),
        6.0,
        "sign-bit codes read through the magnitude mask"
    );
}

// ─────────────────────── F3 (S3 face, gpu_77) ──────────────────────────

/// the exact bit-surgery decoder: all 256 codes exact — subnormals,
/// signed zeros, NaN. (f32 bits compared, per the source's own test.)
fn e4m3_exact(code: u8) -> f32 {
    let e = ((code as u32) >> 3) & 15;
    let m = (code as u32) & 7;
    if e == 15 && m == 7 {
        return f32::from_bits(0x7fc0_0000);
    }
    let v = if e == 0 {
        (m as f32) * 0.001_953_125 // 2^-9 per mantissa step
    } else {
        f32::from_bits(((e + 120) << 23) | (m << 20))
    };
    if code & 128 != 0 { -v } else { v }
}

/// the scalar fast arm: f16 bit placement, *256 bias restore.
/// exact for every NON-special code (the placement trick).
fn e4m3_half_fast(code: u8) -> f32 {
    if (code & 0x7F) == 0x7F {
        return e4m3_exact(code); // NaN signalmagnitude routes exact
    }
    let h: u16 = (((code as u32) & 0x7F) << 7) as u16 | (((code as u32) & 0x80) << 8) as u16;
    f16_bits_to_f32(h) * 256.0
}

fn f16_bits_to_f32(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0f32 } else { 1.0 };
    let e = ((h >> 10) & 0x1F) as i32;
    let m = (h & 0x03FF) as u32;
    if e == 0 {
        return sign * (m as f32) * 2f32.powi(-24);
    }
    if e == 31 {
        return f32::NAN;
    }
    sign * f32::from_bits(((e as u32) + 112) << 23 | (m << 13))
}

/// the PAIRED fast arm: two bytes per u16 — either lane a special
/// routes BOTH lanes through the exact decoder (the per-pair fallback).
fn e4m3_pair_scaled(w: u16) -> (f32, f32) {
    let lo = (w & 0xFF) as u8;
    let hi = ((w >> 8) & 0xFF) as u8;
    if (w & 0x7F) == 0x7F || (w & 0x7F00) == 0x7F00 {
        return (e4m3_exact(lo) * 0.003_906_25, e4m3_exact(hi) * 0.003_906_25);
    }
    // pair placement: both lanes through the scalar fast arm, *2^-8
    (
        e4m3_half_fast(lo) * 0.003_906_25,
        e4m3_half_fast(hi) * 0.003_906_25,
    )
}

#[test]
fn f3_pair_arm_is_exhaustive_over_all_256_codes() {
    // the source's own instrument: every code, BIT-IDENTITY against the
    // reference; NaN handled as its own arm (bit compare, not ==).
    for i in 0..256u32 {
        let code = i as u8;
        let reference = e4m3_exact(code);
        // scalar fast arm (finite codes only — specials route exact)
        let fast = e4m3_half_fast(code);
        if reference.is_nan() {
            assert!(fast.is_nan(), "code {code:#04x}: fast arm must signal NaN");
        } else {
            assert_eq!(
                reference.to_bits(),
                fast.to_bits(),
                "code {code:#04x}: scalar fast arm must be bit-identical"
            );
        }
    }
}

#[test]
fn f3_pair_with_specials_guard_stays_bit_exact_everywhere() {
    // every 2-byte pair: the guarded pair arm agrees with the exact
    // decoder * 2^-8 on BOTH lanes — including pairs carrying 0x7F/0xFF.
    for i in 0..256u32 {
        for j in 0..256u32 {
            let w = (i | (j << 8)) as u16;
            let (got_lo, got_hi) = e4m3_pair_scaled(w);
            let want_lo = e4m3_exact((w & 0xFF) as u8) * 0.003_906_25;
            let want_hi = e4m3_exact(((w >> 8) & 0xFF) as u8) * 0.003_906_25;
            assert_pair_lane(w, 0, got_lo, want_lo);
            assert_pair_lane(w, 1, got_hi, want_hi);
        }
    }
}

fn assert_pair_lane(w: u16, lane: usize, got: f32, want: f32) {
    if want.is_nan() {
        assert!(
            got.is_nan(),
            "w {w:#06x} lane {lane}: pair arm must signal NaN"
        );
    } else {
        assert_eq!(
            want.to_bits(),
            got.to_bits(),
            "w {w:#06x} lane {lane}: pair arm must be bit-identical to exact*2^-8"
        );
    }
}

#[test]
fn f3_unguarded_pair_arm_would_poison_the_nan_code() {
    // the negative control: WITHOUT the guard, the NaN code 0x7F decodes
    // as a FINITE value through the placement (the all-ones magnitude
    // lands in the f16 exponent field) — the hazard the fallback kills.
    let nan_code = 0x7Fu8;
    let h: u16 = (((nan_code as u32) & 0x7F) << 7) as u16;
    let unguarded = f16_bits_to_f32(h) * 256.0;
    assert!(
        !unguarded.is_nan(),
        "the placement turns 0x7F into a finite value"
    );
    assert!(
        unguarded.is_finite(),
        "specifically: a finite wrong value, not NaN"
    );
    assert_eq!(
        unguarded, 480.0,
        "the unguarded decode of the NaN code reads 480.0"
    );
    assert!(
        e4m3_half_fast(nan_code).is_nan(),
        "the guarded arm signals NaN"
    );
}

#[test]
fn f3_signed_zero_preserved_through_both_arms() {
    // -0.0 (code 0x80) and +0.0 (code 0x00) — the exact decoder's
    // signed-zero contract rides the fast arms bit-for-bit.
    assert_eq!(e4m3_exact(0x80).to_bits(), 0x8000_0000, "exact: -0.0");
    assert_eq!(e4m3_exact(0x00).to_bits(), 0.0f32.to_bits(), "exact: +0.0");
    assert_eq!(
        e4m3_half_fast(0x80).to_bits(),
        (-0.0f32).to_bits(),
        "fast: -0.0"
    );
    assert_eq!(
        e4m3_half_fast(0x00).to_bits(),
        0.0f32.to_bits(),
        "fast: +0.0"
    );
}

#[test]
fn f3_subnormals_survive_the_fast_arm() {
    // subnormal codes (e == 0, m != 0): exact decoder via the 2^-9 step,
    // fast arm via f16's own subnormal regime — both land the same bits.
    for code in 0x01u8..=0x07 {
        let reference = e4m3_exact(code);
        let fast = e4m3_half_fast(code);
        assert_eq!(reference.to_bits(), fast.to_bits(), "code {code:#04x}");
        for code in 0x81u8..=0x87 {
            let reference = e4m3_exact(code);
            let fast = e4m3_half_fast(code);
            assert_eq!(reference.to_bits(), fast.to_bits(), "code {code:#04x}");
        }
    }
}

#[test]
fn f3_word_census_keyed_lane_map_is_complete() {
    // the pair decomposition covers both lanes of every word exactly
    // once — the even/odd byte split is a bijection over u16.
    let mut seen: HashMap<u16, (u8, u8)> = HashMap::new();
    for i in 0..256u32 {
        for j in 0..256u32 {
            let w = (i | (j << 8)) as u16;
            seen.insert(w, ((w & 0xFF) as u8, ((w >> 8) & 0xFF) as u8));
        }
    }
    assert_eq!(
        seen.len(),
        65536,
        "every u16 word carries exactly one (lo, hi) pair"
    );
    let (lo, hi) = seen[&0x7F00];
    assert_eq!(lo, 0x00, "lane 0 clean");
    assert_eq!(hi, 0x7F, "lane 1 the NaN code — the pair routes exact");
}
