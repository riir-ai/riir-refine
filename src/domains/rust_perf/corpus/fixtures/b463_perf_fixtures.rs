//! Batch 463 `rust_perf` fixture preflight — the vLLM KV-offload distill
//! pool's Batch 3 (Plan 445; Research 478; the delegated-verdict AGREE
//! round 1 session `88118368…` gated this authoring batch). Source:
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-07 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL; blobless clone;
//! all five staged lead commits resolve; every quote byte-verified at the
//! pin; Apache-2.0). The batch: the GOAT-lead benchable set — the
//! writer-rotation election (R1), the staleness-scan horizon (R2), the
//! copy-plan coalescing (R3), the prefault noop-write (R4), the
//! step-boundary store deferral (R5), and the segmented-backing floor
//! (R6, the plan's T5 Linux rule).
//!
//! Original plain-Rust synthesis — every LAW re-authored as a neutral
//! model, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b463_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `replicated-identical-page-writer-rotation`):
//! - `f463_r1a` THE ROTATION ELECTION: nw = 2 replicas of 8 pages; the
//!   masks alternate (rank 0 takes the evens, rank 1 the odds) and the
//!   enumeration agrees with `is_writer` — the pinning test's own shape.
//! - `f463_r1b` THE UNION PARITY: the union of both ranks' filtered plans
//!   covers every page exactly once; the end state is fully written.
//! - `f463_r1c` THE ANTI-REGIME: `num_writers` = 1 (per-rank-private bytes)
//!   submits everything from every rank — no election to make.
//! - `f463_r1d` THE TAMPER (the falsifier class): a non-rank-consistent id
//!   (each replica derives its own id) forks the masks and leaves a page
//!   NO rank writes — caught by the union-coverage assert.
//!
//! Arms (R2 `staleness-scan-bounded-by-store-horizon`):
//! - `f463_r2a` THE HORIZON CLAMP: over a decoding request's steps the
//!   unclamped scan's total reads exceed the decode length (the quadratic
//!   class) while the clamped scan's total stays below it — the pinning
//!   test's own bound, mirrored.
//! - `f463_r2b` THE START CLAMP: positions before the first live chunk are
//!   never re-read (already offloaded).
//! - `f463_r2c` THE RESUMABLE EXCEPTION: limit = None (a streaming update
//!   may raise it) leaves the pre-extend bound — no horizon clamp.
//!
//! Arms (R3 `copy-plan-coalesces-contiguous-regions`):
//! - `f463_r3a` THE INTRA-RUN COLLAPSE: a run whose fragments pack
//!   contiguously on both sides collapses to one fragment.
//! - `f463_r3b` THE CROSS-RUN MERGE: adjacent single-fragment runs sharing
//!   both boundaries merge into one.
//! - `f463_r3c` THE GAP STAYS SPLIT: a canonical-side gap refuses the
//!   merge (merging would move foreign bytes).
//! - `f463_r3d` THE BYTE PARITY: coalesced and un-coalesced plans cover the
//!   identical byte set (a coverage bitmap, every byte exactly once).
//!
//! Arms (R4 `prefault-fallback-noop-write-preserves-peer-bytes`):
//! - `f463_r4a` THE PRESERVE-AND-TOUCH: every page in range is touched and
//!   the peer's byte survives.
//! - `f463_r4b` THE ZEROING TAMPER: the fill arm destroys the peer byte —
//!   the defect, pinned as the negative.
//! - `f463_r4c` THE STRIDED BOUNDS: exactly one touch per page, no touch
//!   outside [offset, offset + length).
//!
//! Arms (R5 `background-store-deferred-to-step-boundary`):
//! - `f463_r5a` THE DEFERRAL: the producing step's token path pays no
//!   submission; the next boundary submits the whole batch.
//! - `f463_r5b` THE FLUSH EXCEPTION: a flush job submits AND waits in its
//!   own step — never deferred.
//! - `f463_r5c` THE NON-WRITER GATE: a non-writer marks completed without
//!   queueing (no unsubmitted entry).
//! - `f463_r5d` THE ORDER PRESERVATION: the deferred batch submits in
//!   queue order.
//!
//! Arms (R6 `segmented-backing-files-parallel-prefault-min-segment-floor`):
//! - `f463_r6a` THE SEGMENT SPLIT: a region over the floor splits into at
//!   most `REGION_SEGMENTS` files, each worker's lane its own file.
//! - `f463_r6b` THE FLOOR FOLD: a region under the floor stays one file;
//!   the remainder folds into the last segment (never a below-floor file).
//! - `f463_r6c` THE PLATFORM GATE: only EINVAL selects the fallback; any
//!   other `OSError` propagates loud (never masked).

#![allow(dead_code)]

// ─────────────────────────────────────────────────────────────────────
// R1 — the writer-rotation election
// ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct R1Mapping {
    num_writers: u32,
    writer_index: u32,
}

impl R1Mapping {
    fn is_writer(&self, canonical_page_id: u32) -> bool {
        canonical_page_id % self.num_writers == self.writer_index
    }
}

/// the rank-consistent canonical id: (local page / `blocks_per_chunk`) + skip
fn r1_canonical_id(local_page: usize, blocks_per_chunk: usize, skip: usize) -> u32 {
    ((local_page / blocks_per_chunk) + skip) as u32
}

fn r1_fill_filtered(
    pages: usize,
    m: &R1Mapping,
    blocks_per_chunk: usize,
    skip: usize,
) -> Vec<usize> {
    // the fill keeps the PAGES whose canonical id this rank writes
    (0..pages)
        .filter(|p| m.is_writer(r1_canonical_id(*p, blocks_per_chunk, skip)))
        .collect()
}

#[test]
fn f463_r1a_rotation_election() {
    // 8 pages, blocks_per_chunk 4, skip 2 -> canonical ids 2..=5 (per the
    // pinning test's derivation shape); nw = 2: the masks alternate.
    let rank0 = R1Mapping {
        num_writers: 2,
        writer_index: 0,
    };
    let rank1 = R1Mapping {
        num_writers: 2,
        writer_index: 1,
    };
    let pages = 8;
    let m0 = r1_fill_filtered(pages, &rank0, 4, 2);
    let m1 = r1_fill_filtered(pages, &rank1, 4, 2);
    // the election is by canonical id: page p's id is 2 + p / 4; both
    // ranks derive the SAME ids, so the masks partition the pages
    let expect0: Vec<usize> = (0..pages)
        .filter(|p| r1_canonical_id(*p, 4, 2) % 2 == 0)
        .collect();
    let expect1: Vec<usize> = (0..pages)
        .filter(|p| r1_canonical_id(*p, 4, 2) % 2 == 1)
        .collect();
    assert_eq!(m0, expect0);
    assert_eq!(m1, expect1);
    // alternating: no page in both masks
    assert!(m0.iter().all(|p| !m1.contains(p)));
    assert!(!m0.is_empty() && !m1.is_empty());
}

#[test]
fn f463_r1b_union_parity() {
    // four replicas of 64 pages: the union of the four filtered plans
    // covers every page exactly once (each page one elected writer)
    let pages = 64;
    let maps: Vec<R1Mapping> = (0..4)
        .map(|i| R1Mapping {
            num_writers: 4,
            writer_index: i,
        })
        .collect();
    let mut coverage = vec![0u32; pages];
    let mut total_ops = 0usize;
    for m in &maps {
        let ops = r1_fill_filtered(pages, m, 4, 0);
        total_ops += ops.len();
        for p in ops {
            coverage[p] += 1;
        }
    }
    assert_eq!(total_ops, pages, "P ops fleet-wide, not nw x P");
    assert!(coverage.iter().all(|c| *c == 1), "every page exactly once");
}

#[test]
fn f463_r1c_anti_regime_private_pages() {
    // per-rank-private bytes: num_writers = 1 — the plan submits
    // everything from every rank; nothing to elect on
    let pages = 8;
    let solo = R1Mapping {
        num_writers: 1,
        writer_index: 0,
    };
    let ops = r1_fill_filtered(pages, &solo, 4, 0);
    assert_eq!(ops.len(), pages, "num_writers = 1 submits everything");
}

#[test]
fn f463_r1d_tamper_forked_ids() {
    // THE FALSIFIER CLASS: a NON-rank-consistent id — each replica folds
    // its own bias into the id — forks the masks. rank0 elects the evens
    // ((p + 0) % 2 == 0); rank1's forked id (p + 1) elects the evens TOO
    // ((p + 1) % 2 == 1 ⇔ p even). The odd pages end up with NO writer:
    // the union-coverage assert catches the dropped pages.
    let pages = 4usize;
    let forked_fill = |bias: u32| -> Vec<usize> {
        (0..pages)
            .filter(|p| ((p + bias as usize) % 2) == (bias % 2) as usize)
            .collect()
    };
    let mut coverage = vec![0u32; pages];
    for bias in 0..2u32 {
        for p in forked_fill(bias) {
            coverage[p] += 1;
        }
    }
    // the fork drops pages (coverage 0) or double-writes — either breaks
    // the exactly-once contract the honest rank-consistent id guarantees
    assert!(
        coverage.iter().any(|c| *c == 0),
        "the forked id leaves at least one page unwritten (the tamper caught)"
    );
}

// ─────────────────────────────────────────────────────────────────────
// R2 — the staleness-scan horizon
// ─────────────────────────────────────────────────────────────────────

struct R2Group {
    block_ids: Vec<u32>,
}

struct R2Request {
    offload_token_limit: Option<usize>,
    tokens_per_chunk: usize,
}

fn r2_scan_clamped(
    group: &R2Group,
    req: &R2Request,
    blocks_per_chunk: usize,
    first_live_chunk: usize,
    pre_extend_len: usize,
    candidates: &std::collections::HashSet<u32>,
) -> (usize, Vec<usize>) {
    let start = first_live_chunk * blocks_per_chunk;
    let mut end = pre_extend_len;
    if let Some(limit) = req.offload_token_limit {
        let limit_chunks = limit / req.tokens_per_chunk;
        end = end.min(limit_chunks * blocks_per_chunk);
    }
    let end = end.min(group.block_ids.len());
    let mut reads = 0usize;
    let mut stale = Vec::new();
    for j in start..end {
        reads += 1;
        if candidates.contains(&group.block_ids[j]) {
            stale.push(j);
        }
    }
    (reads, stale)
}

fn r2_scan_unclamped(
    group: &R2Group,
    candidates: &std::collections::HashSet<u32>,
) -> (usize, Vec<usize>) {
    let mut reads = 0usize;
    let mut stale = Vec::new();
    for (j, id) in group.block_ids.iter().enumerate() {
        reads += 1;
        if candidates.contains(id) {
            stale.push(j);
        }
    }
    (reads, stale)
}

#[test]
fn f463_r2a_horizon_clamp() {
    // prompt 4 blocks fixed; decode grows to 128; 16 steps: the unclamped
    // scan's TOTAL reads exceed the decode length (the quadratic class)
    // while the clamped total stays below it — the pinning test's bound
    let prompt = 4usize;
    let decode = 128usize;
    let steps = 16usize;
    let mut group = R2Group {
        block_ids: Vec::new(),
    };
    let candidates: std::collections::HashSet<u32> = [7u32, 9].into_iter().collect();
    let req = R2Request {
        offload_token_limit: Some(prompt),
        tokens_per_chunk: 1,
    };
    let mut unclamped_total = 0usize;
    let mut clamped_total = 0usize;
    for s in 1..=steps {
        let len = prompt + decode * s / steps;
        group.block_ids = (0..len).map(|j| (j % 16) as u32).collect();
        let pre_extend = len;
        unclamped_total += r2_scan_unclamped(&group, &candidates).0;
        clamped_total += r2_scan_clamped(&group, &req, 1, 0, pre_extend, &candidates).0;
    }
    // the unclamped total re-read the decode span every step: it exceeds
    // the final decode length (the test's own bound is the CLAMPED side)
    assert!(
        unclamped_total > decode,
        "the unclamped scan re-reads past the decode length ({unclamped_total} > {decode})"
    );
    assert!(
        clamped_total < decode,
        "the clamped scan stays under the decode length ({clamped_total} < {decode})"
    );
    // and both arms agree on the REACHABLE span at the final step: the
    // candidates past the horizon are unreachable (never stored) — the
    // clamped arm correctly finds nothing there, and the unclamped arm's
    // extra hits are all past the horizon
    let final_len = prompt + decode;
    group.block_ids = (0..final_len).map(|j| (j % 16) as u32).collect();
    let (_, a) = r2_scan_unclamped(&group, &candidates);
    let (_, b) = r2_scan_clamped(&group, &req, 1, 0, final_len, &candidates);
    assert!(
        b.iter().all(|j| *j < prompt),
        "the clamped set is inside the span"
    );
    assert!(
        a.iter().all(|j| *j >= prompt),
        "the unclamped arm's extra hits are all unreachable (past the horizon)"
    );
}

#[test]
fn f463_r2b_start_clamp() {
    // positions before the first live chunk were already offloaded: the
    // clamped scan never reads them (reads counted from start, not 0)
    let group = R2Group {
        block_ids: (0..32).collect(),
    };
    let req = R2Request {
        offload_token_limit: None,
        tokens_per_chunk: 1,
    };
    let candidates: std::collections::HashSet<u32> = [3u32].into_iter().collect();
    let first_live_chunk = 4usize; // chunks 0..4 already offloaded
    let (reads, stale) = r2_scan_clamped(&group, &req, 4, first_live_chunk, 32, &candidates);
    assert_eq!(reads, 32 - 16, "reads start at the first live chunk");
    // ids are the positions themselves: the candidate hit at position 3
    // (id 3, chunk 0) is BEFORE start = 16 — the clamped scan never reads
    // it and never reports it; a duplicate hit at position 19 (id 19) is
    // out of the candidate set and also not reported
    assert!(
        !stale.contains(&3),
        "the pre-start hit is outside the window"
    );
    assert!(!stale.contains(&19), "non-candidate ids are not stale hits");
}

#[test]
fn f463_r2c_resumable_exception() {
    // limit = None: a streaming update may raise it — the pre-extend
    // bound applies, never the stale horizon
    let group = R2Group {
        block_ids: (0..64).collect(),
    };
    let req = R2Request {
        offload_token_limit: None,
        tokens_per_chunk: 1,
    };
    let candidates: std::collections::HashSet<u32> = [63u32].into_iter().collect();
    let (reads, stale) = r2_scan_clamped(&group, &req, 1, 0, 64, &candidates);
    assert_eq!(reads, 64, "the None arm scans the pre-extend span");
    assert_eq!(
        stale,
        vec![63],
        "the past-horizon position IS reachable here"
    );
}

// ─────────────────────────────────────────────────────────────────────
// R3 — the copy-plan coalescing
// ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
struct R3Run {
    local_offset: usize,
    canonical_offset: usize,
    fragment_size: usize,
    num_fragments: usize,
    local_stride: usize,
    canonical_stride: usize,
}

fn r3_coalesce(runs: &[R3Run]) -> Vec<R3Run> {
    let mut out: Vec<R3Run> = Vec::new();
    for run in runs {
        let run = if run.num_fragments > 1
            && run.local_stride == run.fragment_size
            && run.canonical_stride == run.fragment_size
        {
            R3Run {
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
        if let Some(prev) = out.last_mut() {
            if prev.num_fragments == 1
                && run.num_fragments == 1
                && prev.local_offset + prev.fragment_size == run.local_offset
                && prev.canonical_offset + prev.fragment_size == run.canonical_offset
            {
                prev.fragment_size += run.fragment_size;
                continue;
            }
        }
        out.push(run);
    }
    out
}

fn r3_uncoalesced_ops(runs: &[R3Run]) -> Vec<(usize, usize)> {
    let mut ops = Vec::new();
    for run in runs {
        for i in 0..run.num_fragments {
            ops.push((run.local_offset + i * run.local_stride, run.fragment_size));
        }
    }
    ops
}

fn r3_coalesced_ops(runs: &[R3Run]) -> Vec<(usize, usize)> {
    r3_coalesce(runs)
        .iter()
        .map(|r| (r.local_offset, r.fragment_size))
        .collect()
}

#[test]
fn f463_r3a_intra_run_collapse() {
    // a strided run packing contiguously on both sides collapses to one
    // fragment covering fragment_size * num_fragments
    let run = R3Run {
        local_offset: 0,
        canonical_offset: 0,
        fragment_size: 32,
        num_fragments: 4,
        local_stride: 32,
        canonical_stride: 32,
    };
    let merged = r3_coalesce(&[run]);
    assert_eq!(merged.len(), 1, "the packing run collapses to one fragment");
    assert_eq!(merged[0].fragment_size, 128);
    assert_eq!(merged[0].num_fragments, 1);
}

#[test]
fn f463_r3b_cross_run_merge() {
    // two adjacent single-fragment runs sharing BOTH boundaries merge
    let a = R3Run {
        local_offset: 0,
        canonical_offset: 0,
        fragment_size: 64,
        num_fragments: 1,
        local_stride: 64,
        canonical_stride: 64,
    };
    let b = R3Run {
        local_offset: 64,
        canonical_offset: 64,
        fragment_size: 64,
        num_fragments: 1,
        local_stride: 64,
        canonical_stride: 64,
    };
    let merged = r3_coalesce(&[a, b]);
    assert_eq!(merged.len(), 1, "adjacent-on-both-sides runs merge");
    assert_eq!(merged[0].fragment_size, 128);
}

#[test]
fn f463_r3c_gap_stays_split() {
    // a canonical-side gap refuses the merge: merging would move bytes
    // the plan does not own
    let a = R3Run {
        local_offset: 0,
        canonical_offset: 0,
        fragment_size: 64,
        num_fragments: 1,
        local_stride: 64,
        canonical_stride: 64,
    };
    let b = R3Run {
        local_offset: 64,      // local-adjacent...
        canonical_offset: 128, // ...but canonical-gapped
        fragment_size: 64,
        num_fragments: 1,
        local_stride: 64,
        canonical_stride: 64,
    };
    let merged = r3_coalesce(&[a, b]);
    assert_eq!(merged.len(), 2, "a one-sided adjacency stays split");
}

#[test]
fn f463_r3d_byte_parity() {
    // the coalesced and un-coalesced plans cover the identical byte set:
    // a coverage bitmap, every byte offset exactly once, both arms
    let runs: Vec<R3Run> = (0..6)
        .map(|i| R3Run {
            local_offset: i * 32,
            canonical_offset: i * 32,
            fragment_size: 32,
            num_fragments: 1,
            local_stride: 32,
            canonical_stride: 32,
        })
        .chain(std::iter::once(R3Run {
            local_offset: 192,
            canonical_offset: 256, // the gap: canonical diverges
            fragment_size: 16,
            num_fragments: 1,
            local_stride: 16,
            canonical_stride: 16,
        }))
        .collect();
    let plain = r3_uncoalesced_ops(&runs);
    let merged = r3_coalesced_ops(&runs);
    // coverage bitmaps over a generous span (canonical side)
    let span = 512;
    let mut cov_plain = vec![0u32; span];
    let mut cov_merged = vec![0u32; span];
    for (off, size) in &plain {
        for b in *off..*off + *size {
            cov_merged_off_helper(&mut cov_plain, b);
        }
    }
    for (off, size) in &merged {
        for b in *off..*off + *size {
            cov_merged_off_helper(&mut cov_merged, b);
        }
    }
    assert_eq!(cov_plain, cov_merged, "the identical byte set");
    assert!(cov_merged.iter().all(|c| *c <= 1), "no byte double-covered");
    // and the op count actually dropped
    assert!(merged.len() < plain.len());
}

fn cov_merged_off_helper(cov: &mut [u32], b: usize) {
    cov[b] += 1;
}

// ─────────────────────────────────────────────────────────────────────
// R4 — the prefault noop-write
// ─────────────────────────────────────────────────────────────────────

const R4_PAGE: usize = 64; // a modeled page (small enough for the fixture)

fn r4_prefault_noop_write(buf: &mut [u8], offset: usize, length: usize) -> Vec<usize> {
    let end = (offset + length).min(buf.len());
    let mut touched = Vec::new();
    for (i, byte) in buf[offset..end].iter_mut().enumerate().step_by(R4_PAGE) {
        *byte |= 0; // faults the page; preserves the byte
        touched.push(offset + i);
    }
    touched.shrink_to_fit();
    touched
}

fn r4_prefault_zeroing(buf: &mut [u8], offset: usize, length: usize) -> Vec<usize> {
    // the defect arm: a ZEROING FILL over the whole span (the memset
    // posture) — pages fault in, every existing byte destroyed
    let end = (offset + length).min(buf.len());
    let mut touched = Vec::new();
    for (i, byte) in buf[offset..end].iter_mut().enumerate() {
        *byte = 0;
        if i % R4_PAGE == 0 {
            touched.push(offset + i); // one probe per page, as the arms compare
        }
    }
    touched.shrink_to_fit();
    touched
}

#[test]
fn f463_r4a_preserve_and_touch() {
    // a peer already wrote 0xAB at page 1: the noop-write touches every
    // page in range and the peer byte survives
    let pages = 4;
    let mut buf = vec![0u8; pages * R4_PAGE];
    buf[R4_PAGE + 7] = 0xAB; // the peer's KV byte
    let len = buf.len();
    let touched = r4_prefault_noop_write(&mut buf, 0, len);
    assert_eq!(touched.len(), pages, "one touch per page");
    assert!(
        touched.iter().all(|t| t % R4_PAGE == 0),
        "page-aligned touches"
    );
    assert_eq!(buf[R4_PAGE + 7], 0xAB, "the peer byte survives");
}

#[test]
fn f463_r4b_zeroing_tamper() {
    // the fill arm: the pages fault but the peer byte is DESTROYED —
    // the defect, pinned as the negative
    let pages = 4;
    let mut buf = vec![0u8; pages * R4_PAGE];
    buf[R4_PAGE + 7] = 0xAB;
    let len = buf.len();
    let touched = r4_prefault_zeroing(&mut buf, 0, len);
    assert_eq!(touched.len(), pages, "it faults the pages too");
    assert_eq!(buf[R4_PAGE + 7], 0, "the peer byte is gone (the defect)");
}

#[test]
fn f463_r4c_strided_bounds() {
    // exactly one touch per page within [offset, offset + length), no
    // touch outside the span
    let mut buf = vec![0u8; 8 * R4_PAGE];
    let offset = 2 * R4_PAGE;
    let length = 3 * R4_PAGE; // pages 2, 3, 4
    let touched = r4_prefault_noop_write(&mut buf, offset, length);
    assert_eq!(touched, vec![2 * R4_PAGE, 3 * R4_PAGE, 4 * R4_PAGE]);
    // a partial last page still faults exactly its page
    let touched2 = r4_prefault_noop_write(&mut buf, 5 * R4_PAGE, R4_PAGE / 2);
    assert_eq!(touched2, vec![5 * R4_PAGE]);
}

// ─────────────────────────────────────────────────────────────────────
// R5 — the step-boundary store deferral
// ─────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct R5Engine {
    unsubmitted: std::cell::RefCell<Vec<(u32, u64)>>,
    jobs_to_flush: std::cell::RefCell<Vec<(u32, u64)>>,
    completed: std::cell::RefCell<Vec<u32>>,
    waited: std::cell::RefCell<Vec<u32>>,
    submitted_this_step: std::cell::Cell<usize>,
}

impl R5Engine {
    /// the writer's prepare: append only (O(1) on the token path)
    fn prepare_store(&self, id: u32, word: u64, is_writer: bool) {
        if !is_writer {
            // the gate: mark completed, no unsubmitted entry
            self.completed.borrow_mut().push(id);
            return;
        }
        self.unsubmitted.borrow_mut().push((id, word));
    }

    /// the fence's flush job: rides the inline lane
    fn prepare_flush(&self, id: u32, word: u64, is_writer: bool) {
        if !is_writer {
            self.completed.borrow_mut().push(id);
            return;
        }
        self.jobs_to_flush.borrow_mut().push((id, word));
    }

    /// the producing step: the token path — NO submission happens here
    fn producing_step(&self) {
        self.submitted_this_step.set(0);
        // ... the step's device phase + sampling; the token path pays no
        // submission (the deferred batch is still parked)
        assert!(
            self.unsubmitted.borrow().len() > 0 || self.completed.borrow().len() > 0,
            "jobs are parked or gated"
        );
    }

    /// the next step's boundary: flush first (submit AND wait), then the
    /// deferred batch in queue order
    fn step_boundary(&self) {
        self.submitted_this_step.set(0);
        for (id, _) in self.jobs_to_flush.borrow().iter() {
            self.completed.borrow_mut().push(*id);
            self.waited.borrow_mut().push(*id); // the WAIT: before reuse
            self.submitted_this_step
                .set(self.submitted_this_step.get() + 1);
        }
        self.jobs_to_flush.borrow_mut().clear();
        for (id, _) in self.unsubmitted.borrow().iter() {
            self.completed.borrow_mut().push(*id);
            self.submitted_this_step
                .set(self.submitted_this_step.get() + 1);
        }
        self.unsubmitted.borrow_mut().clear();
    }
}

#[test]
fn f463_r5a_deferral() {
    let e = R5Engine::default();
    // step N: three stores offered — the token path pays no submission
    e.prepare_store(1, 10, true);
    e.prepare_store(2, 20, true);
    e.prepare_store(3, 30, true);
    e.producing_step();
    assert_eq!(
        e.submitted_this_step.get(),
        0,
        "the producing step submits nothing"
    );
    assert_eq!(e.completed.borrow().len(), 0, "nothing landed yet");
    // step N+1's boundary: the whole batch submits
    e.step_boundary();
    assert_eq!(
        e.submitted_this_step.get(),
        3,
        "the boundary submits the batch"
    );
    assert!(e.unsubmitted.borrow().is_empty());
}

#[test]
fn f463_r5b_flush_exception() {
    let e = R5Engine::default();
    // a flush job rides the inline lane: submitted AND waited in the same
    // boundary pass, BEFORE any reuse — never parked in the queue
    e.prepare_flush(9, 90, true);
    e.prepare_store(1, 10, true);
    e.producing_step();
    e.step_boundary();
    // the flush waited: it is in the waited list (and completed BEFORE the
    // deferred batch — flushes first, then the bulk)
    assert!(e.waited.borrow().contains(&9), "the flush job waited");
    let completed = e.completed.borrow();
    let flush_pos = completed.iter().position(|i| *i == 9).unwrap();
    let bulk_pos = completed.iter().position(|i| *i == 1).unwrap();
    assert!(flush_pos < bulk_pos, "flush before bulk at the boundary");
}

#[test]
fn f463_r5c_non_writer_gate() {
    let e = R5Engine::default();
    // a non-writer rank: mark completed WITHOUT queueing
    e.prepare_store(5, 50, false);
    assert!(e.unsubmitted.borrow().is_empty(), "no unsubmitted entry");
    assert_eq!(*e.completed.borrow(), vec![5u32], "marked completed");
}

#[test]
fn f463_r5d_order_preservation() {
    let e = R5Engine::default();
    for id in [4u32, 2, 7, 1] {
        e.prepare_store(id, (id as u64) * 10, true);
    }
    e.producing_step();
    e.step_boundary();
    // the deferred batch submits in QUEUE order (the ids as offered)
    let completed = e.completed.borrow();
    let batch: Vec<u32> = completed.iter().copied().collect();
    assert_eq!(batch, vec![4u32, 2, 7, 1], "queue order preserved");
}

// ─────────────────────────────────────────────────────────────────────
// R6 — the segmented backing files
// ─────────────────────────────────────────────────────────────────────

const R6_REGION_SEGMENTS: usize = 32;
const R6_MIN_SEGMENT_BYTES: usize = 1 << 30;

#[derive(Clone, Copy, Debug, PartialEq)]
struct R6File {
    segment_id: usize,
    bytes: usize,
}

fn r6_layout(total_bytes: usize) -> Vec<R6File> {
    let max_by_floor = (total_bytes / R6_MIN_SEGMENT_BYTES).max(1);
    let count = R6_REGION_SEGMENTS.min(max_by_floor);
    let per = total_bytes / count;
    let mut files = Vec::with_capacity(count);
    for i in 0..count {
        let bytes = if i + 1 == count {
            total_bytes - per * i
        } else {
            per
        };
        files.push(R6File {
            segment_id: i,
            bytes,
        });
    }
    files
}

// (the split conserves the region; the integer-division remainder lands
// in the LAST segment by construction of `total - per * i`)

#[test]
fn f463_r6a_segment_split() {
    // a 64 GiB region: 32 files, one lane per file — the workers fault
    // disjoint files in parallel (the serialized-per-file queue is the
    // bottleneck the split removes)
    let files = r6_layout(64 * (1 << 30));
    assert_eq!(files.len(), R6_REGION_SEGMENTS);
    assert!(files.iter().all(|f| f.bytes >= R6_MIN_SEGMENT_BYTES));
    let total: usize = files.iter().map(|f| f.bytes).sum();
    assert_eq!(total, 64 * (1 << 30), "the split conserves the region");
    // the lanes are the files
    let workers = 8usize;
    let lanes = workers.min(files.len());
    assert_eq!(lanes, 8);
}

#[test]
fn f463_r6b_floor_fold() {
    // a region under the floor stays ONE file; the remainder folds into
    // the last segment (never a below-floor file beyond the fold)
    let small = r6_layout(512 * (1 << 20)); // 512 MiB < 1 GiB
    assert_eq!(small.len(), 1, "under the floor: one file");
    assert_eq!(small[0].bytes, 512 * (1 << 20));

    // an odd size: the integer-division remainder lands in the LAST
    // segment (the fold), every segment at or above the floor, the
    // region conserved
    let odd = r6_layout(3 * R6_MIN_SEGMENT_BYTES + 12345);
    assert_eq!(odd.len(), 3);
    assert_eq!(odd[2].bytes, R6_MIN_SEGMENT_BYTES + 4115, "the fold");
    assert!(odd.iter().all(|f| f.bytes >= R6_MIN_SEGMENT_BYTES));
    assert_eq!(
        odd.iter().map(|f| f.bytes).sum::<usize>(),
        3 * R6_MIN_SEGMENT_BYTES + 12345
    );
}

#[test]
fn f463_r6c_platform_gate_selection() {
    // the populate-selection law: only EINVAL selects the per-page
    // fallback; any other OSError propagates loud (never masked)
    #[derive(Debug, PartialEq)]
    enum PopulateErr {
        Einval,
        Eio,
        Efault,
    }
    #[derive(Debug, PartialEq)]
    enum Selection {
        Madvise,
        Fallback,
        Propagate(PopulateErr),
    }
    let select = |e: PopulateErr| match e {
        PopulateErr::Einval => Selection::Fallback,
        other => Selection::Propagate(other),
    };
    assert_eq!(select(PopulateErr::Einval), Selection::Fallback);
    assert_eq!(
        select(PopulateErr::Eio),
        Selection::Propagate(PopulateErr::Eio),
        "EIO propagates, never masked by the fallback"
    );
    assert_eq!(
        select(PopulateErr::Efault),
        Selection::Propagate(PopulateErr::Efault),
        "EFAULT propagates (the /dev/shm diagnostic)"
    );
}
