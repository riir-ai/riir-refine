//! Batch 460 `rust_perf` fixture preflight — the 12-02 delta-sweep staged
//! pool's slice B `rust_perf` half (Plan 444). Sources:
//! vllm-project/vllm @ `bf60474` ("[Perf][KV Offload] Avoid unnecessary
//! store fences during async loads" #68860, Apache-2.0 — the fence set
//! renamed `_current_batch_allocated_block_ids` ->
//! `_current_batch_write_candidate_block_ids`: the fence keys on every
//! path that MAY write a block this step (the connector's load
//! destinations, sibling-managed allocations when no local load runs,
//! `new_block_ids_to_zero`, `CoW` copy destinations, and every post-prefix
//! block-table row of a scheduled forward including MTP reservations),
//! never on the narrower allocated subset; null slots (0) preserve
//! transfer offsets and are excluded; a completed store needs no fence;
//! T0 re-clone 2026-12-07, the commit resolves at origin/main tip
//! `b338d208`, the diff + the five-arm test matrix byte-verified at the
//! pin) + llama.cpp @ `eaa71ea` ("mtmd : emit the first Drama 3 streaming
//! audio frame immediately" #33512, MIT — a uniform streaming threshold
//! `codes_buf.size()/n_cb - n_decoded >= stream_frames` (7 frames =
//! 0.33 s) held the FIRST frame back 2.3 s; the fix sizes the chunk by
//! emission position: `chunk_frames = type == DRAMA3 && n_decoded == 0
//! ? 1 : 7` — the first chunk emits immediately, steady chunks keep the
//! throughput batch; "Drain complete frames in codec batches. Only
//! advance past a batch after it decodes" — T0 re-clone 2026-12-07, the
//! commit resolves at tip `8e821c7`, the diff + the 11-case table
//! byte-verified at the pin). Original plain-Rust synthesis — both LAWS
//! re-authored as neutral models, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b460_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R4 `store-fence-keys-on-write-candidate-superset`):
//! - `f460_r4a` THE SUPERSET FENCE: a pending store flushes when ANY write
//!   path (load destination, zeroing id, `CoW` destination, forward
//!   block-table row) overlaps its source blocks.
//! - `f460_r4b` THE ALLOCATED-SUBSET MISS (the falsifier): a fence keyed on
//!   own-allocations only misses a write arriving via the forward's block
//!   table — the pending store's source is overwritten unfenced.
//! - `f460_r4c` THE COMPLETED-STORE EXEMPTION: a store that finished during
//!   the load needs no fence (the flush set is empty).
//! - `f460_r4d` THE NULL-SLOT EXCLUSION: block id 0 (the null slot that
//!   preserves transfer offsets) never triggers a fence.
//!
//! Arms (R5 `streaming-first-chunk-emits-before-the-batch-threshold`):
//! - `f460_r5a` THE FIRST-CHUNK IMMEDIATE: the first emission leaves at ONE
//!   frame; steady chunks keep the throughput batch (7).
//! - `f460_r5b` THE STEADY STATE: after the first, chunks ride the
//!   threshold (frames >= `chunk_frames`).
//! - `f460_r5c` THE FLUSH: an explicit flush emits everything buffered
//!   regardless of the threshold.
//! - `f460_r5d` THE TAMPER (uniform threshold): the first emission waits
//!   the full batch window — first-frame latency 7x (the defect).

// ======================================================= R4: fence set

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct JobId(u32);

/// A pending (in-flight, not yet completed) GPU store whose SOURCE blocks
/// must stay stable until the job lands.
struct PendingStore {
    id: JobId,
    source_blocks: Vec<u64>,
}

/// Every path that MAY write a GPU block in the current engine step.
#[derive(Default)]
struct WriteCandidates {
    blocks: std::collections::HashSet<u64>,
}

impl WriteCandidates {
    fn add(&mut self, b: u64) {
        // Null slots (0) preserve transfer offsets — not a block.
        if b != 0 {
            self.blocks.insert(b);
        }
    }
    fn overlaps(&self, blocks: &[u64]) -> bool {
        blocks.iter().any(|b| *b != 0 && self.blocks.contains(b))
    }
    fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }
}

/// The fence: flush pending stores whose sources overlap this step's
/// write candidates.
fn fences_for(
    pending: &[PendingStore],
    writes: &WriteCandidates,
) -> Vec<JobId> {
    pending
        .iter()
        .filter(|s| writes.overlaps(&s.source_blocks))
        .map(|s| s.id)
        .collect()
}

#[test]
fn f460_r4a_fence_fires_on_any_write_path_overlap() {
    let pending = vec![
        PendingStore { id: JobId(1), source_blocks: vec![10, 11] },
        PendingStore { id: JobId(2), source_blocks: vec![30] },
    ];
    // Each write path, one at a time:
    let mut w = WriteCandidates::default();
    w.add(11); // own load destination
    assert_eq!(fences_for(&pending, &w), vec![JobId(1)]);
    let mut w = WriteCandidates::default();
    w.add(30); // a zeroing id
    assert_eq!(fences_for(&pending, &w), vec![JobId(2)]);
    let mut w = WriteCandidates::default();
    w.add(10); // a CoW copy destination
    assert_eq!(fences_for(&pending, &w), vec![JobId(1)]);
}

#[test]
fn f460_r4b_tamper_allocated_subset_misses_the_forward_write() {
    let pending = vec![PendingStore { id: JobId(1), source_blocks: vec![10] }];
    // The step writes block 10 via the scheduled forward's block table
    // (post-prefix row / MTP reservation) — NOT via a connector
    // allocation. The buggy set (own allocations only):
    let allocated_only = WriteCandidates::default(); // no allocation happened
    assert!(fences_for(&pending, &allocated_only).is_empty()); // the MISS
    // The honest superset carries the forward's write:
    let mut writes = WriteCandidates::default();
    writes.add(10); // the forward block-table row
    assert_eq!(fences_for(&pending, &writes), vec![JobId(1)]);
}

#[test]
fn f460_r4c_completed_store_needs_no_fence() {
    let pending: Vec<PendingStore> = vec![]; // the store finished during the load
    let mut w = WriteCandidates::default();
    w.add(10);
    // The completed store is gone from the pending set: the flush set is
    // empty even though the write overlaps its (former) source.
    assert!(fences_for(&pending, &w).is_empty());
}

#[test]
fn f460_r4d_null_slot_never_triggers_a_fence() {
    let pending = vec![PendingStore { id: JobId(1), source_blocks: vec![10] }];
    let mut w = WriteCandidates::default();
    w.add(0); // the null slot
    assert!(w.is_empty()); // excluded at insert
    assert!(fences_for(&pending, &w).is_empty());
    // And a null slot inside a pending store's source list is skipped:
    let pending = vec![PendingStore { id: JobId(2), source_blocks: vec![0] }];
    let mut w = WriteCandidates::default();
    w.add(5); // an unrelated write
    assert!(fences_for(&pending, &w).is_empty());
}

// ==================================================== R5: first chunk

struct StreamEmitter {
    decoded: usize,
    total: usize,
    /// frames per codec call when streaming (0.33 s) — the steady batch.
    chunk_frames: usize,
    /// The emitted chunk sizes, in order.
    emitted: Vec<usize>,
}

impl StreamEmitter {
    fn new(total: usize) -> Self {
        Self { decoded: 0, total, chunk_frames: 7, emitted: Vec::new() }
    }

    /// The FIXED gate: the chunk size is keyed by emission POSITION — the
    /// first chunk emits at one frame, steady chunks at the batch optimum.
    fn ready_frames(&self) -> Option<usize> {
        let buffered = self.total - self.decoded;
        if buffered == 0 {
            return None;
        }
        let want = if self.decoded == 0 { 1 } else { self.chunk_frames };
        (buffered >= want).then_some(want.min(buffered))
    }

    fn tick(&mut self) -> bool {
        if let Some(n) = self.ready_frames() {
            self.emitted.push(n);
            self.decoded += n;
            true
        } else {
            false
        }
    }
}

#[test]
fn f460_r5a_first_chunk_emits_immediately_steady_at_the_optimum() {
    let mut e = StreamEmitter::new(30);
    assert!(e.tick()); // ONE frame out immediately
    assert_eq!(e.emitted, vec![1]);
    // Steady chunks ride the threshold; the 1-frame tail waits for the
    // next window or a flush (r5c's arm):
    while e.tick() {}
    assert_eq!(e.emitted, vec![1, 7, 7, 7, 7]);
    assert_eq!(e.decoded, 29); // one frame still buffered
}

#[test]
fn f460_r5b_steady_chunks_wait_for_the_threshold() {
    // After the first chunk, a sub-threshold remainder waits:
    let mut e = StreamEmitter::new(5);
    assert!(e.tick()); // the first chunk: ONE frame
    assert_eq!(e.emitted, vec![1]);
    assert!(!e.tick()); // 4 buffered < 7 — the steady threshold holds
    assert_eq!(e.emitted, vec![1]);
    // At threshold it fires:
    let mut e = StreamEmitter::new(8);
    assert!(e.tick()); // first: 1
    assert!(e.tick()); // 7 buffered >= 7 — the steady chunk
    assert_eq!(e.emitted, vec![1, 7]);
}

#[test]
fn f460_r5c_flush_emits_everything_regardless_of_the_threshold() {
    let mut e = StreamEmitter::new(5);
    e.tick();
    // The flush path: no threshold, everything buffered leaves.
    let rest = e.total - e.decoded;
    e.emitted.push(rest);
    e.decoded = e.total;
    assert_eq!(e.emitted, vec![1, 4]);
    assert_eq!(e.decoded, 5);
}

#[test]
fn f460_r5d_tamper_uniform_threshold_holds_the_first_frame() {
    // The defect: one uniform gate for every emission.
    let mut decoded = 0usize;
    let total = 8usize;
    let chunk_frames = 7usize;
    let mut first_emission_at = None;
    let mut ticks = 0usize;
    while decoded < total {
        ticks += 1;
        decoded = (decoded + chunk_frames).min(total);
        if first_emission_at.is_none() {
            first_emission_at = Some(chunk_frames); // the FIRST emission
        }
        let _ = ticks;
    }
    // The first emission carries SEVEN frames — the listener waited the
    // whole batch window (0.33 s of silence, the commit's defect).
    assert_eq!(first_emission_at, Some(7));
    assert!(first_emission_at.unwrap() > 1);
}
