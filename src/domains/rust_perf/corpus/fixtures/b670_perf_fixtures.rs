//! Batch 651 `rust_perf` fixtures, the konyok transcription (Plan 670 /
//! Research 665). Source: oy-ai/konyok @
//! `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (Apache-2.0). Original Rust
//! models, no source code copied.
//!
//! `r4_*` hold the code shipped in `entries_230`.
//!
//! Compiled and run before entry, debug and `-C opt-level=3`, no
//! dependencies, no warnings: `rustc --edition 2021 --test b670_perf_fixtures.rs`

#[allow(dead_code)]
mod r4_naive {
    // buggy: the periodic cleanup gives pages back to a storage that only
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
}

#[allow(dead_code)]
mod r4_fixed {
    // fixed: every cleanup sends the queued frees to the driver. The periodic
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
}

/// A driver that frees only what was flushed to it.
#[derive(Default)]
struct Gpu {
    live: Vec<(u64, u64)>,
    queued: Vec<u64>,
    next: u64,
    flushes: usize,
}

impl Gpu {
    fn driver_bytes(&self) -> u64 {
        self.live.iter().map(|&(_, bytes)| bytes).sum()
    }
}

macro_rules! storage_for {
    ($m:ident) => {
        impl $m::Storage for Gpu {
            fn alloc(&mut self, bytes: u64) -> u64 {
                self.next += 1;
                self.live.push((self.next, bytes));
                self.next
            }
            fn free(&mut self, id: u64) {
                self.queued.push(id);
            }
            fn flush(&mut self) {
                self.flushes += 1;
                let gone = std::mem::take(&mut self.queued);
                self.live.retain(|(id, _)| !gone.contains(id));
            }
        }
    };
}
storage_for!(r4_naive);
storage_for!(r4_fixed);

const PAGE: u64 = 2048;

/// f670_r4: the pool says it holds nothing, and the device holds it all.
/// The one explicit cleanup gives it back at once, which is the sawtooth.
#[test]
fn f670_r4_the_naive_pool_reports_flat_while_the_device_fills() {
    use r4_naive::{Cleanup, Pool, Storage};
    let mut gpu = Gpu::default();
    let mut pool = Pool { idle: Vec::new() };
    for _ in 0..1000 {
        pool.cleanup(&mut gpu, Cleanup::Periodic);
        assert_eq!(pool.reported_bytes(), 0);
        let id = gpu.alloc(PAGE);
        pool.idle.push((id, PAGE));
    }
    assert_eq!(gpu.driver_bytes(), 1000 * PAGE);
    pool.cleanup(&mut gpu, Cleanup::Explicit);
    assert_eq!(gpu.driver_bytes(), 0);
}

/// f670_r4: the same steps, measured at the driver.
#[test]
fn f670_r4_the_device_stays_flat_when_every_cleanup_flushes() {
    use r4_fixed::{Pool, Storage};
    let mut gpu = Gpu::default();
    let mut pool = Pool {
        idle: Vec::new(),
        capturing: false,
    };
    for _ in 0..1000 {
        pool.before_reserve(&mut gpu);
        let id = gpu.alloc(PAGE);
        pool.idle.push((id, PAGE));
        assert!(gpu.driver_bytes() <= PAGE);
    }
}

/// f670_r4: no free reaches the driver inside a capture window.
#[test]
fn f670_r4_a_capture_window_sees_no_driver_free() {
    use r4_fixed::{Pool, Storage};
    let mut gpu = Gpu::default();
    let id = gpu.alloc(PAGE);
    let mut pool = Pool {
        idle: vec![(id, PAGE)],
        capturing: true,
    };
    pool.before_reserve(&mut gpu);
    assert_eq!((gpu.flushes, gpu.driver_bytes()), (0, PAGE));
    pool.capturing = false;
    pool.before_reserve(&mut gpu);
    assert_eq!((gpu.flushes, gpu.driver_bytes()), (1, 0));
}
