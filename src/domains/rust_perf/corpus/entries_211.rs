//! Entries slice — Batch 614 (Plan 587 / Research 593): two rules from
//! <https://pker.xyz/posts/simpleDots>, re-verified live 2026-12-26.
//! The post gives the x86 figures; the Apple figures come from the cell in
//! `.benchmarks/190_batch614_fmla_chain_cell.md`. Fixtures:
//! `corpus/fixtures/b614_perf_fixtures.rs`.

use crate::domains::rust_perf::PerfRule;
#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![
        r1_dot_accumulator_chains_cover_latency_times_load_bound_rate(),
        r2_spec_throughput_measured_by_stripped_loop_not_spec_sheet(),
    ]
}

fn r1_dot_accumulator_chains_cover_latency_times_load_bound_rate() -> PerfRule {
    PerfRule {
        rule_id: "dot-accumulator-chains-cover-latency-times-load-bound-rate".to_string(),
        name: "a vectorized f32 dot product carries one accumulator vector → use enough independent accumulator vectors to cover the add latency at the rate the loop can actually feed: chains = ceil(latency × min(loads per cycle / 2, FP pipes)), then stop".to_string(),
        category: "simd".to_string(),
        buggy_code: r"// One four-lane accumulator: every vector add waits for the previous one.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0.0f32; 4];
    for (x, y) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        for lane in 0..4 {
            acc[lane] += x[lane] * y[lane];
        }
    }
    acc.iter().sum()
}
"
        .to_string(),
        fixed_code: r"// Eight four-lane chains: the adds overlap until the loads are the limit.
const LANES: usize = 32;

fn dot(a: &[f32], b: &[f32]) -> f32 {
    let (a_blocks, b_blocks) = (a.chunks_exact(LANES), b.chunks_exact(LANES));
    let tail: f32 = a_blocks
        .remainder()
        .iter()
        .zip(b_blocks.remainder())
        .map(|(x, y)| x * y)
        .sum();
    let mut acc = [0.0f32; LANES];
    for (x, y) in a_blocks.zip(b_blocks) {
        for lane in 0..LANES {
            acc[lane] += x[lane] * y[lane];
        }
    }
    acc.iter().sum::<f32>() + tail
}
"
        .to_string(),
        context_notes: Some(R1_NOTES.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: Some(r1_bench_spec()),
    }
}

const R1_NOTES: &str = "\
THE LAW: vector ops per cycle ≈ min(U / L, loads per cycle / 2, FP pipe rate), where U is the number of accumulator VECTORS and L the latency of the op that carries the chain. The knee is ceil(L × the smaller of the last two). A dot product needs two loads per multiply-add, so the loads usually bind before the FP pipes do. Count vectors, not lanes: `[f32; 4]` is one NEON chain and `[f32; 16]` is four. \
MEASURED (Apple M5 Ultra, n = 3840 f32, L1-resident, `.benchmarks/190`): fused U=1 707 ns, U=4 194 ns, U=5 158 ns, then flat through U=24. Split multiply + add: U=1 527 ns, U=4 157 ns, then flat. Predicted knees 3.1 × 1.43 → 5 fused and 2.3 × 1.43 → 4 split; both match. The kernel's load rate is within 2% of the load-only loop's. The validator pair, one chain against eight, is ParetoDominant: 3.0x at 256 elements, 3.6x at 1024, 4.5x at 4096, no allocations. The refuted alternative is latency × FP pipes, which gives 12 to 16: a register-only fmla probe does reach that rate, but the dot product cannot feed it. \
FUSED OR SPLIT: with too few chains the fused form loses, because its latency is longer (1.34x slower at U=1, 1.23x at U=4 here; 23.9 against 42.9 GFLOP/s at eight lanes on the post's i9-12900K). From U=5 the two tie within about 2.5% on this chip. \
X86 PROVENANCE (never a bar): the post measured U = 1, 4 and 8 only, at 0.29, 1.03 and 1.33 FMA per cycle against a load-bound 1.375. \
LIMITS: below the knee the law over-predicts by 9 to 15%. L2 or DRAM-resident arrays, GEMV and other chips were not measured. Compile the loop and check that it unrolled: at U=32 rustc kept a rolled loop that stored accumulators to the stack, which measures codegen and says nothing about chain count. \
ANTI-REGIMES: reassociation changes the bits, so a result that crosses the sync boundary stays on katgpt-rs `dot_f32_ordered` (Issue 940). Avoid `f32::mul_add` on x86 targets without FMA, where it becomes a libm call. \
COMPOSE, NEVER MERGE: `simd-chunk` owns getting the loop to vectorize, and its fixed form is this rule's buggy form. `batch-keyed-gemv-reduction-unroll-vs-weight-tile` (entries_173) owns choosing between unrolling and weight tiling by batch, at a fixed U=4; this rule owns picking U and knowing when to stop. `f32-counter-to-int` owns integer tallies, where reassociation is exact. `transposed-weight-register-gemv` owns matrix layout. Kernel `independent-accumulator-chains-hide-load-latency-at-capped-occupancy` is the GPU form. `apple-matrix-unit-via-platform-blas-over-hand-neon-gemm` owns GEMM and leaves GEMV to hand SIMD. \
SOURCE: https://pker.xyz/posts/simpleDots (no license, short figures only). Batch 614 / Plan 587 / Research 593.";

fn r2_spec_throughput_measured_by_stripped_loop_not_spec_sheet() -> PerfRule {
    PerfRule {
        rule_id: "spec-throughput-measured-by-stripped-loop-not-spec-sheet".to_string(),
        name: "a kernel's utilization is reported against a spec-sheet throughput figure → strip the loop down to the suspected bottleneck op, measure the rate it sustains on the same core, and divide by that".to_string(),
        category: "measurement-honesty".to_string(),
        buggy_code: r"// The nominal three loads per cycle is a best case.
fn load_utilization(kernel_loads_per_cycle: f64) -> f64 {
    kernel_loads_per_cycle / 3.0
}
"
        .to_string(),
        fixed_code: r"// `loads_only` comes from the same loop with the arithmetic removed: same
// core, same load width, same working set.
fn load_utilization(kernel: f64, loads_only: f64) -> Option<f64> {
    if !(kernel.is_finite() && kernel >= 0.0 && loads_only.is_finite() && loads_only > 0.0) {
        return None;
    }
    let ratio = kernel / loads_only;
    ratio.is_finite().then_some(ratio)
}
"
        .to_string(),
        context_notes: Some(R2_NOTES.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

const R2_NOTES: &str = "\
Suggestion-only, NotBenchable-by-domain: the rule changes a claim, not a code path. \
WITNESS: the post's dot product ran at 2.68 loads per cycle. Against the 3 it had found online that is 89%; against the ~2.75 its load-only loop sustained it is 97%. The first reading invites more tuning, the second says stop. \
SECOND WITNESS (`.benchmarks/190`, Apple M5 Ultra): the register-only fmla probe reached 3.8 to 3.9 per cycle while the dot product plateaued at 1.46. Judged against the FP pipes the kernel looks 37% utilized; against the load-only loop it is saturated. So strip to EACH candidate bottleneck and quote the one that binds. \
A ratio slightly above one is a calibration limit, not an error: the M5 kernel read 2% above its own load probe. Far above one, re-check the probe. Keep nominal peak and sustained rate as separate columns. \
COMPOSE, NEVER MERGE: `harness-lag-canary-invalidates-the-run` (entries_140) owns timing lag, `benchmark-spread-above-threshold-reports-unstable` (entries_70) owns variance, and riir-reflex `bench_preflight` provenance owns box state. None of them checks the denominator. \
SOURCE: https://pker.xyz/posts/simpleDots (no license, short figures only). Batch 614 / Plan 587 / Research 593.";

/// Prices one vector chain against eight. It does not locate the knee: that
/// is the `.benchmarks/190` cell. Sizes stay L1-resident because the rule
/// makes no claim beyond it.
#[cfg(feature = "rust_perf_bench")]
fn r1_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![256, 1_024, 4_096],
        harness: r"
mod buggy {
    pub fn dot(a: &[f32], b: &[f32]) -> f32 {
        let mut acc = [0.0f32; 4];
        for (x, y) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
            for lane in 0..4 { acc[lane] += x[lane] * y[lane]; }
        }
        acc.iter().sum()
    }
}

mod fixed {
    const LANES: usize = 32;
    pub fn dot(a: &[f32], b: &[f32]) -> f32 {
        let (a_blocks, b_blocks) = (a.chunks_exact(LANES), b.chunks_exact(LANES));
        let tail: f32 = a_blocks.remainder().iter().zip(b_blocks.remainder()).map(|(x, y)| x * y).sum();
        let mut acc = [0.0f32; LANES];
        for (x, y) in a_blocks.zip(b_blocks) {
            for lane in 0..LANES { acc[lane] += x[lane] * y[lane]; }
        }
        acc.iter().sum::<f32>() + tail
    }
}

pub struct Input { a: Vec<f32>, b: Vec<f32> }

pub fn make_input(n: usize) -> Input {
    let value = |i: usize, k: u32| ((i as u32).wrapping_mul(k) >> 16) as f32 / 65536.0;
    Input {
        a: (0..n).map(|i| value(i, 2654435761)).collect(),
        b: (0..n).map(|i| value(i, 2246822519)).collect(),
    }
}

pub fn run_buggy(input: &Input) {
    std::hint::black_box(buggy::dot(&input.a, &input.b));
}

pub fn run_fixed(input: &Input) {
    std::hint::black_box(fixed::dot(&input.a, &input.b));
}
"
        .to_string(),
    }
}
