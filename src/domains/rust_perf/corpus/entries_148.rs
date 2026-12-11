//! Batch 486 — the Pixel-port measured-GOAT distill (Plan 465 / Research
//! 497). ONE rule, `apple-matrix-unit-via-platform-blas-over-hand-neon-gemm`
//! (simd, B-grade), distilled from source 2 — OUR OWN riir-ai POC port (the
//! measured-GOAT precedent, B49/B52 class):
//!
//! `riir-ai crates/riir-poc/examples/pixel_compare` @ `0ef1d452a` (v1
//! single-file measured pass) / `0f328698e` (v2 7-module split + the
//! training-path bug fixes), with `.benchmarks/1313_pixel_rgb_byte_bpe_rust_port.md`
//! (the measured evidence + erratum) and `.benchmarks/1314_pixel_v2_conditional_rgb_rust_port.md`
//! (the bmo M5 Ultra record). The upstream context: Summer110622/Pixel @
//! `9c9b829eb6038a87214d5cbe49c6b611c8af6744` (MIT) — NO D+ at grade, the
//! public port is github.com/katopz/pixel-rs.
//!
//! NOTHING INVENTED: the rule law is the cell's measured verdict on OUR OWN
//! port's hand NEON tile vs the platform BLAS. Verdict gate (Research 497):
//! delegated reviewer AGREE-with-REVISE, B− → C+, CONDITION — the isolated
//! GEMM cell + the fold clause pre-registered BEFORE any corpus edit (folded
//! into Plan 465 T1/T1-fold). THE PRE-REGISTERED CELL RAN: bmo Exclusive
//! `01a262f5` (2026-12-11, M5 Ultra, quiet, both VECLIB postures) — 4/4
//! pixel shapes PASS at 2.39–2.59× (nt) + 7.2–8.7× (nn head input-grad),
//! G1 mean-abs/rms ≤ 1e-5 vs an f64 oracle at 1e-7..4e-7 measured, 1024³
//! probe 10.1× (VECLIB=1) / 14.2× (default threads), GEMV n=1 probe 8.4–11×
//! (the throughput anti-regime premise dead on synthetic shapes — recorded,
//! the rule's anti-regime rests on the mandate/sync axes). Harness:
//! `examples/pixel_gemm_goat_cell.rs` (std-only, macOS-gated). BOTH
//! generations discharged: the SME leg 4/4 (bmo Exclusive 01a262f5 + the
//! guard re-run bb57c68d) and the AMX leg 4/4 (m3, Issue 275's launcher
//! cell 2026-12-12 — nt 2.757/2.125/2.177 + nn 9.222 pinned, 2.267/2.283/
//! 2.154 + nn 8.773 default, G1 1e-7..2e-7, worst 0.072–0.103 both
//! postures) — the same Accelerate entry point serves both matrix
//! generations, measured.
//!
//! T1-execution amendments, disclosed in-issue BEFORE the runs (plan 465
//! T1 row): (1) the G1 metric is mean-abs-err/rms(ref) ≤ 1e-5 — the drafted
//! "max rel-err" form is arm-invariantly infeasible (worst-element f32
//! accumulation is eps·k-bounded ≈ 5.7e-5 at k=1024, measured IDENTICALLY
//! both arms — a premise defect, not an arm failure); (2) "≥1.5×" is
//! `tile_time`/`cblas_time` (platform-BLAS-over-hand-NEON; the rows print
//! `cblas_is=` the reciprocal so the direction cannot slip silently).
//!
//! Fixture: `b486_perf_fixtures.rs` (standalone-compiled AND executed at
//! debug AND -O before entry). Count-neutral faces T3/T4 pending (their own
//! commits in this batch).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: platform BLAS over hand NEON where the platform matrix unit ─────
//
// Fixture arms (b486_perf_fixtures.rs): (a) f486_r1a the nt GEMM
// equivalence — hand-tile vs cblas vs f64 oracle within the registered
// band on the pixel shapes (the cblas arm and the tile reduce differently
// BY CONSTRUCTION; the band, not bit-identity, is the contract); (b)
// f486_r1b the dispatch arm — the measured-rate router (probe before
// routing) beats the assumed-width router, in a neutral std-only model;
// (c) f486_r1c the zero-dep anti-regime — the rule does NOT fire when
// the caller cannot take a system-framework link; (d) f486_r1d the
// determinism-pinned/synced-reduction anti-regime — a caller whose
// outputs pin a reduction order (bit-identical replays, quorum sync)
// must NOT reroute; (e) f486_r1e the GEMV/narrow-n degeneration — the
// cell measured cblas winning even at n=1, so the anti-regime carries
// the HONEST clause: the regime boundary is the zero-dep mandate and
// the sync contract, never a throughput assumption.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b486_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "apple-matrix-unit-via-platform-blas-over-hand-neon-gemm".to_string(),
            name: "on macOS aarch64, a compute-bound f32 GEMM family served by a hand-written NEON register tile should route through the platform BLAS (Accelerate's cblas_sgemm, the system framework, zero new crates) when the caller is not reduction-order-pinned — measured 2.4-2.6× on the production nt shapes and 7-9× on the k-heavy head shape on M5-class, and the SAME Accelerate entry point serves AMX (M1-M3) and SME (M4+) generations, so the routing decision is made by a one-time in-process probe, never assumed from the type width or the CPU brand; the cache-blocking reorder is a ~1% rider on the tile and is NOT why the win exists".to_string(),
            category: "simd".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (the port's default path — a hand
// NEON 4x16 register tile, three entry points nt/nn/ata,
// zero dependencies): every GEMM in the family goes through
// the tile no matter what the platform offers.
//
// gemm.rs — the tile (ascending kk, one fused FMA chain per
// output lane, W packed once so the nest stays L1-resident):
pub fn gemm_nt(a: &[f32], w: &[f32], m: usize, k: usize, n: usize,
               c: &mut [f32], threads: usize) {
    assert_eq!(c.len(), m * n);
    nt_block(a, w, 0, m, k, n, c); // always the hand tile
}
"#.to_string(),
            fixed_code: r#"// FIXED: the opt-in platform-BLAS arm measured ON, with the
// hand tile as the default where the platform link cannot be
// taken (zero-dep builds, other OSes) or the caller pins the
// reduction order (deterministic replays, quorum sync — the
// two arms reduce differently BY CONSTRUCTION).
#[cfg(target_os = "macos")]
mod sysblas {
    #[link(name = "Accelerate", kind = "framework")]
    unsafe extern "C" {
        fn cblas_sgemm(order: i32, ta: i32, tb: i32, m: i32, n: i32,
                       k: i32, alpha: f32, a: *const f32, lda: i32,
                       b: *const f32, ldb: i32, beta: f32,
                       c: *mut f32, ldc: i32);
    }
    const ROW: i32 = 101; const NO: i32 = 111; const TR: i32 = 112;

    pub fn sgemm(ta: bool, tb: bool, m: usize, n: usize, k: usize,
                 a: &[f32], lda: usize, b: &[f32], ldb: usize,
                 c: &mut [f32]) { /* bounds asserts, then the call */ }
}

pub fn gemm_nt(a: &[f32], w: &[f32], m: usize, k: usize, n: usize,
               c: &mut [f32], threads: usize) {
    assert_eq!(c.len(), m * n);
    #[cfg(target_os = "macos")]
    if sysblas_on() {
        sysblas::sgemm(false, true, m, n, k, a, k, w, k, c);
        return;
    }
    nt_block(a, w, 0, m, k, n, c); // the hand tile stays the fallback
}

// the on() latch + the routing decision:
// - static OnceLock over an env/knob (the port: PIXEL_GEMM=accelerate),
//   decided once per process, never per call;
// - better: a one-time paired probe (the T1 cell's shape — interleaved
//   arms on the REAL shapes) that routes where the platform actually
//   wins on THIS silicon. The same Accelerate entry point serves
//   AMX (M1-M3) and SME (M4+) generations; measure, never assume.
"#.to_string(),
            context_notes: Some("NotBenchable-by-platform at the validator (the deciding arms link the Accelerate framework — macOS + a signed-system-framework toolchain; the validator's cross-platform harness cannot take the link; the row's fixture gates cfg(target_os = \"macos\") + cfg(target_arch = \"aarch64\") with scalar fallbacks so the 4090/Windows build stays green). THE MEASURED CELL, our own pre-registered run (plan 465 T1, bmo Exclusive job 01a262f5 2026-12-11, M5 Ultra load 2.34, PROVENANCE power=AC Power load=4.17 swap=21411.69M canary=skipped powermode=0(auto) ane=ok — preflight PASSED): the port's nt shapes — qkv (512,64,192) tile 2.389x SLOWER than cblas, head (512,64,256) 2.456x, BPE lm-head (512,64,323) 2.590x, the k-heavy head input-grad nn (512,256,64) 8.703x (VECLIB=1 posture); default-thread posture 2.560x/2.427x/2.593x/7.156x; square probes 256^3 5.14-5.19x, 1024^3 10.11x (VECLIB=1) / 14.17x (default — the knob IS load-bearing at scale: cblas 1024^3 1.791 -> 1.278 ms); G1 mean-abs/rms vs an f64 oracle 1.0e-7..4.0e-7 both arms PLUS the worst-element guard (max-abs / eps·k·max-term, the accumulation worst-case bound, ≤1.0 both arms — the round-1 verdict's addition: the mean form alone cannot see one O(1)-wrong element in a large output) (the two arms reduce differently BY CONSTRUCTION — the tolerance is the contract, never bit-identity). THE END-TO-END PRECEDENT (Bench 1313, m3 M3 Max, the port's own record): NEON default 14.34 s wall / 27.36 s user vs PIXEL_GEMM=accelerate 6.91 / 12.58 (2.07x wall, 2.16x core-time) with all 130 output rows semantically identical (the arms' outputs differ only in reduction order, disclosed); Bench 1314 (bmo M5 Ultra, exclusive, the v2 port): rust_neon 14.04 s median real vs rust_accelerate 6.44 = 2.20x paired. THE TILE IS NOT SLOW: the tile peaks 112-117 GFLOP/s in isolation (Bench 1313) — the port's GEMMs run at ~85% of it; the win is the platform matrix unit (AMX on M1-M3, SME on M4+ — the SAME Accelerate entry point serves both), not a bad kernel. THE CACHE-BLOCKING RIDER: the port's loop-nest rework (row-group-outer/column-block-inner over a W packed once, L1-resident) measured ~-1% wall — real but NOT why the win exists; the rule carries it as a composition note (entries_03 loop-order-innermost-contiguous + entries_05 weight-tile-consumption-order own the blocking/reorder axes), never as the claim. ROUTING SHAPE: decided once per process (a static latch over an explicit knob like the port's PIXEL_GEMM=accelerate env, or better a one-time interleaved paired probe on the REAL shapes); per-call re-probing is the defect class. THE ANTI-REGIMES (all four pinned): (1) ZERO-DEP MANDATE — the port's whole point is a dependency-free binary; Accelerate is a system framework so no NEW crate is added, but a build that refuses framework links entirely (cross-platform binary, no_std, non-Apple targets) keeps the tile as the default — the cfg gate is the mechanism, the default path stays hand NEON; (2) DETERMINISM-PINNED / SYNCED REDUCTIONS — the two arms reduce in different orders, so a caller whose outputs must reproduce bit-identically (checkpointed replays, quorum-aggregated training, golden-output suites — the katgpt-rs Issue-940 class) must NOT reroute mid-lineage; the tile's one-fused-chain-per-lane ascending-kk order IS its pinning contract; (3) GEMV / narrow-n shapes — the cell measured cblas winning even the n=1 dot-shaped probes (8.4-11x), so the boundary is NOT raw throughput; the honest regime gate is (1) + (2) + the shape being a real GEMM family (n >= 16-class), not a matvec; (4) CALLER SHARDING — measured composed: the 2-thread sharded default-thread cblas (0.064 ms on the qkv shape) matches the single-call time, no oversubscription collapse; set VECLIB_MAXIMUM_THREADS=1 when pinning single-thread BLAS under a sharding caller (measured load-bearing at 1024^3: 10.1x pinned vs 14.2x default). COMPOSE-CITES (never merge): entries_110 bfmmla-below-fp32-fmla-apple-m5 owns the bf16-half-width anti-regime on the SAME M5-class silicon (this rule owns the f32 platform-vs-hand-tile axis; both are 'check the measured rate, not the type width' decisions — compose at the router); entries_05 weight-tile-consumption-order owns the memory-bound GEMV reorder; entries_03 loop-order-innermost-contiguous owns the contiguous-innermost nest; gpu_05 refine-loop-invariant-prefix-elision owns the KV-cache re-forward elision class (the port's own incremental decode, F1's host — a FACE there carries it). SOURCES: riir-ai crates/riir-poc/examples/pixel_compare @ 0ef1d452a (v1, the sysblas module :904-980 + the PIXEL_GEMM latch :935) and 0f328698e (v2 7-module split, gemm.rs :211-280) — OUR OWN POC, the measured-GOAT distill precedent (B49/B52); Bench 1313 §Second-opinion + Bench 1314 the records; upstream Summer110622/Pixel @ 9c9b829 MIT is the model's origin (NO D+ at grade — the BLAS finding is OUR cell's, not upstream's); the public port katopz/pixel-rs carries the arm. THE AMX-GENERATION LEG (the pre-registered cell demanded the bar on BOTH generations, AMX M1-M3 + SME M4+; the SME leg ran and passed 4/4, both postures); THE AMX-GENERATION LEG, DISCHARGED (Issue 275, m3 2026-12-12, the launcher-gated isolated cell — the pre-registered bar on BOTH generations now met): VECLIB=1 nt 2.757x/2.125x/2.177x + nn 9.222x = 4/4 PASS; default threads 2.267x/2.283x/2.154x + nn 8.773x = 4/4 PASS; probes 256^3 4.94-4.95x, 1024^3 8.66x pinned vs 12.23x default (the knob load-bearing at scale again: cblas 2.236 -> 1.577 ms), GEMV n=1 8.2-9.3x cblas (the anti-regime throughput premise dead here too), SHARD2 0.066/0.073 ms (no oversubscription collapse); G1 1.0e-7..2.02e-7 both arms, worst-element guard 0.072-0.103 both postures; PROVENANCE cpu=Apple M3 Max loadavg={2.70 4.50 4.81}/{2.64 4.46 4.80} AC 100% launcher-gate ac=ok load=2.70 ceiling=6.0 — cross-generation corroboration of the rule's thesis (the SAME entry point, both matrix units). REGIME: macOS aarch64 compute-bound f32 GEMM families (encoder/transformer-shaped: m >= 256-class rows, k/n >= 64-class) in a binary ALLOWED a system-framework link, outputs not reduction-order-pinned. ANTI-REGIME: zero-dep mandates (the tile stays); non-macOS/non-aarch64 (the cfg gate); determinism-pinned or synced-reduction callers (the order IS the contract); matvec/GEMV-shaped calls (n=1-class — route by shape, not by this rule); sync-heavy tiny-k calls where launch overhead dominates (the tile's L1-resident nest wins the sub-microsecond class). Batch 486 / Plan 465 / Research 497; verdict gate AGREE-with-REVISE (B− → C+); the pre-registered bar: ISOLATED EVIDENCE BOTH GENERATIONS — the SME leg discharged by the T1 cell (4/4 both postures) and the AMX leg discharged by the Issue-275 launcher cell (4/4 both postures, 2026-12-12) — the 2.07x m3 datapoint stays the end-to-end corroboration beside the now-isolated AMX numbers.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
