//! Batch 469 — the blit `rust_perf` batch (Plan 446; Research 479). ONE
//! rule + ONE rider face, `entries_137`, from ONE source:
//!
//! nicoburniske/blit @ `ac403cfde73fbcfedb279151d74ebdbdcedb7b9b` (MIT,
//! 0.1.0 single-maintainer — the pin is load-bearing, quotes re-verified
//! at the batch T0: shallow clone at `.raw/blit469` 2026-12-08, HEAD ==
//! pin EXACT, no drift, no re-pin). The CPU rasterizer
//! (`gui/cpu/src/pixel.rs`) is the quote authority — the corpus's
//! FIRST UI-render/simd-raster family seed (the follow-up pool:
//! `vello_cpu`, Slint `SoftwareRenderer`, egui epaint, rxi
//! cached-software-rendering, tiny-skia; ecosystem: `fearless_simd`
//! usage patterns — the accumulation clause, Research 479).
//!
//! R1 `fixed-point-increment-gradient-fill` (layout/io — the B
//! BENCHABLE GOAT lead): per-pixel f32 accumulation + per-pixel
//! float→int rounding → a 12.20 fixed-point channel state advanced by
//! i32 adds + the four-pixel rounding pattern (`rounding[i & 3]`,
//! Bayer-scaled fractions — the ordered-dither content), exact
//! integer math. THE FIXTURE CONTRACT (citing `kernel_opt`
//! `fixed-point-parity-needs-reference-rounding`'s reference-rounding
//! approach): the fast arm gates EXACT vs an independently written
//! integer reference of the same documented rule; the f32 slow arm
//! carries the ≤ 1 LSB divergence band IN THE FIXTURE HEADER — the
//! slow-vs-fast equivalence is the band, never a false exact claim
//! (measured: `max_diff` = 1, 116 of 6144 bytes differ at step 0.1 over
//! 2048 pixels — the band binds).
//!
//! THE RIDER FACE (count-neutral, recorded on its OWNER `entries_01`
//! `prefix-sum-2d`): the box-blur sliding ring stack (pixel.rs:305-378)
//! is the table-free pole of the same 2D-window-sum family — O(1) per
//! pixel per channel, no integral table, separable passes; the
//! Batch-316 rider owns the many-windows-over-one-image pole.
//! ADJUDICATED compose-not-merge at authoring: the streaming form's
//! win is regime-bound (separable passes, small radius, streaming,
//! table-memory avoidance), never dominance at the table's own bar —
//! it stays a face, never a standalone rule.
//!
//! DROPS (the verdict's, recorded here): the `dispatch!` runtime
//! dispatch macro (capability-tier dedup risk), the `#[cold]`
//! out-of-line rare path (branch-hint adjacent), the `SoA` slot-array
//! tree walk (a face on `dense-id-domain-hashmap-to-slot-array`,
//! never a rule); `shader_perf` NONE (the WGSL is clean/thin);
//! `kernel_opt` NONE (CPU only). The seal-side adoption track
//! (sprint#376 + mmorpg-remake Research 003) is independent and does
//! not gate this batch.
//!
//! The source ships a large test surface (2213 test lines in pixel.rs)
//! but the ramp arms' pinning evidence for the CONTRACT is the fixture
//! itself (the integer reference is the independent authority — the
//! T0b record: the upstream `write_ramp` tests pin the SIMD/scalar
//! agreement, the fixture pins the documented rule's exactness).
//! NOTHING INVENTED — every quote read at the clone at the pin.

use crate::domains::rust_perf::PerfRule;

#[cfg(feature = "rust_perf_bench")]
fn fixed_point_gradient_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![1_024, 4_096, 16_384, 65_536],
        harness: r#"
// The per-pixel gradient-fill axis (Plan 446 T4): the buggy arm
// accumulates the ramp in f32 and converts per pixel per channel
// (fadd + f32->i32 round); the fixed arm advances a 12.20 i32 channel
// state by i32 adds and emits with clamp + rounding-pattern add +
// shift. THE PRE-REGISTERED FALSIFIER: the fixed arm must win or tie
// EVERY gradient size; any loss = the rule dies (the negative
// recorded). The early read measured 3.2-4.0x at these sizes (m3, -O).
// black_box keeps the dependency chains irreducible (the absent-work
// defence; the unreduced form folds at -O). Alloc-free by
// construction.
const PIXELS_STRIDE: usize = 3;

pub struct Input {
    // RefCell: the arms fill the WHOLE buffer in place (idempotent),
    // so the measured time is the fill, never a per-call clone diluting
    // the axis (the cloned form read Mixed at the largest size — the
    // clone's jitter flipped it; the falsifier demands the FILL).
    buf: std::cell::RefCell<Vec<u8>>,
    color0_f: [f32; 3],
    step_f: [f32; 3],
    color0_i: [i32; 3],
    step_i: [i32; 3],
    rounding: [i32; 4],
}

pub fn make_input(n: usize) -> Input {
    // A non-dyadic step (not representable in f32) keeps both arms off
    // the trivial fast path; the f32->fixed conversion is the
    // documented entry form (roundf(value * 2^20)).
    let s = |v: f32| (v * (1 << 20) as f32).round() as i32;
    Input {
        buf: std::cell::RefCell::new(vec![0u8; n * PIXELS_STRIDE]),
        color0_f: [10.0, 200.0, 5.0],
        step_f: [0.1, -0.25, 0.07],
        color0_i: [10 << 20, 200 << 20, 5 << 20],
        step_i: [s(0.1), s(-0.25), s(0.07)],
        rounding: [0, 8 * 65536 + 32768, 2 * 65536 + 32768, 10 * 65536 + 32768],
    }
}

#[inline]
fn clamp_round_u8(x: f32) -> u8 {
    let v = (x + 0.5) as i32;
    v.clamp(0, 255) as u8
}

pub fn run_buggy(input: &Input) {
    // No per-call clone: both arms fill the WHOLE buffer (idempotent),
    // so the measured time is the fill, never a memcpy diluting the
    // axis (the diluted form read Mixed at the largest size — the
    // clone's jitter flipped it; the falsifier demands the FILL).
    let buf = &mut input.buf.borrow_mut();
    // black_box at BOTH ENDS (the entry params + the exit byte) — not
    // per pixel: a per-pixel black_box serializes the pipeline and
    // dominates both arms equally, diluting the axis to ~1.07.
    let (mut r, mut g, mut b) = (
        std::hint::black_box(input.color0_f[0]),
        std::hint::black_box(input.color0_f[1]),
        std::hint::black_box(input.color0_f[2]),
    );
    let (dr, dg, db) = (input.step_f[0], input.step_f[1], input.step_f[2]);
    for p in buf.chunks_exact_mut(PIXELS_STRIDE) {
        p[0] = clamp_round_u8(r);
        p[1] = clamp_round_u8(g);
        p[2] = clamp_round_u8(b);
        r += dr;
        g += dg;
        b += db;
    }
    std::hint::black_box(&buf[0]);
}

pub fn run_fixed(input: &Input) {
    let buf = &mut input.buf.borrow_mut();
    let mut color = [
        std::hint::black_box(input.color0_i[0]),
        std::hint::black_box(input.color0_i[1]),
        std::hint::black_box(input.color0_i[2]),
    ];
    let step = input.step_i;
    let rounding = &input.rounding;
    for (i, p) in buf.chunks_exact_mut(PIXELS_STRIDE).enumerate() {
        let ch = |j: usize| ((color[j].clamp(0, 255 << 20) + rounding[i & 3]) >> 20) as u8;
        p[0] = ch(0);
        p[1] = ch(1);
        p[2] = ch(2);
        for j in 0..3 {
            color[j] = color[j].wrapping_add(step[j]);
        }
    }
    std::hint::black_box(&buf[0]);
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b469_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the 12.20 fixed-point gradient ramp. ──────────────────
        PerfRule {
            rule_id: "fixed-point-increment-gradient-fill".to_string(),
            name: "a per-pixel gradient fill advances its channel state on a 12.20 fixed-point integer lattice — the color and step convert to fixed ONCE at entry, each pixel advances by i32 adds, and the output is clamp + rounding-pattern add + shift (the rounding pattern is a period-4 ordered-dither fraction, which also spreads quantization bands flat rounding cannot); never accumulate the ramp in f32 with a per-pixel float→int conversion — per-pixel fadd + fcvt costs ~3× the integer form and the accumulation is evaluation-order sensitive (an accumulated sum vs a multiply form flips bytes within the ≤ 1 LSB band), where the integer lattice is bit-deterministic under every evaluation order".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// THE DEFECT: the ramp state lives in f32 and every pixel pays the
// conversion — 3 fadds + 3 float→int roundings per pixel — and the
// output depends on HOW the ramp is evaluated (an accumulated sum vs
// color0 + step * i flips bytes within the ≤ 1 LSB band).
#![allow(dead_code)]

#[inline]
fn clamp_round_u8(x: f32) -> u8 {
    let v = (x + 0.5) as i32;
    v.clamp(0, 255) as u8
}

fn gradient_fill_f32(pixels: &mut [u8], mut r: f32, mut g: f32, mut b: f32, dr: f32, dg: f32, db: f32) {
    for p in pixels.chunks_exact_mut(3) {
        p[0] = clamp_round_u8(r);
        p[1] = clamp_round_u8(g);
        p[2] = clamp_round_u8(b);
        r += dr;
        g += dg;
        b += db;
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: the 12.20 fixed-point lattice — the color and step
// convert to fixed ONCE (roundf(value * 2^20)), the state advances by
// i32 wrapping adds (the clamp makes the wrap harmless), and the
// output is clamp + rounding-pattern add + shift. The rounding
// pattern is a period-4 ordered-dither fraction (Bayer 4x4 scaled
// into the lattice: * 65536 + 32768 at the call site) — banding
// spreads that flat nearest-rounding quantizes. Bit-deterministic
// under every evaluation order.
#![allow(dead_code)]

/// Bayer 4x4 ordered-dither base (fractions 0..16).
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

fn gradient_fill_fixed(pixels: &mut [u8], mut color: [i32; 3], step: [i32; 3], rounding: &[i32; 4]) {
    for (i, p) in pixels.chunks_exact_mut(3).enumerate() {
        let ch = |j: usize| ((color[j].clamp(0, 255 << 20) + rounding[i & 3]) >> 20) as u8;
        p[0] = ch(0);
        p[1] = ch(1);
        p[2] = ch(2);
        for j in 0..3 {
            color[j] = color[j].wrapping_add(step[j]);
        }
    }
}

/// The documented entry conversion (once, never per pixel).
fn to_fixed12_20(color: [f32; 3], step: [f32; 3]) -> ([i32; 3], [i32; 3]) {
    let fixed = |value: f32| (value * (1 << 20) as f32).round() as i32;
    (color.map(fixed), step.map(fixed))
}"#
            .to_string(),
            context_notes: Some("GRADE: BENCHABLE — MEASURED ParetoDominant 4/0/0 TWO-RUN stable on the per-pixel gradient-fill time axis (2.85-4.20x at 1024/4096/16384/65536 pixels, allocs 0→0 deterministic both runs; PROVENANCE power=AC Power load=2.86-8.03 powermode=2(high) swap=495.44M ane=ok — a contended box, disclosed; the mechanism band is ~2 orders above the 5% threshold, load-robust; the validator cell = the batch469_fixed_point_gradient_goat_cell test). THE PRE-REGISTERED FALSIFIER: the fixed arm must win or tie EVERY gradient size, any loss = the rule dies — it held. TWO EN-ROUTE HARNESS DEFECTS the cell caught (recorded honestly): (1) the absent-work class — the unreduced form folds at -O (black_box keeps the chains irreducible); (2) the DILUTED-AXIS class — a per-call buffer clone dominated both arms (allocs 1→1, the fill difference compressed to ~1.1x and a clone-jitter flip read Mixed at the largest size, firing the falsifier on NOISE) and a per-pixel black_box serialized both arms equally (~1.07x) — the honest form fills the whole buffer in place (RefCell, allocs 0→0) and black_boxes ONLY at both ends (the entry params + the exit byte), where the arms separate to the mechanism's true band. THE FIXTURE CONTRACT (citing kernel_opt fixed-point-parity-needs-reference-rounding's reference-rounding approach): the fixture re-implements the ramp's documented rule as an INDEPENDENT integer reference and the fast arm gates EXACT against it (f469_r1a, both ramp directions); the f32-accumulate slow arm carries the ≤ 1 LSB divergence band IN THE FIXTURE HEADER — the slow-vs-fast equivalence is the band, never a false exact claim (f469_r1b: max_diff = 1, 116 of 6144 bytes differ at a non-dyadic step over 2048 pixels — the band binds). SOURCE: nicoburniske/blit @ ac403cfde73fbcfedb279151d74ebdbdcedb7b9b (MIT, 0.1.0 single-maintainer — the pin is load-bearing; T0 shallow clone 2026-12-08 at .raw/blit469: HEAD == pin EXACT, no drift; the CPU rasterizer gui/cpu/src/pixel.rs is the quote authority). THE LAW, verbatim at the pin (pixel.rs:182-184, the write_ramp doc): 'writes a 12.20 fixed point opaque rgb ramp with a four pixel rounding pattern / rounding values are fixed point fractions in 0..1' — the scalar body (pixel.rs:900-908): 'let channel = |index: usize| ((color[index].clamp(0, 255 << 20) + rounding[i & 3]) >> 20) as u8; ... color[channel] = color[channel].wrapping_add(step[channel]);' — the period-4 rounding index is the ordered-dither pattern, derived at the call site from BAYER (pixel.rs:939 'pub const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];' + fill.rs:291-293 'BAYER[((y & 3) * 4 + (((start_x & 3) + i as i32) & 3)) as usize] as i32 * 65536 + 32768'). The documented ENTRY form (pixel.rs:841-852, write_rgb_ramp_scalar): the f32 color/step convert to fixed ONCE at entry — 'let fixed = |value: f32| math::roundf(value * (1 << 20) as f32) as i32;' — then the same integer increments; the f32-ACCUMULATE contrast class is the coverage path (blend_rgba_ramp_scalar, pixel.rs:854+: per-pixel f32 adds + (color + 0.5) as u8 per channel). THE ATOM: a ramp is a LINEAR function of the pixel index — integer lattices represent linear ramps exactly (wrap-adds are associative, so an accumulated advance and a multiply form agree bit-for-bit), while f32 accumulation re-rounds every step and flips bytes under re-association (f469_r1e); the conversion cost then doubles down — per pixel the f32 form pays 3 fadds + 3 fcvt against the integer form's 3 iadds + 3 (clamp+add+shift), and at -O the measured band is 3.2-4.0x. The period-4 rounding pattern is DECISION CONTENT beyond the speed: it is ordered dithering — bands a flat rounding quantizes spread at the pattern's ratio, mean-true (f469_r1d). REGIME: per-pixel gradient/ramp fills on byte channels (UI gradients, scanline ramps, any linear color interpolation written per pixel); per-SPAN state advance (the span writes advance once and reuse). ANTI-REGIMES: ramps over wide float targets (the output is f32 — no lattice to land on); non-linear ramps (a per-pixel function evaluation, not an increment — the lattice buys nothing); hardware interpolation units (the fixed-point math is FOR the absence of them); SIMD lanes at 8+ pixels per op (the source's own write_ramp arm — the integer lattice is ALSO what makes the i32x8 lane batching exact: bitcast-friendly channel math with no per-lane conversions; this rule is the scalar spine under that arm). THE FAMILY SEED: this is the corpus's FIRST UI-render/simd-raster family row (Research 479; the follow-up pool — vello_cpu, Slint SoftwareRenderer, egui epaint, rxi cached-software-rendering, tiny-skia; ecosystem angle: fearless_simd usage patterns — carries the accumulation clause: pool sources read before the batch window fold into the same batch). THE RIDER FACE (count-neutral, recorded on its OWNER entries_01 prefix-sum-2d, never a rule here): the same source's box-blur sliding ring stack (pixel.rs:305-378) is the TABLE-FREE pole of the 2D-window-sum family — O(1) per pixel per channel, no integral table, separable horizontal+vertical passes; ADJUDICATED compose-not-merge at authoring (the plan's pass/fail gate): the streaming form's win is regime-bound (separable passes, small radius, streaming, table-memory avoidance), never dominance at the table's own bar. THE DROPS (the verdict's, recorded): the dispatch! runtime dispatch macro (capability-tier dedup risk), #[cold] out-of-line rare paths (branch-hint adjacent), the SoA slot-array tree walk (a face on dense-id-domain-hashmap-to-slot-array, never a rule); shader_perf NONE (the WGSL is clean/thin); kernel_opt NONE (CPU only). The game-side adoption track (sprint#376 + mmorpg-remake Research 003) is independent and does not gate this batch. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies: fixed-point|lattice|12.20 / gradient|ramp|lerp|color.fill / dither|bayer|rounding.pattern / increment|step.add): 'fixed-point' → kernel_opt fixed-point-parity-needs-reference-rounding (entries_gpu_32, the EXACTNESS family's reference-rounding law — the citation for THIS rule's fixture contract, compose; no rust_perf owner of the lattice-increment mechanism); 'gradient|ramp' → ZERO rust_perf owners (the first-pass hits were unrelated); 'dither|bayer' → zero owners; 'increment|step' → the accumulator families (entries_09 sliding-window = attention-mask cache, unrelated; entries_78 damaged = file integrity, unrelated) — CLEAN, the family seed stands. UPSTREAM: present at the pin — blit's own landed implementation, decision content, never a PR lead. T0b PINNING TESTS: the upstream pixel.rs test surface (2213 test lines) pins the SIMD/scalar agreement of the ramp arms; the CONTRACT's independent authority is the fixture's integer reference (f469_r1a). Fixture: b469_perf_fixtures.rs f469_r1a-r1e (the exact contract, the ≤ 1 LSB band, the clamps, the four-pixel spread, the evaluation-order tamper). Plan 446 / Research 479. Batch 469. FACE (Batch 471, Plan 449 / Research 483, count-neutral — the step-smaller-by-one rounding clause): slint-ui/slint @ 5be8ace9d internal/renderers/software/scene.rs:804-811 (triple-licensed — transcription-only) `LinearGradientStop::link`, verbatim: '// The factor's change per pixel in Q22, made smaller by one so that rounding / // can't step past the next stop's color. Clamped for a segment narrower than / // a pixel, which never steps.' + 'let factor_dx = factor_dx - factor_dx.signum();' — the SAME per-segment precompute family this rule owns (delta channels + a Q31 1/distance factor_step via checked_div + a Q22 per-pixel step clamped to ±2^23) with a precision clause worth folding: the per-pixel STEP ITSELF is shrunk by one quantum so the accumulated rounding can never step past the next stop's color (the wrong-color boundary class), and a segment narrower than a pixel clamps its step to the never-steps value. Compose, never merge — the owner keeps the lattice/dither law, this adds the boundary-overshoot clause to its contract knowledge.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(fixed_point_gradient_bench_spec()),
        },
    ]
}
