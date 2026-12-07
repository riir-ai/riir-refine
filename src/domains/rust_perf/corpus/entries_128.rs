//! Batch 460 — the 12-02 delta-sweep staged pool's slice B `rust_perf`
//! half (Plan 444; the pool record in the Batch 459 landing row of
//! `.distill/001_mining_queue_snapshot.md` + the T0 receipts in Research
//! 476/477). TWO rules, `entries_128`:
//!
//! R4 `store-fence-keys-on-write-candidate-superset` (concurrency):
//! vllm-project/vllm @ `bf60474` ("[Perf][KV Offload] Avoid unnecessary
//! store fences during async loads" #68860, Apache-2.0; T0 re-clone
//! 2026-12-07, the commit resolves at origin/main tip `b338d208`, the
//! diff + the five-arm test matrix byte-verified at the pin).
//!
//! R5 `streaming-first-chunk-emits-before-the-batch-threshold` (io):
//! ggml-org/llama.cpp @ `eaa71ea` ("mtmd : emit the first Drama 3
//! streaming audio frame immediately" #33512, MIT; same clone, the
//! commit resolves at tip `8e821c7`, the diff + the 11-case table
//! byte-verified at the pin).
//!
//! BOTH suggestion-only NotBenchable-by-domain (the dial9/136 annotation
//! class: the win metrics are serving-scheduler coherence and stream
//! head latency; the routing contracts, the superset model, the
//! position-keyed gate and the falsifiers are CPU-testable and ARE the
//! fixtures). ALL carry full `context_notes`.
//!
//! Fixture arms EMBEDDED in `fixed_code` AND the standalone preflight
//! `fixtures/b460_perf_fixtures.rs` executed BEFORE entry (debug AND
//! -O). NOTHING INVENTED — every quote read at the clones at the pins
//! (`.raw/delta1202/`).
use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b460_rules() -> Vec<PerfRule> {
    vec![
        // ── R4 — the fence-predicate completeness law. ──
        PerfRule {
            rule_id: "store-fence-keys-on-write-candidate-superset".to_string(),
            name: "a safety fence/flush keyed on resource overlap must enumerate every path that may write the resource in the window, never the subset the code happens to track".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// The fence flushes pending stores whose SOURCE blocks this step
// "allocated". Zeroing, CoW copies, sibling-connector loads and the
// scheduled forward's block table all write blocks that never enter
// the set — a pending store whose source is overwritten unfenced
// serves torn data.
#![allow(dead_code)]

use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct JobId(u32);

struct PendingStore {
    id: JobId,
    source_blocks: Vec<u64>,
}

/// THE DEFECT: only this connector's own allocations.
#[derive(Default)]
struct AllocatedBlockIds {
    blocks: HashSet<u64>,
}

impl AllocatedBlockIds {
    fn add_allocation(&mut self, b: u64) {
        self.blocks.insert(b);
    }
    fn overlaps(&self, blocks: &[u64]) -> bool {
        blocks.iter().any(|b| self.blocks.contains(b))
    }
}

fn fences_for(pending: &[PendingStore], allocated: &AllocatedBlockIds) -> Vec<JobId> {
    pending
        .iter()
        .filter(|s| allocated.overlaps(&s.source_blocks))
        .map(|s| s.id)
        .collect()
}

#[test]
fn allocated_subset_misses_the_forward_write() {
    let pending = vec![PendingStore { id: JobId(1), source_blocks: vec![10] }];
    let mut allocated = AllocatedBlockIds::default();
    // This step writes block 10 via the scheduled forward's block table
    // (a post-prefix row / MTP reservation) — no allocation happened:
    // allocated.add_allocation is never called.
    assert!(fences_for(&pending, &allocated).is_empty());
    // The forward overwrites block 10 — the pending store's source —
    // unfenced. The store lands torn into a block that moved on.
}
"#.to_string(),
            fixed_code: r#"// The fix renames the set to what it must answer: blocks that MAY be
// written in the step. Every write path feeds it — the connector's
// load destinations, sibling-managed allocations (destinations
// unknown here) when no local load runs, the step's zeroing ids, CoW
// copy destinations, and every post-prefix row of the scheduled
// forward's block table including reservations. Null slots (0)
// preserve transfer offsets and are excluded. A completed store is
// gone from the pending set — no fence owed.
#![allow(dead_code)]

use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct JobId(u32);

struct PendingStore {
    id: JobId,
    source_blocks: Vec<u64>,
}

/// Blocks that may be written in the current step.
#[derive(Default)]
struct WriteCandidateBlockIds {
    blocks: HashSet<u64>,
}

impl WriteCandidateBlockIds {
    fn add(&mut self, b: u64) {
        if b != 0 {
            self.blocks.insert(b); // the null slot is not a block
        }
    }
    fn overlaps(&self, blocks: &[u64]) -> bool {
        blocks.iter().any(|b| *b != 0 && self.blocks.contains(b))
    }
}

fn fences_for(pending: &[PendingStore], writes: &WriteCandidateBlockIds) -> Vec<JobId> {
    pending
        .iter()
        .filter(|s| writes.overlaps(&s.source_blocks))
        .map(|s| s.id)
        .collect()
}

#[test]
fn every_write_path_fences() {
    let pending = vec![PendingStore { id: JobId(1), source_blocks: vec![10, 11] }];
    for write in [10_u64, 11] {
        let mut w = WriteCandidateBlockIds::default();
        w.add(write); // any path reaching the source fences the store
        assert_eq!(fences_for(&pending, &w), vec![JobId(1)]);
    }
    let mut w = WriteCandidateBlockIds::default();
    w.add(0); // the null slot: excluded, never a fence
    assert!(fences_for(&pending, &w).is_empty());
}

#[test]
fn a_completed_store_needs_no_fence() {
    let mut w = WriteCandidateBlockIds::default();
    w.add(10);
    // The store finished during the load — it is not pending:
    let pending: Vec<PendingStore> = vec![];
    assert!(fences_for(&pending, &w).is_empty());
}
"#.to_string(),
            context_notes: Some("SOURCE: vllm-project/vllm @ bf6047487bd35730f1d22c0f74c9609bd3b39505 ('[Perf][KV Offload] Avoid unnecessary store fences during async loads' #68860, Apache-2.0; T0 re-clone 2026-12-07, the commit resolves at origin/main tip b338d208, quotes byte-verified at the pin). The rename IS the law: `_current_batch_allocated_block_ids` -> `_current_batch_write_candidate_block_ids`, comment verbatim: 'Blocks that may be written in the current engine step. update_state_after_alloc adds this connector's load destinations. Every step also takes zeroing and CoW ids from SchedulerOutput. A scheduled forward, including a same-step sync load, also adds every post-prefix block in its block table, including MTP reservations.'; the sibling arm verbatim: 'Includes sibling-managed loads, whose destinations are unknown here.' (added when num_external_tokens == 0 — no local load, so post-prefix allocations could be sibling connectors' load destinations); the null slot verbatim: 'Null slots preserve transfer offsets and are excluded from fences.'; the five-arm test matrix (swa-store-pending / swa-store-finished / mixed-swa-zeroing / gdn-mtp-reservation / gdn-mtp-sync-reservation) docstring verbatim: 'Fence a pending store from blocks this step can overwrite. A sync load shares its step with the forward, so the block-table scan still fences an untouched MTP reservation.'; the completion half pinned by the tail assert: jobs_to_flush == (set() if store_finishes_during_load else overlapping_stores). ERROR ASYMMETRY (the decision content): a false-positive fence costs ONE redundant flush; a false-negative corrupts data silently — the fence set errs toward superset, never toward the tracked subset. ADJUDICATIONS (both directions): `proxy-causality-fence-elision` (gpu_172, kernel_opt, B425) owns DEVICE-side fence PLACEMENT/causality (elide fences a transitive causal chain already orders) — THIS owns the HOST-side scheduler fence PREDICATE (what set triggers the flush); different substrate, opposite failure directions (their too-WIDE fence wastes, this too-NARROW fence corrupts) — cite, never merge. `deferred-command-flush-hoist-out-of-batch-loop` (entries_08, B342) owns flush FREQUENCY (hoist to ONE flush after the loop) — THIS owns flush PREDICATE; compose (the hoisted flush still needs the right key set). `compiled-handle-direct-launch-key-completeness` (B338 TileQuant) + `pipeline-cache-key-covers-every-function-constant` own cache-KEY completeness — THIS is the fence-side twin: a safety predicate's input set must cover every write path, both are 'enumerate the full axis/set or the gate silently misses'. `lower-bound-precheck-understates-never-fabricates` (B375) is the OPPOSITE polarity of the same asymmetry discipline (refuse errs toward no-action; fence errs toward action) — both pin the cheap-error direction, cite. `graph-fallback-coverage-ladder` (B336) derives coverage for a cache ladder — family (coverage completeness), different mechanism. REGIME: any deferred-write/coherence window — pending jobs whose sources must stay stable while other work in the same window may overwrite them (KV-offload schedulers, cache flushes, write-back coalescers, DMA into buffers with pending readers). ANTI-REGIME: the write set is provably closed AND cheap to compute exactly (use the exact set); a fence whose false positive is NOT cheap (an expensive flush on a hot path) needs measurement first, never superset-by-default. NotBenchable-by-domain (serving-scheduler coherence; the fixtures pin the superset, the subset-miss falsifier, the completed-store exemption and the null-slot exclusion). P113: their own landed decision (the rename is upstream at the pin) — outbound-PR surface EMPTY. Fixture b460_perf F1 (R4a any-write-path overlap; R4b the allocated-subset miss falsifier; R4c the completed-store exemption; R4d the null-slot exclusion). Plan 444 (the 12-02 delta-sweep staged pool, slice B). Batch 460. BATCH-463 RIDER FACE (count-neutral — Research 478's lead (a), commit `b5d252b`, rides HERE never a new rule): the fence's READ-NOT-WRITE clause — 'Same-dtype attention groups do not request KV zeroing. The shared hit itself must not be treated as a write' (tests/v1/kv_connector/unit/offloading_connector/test_scheduler.py:6645-6647, byte-verified at the pin 2026-12-07): the fence keys on WRITES, and a shared sliding-window hit is a READ — the inverse direction of the completeness law (the superset enumerates write candidates; the shared-hit clause keeps reads out of it).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the stream-head-vs-steady-batch split law. ──
        PerfRule {
            rule_id: "streaming-first-chunk-emits-before-the-batch-threshold".to_string(),
            name: "a streaming emission gate with a steady-state batch threshold keys the FIRST emission on position (emit at one unit), keeping the threshold for steady chunks; a uniform threshold adds its full window to first-unit latency".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// The streaming gate is uniform: every emission waits for the full
// batch window. The listener waits chunk_frames × frame_time before
// the FIRST unit — for 0.33 s chunks that is 2.3 s of silence at the
// stream head.
#![allow(dead_code)]

struct StreamEmitter {
    decoded: usize,
    total: usize,
    /// frames per codec call when streaming (0.33 s).
    chunk_frames: usize,
    emitted: Vec<usize>,
}

impl StreamEmitter {
    fn new(total: usize) -> Self {
        Self { decoded: 0, total, chunk_frames: 7, emitted: Vec::new() }
    }

    /// THE DEFECT: one uniform gate for every emission.
    fn tick(&mut self) -> bool {
        let buffered = self.total - self.decoded;
        if buffered >= self.chunk_frames {
            self.emitted.push(self.chunk_frames.min(buffered));
            self.decoded += self.chunk_frames.min(buffered);
            true
        } else {
            false
        }
    }
}

#[test]
fn uniform_threshold_holds_the_first_frame() {
    let mut e = StreamEmitter::new(8);
    let first = if e.tick() { e.emitted[0] } else { usize::MAX };
    // The first emission carried SEVEN frames — the head waited the
    // whole batch window:
    assert_eq!(first, 7);
    assert!(first > 1, "the head latency is the batch window");
}
"#.to_string(),
            fixed_code: r#"// The gate keys the chunk size on emission POSITION: the first chunk
// leaves at one unit, steady chunks keep the throughput batch. The
// flush path bypasses the threshold entirely. Only advance past a
// batch after it decodes.
#![allow(dead_code)]

struct StreamEmitter {
    decoded: usize,
    total: usize,
    /// frames per codec call when streaming (0.33 s).
    chunk_frames: usize,
    emitted: Vec<usize>,
}

impl StreamEmitter {
    fn new(total: usize) -> Self {
        Self { decoded: 0, total, chunk_frames: 7, emitted: Vec::new() }
    }

    /// THE FIX: `decoded == 0` (nothing emitted yet) wants ONE frame.
    fn tick(&mut self) -> bool {
        let buffered = self.total - self.decoded;
        if buffered == 0 {
            return false;
        }
        let want = if self.decoded == 0 { 1 } else { self.chunk_frames };
        if buffered >= want {
            self.emitted.push(want.min(buffered));
            self.decoded += want.min(buffered);
            true
        } else {
            false
        }
    }

    /// The flush path: no threshold, everything buffered leaves.
    fn flush(&mut self) -> usize {
        let rest = self.total - self.decoded;
        if rest > 0 {
            self.emitted.push(rest);
            self.decoded = self.total;
        }
        rest
    }
}

#[test]
fn first_chunk_is_one_frame_steady_is_the_batch() {
    let mut e = StreamEmitter::new(30);
    assert!(e.tick());
    assert_eq!(e.emitted[0], 1, "the head leaves immediately");
    while e.tick() {}
    assert_eq!(e.emitted[1..], [7, 7, 7, 7], "steady chunks keep the batch");
}

#[test]
fn flush_emits_the_remainder_without_the_threshold() {
    let mut e = StreamEmitter::new(5);
    e.tick();
    assert_eq!(e.flush(), 4, "the flush bypasses the threshold");
    assert_eq!(e.decoded, 5);
}
"#.to_string(),
            context_notes: Some("SOURCE: ggml-org/llama.cpp @ eaa71ea ('mtmd : emit the first Drama 3 streaming audio frame immediately' #33512, MIT; T0 re-clone 2026-12-07, the commit resolves at tip 8e821c7, quotes byte-verified at the pin). The fix line verbatim: `const size_t chunk_frames = type == MTMD_GEN_AUDIO_TYPE_DRAMA3 && n_decoded == 0 ? 1 : 7;` — the chunk size keyed on emission POSITION (n_decoded == 0), never on buffer state alone. The old gate verbatim (removed by the diff): `if (stream && codes_buf.size() / n_cb - n_decoded >= stream_frames)` + '// frames per codec call when streaming (0.33 s)' + `static constexpr size_t stream_frames = 7;` — the head waited 7 x 0.33 s of silence. The helper's contract comment verbatim: 'Drain complete frames in codec batches. Only advance past a batch after it decodes.' — the flush arm (`decode_wav(true)`) bypasses the threshold; the streaming arm keeps it steady. The 11-case table pins the position-keyed shape (drama stream frames=1 -> {1} before eos; fish stream 2 -> {2} at flush). ADJUDICATIONS (both directions): `ane-prediction-gap-fewer-bigger-calls` (ane corpus) is the THROUGHPUT pole — fewer, bigger calls win at ANE prefill; THIS is the LATENCY pole at the stream head; the pair is one two-regime law keyed by WHAT WAITS (an accelerator queue batches, a human listener does not) — cite both directions, never merge. `io-completion-batch-padded-to-interrupt-threshold` (gpu_173 R13, B427) pads steady io batches TO the device threshold — the steady-state half of THIS rule; compose (pad steady chunks; never pad the head). `deferred-command-flush-hoist-out-of-batch-loop` (entries_08, B342) owns flush FREQUENCY — THIS owns the head-vs-steady batch split; compose. `io-gpu-preemption-dispatch-budget` (gpu_161 R1, B398) splits work past a preemption budget — a different split axis (preemption cost, not head latency); cite. REGIME: streaming emissions with a consumer waiting on the first unit (audio, tokens, video frames); batch codecs amortizing a per-call cost over a chunk. ANTI-REGIME: the consumer is throughput-bound and never waits on a first unit (uniform batching is optimal); the per-call cost is ~zero (no threshold needed); the first unit cannot decode alone (codec frame dependencies — then the honest floor is one decode unit, not zero). NotBenchable-by-domain (head latency is a serving metric; the position-keyed gate, the steady threshold and the uniform falsifier are CPU-testable and ARE the fixtures). P113: their own landed decision (the position-keyed line is upstream at the pin) — outbound-PR surface EMPTY. Fixture b460_perf F2 (R5a the first chunk at one frame + steady at the batch; R5b the steady threshold holds a sub-threshold remainder; R5c the flush bypass; R5d the uniform-threshold falsifier). Plan 444 (the 12-02 delta-sweep staged pool, slice B). Batch 460.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
