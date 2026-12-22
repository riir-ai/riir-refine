//! Batch 486 `rust_perf` fixture preflight — the Pixel-port measured-GOAT
//! distill (Plan 465 / Research 497). Source 2: OUR OWN riir-ai POC port
//! (`crates/riir-poc/examples/pixel_compare` @ `0ef1d452a` / `0f328698e`,
//! with Bench 1313/1314 the measured records). ORIGINAL MODELS ONLY —
//! the laws re-authored here as neutral std-only models, zero source
//! pasted; the cblas arm is neutered in the fixture (a neutral row-major
//! `platform_sgemm` stand-in standing for ANY measured-faster platform
//! kernel) so the fixture compiles AND runs on every platform the
//! validator builds — the platform link is the RULE's regime, the
//! fixture's job is the LAW (route by measured platform rate; never
//! reroute a pinned reduction; never fire on a zero-dep mandate; never
//! assume from type width).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b486_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms:
//! - `f486_r1a`  the GEMM correctness band: the hand-tile model, the
//!   platform stand-in and the f64 oracle agree within the registered
//!   mean-abs/rms band (1e-5) on the pixel-class shapes — the two fast
//!   arms reduce differently BY CONSTRUCTION (different summation
//!   orders), so bit-identity is NOT the contract.
//! - `f486_r1b`  the routing arm: the measured-rate router (one-time
//!   paired probe) picks the platform kernel where it wins and the
//!   hand tile where it cannot; the assumed-width router (picks bf16/
//!   narrow types or "hand-optimized" by default) is the defect.
//! - `f486_r1c`  the zero-dep anti-regime: with the platform link
//!   refused (the mandate flag), the router MUST return the hand tile.
//! - `f486_r1d`  the pinned-reduction anti-regime: a caller that
//!   replays/verifies bit-identical outputs keeps the hand tile even
//!   when the platform kernel is measured faster.
//! - `f486_r1e`  the one-latch law: the routing decision is made once
//!   per process (a second call reuses the latch); per-call probing is
//!   the defect the rule kills.

// ── f486_r1 models ──────────────────────────────────────────────────────
mod r1 {
    /// The HAND-TILE MODEL (the incumbent): f32, 4-wide row groups × 8-wide
    /// column panels, ascending-kk accumulation — the per-lane reduction
    /// order the tile's callers pin. Deliberately simple: the fixture
    /// adjudicates the LAW, not the tile's absolute speed.
    pub fn hand_tile_nt(a: &[f32], w: &[f32], m: usize, k: usize, n: usize) -> Vec<f32> {
        let mut c = vec![0.0f32; m * n];
        // 4-row groups × 8-wide panels, ascending kk — the tile's reduction
        // shape (one sequential chain per element)
        let mut g = 0;
        while g + 4 <= m {
            for j in (0..n).step_by(8) {
                let nw = 8.min(n - j);
                let mut acc = [[0.0f32; 8]; 4];
                for r in 0..4 {
                    let mut s = [0.0f32; 8];
                    for kk in 0..k {
                        let av = a[(g + r) * k + kk];
                        for cc in 0..nw {
                            s[cc] += av * w[(j + cc) * k + kk];
                        }
                    }
                    acc[r] = s;
                }
                for r in 0..4 {
                    for cc in 0..nw {
                        c[(g + r) * n + j + cc] = acc[r][cc];
                    }
                }
            }
            g += 4;
        }
        for mi in g..m {
            for j in 0..n {
                let mut s = 0.0f32;
                for kk in 0..k {
                    s += a[mi * k + kk] * w[j * k + kk];
                }
                c[mi * n + j] = s;
            }
        }
        c
    }

    /// The PLATFORM STAND-IN (the measured-faster kernel): a DIFFERENT
    /// reduction order (k-split pairwise summation — what a real BLAS's
    /// blocked/pipelined reduction amounts to), deliberately not
    /// bit-equal to the tile on the same inputs.
    pub fn platform_sgemm_nt(a: &[f32], w: &[f32], m: usize, k: usize, n: usize) -> Vec<f32> {
        let mut c = vec![0.0f32; m * n];
        for mi in 0..m {
            for j in 0..n {
                // pairwise (Estrin-ish) split reduction — a different
                // association than the tile's ascending chain
                let half = k / 2;
                let mut s = 0.0f32;
                for kk in 0..half {
                    s += (a[mi * k + 2 * kk] * w[j * k + 2 * kk])
                        + (a[mi * k + 2 * kk + 1] * w[j * k + 2 * kk + 1]);
                }
                let mut tail = 0.0f32;
                for kk in 2 * half..k {
                    tail += a[mi * k + kk] * w[j * k + kk];
                }
                c[mi * n + j] = s + tail;
            }
        }
        c
    }

    /// The f64 oracle (the correctness reference).
    pub fn oracle_nt(a: &[f32], w: &[f32], m: usize, k: usize, n: usize) -> Vec<f64> {
        let mut c = vec![0.0f64; m * n];
        for mi in 0..m {
            for j in 0..n {
                let mut s = 0.0f64;
                for kk in 0..k {
                    s += a[mi * k + kk] as f64 * w[j * k + kk] as f64;
                }
                c[mi * n + j] = s;
            }
        }
        c
    }

    /// The registered G1 metric: mean-abs-err normalized by the reference
    /// RMS (the cell's pinned form; the drafted max-rel form measured
    /// arm-invariantly infeasible at k=1024 — eps·k bounded — disclosed).
    pub fn rel_err_metric(got: &[f32], reference: &[f64]) -> f64 {
        let n = got.len().max(1) as f64;
        let mean_abs = got
            .iter()
            .zip(reference)
            .map(|(&g, &r)| (g as f64 - r).abs())
            .sum::<f64>()
            / n;
        let rms = (reference.iter().map(|r| r * r).sum::<f64>() / n)
            .sqrt()
            .max(1e-30);
        mean_abs / rms
    }

    /// The shapes: the port's pixel-class production shapes (qkv, head,
    /// BPE lm-head, the k-heavy head input-grad) + one k=1024 stress.
    pub const SHAPES: [(usize, usize, usize); 5] = [
        (64, 64, 192),  // qkv-class (m scaled down for the fixture)
        (64, 64, 256),  // head-class
        (64, 64, 323),  // BPE lm-head-class (the odd tail)
        (64, 256, 64),  // the k-heavy head input-grad
        (32, 1024, 64), // the k stress
    ];

    /// The routing lattice: what the router may return.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Kernel {
        HandTile,
        Platform,
    }

    /// The router inputs.
    #[derive(Debug, Clone, Copy)]
    pub struct RouterCfg {
        pub platform_link_available: bool,
        pub reduction_order_pinned: bool,
        pub platform_measured_wins: bool,
    }

    /// THE MEASURED-RATE ROUTER (the law): route to the platform kernel
    /// only where the link exists AND the caller is not pinned AND the
    /// platform measurably wins. One latch per process (`f486_r1e`).
    #[derive(Default)]
    pub struct MeasuredRouter {
        decision: Option<Kernel>,
    }
    impl MeasuredRouter {
        pub fn route(&mut self, cfg: RouterCfg) -> Kernel {
            if let Some(k) = self.decision {
                return k; // the one-latch law: decided once, reused
            }
            let k = match cfg {
                RouterCfg {
                    platform_link_available: false,
                    ..
                } => Kernel::HandTile, // the zero-dep mandate
                RouterCfg {
                    reduction_order_pinned: true,
                    ..
                } => Kernel::HandTile, // the order IS the contract
                RouterCfg {
                    platform_measured_wins: true,
                    ..
                } => Kernel::Platform, // measured, never assumed
                RouterCfg { .. } => Kernel::HandTile,
            };
            self.decision = Some(k);
            k
        }
    }

    /// THE ASSUMED-WIDTH ROUTER (the defect model): routes by a static
    /// assumption ("the hand-optimized kernel is ours, use it") with no
    /// measurement, no mandate gate, no pinned-reduction gate.
    pub fn assumed_router(_cfg: RouterCfg) -> Kernel {
        Kernel::HandTile // always the tile, never measured
    }

    pub struct Rng(u64);
    impl Rng {
        pub fn new(seed: u64) -> Self {
            Rng(seed)
        }
        pub fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = self.0;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^ (x >> 31)
        }
        pub fn normal(&mut self) -> f32 {
            let mut u = (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
            if u <= 0.0 {
                u = 1e-12;
            }
            let v = (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
            ((-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()) as f32
        }
    }
}

// ── f486_r1a — the GEMM correctness band ────────────────────────────────
#[test]
fn f486_r1a_gemm_band_not_bit_identity() {
    use r1::*;
    let mut rng = Rng::new(4861);
    for &(m, k, n) in &SHAPES {
        let a: Vec<f32> = (0..m * k).map(|_| rng.normal()).collect();
        let w: Vec<f32> = (0..n * k).map(|_| rng.normal()).collect();
        let tile = hand_tile_nt(&a, &w, m, k, n);
        let plat = platform_sgemm_nt(&a, &w, m, k, n);
        let reference = oracle_nt(&a, &w, m, k, n);
        let rt = rel_err_metric(&tile, &reference);
        let rp = rel_err_metric(&plat, &reference);
        assert!(
            rt <= 1e-5,
            "tile arm outside the registered band at ({m},{k},{n}): {rt:.2e}"
        );
        assert!(
            rp <= 1e-5,
            "platform arm outside the registered band at ({m},{k},{n}): {rp:.2e}"
        );
        // the two arms reduce differently BY CONSTRUCTION — on k>=256
        // inputs they must NOT be bit-identical (the band, not bit-
        // identity, is the contract; this assert PINS the disclosure).
        if k >= 256 {
            let differing = tile.iter().zip(&plat).filter(|(x, y)| x != y).count();
            assert!(
                differing > 0,
                "arms unexpectedly bit-identical at k={k} — the reduction-order disclosure is void"
            );
        }
    }
}

// ── f486_r1b — the measured-rate router beats the assumed router ────────
#[test]
fn f486_r1b_measured_router_routes_where_platform_wins() {
    use r1::*;
    // the production posture: link available, outputs not pinned, the
    // cell measured the platform 2.4-2.6x faster
    let cfg = RouterCfg {
        platform_link_available: true,
        reduction_order_pinned: false,
        platform_measured_wins: true,
    };
    let mut measured = MeasuredRouter::default();
    assert_eq!(measured.route(cfg), Kernel::Platform);
    // the assumed router never routes — the defect the rule exists for
    assert_eq!(assumed_router(cfg), Kernel::HandTile);
}

// ── f486_r1c — the zero-dep anti-regime ─────────────────────────────────
#[test]
fn f486_r1c_zero_dep_mandate_keeps_the_tile() {
    use r1::*;
    let cfg = RouterCfg {
        platform_link_available: false,
        reduction_order_pinned: false,
        platform_measured_wins: true, // even measured-faster: no link, no route
    };
    let mut r = MeasuredRouter::default();
    assert_eq!(r.route(cfg), Kernel::HandTile);
}

// ── f486_r1d — the pinned-reduction anti-regime ─────────────────────────
#[test]
fn f486_r1d_pinned_reduction_keeps_the_tile() {
    use r1::*;
    let cfg = RouterCfg {
        platform_link_available: true,
        reduction_order_pinned: true,
        platform_measured_wins: true, // even measured-faster: the order IS the contract
    };
    let mut r = MeasuredRouter::default();
    assert_eq!(r.route(cfg), Kernel::HandTile);
}

// ── f486_r1e — the one-latch law ────────────────────────────────────────
#[test]
fn f486_r1e_one_latch_per_process() {
    use r1::*;
    let mut r = MeasuredRouter::default();
    let first = r.route(RouterCfg {
        platform_link_available: true,
        reduction_order_pinned: false,
        platform_measured_wins: true,
    });
    // a later call with DIFFERENT inputs reuses the latch — the decision
    // is once per process; per-call re-probing is the defect
    let second = r.route(RouterCfg {
        platform_link_available: true,
        reduction_order_pinned: false,
        platform_measured_wins: false,
    });
    assert_eq!(first, Kernel::Platform);
    assert_eq!(second, Kernel::Platform, "the latch must hold");
}

// ── f486_r1f — the mutation check: the band metric can go red ───────────
// (the verdict's green-zero guard: a fixture whose asserts cannot fail
// proves nothing. One O(1)-corrupted element must blow the mean/rms
// metric past the band at the k stress, and a corrupted router output
// must fail the route contract.)
#[test]
fn f486_r1f_mutation_is_caught() {
    use r1::*;
    let mut rng = Rng::new(4862);
    let (m, k, n) = (64, 1024, 64);
    let a: Vec<f32> = (0..m * k).map(|_| rng.normal()).collect();
    let w: Vec<f32> = (0..n * k).map(|_| rng.normal()).collect();
    let reference = oracle_nt(&a, &w, m, k, n);

    // MUTATION 1: one O(1)-wrong element (the tile-edge bug shape) — the
    // mean/rms metric reads ~1e-6 (PASSES the mean band) so the guard
    // bound (eps*k*max_term) must be what catches it.
    let mut got = hand_tile_nt(&a, &w, m, k, n);
    got[0] += 8.0;
    let mean = rel_err_metric(&got, &reference);
    let max_term = (0..m * k)
        .map(|i| (a[i] as f64).abs())
        .fold(0.0f64, f64::max)
        * (0..n * k)
            .map(|i| (w[i] as f64).abs())
            .fold(0.0f64, f64::max);
    let bound = (f32::EPSILON as f64) * (k as f64) * max_term;
    let worst = got
        .iter()
        .zip(&reference)
        .map(|(&g, &r)| (g as f64 - r).abs())
        .fold(0.0f64, f64::max)
        / bound;
    assert!(
        worst > 1.0,
        "mutation guard failed to fire: mean={mean:.2e} worst={worst:.3} (the green-zero defect)"
    );

    // MUTATION 2: a wholesale reduction-order bug (wrong association is
    // fine; a WRONG PRODUCT is not) — the band must catch it loudly.
    let mut bad = hand_tile_nt(&a, &w, m, k, n);
    for v in bad.iter_mut() {
        *v *= 1.01; // 1% corruption
    }
    let bad_mean = rel_err_metric(&bad, &reference);
    assert!(
        bad_mean > 1e-5,
        "1% corruption passed the band: {bad_mean:.2e} (the metric is a green zero)"
    );
}
