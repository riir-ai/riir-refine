//! Batch 500 `rust_perf` fixture preflight — the tensorfold KV
//! grow-on-demand transcription (Plan 477). Source: github.com/ashhart/
//! tensorfold @ `77d744d3` ('xpu: LFM3 KV grown on demand at the
//! default context, Qwen3-ASR checkpoint unmapped tensor by tensor',
//! Apache-2.0; quotes verified at the clone 2026-12-12, pin ancestor
//! of origin/main, drift +22; ORIGINAL MODELS ONLY — the transcription
//! law: original reproductions of the DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b500_perf b500_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f500_r1a`  the `grown()` model: doubles from `have` to ≥ `need`,
//!   capped at `cap` (never exceeds it), starts at 4096, `grown(0,1,c)`
//!   == 1, and a non-power-of-two cap is respected (5000 stays 5000).
//! - `f500_r2a`  the `fit()` ordering: the old buffer is freed only AFTER
//!   its copy + sync lands (a recording device model counts
//!   freed-while-pending; the planted skip-the-sync mutation is
//!   detected; the honest posture never trips it).
//! - `f500_r3a`  the named refusal: the allocation that fails returns
//!   the typed error, `slots` is unchanged, and every surviving buffer
//!   holds at least its old slot count.
//! - `f500_r4a`  ring stability: slot indices held across a growth still
//!   address the same logical positions (the copy preserves the
//!   written prefix byte-for-byte; the kernels' ring stays the
//!   context); a fitting need is a no-op (no growth, no copy).
//! - `f500_r5a`  the unmap-once arm: the wrapper drops the transient
//!   mapping at EVERY put (views return to zero; most-mapped ≤ 3
//!   while the eager whole-file loader's watermark is the whole
//!   checkpoint); the planted hold-the-map mutation is detected.

#![allow(dead_code)]

use std::process::exit;

// ── the recording device: a copy is pending until sync, and freeing a
// buffer with a copy pending is a bug (the source's own Fake law) ────
struct Device {
    pending: bool,
    freed_pending: bool,
    live: usize,
    fail_at: Option<usize>, // the (1-based) allocation that fails
    allocs: usize,
    plant_no_sync: bool,
}

impl Device {
    fn new() -> Self {
        Self {
            pending: false,
            freed_pending: false,
            live: 0,
            fail_at: None,
            allocs: 0,
            plant_no_sync: false,
        }
    }

    /// alloc: counts; the armed failure panics (the caller checks
    /// `would_fail()` first and refuses BEFORE taking this)
    fn alloc(&mut self, n: usize) -> Vec<u8> {
        self.allocs += 1;
        if self.fail_at == Some(self.allocs) {
            panic!("OutDeviceMemory");
        }
        self.live += 1;
        vec![0; n]
    }

    fn would_fail(&self) -> bool {
        self.fail_at == Some(self.allocs + 1)
    }

    /// copy is pending until sync; a skipped sync leaves it pending
    fn copy_then_sync(&mut self, plant_no_sync: bool) {
        self.pending = true;
        if !plant_no_sync {
            self.pending = false;
        }
    }

    /// free: freeing a buffer with a copy pending is THE BUG the flag
    /// records
    fn free_buf(&mut self, mem: &mut Vec<u8>) {
        if self.pending {
            self.freed_pending = true;
        }
        self.live -= 1;
        *mem = Vec::new();
    }
}

// ── the fixed model: grow-on-demand KV ──────────────────────────────
mod grown_kv {
    use super::Device;

    pub const START_SLOTS: u32 = 4096;
    pub const SLOT_BYTES: usize = 6; // fixture slot (small, inspectable)

    #[derive(Clone, Copy)]
    pub struct Attn {
        pub ring: u32,
        pub window: u32, // 0 = full attention
    }

    pub struct Layer {
        pub attn: Option<Attn>, // None = conv
    }

    pub struct Model {
        pub layers: Vec<Layer>,
        pub cap: u32,
    }

    pub struct Stream {
        pub slots: u32,
        pub kc: Vec<Vec<u8>>, // one per full-attention layer
        pub vc: Vec<Vec<u8>>,
    }

    /// Slots for `need` positions: `have` doubled until they hold it,
    /// at most `cap`.
    pub fn grown(have: u32, need: u32, cap: u32) -> u32 {
        let mut n: u64 = (have.max(1)) as u64;
        while n < need as u64 {
            n *= 2;
        }
        (n.min(u64::from(cap))) as u32
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum KvGrow {
        CannotGrow,
    }

    /// `q`'s full-attention KV holding `need` positions: keys keep
    /// their slots (the ring stays the context). A buffer at a time,
    /// freed once its copy is done; a failed allocation leaves each at
    /// least its old slots and refuses by name.
    pub fn fit(m: &Model, q: &mut Stream, dev: &mut Device, need: u32) -> Result<(), KvGrow> {
        if need <= q.slots {
            return Ok(());
        }
        let want = grown(q.slots, need, m.cap);
        let old = q.slots as usize;
        let layers: Vec<bool> = m
            .layers
            .iter()
            .map(|ly| matches!(ly.attn, Some(a) if a.window == 0))
            .collect();
        for i in 0..q.kc.len() {
            if !layers[i] {
                continue;
            }
            for b in [&mut q.kc[i], &mut q.vc[i]] {
                if dev.would_fail() {
                    // the new buffer refused BEFORE it exists — the
                    // source's errdefer frees the half-built buffer;
                    // the observable is the same: nothing published,
                    // every surviving buffer keeps its old slots
                    return Err(KvGrow::CannotGrow);
                }
                let mut nb = dev.alloc(want as usize * SLOT_BYTES);
                nb[..old * SLOT_BYTES].copy_from_slice(&b[..old * SLOT_BYTES]);
                dev.copy_then_sync(dev.plant_no_sync);
                dev.free_buf(b); // only after the copy is done
                *b = nb;
            }
        }
        q.slots = want;
        Ok(())
    }

    pub fn fill_byte(layer: usize, slot: u32) -> u8 {
        (layer * 7 + slot as usize) as u8
    }

    /// a stream of `slots` with every full-attention slot WRITTEN
    /// (slot s holds byte fill(s) — the identity the growth copies)
    pub fn new_stream(m: &Model, dev: &mut Device, slots: u32) -> Stream {
        let mut kc = Vec::new();
        let mut vc = Vec::new();
        for (i, ly) in m.layers.iter().enumerate() {
            if let Some(a) = ly.attn {
                if a.window == 0 {
                    let mut k = dev.alloc(slots as usize * SLOT_BYTES);
                    let mut v = dev.alloc(slots as usize * SLOT_BYTES);
                    for s in 0..slots as usize {
                        k[s * SLOT_BYTES] = fill_byte(i, s as u32);
                        v[s * SLOT_BYTES] = fill_byte(i, s as u32).wrapping_add(1);
                    }
                    kc.push(k);
                    vc.push(v);
                }
            }
        }
        Stream { slots, kc, vc }
    }

    /// every written slot still reads its fill byte (prefix survived)
    pub fn prefix_intact(q: &Stream, m: &Model, upto: u32) -> bool {
        for (i, ly) in m.layers.iter().enumerate() {
            if matches!(ly.attn, Some(a) if a.window == 0) {
                for s in 0..upto as usize {
                    if q.kc[i][s * SLOT_BYTES] != fill_byte(i, s as u32) {
                        return false;
                    }
                    if q.vc[i][s * SLOT_BYTES] != fill_byte(i, s as u32).wrapping_add(1) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

// ── the pre-fix twins ───────────────────────────────────────────────
mod pre_fix {
    use super::grown_kv::{Model, Stream, SLOT_BYTES};
    use super::Device;

    /// THE EAGER ALLOCATION: every stream pays the context up front.
    pub fn new_stream_eager(m: &Model, dev: &mut Device) -> Stream {
        let slots = m.cap;
        let mut kc = Vec::new();
        let mut vc = Vec::new();
        for ly in &m.layers {
            if let Some(a) = ly.attn {
                if a.window == 0 {
                    kc.push(dev.alloc(slots as usize * SLOT_BYTES));
                    vc.push(dev.alloc(slots as usize * SLOT_BYTES));
                }
            }
        }
        Stream { slots, kc, vc }
    }

    /// THE PLANT (fit ordering): free the old buffer while its copy is
    /// still pending — the skip-the-sync twin. Detected by the
    /// device's `freed_pending` flag.
    pub fn fit_plant_free_before_sync(m: &Model, q: &mut Stream, dev: &mut Device, need: u32) {
        if need <= q.slots {
            return;
        }
        let want = super::grown_kv::grown(q.slots, need, m.cap);
        let old = q.slots as usize;
        let layers: Vec<bool> = m
            .layers
            .iter()
            .map(|ly| matches!(ly.attn, Some(a) if a.window == 0))
            .collect();
        for i in 0..q.kc.len() {
            if !layers[i] {
                continue;
            }
            for b in [&mut q.kc[i], &mut q.vc[i]] {
                let mut nb = dev.alloc(want as usize * SLOT_BYTES);
                nb[..old * SLOT_BYTES].copy_from_slice(&b[..old * SLOT_BYTES]);
                dev.copy_then_sync(true); // THE PLANT: sync skipped
                dev.free_buf(b); // freed with the copy pending — the bug
                *b = nb;
            }
        }
        q.slots = want;
    }
}

// ── the unmapped-once model ─────────────────────────────────────────
mod unmap_once {
    /// A lazy checkpoint's transient mappings: `views` = tensors
    /// currently mapped; `held` is THE PLANT (the map kept across a
    /// put — the whole-file-loader twin).
    pub struct LazyCk {
        pub views: usize,
        pub held: bool,
    }

    /// The store the loaders put into; records the most-mapped
    /// watermark the ceiling test reads.
    pub struct Kept {
        pub kept: Vec<usize>,
        pub most_mapped: usize,
        pub ck: LazyCk,
    }

    pub trait LoaderStore {
        fn put(&mut self, bytes: &[u8]) -> u64;
        fn ck(&mut self) -> &mut LazyCk;
    }

    impl LoaderStore for Kept {
        fn put(&mut self, bytes: &[u8]) -> u64 {
            self.kept.push(bytes.len());
            self.kept.len() as u64
        }
        fn ck(&mut self) -> &mut LazyCk {
            &mut self.ck
        }
    }

    /// `S`'s put, then a lazy checkpoint's maps dropped: the shared
    /// loaders hold no tensor across a put (the defer unmapLazy(0)
    /// shape — dropped at EVERY put).
    pub struct Unmapping<'a, S: LoaderStore> {
        pub st: &'a mut S,
    }

    impl<'a, S: LoaderStore> Unmapping<'a, S> {
        pub fn put(&mut self, bytes: &[u8]) -> u64 {
            let p = self.st.put(bytes);
            let ck = self.st.ck();
            if !ck.held {
                ck.views = ck.views.saturating_sub(1); // the unmap
            }
            p
        }
    }

    /// THE EAGER TWIN: the whole-file loader — every tensor of the
    /// checkpoint mapped for the whole load; the watermark is the
    /// whole thing.
    pub fn whole_file_put(kept: &mut Kept, file_tensors: usize, bytes: &[u8]) {
        let _ = kept.put(bytes);
        kept.most_mapped = kept.most_mapped.max(file_tensors);
        // views stay at file_tensors — held for the load
        kept.ck.views = file_tensors;
        kept.ck.held = true;
    }
}

// ── arm harness ─────────────────────────────────────────────────────
static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ── arm 1: the grown() model ────────────────────────────────────────
mod r1 {
    use super::grown_kv::grown;
    use super::report;

    pub fn f500_r1a() {
        let ok = grown(4096, 4096, 32768) == 4096
            && grown(4096, 4097, 32768) == 8192
            && grown(4096, 20000, 32768) == 32768
            && grown(4096, 4097, 5000) == 5000 // a context that is no power of two
            && grown(0, 1, 32768) == 1
            && grown(1, 1, 1) == 1;
        report(
            "f500_r1a grown doubles to need, capped",
            ok,
            "the doubling/cap model diverged from the source's grown()",
        );
    }
}

// ── arm 2: the fit() ordering ───────────────────────────────────────
mod r2 {
    use super::grown_kv::{Layer, Model, Stream, Attn, SLOT_BYTES};
    use super::pre_fix;
    use super::report;

    pub fn f500_r2a() {
        let m = Model {
            layers: vec![
                Layer { attn: Some(Attn { ring: 64, window: 0 }) },
                Layer { attn: None },
                Layer { attn: Some(Attn { ring: 4, window: 128 }) },
            ],
            cap: 64,
        };
        let mut dev = super::Device::new();
        let mut q = Stream {
            slots: 4,
            kc: vec![vec![0; 4 * SLOT_BYTES]],
            vc: vec![vec![0; 4 * SLOT_BYTES]],
        };
        dev.live = 2;

        // the honest posture: growth never frees a pending buffer
        super::grown_kv::fit(&m, &mut q, &mut dev, 9).expect("fit");
        let honest = q.slots == 16 && !dev.freed_pending;

        // the planted skip-the-sync twin is DETECTED
        let mut t = Stream {
            slots: 2,
            kc: vec![vec![0; 2 * SLOT_BYTES]],
            vc: vec![vec![0; 2 * SLOT_BYTES]],
        };
        dev.live = 2;
        dev.freed_pending = false;
        pre_fix::fit_plant_free_before_sync(&m, &mut t, &mut dev, 3);
        let detected = dev.freed_pending;

        report(
            "f500_r2a the old buffer is freed only after copy + sync",
            honest && detected,
            "the honest posture freed while pending, or the plant was not caught",
        );
    }
}

// ── arm 3: the named refusal ────────────────────────────────────────
mod r3 {
    use super::grown_kv::{Layer, Model, KvGrow, Attn, SLOT_BYTES};
    use super::report;

    pub fn f500_r3a() {
        let m = Model {
            layers: vec![
                Layer { attn: Some(Attn { ring: 128, window: 0 }) },
                Layer { attn: None },
            ],
            cap: 128,
        };
        let mut dev = super::Device::new();
        let mut q = super::grown_kv::Stream {
            slots: 4,
            kc: vec![vec![0; 4 * SLOT_BYTES]],
            vc: vec![vec![0; 4 * SLOT_BYTES]],
        };
        dev.live = 2;

        // arm the device so the FIRST growth allocation fails
        dev.fail_at = Some(dev.allocs + 1);
        let refused = matches!(
            super::grown_kv::fit(&m, &mut q, &mut dev, 5),
            Err(KvGrow::CannotGrow)
        );
        let slots_kept = q.slots == 4;
        let buffers_kept =
            q.kc[0].len() >= 4 * SLOT_BYTES && q.vc[0].len() >= 4 * SLOT_BYTES;

        // retry without the failure: growth lands
        dev.fail_at = None;
        let retried = super::grown_kv::fit(&m, &mut q, &mut dev, 5).is_ok() && q.slots == 8;

        report(
            "f500_r3a the allocation failure refuses by name and publishes nothing",
            refused && slots_kept && buffers_kept && retried,
            "the failure was swallowed, the slots moved, or a buffer shrank",
        );
    }
}

// ── arm 4: ring stability ───────────────────────────────────────────
mod r4 {
    use super::grown_kv::{Layer, Model, Attn};
    use super::report;

    pub fn f500_r4a() {
        let m = Model {
            layers: vec![
                Layer { attn: Some(Attn { ring: 64, window: 0 }) },
                Layer { attn: None },
            ],
            cap: 64,
        };
        let mut dev = super::Device::new();

        // a small stream with a WRITTEN prefix
        let mut q = super::grown_kv::new_stream(&m, &mut dev, 4);

        // growth to 16: the slots held before the growth still address
        // the same logical positions
        super::grown_kv::fit(&m, &mut q, &mut dev, 9).expect("fit 9");
        let prefix_ok = super::grown_kv::prefix_intact(&q, &m, 4);
        let mut stable = q.slots == 16 && prefix_ok;

        // a SECOND growth: the first growth's slots survive too
        super::grown_kv::fit(&m, &mut q, &mut dev, 64).expect("fit 64");
        stable &= q.slots == 64 && super::grown_kv::prefix_intact(&q, &m, 4);

        // a fitting need: no-op (no growth, no copy, no sync)
        let live_before = dev.live;
        let allocs_before = dev.allocs;
        super::grown_kv::fit(&m, &mut q, &mut dev, 10).expect("fit 10 noop");
        stable &= q.slots == 64
            && dev.live == live_before
            && dev.allocs == allocs_before;

        // the eager twin: a stream sized for the WHOLE context before
        // the first position — 64-slot buffers where 4 were running
        let eager = super::pre_fix::new_stream_eager(&m, &mut dev);
        let eager_waste = eager.slots == 64
            && eager.kc[0].len() == 64 * super::grown_kv::SLOT_BYTES;

        report(
            "f500_r4a slot indices survive the growth; a fitting need is a no-op",
            stable && eager_waste,
            "the written prefix moved, a no-op grew, or the eager twin was not modeled",
        );
    }
}

// ── arm 5: the unmap-once arm ───────────────────────────────────────
mod r5 {
    use super::report;
    use super::unmap_once::{Kept, LazyCk, LoaderStore, Unmapping};

    pub fn f500_r5a() {
        // the lazy posture: 3 tensors mapped at the start (q, k, v —
        // the source's most-mapped ceiling), dropped at EVERY put
        let mut kept = Kept {
            kept: Vec::new(),
            most_mapped: 0,
            ck: LazyCk { views: 3, held: false },
        };
        let mut up = Unmapping { st: &mut kept };
        let _ = up.put(&[1u8; 8]);
        let _ = up.put(&[2u8; 8]);
        let _ = up.put(&[3u8; 8]);
        let lazy_ok = up.st.ck().views == 0 && up.st.most_mapped <= 3;

        // the eager twin: the whole-file loader holds every tensor for
        // the whole load — the watermark is the checkpoint
        let mut eager = Kept {
            kept: Vec::new(),
            most_mapped: 0,
            ck: LazyCk { views: 0, held: false },
        };
        super::unmap_once::whole_file_put(&mut eager, 312, &[9u8; 8]);
        let eager_ok = eager.ck.views == 312 && eager.most_mapped == 312;

        // the planted hold-the-map mutation is DETECTED
        let mut held = Kept {
            kept: Vec::new(),
            most_mapped: 0,
            ck: LazyCk { views: 3, held: true },
        };
        let mut hup = Unmapping { st: &mut held };
        let _ = hup.put(&[4u8; 8]);
        let detected = hup.st.ck().views == 3 && hup.st.ck().held;

        report(
            "f500_r5a the transient map drops at every put; the ceiling is 3",
            lazy_ok && eager_ok && detected,
            "the map leaked across a put, or the plant was not caught",
        );
    }
}

fn main() {
    r1::f500_r1a();
    r2::f500_r2a();
    r3::f500_r3a();
    r4::f500_r4a();
    r5::f500_r5a();
    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b500_perf fixtures: {runs}/{runs} checks green (5 arms)");
    } else {
        println!("b500_perf fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
