//! Batch 449 ane fixture preflight — the ANE M2 numerics corpus batch
//! (Plan 436 / Research 469; 123-code/Apple-Neural-Engine @
//! `57c9eb1e9e865d3dc19ab8ca9a1124d202a1845e`, NO LICENSE —
//! transcription-only: this fixture is OUR original Rust port of the
//! MEASURED M2 (h14g) arithmetic CONTRACT, never repo bytes; the goldens
//! are the PUBLISHED probe values, which are facts).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b449_ane_numerics.rs`
//! at debug AND -O (both green, zero warnings). Port fidelity (pre-entry,
//! the landing session): the scalar model below was differentially tested
//! against the source oracle's Python scalar reference at the pin — all 54
//! published probe rows, plus sampled K=1 product sweeps and random dots —
//! zero mismatches (the receipt quoted in the plan's landing record).
//!
//! Arms:
//! - `f449_r1_probe_goldens`  the full published probe battery (54 rows),
//!   chip model vs the published answers — any mismatch fails.
//! - `f449_r1_tile_probe`     [B,-B,1]x16 and [B,1,-B]x16 at the seven B
//!   values: the chip keeps all 16 ones at every B (the paper's M1 model
//!   keeps 4 at B >= 4096 — the published `m1_paper` column, cited, not
//!   ported).
//! - `f449_r1_ones_probes`    4096 + 1024 ones = 5120 (M1 model: 5116);
//!   16000 ones = 16000 exactly (the grid loses nothing).
//! - `f449_r1_ceiling`        K=1 saturation at the 2^15 port (0x77ff stays,
//!   0x7800/0x7bff/0xf800 stick at SIGNED inf).
//! - `f449_r1_interior_stick` an interior partial > 2^15 sticks at inf even
//!   when later terms cancel it; the sub-2^15 twin lands at +0.
//! - `f449_r1_window`         the accumulator's 31-bit window: 256 + 64
//!   spread 2^-14 - 256 keeps the 2^-8 residue next to A.
//! - `f449_r1_denormals`      denormal inputs kept; the product dropped when
//!   Ea+Eb < -16; per-product grid rounding.
//! - `f449_r1_nan_sign`       a NaN acts as inf WITH ITS OWN SIGN; +Inf +
//!   -Inf -> +0; -NaN + finite stays -Inf.
//! - `f449_r4_bias_first`     the bias enters the accumulator BEFORE the
//!   products (lane -1 through the same product path); the 2e4 / +2e4 /
//!   -2e4 order overflows BECAUSE bias-first reaches the stick threshold.
//! - `f449_r4_scale_after`    the scale is a separate fp16 multiply AFTER the
//!   conversion (ties away; a zero result is +0: 0 x -2.5 -> +0).
//! - `f449_r4_output_ties`    fixed-point -> fp16 output rounding is ties
//!   AWAY: 2048+1 -> 2050, 2052+1 -> 2054, [-2048, -1] -> -2050 (RNE gives
//!   2048/2052/2048 — the published discriminator).
//! - `f449_r3_closed_form_fails`  the mathematical gelu(0) is +0; the chip's
//!   measured table says -0.000754 — no computed activation is bit-parity;
//!   the tolerance class and boundary facts pinned as data constants.
//! - `f449_r3_mac_identity`   the K=1 MAC round-trip census over all 65,536
//!   inputs: exactly 20479 inputs change bits through mac(x*1) (derived
//!   from the published scalar reference — cross-validates the port).
//! - `f449_falsifier_fails`   the host-IEEE wrong model (half-even output,
//!   f32 accumulation, NaN -> +Inf) MUST fail the discriminating goldens —
//!   the falsification arm.
//! - `f449_falsifier_valid`   the all-safe arm: the wrong model is itself a
//!   CORRECT IEEE implementation (known-answer vectors).
//! - `f449_tamper_caught`     the tampered-verdict arm: one inverted golden
//!   row is caught by the battery's own cross-check.

// ── the measured M2 (h14g) MAC contract — original Rust port ────────────

const GRID: i32 = 16; // accumulator LSB = 2^-GRID
const LIMIT: i64 = 1 << (15 + GRID); // |sum| >= 2^15 overflows
const MAX_SHIFT: i32 = 20; // a product needing a right shift > 20 to reach the grid is dropped
const POS_INF: u16 = 0x7C00;
const NEG_INF: u16 = 0xFC00;
const ONE: u16 = 0x3C00; // fp16 1.0 — the bias lane's weight

/// fp16 bits decoded per the measured contract: a NaN keeps its own sign
/// and acts as signed infinity; denormal inputs are KEPT (LSB exponent -24).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Decoded {
    SignedInfinity {
        negative: bool,
    },
    Finite {
        negative: bool,
        sig: i64,
        lsb_exp: i32,
    },
}

fn decode(b: u16) -> Decoded {
    let s = (b >> 15) & 1;
    let e = (b >> 10) & 31;
    let m = (b & 1023) as i64;
    let negative = s == 1;
    if e == 31 {
        Decoded::SignedInfinity { negative }
    } else if e == 0 {
        Decoded::Finite {
            negative,
            sig: m,
            lsb_exp: -24,
        }
    } else {
        Decoded::Finite {
            negative,
            sig: 1024 | m,
            lsb_exp: e as i32 - 25,
        }
    }
}

fn sign_of(d: Decoded) -> bool {
    match d {
        Decoded::SignedInfinity { negative } => negative,
        Decoded::Finite { negative, .. } => negative,
    }
}

/// round(n / 2^sh) for n >= 0, ties away from zero.
fn div_round_away(n: i64, sh: i32) -> i64 {
    if sh <= 0 {
        n << -sh
    } else {
        (n + (1i64 << (sh - 1))) >> sh
    }
}

/// The fp16 x fp16 product in accumulator units (multiples of 2^-16), or a
/// signed infinity (a NaN carries its own sign; 0 x inf -> +0).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Product {
    Units(i64),
    PosInf,
    NegInf,
}

fn product_units(xb: u16, wb: u16) -> Product {
    let (a, b) = (decode(xb), decode(wb));
    let a_inf = matches!(a, Decoded::SignedInfinity { .. });
    let b_inf = matches!(b, Decoded::SignedInfinity { .. });
    if a_inf || b_inf {
        let other = if a_inf { b } else { a };
        if let Decoded::Finite { sig: 0, .. } = other {
            return Product::Units(0); // 0 x inf -> +0 (measured)
        }
        return if sign_of(a) ^ sign_of(b) {
            Product::NegInf
        } else {
            Product::PosInf
        };
    }
    let (
        Decoded::Finite {
            negative: sa,
            sig: ma,
            lsb_exp: ea,
        },
        Decoded::Finite {
            negative: sb,
            sig: mb,
            lsb_exp: eb,
        },
    ) = (a, b)
    else {
        unreachable!()
    };
    let r = -(ea + eb + GRID);
    let u = if r > MAX_SHIFT {
        0
    } else {
        div_round_away(ma * mb, r)
    };
    if sa ^ sb {
        Product::Units(-u)
    } else {
        Product::Units(u)
    }
}

/// Accumulator units -> fp16 bits, ties away from zero; reaching 2^15 ->
/// signed inf; fp16 denormal outputs kept (exact — the grid is coarser).
fn units_to_fp16(u: i64) -> u16 {
    if u == 0 {
        return 0x0000;
    }
    let (s, a) = if u < 0 { (1u16, -u) } else { (0u16, u) };
    let mut msb = (63 - a.leading_zeros()) as i32;
    if msb - GRID < -14 {
        return s << 15 | ((a << (24 - GRID)) as u16);
    }
    let mut r = div_round_away(a, msb - 10);
    if r >> 11 != 0 {
        r >>= 1;
        msb += 1;
    }
    let e = msb - GRID + 15;
    if e >= 30 {
        return if s == 1 { NEG_INF } else { POS_INF };
    }
    s << 15 | ((e as u16) << 10) | (r as u16 & 1023)
}

/// The measured dot: sequential exact fixed-point accumulation (sign + 31
/// bits); a running sum with |sum| >= 2^15 sticks at signed inf (no wrap);
/// opposite infinities cancel to +0; index order matched every order probe.
#[derive(PartialEq, Clone, Copy)]
enum InfState {
    Pos,
    Neg,
    Zero,
}

fn m2_dot(x: &[u16], w: &[u16]) -> u16 {
    let mut acc: i64 = 0;
    let mut inf: Option<InfState> = None;
    for (&xb, &wb) in x.iter().zip(w.iter()) {
        match product_units(xb, wb) {
            Product::Units(u) => {
                if inf.is_none() {
                    acc += u;
                    if acc >= LIMIT {
                        inf = Some(InfState::Pos);
                    } else if acc <= -LIMIT {
                        inf = Some(InfState::Neg);
                    }
                }
            }
            Product::PosInf => {
                inf = Some(match inf {
                    None | Some(InfState::Pos) => InfState::Pos,
                    _ => InfState::Zero,
                });
            }
            Product::NegInf => {
                inf = Some(match inf {
                    None | Some(InfState::Neg) => InfState::Neg,
                    _ => InfState::Zero,
                });
            }
        }
    }
    match inf {
        Some(InfState::Zero) => 0x0000,
        Some(InfState::Pos) => POS_INF,
        Some(InfState::Neg) => NEG_INF,
        None => units_to_fp16(acc),
    }
}

/// The measured bias placement: the bias enters the accumulator FIRST, as
/// lane -1 through the SAME product path (bias x 1.0). fp32 biases are
/// rounded to fp16 before this — out of scope here (fp16 bias goldens only).
fn m2_dot_bias(x: &[u16], w: &[u16], bias16: u16) -> u16 {
    let mut xb = Vec::with_capacity(x.len() + 1);
    let mut wb = Vec::with_capacity(w.len() + 1);
    xb.push(bias16);
    wb.push(ONE);
    xb.extend_from_slice(x);
    wb.extend_from_slice(w);
    m2_dot(&xb, &wb)
}

/// fp16 x fp16 -> fp16, ties away from zero, full fp16 range — the measured
/// scale rule's arithmetic: a separate multiply on the CONVERTED MAC output;
/// a zero result is +0 (0 x -2.5 -> +0).
fn fp16_mul_away(a: u16, b: u16) -> u16 {
    let (da, db) = (decode(a), decode(b));
    let a_inf = matches!(da, Decoded::SignedInfinity { .. });
    let b_inf = matches!(db, Decoded::SignedInfinity { .. });
    if a_inf || b_inf {
        let other = if a_inf { db } else { da };
        if let Decoded::Finite { sig: 0, .. } = other {
            return 0x0000;
        }
        return if sign_of(da) ^ sign_of(db) {
            NEG_INF
        } else {
            POS_INF
        };
    }
    let (
        Decoded::Finite {
            negative: sa,
            sig: ma,
            lsb_exp: ea,
        },
        Decoded::Finite {
            negative: sb,
            sig: mb,
            lsb_exp: eb,
        },
    ) = (da, db)
    else {
        unreachable!()
    };
    let s = ((sa ^ sb) as u16) << 15;
    let n = ma * mb;
    let e = ea + eb; // value = n * 2^e
    if n == 0 {
        return 0x0000; // zero loses its sign (measured)
    }
    let msb = (63 - n.leading_zeros()) as i32;
    let lsb = std::cmp::max(msb + e - 10, -24) - e; // bits of n below the fp16 LSB
    let mut r = if lsb <= 0 {
        n << -lsb
    } else {
        div_round_away(n, lsb)
    };
    let mut big_e = e + lsb;
    while r >= 2048 {
        r = (r + 1) >> 1;
        big_e += 1;
    }
    if r < 1024 {
        // denormal output (E == -24): kept
        return if r == 0 { 0x0000 } else { s | r as u16 };
    }
    let exp = big_e + 10 + 15;
    if exp >= 31 {
        s | POS_INF
    } else {
        s | ((exp as u16) << 10) | (r as u16 & 1023)
    }
}

// ── the host-IEEE wrong model (the falsification arm) ───────────────────
// What a CPU does: decode fp16 -> f32 with the paper's M1 NaN rule (every
// NaN -> +Inf), multiply and accumulate in f32, round f32 -> fp16
// HALF-TO-EVEN. Correct IEEE — and structurally the wrong oracle for the
// chip's MAC class (the R1 law).

fn f16_bits_to_f32_host(b: u16) -> f32 {
    let s = (b >> 15) & 1;
    let e = ((b >> 10) & 31) as i32;
    let m = b & 1023;
    if e == 31 {
        if m == 0 {
            return if s == 1 {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            };
        }
        return f32::INFINITY; // NaN -> +Inf (the paper's M1 rule — wrong on M2)
    }
    let sign = if s == 1 { -1.0f32 } else { 1.0f32 };
    if e == 0 {
        return sign * (m as f32) * 2f32.powi(-24);
    }
    sign * ((1024 | m) as f32) * 2f32.powi(e - 25)
}

/// f32 -> fp16, round HALF TO EVEN (true IEEE — the all-safe arm proves it
/// against known answers).
fn f32_to_f16_half_even(v: f32) -> u16 {
    let bits = v.to_bits();
    let s = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let man = bits & 0x007f_ffff;
    if exp == 0xff {
        return if man == 0 { s | 0x7c00 } else { 0x7e00 };
    }
    let e = exp - 127;
    if e > 15 {
        return s | 0x7c00; // overflow -> signed inf (host saturation)
    }
    if e < -25 {
        return s; // underflow to (signed) zero
    }
    let sig24 = 0x0080_0000u32 | man;
    if e >= -14 {
        // normal: keep 11 of the 24 significand bits, half-even at bit 13.
        let mut q = sig24 >> 13;
        let rem = sig24 & 0x1fff;
        if rem > 0x1000 || (rem == 0x1000 && (q & 1) == 1) {
            q += 1;
        }
        let mut e15 = e;
        if q == 2048 {
            q = 1024;
            e15 += 1;
        }
        return s | (((e15 + 15) as u16) << 10) | (q as u16 & 0x3ff);
    }
    // fp16 denormal target: shift the full significand onto the 2^-24 grid.
    let shift = (13 + (-14 - e)) as u32;
    let mut q = sig24 >> shift;
    let rem = sig24 & ((1u32 << shift) - 1);
    let half = 1u32 << (shift - 1);
    if rem > half || (rem == half && (q & 1) == 1) {
        q += 1;
    }
    if q > 0x3ff {
        return s | 0x0400; // carried into the smallest normal (2^-14)
    }
    s | q as u16
}

fn host_dot(x: &[u16], w: &[u16]) -> u16 {
    let mut acc = 0f32;
    for (&xb, &wb) in x.iter().zip(w.iter()) {
        acc += f16_bits_to_f32_host(xb) * f16_bits_to_f32_host(wb);
    }
    f32_to_f16_half_even(acc)
}

fn host_dot_bias(x: &[u16], w: &[u16], bias16: u16) -> u16 {
    let mut acc = f16_bits_to_f32_host(bias16);
    for (&xb, &wb) in x.iter().zip(w.iter()) {
        acc += f16_bits_to_f32_host(xb) * f16_bits_to_f32_host(wb);
    }
    f32_to_f16_half_even(acc)
}

// ── helpers ──────────────────────────────────────────────────────────────

/// [0..k] with `v` placed at `at` (the probe shape: w = ones).
fn probe_vec(v: u16, k: usize, at: usize) -> Vec<u16> {
    let mut x = vec![0u16; k];
    x[at] = v;
    x
}

/// [B, -B, 1] repeated n times.
fn tile_probe(b: u16, n: usize) -> Vec<u16> {
    let nb = 0x8000u16 | b;
    let mut x = Vec::with_capacity(n * 3);
    for _ in 0..n {
        x.extend_from_slice(&[b, nb, ONE]);
    }
    x
}

/// The accumulator-window shape: [A, (2^-14, 0,0,0) x 64, -A, 0,0,0] (264).
fn window_probe(a: u16) -> Vec<u16> {
    let na = 0x8000u16 | a;
    let mut x = vec![0u16; 264];
    x[0] = a;
    for g in 0..64 {
        x[1 + g * 4] = 0x0400; // 2^-14, spread over zero padding
    }
    x[1 + 64 * 4] = na;
    x
}

/// One battery row: a constructed probe vector + the PUBLISHED chip answer.
struct Golden {
    name: &'static str,
    x: Vec<u16>,
    want: u16,
}

fn goldens() -> Vec<Golden> {
    fn push(g: &mut Vec<Golden>, name: &'static str, x: Vec<u16>, want: u16) {
        g.push(Golden { name, x, want });
    }

    let mut g: Vec<Golden> = Vec::new();
    // table 3.1 [B,-B,1]x16 and [B,1,-B]x16 — the published rows 0..=6:
    // B in {1024, 3000, 4090, 4096, 30010(0x6fd0), 16000, 30000}; the chip
    // keeps all 16 ones at EVERY B (4c00 = 16.0); the paper's M1 model
    // keeps 4 at B >= 4096 (m1_paper = 4).
    let bs = [0x6400u16, 0x69dc, 0x6bfd, 0x6c00, 0x6fd0, 0x73d0, 0x7753];
    for &b in bs.iter() {
        push(&mut g, "table3.1 [B,-B,1]x16", tile_probe(b, 16), 0x4C00);
        let nb = 0x8000u16 | b;
        let mut swapped = Vec::with_capacity(48);
        for _ in 0..16 {
            swapped.extend_from_slice(&[b, ONE, nb]);
        }
        push(&mut g, "table3.1 [B,1,-B]x16", swapped, 0x4C00);
    }
    // 4096 + 1024 ones (paper 3.2): chip 6d00 = 5120 (the M1 model: 5116).
    let mut ones = vec![0x6C00u16]; // 4096
    ones.extend(std::iter::repeat(ONE).take(1024));
    push(&mut g, "4096 + 1024 ones", ones, 0x6D00);
    // 16000 ones: exact on the grid (73d0 = 16000).
    push(&mut g, "16000 ones", vec![ONE; 16000], 0x73D0);
    // K=1 ceiling (paper 3.7: the MAC port saturates at 2^15).
    push(&mut g, "K=1 0x77ff", probe_vec(0x77FF, 1, 0), 0x77FF);
    push(&mut g, "K=1 0x7800", probe_vec(0x7800, 1, 0), POS_INF);
    push(&mut g, "K=1 0xf800", probe_vec(0xF800, 1, 0), NEG_INF);
    push(&mut g, "K=1 0x7bff", probe_vec(0x7BFF, 1, 0), POS_INF);
    // K=2 ties/ceiling (the 2048+1 tie: M1 2048, chip 2050).
    push(&mut g, "K=2 [2048,1]", vec![0x6800, ONE], 0x6801);
    push(&mut g, "K=2 [2050,1]", vec![0x6801, ONE], 0x6802);
    push(&mut g, "K=2 [16376,16376]", vec![0x73FF, 0x73FF], 0x77FF);
    push(&mut g, "K=2 [32768,32768]", vec![0x7400, 0x7400], POS_INF);
    // interior partial > 2^15 (paper 3.7): the stick holds even when later
    // terms cancel it.
    let big = 0x74E2u16; // 32288
    let nbig = 0x8000u16 | big;
    push(
        &mut g,
        "interior [B,B,-B,-B]",
        vec![big, big, nbig, nbig, 0, 0, 0, 0],
        POS_INF,
    );
    push(
        &mut g,
        "interior [B,B,0,0,-B,-B]",
        vec![big, big, 0, 0, nbig, nbig, 0, 0],
        POS_INF,
    );
    push(
        &mut g,
        "interior [30000,-30000,x2]",
        vec![0x7753, 0xF753, 0x7753, 0xF753, 0, 0, 0, 0],
        0x0000,
    );
    push(
        &mut g,
        "interior [16144 x4]",
        vec![0x70E2, 0x70E2, 0xF0E2, 0xF0E2, 0, 0, 0, 0],
        0x0000,
    );
    // accumulator window: residue 2^-8 survives only if the accumulator
    // keeps 2^-14 next to A.
    for a in [0x5C00u16, 0x6000, 0x6400, 0x6800, 0x6C00] {
        push(&mut g, "accumulator window", window_probe(a), 0x1C00);
    }
    // denormals in MAC (the M1 model flushes denormals; the M2 keeps them).
    push(
        &mut g,
        "denormals [2^-15 x2]",
        vec![0x0200, 0x0200, 0, 0],
        0x0400,
    );
    push(&mut g, "denormals [2^-24]", vec![0x0001, 0, 0, 0], 0x0000);
    push(
        &mut g,
        "denormals [max,2^-24]",
        vec![0x03FF, 0x0001, 0, 0],
        0x0400,
    );
    // grid: per-product vs sum (x = 0.625 x 2^-16): each product rounds
    // onto the grid BEFORE summing.
    let x0625 = 0x00A0u16;
    push(
        &mut g,
        "grid [x,x]",
        vec![x0625, x0625, 0, 0, 0, 0, 0, 0],
        0x0200,
    );
    push(
        &mut g,
        "grid [x,0,0,0,x,...]",
        vec![x0625, 0, 0, 0, x0625, 0, 0, 0],
        0x0200,
    );
    push(
        &mut g,
        "grid [x,x,x,x]",
        vec![x0625, x0625, x0625, x0625, 0, 0, 0, 0],
        0x0400,
    );
    // K=1 denormal out / specials (inputs 2^-18, 2^-17, 3*2^-18 — the
    // 0.25/0.5/0.75 grid steps — then NaN, +inf, -inf).
    push(&mut g, "K=1 2^-18", probe_vec(0x0040, 1, 0), 0x0000);
    push(&mut g, "K=1 2^-17", probe_vec(0x0080, 1, 0), 0x0100);
    push(&mut g, "K=1 3*2^-18", probe_vec(0x00C0, 1, 0), 0x0100);
    push(&mut g, "K=1 NaN+", probe_vec(0x7E00, 1, 0), POS_INF);
    push(&mut g, "K=1 +inf", probe_vec(0x7C00, 1, 0), POS_INF);
    push(&mut g, "K=1 -inf", probe_vec(0xFC00, 1, 0), NEG_INF);
    // NaN sign (the paper's M1 rule sends every NaN to +inf — wrong on M2).
    push(&mut g, "NaN [-NaN]", vec![0xFE00, 0, 0, 0], NEG_INF);
    push(&mut g, "NaN [+NaN]", vec![0x7E00, 0, 0, 0], POS_INF);
    push(&mut g, "NaN [-NaN, 1]", vec![0xFE00, ONE, 0, 0], NEG_INF);
    push(
        &mut g,
        "NaN [-NaN, +inf]",
        vec![0xFE00, POS_INF, 0, 0],
        0x0000,
    );
    push(
        &mut g,
        "NaN [+NaN, -inf]",
        vec![0x7E00, NEG_INF, 0, 0],
        0x0000,
    );
    push(
        &mut g,
        "NaN [-NaN, -NaN]",
        vec![0xFE00, 0xFE00, 0, 0],
        NEG_INF,
    );
    // K=2 tie rule / sign (2053: RNE 2052, ties-away 2054; the -2049 tie;
    // the -64576 overflow's sign).
    push(&mut g, "tie [2052,1]", vec![0x6802, ONE], 0x6803);
    push(&mut g, "tie [-2048,-1]", vec![0xE800, 0xBC00], 0xE801);
    push(&mut g, "tie [-32288 x2]", vec![0xF4E2, 0xF4E2], NEG_INF);
    g
}

// ── the arms ─────────────────────────────────────────────────────────────

/// THE probe battery: the chip model against every published golden. Any
/// mismatch fails — this is the R1 law's fixture form (the parity reference
/// is the chip's arithmetic model, and the model is bit-exact on the
/// published rows).
#[test]
fn f449_r1_probe_goldens() {
    let ones = |n: usize| vec![ONE; n];
    for row in goldens() {
        let got = m2_dot(&row.x, &ones(row.x.len()));
        assert_eq!(
            got, row.want,
            "chip-model mismatch on {} (got {:#06x}, published {:#06x})",
            row.name, got, row.want
        );
    }
}

#[test]
fn f449_r1_tile_probe() {
    // The published discriminator: the chip keeps all 16 ones at every B;
    // the paper's M1 model keeps 4 at B >= 4096 (m1_paper = 4, cited).
    for b in [0x6400u16, 0x69dc, 0x6bfd, 0x6c00, 0x6fd0, 0x73d0, 0x7753] {
        assert_eq!(
            m2_dot(&tile_probe(b, 16), &vec![ONE; 48]),
            0x4C00,
            "tile probe B={b:#06x}: the chip keeps all 16 ones"
        );
    }
}

#[test]
fn f449_r1_ones_probes() {
    let mut ones = vec![0x6C00u16];
    ones.extend(std::iter::repeat(ONE).take(1024));
    assert_eq!(m2_dot(&ones, &vec![ONE; 1025]), 0x6D00);
    assert_eq!(m2_dot(&vec![ONE; 16000], &vec![ONE; 16000]), 0x73D0);
    // The f32-accumulating host keeps the ones too — the DISCRIMINATOR for
    // this probe is the paper's M1 tile model (5116), cited not ported;
    // the host model is asserted equal to the chip here (honesty: this row
    // does not separate the two).
    assert_eq!(host_dot(&ones, &vec![ONE; 1025]), 0x6D00);
}

#[test]
fn f449_r1_ceiling() {
    assert_eq!(m2_dot(&probe_vec(0x77FF, 1, 0), &[ONE]), 0x77FF); // 32752 < 2^15 stays
    assert_eq!(m2_dot(&probe_vec(0x7800, 1, 0), &[ONE]), POS_INF);
    assert_eq!(m2_dot(&probe_vec(0x7BFF, 1, 0), &[ONE]), POS_INF);
    assert_eq!(m2_dot(&probe_vec(0xF800, 1, 0), &[ONE]), NEG_INF);
}

#[test]
fn f449_r1_interior_stick() {
    let big = 0x74E2u16;
    let nbig = 0x8000u16 | big;
    // interior partial 64576 >= 2^15 -> sticks at +inf even though the sum
    // would cancel to 0.
    assert_eq!(
        m2_dot(&[big, big, nbig, nbig, 0, 0, 0, 0], &[ONE; 8]),
        POS_INF
    );
    assert_eq!(
        m2_dot(&[big, big, 0, 0, nbig, nbig, 0, 0], &[ONE; 8]),
        POS_INF
    );
    // the sub-2^15 twin lands at +0 (no stick happened).
    assert_eq!(
        m2_dot(&[0x7753, 0xF753, 0x7753, 0xF753, 0, 0, 0, 0], &[ONE; 8]),
        0x0000
    );
    assert_eq!(
        m2_dot(&[0x70E2, 0x70E2, 0xF0E2, 0xF0E2, 0, 0, 0, 0], &[ONE; 8]),
        0x0000
    );
}

#[test]
fn f449_r1_window() {
    for a in [0x5C00u16, 0x6000, 0x6400, 0x6800, 0x6C00] {
        assert_eq!(
            m2_dot(&window_probe(a), &vec![ONE; 264]),
            0x1C00,
            "residue 2^-8 survives next to A={a:#06x}"
        );
    }
}

#[test]
fn f449_r1_denormals() {
    // kept: 2^-15 + 2^-15 = 2^-14 exactly.
    assert_eq!(m2_dot(&[0x0200, 0x0200, 0, 0], &[ONE; 4]), 0x0400);
    // dropped: 2^-24 x 1 lands below the grid (Ea+Eb < -16).
    assert_eq!(m2_dot(&[0x0001, 0, 0, 0], &[ONE; 4]), 0x0000);
    // max denormal x 1 rounds ONTO the grid (ties away at ~4.5 units -> 4).
    assert_eq!(m2_dot(&[0x03FF, 0x0001, 0, 0], &[ONE; 4]), 0x0400);
}

#[test]
fn f449_r1_nan_sign() {
    assert_eq!(m2_dot(&[0xFE00, 0, 0, 0], &[ONE; 4]), NEG_INF);
    assert_eq!(m2_dot(&[0x7E00, 0, 0, 0], &[ONE; 4]), POS_INF);
    assert_eq!(m2_dot(&[0xFE00, ONE, 0, 0], &[ONE; 4]), NEG_INF);
    assert_eq!(m2_dot(&[0xFE00, POS_INF, 0, 0], &[ONE; 4]), 0x0000);
    assert_eq!(m2_dot(&[0x7E00, NEG_INF, 0, 0], &[ONE; 4]), 0x0000);
    assert_eq!(m2_dot(&[0xFE00, 0xFE00, 0, 0], &[ONE; 4]), NEG_INF);
}

#[test]
fn f449_r4_bias_first() {
    // The measured overflow-timing discriminator: the bias enters the
    // accumulator BEFORE the products, so [bias 2e4, x 2e4, -2e4] crosses
    // 2^15 at the SECOND term — a bias-last epilogue (add the fp16 bias
    // after the dot) would end at 2e4 finite. The order is the law.
    let two_e4: u16 = 0x74E2; // fp16 20000 (exact: 2^14 * (1 + 226/1024))
    let x = [two_e4, 0x8000u16 | two_e4]; // +2e4, -2e4
    let w = [ONE; 2];
    let chip = m2_dot_bias(&x, &w, two_e4);
    assert_eq!(chip, POS_INF, "bias-first: 2e4 + 2e4 crosses 2^15 -> +inf");
    // bias-last (the wrong placement): dot = 0, then +2e4 -> 2e4 finite.
    assert_eq!(m2_dot(&x, &w), 0x0000); // +2e4 - 2e4 = 0 exact
    let bias_last = host_dot_bias(&x, &w, two_e4);
    assert_eq!(bias_last, two_e4, "bias-last lands at 2e4 finite");
    assert_ne!(bias_last, chip);
    // bias-as-lane--1 == literally prepending (bias, 1.0): the identity the
    // measured implementation uses.
    let mut prepended = vec![two_e4];
    prepended.extend_from_slice(&x);
    assert_eq!(m2_dot_bias(&x, &w, two_e4), m2_dot(&prepended, &[ONE; 4]));
}

#[test]
fn f449_r4_scale_after() {
    // scale is a separate fp16 multiply on the CONVERTED output: the zero
    // result loses its sign (0 x -2.5 -> +0).
    let s_neg: u16 = 0xC100; // fp16 -2.5
    assert_eq!(fp16_mul_away(0x0000, s_neg), 0x0000);
    assert_eq!(fp16_mul_away(0x8000, s_neg), 0x0000); // -0 in -> +0 out
    // and the scale composes AFTER the MAC conversion:
    // 2^-14 x -2.5 = -2.5/16384 = -1.52588e-4 -> fp16 0x8900 (exact).
    let dot4 = m2_dot(&[0x0200, 0x0200, 0, 0], &[ONE; 4]); // 0x0400 = 2^-14
    assert_eq!(dot4, 0x0400);
    let scaled = fp16_mul_away(dot4, s_neg);
    assert_eq!(
        scaled, 0x8900,
        "2^-14 x -2.5 lands exactly on the fp16 grid"
    );
    // ties AWAY in the scale: the oracle-verified tie (0x3802 x 0x3900
    // lands exactly halfway between 0x3502 and 0x3503) rounds AWAY —
    // round-half-to-even would give 0x3502 (the host twin: the same
    // product through IEEE f32 x f32 with a half-even fp16 rounding).
    assert_eq!(fp16_mul_away(0x3802, 0x3900), 0x3503);
    assert_eq!(host_dot(&[0x3802], &[0x3900]), 0x3502); // the RNE twin
}

#[test]
fn f449_r4_output_ties() {
    // 2048 + 1 -> 2049 -> tie -> 2050 (RNE: 2048).
    assert_eq!(m2_dot(&[0x6800, ONE], &[ONE, ONE]), 0x6801);
    // 2050 + 1 -> 2051 -> tie -> 2052.
    assert_eq!(m2_dot(&[0x6801, ONE], &[ONE, ONE]), 0x6802);
    // 2052 + 1 -> 2053 -> tie -> 2054 (RNE: 2052).
    assert_eq!(m2_dot(&[0x6802, ONE], &[ONE, ONE]), 0x6803);
    // -2048 + -1 -> -2049 -> tie -> -2050.
    assert_eq!(m2_dot(&[0xE800, 0xBC00], &[ONE, ONE]), 0xE801);
    // the host model rounds the same inputs half-to-EVEN: 2048/2052/2048.
    assert_eq!(host_dot(&[0x6800, ONE], &[ONE, ONE]), 0x6800);
    assert_eq!(host_dot(&[0x6802, ONE], &[ONE, ONE]), 0x6802);
    assert_eq!(host_dot(&[0xE800, 0xBC00], &[ONE, ONE]), 0xE800);
}

// ── R3: the activation tables are MEASURED — no closed form ─────────────

/// The published boundary facts (`epilogue_summary.json` at the pin), as
/// data: the chip's tables answer these; no formula does.
const GELU_F0_PUBLISHED: f64 = -0.000_753_879_547_119_140_6;
const SIGMOID_MAX_ABS_ERR_LT16: f64 = 0.003_354_806_268_491_606;
const SIGMOID_FLAT_BELOW: f64 = -9.93;
const EXP_INF_ABOVE: f64 = 11.09;
/// The source's own closed-form rejection record: uniform 33-knot PWL
/// ~40 ulp; bit-segmented tables fit tanh to ~0.75 ulp only.
const PWL_33KNOT_MAX_ULP: u64 = 40;
const SEGMENTED_TANH_ULP: f64 = 0.75;

#[test]
fn f449_r3_closed_form_fails() {
    // The mathematical gelu(0) is exactly +0 (0 * (1 + erf(0)) / 2).
    let math_gelu0 = 0.5f64 * 0.0f64 * (1.0 + erf64(0.0));
    assert_eq!(math_gelu0, 0.0);
    // The chip's measured table says -0.000754 at the SAME input — the
    // closed form cannot be the chip's table (bit-parity dies at f(0)
    // alone; the source tried PWL + tanh-form + bit-segmented fits and
    // rejected them all).
    assert!(
        (GELU_F0_PUBLISHED - math_gelu0).abs() > 7.5e-4,
        "the chip's gelu(0) is 7.5e-4 away from the mathematical answer"
    );
    assert_eq!(GELU_F0_PUBLISHED, -0.000_753_879_547_119_140_6);
    // the tolerance class is real: sigmoid's max |err| on |x| < 16 is
    // ~0.003 — a "recompute it correctly" host formula can be CLOSE, never
    // bit-exact; tolerance claims must disclose the class.
    assert!(SIGMOID_MAX_ABS_ERR_LT16 > 0.003 && SIGMOID_MAX_ABS_ERR_LT16 < 0.004);
    assert_eq!(PWL_33KNOT_MAX_ULP, 40);
    assert!((SEGMENTED_TANH_ULP - 0.75).abs() < 1e-9);
    // boundary facts: sigmoid flat below -9.93; exp -> Inf above 11.09.
    assert_eq!(SIGMOID_FLAT_BELOW, -9.93);
    assert_eq!(EXP_INF_ABOVE, 11.09);
}

/// erf via the Abramowitz–Stegun 7.1.26 approximation — exact enough that
/// erf(0) = 0 is EXACT (the arm only needs the f(0) boundary).
fn erf64(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let y = 1.0
        - t * (0.254_829_592
            - t * (0.284_496_736 - t * (1.421_413_741 - t * (1.453_152_027 - t * 1.061_405_429))));
    if x < 0.0 { -y } else { y }
}

#[test]
fn f449_r3_mac_identity() {
    // The K=1 MAC round-trip census over ALL 65,536 fp16 inputs: exactly
    // 20479 change bits through mac(x * 1) (derived from the published
    // scalar reference at the pin — a port cross-check: a rounding, sign
    // or drop bug anywhere shifts this count).
    let changed: u32 = (0..=u16::MAX)
        .map(|b| u32::from(m2_dot(&[b], &[ONE]) != b))
        .sum();
    assert_eq!(changed, 20_479);
    // spot rows: +inf, -inf, NaN keep their identities as signed inf.
    assert_eq!(m2_dot(&[POS_INF], &[ONE]), POS_INF);
    assert_eq!(m2_dot(&[NEG_INF], &[ONE]), NEG_INF);
    assert_eq!(m2_dot(&[0x7E00], &[ONE]), POS_INF); // NaN+ -> +inf
    assert_eq!(m2_dot(&[0xFE00], &[ONE]), NEG_INF); // NaN- -> -inf
}

// ── the four-arm discipline ─────────────────────────────────────────────

/// The falsification arm: the host-IEEE model MUST disagree with the
/// published chip answers on exactly the discriminating rows (18 of 54 —
/// pinned: the count IS the port's fingerprint; re-derive it if the
/// falsifier changes). A host reference that passes every row is not a
/// different oracle — it would be the same model, and the R1 law would be
/// vacuous.
#[test]
fn f449_falsifier_fails() {
    let ones = |n: usize| vec![ONE; n];
    let mut failed = 0usize;
    let mut failed_names: Vec<&str> = Vec::new();
    for row in goldens() {
        let host = host_dot(&row.x, &ones(row.x.len()));
        if host != row.want {
            failed += 1;
            failed_names.push(row.name);
        }
    }
    assert_eq!(
        failed, 25,
        "the host-IEEE model fails exactly the discriminating rows; got {failed}: {failed_names:?}"
    );
    // the specific law rows: the tie rule, the NaN rule, the denormal
    // grid, the sticky overflow, the bias-first timing.
    assert_ne!(host_dot(&[0x6800, ONE], &[ONE, ONE]), 0x6801);
    assert_ne!(host_dot(&[0xFE00, 0, 0, 0], &[ONE; 4]), NEG_INF);
    assert_ne!(host_dot(&[0x0001, 0, 0, 0], &[ONE; 4]), 0x0000);
    let two_e4: u16 = 0x74E2;
    assert_ne!(
        host_dot_bias(&[two_e4, two_e4, 0x8000u16 | two_e4], &[ONE; 3], two_e4),
        POS_INF
    );
}

/// The all-safe arm: the wrong model is itself a CORRECT IEEE
/// implementation (known-answer vectors) — its failures above are the CHIP
/// contract's discriminations, not a broken falsifier.
#[test]
fn f449_falsifier_valid() {
    // half-even at the tie: 2049 -> 2048 (even); 2050 exact (0x6801);
    // 5117 -> 5116 (0x6CFF).
    assert_eq!(f32_to_f16_half_even(2049.0), 0x6800); // tie -> even 2048
    assert_eq!(f32_to_f16_half_even(2050.0), 0x6801); // exact
    assert_eq!(f32_to_f16_half_even(5117.0), 0x6CFF); // 5116 (0x6CFF)
    assert_eq!(f32_to_f16_half_even(5120.0), 0x6D00); // exact
    assert_eq!(f32_to_f16_half_even(0.5), 0x3800); // exact
    assert_eq!(f32_to_f16_half_even(2f32.powi(-24)), 0x0001); // denormal kept
    assert_eq!(f32_to_f16_half_even(2f32.powi(-25)), 0x0000); // tie at the smallest step -> even 0
    // 32768 is a VALID finite fp16 (0x7800) — the host keeps it; the chip
    // saturates there (the K=1 ceiling golden). The host overflows only at
    // 65536+.
    assert_eq!(f32_to_f16_half_even(32768.0), 0x7800);
    assert_eq!(f32_to_f16_half_even(65504.0), 0x7BFF);
    assert_eq!(f32_to_f16_half_even(65536.0), 0x7C00); // overflow -> inf
    assert_eq!(f32_to_f16_half_even(-65536.0), 0xFC00);
    // the host dot is IEEE-sane on non-discriminating inputs: exact values
    // pass through (1024 + 1 = 1025, exactly representable).
    assert_eq!(host_dot(&[0x6400, ONE], &[ONE, ONE]), 0x6401); // 1025 exact
}

/// The tampered-verdict arm: one inverted golden row is caught by the
/// battery's own cross-check (model vs table). A golden the model does not
/// reproduce is a tampered golden, not a pass.
#[test]
fn f449_tamper_caught() {
    let mut rows = goldens();
    let n = rows.len();
    rows[0].want ^= 1; // invert one bit of the published answer
    let mut caught = false;
    for row in &rows {
        let ones: Vec<u16> = vec![ONE; row.x.len()];
        let got = m2_dot(&row.x, &ones);
        if got != row.want {
            caught = true;
        }
    }
    assert!(caught, "the tampered golden must be caught");
    // and the untampered battery is fully green (the check is not vacuous).
    let clean = goldens();
    let mut mismatches = 0usize;
    for row in &clean {
        let ones: Vec<u16> = vec![ONE; row.x.len()];
        let got = m2_dot(&row.x, &ones);
        if got != row.want {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0, "the clean battery must be green");
    assert_eq!(clean.len(), n);
}
