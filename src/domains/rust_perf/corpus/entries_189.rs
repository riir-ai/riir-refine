//! Batch 554 — the 12-17 delta sweep's `rust_perf` pool head
//! (`entries_189`; the sweep addendum at `.distill/001_mining_queue_snapshot.md`
//! 2026-12-17T09:5xZ, the pool head after Batch 553 took the `kernel_opt` head).
//! THREE own `rust_perf` rules, ALL suggestion-only NotBenchable-by-domain
//! (decision content — the wins are cross-thread config-propagation
//! correctness, metric honesty, and refresh-path liveness; no validator
//! latency host).
//!
//! Sources:
//! - ml-explore/mlx @ `61e4d2d5` "Make `config::update` reach threads that
//!   already read a key (#5143)" (MIT in-tree) — R1. T0 reader sheet
//!   `/tmp/b554-sheet-mlx.md` at pin `807cf1d88` (tip drift +2 commits,
//!   zero file overlap; the lead is an ancestor of the pin; commit body
//!   EMPTY — the motivation lives in the 4 `TEST_CASEs`, incl. the
//!   motivating `MLX_METAL_RUNTIME_COMPILE` runtime-compile-switch case).
//! - vllm-project/vllm @ `150ddcc` "[Spec Decode] Per-position acceptance
//!   rate over the drafts that reached each position (#67610)" (Apache-2.0)
//!   — R2 (+ its `latency.py` seeded-inputs rider → the `entries_98` F5
//!   face). T0 reader sheet `/tmp/b554-sheet-vllm.md` at pin `20c2094c5`
//!   (tip drift +69 commits, zero file overlap on any of the four lead
//!   commits).
//! - ml-explore/mlx @ `b8f99ef9` "[Metal] Don't hold the residency lock
//!   during refresh (#5138)" — R3 (the staged face-or-rule resolved RULE:
//!   the snapshot-release-per-instance shape is unowned; the corpus's
//!   closest kin `tokio-guard-across-await` owns the async guard-across-
//!   await flavor where the slow op does NOT need the locked state — the
//!   refresh needs it, so the mechanism differs).
//!
//! Staged-claim corrections carried (the reader sheets): R1's scoped clear
//! is the BACK fast-copy dict only (front `scoped_update` dicts survive —
//! load-bearing for the scoped-wins test); R2's reach census PRE-EXISTED in
//! the parent (the commit adds the denominator EXPORT, not the reach
//! counting) and the commit is half Python (the law is cross-stack); R2's
//! commit body is trailers-only (the motivation lives in the doc paragraph
//! + the `SpecDecodingProm` docstring); R3 has NO measured numbers (the
//!   motivation is the in-diff comment) and NO tests. SWEEP-STAGE CITE
//!   ERRORS corrected at authoring: the config-shadow owner is `entries_127`
//!   (not the staged row's `entries_157`); the sort-access owner is
//!   `entries_115` (not `entries_166`); R3's staged "kin `entries_161`
//!   lock-choice" cite pointed at the ttsort batch — the real kin axes are
//!   `tokio-guard-across-await` (`entries_02`) + `deferred-path-lock-custody-
//!   scoped-to-call` (`entries_166`), both distinct.
//!
//! Dedup greps at claim HEAD `b448f3cbd` (3+ vocabularies): R1 —
//! `self-invalidat|write.reach|generation.*thread.local` zero owners (the
//! `generation` hits are the epoch/counter families — instinct A2,
//! `entries_108`, `gpu_86` selection epochs — none owns config-cache
//! write-reach); R2 — `stratified|per-position acceptance|denominator
//! cohort` zero owners (`gpu_86` owns verify-cost survival probabilities,
//! `entries_10` owns draft mechanics, `entries_84` owns the composite-vs-
//! derived axis — none owns the denominator-cohort axis); R3 —
//! `refresh.*unlock|snapshot.*release|coarse lock|per-instance mutex`
//! zero owners (the `slow.*lock` hits are `entries_02`'s async
//! guard-across-await — the different shape above).
//!
//! Faces (count-neutral, owner greps re-run at authoring HEAD): F2 the
//! vllm `6b5f943` unconditional handoff sort → `entries_115`
//! `sort-access-batch-by-storage-key`; F3 the vllm `bb79da0` split-factor
//! workspace → `entries_155` `kv-growth-demand-doubling`; F4 the vllm
//! `c4cfd87` host-CPU int32 weight-offset wrap → `entries_gpu_149`
//! `i64-index-promote-before-stride-multiply`; F5 the vllm `150ddcc`
//! `latency.py` seeded-bench-inputs rider → `entries_98`
//! `benchmark-input-distribution-realism`. The recorded-not-landed notes
//! (R2's prefix-order parse guard — a string-prefix collision hazard the
//! corpus owns generically elsewhere; the NaN-formatting parity clause —
//! a rendering detail) ride the landing row.
//!
//! Fixtures: `b554_perf_fixtures.rs` — `f554_r1a` / `f554_r2a` /
//! `f554_r3a`, executed standalone debug AND -O before entry.

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "thread-local-config-caches-self-invalidate-by-generation".into(),
            name: "A config cache that copies per thread reaches other threads' copies by MONOTONE GENERATION, never by sweep: the write stamps a generation counter (ordered with its own lock), every per-thread copy carries the generation it synced at, and each thread invalidates its fast copies at its OWN NEXT read when the generation moved — write-reachability by epoch, not by notification.".into(),
            category: "caching".into(),
            buggy_code: r"//! ANTI-PATTERN: the cache invalidates at the WRITE PATH only, and the
//! write path can reach only the calling thread. Thread B read the key
//! once; its copy persists forever because nobody who writes can see it.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to ml-explore/mlx #5143 in context_notes.

struct ConfigCache {
    /// per-thread fast copies: (valid, value) per cached key
    values: [Option<i64>; 8],
}

/// THE DEFECT: a whole-process clear that is really a CALLING-THREAD
/// clear. `update` runs on the writer's thread; `clear` empties only
/// the arrays it can name — the writer's own. Every other thread that
/// already copied the key keeps serving its stale value.
static mut WRITER_CACHE: Option<ConfigCache> = None;

fn update(name: &str, val: i64) {
    // ...write the global table under its lock...
    unsafe {
        // reach: the writer's own array. Other threads' copies —
        // in their thread_locals and in the fast-copy dict each
        // reader built for itself — are UNREACHABLE from here.
        if let Some(c) = WRITER_CACHE.as_mut() {
            for v in c.values.iter_mut() {
                *v = None;
            }
        }
    }
    let _ = name;
    let _ = val;
}

thread_local! {
    /// thread B's fast copies, filled lazily by its own reads
    static READER_CACHE: [Option<i64>; 8] = const { [None; 8] };
}

fn get(name: &str, default: i64) -> i64 {
    // THE STALE READ: the per-thread copy answers without consulting
    // whether any write happened since it was taken.
    let _ = name;
    READER_CACHE.with(|c| c.borrow().0.unwrap_or(default))
}".into(),
            fixed_code: r"// optimized: write-reachability by epoch. The write bumps ONE
// monotone generation (ordered with the write's own lock); each
// thread's cache carries the generation it synced at; the read path
// self-invalidates at entry when the generation moved, and refills
// lazily through its own read path. No notification, no sweep —
// a writer cannot name another thread's copies, an epoch can.
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static GENERATION: AtomicU64 = AtomicU64::new(0);
static GLOBAL: Mutex<std::collections::HashMap<String, i64>> =
    Mutex::new(std::collections::HashMap::new());

/// The per-thread copy: values + the generation they were taken at.
struct ThreadCache {
    values: std::collections::HashMap<String, i64>,
    generation: u64,
}

thread_local! {
    static CACHE: std::cell::RefCell<ThreadCache> = std::cell::RefCell::new(
        ThreadCache { values: std::collections::HashMap::new(), generation: 0 },
    );
}

/// The read path's entry check: adopt the new generation, drop the fast
/// copies, let the normal read refill them. The AUTHORED scoped values
/// live in a separate per-thread layer this never touches — a scoped
/// override still wins over another thread's update after the refresh.
fn refresh_thread_cache() {
    let g = GENERATION.load(Ordering::Relaxed);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.generation != g {
            c.generation = g;
            c.values.clear();
        }
    });
}

fn update(name: &str, val: i64) {
    let mut g = GLOBAL.lock().unwrap();
    g.insert(name.to_string(), val);
    drop(g);
    // The ONLY write-side effect beyond the table: the epoch moves.
    // Nothing else is reachable — and nothing else needs to be.
    GENERATION.fetch_add(1, Ordering::Relaxed);
}

fn get(name: &str, default: i64) -> i64 {
    refresh_thread_cache();
    let fast = CACHE.with(|c| c.borrow().values.get(name).copied());
    if let Some(v) = fast {
        return v;
    }
    let v = GLOBAL.lock().unwrap().get(name).copied().unwrap_or(default);
    CACHE.with(|c| c.borrow_mut().values.insert(name.to_string(), v));
    v
}".into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (caching-lane class — the win metric is cross-thread config-PROPAGATION CORRECTNESS: how long a thread serves a value another thread replaced; a latency bench measures nothing — the dial9/B136 annotation class). SOURCE: ml-explore/mlx @ `61e4d2d5` \"Make config::update reach threads that already read a key (#5143)\", MIT in-tree; T0 reader sheet `/tmp/b554-sheet-mlx.md` at pin `807cf1d88` (tip +2, zero file overlap; the lead an ancestor of the pin; commit body EMPTY — the motivation lives in the 4 added TEST_CASEs, incl. the motivating `test runtime compile switch reaches a thread that read it` — `MLX_METAL_RUNTIME_COMPILE` must reach a thread that already ran a `fast::metal_kernel`, and after another thread sets it 0 the next compile must throw \"runtime compilation is disabled\"; early-returns without Metal). THE BEFORE-STATE (verbatim shapes from the diff): old `update()` called `clear_cached_configs()` (a `values[]` fill — the CALLING thread's `get_cached` array only) and wrote the new value into the writer's own back dict (`config_update(scoped_configs().back(), ...)`); `get()` copies every global/env hit into the reader's OWN back dict (\"copy to fast scoped configs\") — so a thread that had already read a key kept serving its stale back-dict entry, because `get()`'s scan (front→back) finds it before reaching the global dict. THE LAW (the fixed shape, verbatim at the pin): a file-scope `constinit std::atomic<uint64_t> generation{0}` (config.cpp:65, anonymous namespace); `update()` stamps it `generation.fetch_add(1, relaxed)` under the held `unique_lock` (:82) and no longer touches ANY thread-local state; `refresh_thread_copies()` (:67-74) runs FIRST in `get()` (:90) and `get_cached()` (:139): `if (g != thread_cached.generation) { thread_cached.generation = g; thread_cached.values.fill({}); scoped_configs().back().clear(); }` — LAZY self-invalidation, each thread discovers invalidity at its OWN next read and refills by its own read path (the global hit re-copies into the back dict :103; `get_cached` re-caches :145). THE PRECISION CLAUSE (the reader's correction, load-bearing): the scoped clear is the BACK fast-copy dict ONLY — the front `scoped_update` dicts survive, which is exactly why a scoped override still wins over another thread's `update()` after the refresh (the scoped-wins test :106-124 asserts `after == 5`). THE WRITE-REACH PRINCIPLE: a writer cannot name another thread's copies (the incumbent clear reached neither other threads' `values[]` nor ANY thread's back-dict copies — it only fills the calling thread's array); an EPOCH is the one thing both sides can agree on without a notification channel — write-reachability by epoch, not by sweep, not by broadcast. THE MEMORY-ORDER NOTE (factual, the sheet's observation): all orders relaxed — the bump rides the write's own `unique_lock` ordering, the refresh read precedes any lock acquisition in `get()`; the pin ships it this way. KINSHIPS (adjudicated both directions, 3+ vocabularies: self-invalidat / write.reach / generation thread.local / config cache cross-thread): `entries_127` `global-config-read-through-thread-local-shadow` owns the READ-THROUGH shadow (the N-slot enum-indexed per-thread hot tier + the scoped list + the locked global + READ-THROUGH PROMOTION + wholesale invalidation at every write path) — THIS is that rule's missing WRITE-REACH half: the wholesale write-path clear is exactly what mlx had BEFORE the fix, and it demonstrably fails cross-thread (the staged sweep row's \"entries_157\" cite corrected — 127 is the owner); compose: 127's shadow + this rule's epoch check = the complete shape; `entries_66` single-entry-last-key-lookup-memo owns the ONE-SLOT read-side memo (no writes to reach); `entries_108` epoch-guarded-selection-identity owns SELECTION epochs (take-fails-loud on intervening mutation — an EAGER refusal at use) — THIS the LAZY self-invalidation at next read (compose: eager for selection custody, lazy for config freshness); `entries_136` generation-counter-stale-timer + `gpu_86` selection epochs own timer/generation axes for eviction and selection — not config propagation. Zero corpus owners at claim HEAD `b448f3cbd` (greps re-run at authoring HEAD: `self-invalidat|write.reach|cross-thread config` zero owners). REGIME: process-wide config/flag tables copied into per-thread fast paths (runtime-compile switches, device flags, feature gates) where reads outnumber writes by orders of magnitude and a thread may have copied a key long before any writer touches it. ANTI-REGIMES: single-threaded config (no copies to reach — the epoch check is dead weight, keep the plain cache); invalidation that must be OBSERVED synchronously before another thread's NEXT action (that is notification's job — a barrier/handshake, not reachability; this rule bounds staleness at one read latency, never zero); caches whose values are EXPENSIVE to re-derive (the refill is the read path itself — if refill is a disk hit, add the entry-memo INSIDE the epoch check, never skip the check). UPSTREAM-ABSENT: the mechanism is mlx's own landed fix at the pin — decision content, never a PR (the Research-363 precedent). Fixture: fixtures/b554_perf_fixtures.rs f554_r1a (the stale-read trap: thread B copies, the writer updates, B's next get returns the NEW value after the epoch check; the sweep-only tamper — a writer-side clear of its own arrays leaves B's copy stale forever; the scoped-wins clause: a scoped override survives a foreign update; the lazy reach: no notification channel exists in the model). Plan-free batch (the sweep-pool convention, Batch 553's shape) / Research 557. Batch 554.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "stratified-rate-denominators-by-reach-cohort".into(),
            name: "A rate reported per position/depth/stage of a shrinking population divides by the per-stratum cohort that REACHED that stratum — never the global population — and ships the denominator as its own labeled counter beside the numerator; a stratum nobody reached is NaN/absent, never zero (the global mean under-reports every deeper stratum whenever the population thins with depth).".into(),
            category: "measurement-honesty".into(),
            buggy_code: r"//! ANTI-PATTERN: the per-position acceptance rate divides by the count
//! of DRAFTS — the population that existed at position 0 only. Under a
//! dynamic drafter whose drafts run short, every deeper position reads
//! far below its true rate: the denominator counts cohorts that were
//! never there to be accepted.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to vllm #67610 in context_notes.

#[derive(Default)]
struct SpecStats {
    num_drafts: u64, // draft ATTEMPTS — the position-0 cohort
    /// accepted_tokens_per_pos[i] — accepted at position i
    accepted_per_pos: [u64; 8],
}

impl SpecStats {
    /// THE DEFECT: one denominator for every position, and it is the
    /// WRONG cohort for every position past 0.
    fn acceptance_rates(&self) -> [f64; 8] {
        let mut rates = [0.0; 8];
        for (i, slot) in rates.iter_mut().enumerate() {
            *slot = self.accepted_per_pos[i] as f64 / self.num_drafts as f64;
        }
        rates
    }
}

/// a draft of length n contributes accepted tokens at 0..n-1 and
/// NOTHING at n.. — but num_drafts counted it at every position.
fn log_step(stats: &mut SpecStats, drafted: usize, accepted: usize) {
    stats.num_drafts += 1;
    for i in 0..accepted.min(8) {
        stats.accepted_per_pos[i] += 1;
    }
    let _ = drafted;
}".into(),
            fixed_code: r"// optimized: the denominator is the REACH cohort — a draft of length
// n counts toward positions 0..n-1 and no others — exported as its
// own counter beside the numerator, and an unreached stratum reads
// NaN (never 0: 0 would masquerade as a measured failure rate).
#[derive(Default)]
struct SpecStats {
    num_drafts: u64, // the global total, still the mean-length denominator
    /// drafted_per_pos[i] — drafts that REACHED position i
    drafted_per_pos: [u64; 8],
    /// accepted_per_pos[i] — accepted at position i
    accepted_per_pos: [u64; 8],
}

impl SpecStats {
    fn log_step(&mut self, drafted: usize, accepted: usize) {
        self.num_drafts += 1;
        // THE REACH CENSUS: a draft of length n counts at 0..n-1 only.
        for i in 0..drafted.min(8) {
            self.drafted_per_pos[i] += 1;
        }
        for i in 0..accepted.min(drafted).min(8) {
            self.accepted_per_pos[i] += 1;
        }
    }

    /// Per-position rates over the drafts that reached each position;
    /// the global mean stays global BY DESIGN (it owns mean length).
    fn acceptance_rates(&self) -> [Option<f64>; 8] {
        let mut rates = [None; 8];
        for (i, slot) in rates.iter_mut().enumerate() {
            if self.drafted_per_pos[i] > 0 {
                *slot = Some(
                    self.accepted_per_pos[i] as f64 / self.drafted_per_pos[i] as f64,
                );
            } // else: NaN/absent — never a fabricated 0.0
        }
        rates
    }
}

/// The well-formedness witness the law pins: the per-position vector
/// sums to the global total, and drafted >= accepted at every position.
fn well_formed(stats: &SpecStats) -> bool {
    let total: u64 = stats.drafted_per_pos.iter().sum();
    total == stats.num_drafts
        && stats
            .drafted_per_pos
            .iter()
            .zip(stats.accepted_per_pos.iter())
            .all(|(d, a)| d >= a)
}".into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (measurement-honesty-lane class — the win metric is METRIC TRUTH: what the reported rate means when the population thins with depth; no latency host — the dial9/B136 annotation class). SOURCE: vllm-project/vllm @ `150ddcc` \"[Spec Decode] Per-position acceptance rate over the drafts that reached each position (#67610)\", Apache-2.0; T0 reader sheet `/tmp/b554-sheet-vllm.md` at pin `20c2094c5` (tip +69, zero file overlap on the lead; commit body trailers-only — the motivation lives in the doc paragraph + the `SpecDecodingProm` docstring, both quoted). THE LAW IN FIVE SURFACES (the commit lands it cross-stack at once — the correction to the staged \"Rust metrics rule\" read): the doc (`docs/features/speculative_decoding/acceptance_metrics.md:108-113`): \"A draft shorter than `num_speculative_tokens` (for example under dynamic speculative decoding) does not count toward the positions it did not reach, so divide by the per-position draft counter rather than by `vllm:spec_decode_num_drafts_total`.\"; the docstring (`vllm/v1/spec_decode/metrics.py:223-230`): \"Dividing by vllm:spec_decode_num_drafts_total instead under-reports later positions whenever drafts are shorter than num_speculative_tokens, e.g. under dynamic speculative decoding.\"; the Python log (`metrics.py:136-146`): `np.divide(accepted_per_pos, drafted_per_pos, out=np.full(..., np.nan), where=drafted_per_pos > 0)` — the unreached stratum is NaN, never 0; the Rust text log (`rust/src/llm/src/log_stats.rs:493-509`): `if *draft_tokens > 0 { accepted/draft } else { f64::NAN }` + the NaN-formatting parity clause (\"Python formats NaN as \\\"nan\\\", Rust as \\\"NaN\\\"\" — the log prints `nan` to match); the bench readers (both stacks) compute delta-over-delta with the same NaN-when-zero guard. THE REACH CENSUS PRE-EXISTED (the reader's correction): the parent already counted `num_draft_tokens_per_pos[i] += 1` per draft of length n at 0..n-1 (the reach definition pinned exactly by the parametrized test: `expected = sum(1 for num_draft_tokens, _ in drafts if num_draft_tokens > pos)`); the commit adds the DENOMINATOR EXPORT (the new `vllm:spec_decode_num_draft_tokens_per_pos` Prometheus counter, \"Draft tokens per draft position.\") and re-points every consumer — the old form was `np.sum(pos_matrix, axis=0) / num_drafts`, correct at position 0 and under-reporting every deeper position. THE DENOMINATOR-SHIPS-BESIDE-NUMERATOR CLAUSE: the denominator counter carries the SAME labels as the numerator (label `position`) so any consumer can form the rate — the ratio is never a server-side secret. THE GLOBAL MEANS STAY GLOBAL BY DESIGN: `mean_acceptance_length = 1 + accepted/drafts` and the global `draft_acceptance_rate` keep `num_drafts_total` — the fix re-points only the PER-POSITION consumers. THE WELL-FORMEDNESS WITNESSES (pinned by the e2e): `sum(per_pos) == total` and `drafted >= accepted` per position. RECORDED-NOT-LANDED (same commit, too thin for own rules): (a) the prefix-order parse guard — `num_draft_tokens_per_pos` shares a string prefix with `num_draft_tokens` and the parser matches per-pos counters FIRST (\"their names extend the totals' names\") — a name-collision hazard the corpus owns generically in the io families; (b) the seeded bench-inputs rider → the F5 face on `entries_98`; (c) the internal breaking change (the Rust accumulator replaced `spec_num_drafts: u64` with `spec_draft_tokens_per_pos: Vec<u64>`) — the wire-shape cost of the law, disclosed. KINSHIPS (adjudicated both directions, 3+ vocabularies: stratified / per-position acceptance / denominator cohort / reach): `entries_84` specdec-composite-decomposed-into-per-step-time-and-accepted-length owns the COMPOSITE-vs-derived axis (a tok/s figure that must decompose; the under-count when payloads PACK) — THIS the DENOMINATOR-COHORT axis of a per-stratum rate; compose (both are \"the aggregate lies about the parts\"); `gpu_86` verify-length selection owns per-position acceptance CONFIDENCE as a COST-MODEL input (a_i survival probabilities) — decision content, not a metric-honesty law; `gpu_161`'s drafts_per_round normalization (the F6 rider face) owns per-DRAFT normalization of a gate metric — the closest relative (both re-point a denominator at the cohort that produced it), distinct surface (gate admission vs reported rate); `entries_98` benchmark-input-distribution-realism owns the INPUT side of bench truth — THIS the DENOMINATOR side of metric truth; `entries_140` censored-quantile-failures-as-infinity-insufficient-n-typed owns the typed-not-pooled INSUFFICIENT-N arm — the closest honesty-valve relative (its floor p<=0.5=>20 vs this rule's NaN-never-0), compose: both refuse to let absence masquerade as a measurement, different quantities (a quantile vs a rate). Zero corpus owners at claim HEAD `b448f3cbd` (greps re-run at authoring HEAD: `stratified|per-position acceptance|denominator cohort` zero owners). REGIME: any rate reported per position/depth/stage where the population shrinks with depth — spec-decode acceptance, multi-round retry success, funnel-stage conversion, depth-stratified cache-hit rates, per-hop latency attribution under adaptive fan-out. ANTI-REGIMES: populations that do NOT thin with depth (fixed-width batches — the global denominator IS the cohort); rates whose consumers need the GLOBAL number (keep the global counter AND the per-stratum pair — this rule re-points the stratified consumers, never deletes the global mean); strata with a defined zero-success state (an unreached stratum is ABSENCE — fabricating 0.0 claims a measured failure nobody attempted; if the consumer needs a number, it interpolates knowingly at ITS layer). UPSTREAM-ABSENT: merged in vllm master at the pin — decision content, never a PR. Fixture: fixtures/b554_perf_fixtures.rs f554_r2a (the under-report trap: short drafts make the global-denominator rates read low at depth; the reach-cohort rates read true; the unreached stratum reads NaN not 0; the well-formedness witness; the global mean untouched; the tamper — the old form's position-2 rate below the true one). Plan-free batch / Research 557. Batch 554.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "refresh-snapshots-under-lock-slow-work-per-instance-locked".into(),
            name: "A periodic refresh loop that must consult shared state holds the coarse lock ONLY to snapshot the work set — the slow per-item work runs AFTER unlock under PER-INSTANCE locks (so only a change to that one instance waits), with ownership that keeps snapshot members alive past the unlock and the lock order documented (coarse before per-instance, never the reverse).".into(),
            category: "concurrency".into(),
            buggy_code: r"//! ANTI-PATTERN: the refresh thread holds the class-wide lock across
//! the ENTIRE per-interval sweep — snapshot AND the slow per-item work
//! (a call that can stay in the kernel for a long time under memory
//! pressure). Every other operation on the class blocks for the whole
//! sweep, when only a change to the ONE set being refreshed needed to
//! wait.
//! ORIGINAL machinery (never source paste); the law it demonstrates is
//! cited to ml-explore/mlx #5138 in context_notes.

use std::sync::{Arc, Mutex, MutexGuard};

struct ResidencySets {
    sets: Vec<ResidencySet>,
    mtx: Mutex<()>, // THE COARSE LOCK
}

struct ResidencySet {
    size: usize,
    // no per-instance lock: every call serialized on the coarse lock
}

/// THE DEFECT: one lock acquisition spanning the whole sweep. The
/// `request_residency` call is the slow part — under memory pressure it
/// blocks in the kernel — and the coarse guard is HELD throughout, so
/// `insert`/`erase`/`resize` from any thread wait for every set's
/// slow call, not just the one being refreshed.
fn refresh_sweep(sets: &ResidencySets) {
    let _guard: MutexGuard<()> = sets.mtx.lock().unwrap();
    for s in &sets.sets {
        if s.size != 0 {
            // SLOW: can stay in the kernel for a long time.
            request_residency(s);
        }
    }
}

fn request_residency(s: &ResidencySet) {
    let _ = s;
}

fn insert(set: ResidencySet, sets: &ResidencySets) -> usize {
    let _g = sets.mtx.lock().unwrap();
    // BLOCKED for the whole refresh sweep — this insert needed the
    // coarse lock only to push one element.
    sets.sets.push(set);
    sets.sets.len()
}".into(),
            fixed_code: r#"// optimized: snapshot under the coarse lock, unlock, per-instance
// work under per-instance locks, re-lock for the next wait. The
// snapshot holds SHARED handles so its members stay alive past the
// unlock; the lock order is coarse-then-instance, never reversed.
use std::sync::{Arc, Mutex, MutexGuard};

struct ResidencySets {
    /// SHARED so the refresh thread can hold members without the
    /// coarse lock (append-only, ids stay valid and dense).
    sets: Vec<Arc<SetInner>>,
    mtx: Mutex<()>,
}

struct SetInner {
    size: Mutex<usize>,
    // THE PER-INSTANCE LOCK: every call on one set holds ITS mutex,
    // so the refresh thread can work one set while the others stay
    // usable. "Only a change to that one set must wait for it."
}

/// The documented order: take the coarse lock BEFORE a set's mutex,
/// never the reverse (the refresh holds a set lock WITHOUT the coarse
/// lock; mutators hold the coarse lock then take the set lock).
fn refresh_sweep(sets: &ResidencySets) {
    // 1. SNAPSHOT under the coarse lock — cheap, bounded.
    let snapshot: Vec<Arc<SetInner>> = {
        let _g = sets.mtx.lock().unwrap();
        sets.sets
            .iter()
            .filter(|s| *s.size.lock().unwrap() != 0)
            .cloned()
            .collect()
    }; // _g dropped here
    // 2. SLOW WORK unlocked, per-instance locked.
    for s in &snapshot {
        let _set_guard = s.size.lock().unwrap();
        request_residency(s);
    }
    // 3. re-lock happens naturally at the next cycle's snapshot.
}

fn request_residency(s: &SetInner) {
    let _ = s;
}

fn insert(set: Arc<SetInner>, sets: &ResidencySets) -> usize {
    let _g = sets.mtx.lock().unwrap();
    // Waits only for the snapshot (cheap), never for a slow
    // request_residency — that call runs OUTSIDE this lock.
    sets.sets.push(set);
    sets.sets.len()
}"#.into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (concurrency-lane class — the win metric is LIVENESS: how long an unrelated insert/erase/resize blocks behind a slow refresh call; a latency bench measures the wrong thing on an unloaded box — the dial9/B136 annotation class). SOURCE: ml-explore/mlx @ `b8f99ef9` \"[Metal] Don't hold the residency lock during refresh (#5138)\", MIT in-tree; T0 reader sheet `/tmp/b554-sheet-mlx.md` at pin `807cf1d88` (commit body EMPTY, NO tests, NO measured numbers — the motivation is the in-diff comment, quoted verbatim): \"Collect the sets under mtx_, but request residency with only the set's own mutex. Under memory pressure requestResidency() can stay in the kernel for a long time, and only a change to that one set must wait for it. The shared pointers keep each set alive while it is refreshed.\" + the macOS reality that arms the sweep: \"macOS can drop residency after GPU idle despite a standing request.\" THE MECHANISM (verbatim shapes at the pin): the refresh thread's `wait_for` predicate lock IS the coarse `mtx_`; the old body ran snapshot + `new_scoped_memory_pool()` + `requestResidency()` on every non-empty set INSIDE it — every `insert`/`erase`/`resize` blocked on `mtx_` for the whole sweep; the new body snapshots non-empty sets into `std::vector<std::shared_ptr<Set>>` under `mtx_` → `lock.unlock()` → per set `std::lock_guard` on that Set's OWN mutex + `requestResidency()` (the scoped memory pool moved INSIDE the unlocked region) → `lock.lock()` to re-arm the wait. THE THREE ENABLING HALVES (all required for the narrow scope to be sound — the staged face-or-rule resolved RULE because the corpus owns none of them together): (A) the snapshot-release scope — hold the coarse lock only for the snapshot; (B) the per-instance lock tier — `Set` gains `std::mutex mtx` because \"Residency set methods are not thread-safe. Every call on a set holds its own mutex\" and EVERY set-method call now takes it (add/remove/commit AND the refresh loop — the per-set mutex is the synchronization for all set calls, never refresh-only) with the documented ORDER: \"Take mtx_ before a set's mutex, never the reverse.\" (the refresh holds a set lock WITHOUT the coarse lock; mutators hold the coarse lock then take the set lock); (C) the ownership survival — `std::vector<Set>` → `std::vector<std::shared_ptr<Set>>` so the snapshot stays valid past the unlock (\"Each set is shared so the refresh thread can hold it without mtx_\"). KINSHIPS (adjudicated both directions, 3+ vocabularies: refresh unlock / snapshot release / coarse lock / per-instance mutex / lock tier): `entries_02` `tokio-guard-across-await` owns the ASYNC guard-across-slow-op flavor — its fix is \"await first, lock after\" because the slow op does NOT need the locked state; THIS rule's refresh DOES need the locked state (it must snapshot the sets), so the mechanism differs: snapshot-under-lock → unlock → per-instance work → re-lock; compose (both are \"don't hold the coarse guard across the slow part\", different answers to \"but the work needs the state\"); `entries_166` `deferred-path-lock-custody-scoped-to-call` owns CUSTODY of a call that should never take the region's lock at all — THIS a legitimate owner (the refresh thread) narrowing what it holds while it holds it; distinct shape; `entries_02`'s channel families own SEND-side saturation — different plane; `entries_158` `std-mutex-default-in-async-compile-enforced-guard-scope` owns lock CHOICE (std vs tokio) — not scope; the kernel staging families (gpu_09/102) own DEVICE-side double buffers — the pipelining analog, different medium. Zero corpus owners at claim HEAD `b448f3cbd` (greps re-run at authoring HEAD: `refresh.*unlock|snapshot.*release|coarse lock|per-instance mutex|lock tier` zero owners — the `slow.*lock` hits are entries_02's async flavor; the staged sweep row's \"kin entries_161 lock-choice\" cite was a stage error pointing at the ttsort batch — corrected here). REGIME: periodic refresh/maintenance loops over a shared registry whose per-item work can block (residency/paging requests, remote health checks, disk flushes, cache repacks) where unrelated mutators must keep progressing. ANTI-REGIMES: refresh work that MUTATES the shared structure itself (the snapshot is a read — a refresh that inserts/erases belongs under the coarse lock or a second short critical section); per-item work so cheap that the unlock/relock overhead dominates (keep the sweep under the coarse lock); a per-instance tier where the instance's OWN methods must be atomic WITH the coarse state (the two-lock dance needs the documented order — an undocumented order is the deadlock this rule's clause exists to prevent). UPSTREAM-ABSENT: merged in mlx main at the pin — decision content, never a PR. Fixture: fixtures/b554_perf_fixtures.rs f554_r3a (the wedge trap: an insert arriving mid-sweep waits only for the snapshot, never for a slow per-set call; the per-instance tier: a change to set 1 does not wait for set 2's slow call; the ownership arm: snapshot members stay usable past the unlock; the order clause: coarse-then-instance never reversed; the tamper — the whole-sweep-under-coarse-lock shape blocks the unrelated insert). Plan-free batch / Research 557. Batch 554.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
