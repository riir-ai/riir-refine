//! Batch 500 — the tensorfold `rust_perf` half (Plan 477). ONE rule:
//! ashhart/tensorfold `77d744d3` ('xpu: LFM3 KV grown on demand at the
//! default context, Qwen3-ASR checkpoint unmapped tensor by tensor',
//! Apache-2.0, ancestor of origin/main, drift +22 at the 2026-12-12 T0;
//! T0 clone `.raw/b500-tensorfold`, every quote byte-verified at the
//! pin). TWO ATOMS in one commit: demand-driven geometric KV growth +
//! the unmapped-once transient checkpoint mapping. `NotBenchable-by-
//! domain` (`bench_spec None`) — the deciding metrics are GPU-memory
//! residency + load-transient mapping count; no fixture prices
//! wall-clock; the arms are CPU-testable identity/state assertions —
//! the B182/186 corpus-only class, not a demotion. Fixture:
//! `fixtures/b500_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R2: KV grows on demand; a lazy checkpoint's maps die at first use ──
//
// Fixture arms: f500_r1a the grown() model (doubles from `have` to
// ≥ `need`, capped at `cap`, never exceeds it, start 4096, a
// non-power-of-two cap respected); f500_r2a the fit() ordering (the
// old buffer freed only AFTER copy + sync — a planted free-before-sync
// mutation caught by the recording device); f500_r3a the named refusal
// (allocation failure → the typed error, `slots` unchanged, every
// buffer ≥ its old slot count); f500_r4a ring stability (slot indices
// held across a growth still address the same logical positions — the
// copy preserves the written prefix); f500_r5a the unmap-once arm (a
// wrapper drops the transient mapping at every consume, a ceiling
// counter pins the most-mapped watermark, a planted hold-the-map
// mutation caught).

/// B500 R2.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b500_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "kv-growth-demand-doubling".to_string(),
            name: "a streaming KV cache sized for the WHOLE context up front (the eager full-context allocation — hundreds of MiB a stream before the first token) instead GROWS ON DEMAND by doubling toward the context cap from a small start, one buffer at a time, each old buffer freed only AFTER its copy + sync lands, with the consumer's slot/ring indices unchanged — the kernels' ring stays the context, every launch and bit identical to the eager allocation; and a lazily-opened checkpoint's device mappings are TRANSIENT consumed at first use — dropped at every put/tap so the shared loaders hold no tensor across a put, never held for the whole load".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// The eager posture: a stream's KV allocated at the WHOLE context
// on creation, and a lazily-opened checkpoint mapped WHOLE and held
// for the entire load — every tensor of every file stays resident
// while the loaders work through them one put at a time.
#![allow(dead_code)]

pub const CONTEXT_SLOTS: u32 = 32768;
pub const SLOT_BYTES: usize = 6 * 128 * 2; // one layer's kv slot

#[derive(Clone, Copy)]
pub struct Attn {
    pub ring: u32,    // the kernel's ring = the context
    pub window: u32,  // 0 = full attention
}

pub struct Layer {
    pub attn: Option<Attn>, // None = conv layer
}

pub struct Stream {
    pub slots: u32,
    pub kc: Vec<Buffer>, // one per full-attention layer
    pub vc: Vec<Buffer>,
}

pub struct Buffer {
    pub mem: Vec<u8>,
}

impl Buffer {
    pub fn alloc(n: usize) -> Self {
        Self { mem: vec![0; n] }
    }
}

/// THE DEFECT (the eager allocation): every stream pays the context —
/// 32768 slots x 2 buffers x layers, hundreds of MiB, whether the
/// stream ever runs past 16 positions.
pub fn new_stream_eager(layers: &[Layer]) -> Stream {
    let mut kc = Vec::new();
    let mut vc = Vec::new();
    for ly in layers {
        if let Some(a) = ly.attn {
            if a.window == 0 {
                kc.push(Buffer::alloc(CONTEXT_SLOTS as usize * SLOT_BYTES));
                vc.push(Buffer::alloc(CONTEXT_SLOTS as usize * SLOT_BYTES));
            }
        }
    }
    Stream { slots: CONTEXT_SLOTS, kc, vc }
}

/// THE DEFECT (the held mapping): the checkpoint file mapped WHOLE at
/// open, the map kept for the whole load — every tensor of every file
/// resident while the loaders put them one at a time.
pub struct MappedCheckpoint {
    pub bytes: Vec<u8>, // the whole file, mapped
}

pub struct Loader {
    pub ck: MappedCheckpoint,
    pub most_mapped: usize, // the watermark the ceiling test reads
}

impl Loader {
    pub fn open_whole(file: &[u8]) -> Self {
        // every tensor mapped at once, for the whole load
        Self { ck: MappedCheckpoint { bytes: file.to_vec() }, most_mapped: file.len() }
    }

    pub fn put(&mut self, bytes: &[u8]) -> u64 {
        // the whole-file map is still held here — the load's peak is
        // every tensor of the checkpoint, not the ones being placed
        self.most_mapped = self.most_mapped.max(self.ck.bytes.len());
        let p = bytes.as_ptr() as u64;
        p
    }
}
"#.to_string(),
            fixed_code: r#"// The grown-on-demand posture: a stream starts small and doubles
// toward the context cap as positions need it, one buffer at a time,
// the old buffer freed only after its copy + sync; allocation failure
// refuses by name and leaves every buffer at least its old slots. The
// observable contract is unchanged — keys keep their slots (the
// kernels' ring stays the context). And the lazy checkpoint's maps
// are TRANSIENT: dropped at every put, so the shared loaders hold no
// tensor across a put.
#![allow(dead_code)]

pub const START_SLOTS: u32 = 4096; // the context's when smaller

#[derive(Clone, Copy)]
pub struct Attn {
    pub ring: u32,
    pub window: u32,
}

pub struct Layer {
    pub attn: Option<Attn>,
}

pub struct Model {
    pub layers: Vec<Layer>,
    pub cap: u32, // the context
}

pub struct Stream {
    pub slots: u32,
    pub kc: Vec<Buffer>,
    pub vc: Vec<Buffer>,
}

/// A device buffer with a recording runtime: a copy is PENDING until
/// `sync`, and freeing a buffer with a copy pending is a bug.
pub struct Device {
    pub pending: bool,
    pub freed_pending: bool,
    pub live: usize,
    pub fail_at: Option<usize>, // the allocation that fails (1: the first)
    pub allocs: usize,
    pub plant_no_sync: bool,
}

pub struct Buffer {
    pub dev: *mut Device,
    pub mem: Vec<u8>,
}

impl Buffer {
    fn free(&mut self) {
        let dev = unsafe { &mut *self.dev };
        if dev.pending {
            dev.freed_pending = true;
        }
        dev.live -= 1;
    }
}

/// Slots for `need` positions: `have` doubled until they hold it, at
/// most `cap` (the caller refuses need > cap).
pub fn grown(have: u32, need: u32, cap: u32) -> u32 {
    let mut n: u64 = have.max(1) as u64;
    while n < need as u64 {
        n *= 2;
    }
    n.min(cap as u64) as u32
}

/// `q`'s full-attention KV holding `need` positions: keys keep their
/// slots (the kernels' ring stays the context). A buffer at a time,
/// freed once its copy is done; a failed allocation leaves each at
/// least its old slots and refuses by name.
pub fn fit(m: &Model, q: &mut Stream, need: u32, slot_bytes: usize) -> Result<(), KvGrow> {
    if need <= q.slots {
        return Ok(());
    }
    let want = grown(q.slots, need, m.cap);
    let dev = unsafe { &mut *q.kc[0].dev };
    for i in 0..q.kc.len() {
        if let Some(a) = m.layers[i].attn {
            if a.window != 0 {
                continue;
            }
        } else {
            continue;
        }
        for b in [&mut q.kc[i], &mut q.vc[i]] {
            let new_len = want as usize * slot_bytes;
            if dev.would_fail() {
                return Err(KvGrow::CannotGrow); // errdefer frees the new buffer
            }
            let mut nb = Buffer { dev: b.dev, mem: vec![0; new_len] };
            dev.live += 1;
            // copy the OLD written prefix, then sync — the old buffer
            // is freed only after the copy is DONE
            nb.mem[..q.slots as usize * slot_bytes]
                .copy_from_slice(&b.mem[..q.slots as usize * slot_bytes]);
            dev.pending = true;
            if dev.plant_no_sync {
                // the plant: sync skipped, the copy still pending
            } else {
                dev.pending = false;
            }
            b.free();
            b.mem = nb.mem;
        }
    }
    q.slots = want;
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub enum KvGrow {
    CannotGrow,
}

impl Device {
    fn would_fail(&self) -> bool {
        self.fail_at == Some(self.allocs + 1)
    }
}

pub fn new_stream(m: &Model, dev: &mut Device) -> Stream {
    let slots = START_SLOTS.min(m.cap);
    let mut kc = Vec::new();
    let mut vc = Vec::new();
    for ly in &m.layers {
        if let Some(a) = ly.attn {
            if a.window == 0 {
                dev.live += 2;
                kc.push(Buffer { dev, mem: vec![0; slots as usize * SLOT_BYTES_F] });
                vc.push(Buffer { dev, mem: vec![0; slots as usize * SLOT_BYTES_F] });
            }
        }
    }
    Stream { slots, kc, vc }
}

pub const SLOT_BYTES_F: usize = 6 * 128 * 2;

/// The unmapped-once half: `S`'s put, then a lazy checkpoint's maps
/// dropped — the shared loaders hold no tensor across a put.
pub struct Unmapping<'a, S> {
    pub st: &'a mut S,
    pub mapped: usize, // the ceiling counter reads this
}

pub struct LazyCheckpoint {
    pub views: usize, // tensors currently mapped
    pub held: bool,   // THE PLANT: the map kept across a put
}

impl<'a, S: LoaderStore> Unmapping<'a, S> {
    pub fn put(&mut self, bytes: &[u8]) -> u64 {
        let p = self.st.put(bytes);
        // defer u.ck.unmapLazy(0) — the map drops at EVERY put
        if !self.st.ck_mut().held {
            self.st.ck_mut().views = self.st.ck_mut().views.saturating_sub(1);
        }
        self.st.note_mapped(self.st.ck_mut().views);
        p
    }
}

pub trait LoaderStore {
    fn put(&mut self, bytes: &[u8]) -> u64;
    fn ck_mut(&mut self) -> &mut LazyCheckpoint;
    fn note_mapped(&mut self, n: usize);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are GPU-memory residency — the eager `> 380 MiB` vs grown `< 54 MiB` at 32768 — and the load-transient most-mapped count; no fixture prices wall-clock; all arms CPU-testable as identity/state assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ashhart/tensorfold @ 77d744d3 ('xpu: LFM3 KV grown on demand at the default context, Qwen3-ASR checkpoint unmapped tensor by tensor', Apache-2.0, ancestor of origin/main verified at the 2026-12-12 T0, drift +22; T0 clone .raw/b500-tensorfold, every quote byte-verified at the pin). THE LAW — TWO ATOMS, one commit. (a) DEMAND-DRIVEN GEOMETRIC GROWTH, verbatim at the pin: zig/src/families/lfm3/xpu_kv.zig:6-7 — '/// Full-attention KV slots a stream starts with (the context's when smaller): 48 MiB a stream, not 384 at 32768.' + `pub const start_slots: u32 = 4096;`; xpu_kv.zig:9-10 — '/// Slots for `need` positions: `have` doubled until they hold it, at most `cap` (forwardSegs refuses need > cap).' over `pub fn grown(have: u32, need: u32, cap: u32) u32`; xpu_kv.zig:29-45 — '/// `q`'s full-attention KV holding `need` positions: keys keep their slots (the kernels' ring stays the context).' over fit(): `if (need <= q.slots) return;` / `const want = grown(q.slots, need, m.cap);` / the loop comment 'a buffer at a time, freed once its copy is done; a failed allocation leaves each at least q.slots slots' / per buffer `var nb = m.r.alloc(want * slot_bytes) catch return error.KvCannotGrow;` + `errdefer nb.free();` + `try m.r.copy(nb, b.*, q.slots * slot_bytes);` + `try m.r.sync();` + `b.free();` + `b.* = nb;` / `q.slots = want;` — the old buffer is freed ONLY AFTER copy + sync, the named refusal is `error.KvCannotGrow`, and the OBSERVABLE CONTRACT is unchanged ('keys keep their slots (the kernels' ring stays the context)' — every launch and every bit stays byte-identical to the eager full-context allocation). GROWTH IS DRIVEN AT THE TWO INGESTION SITES: zig/src/families/lfm3/xpu_model.zig:61 — `slots: u32 = 0, // each full-attention layer's KV slots: xpu_kv.fit grows them as positions need`; xpu_model.zig:386-387 — snapRestore `try kv.fit(m, m.seq, sn.at, slot_bytes);`; xpu_model.zig:491 — forwardSegs `try kv.fit(m, g.q, g.q.pos + @as(u32, @intCast(g.ids.len)), slot_bytes);`. THE ENGINE TEST IS IN-SOURCE (provenance, never a bar): xpu_engine.zig:242 — `test \"lfm3 timing stream: KV slots for its 16 positions, not the context's (32768: 389 -> 5 MiB)\"` with :257-258 — `try std.testing.expect(kv.seqBytes(&m, 32768) - timing > 380 << 20);` + `try std.testing.expect(kv.seqBytes(&m, null) < 54 << 20); // a new stream: kv.start_slots full slots, grown later` — the eager delta > 380 MiB vs a new stream < 54 MiB at the 32768 context. (b) THE UNMAPPED-ONCE CHECKPOINT ATOM, verbatim at the pin: zig/src/families/qwen3_asr/xpu/store.zig:56-69 — '/// `S`'s put and taps, then a lazy checkpoint's maps dropped: the shared loaders hold no tensor across a put.' over `pub fn Unmapping(comptime S: type) type` whose put AND taps each carry `defer u.ck.unmapLazy(0);` — a lazily-opened checkpoint's device mapping is a TRANSIENT consumed at first use, dropped at EVERY put/tap, never held for the load; the wiring (zig/src/families/qwen3_asr/xpu/model.zig:38 doc 'The checkpoint at `dir` on the device (every tensor used, unmapped once put), scratch for `o`'s clips, passes.' + model.zig:47-50 — `var ck = try core.Checkpoint.openModelLazy(gpa, io, dir);` + `var up: store.Unmapping(store.Store) = .{ .st = &m.st, .ck = &ck };`); the ceiling test pins the watermark (store.zig:176-177): '// q, k and v (tower.joined's parts) are the most mapped at once; whole maps would be every tensor' + `try std.testing.expectEqual(@as(usize, 3), lazy.most_mapped);` — three tensors, not the checkpoint. THE COMMIT BODY, verbatim: 'LFM3: a stream's full-attention KV starts at 4096 slots and doubles up to the context as positions need it (xpu_kv.zig); the context, its refusals and the kernels' ring are unchanged, so every launch and bit stays. Qwen3-ASR opens its checkpoint lazily and unmaps each tensor once it is on the device.' KINSHIP (compose-cites, never merge; re-grepped at landing HEAD across grow|doubl|geometric / demand|lazy / unmap|transient / slots|ring): entries_14 `graph-pool-handle-fresh-per-generation` (TensorFold B200) is the RECREATE-mandatory pole of the identity axis — captured-graph worlds where baked addresses make growth a recreation (a stale pool handle refuses recapture); THIS is the grow-in-place pole — mutable buffers whose consumer holds SLOT indices, so growth copies the prefix and every index survives; cite BOTH directions (the discriminator: does the consumer key positions by absolute address — then recreate like entries_14 — or by slot — then grow in place). kernel_opt entries_gpu_63 `lazy-admission-reservation-atomic-register` (B195, mlxfast) is the admission-side sibling — lazy ROWS reserve their estimate at admit against a byte budget; THIS grows the BUFFER after admission on demand (admission unchanged, capacity follows need); adjacent, compose. entries_58 `reserve-then-commit-capacity-accounting` (sccache B324) is the reserve-side cousin — reserves priced BEFORE commit; HERE the growth is demand-driven AFTER need materializes (the reserve-then-commit shape refuses the eager full-context allocation the same way this refuses oversized up-front sizing); compose both directions. entries_06 `bounded-batch-buffer-pool` (agave B147) recycles FIXED-shape buffers across cycles (resize_with to the batch width only); THIS CHANGES capacity (doubling growth, new buffers, old freed) — never recycles, never pools; distinct axis. The corpus's other doubling hits are different axes, verified and named: entries_111's cache-pays-measured 'a refused one waits a doubling backoff' (retry scheduling, not capacity); kernel_opt B123 batch-pool-readahead + entries_05's readahead families (readahead WINDOW shaping/deletion behind parallel pools, not KV growth); entries_03/entries_41's double-lookup rules (hashset contains+insert, the O(1) fold — not growth). The unmap axis: zero prior owner of unmap-once/transient-mapping across rust_perf + kernel_opt (entries_06/entries_14's unmap hits are mmap-admission and CUDA-pool-lifetime axes, not consumed-at-first-use transients) — THIS owns it. REGIME: streaming/growing KV caches (per-stream, per-session), ring buffers whose consumer holds slot indices (position = slot mod ring), transient device mappings consumed at first use (lazy checkpoint loads, lazy descriptor opens, one-shot weight promotions). ANTI-REGIMES: captured/baked-address worlds where growth MUST recreate (the entries_14 pole — drop the generation, take a fresh handle); a consumer that indexes the buffer by absolute address rather than slot (growth would move it — the reason fit() copies + syncs before freeing); eager-allocation worlds where the context is always fully resident anyway (no transient to save — the growth is pure overhead); single-shot inference with no stream lifecycle (a 4096-slot start is a worse eager constant). UPSTREAM: present at the pin (their landed decision; the KV growth and the Unmapping wrapper ship together). Fixture b500_perf_fixtures f500_r1a/r2a/r3a/r4a/r5a. Source: ashhart/tensorfold @ 77d744d3 (Apache-2.0 — the repo LICENSE verified at T0), zig/src/families/lfm3/xpu_kv.zig + xpu_model.zig + xpu_engine.zig + zig/src/families/qwen3_asr/xpu/store.zig + model.zig. RIDER (Batch 554 / Research 557 — vllm-project/vllm @ `bb79da0` \"[CPU][Sampler] Size the top-k/top-p row-pass workspace by the splits in use (#73551)\", Apache-2.0; T0 reader sheet `/tmp/b554-sheet-vllm.md` at pin `20c2094c5`): the DEMAND axis applied to a STICKY WORKSPACE — \"splits in use\" is the sampler's own OpenMP row-split factor `sh.splits = clamp((threads+rows-1)/rows, 1, kMaxSplits=32)` (topk_topp_exact.cpp:1391, :63), NOT cu_seqlens/chunked-prefill. The defect: the workspace is sticky grow-only (`grow` is monotone resize, `workspace()` per-process) and the segment trio was sized `rows * kMaxSplits` (+ ×kSegment) — once any call ran at 32 splits (few rows, many threads), the buffers stayed at the platform-max footprint forever, even for single-split workloads; the new bound sizes by the RUNTIME dimension with the growth gate `sh.splits > 1 && any_sum` (verbatim :1421-1422: \"Only rows that need the row's mass take a split row pass. The workspace never shrinks, so size it by the splits in use, not kMaxSplits.\"). THE JOINT-MOVE CLAUSE (the reusable half beyond this rule's KV-growth axis): the index stride re-derived IN THE SAME COMMIT at all three consumer sites (row_pass :1286, resume_row :1302, :1313: `row * kMaxSplits + split` → `row * sh.splits + split`) — the stride formula and the buffer bound move in lockstep (the join hazard the fleet's len_derived class watches); split_max/split_sum/split_finite keep the kMaxSplits stride (only the segment trio was over-provisioned). No tests added; the win is peak-workspace footprint on sticky workspaces. Face of this rule: the demand signal is the runtime-derived dimension, never the platform max constant. Plan 477. Batch 500 + Batch 554 rider.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
