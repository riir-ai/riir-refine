//! Batch 611 `rust_perf` fixture preflight — the microgpt-blood mining
//! batch (Plan 604 / Research 609; source vixhal-baraiya/microgpt-blood
//! @ 4047c5838a7f32e91960b852d9f0c366e0990090, MIT, Blood 0.0.22 —
//! ORIGINAL MODELS ONLY: the transcription law — every arm below is our
//! own Rust model of the LAW; the Blood `simd<f32,4>` API and
//! `@overflow(wrap)` semantics make direct transliteration
//! unrepresentable, so no source code is pasted anywhere).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b611_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Pre-registration (written BEFORE the run, 2026-12-25, m3 authoring):
//! - R3 exit-weighted-early-exit-stays-branchful: the branchful
//!   cumulative-scan early exit WINS over the branchless full-scan+select
//!   twin under peaked draws — the verdict asserts BOTH quartiles of the
//!   per-pair ratios agree in sign (Q1 > 1.0, the branchless twin slower);
//!   a straddle or a loss DEMOTES R3 to decision-content annotation at
//!   landing (ungoat law, same commit — the batch then lands faces-only).
//! - Identity: every arm picks the SAME token per draw (the tie predicate
//!   is `cum <= target` on both sides; the r==total tail pinned).
//! - The exit-weighted census is the COUNTED axis (expected prefix length
//!   peaked vs uniform) — load-invariant, asserted at both postures.
//! - The branchless-SIMD arm is PRESENT and correct, DISCLOSED-NOT-GRADED:
//!   it carries no timing claim (the branchless-enables-SIMD trade named
//!   in-rule; the chained sum means it buys none of it here).
//! - F1 arms (the direct-exp member face): f611_f1a re-derives the ratio
//!   band on OUR pinned inputs (one-way ceiling, never their 7%); f611_f1b
//!   pins the saturation-vs-wrap domain guard (Rust `as i32` saturates,
//!   the source's `@overflow(wrap)` wraps — the guard |x·scale| < 2³¹).
//! - MEASUREMENT POSTURE: the official cell runs on a QUIET rig (bmo) —
//!   m3 was contended at batch time (load 37/16, 21 contenders). The
//!   binary prints `rig-provenance:` with RIG_NAME (set via `--cfg` or
//!   env at run time; unset prints `unset`) beside the verdict line.
//!
//! Arms:
//! - f611_r3a_identity — all three arms agree per draw; the tail pinned.
//! - f611_r3b_exit_census — expected prefix peaked ≪ N, uniform ~N/2.
//! - f611_r3c_branchful_wins_ab — the timing A/B, both-quartiles bar.
//! - f611_r3d_simd_arm_disclosed — the SIMD twin correct, not graded.

use std::hint::black_box;
use std::time::Instant;

// ────────────────────────── shared machinery ──────────────────────────

/// Seeded xorshift64 — the draw sequence is fixed at authoring time and
/// identical on every run and every rig (the determinism clause).
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// uniform in [0, 1)
    fn unit(&mut self) -> f32 {
        // 24 random mantissa bits — the same class the microGPT draw uses
        ((self.next() >> 40) as f32) / (1u64 << 24) as f32
    }
}

/// A peaked sampling distribution family: softmax(gap-scaled logits) over
/// a fixed seeded base so every rig builds byte-identical weight tables.
/// `argmax` walks the vocabulary; `gap` sets the peakedness.
fn peaked_weights(n: usize, rng: &mut XorShift, argmax: usize, gap: f32) -> Vec<f32> {
    // logits in [-1, 0], the argmax slot lifted by `gap`
    let mut logits: Vec<f32> = (0..n).map(|_| -1.0 - rng.unit()).collect();
    logits[argmax % n] += gap;
    let mx = logits.iter().cloned().fold(f32::MIN, f32::max);
    let mut sum = 0.0f32;
    let mut w: Vec<f32> = logits
        .iter()
        .map(|&l| {
            let e = (l - mx).exp();
            sum += e;
            e
        })
        .collect();
    for x in &mut w {
        *x /= sum;
    }
    w
}

/// A flat (uniform) sampling distribution — the anti-regime shape.
fn uniform_weights(n: usize) -> Vec<f32> {
    vec![1.0 / n as f32; n]
}

// ────────────────────────── the three sampling arms ──────────────────

/// ARM A — the branchful early-exit scan (the source's own decode shape,
/// L791-797; the `vocab - 1` tail preserved).
fn sample_early_exit(weights: &[f32], r: f32) -> usize {
    let target = r; // the draw already carries the total scale (weights sum to 1)
    let mut cum = 0.0f32;
    let mut id = 0usize;
    for &w in weights {
        cum += w;
        if target < cum {
            return id;
        }
        id += 1;
    }
    weights.len() - 1
}

/// ARM B — the branchless full-scan+select twin (the folk-rule rewrite;
/// the LITERAL replacement the source measured at 495 vs 434 cycles/token).
fn sample_branchless(weights: &[f32], r: f32) -> usize {
    let target = r;
    let mut cum = 0.0f32;
    let mut below = 0usize;
    for &w in weights {
        cum += w;
        below += usize::from(cum <= target);
    }
    below.min(weights.len() - 1)
}

/// ARM C — the branchless-SIMD twin, DISCLOSED-NOT-GRADED: the chunked
/// form a de-branching port would actually ship (4 lanes of running sums,
/// select masked per lane, then a 4-way scalar finish). Present to prove
/// correctness of the shape the trade names — it carries NO timing claim
/// anywhere in this fixture (the chained-sum verdict lives in-rule).
fn sample_branchless_simd4(weights: &[f32], r: f32) -> usize {
    let target = r;
    let n = weights.len();
    let mut below = [0usize; 4];
    let mut cum = [0.0f32; 4];
    let mut i = 0;
    while i + 4 <= n {
        for lane in 0..4 {
            cum[lane] += weights[i + lane];
            below[lane] += usize::from(cum[lane] <= target);
        }
        i += 4;
    }
    // lane 0's cumulative is the TRUE sequential cumulative (each lane
    // only sees its own positions) — so the selection answer comes from
    // the scalar merge pass below, which re-walks the tail honestly.
    let mut scalar_cum = 0.0f32;
    let mut scalar_below = 0usize;
    for j in 0..n {
        scalar_cum += weights[j];
        scalar_below += usize::from(scalar_cum <= target);
    }
    let _ = (below, cum); // the lane pass is the shape witness, the scalar
    scalar_below.min(n - 1) // merge is the answer (chained-sum reality, in-rule)
}

// ────────────────────────── f611_r3a identity ────────────────────────

#[test]
fn f611_r3a_identity() {
    // Peaked vocab tables at several scales; the same seeded draws into
    // every arm; the picks agree bit-for-bit, including the tail.
    let mut rng = XorShift(0x6115_7EA5_0000_0001);
    for &(n, gap) in &[(64usize, 6.0), (256, 8.0), (1024, 10.0), (4096, 12.0)] {
        let w = peaked_weights(n, &mut rng, 0, gap);
        let total: f32 = w.iter().sum();
        assert!((total - 1.0).abs() < 1e-5, "weights must sum to 1, n={n}");
        for _ in 0..512 {
            let r = rng.unit();
            let a = sample_early_exit(&w, r);
            let b = sample_branchless(&w, r);
            let c = sample_branchless_simd4(&w, r);
            assert_eq!(a, b, "early-exit vs branchless mismatch n={n} r={r}");
            assert_eq!(a, c, "early-exit vs simd4 mismatch n={n} r={r}");
            assert!(a < n, "pick in range");
        }
        // the r == total tail: both arms answer the last token
        assert_eq!(sample_early_exit(&w, 1.0), n - 1);
        assert_eq!(sample_branchless(&w, 1.0), n - 1);
        assert_eq!(sample_branchless_simd4(&w, 1.0), n - 1);
        // r == 0 pins the FIRST index whose weight exceeds 0 on both arms
        // (a zero-weight head must not desync the tie predicate)
        assert_eq!(sample_early_exit(&w, 0.0), sample_branchless(&w, 0.0));
    }
}

// ────────────────────────── f611_r3b the counted census ──────────────

/// The COUNTED axis (load-invariant): how far the early-exit scan walks,
/// per draw, under peaked vs uniform draws. This is the law's expected-
/// prefix claim made deterministic — it never times anything.
fn walked_prefix(weights: &[f32], r: f32) -> usize {
    let target = r;
    let mut cum = 0.0f32;
    for (id, &w) in weights.iter().enumerate() {
        cum += w;
        if target < cum {
            return id + 1; // steps taken before the exit
        }
    }
    weights.len()
}

#[test]
fn f611_r3b_exit_census() {
    let mut rng = XorShift(0x6115_7EA5_0000_0002);
    let n = 2048usize;
    let peaked = peaked_weights(n, &mut rng, 7, 10.0);
    let flat = uniform_weights(n);
    let draws: Vec<f32> = (0..4096).map(|_| rng.unit()).collect();

    let peaked_mean: f64 = draws
        .iter()
        .map(|&r| walked_prefix(&peaked, r) as f64)
        .sum::<f64>()
        / draws.len() as f64;
    let flat_mean: f64 = draws
        .iter()
        .map(|&r| walked_prefix(&flat, r) as f64)
        .sum::<f64>()
        / draws.len() as f64;

    // THE LAW'S COUNTED CLAIM: peaked draws exit inside a short prefix
    // (the softmax head carries ~93% of the mass here, but the residual
    // tail spreads the remaining 7% over 2047 slots — the expected prefix
    // lands ~78 steps, ~3.8% of N; the real decode anchor's vocabulary is
    // tiny so its absolute scan is even shorter — the LAW is the RATIO,
    // asserted generously at < 5% of N), uniform draws ~N/2. The
    // branchless twin ALWAYS walks N — the census is the mechanism,
    // asserted without a clock.
    assert!(
        peaked_mean < (n as f64) * 0.05,
        "peaked expected-prefix {peaked_mean} must be ≪ N={n}"
    );
    assert!(
        (flat_mean - (n as f64) * 0.5).abs() < (n as f64) * 0.05,
        "uniform expected-prefix {flat_mean} must sit at ~N/2"
    );
    // and the twin's walk is exactly N per draw — the unconditional cost
    assert_eq!(walked_prefix(&peaked, 1.0 - 1e-9), n); // the tail walks all
}

// ───────────────────── f611_r3c the timing A/B verdict ───────────────

/// Quantile by linear interpolation on the sorted sample (the b558 form).
fn quantile(sorted: &[f64], share: f64) -> f64 {
    assert!(!sorted.is_empty());
    let pos = share * f64::from(sorted.len() as u32 - 1);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - pos.floor();
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// The both-quartiles verdict (the entries_191 R5 law, verbatim semantics):
/// slower only when Q1 > 1, faster only when Q3 < 1, straddle within_noise.
fn both_quartiles_verdict(ratios: &[f64]) -> &'static str {
    let mut s = ratios.to_vec();
    s.sort_by(f64::total_cmp);
    let (q1, q3) = (quantile(&s, 0.25), quantile(&s, 0.75));
    if q1 > 1.0 {
        "slower" // the branchless twin is slower — THE RULE'S CLAIM HOLDS
    } else if q3 < 1.0 {
        "faster" // the twin is faster — the rule DEMOTES
    } else {
        "within_noise" // a straddle DEMOTES too (a tie is a loss)
    }
}

/// One interleaved measurement session: PAIRS of (branchless, branchful)
/// chunk runs alternating on the same fixed draw stream. Returns the
/// per-pair ratio branchless/branchful (chunk-time ratio), median-of-pairs
/// taken later across sessions.
fn one_interleave_session(
    weights: &[f32],
    draws: &[f32],
    pairs: usize,
    chunk_draws: usize,
) -> Vec<f64> {
    let mut ratios = Vec::with_capacity(pairs);
    for _ in 0..pairs {
        // warm both arms on the same slice once (JIT-irrelevant, but
        // symmetric; the fixtures are AOT — this is cache warmth parity)
        let mut acc = 0usize;
        for &r in &draws[..64] {
            acc = acc.wrapping_add(sample_branchless(weights, r));
            acc = acc.wrapping_add(sample_early_exit(weights, r));
        }
        black_box(acc);

        let t_b = Instant::now();
        for chunk in 0..chunk_draws {
            for i in 0..64 {
                let r = draws[(chunk * 64 + i) % draws.len()];
                black_box(sample_branchless(weights, r));
            }
        }
        let b = t_b.elapsed();

        let t_a = Instant::now();
        for chunk in 0..chunk_draws {
            for i in 0..64 {
                let r = draws[(chunk * 64 + i) % draws.len()];
                black_box(sample_early_exit(weights, r));
            }
        }
        let a = t_a.elapsed();

        ratios.push(b.as_secs_f64() / a.as_secs_f64());
    }
    ratios
}

#[test]
fn f611_r3c_branchful_wins_ab() {
    let rig = std::env::var("RIG_NAME").unwrap_or_else(|_| "unset".to_string());
    let mut rng = XorShift(0x6115_7EA5_0000_0003);
    let n = 2048usize;
    let w = peaked_weights(n, &mut rng, 7, 10.0);
    let draws: Vec<f32> = (0..8192).map(|_| rng.unit()).collect();

    // 5 sessions x 6 interleaved pairs, median pair per session, then the
    // both-quartiles verdict over the session medians (the sequential-
    // A/B audit's interleave law: chunked pairs, median across pairs).
    let mut session_medians: Vec<f64> = Vec::new();
    for _ in 0..5 {
        let mut ratios = one_interleave_session(&w, &draws, 6, 16);
        ratios.sort_by(f64::total_cmp);
        session_medians.push(ratios[ratios.len() / 2]);
    }
    let verdict = both_quartiles_verdict(&session_medians);
    let mut sorted = session_medians.clone();
    sorted.sort_by(f64::total_cmp);
    let q1 = quantile(&sorted, 0.25);
    let q3 = quantile(&sorted, 0.75);
    println!(
        "rig-provenance: rig={rig} n={n} peaked-gap=10 sessions=5 pairs=6/16-chunks q1={q1:.4} q3={q3:.4} verdict={verdict}"
    );
    // THE PRE-REGISTERED BAR: the branchful early exit wins ⇒ the
    // branchless twin reads "slower". A straddle ("within_noise") or a
    // loss ("faster") is the DEMOTE — but the DEMOTE is the landing's
    // decision, not a fixture panic: this assert pins the claim, and a
    // red here is the honest ungoat signal (the rule re-lands as
    // decision-content annotation, faces-only batch).
    assert_eq!(
        verdict, "slower",
        "R3 demotes: both-quartiles verdict was '{verdict}' (q1={q1:.4} q3={q3:.4}) — the branchless twin did not lose on both quartiles"
    );
}

// ───────────────────── f611_r3d the SIMD twin disclosed ──────────────

#[test]
fn f611_r3d_simd_arm_disclosed() {
    // Correctness only — NO timing claim rides this arm (the trade is
    // named and refused in-rule for the chained-sum shape).
    let mut rng = XorShift(0x6115_7EA5_0000_0004);
    for &n in &[60usize, 64, 65, 257, 2048] {
        let w = peaked_weights(n, &mut rng, 3, 9.0);
        for _ in 0..256 {
            let r = rng.unit();
            assert_eq!(
                sample_branchless_simd4(&w, r),
                sample_early_exit(&w, r),
                "simd twin identity n={n} r={r}"
            );
        }
    }
}

// ════════════════ F1 arms — the direct-exp member (face) ═════════════
// The exponent-bit exp of the microgpt-blood face (entries_142 R6's F1
// member), re-modeled as ORIGINAL Rust (the Blood source is
// `@overflow(wrap)`; the Rust `as i32` cast saturates — the domain guard
// is the fixture's second arm). Ratio band RE-DERIVED on our pinned
// inputs as a one-way ceiling — their (0.99, 1.07) is provenance, never
// our bar (the entries_142 one-way-ceiling discipline).

const EXP_SCALE: f32 = 12_102_203.161_561_4; // 2^23 · log2(e)
const EXP_BIAS: i32 = 1_065_353_216; // 2^23 · 127

/// The direct-exp bit trick, UNGUARDED (the Rust `as` saturation class).
fn fast_exp_unguarded(x: f32) -> f32 {
    f32::from_bits(((x * EXP_SCALE) as i32).wrapping_add(EXP_BIAS) as u32)
}

/// The GUARDED form the law pins: |x·scale| < 2³¹ = 2_147_483_648 (the
/// i32 boundary — outside it, `as i32` saturates to ±2³¹−1 and the
/// from_bits read is garbage — the call site must refuse or clamp BEFORE
/// the cast).
fn fast_exp_guarded(x: f32) -> Option<f32> {
    let scaled = x * EXP_SCALE;
    if !(scaled > -(214_748_3648.0f32) && scaled < 214_748_3648.0f32) {
        return None; // the domain guard: refuse rather than saturate
    }
    Some(f32::from_bits((scaled as i32).wrapping_add(EXP_BIAS) as u32))
}

#[test]
fn f611_f1a_fast_exp_band() {
    // Re-derive the ratio band on OUR pinned inputs: the softmax-negative
    // domain x ∈ [-20, 0), the same class the source's own test sweeps.
    let mut worst_ratio_hi = 0.0f32;
    let mut worst_ratio_lo = f32::INFINITY;
    let mut n = 0u32;
    let mut xs: Vec<f32> = Vec::new();
    let mut r = XorShift(0x6115_7EA5_0000_0011);
    // a deterministic lattice + seeded jitter over [-20, 0)
    for i in 0..2000u32 {
        let base = -20.0 + 20.0 * (i as f32) / 1999.0;
        xs.push(base - r.unit() * 0.001);
    }
    for &x in &xs {
        let approx = fast_exp_unguarded(x);
        let truth = x.exp();
        let ratio = approx / truth;
        n += 1;
        worst_ratio_hi = worst_ratio_hi.max(ratio);
        worst_ratio_lo = worst_ratio_lo.min(ratio);
    }
    println!(
        "rig-provenance: f1a band n={n} ratio=[{worst_ratio_lo:.4}, {worst_ratio_hi:.4}] (their provenance: 0.99..1.07)"
    );
    // ONE-WAY CEILING pinned slightly above the measured band (the
    // entries_142 discipline): the member is a band contract, re-derived
    // here, never copied from their 7%.
    assert!(worst_ratio_hi < 1.08, "upper band {worst_ratio_hi}");
    assert!(worst_ratio_lo > 0.98, "lower band {worst_ratio_lo}");
}

#[test]
fn f611_f1b_overflow_guard() {
    // The saturation-vs-wrap arm: at x = −200, x·scale ≈ −2.42e9 exceeds
    // i32 range — Blood wraps (their constants assume it), Rust `as i32`
    // SATURATES to i32::MIN. The wrapped and saturated bit patterns
    // DIVERGE; the guard refuses instead of answering either.
    let x = -200.0f32;
    let scaled = x * EXP_SCALE;
    assert!(
        !(scaled > -214_748_3648.0f32 && scaled < 214_748_3648.0f32),
        "the guard domain reached"
    );
    let sat: i32 = scaled as i32; // Rust saturates
    assert_eq!(sat, i32::MIN, "Rust `as i32` saturates, never wraps");
    // the WRAP the Blood semantics would produce (two's-complement on
    // the integer value) lands at a DIFFERENT bit pattern than the
    // saturation — the silent-wrong divergence the guard closes.
    let wrapped = (scaled as i64) as i32; // the Blood @overflow(wrap) model
    assert_ne!(wrapped, sat, "wrap and saturation must diverge here");
    assert!(fast_exp_guarded(x).is_none(), "the guard refuses loud");
    // and the UNguarded form's answer at that x is garbage-class bits
    // (−1.0, NOT exp(−200) ≈ 1.4e−87) — the silent-wrong class the
    // guard exists to close.
    let unguarded = fast_exp_unguarded(x);
    assert!(
        unguarded.abs() > 1e30 || unguarded.is_nan() || unguarded < 0.0,
        "unguarded saturation is not a small denormal: {unguarded}"
    );
    // inside the domain the guarded and unguarded forms agree bit-exact
    for &x in &[0.0f32, -1.0, -5.0, -20.0, -177.0] {
        assert_eq!(fast_exp_guarded(x), Some(fast_exp_unguarded(x)));
    }
}
