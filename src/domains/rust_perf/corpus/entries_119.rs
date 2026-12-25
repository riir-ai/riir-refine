//! Entries slice — Batch 447 (2026-12-02): the codegraph kernel-transcription
//! REMAINDER (Plan 385, Research 418; colbymchenry/codegraph @
//! `cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81`, MIT; tip == pin at the claim
//! T0 re-clone 2026-12-02 — `rev-list --count pin..HEAD` = 0, merge-base
//! ancestor PASS, NO two-pin diff owed; the R3/R4 quotes re-verified byte-exact
//! at the same sha). The source: a pre-indexed code knowledge graph for AI
//! agents — a napi-rs Rust extraction kernel over tree-sitter plus a TS
//! serving plane whose mechanism files carry the decision content. Prior
//! tranches: R1 `hex-encode-lut-two-chars-not-format-per-byte` landed Batch
//! 371 (`entries_85`, MEASURED `ParetoDominant`); R2
//! `wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve` landed Batch
//! 415 (`entries_102`, with the db/index high-water + busy_timeout-first
//! enrichment). This tranche lands the two staged survivors:
//!
//! - R3 `memory-headroom-cgroup-honest-not-host-counter`
//!   (measurement-honesty — container-honest pool/budget sizing: the MEMORY
//!   term reads the cgroup limit crediting `inactive_file` back, the CPU
//!   term reads the affinity-honest counter, the two compose as
//!   `min(free, cgroup)`; suggestion-only NotBenchable-by-domain)
//!
//! R4 (`unbounded-depth-walker-needs-stack-guard-typed-defer`) routes to the
//! `sec` domain (`CWE-674` `InputValidation`) and lands in `sec/corpus.rs` in
//! the same commit. R5 (`ffi-per-item-marshaling-amortized-flat-rows-arena`)
//! decided DROPPED at authoring per the plan's own `T0`/`T1` grades: the
//! host-boundary axis is contestable (B355 owns the allocator packing law,
//! the `kernel_opt` readback family owns the device axis), and the `T0`
//! unread-row re-read (11-18) yielded no new bounded fix-space beyond the
//! recorded positive instances. The parse-budget candidate
//! (`parse-budget-progress-callback-deadline`, graded B−/C+) decided DROPPED
//! at authoring: the in-call cooperative-cancellation axis is REAL but its
//! Rust shape needs an FFI-parse harness the corpus cannot host honestly,
//! and `entries_55` owns the caller-side deadline half — recorded, never
//! re-landed without a new source.
//!
//! ALL suggestion-only `NotBenchable` `bench_spec: None` (the win metrics
//! are honest accounting + process survival, never latency).

use crate::domains::rust_perf::PerfRule;

pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── R3: memory-headroom-cgroup-honest-not-host-counter ───────────
        PerfRule {
            rule_id: "memory-headroom-cgroup-honest-not-host-counter".to_string(),
            name: "a worker-pool or buffer budget sized inside a container reads the CONTAINER's limits, never the host's counters: the memory headroom is the cgroup limit minus usage with RECLAIMABLE page cache (`inactive_file`) credited back — `max − current` counts cache the kernel reclaims on demand, so a bulk parse that stuffs the cache reads ~57MB free on a 6GB box and silently disables the pool — composed as `min(host_free, cgroup_headroom)`; the parallelism term is the cpuset/affinity-honest counter (`available_parallelism()`), never the host core enumeration — `os.cpus()`/`nproc` sized SIX ~1GB workers inside a 2-CPU cpuset".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"//! ANTI-PATTERN: pool sizing reads the HOST's counters — inside a
//! cgroup, /proc/meminfo's MemFree and host-core enumeration both
//! describe a machine the process does not run on.

use std::fs;

pub fn pool_size(meminfo_free: u64, host_cores: u32) -> u32 {
    // THE DEFECT (memory arm): MemFree/MemAvailable is the HOST's
    // number. On a 6GB-capped container mid-bulk-parse the host may
    // look fine while the cgroup is at its limit — and when the
    // cache IS the usage, a naive host-side subtraction starves the
    // pool instead.
    let headroom = meminfo_free.saturating_sub(512 * 1024 * 1024);
    // THE DEFECT (cpu arm): host cores ignore the cpuset — a 2-CPU
    // quota on an 8-core host sizes 6 workers that peak together
    // and OOM (oom_kill=5, six ~1GB workers at true 8-core
    // concurrency).
    let workers = host_cores.saturating_sub(2).max(2);
    if headroom > workers * 1024 * 1024 * 1024 {
        workers
    } else {
        0
    }
}

pub fn read_memfree() -> u64 {
    fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            s.lines().find_map(|l| l.strip_prefix("MemFree:"))
                .and_then(|v| v.trim().split_whitespace().next()?.parse().ok())
        })
        .unwrap_or(0)
}
"#.to_string(),
            fixed_code: r#"// FIXED: the cgroup limit (v2 `memory.max`, v1 `memory.limit_in_bytes`
// with the ~2^60 no-limit sentinel) minus usage with `inactive_file`
// credited back, composed as min(host_free, cgroup_headroom); the CPU
// term from the affinity-honest counter; every read fails OPEN to null
// and the caller keeps a conservative fallback — never throws.

use std::fs;

fn read_cgroup_bytes(path: &str) -> Option<u64> {
    let raw = fs::read_to_string(path).ok()?;
    let raw = raw.trim();
    if raw == "max" {
        return None;
    }
    raw.parse::<u64>().ok()
}

/// `inactive_file` from a cgroup memory.stat — reclaimable page cache.
fn read_inactive_file(stat_path: &str) -> u64 {
    fs::read_to_string(stat_path).ok().and_then(|s| {
        s.lines().find_map(|l| {
            let v = l.strip_prefix("inactive_file ")?;
            v.trim().parse::<u64>().ok()
        })
    }).unwrap_or(0)
}

/// Headroom under the cgroup limit (v2 then v1), or None when
/// uncontained/unreadable. Reclaimable page cache is CREDITED BACK:
/// `memory.current` counts it as usage, but the kernel reclaims it on
/// demand — after a bulk parse the cache is stuffed with the store's
/// own pages, and the naive `max − current` read 57MB of headroom on
/// a 6GB container and silently disabled the resolver pool.
pub fn cgroup_memory_available() -> Option<u64> {
    if let Some(max) = read_cgroup_bytes("/sys/fs/cgroup/memory.max") {
        let current = read_cgroup_bytes("/sys/fs/cgroup/memory.current").unwrap_or(0);
        let reclaimable = read_inactive_file("/sys/fs/cgroup/memory.stat");
        return Some((max.saturating_sub(current.saturating_sub(reclaimable))).max(0));
    }
    if let Some(limit) = read_cgroup_bytes("/sys/fs/cgroup/memory/memory.limit_in_bytes") {
        // v1 reports "no limit" as a huge sentinel (~PAGE_COUNTER_MAX);
        // anything at or beyond half the address-space-ish range is
        // uncontained.
        if limit < (1u64 << 60) {
            let usage =
                read_cgroup_bytes("/sys/fs/cgroup/memory/memory.usage_in_bytes").unwrap_or(0);
            let reclaimable = read_inactive_file("/sys/fs/cgroup/memory/memory.stat");
            return Some((limit.saturating_sub(usage.saturating_sub(reclaimable))).max(0));
        }
    }
    None
}

/// The budget pool sizing divides: the smaller of host free and the
/// cgroup headroom (when contained). Conservative by construction —
/// every number shrinks as the process itself grows.
pub fn memory_budget_bytes(host_free: u64) -> u64 {
    match cgroup_memory_available() {
        Some(cgroup) => host_free.min(cgroup),
        None => host_free,
    }
}

/// The CPU term: the cpuset/affinity-honest counter, minus one for the
/// persisting main thread, floored at 2, capped at the pool max.
pub fn cpu_term(available_parallelism: usize, pool_max: usize) -> usize {
    available_parallelism.saturating_sub(1).max(2).min(pool_max)
}

pub fn pool_size(available_parallelism: usize, host_free: u64, per_worker: u64) -> u32 {
    let workers = cpu_term(available_parallelism, 4) as u64;
    let budget = memory_budget_bytes(host_free);
    if budget > workers * per_worker {
        workers as u32
    } else {
        0
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the win metric is honest ACCOUNTING — a container a microbench cannot host; the dial9 metric-class annotation, never the pattern-weak class). SOURCE, verbatim at the pin (colbymchenry/codegraph @ cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81, MIT, tip == pin at the claim T0 2026-12-02 — rev-list 0, merge-base ancestor PASS, NO two-pin diff owed; decision-content transcription, original fixtures): src/resolution/memory-budget.ts:14-20 — 'so pool sizing combines a CPU term with the memory headroom this module reports' + the measured incident 'oom_kill=5, six ~1GB workers at true 8-core concurrency' in a 7GB-capped container (memory-budget.ts:17); :52-58 — 'Reclaimable page cache (`inactive_file`) is credited back: `memory.current` counts it as usage, but the kernel reclaims it on demand — after a bulk parse the cache is stuffed with the DB's own pages, and the naive `max − current` read 57MB of headroom on a 6GB container and silently disabled the resolver pool'; :74-76 the v1 sentinel — 'v1 reports \"no limit\" as a huge sentinel (~PAGE_COUNTER_MAX); treat anything at or beyond half the address-space-ish range as uncontained'; :118-121 the composition — 'The budget pool sizing divides: the smaller of system free memory and the cgroup headroom (when contained) ... Conservative by construction — every number shrinks as the process itself grows'; src/resolution/resolver-pool.ts:151-156 — 'CPU term: `availableParallelism` (cpuset/affinity-honest — `os.cpus()` enumerates the host's CPUs and sized SIX workers inside a 2-CPU cpuset, §7a.1's false-premise finding), minus one for the persisting main thread, floored at 2 ... capped at MAX_RESOLVE_WORKERS' + the memory term's per-worker estimate with 30% kept for the main thread (:156-162). The macOS reclaimable-inclusive face (`free + inactive + speculative + purgeable` via vm_stat, memory-budget.ts:87-115 `darwinMemoryAvailable`) is a POSITIVE INSTANCE of entries_70's `macos-pressure-reads-footprint-not-rss` — recorded, never re-landed. The one-log-line disclosure law rides here too (resolver-pool.ts:213-221 — 'a silent null is how §7a.1's diagnostic run hid the memory-term misfire for a whole 25-minute cycle'). ⛔ ADJUDICATIONS (the plan T1 set, all landed in-rule): `discretionary-cache-growth-keys-on-spare-not-available` (entries_26) owns the GROWTH axis (spend growth against spare capacity — a policy choice); THIS owns the CONTAINER-HONESTY axis (which counter to READ at all) — compose on a cgroup-limited cache that sizes from this rule's headroom; entries_37's `/proc/meminfo` host-cache budget (TensorFold checkpoint-reads) carries the same host-counter blindness THIS names — in-rule cross-ref recorded, not a defect claim against the landed rule; `gpu-residency-summed-beyond-process-and-cgroup-accounting` (entries_84) owns the GPU unified-memory footprint SUM (per-fd dedup — a measurement-composition law); THIS owns the LIMIT-side read (memory.max/current + the inactive_file credit) — same genus 'the authoritative counter is not the naive one', different plane, both directions cited; `jemalloc-narenas-scales-with-host-not-cgroup-quota` (entries_100) owns the ALLOCATOR-INTERNALS sizing twin (narenas from the host affinity mask + the observability walk cost) — compose on a container that sizes both; `available_parallelism` is the shared vocabulary of both CPU faces; `macos-pressure-reads-footprint-not-rss` (entries_70) owns the macOS kernel-acted-on counter choice — THIS's darwin face is its positive instance. REGIME: worker pools, resolver/archiver pools, buffer budgets, cache sizing, thread-count knobs — any Docker/K8s Rust service sizing from memory or CPU counters at init. ANTI-REGIME: bare-metal (host counters ARE the cgroup's — the naive form is exact there); uncontained processes with no cgroup (the None arm falls through by construction); read-time budgeting where the caller wants the LIVE number every call (the law governs SIZING-time reads; the credit-back still applies). Detector: none at landing (the cgroup-mount topology is a runtime fact a parse-only pass cannot bind; vocabulary-gated, deferred). Fixture: fixtures/b447_perf_fixtures.rs f447_r3a-r3c (the credit-back flip — the naive arm disables the pool where the credited arm runs it, on one deterministic table; the v1 sentinel arm — 2^60 refuses as uncontained and falls through; the min-composition arm — the cgroup headroom wins the min; the cpu-term arm — host-count sizing vs the affinity-honest counter's math). Plan 385 / Research 418. Batch 447. RIDER (Batch 474 T2 / Plan 452 / Research 486 face 15a — the PRODUCT-FLOOR + MEASURED-NEGATIVE GATE riders, PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT, crates/qwen4-server/src/gpu_engine.rs + adaptive_ecu.rs, quotes verified at the pin): the cgroup-honest sizing carries THREE additions this rule did not name — (1) the HARD PRODUCT FLOOR as a constant: `pub const ENGRAM_SSD_ONLY_MAX_RAM_BYTES: u64 = 32 * 1024 * 1024 * 1024;` (:586, doc 'Hard product floor: hosts with strictly less than 32 GiB RAM MUST use the SSD Engram path (`EngramCachePolicy::TrimHostRss` with `MADV_RANDOM` intact) and never retain/ATS Engram in RAM.') — sizing is not just honest, it GATES a policy class; (2) the min() composition is exactly this rule's law at serving-engine scale: `effective_host_ram_for_engram(host_ram_bytes, cgroup_avail_bytes)` (:594-605) — 'Combines host RAM (`MemTotal`) with any finite Linux cgroup v2 memory headroom so a / containerised process on a 128 GiB host never retains the 20.48 GB Engram table in RAM.' — `(Some(h), Some(c)) => Some(h.min(c))`; the cgroup side (adaptive_ecu.rs:661-706 `read_own_cgroup_v2_available_bytes`) walks ANCESTORS to the tightest bound (`tightest = Some(tightest.map_or(avail, |prev| prev.min(avail)))` over memory.max - memory.current + inactive_file from /proc/self/cgroup up to /sys/fs/cgroup) — the ancestor walk is the addition (a shallow read sees the leaf's limit, not the parent's tighter one); (3) the MEASURED-NEGATIVE opt-in gate: `gpu_ats_engram_enabled_from_env` (:647-651, `QWEN4_GPU_ATS_ENGRAM=1`, parse_default_off_env) — 'Defaults off because random 4 KiB file-backed `mmap` GPU ATS walks across 20.48 GiB stall / GB10 for 4.33-46.47 ms per launch (`12.7%` of total GPU time) vs `<0.08 ms` for CPU / `HotEngramFp8Cache` gather + `dequant_fp8_engram_to_f32`.' — the ATS fast path kept default-OFF with the measured negative printed in its own doc, and the STRICT gate `should_use_gpu_ats_engram` (:632-643) additionally requires the host-page-tables attribute + completed mmap PTE warmup + the retain policy + >= 96 GiB. Compose: the cgroup-honest counter (this rule) is the sizing input; the floor/ancestor/ATS-gate riders are the policy layer it feeds. Count-neutral. Plan 452 T2.3 / Research 486 face 15a. Batch 474 T2 rider. FACE (Batch 563, Plan 577 / Research 584, count-neutral - the pin-gate instance, pin-only-under-full-visibility): ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT, clone .raw/monet) gates core pinning on the SAME honest-visibility law this rule owns (server.rs:359-370 worker_cores verbatim: `let should_pin = count <= cores.len() && available >= cores.len();` - pin only when the worker count fits the VISIBLE core list AND the visible count equals the machine count, i.e. no CPU quota is in play; under a quota the workers stay UNPINNED with the reason in-source (server.rs tests, under_a_cpu_quota_workers_run_unpinned verbatim: \"Pods on one node share its core list, so pins would put them all on the first cores\"), and the default arm pins one worker per AVAILABLE cpu, not per core (by_default_one_worker_runs_per_available_cpu_not_per_core)) - the pin-vs-unpin decision input is this rule available-count law (the cgroup-honest read), the pinning itself is the face; the naming test pair pins the policy. Compose, never merge.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
