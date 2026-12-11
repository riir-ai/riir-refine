//! Batch 490 — the Tsuki pure-Rust RLVR host-orchestration transcription
//! (Plan 469 / Research 502). THREE own `rust_perf` rules from
//! raspy135/Tsuki @ `30ff7feae401f88439d5949af16921a6f3725ff6` (MIT, tip ==
//! pin verified 2026-12-11 at the batch T0 re-clone — 21 commits, tip
//! unmoved since the verdict, two-pin diff EMPTY, no re-pin owed; the
//! mineable surface is HOST ORCHESTRATION ONLY — the CUDA tap/VJP kernels
//! live in sibling smalltide, NOT in the clone, disclosed; the `tsuki/`
//! Python mirror stays excluded).
//!
//! The corpus's FIRST training-loop host-orchestration cluster: the
//! streaming-statistics family (R1), the sparse-pullback family (R2), and
//! the closed-form-critic family (R5). Faces: the anti-loop tiered-
//! escalation face on `degenerate-output-invalidates-throughput-claim`
//! (`entries_84`) and the env-cleared-minimal-env spawn face on the sec
//! corpus's B373 `external-helper-config-pinned-invocation` (landed there,
//! count-neutral on this corpus); R4 (f32-side-branch eval fidelity) faces
//! on `entries_gpu_04`'s side-branch family in the `kernel_opt` corpus.
//!
//! NOTHING INVENTED: every quote read at the pinned clone this session
//! (`dream.rs`, `pullback.rs`, `store.rs`, `verifiers.rs`, `self_distill.rs`,
//! `collect.rs`, `scheduler.rs`, `probe_loop.rs`, `chat_template.rs`,
//! `distiller.rs` — the Phase-0b residue reads; the corrections of record
//! live in Research 502's D2/D4 rows). ORIGINAL fixtures: `b490_perf`.
//! NOT transferable: the NVFP4 / Top-8-MoE / hyper-connection VJP
//! specifics, the CUDA kernels, absolute tok/s (their silicon, single-seed
//! — provenance never bars, never quoted as our magnitude).
//!
//! RENUMBER DISCLOSURE (the first-allocation law): `entries_150` was
//! allocated FIRST by Batch 491 (the forge window-pool lane, origin
//! 9a62e023) while this batch was in flight — this file renumbers 150→151,
//! the fn `b490_rules` → `b490_tsuki_rules`, every citing site moved in the
//! same commit (the numbering-gate law).
//!
//! Fixture: `fixtures/b490_perf_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: fixed-shape sufficient statistics over the stored stream ────────
//
// Fixture arms (b490_perf_fixtures.rs): (a) f490_r1a the O(1) VRAM law —
// the sufficient-statistics accumulator holds k² + d_out·k + k scalars
// while the stream-retaining twin grows O(n·d_in); the totals agree
// bit-for-bit on the SAME fold order (both sequential in token order per
// Issue 940); (b) f490_r1b the rank-k reconstruction — the projected basis
// reproduces the full-basis ridge solve to the stated band (1e-6 rel) when
// the downstream need is rank-k; (c) f490_r1c the anti-regime — a
// full-history consumer (per-token logprobs) is IMPOSSIBLE to serve from
// the sufficient statistics (the shape answer is typed, never guessed);
// (d) f490_r1d the ridge solve equality — (G+λI)C^T = R^T solved on the
// sufficient statistics equals the direct X^T-X form solve on the stream
// within the band.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b490_tsuki_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "fixed-shape-sufficient-statistics-over-stored-stream".to_string(),
            name: "a streaming pipeline whose downstream need is a RANK-k closed-form update (ridge/Woodbury solve per target) must accumulate FIXED-SHAPE per-target sufficient statistics (the projected Gram G [k×k], the projected right-hand side R [d_out×k], in a projection basis Q fixed before the stream) instead of retaining the token stream or the full X^T X — the accumulator is O(k² + d_out·k) regardless of stream length, the retained-stream twin is O(n·d_in), and the two solve the SAME equation to within the projection band; the statistics are folded in one sequential pass in token order (a fixed reduction order, Issue-940 class) and the solve happens once at the end — never a per-token re-solve; when the consumer needs the FULL history (per-token quantities, replay buffers, anything beyond the rank-k projection) the sufficient statistics cannot serve it and the stream must be kept — the shape mismatch is the anti-regime, decided at design time, never discovered at solve time".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (retain-then-reduce): the pass stores every
// token's features because "the solve needs them later", and the
// peak buffer grows with the stream — the 3.1 GB/seq class.
struct Trainer<'a> {
    stream: Vec<&'a [f32]>, // EVERY token row retained: n * d_in f32
    targets: Vec<&'a [f32]>,
}

impl<'a> Trainer<'a> {
    // The solve re-reads the whole stream and builds X^T X per target
    // — O(n * d_in) memory held for the WHOLE training pass, plus a
    // second full pass per solve.
    fn solve_ridge(&self, lam: f32, d_in: usize, k: usize) -> Vec<f32> {
        let mut g = vec![0.0f32; d_in * d_in];
        for x in &self.stream {
            for i in 0..d_in {
                for j in 0..d_in {
                    g[i * d_in + j] += x[i] * x[j];
                }
            }
        }
        for v in &mut g {
            *v += lam;
        }
        solve(&g, self.targets /* ... */)
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: the downstream need is declared FIRST (rank-k closed-form
// update per target). One projection Q [d_in, k] (fixed before the
// stream) reduces every token to k dims; the pass folds ONLY the
// sufficient statistics — G [k×k], R [d_out×k], and the scalar count —
// in ONE sequential pass in token order. The accumulator is
// k*k + d_out*k + k scalars REGARDLESS of stream length; the solve
// happens once at the end, never per token.
struct Trainer {
    g: Vec<f32>,      // k * k, the projected Gram — fixed shape
    r: Vec<f32>,      // d_out * k, the projected RHS — fixed shape
    n: u64,           // the token count (one scalar)
}

impl Trainer {
    fn ingest_token(&mut self, x: &[f32], q: &[f32], k: usize, d_in: usize) {
        // project once: z = Q^T x (k scalars) — then fold. No per-token
        // retention: the row dies here.
        let mut z = vec![0.0f32; k];
        for a in 0..k {
            let mut s = 0.0f32;
            for i in 0..d_in {
                s += q[i * k + a] * x[i]; // sequential in token order
            }
            z[a] = s;
        }
        for a in 0..k {
            for b in 0..k {
                self.g[a * k + b] += z[a] * z[b]; // the fold IS the pass
            }
        }
        self.n += 1;
    }

    // O(1) in stream length: the solve reads ONLY the statistics.
    fn solve_ridge(&self, lam: f32, k: usize) -> Vec<f32> {
        let mut g = self.g.clone();
        for v in &mut g {
            *v += lam;
        }
        solve(&g, k)
    }
}
"#.to_string(),
            context_notes: Some("Grade B−, suggestion-only NotBenchable-by-domain (the win metric is training-pass VRAM — O(k²+d_out·k) vs O(n·d_in) — a shape property asserted by the fixture, never a microbench ratio; the Batch-136 annotation class). SOURCE (raspy135/Tsuki @ 30ff7feae401f88439d5949af16921a6f3725ff6, MIT, tip == pin verified at the batch T0 re-clone 2026-12-11 — 21 commits, two-pin diff EMPTY, no re-pin owed; the mineable surface is host orchestration ONLY — the CUDA tap/VJP kernels live in sibling smalltide, NOT in the clone, disclosed; quotes byte-verified at the pin): src/dream.rs:1273 verbatim '// Allocate O(1)-depth reusable GPU streaming scratch (~75 MiB total regardless of model depth!)' — the pre-allocated fixed-shape buffers (max_chunk*q_dim, h, max_g_cols, max_seq_rows — dream.rs:1275-1286) sized to the CHUNK shape, never to depth; the README's measured '+242–274 MiB flat from 30K→500K tokens (O(1) in tokens; +0.60 GiB on a 30B)' source-reported (their silicon, provenance never bars, never our magnitude); the Stage-2B solve is ONE closed-form solve per target at stream end — the Woodbury ridge `(G+λI)C^T = R^T` via f64 Cholesky (dream.rs:2361 `cholesky_solve(&g, &r_mat, k, ts.out_f)`) + the exact cyclic-Jacobi Eckart-Young SVD preserving 'exact Canary null-space orthogonality A @ U0 = 0' (dream.rs:2206 'STAGE 2B: On-GPU Oversampled Woodbury (k_work -> Exact Jacobi SVD rank-r!)'); NO Adam anywhere — the closed-form update REPLACES the optimizer-state family (three momentum/variance buffers per parameter), which is where the O(1)-in-tokens win actually lands. THE LAW IS THE DECLARATION ORDER: the downstream need is declared FIRST (rank-k per-target update), the projection basis Q is fixed BEFORE the stream, then the accumulator's shape is derivable — the incumbent retains-then-reduces because the need was never stated. THE FOLD ORDER IS REDUCTION-PINNED: one sequential pass in token order (the katgpt-rs Issue-940 class — any crossing of a sync/replay boundary pins the fold; a training pass feeding a quorum-attested checkpoint DOES cross one). THE SVD IS PART OF THE CLAIM ONLY AS A CONSUMER: the Eckart-Young rank-r compression rides the same sufficient statistics; the corpus's spectral rank core (katgpt-rs lattice_census, riir-infer Issue 1321's consumed Jacobi core) is the modelless sibling — cited, never re-owned. ⛔ DEDUP (T1.1 re-run at landing HEAD 59364826, 3+ vocabularies — woodbury|null.?space, sketch.?basis|sufficient.?stat, streaming scratch|fixed-shape|sufficient statistics, O(1).depth|O(1) in tokens): woodbury → entries_gpu_06 ONLY (the Newton-Schulz null-space iteration — a DIFFERENT mechanism: iteration-level divergence from format noise in a Gram's spectrum vs THIS closed-form solve over fixed-shape statistics — compose-cite, never merge; the null-space half of R1's citation is their projection-consumption axis); sketch.?basis|sufficient.?stat → ZERO owners (the corpus has no streaming-sufficient-statistics rule; entries_03/23/04's hits are distance/float families, read at the verdict); fixed-shape bounded buffers are entries_06's POOL axis (runtime reuse) — THIS is the pass-level statistics SHAPE law (what the pass retains), adjacent-distinct: a pool recycles a bounded set of scratch buffers; the sufficient statistics bound what the ALGORITHM retains. REGIME: streaming training/distillation passes whose per-target downstream need is a rank-k closed-form update (ridge/Woodbury/normal-equations families); RLVR/GRPO-class trainers accumulating per-target Grams; log-stream reducers feeding one final solve. ANTI-REGIMES: full-history consumers (per-token logprobs, replay buffers, per-position diagnostics — the sufficient statistics CANNOT serve them, the stream must be kept, the mismatch is a design-time decision); needs beyond the projection band (a rank-k projection cannot reconstruct what Q discards — the band is declared with the basis); per-token re-solve callers (the solve happens once at stream end; a per-token re-solve is a different defect class — the recomputation family's, not this law's); reduction-order-unpinned crossing consumers where the fold order matters and the pass is multi-threaded (the pin IS the contract). COMPOSE (T1 dedup): entries_gpu_06 Newton-Schulz (the iteration-robustness sibling at the solve-consumption end — compose at the trainer); entries_06 bounded-batch-buffer-pool (the buffer-reuse mechanics — compose: the statistics ARE the bounded shape, the pool recycles the scratch); katgpt-rs Issue-940 (the fold-order law this rule carries). NOT transferable: the CUDA kernels (smalltide), the NVFP4/MoE specifics, absolute MiB numbers (their silicon). RENUMBERED 150→151 (entries_150 was allocated first by Batch 491 while this batch was in flight — the first-allocation law, every citing site moved same-commit). Fixture: fixtures/b490_perf_fixtures.rs f490_r1a-r1d. Plan 469 / Research 502 R1 (verdict gate d3ff61e3 round-2 AGREE; the Phase-0b corrections of record: the smalltide path-dep disclosure, the D2/D4 store-reader corrections). Batch 490 / Plan 469 / Research 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
// ── R2: sparse top-k pullback over the dense vocab transpose ────────────
//
// Fixture arms: (a) f490_r2a the two-baseline cell — the sparse gather +
// small-GEMM form vs BOTH baselines (the full dense [vocab,H] transpose
// AND the gather + per-row dot over the same top-k rows) at the vocab/H
// shape; the pre-registered fold-to-C+ clause reads the verdict HERE;
// (b) f490_r2b the exactness band — top-k support softmax vs full softmax
// KL ≤ 1e-4 on the fixture distribution; (c) f490_r2c the anti-regime —
// a consumer needing EVERY vocab column (a dense logit readback) is
// refused typed by the sparse form (the shape answer, never a silent
// fallback); (d) f490_r2d the support-inclusion hazard — a target outside
// top-k drops its gradient mass; the rule carries the union-support fix
// (top-k ∪ {target}) as the correctness clause.
        PerfRule {
            rule_id: "sparse-top-k-pullback-over-dense-vocab-transpose".to_string(),
            name: "a backward/pullback pass over a huge-vocab head (200K-class) whose per-row need is the gradient at a HANDFUL of positions (the top-k support the forward already computed, plus the target) must gather the k+1 unembed rows it actually touches and run the small dot/GEMM against them — never materialize or stream the full [vocab, H] transpose, whose cost scales with the vocab the consumer does not read; the two honest baselines are the full dense transpose AND the gather + small-GEMM over the same rows, and the sparse form is claimed only where it beats BOTH (a win against the dense baseline alone measures the k-to-vocab ratio, not the technique — the pre-registered fold clause); exactness is declared as the top-k support band (softmax over top-k vs full softmax KL ≤ the stated tolerance) and the TARGET ROW IS ALWAYS GATHERED even when it sits outside top-k, or the gradient at the true next-token silently vanishes; a consumer that genuinely needs every vocab column (a dense logit export) is refused typed by the sparse path, never served a silent partial".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (dense-transpose pullback): to push the
// head gradient back through the unembed, the pass builds the
// FULL [vocab, H] transpose (or iterates every vocab row) and
// pays the whole vocab for the handful of rows the gradient
// actually touches.
fn pullback_dense(unembed: &[f32], vocab: usize, h: usize,
                  top_ids: &[u32], grad_out: &mut [f32]) {
    // materialize the transpose: vocab * H f32 — 200K * 4K = 3.2 GB
    let mut t = vec![0.0f32; vocab * h];
    for v in 0..vocab {
        for c in 0..h {
            t[c * vocab + v] = unembed[v * h + c];
        }
    }
    // then the backward reads... only the top-k rows it gathered:
    for &id in top_ids {
        for c in 0..h {
            grad_out[c] += t[id * h + c];
        }
    }
    // the 199,900 rows nobody read were streamed and transposed anyway.
}
"#.to_string(),
            fixed_code: r#"// FIXED: gather only the rows the gradient touches — the top-k
// support the forward already computed (the ids ride the forward's
// own top-k output, zero extra scan) PLUS the target row (always,
// even outside top-k — the gradient at the true next-token cannot
// vanish), then the small dot/GEMM against those rows. The vocab
// the consumer does not read is never touched.
fn pullback_sparse(unembed: &[f32], h: usize,
                   top_ids: &[u32], k: usize, target: usize,
                   grad_out: &mut [f32]) {
    // union support: top-k ∪ {target} — the correctness clause.
    for &id in top_ids.iter().take(k).chain(std::iter::once(&target as _)) {
        let row = &unembed[id * h..(id + 1) * h]; // ONE row, gathered
        for c in 0..h {
            grad_out[c] += row[c]; // the small GEMM against k+1 rows
        }
    }
}
"#.to_string(),
            context_notes: Some("Grade B− BENCHABLE-shaped with the pre-registered fold clause, suggestion-only NotBenchable until a consumer cell runs (the rule's own honest-claim posture: benchable-SHAPED, not benchable-YET) (the two-baseline discipline: the sparse form is claimed only where it beats BOTH the full dense transpose AND the gather + small-GEMM-per-row twin; a win against the dense baseline alone measures the k-to-vocab ratio ~ the technique, so the fold-to-C+ fires and the rule stays a decision-content row). SOURCE (raspy135/Tsuki @ 30ff7feae401f88439d5949af16921a6f3725ff6, MIT, tip == pin at the T0 re-clone): src/pullback.rs:1-5 verbatim 'Exact zero-backprop analytical pullback in pure Rust: logits -> softcap -> Top-64 sparse unembed -> final RMSNorm -> BlockAttentionResidual (Coda Block 4).' + 'Uses Top-64 sparse softmax rows of `model.llm.unembed.weight` in Host RAM (> 0.9999 cosine exact, 3,000x faster than dense 200K-vocab transpose matmul, zero extra GPU VRAM!)' — the 3000x is SOURCE-REPORTED (their silicon, the k-to-vocab ratio dominating; never our magnitude, never the claim); compute_pullback_from_gpu_top64 (pullback.rs:350+) reads ONLY the top-64 rows per position (ti_sl/tp_sl/tl_sl slices at :393-395) — the forward's own top-k output carries the support ids, zero extra scan; the distill twin (compute_distill_pullback_from_gpu_top64 :535+) unions top64(student) ∪ top64(teacher) — the top-k ∪ {target} union-support correctness clause THIS rule generalizes; the Qwen4 arms (:790+, :877+) same shape. THE TARGET-ROW HAZARD IS THE RULE'S OWN CORRECTNESS CLAUSE (found reading the body, not the header): a pullback that gathers ONLY top-k drops the gradient mass at a target outside top-k — the source's distill union is the fix's shape; the fixture pins a target-outside-top-k arm where the support-only form loses the target's gradient and the union form keeps it. THE EXACTNESS BAND: '> 0.9999 cosine exact' is the header's own contract; the rule declares the general form — softmax over top-k vs full softmax KL ≤ the stated tolerance (1e-4-class at the fixture distribution), carried as the band, never as bit-identity. ⛔ DEDUP (T1.1 at landing HEAD, vocabularies unembed|sparse.?pullback, top.?k.*gather|gather.*rows, vocab.*transpose, dense.*baseline): ZERO owners — no corpus rule owns the huge-vocab sparse-support pullback axis; the gather-dont-scan genus has io-family members (entries_04 unaligned-word-load, entries_34 gather LUT) but none owns the vocab-head backward shape; the R2 fold clause is the honest-claim gate. REGIME: huge-vocab LM-head backward/pullback passes (training-side gradient assembly, distill teacher-pullback, per-position attribution) where the forward already computed top-k; any [huge-dim, H] head whose backward touches a handful of rows. ANTI-REGIMES: consumers needing every vocab column (dense logit export, full-softmax KL eval over the vocab, sampling over the whole distribution — the sparse path refuses typed, never serves a silent partial); vocab-small heads (the transpose IS cheap — the shape gate); a consumer that cannot declare its support before the gather (the ids must ride the forward's own top-k output — re-scanning the vocab to FIND the support is the dense cost again). COMPOSE: entries_34 gather-class (the LUT-gather io mechanics — compose at the gather); the distill-pullback twin in riir-train lanes (the lane intel axis). NOT transferable: the softcap/NVFP4 specifics, the 3000x number. Fixture: fixtures/b490_perf_fixtures.rs f490_r2a-r2d (the two-baseline cell is the pre-registered fold reader). Plan 469 / Research 502 R2 (verdict round-2: the TWO-baseline cell added; fold-to-C+ pre-registered). Batch 490 / Plan 469 / Research 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
// ── R5: the O(1)-update pole of the LOO ridge critic ────────────────────
//
// Fixture arms: (a) f490_r5a the exactness band — Gram-subtraction LOO
// equals rebuild-per-query LOO (tests/t48_gp_acquisition_ab.rs:136's
// pole) within the stated tolerance on WELL-CONDITIONED Grams; (b)
// f490_r5b the precision falsifier — on an ILL-CONDITIONED full Gram the
// subtraction drifts past the tolerance while the rebuild stays exact;
// the arm is the rule's own falsifier (T1.2): a caller whose Gram is
// near-singular must REBUILD, the subtraction is the O(1) pole only
// where the conditioning holds; (c) f490_r5c the cost axis — the
// subtraction is O(d²) per query vs the rebuild's O(n·d²); (d) f490_r5d
// the zero-leakage contract — V_{-i} on trajectory i's own rows uses NO
// row from trajectory i (the leakage the subtraction exists to kill).
        PerfRule {
            rule_id: "loo-ridge-critic-gram-subtraction".to_string(),
            name: "an exact leave-one-out ridge solve over GROUPED rows (per-trajectory critic scores where row i's own group must not vote on it) is computed from per-group sufficient statistics by SUBTRACTION — keep the per-group Gram G_i and RHS b_i alongside the totals G_all, b_all, and each LOO system is (G_all − G_i + λI) w = (b_all − b_i), one O(d²) subtraction + one Cholesky per held-out group, never a rebuild-per-group second pass over the surviving rows — BUT the subtraction is exact only where the Gram is conditioned: on a near-singular full Gram the per-group subtraction loses digits the rebuild keeps, so the rule carries its own falsifier — a caller whose Gram conditioning is unknown or known-ill pins a conditioning check and falls back to the rebuild-per-query pole (the exact twin), typed, never silent; and the normalized-per-group weighting (each group's rows enter at 1/rows_i) is part of the statistics, folded at ingest — not patched into the solve".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// THE REBUILD POLE (exact, O(n·d²) per query): every held-out
// group re-walks every SURVIVING row to rebuild its Gram — the
// leakage-free critic pays a second full pass per group.
fn loo_critic_rebuild(rows: &[Row], d: usize, lam: f32) -> Vec<f32> {
    let mut preds = Vec::with_capacity(rows.len());
    for i in 0..rows.len() {
        // rebuild from scratch WITHOUT group i's rows:
        let mut g = vec![0.0f32; d * d];
        let mut b = vec![0.0f32; d];
        for (j, r) in rows.iter().enumerate() {
            if r.group == rows[i].group {
                continue; // the held-out group's rows never vote
            }
            let w = 1.0 / r.group_rows as f32; // normalize per group
            for a in 0..d {
                for c in 0..d {
                    g[a * d + c] += w * r.feat[a] * r.feat[c];
                }
                b[a] += w * r.feat[a] * r.target;
            }
        }
        for v in &mut g {
            *v += lam;
        }
        let wi = solve(&g, &b, d);
        preds.push(dot(&rows[i].feat, &wi, d));
    }
    preds
}
// n groups × the surviving-row walk = the quadratic-in-groups cost.
"#.to_string(),
            fixed_code: r#"// FIXED: keep the per-group statistics at ingest; every LOO system
// is a SUBTRACTION from the totals — one O(d²) pass + one Cholesky
// per held-out group. The conditioning guard is part of the contract:
// a near-singular total Gram must REBUILD (the exact pole), typed.
struct LooCritic {
    g_all: Vec<f64>,     // d*d — the total Gram
    b_all: Vec<f64>,     // d — the total RHS
    g_per: Vec<Vec<f64>>, // per-group Gram (kept at ingest)
    b_per: Vec<Vec<f64>>, // per-group RHS
}

impl LooCritic {
    fn loo_solve(&self, i: usize, d: usize, lam: f64) -> Option<Vec<f32>> {
        // THE FALSIFIER'S GUARD: subtraction is exact only on a
        // conditioned Gram. The trace-relative condition proxy is the
        // cheapest honest check; past it, REBUILD (typed, not silent).
        let cond_ok = trace_rel_gap(&self.g_all, d) > COND_FLOOR;
        if !cond_ok {
            return None; // caller rebuilds via the exact pole
        }
        let mut g = vec![0.0f32; d * d];
        for idx in 0..g.len() {
            g[idx] = (self.g_all[idx] - self.g_per[i][idx]) as f32;
        }
        for dd in 0..d {
            g[dd * d + dd] += lam as f32;
        }
        let b: Vec<f32> = (0..d)
            .map(|c| (self.b_all[c] - self.b_per[i][c]) as f32)
            .collect();
        Some(solve(&g, &b, d)) // O(d²) subtract + one Cholesky
    }
}
"#.to_string(),
            context_notes: Some("Grade C+, suggestion-only NotBenchable-by-domain consumer-thin (the win metric is solve COST — O(d²)-per-group subtraction vs the rebuild's O(n·d²) walk-per-group — and the leakage contract; no production consumer in THIS tree exercises the shape yet, the Batch-136 annotation class; the pre-registered face-fallback is DISCHARGED NOT-FIRED: the T1.1 re-run found the LOO-exactness class owned at the REBUILD pole, the O(1)-update pole unowned). SOURCE (raspy135/Tsuki @ 30ff7feae401f88439d5949af16921a6f3725ff6, MIT, tip == pin at the T0 re-clone): src/dream.rs:459-462 verbatim 'Exact Leave-One-Trajectory-Out (LOO) Closed-Form Ridge Value Critic on sketched `final_normed` + `[1, t/T, (t/T)^2, H_t]`.' / 'Uses per-trajectory Gram subtraction `G_loo = G_all - G_i`, `b_loo = b_all - b_i` so each trajectory's predictions `V_{-i}(s_{i,t})` have ZERO self-reward leakage while sharing the other siblings in its prompt group!' — fit_and_eval_loo_ridge_critic (dream.rs:463-531): per-group Gram G_i folded at ingest via one f32 matmul_at_b_add per group converted to f64 (:479-487), the per-group weight 1/rows_i folded AT INGEST (:477 'normalized to equal weight per trajectory'), the LOO system (G_all − G_i + λI)w = (b_all − b_i) (:504), λ scaled by the held-out trace (λ = lambda_mult · max(trace(G_loo)/d, 1e-4), :506-511), one cholesky_solve per group (:524). THE MANDATORY CITES (verdict round-1 dedup pass, coordinator-verified): the LOO-EXACTNESS class is owned at the REBUILD-PER-QUERY pole by OUR OWN tests/t48_gp_acquisition_ab.rs:136-152 `loo_sigmas` — 'Leave-one-out σ² for every labeled pair. Deterministic (fixed iteration order; rebuild-per-query keeps the training set exact)' — the twin the subtraction must MATCH (the T1.2 precision arm's oracle) and the pole a caller falls back to; the Sherman-Morrison logdet slate arm (src/draft/set_rerank.rs:22 'diversity (exact marginal log-det gain via Sherman-Morrison on the dual Gram)') is a DIFFERENT problem (set-selection diversity, not held-out exclusion) — compose-cite, never merge. ⛔ THE PRECISION FALSIFIER IS THE RULE'S OWN (T1.2, pre-registered at the verdict): Gram subtraction on an ILL-CONDITIONED full Gram loses the digits the rebuild keeps — the fixture arms a near-singular Gram where the subtraction drifts past the tolerance while the rebuild stays exact, and the rule carries the typed fallback (conditioning check → rebuild pole); a subtraction-only rule with no guard is the defect class. THE ZERO-LEAKAGE CONTRACT: V_{-i} on group i's own rows uses NO row from group i (the subtraction kills the self-reward leakage structurally — the fixture pins the leakage arm: a pooled solve that includes group i reads its own reward and inflates V_i). REGIME: grouped-row ridge critics (per-trajectory/per-session/per-user held-out scoring), credit-assignment surfaces needing exact LOO at group grain, any closed-form solve whose held-out systems differ by ONE known group's contribution. ANTI-REGIMES: unknown or known-ill conditioning (the rebuild pole, typed); ungrouped LOO at row grain where each held-out row's contribution is rank-1 (Sherman-Morrison rank-1 updates are THAT pole's cheap form — cite, different granularity); streaming consumers whose totals change BETWEEN solves (the statistics are solve-time-frozen; a moving-total caller re-folds). COMPOSE: tests/t48_gp_acquisition_ab.rs loo_sigmas (the rebuild pole + the exactness oracle — the twin); src/draft/set_rerank.rs Sherman-Morrison (the set-selection sibling — compose-cite); katgpt-rs Issue-940 (the fold-order law at ingest). NOT transferable: the sketched-feature specifics, the ROC-AUC diagnostic. Fixture: fixtures/b490_perf_fixtures.rs f490_r5a-r5d (f490_r5b IS the T1.2 precision arm — the pre-registered falsifier). Plan 469 / Research 502 R5 (verdict round-2: the precision arm added). Batch 490 / Plan 469 / Research 502.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
