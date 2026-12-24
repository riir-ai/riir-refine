//! Batch 466 — the vLLM KV-offload distill pool, Batch 6 (Plan 445;
//! Research 478). NINE rules, `entries_134`, all from ONE source:
//!
//! vllm-project/vllm @ `a43016526` (the verdict pin — T0 re-clone
//! 2026-12-08: the live tip has MOVED to `890899c7` (3 commits since the
//! pin) and ZERO of them touch `vllm/v1/kv_offload`,
//! `vllm/distributed/kv_transfer` or their tests, so the pin stays the
//! quote authority; blobless sparse clone; every quote byte-verified at
//! the pin; Apache-2.0).
//!
//! The Lane A B-tier remainder five + the Lane B B− first tranche (four),
//! ALL suggestion-only `NotBenchable` — no GOAT cells owed by grade
//! (asserted in the plan box; every axis here is a policy/lifecycle/
//! coordination class the Pareto validator cannot host, the dial9/136
//! annotation class). One plan-hint path corrected at T0:
//! `partial-batch-keeps-loaded-prefix-reports-succeeded-count`'s hint
//! said `fs/io.py` + `fs/manager.py` — the real home is
//! `vllm/v1/kv_offload/tiering/fs/manager.py` (`num_succeeded` +
//! `successful_keys`, the load side) + `tiering/manager.py` (the
//! promotion side's `successful_keys = completed_job.successful_keys or
//! ()`); the substance is exact. T0b read the upstream pinning tests for
//! every rule (one+ per rule; two honest no-dedicated-test disclosures
//! live in the `context_notes`: R2's own-stream property and R6's
//! stale-open recovery). NOTHING INVENTED — every quote read at the
//! clone at the pin (`.raw/vllm`).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b466_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the store threshold counts once per request. ───────────
        PerfRule {
            rule_id: "store-threshold-counts-once-per-request".to_string(),
            name: "a store-admission threshold counts each key ONCE PER REQUEST — a retry of a failed offer, or a re-offer after preemption, is not another use of the content, so it must not inflate the key's global count (one request self-admitting past a cross-request-demand threshold) nor re-count its skip".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: the store-admission threshold counts EVERY offer of a
// key — there is no per-request dedup. One request that retries a
// failed offer, or re-offers its keys after preemption (it restarts its
// stores from chunk 0 through the SAME request context), inflates the
// key's count by itself: the request admits its own content past a
// threshold that exists to require cross-request demand, and its skip
// is counted again on every attempt.
#![allow(dead_code)]

use std::collections::HashMap;

struct ManagerBuggy {
    counts: HashMap<u64, u32>,
    store_threshold: u32,
    stores_skipped_in_current_batch: usize,
}

impl ManagerBuggy {
    fn prepare_store(&mut self, keys: &[u64]) -> Vec<u64> {
        let mut admitted = Vec::new();
        for key in keys {
            let c = self.counts.entry(*key).or_insert(0);
            *c += 1; // counts EVERY offer — retries included
            if *c >= self.store_threshold {
                admitted.push(*key);
            } else {
                // Re-counted on every attempt of the same request.
                self.stores_skipped_in_current_batch += 1;
            }
        }
        admitted
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Keys this request has counted toward store_threshold. Each
// counts once per request: a retry of a failed offer, or a re-offer
// after preemption, is not another use of the content.'
// (_RequestCacheAccess.counted_keys docstring). _record_accesses:
// 'Keys in `counted` were counted by an earlier offer of the same
// request: they stay tracked but don't count again.' The gate admits
// only keys whose GLOBAL count reached the threshold; the skip counter
// counts a key once per request (the `elif key not in
// state.counted_keys` arm); the request's counted set is updated with
// the whole offer either way.
#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

struct Manager {
    counts: HashMap<u64, u32>,
    store_threshold: u32,
    stores_skipped_in_current_batch: usize,
}

/// Per-request-context: a NEW request reusing a finished request's id
/// counts again (a fresh counted set).
struct ReqCtx {
    counted_keys: HashSet<u64>,
}

impl Manager {
    fn prepare_store(&mut self, keys: &[u64], ctx: &mut ReqCtx) -> Vec<u64> {
        let mut admitted = Vec::new();
        for key in keys {
            let already_counted = ctx.counted_keys.contains(key);
            if !already_counted {
                *self.counts.entry(*key).or_insert(0) += 1;
            }
            if self.counts[key] >= self.store_threshold {
                admitted.push(*key);
            } else if !already_counted {
                // Counted once per request: the retry's skip is silent.
                self.stores_skipped_in_current_batch += 1;
            }
            ctx.counted_keys.insert(*key);
        }
        admitted
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (admission-policy class — the defect is a request admitting its own content past a cross-request-demand threshold and polluting the skip metric per attempt; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; T0 re-clone 2026-12-08: the live tip has MOVED to 890899c7 — 3 commits — and ZERO of them touch vllm/v1/kv_offload, vllm/distributed/kv_transfer or their tests, so the pin stays the quote authority; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/manager.py:57-59, the _RequestCacheAccess.counted_keys field comment): 'Keys this request has counted toward store_threshold. Each counts once per request: a retry of a failed offer, or a re-offer after preemption, is not another use of the content.' + _record_accesses' docstring (:152-159): 'Record an offer without evicting its tracked candidates. Keys in `counted` were counted by an earlier offer of the same request: they stay tracked but don't count again.' The gate is literal (:364-371): `if self.counts.get(key, 0) >= self.store_threshold: admitted_keys.append(key) elif key not in state.counted_keys: self.stores_skipped_in_current_batch += 1` closed by `state.counted_keys.update(keys)`; the offer partition's comment (:347-349) carries the second half: 'Ready resident chunks are request reuses even if their tracker entry was aged out; the threshold applies only to new store candidates.' THE ATOM: a store-admission threshold asks for CROSS-REQUEST demand — a retry of a failed offer and a re-offer after preemption are the SAME request re-presenting its own content, so counting them lets one request self-admit past the threshold (and re-count its skip, polluting the skip metric); the per-request counted set is the dedup, and a NEW request reusing a finished request's id counts AGAIN (the set is per-request-context, test-pinned — the id is reused, the content use is new). RUST SHAPE: prepare_store takes (&keys, &mut request-counted-set); count only uncounted keys; admit on the global count; skip-count only uncounted keys; update the set with the whole offer. REGIME: admission thresholds over offer streams with retries/preemptions (KV store admission, cache-fill admission, batch-publish gates). ANTI-REGIMES: thresholds keyed per attempt over a stream with no retries (count every offer — nothing repeats); content-addressed re-offers where the payload CHANGED (a changed payload is new content and must recount). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'counted_keys|store_threshold|counts once per' ZERO owners (the entries_84 hits are the throughput-measurement and memory-admission senses — unrelated; gpu_149 is the graph-coverage axis); entries_133 admission-tracker-cap-evicts-unprotected-first-else-skips is the SAME FILE's cap axis (the offer-scoped protection + the counted skip — compose cite, never merge: R7 owns cap-overflow victim choice, THIS owns the admission-COUNT dedup); entries_130 failure-pressure-ema-injection-probe-store-recovery is the failure-signal axis (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_manager.py — test_store_threshold_counts_a_key_once_per_request (:1741, 'A preempted request restarts its stores from chunk 0 and offers its keys again through the same context. Each key counts once per request, so the re-offers must not admit a key that only this request offered, nor count its skip again'), test_store_threshold_does_not_count_retries_of_a_failed_offer (:1699, 'After prepare_store() consumes nothing, the scheduler offers the same keys again. A retry must not admit a key that only one request offered, nor count that key's skip again'), test_store_threshold_does_not_hide_ready_reuse (:1644), test_store_threshold_counts_again_for_a_reused_request_id (:1781). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r1a-r1d (the retry no-double-count + single skip, the preemption re-offer, the reused-id recount, the tamper's one-request self-admission). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the expedited load's own channel. ──────────────────────
        PerfRule {
            rule_id: "expedited-load-own-channel-not-queue-jump".to_string(),
            name: "a priority class of work gets its OWN channel/stream — never a queue-jump ahead of queued regular work in the same channel: a jump reorders the regular queue's FIFO under sustained priority traffic (head-of-line regression, starvation past every sane bound), while a second channel preserves FIFO within each class and the poll/wait/shutdown paths cover all of them".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: priority work "jumps the queue" — inserted at the FRONT
// of the one shared load channel. Under sustained expedited traffic the
// regular loads' head-of-line position regresses indefinitely: every
// new expedited load lands ahead of them, FIFO fairness within the
// regular class is gone, and a regular load can starve past every sane
// bound.
#![allow(dead_code)]

use std::collections::VecDeque;

struct Job {
    id: u64,
    expedited: bool,
}

struct WorkerBuggy {
    load_queue: VecDeque<Job>,
}

impl WorkerBuggy {
    fn submit_load(&mut self, job: Job) {
        if job.expedited {
            // Queue jump: priority = cut ahead of queued regular work.
            self.load_queue.push_front(job);
        } else {
            self.load_queue.push_back(job);
        }
    }
    fn poll(&mut self) -> Option<u64> {
        self.load_queue.pop_front().map(|j| j.id)
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'Own stream, so expedited loads do not queue behind regular
// loads.' (cpu/worker.py:847, over _expedited_load_handler — a THIRD
// handler beside store + load, each with its own CUDA stream). The
// priority class queues behind OTHER EXPEDITED LOADS ONLY; regular
// loads keep their FIFO order untouched; submit_load dispatches by the
// expedited flag, and get_finished/wait/shutdown cover all three
// channels (the wiring the shutdown-order test pins).
#![allow(dead_code)]

use std::collections::VecDeque;

struct Job {
    id: u64,
    expedited: bool,
}

struct Handler {
    queue: VecDeque<u64>,
}

impl Handler {
    fn submit(&mut self, id: u64) {
        self.queue.push_back(id);
    }
    fn get_finished(&mut self) -> Option<u64> {
        self.queue.pop_front()
    }
    fn len(&self) -> usize {
        self.queue.len()
    }
}

struct Worker {
    store: Handler,
    load: Handler,
    /// Own channel — expedited never queues behind regular loads.
    expedited_load: Handler,
}

impl Worker {
    fn submit_load(&mut self, job: Job) {
        if job.expedited {
            self.expedited_load.submit(job.id);
        } else {
            self.load.submit(job.id);
        }
    }
    /// Drain every channel: both classes progress, neither starves.
    fn poll(&mut self) -> Vec<u64> {
        let mut done = Vec::new();
        for h in [&mut self.store, &mut self.load, &mut self.expedited_load] {
            if let Some(id) = h.get_finished() {
                done.push(id);
            }
        }
        done
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (fairness/liveness class — the defect is a regular load starving under sustained priority traffic via head-of-line regression in one shared queue; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/worker.py:845-848): `self._store_handler = make_handler(device_to_cpu=True)` / `self._load_handler = make_handler(device_to_cpu=False)` / '# Own stream, so expedited loads do not queue behind regular loads.' / `self._expedited_load_handler = make_handler(device_to_cpu=False)`; the dispatch (:911-916): `handler = self._expedited_load_handler if expedited else self._load_handler`; and get_finished/wait/shutdown iterate all three (:920-950) — the lifecycle wiring the shutdown-order test pins (calls == ['store', 'load', 'expedited_load', 'region']). THE ATOM: queue-jumping confuses PRIORITY with ORDER — inserting ahead of queued work reorders the regular class's FIFO every time priority arrives, so under sustained priority traffic a regular load's completion regresses indefinitely (starvation is structural, not incidental); a second channel gives the priority class its own FIFO (it still waits behind other expedited work — priority is a CLASS, not a cut) while the drain loop covers every channel, so neither class starves the other. RUST SHAPE: one handler per class (own stream/queue), submit dispatches by flag, poll/wait/shutdown iterate all handlers. REGIME: mixed-priority work over async channels (device transfer streams, IO request lanes, job queues with expedite flags, any scheduler with a priority class over FIFO work). ANTI-REGIMES: genuinely single-consumer queues with no competing class (one queue is simpler); priority expressed as a bounded reservation (a reserved slice per tick — the fair-share alternative, cite never merge); overflow-path urgent parking where the queue is being DRAINED anyway (entries_118's front-of-SQ arm — the contrast arm, see DEDUP). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'expedited|own stream|queue jump|own channel|second stream' ZERO owners (the 'priority' rule-id hits are autotune candidate ordering + seed scaling — unrelated); entries_118 sq-overflow-lane-drains-before-next-submit is the POLARITY contrast (the io_uring overflow's urgent arm parks at the FRONT — legal there because the SQ is drained before the next push, a bounded overflow path, never a sustained-class channel; compose cite); entries_132 tier-poll-thread-bounded-lock-yield-never-exit is the bounded-hold sibling on the other side of a shared resource (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_worker.py — test_worker_shutdown_releases_region_and_runs_both_handlers (:147, extended to all three handlers at :160-184: `calls == ['store', 'load', 'expedited_load', 'region']` — the wiring pin), :235/:500/:521 the expedited handler mock wiring. HONEST NO-DEDICATED-TEST DISCLOSURE: no upstream test pins the own-stream property itself (no test submits mixed loads and asserts channel separation) — the property lives in the construction comment + the three-handler structure; the wiring tests pin the third handler's existence and lifecycle. UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r2a-r2d (the own-channel separation with FIFO intact, both-classes-progress under sustained priority, wait/shutdown coverage, the tamper's head-of-line starvation). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the partial batch keeps its loaded prefix. ─────────────
        PerfRule {
            rule_id: "partial-batch-keeps-loaded-prefix-reports-succeeded-count".to_string(),
            name: "a batched load that hits a bad block STOPS at it and reports how many loaded before it — the loaded prefix is KEPT (completed into the primary tier via successful_keys) and only the bad block and its tail are marked a miss for recompute; failing the whole batch discards work already paid for".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE DEFECT: a batched load that hits one bad block fails the WHOLE
// job — every block, including the ones that loaded fine before the
// failure, is marked a miss and recomputed. Work already paid for is
// discarded, and the promotion into the primary tier keeps nothing.
#![allow(dead_code)]

use std::collections::HashSet;

struct JobResultBuggy {
    success: bool,
    successful_keys: Option<Vec<u64>>,
}

struct FsTierBuggy {
    bad_blocks: HashSet<u64>,
    primary: HashSet<u64>,
}

impl FsTierBuggy {
    fn load_batch(&self, keys: &[u64]) -> JobResultBuggy {
        for key in keys {
            if self.bad_blocks.contains(key) {
                // One bad block poisons the whole batch.
                return JobResultBuggy { success: false, successful_keys: None };
            }
        }
        JobResultBuggy { success: true, successful_keys: Some(keys.to_vec()) }
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'A batched load stops at the first bad block and reports how
// many loaded before it. Those earlier blocks are kept in the primary
// tier (reported via successful_keys); only this block and the ones
// after it are marked a miss and recomputed.' (tiering/fs/manager.py).
// The tier manager consumes the prefix on the FAILED job:
// `successful_keys = completed_job.successful_keys or ()` — pinned by
// an assert that the report is a subset of the offered keys ('reported
// unknown successful keys') — and recomputes only
// `failed_keys = set(transfer_job.keys) - set(successful_keys)`.
#![allow(dead_code)]

use std::collections::HashSet;

struct JobResult {
    success: bool,
    successful_keys: Option<Vec<u64>>,
}

struct FsTier {
    bad_blocks: HashSet<u64>,
    primary: HashSet<u64>,
}

impl FsTier {
    fn load_batch(&mut self, keys: &[u64]) -> JobResult {
        let mut num_succeeded = 0usize;
        for key in keys {
            if self.bad_blocks.contains(key) {
                break; // stops AT the first bad block
            }
            num_succeeded += 1;
        }
        let successful = &keys[..num_succeeded];
        // The prefix is KEPT in the primary tier.
        self.primary.extend(successful.iter().copied());
        JobResult {
            success: num_succeeded == keys.len(),
            successful_keys: if successful.is_empty() {
                None
            } else {
                Some(successful.to_vec())
            },
        }
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (waste/correctness class — the defect is a whole-batch failure discarding the already-paid prefix and recomputing good blocks; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). PATH CORRECTION (T0, disclosed): the plan hint said `fs/io.py num_succeeded` + `fs/manager.py successful_keys` — the real home is vllm/v1/kv_offload/tiering/fs/manager.py (`num_succeeded = self._load_progress.pop(job_id, 0)`, `successful = load_keys[:num_succeeded]`, `failed = load_keys[num_succeeded:]`, `self._lookup_manager.mark_miss(failed)`, the JobResult with `successful_keys=tuple(successful) if successful else None` and `success=False`) + tiering/manager.py:742-748 (the promotion side: `if completed_job.success: successful_keys = transfer_job.keys else: successful_keys = completed_job.successful_keys or ()` under the assert `set(transfer_job.keys).issuperset(successful_keys)` — 'reported unknown successful keys'). THE LAW, verbatim at the pin (tiering/fs/manager.py:317-320): 'A batched load stops at the first bad block and reports how many loaded before it. Those earlier blocks are kept in the primary tier (reported via successful_keys); only this block and the ones after it are marked a miss and recomputed.' THE ATOM: a batch is a TRANSPORT unit, never an atomicity unit — the blocks that loaded before the failure are real work in the primary tier, and the honest report is (success=False, successful_keys=prefix) so the consumer keeps the prefix and recomputes ONLY the failed tail; an all-or-nothing batch converts one bad block into recomputing every good block (measured upstream incident #50321 — the test's own citation), and an UNREPORTED prefix (fail with no successful_keys) is the same waste one layer down: the manager cannot keep what it is never told. The superset assert is the report's validity gate — a prefix naming keys the job never offered is a broken report, refused loud. RUST SHAPE: the loader walks until the first bad block, keeps + reports the prefix, marks the tail a miss; the manager splits offered keys into kept (reported) vs failed (recompute) under a subset assert. REGIME: batched IO with per-item failure (batched loads/promotions, multi-file transfers, chunked fetches feeding a cache or tier). ANTI-REGIMES: batches whose consumer genuinely cannot consume a prefix (a single atomic record); stores (not loads) — a partial STORE needs the store-side cursor law, a different axis; zero-tolerance integrity surfaces (a corrupt byte poisons the batch — the torn-tail taxonomy's FATAL class, cite never merge). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'num_succeeded|successful_keys|partial load|loaded prefix|first bad block|keeps loaded' ZERO owners (gpu_24's partial-loads hit is the headroom-check axis; gpu_111 is the drain-first completion law); entries_80 tolerated-tail-taxonomy-active-only-integrity-tolerance is the tail-tolerance family kin (the FOUR-REGIME read taxonomy — compose cite: that owns which tails a reader TOLERATES, THIS owns keeping + REPORTING the loaded prefix on a failed batch); entries_129 failed-transfer-release-deferred-behind-quiescence-event is the failure-release axis (cited); the store-side sibling (store-cursor-partial-acceptance-resume, retry cut at the FIRST declined chunk) is staged for a future batch — never folded here. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_fs_tier.py — test_batched_partial_load_failure_keeps_loaded_blocks (:970, 'A batched promotion stops at the first bad block and reports how many loaded before it (#50321). Corrupt the LAST block: the earlier blocks load fine, so the job reports successful_keys for them and marks only the failed tail a miss. The earlier keys stay HIT — including for the same request — while the corrupt block stays a MISS' — asserts successful_keys == (key(1), key(2))), test_multi_block_job_partial_failure (:566); tests/v1/kv_offload/tiering/test_tiering_offloading.py — test_failed_promotion_keeps_only_successful_chunks (:1254) + test_partial_primary_store_cascades_each_resident_key_once (:1654). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r3a-r3d (the prefix report + HIT/MISS split, the promotion keeps the prefix, the empty-prefix full failure, the tamper's discarded good blocks). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466. TYPED-TRUNCATION FACE (Batch 488, Plan 467 / Research 500, count-neutral — the same law's REASON-TOKEN axis verified live at joshrotenberg/cratesio-mcp @ `025b7bdf` src/tools/dependency_tree.rs): the walk's partial result carries a TYPED `TruncationReason` (CrateCap / TimeBudget / VersionLookupFailed — stable tokens for the structured output, `as_str`) + a reader-facing `note()` per reason (the TimeBudget note names the RESUME path: 'Resolved crates are cached, so asking again returns more of the tree; a smaller max_depth returns a complete one') + the stop discipline 'Resolve the level we already paid for, then stop' (the level in flight is resolved before the break). The B447 SPACE-vs-TIME cross-ref stands: B447 discards untrusted partials; this returns TRUSTED, typed, resumable ones — opposite fix-spaces, compose both directions. THE PLAIN-STRING CAVEAT verified live too: the reason rides `Option<String>` rather than a tagged enum — 'an enum-shaped output schema took the whole tools/list down once already (#164)' — the typed token is the VALUE, the wire shape stays plain.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — registration chunked at the driver limit, worth-it gate.
        PerfRule {
            rule_id: "slot-registration-chunked-at-driver-limit-worth-it-gate".to_string(),
            name: "host-memory (pin) registration is chunked at the driver's limit cap with row-aligned boundaries, and the finer per-slot layout is taken ONLY when it actually saves at least the per-row savings floor (the worth-it gate — per-call overhead must amortize); otherwise the whole-region path is kept and its reason logged, and a failed chunk rolls the region back to pageable".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE DEFECT: host-memory registration ignores the driver's limit —
// the whole (multi-hundred-GiB) region goes to register_host in ONE
// call, which the driver refuses past its cap, so NOTHING is pinned.
// And when the per-worker-slot layout is requested it is taken
// unconditionally: per-row calls whose per-row savings are smaller than
// the per-call overhead cost more calls than they save.
#![allow(dead_code)]

/// The driver's registration cap.
const DRIVER_MAX: usize = 64 * 1024 * 1024 * 1024;

struct RegistrarBuggy {
    calls: Vec<(usize, usize)>,
}

impl RegistrarBuggy {
    fn register_host(&mut self, ptr: usize, size: usize) -> bool {
        if size > DRIVER_MAX {
            return false; // the driver refuses past its cap
        }
        self.calls.push((ptr, size));
        true
    }
}

struct RegionBuggy {
    base: usize,
    total: usize,
}

fn pin_buggy(reg: &mut RegistrarBuggy, region: &RegionBuggy) -> bool {
    // One call for the whole region — refused past the cap.
    reg.register_host(region.base, region.total)
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: '# Bound registration size to avoid driver limits on large
// host allocations.' (MAX_HOST_REGISTER_CHUNK_BYTES = 64 GiB) +
// '# Amortize per-call overhead with the bytes not registered in each
// row.' (MIN_HOST_REGISTER_SAVED_BYTES = 3 MiB). 'Chunks end on
// block-row boundaries, which are page aligned, so neither the driver's
// page rounding nor any single block transfer straddles two
// registrations.' The slot layout is taken ONLY when
// `stride - slot >= min_savings` (the worth-it gate; otherwise the
// whole-region path logs its reason: 'less than {min_savings} bytes
// saved per row'), and 'Register, drain and roll back through the same
// helper, so a failed chunk leaves neither a pending error nor a partly
// pinned region.'
#![allow(dead_code)]

/// Bound registration size: the driver's limit on large host allocations.
const MAX_CHUNK: usize = 64 * 1024 * 1024 * 1024;
/// Amortize per-call overhead: the bytes not registered in each row.
const MIN_SAVED: usize = 3 * 1024 * 1024;

struct Registrar {
    calls: Vec<(usize, usize)>,
    unregister: Vec<(usize, usize)>,
}

impl Registrar {
    fn register_host(&mut self, ptr: usize, size: usize) -> bool {
        if size > MAX_CHUNK {
            return false;
        }
        self.calls.push((ptr, size));
        true
    }
}

struct Region {
    base: usize,
    total: usize,
    row_stride: usize,
    slot: usize,
}

fn pin(region: &Region, reg: &mut Registrar) -> bool {
    let mut registered: Vec<(usize, usize)> = Vec::new();
    // The worth-it gate: per-slot only when the per-row savings amortize.
    if region.row_stride > region.slot && region.row_stride - region.slot >= MIN_SAVED {
        for off in (0..region.total).step_by(region.row_stride) {
            let addr = region.base + off + region.slot;
            let size = region.row_stride - region.slot;
            if !reg.register_host(addr, size) {
                // Rollback: nothing partly pinned.
                for (p, s) in registered.drain(..) {
                    reg.unregister.push((p, s));
                }
                return false;
            }
            registered.push((addr, size));
        }
        return true;
    }
    // Below the floor: whole-region ROW-ALIGNED chunks.
    let rows_per_chunk = (MAX_CHUNK / region.row_stride).max(1);
    let chunk = rows_per_chunk * region.row_stride;
    let mut off = 0;
    while off < region.total {
        let size = chunk.min(region.total - off);
        let addr = region.base + off;
        if !reg.register_host(addr, size) {
            for (p, s) in registered.drain(..) {
                reg.unregister.push((p, s));
            }
            return false;
        }
        registered.push((addr, size));
        off += chunk;
    }
    true
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (driver-limit + overhead-amortization class — the defect is a registration the driver refuses wholesale or a fine-grained layout whose per-call cost exceeds its savings; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). NOTE (the Batch-5 T0 hint carried a '4 GiB' figure for this candidate — ABSENT at the pin; the real constants are the two named ones). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/worker.py:173-177): '# Bound registration size to avoid driver limits on large host allocations.' / `MAX_HOST_REGISTER_CHUNK_BYTES = 64 * 1024**3` / '# Amortize per-call overhead with the bytes not registered in each row.' / `MIN_HOST_REGISTER_SAVED_BYTES = 3 * 1024**2`; pin_mmap_region's docstring (:181-190): 'Register row-aligned chunks or this worker's slots, rolling back on failure or when should_stop() turns true. pace > 0 sleeps that multiple of each registration's duration after it: back-to-back registrations hold a CUDA driver lock that starves other threads' CUDA calls, which stalls serving while this runs in the background.'; the alignment (:224-226): 'Chunks end on block-row boundaries, which are page aligned, so neither the driver's page rounding nor any single block transfer straddles two registrations.'; the gate (:239-256): `min_savings = max(page, MIN_HOST_REGISTER_SAVED_BYTES)` + the slot path taken ONLY under `worker_slot_only and region.rank is not None and stride - slot >= min_savings`, else the whole-region path logs WHICH reason ('whole-region layout requested' / 'no worker rank' / f'less than {min_savings} bytes saved per row'); the rollback (:246-248): 'Register, drain and roll back through the same helper, so a failed chunk leaves neither a pending error nor a partly pinned region.' THE ATOM: a pin registration is bounded by TWO floors in opposite directions — a CAP (the driver refuses allocations past its limit, so one whole-region call is all-or-nothing failure) and a FLOOR (a finer layout pays per-call driver-lock overhead, so splitting when the per-unit saving is under the floor costs more than it saves); the honest posture chunks at the cap with alignment (no straddling), takes the fine layout only past the savings floor, logs the reason it did not, and rolls back atomically. RUST SHAPE: row-aligned chunk ranges from max_chunk // row_stride; the worth-it gate on stride - slot; a registered-list rollback on any failure. REGIME: driver-bounded bulk registrations (cudaHostRegister pinning, DMA buffer registration, RDMA memory regions, any cap-limited bulk handle registration with a finer layout option). ANTI-REGIMES: registrations with no driver cap (split for nothing); fine layouts whose per-unit saving dwarfs call overhead (no floor to gate); rollback-free paths that tolerate partly-pinned regions (a different, wrong contract). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'register_host|driver limit|chunk registration|min_savings|host register' ZERO owners on this axis (the 'register' rule-id hits are ABI register-class, transposed-weight GEMV register blocking, and provenance pins — unrelated); kernel_opt gpu_175 few-outputs-split-second-pass-break-even is the break-even-floor kin (the split admission's ≥N-second-pass floor — compose cite: that owns a parallelism split's break-even, THIS owns a registration layout's savings floor); entries_06 bounded-batch-buffer-pool carries the registered-arena POSIX fallback face (the RL_MEMLOCK family — cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_shared_offload_region.py — test_pin_mmap_region_selects_by_savings_not_row_count (:1226, 'Small savings favor whole-region calls; large row counts do not disable slots' — the worth-it gate pinned from both sides), test_pin_mmap_region_paces_and_caps_chunks (:1161, 'max_chunk_bytes caps chunks at whole rows'), test_pin_mmap_region_failure_leaves_region_pageable (:1272, the rollback at fail_at 0/1/2), test_pin_mmap_region_stop_leaves_region_pageable (:1294), test_cleanup_unregisters_every_pinned_chunk (:1103), test_pin_mmap_region_worker_slot_only_registers_own_slots (:1177). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r4a-r4d (the row-aligned cap chunking, the worth-it gate both directions, the failed-chunk rollback, the tamper's whole-region refusal). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the orphan in-flight lookup retained until drained. ────
        PerfRule {
            rule_id: "orphan-inflight-lookup-retained-until-drained-store-drops".to_string(),
            name: "an in-flight lookup whose every requesting request has ended is RETAINED until its result drains — a new request with the same key joins and shares the probe instead of paying a second backend probe — but a successful store drops such an orphan at once (ground truth supersedes the pending probe)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: a request ending mid-lookup drops its in-flight probe
// state at cleanup — the backend probe is STILL RUNNING, but its state
// is thrown away, so the next request with the same key pays a second
// backend probe and the first result lands into nothing. The opposite
// defect is just as real: an orphan never re-checked against a store —
// when the store's ground truth lands, the stale pending probe keeps
// the next reader waiting instead of reading the HIT.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, PartialEq, Debug)]
enum Verdict {
    Pending,
    Hit,
    Miss,
}

struct LookupBuggy {
    backend_probes: usize,
    state: HashMap<u64, Verdict>,
}

impl LookupBuggy {
    fn cleanup(&mut self, key: u64) {
        // Drops the in-flight state while the backend probe still runs.
        self.state.remove(&key);
    }
    fn join(&mut self, key: u64) -> Verdict {
        // No retained state to share: a second backend probe is paid.
        self.backend_probes += 1;
        Verdict::Pending
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'In-flight lookups with no remaining request references are
// retained until their results are drained, allowing new requests to
// share the same probe; a successful store drops such an orphan instead
// (see mark_present()).' (async_lookup.py module doc). Cleanup keeps
// the probe (the request id is removed, the probe stays); a joiner
// shares it (one backend probe per key-generation); a store drops the
// orphan at once — the pending verdict is superseded by ground truth.
#![allow(dead_code)]

use std::collections::{HashMap, HashSet};

#[derive(Clone, PartialEq, Debug)]
enum Verdict {
    Pending,
    Hit,
    Miss,
}

struct Probe {
    request_ids: HashSet<&'static str>,
    result: Option<Verdict>,
}

struct LookupManager {
    backend_probes: usize,
    state: HashMap<u64, Probe>,
}

impl LookupManager {
    fn lookup(&mut self, key: u64, req: &'static str) -> Verdict {
        match self.state.get_mut(&key) {
            Some(p) => {
                p.request_ids.insert(req);
                p.result.clone().unwrap_or(Verdict::Pending)
            }
            None => {
                self.backend_probes += 1; // one probe per key-generation
                self.state.insert(
                    key,
                    Probe { request_ids: HashSet::from([req]), result: None },
                );
                Verdict::Pending
            }
        }
    }
    fn cleanup(&mut self, key: u64, req: &'static str) {
        if let Some(p) = self.state.get_mut(&key) {
            p.request_ids.remove(req);
            // RETAINED: no request ids left, the probe stays until drained.
        } else {
            self.state.remove(&key);
        }
    }
    fn drain(&mut self, key: u64, verdict: Verdict) {
        if let Some(p) = self.state.get_mut(&key) {
            p.result = Some(verdict);
        }
    }
    fn mark_present(&mut self, key: u64) {
        // A successful store drops the orphan: ground truth arrived.
        self.state.remove(&key);
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (probe-lifecycle class — the defect is a duplicate backend probe paid after a cleanup-drop, or ground truth masked behind a stale pending probe; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/async_lookup.py:33-35, the module doc): 'In-flight lookups with no remaining request references are retained until their results are drained, allowing new requests to share the same probe; a successful store drops such an orphan instead (see mark_present()).' THE ATOM: an in-flight probe is shared STATE with two exits — the DRAIN (its result lands: whoever holds the key reads it) and the STORE (ground truth arrives and makes the probe's question moot: the orphan is dropped NOW, never kept until a drain that would answer a question the store already answered); cleanup removes the REQUEST, never the PROBE — dropping the probe at cleanup throws away a backend call that is still running and makes the next joiner pay a second one. RUST SHAPE: the probe carries its request-id set + result slot; cleanup removes ids and keeps the entry; join inserts ids and reads the pending verdict; mark_present removes the entry; drain fills the result. REGIME: async batched lookups with request-scoped owners (KV prefix probes, dedup caches, single-flight key probes with request lifecycle). ANTI-REGIMES: probes with no reuse expectation (a per-request probe dies with its request — retention is pure leak); stores that cannot pre-empt the probe's question (no ground-truth source); keys where a stale verdict is harmless. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'orphan|in-flight state|retained until|probe reus' ZERO owners on the probe-lifecycle axis (entries_39's 'in-flight state will restore' is the teardown second-witness axis — adjacent-distinct); entries_83 singleflight-identical-work-per-content-key is the probe-SHARING half (one elected probe per key — compose cite: that owns the leader election, THIS owns the orphan's retention-until-drain + store-drop exits); entries_133 poll-completions-before-lookup-or-eviction is the freshness half (drain before deciding — compose cite); entries_69 raw-bytes-with-hit-backfill-once is the tiered-hit read axis (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/test_async_lookup.py — test_store_drops_orphaned_in_flight_state (:496, 'A store must not retain an in-flight state after its request ended' — cleanup leaves `key in mgr._lookup_state` with empty request_ids, then `mark_present` drops it), test_cleanup_reuses_in_flight_probe (:244, 'A replacement request shares the in-flight probe and its verdict'), test_unclaimed_probe_reclaimed_without_lookup (:284, the reclaim posture at shutdown), test_cleanup_preserves_shared_entries (:226). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r5a-r5d (the retain + share one-probe, the store drops the orphan, the drain resolves for the joiner, the tamper's duplicate backend probe). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the step-scoped exclusion region. ──────────────────────
        PerfRule {
            rule_id: "step-scoped-exclusion-region".to_string(),
            name: "a manager whose methods take no lock of their own gets its exclusion boundary at the CALLER — ONE step-scoped region spanning the scheduler step's manager-touching hooks (opened by the first, closed at the end of the step's meta build), because the step's decisions chain (lookup HIT -> alloc pin -> store evict) must observe one consistent state; hooks outside the step take short regions so the manager is free while the model runs, and a hook finding the region open recovers the stale-open instead of deadlocking".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: each manager hook takes and releases the lock around
// ITSELF. The step's decisions chain — the lookup establishes HITs that
// the alloc later pins with prepare_load, and prepare_store evicts
// after both — and releasing BETWEEN the hooks lets the tier-poll
// thread evict a block the step already treated as present: the pin
// lands on a stale premise and the step's store evicts under it.
#![allow(dead_code)]

use std::collections::HashSet;

struct World {
    present: HashSet<u64>,
    region_open: bool,
    polls_blocked: usize,
}

impl World {
    /// The tier-poll thread's eviction.
    fn poll_evict(&mut self, key: u64) -> bool {
        if self.region_open {
            self.polls_blocked += 1; // waits: the region holds the manager
            return false;
        }
        self.present.remove(&key)
    }
    fn step_buggy(&mut self, key: u64) -> bool {
        self.region_open = true;
        let hit = self.present.contains(&key); // lookup: HIT established
        self.region_open = false; // released BETWEEN hooks
        self.poll_evict(key); // the poll thread slips in and evicts
        self.region_open = true;
        let pinned = self.present.contains(&key); // pin: stale premise
        self.region_open = false;
        hit && pinned
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'schedule() holds one region for the whole step: opened by
// the first manager-touching hook and closed at the end of
// build_connector_meta. That span is required, not tidiness --
// get_num_new_matched_tokens establishes lookup() HITs that
// update_state_after_alloc later pins with prepare_load(), and
// prepare_store() evicts after both. Releasing between them would let
// another thread evict a block the step already treated as present.'
// '_acquire_step(): Open the step-scoped region. Idempotent within a
// step.' The stale-open recovery (_manager_locked): 'finding the region
// open here means a previous schedule() raised between _acquire_step()
// and the release in build_connector_meta. Recover instead of
// deadlocking.' Hooks outside schedule() 'use a short region instead,
// so the manager is free while the engine runs the model.'
#![allow(dead_code)]

use std::collections::HashSet;

struct World {
    present: HashSet<u64>,
    region_open: bool,
    polls_blocked: usize,
}

impl World {
    fn poll_evict(&mut self, key: u64) -> bool {
        if self.region_open {
            self.polls_blocked += 1;
            return false;
        }
        self.present.remove(&key)
    }
    /// The step: ONE region spans lookup -> pin -> store.
    fn step(&mut self, key: u64) -> bool {
        self.region_open = true; // acquire (idempotent if already open)
        let hit = self.present.contains(&key);
        // The pin reads the SAME region: the poll thread cannot have
        // evicted between the hooks.
        let pinned = hit;
        let stored = pinned && self.present.contains(&key);
        self.region_open = false; // release at end of build_connector_meta
        stored
    }
    /// An out-of-step hook: a SHORT region around itself only.
    fn short_hook(&mut self, key: u64) -> bool {
        self.region_open = true;
        let seen = self.present.contains(&key);
        self.region_open = false;
        seen
    }
    /// The stale-open recovery: a hook finding the region open means a
    /// previous step raised mid-region — release it, never deadlock.
    fn recover_stale_open(&mut self) -> bool {
        if self.region_open {
            self.region_open = false; // released + logged upstream
            return true;
        }
        false
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (coordination/exclusion class — the defect is a chained decision sequence reading one manager state across separately-locked hooks and losing a block between them; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/scheduler.py:401-421, the Manager exclusion block): 'The manager is entered from the scheduler thread and, for managers that run one, from a tier-poll thread. Manager methods never take their own lock, so the exclusion boundary lives here. manager.lock may be a no-op for a manager that needs no exclusion; it is entered regardless. schedule() holds one region for the whole step: opened by the first manager-touching hook and closed at the end of build_connector_meta. That span is required, not tidiness -- get_num_new_matched_tokens establishes lookup() HITs that update_state_after_alloc later pins with prepare_load(), and prepare_store() evicts after both. Releasing between them would let another thread evict a block the step already treated as present. Hooks outside schedule() use a short region instead, so the manager is free while the engine runs the model. The step region outlives any single call, so it cannot be a with-block; an ExitStack carries the entered lock from open to close instead.' + _acquire_step (:424-430): 'Open the step-scoped region. Idempotent within a step.' + the stale-open recovery (:437-455): 'None of these hooks can legitimately run inside the step-scoped region: on_new_request comes from add_request, the rest from output processing or a client RPC. So finding the region open here means a previous schedule() raised between _acquire_step() and the release in build_connector_meta. Recover instead of deadlocking.' + the second pin comment (:1259-1260): 'prepare_load() below pins keys that get_num_new_matched_tokens() already saw as HIT, so both must sit inside the same region.' THE ATOM: exclusion SCOPE must match DECISION CHAIN length — the step's three hooks are one DECISION (the HIT the lookup establishes is the premise the pin and the store consume), so per-hook locking is per-FRAGMENT locking: each fragment is consistent but the chain reads a manager another thread mutated between fragments; the caller-held step region (idempotent acquire, closed at the step's end, ExitStack-carried because it outlives any single call) makes the chain atomic, while hooks OUTSIDE the step keep short regions so the model run — the only window the other thread gets — stays free. RUST SHAPE: a region-open flag (or ExitStack guard) on the scheduler; acquire idempotent; release at meta-build end; out-of-step hooks take short regions; a stale-open recovery releases + logs instead of deadlocking. REGIME: caller-locked managers whose consumers chain decisions across multiple hooks within one scheduler step (KV connector schedulers, external cache managers, any no-internal-lock manager behind a step-driven driver). ANTI-REGIMES: managers that lock internally per method (the boundary already exists — a second region double-locks); single-hook steps (nothing to chain); read-only hooks with no cross-hook premise. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'step region|exclusion region|ExitStack|same region|prepare_load' ZERO owners on the region-span axis (entries_132's hit is the joiner-failure context; gpu_31 is the read-ahead duplication axis); entries_74 caller-exclusive-lock-asserted-never-taken is the held-window VERIFICATION kin (compose cite, per the research's own adjudication: that verifies a caller-held window is held, THIS spans one across a chain); entries_132 tier-poll-thread-bounded-lock-yield-never-exit is the poll thread's side of the same exclusion (the bounded hold that yields — compose cite); sec egress-clients-built-at-one-construction-site is the boundary-PLACEMENT genus kin (the enforcement lives at the one site that spans the uses — cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_step_releases_the_manager_before_the_model_runs (:3136, 'The step-scoped region must close when build_connector_meta returns. Everything after it -- the model future above all -- runs with the manager free, which is the only window another thread has to use it.' — asserts _step_region is None and lock enter count == exit count) + the on_schedule_end-last-call window test above it (:3130 assert). HONEST NO-DEDICATED-TEST DISCLOSURE: the stale-open recovery has no dedicated test — the law lives in _manager_locked's docstring (the recover-instead-of-deadlock comment quoted above). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r6a-r6d (the one-region chain, the poll blocked mid-step, the short out-of-step hook, the tamper's evicted-between-hooks stale premise). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R7 — the transient source's store is single-shot. ───────────
        PerfRule {
            rule_id: "transient-source-store-single-shot".to_string(),
            name: "a store offer backed by a TRANSIENT source (a CoW hand-off whose source blocks are freed when the step ends) is single-shot — keys the manager declines or leaves are recorded as an allocation failure and NEVER re-offered (re-offering reads freed memory); durable-source triggers re-offer on the later step instead, and the allocation-failure metric counts those attempts".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: keys a hand-off offer leaves (keys_to_retry) are put
// back on the trigger list and offered AGAIN on the next step. But a
// hand-off's source blocks are freed when the step ends — the re-offer
// reads memory nobody owns.
#![allow(dead_code)]

use std::collections::HashMap;

struct SinkBuggy {
    source_alive: HashMap<u64, bool>,
    offers: usize,
    freed_reads: usize,
}

impl SinkBuggy {
    /// Returns true when the key is queued for a later re-offer.
    fn prepare_store(&mut self, key: u64, admit: bool) -> bool {
        self.offers += 1;
        if !admit {
            // Declined: queued for re-offer regardless of source kind.
            return true;
        }
        if !self.source_alive[&key] {
            self.freed_reads += 1; // reads the freed block
        }
        false
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW: 'A hand-off is not offered again.' (on_handoff.py, over
// store_output.keys_to_retry) + record_allocation_failure's contract:
// 'Count a store attempt whose keys are not offered again.' (base.py).
// A transient source's declined keys are recorded as an allocation
// FAILURE and never re-offered; a durable source's declined keys
// re-offer on the later step instead (the contrast arm — the metric
// counts those attempts; the allocation-failure test pins 'Two
// attempts' for the regular trigger).
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum Source {
    /// A CoW hand-off: the source dies when the step ends.
    Transient,
    /// A durable tier: the source survives across steps.
    Durable,
}

struct Sink {
    source: HashMap<u64, Source>,
    source_alive: HashMap<u64, bool>,
    offers: usize,
    allocation_failures: usize,
    freed_reads: usize,
}

impl Sink {
    /// Returns the keys to re-offer on the NEXT step (empty for a
    /// transient source — a hand-off is not offered again).
    fn prepare_store(&mut self, key: u64, admit: bool) -> Vec<u64> {
        self.offers += 1;
        if admit {
            if !self.source_alive[&key] {
                self.freed_reads += 1;
            }
            return vec![];
        }
        match self.source[&key] {
            Source::Transient => {
                self.allocation_failures += 1; // a recorded loss, not a retry
                vec![]
            }
            Source::Durable => vec![key],
        }
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (offer-lifetime class — the defect is re-offering keys whose source blocks were freed at the step's end, a read of memory nobody owns; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/store_triggers/on_handoff.py:105-107): `if store_output.keys_to_retry:` / '# A hand-off is not offered again.' / `sink.record_allocation_failure()` + the sink contract (store_triggers/base.py:42-44): 'Count a store attempt whose keys are not offered again.' The contrast arm is the regular trigger's re-offer (test-pinned): 'Two attempts: once while running (block becomes full during prefill), once from finished_req_ids on the next step' — durable-source keys re-offer and the metric counts each attempt. THE ATOM: a declined store offer is retryable only if the SOURCE survives the retry window — a CoW hand-off's blocks are the step's own scratch, freed when the step ends, so keys_to_retry from a hand-off is a LOSS to record (allocation failure), never a queue entry; the metric's contract is exact: it counts attempts whose keys are NOT offered again, so counting a durable re-offer attempt and NOT counting the transient loss are the same contract's two arms. RUST SHAPE: prepare_store returns the retry list; the transient arm returns empty + bumps the failure counter; the durable arm returns the keys. REGIME: stores backed by short-lived sources (CoW hand-offs, move-semantics scratch buffers, step-scoped staging whose backing dies with the step). ANTI-REGIMES: durable-source stores (retry is correct — the contrast arm); idempotent re-offers against a persistent source. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'offered again|single shot|hand-off|allocation failure|re-offer' ZERO owners on the transient-source axis (entries_133's hits are its own offer-scoped protection wording); entries_133 admission-tracker-cap-evicts-unprotected-first-else-skips is the OFFER-SCOPE kin (which candidates the cap may touch — compose cite: that owns protection scope, THIS owns offer LIFETIME vs source lifetime); entries_116 clone-eligible-only-when-checkout-writes-identical-bytes is the source-mutates-between-check-and-use family (cited); gpu_07 async-htod-host-source-outlives-copy is the source-lifetime axis (the host source must outlive the copy — compose cite: that extends a lifetime, THIS refuses a retry past it). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_partially_stored_handoff_is_reported (:2839, 'A hand-off is offered once, so keys the manager leaves are a loss' — the partial store leaves block 12, allocation failure == 1), test_scheduler_reports_allocation_failure (:2760, the durable trigger's 'Two attempts' counting), tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py:2823 ('A finished request is not offered again, so its leftover is a loss'). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r7a-r7d (the single-shot + failure recorded, the partial store's loss, the durable re-offer contrast, the tamper's freed-source read). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R8 — the state checkpoint announces ONE position. ───────────
        PerfRule {
            rule_id: "state-checkpoint-announces-single-position".to_string(),
            name: "a recurrent-state checkpoint event announces ONLY the position the state is valid at — the chunk's last hash, chained to the hash before it, no tokens — never the whole hash range the chunk spans (a range announcement fabricates resumable positions that hold no state, and a consumer resuming at one reads a position nothing covers)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// THE DEFECT: the stored event for a recurrent group's chunk announces
// the WHOLE hash range the chunk spans. Every hash in the range now
// reads as a resumable position, but the chunk holds ONE state, valid
// at the last hash only — a consumer resuming at an earlier hash of the
// range reads a position no state covers.
#![allow(dead_code)]

struct EventBuggy {
    block_hashes: Vec<u64>,
    token_ids: Vec<u64>,
}

struct TrackerBuggy {
    /// Where state is ACTUALLY valid: only the chunk's last hash.
    state_valid_at: Vec<u64>,
}

impl TrackerBuggy {
    fn announce_recurrent(&self, hashes: &[u64]) -> EventBuggy {
        EventBuggy {
            block_hashes: hashes.to_vec(), // the whole range announced
            token_ids: (0..hashes.len() as u64).collect(),
        }
    }
    fn can_resume(&self, hash: u64) -> bool {
        self.state_valid_at.contains(&hash)
    }
}

fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW (_as_state_checkpoint): 'A recurrent group's offloaded chunk
// is one state, valid at the chunk's last hash. Announcing the whole
// hash range would let a consumer treat every hash in it as a resumable
// position, so the payload keeps only the last hash (the OffloadKey),
// chained to the hash before it, and no tokens: the consumer aligns it
// with the attention group's blocks by hash.' The reduction is literal:
// parent_block_hash = block_hashes[-2], block_hashes = block_hashes[-1:],
// token_ids = ().
#![allow(dead_code)]

struct Event {
    block_hashes: Vec<u64>,
    parent_block_hash: Option<u64>,
    token_ids: Vec<u64>,
}

struct Tracker {
    /// Where state is ACTUALLY valid: only the chunk's last hash.
    state_valid_at: Vec<u64>,
}

impl Tracker {
    fn announce_recurrent(&self, hashes: &[u64]) -> Event {
        let last = hashes[hashes.len() - 1];
        let parent =
            if hashes.len() > 1 { Some(hashes[hashes.len() - 2]) } else { None };
        Event {
            block_hashes: vec![last], // the last hash ONLY
            parent_block_hash: parent,
            token_ids: Vec::new(), // no tokens
        }
    }
    /// The contrast arm: attention blocks are per-hash resumable, so a
    /// non-recurrent chunk announces its full hash list.
    fn announce_attention(&self, hashes: &[u64]) -> Event {
        Event {
            block_hashes: hashes.to_vec(),
            parent_block_hash: hashes.first().copied(),
            token_ids: (0..hashes.len() as u64).collect(),
        }
    }
    fn can_resume(&self, hash: u64) -> bool {
        self.state_valid_at.contains(&hash)
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (event-contract class — the defect is a published event fabricating resumable positions whose state does not exist; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/events.py:149-157, _as_state_checkpoint doc): 'A recurrent group's offloaded chunk is one state, valid at the chunk's last hash. Announcing the whole hash range would let a consumer treat every hash in it as a resumable position, so the payload keeps only the last hash (the OffloadKey), chained to the hash before it, and no tokens: the consumer aligns it with the attention group's blocks by hash.' The reduction is literal (:158-162): `assert meta.block_hashes` / `if len(meta.block_hashes) > 1: meta.parent_block_hash = meta.block_hashes[-2]` / `meta.block_hashes = meta.block_hashes[-1:]` / `meta.token_ids = ()`. THE ATOM: a published validity set must equal the REAL validity set — a recurrent chunk's payload is one state at one position, so a range announcement is a SUPERSET lie (every announced position claims resumability the payload cannot honor, and the failure surfaces at the consumer's resume, far from the publisher); the pinned chain (last hash + parent) is what lets the consumer align the state with the attention group's blocks WITHOUT fabricating positions. The contrast arm is structural: attention chunks ARE per-hash resumable (every block's KV is independent), so their events announce the full list — the law is per-payload-kind, never a blanket truncation. RUST SHAPE: the recurrent reducer keeps [-1:], chains [-2] as parent, empties tokens; the attention announcer keeps the range. REGIME: events publishing checkpoint/resume validity (recurrent-state KV offload, marker/watermark publication, any consumer that treats announced ids as actionable positions). ANTI-REGIMES: per-position payloads (attention blocks — the range IS the truth); events no consumer resumes from. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'state checkpoint|resumable position|last hash|single position|announce' ZERO owners on the announce-validity axis (gpu_65's segmented-entry-state-checkpoint is the checkpoint MECHANICS axis — compose cite; gpu_07 write-before-read-state-skips-checkpoint is WHAT-to-checkpoint — cited); entries_128 store-fence-keys-on-write-candidate-superset is the POLARITY contrast (a safety fence wants the candidate SUPERSET — over-approximate; an announcement wants EXACT — over-approximation fabricates capability; both directions cited, never merged). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_events.py — test_mamba_chunk_store_emits_state_checkpoint_event (:621, 'A recurrent group's chunk is announced as one state checkpoint: the chunk's last hash, chained to its predecessor, with no tokens and kv_cache_spec_kind \"mamba\", so a consumer aligns it by hash' — asserts block_hashes == [last], parent == predecessor, token_ids == []), test_mamba_multi_hash_chunk_announces_only_last_hash (:658, 'In chunk mode a recurrent chunk spans several hashes, but only the last one is a resumable checkpoint; the others are not announced'). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r8a-r8d (the single-position announcement, the consumer's one resumable position, the attention contrast arm, the tamper's fabricated positions). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R9 — the store excludes the undecided final-sample block. ───
        PerfRule {
            rule_id: "store-excludes-undecided-final-sample-block".to_string(),
            name: "the store boundary is the GPU prefix cache's OWN commit boundary — min(num_computed_tokens, max(prompt_len, num_tokens - 1)): the final sampled token's slot is never committed (under spec decode it holds a rejected draft's KV) and a request that died mid-prefill committed only what it computed, so a block ending past that boundary must not be stored (publishing it under a hash the GPU cache declines to commit hands a later request an unwritten slot)".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: the store boundary is `num_tokens` — every block the
// request has allocated is stored, INCLUDING the block whose last slot
// is the final sampled token. That slot is never committed by the GPU
// prefix cache (under spec decode it holds a rejected draft's KV), so
// the block is published under a content hash the cache declines to
// commit: a later request with the same tokens loads the block and
// reads a slot that was never written.
#![allow(dead_code)]

struct Request {
    num_prompt_tokens: usize,
    num_tokens: usize,
    num_computed_tokens: usize,
}

fn store_boundary_buggy(req: &Request) -> usize {
    req.num_tokens // everything allocated — the undecided slot included
}
fn main() {}
"#
            .to_string(),
            fixed_code: r#"// THE LAW (_committed_num_tokens): 'The final sampled token's slot is
// never committed (under spec decode it holds a rejected draft's KV),
// so a block ending there must not be stored. A request that finished
// before its prefill completed (e.g. an error) has computed only
// num_computed_tokens of its prompt.' — `min(num_computed_tokens,
// max(num_prompt_tokens, num_tokens - 1))`. Blocks are stored only
// FULLY under the boundary.
#![allow(dead_code)]

use std::collections::HashSet;

struct Request {
    num_prompt_tokens: usize,
    num_tokens: usize,
    num_computed_tokens: usize,
}

fn committed_num_tokens(req: &Request) -> usize {
    req.num_computed_tokens
        .min(req.num_prompt_tokens.max(req.num_tokens.saturating_sub(1)))
}

struct BlockStore {
    stored: HashSet<usize>,
    /// Blocks a consumer loaded and found an unwritten slot in.
    corrupt_loads: usize,
}

impl BlockStore {
    /// `unwritten` = the block's last slot holds the undecided final
    /// sample (its KV is never written).
    fn store_block(&mut self, block_end: usize, req: &Request, unwritten: bool) {
        if unwritten || block_end > committed_num_tokens(req) {
            return; // outside the GPU cache's own commit boundary
        }
        self.stored.insert(block_end);
    }
}

fn main() {}
"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (store-boundary class — the defect is publishing a block whose last slot was never committed, handing a later request an unwritten slot under a hash it trusts; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the verdict pin; drift disclosed in the header — zero drift commits touch the distill surface; every quote byte-verified at the pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/store_triggers/candidates.py:289-294, _committed_num_tokens): '# The final sampled token's slot is never committed (under spec decode it / # holds a rejected draft's KV), so a block ending there must not be / # stored. A request that finished before its prefill completed (e.g. an / # error) has computed only num_computed_tokens of its prompt.' / `return min(req.num_computed_tokens, max(req.num_prompt_tokens, req.num_tokens - 1))`. THE ATOM: a store boundary must MATCH another subsystem's commit boundary — the GPU prefix cache declines to commit the final sampled slot, so storing a block ending there publishes content under a hash the cache itself would refuse: the corruption is DEFERRED (a later request with the same tokens loads the block and reads the unwritten slot — the defect lands far from the store that caused it); the same law covers the mid-prefill death (only computed prompt committed) and the running request (num_tokens - 1 excludes the in-flight sample while max(prompt, ...) keeps finished prompts' written slots inside). RUST SHAPE: one boundary fn (min/max/saturating_sub); the store refuses blocks ending past it or carrying the unwritten flag. REGIME: stores keyed by another store's commit semantics (KV prefix publishing, derived-cache publication, any writer whose validity is defined by a downstream committer). ANTI-REGIMES: stores whose boundary IS their own commit (no external committer to match); always-written final slots (no spec decode, no in-flight sample — num_tokens is already exact). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies, rust_perf + kernel_opt + sec): 'committed_num_tokens|final sampled|undecided|num_tokens - 1|rejected draft' ZERO owners (entries_74's 'undecided' hit is the split-calibration note — unrelated; gpu_126/138 are speculation-branch and grid-mapping axes); entries_128 store-fence-keys-on-write-candidate-superset is the POLARITY kin (a fence wants the write-candidate SUPERSET; a store boundary wants the committed EXACT set — compose cite, the two directions named); gpu_07 write-before-read-state-skips-checkpoint is the skip-what-is-not-yet-written kin (cited). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py — test_final_sampled_token_does_not_complete_an_offloaded_block (:2866, 'A block whose last slot holds the final sampled token is not stored. That token came out of the previous position's forward pass; its own KV slot is never written, and under spec decode it holds the first rejected draft's KV. Storing the block would publish it under a content hash that the GPU prefix cache itself declines to commit, so a later request with the same tokens would load the unwritten slot.' — parametrized async_scheduling × prompt_offset -1/-2), test_finish_mid_prefill_stores_only_computed_blocks (:2935, 'A request that finishes mid-prefill must not store a block it never computed under that block's full hash'). UPSTREAM: present at the pin — decision content only, never a PR. Fixture: b466_perf_fixtures.rs f466_r9a-r9d (the final-sample exclusion at the decode boundary, the mid-prefill death, the prefill-committed contrast, the tamper's published unwritten slot). Plan 445 (the vLLM KV-offload distill pool, Batch 6 — the B-tier remainders + the Lane B B−s) / Research 478. Batch 466.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
