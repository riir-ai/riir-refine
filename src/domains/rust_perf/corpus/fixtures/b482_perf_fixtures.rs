//! Batch 482 `rust_perf` fixture preflight — the `prometheus/client_rust`
//! metrics-client distill (Plan 461 / Research 495). Source:
//! `prometheus/client_rust` @
//! `d363408a0bb780765e9e9f32a75bba0c3e51500a` (dual Apache-2.0/MIT;
//! T0 shallow clone 2026-12-10, HEAD == pin verified). ORIGINAL MODELS
//! ONLY — every LAW re-authored here as a neutral std-only model, never
//! upstream code (the transcription law binds even though the upstream
//! IS Rust: the fixtures are original reproductions of the MECHANISMS,
//! zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b482_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
#![allow(dead_code)]
//!
//! Arms (the four-arm discipline per rule):
//! - `f482_r1a`  the last-writer-wins IDENTITY arm: the `HashMap` model and
//!   the slot-vector model agree on every observable — at most ONE live
//!   exemplar per bucket, the last observation's exemplar survives.
//! - `f482_r1b`  the bounded-store arm: the store can never exceed
//!   `buckets.len()` keys regardless of observation count (the map is
//!   bucket-count-bounded; the pre-sized slot vector is complete — no
//!   growth path exists to optimize).
//! - `f482_r1c`  the encode-walk arm: the slot vector serves the same
//!   (bucket-index, exemplar) pairs the map serves, already in bucket
//!   order (the map model needs a sort to match).
//! - `f482_r1d`  the tamper: a store keyed by something OTHER than the
//!   bucket index (the label set) grows without bound and changes the
//!   observable (multiple exemplars per bucket) — the bucket-keyed
//!   bound is the load-bearing property, and the label-set-keyed twin
//!   is the anti-regime the rule names.
//! - `f482_r1e`  the lock-scope arm: the split model's fast path — an
//!   observation with no exemplar payload NEVER takes the exemplar
//!   lock, while the incumbent shape takes the outer write lock on
//!   EVERY observation (the C1 dominant cost, pinned behaviorally by
//!   a lock-acquisition counter).

// ── f482_r1 models ──────────────────────────────────────────────────────
mod r1 {
    use std::collections::HashMap;

    #[derive(Clone, Debug, PartialEq)]
    pub struct Exemplar {
        pub label: String,
        pub value: f64,
    }

    /// THE INCUMBENT MODEL: one `HashMap` keyed by bucket index,
    /// last-writer-wins (insert replaces).
    #[derive(Debug, Default)]
    pub struct MapStore {
        exemplars: HashMap<usize, Exemplar>,
    }

    impl MapStore {
        pub fn new(_bucket_count: usize) -> Self {
            Self { exemplars: HashMap::new() }
        }

        pub fn set(&mut self, bucket: usize, ex: Exemplar) {
            self.exemplars.insert(bucket, ex);
        }

        /// Encode read: (bucket, exemplar) pairs, sorted by bucket.
        pub fn pairs(&self) -> Vec<(usize, Exemplar)> {
            let mut pairs: Vec<(usize, Exemplar)> =
                self.exemplars.iter().map(|(k, v)| (*k, v.clone())).collect();
            pairs.sort_by_key(|(k, _)| *k);
            pairs
        }

        pub fn live_entries(&self) -> usize {
            self.exemplars.len()
        }
    }

    /// THE FIXED MODEL: a pre-sized slot vector — same contract,
    /// zero hashing, the walk already in bucket order.
    #[derive(Debug)]
    pub struct SlotStore {
        slots: Vec<Option<Exemplar>>,
    }

    impl SlotStore {
        pub fn new(bucket_count: usize) -> Self {
            Self { slots: vec![None; bucket_count] }
        }

        pub fn set(&mut self, bucket: usize, ex: Exemplar) {
            if let Some(slot) = self.slots.get_mut(bucket) {
                *slot = Some(ex);
            }
        }

        pub fn pairs(&self) -> Vec<(usize, Exemplar)> {
            self.slots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.as_ref().map(|ex| (i, ex.clone())))
                .collect()
        }

        pub fn live_entries(&self) -> usize {
            self.slots.iter().filter(|s| s.is_some()).count()
        }
    }

    /// THE TAMPER MODEL: keyed by the LABEL SET (the unbounded key
    /// domain — the `CounterWithExemplars` twin's shape) instead of the
    /// bucket index: multiple exemplars per bucket survive, the store
    /// grows with observations.
    #[derive(Debug, Default)]
    pub struct LabelKeyedStore {
        exemplars: HashMap<String, (usize, Exemplar)>, // label -> (bucket, ex)
    }

    impl LabelKeyedStore {
        pub fn new() -> Self {
            Self { exemplars: HashMap::new() }
        }

        pub fn set(&mut self, label: &str, bucket: usize, ex: Exemplar) {
            self.exemplars.insert(label.to_owned(), (bucket, ex));
        }

        pub fn live_entries(&self) -> usize {
            self.exemplars.len()
        }

        /// Exemplars visible per bucket: MORE than one can survive.
        pub fn exemplars_for_bucket(&self, bucket: usize) -> usize {
            self.exemplars.values().filter(|(b, _)| *b == bucket).count()
        }
    }

    /// THE LOCK MODELS for `f482_r1e`: a counting lock — every acquire
    /// is recorded, so the fixture can pin HOW MANY locks each shape
    /// takes per observation.
    #[derive(Default)]
    pub struct CountingLock {
        acquisitions: std::cell::Cell<u64>,
    }

    impl CountingLock {
        pub fn acquire(&self) {
            self.acquisitions.set(self.acquisitions.get() + 1);
        }
        pub fn acquisitions(&self) -> u64 {
            self.acquisitions.get()
        }
    }

    /// THE INCUMBENT LOCK SHAPE: the outer write lock taken on EVERY
    /// observation, payload or not (the C1 dominant cost).
    pub struct IncumbentShape {
        pub outer_lock: CountingLock,
        pub exemplar_lock: CountingLock, // nested — taken under the outer
    }

    impl IncumbentShape {
        pub fn new() -> Self {
            Self { outer_lock: CountingLock::default(), exemplar_lock: CountingLock::default() }
        }

        pub fn observe(&self, _bucket: usize, exemplar: Option<&Exemplar>) {
            // The write guard is taken FIRST, unconditionally.
            self.outer_lock.acquire();
            // The exemplar insert happens under it when a payload came.
            if exemplar.is_some() {
                self.exemplar_lock.acquire();
            }
        }
    }

    impl Default for IncumbentShape {
        fn default() -> Self {
            Self::new()
        }
    }

    /// THE SPLIT SHAPE: the counters' lock for the hot path; the
    /// exemplar cell touched ONLY when a payload arrived.
    pub struct SplitShape {
        pub counts_lock: CountingLock,
        pub exemplar_lock: CountingLock,
    }

    impl SplitShape {
        pub fn new() -> Self {
            Self { counts_lock: CountingLock::default(), exemplar_lock: CountingLock::default() }
        }

        pub fn observe(&self, _bucket: usize, exemplar: Option<&Exemplar>) {
            self.counts_lock.acquire();
            // The FAST PATH: no payload ⇒ the exemplar cell is never
            // taken.
            if exemplar.is_some() {
                self.exemplar_lock.acquire();
            }
        }
    }

    impl Default for SplitShape {
        fn default() -> Self {
            Self::new()
        }
    }
}

// ── f482_r1a — the last-writer-wins identity arm ────────────────────────
#[test]
fn f482_r1a_last_writer_wins_identity() {
    use r1::{Exemplar, MapStore, SlotStore};

    let bucket_count = 4;
    let observations: Vec<(usize, Exemplar)> = vec![
        (1, Exemplar { label: "a".into(), value: 1.0 }),
        (2, Exemplar { label: "b".into(), value: 2.0 }),
        (1, Exemplar { label: "a2".into(), value: 1.5 }), // replaces bucket 1
        (3, Exemplar { label: "c".into(), value: 3.0 }),
        (2, Exemplar { label: "b2".into(), value: 2.5 }), // replaces bucket 2
    ];

    let mut map = MapStore::new(bucket_count);
    let mut slots = SlotStore::new(bucket_count);
    for (bucket, ex) in &observations {
        map.set(*bucket, ex.clone());
        slots.set(*bucket, ex.clone());
    }

    // Every observable agrees: the surviving pairs are the LAST write
    // per bucket, in bucket order.
    let map_pairs = map.pairs();
    let slot_pairs = slots.pairs();
    assert_eq!(map_pairs, slot_pairs, "identity: the two stores agree");
    assert_eq!(
        map_pairs,
        vec![
            (1, Exemplar { label: "a2".into(), value: 1.5 }),
            (2, Exemplar { label: "b2".into(), value: 2.5 }),
            (3, Exemplar { label: "c".into(), value: 3.0 }),
        ]
    );
    assert_eq!(map.live_entries(), 3);
    assert_eq!(slots.live_entries(), 3);
}

// ── f482_r1b — the bounded-store arm ────────────────────────────────────
#[test]
fn f482_r1b_store_never_exceeds_bucket_count() {
    use r1::{Exemplar, MapStore, SlotStore};

    let bucket_count = 8;
    let mut map = MapStore::new(bucket_count);
    let mut slots = SlotStore::new(bucket_count);

    // FAR more observations than buckets — every one carries a payload.
    for i in 0..10_000u64 {
        let bucket = (i as usize) % bucket_count;
        let ex = Exemplar { label: format!("obs{i}"), value: i as f64 };
        map.set(bucket, ex.clone());
        slots.set(bucket, ex);
    }

    // The bound IS the law: neither store ever exceeds bucket_count
    // live entries — the pre-sized slot vector is COMPLETE (no growth
    // path exists to optimize), and the map's bound is what makes the
    // swap contract-preserving.
    assert_eq!(map.live_entries(), bucket_count);
    assert_eq!(slots.live_entries(), bucket_count);
    assert_eq!(map.pairs(), slots.pairs());
}

// ── f482_r1c — the encode-walk order arm ────────────────────────────────
#[test]
fn f482_r1c_encode_walk_already_in_bucket_order() {
    use r1::{Exemplar, MapStore, SlotStore};

    let mut map = MapStore::new(16);
    let mut slots = SlotStore::new(16);
    // Insert OUT of bucket order — the encode side must see bucket order.
    let seeds = [(7u64, 7.0), (2, 2.0), (11, 11.0), (0, 0.5), (5, 5.0)];
    for (bucket, v) in &seeds {
        let ex = Exemplar { label: format!("b{bucket}"), value: *v };
        map.set(*bucket as usize, ex.clone());
        slots.set(*bucket as usize, ex);
    }

    let slot_pairs = slots.pairs();
    let map_pairs = map.pairs();
    assert_eq!(slot_pairs, map_pairs, "the walk agrees with the map");
    // The slot vector's pairs come out in bucket order BY CONSTRUCTION
    // (the linear walk) — pinned: keys strictly ascending.
    let keys: Vec<usize> = slot_pairs.iter().map(|(k, _)| *k).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted, "the slot walk is already bucket-ordered");
    assert_eq!(
        keys,
        vec![0, 2, 5, 7, 11],
        "no sort needed on the encode path"
    );
}

// ── f482_r1d — the tamper: the unbounded key domain ─────────────────────
#[test]
fn f482_r1d_label_keyed_store_breaks_the_bound() {
    use r1::{Exemplar, LabelKeyedStore};

    let mut store = LabelKeyedStore::new();

    // 100 distinct label sets, ALL landing in the SAME bucket: the
    // bucket-keyed stores hold exactly ONE (last wins); the label-keyed
    // twin holds ALL 100 — the store grows with observations and the
    // observable CHANGES (multiple exemplars per bucket at encode).
    for i in 0..100u64 {
        let ex = Exemplar { label: format!("user{i}"), value: i as f64 };
        store.set(&format!("user{i}"), 3, ex);
    }

    assert_eq!(
        store.live_entries(),
        100,
        "the tamper: the label-keyed store grows without bound"
    );
    assert_eq!(
        store.exemplars_for_bucket(3),
        100,
        "the tamper: multiple exemplars per bucket survive — the observable \
         the bucket-keyed bound exists to pin has changed"
    );
}

// ── f482_r1e — the lock-scope arm (the C1 dominant cost) ────────────────
#[test]
fn f482_r1e_lock_split_fast_path() {
    use r1::{Exemplar, IncumbentShape, SplitShape};

    let payload = Exemplar { label: "x".into(), value: 1.0 };
    let incumbent = IncumbentShape::new();
    let split = SplitShape::new();

    // 100 no-payload observations + 10 with a payload.
    for i in 0..110u64 {
        let ex = if i % 11 == 0 { Some(payload.clone()) } else { None };
        incumbent.observe(1, ex.as_ref());
        split.observe(1, ex.as_ref());
    }

    // THE INCUMBENT: the outer write lock taken on EVERY observation —
    // 110 acquisitions — and the nested exemplar lock under it for the
    // 10 payload observations.
    assert_eq!(incumbent.outer_lock.acquisitions(), 110);
    assert_eq!(incumbent.exemplar_lock.acquisitions(), 10);

    // THE SPLIT: the counts lock on every observation (the hot path's
    // own cell), the exemplar lock ONLY for the 10 payloads — 100
    // observations never touched it (the C1 fast path, pinned).
    assert_eq!(split.counts_lock.acquisitions(), 110);
    assert_eq!(split.exemplar_lock.acquisitions(), 10);
    assert!(
        split.exemplar_lock.acquisitions() < split.counts_lock.acquisitions(),
        "the split's fast path: the exemplar lock is taken strictly less \
         often than the hot-path lock"
    );
}
