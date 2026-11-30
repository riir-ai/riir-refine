// Batch 437 — the mlx 83-commit window rust_perf member (Plan 421 /
// Research 463; ml-explore/mlx c69303b0 -> `9cb7f69b`, MIT — decision
// content only, never a PR; every quote byte-verified at the clone). ONE
// rule, the batch's only BENCHABLE candidate: the per-group reciprocal
// scale fold of a CPU group quantizer (mlx/backend/cpu/quantized.cpp — the
// c69303b0 form divided per element at :1134, the 9cb7f69b form folds one
// reciprocal per group at :1251-1253). The fidelity half of its Pareto
// surface is the fixture (`fixtures/b437_perf_fixtures.rs`, 5/5
// standalone debug AND -O); the speed half is the bench cell recorded in
// context_notes.
//
// Dedup re-verified at landing HEAD (vocabularies 'reciprocal', 'inv_scale|
// 1.0 / scale', 'division hoist|div', across rust_perf + kernel_opt + sec):
// kernel_opt softmax-denominator-hoist-out-of-weighted-v (gpu_06) hoists a
// softmax denominator's reciprocal (finite by construction, sum_exp >= 1 —
// no zero guard, no narrowing consumer); rust_perf
// division-by-invariant-multiplication (entries_03) is the INTEGER
// magic-number fastdiv (exact by construction); entries_88
// reference-round-replicated-in-integer-arithmetic + kernel_opt gpu_99
// bit-equal-fusion-mirrors-reference-reduction-regime own the PARITY
// posture (a reciprocal at a different rounding is a different operation
// when the consumer is bit-compared to a reference) — that posture is THIS
// rule's anti-regime, cited in-rule.

use crate::domains::rust_perf::PerfRule;
#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b437_rules() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "per-group-reciprocal-scale-fold".to_string(),
        name: "a group quantizer that divides every element by its group's scale (with the zero-scale check per element) pays an fdiv + a branch per element — fold ONE reciprocal per group, hoist the zero guard to one branch per group, multiply per element; the fold is <= 1 ulp off the divide, which a downstream narrowing CAN turn into a different code (the lossy-regime condition)".to_string(),
        category: "arithmetic".to_string(),
        buggy_code: r"// The per-element divide: an fdiv and a zero check for EVERY
// element, although the divisor is constant across the group.
fn scale_groups(w: &[f32], scales: &[f32], g: usize, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in w.chunks(g).zip(scales) {
        for &x in grp {
            out.push(if s == 0.0 { 0.0 } else { x / s });
        }
    }
}
"
        .to_string(),
        fixed_code: r"// One reciprocal per group, the zero guard one branch per group
// (a zero group writes +0.0 — never x * 0.0, which leaks -0.0 for a
// negative weight), a multiply per element. Lossy: <= 1 ulp vs the
// divide; never in a path bit-compared to a dividing reference.
fn scale_groups(w: &[f32], scales: &[f32], g: usize, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in w.chunks(g).zip(scales) {
        if s == 0.0 {
            out.extend(std::iter::repeat(0.0).take(grp.len()));
            continue;
        }
        let inv = 1.0 / s;
        for &x in grp {
            out.push(x * inv);
        }
    }
}
"
        .to_string(),
        context_notes: Some("__CELL__ THE SOURCE CHANGE (ml-explore/mlx, MIT): at the c69303b0 pin the CPU fp quantizer divided per element — 'float w_el = scale == 0 ? 0.0f : w[idx + j] / scale;' (mlx/backend/cpu/quantized.cpp:1134 at c69303b0); at 9cb7f69b it folds one reciprocal per group — 'float scale_enc_b = (scale == 0.0f) ? 0.0f : (scale_enc / scale);' then 'float w_el = static_cast<float>(w[idx + j]) * scale_enc_b;' (:1251 + :1253; scale_enc the global encode scale riding the same reciprocal). THE PARETO SURFACE — the fidelity side, fixture b437_perf_fixtures.rs: (F2) power-of-two scales: the reciprocal is exact, the arms are bit-identical; (F3) general scales: 25.0% of elements differ, every one by exactly 1 ulp, never more; (F4) the LOSSY-REGIME condition: a value exactly ON a narrow grid's midpoint under division need not be a tie under the fold — s = 1.19921875, x = 1.75*s: x/s = 1.75 (the e2m1 midpoint of 1.5 and 2.0, ties-to-even picks 2.0) while x*RN(1/s) lands one ulp below and picks 1.5 — the CODE flips; on random data 0 of 131,072 codes flipped, on exact-tie seeded data 487 of 13,993 (3.5%). (F1) THE SIGN-OF-ZERO TRAP in the source's own shape: folding the zero guard INTO the reciprocal (inv = 0 for a zero group) makes a negative weight's output -0.0 where the divide wrote +0.0 — a different code in a sign-magnitude narrow format; the fixed form hoists the guard to ONE branch per group that writes +0.0. REGIME: lossy group quantizers / dequantizers whose consumer already tolerates rounding (the narrowing step dominates), per-element scale division with a group- or tensor-invariant divisor, CPU hot loops where fdiv latency/throughput is the bound. ANTI-REGIME: any path bit-compared to a DIVIDING reference (parity tests, cross-backend golden files, deterministic replay) — a reciprocal at a different rounding is a different operation there (entries_88 reference-round-replicated-in-integer-arithmetic, kernel_opt gpu_99 bit-equal-fusion-mirrors-reference-reduction-regime own that posture); power-of-two scales (the compiler may already strength-reduce, and the arms are bit-identical); integer divisors (division-by-invariant-multiplication, entries_03, exact magic numbers). KIN: kernel_opt softmax-denominator-hoist-out-of-weighted-v (gpu_06) is the GPU-side denominator hoist with no zero guard and no narrowing consumer. UPSTREAM: present at the pin (their landed decision) — decision content only, never a PR. Batch 437 / Plan 421 / Research 463.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: Some(reciprocal_fold_bench_spec()),
    }]
}

#[cfg(feature = "rust_perf_bench")]
fn reciprocal_fold_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![4_096, 65_536, 1_048_576],
        harness: r"
struct Xs(u64);
impl Xs {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

const G: usize = 32;

pub struct Input {
    w: Vec<f32>,
    scales: Vec<f32>,
}

fn run_buggy(input: &Input, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in input.w.chunks(G).zip(&input.scales) {
        for &x in grp {
            out.push(if s == 0.0 { 0.0 } else { x / s });
        }
    }
}

fn run_fixed(input: &Input, out: &mut Vec<f32>) {
    out.clear();
    for (grp, &s) in input.w.chunks(G).zip(&input.scales) {
        if s == 0.0 {
            out.extend(std::iter::repeat(0.0).take(grp.len()));
            continue;
        }
        let inv = 1.0 / s;
        for &x in grp {
            out.push(x * inv);
        }
    }
}

pub fn make_input(n: usize) -> Input {
    let groups = n.max(G) / G;
    let mut xs = Xs(0x5eed_1437);
    let w: Vec<f32> = (0..groups * G).map(|_| xs.unit() * 12.0 - 6.0).collect();
    let scales: Vec<f32> = (0..groups)
        .map(|i| if i % 64 == 63 { 0.0 } else { 0.05 + xs.unit() * 3.0 })
        .collect();
    Input { w, scales }
}

pub fn run_buggy_entry(input: &Input) {
    let mut out = Vec::with_capacity(input.w.len());
    run_buggy(input, &mut out);
    std::hint::black_box(&out);
}

pub fn run_fixed_entry(input: &Input) {
    let mut out = Vec::with_capacity(input.w.len());
    run_fixed(input, &mut out);
    std::hint::black_box(&out);
}
"
        .to_string(),
    }
}
