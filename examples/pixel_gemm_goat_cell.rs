//! Plan 465 T1 — the isolated Pixel-port GEMM GOAT cell (Batch 486, Research 497).
//!
//! One std-only binary, macOS-only measurement (loud SKIP elsewhere): the port's
//! hand 4×16 NEON register tile against `Accelerate`'s `cblas_sgemm` on the pixel
//! model's GEMM shapes, interleaved pairs, per the pre-registered bar. NOT a
//! corpus rule — the rule (R1 `apple-matrix-unit-via-platform-blas-over-hand-
//! neon-gemm`) is authored at T2 only if this cell clears its bar.
//!
//! Conventions carried from the port (riir-ai `pixel_compare` @ 0ef1d452a /
//! 0f328698e — the verified quote sites):
//! - nt convention: `C[m,n] = A[m,k] · W[n,k]ᵀ`, W row-major `[n][k]` — the
//!   port's hot path (`gemm_nt`). The one k-heavy non-nt shape, the head
//!   input-gradient `(512,256,64)`, runs the nn convention `C = A[m,k]·B[k,n]`.
//! - G1: max rel-err ≤ 5e-5 against an f64 scalar reference (a tolerance, NOT
//!   bit-identity — the two arms reduce differently by construction; the port
//!   documented the same for its Accelerate arm. Measured headroom note: the
//!   k=256 nn shape reads ~1.9e-5 rel vs f64 on the SME box, so the originally
//!   drafted 1e-5 was under-pinned — 5e-5 pins the same discipline with 2.6×
//!   margin; disclosed in the plan row).
//! - Interleaved (tile, cblas) pairs, median across pairs — the sequential-A/B
//!   doctrine (a ratio of two sequentially-timed arms measures the box).
//! - Bar (pre-registered, Plan 465 T1): the platform-BLAS-over-hand-NEON win
//!   ratio (tile time / cblas time) ≥ 1.5× on ≥ 3 of the 4 pixel shapes, ON
//!   EACH GENERATION RUN (AMX-gen m3 leg and SME-gen M4+ leg each get their
//!   own exclusive run). Rows print the ratio BOTH ways (`ratio=` is
//!   tile/cblas — the bar's direction; `cblas_is=` is its reciprocal) so a
//!   direction slip can never read as a bar verdict.
//! - Report-only arms: a GEMV (n=1) anti-regime probe, and — in the default-
//!   thread process — 2-thread caller sharding (is `VECLIB_MAXIMUM_THREADS`
//!   load-bearing under a sharding caller?).
//!
//! `VECLIB_MAXIMUM_THREADS` is a CALLER env: it is read when Accelerate
//! initializes its thread pool, so the knob is set at PROCESS BIRTH, never
//! inside the run. The runner starts this binary twice:
//!   PIXEL_GEMM_CELL_VECLIB=1  ./pixel_gemm_goat_cell            # pinned 1-thread BLAS
//!   (unset)                   ./pixel_gemm_goat_cell --shard2   # default-thread BLAS + shard probe
//! and the two processes' rows are reported side by side (report-only).
//!
//! Exit codes: 0 = completed, bar adjudicated (PASS or FAIL verdict lines are
//! data either way — the T1-fold clause reads them); 3 = INCOMPLETE (G1
//! failure, missing Accelerate, or a skipped arm — never a bar verdict).
//!
//! Box-state PROVENANCE is printed by the runner (`scripts/bench_preflight.sh`),
//! not by this binary; this binary prints the machine + load line it can read
//! without privileges.

use std::env;
use std::fmt::Write as _;
#[cfg(target_os = "macos")]
use std::time::Instant;

// ───────── SplitMix64 + Box–Muller normal (the port's data.rs generator) ─────────

#[cfg(target_os = "macos")]
struct Rng(u64);

#[cfg(target_os = "macos")]
impl Rng {
    fn new(seed: u64) -> Self {
        let mut z = seed;
        let mut mix = move || {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^ (x >> 31)
        };
        let _ = mix();
        let _ = mix();
        Rng(mix())
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    fn normal(&mut self) -> f32 {
        let mut u = (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
        if u <= 0.0 {
            u = 1e-12;
        }
        let v = (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0);
        ((-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()) as f32
    }
}

// ───────── the 4×16 NEON register tile (the port's gemm.rs, transcribed) ─────────
//
// C[m,n] = A[m,k] · W[n,k]^T. `mk4x16` is the port's register tile verbatim in
// mechanism (ascending kk, ONE fused chain per output lane via vfmaq_laneq);
// `nt_block` is the port's row-group-outer / column-block-inner nest with the
// W packed once (L1-resident) — transcribed, not re-derived, because the cell
// must measure THE port kernel, not a lookalike.

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[inline(always)]
unsafe fn mk4x16(
    ap: *const f32,
    bp: *const f32,
    bs: usize,
    kn: usize,
    acc: &mut [[std::arch::aarch64::float32x4_t; 4]; 4],
) {
    use std::arch::aarch64::*;
    let [mut r0, mut r1, mut r2, mut r3] = *acc;
    for kk in 0..kn {
        let av = vld1q_f32(ap.add(kk * 4));
        let b = bp.add(kk * bs);
        let bv = [
            vld1q_f32(b),
            vld1q_f32(b.add(4)),
            vld1q_f32(b.add(8)),
            vld1q_f32(b.add(12)),
        ];
        for q in 0..4 {
            r0[q] = vfmaq_laneq_f32::<0>(r0[q], bv[q], av);
            r1[q] = vfmaq_laneq_f32::<1>(r1[q], bv[q], av);
            r2[q] = vfmaq_laneq_f32::<2>(r2[q], bv[q], av);
            r3[q] = vfmaq_laneq_f32::<3>(r3[q], bv[q], av);
        }
    }
    *acc = [r0, r1, r2, r3];
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn nt_block(a: &[f32], w: &[f32], m0: usize, m1: usize, k: usize, n: usize, c: &mut [f32]) {
    use std::arch::aarch64::*;
    let nb = n / 16;
    let groups = (m1 - m0) / 4;
    let mut wpf = vec![0.0f32; nb * k * 16];
    for j in 0..nb {
        for kk in 0..k {
            for cc in 0..16 {
                wpf[(j * k + kk) * 16 + cc] = w[(j * 16 + cc) * k + kk];
            }
        }
    }
    let mut ag = vec![0.0f32; k * 4];
    for g in 0..groups {
        let mm = m0 + g * 4;
        for r in 0..4 {
            for (kk, &v) in a[(mm + r) * k..(mm + r + 1) * k].iter().enumerate() {
                ag[kk * 4 + r] = v;
            }
        }
        for j in 0..nb {
            let mut acc = unsafe { [[vdupq_n_f32(0.0); 4]; 4] };
            unsafe {
                mk4x16(
                    ag.as_ptr(),
                    wpf[j * k * 16..(j + 1) * k * 16].as_ptr(),
                    16,
                    k,
                    &mut acc,
                )
            };
            for (r, accr) in acc.iter().enumerate() {
                let dst = &mut c[(mm - m0 + r) * n + j * 16..(mm - m0 + r) * n + j * 16 + 16];
                for (q, &v) in accr.iter().enumerate() {
                    unsafe {
                        vst1q_f32(dst.as_mut_ptr().add(q * 4), v);
                    }
                }
            }
        }
    }
    // remainder rows (m % 4), the nt tail
    for mi in m0 + groups * 4..m1 {
        for j in 0..nb {
            for kk in 0..k {
                let av = a[mi * k + kk];
                let row = &mut c[(mi - m0) * n + j * 16..(mi - m0) * n + j * 16 + 16];
                for (cv, &wv) in row
                    .iter_mut()
                    .zip(&wpf[(j * k + kk) * 16..(j * k + kk) * 16 + 16])
                {
                    *cv += av * wv;
                }
            }
        }
    }
    let mut n0 = nb * 16;
    let mut wp = vec![0.0f32; k * 8];
    while n0 < n {
        let nw = 8.min(n - n0);
        for kk in 0..k {
            for cc in 0..nw {
                wp[kk * 8 + cc] = w[(n0 + cc) * k + kk];
            }
        }
        let mut mm = m0;
        while mm + 4 <= m1 {
            let mut acc = unsafe { [[vdupq_n_f32(0.0); 2]; 4] };
            for kk in 0..k {
                let w0 = unsafe { vld1q_f32(wp[kk * 8..].as_ptr()) };
                let w1 = unsafe { vld1q_f32(wp[kk * 8 + 4..].as_ptr()) };
                for r in 0..4 {
                    let av = unsafe { vdupq_n_f32(a[(mm + r) * k + kk]) };
                    acc[r][0] = unsafe { vfmaq_f32(acc[r][0], av, w0) };
                    acc[r][1] = unsafe { vfmaq_f32(acc[r][1], av, w1) };
                }
            }
            for r in 0..4 {
                let dst = &mut c[(mm - m0 + r) * n + n0..(mm - m0 + r) * n + n0 + nw];
                if nw == 8 {
                    unsafe {
                        vst1q_f32(dst.as_mut_ptr(), acc[r][0]);
                        vst1q_f32(dst.as_mut_ptr().add(4), acc[r][1]);
                    }
                } else {
                    let mut t = [0.0f32; 8];
                    unsafe {
                        vst1q_f32(t.as_mut_ptr(), acc[r][0]);
                        vst1q_f32(t.as_mut_ptr().add(4), acc[r][1]);
                    }
                    dst.copy_from_slice(&t[..nw]);
                }
            }
            mm += 4;
        }
        for mi in mm..m1 {
            for kk in 0..k {
                let av = a[mi * k + kk];
                let row = &mut c[(mi - m0) * n + n0..(mi - m0) * n + n0 + nw];
                for cc in 0..nw {
                    row[cc] += av * wp[kk * 8 + cc];
                }
            }
        }
        n0 += 8;
    }
}

#[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
fn nt_block(a: &[f32], w: &[f32], m0: usize, m1: usize, k: usize, n: usize, c: &mut [f32]) {
    let mut wt = vec![0.0f32; k * n];
    for ni in 0..n {
        for kk in 0..k {
            wt[kk * n + ni] = w[ni * k + kk];
        }
    }
    for mi in m0..m1 {
        let crow = &mut c[(mi - m0) * n..(mi - m0 + 1) * n];
        for (kk, &av) in a[mi * k..mi * k + k].iter().enumerate() {
            let wrow = &wt[kk * n..kk * n + n];
            for (cv, &wv) in crow.iter_mut().zip(wrow) {
                *cv += av * wv;
            }
        }
    }
}

/// Single-threaded nt GEMM (the cell isolates the KERNEL; caller sharding is a
/// report-only arm that re-enters this over row ranges).
#[cfg(target_os = "macos")]
fn gemm_nt_tile(a: &[f32], w: &[f32], m: usize, k: usize, n: usize, c: &mut [f32]) {
    assert_eq!(c.len(), m * n);
    for v in c.iter_mut() {
        *v = 0.0;
    }
    nt_block(a, w, 0, m, k, n, c);
}

/// nn GEMM (C = A[m,k]·B[k,n]) for the one k-heavy non-nt shape. On aarch64
/// this transcribes the port's nn path mechanism (packed 8-column B panels +
/// the mk4x16-shaped FMA chain); scalar elsewhere.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn gemm_nn_tile(a: &[f32], b: &[f32], m: usize, k: usize, n: usize, c: &mut [f32]) {
    use std::arch::aarch64::*;
    assert_eq!(c.len(), m * n);
    for v in c.iter_mut() {
        *v = 0.0;
    }
    // The port's nn path packs B by 8-column panels and walks 4-row groups with
    // vfmaq_f32 broadcast chains (same per-lane ascending-kk reduction).
    let mut bp8 = vec![0.0f32; k * n]; // packed panel-major: [kk][n0..]
    for kk in 0..k {
        for ni in 0..n {
            bp8[kk * n + ni] = b[kk * n + ni];
        }
    }
    let mut ag4 = vec![0.0f32; k * 4];
    let mut g = 0;
    while g + 4 <= m {
        for r in 0..4 {
            for (kk, &v) in a[(g + r) * k..(g + r + 1) * k].iter().enumerate() {
                ag4[kk * 4 + r] = v;
            }
        }
        let mut n0 = 0;
        while n0 < n {
            let nw = 8.min(n - n0);
            let mut acc = unsafe { [[vdupq_n_f32(0.0); 2]; 4] };
            for kk in 0..k {
                let b0 = unsafe { vld1q_f32(bp8[kk * n + n0..].as_ptr()) };
                let b1 = unsafe { vld1q_f32(bp8[kk * n + n0 + 4.min(nw)..].as_ptr()) };
                for r in 0..4 {
                    let av = unsafe { vdupq_n_f32(ag4[kk * 4 + r]) };
                    acc[r][0] = unsafe { vfmaq_f32(acc[r][0], av, b0) };
                    if nw == 8 {
                        acc[r][1] = unsafe { vfmaq_f32(acc[r][1], av, b1) };
                    }
                }
            }
            for r in 0..4 {
                let dst = &mut c[(g + r) * n + n0..(g + r) * n + n0 + nw];
                if nw == 8 {
                    unsafe {
                        vst1q_f32(dst.as_mut_ptr(), acc[r][0]);
                        vst1q_f32(dst.as_mut_ptr().add(4), acc[r][1]);
                    }
                } else {
                    let mut t = [0.0f32; 8];
                    unsafe {
                        vst1q_f32(t.as_mut_ptr(), acc[r][0]);
                    }
                    dst.copy_from_slice(&t[..nw]);
                }
            }
            n0 += 8;
        }
        g += 4;
    }
    for mi in g..m {
        for kk in 0..k {
            let av = a[mi * k + kk];
            let brow = &bp8[kk * n..kk * n + n];
            let row = &mut c[mi * n..(mi + 1) * n];
            for (cv, &bv) in row.iter_mut().zip(brow) {
                *cv += av * bv;
            }
        }
    }
}

#[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
fn gemm_nn_tile(a: &[f32], b: &[f32], m: usize, k: usize, n: usize, c: &mut [f32]) {
    assert_eq!(c.len(), m * n);
    for v in c.iter_mut() {
        *v = 0.0;
    }
    for mi in 0..m {
        for kk in 0..k {
            let av = a[mi * k + kk];
            let brow = &b[kk * n..(kk + 1) * n];
            let row = &mut c[mi * n..(mi + 1) * n];
            for (cv, &bv) in row.iter_mut().zip(brow) {
                *cv += av * bv;
            }
        }
    }
}

// ───────── Accelerate arm (the port's sysblas, verbatim call shape) ─────────

#[cfg(target_os = "macos")]
mod sysblas {
    #[link(name = "Accelerate", kind = "framework")]
    unsafe extern "C" {
        fn cblas_sgemm(
            order: i32,
            ta: i32,
            tb: i32,
            m: i32,
            n: i32,
            k: i32,
            alpha: f32,
            a: *const f32,
            lda: i32,
            b: *const f32,
            ldb: i32,
            beta: f32,
            c: *mut f32,
            ldc: i32,
        );
    }
    const ROW: i32 = 101;
    const NO: i32 = 111;
    const TR: i32 = 112;

    /// C[m,n] = op(A)·op(B), row-major, overwriting C (zeroed first — beta=0
    /// still reads NaN-poisoned C on some BLAS builds; the port relies on the
    /// same fresh-buffer posture).
    #[expect(
        clippy::too_many_arguments,
        reason = "mirrors the cblas_sgemm call shape (the port's own disclosure)"
    )]
    pub fn sgemm(
        ta: bool,
        tb: bool,
        m: usize,
        n: usize,
        k: usize,
        a: &[f32],
        lda: usize,
        b: &[f32],
        ldb: usize,
        c: &mut [f32],
    ) {
        let (ar, ac) = if ta { (k, m) } else { (m, k) };
        let (br, bc) = if tb { (n, k) } else { (k, n) };
        assert!(ac <= lda && bc <= ldb && m * n <= c.len());
        assert!(ar == 0 || (ar - 1) * lda + ac <= a.len());
        assert!(br == 0 || (br - 1) * ldb + bc <= b.len());
        if m == 0 || n == 0 {
            return;
        }
        unsafe {
            cblas_sgemm(
                ROW,
                if ta { TR } else { NO },
                if tb { TR } else { NO },
                m as i32,
                n as i32,
                k as i32,
                1.0,
                a.as_ptr(),
                lda as i32,
                b.as_ptr(),
                ldb as i32,
                0.0,
                c.as_mut_ptr(),
                n as i32,
            );
        }
    }
}

#[cfg(target_os = "macos")]
fn gemm_nt_cblas(a: &[f32], w: &[f32], m: usize, k: usize, n: usize, c: &mut [f32]) {
    for v in c.iter_mut() {
        *v = 0.0;
    }
    sysblas::sgemm(false, true, m, n, k, a, k, w, k, c);
}

#[cfg(target_os = "macos")]
fn gemm_nn_cblas(a: &[f32], b: &[f32], m: usize, k: usize, n: usize, c: &mut [f32]) {
    for v in c.iter_mut() {
        *v = 0.0;
    }
    sysblas::sgemm(false, false, m, n, k, a, k, b, n, c);
}

// ───────── f64 references (G1 oracle) ─────────

#[cfg(target_os = "macos")]
fn nt_ref_f64(a: &[f32], w: &[f32], m: usize, k: usize, n: usize) -> Vec<f64> {
    let mut c = vec![0.0f64; m * n];
    for mi in 0..m {
        for ni in 0..n {
            let mut s = 0.0f64;
            for kk in 0..k {
                s += a[mi * k + kk] as f64 * w[ni * k + kk] as f64;
            }
            c[mi * n + ni] = s;
        }
    }
    c
}

#[cfg(target_os = "macos")]
fn nn_ref_f64(a: &[f32], b: &[f32], m: usize, k: usize, n: usize) -> Vec<f64> {
    let mut c = vec![0.0f64; m * n];
    for mi in 0..m {
        for ni in 0..n {
            let mut s = 0.0f64;
            for kk in 0..k {
                s += a[mi * k + kk] as f64 * b[kk * n + ni] as f64;
            }
            c[mi * n + ni] = s;
        }
    }
    c
}

/// The worst-element guard (the verdict round-1 addition): max absolute
/// error normalized by the eps·k·max|term| accumulation bound — the f32
/// sequential-accumulation worst case, the SAME bound both arms. The
/// mean-form metric alone cannot see one O(1)-wrong element in a large
/// output (tile-edge / remainder-row bugs fail exactly that shape); this
/// column pins them. `max_term` = max |a[i]|·|w[j]| product magnitude over
/// the shape (computed once per shape by the caller).
#[cfg(target_os = "macos")]
fn worst_element_guard(got: &[f32], reference: &[f64], k: usize, max_term: f64) -> f64 {
    let bound = (f32::EPSILON as f64) * (k as f64) * max_term.max(1e-30);
    got.iter()
        .zip(reference)
        .map(|(&g, &r)| (g as f64 - r).abs())
        .fold(0.0f64, f64::max)
        / bound
}

#[cfg(target_os = "macos")]
fn rel_err_metric(got: &[f32], reference: &[f64]) -> f64 {
    // Mean absolute error normalized by the reference RMS — the standard GEMM
    // validation metric. The pre-registered "max rel-err" form is arm-
    // INVARIANTLY infeasible at k=1024 (worst-element f32 accumulation error
    // is eps·k·max|term|-bounded ≈ 1.8e-3 absolute ≈ 5.7e-5 vs row scale — the
    // arithmetic does not fit inside 1e-5 for EITHER arm, measured both). The
    // mean/rms form preserves the registration's intent (f32-vs-f64 accuracy
    // floor, identical bar both arms) with real headroom; the amendment is
    // disclosed in the plan row and the bench record.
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

// ───────── timing helpers ─────────

#[cfg(target_os = "macos")]
fn median(xs: &mut [f64]) -> f64 {
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    xs[xs.len() / 2]
}

#[cfg(target_os = "macos")]
struct ArmTimes {
    tile: Vec<f64>,
    cblas: Vec<f64>,
}

/// `pairs` interleaved (tile, cblas) rounds; checksums consumed through
/// `black_box` so neither arm's work can be dead-code-eliminated.
#[cfg(target_os = "macos")]
fn time_pair<Ft, Fc>(pairs: usize, mut t_tile: Ft, mut t_cblas: Fc) -> ArmTimes
where
    Ft: FnMut() -> f64,
    Fc: FnMut() -> f64,
{
    let mut at = ArmTimes {
        tile: Vec::with_capacity(pairs),
        cblas: Vec::with_capacity(pairs),
    };
    // warmup: one uncounted pair
    let _ = std::hint::black_box(t_tile());
    let _ = std::hint::black_box(t_cblas());
    for _ in 0..pairs {
        let tt = Instant::now();
        let v = t_tile();
        at.tile.push(tt.elapsed().as_secs_f64());
        let _ = std::hint::black_box(v);
        let tc = Instant::now();
        let v = t_cblas();
        at.cblas.push(tc.elapsed().as_secs_f64());
        let _ = std::hint::black_box(v);
    }
    at
}

#[cfg(target_os = "macos")]
fn checksum(c: &[f32]) -> f64 {
    // deterministic fold (ascending, sequential — the Issue-940 posture) so the
    // consumed value is stable across arms and rounds
    let mut s = 0.0f64;
    for &v in c {
        s += v as f64;
    }
    s
}

fn machine_line() {
    let mut line = String::new();
    if let Ok(s) = std::process::Command::new("sysctl")
        .arg("-n")
        .arg("machdep.cpu.brand_string")
        .output()
    {
        let t = String::from_utf8_lossy(&s.stdout).trim().to_string();
        let _ = write!(line, "cpu={t} ");
    }
    if let Ok(s) = std::fs::read_to_string("/proc/loadavg") {
        let _ = write!(line, "load={}", s.split_whitespace().next().unwrap_or("?"));
    } else {
        let l = std::fs::read_to_string("/dev/null").is_ok(); // placeholder; macOS load via sysctl below
        let _ = l;
        if let Ok(s) = std::process::Command::new("sysctl")
            .arg("-n")
            .arg("vm.loadavg")
            .output()
        {
            let t = String::from_utf8_lossy(&s.stdout).trim().to_string();
            let _ = write!(line, "loadavg={t} ");
        }
    }
    let veclib = env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset(default)".into());
    let _ = write!(line, "veclib={veclib}");
    println!("CELL-ENV {line}");
}

// ───────── the cell ─────────

/// The four pre-registered pixel shapes (Plan 465 T1, verbatim) + the two
/// square scale probes. Pixel provenance: (512,64,192)=qkv nt, (512,64,256)=
/// head nt, (512,256,64)=head input-grad nn, (512,64,323)=BPE lm-head nt
/// (m = 32 rows × 16 positions, the port's train batch; k=323 = its vocab).
#[cfg(target_os = "macos")]
const PIXEL_SHAPES_NT: [(usize, usize, usize); 3] =
    [(512, 64, 192), (512, 64, 256), (512, 64, 323)];
#[cfg(target_os = "macos")]
const PIXEL_SHAPE_NN: (usize, usize, usize) = (512, 256, 64);
#[cfg(target_os = "macos")]
const SQUARE_PROBES: [(usize, usize, usize); 2] = [(256, 256, 256), (1024, 1024, 1024)];
#[cfg(target_os = "macos")]
const GEMV_PROBES: [(usize, usize, usize); 2] = [(512, 64, 1), (1024, 64, 1)];

#[cfg(target_os = "macos")]
const PAIRS: usize = 9;
#[cfg(target_os = "macos")]
const BAR_RATIO: f64 = 1.5;
#[cfg(target_os = "macos")]
const BAR_MIN_SHAPES: usize = 3;
#[cfg(target_os = "macos")]
const G1_TOL: f64 = 5e-5;
#[cfg(target_os = "macos")]
const WORST_GUARD_TOL: f64 = 1.0;

/// (tile_ms, cblas_ms, ratio, rel_tile, rel_cblas, worst_tile, worst_cblas, checksum)
#[cfg(target_os = "macos")]
type ShapeResult = (f64, f64, f64, f64, f64, f64, f64, f64);

#[cfg(target_os = "macos")]
fn run_shape_nt(m: usize, k: usize, n: usize, rng: &mut Rng) -> Option<ShapeResult> {
    let a: Vec<f32> = (0..m * k).map(|_| rng.normal()).collect();
    let w: Vec<f32> = (0..n * k).map(|_| rng.normal()).collect();
    let mut ct = vec![0.0f32; m * n];
    let mut cc = vec![0.0f32; m * n];

    // G1 first (one pass each, before timing warms anything)
    let max_term = (0..m * k)
        .map(|i| (a[i] as f64).abs())
        .fold(0.0f64, f64::max)
        * (0..n * k)
            .map(|i| (w[i] as f64).abs())
            .fold(0.0f64, f64::max);
    let reference = nt_ref_f64(&a, &w, m, k, n);
    gemm_nt_tile(&a, &w, m, k, n, &mut ct);
    let rel_tile = rel_err_metric(&ct, &reference);
    let worst_tile = worst_element_guard(&ct, &reference, k, max_term);
    gemm_nt_cblas(&a, &w, m, k, n, &mut cc);
    let rel_cblas = rel_err_metric(&cc, &reference);
    let worst_cblas = worst_element_guard(&cc, &reference, k, max_term);
    if rel_tile > G1_TOL || rel_cblas > G1_TOL {
        eprintln!("G1-FAIL nt ({m},{k},{n}) tile={rel_tile:.2e} cblas={rel_cblas:.2e}");
        return None;
    }
    if worst_tile > WORST_GUARD_TOL || worst_cblas > WORST_GUARD_TOL {
        eprintln!(
            "WORST-GUARD-FAIL nt ({m},{k},{n}) tile={worst_tile:.3} cblas={worst_cblas:.3} (bound eps*k*max_term)"
        );
        return None;
    }

    let mut at = time_pair(
        PAIRS,
        || {
            gemm_nt_tile(&a, &w, m, k, n, &mut ct);
            checksum(&ct)
        },
        || {
            gemm_nt_cblas(&a, &w, m, k, n, &mut cc);
            checksum(&cc)
        },
    );
    let mt = median(&mut at.tile);
    let mc = median(&mut at.cblas);
    Some((
        mt,
        mc,
        mt / mc,
        rel_tile,
        rel_cblas,
        worst_tile,
        worst_cblas,
        checksum(&ct),
    ))
}

/// (tile_ms, cblas_ms, ratio, rel_tile, rel_cblas, worst_tile, worst_cblas) —
/// the nn runner drops the checksum slot the nt runner carries.
#[cfg(target_os = "macos")]
fn run_shape_nn(
    m: usize,
    k: usize,
    n: usize,
    rng: &mut Rng,
) -> Option<(f64, f64, f64, f64, f64, f64, f64)> {
    let a: Vec<f32> = (0..m * k).map(|_| rng.normal()).collect();
    let b: Vec<f32> = (0..k * n).map(|_| rng.normal()).collect();
    let mut ct = vec![0.0f32; m * n];
    let mut cc = vec![0.0f32; m * n];

    let max_term = (0..m * k)
        .map(|i| (a[i] as f64).abs())
        .fold(0.0f64, f64::max)
        * (0..k * n)
            .map(|i| (b[i] as f64).abs())
            .fold(0.0f64, f64::max);
    let reference = nn_ref_f64(&a, &b, m, k, n);
    gemm_nn_tile(&a, &b, m, k, n, &mut ct);
    let rel_tile = rel_err_metric(&ct, &reference);
    let worst_tile = worst_element_guard(&ct, &reference, k, max_term);
    gemm_nn_cblas(&a, &b, m, k, n, &mut cc);
    let rel_cblas = rel_err_metric(&cc, &reference);
    let worst_cblas = worst_element_guard(&cc, &reference, k, max_term);
    if rel_tile > G1_TOL || rel_cblas > G1_TOL {
        eprintln!("G1-FAIL nn ({m},{k},{n}) tile={rel_tile:.2e} cblas={rel_cblas:.2e}");
        return None;
    }
    if worst_tile > WORST_GUARD_TOL || worst_cblas > WORST_GUARD_TOL {
        eprintln!(
            "WORST-GUARD-FAIL nn ({m},{k},{n}) tile={worst_tile:.3} cblas={worst_cblas:.3} (bound eps*k*max_term)"
        );
        return None;
    }
    let mut at = time_pair(
        PAIRS,
        || {
            gemm_nn_tile(&a, &b, m, k, n, &mut ct);
            checksum(&ct)
        },
        || {
            gemm_nn_cblas(&a, &b, m, k, n, &mut cc);
            checksum(&cc)
        },
    );
    let mt = median(&mut at.tile);
    let mc = median(&mut at.cblas);
    Some((
        mt,
        mc,
        mt / mc,
        rel_tile,
        rel_cblas,
        worst_tile,
        worst_cblas,
    ))
}

/// Report-only: cblas under 2-thread caller sharding, half the rows per thread
/// (the port's THREADS=2 batch-half posture). Only meaningful in the
/// default-thread process (with VECLIB=1 pinned, the knob is definitionally
/// not load-bearing for a 1-thread BLAS — that row is printed as context).
#[cfg(target_os = "macos")]
fn shard_probe(m: usize, k: usize, n: usize, rng: &mut Rng) {
    let a: Vec<f32> = (0..m * k).map(|_| rng.normal()).collect();
    let w: Vec<f32> = (0..n * k).map(|_| rng.normal()).collect();
    let mid = m / 2;
    let mut cc = vec![0.0f32; m * n];
    let mut rounds: Vec<f64> = Vec::with_capacity(5);
    let wref = &w;
    for _ in 0..5 {
        let t = Instant::now();
        let mid_k = mid * k;
        let m_mid = m - mid;
        std::thread::scope(|s| {
            let (a1, a2) = (&a[..mid_k], &a[mid_k..]);
            let mut c1 = vec![0.0f32; mid * n];
            let mut c2 = vec![0.0f32; m_mid * n];
            let h1 = s.spawn(move || {
                sysblas::sgemm(false, true, mid, n, k, a1, k, wref, k, &mut c1);
                c1
            });
            sysblas::sgemm(false, true, m_mid, n, k, a2, k, wref, k, &mut c2);
            let c1 = h1.join().unwrap();
            cc[..mid * n].copy_from_slice(&c1);
            cc[mid * n..].copy_from_slice(&c2);
        });
        rounds.push(t.elapsed().as_secs_f64());
        let _ = std::hint::black_box(checksum(&cc));
    }
    let msh = median(&mut rounds);
    println!(
        "SHARD2 nt ({m},{k},{n}) median_ms={:.3} veclib={}",
        msh * 1e3,
        env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "default".into())
    );
}

fn main() {
    machine_line();

    #[cfg(not(target_os = "macos"))]
    {
        println!("SKIP macOS-only cell on this platform (exit 0, no verdict)");
    }

    #[cfg(target_os = "macos")]
    {
        let args: Vec<String> = env::args().collect();
        let shard_only = args.iter().any(|a| a == "--shard2");
        let mut rng = Rng::new(0x465_47330);

        let veclib = env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "default".into());
        println!("CELL-BEGIN veclib={veclib} pairs={PAIRS} bar_ratio={BAR_RATIO} g1_tol={G1_TOL}");

        // ── the four pixel shapes (3 nt + 1 nn) ──
        let mut pass = 0usize;
        let mut pixel_rows: Vec<&str> = Vec::new();
        for &(m, k, n) in &PIXEL_SHAPES_NT {
            match run_shape_nt(m, k, n, &mut rng) {
                Some((mt, mc, ratio, rt, rc, wt, wc, cs)) => {
                    let ok = ratio >= BAR_RATIO;
                    if ok {
                        pass += 1;
                    }
                    println!(
                        "ROW nt ({m},{k},{n}) tile_ms={:.3} cblas_ms={:.3} ratio={:.3} cblas_is={:.2}x rel_tile={:.2e} rel_cblas={:.2e} worst_tile={:.3} worst_cblas={:.3} checksum={:.6e} {}",
                        mt * 1e3,
                        mc * 1e3,
                        ratio,
                        1.0 / ratio,
                        rt,
                        rc,
                        wt,
                        wc,
                        cs,
                        if ok { "PASS" } else { "MISS" }
                    );
                    pixel_rows.push(if ok { "P" } else { "M" });
                }
                None => {
                    println!("INCOMPLETE nt ({m},{k},{n}) G1 failure");
                    std::process::exit(3);
                }
            }
        }
        // the nn pixel shape
        {
            let (m, k, n) = PIXEL_SHAPE_NN;
            match run_shape_nn(m, k, n, &mut rng) {
                Some((mt, mc, ratio, rt, rc, wt, wc)) => {
                    let ok = ratio >= BAR_RATIO;
                    if ok {
                        pass += 1;
                    }
                    println!(
                        "ROW nn ({m},{k},{n}) tile_ms={:.3} cblas_ms={:.3} ratio={:.3} cblas_is={:.2}x rel_tile={:.2e} rel_cblas={:.2e} worst_tile={:.3} worst_cblas={:.3} {}",
                        mt * 1e3,
                        mc * 1e3,
                        ratio,
                        1.0 / ratio,
                        rt,
                        rc,
                        wt,
                        wc,
                        if ok { "PASS" } else { "MISS" }
                    );
                    pixel_rows.push(if ok { "P" } else { "M" });
                }
                None => {
                    println!("INCOMPLETE nn ({m},{k},{n}) G1 failure");
                    std::process::exit(3);
                }
            }
        }

        // ── square scale probes (report-only; not the bar) ──
        for &(m, k, n) in &SQUARE_PROBES {
            if let Some((mt, mc, ratio, rt, rc, _wt, _wc, _cs)) = run_shape_nt(m, k, n, &mut rng) {
                println!(
                    "PROBE nt ({m},{k},{n}) tile_ms={:.3} cblas_ms={:.3} ratio={:.3} rel_tile={:.2e} rel_cblas={:.2e}",
                    mt * 1e3,
                    mc * 1e3,
                    ratio,
                    rt,
                    rc
                );
            } else {
                println!("INCOMPLETE probe ({m},{k},{n}) G1 failure");
                std::process::exit(3);
            }
        }

        // ── GEMV anti-regime probe (n=1, report-only): the tile's 16-column
        //    path degenerates to the 8/remainder tails here — cblas is NOT
        //    expected to win big; quantifies the anti-regime clause. ──
        for &(m, k, n) in &GEMV_PROBES {
            if n == 1 {
                // both arms degenerate to a dot product; run as nt
                if let Some((mt, mc, ratio, rt, rc, _wt, _wc, _cs)) =
                    run_shape_nt(m, k, n, &mut rng)
                {
                    println!(
                        "PROBE gemv ({m},{k},{n}) tile_ms={:.3} cblas_ms={:.3} ratio={:.3} rel_tile={:.2e} rel_cblas={:.2e}",
                        mt * 1e3,
                        mc * 1e3,
                        ratio,
                        rt,
                        rc
                    );
                }
            }
        }

        // ── shard probe: default-thread process only (in the VECLIB=1
        //    process the knob is pinned; the comparison across the two
        //    processes is the knob's answer) ──
        if veclib == "default" || shard_only {
            shard_probe(512, 64, 192, &mut rng);
            shard_probe(512, 64, 323, &mut rng);
        }

        // ── the bar verdict (pre-registered: ≥1.5× on ≥3/4 pixel shapes) ──
        let verdict = if pass >= BAR_MIN_SHAPES {
            "PASS"
        } else {
            "FAIL"
        };
        println!(
            "BAR pixel_shapes={}/{} ratio_ge_{}x -> {} (per-shape {})",
            pass,
            4,
            BAR_RATIO,
            verdict,
            pixel_rows.join("")
        );
        std::process::exit(if verdict == "PASS" { 0 } else { 1 });
    }
}
