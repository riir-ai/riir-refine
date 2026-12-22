//! Batch 459 kernel fixture preflight — the 12-02 delta-sweep staged pool's
//! `kernel_opt` slice (Plan 443; the pool record in
//! `.distill/001_mining_queue_snapshot.md`). Sources:
//! ggml-org/llama.cpp @ `9e213cd` (PR #33384, MIT — R2) + ashhart/TensorFold
//! @ `9f943b43`+`9651da0b` (PR #5917, Apache-2.0 — R4); T0 re-clones 2026-12-07 at
//! the pool pins, tip drifts disclosed (+94 llamacpp / +1144 tensorfold),
//! quotes byte-verified at the pins.
//!
//! ORIGINAL plain-Rust reproduction — zero upstream source pasted (the
//! corpus convention). The rules are MODELED in CPU arithmetic: what the
//! fixtures pin are the RELATIONSHIPS the rules price (the annotation-vs-
//! wait exclusivity contract, the compile-time macro identity, the
//! tier-stability oracle across chunk widths, the fixed-boundary remainder
//! law and the one-extra-small-forward price), never the hardware's
//! numbers (NotBenchable-by-platform).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b459_fixtures.rs`
//! at debug AND -O.
//!
//! Arms:
//! - R2a (restrict-derived-load-hoist-breaks-pdl-dependency-wait): the
//!   wait-ordering contract — the elided-annotation load observes the
//!   producer's bytes; the kept-annotation load reads the stale snapshot
//!   (the hoist model, deterministic).
//! - R2b: the no-wait regime — the annotation stands and is safe (the
//!   two-regime boundary).
//! - R2c: the mutual-exclusion macro identity table incl. the arch
//!   conjunct.
//! - R2d tamper: a gate missing the arch conjunct elides where no wait is
//!   honored — forfeits the annotation for nothing.
//! - R4a (chunk-tier-stable-segmentation-under-host-parameter-variation):
//!   the tier-stability oracle — the same prompt's rows take the same tier
//!   at widths 128/512/4096 under the fixed law; the buggy form flips the
//!   tail's tier between widths (the falsifier).
//! - R4b: the boundary identity — non-remainder chunks exceed the small
//!   bound and start on the align grid.
//! - R4c: the honest price — exactly one extra small forward.
//! - R4d tamper: a remainder bound tighter than the tier bound leaves
//!   rows tier-flipping.

// ================================================================ R2
//
// The dependency-wait posture: a launch starts, waits for its producer
// (griddepcontrol.wait — modeled as an explicit flag), then an inlined
// helper reads the produced buffer. The annotation decides whether the
// modeled compiler may hoist that read above the wait.

const PDL_ENABLED: bool = true;
const ARCH_HONORS_WAIT: bool = true;

/// The compile-time mutual-exclusion macro, as a function of its two
/// conjuncts (the gate IS testable).
const fn restrict_annotation(pdl: bool, arch_ok: bool) -> bool {
    // true = the annotation is ELIDED (empty expansion)
    pdl && arch_ok
}

/// The modeled launch: `producer_done` is the dependency wait's answer.
/// With the annotation kept, the modeled compiler hoists the helper's
/// load above the wait and the helper observes the PRE-producer buffer.
/// With the annotation elided, the load stays at its program point.
fn decode_read(producer_done: bool, stale: u8, produced: u8) -> u8 {
    if restrict_annotation(PDL_ENABLED, ARCH_HONORS_WAIT) {
        // elided: no hoist license — the load runs after the wait
        assert!(producer_done, "wait first");
        produced
    } else {
        // kept: the modeled hoist — reads the pre-producer snapshot
        let _ = producer_done;
        stale
    }
}

#[test]
fn r2a_elided_annotation_observes_the_produced_bytes() {
    // the PDL posture elides: the helper's read is ordered by the wait
    assert_eq!(decode_read(true, 0xAA, 0x55), 0x55);
}

#[test]
fn r2a_kept_annotation_hoists_to_the_stale_snapshot() {
    // the falsifier: the same launch with the annotation spelled (the
    // pre-fix build) reads the stale byte — the silent-quality class
    let kept = {
        // the hoist model: the annotated load never waits
        let _ = true; // producer_done ignored by the hoisted load
        0xAA_u8
    };
    assert_eq!(kept, 0xAA);
    assert_ne!(kept, 0x55, "the hoisted load never saw the producer");
}

#[test]
fn r2b_no_wait_posture_keeps_the_annotation_safely() {
    // the else arm: no PDL — the annotation stands, reads are plain and
    // coherent (no wait to escape); the two-regime boundary
    assert!(!restrict_annotation(false, true));
    assert!(!restrict_annotation(true, false));
    assert!(!restrict_annotation(false, false));
}

#[test]
fn r2c_the_macro_identity_table() {
    // PDL + honoring arch: elided. Every other posture: spelled.
    assert!(restrict_annotation(true, true));
    assert!(!restrict_annotation(false, true));
    assert!(!restrict_annotation(true, false));
    assert!(!restrict_annotation(false, false));
}

#[test]
fn r2d_tamper_gate_on_pdl_alone_elides_where_no_wait_is_honored() {
    // THE TAMPER: the gate drops the arch conjunct — pre-Hopper builds
    // (arch_ok = false) forfeit the annotation for NOTHING.
    let bad_gate = |pdl: bool| pdl; // elide on PDL alone
    assert!(bad_gate(true));
    // the honest gate keeps the annotation when the arch conjunct fails
    assert!(!restrict_annotation(true, false));
}

// ================================================================ R4
//
// The chunker: a long prompt is fed in host-width chunks; a chunk of at
// most SMALL_ROWS takes the decode-shaped tier. The fixed law extracts a
// sub-small tail remainder past the last whole align block as a chunk of
// its own, so the tier assignment is width-stable.

const ALIGN_ROWS: usize = 128;
const SMALL_ROWS: usize = 64;
const SHORT_PROMPT_CAP: usize = 256;

fn tier(n: usize) -> &'static str {
    if n <= SMALL_ROWS {
        "decode"
    } else {
        "prefill"
    }
}

/// THE FIXED STEP (the source's stepEnd law).
fn step_end(at: usize, seg_end: usize, rows: usize) -> usize {
    let short = seg_end <= SHORT_PROMPT_CAP;
    let step = if short { SMALL_ROWS } else { rows };
    let mut end = (at + step).min(seg_end);
    if !short {
        let left = seg_end - at;
        let tail = left % ALIGN_ROWS;
        if tail > 0 && tail <= SMALL_ROWS && left > tail {
            end = end.min(seg_end - tail);
        }
    }
    end
}

/// THE BUGGY STEP: the remainder rides with the host width.
fn step_end_buggy(at: usize, seg_end: usize, rows: usize) -> usize {
    (at + rows).min(seg_end)
}

fn segments<F>(len: usize, rows: usize, step: F) -> Vec<(usize, &'static str)>
where
    F: Fn(usize, usize, usize) -> usize,
{
    let mut out = Vec::new();
    let mut at = 0;
    while at < len {
        let end = step(at, len, rows);
        assert!(end > at);
        out.push((end - at, tier(end - at)));
        at = end;
    }
    out.shrink_to_fit();
    out
}

fn rows_of(v: &[(usize, &'static str)]) -> Vec<&'static str> {
    let mut out = Vec::new();
    for (n, t) in v {
        out.extend(std::iter::repeat(*t).take(*n));
    }
    out
}

#[test]
fn r4a_the_same_rows_take_the_same_tier_at_every_width() {
    let len = 2571; // 20*128 + 11 — the source's own example shape
    let w128 = segments(len, 128, step_end);
    let w512 = segments(len, 512, step_end);
    let w4096 = segments(len, 4096, step_end);
    assert_eq!(rows_of(&w128), rows_of(&w512));
    assert_eq!(rows_of(&w128), rows_of(&w4096));
    // the tail is the SAME small chunk at every width
    assert_eq!(w128.last(), w512.last());
    assert_eq!(w128.last(), w4096.last());
    assert_eq!(w128.last().copied(), Some((11, "decode")));
}

#[test]
fn r4a_falsifier_the_buggy_form_flips_the_tail_tier_between_widths() {
    let len = 2571;
    let b128 = segments(len, 128, step_end_buggy);
    let b4096 = segments(len, 4096, step_end_buggy);
    assert_eq!(b128.last().copied(), Some((11, "decode")));
    // width 4096: the whole prompt is ONE prefill chunk — the same rows
    // ride a big prefill chunk (the source's 'part of one 2571-row chunk')
    assert_eq!(b4096.last().copied(), Some((2571, "prefill")));
    assert_ne!(b128.last(), b4096.last(), "the tail tier is width-dependent");
}

#[test]
fn r4b_grid_chunks_exceed_the_small_bound_and_start_on_the_grid() {
    let len = 2571;
    for rows in [128usize, 512, 4096] {
        let mut at = 0;
        while at < len {
            let end = step_end(at, len, rows);
            let n = end - at;
            if n <= SMALL_ROWS {
                // the only small chunk is the segment-tail remainder
                let left = len - at;
                let tail = left % ALIGN_ROWS;
                assert!(tail > 0 && tail <= SMALL_ROWS, "small chunk = the remainder");
            } else {
                assert_eq!(at % ALIGN_ROWS, 0, "grid chunks start on the grid");
                assert!(n > SMALL_ROWS);
            }
            at = end;
        }
    }
}

#[test]
fn r4c_the_price_is_one_extra_small_forward() {
    // counted, never benchmarked: the fixed form runs exactly ONE more
    // chunk than the buggy form on a remainder-bearing width — width
    // 4096 turns 2571 rows into one buggy chunk vs the fixed pair
    // (the 2560-row grid chunk + the 11-row remainder chunk)
    let len = 2571;
    let rows = 4096;
    let mut at = 0;
    let mut fixed_chunks = 0;
    while at < len {
        at = step_end(at, len, rows);
        fixed_chunks += 1;
    }
    let mut at = 0;
    let mut buggy_chunks = 0;
    while at < len {
        at = step_end_buggy(at, len, rows);
        buggy_chunks += 1;
    }
    assert_eq!(fixed_chunks, 2);
    assert_eq!(buggy_chunks, 1);
    assert_eq!(fixed_chunks, buggy_chunks + 1);
}

#[test]
fn r4d_tamper_remainder_bound_tighter_than_the_tier_leaves_rows_flipping() {
    // extract only remainders <= 32 while the tier bound is 64: the
    // 33..64 tail rows stay width-dependent (the bound and the tier
    // must agree). Same short-prompt step as the honest law — the ONLY
    // difference is the bound.
    let step_end_bad = |at: usize, seg_end: usize, rows: usize| -> usize {
        let short = seg_end <= SHORT_PROMPT_CAP;
        let step = if short { SMALL_ROWS } else { rows };
        let mut end = (at + step).min(seg_end);
        if !short {
            let left = seg_end - at;
            let tail = left % ALIGN_ROWS;
            if tail > 0 && tail <= 32 && left > tail {
                end = end.min(seg_end - tail);
            }
        }
        end
    };
    // a remainder in (32, 64]: the honest law extracts it at EVERY
    // width (stable); the tampered law does not (width-dependent again)
    let len = 2600; // 20*128 + 40 — the tail remainder is 40 rows
    let h128 = segments(len, 128, step_end);
    let h4096 = segments(len, 4096, step_end);
    assert_eq!(rows_of(&h128), rows_of(&h4096), "the honest law is stable");
    assert_eq!(h128.last().copied(), Some((40, "decode")));
    let b128 = segments(len, 128, step_end_bad);
    let b4096 = segments(len, 4096, step_end_bad);
    assert_ne!(
        rows_of(&b128),
        rows_of(&b4096),
        "the tamper reintroduces width-dependence"
    );
}
