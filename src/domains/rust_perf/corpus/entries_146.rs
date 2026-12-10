//! Batch 482 — the `prometheus/client_rust` metrics-client distill (Plan 461;
//! Research 495). ONE rule, `entries_146`, decision-content
//! `NotBenchable-by-model` (the deciding axis is the already-locked hot
//! path — contention, the Batch-136 annotation class, never a demotion),
//! from ONE source:
//!
//! `prometheus/client_rust` @ `d363408a0bb780765e9e9f32a75bba0c3e51500a`
//! (dual Apache-2.0/MIT, v0.26.0, the canonical Rust Prometheus client;
//! T0 shallow clone 2026-12-10, HEAD == pin verified — the tip unmoved
//! since the verdict inspection; every quote byte-verified at the pin).
//! The verdict gate (session `8a075fb0-a02b-4206-ad46-caf3e7dae354`,
//! round-1 AGREE, 3 conditions folded): C1 the DOMINANT cost is the
//! outer write lock taken on EVERY observation — the lock split is the
//! bigger fix, the map→Vec swap the secondary half never oversold, and
//! the map is bucket-count-bounded (no sec angle); C2 landed on the sec
//! half (the caller-supplied-bounds scope); C3 the face-owner greps
//! re-run at T1 (all five owners confirmed live: `entries_144`-R1,
//! `entries_02` bufwriter-batched, `entries_85` hex-encode-lut,
//! `entries_01` bsearch-sorted-slice + precompute-table). The other
//! half of this batch is the sec rule
//! `histogram-bucket-bounds-monotonic-unvalidated` (sec corpus,
//! `InputValidation`). The classic-path scan-conversion candidate was
//! killed two-sided at the verdict (the `entries_144`-R1 disclosure
//! "the linear walk is ≤22 bounds — never a rule" + the `entries_01`
//! `bsearch-sorted-slice` ≥100 regime). 5 count-neutral faces on their
//! owners. Fixture: `b482_perf_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: the exemplar store is a bounded slot vector beside a split
//    lock, never a HashMap insert per observation (concurrency) ────────
//
// Fixture F1 exercises: (a) the last-writer-wins identity arm — the
// HashMap model and the slot-vector model agree on every observable
// (≤1 live exemplar per bucket, the last observation's exemplar
// survives); (b) the bounded-store arm — the store can never exceed
// buckets.len() keys regardless of observation count (the pre-sized
// slot vector is complete — no growth path exists to optimize);
// (c) the encode-walk arm — the slot vector serves the same
// (bucket-index, exemplar) pairs the map serves, in bucket order;
// (d) the tamper — a store keyed by something OTHER than the bucket
// index (the label set) grows without bound and changes the observable
// (multiple exemplars per bucket) — the bucket-keyed bound is the
// load-bearing property; (e) the lock-scope arm — the split model's
// fast path: an observation with no exemplar payload skips the
// exemplar-store lock entirely while the buggy model takes the outer
// write lock on EVERY observation (the C1 dominant cost, pinned
// behaviorally).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b482_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "exemplar-slot-vector-over-hashmap".to_string(),
            name: "an exemplar store keyed by a FIXED bucket index (at most one live exemplar per bucket, last-writer-wins) is a pre-sized slot vector beside a SPLIT lock — never a HashMap insert per observation under a write lock taken on every observation".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE INCUMBENT SHAPE (prometheus_client's HistogramWithExemplars,
// transcribed as a neutral model — the transcription law: original
// reproduction of the MECHANISM, zero source pasted): one outer
// RwLock guards BOTH the exemplar map AND the histogram, the write
// guard is taken on EVERY observation (even when the caller passes
// no exemplar payload), and the exemplar store is a HashMap keyed
// by bucket index — where the encode side reads at most ONE exemplar
// per bucket (insert replaces, last-writer-wins).
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Debug, PartialEq)]
pub struct Exemplar {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Default)]
struct Inner {
    exemplars: HashMap<usize, Exemplar>,
    histogram_counts: Vec<u64>, // the buckets (simplified)
}

#[derive(Debug, Default)]
pub struct HistogramWithExemplars {
    inner: Arc<RwLock<Inner>>,
    bucket_count: usize,
}

impl HistogramWithExemplars {
    pub fn new(bucket_count: usize) -> Self {
        Self {
            inner: Arc::new(RwLock::new(Inner {
                exemplars: HashMap::new(),
                histogram_counts: vec![0; bucket_count],
            })),
            bucket_count,
        }
    }

    /// THE DEFECTS, both per observation: the WRITE lock is taken
    /// unconditionally (even for `exemplar: None` — the TODO upstream
    /// admits the double-lock shape), and the map insert hashes +
    /// probes to replace at most ONE entry per bucket.
    pub fn observe(&self, bucket: usize, exemplar: Option<Exemplar>) {
        let mut inner = self.inner.write().unwrap();
        if let Some(c) = inner.histogram_counts.get_mut(bucket) {
            *c += 1;
        }
        if let (Some(_c), Some(ex)) = (inner.histogram_counts.get(bucket), exemplar) {
            inner.exemplars.insert(bucket, ex); // last-writer-wins
        }
    }

    pub fn counts(&self) -> Vec<u64> {
        self.inner.read().unwrap().histogram_counts.clone()
    }

    /// Encode: walk the exemplars the map holds (≤1 per bucket).
    pub fn exemplars_for_encode(&self) -> Vec<(usize, &Exemplar)> {
        let inner = self.inner.read().unwrap();
        let mut pairs: Vec<(usize, &Exemplar)> =
            inner.exemplars.iter().map(|(k, v)| (*k, v)).collect();
        pairs.sort_by_key(|(k, _)| *k);
        pairs
    }

    pub fn bucket_count(&self) -> usize {
        self.bucket_count
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED, two halves (the verdict's C1 ordering — the LOCK SPLIT is
// the bigger fix, the SLOT VECTOR the secondary half; both recorded):
//
// 1. THE SPLIT: the histogram counters keep their own lock; the
//    exemplar store moves to its OWN cell. An observation with NO
//    exemplar payload never touches the exemplar lock at all — the
//    incumbent took a WRITE lock on every observation regardless.
// 2. THE STORE: the exemplar map is keyed by a FIXED bucket index
//    with at most one live entry per bucket (insert replaces) — a
//    pre-sized Vec<Option<Exemplar>> of exactly bucket_count slots
//    serves the identical contract with zero hashing, zero probing,
//    zero table metadata: observe is an index write, encode is a
//    linear walk already in bucket order.
use std::sync::{Arc, Mutex, RwLock};

#[derive(Clone, Debug, PartialEq)]
pub struct Exemplar {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Default)]
pub struct ExemplarSlots {
    slots: Vec<Option<Exemplar>>, // pre-sized to bucket_count
}

impl ExemplarSlots {
    fn new(bucket_count: usize) -> Self {
        Self { slots: vec![None; bucket_count] }
    }

    /// Last-writer-wins, the map's exact contract.
    fn set(&mut self, bucket: usize, ex: Exemplar) {
        if let Some(slot) = self.slots.get_mut(bucket) {
            *slot = Some(ex);
        }
    }

    fn iter(&self) -> impl Iterator<Item = (usize, &Exemplar)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|ex| (i, ex)))
    }
}

#[derive(Debug)]
pub struct HistogramWithExemplars {
    /// The exemplar store's OWN cell — the histogram's hot path never
    /// waits on it, and a no-payload observation never takes it.
    exemplars: Mutex<ExemplarSlots>,
    /// The counters keep their own lock (upstream: the histogram's own
    /// Mutex — the entries_144-R1 surface, cited not re-owned).
    counts: RwLock<Vec<u64>>,
    bucket_count: usize,
}

impl HistogramWithExemplars {
    pub fn new(bucket_count: usize) -> Self {
        Self {
            exemplars: Mutex::new(ExemplarSlots::new(bucket_count)),
            counts: RwLock::new(vec![0; bucket_count]),
            bucket_count,
        }
    }

    pub fn observe(&self, bucket: usize, exemplar: Option<Exemplar>) {
        if let Some(c) = self.counts.write().unwrap().get_mut(bucket) {
            *c += 1;
        }
        // The FAST PATH: no payload ⇒ the exemplar lock is never taken.
        if let Some(ex) = exemplar {
            self.exemplars.lock().unwrap().set(bucket, ex);
        }
    }

    pub fn counts(&self) -> Vec<u64> {
        self.counts.read().unwrap().clone()
    }

    /// Encode: the slots walk IS bucket order — no sort.
    pub fn exemplars_for_encode(&self) -> Vec<(usize, Exemplar)> {
        self.exemplars
            .lock()
            .unwrap()
            .iter()
            .map(|(i, ex)| (i, ex.clone()))
            .collect()
    }

    pub fn bucket_count(&self) -> usize {
        self.bucket_count
    }
}
"#.to_string(),
            context_notes: Some("DECISION-CONTENT NotBenchable-by-model (bench_spec None asserted at landing) — the deciding axis is the ALREADY-LOCKED hot path: the outer write lock dominates either store shape, so the honest validator would price its own harness lock, not the source's (the Batch-136 annotation class, the dial9 discipline — never a demotion; the alloc/op axis is real but secondary: hash table metadata + probe vs a flat index write, 0→0 allocs at cap both shapes). SOURCE: prometheus/client_rust @ d363408a0bb780765e9e9f32a75bba0c3e51500a (dual Apache-2.0/MIT, v0.26.0, the canonical Rust Prometheus client; T0 shallow clone 2026-12-10, HEAD == pin VERIFIED — the tip unmoved since the verdict inspection; every quote byte-verified at the pin). THE SHAPE, verbatim at the pin (src/metrics/exemplar.rs:218-274): `pub struct HistogramWithExemplars<S> { inner: Arc<RwLock<HistogramWithExemplarsInner<S>>> }` — and the upstream's OWN admission at :219, verbatim: 'TODO: Not ideal, as Histogram has a Mutex as well.' (the nested double lock: the outer std RwLock write guard taken on EVERY `observe`, then through to the histogram's inner parking_lot Mutex — `observe` at :255-271 takes `self.inner.write()` FIRST, calls `inner.histogram.observe_and_bucket(v)` under it, then `inner.exemplars.insert(bucket, Exemplar { label_set, value, timestamp })` — a `HashMap<usize, Exemplar<S, f64>>` keyed by bucket index). THE BOUND IS THE LAW (verdict C1, in-rule): the encode side reads at most ONE exemplar per bucket — `insert` REPLACES (last-writer-wins), so the map can never hold more keys than `buckets.len()`; the pre-sized `Vec<Option<Exemplar>>` of exactly bucket_count slots serves the identical contract (index write on observe, linear walk already in bucket order on encode — the map model needs a sort or a BTreeMap to match). ⚠ THE DOMINANT COST IS THE LOCK, NOT THE HASH (verdict C1, folded in-rule): the outer write lock is taken on EVERY observation even when `label_set` is `None` and nothing is stored — the rule text records the LOCK SPLIT as the bigger fix (the exemplar store's own cell: a no-payload observation never touches it; the histogram's own Mutex stays the only writer-wait point) and the map→Vec swap as the SECONDARY half, never oversold as the win. THE MAP IS BUCKET-COUNT-BOUNDED (verdict C1, in-rule): no unbounded-growth/sec angle exists — the bound kills that class by construction. REGIME: exemplar-carrying histograms under high observation rates (OTLP/OpenMetrics exemplars on request paths); any store keyed by a FIXED small index where at most one value per index survives to read time (slot-replay rings, per-shard last-status cells). ANTI-REGIMES: stores keyed by an UNBOUNDED key domain (the label-set-keyed `CounterWithExemplars` twin at exemplar.rs:143-216 — its exemplars map keys on the label set, genuinely unbounded, take the map); stores where MORE than one value per key survives (a real multi-entry map); cold exemplar paths (the lock never contended — take the simple shape, the entries_144-R1 anti-regime). ⛔ ADJUDICATIONS (live greps 2026-12-10 at landing HEAD, 3+ vocabularies, rust_perf + sec): `exemplar` → entries_gpu_131's unrelated fusion-exemplar sense only (zero OpenMetrics-exemplar owner); `slot vector|per-observe map` → entries_12's beam-search lexicographic sense (zero store-shape owner); `histogram-observe-atomic-cells-cas-sum` (entries_144-R1) = the ADJACENT surface in the SAME source — THAT rule owns the histogram's Mutex→atomic-cells rewrite (the counters half); THIS owns the exemplar STORE shape + the OUTER lock placement beside it — compose cite never merge (fixing the counters per R1 leaves THIS rule's outer-lock + store shape fully live); `papaya-lockfree` (entries_01) = the lock-free substrate preference (cited — the exemplar store is a fixed-slot array, below papaya's regime); `entries_02 bounded-channel` = the backpressure axis (unrelated). T0b PINNING TESTS (read before authoring): exemplar.rs:218-236 (the struct + the TODO), :255-271 (observe: write() first, insert second, the `(bucket, label_set)` conjunct), :273-286 (inner()/encode_metric — the read half), the counter twin `CounterWithExemplars` :143-216 (label-set-keyed, the unbounded anti-regime named in-rule). UPSTREAM: present-as-TODO at the pin (their own admission quotes the double lock; the store shape itself is unmentioned — BOTH halves open; decision content, never a PR lead from this lane — the outbound-PR eligibility is recorded on the SEC sibling rule's surface only). Detector: none at landing (the fix needs the bound proof — that the map's key domain is a fixed bucket index bounded by construction, a cross-file fact a parse-only pass cannot bind; vocabulary-gated, deferred). Fixture: b482_perf_fixtures.rs f482_r1a-r1e (the last-writer-wins identity arm, the bounded-store arm, the encode-walk order arm, the unbounded-key tamper, the lock-scope fast-path arm). Plan 461 / Research 495 (verdict gate session 8a075fb0 round-1 AGREE, C1/C3 folded). Batch 482.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
