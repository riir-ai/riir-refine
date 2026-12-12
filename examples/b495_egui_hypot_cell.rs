//! Batch 495 — the R1 pre-registered GOAT cell (Plan 450 T3 / Research
//! 484 §R1 bench, written BEFORE any bench per the gate).
//!
//! Arms: (a) the hypot form (`x.hypot(y)` then divide — the source's
//! landed shape); (b) the bounded-domain sqrt form (`sqrt(x*x+y*y)`,
//! f32 throughout); (c) the f64-widened arm (sqrt of the f64 sum, cast
//! back — needs neither regime bound, the accuracy-ceiling arm).
//!
//! Equivalence: sweep-first, f64-referenced (the fixture f495_r1a is the
//! sweep; this cell re-prints the band summary). Timing: interleaved
//! best-of pairs per size, the corpus bench-validator shape.
//!
//! PRIMARY posture: aarch64 (M-series), release, box state disclosed via
//! `../riir-reflex/scripts/bench_preflight.sh` (quote its PROVENANCE line
//! beside any number). Demote clause (Research 484): any loss vs hypot
//! folds R1 to decision-content and the batch to C+ — graded DOWN in the
//! landing, never deferred.
//!
//! Run: `cargo run --release --example b495_egui_hypot_cell`

use std::time::Instant;

fn hypot_len(x: f32, y: f32) -> f32 {
    x.hypot(y)
}

fn sqrt_len(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

fn f64_len(x: f32, y: f32) -> f32 {
    ((x as f64) * (x as f64) + (y as f64) * (y as f64)).sqrt() as f32
}

/// deterministic LCG grid over the bounded UI band (1e-3..1e3, mixed
/// signs, never the near-zero floor in the hot band).
fn make_grid(n: usize) -> (Vec<f32>, Vec<f32>) {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    for _ in 0..n {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let a = ((state >> 33) % 2_000_000) as f32 / 1000.0; // 0..=2000
        let b = ((state >> 13) % 2_000_000) as f32 / 1000.0 - 1000.0;
        xs.push(a / 100.0 + 0.01);
        ys.push(b / 100.0);
    }
    (xs, ys)
}

/// The interleaved best-of helper is inlined in main (the cell's own
/// loop shape); the standalone form is retained for re-runs by lane
/// tooling — hence the allow.
#[allow(dead_code)]
#[allow(clippy::type_complexity)]
fn time_arm(
    f: &dyn Fn(&[f32], &[f32], &mut Vec<f32>),
    xs: &[f32],
    ys: &[f32],
    out: &mut Vec<f32>,
) -> f64 {
    // warmup
    for _ in 0..3 {
        f(xs, ys, out);
    }
    let mut best = f64::MAX;
    for _ in 0..15 {
        let t = Instant::now();
        f(xs, ys, out);
        let d = t.elapsed().as_secs_f64();
        if d < best {
            best = d;
        }
        std::hint::black_box(&out[0]);
    }
    best
}

fn main() {
    println!("== b495 R1 cell: hypot vs bounded-sqrt vs f64-widened ==");
    println!("== posture: aarch64 release; PROVENANCE quoted beside the record ==");

    // 1) the equivalence band re-print (sweep-first; the fixture owns
    //    the full grid — this is the in-cell spot check).
    let mut max_sqrt_ulp = 0u32;
    let mut max_f64_ulp = 0u32;
    let grid: [f32; 13] = [
        1e-2, 0.5, 1.0, 2.0, 5.0, 10.0, 100.0, 1000.0, -1.0, -31.6, -316.0, -1000.0, 7.7,
    ];
    for &x in &grid {
        for &y in &grid {
            let reference = (x as f64).hypot(y as f64);
            let s = sqrt_len(x, y);
            let w = f64_len(x, y);
            max_sqrt_ulp = max_sqrt_ulp.max(ulp(s, reference as f32));
            max_f64_ulp = max_f64_ulp.max(ulp(w, reference as f32));
        }
    }
    println!(
        "equivalence band: bounded-sqrt {} ulp / f64-widened {} ulp vs the f64 reference (target ≤ 2)",
        max_sqrt_ulp, max_f64_ulp
    );

    // 2) the A/B — interleaved best-of pairs per size.
    for n in [4_096usize, 16_384, 65_536, 262_144] {
        let (xs, ys) = make_grid(n);
        let mut out = vec![0f32; n];

        let mut best_hypot = f64::MAX;
        let mut best_sqrt = f64::MAX;
        let mut best_f64 = f64::MAX;
        // interleaved pairs: (hypot, sqrt) then (hypot, f64) x repeats
        for _ in 0..15 {
            let t = Instant::now();
            for i in 0..n {
                out[i] = hypot_len(xs[i], ys[i]);
            }
            std::hint::black_box(&out[0]);
            best_hypot = best_hypot.min(t.elapsed().as_secs_f64());

            let t = Instant::now();
            for i in 0..n {
                out[i] = sqrt_len(xs[i], ys[i]);
            }
            std::hint::black_box(&out[0]);
            best_sqrt = best_sqrt.min(t.elapsed().as_secs_f64());

            let t = Instant::now();
            for i in 0..n {
                out[i] = f64_len(xs[i], ys[i]);
            }
            std::hint::black_box(&out[0]);
            best_f64 = best_f64.min(t.elapsed().as_secs_f64());
        }
        println!(
            "n={n:>7}: hypot {:.2?} | bounded-sqrt {:.2?} ({:.3}x) | f64-widened {:.2?} ({:.3}x)",
            best_hypot,
            best_sqrt,
            best_hypot / best_sqrt,
            best_f64,
            best_hypot / best_f64,
        );
    }

    // 3) the anti-regime census (the rule refuses there; the gate form
    //    matches hypot exactly).
    let hx = 1e-23f32;
    let hy = 2e-24f32;
    let hypot_exact = hypot_len(hx, hy);
    let raw = sqrt_len(hx, hy);
    let gated = if hx.abs() < 1e-19 && hy.abs() < 1e-19 {
        hx.hypot(hy)
    } else {
        sqrt_len(hx, hy)
    };
    println!(
        "anti-regime census: hypot {hypot_exact:e} stays exact; raw sqrt {raw:e} degrades; gated {gated:e} == hypot ({})",
        gated == hypot_exact
    );
    assert_eq!(gated, hypot_exact, "the floor gate must refuse");
    println!("cell complete");
}

fn ulp(a: f32, b: f32) -> u32 {
    if a == b {
        return 0;
    }
    let ab = a.to_bits();
    let bb = b.to_bits();
    let sa = if ab & 0x8000_0000 != 0 {
        0x8000_0000 - (ab & 0x7FFF_FFFF)
    } else {
        ab
    };
    let sb = if bb & 0x8000_0000 != 0 {
        0x8000_0000 - (bb & 0x7FFF_FFFF)
    } else {
        bb
    };
    sa.abs_diff(sb)
}
