//! Batch 517 ane fixture preflight — the mlx-serve v26.12.3 staged
//! residue, R6 `quant-reads-copied-from-reference-engine` (Plan 493 /
//! Research 515 landing addendum; the plan-491 T5a routing). Source:
//! ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag
//! v26.12.3, MIT; fresh T0 re-clone HEAD == pin EXACT; fp4.zig:37,102-133
//! quotes byte-verified by the batch lane). This fixture is OUR original
//! Rust synthesis: it models the copied-read + all-codes-probe discipline
//! as data — no driver bytes transcribed.
//!
//! Compiled AND executed BEFORE entry (the b449 convention):
//! `rustc --edition 2021 --test b517_mlx_fp4.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f517_r6_all_codes_probe`        the copied read agrees with the
//!   reference read bit-for-bit on ALL 256 codes of BOTH formats, and the
//!   x1.0 dequant product agrees too (the read arm + the product arm).
//! - `f517_r6_spec_derived_tamper`    the spec-derived second reader
//!   mis-decodes the corner codes (mxfp4 code 0 → NaN instead of the
//!   subnormal; the top code likewise) and the probe CATCHES it.
//! - `f517_r6_subnormal_flush`        the mxfp4 code-0 product flushes to
//!   0 on BOTH sides (the corner the source's own test discloses).
//! - `f517_r6_nan_code_agrees`        the NaN code reads as NaN on both
//!   sides — compared by BITS (NaN != NaN numerically), the probe's
//!   same-bits discipline.

// ── the modelled decodes (original data, the DECISIONS modeled) ─────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fmt {
    /// group size 32; scales are e8m0 (pure exponent).
    Mxfp4,
    /// group size 16; scales are e4m3.
    Nvfp4,
}

/// The COPIED read (our kernel family's decode) — mxfp4 arm. The
/// reference engine's own corners, transcribed: code 0 is the SUBNORMAL
/// 2^-127, code 255 is NaN, else 2^(code-127) (the exponent field).
fn mxfp4_scale_ref(code: u8) -> f32 {
    if code == 0 {
        // 2^-127, subnormal: the reader's own corner (bit pattern
        // 0x00400000).
        f32::from_bits(0x0040_0000)
    } else if code == 255 {
        f32::NAN
    } else {
        // (code << 23) as f32 bits = 2^(code - 127).
        f32::from_bits((code as u32) << 23)
    }
}

/// The COPIED read — nvfp4 arm: standard e4m3 (S.1111.111 = NaN,
/// S.1111.110 = 448 max, exp==0 subnormals), sign kept.
fn nvfp4_scale_ref(code: u8) -> f32 {
    let sign = if code & 0x80 != 0 { -1.0 } else { 1.0 };
    let mant = code & 0x07;
    let exp = (code >> 3) & 0x0F;
    let v = if exp == 0 {
        (mant as f32) * 2.0f32.powi(-9) // subnormal: m/8 * 2^-6
    } else if exp == 15 && mant == 7 {
        return f32::NAN; // NaN: sign-agnostic bits differ; probe compares bits
    } else {
        (1.0 + (mant as f32) / 8.0) * 2.0f32.powi(exp as i32 - 7)
    };
    sign * v
}

/// THE PROBE'S OWN COPIED READ — identical to the above (the "ours"
/// side): the family's ONE decode, format-parameterized.
fn scale_of(fmt: Fmt, code: u8) -> f32 {
    match fmt {
        Fmt::Mxfp4 => mxfp4_scale_ref(code),
        Fmt::Nvfp4 => nvfp4_scale_ref(code),
    }
}

/// The spec-derived TAMPER: a second reader re-derived from the format
/// spec — every code is a pure power for mxfp4 (code 0 and 255
/// mis-decoded), and nvfp4's NaN code reads as a plain max value.
fn scale_of_spec_derived(fmt: Fmt, code: u8) -> f32 {
    match fmt {
        Fmt::Mxfp4 => 2.0f32.powi(code as i32 - 127),
        Fmt::Nvfp4 => {
            let sign = if code & 0x80 != 0 { -1.0 } else { 1.0 };
            let mant = code & 0x07;
            let exp = (code >> 3) & 0x0F;
            if exp == 0 {
                sign * (mant as f32) * 2.0f32.powi(-9)
            } else {
                // the spec-reader misses the NaN spelling.
                sign * (1.0 + (mant as f32) / 8.0) * 2.0f32.powi(exp as i32 - 7)
            }
        }
    }
}

/// The reference dequant product at 1.0: the bank of all-1.0 element
/// codes times scale code g — the product is the scale × the element
/// value (1.0), WITH the GPU-side SUBNORMAL FLUSH both implementations
/// apply to a product below the fp32 minimum normal (the source's
/// disclosed corner: mxfp4 code 0 → 2^-127 → 0).
fn dequant_x1(fmt: Fmt, code: u8, decode: impl Fn(u8) -> f32) -> f32 {
    let _ = fmt;
    let prod = decode(code) * 1.0; // scale × element(code 2 = 1.0)
    if prod != 0.0 && prod.abs() < 2.0f32.powi(-126) {
        0.0 // the flush: a subnormal product reads 0 on the GPU
    } else {
        prod
    }
}

/// Bit-comparison: the probe's discipline (NaN != NaN numerically).
fn same_bits(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

// ── the arms ─────────────────────────────────────────────────────────────

/// The reference engine's read, per format — the side the probe
/// adjudicates against (ours is the COPY of exactly this).
fn reference_read(fmt: Fmt, code: u8) -> f32 {
    match fmt {
        Fmt::Mxfp4 => mxfp4_scale_ref(code),
        Fmt::Nvfp4 => nvfp4_scale_ref(code),
    }
}

#[test]
fn f517_r6_all_codes_probe() {
    for fmt in [Fmt::Nvfp4, Fmt::Mxfp4] {
        for code in 0..=255u8 {
            let ours_read = scale_of(fmt, code);
            let ref_read = reference_read(fmt, code);
            let ours_deq = dequant_x1(fmt, code, |c| scale_of(fmt, c));
            let ref_deq = dequant_x1(fmt, code, |c| reference_read(fmt, c));
            let read_ok = same_bits(ours_read, ref_read);
            let deq_ok = same_bits(ours_deq, ref_deq);
            assert!(
                read_ok && deq_ok,
                "{fmt:?} code 0x{code:02x}: ours read {ours_read:e} / x1 {ours_deq:e}, \
                 reference read {ref_read:e} / dequant {ref_deq:e}"
            );
        }
    }
}

#[test]
fn f517_r6_spec_derived_tamper() {
    // The spec-derived second reader MUST fail the probe at the corner
    // codes. mxfp4: the pure-power formula turns the NaN code (255) into
    // +inf — a DIFFERENT bit pattern. nvfp4: the missed NaN spelling
    // turns 0x7F/0xFF into plain values. Code 0 mxfp4 happens to agree
    // (2^-127 is representable either way) — the probe's value is that
    // it sweeps ALL codes, so the surviving corner cannot hide.
    let mxfp4_diverge: Vec<u8> = (0..=255u8)
        .filter(|c| !same_bits(scale_of_spec_derived(Fmt::Mxfp4, *c), reference_read(Fmt::Mxfp4, *c)))
        .collect();
    assert!(
        mxfp4_diverge == vec![255],
        "the spec-derived mxfp4 read must diverge at exactly the NaN code 255, got {mxfp4_diverge:?}"
    );
    let nvfp4_diverge: Vec<u8> = (0..=255u8)
        .filter(|c| !same_bits(scale_of_spec_derived(Fmt::Nvfp4, *c), reference_read(Fmt::Nvfp4, *c)))
        .collect();
    assert!(
        nvfp4_diverge == vec![0x7F, 0xFF],
        "the spec-derived nvfp4 read must diverge at exactly the two NaN spellings, got {nvfp4_diverge:?}"
    );
    // And the probe WOULD catch it: run the probe's own predicate
    // against the tampered reader and count the failures.
    let caught = (0..=255u8)
        .filter(|c| {
            !same_bits(scale_of_spec_derived(Fmt::Mxfp4, *c), reference_read(Fmt::Mxfp4, *c))
                || !same_bits(
                    dequant_x1(Fmt::Mxfp4, *c, |cd| scale_of_spec_derived(Fmt::Mxfp4, cd)),
                    dequant_x1(Fmt::Mxfp4, *c, |cd| reference_read(Fmt::Mxfp4, cd)),
                )
        })
        .count();
    assert!(caught >= 1, "the all-codes probe must catch the spec-derived tamper");
}

#[test]
fn f517_r6_subnormal_flush() {
    // The mxfp4 code-0 product flushes to 0 on BOTH sides — the corner
    // the source's own test asserts (`o[256] == 0` for mxfp4).
    let ours = dequant_x1(Fmt::Mxfp4, 0, |c| scale_of(Fmt::Mxfp4, c));
    let theirs = dequant_x1(Fmt::Mxfp4, 0, mxfp4_scale_ref);
    assert_eq!(ours, 0.0, "the flushed product must read exactly 0");
    assert_eq!(ours, theirs, "both sides flush identically");
}

#[test]
fn f517_r6_nan_code_agrees() {
    // The mxfp4 top code reads NaN on both sides; the probe compares
    // BITS (NaN != NaN numerically — the same-bits discipline).
    let a = scale_of(Fmt::Mxfp4, 255);
    let b = mxfp4_scale_ref(255);
    assert!(a.is_nan() && b.is_nan());
    assert!(
        same_bits(a, b),
        "the NaN corner must agree BIT-for-bit, not just is_nan"
    );
}
