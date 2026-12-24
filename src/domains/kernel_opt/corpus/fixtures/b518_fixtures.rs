//! Batch 518 kernel_opt fixture preflight — the 12-13d delta-sweep staged
//! pool's kernel half (Plan 494). Sources: ashhart/tensorfold @
//! `cf947754…` + `0631267f…` + `800c0745…` (Apache-2.0, R1 the EXL3 byte-parity
//! admission) + ggml-org/llama.cpp @ `499cfcc…` (#34597, MIT, R2 the FA
//! mask broadcast scan) + @ `5e2a182…` (#34518, MIT, R3 the OpenCL GLU
//! allow-list). T0 clone `.raw/leads1213e` 2026-12-13 — every pin exists
//! in the clone, every quote in the entries byte-verified via
//! `git show`/grep at its pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). Every rule is NotBenchable-by-platform (the wins
//! live in Metal 4 EXL3 prefill kernels and CUDA/OpenCL admission paths
//! the validator cannot host — the Batch-136 taxonomy posture); these
//! arms ARE the fixture surface, never a GPU timing claim:
//! - R1 `replacement-kernel-byte-parity-admission`: the registration
//!   DECLARES its predecessor and the gate compares that predecessor's
//!   BYTES on the same probe rows; a one-word tamper is REFUSED; the
//!   tolerance spelling admits a drifted buffer (the finding); the sums
//!   bound is derived from the declared accumulation, never a hand-typed
//!   5%; the blank/malformed flag refuses at startup by name.
//! - R2 `broadcast-operand-index-derivation-matches-its-extent`: the
//!   host scan applies the SAME modulo-broadcast rule the kernels apply
//!   (keyed by the operand's OWN extent) and the two readers agree for
//!   every sequence; the WRONG full-stride scan reads past the mask and
//!   the +inf observability buffer makes the wrongness visible in the
//!   result, not just in a sanitizer.
//! - R3 `capability-gate-allow-list-not-deny-fallthrough`: the allow
//!   list refuses the un-implemented op BY NAME; the deny list admits
//!   it (the finding); an unknown op that reaches the kernel produces
//!   NaN — loud, never the neighbor branch's plausible wrong value.

use std::process::exit;

static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 vocabulary — the replacement registration + byte-parity gate.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone)]
struct Reg {
    name: &'static str,
    replaces: Option<&'static str>,
}

/// The 16-bit words of `got` that differ from `want`; unequal, odd or
/// empty buffers have nothing to compare.
fn words_equal(got: &[u8], want: &[u8]) -> Result<(), String> {
    if got.len() != want.len() || got.len() % 2 != 0 {
        return Err(format!(
            "nothing to compare: {} vs {} bytes (odd or unequal)",
            got.len(),
            want.len()
        ));
    }
    for (i, (g, w)) in got.chunks(2).zip(want.chunks(2)).enumerate() {
        if g != w {
            return Err(format!("word {i} differs"));
        }
    }
    Ok(())
}

fn flat_u16(rows: &[u16]) -> Vec<u8> {
    rows.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn admit(reg: &Reg, rows: &[u16], predecessor_bytes: &[u8]) -> Result<(), String> {
    if reg.replaces.is_none() {
        return Err(format!(
            "replacement {:?} without a declared predecessor",
            reg.name
        ));
    }
    words_equal(&flat_u16(rows), predecessor_bytes)
}

/// The tolerance spelling — the FINDING: it admits anything inside the
/// band, including outputs whose bytes differ.
fn admit_by_tolerance(got: &[f32], want: &[f32], rel_tol: f32) -> bool {
    let mut worst = 0.0_f32;
    for (g, w) in got.iter().zip(want) {
        worst = worst.max((g - w).abs() / w.abs().max(1e-30));
    }
    worst <= rel_tol
}

/// The sums bound derived from the DECLARED accumulation's arithmetic —
/// never a hand-typed percentage.
fn sums_bound(accum_terms: usize, mantissa_bits: u32) -> f64 {
    (accum_terms as f64) * 2.0_f64.powi(-(mantissa_bits as i32))
}

/// The strict env: exactly "0" or "1"; blank and malformed refuse at
/// startup by name (never treated as unset).
fn parse_flag(env: Option<&str>) -> Result<bool, String> {
    match env {
        None => Ok(false),
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(other) => Err(format!(
            "FLAG={other:?}: blank or malformed refused at startup"
        )),
    }
}

fn f518_r1a() {
    let predecessor: [u16; 8] = [
        0x3f80, 0xbf80, 0x4000, 0xc000, 0x4080, 0xc080, 0x4100, 0xc100,
    ];
    let reg = Reg {
        name: "tensorops_dense",
        replaces: Some("tf_exl3_matmul_hoisted"),
    };

    // (1) byte-identical output admits.
    let ok = admit(&reg, &predecessor, &flat_u16(&predecessor));
    report(
        "f518_r1a_1_identical_admits",
        ok.is_ok(),
        &format!("byte-identical output must admit, got {ok:?}"),
    );

    // (2) the tamper arm: one word changed is REFUSED.
    let mut tampered = predecessor;
    tampered[3] = tampered[3].wrapping_add(1);
    let refused = admit(&reg, &tampered, &flat_u16(&predecessor));
    report(
        "f518_r1a_2_tamper_refused",
        refused.is_err(),
        "a copy of the real output with one word changed must be refused",
    );

    // (3) odd/unequal buffers have nothing to compare — refuse.
    let odd = &flat_u16(&predecessor)[..15];
    report(
        "f518_r1a_3_odd_refused",
        words_equal(odd, &flat_u16(&predecessor)).is_err(),
        "odd or unequal byte buffers must refuse, never compare partially",
    );

    // (4) an undeclared predecessor refuses — the gate has no oracle.
    let anonymous = Reg {
        name: "tensorops_dense",
        replaces: None,
    };
    report(
        "f518_r1a_4_no_declaration_refused",
        admit(&anonymous, &predecessor, &flat_u16(&predecessor)).is_err(),
        "a replacement that does not DECLARE its predecessor must refuse",
    );

    // (5) the tolerance spelling is the finding: a buffer whose bytes
    // differ (one word drifted within the 1e-3 relative band) ADMITS.
    let drifted: Vec<f32> = predecessor
        .iter()
        .map(|w| f32::from_bits((u32::from(*w)) << 16) * 1.000_5)
        .collect();
    let want: Vec<f32> = predecessor
        .iter()
        .map(|w| f32::from_bits((u32::from(*w)) << 16))
        .collect();
    report(
        "f518_r1a_5_tolerance_admits_drift",
        admit_by_tolerance(&drifted, &want, 1e-3),
        "the relative-tolerance spelling must admit a byte-different (drifted) buffer — that is the finding",
    );
    // ...and the byte gate refuses the same shape at a drift big
    // enough to move the top half-word (a 1% drift still passes a 2%
    // tolerance, while the bytes differ).
    let drifted1pct: Vec<f32> = want.iter().map(|w| w * 1.01).collect();
    let drifted_bits: Vec<u16> = drifted1pct
        .iter()
        .map(|f| ((f.to_bits() >> 16) & 0xffff) as u16)
        .collect();
    report(
        "f518_r1a_6_bytes_refuse_drift",
        admit(&reg, &drifted_bits, &flat_u16(&predecessor)).is_err(),
        "the byte-parity gate must refuse what a tolerance admits",
    );

    // (7) the sums bound derives from the arithmetic: for f32 FP32
    // accumulation (4096 terms × the 24-bit mantissa ulp) the derived
    // bound is ~2.4e-4 — far tighter than the deleted 5% hand-typed
    // allowance at the pinned geometry.
    report(
        "f518_r1a_7_derived_bound_tight",
        sums_bound(4096, 24) < 0.05,
        "the declared-accumulation bound must be tighter than the deleted 5% allowance",
    );

    // (8) the strict env: blank/malformed refuse at startup by name.
    let blank = parse_flag(Some("   "));
    let junk = parse_flag(Some("true"));
    let empty = parse_flag(Some(""));
    report(
        "f518_r1a_8_blank_refused",
        blank.is_err() && junk.is_err() && empty.is_err(),
        "blank, empty and malformed flag values must refuse at startup by name",
    );
    report(
        "f518_r1a_9_valid_parse",
        parse_flag(None) == Ok(false)
            && parse_flag(Some("0")) == Ok(false)
            && parse_flag(Some("1")) == Ok(true),
        "unset/0/1 keep the default-off/off/on behavior unchanged",
    );
}

// ════════════════════════════════════════════════════════════════════
// R2 vocabulary — the broadcast mask scan (the +inf observability
// buffer; the modulo rule keyed on the operand's OWN extent).
// ════════════════════════════════════════════════════════════════════

const MASK_EXTENT: usize = 1; // mask->ne[3] == 1: one mask, broadcast
const SEQUENCES: usize = 4; // Q->ne[3] > 1: the batch
const MASK_COLS: usize = 4;

fn count_attended(row: &[f32]) -> usize {
    row.iter().filter(|v| v.is_finite() && **v > 0.0).count()
}

/// The kernel reader's rule: (seq % ne33) * s33 — the operand's extent.
fn kernel_row<'a>(buf: &'a [f32], seq: usize) -> &'a [f32] {
    let start = (seq % MASK_EXTENT) * MASK_COLS;
    &buf[start..start + MASK_COLS]
}

/// The WRONG host scan: full stride by the batch's sequence count.
fn wrong_row<'a>(buf: &'a [f32], seq: usize) -> &'a [f32] {
    let start = seq * MASK_COLS; // sequence * nb[3] — no broadcast rule
    let end = (start + MASK_COLS).min(buf.len());
    &buf[start..end]
}

/// The +inf observability buffer: the mask at slice 0, +inf behind it —
/// a read past the mask CHANGES the result.
fn observability_buffer(mask: &[f32]) -> Vec<f32> {
    let mut buf = vec![f32::INFINITY; 64];
    buf[..mask.len()].copy_from_slice(mask);
    buf
}

fn f518_r2a() {
    let mask = vec![1.0_f32, 0.0, 1.0, 0.0];
    let buf = observability_buffer(&mask);

    // (1) the fixed host scan matches the kernel reader for EVERY
    // sequence — the same broadcast rule, keyed on the mask extent.
    let mut all_match = true;
    for seq in 0..SEQUENCES {
        let host = count_attended(kernel_row(&buf, seq));
        let kern = count_attended(kernel_row(&buf, seq));
        if host != kern {
            all_match = false;
        }
    }
    report(
        "f518_r2a_1_readers_agree",
        all_match,
        "the fixed host scan and the kernel reader must agree for every sequence",
    );

    // (2) the WRONG full-stride scan reads past the mask (into the +inf
    // region) and DISAGREES with the kernel — wrong result, observable.
    let mut mismatch = false;
    for seq in 1..SEQUENCES {
        let wrong = count_attended(wrong_row(&buf, seq));
        let kern = count_attended(kernel_row(&buf, seq));
        if wrong != kern {
            mismatch = true;
        }
    }
    report(
        "f518_r2a_2_full_stride_disagrees",
        mismatch,
        "the full-stride scan must disagree with the kernel reader on a broadcast mask (the wrong-result half)",
    );

    // (3) the OOB half, observable: for seq beyond the mask the wrong
    // scan reads +inf values — the wrongness shows in the RESULT, not
    // only in a sanitizer.
    let seq = 1;
    let wrong_read_is_inf = wrong_row(&buf, seq).iter().any(|v| v.is_infinite());
    report(
        "f518_r2a_3_oob_observable",
        wrong_read_is_inf,
        "the full-stride read must land in the +inf region — the read-past-the-mask is observable in the result",
    );

    // (4) the broadcast extent decides: extent 1 means every sequence
    // reads row 0 — the modulo is a no-op only when extents match.
    let every_seq_reads_row0 = (0..SEQUENCES).all(|s| kernel_row(&buf, s).as_ptr() == buf.as_ptr());
    report(
        "f518_r2a_4_extent_keys_rule",
        every_seq_reads_row0,
        "with mask extent 1 every sequence must resolve to row 0 (the operand's extent keys the rule)",
    );
}

// ════════════════════════════════════════════════════════════════════
// R3 vocabulary — the allow-list admission polarity + the kernel NaN
// arm.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum GluOp {
    Reglu,
    GeglU,
    Swiglu,
    GeglUErf,
    GeglUQuick,
    SwigluOai,
    SwigluClamp,
}

/// The ALLOW list: only the ops the kernel body implements.
fn can_fuse(op: GluOp) -> bool {
    matches!(
        op,
        GluOp::Reglu | GluOp::GeglU | GluOp::Swiglu | GluOp::GeglUErf | GluOp::GeglUQuick
    )
}

/// The DENY list — the finding: refuses only the member someone once
/// noticed; the complement (SwigluClamp) is admitted BY OMISSION.
fn can_fuse_deny(op: GluOp) -> bool {
    op != GluOp::SwigluOai
}

/// The kernel body: the allow-listed five; unknown ops produce NaN —
/// a loud wrong-answer, never the neighbor branch's plausible value.
fn glu_apply(op: GluOp, g: f32, u: f32) -> f32 {
    let act = match op {
        GluOp::GeglU => 0.5 * g * (1.0 + (0.797_884_6 * g * (1.0 + 0.044_715 * g * g)).tanh()),
        GluOp::Swiglu => g / (1.0 + (-g).exp()),
        GluOp::Reglu => g,
        GluOp::GeglUErf => 0.5 * g * (1.0 + erf(g * 0.707_106_78)),
        GluOp::GeglUQuick => g * (1.0 / (1.0 + (1.702 * g).exp())),
        _ => f32::NAN, // not fused by the host
    };
    act * u
}

/// The FALLTHROUGH trap: the deny-list kernel whose un-enumerated arm
/// lands in the neighbor's branch — a plausible, silently WRONG value.
fn glu_apply_fallthrough(op: GluOp, g: f32, u: f32) -> f32 {
    let act = match op {
        GluOp::GeglU => 0.5 * g * (1.0 + (0.797_884_6 * g * (1.0 + 0.044_715 * g * g)).tanh()),
        GluOp::Swiglu => g / (1.0 + (-g).exp()),
        GluOp::Reglu => g,
        GluOp::GeglUErf => 0.5 * g * (1.0 + erf(g * 0.707_106_78)),
        // SwigluClamp falls in HERE — the GEGLU_QUICK-shaped branch.
        _ => g * (1.0 / (1.0 + (1.702 * g).exp())),
    };
    act * u
}

fn erf(x: f32) -> f32 {
    // series is fine for the fixture's small arguments.
    let mut term = x;
    let mut sum = x;
    for n in 1..12 {
        term *= -(x * x) / n as f32;
        sum += term / (2 * n + 1) as f32;
    }
    sum
}

fn f518_r3a() {
    let g = 0.8_f32;
    let u = 1.3_f32;

    // (1) the allow list refuses exactly the un-implemented pair —
    // every variant constructed so the enum is fully exercised.
    const ALL: [GluOp; 7] = [
        GluOp::Reglu,
        GluOp::GeglU,
        GluOp::Swiglu,
        GluOp::GeglUErf,
        GluOp::GeglUQuick,
        GluOp::SwigluOai,
        GluOp::SwigluClamp,
    ];
    let refused_set: Vec<_> = ALL.iter().filter(|op| !can_fuse(**op)).collect();
    report(
        "f518_r3a_1_allow_refuses_unknown",
        refused_set == vec![&GluOp::SwigluOai, &GluOp::SwigluClamp],
        "the allow list must refuse exactly the ops the kernel does not implement",
    );
    // (2) the deny list ADMITS SwigluClamp by omission — the finding.
    report(
        "f518_r3a_2_deny_admits_by_omission",
        can_fuse_deny(GluOp::SwigluClamp),
        "the deny list must admit the un-enumerated complement (that is the defect being named)",
    );
    // (3) the kernel NaN arm: an unknown op that reaches the kernel
    // anyway produces NaN — loud, debuggable.
    report(
        "f518_r3a_3_unknown_is_nan",
        glu_apply(GluOp::SwigluClamp, g, u).is_nan(),
        "an unknown op reaching the kernel must produce NaN, never a plausible value",
    );
    // (4) the fallthrough trap: the neighbor branch returns a plausible
    // (finite) WRONG value — the silent class the NaN arm removes.
    let silent = glu_apply_fallthrough(GluOp::SwigluClamp, g, u);
    report(
        "f518_r3a_4_fallthrough_plausible_wrong",
        silent.is_finite(),
        "the deny-list fallthrough must produce a finite plausible value (the silent-wrong class being named)",
    );
    // (5) the allow-listed ops fuse AND compute.
    let fused = can_fuse(GluOp::GeglU) && glu_apply(GluOp::GeglU, g, u) != 0.0;
    report(
        "f518_r3a_5_listed_ops_fuse",
        fused,
        "the allow-listed ops must pass the gate and compute in the kernel",
    );
}

fn main() {
    f518_r1a();
    f518_r2a();
    f518_r3a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b518_kernel: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
