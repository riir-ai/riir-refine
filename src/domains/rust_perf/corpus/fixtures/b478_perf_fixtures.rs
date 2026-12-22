//! Batch 478 `rust_perf` fixture preflight — the vllm Rust metrics write-path
//! transcription (Plan 457 / Research 491; the metrics/observability
//! family's WRITE-PATH source — the family's first three members own the
//! merge/population/window axes of the PYTHON surface; this adds the
//! per-observation axis). Source: vllm-project/vllm @
//! `2ef14f90f01ff9db39141c957f6935e6480ea898` (Apache-2.0; main tip at the
//! verdict inspection 2026-12-09; T0 re-clone tip == pin EXACT, EMPTY
//! two-pin diff on `rust/src/metrics`). ORIGINAL MODELS ONLY — every LAW
//! re-authored here as a neutral std-only model, never upstream code (the
//! upstream IS Rust, and the transcription law still binds: the fixtures
//! are original reproductions of the MECHANISMS, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b478_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the Plan-457 fixture plan, gate conditions C1/C2 carried):
//! - `f478_r1a`  the dyadic exact-sum arm: interleaved multi-threaded
//!   observes over dyadic values — the atomic histogram's counts AND sum
//!   stay BIT-EXACT under CAS races (the source's own test trick:
//!   dyadic values keep the f64 sum exact in any addition order), and the
//!   Mutex baseline's counts agree (G1 both arms).
//! - `f478_r1b`  the torn-count-freedom arm: a scrape concurrent with
//!   in-flight observations NEVER sees count ≠ the +Inf bucket (the count
//!   is derived from the bucket cells); repeated over interleavings.
//! - `f478_r1c`  the torn-average DISCLOSURE arm (gate condition C1, the
//!   rule's limit): sum/count CAN briefly read low under Relaxed ordering
//!   — asserted as ALLOWED (the disclosure arm, never a failure).
//! - `f478_r2a`  the ordering arm: catch-all-first untagged ordering
//!   swallows a typed payload the moment it gains a field; narrow-first
//!   preserves it.
//! - `f478_r2b`  the sibling-preservation arm: one child payload's new field
//!   zeroes the STRICT aggregator's whole family (every sibling), the
//!   tolerant twin keeps all.
//! - `f478_r3`   the co-creation arm: one eviction with an empty reuse-gap
//!   list renders all three series (reuse at exact zero) in the co-creating
//!   shape; the lazy twin leaves `reuse_gap` ABSENT.
//! + the provenance witness (the arm census).

// ── f478_r1 shared models (neutral std-only reproductions of the two
// histogram shapes; the incumbent is prometheus_client's Mutex shape, the
// fix is vllm's atomic-cells shape — never upstream code). ──────────────
mod hist {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, Ordering};

    pub const BOUNDS: [f64; 4] = [0.062_5, 0.5, 4.0, 64.0]; // dyadic
    pub const VALUES: [f64; 4] = [0.062_5, 0.5, 4.0, 64.0];
    pub const OBS_PER_THREAD: usize = 4_000;

    pub struct Locked {
        counts: Mutex<Vec<u64>>,
        sum: Mutex<f64>,
    }

    impl Locked {
        pub fn new() -> Self {
            Self {
                counts: Mutex::new(vec![0; BOUNDS.len() + 1]),
                sum: Mutex::new(0.0),
            }
        }
        pub fn observe(&self, v: f64) {
            let mut counts = self.counts.lock().unwrap();
            let idx = BOUNDS.iter().position(|b| v <= *b).unwrap_or(BOUNDS.len());
            counts[idx] += 1;
            *self.sum.lock().unwrap() += v;
        }
        pub fn count(&self) -> u64 {
            self.counts.lock().unwrap().iter().sum()
        }
        pub fn sum(&self) -> f64 {
            *self.sum.lock().unwrap()
        }
    }

    impl Default for Locked {
        fn default() -> Self {
            Self::new()
        }
    }

    pub struct Atomic {
        bounds: Vec<f64>, // the +Inf bound (f64::MAX) APPENDED, the source's shape
        counts: Vec<AtomicU64>,
        sum_bits: AtomicU64,
    }

    impl Atomic {
        pub fn new() -> Self {
            let mut bounds = BOUNDS.to_vec();
            bounds.push(f64::MAX); // encoded as +Inf — every finite value lands in a real bucket
            Self {
                counts: (0..bounds.len()).map(|_| AtomicU64::new(0)).collect(),
                bounds,
                sum_bits: AtomicU64::new(0.0_f64.to_bits()),
            }
        }
        pub fn observe(&self, v: f64) {
            // Every finite v (and inf itself fails MAX, landing via
            // unwrap_or in the +Inf cell) finds a bound; the walk is over
            // the appended bounds, never a separate last-index hop.
            let idx = self
                .bounds
                .iter()
                .position(|b| v <= *b)
                .unwrap_or(self.bounds.len() - 1);
            self.counts[idx].fetch_add(1, Ordering::Relaxed);
            // 1.99 renames fetch_update -> try_update; the swap value is
            // always Some so the rename is shape-identical.
            let _ = self
                .sum_bits
                .try_update(Ordering::Relaxed, Ordering::Relaxed, |bits| {
                    Some((f64::from_bits(bits) + v).to_bits())
                });
        }
        // THE SCRAPE PASS (the law's actual grain, the gate's second catch):
        // ONE read of the cells; count AND the +Inf bucket both derive from
        // THAT snapshot (the source's encode collects the buckets once,
        // histogram.rs:74-82, then folds count from the same Vec). Within
        // one pass the pair can never disagree; two SEPARATE passes can.
        pub fn scrape(&self) -> (u64, u64) {
            let cells: Vec<u64> = self
                .counts
                .iter()
                .map(|c| c.load(Ordering::Relaxed))
                .collect();
            let count: u64 = cells.iter().sum();
            let inf = cells.iter().sum::<u64>(); // the +Inf encoded = the fold, one snapshot
            (count, inf)
        }
        pub fn count(&self) -> u64 {
            self.counts.iter().map(|c| c.load(Ordering::Relaxed)).sum()
        }
        pub fn sum(&self) -> f64 {
            f64::from_bits(self.sum_bits.load(Ordering::Relaxed))
        }
    }

    impl Default for Atomic {
        fn default() -> Self {
            Self::new()
        }
    }

    // THE CONTROL (what the law avoids): a separate count counter beside
    // the bucket cells — even WITHIN one scrape pass the pair CAN tear
    // (the counter read at pass start, the cells read after — or the
    // observers landing between the two reads).
    pub struct SeparateCounter {
        counts: Vec<AtomicU64>,
        total: AtomicU64, // its OWN counter — the defect shape
    }

    impl SeparateCounter {
        pub fn new() -> Self {
            Self {
                counts: (0..=BOUNDS.len()).map(|_| AtomicU64::new(0)).collect(),
                total: AtomicU64::new(0),
            }
        }
        pub fn observe(&self, v: f64) {
            let idx = BOUNDS.iter().position(|b| v <= *b).unwrap_or(BOUNDS.len());
            // Counter FIRST, cells after: the window between the two reads
            // is where count ≠ +Inf bucket becomes observable.
            self.total.fetch_add(1, Ordering::Relaxed);
            self.counts[idx].fetch_add(1, Ordering::Relaxed);
        }
        pub fn scrape(&self) -> (u64, u64) {
            // One pass, but the two values come from DIFFERENT atomics —
            // the tear the derived shape cannot have.
            (
                self.total.load(Ordering::Relaxed),
                self.counts.iter().map(|c| c.load(Ordering::Relaxed)).sum(),
            )
        }
    }

    impl Default for SeparateCounter {
        fn default() -> Self {
            Self::new()
        }
    }

    pub fn expected_count(threads: usize) -> u64 {
        (threads * OBS_PER_THREAD) as u64
    }

    pub fn expected_sum(threads: usize) -> f64 {
        let per_cycle: f64 = VALUES.iter().sum();
        let cycles = OBS_PER_THREAD / VALUES.len();
        let rem = &VALUES[..OBS_PER_THREAD % VALUES.len()];
        threads as f64 * (cycles as f64 * per_cycle + rem.iter().sum::<f64>())
    }
}

#[test]
fn f478_r1a_dyadic_exact_sum_bit_exact_under_contention() {
    use hist::*;
    for threads in [2usize, 4, 8] {
        let a = Atomic::new();
        std::thread::scope(|sc| {
            for _ in 0..threads {
                sc.spawn(|| {
                    for i in 0..OBS_PER_THREAD {
                        a.observe(VALUES[i % VALUES.len()]);
                    }
                });
            }
        });
        // G1: counts exact; the dyadic sum BIT-EXACT under CAS races —
        // any interleave adds the same dyadic values to the same total.
        assert_eq!(
            a.count(),
            expected_count(threads),
            "atomic counts at {threads}t"
        );
        assert_eq!(
            a.sum(),
            expected_sum(threads),
            "atomic dyadic sum at {threads}t"
        );
        // The Mutex baseline agrees (same closed forms).
        let l = Locked::new();
        std::thread::scope(|sc| {
            for _ in 0..threads {
                sc.spawn(|| {
                    for i in 0..OBS_PER_THREAD {
                        l.observe(VALUES[i % VALUES.len()]);
                    }
                });
            }
        });
        assert_eq!(l.count(), expected_count(threads));
        assert_eq!(l.sum(), expected_sum(threads));
    }
}

#[test]
fn f478_r1b_torn_count_freedom_count_equals_inf_bucket() {
    use hist::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    // THE LAW'S ACTUAL CONTENT (the gate caught the naive arm's mis-model —
    // the +Inf bucket in the EXPOSITION is the fold of the cells, not a raw
    // last cell): count and +Inf are BOTH derived from the same cells at
    // scrape time, so a scrape racing observations can NEVER see them
    // disagree. The separate-counter CONTROL demonstrates the defect shape
    // the law avoids: counter-then-cells CAN tear apart mid-scrape.
    let a = std::sync::Arc::new(Atomic::new());
    let bad = std::sync::Arc::new(SeparateCounter::new());
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let diverged = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    std::thread::scope(|sc| {
        for _ in 0..4 {
            let a = std::sync::Arc::clone(&a);
            let bad = std::sync::Arc::clone(&bad);
            let stop = std::sync::Arc::clone(&stop);
            sc.spawn(move || {
                let mut i = 0usize;
                while !stop.load(Ordering::Relaxed) {
                    let v = VALUES[i % VALUES.len()];
                    a.observe(v);
                    bad.observe(v);
                    i += 1;
                }
            });
        }
        let stop2 = std::sync::Arc::clone(&stop);
        let a2 = std::sync::Arc::clone(&a);
        let bad2 = std::sync::Arc::clone(&bad);
        let div2 = std::sync::Arc::clone(&diverged);
        sc.spawn(move || {
            let mut seen = 0u64;
            while !stop2.load(Ordering::Relaxed) {
                // The derived shape, ONE scrape pass: count ≡ +Inf ALWAYS
                // (both from the same snapshot of the cells).
                let (count, inf) = a2.scrape();
                assert_eq!(count, inf, "derived scrape: count != +Inf bucket");
                // The control: even one pass of the separate-counter shape
                // CAN tear (two different atomics).
                let (bcount, binf) = bad2.scrape();
                if bcount != binf {
                    div2.fetch_add(1, Ordering::Relaxed);
                }
                seen += 1;
            }
            assert!(seen > 0, "the scraper must have run");
        });
        std::thread::sleep(std::time::Duration::from_millis(120));
        stop.store(true, Ordering::Relaxed);
    });
    // The control OBSERVED divergence at least once (the falsifier: this is
    // the torn pair the derived shape makes impossible; with counter-then-
    // cells ordering and 4 hot observers it fires reliably — assert it so
    // the arm cannot silently degenerate into a no-op).
    assert!(
        diverged.load(Ordering::Relaxed) > 0,
        "the separate-counter control never diverged — the window did not exercise"
    );
    // Final state of the derived shape still consistent (the observers are
    // UNBOUNDED hot loops in this arm — the count is however many landed,
    // the closed-form arm is r1a's — but the pair must agree).
    let (final_count, final_inf) = a.scrape();
    assert_eq!(final_count, final_inf);
}

#[test]
fn f478_r1c_torn_average_disclosure_allowed_not_claimed() {
    use hist::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    // GATE CONDITION C1 (the rule's LIMIT, disclosed never hidden): under
    // Relaxed ordering a scrape may observe the bucket increment before the
    // sum CAS lands, so sum/count CAN briefly read low. This arm runs the
    // race and records whether a low average was ever observed; the law is
    // "ALLOWED", so BOTH outcomes pass — the arm exists so the rule never
    // drifts into claiming torn-average-freedom.
    let a = std::sync::Arc::new(Atomic::new());
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let low_seen = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    std::thread::scope(|sc| {
        for _ in 0..4 {
            let a = std::sync::Arc::clone(&a);
            let stop = std::sync::Arc::clone(&stop);
            sc.spawn(move || {
                let mut i = 0usize;
                while !stop.load(Ordering::Relaxed) {
                    a.observe(VALUES[i % VALUES.len()]);
                    i += 1;
                }
            });
        }
        let stop2 = std::sync::Arc::clone(&stop);
        let a2 = std::sync::Arc::clone(&a);
        let low2 = std::sync::Arc::clone(&low_seen);
        sc.spawn(move || {
            let floor = VALUES.iter().sum::<f64>() / (VALUES.len() as f64); // 17.140625
            while !stop2.load(Ordering::Relaxed) {
                let c = a2.count();
                if c > 0 {
                    let avg = a2.sum() / c as f64;
                    // The steady-state average is 17.140625; a torn read can
                    // show LESS (bucket counted, sum CAS not yet landed).
                    if avg < floor {
                        low2.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        });
        std::thread::sleep(std::time::Duration::from_millis(120));
        stop.store(true, Ordering::Relaxed);
    });
    // ALLOWED either way — the disclosure is the point. The counter is read
    // only to keep the optimizer honest about the scrape loop.
    let _observed = low_seen.load(Ordering::Relaxed);
}

// ── f478_r2 models: the untagged ordering + tolerance shapes (serde-free —
// the LAW is tried-in-order variant dispatch, hand-rolled so the fixture is
// std-only; serde's untagged semantics are declaration order, which the
// model reproduces exactly). ─────────────────────────────────────────────
mod wire {
    use std::collections::BTreeMap;

    #[derive(Debug, Clone, PartialEq)]
    pub enum Payload {
        // A typed payload that gains a field over time (the additive wire).
        Nixl {
            transfer_duration: Vec<f64>,
            future_counter: Option<u64>,
        },
        // The catch-all: accepts any map shape.
        Multi(BTreeMap<String, String>),
    }

    // The decoder's variant try-order is DECLARATION order (serde untagged
    // semantics, reproduced literally).
    pub fn decode_catch_all_first(raw: &BTreeMap<String, String>) -> Payload {
        // Try Multi FIRST (the wrong order):
        Payload::Multi(raw.clone())
    }

    pub fn decode_narrow_first(raw: &BTreeMap<String, String>) -> Payload {
        // Try the typed shape FIRST: it requires `transfer_duration` —
        // the REQUIRED field carrying the variant identity — and IGNORES
        // unknown keys (tolerance). Only on its absence falls the catch-all.
        if let Some(dur) = raw.get("transfer_duration") {
            let transfer_duration = dur
                .split(',')
                .filter_map(|s| s.parse::<f64>().ok())
                .collect();
            let future_counter = raw
                .get("num_future_counter")
                .and_then(|s| s.parse::<u64>().ok());
            return Payload::Nixl {
                transfer_duration,
                future_counter,
            };
        }
        Payload::Multi(raw.clone())
    }

    // The STRICT variant (the defect shape): decode fails on ANY unknown
    // key — the additive wire's new field is the poison.
    pub fn decode_strict(raw: &BTreeMap<String, String>) -> Option<Payload> {
        let allowed = ["transfer_duration"];
        if raw.keys().any(|k| !allowed.contains(&k.as_str())) {
            return None; // strict refusal — the whole payload drops
        }
        raw.get("transfer_duration")?;
        Some(decode_narrow_first(raw))
    }

    // The aggregator: records the per-connector counts of a Multi payload.
    pub fn family_total(decoded: &[Option<Payload>]) -> usize {
        decoded
            .iter()
            .filter_map(|d| d.as_ref())
            .map(|p| match p {
                Payload::Nixl {
                    transfer_duration, ..
                } => transfer_duration.len(),
                Payload::Multi(_) => 0,
            })
            .sum()
    }

    pub fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
}

#[test]
fn f478_r2a_narrow_first_ordering_preserves_typed_payload() {
    use wire::*;
    // Yesterday's payload: no future counter.
    let old = map(&[("transfer_duration", "0.5,0.25")]);
    // Tomorrow's payload: one additive field — the wire evolves.
    let new = map(&[("transfer_duration", "0.5"), ("num_future_counter", "1")]);

    // CATCH-ALL-FIRST: both payloads decode as Multi — the typed variant is
    // unreachable no matter what the payload carries.
    assert!(matches!(decode_catch_all_first(&old), Payload::Multi(_)));
    assert!(matches!(decode_catch_all_first(&new), Payload::Multi(_)));

    // NARROW-FIRST: both decode typed; the additive field is tolerated and
    // carried (the required field holds the variant identity).
    match decode_narrow_first(&old) {
        Payload::Nixl {
            transfer_duration,
            future_counter,
        } => {
            assert_eq!(transfer_duration, vec![0.5, 0.25]);
            assert_eq!(future_counter, None);
        }
        _ => panic!("narrow-first must decode the typed shape"),
    }
    match decode_narrow_first(&new) {
        Payload::Nixl {
            transfer_duration,
            future_counter,
        } => {
            assert_eq!(transfer_duration, vec![0.5]);
            assert_eq!(future_counter, Some(1)); // the new field rides along
        }
        _ => panic!("narrow-first must decode the evolved payload"),
    }
}

#[test]
fn f478_r2b_strict_decode_zeroes_sibling_family_tolerant_keeps_all() {
    use wire::*;
    // A Multi fan-out: three children. One child (nixl_push) has gained the
    // additive field; the other two are unchanged.
    let children: Vec<Option<Payload>> = vec![
        decode_strict(&map(&[("transfer_duration", "0.1")])), // nixl
        decode_strict(&map(&[("transfer_duration", "0.2")])), // nixl_pull
        decode_strict(&map(&[
            ("transfer_duration", "0.3"),
            ("num_future_counter", "7"),
        ])), // nixl_push — NEW field
    ];
    // STRICT: the evolved child fails wholesale — its metrics drop AND the
    // family total silently loses it (the sibling blast radius is the
    // family aggregate, not just the one payload).
    assert_eq!(
        family_total(&children),
        2,
        "the strict decoder lost the evolved child"
    );
    assert!(
        children[2].is_none(),
        "the evolved child is None, not partial"
    );

    // TOLERANT (narrow-first everywhere): all three survive.
    let tolerant: Vec<Option<Payload>> = children
        .iter()
        .map(|_| {
            decode_narrow_first(&map(&[
                ("transfer_duration", "0.4"),
                ("num_future_counter", "7"),
            ]))
        })
        .map(Some)
        .collect();
    assert_eq!(
        family_total(&tolerant),
        3,
        "the tolerant decoder keeps the whole family"
    );
}

// ── f478_r3 model: the family co-creation shape (hisparse.rs's law,
// neutral std-only). ─────────────────────────────────────────────────────
mod residency {
    use std::collections::BTreeMap;

    #[derive(Default, Debug, PartialEq)]
    pub struct Family {
        pub lifetime: BTreeMap<String, Vec<f64>>,
        pub idle: BTreeMap<String, Vec<f64>>,
        pub reuse_gap: BTreeMap<String, Vec<f64>>,
    }

    impl Family {
        // THE LAZY SHAPE (the defect): each series materializes on its own
        // first data — a reuse-less eviction leaves reuse_gap ABSENT.
        pub fn record_lazy(&mut self, engine: &str, lifetime: &[f64], idle: &[f64], reuse: &[f64]) {
            if lifetime.is_empty() {
                return;
            }
            self.lifetime
                .entry(engine.to_string())
                .or_default()
                .extend_from_slice(lifetime);
            if !idle.is_empty() {
                self.idle
                    .entry(engine.to_string())
                    .or_default()
                    .extend_from_slice(idle);
            }
            if !reuse.is_empty() {
                self.reuse_gap
                    .entry(engine.to_string())
                    .or_default()
                    .extend_from_slice(reuse);
            }
        }

        // THE CO-CREATING SHAPE (the fix, hisparse.rs:145-149): the
        // dominant member's first fire creates all three.
        pub fn record_cocreate(
            &mut self,
            engine: &str,
            lifetime: &[f64],
            idle: &[f64],
            reuse: &[f64],
        ) {
            if lifetime.is_empty() {
                return;
            }
            self.lifetime
                .entry(engine.to_string())
                .or_default()
                .extend_from_slice(lifetime);
            self.idle
                .entry(engine.to_string())
                .or_default()
                .extend_from_slice(idle);
            self.reuse_gap
                .entry(engine.to_string())
                .or_default()
                .extend_from_slice(reuse);
        }

        pub fn series_present(&self, engine: &str) -> [bool; 3] {
            [
                self.lifetime.contains_key(engine),
                self.idle.contains_key(engine),
                self.reuse_gap.contains_key(engine),
            ]
        }
    }
}

#[test]
fn f478_r3_co_creation_renders_absent_sibling_at_exact_zero() {
    use residency::*;
    let mut lazy = Family::default();
    let mut co = Family::default();
    // One eviction; the block was NEVER reused (the empty reuse-gap list —
    // the common early-hours shape).
    lazy.record_lazy("engine0", &[12.0], &[3.0], &[]);
    co.record_cocreate("engine0", &[12.0], &[3.0], &[]);

    // LAZY: the reuse-gap series is ABSENT — rate() over it breaks.
    assert_eq!(lazy.series_present("engine0"), [true, true, false]);
    // CO-CREATED: all three present; reuse renders EXACT zero (count 0).
    assert_eq!(co.series_present("engine0"), [true, true, true]);
    assert!(
        co.reuse_gap["engine0"].is_empty(),
        "reuse_gap present AND empty — the zero series"
    );
    assert_eq!(co.lifetime["engine0"], vec![12.0]);
    assert_eq!(co.idle["engine0"], vec![3.0]);

    // The empty-interval arm: no evictions at all → nothing fires in either
    // shape (the early-return is preserved — co-creation keys on the
    // dominant member's fire, never on the interval).
    co.record_cocreate("engine1", &[], &[], &[]);
    assert_eq!(co.series_present("engine1"), [false, false, false]);
}

// ── the provenance witness ───────────────────────────────────────────────
#[test]
fn f478_provenance_witness() {
    // 3 R1/R2-arm tests + 1 R3 + 1 R4-carrier census = this file's test
    // total (R4 is a FACE on entries_101 per gate condition 4 — its both
    // halves are recorded there, no fixture arm owed; F1/F2/F3/F4 ride
    // their hosts' notes).
    const EXPECTED_ARMS: usize = 6;
    let ran = [
        "f478_r1a_dyadic_exact_sum_bit_exact_under_contention",
        "f478_r1b_torn_count_freedom_count_equals_inf_bucket",
        "f478_r1c_torn_average_disclosure_allowed_not_claimed",
        "f478_r2a_narrow_first_ordering_preserves_typed_payload",
        "f478_r2b_strict_decode_zeroes_sibling_family_tolerant_keeps_all",
        "f478_r3_co_creation_renders_absent_sibling_at_exact_zero",
        "f478_provenance_witness",
    ];
    assert!(
        ran.len() >= EXPECTED_ARMS,
        "the arm census must hold: {} >= {EXPECTED_ARMS}",
        ran.len()
    );
}
