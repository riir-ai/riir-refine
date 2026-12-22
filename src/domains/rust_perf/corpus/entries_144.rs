//! Batch 478 — the vllm Rust metrics write-path transcription (Plan 457 /
//! Research 491; the metrics/observability family's WRITE-PATH source — the
//! family's first three members `entries_133`/`entries_100`/`entries_80` own
//! the merge/population/window axes of vllm's PYTHON metrics surface; THIS
//! adds the per-observation cost axis no member carries, from the Rust
//! frontend's own metrics crate). THREE rules + one face-candidate, all from
//! ONE source:
//!
//! vllm-project/vllm @ `2ef14f90f01ff9db39141c957f6935e6480ea898` (main tip
//! at inspection 2026-12-09, Apache-2.0; blobless sparse clone `.raw/vllm`,
//! `rust/` subtree only). Scope: `rust/src/metrics/**` — ~5.2k LOC / 21
//! files, ALL read (the residue disclosed at the verdict: `offloading.rs`
//! L136-443 the static DEFINITIONS table + L655-859 tests — mechanism-light,
//! both READ at the batch T0; nothing new emerged). T0 (this lane,
//! 2026-12-09): fresh re-clone, tip == the verdict pin EXACT (EMPTY two-pin
//! diff on `rust/src/metrics` — upstream unmoved since the morning verdict).
//! Provenance chain: the crate is vllm's own port of its Python metrics —
//! every stats type carries an `Original Python definition:` comment (the
//! `bc2c0c86` pins); the Python KV-offload metrics were already mined
//! (entries_128-135, Batches 461-466) — disjoint tree, same repo, the
//! two-pin discipline applies.
//!
//! R1 `histogram-observe-atomic-cells-cas-sum` (concurrency — THE LEAD,
//! BENCHABLE per the pre-registered cell, gate condition C2 carried): the
//! source's own motivation, verbatim (`histogram.rs:12-17`):
//! "`prometheus_client::metrics::histogram::Histogram` takes an exclusive
//! lock for every observation, which serializes all Tokio workers on hot
//! histograms such as inter-token latency. This histogram updates atomic
//! cells instead, so observers never block each other or a concurrent
//! scrape." Mechanism: one `AtomicU64` per bucket (`fetch_add(1, Relaxed)`),
//! the f64 sum stored AS BITS in a single `AtomicU64` updated by
//! `fetch_update` CAS (floats cannot `fetch_add`), a linear `position()`
//! walk over ≤22 ascending bounds with `unwrap_or(len-1)` as the non-finite
//! arm (the +Inf bucket receives `inf`/`NaN` — the Go-client convention,
//! pinned by their own test `non_finite_observations_count_in_inf_bucket`).
//! THE CONSISTENCY LAW (the rule's second half), verbatim
//! (`histogram.rs:19-20`): "A scrape may see an observation's bucket count
//! before its sum. `_count` is derived from the bucket counts, so it always
//! equals the `+Inf` bucket." — deriving `_count` as the fold of the bucket
//! cells makes count ≡ +Inf bucket under ANY interleaving. ⚠ GATE CONDITION
//! C1 (in-rule, the LIMIT): this guarantees count ↔ +Inf bucket ONLY — it
//! does NOT make `_sum` consistent with `_count`. Under Relaxed ordering a
//! scrape can observe the bucket increment before the sum CAS lands, so
//! `sum/count` (average latency) can briefly read LOW. The rule claims
//! torn-count-freedom, never torn-average-freedom. ⚠ GATE CONDITION C2
//! (the cell): the GOAT cell MUST carry a ≥16-thread high-contention arm —
//! at high thread counts every observe CAS-loops on the single sum cell, so
//! the sum cell becomes the NEW contention point; if CAS retries erase the
//! win there, R1 lands TWO-REGIME (win at moderate counts; sharded or
//! per-thread sums beyond that) rather than an unconditional replacement.
//! GATE CONDITION C3: the cell queues on bmo via `agent-mail rig run
//! --exclusive`, `bench_preflight` PROVENANCE recorded — a busy rig is NOT the
//! fold; only validator-hostility fires the Batch-136 annotation class.
//! Adjudications (dedup, 3+ vocabularies, re-run at landing HEAD):
//! `entries_01 mutex-to-atomic` owns the SINGLE-CELL degenerate
//! (`Mutex<u32>` → `AtomicU32` `fetch_add`) — R1 is authored as its EXTENSION with
//! the in-rule cite (multi-cell aggregate + float-sum CAS + scrape
//! consistency), never a second owner; `entries_133`
//! gauge-multiprocess-mostrecent-not-sum (the MERGE-operator axis),
//! `entries_100` sampled-gauge-extremum-between-sparse-exports (the export-
//! WINDOW axis), `entries_80` latency-histogram-split-on-structural-
//! populations (the POPULATION axis) — the same vllm Python surface's other
//! members, cited never re-owned; `papaya-lockfree` cited as the substrate
//! preference. UPSTREAM: PRESENT (their own landed decision) — transcribe
//! never a PR.
//!
//! R2 `untagged-variant-order-narrow-first-tolerant-sibling-preservation`
//! (io — decision content): `KvConnectorStats` is a `#[serde(untagged)]`
//! enum carrying one typed payload per connector plus catch-all variants.
//! The ordering law, verbatim (`kv_connector/mod.rs:72-73`): "Variants are
//! tried in order. `Multi` accepts any map, so every connector payload with
//! its own variant must come before it." The blast radius, verbatim
//! (`mod.rs:75-78`): "The typed payloads ignore unknown fields: Python adds
//! counters to them over time, and a strict decode would drop every metric
//! of that connector, and of its `MultiConnector` siblings, until Rust
//! caught up." — tolerant decode is not laxness; through the untagged enum
//! it is what keeps a newer Python payload from silently zeroing EVERY
//! connector's dashboard (their own test `kv_connector_stats_ignore_unknown_
//! fields` names a `num_future_counter` field landing in each payload and
//! asserts the typed variants still match). Adjacent, cited never merged:
//! `entries_88`'s STAGED bool-impostor Rust face (untagged-serde COERCION
//! typing — a different axis, dedup-at-mining binds); sec B374
//! callable-naming-wire-fields-refused-not-dropped (the security
//! refuse-vs-benign-pass axis). UPSTREAM: PRESENT — decision content.
//!
//! R3 `family-series-co-created-at-first-sample` (io — decision content):
//! verbatim (`hisparse.rs:145-147`): "One lifetime sample per eviction.
//! Create the three residency series together, so reuse gaps show up (at
//! zero) even when no evicted block was reused." — followed by the
//! early-return when the lifetime list is empty. The law: when one series of
//! a semantic family fires, co-create its siblings so absence renders as
//! ZERO, never as a missing series — `rate()` over an absent series breaks
//! dashboards (broken graphs), while rate over zero is defined. Their
//! companion test asserts the reuse-gap series renders `_count 0` after an
//! eviction with no reuse gaps. Zero owner (T1 re-greps:
//! `series together|co-created|siblings.*zero` — the only "siblings" hits
//! are `entries_63`'s cancellation-semantics rule, a different axis).
//! UPSTREAM: PRESENT — decision content.
//!
//! R4 `label-set-deterministic-sorted-join` (FACE at the verdict per gate
//! condition, on the exporter/determinism family — `entries_101`
//! hasher-choice adjacent): `LoraAdapterNames(pub BTreeSet<String>)` with an
//! `EncodeLabelValue` impl that comma-joins the SORTED set
//! (`engine_state.rs:31-35`) — an unordered set folded into a label value
//! would mint N! distinct series for one logical state (cardinality
//! explosion). The promotion clause (gate condition 4): R4 earns RULE
//! status only if the authored text carries BOTH halves — the sorted join
//! AND the exporter's stale-series removal duty (`LoraInfoExporter::update`,
//! `engine_state.rs:164-168` — the previous series is `remove`d when the set
//! changes, the empty state removes it entirely). THIS LANDING: R4 stays a
//! FACE on hasher-choice-by-key-provenance (`entries_101`) — count-neutral,
//! both halves recorded in the face text; promotion re-opens if a second
//! instance surfaces with an armed failure.
//!
//! FACES (count-neutral, on their OWNERS in their own files): F1 the
//! observe-side sampled-event admission face on `entries_100`
//! (`kv_cache_residency.rs` — the ring buffer + `--kv-cache-metrics-sample`
//! record-side admission; `entries_100` owns the export-window extremum axis,
//! this is its other half) · F2 the silent-drop-at-wire-boundary face on the
//! sec B422 probe-unknown-tri-state family — recorded in the sec corpus
//! notes if the sec lane takes it, else carried here (offloading.rs:553-556
//! — "A family Rust does not define, a label count other than its
//! definition's, or a sample of the wrong shape is dropped; Python asserts
//! on all three" — telemetry tolerance documented-by-design) · F3 the
//! clock-fallback-renders-1970 face, carried in R2's notes
//! (engine_state.rs:179-184 — `now_unix_secs().unwrap_or(0.0)` renders a
//! failed clock read as the epoch: a measurement-honesty note, tiny) · F4
//! the set-once-config-late-call face on R1's notes (buckets.rs:106-113 —
//! `let _ = self.custom.set(custom)` silently ignores a second config call;
//! "Must be called before the first histogram of those families is created;
//! only the first call takes effect" — the startup-ordering family).
//!
//! THE GATE (verdict session `04b7dde9-422c-4088-b786-dc493011eecd`, round
//! 1 AGREE — 3 binding conditions C1/C2/C3 + 2 adopted non-binding
//! [R4-as-face; the coverage figure counts landed rules only, 3 → ~5-6]).
//!
//! NOTHING INVENTED — every quote read at the clone at the pin
//! `2ef14f90f01ff9db39141c957f6935e6480ea898` by this lane (T0 duty,
//! 2026-12-09, both clone passes); the dedup re-run at landing HEAD.
//! Plan 457 / Research 491. Batch 478.
//! Session: zed-continuation@m3, epoch 1796880000.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b478_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the lock-free histogram (THE LEAD; the entries_01
        // mutex-to-atomic EXTENSION). ────────────────────────────────────
        PerfRule {
            rule_id: "histogram-observe-atomic-cells-cas-sum".to_string(),
            name: "a hot multi-field metric aggregate (N bucket cells + a float sum) guarded by ONE Mutex pays a lock/unlock per observation, serializing every worker thread that touches the metric — per-bucket AtomicU64 cells + the f64 sum stored AS BITS in one AtomicU64 updated by fetch_update CAS (floats cannot fetch_add) removes the lock entirely; AND derive the histogram's _count as the FOLD OF THE BUCKET CELLS, never a separate counter — a scrape that observes a bucket increment before the sum CAS lands can then never publish count ≠ the +Inf bucket (⚠ the law's LIMIT, gate condition C1: this guarantees count ↔ +Inf bucket ONLY — `_sum` vs `_count` is NOT consistent under Relaxed ordering, so sum/count average latency can briefly read LOW; claim torn-count-freedom, never torn-average-freedom)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE INCUMBENT SHAPE (prometheus_client's Histogram, transcribed as a
// neutral std-only model — the baseline vllm REPLACED): one Mutex guards
// every bucket cell AND the running sum. Every observe() on a hot metric
// (inter-token latency at tens of thousands of observations per second)
// takes the lock; every concurrent observer queues behind it.
use std::sync::Mutex;

pub struct LockedHistogram {
    buckets: Vec<f64>,
    counts: Mutex<Vec<u64>>,
    sum: Mutex<f64>,
}

impl LockedHistogram {
    pub fn new(buckets: &[f64]) -> Self {
        Self {
            buckets: buckets.to_vec(),
            counts: Mutex::new(vec![0; buckets.len() + 1]),
            sum: Mutex::new(0.0),
        }
    }

    #[inline(never)]
    pub fn observe(&self, value: f64) {
        // One exclusive lock per observation — every tokio worker that
        // observes this metric serializes behind it.
        let mut counts = self.counts.lock().unwrap();
        let idx = self.buckets.iter().position(|b| value <= *b).unwrap_or(self.buckets.len());
        counts[idx] += 1;
        *self.sum.lock().unwrap() += value;
    }

    pub fn count(&self) -> u64 {
        self.counts.lock().unwrap().iter().sum()
    }
}".to_string(),
            fixed_code: r"// THE FIX (vllm's histogram.rs, transcribed as a neutral std-only model):
// per-bucket atomic cells; the f64 sum lives as BITS in one AtomicU64
// updated by CAS; _count is DERIVED from the bucket cells at scrape time so
// count ≡ +Inf bucket under any interleaving (the torn-average caveat
// rides the rule text — sum may lag a bucket increment).
use std::sync::atomic::{AtomicU64, Ordering};

pub struct AtomicHistogram {
    buckets: Box<[f64]>,
    // Non-cumulative count of each bucket; the LAST cell is the +Inf bucket.
    bucket_counts: Box<[AtomicU64]>,
    // Bits of the f64 sum of all observations.
    sum_bits: AtomicU64,
}

impl AtomicHistogram {
    pub fn new(buckets: &[f64]) -> Self {
        let mut bounds: Vec<f64> = buckets.to_vec();
        bounds.push(f64::MAX); // encoded as +Inf
        Self {
            bucket_counts: bounds.iter().map(|_| AtomicU64::new(0)).collect(),
            buckets: bounds.into_boxed_slice(),
            sum_bits: AtomicU64::new(0.0_f64.to_bits()),
        }
    }

    #[inline(never)]
    pub fn observe(&self, value: f64) {
        // No lock: the bucket walk is read-only over immutable bounds.
        let idx = self.buckets.iter().position(|b| value <= *b).unwrap_or(self.buckets.len() - 1);
        self.bucket_counts[idx].fetch_add(1, Ordering::Relaxed);
        // CAS the float sum: fetch_add cannot serve f64. Retry on a lost
        // race — the loop is the float-sum price of lock-freedom.
        let _ = self.sum_bits.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |bits| {
            Some((f64::from_bits(bits) + value).to_bits())
        });
    }

    /// count derived FROM the bucket cells: always equals the +Inf bucket,
    /// even in a scrape that races an in-flight observation.
    pub fn count(&self) -> u64 {
        self.bucket_counts.iter().map(|c| c.load(Ordering::Relaxed)).sum()
    }

    /// Exact-sum arm (the fixture's trick, vllm's own): dyadic values keep
    /// the f64 sum exact in ANY addition order, so the CAS races cannot
    /// change the total — counts AND sum stay bit-exact under contention.
    pub fn sum(&self) -> f64 {
        f64::from_bits(self.sum_bits.load(Ordering::Relaxed))
    }
}".to_string(),
            context_notes: Some("THE LEAD — authored as the EXTENSION of `entries_01 mutex-to-atomic` (the SINGLE-CELL degenerate: one counter, one fetch_add; THIS is the multi-cell aggregate + the float-sum the single-cell rule cannot serve [floats cannot fetch_add — the CAS-as-bits loop is the addition] + the scrape-consistency half). GOAT cell PRE-REGISTERED (gate session 04b7dde9, conditions C1-C3 binding): the align-64 convention — sizes = THREAD counts 1/2/4/8/16, Mutex baseline vs atomic cells, expected closed-form totals per arm (the counts G1 trivially; the sum via DYADIC observation values [vllm's own test trick, histogram.rs:131-132: 0.0625/0.5/4.0/64.0 — 'Dyadic values keep the sum exact in any addition order'] so the CAS races cannot change the total and the sum arm asserts bit-equality under contention); bars: win-or-tie vs the Mutex baseline at 4+ threads verdict-stable ×3, single-thread no-regression; ⚠ C2 the ≥16-thread arm is BINDING — the single sum cell becomes the NEW contention point at high counts, and CAS-retry erosion there lands the rule TWO-REGIME (win at moderate counts; sharded or per-thread sums beyond — the remedy named in-rule) rather than unconditional; ⚠ C3 the cell queues on bmo via agent-mail rig run --exclusive, `bench_preflight` PROVENANCE recorded, a busy rig is NOT the fold — only validator-hostility fires the NotBenchable-by-model annotation class (the Batch-136 class). THE CONSISTENCY LAW IN-RULE (C1): _count derived from the bucket cells ⇒ count ≡ +Inf bucket under ANY interleaving; NOT claimed: sum↔count consistency (Relaxed ordering can observe the bucket increment before the sum CAS lands — sum/count average may briefly read LOW; the rule never claims torn-average-freedom). THE NON-FINITE ARM: the last bucket is f64::MAX so position() always finds a bound ≥ value EXCEPT inf/NaN (nothing is ≤ f64::MAX... inf fails, NaN fails) — unwrap_or(last) routes them into the +Inf bucket, the Go-client convention, pinned by their test non_finite_observations_count_in_inf_bucket; the linear walk is ≤22 bounds — never a rule (disclosed in Research 491's drops). ADJUDICATIONS: entries_01 mutex-to-atomic = the single-cell degenerate (compose in-rule, extension never second owner); entries_133 gauge-multiprocess-mostrecent-not-sum = the MERGE-operator axis across processes (cited); entries_100 sampled-gauge-extremum-between-sparse-exports = the export-WINDOW axis (cited); entries_80 latency-histogram-split-on-structural-populations = the POPULATION axis (cited); papaya-lockfree = the lock-free substrate preference (cited). F4 face carried here: buckets.rs:106-113 `let _ = self.custom.set(custom)` — a set-once config whose late second call is SILENTLY ignored ('only the first call takes effect') — the startup-ordering family's positive-instance note; F3 face carried in R2's notes. REGIME: hot metrics under multi-threaded runtimes (tokio workers observing latency histograms), any multi-field aggregate whose observation rate makes a Mutex measurable; ANTI-REGIMES: cold metrics (a scrape-time-only aggregate — the Mutex never contended, take the simple shape); single-field counters (entries_01's shape already owns them); aggregates needing RELAXED-free order guarantees on the sum (the CAS loop reorders additions — a sum crossing a sync boundary needs the Issue-940 order pin, never this rule). UPSTREAM: PRESENT at 2ef14f90 (their own landed decision — vllm replaced prometheus_client's histogram; transcribe never a PR; prometheus/client_rust's own histogram is the REPLACED baseline, the in-rule cite). Fixture: b478_perf_fixtures.rs f478_r1 (the dyadic exact-sum arm + the torn-count-freedom arm + the torn-average DISCLOSURE arm [asserted ALLOWED, the C1 shape]). Plan 457 / Research 491. Batch 478. RIDER (Batch 482 / Plan 461 / Research 495 — prometheus/client_rust @ `d363408a0bb780765e9e9f32a75bba0c3e51500a` dual Apache-2.0/MIT, count-neutral, quotes byte-verified at the pin — the SINGLE-CELL POSITIVE INSTANCE of THIS rule's f64-as-bits CAS shape, in the client this rule was mined away from: `impl Atomic<f64> for AtomicU64` (src/metrics/counter.rs:190-211) — `compare_exchange` over `f64::to_bits(old_f64 + v)` in a CAS loop, `fetch_add` impossible on float bits; client_rust carried the counter-side f64-bits-CAS shape BEFORE vllm's histogram rewrite, and this rule's text cites client_rust's HISTOGRAM Mutex as the replaced baseline — the counter twin was already atomic. The composition: THIS rule owns the multi-cell aggregate + the scrape-consistency law (the histogram); the client_rust twin is the single-counter degenerate of the same shape — the client's own evidence that the f64-bits-CAS construction is the ecosystem's standard answer to the float-fetch_add impossibility. Compose, never merge. Batch 482 rider. MEASURED CELL (Bench 189, the pre-registered ladder executed on bmo exclusive job 01a29fe5-c415 2026-12-22 after five recorded setup-failure classes — the C2 falsifier FIRED, the verdict is TWO-REGIME and worse-shaped than predicted: single-thread 1.73x Faster / allocs 8->6 [the floor held], but EVERY contended arm lost — 0.31x @2, 0.72x @4, 0.44x @8, 0.50x @16, alloc axis two-run stable; C2's named mechanism amplified: the single f64 sum cell's fetch_update retry storm under ANY contention costs more than the Mutex's serialization buys, the erosion starts at the FIRST contended arm not at >=16; the rule's regime conditions sharpen accordingly — the win is the UNCONTENDED/single-observer aggregate, the ANTI-REGIME is any hot shared aggregate beside the counters [0.31-0.72x measured], sharded or per-thread sums beyond [C2's named remedy]; record: the corpus rule stays suggestion-only — the split is regime-condition sharpening, never a demotion; .benchmarks/189 the record).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(crate::domains::rust_perf::corpus::entries_144::histogram_atomic_cells_bench_spec()),
        },
        // ── R2 — the untagged enum ordering + tolerant sibling preservation.
        PerfRule {
            rule_id: "untagged-variant-order-narrow-first-tolerant-sibling-preservation".to_string(),
            name: "a #[serde(untagged)] enum whose variants are ordered so a CATCH-ALL shape (a map accepting anything) precedes a TYPED payload variant silently swallows every newer payload into the catch-all — serde tries untagged variants in DECLARATION order — AND any STRICT decode inside a typed variant drops the WHOLE payload from that variant and, through an aggregator that fans out per-child, every sibling payload beside it → order variants NARROW-FIRST (every payload with its own typed variant before any variant whose shape admits the others) AND decode typed payloads TOLERANTLY (unknown fields ignored, required-field shapes carrying the variant identity) — a strict decode is not rigor: across a fast-moving wire it zeroes dashboards wholesale until the decoder catches up".to_string(),
            category: "io".to_string(),
            buggy_code: r"// THE INCUMBENT SHAPE (transcribed as a neutral std-only model): a
// cross-language wire carries one payload per connector; a Multi payload
// fans out to per-child families. Two defects: the catch-all variant
// precedes a typed sibling, and the typed variant decodes STRICTLY.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Stats {
    // WRONG ORDER: Multi accepts ANY map, so every payload that ISN'T a
    // strict Nixl decode falls HERE — including tomorrow's Nixl payload
    // with one new field.
    Multi(Box<BTreeMap<String, serde_json::Value>>),
    Nixl(StrictNixl),
}

#[derive(Deserialize)]
pub struct StrictNixl {
    pub transfer_duration: Vec<f64>,
    // No #[serde(default)] / no unknown-field tolerance where the wire is
    // additive: one new counter field on the sender side and the WHOLE
    // payload fails this variant — and through the Multi fan-out, the
    // failure removes the connector's metrics AND its siblings'.
}

pub fn record(stats: &Stats) -> usize {
    match stats {
        Stats::Nixl(n) => n.transfer_duration.len(),
        Stats::Multi(_) => 0, // every metric of every connector, silently
    }
}".to_string(),
            fixed_code: r"// THE FIX (vllm's kv_connector/mod.rs, transcribed as a neutral std-only
// model): narrow-first ordering + tolerant typed decodes.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Stats {
    // NARROW-FIRST: every typed payload before the catch-all. Variants are
    // tried in declaration order; Multi accepts any map, so it must come
    // LAST.
    Nixl(TolerantNixl),
    Multi(Box<BTreeMap<String, serde_json::Value>>),
}

#[derive(Deserialize)]
pub struct TolerantNixl {
    pub transfer_duration: Vec<f64>,
    // The typed payloads IGNORE unknown fields: the sender adds counters
    // over time, and a strict decode would drop every metric of this
    // connector — and, through the Multi fan-out, of its siblings — until
    // the decoder caught up. The variants stay DISTINCT through the fields
    // each one REQUIRES (the identity fields are load-bearing).
}

pub fn record(stats: &Stats) -> usize {
    match stats {
        Stats::Nixl(n) => n.transfer_duration.len(),
        Stats::Multi(map) => map.len(), // the catch-all still catches, LAST
    }
}".to_string(),
            context_notes: Some("B- DECISION CONTENT, suggestion-only NotBenchable-by-domain (the harm is silent dashboard zeroing across a wire boundary — a correctness/ops class, no latency axis). SOURCE: vllm-project/vllm @ 2ef14f90 rust/src/metrics/src/scheduler/kv_connector/mod.rs:70-92, verbatim: 'Variants are tried in order. `Multi` accepts any map, so every connector payload with its own variant must come before it.' + ': The typed payloads ignore unknown fields: Python adds counters to them over time, and a strict decode would drop every metric of that connector, and of its `MultiConnector` siblings, until Rust caught up. The variants stay distinct through the fields each one requires.' THE TWO HALVES (each fixture-armed): (1) ORDERING — serde untagged tries variants in declaration order, so the catch-all-first arrangement is a silent total capture; the fix is narrow-first ordering with the catch-all LAST; (2) TOLERANCE — the blast radius is the FAN-OUT: one child payload's new field failing a strict decode drops that connector's metrics AND (through the MultiConnector map) every sibling's — the pinned upstream test kv_connector_stats_ignore_unknown_fields plants a num_future_counter field in each payload and asserts the typed variants still match. THE VARIANTS-DISTINCT-THROUGH-REQUIRED-FIELDS clause is load-bearing: tolerance on unknown fields must not erase variant identity — each typed variant keeps at least one REQUIRED field the others lack (their Mooncake store payload carries the values-must-be-operation-records check for the same reason: mooncake_store.rs:25-32 'The values must still be operation records, which keeps other connectors' payloads from decoding as Mooncake'). ADJUDICATIONS: entries_88's STAGED bool-impostor Rust face = the untagged-serde COERCION typing axis (bool-as-int through untagged) — a different axis, cited adjacent, dedup-at-mining binds; sec B374 callable-naming-wire-fields-refused-not-dropped = the SECURITY axis (which unknown fields must REFUSE) — this rule owns the ORDERING + SIBLING-PRESERVATION axis for additive telemetry wires, compose never merge; the wire-decode family (B439 wire-decode-bounded-fieldwise) owns the UNTRUSTED-buffer shape — this wire is a TRUSTED co-processor's telemetry, the tolerance is deliberate. F3 face carried in this rule's family notes: engine_state.rs:179-184 `now_unix_secs().unwrap_or(0.0)` — a failed clock read renders as the epoch (1970), a measurement-honesty note at a different sink, never merged here. REGIME: cross-language additive telemetry wires, plugin/event payload unions with a fan-out aggregator, any untagged enum beside a fast-moving sender. ANTI-REGIMES: security boundaries (unknown fields at a trust boundary take the sec rules, never tolerance); frozen wires with no sender evolution (strict is fine and clearer); payloads where variant identity ALONE is required-field-borne and tolerance would erase it (keep the required fields). UPSTREAM: PRESENT at 2ef14f90 (their own landed decision). Fixture: b478_perf_fixtures.rs f478_r2 (the ordering arm: catch-all-first swallows the typed payload, narrow-first preserves it; the sibling arm: one child's new field zeroes the strict sibling family, the tolerant twin keeps all). Plan 457 / Research 491. Batch 478.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — family series co-created at first sample. ──────────────
        PerfRule {
            rule_id: "family-series-co-created-at-first-sample".to_string(),
            name: "a metrics family whose members fire at different TIMES (lifetime samples on every eviction, reuse-gap samples only when a block was reused) recorded per-series-on-demand leaves the late-firing siblings ABSENT from the exposition until their first event — dashboards graphing rate()/derivatives over the family break on the absent series (no series ≠ zero: rate() errors or draws nothing, alerts never arm) → when ANY series of a semantic family fires, CO-CREATE its siblings in the same statement so absence renders as ZERO forever after; the co-creation gate keys on the family's dominant member (create the trio when the first lifetime sample lands, even when the reuse-gap list is empty)".to_string(),
            category: "io".to_string(),
            buggy_code: r"// THE INCUMBENT SHAPE (transcribed as a neutral std-only model): each
// histogram series is created lazily on its own first observation. The
// lifetime series fires on every eviction; the reuse-gap series fires only
// when an evicted block had been reused — often never, for hours.
use std::collections::BTreeMap;

#[derive(Default)]
pub struct ResidencyMetrics {
    // Each series materializes on its own first observe.
    lifetime: BTreeMap<String, Vec<f64>>,
    idle: BTreeMap<String, Vec<f64>>,
    reuse_gap: BTreeMap<String, Vec<f64>>,
}

impl ResidencyMetrics {
    pub fn record(&mut self, engine: &str, lifetimes: &[f64], idles: &[f64], reuse_gaps: &[f64]) {
        if lifetimes.is_empty() {
            return; // no evictions this interval — nothing recorded
        }
        let l = self.lifetime.entry(engine.to_string()).or_default();
        l.extend_from_slice(lifetimes);
        // The siblings materialize only when THEY have data: a block never
        // reused leaves `reuse_gap` absent for this engine INDEFINITELY —
        // the dashboard's rate(vllm_reuse_gap[5m]) errors on the missing
        // series while lifetime/idle graph fine.
        if !idles.is_empty() {
            self.idle.entry(engine.to_string()).or_default().extend_from_slice(idles);
        }
        if !reuse_gaps.is_empty() {
            self.reuse_gap.entry(engine.to_string()).or_default().extend_from_slice(reuse_gaps);
        }
    }
}".to_string(),
            fixed_code: r"// THE FIX (vllm's hisparse.rs, transcribed as a neutral std-only model):
// co-create the family at the dominant member's first sample.
use std::collections::BTreeMap;

#[derive(Default)]
pub struct ResidencyMetrics {
    lifetime: BTreeMap<String, Vec<f64>>,
    idle: BTreeMap<String, Vec<f64>>,
    reuse_gap: BTreeMap<String, Vec<f64>>,
}

impl ResidencyMetrics {
    pub fn record(&mut self, engine: &str, lifetimes: &[f64], idles: &[f64], reuse_gaps: &[f64]) {
        if lifetimes.is_empty() {
            return;
        }
        // One lifetime sample per eviction → create the three series
        // TOGETHER, so reuse gaps show up (at zero) even when no evicted
        // block was reused. The dominant member's first fire is the gate.
        let l = self.lifetime.entry(engine.to_string()).or_default();
        l.extend_from_slice(lifetimes);
        self.idle.entry(engine.to_string()).or_default().extend_from_slice(idles);
        self.reuse_gap.entry(engine.to_string()).or_default().extend_from_slice(reuse_gaps);
    }
}".to_string(),
            context_notes: Some("B- DECISION CONTENT, suggestion-only NotBenchable-by-domain (the harm is dashboard breakage over absent series — an observability correctness class; no latency axis). SOURCE: vllm-project/vllm @ 2ef14f90 rust/src/metrics/src/scheduler/kv_connector/hisparse.rs:145-149, verbatim: 'One lifetime sample per eviction. Create the three residency series together, so reuse gaps show up (at zero) even when no evicted block was reused.' — followed by the early-return `if stats.host_block_lifetime_seconds.is_empty() { return; }`. THE LAW: absence and zero are DIFFERENT answers in a metrics exposition — `rate()` over an absent series errors (Prometheus: 'vector cannot contain metrics with the same labelset' class confusion; Grafana draws nothing; absent-series alerts never arm), rate over zero is defined and graphable; a family whose members fire at different rates must co-create at the DOMINANT member's first sample so the family's shape is complete forever after. The upstream test pins the exact shape: the reuse-gap series renders `_count 0` / `_sum 0.0` after an eviction with an empty reuse-gap list (hisparse.rs:222-234, the second decode arm). ADJUDICATIONS (T1 re-greps at landing HEAD): 'series together|co-created|siblings.*zero' zero-owner — the only 'siblings' hits are entries_63 fanout-first-error-leaves-siblings-running (CANCELLATION semantics, a different axis) and entries_88's family-seeding note (provenance prose); the metrics family's members own merge (133) / window (100) / population (80) / write-path (R1) — the SERIES-LIFECYCLE axis is new. Distinct from the mmorpg-std 'absence is an answer' wire law — THAT governs domain resolvers never filling gaps; THIS is the exposition-side dual: absence in a metrics family is a BREAKAGE, so fill it AT CREATION (one write, at the dominant member's first fire), never at read time. REGIME: metrics families with unequal member firing rates (eviction trios, per-stage gauges, per-reason counters); ANTI-REGIMES: families whose absent members are legitimately ABSENT-FOREVER (a connector that never reports a stage should not render a zero series for it — vllm's own kv_fetch_by_stage resolves ALL stages at startup because the STAGE SET is closed; an open set keeps laziness); high-cardinality label domains (co-creating across thousands of label tuples multiplies series — the co-creation is per-ENGINE, the closed small set). UPSTREAM: PRESENT at 2ef14f90 (their own landed decision). Fixture: b478_perf_fixtures.rs f478_r3 (the co-creation arm: one eviction with an empty reuse list renders all three series, reuse at exact zero; the lazy twin leaves reuse_gap absent). Plan 457 / Research 491. Batch 478.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// R1's bench: sizes = THREAD COUNTS (the align-64 contention convention,
/// `entries_04`'s precedent). The Mutex baseline vs the atomic-cells twin;
/// dyadic observation values keep the f64 sums exact under ANY CAS
/// interleaving, so both arms' sums assert bit-equality (the G1 arm) while
/// the wall axis prices the lock. The pre-registered C2 arm is the 16-thread
/// size: CAS retries on the single sum cell are the NEW contention point —
/// an erosion there lands the rule two-regime, never silent.
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn histogram_atomic_cells_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![1, 2, 4, 8, 16],
        harness: r"
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

const BUCKETS: [f64; 4] = [0.0625, 0.5, 4.0, 64.0]; // dyadic — sum order-invariant
const OBS_PER_THREAD: usize = 50_000;
// Values cycle dyadically: every thread observes the same 4 values round-
// robin, so each bucket receives a known count and the total sum is the
// closed-form dyadic total regardless of interleaving.
const VALUES: [f64; 4] = [0.0625, 0.5, 4.0, 64.0];

mod buggy {
    use super::*;
    use std::sync::Mutex;

    pub struct Histogram {
        bounds: Vec<f64>,
        counts: Mutex<Vec<u64>>,
        sum: Mutex<f64>,
    }

    impl Histogram {
        pub fn new() -> Self {
            Self {
                bounds: BUCKETS.to_vec(),
                counts: Mutex::new(vec![0; BUCKETS.len() + 1]),
                sum: Mutex::new(0.0),
            }
        }
        #[inline(never)]
        pub fn observe(&self, v: f64) {
            let mut counts = self.counts.lock().unwrap();
            let idx = self.bounds.iter().position(|b| v <= *b).unwrap_or(self.bounds.len());
            counts[idx] += 1;
            *self.sum.lock().unwrap() += v;
        }
        pub fn count(&self) -> u64 { self.counts.lock().unwrap().iter().sum() }
        pub fn sum(&self) -> f64 { *self.sum.lock().unwrap() }
    }
}

mod fixed {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    pub struct Histogram {
        bounds: Vec<f64>,
        counts: Vec<AtomicU64>,
        sum_bits: AtomicU64,
    }

    impl Histogram {
        pub fn new() -> Self {
            Self {
                counts: BUCKETS.iter().map(|_| AtomicU64::new(0)).collect(),
                bounds: BUCKETS.to_vec(),
                sum_bits: AtomicU64::new(0.0_f64.to_bits()),
            }
        }
        #[inline(never)]
        pub fn observe(&self, v: f64) {
            let idx = self.bounds.iter().position(|b| v <= *b).unwrap_or(self.bounds.len());
            self.counts[idx].fetch_add(1, Ordering::Relaxed);
            let _ = self.sum_bits.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |bits| {
                Some((f64::from_bits(bits) + v).to_bits())
            });
        }
        pub fn count(&self) -> u64 {
            self.counts.iter().map(|c| c.load(Ordering::Relaxed)).sum()
        }
        pub fn sum(&self) -> f64 { f64::from_bits(self.sum_bits.load(Ordering::Relaxed)) }
    }
}

pub struct Input { n_threads: usize }

pub fn make_input(n: usize) -> Input {
    // n = THREAD COUNT (the contention axis is the size axis, the align-64
    // bench convention). The 16-thread size is the pre-registered C2 arm:
    // CAS retries on the single sum cell are the NEW contention point.
    Input { n_threads: n }
}

fn expected_count(n_threads: usize) -> u64 {
    (n_threads * OBS_PER_THREAD) as u64
}

fn expected_sum(n_threads: usize) -> f64 {
    // Dyadic total: each thread observes OBS_PER_THREAD values cycling the
    // 4 dyadic values; the sum per thread is exact and order-invariant.
    let per_cycle = VALUES.iter().sum::<f64>();
    let cycles = OBS_PER_THREAD / VALUES.len();
    let rem = &VALUES[..OBS_PER_THREAD % VALUES.len()];
    n_threads as f64 * (cycles as f64 * per_cycle + rem.iter().sum::<f64>())
}

pub fn run_buggy(input: &Input) {
    let input = std::hint::black_box(input);
    let h = buggy::Histogram::new();
    std::thread::scope(|sc| {
        for _ in 0..input.n_threads {
            sc.spawn(|| {
                for i in 0..OBS_PER_THREAD {
                    h.observe(VALUES[i % VALUES.len()]);
                }
            });
        }
    });
    let c = h.count();
    let s = h.sum();
    std::hint::black_box((c, s));
    debug_assert_eq!(c, expected_count(input.n_threads));
    debug_assert_eq!(s, expected_sum(input.n_threads));
}

pub fn run_fixed(input: &Input) {
    let input = std::hint::black_box(input);
    let h = fixed::Histogram::new();
    std::thread::scope(|sc| {
        for _ in 0..input.n_threads {
            sc.spawn(|| {
                for i in 0..OBS_PER_THREAD {
                    h.observe(VALUES[i % VALUES.len()]);
                }
            });
        }
    });
    let c = h.count();
    let s = h.sum();
    std::hint::black_box((c, s));
    debug_assert_eq!(c, expected_count(input.n_threads));
    debug_assert_eq!(s, expected_sum(input.n_threads)); // bit-exact under CAS races
}
"
        .to_string(),
    }
}
