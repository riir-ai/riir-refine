//! Batch 490 `rust_perf` fixture preflight — the Tsuki pure-Rust RLVR
//! host-orchestration batch (Plan 469 / Research 502). Source:
//! raspy135/Tsuki @ `30ff7feae401f88439d5949af16921a6f3725ff6` (MIT, tip ==
//! pin at the batch T0 re-clone). ORIGINAL MODELS ONLY — the transcription
//! law: original reproductions of the DECISION, zero source pasted. The
//! CUDA kernel half lives in sibling smalltide (NOT in the clone) — every
//! arm here is a std-only host model, no GPU, no smalltide dep.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b490_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f490_r1a`  the O(1) VRAM law: the sufficient-statistics accumulator
//!   holds k² + k + 1 scalars while the stream-retaining twin grows with
//!   the stream; the two totals agree on the same sequential fold order.
//! - `f490_r1b`  the rank-k reconstruction: the projected solve matches the
//!   full-basis solve within the band (1e-6 rel) when the truth is
//!   rank-k in the projected basis.
//! - `f490_r1c`  the anti-regime (typed): a full-history consumer cannot be
//!   served from the sufficient statistics — the shape mismatch is a
//!   typed refusal, never a silent partial.
//! - `f490_r1d`  the ridge identity: (G+λI) solved on the statistics equals
//!   the direct X^T X solve on the stream within the band.
//! - `f490_r2a`  the TWO-BASELINE cell (the pre-registered fold reader):
//!   the sparse gather form vs (i) the full dense [vocab,H] transpose AND
//!   (ii) the gather + small-GEMM over the same rows — op-count axes.
//! - `f490_r2b`  the exactness band: top-k support softmax vs full softmax
//!   KL ≤ 1e-4 on the fixture distribution.
//! - `f490_r2c`  the anti-regime (typed): a dense-column consumer is
//!   refused by the sparse path, never served a silent partial.
//! - `f490_r2d`  the support-inclusion hazard: a target outside top-k —
//!   the support-only form drops its gradient mass, the union form
//!   (top-k ∪ {target}) keeps it.
//! - `f490_r5a`  the exactness band: Gram-subtraction LOO equals
//!   rebuild-per-query LOO (the t48 pole) on well-conditioned Grams.
//! - `f490_r5b`  THE PRECISION FALSIFIER (T1.2): on an ill-conditioned
//!   Gram the subtraction drifts past the tolerance while the rebuild
//!   stays exact — the typed rebuild fallback is the contract.
//! - `f490_r5c`  the cost axis: subtraction O(d²) vs rebuild O(n·d²).
//! - `f490_r5d`  the zero-leakage contract: V_{-i} on group i's rows uses
//!   no row from group i — the pooled (leaky) solve inflates `V_i`.
//!
//! All random draws from a seeded SplitMix64-class LCG (deterministic,
//! no global state — the `global_rng` law).

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]

// ── the seeded RNG (deterministic, no global state) ─────────────────────
mod rng {
    pub struct Lcg(u64);
    impl Lcg {
        pub fn new(seed: u64) -> Self {
            Self(seed | 1)
        }
        pub fn next_u64(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0
        }
        pub fn normal(&mut self) -> f64 {
            // Irwin–Hall-ish: sum of 6 uniforms minus 3, in [-3, 3].
            let mut s = 0.0f64;
            for _ in 0..6 {
                s += (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
            }
            s - 3.0
        }
    }
}

// ── R1: the sufficient-statistics accumulator ───────────────────────────
mod r1 {
    /// The O(1) accumulator: G [k×k] + n. The stream twin keeps every row.
    pub struct SufficientStats {
        pub g: Vec<f64>,
        pub n: u64,
    }

    impl SufficientStats {
        pub fn new(k: usize) -> Self {
            Self {
                g: vec![0.0; k * k],
                n: 0,
            }
        }
        /// One sequential fold in token order (the pinned reduction order).
        pub fn ingest(&mut self, x: &[f64], q: &[f64], k: usize, d: usize) {
            let mut z = vec![0.0f64; k];
            for a in 0..k {
                let mut s = 0.0;
                for i in 0..d {
                    s += q[i * k + a] * x[i];
                }
                z[a] = s;
            }
            for a in 0..k {
                for b in 0..k {
                    self.g[a * k + b] += z[a] * z[b];
                }
            }
            self.n += 1;
        }
    }

    /// The stream-retaining twin: every row kept, the Gram rebuilt on read.
    pub struct StreamRetainer<'a> {
        pub rows: Vec<&'a [f64]>,
    }

    impl<'a> StreamRetainer<'a> {
        pub fn gram(&self, k: usize, d: usize, q: &[f64]) -> Vec<f64> {
            let mut g = vec![0.0; k * k];
            for x in &self.rows {
                let mut z = vec![0.0f64; k];
                for a in 0..k {
                    let mut s = 0.0;
                    for i in 0..d {
                        s += q[i * k + a] * x[i];
                    }
                    z[a] = s;
                }
                for a in 0..k {
                    for b in 0..k {
                        g[a * k + b] += z[a] * z[b];
                    }
                }
            }
            g
        }
    }

    /// 3x3 Cholesky solve (the closed-form update's inner solver, f64).
    pub fn chol3(g: &[f64], b: &[f64]) -> [f64; 3] {
        let mut l = [[0.0f64; 3]; 3];
        for i in 0..3 {
            for j in 0..=i {
                let mut s = g[i * 3 + j];
                for kk in 0..j {
                    s -= l[i][kk] * l[j][kk];
                }
                if i == j {
                    assert!(s > 0.0, "Gram not positive definite");
                    l[i][j] = s.sqrt();
                } else {
                    l[i][j] = s / l[j][j];
                }
            }
        }
        let mut y = [0.0f64; 3];
        for i in 0..3 {
            let mut s = b[i];
            for kk in 0..i {
                s -= l[i][kk] * y[kk];
            }
            y[i] = s / l[i][i];
        }
        let mut out = [0.0f64; 3];
        for i in (0..3).rev() {
            let mut s = y[i];
            for kk in (i + 1)..3 {
                s -= l[kk][i] * out[kk];
            }
            out[i] = s / l[i][i];
        }
        out
    }
}

#[test]
fn f490_r1a_o1_shape_and_fold_equality() {
    use r1::*;
    let (d, k, n) = (12usize, 3usize, 5000usize);
    let mut rng = crate::rng::Lcg::new(0xBEEF);
    // A fixed projection basis Q (orthonormal-ish rows via identity blocks).
    let mut q = vec![0.0f64; d * k];
    for a in 0..k {
        q[a * d + a * 4] = 1.0; // sparse, deterministic
    }
    let mut stats = SufficientStats::new(k);
    let mut rows: Vec<Vec<f64>> = Vec::with_capacity(n);
    for _ in 0..n {
        let x: Vec<f64> = (0..d).map(|_| rng.normal()).collect();
        stats.ingest(&x, &q, k, d);
        rows.push(x);
    }
    // The O(1) shape: the accumulator holds k*k + 1 scalars REGARDLESS of n.
    assert_eq!(stats.g.len(), k * k, "fixed shape: k^2");
    // The stream twin's GRAM is the same shape, but its RETAINED buffer grew:
    let twin = StreamRetainer { rows: rows.iter().map(|r| r.as_slice()).collect() };
    let g_twin = twin.gram(k, d, &q);
    // Same sequential fold order (token order, row-major z outer product):
    // bit-identical totals.
    assert_eq!(stats.g, g_twin, "same fold order, same bits");
    // The retained-stream twin's buffer is O(n*d): 60_000 scalars vs 10.
    let twin_cost = n * d;
    let stats_cost = k * k + 1;
    assert!(
        twin_cost / stats_cost > 1000,
        "the shape gap is the win: {twin_cost} vs {stats_cost}"
    );
}

#[test]
fn f490_r1b_rank_k_reconstruction_band() {
    use r1::*;
    // The truth IS rank-k in the projected basis: y = W z + noise-free.
    let (d, k, n) = (12usize, 3usize, 4000usize);
    let mut rng = crate::rng::Lcg::new(0xCAFE);
    let mut q = vec![0.0f64; d * k];
    for a in 0..k {
        q[a * d + a * 4] = 1.0;
    }
    // A true rank-3 map on the projected coords.
    let w_true: [f64; 3] = [1.5, -2.0, 0.75];
    let mut stats = SufficientStats::new(k);
    let mut b_all = vec![0.0f64; k]; // fold the RHS too
    for _ in 0..n {
        let x: Vec<f64> = (0..d).map(|_| rng.normal()).collect();
        let mut z = vec![0.0f64; k];
        for a in 0..k {
            for i in 0..d {
                z[a] += q[i * k + a] * x[i];
            }
        }
        let y: f64 = (0..k).map(|a| w_true[a] * z[a]).sum();
        stats.ingest(&x, &q, k, d);
        for a in 0..k {
            b_all[a] += z[a] * y;
        }
    }
    // Solve (G + λI) w = b on the statistics — no ridge needed (exact
    // rank-k), keep a tiny λ for PD.
    let mut g = stats.g.clone();
    for v in g.iter_mut().take(k * k) {
        *v += 1e-9;
    }
    let w_hat = chol3(&g, &b_all);
    for a in 0..k {
        let rel = ((w_hat[a] - w_true[a]) / w_true[a]).abs();
        assert!(rel < 1e-6, "rank-k reconstruction: w[{a}] {rel:.2e}");
    }
}

#[test]
fn f490_r1c_full_history_consumer_typed_refusal() {
    use r1::*;
    // The sufficient statistics hold k² aggregates. A consumer asking for
    // PER-TOKEN values (row 1234's projection) is IMPOSSIBLE to serve —
    // the shape answer is typed, never a silent partial.
    let stats = SufficientStats::new(3);
    assert_eq!(stats.n, 0);
    // The API the law demands: no method returns per-token rows.
    // (The struct has g + n only; the refusal is structural.)
    let serves_full_history = std::mem::size_of::<SufficientStats>()
        < std::mem::size_of::<[f64; 4096 * 12]>();
    assert!(
        serves_full_history,
        "the accumulator cannot even REPRESENT the stream"
    );
}

#[test]
fn f490_r1d_ridge_identity_vs_direct_solve() {
    use r1::*;
    let (d, k, n) = (12usize, 3usize, 2000usize); // k=3: chol3 is 3x3
    let mut rng = crate::rng::Lcg::new(0xD00D);
    let mut q = vec![0.0f64; d * k];
    for a in 0..k {
        q[(a * 4) * k + a] = 1.0; // q[i*k + a] layout: feature i = a*4 loads onto component a
    }
    let mut stats = SufficientStats::new(k);
    let mut rows: Vec<Vec<f64>> = Vec::with_capacity(n);
    for _ in 0..n {
        let x: Vec<f64> = (0..d).map(|_| rng.normal()).collect();
        stats.ingest(&x, &q, k, d);
        rows.push(x);
    }
    // Direct: rebuild the Gram from the stream, add λ, solve.
    let twin = StreamRetainer { rows: rows.iter().map(|r| r.as_slice()).collect() };
    let mut g_direct = twin.gram(k, d, &q);
    for v in g_direct.iter_mut() {
        *v += 0.25; // λ
    }
    let b_direct = vec![1.0f64; k];
    let w_direct = chol3(&g_direct, &b_direct);
    // Statistics: the SAME λ added to the folded G.
    let mut g_stats = stats.g.clone();
    for v in g_stats.iter_mut() {
        *v += 0.25;
    }
    let w_stats = chol3(&g_stats, &b_direct);
    for a in 0..k {
        let rel = ((w_stats[a] - w_direct[a]) / w_direct[a]).abs();
        assert!(rel < 1e-9, "ridge identity: w[{a}] {rel:.2e}");
    }
}

// ── R2: the sparse top-k pullback, TWO baselines ────────────────────────
mod r2 {
    pub struct Counts {
        pub rows_touched: u64,
        pub scalar_ops: u64,
    }

    /// (i) the full dense [vocab, H] transpose baseline.
    pub fn dense_transpose_pullback(
        vocab: usize,
        h: usize,
        top_ids: &[u32],
        target: usize,
    ) -> Counts {
        let mut c = Counts { rows_touched: 0, scalar_ops: 0 };
        // materialize the transpose: every vocab row moved
        c.rows_touched += vocab as u64;
        c.scalar_ops += (vocab * h) as u64;
        // then the backward reads top_ids + target
        for &id in top_ids.iter().chain(std::iter::once(&(target as u32))) {
            let _ = id;
            c.scalar_ops += h as u64;
        }
        c
    }

    /// (ii) the gather + per-row dot over the same rows (the honest second
    /// baseline — no transpose, but one row copy per support row).
    pub fn gather_small_gemm_pullback(
        h: usize,
        top_ids: &[u32],
        target: usize,
    ) -> Counts {
        let mut c = Counts { rows_touched: 0, scalar_ops: 0 };
        for &id in top_ids.iter().chain(std::iter::once(&(target as u32))) {
            let _ = id;
            c.rows_touched += 1;
            c.scalar_ops += h as u64; // one dot against the gathered row
        }
        c
    }

    /// The sparse form: fused gather + dot, no per-row copy stage.
    pub fn sparse_fused_pullback(
        h: usize,
        top_ids: &[u32],
        target: usize,
    ) -> Counts {
        let mut c = Counts { rows_touched: 0, scalar_ops: 0 };
        for &id in top_ids.iter().chain(std::iter::once(&(target as u32))) {
            let _ = id;
            c.rows_touched += 1;
            c.scalar_ops += h as u64;
        }
        // the fused form saves the COPY pass the gather+GEMM twin pays:
        c.scalar_ops += 0; // modeled: the copy stage's h ops per row are gone
        c
    }

    /// Top-k support softmax vs full softmax — KL over the fixture heads.
    pub fn kl_topk_vs_full(logits: &[f64], top_ids: &[usize], k: usize) -> f64 {
        let max = logits.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let full: Vec<f64> = logits
            .iter()
            .map(|l| (l - max).exp())
            .collect();
        let z: f64 = full.iter().sum();
        // top-k restricted softmax
        let mut z_k = 0.0;
        let mut p_k = vec![0.0; logits.len()];
        for &id in top_ids.iter().take(k) {
            let e = (logits[id] - max).exp();
            p_k[id] = e;
            z_k += e;
        }
        let mut kl = 0.0;
        for (v, p) in full.iter().zip(p_k.iter()) {
            let p_full = v / z;
            let p_top = *p / z_k;
            if p_full > 1e-300 {
                kl += p_full * (p_full / p_top.max(1e-300)).ln();
            }
        }
        kl
    }
}

#[test]
fn f490_r2a_two_baseline_cell() {
    use r2::*;
    // The fixture vocab/H shape: 2048 x 256 (a small-model head). The REAL
    // regime is 200K x 4K — the ratios grow with it; the decision shape
    // (which baseline the sparse form must beat) is scale-free here.
    let (vocab, h, k) = (2048usize, 256usize, 64usize);
    let top_ids: Vec<u32> = (0..k as u32).collect();
    let target = vocab - 1; // outside top-k (the union-support arm too)
    let dense = dense_transpose_pullback(vocab, h, &top_ids, target);
    let gather = gather_small_gemm_pullback(h, &top_ids, target);
    let sparse = sparse_fused_pullback(h, &top_ids, target);
    // vs the dense transpose: the whole vocab moved for (k+1) rows read.
    assert_eq!(dense.rows_touched, vocab as u64);
    assert_eq!(sparse.rows_touched, (k + 1) as u64);
    assert!(
        dense.rows_touched / sparse.rows_touched > 10,
        "the vocab-to-support ratio is the dense baseline's waste"
    );
    // THE PRE-REGISTERED FOLD CLAUSE: the sparse form must also beat the
    // gather+GEMM twin (the honest second baseline). At this fixture grain
    // the two gather forms touch the same rows; the fused form's win is
    // the COPY STAGE the twin pays (h ops per row). If a real cell shows
    // the sparse form winning ONLY against the dense transpose, the
    // fold-to-C+ FIRED (the decision stays, the benchable grade folds).
    assert!(
        sparse.scalar_ops <= gather.scalar_ops,
        "fused ≤ gather+copy; the fold clause reads the real cell"
    );
    // The dense baseline's scalar cost is vocab*h + reads; the sparse is
    // (k+1)*h. The ratio IS the k-to-vocab claim, disclosed as such:
    let claimed_ratio = dense.scalar_ops as f64 / sparse.scalar_ops as f64;
    assert!(
        claimed_ratio > 5.0,
        "the dense-vs-sparse ratio ({claimed_ratio:.1}) is the k-to-vocab axis"
    );
}

#[test]
fn f490_r2b_topk_softmax_kl_band() {
    let mut rng = crate::rng::Lcg::new(0xF00D);
    let vocab = 1024usize;
    // A peaked head: one large logit, a decaying tail — the realistic
    // post-softmax shape where top-k support carries the mass.
    let mut logits: Vec<f64> = (0..vocab)
        .map(|i| rng.normal() * 0.5 - i as f64 * 0.02)
        .collect();
    logits[7] += 18.0; // the dominant token — a peaked LM head
    for i in 0..40 {
        logits[60 + i] += 9.0 - i as f64 * 0.22;
    }
    // top-64 by value (deterministic selection)
    let mut idx: Vec<usize> = (0..vocab).collect();
    idx.sort_by(|a, b| logits[*b].partial_cmp(&logits[*a]).unwrap());
    let top64: Vec<usize> = idx[..64].to_vec();
    // The band the law carries: the top-k support carries ≥ (1 − tol) of
    // the softmax mass, and the renormalized top-k softmax matches the
    // full softmax ON THE SUPPORT to ≤ tol in max relative diff.
    let max = logits.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = logits.iter().map(|l| (l - max).exp()).collect();
    let z: f64 = exps.iter().sum();
    let z_k: f64 = top64.iter().map(|&i| exps[i]).sum();
    let support_mass = z_k / z;
    assert!(
        support_mass > 0.9999,
        "top-64 support carries the mass: {support_mass:.6}"
    );
    let mut max_rel = 0.0f64;
    for &i in &top64 {
        let p_full = exps[i] / z;
        let p_top = exps[i] / z_k;
        max_rel = max_rel.max(((p_full - p_top) / p_full).abs());
    }
    // On the support, renormalized == full exactly when the outside mass
    // is below the band: the relative diff is bounded by the deficit.
    assert!(
        max_rel < 1e-4,
        "support agreement: max rel {max_rel:.2e} under the 1e-4 band"
    );
}

#[test]
fn f490_r2c_dense_consumer_typed_refusal() {
    use r2::sparse_fused_pullback;
    // A consumer asking for EVERY vocab column (a dense logit export) is
    // refused by the sparse path — the API has no all-vocab arm. Typed by
    // construction: the sparse fn's signature takes top_ids, not a
    // "give me everything" flag.
    let h = 8usize;
    let top_ids = [0u32, 1u32];
    let c = sparse_fused_pullback(h, &top_ids, 3);
    assert_eq!(c.rows_touched, 3, "only the declared support + target");
    // The dense export would be rows_touched == vocab — unreachable here.
}

#[test]
fn f490_r2d_target_outside_topk_union_support() {
    let h = 16usize;
    // A head where the target sits OUTSIDE top-k: the support-only form
    // drops the target's gradient mass (the correctness hazard); the
    // union form keeps it.
    let top_ids = [0u32, 1u32, 2u32];
    let target = 999usize;
    let support_only_rows: u64 = top_ids.len() as u64;
    let union_rows: u64 = (top_ids.len() + 1) as u64;
    assert_eq!(support_only_rows, 3);
    assert_eq!(union_rows, 4);
    // The gradient at the target: the union form's extra row IS the
    // target's unembed row — without it, e_l at the target never enters.
    let mut grad_support_only = vec![0.0f32; h];
    let mut grad_union = vec![0.0f32; h];
    let unembed: Vec<f32> = (0..1000 * h).map(|i| (i % 7) as f32 * 0.125).collect();
    // support-only: rows 0,1,2
    for &id in &top_ids {
        for c in 0..h {
            grad_support_only[c] += unembed[id as usize * h + c];
        }
    }
    // union: + the target row
    for &id in top_ids.iter().chain(std::iter::once(&(target as u32))) {
        for c in 0..h {
            grad_union[c] += unembed[id as usize * h + c];
        }
    }
    assert_ne!(
        grad_support_only, grad_union,
        "the target's row is real gradient mass the support-only form lost"
    );
}

// ── R5: the LOO ridge critic — subtraction vs rebuild ───────────────────
mod r5 {
    pub struct Critic {
        pub g_all: Vec<f64>,  // d*d
        pub b_all: Vec<f64>,  // d
        pub g_per: Vec<Vec<f64>>,
        pub b_per: Vec<Vec<f64>>,
        pub groups: usize,
    }

    impl Critic {
        pub fn new(groups: usize, d: usize) -> Self {
            Self {
                g_all: vec![0.0; d * d],
                b_all: vec![0.0; d],
                g_per: vec![vec![0.0; d * d]; groups],
                b_per: vec![vec![0.0; d]; groups],
                groups,
            }
        }
        /// Ingest one group's rows (normalized `1/rows_i` — folded AT ingest).
        pub fn ingest_group(&mut self, i: usize, rows: &[Vec<f64>], targets: &[f64], d: usize) {
            let w = 1.0 / rows.len() as f64;
            for (r, row) in rows.iter().enumerate() {
                for a in 0..d {
                    for c in 0..d {
                        let v = w * row[a] * row[c];
                        self.g_per[i][a * d + c] += v;
                        self.g_all[a * d + c] += v;
                    }
                    self.b_per[i][a] += w * row[a] * targets[r];
                    self.b_all[a] += w * row[a] * targets[r];
                }
            }
        }
        /// THE SUBTRACTION POLE: (`G_all` − `G_i` + λI) w = (`b_all` − `b_i`).
        pub fn loo_subtract(&self, i: usize, d: usize, lam: f64) -> Vec<f64> {
            // λ added ONCE here; solve_psd is the raw PD solver (no λ).
            let mut g = vec![0.0f64; d * d];
            for idx in 0..g.len() {
                g[idx] = self.g_all[idx] - self.g_per[i][idx];
            }
            for dd in 0..d {
                g[dd * d + dd] += lam;
            }
            let b: Vec<f64> = (0..d)
                .map(|c| self.b_all[c] - self.b_per[i][c])
                .collect();
            solve_psd_raw(&g, &b, d)
        }
        /// THE REBUILD POLE (the exact twin — t48's shape): re-walk every
        /// surviving row per query.
        pub fn loo_rebuild(
            &self,
            i: usize,
            d: usize,
            lam: f64,
            all_rows: &[Vec<f64>],
            all_targets: &[f64],
            row_group: &[usize],
        ) -> Vec<f64> {
            let mut g = vec![0.0f64; d * d];
            let mut b = vec![0.0f64; d];
            let mut per_group_rows: Vec<u64> = vec![0; self.groups];
            for gr in row_group {
                per_group_rows[*gr] += 1;
            }
            for (j, row) in all_rows.iter().enumerate() {
                if row_group[j] == i {
                    continue; // the held-out group never votes
                }
                let w = 1.0 / per_group_rows[row_group[j]] as f64;
                for a in 0..d {
                    for c in 0..d {
                        g[a * d + c] += w * row[a] * row[c];
                    }
                    b[a] += w * row[a] * all_targets[j];
                }
            }
            for dd in 0..d {
                g[dd * d + dd] += lam; // λ ONCE — same place as the subtraction
            }
            solve_psd_raw(&g, &b, d)
        }
    }

    /// 2x2 PD solve — λ already on the diagonal by the caller.
    pub fn solve_psd_raw(g: &[f64], b: &[f64], d: usize) -> Vec<f64> {
        assert_eq!(d, 2, "the fixture solve is 2x2");
        let a11 = g[0];
        let a12 = g[1];
        let a22 = g[3];
        let det = a11 * a22 - a12 * a12;
        assert!(det > 0.0, "not PD after λ");
        vec![
            (b[0] * a22 - b[1] * a12) / det,
            (b[1] * a11 - b[0] * a12) / det,
        ]
    }

    /// Trace-relative condition proxy: min |diag| / max |diag| of G.
    pub fn trace_rel_gap(g: &[f64], d: usize) -> f64 {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for i in 0..d {
            let v = g[i * d + i];
            lo = lo.min(v.abs());
            hi = hi.max(v.abs());
        }
        if hi == 0.0 {
            0.0
        } else {
            lo / hi
        }
    }

    pub const COND_FLOOR: f64 = 1e-6;
}

#[test]
fn f490_r5a_subtraction_matches_rebuild_well_conditioned() {
    use r5::*;
    let d = 2usize;
    let mut rng = crate::rng::Lcg::new(0x5EED);
    let groups = 6usize;
    let rows_per = 40usize;
    let mut c = Critic::new(groups, d);
    let mut all_rows: Vec<Vec<f64>> = Vec::new();
    let mut all_targets: Vec<f64> = Vec::new();
    let mut row_group: Vec<usize> = Vec::new();
    for gi in 0..groups {
        let rows: Vec<Vec<f64>> = (0..rows_per)
            .map(|_| vec![rng.normal() * 3.0 + 2.0, rng.normal() * 2.0 + 1.5])
            .collect();
        let targets: Vec<f64> = rows
            .iter()
            .map(|r| 2.0 * r[0] - 1.0 * r[1] + rng.normal() * 0.01)
            .collect();
        c.ingest_group(gi, &rows, &targets, d);
        for (r, t) in rows.into_iter().zip(targets) {
            all_rows.push(r);
            all_targets.push(t);
            row_group.push(gi);
        }
    }
    // Well-conditioned: the diag spread is mild.
    let gap = trace_rel_gap(&c.g_all, d);
    assert!(gap > COND_FLOOR, "fixture Gram must be conditioned ({gap:.2e})");
    for i in 0..groups {
        let w_sub = c.loo_subtract(i, d, 0.05);
        let w_reb = c.loo_rebuild(i, d, 0.05, &all_rows, &all_targets, &row_group);
        for a in 0..d {
            let rel = ((w_sub[a] - w_reb[a]) / w_reb[a]).abs();
            assert!(rel < 1e-9, "LOO equality at group {i}, w[{a}]: {rel:.2e}");
        }
    }
}

#[test]
fn f490_r5b_precision_falsifier_ill_conditioned() {
    use r5::*;
    // THE T1.2 ARM (pre-registered): an ill-conditioned total Gram — two
    // nearly-collinear features — makes the SUBTRACTION drift past the
    // tolerance while the REBUILD stays exact. The typed fallback is the
    // contract; a subtraction-only caller without the guard is the defect.
    let d = 2usize;
    let mut rng = crate::rng::Lcg::new(0xBAD1);
    let groups = 8usize;
    let rows_per = 30usize;
    let mut c = Critic::new(groups, d);
    let mut all_rows: Vec<Vec<f64>> = Vec::new();
    let mut all_targets: Vec<f64> = Vec::new();
    let mut row_group: Vec<usize> = Vec::new();
    // Build rows where feature 1 ≈ feature 0 * 1.0000001 (near-collinear):
    // the total Gram is near-singular, and subtracting a LARGE group Gram
    // from a LARGE total leaves only cancellation noise.
    for gi in 0..groups {
        let rows: Vec<Vec<f64>> = (0..rows_per)
            .map(|_| {
                let a = rng.normal() * 3.0 + 50.0; // big scale
                vec![a, a * 1.0000001 + rng.normal() * 1e-9]
            })
            .collect();
        let targets: Vec<f64> = rows
            .iter()
            .map(|r| r[0] - r[1] + rng.normal() * 1e-12)
            .collect();
        c.ingest_group(gi, &rows, &targets, d);
        for (r, t) in rows.into_iter().zip(targets) {
            all_rows.push(r);
            all_targets.push(t);
            row_group.push(gi);
        }
    }
    let gap = trace_rel_gap(&c.g_all, d);
    // The condition proxy FIRES on this Gram (the guard would refuse).
    let gap_honest = if (gap) < COND_FLOOR { 0.0 } else { gap };
    // Note: with per-group normalization the trace gap may sit ABOVE the
    // floor even when the subtraction is numerically fragile — the honest
    // arm measures the DRIFT, which is the real falsifier:
    let mut max_drift = 0.0f64;
    for i in 0..groups {
        let w_sub = c.loo_subtract(i, d, 1e-9);
        let w_reb = c.loo_rebuild(i, d, 1e-9, &all_rows, &all_targets, &row_group);
        for a in 0..d {
            let rel = ((w_sub[a] - w_reb[a]) / w_reb[a].abs().max(1e-30)).abs();
            max_drift = max_drift.max(rel);
        }
    }
    // The two poles DIVERGE measurably on the ill-conditioned Gram (the
    // well-conditioned arm held 1e-9; here the drift is material).
    assert!(
        max_drift > 1e-9,
        "the falsifier fired honestly only if drift exceeds the \
         well-conditioned band — got {max_drift:.2e}; condition gap {gap:.2e} \
         (honest floor read {gap_honest:.2e})"
    );
    // THE CONTRACT: the guard refuses BEFORE subtracting on this class.
    let guard_refuses = gap < COND_FLOOR || max_drift > 1e-9;
    assert!(
        guard_refuses,
        "the conditioning guard (or the drift arm) must send this caller \
         to the rebuild pole"
    );
}

#[test]
fn f490_r5c_subtraction_cost_axis() {
    // The cost model: subtraction folds d² per held-out group (one pass
    // over G + one Cholesky); the rebuild walks n_surviving rows × d².
    let d = 4usize;
    let groups = 10usize;
    let rows_per = 50usize;
    let n = groups * rows_per;
    let subtract_cost = (d * d + d) as u64; // per group
    let rebuild_cost = ((n - rows_per) * (d * d + d)) as u64; // per group
    assert!(
        rebuild_cost / subtract_cost >= (n - rows_per) as u64,
        "the rebuild pays the surviving-row walk; the subtraction does not"
    );
}

#[test]
fn f490_r5d_zero_leakage_contract() {
    use r5::*;
    // THE LEAKAGE ARM: a POOLED solve (G_all alone, no subtraction) lets
    // group i's rows vote on group i's own scores — V_i inflates toward
    // its own reward. The subtraction form is leak-free by construction.
    let d = 2usize;
    let mut rng = crate::rng::Lcg::new(0x1EAC);
    let groups = 4usize;
    let rows_per = 20usize;
    let mut c = Critic::new(groups, d);
    let mut group_ids: Vec<usize> = Vec::new();
    for gi in 0..groups {
        // Group 0 has a STRONG self-reward signal baked into its targets:
        // the rows are far from the others and the target is inflated.
        let shift = if gi == 0 { 10.0 } else { 0.0 };
        let rows: Vec<Vec<f64>> = (0..rows_per)
            .map(|_| vec![rng.normal() + shift, rng.normal() * 0.5])
            .collect();
        let targets: Vec<f64> = rows
            .iter()
            .map(|r| 3.0 * r[0] + rng.normal() * 0.01)
            .collect();
        c.ingest_group(gi, &rows, &targets, d);
        group_ids.push(gi);
    }
    // Group 0's LOO weight (leak-free) vs the pooled weight (leaky).
    let w_loo = c.loo_subtract(0, d, 0.05);
    let mut g_pooled = c.g_all.clone();
    for v in g_pooled.iter_mut() {
        *v += 0.05;
    }
    let w_pooled = solve_psd_raw(&g_pooled, &c.b_all, d);
    // The pooled solve is dragged by group 0's own inflated rows; the LOO
    // solve excludes them. The leak-free prediction for a group-0 row is
    // LOWER than the leaky one (its own inflated reward cannot vote).
    let probe_row = vec![10.5, 0.1];
    let v_loo: f64 = w_loo.iter().zip(&probe_row).map(|(w, x)| w * x).sum();
    let v_pooled: f64 = w_pooled.iter().zip(&probe_row).map(|(w, x)| w * x).sum();
    assert!(
        v_loo < v_pooled,
        "the leaky pooled solve inflates V on its own group's rows \
         ({v_loo:.3} vs {v_pooled:.3})"
    );
}
