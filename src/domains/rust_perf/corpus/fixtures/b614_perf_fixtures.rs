//! Batch 614 (Plan 587). Replays recorded rates, so nothing here is timed.
//! Standalone: `rustc -D warnings [-O] b614_perf_fixtures.rs`.

fn one_chain(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0.0f32; 4];
    for (x, y) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        for lane in 0..4 {
            acc[lane] += x[lane] * y[lane];
        }
    }
    acc.iter().sum()
}

const LANES: usize = 32;

fn eight_chains(a: &[f32], b: &[f32]) -> f32 {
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

fn knee(latency: f64, loads_per_cycle: f64, pipe_rate: f64) -> u32 {
    (latency * (loads_per_cycle / 2.0).min(pipe_rate)).ceil() as u32
}

/// First swept U whose time is within 3% of the best swept time.
fn measured_knee(sweep: &[(u32, f64)]) -> u32 {
    let best = sweep.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
    sweep.iter().find(|s| s.1 <= best * 1.03).unwrap().0
}

fn r1_value_within_tolerance_on_every_tail() {
    for n in (0..=260).step_by(4) {
        let a: Vec<f32> = (0..n).map(|i| (i as f32 * 0.37).sin()).collect();
        let b: Vec<f32> = (0..n).map(|i| (i as f32 * 0.11).cos()).collect();
        let exact: f64 = a
            .iter()
            .zip(&b)
            .map(|(x, y)| f64::from(*x) * f64::from(*y))
            .sum();
        for got in [one_chain(&a, &b), eight_chains(&a, &b)] {
            assert!((f64::from(got) - exact).abs() < 1e-4, "n={n}");
        }
    }
}

/// The Issue-940 anti-regime: the two forms may not agree bit for bit.
fn r1_reassociation_changes_bits() {
    let a: Vec<f32> = (0..256).map(|i| 1.0 / (i as f32 + 3.0)).collect();
    let b = vec![1.0f32; 256];
    assert_ne!(one_chain(&a, &b).to_bits(), eight_chains(&a, &b).to_bits());
}

fn r1_knee_follows_the_load_bound() {
    // `.benchmarks/190`, third pass, median ns at n = 3840.
    let fused = [
        (1, 707.3),
        (2, 382.8),
        (3, 255.5),
        (4, 194.1),
        (5, 157.5),
        (6, 158.0),
        (8, 155.9),
        (12, 157.4),
        (16, 155.9),
        (24, 156.4),
    ];
    let split = [
        (1, 527.0),
        (2, 299.5),
        (3, 206.8),
        (4, 157.4),
        (5, 159.0),
        (6, 157.8),
        (8, 156.1),
        (12, 157.5),
        (16, 156.8),
        (24, 160.3),
    ];
    let (loads, pipes) = (2.86, 3.95);
    assert_eq!(knee(1.0 / 0.321, loads, pipes), measured_knee(&fused));
    assert_eq!(knee(1.0 / 0.430, loads, pipes), measured_knee(&split));
    // Tamper: drop the load term and the prediction misses both knees.
    assert_eq!(knee(1.0 / 0.321, f64::INFINITY, pipes), 13);
    assert_eq!(knee(1.0 / 0.430, f64::INFINITY, pipes), 10);
}

fn nominal(kernel: f64) -> f64 {
    kernel / 3.0
}

fn sustained(kernel: f64, loads_only: f64) -> Option<f64> {
    if !(kernel.is_finite() && kernel >= 0.0 && loads_only.is_finite() && loads_only > 0.0) {
        return None;
    }
    let ratio = kernel / loads_only;
    ratio.is_finite().then_some(ratio)
}

fn r2_denominator_decides_the_claim() {
    assert_eq!((100.0 * nominal(2.68)).round(), 89.0);
    let measured = sustained(2.68, 2.75).unwrap();
    assert_eq!((100.0 * measured).round(), 97.0);
    // A core that really sustains the nominal rate gives the same answer.
    for rate in [0.0, 1.5, 3.0, 3.25] {
        assert_eq!(sustained(rate, 3.0), Some(nominal(rate)));
    }
    // Tamper: a wrong calibration changes the answer, an unusable one refuses.
    assert_ne!(sustained(2.68, 3.0), Some(measured));
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(sustained(2.68, bad), None);
        assert_eq!(sustained(bad, 2.75), None);
    }
    assert_eq!(sustained(2.68, 0.0), None);
    assert_eq!(sustained(f64::MAX, f64::MIN_POSITIVE), None);
}

fn main() {
    r1_value_within_tolerance_on_every_tail();
    r1_reassociation_changes_bits();
    r1_knee_follows_the_load_bound();
    r2_denominator_decides_the_claim();
    println!("b614: 4/4");
}
