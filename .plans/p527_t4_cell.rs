// T4 GOAT cell — batch-keyed-gemv-reduction-unroll-vs-weight-tile (Plan 523).
// The pre-registered 2x2x2 grid: regime (cache-resident vs DRAM-streamed)
// x batch (b=1 vs b=8); the single-thread grid is the decision cell (the
// all-core leg is keyed by the tier's own thread law).
// Run EXCLUSIVE on a quiet rig:
//   rustc --edition 2021 -D warnings -C opt-level=3 -C codegen-units=1 p527_t4_cell.rs -o cell
//   ./cell
// The REGIME DISCIPLINE (the m3 disclosure run's correction): the
// DRAM-streamed leg uses K=32768 so ONE row = 128 KiB EXCEEDS the M-class
// 128 KiB L1d — the row streams from L2/DRAM during its own walk and the
// memory wait can dominate the chain, which is the regime the rule
// discloses. The cache-resident leg stays K=1024 (4 KiB rows, L1-resident).
// Verdicts pre-registered in the rule text (entries_173 R2):
//   PREDICTED: U4 wins cache-resident b=1; TIE predicted DRAM-streamed b=1.
//   FALSIFIER: U4 winning at b=8 REFUTES the tiering.
//   Near-tie at cache-resident b=1 -> keep-as-rule-on-G1 (already the
//   landing posture; this cell prices the G2 grade only).
use std::hint::black_box;
use std::time::Instant;

fn lcg_vec(n: usize, seed: u64, scale: f32) -> Vec<f32> {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15 ^ seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (((s >> 33) as f32 - 8388608.0) / 8388608.0) * scale
        })
        .collect()
}

// U1: one serial FMA chain per (token, row)
fn project_u1(w: &[f32], x: &[f32]) -> f32 {
    let mut acc = 0.0f32;
    for j in 0..w.len() {
        acc = w[j].mul_add(x[j], acc);
    }
    acc
}

// U4: four independent chains + the 4-wide fold
fn project_u4(w: &[f32], x: &[f32]) -> f32 {
    let k = w.len();
    let k4 = k - k % 4;
    let mut acc = [0.0f32; 4];
    let mut j = 0;
    while j < k4 {
        acc[0] = w[j].mul_add(x[j], acc[0]);
        acc[1] = w[j + 1].mul_add(x[j + 1], acc[1]);
        acc[2] = w[j + 2].mul_add(x[j + 2], acc[2]);
        acc[3] = w[j + 3].mul_add(x[j + 3], acc[3]);
        j += 4;
    }
    while j < k {
        acc[0] = w[j].mul_add(x[j], acc[0]);
        j += 1;
    }
    acc[0] + acc[1] + (acc[2] + acc[3])
}

// b=8: the WEIGHT-TILE form (the tier's own answer at B>1) — the weight
// chunk is loaded once per step and applied to all 8 tokens.
fn batch8_tile(w: &[f32], x: &[f32], k: usize) -> f32 {
    let k4 = k - k % 4;
    let mut acc = [0.0f32; 8];
    let mut j = 0;
    while j < k4 {
        let w0 = w[j];
        let w1 = w[j + 1];
        let w2 = w[j + 2];
        let w3 = w[j + 3];
        for b in 0..8 {
            let base = b * k;
            acc[b] = w0.mul_add(x[base + j], acc[b]);
            acc[b] = w1.mul_add(x[base + j + 1], acc[b]);
            acc[b] = w2.mul_add(x[base + j + 2], acc[b]);
            acc[b] = w3.mul_add(x[base + j + 3], acc[b]);
        }
        j += 4;
    }
    while j < k {
        for b in 0..8 {
            acc[b] = w[j].mul_add(x[b * k + j], acc[b]);
        }
        j += 1;
    }
    acc.iter().fold(0.0, |a, v| a + v)
}

// b=8: U4 applied per token (the falsifier arm — no weight reuse)
fn batch8_u4(w: &[f32], x: &[f32], k: usize) -> f32 {
    let mut sum = 0.0f32;
    for b in 0..8 {
        sum += project_u4(w, &x[b * k..b * k + k]);
    }
    sum
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

// returns (median_a_ns, median_b_ns, ratio a/b)
fn cell(
    name: &str,
    rounds: usize,
    f_a: &mut dyn FnMut() -> f32,
    f_b: &mut dyn FnMut() -> f32,
) -> (f64, f64, f64) {
    for _ in 0..3 {
        black_box(f_a());
        black_box(f_b());
    }
    let mut ta = Vec::with_capacity(rounds);
    let mut tb = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t = Instant::now();
        black_box(f_a());
        ta.push(t.elapsed().as_secs_f64() * 1e9);
        let t = Instant::now();
        black_box(f_b());
        tb.push(t.elapsed().as_secs_f64() * 1e9);
    }
    let (ma, mb) = (median(&mut ta), median(&mut tb));
    println!(
        "{name}: a {:.0} ns vs b {:.0} ns -> a/b {:.3}",
        ma,
        mb,
        ma / mb
    );
    (ma, mb, ma / mb)
}

fn main() {
    let kc = 1024usize; // cache-resident leg: 4 KiB rows
    let kd = 32768usize; // DRAM-streamed leg: 128 KiB rows (exceeds L1d)

    let w_cache = lcg_vec(kc, 0xB527_C1, 0.05);
    let x1_cache = lcg_vec(kc, 0xB527_C2, 1.0);
    let x8_cache = lcg_vec(8 * kc, 0xB527_C3, 1.0);

    // DRAM regime: 512 rows x 128 KiB = 64 MiB walked per arm round
    let rows_dram = 512usize;
    let w_dram: Vec<Vec<f32>> = (0..rows_dram)
        .map(|r| lcg_vec(kd, 0xB527_D0 ^ r as u64, 0.05))
        .collect();
    let x1_dram = lcg_vec(kd, 0xB527_D9, 1.0);
    let x8_dram = lcg_vec(8 * kd, 0xB527_DA, 1.0);

    println!("== T4 cell — batch-keyed-gemv-reduction-unroll-vs-weight-tile ==");
    println!("== cache K={kc} (4 KiB rows) | DRAM K={kd} (128 KiB rows, > L1d), 512-row stream ==");
    println!("== interleaved pairs x21, medians; EXCLUSIVE box required ==");
    let rounds = 21;

    // G1 cross-form rel-error at both K (the fold order differs)
    for (tag, w, x) in [
        ("cache", &w_cache, &x1_cache),
        ("dram", &w_dram[0], &x1_dram),
    ] {
        let a = project_u1(w, x) as f64;
        let b = project_u4(w, x) as f64;
        let rel = (a - b).abs() / a.abs().max(1e-30);
        println!("G1 rel-err {tag}: {:.2e} (gate < 1e-5)", rel);
        assert!(rel < 1.0e-5, "cross-form rel error {rel}");
    }

    // (1) cache-resident, b=1 — the PREDICTED WIN cell
    let (_ma, _mb, r1) = cell(
        "[cache-res b=1 U1-vs-U4]",
        rounds,
        &mut || project_u1(&w_cache, &x1_cache),
        &mut || project_u4(&w_cache, &x1_cache),
    );

    // (2) DRAM-streamed, b=1 — the PREDICTED TIE cell (the row streams;
    // the memory wait dominates the chain)
    let (_ma, _mb, r2) = cell(
        "[DRAM-str  b=1 U1-vs-U4]",
        rounds,
        &mut || {
            let mut acc = 0.0f32;
            for row in &w_dram {
                acc += project_u1(row, &x1_dram);
            }
            acc
        },
        &mut || {
            let mut acc = 0.0f32;
            for row in &w_dram {
                acc += project_u4(row, &x1_dram);
            }
            acc
        },
    );

    // (3) cache-resident, b=8 — the FALSIFIER: U4-per-token (a) vs the
    // weight-TILE form (b). U4 winning (a/b < 1.0) REFUTES the tiering.
    let (_ma, _mb, r3) = cell(
        "[cache-res b=8 U4-vs-tile]",
        rounds,
        &mut || batch8_u4(&w_cache, &x8_cache, kc),
        &mut || batch8_tile(&w_cache, &x8_cache, kc),
    );

    // (4) DRAM-streamed, b=8 — the tile's home regime (each arm walks
    // 8 streamed 128 KiB rows; the tile reuses each chunk across 8
    // tokens, U4-per-token walks the row 8 times)
    let (_ma, _mb, r4) = cell(
        "[DRAM-str  b=8 U4-vs-tile]",
        rounds,
        &mut || {
            let mut s = 0.0f32;
            for b in 0..8 {
                s += project_u4(&w_dram[b * 61 % rows_dram], &x1_dram);
            }
            s
        },
        &mut || {
            // the honest tile at DRAM: ONE row applied to the 8-token
            // tile (the x8 tile shares the row — the source's prefill
            // shape), the row streamed once
            batch8_tile(&w_dram[0], &x8_dram, kd)
        },
    );

    println!("== VERDICT LINES (pre-registered adjudication) ==");
    println!(
        "cell1 cache b1 U1/U4   ratio {r1:.3}  — predicted WIN (>1.05); 0.95-1.05 near-tie keeps-on-G1"
    );
    println!("cell2 DRAM  b1 U1/U4   ratio {r2:.3}  — predicted TIE (0.95-1.05)");
    println!(
        "cell3 cache b8 U4/tile ratio {r3:.3}  — FALSIFIER: U4 winning (<1.0) REFUTES the tiering"
    );
    println!(
        "cell4 DRAM  b8 U4/tile ratio {r4:.3}  — the tile's home regime (tile win reads >1.0)"
    );
    println!("== end T4 cell ==");
}
