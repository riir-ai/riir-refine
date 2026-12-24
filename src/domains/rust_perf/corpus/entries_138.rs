//! Batch 470 — the vello `rust_perf` batch (Plan 448; Research 482).
//! THREE rules + THREE faces, `entries_138`, from ONE source:
//!
//! linebender/vello @ `0243e85fae9b258be40b20df120e61a4da5e29f5`
//! (Apache-2.0 OR MIT, crates.io `vello_cpu` 0.5.0, last commit
//! 2026-12-07 — active; T0 shallow re-clone at `.raw/vello470`
//! 2026-12-08, HEAD == pin EXACT, no drift, no re-pin; clone removed
//! at landing — the pin is the quote authority). The CPU rasterizer
//! workspace (`vello_cpu` fine/coarse/dispatch + `vello_common`
//! strip/pixmap/util); the GPU siblings are out of scope — CPU only.
//! The SECOND source of the UI-render/simd-raster family seeded by
//! B469 (`fixed-point-increment-gradient-fill`, `entries_137`,
//! nicoburniske/blit); pool continues (`Slint` `SoftwareRenderer`, `egui`
//! epaint, rxi cached-software-rendering, tiny-skia).
//!
//! R1 `simd-u16-div255-shift-add` (arithmetic — the B BENCHABLE
//! lead): two forms — the ceil `(x + 255) >> 8` = ceil(x/256)
//! (never under floor(x/255), at most +1 over, exact on every
//! multiple of 255, domain < 65280) and the exact
//! `(x + (x >> 8) + 1) >> 8` == x/255. THE T0 DOMAIN CORRECTION
//! (first-hand at the pin): the staged plan pinned the exact form
//! at 0..=65534 with one miss at 65535 — that is the WIDER-LANE
//! reading (values held in u32 lanes); the source's own functions
//! are U16-LANE with `debug_assert!(val < 65280)` because the u16
//! sum WRAPS at 65280 (65280 + 255 + 1 = 65536 → 0, vs the true
//! 256). Both pins verified exhaustively in the fixture (`f470_r1b`
//! u16-lane 0..=65279; `f470_r1c` wide-lane 0..=65534 with exactly
//! one miss at 65535; `f470_r1d` the wrap hazard). The regime is the
//! SIMD u16 lane — the source's own reason, verbatim
//! (`vello_cpu/src/util.rs:29-31`): "Divisions are slower than
//! shifting + adding, and the compiler does not seem to replace
//! divisions by 255 with an equivalent (this was verified by
//! benchmarking; doing / 255 was significantly slower)." +
//! "Integer divisions are usually not available in SIMD, so this
//! provides a good baseline implementation." — the scalar half of
//! reason 1 is the T0 asm probe's finding: the compiler DOES
//! strength-reduce the scalar/loop constant divide
//! (`imull $32897; shrl $23` x86 scalar; NEON `umull.4s` widen ×
//! 32897-ish constant + `ushr #7` + `uzp2` narrow; x86 SIMD
//! `pmulhuw ×32897 + psrlw $7` — the multiply-high form, TWO x86
//! vector ops vs the shift-add's THREE scalar ops per lane group,
//! both assembly-confirmed on aarch64 + `x86_64` at the batch probe
//! `/tmp/vello470-probe/`), so the rule is SCOPED to where the
//! multiply-high form needs the widening ladder (NEON: 3 ops/lane
//! group umull+ushr+uzp2 vs shift-add 3 lane-parallel ops on
//! native u16 lanes) and to lanes where no divide exists.
//! Pre-registered scalar expectation: tie-or-loss (documented
//! ahead of the cell; the scalar reading is not a falsifier).
//!
//! R2 `premultiplied-reciprocal-lut` (arithmetic — B decision
//! content, BENCHABLE): the per-pixel VARIABLE-divisor
//! unpremultiply rgb·255/α (the source's own framing, verbatim
//! `vello_common/src/util.rs:464-467`: "unpremultiplication is
//! difficult to perform efficiently with SIMD because the divisor
//! varies for each pixel ... we precompute the reciprocal 255 /
//! alpha for each possible alpha value such that the computation
//! simply becomes rgb * reciprocal") — a const 256-entry u16
//! reciprocal table (8 fractional bits, build-time round-to-nearest
//! via `round_factor = alpha/2`, `reciprocals()` :476-490) → one mul +
//! `(x + 128) >> 8` per pixel. The MEASURED band (fixture `f470_r2a`,
//! exhaustive over the premultiplied-valid domain rgb ≤ α, α ≥ 1 =
//! 32,895 cells vs the round-to-nearest integer reference):
//! `largest_error` = 1, `off_by_one_count` = 2520 — the band binds,
//! exactness refuted by measurement; 68 of 255 alpha columns are
//! exact (`f470_r2d`). The source's own tolerance contract
//! (`assert_accurate` :523-540): exact at component 0 / α = 255 /
//! component == α → 255, ≤ 1 vs f32 elsewhere — mirrored over the
//! integer reference (`f470_r2b`).
//!
//! R3 `conservative-opacity-flag-skips-lossy-pass` (caching — B−
//! CONDITIONAL, lands as a rule ONLY if the all-in cell nets a win;
//! else demoted to a face in the same landing per the ungoat law):
//! the sticky `may_have_transparency` flag
//! (`vello_common/src/pixmap.rs`) — created TRUE (conservative:
//! `Pixmap::new` :108 `may_have_transparency: true`; the
//! `PixelMetadata` doc :488-491: "If unsure, always set this to
//! true. Setting this to false mistakenly can lead to wrong
//! rendering."), false only on proven-opaque intake
//! (`from_parts` :137-150: the premultiply pass "lets us downgrade
//! a conservative transparency hint to fully opaque", measured
//! "around 5-10%" overhead), flipped TRUE by raw mutation
//! (`data_mut` :90-92 documents the staleness hazard;
//! `set_may_have_transparency` + `recompute_may_have_transparency`
//! :195-201 = the re-proof duty: "scanning all pixels"), and
//! `take_rgba8(Alpha)` (:432-439) skips the WHOLE unpremultiply
//! pass when the flag is false. The novelty is the
//! conservative-default + re-proof-duty-after-raw-access CONTRACT
//! (the widened dedup set `dirty|is_opaque|conservative flag|
//! sticky|may_have` re-ran clean at landing HEAD — the closest
//! owner `first-hit-flag-guards-aux-structure` (`entries_116`) is a
//! transition gate building aux structure, not a sticky
//! conservative state flag gating a whole pass; the certifying-
//! token revalidation skip `entries_49`/B283 skips a CHECK, this
//! skips a LOSSY TRANSFORM pass with a provenance flag).
//!
//! THE FACES (count-neutral, recorded on their OWNERS):
//! F1 `retain-vec-clear-pool` on `bounded-batch-buffer-pool`
//! (`entries_06`) — the per-object scratch-pool pole
//! (`vello_common/src/util.rs:276-333`: `Pool<T>` with
//! `clear_on_submit` + `VecPool<T>` + `RetainVec<T>` resizing
//! retains inner elements — clear-with-reuse where the ELEMENT
//! count is stable across resizes, compose-not-merge).
//! F2 `gradient-lut-lazy-per-object` on
//! `range-table-page-memoization` (`entries_29`) — the per-INSTANCE
//! lazy-LUT pole (`vello_common/src/encode.rs:823-840`: the
//! 256-entry gradient LUT behind `OnceCell::get_or_init` per
//! `EncodedGradient` + the 16-lane `t_vals` batching; small fixed
//! domain per object vs the huge-domain per-page memoization).
//! F3 `work-cost-threshold-task-batching` on
//! `dynamic-work-parallelism-ladder` (`entries_06`) — the
//! batching-GRANULARITY axis (`vello_cpu/src/dispatch/
//! multi_threaded/cost.rs`: `COST_THRESHOLD` 250.0 accumulate-until-
//! estimated-cost batching, the provenance-flagged constants —
//! "There is not much science behind this constant. It was instead
//! determined by doing profiling" — `LAYER_COST` 10.0,
//! `FAST_PATH_SPEEDUP` 5.0; the ladder owns the STRUCTURE decision,
//! this the per-dispatch cost estimate).
//!
//! DROPS (the verdict's, recorded): the lowp/highp dual-kernel
//! split (ambient architecture); `splat_4th` `zip_high` chains
//! (intrinsic-specific); `f32_to_u8` unzip deinterleave
//! (intrinsic-specific, endian-gated); the solid-fill copy-vs-
//! composite fast path + the `!has_cmds && SrcOver` region skip
//! (thin special-casing); `t_vals` chunked lane batching (too
//! local); the lowp compose `(p1 + p2).div_255()` sites (same
//! atom as R1's lead, never a second rule).
//!
//! UPSTREAM STATE (P113 re-check at the pin): all three rules are
//! PRESENT upstream — their landed decisions, decision content,
//! never PR leads.
//!
//! NOTHING INVENTED — every quote read at the clone at the pin.

use crate::domains::rust_perf::PerfRule;

#[cfg(feature = "rust_perf_bench")]
fn simd_div255_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![4_096, 16_384, 65_536, 262_144],
        harness: r#"
// The ÷255 axis on u16 lanes (Plan 448 T3): buggy = the compiler's
// constant-divisor `/255` loop; fixed = the exact shift-add form
// (x + (x >> 8) + 1) >> 8 (three u16-lane ops, no widening).
// REGIME DISCLOSURE (riir-refine issue 281): the batch-470 T0 asm
// probe confirmed the VECTORIZED forms (NEON umull-widen+ushr+uzp2
// narrow; x86 pmulhuw+psrlw) on the BARE SNIPPET — but at the
// generated-harness posture (shared &Input, out-of-line) BOTH arms
// compiled SCALAR: the opaque &Input defeats the no-alias proof, the
// bounds checks re-load per iteration, and the vectorizer declines.
// The harness arms now carry #[inline(always)] so the timing loop
// inlines them and the cell measures the SIMD lane regime this rule
// claims (both arms re-probed vectorized in the inlined posture at
// rustc 1.99.0, aarch64 + x86_64). Inputs stay in the pinned domain
// (< 65280) so both arms answer identical bytes. THE PRE-REGISTERED
// FALSIFIER: the fixed arm must win or tie EVERY size; any loss = the
// rule dies (issue 281 pre-registers the x86 tie-or-loss arm as the
// record's own anti-regime line, never a post-hoc label). The scalar
// cells run separately (the batch470 scalar-expectation cell); this
// spec is the SIMD lane axis. Alloc-free by construction (the buffers
// live in Input, both arms write in place).
pub struct Input {
    src: Vec<u16>,
    out: std::cell::RefCell<Vec<u16>>, // the B469 lesson: write in place through RefCell (Input is shared &Input), allocs stay 0→0
}

pub fn make_input(n: usize) -> Input {
    // Deterministic LCG in the pinned domain (< 65280): exercises
    // the whole band incl. multiples of 255, keeps both arms
    // comparable byte-for-byte.
    let mut state: u64 = 0x9E3779B97F4A7C15;
    let mut src = Vec::with_capacity(n);
    for _ in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        src.push(((state >> 33) % 65280) as u16);
    }
    Input { src, out: std::cell::RefCell::new(vec![0u16; n]) }
}

// #[inline(always)] + the Research-054 black_box(input) guard: the
// inlined context is what makes the out-store aliasing provable and
// the loop vectorizable. ⛔ ISSUE 281 D2b DEVIATION, evidence recorded:
// the black_box(input) guard itself was MEASURED defeating the
// vectorization (a black_box on a reference is a memory clobber — it
// kills the no-alias proof the vectorizer needs; with the guard the
// inlined driver compiled back to scalar), so the guard is NOT used;
// absent-work stays blocked by the per-call black_box(&out[0]) barrier
// below (every call observable, the timing loop cannot collapse).
#[inline(always)]
pub fn run_buggy(input: &Input) {
    let src = &input.src;
    let out = &mut input.out.borrow_mut();
    for i in 0..src.len() {
        out[i] = src[i] / 255; // const divisor: vectorized widen ladder in the inlined posture
    }
    std::hint::black_box(&out[0]);
}

#[inline(always)]
pub fn run_fixed(input: &Input) {
    let src = &input.src;
    let out = &mut input.out.borrow_mut();
    for i in 0..src.len() {
        let x = src[i];
        out[i] = (x + (x >> 8) + 1) >> 8; // the exact shift-add, u16 lanes
    }
    std::hint::black_box(&out[0]);
}
"#
        .to_string(),
    }
}

#[cfg(feature = "rust_perf_bench")]
fn reciprocal_lut_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![4_096, 16_384, 65_536, 262_144],
        harness: r#"
// The variable-divisor unpremultiply axis (Plan 448 T3): buggy =
// per-pixel runtime division rgb * 255 / alpha (a REAL hardware
// divide — the divisor varies per pixel, no magic applies);
// fixed = the 256-entry reciprocal LUT (built ONCE at input
// construction, the source's own build-time shape) → one u16 mul +
// (x + 128) >> 8 per channel. Premultiplied-valid inputs only
// (rgb <= alpha), the fixture pins the band (largest_error 1,
// 2520/32895 off-by-one). THE FALSIFIER: the fixed arm must win or
// tie EVERY size — a variable-divisor loop is the one place the
// hardware divide cannot be strength-reduced away, so the LUT must
// win; any loss = the rule dies. Alloc-free in the timed arms
// (buffers + LUT live in Input; the LUT is a const-shaped [u16;
// 256] built once in make_input).
pub struct Input {
    src: Vec<u8>,      // RGBA8 premultiplied
    out: std::cell::RefCell<Vec<u8>>, // write in place (Input is shared &Input; the B469 lesson)
    recip: [u16; 256], // built once — the rule's own table shape
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0x243F6A8885A308D3;
    let mut src = Vec::with_capacity(n * 4);
    for _ in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let alpha = ((state >> 33) % 255) as u8 + 1; // alpha 1..=255
        let rgb = ((state >> 40) % u64::from(alpha)) as u8; // rgb <= alpha
        let r = rgb;
        let g = ((state >> 48) % u64::from(alpha)) as u8;
        let b = ((state >> 56) % u64::from(alpha)) as u8;
        src.extend_from_slice(&[r, g, b, alpha]);
    }
    // The reciprocal table, the source's construction: 8 fractional
    // bits, build-time round-to-nearest via round_factor = alpha/2.
    let mut recip = [0u16; 256];
    for a in 1..=255_u32 {
        let round_factor = a / 2;
        recip[a as usize] = ((255 * 256 + round_factor) / a) as u16;
    }
    Input { src, out: std::cell::RefCell::new(vec![0u8; n * 4]), recip }
}

pub fn run_buggy(input: &Input) {
    // The naive variable-divisor unpremultiply: a real hardware
    // divide per channel per pixel.
    let out = &mut *input.out.borrow_mut();
    for (px, o) in input.src.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let a = u32::from(px[3]);
        if a == 0 {
            o[0] = 0; o[1] = 0; o[2] = 0; o[3] = 0;
        } else {
            o[0] = (u32::from(px[0]) * 255 / a) as u8;
            o[1] = (u32::from(px[1]) * 255 / a) as u8;
            o[2] = (u32::from(px[2]) * 255 / a) as u8;
            o[3] = px[3];
        }
    }
    std::hint::black_box(out[0]); // the out guard is still alive here — read the slice, no second borrow
}

pub fn run_fixed(input: &Input) {
    // The reciprocal-LUT form: one mul + one shift per channel.
    let recip = &input.recip;
    let out = &mut *input.out.borrow_mut();
    for (px, o) in input.src.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let a = px[3] as usize;
        if a == 0 {
            o[0] = 0; o[1] = 0; o[2] = 0; o[3] = 0;
        } else {
            let ra = recip[a];
            o[0] = ((u16::from(px[0]).wrapping_mul(ra) + 128) >> 8) as u8;
            o[1] = ((u16::from(px[1]).wrapping_mul(ra) + 128) >> 8) as u8;
            o[2] = ((u16::from(px[2]).wrapping_mul(ra) + 128) >> 8) as u8;
            o[3] = px[3];
        }
    }
    std::hint::black_box(out[0]); // the out guard is still alive here — read the slice, no second borrow
}
"#
        .to_string(),
    }
}

#[cfg(feature = "rust_perf_bench")]
fn opacity_flag_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![4_096, 16_384, 65_536, 262_144],
        harness: r#"
// The all-in opacity-flag axis (Plan 448 T4, the CONDITIONAL rule's
// own cell): buggy = NO flag — every take runs the unpremultiply
// pass (per-pixel mul+shift ×3 channels) over the whole image;
// fixed = the sticky conservative flag — proven-opaque takes SKIP
// the pass (copy only) but the workload includes the FLAG
// MAINTENANCE: every 8th frame performs a raw mutation (the flag
// flips true) followed by the recompute duty (the O(image) alpha
// scan that re-proves opacity) — the absent-work trap's antidote
// (a skip-only cell is the pre-registered falsifier). The falsifier:
// the flagged arm must win or tie EVERY size on the ALL-IN workload;
// a loss (or a tie) = demote to a face, never a rule.
pub struct Input {
    src: Vec<u8>, // RGBA8, all alpha == 255 (the proven-opaque workload)
    out: std::cell::RefCell<Vec<u8>>, // write in place (Input is shared &Input; the B469 lesson)
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0x45278D3F00891C6D;
    let mut src = Vec::with_capacity(n * 4);
    for i in 0..n {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r = ((state >> 33) % 255) as u8;
        let g = ((state >> 40) % 255) as u8;
        let b = ((state >> 48) % 255) as u8;
        let _ = i;
        // All-opaque premultiplied pixels (rgb <= alpha == 255 holds).
        src.extend_from_slice(&[r, g, b, 255]);
    }
    Input { src, out: std::cell::RefCell::new(vec![0u8; n * 4]) }
}

fn unpremultiply_pass(src: &[u8], out: &mut [u8]) {
    // The pass the flag gates: per-pixel reciprocal unpremultiply
    // (the R2 math; alpha == 255 pixels are exact identities but the
    // pass still touches every channel — that IS the cost).
    let mut recip = [0u16; 256];
    for a in 1..=255_u32 {
        let round_factor = a / 2;
        recip[a as usize] = ((255 * 256 + round_factor) / a) as u16;
    }
    for (px, o) in src.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let a = px[3] as usize;
        let ra = recip[a];
        o[0] = ((u16::from(px[0]).wrapping_mul(ra) + 128) >> 8) as u8;
        o[1] = ((u16::from(px[1]).wrapping_mul(ra) + 128) >> 8) as u8;
        o[2] = ((u16::from(px[2]).wrapping_mul(ra) + 128) >> 8) as u8;
        o[3] = px[3];
    }
}

pub fn run_buggy(input: &Input) {
    // No flag: EVERY take pays the full pass (8 takes per input call,
    // the skip window's denominator). The pass is IDEMPOTENT (alpha
    // == 255 pixels are exact identities — the fixture's f470_r3a
    // pins the bit-identity), so running it 8 times in place is the
    // honest all-in shape (no per-call clone diluting the axis — the
    // B469 lesson).
    let out = &mut *input.out.borrow_mut();
    for _ in 0..8 {
        unpremultiply_pass(&input.src, out);
    }
    std::hint::black_box(out[0]); // the out guard is still alive here — read the slice, no second borrow
}

pub fn run_fixed(input: &Input) {
    // The flagged all-in: proven-opaque takes skip; every 8th frame
    // a raw mutation flips the flag true and the recompute duty
    // re-proves opacity (the O(image) scan) — maintenance INCLUDED.
    let mut flag_proven_opaque = true;
    let out = &mut *input.out.borrow_mut();
    for frame in 0..8 {
        if frame % 8 == 4 {
            // The raw mutation (data_mut hazard): flip conservative.
            flag_proven_opaque = false;
            // The recompute duty: the O(image) alpha scan.
            flag_proven_opaque = !input.src.iter().skip(3).step_by(4).any(|&a| a != 255);
        }
        if flag_proven_opaque {
            // The SKIP: straight copy (a proven-opaque unpremultiply
            // is the identity — the fixture's f470_r3a pins the
            // bit-identity, so the copy is the honest skip).
            out.copy_from_slice(&input.src);
        } else {
            unpremultiply_pass(&input.src, out);
        }
    }
    std::hint::black_box(out[0]); // the out guard is still alive here — read the slice, no second borrow
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b470_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the ÷255 shift-add pair on u16 lanes. ────────────────
        PerfRule {
            rule_id: "simd-u16-div255-shift-add".to_string(),
            name: "an integer divide by the FIXED constant 255 on SIMD u16 lanes → the shift-add pair: approximate `(x + 255) >> 8` = ceil(x/256) — never under floor(x/255), at most +1 over, EXACT on every multiple of 255, domain x < 65280 (the u16-lane wrap boundary) — or exact `(x + (x >> 8) + 1) >> 8` == x/255 on the same domain; never a hardware divide and never the scalar multiply-high ladder inside a u16 SIMD loop — there is no integer divide in SIMD and the portable multiply-high form spends a widen→32-bit-multiply→narrow ladder per lane group where the shift-add is 2–3 native u16-lane ops".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE DEFECT (SIMD lane context): a u16-lane divide by the fixed
// 255 — as a hardware divide it does not exist in SIMD; expressed
// portably it lowers to the multiply-high ladder (per lane group on
// NEON: umull widen ×2 + uzp2 narrow + ushr — 3+ ops with lane-width
// changes; the batch's asm probe confirms the compiler emits it).
#![allow(dead_code)]

fn div_by_255_simd_ladder(src: &[u16], out: &mut [u16]) {
    for i in 0..src.len() {
        out[i] = src[i] / 255; // const divisor: strength-reduced to the widen-multiply-high ladder
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: the shift-add pair on native u16 lanes — no widening.
// Approximate (the fast default): (x + 255) >> 8 == ceil(x/256),
// never under floor(x/255), at most +1 over, exact on multiples of
// 255. Exact: (x + (x >> 8) + 1) >> 8 == x/255. DOMAIN (pinned):
// x < 65280 — at x >= 65280 the u16 sum WRAPS (65280 + 255 + 1 =
// 65536 → 0); the u32-lane reading extends exactness to 0..=65534
// with one miss at 65535 (256 vs 257). Products of two u8 values
// (≤ 65025) are inside the domain by construction.
#![allow(dead_code)]

/// Ceil form: ceil(x/256), never under, ≤+1 over, exact on
/// multiples of 255. Domain x < 65280 (u16 lanes).
#[inline]
fn div_255_ceil(x: u16) -> u16 {
    (x + 255) >> 8
}

/// Exact form: == x/255 on 0..=65279 (u16 lanes).
#[inline]
fn div_255_exact(x: u16) -> u16 {
    (x + (x >> 8) + 1) >> 8
}

fn div_by_255_shift_add(src: &[u16], out: &mut [u16]) {
    for i in 0..src.len() {
        out[i] = div_255_exact(src[i]); // 3 native u16-lane ops, no widening
    }
}"#
            .to_string(),
            context_notes: Some("GRADE: BENCHABLE — the QUIET-BOX FALSIFIER HELD (amo quiet window, job 2b6fd1ba exit 0, 22:15Z): cell A vs the compiler's const-div vectorized baseline → faster=1 slower=0 tie=3 (1.48x at n=4096, ties at 16K/64K/256K), cell B vs the entries_03 runtime-magic baseline → faster=1 slower=0 tie=3 (1.90x at n=4096 + ties), cell C the scalar expectation held (tie-or-loss, never a win) — ZERO losses at every size vs BOTH baselines; the win shape is small-n (the widen-ladder setup amortizes over short loops) + stream-size ties (bandwidth-bound), the band recorded honestly. The earlier m3 CONTENDED read (load 5-15/16, 8+ repeats: TIE-dominant, no steady loss AND no win) stands as the LOAD-SENSITIVITY disclosure — the win is a quiet-window shape; NO all-size speedup is claimed. The rule's value is the two-form exactness contract + the lanes where NO multiply-high exists (the widen-ladder cost on NEON-class pipelines) + the asm-probe vectorization evidence both directions. CLASSIFICATION UPDATE (i281 frozen-read arc, landed 2026-12-13, b6c001b7 + the 4090 leg): the rule is ARCH-CONDITIONAL at the harness posture - aarch64 (amo read-of-record x2 + bmo confirmation, all ParetoDominant/tie): cell A ties 1.00 x4 vs const-div, cell B ParetoDominant 4/0/0 vs the runtime-magic baseline (2.39-2.48x at every size, allocs 0->0 - the pre-registered n=4096 Faster arm missed on BOTH aarch64 boxes (tie), the large-n Tie expectation missed too (every spec size is L2-resident on M5 Ultra)); x86 (4090 leg, cmd one-liner after the booking-law arc): cell A Slower 4/4 (0.71-0.79) vs const-div = the PRE-REGISTERED anti-regime arm CONFIRMED (pmulhuw is native multiply-high; the recorded tie-or-loss shape, never a rule-kill - the arch-conditional assert carried the classification), cell B ParetoDominant 4/0/0 (4.08-4.27x - the x86 pmuludq magic ladder is even costlier than NEON's). The out-of-line SCALAR harness regime that voided cell B (issues 280->281) is fixed at the harness: both arms #[inline(always)], no black_box(input) guard (it DEFEATS the vectorization - memory clobber kills the no-alias proof). Rig-run booking law (the legs that died at boot): the runner body is the COMMAND; bmo sh takes # title lines; the 4090 cmd.exe takes NO comment (one line, && + set, marker tail echo). Full record: the HISTORY.md 2026-12-13 Issue-281 close row (the issue file removed per the noise-reduction rule; git history is the durable record). (The falsifier framing below is the pre-registration record; the quiet-box verdict satisfies its win-or-tie bar.) SOURCE: linebender/vello @ 0243e85fae9b258be40b20df120e61a4da5e29f5 (Apache-2.0 OR MIT; T0 shallow re-clone .raw/vello470 2026-12-08, HEAD == pin EXACT, no drift). THE SOURCE'S OWN REASON (vello_cpu/src/util.rs:25-31, verbatim): 'Divisions are slower than shifting + adding, and the compiler does not seem to replace divisions by 255 with an equivalent (this was verified by benchmarking; doing / 255 was significantly slower).' + 'Integer divisions are usually not available in SIMD, so this provides a good baseline implementation.' THE T0 ASM PROBE (the reviewer-note bar — the baseline cell must be the compiler's REAL vectorized output, assembly-confirmed, a scalar-fallback cell rejected as absent-work): aarch64-apple-darwin 1.99.0 -O: the const-div loop VECTORIZES to NEON 'umull.4s'/'umull2.4s' widen × (movi.8h #129 negated = 32897) + 'ushr.8h #7' + 'uzp2.8h' narrow — the widen-multiply-high-narrow ladder, 4 instructions per two-lane group with lane-width changes; x86_64 (cross, linux-gnu): 'pmulhuw' × 32897 + 'psrlw $7' — the native-16-bit multiply-high, 2 ops; the SCALAR reference lowers to 'imull $32897; shrl $23'. The shift-add loop vectorizes to pure native-lane ops on both (NEON add.8h/ushr.8h + mvn/sub for the +1; x86 psrlw/paddw). So the regime line is precise: the shift-add wins where the widen ladder costs (NEON) and ties where pmulhuw is native (x86 SSE) — and it wins where NO SIMD divide path exists at all (widened integer types, other ISAs). THE DOMAIN PINS (fixture-verified exhaustive): u16 lanes — ceil band 0..=65279 (never under, ≤+1 over, exact on multiples of 255: f470_r1a) and exact 0..=65279 (f470_r1b); the wrap hazard at 65280 → 0 (f470_r1d, the reason the source carries debug_assert!(val < 65280), vello_cpu/src/util.rs:36-39 + :52-55); u32 lanes holding u16-range values — exact 0..=65534, exactly ONE miss at 65535 (256 vs 257: f470_r1c — the staged plan's pin, now attached to its lane width). THE CONTAINMENT (the regime's safety): normalized_mul_u8's products of two u8 values ≤ 65025 < 65280 (f470_r1e) — the whole premultiply family sits inside the domain by construction (vello_common/src/util.rs:135-138: '(a * b).div_255()' after widen). THE TWO-FORM CONTRACT is the source's own (vello_common/src/util.rs:50-62 Div255Ext div_255/div_255_exact docs: 'Divide by 255, rounding up by at most 1 compared to an integer division.' / 'Divide by 255 with the same result as an integer division, for values below 65280.'; the scalar twins vello_cpu/src/util.rs:24-57 carry the four properties + the issue-904 pointer for WHY approximate is the default: 'slightly different rounding behavior to a normal division by 255, but is much faster ... and therefore preferable for the high-performance pipeline'). THE EXACTNESS LAW for consumers: the approximate form's error is ONE-DIRECTIONAL (+1 over, never under) and every multiple of 255 is exact — a tolerant consumer (blending, alpha) reads the direction and the multiples identity; an exact consumer (wire round-trips) takes div_255_exact and pays the third op. REGIME: SIMD u16-lane pipelines dividing by 255 (premultiply/unpremultiply, blending, image resampling in byte-graphics); ALSO the scalar-lane pair where the consumer wants the no-magic-form exactness contract. ANTI-REGIMES: scalar loops where the compiler's multiply-high is already 1 mul + 1 shift (the documented tie-or-loss cell — the ladder needs no replacement); divisors other than 255 (entries_03 division-by-invariant-multiplication owns the general runtime-invariant divisor); float lanes (f32 division is one instruction — the hardware-op rule); x > 65279 on u16 lanes (the wrap hazard — widen first or assert). DEDUP (re-run at landing HEAD, 4 vocabularies: 'div_255|val + 255|approximate division|>> 8.*255' → ZERO rust_perf owners — the only hit corpus-wide is THIS batch's own files; entries_03 owns the RUNTIME-divisor magic construction (compose-cited, never merged — its construction computes a magic ONCE for any d, this is the FIXED-divisor no-construction special case with the two-form exactness contract); 'reciprocal' → entries_88's prose only (a different axis — reference-parity); 'may_have_transparency|conservative flag|sticky' → ZERO rust_perf owners (R3's own dedup); 'ceil(x/256)' → zero). UPSTREAM: PRESENT at the pin — vello's landed decision (P113 re-check: the div_255 functions ARE the codebase's working utils, cited by compose.rs/blend.rs/image.rs/lowp/mod.rs), decision content, never a PR lead. T0b PINNING TESTS (the source's own, re-authored in the fixture): vello_cpu/src/util.rs:59-95 div_255_properties (never-under, ≤1, multiples-of-255 exact) + div_255_exact_matches_integer_division — both mirrored exhaustively (f470_r1a/r1b). Fixture: b470_perf_fixtures.rs f470_r1a-r1e. Plan 448 / Research 482. Batch 470. FACE (Batch 471, Plan 449 / Research 483, count-neutral — the positive-instance evidence line): slint-ui/slint @ 5be8ace9d internal/renderers/software/simd.rs:39-43 (triple-licensed — transcription-only) is this rule's exact form at a second source, verbatim: '/// `t / 255`, rounded down, for `t` up to 255 * 255.' + '(t + (t >> 8) + 1) >> 8' — the domain note 255*255 = 65025 < 65280 is consistent with the u16-lane wrap boundary this rule owns (products of two u8 values sit inside the domain by construction); kill-as-rule, face-as-evidence — the file IS the rule. AND THE CONTRACT EXTENSION this batch adds: the SAME source's lane-packed consumer of that div255 (`scale_add_words`, simd.rs:63-79) carries a cross-lane carry corner the uniform exhaustive test cannot see (the lane i+1 garbage high byte 255 x the lane i div+add wrap class — measured ~1.1% of random mixed-byte tuples; the one-mask fix `& LOW` after the `>> 8` restores exactness) — landed as `swar-byte-scale-lane-mask` (entries_139, the scalar/no-SIMD-tier sibling of THIS rule with the carry-free contract); a u16-SIMD lane consumer needs no mask (SIMD lanes carry independently), but any WORD-PACKED scalar consumer of the div255 identity takes the masked form. Plan 449 / Research 483. Batch 471. FACE (Batch 475, Plan 454 / Research 489 — the two-form split + the NEON-refusal ANTI-RULE, count-neutral): RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause, now linebender; T0 tip == pin VERIFIED 2026-12-09) carries BOTH div255 forms at one source with the EXACT/approximate split by consumer: color.rs:432-436 `premultiply_u8` — the EXACT form `let prod = u32::from(c) * u32::from(a) + 128; ((prod + (prod >> 8)) >> 8) as u8` (the third op — this rule's `div_255_exact` contract shape) vs pipeline/lowp.rs:849-855 `div255(v: u16x16)` — the APPROXIMATE pipeline form `(v + u16x16::splat(255)) >> u16x16::splat(8)` with the comment verbatim: 'Skia uses `vrshrq_n_u16(vrsraq_n_u16(v, v, 8), 8)` here when NEON is available, but it doesn't affect performance much and breaks reproducible result. Ignore it. // NOTE: the compiler does not replace the division with a shift.' — TWO records in one: (1) the NEON ROUNDING REFUSAL is the Issue-940 determinism law's source-side instance (reproducible-result beats a rounding-up refine the consumer cannot afford — the ANTI-RULE note: do not port the vrshr refine into a determinism-bound pipeline); (2) ':852 the compiler does not replace the division with a shift' is the reason THIS rule must be SOURCE-LEVEL (the rulewright's hand-written form is the deliverable, never a hope that LLVM sees it). Plan 454 / Research 489. Batch 475. FACE (Batch 477, Plan 456 / Research 490 — the blend-alpha-shift-256-bias pole, count-neutral): rxi/lite @ 38bd9b3 renderer.c:250-266 `blend_pixel` computes `((src·a) + (dst·(255−a))) >> 8` — the sum is weighted by a + (255−a) = 255, so the `>> 8` divides by 256: a systematic ×255/256 under-division, up to 1 LSB of darkening bias at full coverage; `blend_pixel2`'s `(src·color·a) >> 16` + `(dst·ia) >> 8` same class (the >>16 divides a 255-weighted product by 256², never 255²). Identical at the lite-xl fork renderer.c:753-758 (their renderer rewrite kept the blend untouched). THE CONTRAST IS THE FACE TEXT: tiny-skia's lowp REFUSED the shift-class rounding refine for exactness (the B475 face above), while lite CHOSE the shift as an accepted approximation — the two poles of one family, and the choice is load-bearing on the consumer (a text editor's per-frame blend tolerates ≤1 LSB; a reproducibility-bound pipeline does not). Plan 456 / Research 490. Batch 477. FACE (Batch 495, Plan 450 / Research 484 — the scalar +128-rounding sibling, count-neutral): egui @ `9ef547976` (MIT OR Apache-2.0, quotes byte-verified at the clone 2026-12-12) carries the SCALAR pole of this family at ecolor/src/lib.rs:140-147 `mul_frac_round`: `let p = (val as u16) * (frac as u16) + 128; ((p + (p >> 8)) >> 8) as u8` — the same shift-add divide with the +128 half-up bias baked before the shift (vs the SIMD lane's +255 one-side ceiling), with the code's own alternative spelling split out in comments ('+ 127 to round or remove to truncate') and pinned by their own `mul_frac_round_vs_old` test vs the f32 reference; the consumer arms at color32.rs:289-299 `gamma_multiply_u8` take the `(v·f + 127) / 255` spelling and :140-157 `from_rgba_unmultiplied` gates the 0/255 common cases before the mul_frac_round path — the family's third form inventory (lane ceil / exact / scalar half-up) now spans three sources (vello, tiny-skia, egui), all recorded faces on this rule. Plan 450 / Research 484. Batch 495.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(simd_div255_bench_spec()),
        },
        // ── R2 — the premultiplied reciprocal LUT. ────────────────────
        PerfRule {
            rule_id: "premultiplied-reciprocal-lut".to_string(),
            name: "a per-element normalization over a VARIABLE divisor with a small bounded domain (per-pixel unpremultiply rgb·255/α, α ∈ 1..=255) → a const 256-entry reciprocal table (8 fractional bits, build-time round-to-nearest: table[a] = (255·256 + a/2)/a) turning each divide into one mul + one rounding shift `(x + 128) >> 8` — never a hardware divide per pixel (the divisor varies per pixel, so no single magic multiplier applies) and never a float divide on the hot pixel loop".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE DEFECT: per-pixel unpremultiply through the runtime
// variable divisor — rgb * 255 / alpha is a REAL hardware divide
// per channel per pixel (the divisor varies, so the
// divide-by-invariant-multiplication trick cannot hoist one magic).
#![allow(dead_code)]

fn unpremultiply_naive(src: &[u8], out: &mut [u8]) {
    for (px, o) in src.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let a = u32::from(px[3]);
        if a == 0 {
            o[..4].fill(0);
        } else {
            o[0] = (u32::from(px[0]) * 255 / a) as u8;
            o[1] = (u32::from(px[1]) * 255 / a) as u8;
            o[2] = (u32::from(px[2]) * 255 / a) as u8;
            o[3] = px[3];
        }
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: the 256-entry reciprocal table (8 fractional bits,
// build-time round-to-nearest via round_factor = alpha/2), built
// once at startup (const-evaluable); the hot loop is one u16 mul +
// one rounding shift per channel. Band (fixture-measured over the
// premultiplied-valid domain rgb <= alpha): largest error 1,
// 2520 of 32895 cells off-by-one — round-to-nearest, never floor;
// exact at component 0, alpha 255, and component == alpha -> 255.
#![allow(dead_code)]

/// The reciprocal table: values[alpha] = round(255 * 256 / alpha)
/// as u16 (fits: max 65280 at alpha 1). Alpha 0 stays 0 (unused:
/// premultiplied alpha-0 pixels are all-zero).
const fn reciprocals() -> [u16; 256] {
    let mut values = [0u16; 256];
    let mut alpha = 1u32;
    while alpha < 256 {
        let round_factor = alpha / 2;
        values[alpha as usize] = ((255 * 256 + round_factor) / alpha) as u16;
        alpha += 1;
    }
    values
}

fn unpremultiply_lut(src: &[u8], out: &mut [u8]) {
    const RECIP: [u16; 256] = reciprocals();
    for (px, o) in src.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let a = px[3] as usize;
        if a == 0 {
            o[..4].fill(0);
        } else {
            let ra = RECIP[a];
            o[0] = ((u16::from(px[0]).wrapping_mul(ra) + 128) >> 8) as u8;
            o[1] = ((u16::from(px[1]).wrapping_mul(ra) + 128) >> 8) as u8;
            o[2] = ((u16::from(px[2]).wrapping_mul(ra) + 128) >> 8) as u8;
            o[3] = px[3];
        }
    }
}"#
            .to_string(),
            context_notes: Some("GRADE: BENCHABLE — QUIET-BOX CELLS (amo, v16 job 42f48656): ParetoDominant faster=4 slower=0 tie=0 — 2.32x/2.41x/2.41x/2.39x at n=4096/16384/65536/262144, allocs 0→0 at EVERY size (the m3 contended read ~2.0-2.1x confirmed on the quiet box). THE FALSIFIER held: the fixed arm won EVERY size — the variable divisor is the one shape where the hardware divide cannot be strength-reduced away, so a loss = the rule dies. SOURCE: linebender/vello @ 0243e85fae9b258be40b20df120e61a4da5e29f5 (Apache-2.0 OR MIT; T0 shallow re-clone .raw/vello470 2026-12-08, HEAD == pin EXACT, no drift). THE SOURCE'S OWN FRAMING (vello_common/src/util.rs:464-470, verbatim): 'Unlike premultiplication, unpremultiplication is difficult to perform efficiently with SIMD because the divisor varies for each pixel. Premultiplication computes rgb * alpha / 255, while unpremultiplication computes rgb * 255 / alpha. Therefore, what we do instead is that we precompute the reciprocal 255 / alpha for each possible alpha value such that the computation simply becomes rgb * reciprocal. We do this using fixed-point arithmetic with 8 fractional digits, hence why we need to multiply and divide by 256.' THE TABLE (reciprocals() :476-490, verbatim): 'let round_factor = alpha / 2; values[alpha] = ((255 * 256 + round_factor) / alpha) as u16;' — build-time round-to-nearest (the round_factor IS the a/2 half-up bias), const fn, the comment 'all generated reciprocals fit into a u16' (max 65280 at alpha 1); the consumer '(component * reciprocal).div_256()' with div_256 '(self + 128) >> 8' :452-461 — round-to-nearest-half-up, never floor ('Values must not exceed u16::MAX - 128'). THE MEASURED BAND (the pre-registered TWO numbers, fixture f470_r2a exhaustive over rgb ≤ α, α ≥ 1 = 32,895 cells vs the round-to-nearest integer reference (rgb·255·2 + α)/(α·2)): largest_error = 1, off_by_one_count = 2520 — the band BINDS (exactness refuted by measurement, never claimed); 68 of 255 alpha columns fully exact (f470_r2d, the shape is empirical — exact where the reciprocal lands clean, NOT concentrated at alpha 1 which is exact by construction but its neighbors are not); the source's own tolerance contract (assert_accurate :523-540: exact at component 0 / α = 255 / component == α → 255, ≤1 vs f32 elsewhere) mirrored over the integer reference in f470_r2b; the div-256 tail's rounding verified exactly (f470_r2c). THE SIMD SHAPE (the source's own use, unpremultiply_rgba8_impl pixmap.rs:583-609): per 64-byte chunk the SIMPLICITY is the point — load 16 alphas, gather 16 reciprocals (u16x16::from_fn over the table), then the SAME mul+shift per channel lane; the variable divisor became per-LANE data, not per-lane division. REGIME: per-element normalization where the divisor (a) varies per element and (b) has a small bounded domain (≤ a few hundred values): unpremultiply, per-lane normalization by quantized weights, palette-based scaling. ANTI-REGIMES: a CONSTANT divisor (entries_03's magic / R1's shift-add — no table needed); a large or unbounded divisor domain (the table IS the domain — 2^(8+frac bits) entries or bust); exactness-required consumers (the band is ±1 — a lossless round-trip needs the exact divide or a wider fractional field); one-shot computations (the table build amortizes only over a loop). DISTINCT-FROM: precompute-table (entries_01) owns const LUTs over the whole KEY domain for lookup — THIS is division-elimination over a variable divisor's domain (the same LUT word, a different mechanism — the table indexes the INVERSE operation); entries_03 division-by-invariant-multiplication owns the runtime-invariant divisor (ONE divisor hoisted — this is per-ELEMENT divisors, the shape its magic cannot reach); R1 owns the fixed-255 SIMD lane (the premultiply direction's half). DEDUP (re-run at landing HEAD, 4 vocabularies: 'reciprocal|unpremultiply|255 / alpha|per-value divisor' → zero rust_perf owners; 'reciprocal' hits entries_88's prose only; 'div_256|>> 8.*128' → zero; 'normalization.*table|inverse table' → zero). UPSTREAM: PRESENT at the pin (the table + the scalar/simd consumers ARE the working unpremultiply path), decision content, never a PR lead. T0b PINNING TESTS: the source's own scalar_exhaustive + simd_exhaustive (util.rs:519-568) — re-authored over the integer reference (deterministic, no f32 in the oracle). Fixture: b470_perf_fixtures.rs f470_r2a-r2d. Plan 448 / Research 482. Batch 470. FACE (Batch 471, Plan 449 / Research 483, count-neutral — the fixed-point pole, the LUT-ALTERNATIVE arm): slint-ui/slint @ 5be8ace9d internal/renderers/software/scene.rs:861-867 (triple-licensed — transcription-only) `PremultipliedGradientStop::factor`, verbatim body: 'let offset = (position - self.position).0 as u32; let half = 1 << (GradientPosition::SHIFT - 1); Fixed((offset * self.step.0 + half) >> GradientPosition::SHIFT)' — the gradient factor computed as Q16 position x STORED per-stop step + half-rounded shift, one mul + one shift per query, NO table: when the per-position divisor has a STABLE per-segment form, the precomputed step the segment already carries replaces the reciprocal table this rule builds (the LUT is for a per-ELEMENT divisor domain; the stored-step form is for a per-SEGMENT linear one). Compose-not-merge both directions — the owner keeps the variable-divisor table, this records the pole where the divisor is segment-constant. Plan 449 / Research 483. Batch 471. FACE (Batch 475, Plan 454 / Research 489 — the per-blit factor/bias rebuild, count-neutral): RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause, now linebender; T0 tip == pin VERIFIED 2026-12-09) carries the same per-object rebuild shape at the gradient-pipeline tier — shaders/gradient.rs:168-179 `to_pipeline` (push_stages' ctx build): 'ctx.factors.reserve((self.stops.len() + 1).max(16)); ctx.biases.reserve((self.stops.len() + 1).max(16)); ctx.t_values.reserve(self.stops.len() + 1);' — the gradient factor/bias tables are reserved + filled PER PIPELINE BUILD (per fill/push_stages), never cached across fills of the same gradient — the per-blit rebuild cost the entries_29 gradient-lut face names at its tier (tiny-skia's own comment 'In our case, there is no performance difference.' is the source's scoped judgment for ITS build cadence, quoted, never generalized). Plan 454 / Research 489. Batch 475.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(reciprocal_lut_bench_spec()),
        },
        // ── R3 — the conservative opacity flag (CONDITIONAL). ─────────
        PerfRule {
            rule_id: "conservative-opacity-flag-skips-lossy-pass".to_string(),
            name: "a whole-image LOSSY pass that is a no-op on the common all-opaque workload → a sticky conservative state flag: created TRUE (unsure), downgraded to false ONLY by a full-scan proof at intake, flipped back to TRUE by any raw mutation of the guarded bytes, re-provable by an O(image) recompute duty, and gating the ENTIRE pass at the consume site (skip = the provably-identity transform) — never an unconditional pass over proven-constant data, and never an OPTIMISTIC flag (the default must be the safe one: a false negative runs the pass, a false positive skips a needed transform and corrupts output)".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: the take path runs the unpremultiply pass over the
// whole image EVERY time, though the overwhelmingly common UI
// workload is fully opaque (where the pass is a per-pixel identity
// the machine still pays for) — and there is no way to remember
// what intake already proved.
#![allow(dead_code)]

struct Layer {
    pixels: Vec<u8>, // RGBA8 premultiplied
}

impl Layer {
    fn take_rgba8(&mut self) -> Vec<u8> {
        // The pass, unconditionally: 3 muls + shifts per pixel even
        // when every alpha is 255 (the identity).
        for px in self.pixels.chunks_exact_mut(4) {
            let a = u32::from(px[3]);
            if a != 0 {
                px[0] = (u32::from(px[0]) * 255 / a) as u8;
                px[1] = (u32::from(px[1]) * 255 / a) as u8;
                px[2] = (u32::from(px[2]) * 255 / a) as u8;
            }
        }
        std::mem::take(&mut self.pixels)
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: the sticky conservative flag. Created TRUE (unsure);
// intake's full scan may downgrade it to false (proven opaque);
// ANY raw mutation of the pixels flips it back to true (the
// proof is void); a recompute duty re-proves by scanning alphas;
// the consume site gates the WHOLE pass on it. False negative =
// one wasted pass; false positive = CORRUPT output — so the
// default and every fallback is the safe side.
#![allow(dead_code)]

struct Layer {
    pixels: Vec<u8>,       // RGBA8 premultiplied
    may_have_transparency: bool, // sticky, conservative-true
}

impl Layer {
    fn from_pixels(pixels: Vec<u8>) -> Self {
        // Intake scan: the ONE full pass that may downgrade the hint.
        let may = pixels.chunks_exact(4).any(|px| px[3] != 255);
        Self { pixels, may_have_transparency: may }
    }

    /// Raw access: the guard's whole reason — the proof is void.
    fn pixels_mut(&mut self) -> &mut [u8] {
        self.may_have_transparency = true;
        &mut self.pixels
    }

    /// The re-proof duty after raw access: O(image) alpha scan.
    fn recompute_may_have_transparency(&mut self) {
        self.may_have_transparency =
            self.pixels.chunks_exact(4).any(|px| px[3] != 255);
    }

    fn take_rgba8(mut self) -> Vec<u8> {
        if self.may_have_transparency {
            for px in self.pixels.chunks_exact_mut(4) {
                let a = u32::from(px[3]);
                if a != 0 {
                    px[0] = (u32::from(px[0]) * 255 / a) as u8;
                    px[1] = (u32::from(px[1]) * 255 / a) as u8;
                    px[2] = (u32::from(px[2]) * 255 / a) as u8;
                }
            }
        }
        self.pixels // skip path: the proven-identity transform IS a copy
    }
}"#
            .to_string(),
            context_notes: Some("GRADE: B− CONDITIONAL — ADJUDICATED LANDS: the ALL-IN cell (skip win − flag-maintenance priced, the maintenance paid every 8th frame in the harness; amo quiet box, v16 job 42f48656) ParetoDominant faster=4 slower=0 tie=0 — 13.93x/8.96x/7.23x/7.11x at n=4096/16384/65536/262144, allocs 0→0 at EVERY size (the m3 contended read ~10-12x confirmed, small-n even stronger) — the rule STANDS as landed, the demote-to-face arm never fired. SOURCE: linebender/vello @ 0243e85fae9b258be40b20df120e61a4da5e29f5 (Apache-2.0 OR MIT; T0 shallow re-clone .raw/vello470 2026-12-08, HEAD == pin EXACT, no drift). THE CONTRACT (vello_common/src/pixmap.rs, four halves, all load-bearing): (1) CONSERVATIVE DEFAULT — Pixmap::new :108 'may_have_transparency: true' + the PixelMetadata doc :488-491 verbatim: 'If unsure, always set this to true. Setting this to false mistakenly can lead to wrong rendering.' (2) PROVEN DOWNGRADE — from_parts :137-150 runs premultiply_rgba8 (which REPORTS what it saw: 'Returns true if at least one pixel is not fully opaque') when 'there might be transparency and the data is not premultiplied yet' with the measured trade verbatim: 'Rechecking the alpha values only adds little overhead (around 5-10% from my benchmarks), and lets us downgrade a conservative transparency hint to fully opaque.' (3) THE RAW-MUTATION VOID — data_mut :90-92 hands out &mut [u8] and the flag doc :178-183 states the hazard verbatim: 'It may become stale if pixels are modified directly via data_mut(), data_as_u8_slice_mut(), or set_pixel(). Use set_may_have_transparency() to manually update the flag, or recompute_may_have_transparency() :195-201 to recalculate it by scanning all pixels.' — the mutation path owns NO automatic flip in the source (the raw view cannot see the writer), so the CONTRACT is: after raw access, the caller either sets the flag or owes the recompute; the fixture models the flip-on-mutation shape (the safe default a wrapper can enforce). (4) THE WHOLE-PASS GATE — take_rgba8 :432-439 verbatim: 'if self.may_have_transparency && alpha_type == ImageAlphaType::Alpha { unpremultiply_rgba8(&mut self.buf); }' — one branch gates a per-pixel ×3-channel pass; try_take_rgb8 :444-457 gates AND uses the pass's own return value ('In case this is not possible ... fall back') so the pass's report feeds the next decision (no second scan). THE NOVELTY AXIS (the widened dedup set 'dirty|is_opaque|conservative flag|sticky|may_have' re-ran at landing HEAD): the closest owners are all OTHER axes — first-hit-flag-guards-aux-structure (entries_116/B360) is a TRANSITION gate building aux structure on first hit; certifying-token-skip-revalidation (entries_49/B283) skips a CHECK keyed by a builder-minted token; per-request-dirty-range-clear-graph-capture-sticky-marks (kernel_opt gpu_105) owns capture-reuse dirty marks. THIS owns: sticky conservative STATE provenance (unsure → proven → voided → re-proven) gating a LOSSY TRANSFORM pass whose skip is the identity. THE FALSIFIER SHAPES: a skip-only cell (no maintenance priced) is the absent-work trap — the all-in harness includes the mutation + recompute duty every 8th frame; a loss or tie on the all-in axis = demote to face. REGIME: whole-buffer transforms that are per-element identities on the common constant payload (opaque images, fully-opaque layers, saturated buffers); consume sites invoked repeatedly over the same buffer between mutations. ANTI-REGIMES: passes whose skip needs element-level knowledge (a per-pixel decision, not a whole-image gate); payloads where the non-identity case dominates (the flag always true = pure overhead); single-consume buffers (one take pays the intake scan and saves one pass — negative unless intake is already scanning); the flag as CORRECTNESS authority for non-identity skips (this law skips only PROVEN-identity work; skipping a real transform on a false flag is corruption — the conservative default and the void-on-mutation halves are the law, not options). UPSTREAM: PRESENT at the pin, decision content, never a PR lead. Fixture: b470_perf_fixtures.rs f470_r3a-r3c (skip-identity bit-equality, the conservative contract incl. the real-transparency case, the recompute-vs-fresh-scan equality). Plan 448 / Research 482. Batch 470. FACE (Batch 475, Plan 454 / Research 489 — the pattern-quality demotion instance, count-neutral): RazrFalcon/tiny-skia @ 5d475477 (BSD-3-Clause, now linebender; T0 tip == pin VERIFIED 2026-12-09) carries the SAME prove-the-lossy-pass-is-a-no-op-then-skip decision at the SAMPLING tier — shaders/pattern.rs:111-122 (read at T0): 'let mut quality = self.quality; if ts.is_identity() || ts.is_translate() { quality = FilterQuality::Nearest; }' + 'if quality == FilterQuality::Bilinear { if ts.is_translate() { if ts.tx == ts.tx.trunc() && ts.ty == ts.ty.trunc() { // When the matrix is just an integer translate, bilerp == nearest neighbor. quality = FilterQuality::Nearest; } } }' — the identity/integer-translate transform PROVES the bilinear pass is an identity (the source's own comment names the proof) and demotes the quality BEFORE the pipeline builds, skipping the lossy resample entirely; the demotion direction differs (vello's flag skips a TRANSFORM pass on constant content, tiny-skia demotes SAMPLING quality on an identity transform) but the law is the same: prove the lossy pass is a no-op for this input, then skip it — and the conservative half is the same shape too (any non-identity transform keeps Bilinear). Plan 454 / Research 489. Batch 475.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(opacity_flag_bench_spec()),
        },
    ]
}
