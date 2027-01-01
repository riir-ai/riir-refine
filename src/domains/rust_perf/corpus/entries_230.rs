//! Entries slice, Batch 651 (Plan 670 / Research 665): the konyok
//! transcription's allocator rule. Source: oy-ai/konyok @
//! `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (Apache-2.0).
//! The code below is an original model, compiled and run in
//! `fixtures/b670_perf_fixtures.rs`.

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "pool-cleanup-flushes-queued-frees".to_string(),
            name: "a pool cleanup that only queues frees must also flush them to the driver, or the device fills while the pool reports a flat size".to_string(),
            category: "allocation".to_string(),
            buggy_code: r"// buggy: the periodic cleanup gives pages back to a storage that only
// queues frees, and nothing sends the queue to the driver. The pool reports
// a flat size while the device fills up.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cleanup {
    Periodic,
    Explicit,
}

/// A storage whose `free` waits for `flush`.
pub trait Storage {
    fn alloc(&mut self, bytes: u64) -> u64;
    fn free(&mut self, id: u64);
    fn flush(&mut self);
}

pub struct Pool {
    pub idle: Vec<(u64, u64)>,
}

impl Pool {
    pub fn reported_bytes(&self) -> u64 {
        self.idle.iter().map(|&(_, bytes)| bytes).sum()
    }

    pub fn cleanup(&mut self, storage: &mut impl Storage, kind: Cleanup) {
        for (id, _) in self.idle.drain(..) {
            storage.free(id);
        }
        if kind == Cleanup::Explicit {
            storage.flush();
        }
    }
}
".to_string(),
            fixed_code: r"// fixed: every cleanup sends the queued frees to the driver. The periodic
// one is skipped while a graph capture is prepared or recorded, so no driver
// free lands inside the window.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cleanup {
    Periodic,
    Explicit,
}

/// A storage whose `free` waits for `flush`.
pub trait Storage {
    fn alloc(&mut self, bytes: u64) -> u64;
    fn free(&mut self, id: u64);
    fn flush(&mut self);
}

pub struct Pool {
    pub idle: Vec<(u64, u64)>,
    pub capturing: bool,
}

impl Pool {
    pub fn reported_bytes(&self) -> u64 {
        self.idle.iter().map(|&(_, bytes)| bytes).sum()
    }

    /// The periodic cleanup's only caller.
    pub fn before_reserve(&mut self, storage: &mut impl Storage) {
        if !self.capturing {
            self.cleanup(storage, Cleanup::Periodic);
        }
    }

    /// `_kind` may decide WHICH pages go, never whether the driver hears.
    pub fn cleanup(&mut self, storage: &mut impl Storage, _kind: Cleanup) {
        for (id, _) in self.idle.drain(..) {
            storage.free(id);
        }
        storage.flush();
    }
}
".to_string(),
            context_notes: Some("Grade B, suggestion-only and NotBenchable-by-domain: the gain is device memory given back, which no CPU validator prices. THE DEFECT: two layers each defer. The pool hands idle pages to the storage, and the storage frees only when flushed. The flush sat on the explicit cleanup alone, so every page the PERIODIC cleanup gave back stayed allocated. The pool had already forgotten it, so its own report was right about the pool and silent about the device. SOURCE-REPORTED, vendor/cubecl-server/PATCHES.md: about 1.45 GB a minute on a decode soak, with 'the pool's own report flat (12 MiB)', until an out-of-memory reclaim 'flushed it all at once (a sawtooth)'. Graph captures opened near the top were refused, which is how it was noticed. THE FIX, memory_manage.rs:219-254: `cleanup` flushes every time, whatever started it. WHY THAT IS SAFE INSIDE A GRAPH ENGINE: the periodic cleanup runs only from a reservation that may release pages, never while a capture is prepared or recorded, so no driver free lands in a window. HOW TO SEE IT: compare the DRIVER's used bytes with the pool's report over a long run. The source's guard is a 160-sequence soak that allows 8 MiB of growth after warm-up, and it measured +214 MiB without the fix and +0 with it. A test that reads only the pool's report passes with the leak in place. REGIME: a pool above a storage or driver that batches frees. ANTI-REGIME: storages that free at once. Where a flush is expensive, batch it by queued BYTES with a bound, and never leave it to the explicit call alone. KINSHIP, compose never merge: kernel `residency-set-dirty-flag-batched-commit` (gpu_206) owns batching the commit with a budget that bounds it, and its frees are safe because that bound exists. `fail-closed-page-pool-tlb-flush-before-remap` (gpu_196) owns the flush before an address is used again. THIS owns the queue that nobody flushes. Upstream tracel-ai/cubecl @ b0f5047569e3841fc28489df5a66d91e36b36e37 flushes for a dedicated reclaim or an explicit cleanup only. Whether its storage defers in the same way was not checked, so this is not a claim of an upstream defect. Dedup at 46d4d567 (queued free, deferred dealloc, sawtooth, flush): no owner. Fixture: `fixtures/b670_perf_fixtures.rs` f670_r4 (flat report with a full device, the sawtooth, the flat device, no free inside a window). Source: oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696 (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 651 / Plan 670 / Research 665.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
