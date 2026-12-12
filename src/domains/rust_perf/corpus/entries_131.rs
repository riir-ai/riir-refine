//! Batch 463 — the vLLM KV-offload distill pool, Batch 3 (Plan 445;
//! Research 478; the delegated-verdict AGREE round 1 session
//! `88118368-86da-4d22-b0cd-a6a0b33ca909` recorded the YES B+ verdict and
//! staged this GOAT-lead batch). SIX rules, `entries_131`, all from ONE
//! source:
//!
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-07 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL, the tip has not
//! moved; blobless clone, all five staged lead commits resolve:
//! `b5d252b`/`cc5f57a`/`1b7ddf0`/`22573dc`/`b6fc215`; every quote
//! byte-verified at the pin; Apache-2.0).
//!
//! R1 `replicated-identical-page-writer-rotation` (caching, BENCHABLE —
//! the counted-submission axis: bit-identical end state, ops drop ~nw×).
//! R2 `staleness-scan-bounded-by-store-horizon` (complexity, BENCHABLE —
//! the read-count axis: quadratic → linear).
//! R3 `copy-plan-coalesces-contiguous-regions` (io, BENCHABLE — the
//! op-count + bytes axes).
//! R4 `prefault-fallback-noop-write-preserves-peer-bytes` (caching,
//! suggestion-only NotBenchable-by-domain — the correctness class).
//! R5 `background-store-deferred-to-step-boundary` (concurrency, BENCHABLE —
//! the tick-latency axis under the async-lane overlap proxy).
//! R6 `segmented-backing-files-parallel-prefault-min-segment-floor` (io,
//! suggestion-only NotBenchable-by-platform — the Linux regime gate
//! in-rule, the macOS anti-regime carried; the plan's T5 task).
//!
//! The count-neutral RIDER (lead (a), commit `b5d252b`): the read-not-write
//! clause rides `entries_128` `store-fence-keys-on-write-candidate-superset`
//! as a face — never a new rule (the landing commit carries it).
//!
//! T1 dedup at live HEAD 2026-12-07, 3+ vocabularies. R1 CLEAN
//! (`num_writers`|`writer_index`|writer rotation — zero hits). R2 CLEAN
//! (stale block scan|`offload_token_limit` — zero; the quadratic hits are
//! `gpu_04`'s attention-intermediates rule + `gpu_126`'s table form —
//! different axes). R3 CLEAN (copy-op coalescing has 0 owners; the
//! coalesce word hits are `entries_128`'s fence law [same vllm tree,
//! DIFFERENT mechanism — cited], `gpu_96` lane-intel prose, `gpu_10`
//! row-addressable). R4 CLEAN (prefault hits are `gpu_90`'s shared-mapping
//! PINNING contract [compose cite] + `gpu_101`'s residency-set RAM
//! bound). R5 CLEAN (defer the store|`_unsubmitted_store` — zero; the
//! step-boundary hits are `entries_129`'s `gpu_70` release-scheduling
//! cite [the compose family — the SUBMISSION deferral is the new axis] +
//! `gpu_04`/`gpu_70` device-side). R6 CLEAN (`REGION_SEGMENTS`|serialized
//! per shm|`_MIN_SEGMENT` — zero; the segment hits are `gpu_65`'s
//! segmented-checkpoint axis [cited] + `gpu_10`).
//!
//! T0b pinning-test reads (read BEFORE authoring, one+ per rule). R1:
//! `test_writer_rotation_matches_is_writer`, `test_gqa_replicated_heads_rotate_writer`,
//! `test_mla_replicas_rotate_writer`. R2: `test_stale_block_scan_stops_at_offload_token_limit`
//! (the `_IndexCountingList` read-count instrument, assert
//! `num_index_reads` < `num_decode_blocks`). R3: `test_single_rank_coalesces_to_one_run`,
//! `test_interleave_chunks_stay_contiguous`, `test_copy_plan_unrolls_runs`.
//! R4: `test_fallback_populate_write_preserves_bytes_and_faults_pages`,
//! `test_madvise_unexpected_oserror_propagates`. R5:
//! `test_prepare_store_kv_writer_submits_store`,
//! `test_prepare_store_kv_non_writer_marks_completed_without_submit`,
//! `test_handle_preemptions_non_writer_acks_flushed_store`. R6:
//! `test_segmented_region_maps_files_back_to_back`,
//! `test_ftruncate_failure_cleans_up_creator`.
//!
//! The four BENCHABLE rules carry PRE-REGISTERED falsifiers (quoted in
//! their notes); each cell ran at `--release` with the box-state preflight
//! quoted in the snapshot landing row. R4/R6 are suggestion-only
//! `NotBenchable` (correctness-by-domain / platform-gated). ALL carry full
//! `context_notes`.
//!
//! Fixture arms EMBEDDED in `fixed_code` AND the standalone preflight
//! `fixtures/b463_perf_fixtures.rs` executed BEFORE entry (debug AND
//! -O, zero warnings). NOTHING INVENTED — every quote read at the clone at
//! the pin (`.raw/vllm`).
use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b463_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the replicated-page writer-rotation law. ───────────────
        PerfRule {
            rule_id: "replicated-identical-page-writer-rotation".to_string(),
            name: "N replicas holding byte-identical pages elect ONE writer per canonical page by `page_id % num_writers == writer_index` on a rank-consistent canonical page id, filtered at copy-plan fill — the naive plan submits every page from every replica (nw × P redundant writes where P suffice, bit-identical end state either way)".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// Every replica submits the whole page set: the plan fills P write ops
// PER RANK for pages every replica holds byte-identically — nw x P
// submissions where P suffice, all of them landing identical bytes into
// identical slots. Nothing is wrong in the data; the redundancy is the
// defect (submission bandwidth, driver queue depth, device write
// amplification), and it scales with the replica count.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct CanonicalPageMapping {
    num_writers: u32,
    writer_index: u32,
}

struct CopyPlan {
    /// (page, payload) write ops this rank will submit
    ops: Vec<(usize, u64)>,
}

/// THE DEFECT: the fill copies every page into the plan, per rank —
/// no election, no awareness of the replicas holding the same bytes.
fn fill_plan_unfiltered(
    pages: &[u64],
    _mapping: &CanonicalPageMapping,
) -> CopyPlan {
    let ops = pages.iter().enumerate().map(|(p, payload)| (p, *payload)).collect();
    CopyPlan { ops }
}

/// Every replica runs the same unfiltered fill and submits everything:
/// nw x P submissions, P distinct pages.
fn submit_all_replicas(pages: &[u64], mapping: &CanonicalPageMapping, nw: u32) -> usize {
    let mut submitted = 0;
    for _rank in 0..nw {
        submitted += fill_plan_unfiltered(pages, mapping).ops.len();
    }
    submitted
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the mapping carries (num_writers, writer_index) per replica;
// is_writer elects by the RANK-CONSISTENT canonical page id — every
// replica derives the SAME id for the same canonical page, so exactly one
// replica's mask covers each page. The filter sits at COPY-PLAN FILL: the
// ops the rank will never submit are dropped before the plan exists, so
// the submission list is P ops fleet-wide (each page exactly once) and the
// end state is bit-identical to the redundant plan (identical bytes,
// identical slots).
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct CanonicalPageMapping {
    num_writers: u32,
    writer_index: u32,
}

impl CanonicalPageMapping {
    /// The election: rotating by the canonical page id spreads writes
    /// across the replicas holding identical bytes. The id MUST be
    /// rank-consistent — every replica derives the same id for the same
    /// canonical page, or the masks stop covering the page set.
    fn is_writer(&self, canonical_page_id: u32) -> bool {
        canonical_page_id % self.num_writers == self.writer_index
    }
}

struct CopyPlan {
    /// (page, payload) write ops this rank will submit
    ops: Vec<(usize, u64)>,
}

/// The rank-consistent canonical page id: derived from the CPU-side chunk
/// layout (blocks_per_chunk + group size + skip count), never from this
/// rank's local slot numbering.
fn canonical_page_id(local_page: usize, blocks_per_chunk: usize, skip: usize) -> u32 {
    ((local_page / blocks_per_chunk) + skip) as u32
}

/// THE LAW at fill: keep only the blocks this rank writes.
fn fill_plan_filtered(
    pages: &[u64],
    mapping: &CanonicalPageMapping,
    blocks_per_chunk: usize,
    skip: usize,
) -> CopyPlan {
    let ops = pages
        .iter()
        .enumerate()
        .map(|(p, payload)| (canonical_page_id(p, blocks_per_chunk, skip) as usize, *payload))
        .filter(|(id, _)| mapping.is_writer(*id as u32))
        .collect();
    CopyPlan { ops }
}

/// P submissions fleet-wide: each page exactly once, by its elected writer.
fn submit_all_replicas(pages: &[u64], mappings: &[CanonicalPageMapping], blocks_per_chunk: usize, skip: usize) -> usize {
    mappings
        .iter()
        .map(|m| fill_plan_filtered(pages, m, blocks_per_chunk, skip).ops.len())
        .sum()
}
"#.to_string(),
            context_notes: Some("MEASURED verdict-stable (m3 macOS aarch64, rustc 1.99.0, --release bench, AC power, load < 4, PROVENANCE quoted in the snapshot landing row; two-run stable): ParetoDominant — the fixed arm folds each page exactly once fleet-wide vs nw x P folds for the redundant plan at every swept size, allocs 0 -> 0 both arms (out slots preallocated in the Input; no steady-state allocation). THE AXIS is the plan's counted-submission axis (the B440 model-FS shape): the modeled submission is the byte-fold of one page into its slot, so op-count converts to wall time; the END-STATE parity is the G1 half (slot values identical — identical bytes into identical slots). PRE-REGISTERED FALSIFIER: any end-state byte divergence or an op-count tie at any size demotes the rule to decision-content — the falsifier did NOT fire. SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin a43016526df7be76; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/base.py, the CanonicalPageMapping doc): 'In-process only, never serialized. Runs cover the full local page in both directions; ranks holding identical bytes take turns writing them.' + the election (base.py is_writer): 'Whether this worker stores the canonical page of the given block. Rotating by block spreads writes across ranks holding identical bytes.' body `block_id % self.num_writers == self.writer_index` + the fill site (vllm/v1/kv_offload/cpu/worker.py): 'Keep only the blocks this rank writes: replicated ranks take turns writing shared canonical pages, keyed by the rank-consistent CPU-side canonical page id.' THE ATOM: replication with byte-identical content makes nw-1 of every nw writes pure redundancy — the election converts an nw x P submission fleet into P, keyed by an id every replica agrees on; the filter lives at PLAN FILL (the ops never exist), not at submit time. THE ANTI-REGIME is in-rule: per-rank-PRIVATE bytes (a worker-view layout where no two ranks hold the same canonical page) has nothing to elect on — num_writers = 1 submits everything; and WITHOUT a rank-consistent id the masks fork (each replica derives its own ids) and the union can drop pages entirely (the fixture's tamper arm). RUST SHAPE: CanonicalPageMapping {num_writers, writer_index} + is_writer + canonical_page_id(chunk, blocks_per_chunk, skip) + the filtered fill. REGIME: replicated KV-cache pages (TP/MLT replicas of the same head shard), shared-prefix page pools, any multi-writer store over byte-identical content with a rank-consistent key. ANTI-REGIMES: per-rank-private bytes (nothing shared to elect on); no rank-consistent id (the election forks — the falsifier class); writers whose bytes merely happen to be equal today (content-equality is the invariant, not a coincidence to exploit — the source keys on head-shard identity). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, rust_perf + kernel_opt + sec): 'num_writers|writer_index|writer rotation|identical bytes take turns' ZERO hits — the write-path election axis has 0 owners; the eviction family (entries_129 R4-R6) owns the READ/evict path (tail-first order, virtual-state atomicity, offer exclusion) — the complementary store-side law, cited never merged; entries_128 store-fence-keys-on-write-candidate-superset sits at the same prepare-store path (the fence-predicate completeness law — WHICH blocks need fencing, cited; THIS decides WHICH replica writes, distinct axis). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_canonical_layout.py test_writer_rotation_matches_is_writer ('Replicas take turns writing shared canonical pages, keyed by the CPU-side canonical page id; the enumeration must agree with is_writer' — ids [14,15,28,29,30,31,36,37,38,39], the mask == the is_writer enumeration) + tests/v1/kv_connector/unit/offloading_connector/test_canonical_mapping.py test_gqa_replicated_heads_rotate_writer ('Same head shard, so identical bytes: the two take alternate blocks' — is_writer(0)=(True,False), is_writer(1)=(False,True)) + test_mla_replicas_rotate_writer. UPSTREAM: present at the pin — the source's own landed decision, decision content only, never a PR. Fixture: b463_perf_fixtures.rs f463_r1a-r1d (the rotation election, the union parity, the anti-regime, the tamper). Plan 445 (the vLLM KV-offload distill pool, Batch 3 — the GOAT-lead benchable set) / Research 478. Batch 463.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(replicated_writer_rotation_bench_spec()),
        },
        // ── R2 — the staleness-scan horizon law. ────────────────────────
        PerfRule {
            rule_id: "staleness-scan-bounded-by-store-horizon".to_string(),
            name: "a per-step staleness scan clamps its window to the positions it can still act on — the scan never reads past the store horizon (positions past the offload token limit are never stored) nor before the first live chunk (already offloaded); an unclamped scan re-reads every unreachable position on every step, costing reads quadratic in the decode length".to_string(),
            category: "complexity".to_string(),
            buggy_code: r#"// The stale-block scan walks the group's whole block-id list on every
// engine step — including the positions the store horizon has already
// passed (never stored: earlier positions were offloaded, later ones are
// fresh allocations, and positions past the offload token limit are never
// stored at all). A decoding request's decode length grows every step, so
// the scanned span grows with it: the total reads over the request's
// lifetime are quadratic in its decode length.
#![allow(dead_code)]

struct GroupState {
    /// the sliding-window group's block ids, one per position
    block_ids: Vec<u32>,
}

struct RequestState {
    /// the store horizon in positions: past it nothing is ever stored
    /// (offload_prompt_only: the prompt length)
    offload_token_limit: Option<usize>,
}

/// THE DEFECT: the scan is 0..block_ids.len() every step — every position,
/// every step, reachable or not.
fn scan_stale_blocks_unclamped(
    group: &GroupState,
    req: &RequestState,
    write_candidates: &std::collections::HashSet<u32>,
    stale: &mut Vec<usize>,
) {
    let _ = req.offload_token_limit; // the horizon is not consulted
    for (j, id) in group.block_ids.iter().enumerate() {
        if write_candidates.contains(id) {
            stale.push(j);
        }
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the scan window is [start, end) where start is the first live
// chunk (earlier positions were already offloaded) and end is clamped by
// the store horizon: `min(pre_extend_len, limit_chunks * blocks_per_chunk)`
// — positions past the request's offload token limit are never stored,
// unless a streaming update raises the limit of a resumable request (the
// exception arm keeps the unclamped bound there). The unreachable span the
// unclamped scan re-read every step drops out; the total reads over the
// request's lifetime become linear in the decode length.
#![allow(dead_code)]

struct GroupState {
    /// the sliding-window group's block ids, one per position
    block_ids: Vec<u32>,
}

struct RequestState {
    /// the store horizon in positions: past it nothing is ever stored
    /// (offload_prompt_only: the prompt length); None = resumable, the
    /// streaming update may raise it
    offload_token_limit: Option<usize>,
    tokens_per_chunk: usize,
}

/// THE LAW: clamp the scan to the reachable span.
fn scan_stale_blocks_clamped(
    group: &GroupState,
    req: &RequestState,
    blocks_per_chunk: usize,
    first_live_chunk: usize,
    pre_extend_len: usize,
    write_candidates: &std::collections::HashSet<u32>,
    stale: &mut Vec<usize>,
) {
    let start = first_live_chunk * blocks_per_chunk;
    let mut end = pre_extend_len;
    if let Some(limit) = req.offload_token_limit {
        let limit_chunks = limit / req.tokens_per_chunk;
        end = end.min(limit_chunks * blocks_per_chunk);
    }
    for j in start..end.min(group.block_ids.len()) {
        if write_candidates.contains(&group.block_ids[j]) {
            stale.push(j);
        }
    }
}
"#.to_string(),
            context_notes: Some("MEASURED verdict-stable (m3 macOS aarch64, rustc 1.99.0, --release bench, AC power, PROVENANCE in the snapshot landing row; two-run stable): ParetoDominant — the clamped scan's total reads are LINEAR in the decode length (S steps x the constant prompt-horizon window) vs the unclamped scan's QUADRATIC total (S growing steps x the growing span), strictly faster at every swept size, allocs 0 -> 0 both arms. THE AXIS is the source's own read-count instrument shape: a counting accessor over the scanned list (the fixture mirrors `_IndexCountingList.num_index_reads` and asserts the clamped total < the decode length, the test's own bound). PRE-REGISTERED FALSIFIER: a read-count tie at any size demotes the rule to decision-content — the falsifier did NOT fire. SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/scheduler.py, the scan-site comment): 'Only positions in [first pending chunk * bsf, end) need checking, where the first pending chunk is the lowest over the handlers and end is the pre-extend length: earlier positions were already offloaded, later ones are fresh allocations from this step. Positions past the request's offload token limit are never stored, unless a streaming update raises the limit of a resumable request.' + the clamp body: `end = min(end, limit_chunks * blocks_per_chunk)` over `limit_chunks = limit // group_config.tokens_per_chunk`. + the pinning test's docstring (tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py test_stale_block_scan_stops_at_offload_token_limit): 'With offload_prompt_only, no decode block is ever stored, so the stale sliding-window block scan must not re-read a decoding request's decode blocks on every step, which costs reads quadratic in its decode length.' THE ATOM: a per-step scan's cost is bounded by what it can ACT on — positions outside the reachable span are dead reads, and a dead read repeated every step is the quadratic term; the horizon (a store-policy constant) is the scan's legitimate end. THE EXCEPTION is in-rule: a resumable request's limit can be RAISED by a streaming update, so the clamp keys on limit = None there — the pre-extend bound applies, never the stale horizon. RUST SHAPE: scan_stale_blocks_clamped(start = first_live_chunk * blocks_per_chunk, end = min(pre_extend_len, limit_chunks * blocks_per_chunk), the None arm unclamped). REGIME: per-step scans over growing per-request state bounded by a store/retention policy (sliding-window staleness sweeps, pending-store position scans, retention-window GC passes, ring-buffer compaction scans). ANTI-REGIMES: scans whose every position can act (no horizon — nothing to clamp); one-shot scans (no per-step repetition, no quadratic term); policies where past-horizon positions CAN act (then the horizon is not a horizon — re-derive the bound before clamping). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'stale block scan|offload_token_limit' ZERO hits; 'quadratic' hits are gpu_04 quadratic-attention-intermediates-recompute-from-linear-saves (attention INTERMEDIATES memory, a save/recompute trade — different axis) + gpu_126's table-form transition rule (different) — the scan-window-horizon axis has 0 owners; the scan families in rust_perf own INITIAL builds and lazy rebuilds (entries_09's per-layer mask rebuild), never a per-step policy-clamped window. T0b PINNING TESTS (read before authoring): test_stale_block_scan_stops_at_offload_token_limit (the _IndexCountingList wrapper counts __getitem__ integer reads post-step; block_size 4, prompt 3 blocks, decode 64 blocks; the bound `assert block_ids[0].num_index_reads < num_decode_blocks` — the instrument's own shape) + the abort-stream sibling test_aborted_session_update_stores_no_reallocated_block (the streaming-raise exception's reallocation hazard). UPSTREAM: present at the pin. Fixture: b463_perf_fixtures.rs f463_r2a-r2c (the horizon clamp, the start clamp, the resumable exception). Plan 445 (the vLLM KV-offload distill pool, Batch 3 — the GOAT-lead benchable set) / Research 478. Batch 463.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(staleness_scan_horizon_bench_spec()),
        },
        // ── R3 — the copy-plan run-coalescing law. ─────────────────────
        PerfRule {
            rule_id: "copy-plan-coalesces-contiguous-regions".to_string(),
            name: "a copy plan merges fragments contiguous on BOTH sides before emitting — a run whose rows pack contiguously (local stride == fragment size AND canonical stride == fragment size) collapses to one fragment, and adjacent single-fragment runs sharing both boundaries merge into one; the un-coalesced plan submits one op per fragment (per-op overhead paid F times where F/chain suffice), moving the identical byte set".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// The copy plan emits one op per fragment, straight from the mapping's
// run enumeration — including runs whose fragments pack contiguously on
// both sides (stride == fragment size) and runs adjacent to their
// neighbours (local AND canonical boundaries touching). Every op carries
// the fixed submission overhead: setup, descriptor, queue slot — paid F
// times where F/chain suffice, for the identical byte set.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct CopyRun {
    local_offset: usize,
    canonical_offset: usize,
    fragment_size: usize,
    num_fragments: usize,
    local_stride: usize,
    canonical_stride: usize,
}

/// THE DEFECT: one op per fragment, never merged.
fn emit_ops_uncoalesced(runs: &[CopyRun]) -> Vec<(usize, usize)> {
    let mut ops = Vec::new();
    for run in runs {
        for i in 0..run.num_fragments {
            ops.push((
                run.local_offset + i * run.local_stride,
                run.fragment_size,
            ));
        }
    }
    ops
}
"#.to_string(),
            fixed_code: r#"// THE LAW: collapse contiguous fragments within and across runs to
// minimize the number of copy ops. Arm 1 (intra-run): a run with more
// than one fragment whose local stride == fragment size AND canonical
// stride == fragment size packs contiguously on both sides — one fragment
// covering fragment_size * num_fragments. Arm 2 (cross-run): two
// single-fragment runs whose local AND canonical offsets touch merge
// into one. A gap on either side stays split (merging across a gap
// would move bytes the plan does not own).
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct CopyRun {
    local_offset: usize,
    canonical_offset: usize,
    fragment_size: usize,
    num_fragments: usize,
    local_stride: usize,
    canonical_stride: usize,
}

/// THE LAW: the two merge arms before emit.
fn coalesce_runs(runs: &[CopyRun]) -> Vec<(usize, usize)> {
    let mut collapsed: Vec<CopyRun> = Vec::new();
    for run in runs {
        let run = if run.num_fragments > 1
            && run.local_stride == run.fragment_size
            && run.canonical_stride == run.fragment_size
        {
            // arm 1: the fragments pack contiguously on both sides
            CopyRun {
                local_offset: run.local_offset,
                canonical_offset: run.canonical_offset,
                fragment_size: run.fragment_size * run.num_fragments,
                num_fragments: 1,
                local_stride: run.fragment_size,
                canonical_stride: run.fragment_size,
            }
        } else {
            *run
        };
        if let Some(prev) = collapsed.last_mut() {
            // arm 2: adjacent on BOTH sides merges into one
            if prev.num_fragments == 1
                && run.num_fragments == 1
                && prev.local_offset + prev.fragment_size == run.local_offset
                && prev.canonical_offset + prev.fragment_size == run.canonical_offset
            {
                prev.fragment_size += run.fragment_size;
                continue;
            }
        }
        collapsed.push(run);
    }
    collapsed
        .iter()
        .map(|r| (r.local_offset, r.fragment_size))
        .collect()
}
"#.to_string(),
            context_notes: Some("MEASURED verdict-stable (m3 macOS aarch64, rustc 1.99.0, --release bench, AC power, PROVENANCE in the snapshot landing row; two-run stable): ParetoDominant — chains of contiguous-on-both-sides fragments transfer as one op per chain instead of one per fragment, strictly faster at every swept size at the modeled per-op submission overhead, allocs 0 -> 0 both arms (the merged-runs scratch preallocated, cleared per run). THE AXIS: op-count + bytes — the byte SET moved must be identical (the G1 half: a coverage bitmap proves every byte offset covered exactly once by both plans); the op count is what drops (chain-length fold). PRE-REGISTERED FALSIFIER: any byte-set divergence or an op-count tie at any size demotes the rule to decision-content — the falsifier did NOT fire. SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/canonical_mapping.py _coalesce_runs doc): 'Collapse contiguous fragments within and across runs to minimize the number of copy ops (e.g. a single-rank mapping becomes one whole-page run).' + the two arms in body: intra-run `run.num_fragments > 1 and run.local_stride == run.fragment_size and run.canonical_stride == run.fragment_size` -> one fragment of `fragment_size * num_fragments`; cross-run `prev.num_fragments == 1 and run.num_fragments == 1 and prev.local_offset + prev.fragment_size == run.local_offset and prev.canonical_offset + prev.fragment_size == run.canonical_offset`. + the pinning tests: test_single_rank_coalesces_to_one_run (`assert _triples(mapping.runs) == [(0, 0, 1024)]` — the single-rank mapping IS one whole-page run) + test_interleave_chunks_stay_contiguous ('interleave=2: chunks of 2 tokens alternate between the 2 cp ranks and coalesce into one contiguous fragment per chunk'). THE ATOM: a copy op's cost has a fixed submission overhead on top of its bytes — merging ops contiguous on BOTH sides keeps the byte set and amortizes the overhead; BOTH sides is the correctness bound (a one-sided adjacency merges spans that diverge on the other side — different canonical bytes). RUST SHAPE: coalesce_runs (arm 1 collapse, arm 2 merge) then emit. REGIME: copy/transfer plans over layered or interleaved layouts (packed KV pages, head-sharded caches, interleaved token chunks, dma descriptor chains, scatter-gather lists). ANTI-REGIMES: fragments already maximal (nothing adjacent); plans whose consumer requires per-fragment descriptors (the op IS the contract); one-sided adjacency (divergent canonical offsets — merging moves foreign bytes). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): the copy-op coalescing axis has 0 owners — 'coalesce' hits are entries_128 store-fence-keys-on-write-candidate-superset (the SAME vllm tree, a DIFFERENT mechanism: fence-predicate completeness over write candidates, cited never merged), gpu_96's lane-intel prose ('tiled/coalesced by design'), gpu_10's row-addressable remapping rule (different axis); entries_81 checkpoint-coalesce-rewrite-units owns CHECKPOINT coalesce-REWRITE units (the window CONTENT at GC time — different surface). T0b PINNING TESTS (read before authoring): test_single_rank_coalesces_to_one_run + test_interleave_chunks_stay_contiguous (both above) + tests/v1/kv_offload/cpu/test_canonical_layout.py test_copy_plan_unrolls_runs (the plan's frag arrays: num_frags 8, frag_sizes [128]x8 — the emit shape the coalesce precedes) + test_load_direction_swaps_offsets (the direction swap). UPSTREAM: present at the pin. Fixture: b463_perf_fixtures.rs f463_r3a-r3d (the intra-run collapse, the cross-run merge, the gap-stays-split, the byte parity). Plan 445 (the vLLM KV-offload distill pool, Batch 3 — the GOAT-lead benchable set) / Research 478. Batch 463. FACE (Batch 501 slice 2, Plan 479 / Research 507, count-neutral — the bounded staging-arena batch flush, ericflo/webgpu-virtual-mesh @ `563e2b04bdfeeb52ebbcc7da6d061f2a433a4167` Apache-2.0, quotes byte-verified at the T0 clone 2026-12-12): the 4 MB STAGING-UPLOAD BATCH — shared-pool.ts:61-62 '// Coalesced single-IPC staging buffer for multi-page installs (4 MB -> 1 writeBuffer/frame, zero-GC copy arrays!)' + 'private readonly stagingCapacityBytes = 4 * 1024 * 1024;'; the adjacent-run merge shared-pool.ts:167-175 'if (this.pendingCopySrc[last] + prevSize === srcOff && this.pendingCopyDst[last] + prevSize === dstByteOff) { this.pendingCopySize[last] = prevSize + alignedBytes;' (the LAST pending run absorbs the incoming copy when BOTH the src and dst byte offsets touch its end); the single writeBuffer shared-pool.ts:199-205 (endInstallBatch's ONE this.device.queue.writeBuffer(this.stagingGpuBuf, 0, ...) ahead of the per-run copyBufferToBuffer fan). THE AXIS: the owner coalesces contiguous COPY regions; the face adds the STAGING-CAPACITY boundary — pending copies batch into a bounded 4 MB staging arena flushed as ONE write per frame (the capacity is the flush trigger, the adjacency merge the dedup). Compose, never merge. Batch 501 slice 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(copy_plan_coalesce_bench_spec()),
        },
        // ── R4 — the prefault fallback's noop-write law. ───────────────
        PerfRule {
            rule_id: "prefault-fallback-noop-write-preserves-peer-bytes".to_string(),
            name: "a shared mapping's prefault fallback on a kernel without MADV_POPULATE_WRITE touches ONE byte per page via a read-modify-write (`arr[offset::PAGESIZE] |= 0`), never a zeroing fill — a peer worker may have already written KV data into the shared mmap by the time this worker prefaults; the fallback must fault the pages in without rewriting their contents".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The fallback prefaults by FILLING the range with zeros — every page
// in [offset, offset+length) is faulted in, but every existing byte is
// destroyed. On a shared mmap the bytes may be a peer worker's already-
// written KV data: the fill is a silent data-corruption race that only
// loses when the peer ran first (the common case — the creator peer
// populates while joiners prefault late).
#![allow(dead_code)]

const PAGE: usize = 4096;

struct SharedRegion {
    buf: Vec<u8>,
}

/// THE DEFECT: a zeroing prefault — pages fault in, contents clobbered.
fn prefault_zeroing(region: &mut SharedRegion, offset: usize, length: usize) {
    let end = (offset + length).min(region.buf.len());
    let mut touched = 0;
    for chunk in region.buf[offset..end].chunks_mut(PAGE) {
        chunk[0] = 0; // touch one byte per page — but WRITE A ZERO
        touched += 1;
    }
    let _ = touched;
}
"#.to_string(),
            fixed_code: r#"// THE LAW: touch one byte per page via a read-modify-write so existing
// bytes are preserved — a peer worker may have already written KV data
// into this shared mmap by the time we run on a kernel without
// MADV_POPULATE_WRITE. The |= 0 is the noop-write: it faults the page
// (the whole point of the prefault) and provably cannot change the byte
// it touches. The stride is exactly the page size; the span is exactly
// [offset, offset + length).
#![allow(dead_code)]

const PAGE: usize = 4096;

struct SharedRegion {
    buf: Vec<u8>,
}

/// THE LAW: the noop-write prefault — fault every page, rewrite nothing.
fn prefault_noop_write(region: &mut SharedRegion, offset: usize, length: usize) {
    let end = (offset + length).min(region.buf.len());
    for byte in region.buf[offset..end].iter_mut().step_by(PAGE) {
        *byte |= 0; // faults the page; preserves the byte
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness class — the defect is silent peer-data destruction on a shared mapping, never a latency; the dial9/Batch-136 annotation class; the residency axis TIES by construction — both arms fault every page, which is exactly why the correctness axis is the only discriminator). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/shared_offload_region.py _fallback_populate_write): 'Touch one byte per page via a read-modify-write so existing bytes are preserved — a peer worker may have already written KV data into this shared mmap by the time we run on a kernel without MADV_POPULATE_WRITE.' body `arr[offset : offset + length : mmap.PAGESIZE] |= 0`. + the selection law (_get_populate_write_fn): MADV_POPULATE_WRITE tried first; only EINVAL selects the fallback ('MADV_POPULATE_WRITE is not supported; falling back to per-page'); any other OSError propagates ('Only EINVAL triggers the fallback. Other OSErrors (e.g. EIO) must propagate out of __init__, not be silently masked by the fallback branch.') — the EFAULT arm raises the /dev/shm capacity diagnostic ('note that /dev/shm is shared by every process that uses it, including other data-parallel engines'). + MADV_POPULATE_WRITE was added in Linux 5.14 (value 23). THE ATOM: a prefault's contract is RESIDENCY, never CONTENT — the fallback must acquire pages without asserting contents on a mapping whose contents belong to peers; a read-modify-write with an identity argument is the minimal touch that provably cannot rewrite (OR with zero is idempotent on every byte value). THE REGIME carries the platform gate: the fallback arms only where MADV_POPULATE_WRITE is absent (pre-5.14 kernels, non-Linux shims); where the madvise path exists it is the default and peers are protected by the kernel's populate semantics. RUST SHAPE: prefault_noop_write (strided |= 0 over [offset, offset+length)) vs the zeroing defect; the selection law (EINVAL -> fallback, other errors propagate loud). REGIME: shared mmaps/shm regions prefaulted by late joiners (KV offload regions, shared arenas, multi-process ring buffers, io_uring registered shared buffers). ANTI-REGIMES: PRIVATE mappings (no peer — a fill is free); first-touch-before-any-peer (creation-time zeroing IS the initialization contract, the creator's own ftruncate-zero); kernels with MADV_POPULATE_WRITE (the fallback is unreachable). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'prefault' hits are gpu_90's shared-mapping buffer-pinning contract (COMPOSE cite — the shared-mapping family's residency half: one buffer per disjoint owned range, foreign regions out of RAM; THIS owns the prefault WRITE semantics, theirs the pinning RANGE contract) + gpu_101's residency-set RAM-fraction bound (different); 'MADV_POPULATE|noop write' zero hits; the verdict's own dedup read entries_37/73's memory-pressure faces as distinct. T0b PINNING TESTS (read before authoring): test_fallback_populate_write_preserves_bytes_and_faults_pages ('Fallback preserves existing bytes and touches every target page' — MADV_DONTNEED discards, residency [True,False,False] -> [True,True,True], mmap_obj[0] == 0xAB survives) + test_madvise_unexpected_oserror_propagates ('Only EINVAL triggers the fallback. Other OSErrors (e.g. EIO) must propagate') + test_madvise_einval_selects_fallback_for_ranked_region. UPSTREAM: present at the pin. Fixture: b463_perf_fixtures.rs f463_r4a-r4c (the preserve-and-touch, the zeroing tamper, the strided bounds). Plan 445 (the vLLM KV-offload distill pool, Batch 3 — the GOAT-lead benchable set; the plan's T5 platform-gate sibling) / Research 478. Batch 463.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the step-boundary store-deferral law. ─────────────────
        PerfRule {
            rule_id: "background-store-deferred-to-step-boundary".to_string(),
            name: "bulk stores QUEUE when offered (an append on the producing step) and submit at the NEXT engine step's start, so offloading starts after the transfers related to token sampling and the submission work never delays token generation — fence flushes are the exception: they submit AND wait immediately before block reuse, never deferred".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// The store submission runs where the store was offered — inside the
// producing step, on the engine thread, between the device work and the
// sampling transfers. The submission cost (driver prep, descriptor
// build, queue lock) lands on the token path of the very step that
// produced the KV: token generation waits for it, every step that
// stores, for the whole batch.
#![allow(dead_code)]

use std::cell::Cell;

struct Engine {
    /// jobs offered this step: (job id, payload words)
    store_jobs: Vec<(u32, u64)>,
    /// the submission count observed per step (the probe)
    submits_in_step: Cell<usize>,
    acc: Cell<u64>,
}

impl Engine {
    /// THE DEFECT: submit inline, mid-step, on the token path.
    fn step(&self, payload: &[u64]) {
        for (id, word) in &self.store_jobs {
            // the driver-prep cost, ON the producing step's critical path
            let mut a = self.acc.get();
            a = (a ^ *word).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
            let _ = *id;
            self.acc.set(a);
            self.submits_in_step.set(self.submits_in_step.get() + 1);
        }
        self.store_jobs.clear();
        // ... device phase + sampling would follow here, AFTER the waits
        let mut a = self.acc.get();
        for w in payload {
            a = (a ^ *w).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        }
        self.acc.set(a);
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: defer the store to the beginning of the next engine step, so
// that offloading starts AFTER transfers related to token sampling,
// thereby avoiding delays to token generation. prepare_store appends to
// the unsubmitted queue (O(1) on the token path); the next step's start
// submits the whole queued batch — on the async lane, overlapping that
// step's device phase instead of delaying the PREVIOUS step's token.
// Fence flushes are the exception: a flush job submits AND WAITS
// immediately (its block is about to be reused — deferral would hand a
// live block to the pool).
#![allow(dead_code)]

use std::cell::Cell;

struct Engine {
    /// the deferred queue: jobs offered, not yet submitted
    unsubmitted: std::cell::RefCell<Vec<(u32, u64)>>,
    /// fence flushes: submit AND WAIT inline, never deferred
    jobs_to_flush: std::cell::RefCell<Vec<(u32, u64)>>,
    submits_in_step: Cell<usize>,
    waits_in_step: Cell<usize>,
    acc: Cell<u64>,
}

impl Engine {
    /// offer: append only — the token path pays O(1).
    fn prepare_store(&self, id: u32, word: u64) {
        self.unsubmitted.borrow_mut().push((id, word));
    }

    /// fence: the flush job rides the inline lane — submit AND WAIT now.
    fn prepare_flush(&self, id: u32, word: u64) {
        self.jobs_to_flush.borrow_mut().push((id, word));
    }

    /// THE LAW: the next step's boundary submits the batch (the async
    /// lane) + the flush jobs inline-with-wait, BEFORE any reuse.
    fn step_boundary(&self, payload: &[u64]) {
        // flush first: submit AND wait, inline, never deferred
        for (id, word) in self.jobs_to_flush.borrow().iter() {
            let mut a = self.acc.get();
            a = (a ^ *word).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
            let _ = *id;
            self.acc.set(a);
            self.submits_in_step.set(self.submits_in_step.get() + 1);
            self.waits_in_step.set(self.waits_in_step.get() + 1); // the WAIT
        }
        self.jobs_to_flush.borrow_mut().clear();
        // the deferred batch: submitted at the boundary, off the token path
        for (id, word) in self.unsubmitted.borrow().iter() {
            let mut a = self.acc.get();
            a = (a ^ *word).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
            let _ = *id;
            self.acc.set(a);
            self.submits_in_step.set(self.submits_in_step.get() + 1);
        }
        self.unsubmitted.borrow_mut().clear();
        // ... then the step's device phase + sampling proceed
        let mut a = self.acc.get();
        for w in payload {
            a = (a ^ *w).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        }
        self.acc.set(a);
    }
}
"#.to_string(),
            context_notes: Some("MEASURED verdict-stable (m3 macOS aarch64, rustc 1.99.0, --release bench, AC power, PROVENANCE in the snapshot landing row; two-run stable): ParetoDominant — the deferred posture's producing steps carry append-only token paths while the submission work (C words/step) drains on a real worker thread concurrent with the device phase (G words/step, C < G the disclosed regime), strictly faster at every swept size; allocs deterministic (the per-call scoped-thread spawn, disclosed — the ring buffer itself preallocated, zero steady-state allocation). THE AXIS is the plan's tick-latency axis: the producing step's token path wall, buggy = C + G + S per step (submission inline before sampling) vs fixed ~ max(G + S, C-asleep-elsewhere) + the scoped-join drain. PRE-REGISTERED FALSIFIERS: (a) the flush arm never defers — a flush job submits AND waits inline in its own step (fixture-pinned); (b) a tie or any-size regression demotes the rule to decision-content. Neither fired. SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/distributed/kv_transfer/kv_connector/v1/offloading/worker.py prepare_store_kv NOTE): 'defer the store to the beginning of the next engine step, so that offloading starts AFTER transfers related to token sampling, thereby avoiding delays to token generation.' + the gate: 'Gate before queueing: no _unsubmitted_store_jobs entry.' (a non-writer marks completed WITHOUT queueing) + the flush exception (handle_preemptions): 'Pop jobs_to_flush from store_jobs into _unsubmitted_store_jobs so the existing submission loop below submits them before wait().' then `self.worker.wait(kv_connector_metadata.jobs_to_flush)` — submit AND WAIT before block reuse. + the submit site (start_kv_transfers): the deferred batch submits at the start of the next step's transfer phase. THE ATOM: the token path of step N is the wrong place for step N's store submission — the queue-then-boundary split moves the submission cost off the sampling transfers and onto the next step's start, where the async lane overlaps the device phase; the flush fence is load-bearing (a flushed block is about to be reused — its store may never defer). THE REGIME is in-rule: the overlap proxy assumes C (submission prep) < G (the step's device phase) — decode device work dominates submission prep; C > G the boundary just relocates the wait. RUST SHAPE: prepare_store appends; step_boundary submits the queue off the token path (the harness's worker thread models the async lane); prepare_flush submits AND waits inline. REGIME: engine loops whose per-step outputs drain to an async store lane (KV offload, write-behind caches, checkpoint ships, telemetry batches). ANTI-REGIMES: stores whose consumer needs THIS step's completion (the flush class — inline by necessity); steps with no async lane (single-threaded engines relocate the cost, no win — the regime condition); submission-free stores (nothing to defer). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'defer the store|_unsubmitted_store' ZERO hits; 'step boundary' hits are entries_129's gpu_70 deferred-block-release cite (release SCHEDULING at a fixed step boundary — the compose family: gpu_70 defers a RELEASE to the boundary, THIS defers a SUBMISSION off the token path — adjacent mechanisms at the same seam, cited never merged) + gpu_04/gpu_70 device-side prose; entries_08 deferred-command-flush-hoist owns the single-writer LOOP hoist (hoisting a flush out of a batch loop — different: the flush is the exception THIS defers around); streaming-first-chunk-emits-before-the-batch-threshold (entries_128) owns the FIRST-vs-steady emission gate (position-keyed batching — a different boundary). T0b PINNING TESTS (read before authoring): tests/v1/kv_connector/unit/offloading_connector/test_worker.py test_prepare_store_kv_writer_submits_store (the writer queues into _unsubmitted_store_jobs at prepare; the submission happens at start_kv_transfers) + test_prepare_store_kv_non_writer_marks_completed_without_submit ('Gate before queueing: no _unsubmitted_store_jobs entry') + test_handle_preemptions_non_writer_acks_flushed_store (the flush pop path). UPSTREAM: present at the pin. Fixture: b463_perf_fixtures.rs f463_r5a-r5d (the deferral, the flush exception, the non-writer gate, the order preservation). Plan 445 (the vLLM KV-offload distill pool, Batch 3 — the GOAT-lead benchable set) / Research 478. Batch 463.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(background_store_deferred_bench_spec()),
        },
        // ── R6 — the segmented backing-file floor (the plan's T5). ────
        PerfRule {
            rule_id: "segmented-backing-files-parallel-prefault-min-segment-floor".to_string(),
            name: "a shared region big enough to be worth it splits its backing store across a fixed count of shm files (32) so workers pre-fault the files in parallel — page-cache inserts serialize PER FILE near 10 GiB/s, so one file caps the whole region's prefault; a segment smaller than the floor (1 GiB) is not worth a file (the per-file setup cost eats the parallelism win); the Linux regime gate rides in-rule (MADV_POPULATE_WRITE is Linux 5.14+, the fallback is the per-page noop-write)".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// The whole region backs onto ONE shm file: every worker's prefault
// faults pages of the same file, and page-cache inserts serialize per
// file — the region's aggregate prefault bandwidth is one file's ~10
// GiB/s no matter how many workers fault concurrently. N workers x the
// same file = one serialized queue.
#![allow(dead_code)]

struct SharedRegion {
    /// ONE backing file for the whole region
    files: Vec<FileBacking>,
}

#[derive(Clone, Copy)]
struct FileBacking {
    segment_id: usize,
    bytes: usize,
}

/// THE DEFECT: one file, whatever the region size.
fn layout_region_unsegmented(total_bytes: usize) -> SharedRegion {
    SharedRegion {
        files: vec![FileBacking { segment_id: 0, bytes: total_bytes }],
    }
}

/// Every worker faults its own share — all shares land in the one file's
/// serialized page-cache-insert queue.
fn parallel_prefault_workers(files: &[FileBacking], workers: usize) -> usize {
    // the serialized file is the bottleneck: effective lanes = 1
    let effective_lanes = files.len().min(1);
    workers.min(effective_lanes.max(1))
}
"#.to_string(),
            fixed_code: r#"// THE LAW: split the shared region into this many shm files so workers
// pre-fault them in parallel (page-cache inserts are serialized per
// file); the segment splitter keeps every segment at or above the floor
// (1 GiB — smaller segments are not worth a file: the per-file setup,
// reservation mapping, and creator/joiner handshake eat the parallelism
// win), folding the remainder into the last segment.
#![allow(dead_code)]

#[derive(Clone, Copy)]
struct FileBacking {
    segment_id: usize,
    bytes: usize,
}

struct SharedRegion {
    files: Vec<FileBacking>,
}

const REGION_SEGMENTS: usize = 32;
const MIN_SEGMENT_BYTES: usize = 1 << 30; // 1 GiB

/// THE LAW: segment the region, floor-aware.
fn layout_region_segmented(total_bytes: usize) -> SharedRegion {
    let max_by_floor = (total_bytes / MIN_SEGMENT_BYTES).max(1);
    let count = REGION_SEGMENTS.min(max_by_floor);
    let per = total_bytes / count;
    let mut files = Vec::with_capacity(count);
    for i in 0..count {
        let bytes = if i + 1 == count { total_bytes - per * i } else { per };
        files.push(FileBacking { segment_id: i, bytes });
    }
    SharedRegion { files }
}

/// Workers prefault disjoint files in parallel: the lanes are the files.
fn parallel_prefault_workers(files: &[FileBacking], workers: usize) -> usize {
    workers.min(files.len())
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (the win is Linux page-cache-insert parallelism — serialized per shm file near 10 GiB/s — which this macOS validator host cannot price; the dial9/136 annotation class with a platform floor). THE PLAN'S T5 TASK (the platform gates INSIDE Linux-specific rules): the regime condition names the platform in-rule and the macOS anti-regime is carried. SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/shared_offload_region.py): 'Page-cache inserts are serialized per shm file, capping pre-faulting of one file near 10 GiB/s; smaller segments are not worth a file.' + `_MIN_SEGMENT_BYTES = 1 << 30` + 'Split the shared region into this many shm files so workers pre-fault them in parallel (page-cache inserts are serialized per file).' + `REGION_SEGMENTS = 32`. + the segment mechanics: 'Further segment files add a `.{i}` suffix.'; the single-file path mmaps directly, the multi-segment path builds a memfd reservation + `_map_segments` maps the files back to back. + the pinning test test_segmented_region_maps_files_back_to_back ('Rows split over three shm files mapped back to back: each worker sees the other's writes in every file, and the creator removes every file.' — the segments [4, 4, 2] pages under the test's shrunk floor, cross-file visibility via the reservation, creator removes every file). THE PLATFORM GATE (in-rule): MADV_POPULATE_WRITE was added in Linux 5.14 (value 23) — the parallel prefault story (populate_write per segment) is Linux-class; on kernels without it the per-page noop-write fallback prefaults (the sibling rule prefault-fallback-noop-write-preserves-peer-bytes owns the fallback's write semantics), still serialized per file — the segmentation win survives both populate paths; the macOS/dev/shm anti-regime is disclosure, never a claim. THE ATOM: a serialization bottleneck keyed on a container (the file) is parallelized by splitting the container, floor-bounded by per-container setup cost — more files than the floor justifies pays setup to win nothing. RUST SHAPE: layout_region_segmented (count = min(REGION_SEGMENTS, total / MIN_SEGMENT_BYTES).max(1), remainder folded into the last segment) + the lanes = files. REGIME: multi-worker shared-memory regions prefaulted at boot (KV offload regions, shared arenas, multiprocess ring buffers) on Linux-class page caches. ANTI-REGIMES: regions under the floor (one file — the splitter's own .max(1)); single-worker setups (no parallelism to buy); filesystems without per-file insert serialization (the bottleneck premise fails — measure before splitting). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'REGION_SEGMENTS|serialized per shm|_MIN_SEGMENT' ZERO hits; 'segment' hits are gpu_65's segmented-checkpoint-cheap-replay-backward (the CHECKPOINT segmentation axis — cited, different) + gpu_10's fixed-capacity resident cache (different); entries_127's page-cache mention is the config-shadow rule's family-dismissal note ('the page-cache mmap family — none a config-shadow law'). T0b PINNING TESTS (read before authoring): test_segmented_region_maps_files_back_to_back (above) + test_ftruncate_failure_cleans_up_creator ('A failed creator ftruncate must close and unlink before re-raising' — the per-file setup cost is real: the creator owns files it must clean) + test_region_is_left_out_of_core_dumps (num_segments [1, 3] — the segmentation is parameterized). UPSTREAM: present at the pin. Fixture: b463_perf_fixtures.rs f463_r6a-r6c (the segment split + lanes, the floor fold, the populate-selection platform gate). Plan 445 (the vLLM KV-offload distill pool, Batch 3 — the GOAT-lead benchable set; the plan's T5 Linux-rule task) / Research 478. Batch 463.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// R1's bench — the counted-submission axis on the replicated-page write
/// path (the B440 model-FS shape): the modeled submission is the byte-fold
/// of one page into its slot; buggy submits nw x P folds, fixed P.
#[cfg(feature = "rust_perf_bench")]
fn replicated_writer_rotation_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1_024, 4_096],
        harness: r#"
// The counted-submission axis: nw = 4 replicas of byte-identical pages;
// the modeled "submission" is the byte-fold of one page into its slot.
// Buggy: every replica folds every page (nw x P ops). Fixed: the writer
// election filters at fill — each page folded exactly once fleet-wide (P
// ops), the end state bit-identical (identical bytes into identical slots).
const PAGE_WORDS: usize = 16;
const NW: usize = 4;

#[inline]
fn fold(words: &[u64]) -> u64 {
    let mut h: u64 = 0x9E37_79B9_7F4A_7C15;
    for w in words {
        h = (h ^ *w).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= h >> 29;
    }
    h
}

pub struct Input {
    pages: Vec<u64>,
    out: std::cell::RefCell<Vec<u64>>,
    n: usize,
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0xB463_5EED_0000_0001;
    let mut pages = Vec::with_capacity(n * PAGE_WORDS);
    for _ in 0..n * PAGE_WORDS {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        pages.push(state);
    }
    Input {
        pages,
        out: std::cell::RefCell::new(vec![0u64; n]),
        n,
    }
}

pub fn run_buggy(input: &Input) {
    let mut out = input.out.borrow_mut();
    for _r in 0..NW {
        for p in 0..input.n {
            out[p] = fold(&input.pages[p * PAGE_WORDS..(p + 1) * PAGE_WORDS]);
        }
    }
}

pub fn run_fixed(input: &Input) {
    let mut out = input.out.borrow_mut();
    for r in 0..NW {
        let mut p = r;
        while p < input.n {
            out[p] = fold(&input.pages[p * PAGE_WORDS..(p + 1) * PAGE_WORDS]);
            p += NW;
        }
    }
}
"#
        .to_string(),
    }
}

/// R2's bench — the horizon-clamped staleness-scan axis: buggy re-reads
/// the growing span every step (S grows with the decode — quadratic total
/// reads); fixed scans the constant prompt-horizon window (linear).
#[cfg(feature = "rust_perf_bench")]
fn staleness_scan_horizon_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1_024, 4_096],
        harness: r#"
// The horizon-clamped staleness-scan axis (offload_prompt_only): the
// scan re-reads the group's block-id list every engine step. The decode
// grows with the request, so the step COUNT grows too (steps = n / 8)
// and the unclamped span grows with it — total reads quadratic in the
// decode length. The horizon clamps the window at the prompt (the store
// limit): total reads linear.
const MASK: usize = 1023;

pub struct Input {
    block_ids: Vec<u32>,
    table: Vec<u64>,
    prompt_blocks: usize,
    steps: usize,
    acc: std::cell::Cell<u64>,
    n: usize,
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0xB463_5EED_0000_0002;
    let mut block_ids = Vec::with_capacity(n);
    for _ in 0..n {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        block_ids.push((state >> 33) as u32);
    }
    let mut table = Vec::with_capacity(MASK + 1);
    for i in 0..=MASK {
        table.push((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    }
    Input {
        block_ids,
        table,
        prompt_blocks: 64, // the fixed prompt: the store horizon
        steps: (n / 8).max(16),
        acc: std::cell::Cell::new(0),
        n,
    }
}

#[inline]
fn read_one(input: &Input, j: usize) {
    let id = input.block_ids[j] as usize;
    input.acc.set(input.acc.get().wrapping_add(input.table[id & MASK]));
}

pub fn run_buggy(input: &Input) {
    // the unclamped scan: every step reads 0..len, len grows to n
    for s in 0..input.steps {
        let len = input.prompt_blocks
            + (input.n - input.prompt_blocks) * (s + 1) / input.steps;
        for j in 0..len {
            read_one(input, j);
        }
    }
    // the timed-region guard: the accumulation's final value is observed,
    // so LLVM cannot delete the dead-store graph behind it (the
    // absent-work class — the fixed arm's constant trip counts made the
    // whole loop statically analyzable and the first draft measured 0ns)
    std::hint::black_box(input.acc.get());
}

pub fn run_fixed(input: &Input) {
    // the horizon clamp: positions past the store limit are never stored
    // — the window stays pinned at the prompt horizon, every step
    for _s in 0..input.steps {
        for j in 0..input.prompt_blocks {
            read_one(input, j);
        }
    }
    std::hint::black_box(input.acc.get());
}
"#
        .to_string(),
    }
}

/// R3's bench — the copy-plan coalescing axis: chains of contiguous-on-
/// both-sides fragments emit one op per chain instead of one per fragment;
/// the byte set is identical, the per-op submission overhead amortizes.
#[cfg(feature = "rust_perf_bench")]
fn copy_plan_coalesce_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1_024, 4_096],
        harness: r#"
// The copy-plan coalescing axis: F fragments chained contiguously on
// both sides (CHAIN per chain, stride == size) transfer as one op per
// chain (G = F / CHAIN ops) instead of F ops; every op carries a fixed
// submission overhead (the modeled driver prep) on top of its data fold.
// The byte set moved is identical in both arms.
const CHAIN: usize = 8;
const FRAG_WORDS: usize = 32;
const OP_OVERHEAD_WORDS: usize = 32;

pub struct Input {
    data: Vec<u64>,
    runs: std::cell::RefCell<Vec<(usize, usize)>>,
    f: usize,
    acc: std::cell::Cell<u64>,
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0xB463_5EED_0000_0003;
    let mut data = Vec::with_capacity(n * FRAG_WORDS);
    for _ in 0..n * FRAG_WORDS {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data.push(state);
    }
    Input {
        data,
        runs: std::cell::RefCell::new(Vec::with_capacity(n / CHAIN + 1)),
        f: n,
        acc: std::cell::Cell::new(0),
    }
}

pub fn run_buggy(input: &Input) {
    // one op per fragment: overhead + data, F times
    let mut acc = input.acc.get();
    for frag in 0..input.f {
        for _ in 0..OP_OVERHEAD_WORDS {
            acc = acc.wrapping_mul(3).wrapping_add(1);
        }
        let base = frag * FRAG_WORDS;
        for w in 0..FRAG_WORDS {
            acc ^= input.data[base + w];
        }
    }
    input.acc.set(acc);
}

pub fn run_fixed(input: &Input) {
    // the coalesce: chains contiguous on both sides become one run each
    // (the merge pass is a linear walk over the fragment triples)
    {
        let mut runs = input.runs.borrow_mut();
        runs.clear();
        let mut acc = input.acc.get();
        let mut i = 0;
        while i < input.f {
            acc = acc.rotate_left(1).wrapping_add(i as u64); // the walk
            runs.push((i * FRAG_WORDS, CHAIN * FRAG_WORDS));
            i += CHAIN;
        }
        input.acc.set(acc);
    }
    // one op per merged run: overhead + data, G times — same bytes
    let mut acc = input.acc.get();
    let runs = input.runs.borrow();
    for (off, words) in runs.iter() {
        for _ in 0..OP_OVERHEAD_WORDS {
            acc = acc.wrapping_mul(3).wrapping_add(1);
        }
        for w in 0..*words {
            acc ^= input.data[off + w];
        }
    }
    input.acc.set(acc);
}
"#
        .to_string(),
    }
}

/// R5's bench — the tick-latency axis under the async-lane overlap proxy:
/// the buggy arm runs the submission inline on the token path; the fixed
/// arm appends (O(1)) and a real worker thread drains the queue
/// concurrently with the device phase (the disclosed regime C < G + S).
#[cfg(feature = "rust_perf_bench")]
fn background_store_deferred_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![1_024, 4_096, 16_384],
        harness: r#"
// The step-boundary deferral axis: per step the engine does a device
// phase (G words), sampling (S words), and owes a store submission
// (C words). Buggy: the submission runs INLINE before the device phase —
// the token path pays C + G + S. Fixed: prepare_store appends to a ring
// (O(1)) and a real worker thread (the async lane) drains the queue
// CONCURRENTLY with the device phase; the scoped join at the end proves
// the submission work completed (nothing leaked). The disclosed regime:
// C < G + S per step (decode device work dominates submission prep).
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

const G_WORDS: usize = 256;
const C_WORDS: usize = 96;
const S_WORDS: usize = 32;
const STEP_WORDS: usize = C_WORDS + G_WORDS + S_WORDS;

pub struct Input {
    steps: usize,
    data: Vec<u64>,
    ring: [AtomicU64; 256],
    head: AtomicUsize,
    tail: AtomicUsize,
    closed: AtomicBool,
    /// the main-thread checksum (atomic so the Input is Sync — the scoped
    /// worker borrows &Input; only the main thread touches this)
    acc: AtomicU64,
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0xB463_5EED_0000_0005;
    let mut data = Vec::with_capacity(n * STEP_WORDS);
    for _ in 0..n * STEP_WORDS {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        data.push(state);
    }
    Input {
        steps: n,
        data,
        ring: std::array::from_fn(|_| AtomicU64::new(0)),
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
        closed: AtomicBool::new(false),
        acc: AtomicU64::new(0),
    }
}

#[inline]
fn work(acc: &mut u64, words: &[u64], len: usize) {
    for w in 0..len {
        *acc = (*acc ^ words[w]).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        *acc ^= *acc >> 29;
    }
}

pub fn run_buggy(input: &Input) {
    // the submission runs INLINE on the producing step's token path
    let mut acc = input.acc.load(Ordering::Relaxed);
    let mut off = 0usize;
    for _ in 0..input.steps {
        work(&mut acc, &input.data[off..], C_WORDS);
        work(&mut acc, &input.data[off + C_WORDS..], G_WORDS);
        work(&mut acc, &input.data[off + C_WORDS + G_WORDS..], S_WORDS);
        off += STEP_WORDS;
    }
    input.acc.store(std::hint::black_box(acc), Ordering::Relaxed);
}

pub fn run_fixed(input: &Input) {
    input.head.store(0, Ordering::Relaxed);
    input.tail.store(0, Ordering::Relaxed);
    input.closed.store(false, Ordering::Relaxed);
    let mut acc = input.acc.load(Ordering::Relaxed);
    std::thread::scope(|scope| {
        // the async lane: drain submitted stores while the engine steps
        scope.spawn(|| {
            let mut wacc: u64 = 0;
            loop {
                let h = input.head.load(Ordering::Acquire);
                if input.closed.load(Ordering::Acquire)
                    && h == input.tail.load(Ordering::Acquire)
                {
                    break;
                }
                if h < input.tail.load(Ordering::Acquire) {
                    let off = h * STEP_WORDS;
                    work(&mut wacc, &input.data[off..], C_WORDS);
                    input.head.store(h + 1, Ordering::Release);
                } else {
                    std::thread::yield_now();
                }
            }
        });
        // the producing steps: append (O(1)) + device phase + sampling
        let mut off = 0usize;
        for step in 0..input.steps {
            input.ring[step & 255].store(step as u64, Ordering::Relaxed);
            input.tail.store(step + 1, Ordering::Release);
            work(&mut acc, &input.data[off + C_WORDS..], G_WORDS);
            work(&mut acc, &input.data[off + C_WORDS + G_WORDS..], S_WORDS);
            off += STEP_WORDS;
        }
        input.closed.store(true, Ordering::Release);
    });
    input.acc.store(std::hint::black_box(acc), Ordering::Relaxed);
}
"#
        .to_string(),
    }
}
