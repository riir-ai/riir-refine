// Batch 457 — the dial9 allocator-contention + thresher transcription
// (Plan 441, Research 474). Sources: the dial9 blog
// ("If you use Tokio, you should override the default allocator",
// dial9-rs.github.io, 2026-12-03, POST-ONLY — the URL is the pin, the
// B353/B363/B413 live-fetch precedent; the page carries no license,
// decision-content transcription, quotes short and attributed) and
// cetra3/thresher @ `79a87f07f8b898b478bc328da78290a2e51dcac5` (dual
// MIT / Apache-2.0; README.md + examples/jemalloc.rs + src/ the mined
// surfaces; the wire reads of 2026-12-06 pinned by the T0 re-clone).
//
// THREE `rust_perf` rules + ONE face-or-rule FACE (R4 on entries_100's
// reactive-memory-gate) + ONE corroboration recorded on entries_121's
// notify-enable-before-poll-race notes (the permit-preserving callback
// instance — count-neutral, recorded beside the rule in that file, not
// here). ALL THREE suggestion-grade `NotBenchable` `bench_spec: None`
// (R1 NotBenchable-by-model — the validator's counting global allocator
// IS the harness's allocator; R2/R3 NotBenchable-by-domain).
//
// T1 dedup re-runs (landing HEAD, this batch's claim commit 9c19f08c):
// `cross-thread free|global allocator|jemalloc|mimalloc|tcache|
// GLIBC_TUNABLES|contention` — the B413 six own interposition-COVERAGE
// (entries_100 census-blind), arena COUNT (narenas), THP mappings,
// sampled-gauge windows, the reactive GATE shape, and the body-limit
// reserve; docker's musl-allocator owns the image-SIZE CHOICE
// annotation. NO rule owns allocator CHOICE for cross-thread free, the
// parked-time flame-graph blindness, or the per-op shared-counter fold.
// `flamegraph|minwidth|cfree|parked` — zero owners. `watchpoint|heap
// profile|pprof|threshold callback` — zero owners (entries_100's
// reactive gate is the sampled-metric shape, not an allocator-level
// instrument). `drift|shared counter|fold|AtomicIsize` — entries_59's
// batched-counter MINTS ranges (a different primitive); entries_02's
// align-64 owns PADDING between adjacent counters, not the fold.
//
// Fixtures: `corpus/fixtures/b457_perf_fixtures.rs` — compiled AND
// executed standalone (rustc --edition 2021 --test, debug AND -O)
// BEFORE entry, 6/6 green both postures, zero warnings.

use crate::domains::rust_perf::PerfRule;

/// Batch 457 — the dial9/thresher transcription `rust_perf` rules.
#[must_use]
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b457_rules() -> Vec<PerfRule> {
    vec![
        r1_cross_thread_free_allocator_contention_override(),
        r2_cpu_flamegraph_allocator_frames_understate_parked_contention(),
        r3_per_op_shared_counter_local_fold_drift_threshold(),
    ]
}

// ---------------------------------------------------------------------------
// R1 — cross-thread-free-allocator-contention-override-global-allocator
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r1_cross_thread_free_allocator_contention_override() -> PerfRule {
    let name = "a concurrent service whose values routinely die on a different thread than they were born (tokio work-stealing moves tasks between workers, producer/consumer pools hand values across) pays allocator contention no single-threaded benchmark shows — flame graphs whose library frames carry prominent clone/drop/malloc/free frames are the red flag, and the first fix is the two-line global-allocator override to a slab-served allocator (tikv-jemallocator or mimalloc), never a hand-rolled cache".to_string();
    let notes = "DECISION CONTENT, suggestion-only NotBenchable-BY-MODEL (the Batch-136 dial9 annotation class, the strongest of it: every win metric lives outside the Pareto validator's counting-allocator/single-thread template — a per-arm allocator swap plus a cross-thread topology is a DIFFERENT harness posture, never a demotion). SOURCE, the dial9 blog (Matthew Pope, dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/, 2026-12-03, POST-ONLY the URL the pin, live-fetch re-verified 2026-12-06; no license on the page — short attributed quotes only): the incident spine — a multi-threaded tokio service's serde was ~9x slower in production than local single-threaded benches could explain and a ~2.3x parser deficit could not; the WORK-NORMALIZATION feed caught it (binary-ion deserialization: 12 MB/s on the identity operation in production, 28 MB/s on real traffic on the SAME box, 38 MB/s single-threaded elsewhere — the operation got CHEAPER in absolute terms when requests carried more real work, so the fixed cost was contention, not computation); dial9 flame graphs: ~63% of samples under the serde frames carried a clone-or-drop frame, ~60% carried malloc/free/realloc, only ~22% were in the reader ('Seeing drop_in_place, malloc, and free this prominently in a profile is always a red flag'); the fix was two lines — '#[global_allocator] static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;' — and production serde latency fell by more than half at the median and ~40% at p99. THE MECHANISM (their explanation, carried as decision content): modern allocators keep thread-local caches so same-thread alloc/free touches nothing shared; a value FREED on another thread must return memory to its owning cache/arena — locks or atomics on shared lists, plus cross-core cache-line migration (coherence misses, tens of ns per line) and false sharing; glibc is the worst case because its tcache holds ~7 entries per size class, so steady cross-thread frees overflow it on the freeing side and drain it on the allocating side, both falling through to the arena lock, with malloc_consolidate ~8% of CPU in their profile; jemalloc/mimalloc serve small allocations from fixed-size slab slots — nothing to coalesce. THEIR SYNTHETIC TABLE (deserialize in one thread, drop in another; req/s): same-thread 16thr glibc 80 / jemalloc 95 / mimalloc 98; 8prod/8cons 32 / 85 / 81; 16prod/16cons 66 / 163 / 145 — same-thread roughly comparable (15-20%), cross-thread glibc ~2.5x slower. THE FALLBACK EXPERIMENT named-but-untried: 'GLIBC_TUNABLES=glibc.malloc.tcache_count=...' (check-don't-assume: tcache-7 is a glibc-version default, their box ran 2.26 on Graviton4). THE CO-FIX ANNOTATIONS (theirs, beside the rule, never part of it): eliminate the intermediate tree (ion_rs::Element allocates per node, 128 B), deserialize into a request-scoped arena, move serde onto the worker threads, upstream parser work. HONESTY CLAUSE (their own footnote, carried): 'favoring speed and directional accuracy over scientific rigor' — the numbers are provenance, never bars; glibc version/topology sensitivity drifts every constant. DEDUP/ADJUDICATIONS (the plan T1 set, re-verified at landing HEAD): docker `musl-allocator-perf-annotation` owns the image-SIZE CHOICE axis (you changed allocators without saying so — compose: the swap this rule names is exactly what that annotation asks to be disclosed); `allocator-census-blind-to-unprefixed-c-deps` (entries_100 B413) owns interposition COVERAGE — COMPOSE LOAD-BEARING: the swap without `unprefixed_malloc_on_supported_platforms` re-opens exactly that blindness (the C deps' malloc family goes invisible to the census); `jemalloc-narenas-scales-with-host-not-cgroup-quota` (entries_100) owns arena COUNT under the swapped allocator — compose; `thp-mappings-invisible-to-allocator-resident` (entries_100) owns the THP axis under the swapped mappings — compose; `reactive-memory-gate-needs-hard-backstop` (entries_100) owns the SERVICE-BUDGET gate — this owns WHERE the bytes come from, distinct; entries_02 `align-64-false-sharing` owns padding between ADJACENT counters (a layout law), this the ALLOCATOR CHOICE law — distinct axis; `steal-batch-not-per-item` (entries_06) owns deque-header contention amortization (the work-stealing QUEUE, not the allocator the stolen values die on) — same genus, different primitive, compose both directions (the tokio work-stealing motion is what makes values cross threads in the first place). REGIME: any concurrent Rust service whose flame graphs show allocator frames under library frames (tokio workers, producer/consumer pools, shard owners handing rows across). ANTI-REGIMES: single-threaded or same-thread-bound workloads (the three allocators are within 15-20% — churn for nothing); allocation-light services (the annotation class — measure first); embed/no_std (no allocator choice to make). IMPLEMENTATION CORROBORATION: cetra3/thresher @ `79a87f07f8b898b478bc328da78290a2e51dcac5` (dual MIT / Apache-2.0, T0 re-clone pin) — the `ThresherGlobal<tikv_jemallocator::Jemalloc>` example wiring is the global-allocator-override posture composed with the accounting overlay, a second engine instance of the same two-line change. UPSTREAM: n/a (blog decision content; the fleet's tokio services — mmorpg-remake authority/relay fan-out, the serve edges — are the named home population, no measured incident exists, per the finding-severity law this ships as the named check, never a filing). Fixture b457 F-none (R1 is decision-content by model: a per-arm allocator swap is a different harness posture; the cross-thread drop SHAPE is documented in the R3 fixture's two modes instead). Plan 441 / Research 474. Batch 457.".to_string();
    PerfRule {
        rule_id: "cross-thread-free-allocator-contention-override-global-allocator".to_string(),
        name,
        category: "allocation".to_string(),
        buggy_code: r#"// NAIVE: the default allocator, values dropped across threads.
// A tokio worker deserializes; the value moves to the pool; the
// pool drops it. Every cross-thread free pays the owning-arena
// lock, malloc_consolidate, and the cache-line flight — none of
// it visible to a single-threaded benchmark.
fn route(req: Request) -> Response {
    let model: Domain = deserialize(req.body()); // allocates per node
    pool.spawn(move || {                          // the value dies HERE
        let out = business(model);
        respond(out)
    });
    accepted()
}"#
        .to_string(),
        fixed_code: r#"// FIXED: the two-line global-allocator override (the dial9
// change verbatim in shape) — slab-served smalls, nothing to
// coalesce, cross-thread frees stay off the shared arena lock.
// Cargo.toml: tikv-jemallocator = "0.6"
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

fn route(req: Request) -> Response {
    let model: Domain = deserialize(req.body());
    pool.spawn(move || {
        let out = business(model);
        respond(out)
    });
    accepted()
}
// With the swap in place: run the census with
// `unprefixed_malloc_on_supported_platforms` (the entries_100
// compose), or the C deps' allocation goes uncounted."#
            .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R2 — cpu-flamegraph-allocator-frames-understate-parked-contention
// ---------------------------------------------------------------------------
#[must_use]
fn r2_cpu_flamegraph_allocator_frames_understate_parked_contention() -> PerfRule {
    let name = "time parked on a contended allocator lock is DE-SCHEDULED, so a CPU flame graph's inclusive share of allocator frames is a FLOOR on the wall-clock cost, never the whole story — read clone/drop frames dominating a library's samples as the contention red flag, generate with --minwidth 0 (frames narrower than the default minwidth are omitted and under-count), check platform symbol aliases before trusting a suspiciously small share, and compare workloads by work-normalized throughput (bytes per unit time) rather than elapsed time".to_string();
    let notes = "MEASUREMENT-HONESTY, suggestion-only NotBenchable-by-domain (a reading law for profiles — the Batch-136 annotation class; the fixture asserts the AGGREGATOR arithmetic, never a wall-clock). SOURCE, the dial9 blog (the pin + license posture carried in R1's notes): the colleague's observation verbatim in substance — 'the time spent in malloc on a CPU profile understates the wall-clock cost. If a thread sleeps on a contended allocator lock, it's de-scheduled, and a CPU flame graph will not report that time'; the stalled-access corollary (a stalled load keeps the thread SCHEDULED, so the stall shows as extra samples in the stalling function — which is why malloc/free/drop_in_place looked prominent while the parked time did not); the inferno recipe footnote: generate with '--minwidth 0' because inferno omits frames narrower than the setting and the count under-reports; the SYMBOL-ALIAS trap verbatim: 'free' resolved to `cfree@GLIBC_2.17` — 'The suffix is a symbol version, not the installed glibc … If you have the wrong names, you will end up under-counting'; the WORK-NORMALIZATION feed (the blog's own instrument): 'I divided the request size by the deserialization time to get a throughput in MB/s' — 12 MB/s identity-in-production vs 28 MB/s real-traffic-same-box vs 38 MB/s single-threaded-elsewhere caught what elapsed-time comparisons missed (the operation got cheaper in absolute terms when requests carried real work). DEDUP/ADJUDICATIONS: `wall-clock-ungated-shared-ci-noise-floor` (entries_79) owns the CI wall-clock FLOOR axis (a timer floor from an empty-change baseline) — distinct: this owns what a CPU profile structurally CANNOT show; `instruction-count-cache-blindness` (entries_79) owns the icount axis (locality-divergent pairs read equal instructions) — the same blindness GENUS on a different counter, compose both directions; `sampled-gauge-extremum-between-sparse-exports` (entries_100) owns the export-WINDOW extremum for gauges — this owns PROFILE-AGGREGATION under-counts (minwidth + aliasing + parked-time), a different surface of the same honesty family; `specdec-composite-decomposed-into-per-step-time-and-accepted-length` (entries_84) owns composite-vs-derived metrics — the work-normalization feed is this rule's derived-metric cousin, compose; `gpu-residency-summed-beyond-process-and-cgroup-accounting` (entries_84) owns COUNTER-COMPOSITION for memory — the 'which number is the whole story' genus, different plane. SECOND WITNESS: cetra3/thresher @ `79a87f07f8b898b478bc328da78290a2e51dcac5` (dual MIT / Apache-2.0) — the README's own accounting numbers (9ns one thread vs ~380ns sixteen on the shared counter, ~5ns with the local fold) are the measured counterpart for exactly this reading law: the contention the flame graph under-shows is the delta between those two figures. REGIME: profile reading for any concurrent service — allocator frames under library frames, clone/drop dominance, suspiciously-small malloc shares (check the aliases before believing them), local-bench-vs-production throughput inversions. ANTI-REGIMES: genuinely CPU-bound profiles (the flame graph IS the story); off-CPU profiling already in place (the floor framing is for CPU-only evidence). UPSTREAM: n/a (blog decision content). Fixture b457 f457_r2a: the model aggregator counts an allocator frame ONCE per sample (the nested double-match contributes 1), normalizes a versioned alias to its base name before matching, and reads 0 on a clean set (the loud zero). Plan 441 / Research 474. Batch 457.".to_string();
    PerfRule {
        rule_id: "cpu-flamegraph-allocator-frames-understate-parked-contention".to_string(),
        name,
        category: "measurement-honesty".to_string(),
        buggy_code: r#"// NAIVE: trust the flame graph's malloc share as the cost, at
// the default minwidth, on raw symbol names.
// flamegraph: `inferno-flamegraph --title "profile"` (default
// minwidth clips narrow allocator frames OUT of the picture)
// grep: '^free$' — misses cfree@GLIBC_2.17 entirely.
fn read_profile(flame: &str) -> f64 {
    let total = count_samples(flame);
    let alloc = count_frames(flame, "^free$");
    alloc as f64 / total as f64 // a floor read as the whole story
}"#
        .to_string(),
        fixed_code: r#"// FIXED: --minwidth 0, alias-normalized names, and the
// reading law stated: the CPU share is a FLOOR; park time on
// the contended lock is de-scheduled and invisible. Normalize
// by work (bytes / time) across workloads to see contention.
//   inferno-flamegraph --minwidth 0
//   patterns: ^(malloc|free|realloc|calloc|cfree(@[^ ]+)?)$
fn read_profile(flame: &str) -> ProfileRead {
    let total = count_samples(flame);
    let alloc = count_frames_inclusive_once(flame, ALLOC_PATTERNS);
    ProfileRead {
        inclusive_cpu_floor: alloc as f64 / total as f64,
        note: "CPU share only — parked-on-lock time is de-scheduled \
               and absent; normalize by work across workloads",
    }
}"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

// ---------------------------------------------------------------------------
// R3 — per-op-shared-counter-local-fold-drift-threshold
// ---------------------------------------------------------------------------
#[must_use]
fn r3_per_op_shared_counter_local_fold_drift_threshold() -> PerfRule {
    let name = "a hot per-operation shared counter (allocation accounting, metrics, rate limits — anything every thread touches) queues every thread behind one cache line: keep a per-thread (or per-handle) local count and fold it into the shared total only when it has drifted past a threshold, price the honesty honestly — the total is then approximate by up to threshold-per-holder (flush before exact reads; a hard-limit check reads shared plus the caller's own unreconciled pending, never the shared total alone)".to_string();
    let notes = "DECISION CONTENT, suggestion-only, honestly NotBenchable-by-model UNTIL A CELL EXISTS (benchable-with-fragility left unbenched: the pre-registered protocol for a rendezvoused-thread cell was priced and the fixture ships the ARITHMETIC instead — a noisy wall-clock verdict would demote the law for the box's sake; the optimize-rust rendezvous law binds any future cell; the batch's R1 posture note applies: the counting allocator IS this shape, so a self-bench is self-referential). SOURCE PAIR: the dial9 blog (dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/, POST-ONLY, the incident that motivates the shape — 63% clone-or-drop / 60% malloc-free shares under the serde frames) + cetra3/thresher README ('Memory Accounting') @ `79a87f07f8b898b478bc328da78290a2e51dcac5` (dual MIT / Apache-2.0, T0 re-clone pin; quotes verbatim): 'A single shared counter is the obvious design, and it is what earlier versions of thresher used. The problem is that every thread then writes the same cache line on every allocation, so the threads queue up behind each other. On a 16 core machine, a small allocation and free cost about 9ns with one thread and about 380ns with sixteen. With a local count it stays at about 5ns either way.' + 'each user of the allocator keeps a local count of its own, and only folds it into the shared total once it has drifted by 64KiB in either direction' + the accuracy half stated as the trade: 'The total can lag behind what is really allocated by up to 64KiB for each thread or handle … `get_allocated()` is therefore approximate. Call `flush()` on the allocator or handle first' + the many-small-collections caveat: 'A great many small collections, each on its own handle(), can hide a lot between them. Handles suit a few large collections.' The implementation laws (src/shared.rs at the pin, the unread residue of Research 474's T0b CLOSED by this batch): `RECONCILE_BATCH: usize = 64 * 1024`; the total is SIGNED and may sit transiently negative ('Balances reconcile independently, so the frees of some blocks can arrive before the allocations of those same blocks … Stopping at zero would throw those bytes away and leave the total too high') with the clamp at the READ edge (`clamp(bytes) = bytes.max(0)`); the hard-limit check is `total.saturating_add(pending).saturating_add(size) >= hard_limit` — the caller's OWN pending is included ('the check counts the caller's own unreconciled balance'), the limit 'is not exact' by the same lag; the threshold 'is checked when a local count is folded in, not on every allocation', and it fires ON THE WAY UP through the threshold, never for being above it; a thread exit or handle drop reconciles its balance ('a handle that is dropped, hands over whatever it was still holding'); the SyncHandle's shared balance is `#[repr(align(128))]` so two handles never share a line (the entries_02 padding law applied by the source itself — compose). DEDUP/ADJUDICATIONS: entries_59 `batch-reserve-monotonic-counters-offload-bulk` owns MINTING ranges off a monotonic counter (one bound-checked reservation, workers never re-consult — a different primitive: allocation of ids, not accounting of bytes); entries_02 `align-64-false-sharing` owns the PADDING between adjacent per-thread counters — COMPOSE (this eliminates per-op shared-line writes entirely via the fold; the padding law still governs whatever shared cells remain, and the source's own SyncLocal is the positive instance); `steal-batch-not-per-item` (entries_06) owns DEQUE-HEADER contention amortization by BATCHING the steals — the same amortize-the-shared-line genus on a different primitive, compose both directions; the graphicle 'chunked-counter parallel map' face named in Research 474's T1 was GREPPED at landing HEAD (chunked.*counter / counter.*chunked over the corpus) and has NO landed row to fold onto — recorded dropped-here rather than force-folded (the honest zero); entries_05's partial-budget counter caveats own MEASUREMENT honesty of counters, not the fold. REGIME: allocation accounting, per-op metrics, rate/limit accounting — any counter every worker touches per operation, where a bounded-lag total is acceptable and an exact read is rare. ANTI-REGIMES: exact-per-op totals required (flush per op erases the win); so few writers the line never contends; counters whose reads are as hot as the writes (the lag is the contract, not a bug). UPSTREAM: their landed implementation (present at the pin). Fixture b457 f457_r3a-r3c: the drift law (local folds land within one batch of exact; flush() exact; pending drained), the hard-limit read (shared+pending crosses where shared-alone admits — the bug shape asserted), and the mechanism tamper (the shared-per-op shape writes the line EVERY op; the local shape reconciles rarely — write counts, not nanoseconds). Plan 441 / Research 474. Batch 457.".to_string();
    PerfRule {
        rule_id: "per-op-shared-counter-local-fold-drift-threshold".to_string(),
        name,
        category: "concurrency".to_string(),
        buggy_code: r#"// NAIVE: every op touches the one shared total.
static TOTAL: AtomicIsize = AtomicIsize::new(0);

fn account_op(delta: isize) {
    // Every worker's every op lands on this one cache line:
    // at 16 writers the line ping-pongs between cores and the
    // op costs hundreds of ns instead of single digits.
    TOTAL.fetch_add(delta, Ordering::Relaxed);
}

fn current() -> isize {
    TOTAL.load(Ordering::Relaxed)
}"#
        .to_string(),
        fixed_code: r#"// FIXED: per-worker local counts folded on drift (the thresher
// shape). The total is approximate by <= BATCH per worker until
// flush(); exact reads call flush() first; the limit check reads
// shared + the caller's own pending.
struct Ledger {
    shared: AtomicIsize,
    pending: Cell<isize>,
    batch: isize,
}
impl Ledger {
    fn account(&self, delta: isize) {
        let p = *self.pending.get() + delta;
        if p.abs() >= self.batch {
            // SIGNED fold: frees may arrive before the allocations
            // they match — let the shared total go transiently
            // negative, clamp at the read edge.
            self.shared.fetch_add(p, Ordering::Relaxed);
            *self.pending.get() = 0;
        } else {
            *self.pending.get() = p;
        }
    }
    fn flush(&self) {
        let p = *self.pending.get();
        if p != 0 {
            self.shared.fetch_add(p, Ordering::Relaxed);
            *self.pending.get() = 0;
        }
    }
    fn hard_limit_would_cross(&self, size: isize, limit: isize) -> bool {
        // The caller's own UNRECONCILED pending counts in the check
        // (the source's over_limit law) — shared alone admits too much.
        clamp(self.shared.load(Ordering::Relaxed) + *self.pending.get())
            .saturating_add(size as usize) as isize
            >= limit
    }
}"#
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
