//! Entries slice, Batch 651 (Plan 670 / Research 665): the konyok
//! transcription's three kernel rules. Source: oy-ai/konyok @
//! `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (Apache-2.0).
//! `NotBenchable`-by-domain, no GOAT cell owed. The code below is an
//! original model, compiled and run in
//! `corpus/fixtures/b670_kernel_fixtures.rs`.

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub(super) fn entries() -> Vec<KernelRule> {
    vec![
        KernelRule {
            rule_id: "capture-page-pinning-addonly".to_string(),
            gpu_concept: "MECHANISM (the pages a graph capture may count on; category D, dispatch and capture correctness): a recorded run may add no memory, because an allocation would become part of the recording. So every reservation in it must be served from pages a warm-up run left in the pool. That holds only if the pool keeps what the warm-up took, and a pool that gives idle pages back in any run does not: a page the step needs early and then leaves idle is gone before the recording starts, and the recorded run, with the same reservations, finds fewer pages than its peak. THE LAW: what a reservation may do to the pages depends on the capture. Recording: serve from the pages held, or refuse. Preparing, which is the warm-up run: add pages, give none back. Another stream of the device records: the same, because that recording guards its pages by their place and nothing may move them. Otherwise: add and give back. THE SOURCE, vendor/cubecl-server/src/stream/capture.rs (page_update): 'Upstream released pages during the warmup run, as any run does', and the capture then failed with 'No room for 20480 bytes', not every time. TWO MORE PARTS. (1) SPARE PAGES, because the recorded run's peak varies a little with when the host drops its handles. The source keeps a byte budget of free pages per size bucket, 32 KiB clamped to 2..=64 pages, since two pages were too few for a 512-byte bucket that turns over many of them. It is a margin, not a promise. (2) BUCKET PAGES OF ONE FIXED SIZE, so that any free page of a bucket serves any request sent to it. ONLY WHILE A CAPTURE IS PREPARED OR RECORDED: the same strictness in ordinary runs 'always made eager decode allocate ~68 pages per token' (vendor/cubecl-server/PATCHES.md). MEASURED BY THE SOURCE on an RTX 3090: 27 of 27 captures succeed, where 2 of 3 failed before. REGIME: CUDA graph capture, or any record and replay path, over a pool that returns idle pages. ANTI-REGIME: a pool that never gives pages back, and a capture whose buffers are all allocated up front. KINSHIP, compose never merge: `graph-capture-bans-allocating-ops-replay-readdresses` (gpu_171) owns which OPS may join a recording. The capture-hygiene faces on `graph-fallback-coverage-ladder` (gpu_149) own what may be captured for the memory it pins, and returning the eager run's blocks to the driver BEFORE the warm-up. THIS owns what the pool may do from the start of the warm-up to the end of the recording, which is the opposite direction. Upstream tracel-ai/cubecl @ b0f5047569e3841fc28489df5a66d91e36b36e37 holds pages only while some stream records. Dedup at 46d4d567 over kernel_opt, rust_perf and sec (AddOnly, warmup run, page released, pool trim, no page may be added): no owner. NotBenchable-by-domain: the gain is a capture that succeeds, not time. Decision content, never a PR lead, and no GOAT cell is owed. Fixture: the embedded tests and `corpus/fixtures/b670_kernel_fixtures.rs` f670_r1 (the naive pool's recorded run is refused). Source: oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696 (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 651 / Plan 670 / Research 665.".to_string(),
            ref_shape: r#"// ref_shape: the pool lets idle pages go during the warm-up run, as it does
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
"#.to_string(),
            opt_pattern: r#"// opt_pattern: what a reservation may do to the pages depends on the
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
"#.to_string(),
        },
        KernelRule {
            rule_id: "capture-window-process-lock".to_string(),
            gpu_concept: "MECHANISM (one thread's capture and every other thread; category D, dispatch and capture correctness): CUDA has a capture mode in which an unsafe call from ANY thread, a sync or a blocking copy, invalidates the open window. Two models decoding on two threads then break each other's captures, and each one passes alone. THE SOURCE, crates/konyok-ops/src/graph.rs:27-29: 'cubecl-cuda begins captures in `CU_STREAM_CAPTURE_MODE_GLOBAL`: another thread's sync invalidates them'. THE SHAPE: one lock for the process, over every device, taken by whoever drives a device that may be capturing. That means the capture itself and every read-back too. Four properties. (1) RE-ENTRANT PER THREAD through a thread-local depth, because a step reads back while it already holds the lock. Only the outermost guard holds the mutex, so guards must nest in scopes: dropped out of order, the inner one is left guarding nothing. (2) POISON IS TAKEN: a panic in one step must not stop every later one. (3) FREE WHERE NOT NEEDED: on a backend without capture, or with replay off, the guard takes no lock. (4) A FAILED CAPTURE IS NOT A FAILED STEP: that step runs without a recording. THE LOCK ALONE IS NOT ENOUGH, and the source measured it: 'lock only 0/3 green'. Its runtime gave each OS thread its own stream, so the window read buffers another stream had written last, the runtime put a cross-stream wait INSIDE the window, and the driver refused it. The source therefore also sets one stream for the whole process when the device is opened, and 'lock + one stream: 3/3 green'. A lock orders threads. It says nothing about what the window itself does. REGIME: several models or sessions in one process with graph replay on. ANTI-REGIME: one driving thread, or a capture mode scoped to the calling thread, if the runtime offers it and nothing in the window needs the global one. The cost is that steps on different devices also wait for each other. KINSHIP, compose never merge: `concurrent-context-init-needs-process-wide-lock` (gpu_06) owns the lock around creating a device context, held once. `sticky-driver-mode-ends-before-panic-resumes` (gpu_171) owns ending the capture when the closure panics. `per-sequence-lazy-graph-capture-on-own-buffers` (gpu_102) owns whose buffers are recorded. THIS owns the other THREADS while the window is open. Dedup at 46d4d567 (CAPTURE_MODE, capture lock, capture thread, cross-stream wait, re-entrant): no owner. NotBenchable-by-domain: the gain is a capture that succeeds, not time. Decision content, never a PR lead, and no GOAT cell is owed. Fixture: the embedded tests (the second thread waits, nesting, poison, no wait off the backend, and the limit above) and `corpus/fixtures/b670_kernel_fixtures.rs` f670_r2. Source: oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696 (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 651 / Plan 670 / Research 665.".to_string(),
            ref_shape: r"// ref_shape: each thread captures its own step and reads back when it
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
".to_string(),
            opt_pattern: r#"// opt_pattern: one lock for the process, held by whoever drives a device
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
    let lock = outermost.then(|| {
        CAPTURE_LOCK
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    });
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
"#.to_string(),
        },
        KernelRule {
            rule_id: "has-no-code-three-gates-int8".to_string(),
            gpu_concept: "MECHANISM (a property of the DATA, proven once at load, decides which arithmetic is allowed; category C, compute correctness): 2-bit affine weights mean `(code - 1) * d`. A ternary model uses codes 0 to 2, so `(code - 1) * m` with m up to 127 fits in int8 and the int8 matrix units can run it. The FORMAT still allows code 3, where 2 * 127 does not fit and wraps to -2: a large positive weight becomes a small negative one, with no error anywhere. The format name cannot decide this. Only the codes can. THE PROOF, crates/konyok-quant/src/cube/mod.rs:100-123: read every code once while loading, eight bytes at a time. `codes & (codes >> 1)` sets a bit where two neighbouring bits are both set. Half of those pairs straddle two codes, so the result is masked with 0x5555555555555555 before it is compared with zero. FALSE MEANS NOT PROVEN, which is always safe: another codec, an unexpected block shape, a row count that overflows or host bytes that are missing all answer false. THE USE: int8 'only for a weight proven ternary; every other one runs in `HalfScaled`, which holds all four codes', and a launch over several weights needs the proof for ALL of them. SECOND FORM, for a kernel that must take every code in int8 (int8_gemm.rs:24-27): 'A row that holds a code 3 is therefore folded with 63 in place of 127', because 2 * 63 fits. The kernel sees the code while it stages the row, and only rows that have one pay for a second pass and lose one bit. REGIME: a narrow integer path whose range argument rests on values the format does not forbid. ANTI-REGIME: formats whose every code fits, and weights that change after loading, where the proof has to be cleared with them. KINSHIP, compose never merge: `ptq1-value-exact-transcode-roundtrip-fallback` (gpu_106) tests the same property to choose a smaller STORAGE format. `proven-redundant-operand-load-elision` (gpu_50) proves two operands EQUAL to delete a load. THIS proves a RANGE to admit an arithmetic width. Dedup at 46d4d567 (code 3, int8 overflow, load-time proof, proven ternary, i8 range): those two, no owner. NotBenchable-by-domain: int8 against half speed is the chip's own figure, and the rule is about when int8 is allowed. Decision content, never a PR lead. Fixture: the embedded tests (a code 3 at every position, neighbouring bits, every not-proven case, one unproven weight in a launch) and `corpus/fixtures/b670_kernel_fixtures.rs` f670_r3 (the naive row flips the sign). Source: oy-ai/konyok @ 1fcd55f0a305d980c18c2d1d02b3e025c8b6a696 (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 651 / Plan 670 / Research 665.".to_string(),
            ref_shape: r"// ref_shape: 2-bit codes mean `(code - 1) * d`, so the weights of a ternary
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
".to_string(),
            opt_pattern: r#"// opt_pattern: read every code ONCE, at load, and remember whether code 3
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
        .map(|c| c.iter().enumerate().fold(0, |b, (i, &v)| b | (v << (i * 2))))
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
"#.to_string(),
        },
    ]
}
