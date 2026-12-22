//! Batch 482 sec fixture preflight — the `prometheus/client_rust`
//! constructor-validation rule (Plan 461 / Research 495). Source:
//! `prometheus/client_rust` @
//! `d363408a0bb780765e9e9f32a75bba0c3e51500a` (dual Apache-2.0/MIT).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the MECHANISM, zero source pasted.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b482_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the four-arm discipline):
//! - `f482_r2a`  the sorted control: the VALIDATED constructor accepts
//!   strictly-ascending bounds; every downstream consumer may rely on
//!   the ascending ladder.
//! - `f482_r2b`  the mis-classification arm: the UNVALIDATED constructor
//!   with the caller-supplied unsorted input [100.0, 10.0, 1.0]
//!   mis-classifies observations (the first bound >= v in VEC order)
//!   AND emits a non-ascending `le` ladder — the spec-invalid wire
//!   form (both silent).
//! - `f482_r2c`  the duplicate-bounds arm: [5.0, 5.0] accepted silently
//!   by the unvalidated constructor; the validated one refuses with
//!   the typed `DuplicateBound`.
//! - `f482_r2d`  the tamper: the downstream cumulative-delta consumer —
//!   bucket counts derived from successive cumulative differences —
//!   reads WRONG (zero/negative-class) counts from the non-ascending
//!   ladder, while the validated constructor refused the input up
//!   front. The harm is OBSERVED, never clamped away.
#![allow(dead_code)]

// ── models ──────────────────────────────────────────────────────────────
mod r2 {
    /// THE UNVALIDATED MODEL (the defect shape): any caller-supplied
    /// bounds accepted; observation classified by the FIRST bound >= v
    /// in VEC ORDER; the ladder emitted in vec order.
    #[derive(Debug)]
    pub struct RawHistogram {
        pub buckets: Vec<(f64, u64)>, // (upper_bound, count)
        pub sum: f64,
        pub count: u64,
    }

    impl RawHistogram {
        pub fn new(bounds: &[f64]) -> Self {
            let mut buckets: Vec<(f64, u64)> = bounds
                .iter()
                .copied()
                .filter(|b| b.is_finite())
                .map(|b| (b, 0))
                .collect();
            buckets.push((f64::INFINITY, 0));
            Self { buckets, sum: 0.0, count: 0 }
        }

        pub fn observe(&mut self, v: f64) {
            self.sum += v;
            self.count += 1;
            if let Some((_, c)) = self.buckets.iter_mut().find(|(ub, _)| *ub >= v) {
                *c += 1;
            }
        }

        pub fn cumulative_ladder(&self) -> Vec<(f64, u64)> {
            let mut cum = 0u64;
            self.buckets.iter().map(|(ub, c)| { cum += c; (*ub, cum) }).collect()
        }
    }

    /// THE VALIDATED MODEL (the fixed shape): the order contract
    /// enforced at the boundary — refuse loud, typed errors naming the
    /// offending pair / the duplicate.
    #[derive(Debug, PartialEq)]
    pub enum BoundsError {
        NotAscending { prev: f64, next: f64 },
        DuplicateBound(f64),
    }

    #[derive(Debug, PartialEq)]
    pub struct ValidatedHistogram {
        pub buckets: Vec<(f64, u64)>,
        pub sum: f64,
        pub count: u64,
    }

    impl ValidatedHistogram {
        pub fn new(bounds: &[f64]) -> Result<Self, BoundsError> {
            let finite: Vec<f64> =
                bounds.iter().copied().filter(|b| b.is_finite()).collect();
            for w in finite.windows(2) {
                let (prev, next) = (w[0], w[1]);
                if next < prev {
                    return Err(BoundsError::NotAscending { prev, next });
                }
                if next == prev {
                    return Err(BoundsError::DuplicateBound(prev));
                }
            }
            let mut buckets: Vec<(f64, u64)> =
                finite.into_iter().map(|b| (b, 0)).collect();
            buckets.push((f64::INFINITY, 0));
            Ok(Self { buckets, sum: 0.0, count: 0 })
        }

        pub fn observe(&mut self, v: f64) {
            self.sum += v;
            self.count += 1;
            if let Some((_, c)) = self.buckets.iter_mut().find(|(ub, _)| *ub >= v) {
                *c += 1;
            }
        }

        pub fn cumulative_ladder(&self) -> Vec<(f64, u64)> {
            let mut cum = 0u64;
            self.buckets.iter().map(|(ub, c)| { cum += c; (*ub, cum) }).collect()
        }
    }

    /// THE DOWNSTREAM CONSUMER (the tamper's victim): bucket counts
    /// derived from successive cumulative differences — the classic
    /// scraper/rate-panel read of a histogram series.
    pub fn cumulative_deltas(ladder: &[(f64, u64)]) -> Vec<(f64, i64)> {
        let mut out = Vec::with_capacity(ladder.len());
        let mut prev: u64 = 0;
        for (ub, cum) in ladder {
            // A non-ascending ladder can make cum go DOWN; the
            // wrapping_sub makes the damage OBSERVABLE (a huge count)
            // rather than panicking — the consumer sees garbage either
            // way, silently.
            let delta = if *cum >= prev { (*cum - prev) as i64 } else { -((prev - *cum) as i64) };
            out.push((*ub, delta));
            prev = *cum;
        }
        out
    }

    pub fn is_strictly_ascending(ladder: &[(f64, u64)]) -> bool {
        ladder.windows(2).all(|w| w[0].0 < w[1].0)
    }
}

// ── f482_r2a — the sorted control ───────────────────────────────────────
#[test]
fn f482_r2a_sorted_bounds_accepted_and_ladder_ascending() {
    use r2::{ValidatedHistogram, is_strictly_ascending};

    let mut h = ValidatedHistogram::new(&[1.0, 10.0, 100.0])
        .expect("sorted bounds accepted");
    h.observe(50.0);
    h.observe(5.0);
    h.observe(500.0);

    let ladder = h.cumulative_ladder();
    assert!(is_strictly_ascending(&ladder), "the validated ladder ascends");
    // The per-bucket counts recover cleanly from the deltas.
    let deltas = r2::cumulative_deltas(&ladder);
    assert_eq!(
        deltas,
        vec![(1.0, 0), (10.0, 1), (100.0, 1), (f64::INFINITY, 1)],
        "the downstream consumer reads TRUE bucket counts"
    );
}

// ── f482_r2b — the mis-classification arm ───────────────────────────────
#[test]
fn f482_r2b_unsorted_input_misclassifies_and_ladder_descends() {
    use r2::{RawHistogram, is_strictly_ascending};

    // The caller-supplied UNSORTED config (the built-in helpers sort;
    // hand-built/config input does not — the harm scope, C2).
    let mut h = RawHistogram::new(&[100.0, 10.0, 1.0]);

    h.observe(50.0);
    // The FIRST bound >= 50 in VEC order is 100.0 — the observation
    // lands in the WRONG bucket (a sorted construction would file it
    // under 100.0 too here, but the next case distinguishes):
    let bucket_of = |h: &RawHistogram, v: f64| {
        h.buckets.iter().position(|(ub, _)| *ub >= v).unwrap()
    };
    assert_eq!(bucket_of(&h, 50.0), 0, "50.0 filed under the 100.0 bound (index 0)");

    h.observe(5.0);
    // 5.0 should land under the 1.0 bound in a sorted world — here the
    // first bound >= 5.0 in vec order is 100.0 again (index 0): WRONG.
    assert_eq!(bucket_of(&h, 5.0), 0, "5.0 ALSO filed under the 100.0 bound");

    // Every bucket index 1 and 2 is unreachable for values in (1.0,
    // 100.0): the middle bounds are dead.
    let ladder = h.cumulative_ladder();
    assert!(
        !is_strictly_ascending(&ladder),
        "the emitted le ladder is NON-ascending — the spec-invalid wire form"
    );
    assert_eq!(
        ladder.iter().map(|(ub, _)| *ub).collect::<Vec<f64>>(),
        vec![100.0, 10.0, 1.0, f64::INFINITY],
        "the ladder carries the construction order, not the semantic order"
    );
}

// ── f482_r2c — the duplicate-bounds arm ─────────────────────────────────
#[test]
fn f482_r2c_duplicate_bounds_refused_loud() {
    use r2::{BoundsError, RawHistogram, ValidatedHistogram};

    // The unvalidated constructor accepts duplicates silently:
    let mut raw = RawHistogram::new(&[5.0, 5.0, 10.0]);
    raw.observe(5.0);
    let ladder = raw.cumulative_ladder();
    let fives = ladder.iter().filter(|(ub, _)| *ub == 5.0).count();
    assert_eq!(fives, 2, "the silent duplicate: two le=5.0 series emitted");

    // The validated constructor refuses, naming the duplicate:
    assert_eq!(
        ValidatedHistogram::new(&[5.0, 5.0, 10.0]),
        Err(BoundsError::DuplicateBound(5.0))
    );
}

// ── f482_r2d — the tamper: the downstream consumer reads garbage ────────
#[test]
fn f482_r2d_downstream_consumer_reads_garbage_from_descending_ladder() {
    use r2::{RawHistogram, ValidatedHistogram, cumulative_deltas, is_strictly_ascending};

    // The unvalidated path: unsorted input, a few observations, then
    // the downstream consumer's read.
    let mut raw = RawHistogram::new(&[100.0, 10.0, 1.0]);
    raw.observe(5.0);
    raw.observe(5.0);
    raw.observe(50.0);
    let ladder = raw.cumulative_ladder();
    assert!(!is_strictly_ascending(&ladder));
    let deltas = cumulative_deltas(&ladder);
    // The deltas read ZERO for the dead bounds (the mis-classified
    // observations piled into the first vec-order bucket) — the
    // consumer's panel shows empty buckets where traffic exists:
    assert_eq!(
        deltas,
        vec![(100.0, 3), (10.0, 0), (1.0, 0), (f64::INFINITY, 0)],
        "the consumer reads 3-0-0-0: the middle bounds look traffic-free"
    );

    // The validated path: the SAME input is refused up front — the
    // garbage series is never emitted, the operator fixes the config.
    assert!(ValidatedHistogram::new(&[100.0, 10.0, 1.0]).is_err());
}
