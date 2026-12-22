//! Batch 437 kernel fixture preflight — the mlx 83-commit window `kernel_opt`
//! tranche (Plan 421, Research 463; ml-explore/mlx @ 9cb7f69b, MIT — the
//! c69303b0 -> 9cb7f69b window).
//!
//! ORIGINAL plain-Rust reproduction — zero repo source pasted. The Metal
//! NAX int8 QMM lane, the CUDA split row reduce and the two split-K
//! launchers are MODELED in CPU arithmetic; what the fixtures pin are the
//! RELATIONSHIPS the rules price (the algebra, the admission arithmetic,
//! the source's own constants), never the hardware's numbers (all three
//! rules are NotBenchable-by-platform).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b437_fixtures.rs`
//! at debug AND -O.
//!
//! Arms:
//! - R1 (affine-bias-term-trailing-group-axis-mma-hi-lo-sums): the in-loop
//!   int-exact group dot + the scale fold + ONE trailing group-axis GEMM of
//!   the bias (b * sum + offset * s * sum, sums as f16 hi + lo limbs)
//!   matches the f64 reference of the quantized product; the hi-only
//!   (single narrow operand) trailing GEMM is measurably worse than hi+lo;
//!   the signed-code bias split is an exact identity; the int32 group
//!   envelope holds far past the admitted group sizes.
//! - R2 (few-outputs-split-second-pass-break-even): the three-bound
//!   admission (machine-fill target, 16 rows per block, the >= 4 break-even
//!   floor) with the source's constants; the re-derived split count never
//!   leaves an empty block while the naive count does; the INT32 guard
//!   refuses; the fixed-order combine equals the single pass exactly on
//!   integer partials.
//! - R3 (class-relative-split-cap-min-partition-work): the int lane's
//!   4 tg/core budget vs the fp lane's 6 * max(K, 2048) / 2048 (<= 256);
//!   the ceilings 8 vs 4 move the other way; the 256-column partition
//!   floor and the group alignment hold in both classes; the unreported
//!   core count falls back to 64 / 256.
//! - Faces: F09 the biased-code -> signed-byte carry-free add+xor decode
//!   (4-bit, the 6-bit spread, 8-bit) exhaustive per byte; F119 the int
//!   lane's ~1.5 tiles/core admission floor; F151 the 1.5 * 2^23 anchor
//!   bits read under unsigned wrap gives 2^n exactly.

/// Round an f32 to the nearest f16 value (ties-to-even); subnormals ride
/// the fixed 2^-24 spacing, overflow is out of the fixture's range.
fn f16_round(x: f32) -> f32 {
    if x == 0.0 {
        return 0.0;
    }
    let bits = x.to_bits();
    let exp = ((bits >> 23) & 0xff) as i32 - 127;
    assert!(exp <= 15, "fixture keeps f16 range: {x}");
    let ulp = 2f64.powi(exp.max(-14) - 10);
    ((f64::from(x) / ulp).round_ties_even() * ulp) as f32
}

/// Deterministic LCG (the fixture's only randomness source).
struct Lcg(u64);
impl Lcg {
    fn next_u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }
    fn unit(&mut self) -> f32 {
        // in [-1, 1)
        (self.next_u32() % 2001) as f32 / 1000.0 - 1.0
    }
}

// ───────────────────────── R1 ─────────────────────────

const R1_M: usize = 4; // rows of x
const R1_K: usize = 256;
const R1_G: usize = 64; // group size
const R1_KG: usize = R1_K / R1_G;
const R1_N: usize = 3; // weight columns
const R1_BITS_OFFSET: i32 = 8; // 4-bit codes: offset = 1 << (bits - 1)

struct R1Case {
    /// quantized activations c (int8), per row
    c: Vec<Vec<i8>>,
    /// per-row, per-group activation scale sx
    sx: Vec<Vec<f32>>,
    /// per-row, per-group sum of the dequantized values (scale * qsum)
    sum: Vec<Vec<f32>>,
    /// weight codes e in [0, 15], per column
    e: Vec<Vec<u8>>,
    /// per-column, per-group weight scale s and bias b (f16-representable)
    s: Vec<Vec<f32>>,
    b: Vec<Vec<f32>>,
}

fn r1_case(seed: u64) -> R1Case {
    let mut r = Lcg(seed);
    let mut c = vec![vec![0i8; R1_K]; R1_M];
    let mut sx = vec![vec![0f32; R1_KG]; R1_M];
    let mut sum = vec![vec![0f32; R1_KG]; R1_M];
    for m in 0..R1_M {
        let x: Vec<f32> = (0..R1_K).map(|_| r.unit() * 3.7).collect();
        for g in 0..R1_KG {
            let grp = &x[g * R1_G..(g + 1) * R1_G];
            let amax = grp.iter().fold(0f32, |a, v| a.max(v.abs()));
            let inv = if amax > 0.0 { 127.0 / amax } else { 0.0 };
            let scale = amax / 127.0;
            let mut qsum = 0i32;
            for (k, v) in grp.iter().enumerate() {
                let q = (v * inv).round_ties_even() as i32;
                c[m][g * R1_G + k] = q as i8;
                qsum += q;
            }
            sx[m][g] = scale;
            sum[m][g] = scale * qsum as f32;
        }
    }
    let mut e = vec![vec![0u8; R1_K]; R1_N];
    let mut s = vec![vec![0f32; R1_KG]; R1_N];
    let mut b = vec![vec![0f32; R1_KG]; R1_N];
    for n in 0..R1_N {
        for k in 0..R1_K {
            e[n][k] = (r.next_u32() % 16) as u8;
        }
        for g in 0..R1_KG {
            s[n][g] = f16_round(0.01 + (r.next_u32() % 1000) as f32 / 37_000.0);
            b[n][g] = f16_round(-0.12 + (r.next_u32() % 1000) as f32 / 4100.0);
        }
    }
    R1Case {
        c,
        sx,
        sum,
        e,
        s,
        b,
    }
}

/// f64 reference of the QUANTIZED product: x = sx * c, w = s * e + b.
fn r1_reference(t: &R1Case, m: usize, n: usize) -> f64 {
    let mut acc = 0f64;
    for k in 0..R1_K {
        let g = k / R1_G;
        let x = f64::from(t.sx[m][g]) * f64::from(t.c[m][k]);
        let w = f64::from(t.s[n][g]) * f64::from(t.e[n][k]) + f64::from(t.b[n][g]);
        acc += x * w;
    }
    acc
}

/// The rule's form: int-exact group dot against SIGNED codes q = e - offset,
/// the scale fold once per group, then ONE trailing group-axis GEMM for the
/// bias: b * sum + offset * s * sum, the sums carried as f16 hi (+ lo).
fn r1_trailing(t: &R1Case, m: usize, n: usize, with_lo: bool) -> f32 {
    let mut acc = 0f32;
    for g in 0..R1_KG {
        let mut dot = 0i32; // the int MMA, exact in-group
        for k in g * R1_G..(g + 1) * R1_G {
            let q = i32::from(t.e[n][k]) - R1_BITS_OFFSET;
            dot += i32::from(t.c[m][k]) * q;
        }
        let p = t.sx[m][g] * t.s[n][g];
        acc = (dot as f32).mul_add(p, acc); // fma(float(ct_c), p, acc)
    }
    // the trailing GEMM over the group axis, operands in the narrow type
    let hi: Vec<f32> = t.sum[m].iter().map(|&v| f16_round(v)).collect();
    let lo: Vec<f32> = t.sum[m]
        .iter()
        .zip(&hi)
        .map(|(&v, &h)| f16_round(v - h))
        .collect();
    let mut tb = acc;
    for g in 0..R1_KG {
        tb = hi[g].mul_add(t.b[n][g], tb);
    }
    if with_lo {
        for g in 0..R1_KG {
            tb = lo[g].mul_add(t.b[n][g], tb);
        }
    }
    let mut ts = 0f32;
    for g in 0..R1_KG {
        ts = hi[g].mul_add(t.s[n][g], ts);
    }
    if with_lo {
        for g in 0..R1_KG {
            ts = lo[g].mul_add(t.s[n][g], ts);
        }
    }
    (R1_BITS_OFFSET as f32).mul_add(ts, tb)
}

#[test]
fn r1_trailing_group_gemm_matches_reference() {
    for seed in [1u64, 7, 42, 0x5eed] {
        let t = r1_case(seed);
        for m in 0..R1_M {
            for n in 0..R1_N {
                let want = r1_reference(&t, m, n);
                let got = f64::from(r1_trailing(&t, m, n, true));
                let tol = 2e-5 * want.abs().max(1.0);
                assert!(
                    (got - want).abs() <= tol,
                    "seed {seed} m {m} n {n}: {got} vs {want}"
                );
            }
        }
    }
}

#[test]
fn r1_hi_only_narrow_sum_loses_precision() {
    // One narrow operand keeps 11 of the sum's 24 significand bits; the
    // lo limb restores them. Pooled over the cases, hi-only error is
    // an order of magnitude worse than hi + lo.
    let (mut err_hi, mut err_hilo) = (0f64, 0f64);
    for seed in 1u64..=16 {
        let t = r1_case(seed);
        for m in 0..R1_M {
            for n in 0..R1_N {
                let want = r1_reference(&t, m, n);
                err_hi += (f64::from(r1_trailing(&t, m, n, false)) - want).abs();
                err_hilo += (f64::from(r1_trailing(&t, m, n, true)) - want).abs();
            }
        }
    }
    assert!(
        err_hi > 10.0 * err_hilo,
        "hi-only {err_hi:e} must be >10x hi+lo {err_hilo:e}"
    );
}

#[test]
fn r1_signed_code_bias_split_is_exact() {
    // w = s*e + b = s*(e - offset) + (b + offset*s): the offset re-enters
    // as a trailing term against the SCALES, never a per-element un-bias.
    for s in [0.5f64, 0.062_5, 3.25] {
        for b in [-1.5f64, 0.0, 0.875] {
            for e in 0..16i32 {
                let lhs = s * f64::from(e) + b;
                let rhs = s * f64::from(e - R1_BITS_OFFSET) + (b + f64::from(R1_BITS_OFFSET) * s);
                assert_eq!(lhs.to_bits(), rhs.to_bits(), "s {s} b {b} e {e}");
            }
        }
    }
}

#[test]
fn r1_int32_group_envelope() {
    // int8 x int8 (|c| <= 127 after rint(v * 127 / amax), |q| <= 128) sums
    // exactly into int32 while G * 127 * 128 < 2^31.
    let max_group = (i32::MAX as i64) / (127 * 128);
    assert!(max_group >= 131_072, "{max_group}");
    for g in [32i64, 64, 128] {
        assert!(g * 127 * 128 < i64::from(i32::MAX));
    }
    // the worst case at G = 128 computed in i32 equals the i64 truth
    let worst: i32 = (0..128).map(|_| 127i32 * -128).sum();
    assert_eq!(i64::from(worst), 128 * 127 * -128);
}

// ───────────────────────── R2 ─────────────────────────

const SPLIT_TARGET_THREADS: usize = 1 << 17;
const SPLIT_MIN_ROWS: usize = 16;
const SPLIT_MIN_SPLITS: usize = 4;

/// The source's admission: returns (splits, chunk); (1, 0) = no split.
fn r2_admit(n_out: usize, threads: usize, rows: usize) -> (usize, usize) {
    let total_threads = n_out * threads;
    let splits =
        ((SPLIT_TARGET_THREADS + total_threads - 1) / total_threads).min(rows / SPLIT_MIN_ROWS);
    if splits >= SPLIT_MIN_SPLITS && rows <= i32::MAX as usize {
        let chunk = rows.div_ceil(splits);
        (rows.div_ceil(chunk), chunk)
    } else {
        (1, 0)
    }
}

#[test]
fn r2_few_outputs_split_many_outputs_do_not() {
    // 8 outputs x 256 threads = 2048 threads: 64 splits reach the target
    assert_eq!(r2_admit(8, 256, 4096), (64, 64));
    // 1024 outputs x 256 threads already exceed the target: no split
    assert_eq!(r2_admit(1024, 256, 1 << 20), (1, 0));
}

#[test]
fn r2_min_rows_and_break_even_floor() {
    // 48 rows / 16 = 3 splits max: under the break-even floor -> refused
    assert_eq!(r2_admit(8, 1024, 48), (1, 0));
    // 64 rows / 16 = 4 splits: exactly at the floor -> admitted
    assert_eq!(r2_admit(8, 1024, 64), (4, 16));
    // the target bound alone can land under the floor: 3 splits refused
    let threads = 128;
    let n_out = SPLIT_TARGET_THREADS / (3 * threads) + 1; // ceil -> 3
    assert_eq!(
        (SPLIT_TARGET_THREADS + n_out * threads - 1) / (n_out * threads),
        3
    );
    assert_eq!(r2_admit(n_out, threads, 1 << 16), (1, 0));
    // and every admitted split keeps >= 16 rows per block
    for rows in 64..4000 {
        let (s, chunk) = r2_admit(4, 256, rows);
        if s > 1 {
            assert!(chunk >= SPLIT_MIN_ROWS, "rows {rows}: chunk {chunk}");
        }
    }
}

#[test]
fn r2_rederived_split_count_never_leaves_an_empty_block() {
    let mut naive_empty = 0usize;
    for rows in 1..2000usize {
        for s in SPLIT_MIN_SPLITS..70 {
            if s > rows {
                continue;
            }
            let chunk = rows.div_ceil(s);
            // naive: launch s blocks of `chunk` rows -> last may be empty
            if (s - 1) * chunk >= rows {
                naive_empty += 1;
            }
            // the source: re-derive the count from the chunk
            let s2 = rows.div_ceil(chunk);
            assert!((s2 - 1) * chunk < rows, "rows {rows} s {s}");
            assert!(s2 * chunk >= rows);
            assert!(s2 <= s);
        }
    }
    // e.g. rows = 9, s = 4: chunk 3, blocks [0,3) [3,6) [6,9) [9,9) — empty
    assert!(naive_empty > 0);
    assert_eq!(9usize.div_ceil(4), 3);
    assert_eq!(9usize.div_ceil(3), 3);
}

#[test]
fn r2_int32_row_guard_refuses() {
    let rows = i32::MAX as usize + 16;
    assert_eq!(r2_admit(1, 32, rows), (1, 0));
    assert!(r2_admit(1, 32, i32::MAX as usize).0 > 1);
}

#[test]
fn r2_fixed_order_combine_equals_single_pass_on_integers() {
    let mut r = Lcg(99);
    let rows: Vec<i64> = (0..4096).map(|_| i64::from(r.next_u32() % 1000)).collect();
    let single: i64 = rows.iter().sum();
    let (splits, chunk) = r2_admit(8, 256, rows.len());
    assert!(splits > 1);
    let partials: Vec<i64> = (0..splits)
        .map(|s| {
            rows[s * chunk..((s + 1) * chunk).min(rows.len())]
                .iter()
                .sum()
        })
        .collect();
    let combined = partials.iter().fold(0i64, |a, p| a + p);
    assert_eq!(combined, single);
}

// ───────────────────────── R3 ─────────────────────────

fn tiles(m: i32, n: i32) -> i32 {
    (n / 64) * ((m + 63) / 64)
}

/// int lane: about 4 threadgroups per core, ceiling 8.
fn r3_int_parts(m: i32, n: i32, k: i32, gs: i32, cores: i32) -> i32 {
    let t = tiles(m, n);
    let k_align = 64.max(gs);
    let max_tgs = if cores > 0 { 4 * cores } else { 64 };
    let mut split = 1;
    while split < 8
        && t * split * 2 <= max_tgs
        && k % (split * 2 * k_align) == 0
        && k / (split * 2) >= 256
    {
        split *= 2;
    }
    split
}

/// fp lane: about 6 threadgroups per core, more for long K, at most 256;
/// ceiling 4.
fn r3_fp_parts(m: i32, n: i32, k: i32, gs: i32, cores: i32) -> i32 {
    let t = tiles(m, n);
    let k_align = 64.max(gs);
    let max_tgs = if cores > 0 {
        256.min(6 * cores * k.max(2048) / 2048)
    } else {
        256
    };
    let mut split = 1;
    while split < 4
        && t * split * 2 <= max_tgs
        && k % (split * 2 * k_align) == 0
        && k / (split * 2) >= 256
    {
        split *= 2;
    }
    split
}

#[test]
fn r3_int_class_takes_the_smaller_budget() {
    // 12 tiles on 10 cores, K = 4096: int budget 40 -> 2; fp budget 120 -> 4
    assert_eq!(tiles(128, 384), 12);
    assert_eq!(r3_int_parts(128, 384, 4096, 64, 10), 2);
    assert_eq!(r3_fp_parts(128, 384, 4096, 64, 10), 4);
}

#[test]
fn r3_fp_budget_scales_with_k_capped_at_256() {
    let budget = |k: i32, cores: i32| 256.min(6 * cores * k.max(2048) / 2048);
    assert_eq!(budget(1024, 10), 60); // short K floors at 2048
    assert_eq!(budget(2048, 10), 60);
    assert_eq!(budget(8192, 10), 240);
    assert_eq!(budget(16384, 10), 256); // the cap
    // 32 tiles on 10 cores: K = 2048 stays at 1 split (64 > 60), K = 8192
    // reaches 2 (64 <= 240) and 4 (128 <= 240)
    assert_eq!(tiles(64, 2048), 32);
    assert_eq!(r3_fp_parts(64, 2048, 2048, 64, 10), 1);
    assert_eq!(r3_fp_parts(64, 2048, 8192, 64, 10), 4);
}

#[test]
fn r3_ceilings_move_the_other_way() {
    // one tile, long K: both budgets roomy — int splits to 8, fp to 4
    assert_eq!(r3_int_parts(64, 64, 16384, 64, 10), 8);
    assert_eq!(r3_fp_parts(64, 64, 16384, 64, 10), 4);
}

#[test]
fn r3_partition_floor_and_group_alignment_hold() {
    // K = 512: 256-column partitions at 2, 128 refused
    assert_eq!(r3_int_parts(64, 64, 512, 64, 10), 2);
    assert_eq!(r3_fp_parts(64, 64, 512, 64, 10), 2);
    // group 128, K = 768: 2 splits (384 = 3 groups), 4 would cut a group
    assert_eq!(r3_int_parts(64, 64, 768, 128, 10), 2);
    for k in (256..=16384).step_by(64) {
        for gs in [64, 128] {
            for (s, lane) in [
                (r3_int_parts(64, 64, k, gs, 10), "int"),
                (r3_fp_parts(64, 64, k, gs, 10), "fp"),
            ] {
                if s > 1 {
                    assert_eq!((k / s) % gs, 0, "{lane} k {k} gs {gs} s {s}");
                    assert!(k / s >= 256, "{lane} k {k} s {s}");
                }
            }
        }
    }
}

#[test]
fn r3_unreported_core_count_falls_back() {
    // cores = 0: int budget 64, fp 256 — 20 tiles: int 2 (40 <= 64, 80 > 64)
    assert_eq!(tiles(64, 1280), 20);
    assert_eq!(r3_int_parts(64, 1280, 8192, 64, 0), 2);
    assert_eq!(r3_fp_parts(64, 1280, 8192, 64, 0), 4);
}

// ───────────────────────── faces ─────────────────────────

fn bytes_i8(w: u32) -> [i8; 4] {
    w.to_le_bytes().map(|b| b as i8)
}

#[test]
fn f09_biased_code_to_signed_byte_carry_free() {
    // 4-bit: ((u & 0x0f0f0f0f) + 0x78787878) ^ 0x80808080 = nibble - 8
    // per byte; the add never carries (15 + 0x78 = 0x87 < 0x100).
    for u in (0u32..=0xffff).map(|v| v | (v << 16)).chain([u32::MAX, 0]) {
        let lo = ((u & 0x0f0f_0f0f).wrapping_add(0x7878_7878)) ^ 0x8080_8080;
        let hi = (((u >> 4) & 0x0f0f_0f0f).wrapping_add(0x7878_7878)) ^ 0x8080_8080;
        let ub = u.to_le_bytes();
        for j in 0..4 {
            assert_eq!(bytes_i8(lo)[j], (ub[j] & 0xf) as i8 - 8);
            assert_eq!(bytes_i8(hi)[j], (ub[j] >> 4) as i8 - 8);
        }
    }
    // 6-bit: spread 24 bits to 4 bytes, then (b + 0x60606060) ^ 0x80808080
    // = field - 32 per byte — exhaustive over every 24-bit segment.
    for v in 0u32..(1 << 24) {
        let b =
            (v & 0x3f) | ((v << 2) & 0x3f00) | ((v << 4) & 0x3f_0000) | ((v << 6) & 0x3f00_0000);
        let q = bytes_i8(b.wrapping_add(0x6060_6060) ^ 0x8080_8080);
        for j in 0..4 {
            let field = ((v >> (6 * j)) & 0x3f) as i8;
            if q[j] != field - 32 {
                panic!("6-bit v {v:#x} byte {j}: {} vs {}", q[j], field - 32);
            }
        }
    }
    // 8-bit: raw ^ 0x80808080 = byte - 128
    for u in (0u32..=0xffff).map(|v| v | (v.rotate_left(7) << 16)) {
        let q = bytes_i8(u ^ 0x8080_8080);
        let ub = u.to_le_bytes();
        for j in 0..4 {
            assert_eq!(i32::from(q[j]), i32::from(ub[j]) - 128);
        }
    }
}

/// The int lane's admission: about 1.5 output tiles per GPU core, M >= 32,
/// groups of 64 or more, 64-aligned K and N.
fn f119_use_int_lane(m: i32, n: i32, k: i32, gs: i32, cores: i32) -> bool {
    if gs < 64 || k % 64 != 0 || n % 64 != 0 {
        return false;
    }
    let t = tiles(m, n);
    m >= 32 && 2 * t >= 3 * if cores > 0 { cores } else { 16 }
}

#[test]
fn f119_tiles_per_core_admission_floor() {
    // 10 cores need >= 15 tiles
    assert!(!f119_use_int_lane(64, 14 * 64, 4096, 64, 10));
    assert!(f119_use_int_lane(64, 15 * 64, 4096, 64, 10));
    // M < 32 refuses whatever the tile count (decode rows stay on fp)
    assert!(!f119_use_int_lane(16, 4096, 4096, 64, 10));
    // group 32 refuses
    assert!(!f119_use_int_lane(128, 4096, 4096, 32, 10));
    // unreported cores fall back to 16 -> 24 tiles
    assert!(!f119_use_int_lane(64, 23 * 64, 4096, 64, 0));
    assert!(f119_use_int_lane(64, 24 * 64, 4096, 64, 0));
}

#[test]
fn f151_anchor_bits_under_unsigned_wrap() {
    // ibits = bits(n + 1.5 * 2^23); (ibits + (127 - 0x4B400000)) << 23 = 2^n
    let bias = 127u32.wrapping_sub(0x4B40_0000);
    assert_eq!(12_582_912.0f32.to_bits(), 0x4B40_0000);
    for n in -126i32..=127 {
        let ibits = (n as f32 + 12_582_912.0).to_bits();
        let e = ibits.wrapping_add(bias) << 23;
        assert_eq!(f32::from_bits(e), 2f32.powi(n), "n {n}");
    }
}
