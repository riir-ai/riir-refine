//! Batch 651 `kernel_opt` fixtures, the konyok transcription (Plan 670 /
//! Research 665). Source: oy-ai/konyok @
//! `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (Apache-2.0). Original Rust
//! models, no source code copied.
//!
//! The `*_shipped` modules hold `entries_gpu_236` and carry their own tests.
//! The tests here run the naive arms and the face on
//! `bit-exact-constrained-geometry-search`.
//!
//! Compiled and run before entry, debug and `-C opt-level=3`, no
//! dependencies, no warnings: `rustc --edition 2021 --test b670_kernel_fixtures.rs`

#[allow(dead_code)]
mod r1_naive {
    // ref_shape: the pool lets idle pages go during the warm-up run, as it does
    // in any run. A page the warm-up needed early is gone when the recorded run
    // asks for it, and the recorded run may not add one.
    #![allow(dead_code)]

    const IDLE_LIMIT: u64 = 4;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Phase {
        Eager,
        Preparing,
        Recording,
    }

    struct Page {
        used: bool,
        last_use: u64,
    }

    pub struct NaivePool {
        pages: Vec<Page>,
        clock: u64,
        pub phase: Phase,
    }

    impl NaivePool {
        pub fn new() -> Self {
            NaivePool {
                pages: Vec::new(),
                clock: 0,
                phase: Phase::Eager,
            }
        }

        pub fn reserve(&mut self) -> Result<usize, String> {
            self.clock += 1;
            let recording = self.phase == Phase::Recording;
            if !recording {
                let now = self.clock;
                // Runs while preparing too.
                self.pages
                    .retain(|p| p.used || now - p.last_use <= IDLE_LIMIT);
            }
            if let Some(i) = self.pages.iter().position(|p| !p.used) {
                self.pages[i].used = true;
                return Ok(i);
            }
            if recording {
                return Err("no room, and no page may be added".to_string());
            }
            self.pages.push(Page {
                used: true,
                last_use: self.clock,
            });
            Ok(self.pages.len() - 1)
        }

        pub fn free(&mut self, page: usize) {
            self.pages[page].used = false;
            self.pages[page].last_use = self.clock;
        }
    }
}

#[allow(dead_code)]
mod r1_shipped {
    // opt_pattern: what a reservation may do to the pages depends on the
    // capture. Preparing one already forbids giving pages back, so the recorded
    // run finds every page its warm-up run took. Spare pages are kept only then.
    #![allow(dead_code)]

    const IDLE_LIMIT: u64 = 4;
    const SPARE_BYTES: u64 = 32 * 1024;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Phase {
        Eager,
        Preparing,
        Recording,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PageUpdate {
        /// Add pages, and give idle ones back.
        Allow,
        /// Add pages, give none back.
        AddOnly,
        /// Serve from the pages held, or refuse.
        Forbidden,
    }

    /// `device_records` is true while ANY stream of the device records: that
    /// recording guards pages by their place, so no stream may move them.
    pub fn page_update(phase: Phase, device_records: bool) -> PageUpdate {
        match phase {
            Phase::Recording => PageUpdate::Forbidden,
            Phase::Preparing => PageUpdate::AddOnly,
            Phase::Eager if device_records => PageUpdate::AddOnly,
            Phase::Eager => PageUpdate::Allow,
        }
    }

    /// Free pages to keep beyond the one just served, as a byte budget: two are
    /// too few for a bucket of small pages that turns over many of them.
    pub fn spare_pages(page_bytes: u64) -> usize {
        (SPARE_BYTES / page_bytes.max(1)).clamp(2, 64) as usize
    }

    struct Page {
        used: bool,
        last_use: u64,
    }

    pub struct Pool {
        pages: Vec<Page>,
        page_bytes: u64,
        clock: u64,
        pub phase: Phase,
        pub device_records: bool,
    }

    impl Pool {
        pub fn new(page_bytes: u64) -> Self {
            Pool {
                pages: Vec::new(),
                page_bytes,
                clock: 0,
                phase: Phase::Eager,
                device_records: false,
            }
        }

        pub fn held(&self) -> usize {
            self.pages.len()
        }

        pub fn reserve(&mut self) -> Result<usize, String> {
            self.clock += 1;
            let update = page_update(self.phase, self.device_records);
            if update == PageUpdate::Allow {
                let now = self.clock;
                self.pages
                    .retain(|p| p.used || now - p.last_use <= IDLE_LIMIT);
            }
            let page = match self.pages.iter().position(|p| !p.used) {
                Some(i) => i,
                None if update == PageUpdate::Forbidden => {
                    return Err("no room, and no page may be added".to_string());
                }
                None => self.add(),
            };
            self.pages[page].used = true;
            if self.phase == Phase::Preparing {
                let free = self.pages.iter().filter(|p| !p.used).count();
                for _ in free..spare_pages(self.page_bytes) {
                    self.add();
                }
            }
            Ok(page)
        }

        fn add(&mut self) -> usize {
            self.pages.push(Page {
                used: false,
                last_use: self.clock,
            });
            self.pages.len() - 1
        }

        pub fn free(&mut self, page: usize) {
            self.pages[page].used = false;
            self.pages[page].last_use = self.clock;
        }
    }

    /// `peak` pages at once, then a long tail that needs one at a time.
    fn step(pool: &mut Pool, peak: usize) -> Result<(), String> {
        let mut held = Vec::new();
        for _ in 0..peak {
            held.push(pool.reserve()?);
        }
        for page in held {
            pool.free(page);
        }
        for _ in 0..20 {
            let page = pool.reserve()?;
            pool.free(page);
        }
        Ok(())
    }

    #[test]
    fn the_recorded_run_finds_what_the_warm_up_took() {
        let mut pool = Pool::new(1 << 20);
        pool.phase = Phase::Preparing;
        step(&mut pool, 9).unwrap();
        pool.phase = Phase::Recording;
        step(&mut pool, 9).unwrap();
    }

    #[test]
    fn spare_pages_cover_a_slightly_larger_recorded_peak() {
        let mut pool = Pool::new(512);
        pool.phase = Phase::Preparing;
        step(&mut pool, 9).unwrap();
        pool.phase = Phase::Recording;
        // Handles were dropped later than in the warm-up run.
        step(&mut pool, 11).unwrap();
        // The budget is a margin, not a promise.
        assert!(step(&mut pool, 200).is_err());
    }

    #[test]
    fn outside_a_capture_idle_pages_still_go_back() {
        let mut pool = Pool::new(1 << 20);
        step(&mut pool, 9).unwrap();
        assert_eq!(pool.held(), 1);
    }

    #[test]
    fn another_streams_recording_keeps_the_pages_in_place() {
        let mut pool = Pool::new(1 << 20);
        pool.device_records = true;
        step(&mut pool, 9).unwrap();
        assert_eq!(pool.held(), 9);
    }

    #[test]
    fn the_spare_budget_is_bytes_within_limits() {
        assert_eq!(spare_pages(512), 64);
        assert_eq!(spare_pages(4 << 10), 8);
        assert_eq!(spare_pages(256 << 10), 2);
    }
}

#[allow(dead_code)]
mod r2_naive {
    // ref_shape: each thread captures its own step and reads back when it
    // likes. The driver's global capture mode counts a sync from ANY thread
    // against the open window.
    #![allow(dead_code)]

    pub trait Driver {
        fn begin_capture(&self);
        /// Fails when something unsafe happened while the window was open.
        fn end_capture(&self) -> Result<(), String>;
        fn sync(&self);
    }

    pub fn capture_step(driver: &impl Driver, launches: impl FnOnce()) -> Result<(), String> {
        driver.begin_capture();
        launches();
        driver.end_capture()
    }

    pub fn read_back(driver: &impl Driver) {
        driver.sync();
    }
}

#[allow(dead_code)]
mod r2_shipped {
    // opt_pattern: one lock for the process, held by whoever drives a device
    // that may be capturing. It is re-entrant per thread, because a step reads
    // back while it already holds the lock, and a poisoned lock is taken anyway.
    #![allow(dead_code)]
    use std::cell::Cell;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    static CAPTURE_LOCK: Mutex<()> = Mutex::new(());

    thread_local! {
        static DEPTH: Cell<u32> = const { Cell::new(0) };
    }

    /// Keep guards in scopes that nest: the OUTERMOST one holds the lock.
    /// It holds a `MutexGuard`, so the compiler keeps it on its own thread.
    pub struct CaptureGuard {
        lock: Option<MutexGuard<'static, ()>>,
        counted: bool,
    }

    /// `may_capture` is false on a backend without capture, or with replay
    /// turned off. Such a guard holds nothing and never waits.
    pub fn capture_guard(may_capture: bool) -> CaptureGuard {
        if !may_capture {
            return CaptureGuard {
                lock: None,
                counted: false,
            };
        }
        let outermost = DEPTH.with(|d| d.replace(d.get() + 1) == 0);
        let lock = outermost.then(|| CAPTURE_LOCK.lock().unwrap_or_else(PoisonError::into_inner));
        CaptureGuard {
            lock,
            counted: true,
        }
    }

    impl Drop for CaptureGuard {
        fn drop(&mut self) {
            if self.counted {
                DEPTH.with(|d| d.set(d.get() - 1));
            }
            drop(self.lock.take());
        }
    }

    pub trait Driver {
        fn begin_capture(&self);
        /// Fails when something unsafe happened while the window was open.
        fn end_capture(&self) -> Result<(), String>;
        fn sync(&self);
    }

    /// An `Err` means this step has to run without a recording.
    pub fn capture_step(driver: &impl Driver, launches: impl FnOnce()) -> Result<(), String> {
        let _guard = capture_guard(true);
        driver.begin_capture();
        launches();
        driver.end_capture()
    }

    pub fn read_back(driver: &impl Driver) {
        let _guard = capture_guard(true);
        driver.sync();
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
        use std::sync::mpsc;
        use std::time::Duration;

        #[derive(Default)]
        struct Global {
            open: AtomicBool,
            broken: AtomicBool,
        }

        impl Driver for Global {
            fn begin_capture(&self) {
                self.broken.store(false, SeqCst);
                self.open.store(true, SeqCst);
            }
            fn end_capture(&self) -> Result<(), String> {
                self.open.store(false, SeqCst);
                match self.broken.load(SeqCst) {
                    true => Err("capture invalidated".to_string()),
                    false => Ok(()),
                }
            }
            fn sync(&self) {
                if self.open.load(SeqCst) {
                    self.broken.store(true, SeqCst);
                }
            }
        }

        #[test]
        fn another_threads_sync_waits_for_the_window() {
            let driver = Global::default();
            let (started, wait_started) = mpsc::channel();
            let (done, wait_done) = mpsc::channel();
            std::thread::scope(|scope| {
                let recorded = capture_step(&driver, || {
                    scope.spawn(|| {
                        started.send(()).unwrap();
                        read_back(&driver);
                        done.send(()).unwrap();
                    });
                    wait_started.recv().unwrap();
                    // Without the lock the sync lands here, inside the window.
                    let early = wait_done.recv_timeout(Duration::from_millis(50));
                    assert!(early.is_err(), "the sync did not wait");
                });
                assert_eq!(recorded, Ok(()));
                wait_done.recv().unwrap();
            });
        }

        #[test]
        fn a_nested_guard_does_not_wait_for_itself() {
            let outer = capture_guard(true);
            let inner = capture_guard(true);
            assert!(outer.lock.is_some() && inner.lock.is_none());
            drop(inner);
            drop(outer);
            assert_eq!(DEPTH.with(Cell::get), 0);
            assert!(capture_guard(true).lock.is_some());
        }

        #[test]
        fn a_panic_under_the_guard_leaves_it_usable() {
            let panicked = std::thread::spawn(|| {
                let _guard = capture_guard(true);
                panic!("a kernel failed");
            });
            assert!(panicked.join().is_err());
            assert!(capture_guard(true).lock.is_some());
        }

        #[test]
        fn a_backend_without_capture_never_waits() {
            let _held = capture_guard(true);
            let free = std::thread::spawn(|| capture_guard(false).lock.is_none());
            assert!(free.join().unwrap());
        }

        /// The limit: the lock orders threads, and says nothing about what the
        /// window itself does. A wait on another stream's write still breaks it.
        #[test]
        fn a_wait_inside_the_window_breaks_it_despite_the_lock() {
            let driver = Global::default();
            assert!(capture_step(&driver, || driver.sync()).is_err());
        }
    }
}

#[allow(dead_code)]
mod r3_naive {
    // ref_shape: 2-bit codes mean `(code - 1) * d`, so the weights of a ternary
    // model fit in int8 at a full scale of 127. The format also has code 3, and
    // 2 * 127 does not fit: it wraps, and the weight changes sign.
    #![allow(dead_code)]

    pub fn code(packed: &[u8], i: usize) -> u8 {
        (packed[i / 4] >> ((i % 4) * 2)) & 3
    }

    /// One row's weights as int8, in units of `peak / 127`.
    pub fn stage_row(packed: &[u8], cols: usize, factor: i32) -> Vec<i8> {
        (0..cols)
            .map(|i| ((code(packed, i) as i32 - 1) * factor) as i8)
            .collect()
    }

    pub fn dot(packed: &[u8], factor: i32, x: &[i8]) -> i32 {
        stage_row(packed, x.len(), factor)
            .iter()
            .zip(x)
            .map(|(&w, &x)| w as i32 * x as i32)
            .sum()
    }
}

#[allow(dead_code)]
mod r3_shipped {
    // opt_pattern: read every code ONCE, at load, and remember whether code 3
    // occurs. Only weights proven free of it take the int8 kernel, and a launch
    // over several weights needs the proof for all of them. Anything that could
    // not be checked counts as not proven.
    #![allow(dead_code)]

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Kernel {
        /// `(code - 1) * m` in int8, `m <= 127`.
        Int8,
        /// Holds all four codes.
        Half,
    }

    pub struct Weight {
        /// Rows of packed 2-bit codes, `None` when the host copy is gone.
        pub host: Option<Vec<u8>>,
        pub rows: usize,
        pub cols: usize,
        pub ternary: bool,
    }

    /// `false` means not proven, which is always safe.
    pub fn has_no_code_three(host: Option<&[u8]>, rows: usize, cols: usize) -> bool {
        if cols == 0 || cols % 32 != 0 {
            return false;
        }
        let Some(need) = rows.checked_mul(cols / 4) else {
            return false;
        };
        let Some(codes) = host.and_then(|bytes| bytes.get(..need)) else {
            return false;
        };
        let both_bits = codes.chunks_exact(8).fold(0u64, |seen, chunk| {
            let mut word = [0u8; 8];
            word.copy_from_slice(chunk);
            let word = u64::from_le_bytes(word);
            seen | (word & (word >> 1))
        });
        // Odd positions pair the high bit of one code with the low bit of the
        // next, so only the even ones say that a code is 3.
        both_bits & 0x5555_5555_5555_5555 == 0
    }

    pub fn load(host: Option<Vec<u8>>, rows: usize, cols: usize) -> Weight {
        let ternary = has_no_code_three(host.as_deref(), rows, cols);
        Weight {
            host,
            rows,
            cols,
            ternary,
        }
    }

    /// The kernel for one launch over `weights`.
    pub fn pick(weights: &[Weight]) -> Kernel {
        match !weights.is_empty() && weights.iter().all(|w| w.ternary) {
            true => Kernel::Int8,
            false => Kernel::Half,
        }
    }

    /// The form for a kernel that must take code 3 in int8 as well: the row is
    /// staged at 63 per peak, where `2 * 63` fits, and keeps one bit less.
    pub fn full_scale(row_has_code_three: bool) -> i32 {
        match row_has_code_three {
            true => 63,
            false => 127,
        }
    }

    fn pack(codes: &[u8]) -> Vec<u8> {
        codes
            .chunks(4)
            .map(|c| {
                c.iter()
                    .enumerate()
                    .fold(0, |b, (i, &v)| b | (v << (i * 2)))
            })
            .collect()
    }

    #[test]
    fn one_code_three_is_found_wherever_it_is() {
        for at in 0..64 {
            for around in 0..3u8 {
                let mut codes = vec![around; 64];
                assert!(has_no_code_three(Some(&pack(&codes)), 1, 64));
                codes[at] = 3;
                assert!(!has_no_code_three(Some(&pack(&codes)), 1, 64), "{at}");
            }
        }
    }

    #[test]
    fn neighbouring_bits_are_not_a_code_three() {
        // 2 then 1 is binary 01 10: two set bits side by side, in two codes.
        let codes: Vec<u8> = (0..64).map(|i| if i % 2 == 0 { 2 } else { 1 }).collect();
        assert!(has_no_code_three(Some(&pack(&codes)), 1, 64));
    }

    #[test]
    fn whatever_cannot_be_read_is_not_proven() {
        let codes = pack(&[0; 64]);
        assert!(has_no_code_three(Some(&codes), 1, 64));
        assert!(!has_no_code_three(None, 1, 64));
        assert!(!has_no_code_three(Some(&codes[..15]), 1, 64));
        assert!(!has_no_code_three(Some(&codes), 2, 64));
        assert!(!has_no_code_three(Some(&codes), 1, 60));
        assert!(!has_no_code_three(Some(&codes), usize::MAX, 64));
    }

    #[test]
    fn one_unproven_weight_moves_the_whole_launch() {
        let trits = || load(Some(pack(&[2; 64])), 1, 64);
        let four = || load(Some(pack(&[3; 64])), 1, 64);
        assert_eq!(pick(&[trits(), trits()]), Kernel::Int8);
        assert_eq!(pick(&[trits(), four()]), Kernel::Half);
        assert_eq!(pick(&[four(), trits()]), Kernel::Half);
        assert_eq!(pick(&[]), Kernel::Half);
    }

    #[test]
    fn the_narrow_scale_holds_every_code_it_is_given() {
        for (codes, wide) in [(0..3, false), (0..4, true)] {
            for code in codes {
                let value = (code - 1) * full_scale(wide);
                assert!(i8::try_from(value).is_ok(), "{code}");
            }
        }
        assert!(i8::try_from(2 * full_scale(false)).is_err());
    }
}

/// f670_r1: the naive pool drops idle pages during the warm-up run, and the
/// recorded run, which makes the same reservations, is refused.
#[test]
fn f670_r1_the_naive_recorded_run_has_no_room() {
    fn step(pool: &mut r1_naive::NaivePool) -> Result<(), String> {
        let held: Result<Vec<_>, _> = (0..9).map(|_| pool.reserve()).collect();
        for page in held? {
            pool.free(page);
        }
        for _ in 0..20 {
            let page = pool.reserve()?;
            pool.free(page);
        }
        Ok(())
    }
    let mut pool = r1_naive::NaivePool::new();
    pool.phase = r1_naive::Phase::Preparing;
    step(&mut pool).unwrap();
    pool.phase = r1_naive::Phase::Recording;
    assert!(step(&mut pool).is_err());
}

/// f670_r2: without the lock, a sync on another thread ends the capture.
#[test]
fn f670_r2_the_naive_capture_is_broken_by_another_thread() {
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    #[derive(Default)]
    struct Global {
        open: AtomicBool,
        broken: AtomicBool,
    }
    impl r2_naive::Driver for Global {
        fn begin_capture(&self) {
            self.open.store(true, SeqCst);
        }
        fn end_capture(&self) -> Result<(), String> {
            self.open.store(false, SeqCst);
            match self.broken.load(SeqCst) {
                true => Err("capture invalidated".to_string()),
                false => Ok(()),
            }
        }
        fn sync(&self) {
            if self.open.load(SeqCst) {
                self.broken.store(true, SeqCst);
            }
        }
    }
    let driver = Global::default();
    let recorded = r2_naive::capture_step(&driver, || {
        std::thread::scope(|scope| {
            scope.spawn(|| r2_naive::read_back(&driver));
        });
    });
    assert!(recorded.is_err());
}

/// f670_r3: code 3 at full scale wraps to a small negative weight.
#[test]
fn f670_r3_the_naive_row_flips_the_sign_of_code_three() {
    let codes = [0b11u8; 8]; // one code 3, then three codes 0, per byte
    let staged = r3_naive::stage_row(&codes, 32, 127);
    assert_eq!(staged[..4], [-2, -127, -127, -127]);
    let mut x = [0i8; 32];
    x[0] = 100;
    assert!(
        r3_naive::dot(&codes, 127, &x) < 0,
        "the true value is +25400"
    );
    assert_eq!(r3_naive::dot(&codes, 63, &x), 2 * 63 * 100);
}

/// Candidates in the summation order of `pinned`, or in the first one's when
/// none has it.
fn same_order<C, K: PartialEq>(all: Vec<C>, pinned: &C, order: impl Fn(&C) -> K) -> Vec<C> {
    let wanted = order(pinned);
    let key = match all.iter().any(|c| order(c) == wanted) {
        true => wanted,
        false => match all.first() {
            Some(first) => order(first),
            None => return all,
        },
    };
    all.into_iter().filter(|c| order(c) == key).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    rows: usize,
    lanes: usize,
}

/// A row's sum over `lanes` partial sums. `rows` only places rows.
fn sum(x: &[f32], shape: Shape) -> u32 {
    let mut partial = vec![0f32; shape.lanes];
    for (i, v) in x.iter().enumerate() {
        partial[i % shape.lanes] += v;
    }
    partial.iter().fold(0f32, |a, b| a + b).to_bits()
}

/// f670_f5, the face on `bit-exact-constrained-geometry-search`: the order
/// key is filtered BEFORE the ranking, so a ranking that changes under load
/// changes the speed and never the bits.
#[test]
fn f670_f5_a_noisy_ranking_cannot_change_the_bits() {
    let x: Vec<f32> = (0..97).map(|i| 1.0 / (i as f32 + 0.3)).collect();
    let all: Vec<Shape> = [(1, 1), (4, 1), (2, 4), (1, 4), (4, 8)]
        .map(|(rows, lanes)| Shape { rows, lanes })
        .to_vec();
    let bits = |set: &[Shape]| {
        let mut bits: Vec<u32> = set.iter().map(|&s| sum(&x, s)).collect();
        bits.sort();
        bits.dedup();
        bits.len()
    };
    assert!(bits(&all) > 1, "any of them may win the ranking");
    let hand = Shape { rows: 8, lanes: 4 };
    let pinned = same_order(all.clone(), &hand, |s| s.lanes);
    assert_eq!(pinned.len(), 2);
    assert_eq!(bits(&pinned), 1);
    assert_eq!(sum(&x, pinned[0]), sum(&x, hand));

    // The limit: with no candidate in the pinned order the bits are stable
    // from run to run, but they are not the hand kernel's.
    let other = Shape { rows: 8, lanes: 2 };
    let fallback = same_order(all, &other, |s| s.lanes);
    assert!(fallback.iter().all(|s| s.lanes == 1));
    assert_ne!(sum(&x, fallback[0]), sum(&x, other));
    assert!(same_order(Vec::<Shape>::new(), &hand, |s| s.lanes).is_empty());
}
