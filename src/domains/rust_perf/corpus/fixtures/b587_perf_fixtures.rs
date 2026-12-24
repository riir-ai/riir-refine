//! Plan 587. Replay a recorded load calibration without timing this machine.
//! The two samples must cover the same core, load width and cache regime.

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

fn main() {
    // Nominal and measured denominators answer different questions.
    assert_eq!((100.0 * nominal(2.68)).round(), 89.0);
    let measured = sustained(2.68, 2.75).unwrap();
    assert!((measured - 268.0 / 275.0).abs() < 1e-12);
    assert_eq!((100.0 * nominal(2.75)).round(), 92.0);
    // Agreement at the nominal ceiling. Preserve overshoot for review.
    for rate in [0.0, 1.5, 3.0, 3.25] {
        assert_eq!(sustained(rate, 3.0), Some(nominal(rate)));
    }
    // Tampering with the calibration changes the answer or invalidates it.
    assert_ne!(sustained(2.68, 3.0), Some(measured));
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(sustained(2.68, bad), None);
        assert_eq!(sustained(bad, 2.75), None);
    }
    assert_eq!(sustained(2.68, 0.0), None);
    assert_eq!(sustained(f64::MAX, f64::MIN_POSITIVE), None);
    println!(
        "nominal={:.3}% sustained={:.3}%",
        100.0 * nominal(2.68),
        100.0 * measured
    );
}
