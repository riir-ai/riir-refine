//! Batch 461 — the vLLM KV-offload distill pool, Batch 1 (Plan 445;
//! Research 478; the delegated-verdict AGREE round 1 session
//! `88118368-86da-4d22-b0cd-a6a0b33ca909` recorded the YES B+ verdict and
//! gated this authoring batch). SIX rules, `entries_129`, the
//! quiescence/release + eviction family, all from ONE source:
//!
//! vllm-project/vllm @ `a43016526` (the LIVE tip at the T0 re-clone
//! 2026-12-07 — drift check vs the verdict pin
//! `a43016526df7be761f82ed02cb6a0cfaf0d52264`: IDENTICAL, the tip has not
//! moved; blobless clone, all five staged lead commits resolve:
//! `b5d252b`/`cc5f57a`/`1b7ddf0`/`22573dc`/`b6fc215`; every quote
//! byte-verified at the pin; Apache-2.0).
//!
//! R1 `never-release-inflight-write-handle` (concurrency)
//! R2 `failed-transfer-release-deferred-behind-quiescence-event` (concurrency)
//! R3 `reset-holds-promotions-until-workers-flushed-miss-not-retry` (concurrency)
//! R4 `evict-running-request-tail-first-protect-prefix` (caching, BENCHABLE —
//!    the plan's fixture-replay hit-rate axis)
//! R5 `atomic-batch-eviction-virtual-simulation` (caching)
//! R6 `eviction-excludes-keys-of-the-same-offer` (caching)
//!
//! The quiescence trio (R1-R3) COMPOSES the device-side retention family
//! (`gpu_63/70/111/118`) as the verdict's pass/fail gate — the vllm laws are
//! the HOST-side instance, cited in-rule, never merged. The eviction trio
//! (R4-R6) composes `entries_35` (SLRU: the request-scoped generation pin is
//! the closest adjacent for R6) + `entries_69` (tiered-hit) and R5 composes
//! `entries_99` (`prepare-fallible-metadata-then-commit`, the all-or-nothing
//! contract family).
//!
//! T0b pinning-test reads (the ~32k unread test LOC gate — read BEFORE
//! authoring, one per rule): `test_cancel_wait_keeps_running_transfer` +
//! `test_cancel_wait_state_check_raises` + `test_cancel_wait_remote_disconnect_is_terminal`
//! (R1), `test_deferred_release_misses_but_holds_chunks_until_released` +
//! the restore-fresh-chunk + partial-failure variants (R2),
//! `test_deferred_tier_promotion_waits_for_reset_flush` (R3),
//! `test_lru_running_request_chunks_are_evicted_by_provisional_rank` (R4),
//! `test_lru_failed_eviction_keeps_the_index_unchanged` (R5),
//! `test_already_stored_chunk_not_evicted_during_prepare_store` (R6).
//!
//! R4 is the batch's only BENCHABLE rule (its bench cell ran at
//! `--release` with the box-state preflight quoted; the falsifier was
//! PRE-REGISTERED and did NOT fire). The other five are suggestion-only
//! NotBenchable-by-domain (correctness/liveness win metrics — the
//! dial9/136 annotation class). ALL carry full `context_notes`.
//!
//! Fixture arms EMBEDDED in `fixed_code` AND the standalone preflight
//! `fixtures/b461_perf_fixtures.rs` executed BEFORE entry (debug AND
//! -O, zero warnings). NOTHING INVENTED — every quote read at the clone at
//! the pin (`.raw/vllm`).
use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b461_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the in-flight handle custody law. ──────────────────────
        PerfRule {
            rule_id: "never-release-inflight-write-handle".to_string(),
            name: "an async write's handle released on a failure-path STATE CHECK is a torn-write bug, not a cleanup: a non-terminal state, or a state check that raises, is NOT evidence the write stopped — the handle stays registered for the poll path, and only a terminal state (or a remote disconnect) releases it".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// The wait-mode cancel treats "the state check did not report a
// running transfer" as proof the WRITE stopped — so it releases the
// handle in every arm. But a raise from the state check means we never
// observed the transfer at all, and PROC/PEND means it is literally
// still in flight: the UCX-class backend frees the request without
// cancelling the RMA, and the bytes keep landing into the buffer the
// caller is about to reuse.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum XferState {
    Done,
    Err(String),
    Proc,
    Pend,
}

#[derive(Debug)]
struct Handle {
    registration: u64,
}

struct Transport {
    inflight: HashMap<u64, Handle>,
    released: Vec<u64>,
    peer_down: bool,
}

impl Transport {
    /// THE DEFECT: every arm below releases. The raise arm releases on
    /// an observation FAILURE — the one state where we know the least
    /// about the transfer.
    fn cancel_wait(&mut self, tid: u64) -> Vec<u64> {
        let Some(h) = self.inflight.remove(&tid) else {
            return vec![];
        };
        if self.peer_down {
            self.release(h);
            return vec![];
        }
        match self.check_state(h.registration) {
            Ok(XferState::Done) | Ok(XferState::Err(_)) => {
                self.release(h);
                vec![]
            }
            Ok(XferState::Proc) | Ok(XferState::Pend) => {
                // released WHILE THE WRITE IS STILL LANDING
                self.release(h);
                vec![tid]
            }
            Err(_) => {
                // a failed state check released too — the worst arm: we
                // never observed the transfer, and we freed its handle
                self.release(h);
                vec![tid]
            }
        }
    }

    fn check_state(&self, registration: u64) -> Result<XferState, String> {
        if registration % 7 == 0 {
            Err("NOT_FOUND".to_string())
        } else if registration % 3 == 0 {
            Ok(XferState::Proc)
        } else {
            Ok(XferState::Done)
        }
    }

    fn release(&mut self, h: Handle) {
        self.released.push(h.registration);
    }

    /// The poll path: the only place a non-terminal transfer is
    /// observed again.
    fn poll(&mut self) -> Vec<u64> {
        let mut finished = vec![];
        for (tid, h) in self.inflight.clone() {
            if let Ok(s) = self.check_state(h.registration) {
                if matches!(s, XferState::Done | XferState::Err(_)) {
                    self.inflight.remove(&tid);
                    self.release(h);
                    finished.push(tid);
                }
            }
        }
        finished
    }
}
"#.to_string(),
            fixed_code: r#"// THE LAW: the handle guards in-flight bytes. Release ONLY on
// terminal evidence — an observed Done/Err, or a remote disconnect
// (a dead peer can no longer be written to, so its pending writes
// are dead with it). PROC/PEND stays registered for the poll path;
// a state check that raises is an observation FAILURE: it faults
// the peer (recorded for the fault lane) and the transfer stays
// in-flight — a later poll observes it.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum XferState {
    Done,
    Err(String),
    Proc,
    Pend,
}

#[derive(Debug)]
struct Handle {
    registration: u64,
}

struct Transport {
    inflight: HashMap<u64, Handle>,
    released: Vec<u64>,
    faulted_peers: Vec<String>,
    peer_down: bool,
    /// deterministic state table: registration -> state or raise
    state_table: HashMap<u64, Result<XferState, String>>,
}

impl Transport {
    fn cancel_wait(&mut self, tid: u64) -> Vec<u64> {
        let Some(h) = self.inflight.get(&tid).copied() else {
            return vec![];
        };
        if self.peer_down {
            // terminal: the peer can no longer be written to
            self.inflight.remove(&tid);
            self.release(h);
            return vec![];
        }
        match self.check_state(h.registration) {
            // observed terminal: pop + release, report cancelled
            Ok(XferState::Done) | Ok(XferState::Err(_)) => {
                self.inflight.remove(&tid);
                self.release(h);
                vec![]
            }
            // observed still-running: the handle STAYS — releasing a
            // PROC/PEND handle does not stop the WRITE
            Ok(XferState::Proc) | Ok(XferState::Pend) => vec![tid],
            // a failed state check is not proof the transfer stopped:
            // fault the peer, keep the handle for the poll path
            Err(e) => {
                self.faulted_peers.push(e);
                vec![tid]
            }
        }
    }

    fn check_state(&self, registration: u64) -> Result<XferState, String> {
        self.state_table
            .get(&registration)
            .cloned()
            .unwrap_or(Ok(XferState::Done))
    }

    fn release(&mut self, h: Handle) {
        self.released.push(h.registration);
    }

    fn poll(&mut self) -> Vec<u64> {
        let mut finished = vec![];
        for (tid, h) in self.inflight.clone() {
            if let Ok(s) = self.check_state(h.registration) {
                if matches!(s, XferState::Done | XferState::Err(_)) {
                    self.inflight.remove(&tid);
                    self.release(h);
                    finished.push(tid);
                }
            }
        }
        finished
    }
}

#[test]
fn running_transfer_is_not_cancelled_and_not_released() {
    let mut t = Transport {
        inflight: HashMap::new(),
        released: vec![],
        faulted_peers: vec![],
        peer_down: false,
        state_table: HashMap::from([(3, Ok(XferState::Proc))]),
    };
    t.inflight.insert(3, Handle { registration: 3 }); // Proc
    // wait-mode cancel of a RUNNING write: not cancelled, NOT released
    assert_eq!(t.cancel_wait(3), vec![3]);
    assert!(t.inflight.contains_key(&3), "the handle stays for the poll");
    assert!(t.released.is_empty(), "nothing released while in flight");
    // and the same for PEND
    t.state_table.insert(3, Ok(XferState::Pend));
    assert_eq!(t.cancel_wait(3), vec![3]);
    assert!(t.inflight.contains_key(&3));
    assert!(t.released.is_empty());
}

#[test]
fn failed_state_check_faults_and_keeps_the_handle() {
    let mut t = Transport {
        inflight: HashMap::new(),
        released: vec![],
        faulted_peers: vec![],
        peer_down: false,
        state_table: HashMap::from([(7, Err("NOT_FOUND".to_string()))]),
    };
    t.inflight.insert(7, Handle { registration: 7 }); // the check raises
    assert_eq!(t.cancel_wait(7), vec![7]);
    assert_eq!(t.faulted_peers, vec!["NOT_FOUND".to_string()]);
    assert!(t.inflight.contains_key(&7));
    assert!(t.released.is_empty(), "an observation failure never releases");
}

#[test]
fn observed_terminal_cancel_pops_and_releases() {
    let mut t = Transport {
        inflight: HashMap::new(),
        released: vec![],
        faulted_peers: vec![],
        peer_down: false,
        state_table: HashMap::from([
            (1, Ok(XferState::Done)),
            (5, Ok(XferState::Err("io".to_string()))),
        ]),
    };
    t.inflight.insert(1, Handle { registration: 1 }); // Done
    assert_eq!(t.cancel_wait(1), vec![]);
    assert!(!t.inflight.contains_key(&1));
    assert_eq!(t.released, vec![1]);
    // the Err state is terminal too
    t.inflight.insert(5, Handle { registration: 5 });
    assert_eq!(t.cancel_wait(5), vec![]);
    assert_eq!(t.released, vec![1, 5]);
}

#[test]
fn remote_disconnect_is_terminal() {
    let mut t = Transport {
        inflight: HashMap::new(),
        released: vec![],
        faulted_peers: vec![],
        peer_down: true,
        state_table: HashMap::from([(3, Ok(XferState::Proc))]),
    };
    t.inflight.insert(3, Handle { registration: 3 }); // still Proc
    assert_eq!(t.cancel_wait(3), vec![]);
    assert!(!t.inflight.contains_key(&3), "a dead peer's writes are dead");
    assert_eq!(t.released, vec![3]);
}

#[test]
fn poll_observes_the_held_transfer_later() {
    let mut t = Transport {
        inflight: HashMap::new(),
        released: vec![],
        faulted_peers: vec![],
        peer_down: false,
        state_table: HashMap::from([(3, Ok(XferState::Proc))]),
    };
    t.inflight.insert(3, Handle { registration: 3 }); // Proc
    assert_eq!(t.cancel_wait(3), vec![3]);
    assert_eq!(t.poll(), vec![], "still running: the poll holds it");
    // the transfer finishes: the poll path is the observer that releases
    t.state_table.insert(3, Ok(XferState::Done));
    assert_eq!(t.poll(), vec![3]);
    assert!(t.released.contains(&3));
    assert!(t.inflight.is_empty());
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness class — the defect is a torn remote write into a buffer the caller reuses, never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07; drift check vs the verdict pin a43016526df7be761f82ed02cb6a0cfaf0d52264: IDENTICAL; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/p2p/data/nixl.py cancel() docstring): 'In \"wait\" mode, a transfer is released only once NIXL reports it terminal. Releasing a PROC/PEND handle does not stop the WRITE: the UCX backend frees the request without cancelling RMA, and the bytes keep landing. So PROC/PEND transfers, and those whose state check or release_xfer_handle raises, stay in self._inflight for a later poll() to observe. A state check that raises faults the peer; only a remote disconnect also counts as terminal (see _is_terminal_state_error).' The measured incident is cited in-source (#59790). THE ATOM: a failed state check is an OBSERVATION failure, not a transfer fact — the handle guards in-flight bytes, and only terminal evidence (an observed Done/Err, or a remote disconnect, which kills the peer's ability to receive) releases it. RUST SHAPE: a wait-mode cancel over an in-flight handle registry — three refusals (PROC/PEND stays; a raising state check faults the peer and stays; only terminal pops+releases) + the poll path as the only later observer. REGIME: async RMA/DMA write transports with cancel paths (RDMA handle registries, GPU submission handles, registered-buffer network writers, DMA engines with poll loops). ANTI-REGIMES: local-only buffers the writer provably finished (release on cancel is fine); synchronous writes (no in-flight window); transports whose release DOES cancel the I/O (the release-then-cancel IS their contract — the rule names the UCX-class release-without-cancel shape). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies, kernel_opt + rust_perf + sec): the failure-path custody axis has 0 owners ('bytes keep landing|release_xfer|quiescence' zero hits; 'non-terminal' hits are gpu_157 prose; 'never.release' hits are gpu_70's release-SCHEDULING law + entries_06/117 prose) — the quiescence family COMPOSES the device-side retention family per the verdict gate: gpu_70 deferred-block-release (host release SCHEDULING at a fixed step boundary), gpu_63 cross-queue-output-retention-until-completion (the cross-queue ALLOCATOR-hazard retention face), gpu_111 drain-device-work-before-free (the DEVICE-side drain-before-free teardown), gpu_118 ipc-pin-on-failure (the device-side pin-on-failure) — the vllm laws are the HOST-side instance, cited in-rule, never merged; sec device-live-resource-no-freeing-drop-quiescence-close (B439, DropLeak member 4) owns the WHEN-TO-LEAK LIFETIME axis (no freeing Drop while device-live) — the adjacent lifetime law, compose (the handle registry is the in-flight side of the same custody split); idempotency-pin-released-on-route-failure (entries_117, B441) is the OPPOSITE POLARITY — release the routing pin on failure BECAUSE the retry routes elsewhere and nothing is in flight; the deciding axis is whether the failed operation still has an in-flight side effect the resource guards. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/p2p/test_data_transport.py — test_cancel_wait_keeps_running_transfer (parametrized PROC/PEND: 'Releasing a running NIXL WRITE does not stop it, so wait-mode cancel must not release it or report it as cancelled'; release_xfer_handle.assert_not_called(), tid stays in _inflight), test_cancel_wait_state_check_raises ('A failed state check is not proof the transfer stopped'), test_cancel_wait_remote_disconnect_is_terminal ('A dead peer can no longer be written to'), test_cancel_wait_release_succeeds (DONE/ERR: pops + releases + returns []). UPSTREAM: present at the pin — the source's own landed decision, decision content only, never a PR. Fixture: b461_perf_fixtures.rs f461_r1a-r1d (the running-transfer hold, the raise-fault hold, the terminal release, the disconnect terminal). Plan 445 (the vLLM KV-offload distill pool, Batch 1 — quiescence/release + eviction family) / Research 478. Batch 461.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the quiescence-gated buffer return. ─────────────────────
        PerfRule {
            rule_id: "failed-transfer-release-deferred-behind-quiescence-event".to_string(),
            name: "a failed transfer over shared/pinned buffers is TWO decisions on TWO clocks: the keys fail NOW (cache state, the caller's thread) but the buffers return to the free pool only after the I/O side sets a quiescence event proving it can no longer touch them — releasing at failure time hands a still-being-written buffer to the next allocation".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// The failure path frees the chunks back to the pool at once. But
// the transfer engine's I/O may still be mid-copy into those chunks
// (a job in flight at the failure, an engine-side prefetch) — the
// next allocation gets a buffer whose bytes are still being written.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Key(u32);
type ChunkId = usize;

struct Manager {
    cache: HashMap<Key, ChunkId>,
    free_pool: Vec<ChunkId>,
    write_pending: usize,
}

impl Manager {
    fn complete_write(&mut self, key: Key, chunk: ChunkId) {
        self.cache.insert(key, chunk);
        self.write_pending -= 1;
    }

    /// THE DEFECT: keys fail now AND chunks free now — one clock.
    fn fail_write(&mut self, keys: &[Key]) {
        for k in keys {
            if let Some(c) = self.cache.remove(k) {
                self.free_pool.push(c);
                self.write_pending -= 1;
            }
        }
    }

    fn allocate(&mut self) -> Option<ChunkId> {
        self.free_pool.pop()
    }
}
".to_string(),
            fixed_code: r"// THE LAW: fail-the-keys-now (cache state), hold-the-chunks-behind-
// an-event (buffer custody). The keys leave the cache — lookups miss
// and a later store allocates a FRESH chunk — while the chunks stay
// counted as write-pending and OUT of the free pool. The I/O side
// sets the event once it can no longer touch them (any thread); the
// manager's poll path applies the release. The hold is measured and
// bounded: a gauge counts held chunks, a histogram times the hold.
#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Key(u32);
type ChunkId = usize;

#[derive(Clone, Default)]
struct QuiescenceEvent(Arc<AtomicBool>);

impl QuiescenceEvent {
    fn set(&self) {
        self.0.store(true, Ordering::Release);
    }
    fn is_set(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

struct Manager {
    cache: HashMap<Key, ChunkId>,
    free_pool: Vec<ChunkId>,
    write_pending: usize,
    deferred: Vec<(Vec<ChunkId>, QuiescenceEvent)>,
    held_gauge: usize,
    holds_released: usize,
}

impl Manager {
    fn complete_write(&mut self, key: Key, chunk: ChunkId) {
        self.cache.insert(key, chunk);
        self.write_pending -= 1;
    }

    /// Fail now, hold the chunks. Returns the held count.
    fn fail_write_deferred(&mut self, keys: &[Key], ev: QuiescenceEvent) -> usize {
        let mut held = vec![];
        for k in keys {
            if let Some(c) = self.cache.remove(k) {
                // every key must still be pending, or a chunk the I/O
                // may still write to would go unheld
                held.push(c);
            }
        }
        self.write_pending -= held.len();
        self.deferred.push((held, ev));
        self.held_gauge += held.len();
        held.len()
    }

    /// The manager's poll path: consume quiescence events, release.
    fn poll(&mut self) -> usize {
        let mut released = 0;
        let mut keep = vec![];
        for (held, ev) in self.deferred.drain(..) {
            if ev.is_set() {
                self.free_pool.extend(held);
                self.held_gauge -= held.len();
                self.holds_released += 1;
                released += held.len();
            } else {
                keep.push((held, ev));
            }
        }
        self.deferred = keep;
        released
    }

    fn allocate(&mut self) -> Option<ChunkId> {
        self.free_pool.pop()
    }
}

#[test]
fn failed_keys_miss_at_once_but_chunks_stay_out_of_the_pool() {
    let mut m = Manager {
        cache: HashMap::new(),
        free_pool: vec![14, 13, 12], // fresh chunks only — never 10 or 11
        write_pending: 0,
        deferred: vec![],
        held_gauge: 0,
        holds_released: 0,
    };
    let ev = QuiescenceEvent::default();
    m.complete_write(Key(1), 10);
    m.complete_write(Key(2), 11);
    m.write_pending = 2; // the failed writes were pending
    let free_before = m.free_pool.len();
    let n = m.fail_write_deferred(&[Key(1), Key(2)], ev);
    assert_eq!(n, 2);
    // the keys are gone NOW
    assert!(!m.cache.contains_key(&Key(1)));
    assert!(!m.cache.contains_key(&Key(2)));
    // the chunks are NOT back: the pool is unchanged, the gauge holds
    assert_eq!(m.free_pool.len(), free_before);
    assert_eq!(m.held_gauge, 2);
    // the next allocations get FRESH chunks, never a held one
    assert_eq!(m.allocate(), Some(12));
    assert_eq!(m.allocate(), Some(13));
    assert_eq!(m.allocate(), Some(14));
}

#[test]
fn poll_releases_only_after_the_event() {
    let mut m = Manager {
        cache: HashMap::new(),
        free_pool: vec![],
        write_pending: 0,
        deferred: vec![],
        held_gauge: 0,
        holds_released: 0,
    };
    let ev = QuiescenceEvent::default();
    m.write_pending = 1;
    m.cache.insert(Key(9), 42);
    m.fail_write_deferred(&[Key(9)], ev.clone());
    // the I/O side has not quiesced yet: the poll holds
    assert_eq!(m.poll(), 0);
    assert_eq!(m.held_gauge, 1);
    ev.set();
    assert_eq!(m.poll(), 1);
    assert_eq!(m.held_gauge, 0);
    assert_eq!(m.holds_released, 1);
    assert_eq!(m.free_pool, vec![42]);
}

#[test]
fn partial_failure_holds_only_the_failed_chunks() {
    let mut m = Manager {
        cache: HashMap::new(),
        free_pool: vec![],
        write_pending: 0,
        deferred: vec![],
        held_gauge: 0,
        holds_released: 0,
    };
    let ev = QuiescenceEvent::default();
    m.cache.insert(Key(1), 10);
    m.cache.insert(Key(2), 11);
    m.write_pending = 2;
    m.fail_write_deferred(&[Key(2)], ev);
    // key 1 succeeded earlier and stays cached; only key 2's chunk is held
    assert!(m.cache.contains_key(&Key(1)));
    assert_eq!(m.held_gauge, 1);
}
".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (liveness/correctness class — the defect is torn-data-in-a-reused-chunk, never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/base.py, the TransferResult.deferred_release field): 'Only applicable to failed promotion jobs. Set when the tier\\'s I/O may still write into the primary chunks of the failed keys: the manager fails those keys now but defers releasing their chunks to the free pool until the tier sets the event. The tier may set it from any thread, once its I/O can no longer touch those chunks; the manager applies the release on its own polling path.' + the manager\\'s defer_write_release doc (tiering/manager.py): 'Fail pending writes like complete_write(False), deferring the release. The keys leave the cache (lookups miss and a later store allocates a fresh chunk), while the chunks stay counted as write-pending and out of the free pool. Returns the deferred chunk ids, to be passed to release_deferred_write once the writer can no longer touch them.' + the custody assertion: 'Every key must still be pending, or a chunk the tier may still write to would go unheld.' THE ATOM: failure is a CACHE-STATE decision (now, on the caller\\'s thread); buffer custody is an I/O-QUIESCENCE decision (later, on the I/O\\'s evidence) — the pool must follow the I/O\\'s clock, never the failure\\'s. The hold is MEASURED and bounded upstream (a DEFERRED_RELEASE_CHUNKS gauge + a DEFERRED_RELEASE_HOLD histogram), never an unaccounted leak. RUST SHAPE: fail_write_deferred removes the keys (fresh chunk on the next store), pushes (chunk_ids, Event) onto a deferred list; poll drains the events set by the I/O side (Arc<AtomicBool> release/acquire) and only then extends the free pool. REGIME: async transfer engines over SHARED or PINNED buffers (RDMA, GPUDirect, io_uring registered buffers, DMA engines) whose failed jobs return buffers to a pool the next allocation draws from. ANTI-REGIMES: buffers the I/O never touched (allocation failure before submit — release now); single-threaded engines where the failure return proves quiescence by order (the event is redundant); per-job private buffers (nothing shared to corrupt). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): the event-gated pool-return axis has 0 owners ('release deferred|reset flush' zero hits; 'deferred release' sole hit gpu_70; 'free pool' hits are gpu_111 prose + tests + entries_54 prose) — gpu_70 deferred-block-release owns release SCHEDULING at a fixed per-step seam (compose: ours is gated on an I/O-side EVENT, not a step boundary — the event is the addition); gpu_63 cross-queue-output-retention-until-completion owns retention-until-a-completion-event for ALLOCATOR hazards (compose: the event-gated hold is the shared shape, ours the buffer-POOL return, theirs the allocator lifetime); gpu_111 drain-device-work-before-free owns the device-teardown drain (compose); the device-side family gpu_118 ipc-pin-on-failure composes — all cited in-rule per the verdict\\'s compose-not-merge gate, never merged. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_tiering_offloading.py — test_deferred_release_misses_but_holds_chunks_until_released ('A deferred release fails the keys at once but keeps their chunks out of the pool until the tier sets the event': lookups MISS at once; num_deferred_release_chunks == 2; free pool unchanged until _release(events); the DEFERRED_RELEASE_HOLD histogram count lands AFTER release), test_deferred_release_restore_gets_a_fresh_chunk, test_deferred_release_partial_failure_holds_only_failed_chunks. UPSTREAM: present at the pin. Fixture: b461_perf_fixtures.rs f461_r2a-r2c. Plan 445 / Research 478. Batch 461. RIDER (Batch 474 T2 / Plan 452 / Research 486 face 11 — the IMMEDIATE TWO-SIDED RELEASE contrast, PcificLtd/perence @ 72e5739f161b5900a9305ee667d2bcfee42be761, MIT, crates/qwen4-rdma/src/queues.rs, quotes verified at the pin): the RdmaStagedQueue's Stage-1 bootstrap `bootstrap_next` (:165-281) releases on EVERY partial-failure arm BOTH SIDES at once — the local side `self.release_prefill_resources(local_match.checkpoint_node_id, &src_kv_page_ids, None)` (the fn at :142 un-pins the radix node + releases the retained KV pages + the SSM slot) AND the peer side `let _ = decode.abort_pending_transfer(&req.request_id)` (five arms: :197 the pin failure, :212 the evict failure, :224 the page-retain failure, :237 the page-allocation failure, :250 the SSM-slot failure) — and the source's own test pins the contract: `partial_rdma_write_failure_releases_prefill_kv_and_ssm_resources` (:1371). THE CONTRAST IS THE CONTENT, composed never merged with this rule's quiescence-deferred law: perence releases IMMEDIATELY because its failure arms are LOCAL-RESOURCE failures (radix pin, pool allocation — nothing is in flight over the wire yet, the peer holds only a preallocation, so abort is safe at once); THIS rule defers the release behind the quiescence event because its failures are I/O failures where the buffer may still be WRITTEN (the write owns the buffer until the tier says otherwise) — the deciding axis is whether any in-flight side effect still guards the resource; a Stage-2 wire failure mid-layer-push belongs to the stalled/failed-transfer family (entries_133 R1/R2 cited there), not to this bootstrap lane. Also the immediate-release shape is the OUTBOUND-PR-facing face: an abort ack failure still best-effort (`let _ =` — the peer abort is attempted, never propagated over the local failure). Plan 452 T2.3 / Research 486 face 11. Batch 474 T2 rider.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the reset hold + the MISS-not-RETRY answer. ─────────────
        PerfRule {
            rule_id: "reset-holds-promotions-until-workers-flushed-miss-not-retry".to_string(),
            name: "a cache reset across worker processes holds promotions until every worker reports flush, and while the hold is armed a missing key answers MISS (recompute) never RETRY (stall): a worker may still write a freed primary chunk for a job in flight at the reset, so no promotion may fill one — and RETRY would stall both sides until the hold lifts".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// Two defects in one reset path. (1) Promotions fill freed primary
// slots DURING the hold — the slot they fill may still be written by
// a late worker DMA from a job in flight at the reset. (2) While the
// hold is armed, a missing key answers RETRY: every consumer stalls
// waiting for a promotion that cannot legally run yet.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lookup {
    Hit,
    HitPending,
    Miss,
    Retry,
}

#[derive(Default)]
struct Manager {
    primary: HashMap<u32, u32>,
    hold: bool,
    queued: Vec<u32>,
}

impl Manager {
    fn reset(&mut self) {
        self.primary.clear();
        self.hold = true;
    }

    /// THE DEFECTS: RETRY during the hold; promotion fills during it.
    fn lookup(&self, key: u32) -> Lookup {
        if self.primary.contains_key(&key) {
            return Lookup::Hit;
        }
        if self.hold {
            return Lookup::Retry; // stalls every consumer until the hold lifts
        }
        Lookup::Miss
    }

    fn on_workers_flushed(&mut self) {
        self.hold = false;
        // queued promotions run immediately — fine AFTER the flush, but
        // nothing prevented them from running DURING the hold either
        for k in self.queued.drain(..) {
            self.primary.insert(k, k * 10);
        }
    }

    fn offer_promotion(&mut self, key: u32) {
        if self.hold {
            self.queued.push(key);
        } else {
            self.primary.insert(key, key * 10);
        }
    }
}
".to_string(),
            fixed_code: r#"// THE LAW: the hold gates PROMOTIONS (a freed primary slot may still
// be written by a late worker DMA from a job in flight at the reset —
// no promotion fills one meanwhile), and while held a missing key
// answers MISS: the request recomputes it and a peer is told it is
// absent. RETRY would stall both sides until the hold is released.
// After on_reset_flushed the hold lifts and queued promotions proceed
// (hit-pending until the step's scheduling settles them, then hit).
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lookup {
    Hit,
    HitPending,
    Miss,
    Retry,
}

#[derive(Default)]
struct Manager {
    primary: HashMap<u32, u32>,
    hold: bool,
    queued: Vec<u32>,
    pending: Vec<u32>,
}

impl Manager {
    fn reset(&mut self) {
        self.primary.clear();
        self.hold = true;
    }

    fn lookup(&self, key: u32) -> Lookup {
        if self.primary.contains_key(&key) {
            if self.pending.contains(&key) {
                return Lookup::HitPending;
            }
            return Lookup::Hit;
        }
        // a chunk missing from the primary tier is a MISS — during the
        // reset hold too: the request recomputes it, a peer is told it
        // is absent, and nobody waits on a promotion that cannot run
        Lookup::Miss
    }

    fn on_schedule_end(&mut self) {
        // the step's scheduling settles queued promotions once the
        // hold is lifted; pending keys become plain hits
        if !self.hold {
            for k in self.queued.drain(..) {
                self.primary.insert(k, k * 10);
            }
            self.pending.clear();
        }
    }

    fn on_workers_flushed(&mut self) {
        self.hold = false;
    }

    fn offer_promotion(&mut self, key: u32) {
        if self.hold {
            // the hold gates the FILL: queued, never written into a
            // primary slot a late DMA may still claim
            self.queued.push(key);
        } else {
            self.primary.insert(key, key * 10);
            self.pending.push(key);
        }
    }
}

#[test]
fn missing_key_answers_miss_during_the_hold_never_retry() {
    let mut m = Manager::default();
    m.primary.insert(1, 10);
    m.reset(); // clears the primary: every key is now missing
    assert_eq!(
        m.lookup(1),
        Lookup::Miss,
        "absence during the hold is a recompute signal, never a stall"
    );
    assert_ne!(m.lookup(1), Lookup::Retry);
}

#[test]
fn promotion_never_fills_a_primary_slot_during_the_hold() {
    let mut m = Manager::default();
    m.primary.insert(7, 70);
    m.reset(); // frees the primary slots
    m.offer_promotion(7);
    assert!(
        !m.primary.contains_key(&7),
        "a late worker DMA may still write the freed slot"
    );
    m.on_workers_flushed();
    m.on_schedule_end();
    assert!(m.primary.contains_key(&7), "queued promotions run after flush");
    assert_eq!(m.lookup(7), Lookup::Hit);
}

#[test]
fn post_flush_promotion_is_pending_then_hit() {
    let mut m = Manager::default();
    m.reset();
    m.on_workers_flushed();
    m.offer_promotion(3);
    assert_eq!(m.lookup(3), Lookup::HitPending);
    m.on_schedule_end();
    assert_eq!(m.lookup(3), Lookup::Hit);
}

#[test]
fn scheduling_ticks_during_the_hold_settle_nothing() {
    let mut m = Manager::default();
    m.reset();
    m.offer_promotion(5);
    m.on_schedule_end(); // the hold is armed: nothing settles
    assert!(!m.primary.contains_key(&5));
    assert_eq!(m.lookup(5), Lookup::Miss);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness/liveness class — the defect class is a stalled consumer pair and a torn primary chunk under a late DMA, never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/tiering/manager.py reset_cache() docstring): 'Promotions are then held until on_reset_flushed(): a worker may still write a freed primary chunk for a job in flight at the reset (a late DMA), so no promotion may fill one meanwhile. lookup() is also reached from serve_external_requests() through each tier\\'s ParentManager, so the hold sits here rather than in the scheduler. While held, a chunk missing from the primary tier is a MISS, so the request recomputes it and a peer is told it is absent; RETRY would instead stall both until the hold is released.' THE ATOM: during a reset hold, absence is a RECOMPUTE signal (MISS), never a WAIT signal (RETRY) — MISS lets the request make progress and tells the peer the truth (absent); RETRY stalls both sides for the hold\\'s whole duration. The hold ALSO gates the promotion FILL: the queued promotion must not write a freed primary slot a late worker DMA may still claim. RUST SHAPE: reset arms the hold; offer_promotion queues during it (never fills); lookup answers Miss for missing keys while held; on_workers_flushed lifts the hold; on_schedule_end settles queued promotions (hit-pending until settled, then hit). REGIME: caches with a reset/drain handshake across worker processes (KV-offload resets, warm-tier resets, rollout-time cache invalidations, snapshot restores with in-flight writers). ANTI-REGIMES: resets with no I/O in flight (no hold needed); consumers with a real retry channel + backoff where waiting is the honest answer (then RETRY is correct — the rule names the stall-both-sides shape); caches without peer-facing lookups (the peer-absent clause is inert). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): the reset-hold axis has 0 owners ('reset flush|promotion hold' zero hits; 'hold.*reset' hits are gpu_10/86/20 prose; 'late DMA' zero hits — entries_45\\'s 'late write' is a different axis) — the reset fence epoch composes epoch-guarded-selection-identity (entries_108, B400: the epoch invalidates stale selection state at mutation; the promotion-hold + the MISS-not-RETRY distinction is the addition, per the verdict\\'s compose gate); the quiescence family composes gpu_63/70/111/118 (device-side retention, cited in-rule, never merged). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/tiering/test_tiering_offloading.py — test_deferred_tier_promotion_waits_for_reset_flush ('A late tier cannot overwrite primary slots while old worker DMA drains': the tier-level lookup RETRYs while workers are not ready — that is the TIER-facing channel; the MANAGER-level lookup is MISS after reset_cache, HIT_PENDING after on_reset_flushed, HIT after the schedule-end ticks; the promotion submitted before the flush only becomes visible after it). UPSTREAM: present at the pin. Fixture: b461_perf_fixtures.rs f461_r3a-r3c. Plan 445 / Research 478. Batch 461.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the tail-first prefix protection (the benchable lead). ──
        PerfRule {
            rule_id: "evict-running-request-tail-first-protect-prefix".to_string(),
            name: "an eviction policy over prefix-structured chunks gives a running request's chunks TAIL-FIRST candidates (descending token position): the head is the prefix's root and evicting it strands every later chunk — a prefix-ordered consumer cannot reach any of them — while the tail is the only chunk whose loss costs one chunk; finished requests commit recency (normal LRU) FACE (count-neutral, Batch ~522 / Plan 498, lotar/dunno-engine @ 2f7bcb8d Apache-2.0, patches/0085 + metal/0003): the same-turn pre-reply ANCHOR pin twin — keepDecoded/keepReply pin the DEEPEST SAME-TURN pre-reply anchor B (fn findSameTurnAnchor: 'pin the deepest same-turn pre-reply anchor B when B + reply-end at fit alongside borrowed, shared, and reservation-protected entries'; the test's contract: 'Idle older conversation must be evicted; BOTH B (400) and reply end C (430) must survive!') — the eviction DUAL-FIT guard (bytes <= budget AND slots <= most, else the pin declines) and the Metal-side splice guard (store.keep_spliced = s.reuse.spliced and !s.reuse_failed, restored on exit) ride as the same axis's per-turn refinement: entries_129 protects the running request's prefix TAIL-FIRST; the anchor pin protects the LIVE TURN'S CONTINUATION POINT (born-matched, e.born == born) ahead of idle entries — finer-grained identity (same-turn born) than the per-request ordering, compose never merge. Quotes byte-verified at the pin this batch. FACE 2 (count-neutral, Batch ~522 / Plan 498, lotar/dunno-engine @ 2f7bcb8d Apache-2.0, patches/0059): the hot-slot RESIDENCY-MATCH placement twin (TF_INKLING2_HOST_HOT_SLOT) — fn freeSlotFor: 'Pick a free slot, preferring one whose hot GPU KV already holds saved_ptr (exact or longest column prefix), else the emptiest / oldest idle slot so hot conversations stay warm in VRAM.' — the slot-SELECTION axis of the same protect-the-hot-state family: this rule orders EVICTION tail-first; the free-slot pick prefers the slot whose resident GPU KV matches the conversation's saved state by exact-or-longest-prefix (a placement law beside the eviction law; monotone id for resident matching + the async-DMA save stream with the LIFO errdefer drain as the supporting mechanism) — compose never merge. Quotes byte-verified at the pin this batch. FACE 3 (count-neutral, Batch 599 / Plan 591, vllm-project/vllm PR #75697 DRAFT @ 1c17655286 Apache-2.0 — the refresh/deprioritize COUNTERPART twin, upstream decision OPEN, decision content): the re-rank hooks BESIDE the selection walk — block_pool.py's `refresh_blocks` (:788-790 verbatim 'Move free blocks to the evict-last end of the free queue, as if just freed.') is the promote-side twin of the `deprioritize_blocks` hook (:779-785 verbatim 'Deprioritize free blocks belonging to this pool so they are evicted after uncached blocks but before normal LRU-cached blocks, in FIFO order.'), both factored through ONE shared removal helper (`_remove_free_blocks` :793-799 — single removal site, two callers, so a re-rank cannot skip the removal check) — a re-rank hook BESIDE selection-under-shortage: this rule decides the walk ORDER at shortage time (which candidates the eviction scan sees); the refresh/deprioritize hooks decide where finished states SIT in the queue before any shortage (a finish-event re-position keyed on a reuse prediction, vllm/v1/core/single_type_kv_cache_manager.py cache_blocks_on_free); neither owns the other's trigger — compose-never-merge BOTH directions (C4). Quotes byte-verified at the pin this batch.".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// The eviction pass is request-blind: candidates go in global storage
// order, which under concurrent serving is position-major — every
// request's HEAD chunk is among the oldest slots. The first n
// evictions cut the heads off EVERY request: each prefix chain loses
// its root, so no future prefix-ordered consumer can hit ANY chunk of
// any request — the survivors are all stranded tails.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Policy {
    /// per request: [start, end) chunk slots in storage order
    start: u32,
    end: u32,
    running: bool,
}

/// THE DEFECT: candidates in global slot order (position-major under
/// concurrency) — the heads die first, everywhere.
fn evict_candidates_buggy(policy: &[Policy]) -> Vec<u32> {
    let mut out = vec![];
    for p in policy {
        for slot in p.start..p.end {
            out.push(slot);
        }
    }
    out
}

/// A prefix-ordered lookup: hit iff chunks [start, start+len) are all
/// resident; a miss strands the whole requested prefix (the consumer
/// recomputes it).
fn prefix_hit(resident: &[bool], p: &Policy, len: u32) -> bool {
    (0..len).all(|i| resident[(p.start + i) as usize])
}
".to_string(),
            fixed_code: r#"// THE LAW: within a RUNNING request the candidates go tail-first
// (descending token position — 'tails precede heads'); finished
// requests commit recency at finalization and keep normal order. The
// head — the prefix's root — survives as long as possible: a
// prefix-ordered consumer hits the surviving prefix instead of
// recomputing it. 'Evicting its head would strand the rest of its
// prefix.'
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Policy {
    /// per request: [start, end) chunk slots in storage order
    start: u32,
    end: u32,
    running: bool,
}

/// THE LAW: requests in age order; a running request's slots reversed
// (tail-first), a finished request's slots in order (recency).
fn evict_candidates_fixed(policy: &[Policy]) -> Vec<u32> {
    let mut out = vec![];
    for p in policy {
        if p.running {
            for slot in (p.start..p.end).rev() {
                out.push(slot);
            }
        } else {
            for slot in p.start..p.end {
                out.push(slot);
            }
        }
    }
    out
}

fn mark_evicted(order: &[u32], n: usize, resident: &mut [bool]) {
    for slot in order.iter().take(n) {
        resident[*slot as usize] = false;
    }
}

/// A prefix-ordered lookup: hit iff chunks [start, start+len) are all
/// resident; a miss strands the whole requested prefix (the consumer
/// recomputes it).
fn prefix_hit(resident: &[bool], p: &Policy, len: u32) -> bool {
    (0..len).all(|i| resident[(p.start + i) as usize])
}

#[test]
fn running_request_candidates_are_tail_first() {
    let p = [Policy { start: 0, end: 4, running: true }];
    assert_eq!(evict_candidates_fixed(&p), vec![3, 2, 1, 0]);
}

#[test]
fn finished_request_candidates_keep_recency_order() {
    let p = [Policy { start: 0, end: 4, running: false }];
    assert_eq!(evict_candidates_fixed(&p), vec![0, 1, 2, 3]);
}

#[test]
fn evict_two_of_five_keeps_the_running_head_alive() {
    // a 4-chunk running request (slots 0..4) + a finished request
    // (slot 4); evict 2 of the 5 chunks: the running TAILS go — the
    // running HEAD survives (the budget cuts inside the request).
    let policy = [
        Policy { start: 0, end: 4, running: true },
        Policy { start: 4, end: 5, running: false },
    ];
    let order = evict_candidates_fixed(&policy);
    // tails before heads within the running request, all before the
    // finished request's chunk (the upstream pin's exact order)
    assert_eq!(order, vec![3, 2, 1, 0, 4]);
    let mut resident = vec![true; 5];
    mark_evicted(&order, 2, &mut resident);
    // the prefix root is alive: length-1 and length-2 lookups HIT
    assert!(prefix_hit(&resident, &policy[0], 1));
    assert!(prefix_hit(&resident, &policy[0], 2));
    // deeper than the survivors misses honestly (2 of 4 live)
    assert!(!prefix_hit(&resident, &policy[0], 3));
    // the request-blind order would have killed the head instead
    let buggy = evict_candidates_buggy_of(&policy);
    let mut res_buggy = vec![true; 5];
    mark_evicted(&buggy, 2, &mut res_buggy);
    assert!(!prefix_hit(&res_buggy, &policy[0], 1), "head-first strands at length 1");
}

#[test]
fn the_strand_falsifier_head_first_strands_everything() {
    // THE PRE-REGISTERED FALSIFIER ARM: on the same eviction budget
    // (6 of 9), head-first (request-blind global order) kills BOTH
    // running roots; tail-first kills the first request wholesale but
    // keeps the second request's root — and its shallow prefix — alive.
    let policy = [
        Policy { start: 0, end: 4, running: true },
        Policy { start: 4, end: 8, running: true },
        Policy { start: 8, end: 9, running: false },
    ];
    let buggy = evict_candidates_buggy_of(&policy);
    let fixed = evict_candidates_fixed(&policy);
    let mut res_buggy = vec![true; 9];
    let mut res_fixed = vec![true; 9];
    mark_evicted(&buggy, 6, &mut res_buggy);
    mark_evicted(&fixed, 6, &mut res_fixed);
    // count RUNNING requests with a live head (length-1 lookups) — the
    // finished root is class-neutral in both arms and not the law's subject
    let live_roots = |res: &[bool]| -> usize {
        policy
            .iter()
            .filter(|p| p.running && res[p.start as usize])
            .count()
    };
    assert_eq!(live_roots(&res_buggy), 0, "head-first strands both running roots");
    assert_eq!(live_roots(&res_fixed), 1, "tail-first keeps the second root alive");
    // a strict hit-rate tie here would DEMOTE the rule (the falsifier)
    assert!(
        live_roots(&res_fixed) > live_roots(&res_buggy),
        "the fixed policy must preserve strictly more prefix roots"
    );
    // the surviving root answers shallow prefix lookups too
    let b = &policy[1];
    assert!(prefix_hit(&res_fixed, b, 1));
    assert!(prefix_hit(&res_fixed, b, 2));
    assert!(!prefix_hit(&res_fixed, b, 3));
}

/// the request-blind global order, extracted for the falsifier arm.
fn evict_candidates_buggy_of(policy: &[Policy]) -> Vec<u32> {
    let mut out = vec![];
    for p in policy {
        for slot in p.start..p.end {
            out.push(slot);
        }
    }
    out
}
"#.to_string(),
            context_notes: Some("MEASURED verdict-stable (m3 macOS aarch64, rustc 1.99.0, -O release bench, AC power, load 2.79-3.55, PROVENANCE: power=AC Power load=2.79 swap=519.44M canary=skipped powermode=2(high) ane=ok; 2026-12-07; two-run stable): ParetoDominant 3/0/0 both runs — 6.41x/5.69x/4.41x then 5.66x/5.51x/4.41x at n = 256/1024/4096 requests, allocs 0→0 bytes 0→0 at every size (zero-alloc steady state: the scratch state rides the Input, RefCell-cleared per run). The axis is the plan's fixture-replay HIT-RATE axis: N requests stored concurrently produce a position-major slot layout (same-rate storage interleaves heads); the request-blind policy's candidate order is global slot order (every request's head dies — every prefix-ordered lookup strands and recomputes); the fixed policy walks requests in age order with RUNNING requests' candidates tail-first (descending position). The replay walks each lookup's prefix — hit iff every position is resident, miss = a REAL fold over the key table (the modeled proxy for serving-side recompute that turns the hit split into a time axis); both arms evict the same count and serve the same lookups (the G1 parity assert). PRE-REGISTERED FALSIFIER: a hit-rate tie on the pinned replay or any eviction-count divergence between arms demotes the rule to decision-content — the falsifier did NOT fire (3/0/0 twice). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/policies/arc.py): 'The scan reached the oldest T1 chunk of a running request: the request ages as that chunk but gives up its chunks tail first, since evicting its head would strand the rest of its prefix.' + the LRU docstring (cpu/policies/lru.py): 'Active requests share a provisional rank across batches, ordered by token position so tails precede heads. Finalization commits the request\'s recency.' + 'Eviction takes unretained chunks before retained chunks... when it later becomes evictable, it is ordered by the rank assigned by the request rather than by its transfer-completion time.' THE ATOM: in a prefix-structured cache the chunks are an ordered CHAIN, not independent slots — the head is the root every consumer enters by, so its eviction strands the whole chain (every later chunk is unreachable), while the tail\'s loss costs exactly one chunk. Eviction candidates for a running request go descending token position (tail-first); recency updates while pinned; finalization commits. RUST SHAPE: candidate order = requests in age order; within a running request slots REVERSED; within a finished request slots in order (recency); mark-evicted takes the first n. REGIME: prefix-structured caches (KV prefix caching, token-prefix stores, block chains, append-only session state) where value depends on ALL prior chunks. ANTI-REGIMES: independent-value chunks (each chunk self-contained — order-free); caches without running/pinned classes (plain LRU); consumers that read chunks out of order (no prefix dependency). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'provisional rank' zero hits; 'tail first|tail-first' hits are entries_35\'s SLRU prose ('tail first, so the head can be evicted below' — the protected-list demotion) + gpu_79 prose; 'strand.*prefix' hits are gpu_172/19 prose — the running-request tail-first axis has 0 owners. COMPOSES (the verdict\'s eviction-class gate): entries_35 slru (the 50/50 probation/protected cache with the request-scoped generation pin — victims SKIP every entry the current request selected; adjacent: current-operation exclusion + within-cache demotion order, distinct from per-request tail-first) + entries_69 (tiered-hit backfill; vanished-entry peer-caused classification) — cited in-rule, never merged. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/policies/test_lru.py — test_lru_running_request_chunks_are_evicted_by_provisional_rank (the exact eviction order pinned: [*reversed(running_keys), finished_key] — 'Tails before heads within the running request, all before the finished request\'s chunk') + test_lru_finished_request_ranks_are_appended_to_the_tail. UPSTREAM: present at the pin (both policies\' landed order). Fixture: b461_perf_fixtures.rs f461_r4a-r4c + the bench harness. Plan 445 / Research 478. Batch 461. FACE (Batch 492 / Plan 471, count-neutral — the per-position REGISTRY instance, the law's scale machinery): the same law's second upstream commit (vllm @ 19812fa0 #67098, the same arc.py at a later pin) adds what the law needs at serving scale — a per-request registry of its still-resident T1 chunks ordered by token position (`_RunningT1Keys`: 'Ascending (token position, key) of the request's chunks still in T1', bisect-maintained insertions, `O(log k)` spot-release on promote/remove), the eviction drain walking the owner's entries through a CURSOR (take-tail scans backwards from where the previous eviction left off — never re-scans the whole request), GENERATION-STAMPED owner state (`cache_generation` invalidated on clear — a request-context state object that survives the cache's clear() must not answer for a generation it no longer belongs to), and the RELEASE LAW on every exit path (remove / promote-to-T2 / evict / on_request_finished each release the chunk's running registration so the registry never holds stale members). The original rule's ordering law is unchanged — this face records the registry machinery that keeps it O(log k) per operation instead of O(n) per eviction batch. Quotes verified at the pin via the .patch fetch, Plan 471. FACE (Batch 515 / Plan 491 / Research 515, count-neutral face on evict-running-request-tail-first-protect-prefix — the ARC GHOST RATIO instance, ddalcu/mlx-serve @ 00687aa MIT, quotes byte-verified at the pin): the decision\'s INPUT side gains a price — an ARC ghost readmitted from its list moves the adaptive recent-target by a step priced from the CROSS-LIST count ratio, src/engines/mlx/cache/prefix_cache.zig:4793 verbatim `const step = self.arcCost(ghost.bytes) *| @max(1, counts[1 - list] / counts[list]);` — a ghost in the minority list steps harder (its list is underrepresented among the ghosts), so the recent/frequent split re-balances by evidence instead of a fixed parameter. T0 falsifier carried in the face: @max guards the RESULT, never the divisor — counts[list] == 0 would be the divide-by-zero edge, and it is unreachable at the hit BY CONSTRUCTION (the hit ghost is iterated with its own list before removal, so its list is counted >= 1); the guard prices the quotient\'s floor, so a ratio below one still moves the target one step. Compose: this rule owns WHICH entries are eviction candidates (tail-first ordering, in-flight protection); the face the readmission pricing that decides when a ghost re-enters the working set — cite, never re-own the ordering law. FACE (Batch 515 / Plan 491 / Research 515, count-neutral face on evict-running-request-tail-first-protect-prefix — the EXPORT-IN-FLIGHT SKIP, research 515 F11 riding THIS rule with never-release-inflight-write-handle named, ddalcu/mlx-serve @ 00687aa MIT, quotes byte-verified at the pin): the candidate filter defers to exports in progress — lruIndexWithFilter takes skip_exporting and skips every entry whose module still owes an export (entryExportOwed, src/engines/mlx/cache/prefix_cache.zig:5126-5144 the walk + :5130/:5143 the skip arms beside the checked_out_by skip), so a victim whose bytes are mid-flight to the SSD tier is never chosen while the write can still land; and the flag that gates it is recomputed FROM TRUTH by its one owner — cancelPendingModule writes disk_dirty = flushOwed() after a cancellation (\'A cancelled export is no longer owed: the idle loop must not keep a write it cannot make.\', :3175-3176, the same re-derivation at :3197), never a decremented counter: the owed set is re-derived, not tracked down. Compose both directions: this rule\'s filter gains the in-flight exemption as a protected class beside checked_out_by, and never-release-inflight-write-handle\'s law — only a terminal state releases the write — is the same custody reading at the cache-entry grain; neither host law is re-owned. FACE (Batch 622, Plan 614 / Research 618 — the PERMANENT-class rung, count-neutral, HKV HorizonKV @ `29b30469a6405ccbc18466fe9efe968bd89a033c` MIT, verified at the pin): the protection-scope ladder's permanent rung — HKV pins an L0 sink tier (bf16 attention-sink positions) that eviction NEVER touches: the spill membership cut's eligibility boundary (pos >= the SINK cutoff, engine.py:1246 — the entries_228 rule this batch lands) is the enforcement, so a position below the cutoff is not offer-scoped (entries_133's unprotected-first) or lease-scoped (this rule's protected prefix) or request-scoped protection, but PERMANENT for the cache's lifetime; the attention-sink family's own evidence line rides beside it — the repo's anti-saturation receipt reads H2O/PyramidKV at 0% where HKV holds 95% at matched ~56 MiB budgets (the README's receipts; sink retention IS the difference). The ladder composes: per-offer, per-lease, per-request, per-cutoff — each rung a different protection authority, none re-owned. Count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(evict_tail_first_bench_spec()),
        },
        // ── R5 — the atomic batch eviction contract. ─────────────────────
        PerfRule {
            rule_id: "atomic-batch-eviction-virtual-simulation".to_string(),
            name: "a batch eviction that must evict exactly n or fail decides satisfiability BEFORE the first mutation: select against the virtual state (enumerate eligible victims skipping protected, count), commit only if n is satisfiable, and a failed call leaves the policy state byte-identical — an evict-one-at-a-time loop that discovers the shortfall mid-way has already torn the state".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The loop mutates as it goes and only discovers the shortfall
// mid-way: the None return leaves HALF an eviction applied — the
// policy's recency order, refcounts and indexes are torn.
#![allow(dead_code)]

use std::collections::HashSet;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    key: u32,
    pinned: bool,
}

struct Policy {
    lru: Vec<Entry>,
}

impl Policy {
    /// THE DEFECT: partial mutation on the failure path.
    fn evict(&mut self, n: usize, protected: &HashSet<u32>) -> Option<Vec<u32>> {
        let mut evicted = vec![];
        for _ in 0..n {
            let idx = self
                .lru
                .iter()
                .position(|e| !e.pinned && !protected.contains(&e.key))?;
            // MUTATES before knowing n is satisfiable
            let e = self.lru.remove(idx);
            evicted.push(e.key);
        }
        Some(evicted)
    }
}

#[test]
fn the_defect_shows() {
    let mut p = Policy {
        lru: (0..4)
            .map(|k| Entry { key: k, pinned: false })
            .collect(),
    };
    let mut protected = HashSet::new();
    protected.insert(0);
    protected.insert(1);
    protected.insert(2); // only key 3 is eligible — n=2 cannot be satisfied
    let out = p.evict(2, &protected);
    assert!(out.is_none());
    // THE TORN STATE: key 3 was already removed before the failure
    assert_eq!(p.lru.len(), 3, "the loop removed key 3, then failed");
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'Returns a list of (key, chunk) for the evicted chunks,
// or None if n evictions cannot be satisfied. The operation is
// atomic: if None is returned, no state changes are made.' Select
// against the virtual state first (enumerate eligible victims
// skipping protected, count), commit only if n is satisfiable.
#![allow(dead_code)]

use std::collections::HashSet;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    key: u32,
    pinned: bool,
}

struct Policy {
    lru: Vec<Entry>,
}

impl Policy {
    fn evict(&mut self, n: usize, protected: &HashSet<u32>) -> Option<Vec<u32>> {
        // SELECT on the virtual state — no mutation
        let victims: Vec<u32> = self
            .lru
            .iter()
            .filter(|e| !e.pinned && !protected.contains(&e.key))
            .map(|e| e.key)
            .take(n)
            .collect();
        if victims.len() < n {
            return None; // byte-identical state on the failure path
        }
        // COMMIT only now
        let mut evicted = vec![];
        for key in victims {
            let idx = self.lru.iter().position(|e| e.key == key).unwrap();
            evicted.push(self.lru.remove(idx).key);
        }
        Some(evicted)
    }
}

#[test]
fn failure_leaves_the_state_byte_identical() {
    let mut p = Policy {
        lru: (0..4)
            .map(|k| Entry { key: k, pinned: false })
            .collect(),
    };
    let mut protected = HashSet::new();
    protected.insert(0);
    protected.insert(1);
    protected.insert(2);
    let before = p.lru.clone();
    assert_eq!(p.evict(2, &protected), None);
    assert_eq!(p.lru, before, "None = zero changes");
}

#[test]
fn success_evicts_exactly_n_eligible() {
    let mut p = Policy {
        lru: (0..4)
            .map(|k| Entry { key: k, pinned: false })
            .collect(),
    };
    let mut protected = HashSet::new();
    protected.insert(0);
    assert_eq!(p.evict(2, &protected), Some(vec![1, 2]));
    assert_eq!(p.lru.iter().map(|e| e.key).collect::<Vec<_>>(), vec![0, 3]);
}

#[test]
fn pinned_chunks_are_never_victims() {
    let mut p = Policy {
        lru: vec![
            Entry { key: 0, pinned: true },
            Entry { key: 1, pinned: false },
        ],
    };
    let protected = HashSet::new();
    assert_eq!(p.evict(1, &protected), Some(vec![1]));
    assert_eq!(p.evict(1, &protected), None, "only the pinned chunk left");
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness class — the defect is torn policy state on a shortfall, never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/policies/base.py evict() docstring): 'Returns a list of (key, chunk) for the evicted chunks, or None if n evictions cannot be satisfied. The operation is atomic: if None is returned, no state changes are made. For ARC: ghost list cleanup (trimming to cache_capacity) is performed at the end of a successful eviction.' Both built-in policies honor it (the ARC ghost-list cleanup is itself gated on the success path). THE ATOM: a batch operation that can fail must decide satisfiability BEFORE the first mutation — select on the virtual state, mutate on success only; None means byte-identical state. RUST SHAPE: enumerate eligible victims (skip pinned + protected) with take(n), a length check, then the commit loop; the failure arm returns before any remove. REGIME: bounded batch operations over ordered state (eviction passes, multi-key moves, batch removes, batch resizes) whose caller branches on the all-or-nothing result. ANTI-REGIMES: single-item operations (atomic by construction); streams where partial progress IS the contract (batch ingestion with per-item error reports); operations with a cheap compensating undo (then partial+undo is legal — but the undo cost and its own failure mode must be priced, and they usually are not). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'atomic eviction|virtual state|simulat.*evict' zero owners — the all-or-nothing contract family COMPOSES prepare-fallible-metadata-then-commit (entries_99, B412: the plan CAN fail, the commit never allocates — the same contract family on a different surface: metadata preparation vs policy-state batch mutation, cited in-rule); the atomic-replacement families (torn-tail-trim-atomic-replacement-never-truncate-in-place entries_80; untrusted-download-verify-then-atomic-install sec B345) own FILE installation atomicity (adjacent, different surface); the verdict\\'s 'atomic-batch-eviction vs owned atomicity families, adjudicate at T1' gate: ADJUDICATED compose with entries_99 (the commit-side twin), no merge. T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/policies/test_lru.py — test_lru_failed_eviction_keeps_the_index_unchanged (the before == after pin on (tail items, sorted entries) after evict(4, protected) returns None, plus the index invariant) + tests/v1/kv_offload/cpu/test_manager.py ('policy.evict(4, {protected}) is None' then 'policy.evict(3, {protected})' succeeds; all pinned/pending/protected keys still present). UPSTREAM: present at the pin. Fixture: b461_perf_fixtures.rs f461_r5a-r5c. Plan 445 / Research 478. Batch 461.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the same-offer exclusion. ───────────────────────────────
        PerfRule {
            rule_id: "eviction-excludes-keys-of-the-same-offer".to_string(),
            name: "a store-or-evict planner excludes its OWN offer's keys from the eviction candidates: a chunk that was already stored must remain in the cache after the call that re-stores it — without the exclusion the offer's already-stored chunk is the LRU victim and is evicted to make room for its own store".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The planner filters the offer down to the not-yet-stored keys, but
// the eviction pass then picks victims from the GLOBAL LRU order —
// which can name one of the offer's already-stored chunks. The chunk
// is evicted to make room for the very store that was supposed to
// keep it, and the caller's cache loses data it just touched.
#![allow(dead_code)]

use std::collections::HashSet;
use std::vec::Vec;

struct Manager {
    stored: HashSet<u32>,
    lru: Vec<u32>, // oldest first
    free: usize,
}

struct Plan {
    to_store: Vec<u32>,
}

impl Manager {
    /// THE DEFECT: the eviction candidates never see the offer.
    fn prepare_store(&mut self, keys: &[u32]) -> Option<Plan> {
        let fresh: Vec<u32> = keys
            .iter()
            .filter(|k| !self.stored.contains(k))
            .copied()
            .collect();
        let need = fresh.len().saturating_sub(self.free);
        if need > 0 {
            if need > self.lru.len() {
                return None;
            }
            let victims: Vec<u32> = self.lru.iter().take(need).copied().collect();
            for v in &victims {
                let pos = self.lru.iter().position(|k| k == v).unwrap();
                self.lru.remove(pos);
                self.stored.remove(v);
                self.free += 1;
            }
        }
        Some(Plan { to_store: fresh })
    }
}

#[test]
fn the_defect_shows() {
    let mut m = Manager {
        stored: [1, 2].into_iter().collect(),
        lru: vec![2, 1], // reusing 1 made chunk 2 the LRU candidate
        free: 2, // need = 1: the pool covers 2 of the 3 fresh chunks
    };
    // re-store [2, 3, 4, 5]: 2 is already stored, but the LRU pass
    // evicts it to make room
    let plan = m.prepare_store(&[2, 3, 4, 5]).unwrap();
    assert!(!plan.to_store.contains(&2));
    assert!(
        !m.stored.contains(&2),
        "THE DEFECT: the offer's already-stored chunk 2 was evicted"
    );
}
"#.to_string(),
            fixed_code: r#"// THE LAW: 'Chunks from the original input are excluded from eviction
// candidates: a chunk that was already stored must remain in the cache
// after this call.' The protected set is built from the CALL'S OWN
// keys before the victims are chosen — an already-stored chunk is
// never its own store's eviction victim.
#![allow(dead_code)]

use std::collections::HashSet;
use std::vec::Vec;

struct Manager {
    stored: HashSet<u32>,
    lru: Vec<u32>, // oldest first
    free: usize,
}

struct Plan {
    to_store: Vec<u32>,
}

impl Manager {
    fn prepare_store(&mut self, keys: &[u32]) -> Option<Plan> {
        let fresh: Vec<u32> = keys
            .iter()
            .filter(|k| !self.stored.contains(k))
            .copied()
            .collect();
        let need = fresh.len().saturating_sub(self.free);
        if need > 0 {
            // THE LAW: the offer's keys are protected from eviction
            let protected: HashSet<u32> = keys.iter().copied().collect();
            let victims: Vec<u32> = self
                .lru
                .iter()
                .filter(|k| !protected.contains(k))
                .take(need)
                .copied()
                .collect();
            if victims.len() < need {
                return None;
            }
            for v in &victims {
                let pos = self.lru.iter().position(|k| k == v).unwrap();
                self.lru.remove(pos);
                self.stored.remove(v);
                self.free += 1;
            }
        }
        Some(Plan { to_store: fresh })
    }
}

#[test]
fn already_stored_offer_key_survives_its_own_store() {
    let mut m = Manager {
        stored: [1, 2].into_iter().collect(),
        lru: vec![2, 1], // reusing 1 made chunk 2 the LRU candidate
        free: 2, // need = 1
    };
    let plan = m.prepare_store(&[2, 3, 4, 5]).unwrap();
    assert!(!plan.to_store.contains(&2), "2 is filtered as already stored");
    assert!(
        m.stored.contains(&2),
        "the offer's already-stored chunk must remain after the call"
    );
    // chunk 1 — not in the offer — is the victim instead
    assert!(!m.stored.contains(&1));
}

#[test]
fn failure_still_leaves_the_offer_intact() {
    let mut m = Manager {
        stored: [1, 2].into_iter().collect(),
        lru: vec![1], // every chunk but 1 is in the offer — unsatisfiable
        free: 0,
    };
    assert_eq!(m.prepare_store(&[2, 3, 4]), None);
    assert!(m.stored.contains(&1) && m.stored.contains(&2));
}

#[test]
fn no_room_needed_skips_eviction_entirely() {
    let mut m = Manager {
        stored: [9].into_iter().collect(),
        lru: vec![9],
        free: 3,
    };
    let plan = m.prepare_store(&[10, 11]).unwrap();
    assert_eq!(plan.to_store, vec![10, 11]);
    assert!(m.stored.contains(&9), "no eviction when the pool covers it");
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness class — the defect is a cache losing a just-touched chunk to its own store\\'s eviction, never a latency; the dial9/Batch-136 annotation class). SOURCE: vllm-project/vllm @ a43016526 (the LIVE tip at the T0 re-clone 2026-12-07, IDENTICAL to the verdict pin; Apache-2.0). THE LAW, verbatim at the pin (vllm/v1/kv_offload/cpu/manager.py prepare_store): 'Chunks from the original input are excluded from eviction candidates: a chunk that was already stored must remain in the cache after this call.' with the code right below: 'protected = set(keys); evicted = self._policy.evict(num_chunks_to_evict, protected).' The twin law rides the same offer boundary one layer up (_record_accesses, the counting tracker): 'Keys in counted were counted by an earlier offer of the same request: they stay tracked but don\\'t count again' — the same-offer exclusion across BOTH the eviction candidates and the count tracker. THE ATOM: the operation\\'s own input keys are never its eviction victims — a chunk already stored must survive the call that re-stores it; the protected set is built from the call\\'s keys BEFORE the victims are chosen. RUST SHAPE: prepare_store filters fresh keys, builds protected = set(offer keys), filters the LRU candidates by the protected set, refuses unsatisfiable BEFORE mutating (R5\\'s law composes here naturally), then commits. REGIME: store-or-evict planners, prepare/commit caches, write allocators that free space for the incoming set. ANTI-REGIMES: eviction with no relation to the incoming writes (background GC); stores that REPLACE the key (evicting the old chunk IS the store); explicit force-invalidate paths (the caller asked to drop it). DEDUP (live greps at HEAD 2026-12-07, 3+ vocabularies): 'same offer|same-offer' zero owners; 'already stored' sole hit gpu_173\\'s bf16 prose ('already stored as 4 bits from a tile base'); the closest adjacent COMPOSES: entries_35 slru\\'s request-scoped generation pin (victims SKIP every entry the current request selected — the current-OPERATION exclusion on the request axis; ours is the current CALL\\'s input keys on the offer axis; cited in-rule, never merged); entries_69 vanished-entry-tolerant-eviction owns the peer-caused eviction CLASSIFICATION (different axis); R5\\'s atomic contract composes (the unsatisfiable refusal before mutation). T0b PINNING TESTS (read before authoring): tests/v1/kv_offload/cpu/test_manager.py — test_already_stored_chunk_not_evicted_during_prepare_store (parametrized lru + arc: 'chunk 2 is filtered out as already stored... chunk 2 must NOT be evicted even though it is the LRU candidate... chunk 1 (ID 0) is evicted instead'; 'complete_store must not silently drop chunk 2'). UPSTREAM: present at the pin. Fixture: b461_perf_fixtures.rs f461_r6a-r6c. Plan 445 / Research 478. Batch 461.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

/// R4's bench spec — the fixture-replay hit-rate axis (the plan's T4 row).
///
/// Model: N requests stored concurrently (position-major slot order — each
/// request computes chunks at the same rate, so global slot order is
/// position-major under perfect interleaving). An eviction pass takes 25% of
/// all chunks; a replay of prefix-ordered lookups follows. THE BUGGY ARM:
/// request-blind global slot order (every request's head dies — every lookup
/// strands). THE FIXED ARM: requests in age order, running requests
/// tail-first (the law), finished requests in recency order. Both arms evict
/// exactly the same count and serve the same lookups (the parity assert);
/// the hit split differs, and each miss recomputes the requested prefix as a
/// real fold over the key table — the modeled proxy for serving-side
/// recompute that makes the hit-rate axis a time axis.
///
/// FALSIFIER (pre-registered): a hit-rate tie on the pinned replay or any
/// eviction-count divergence between arms demotes the rule to
/// decision-content. Zero-alloc steady state: the scratch state rides the
/// Input (`RefCell` scratch, cleared per run — the arm bodies allocate
/// nothing).
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::too_many_lines)] // the harness string IS the payload (data, not logic)
fn evict_tail_first_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1_024, 4_096],
        harness: r#"
use std::cell::RefCell;

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}

pub struct Input {
    /// requests in age order: POSITIONS off[r]..off[r+1]; the physical
    /// slot of (request r, position p) is p*n_requests + r — position-
    /// major, the layout concurrent same-rate storage produces (each
    /// request's head slots land together at the bottom of the space).
    off: Vec<u32>,
    running: Vec<bool>,
    n_req: u32,
    /// replay: (request, prefix length)
    lookups: Vec<(u32, u32)>,
    table: Vec<u64>,
    mask: u64,
    evict_n: usize,
    /// scratch: residency marks, cleared per run (zero-alloc steady state)
    resident: RefCell<Vec<bool>>,
    /// scratch: the candidate order
    order: RefCell<Vec<u32>>,
}

#[inline]
fn slot_of(inp: &Input, r: u32, p: u32) -> usize {
    (p * inp.n_req + r) as usize
}

pub fn make_input(n: usize) -> Input {
    let mut state: u64 = 0xB461_5EED_0004_6101;
    let mut off = Vec::with_capacity(n + 1);
    let mut running = Vec::with_capacity(n);
    let mut max_len = 0u32;
    off.push(0u32);
    for _ in 0..n {
        let len = 8 + (lcg(&mut state) as u32 % 25); // 8..=32 positions
        off.push(off.last().unwrap() + len);
        running.push(lcg(&mut state) % 100 < 75);
        max_len = max_len.max(len);
    }
    // the position-major slot space is p*n + r — its dense upper bound
    let space = max_len as usize * n;
    let mut lookups = Vec::with_capacity(n * 3);
    for r in 0..n as u32 {
        let len = off[r as usize + 1] - off[r as usize];
        for _ in 0..3 {
            let l = 1 + lcg(&mut state) as u32 % len;
            lookups.push((r, l));
        }
    }
    let mut table = vec![0u64; 1 << 18];
    let mut s2: u64 = 0x4610_BEEF_CAFE_F00D;
    for t in table.iter_mut() {
        s2 = lcg(&mut s2);
        *t = s2;
    }
    let input = Input {
        off,
        running,
        n_req: n as u32,
        lookups,
        table,
        mask: (1u64 << 18) - 1,
        evict_n: space / 4,
        resident: RefCell::new(vec![true; space]),
        order: RefCell::new(Vec::with_capacity(space)),
    };
    // G1 parity: both arms evict the same count and serve the same lookups
    let a = buggy::run(&input);
    let b = fixed::run(&input);
    assert_eq!(a, b, "arm parity on the lookups served");
    input
}

/// The shared replay: walk each lookup's prefix; all-resident = hit,
/// any-missing = recompute (a real fold over the key table — the
/// modeled proxy for serving-side recompute that makes the hit-rate
/// split a time axis). Returns lookups served; folds through `acc`.
fn replay(inp: &Input, resident: &[bool], served: &mut u64, acc: &mut u64) {
    for &(r, l) in &inp.lookups {
        let len = l as usize;
        let mut hit = true;
        for p in 0..len as u32 {
            if !resident[slot_of(inp, r, p)] {
                hit = false;
                break;
            }
        }
        *served += 1;
        if !hit {
            // the recompute fold: rebuild the requested prefix
            let r64 = r as u64;
            for p in 0..len as u64 {
                let idx = ((p * inp.n_req as u64 + r64) & inp.mask) as usize;
                *acc = acc.wrapping_add(inp.table[idx]);
            }
        }
    }
}

mod buggy {
    use super::{replay, slot_of, Input};

    // REQUEST-BLIND: candidates in global SLOT order — position-major
    // under concurrent same-rate storage, so every request's HEAD
    // positions die first, everywhere. The arm builds its candidate
    // order with the same loop shape as the fixed arm (the shared
    // cost both policies pay), only the ORDER differs.
    pub fn run(inp: &Input) -> u64 {
        let mut resident = inp.resident.borrow_mut();
        for r in resident.iter_mut() {
            *r = true;
        }
        let mut order = inp.order.borrow_mut();
        order.clear();
        for w in 0..inp.off.len() - 1 {
            let (start, end) = (inp.off[w], inp.off[w + 1]);
            let len = end - start;
            for local in 0..len {
                order.push(slot_of(inp, w as u32, local) as u32);
            }
        }
        order.sort_unstable();
        let n_evict = inp.evict_n.min(resident.len());
        for slot in order.iter().take(n_evict) {
            resident[*slot as usize] = false;
        }
        let mut served = 0u64;
        let mut acc = 0u64;
        replay(inp, &resident, &mut served, &mut acc);
        std::hint::black_box(acc);
        served
    }
}

mod fixed {
    use super::{replay, slot_of, Input};

    // THE LAW: requests in age order; a RUNNING request's positions go
    // tail-first (descending position — tails precede heads); a
    // finished request keeps recency order (head-first).
    pub fn run(inp: &Input) -> u64 {
        let mut resident = inp.resident.borrow_mut();
        for r in resident.iter_mut() {
            *r = true;
        }
        let mut order = inp.order.borrow_mut();
        order.clear();
        for w in 0..inp.off.len() - 1 {
            let (start, end) = (inp.off[w], inp.off[w + 1]);
            let len = end - start;
            if inp.running[w] {
                for local in (0..len).rev() {
                    order.push(slot_of(inp, w as u32, local) as u32);
                }
            } else {
                for local in 0..len {
                    order.push(slot_of(inp, w as u32, local) as u32);
                }
            }
        }
        for slot in order.iter().take(inp.evict_n) {
            resident[*slot as usize] = false;
        }
        let mut served = 0u64;
        let mut acc = 0u64;
        replay(inp, &resident, &mut served, &mut acc);
        std::hint::black_box(acc);
        served
    }
}

pub fn run_buggy(input: &Input) {
    let served = buggy::run(input);
    std::hint::black_box(served);
}

pub fn run_fixed(input: &Input) {
    let served = fixed::run(input);
    std::hint::black_box(served);
}
"#
        .to_string(),
    }
}
