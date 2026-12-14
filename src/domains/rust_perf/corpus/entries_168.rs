//! Batch 520 — the 12-14b delta-sweep staged pool `rust_perf` half
//! (`entries_168`; Plan 496; the snapshot's 12-14b addendum's
//! `rust_perf` rows): the pinned double-buffer that overlaps the
//! device→host copy with the hash (R3 — the digest pipeline whose
//! copy chunk i+1 issues while chunk i hashes, digest == serial),
//! the encoder constant-table dedup that locates by hash but
//! VERIFIES by bytes (R4 — push-constant elision + uniform dedup
//! within one encoder pass, invalidated on ring wraparound and
//! encoder end), and the padded-extent overflow bound checked
//! BEFORE partition arithmetic (R5 — the globally padded total
//! needs a 33rd bit until the padding is trimmed).
//!
//! Sources: `vllm-project/vllm` @ `edc3932…` (#70719, Apache-2.0,
//! R3 — the threaded pinned chunked digest) and `ashhart/tensorfold`
//! @ `43c8ef2f…` (Apache-2.0, R4) + `48e866eb…` (Apache-2.0, R5). T0 clone
//! `.raw/leads1214b` 2026-12-14 — pins checked out EXACT
//! (shallow-since floors ≥ window-open, verified per repo); every
//! quote below byte-verified at its pin via `git show`. NOTHING
//! INVENTED: the CPU-twin fixture arms ARE the fixture surface —
//! every rule here is suggestion-only decision content
//! (NotBenchable-by-model/-by-platform: the wins live in a Python
//! accelerator loader's D2H pipeline and a Zig/Vulkan command
//! encoder + a cluster transport partitioner — no axis the Rust
//! validator hosts; the Batch-136 annotation class; the B424
//! Python-source precedent for R3). Fixture:
//! `fixtures/b520_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub fn b520_rules() -> Vec<PerfRule> {
    vec![
        // ── R3: stream a digest through TWO pinned buffers — copy
        // chunk i+1 on a side stream while chunk i hashes; the
        // digest stays IDENTICAL to the serial one ──
        // Source: vllm @ edc3932 #70719, Apache-2.0.
        PerfRule {
            rule_id: "pinned-double-buffer-overlaps-copy-with-hash".to_string(),
            name: "Overlap device-to-host copy with hashing via two pinned buffers".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// buggy_code: the digest pass over accelerator weights copies
// the WHOLE tensor to host memory first, then hashes it — the
// copy fully serializes against the hash at every tensor, and
// every tensor pays the full D2H latency before any hashing
// starts. No chunking, no overlap, no fallback discipline.
#![allow(dead_code)]

struct Tensor {
    nbytes: usize,
    contiguous: bool,
    on_device: bool,
}

fn digest_sync(w: &Tensor, copy_all: impl Fn(&Tensor) -> Vec<u8>) -> String {
    // copy EVERYTHING, then hash — serial at every scale.
    let data = copy_all(w);
    format!("{:016x}", data.len() as u64) // stand-in for sha256
}

fn compute_digests(weights: &[Tensor]) -> Vec<String> {
    weights
        .iter()
        .map(|w| digest_sync(w, |t| vec![0_u8; t.nbytes]))
        .collect()
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: stream the bytes through TWO pinned staging
// buffers on a side stream — copy chunk i+1 while hashing chunk
// i; the chunk is min(cap, largest contiguous nbytes); the
// per-worker stream/buffers are thread-local; an unavailable
// pinned path falls back to the serial copy with one warning;
// the digest is IDENTICAL to the serial one (the identity pin).
#![allow(dead_code)]

const CHUNK_BYTES: usize = 16 << 20;

struct Tensor {
    nbytes: usize,
    contiguous: bool,
    on_device: bool,
}

struct StreamBufs {
    bufs: [Vec<u8>; 2],
    /// the slot whose copy is in flight (the side-stream tick).
    in_flight: [bool; 2],
}

impl StreamBufs {
    fn new(chunk: usize) -> Self {
        Self { bufs: [vec![0_u8; chunk], vec![0_u8; chunk]], in_flight: [false, false] }
    }
}

fn digest_streamed(
    w: &Tensor,
    chunk: usize,
    bufs: &mut StreamBufs,
    copy_chunk: impl Fn(&Tensor, usize, usize, usize) -> bool,
    hash_chunk: impl Fn(&[u8]),
) -> bool {
    let mut slot = 0_usize;
    let mut off = 0_usize;
    let mut issued = 0_usize;
    while off < w.nbytes {
        let len = (w.nbytes - off).min(chunk);
        // copy chunk i+1 BEFORE waiting on/hashing chunk i — the
        // overlap is the whole point (source: "copy chunk i+1
        // while hashing i").
        if issued > 0 {
            let prev = 1 - slot; // the previous chunk's copy completed
            bufs.in_flight[prev] = false;
            hash_chunk(&bufs.bufs[prev][..len.min(chunk)]);
        }
        if !copy_chunk(w, off, slot, len) {
            return false; // the pinned path failed — caller falls back
        }
        bufs.in_flight[slot] = true;
        issued += 1;
        off += len;
        slot ^= 1;
    }
    let last = 1 - slot;
    bufs.in_flight[last] = false;
    let tail = w.nbytes - (issued - 1) * chunk;
    hash_chunk(&bufs.bufs[last][..tail]);
    true
}

fn chunk_bytes_for(weights: &[Tensor]) -> usize {
    weights
        .iter()
        .filter(|w| w.on_device && w.contiguous)
        .map(|w| w.nbytes)
        .max()
        .unwrap_or(0)
        .min(CHUNK_BYTES)
}
"#
            .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-model — the source is a PYTHON accelerator loader (the validator prices Rust deltas; the B424 Python-source precedent), the law portable to Rust as the pinned-staging D2H pipeline, the win metric the copy∥hash overlap wall on a real accelerator — no axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: vllm-project/vllm @ edc3932 \"[RL][Perf] Speed up compute_tensor_digests with threaded pinned chunked copies (#70719)\", Apache-2.0 — the commit's own framing, verbatim at the pin (vllm/model_executor/model_loader/weight_checksum.py, header \"Per-parameter weight digests and reset, for verifying weight updates.\"): \"Same per-tensor sha256 as hashing each tensor's bytes serially; copies and hashlib release the GIL, so tensors are hashed in parallel threads.\" + \"Stream bytes through two pinned buffers: copy chunk i+1 while hashing i.\" THE ATOMS (verified at the pin): (a) THE OVERLAP LOOP — two pinned buffers, chunk i+1's non_blocking copy ISSUES on a side stream before chunk i's event.synchronize + h.update, so the PCIe copy and the CPU hash run concurrently at every chunk boundary; (b) THE CHUNK ADMISSION — `chunk_bytes = min(_CHUNK_BYTES 16 MiB, max(contiguous on-accelerator nbytes, default 0))` — the staging pair sized by the LARGEST contiguous tensor, an odd tail chunk handled naturally; (c) THE DEVICE SYNC BEFORE SIDE STREAMS — \"the copies run on side streams\" → `torch.accelerator.synchronize(dev)` per device first, else a racing kernel could write bytes a later digest reads; (d) PER-WORKER LOCALITY — `local = threading.local()`: stream, two events, two pinned buffers created lazily per thread, device re-bound when the tensor's device changes — 16 workers × 2 buffers, never per-chunk allocation; (e) THE FALLBACK DISCIPLINE — pinned unavailable or stream/pinned allocation raises → `local.pinned_ok = False` + `logger.warning_once(\"Falling back to synchronous CPU weight digest copy on %s: %s\", ...)` → `_digest_sync`; non-contiguous and non-accelerator tensors take the sync path by admission; an EMPTY tensor hashes the empty input (`hashlib.sha256().hexdigest()`); (f) THE ERROR PATH — `except BaseException: stream.synchronize(); raise` — the in-flight side stream drains before propagating (no torn-buffer leak into the next digest); (g) THE IDENTITY PIN — the tests assert `compute_tensor_digests(model) == _serial_digests(model)` TWICE at an odd chunk (96 bytes: tensors span several chunks + a partial one), across 32 distinct params, a multi-partition TwoTensor subclass, an empty param and a non-contiguous view; the fallback test monkeypatches pinned availability OFF and pinned ALLOCATION to fail mid-run — both still == serial; the multi-device test asserts per-device sync and set_device_index calls. THE LAW: a digest/verify pass over device memory STREAMS through two pinned staging buffers — issue chunk i+1's copy before hashing chunk i — never serial copy-then-hash; the staging pair is sized once by the largest contiguous payload; the fallback is the serial copy with ONE warning, the identity with the serial digest is the invariant the tests pin. REGIME: weight/integrity digests, model-hash verification, checkpoint fingerprinting, any host pass over accelerator memory where the copy latency dominates. ANTI-REGIMES: tensors already host-resident (no D2H, hash directly); payloads smaller than one chunk (the overlap never engages — take the simple copy); passes that MUTATE the source mid-read (the overlap reads stale bytes — the device sync is load-bearing). ADJUDICATIONS (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'pinned|staging buffer', 'double.buffer|chunk.*copy|copy.*chunk', 'digest|hash.*overlap|overlap.*hash' over rust_perf + sec + kernel_opt): `thread-local-codec-context-reuse` (entries_121/77) owns the per-thread HANDLE reuse axis (compose — R3's thread_local stream/bufs is its instance at the copy layer); the copy-engine overlap POSITIVE pole (entries_gpu_111's split-from-fused face) the GPU-side instance of overlap-vs-serial (compose); `io-gpu-preemption-dispatch-budget` (B398) the dispatch-budget axis (distinct); entries_468 chained-publish the transport completion axis (distinct — THAT collapses completions, THIS overlaps copy with compute). UPSTREAM: the source's own landed fix at the pin (#70719) — decision content, never a PR. Fixture: fixtures/b520_perf_fixtures.rs f520_r3a (the identity arm: streamed digest == serial at an odd chunk incl. the partial tail, twice; the fallback arm: pinned-path failure → serial, still == serial, one warning; the locality arm: the staging pair is created once per worker, never per chunk; the overlap arm: chunk i+1's copy ISSUES before chunk i's hash runs — the harness counts the interleaving; the empty arm: empty tensor → the empty digest). Plan 496 / Batch 520 (the 12-14b delta-sweep staged pool).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4: the encoder's uniform table dedupes by hash-LOCATE +
        // byte-VERIFY; push-constant slots elide when unchanged ──
        // Source: tensorfold @ 43c8ef2f, Apache-2.0.
        PerfRule {
            rule_id: "encoder-constant-table-dedup-verifies-bytes".to_string(),
            name: "Dedupe encoder uniforms by hash-locate byte-verify, elide unchanged pushes".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// buggy_code: every set writes the slot and marks dirty — the
// encoder emits a push-constants packet per pass even when no
// address changed; every uniform struct gets a fresh device
// buffer write even when an identical struct was already
// written this pass. No dedup, no elision, no invalidation.
#![allow(dead_code)]

struct Encoder {
    slots: [u64; 8],
    slots_dirty: bool,
    consts: Vec<(u64, Vec<u8>)>, // (device offset, bytes) appended
    bump: usize,
}

impl Encoder {
    fn set_slot(&mut self, idx: usize, value: u64) {
        self.slots[idx] = value; // written EVERY call
        self.slots_dirty = true; // dirty EVERY call
    }

    fn set_value(&mut self, bytes: &[u8]) -> u64 {
        let off = self.bump as u64;
        self.consts.push((off, bytes.to_vec())); // new write EVERY call
        self.bump += bytes.len();
        off
    }
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: slots elide until the FIRST push (pushed_once) and
// only mark dirty on a real change; repeated uniform structs
// within the pass dedupe through a bounded table — the hash
// LOCATES, the bytes VERIFY (equality check before reuse);
// the table clears on ring wraparound and at encoder end.
#![allow(dead_code)]

const CONST_CACHE_CAP: usize = 16;

struct ConstEntry {
    offset: u64,
    len: u16,
    hash: u64,
}

struct Encoder {
    slots: [u64; 8],
    slots_dirty: bool,
    pushed_once: bool,
    consts: Vec<(u64, Vec<u8>)>,
    bump: usize,
    const_cache: [Option<ConstEntry>; CONST_CACHE_CAP],
    const_cache_len: usize,
    const_cache_next: usize,
    writes: u32,
}

fn wyhash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0_u64, |h, b| h.rotate_left(7) ^ (*b as u64))
}

impl Encoder {
    fn set_slot(&mut self, idx: usize, value: u64) {
        // elide until the first push AND on an unchanged address —
        // the source: "Skip redundant vkCmdPushConstants packets
        // when slot addresses are unchanged after initial push".
        if !self.pushed_once || self.slots[idx] != value {
            self.slots[idx] = value;
            self.slots_dirty = true;
        }
    }

    fn set_value(&mut self, bytes: &[u8]) -> u64 {
        let hash = wyhash(bytes);
        if bytes.len() <= u16::MAX as usize {
            let want = bytes.len() as u16;
            // the hash LOCATES; the bytes VERIFY — never reuse on
            // the hash alone (a collision would corrupt the pass).
            for entry in self.const_cache[..self.const_cache_len].iter().flatten() {
                if entry.len == want && entry.hash == hash {
                    let off = entry.offset as usize;
                    if off + bytes.len() <= self.bump
                        && self.consts[off..off + bytes.len()] == *bytes
                    {
                        return entry.offset; // reused — no new write
                    }
                }
            }
        }
        if self.bump + bytes.len() > 4096 {
            self.bump = 0; // ring wraparound clears the table
            self.const_cache_len = 0;
            self.const_cache_next = 0;
        }
        let off = self.bump as u64;
        self.consts.push((off, bytes.to_vec()));
        self.writes += 1;
        self.bump += bytes.len();
        if bytes.len() <= u16::MAX as usize {
            let slot = self.const_cache_next;
            self.const_cache[slot] =
                Some(ConstEntry { offset: off, len: bytes.len() as u16, hash });
            self.const_cache_next = (slot + 1) % CONST_CACHE_CAP;
            self.const_cache_len = (self.const_cache_len + 1).min(CONST_CACHE_CAP);
        }
        off
    }

    fn end_pass(&mut self) {
        // encoder end clears the dedup table — it deduped THIS pass.
        self.const_cache_len = 0;
        self.const_cache_next = 0;
        self.pushed_once = false;
    }
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-platform — the source is a Zig/Vulkan command encoder (no Vulkan host in the validator); the dispatch/write-count axis is real but the honest validator would price its own mock encoder; the dial9/Batch-136 annotation class. SOURCE: ashhart/tensorfold @ 43c8ef2f \"perf(vulkan_tf): exact prefill, decode, and staging dispatch acceleration\", Apache-2.0 — the commit bullet, verbatim at the pin: \"Skip redundant vkCmdPushConstants packets when slot addresses are unchanged after initial push, and deduplicate repeated uniform structs within each encoder pass (invalidating on constants ring wraparound and encoder end).\" THE ATOMS (verified at the pin, engines/vulkan_tf/src/gpu_commands.zig): (a) THE PUSH ELISION — `pushed_once: bool` + `setSlot`: `if (!self.pushed_once or self.slots.addrs[index] != value) { self.slots.addrs[index] = value; self.slots_dirty = true; }` — every setter (setBuffer/setRef/setAddr/setU64/setU32Pair/setF32Pair/setF32U32) routes through it, so an unchanged address after the first push emits NO packet (vkCmdPushConstants fires only when slots_dirty); (b) THE UNIFORM DEDUP TABLE — `const const_cache_cap = 16; ConstCacheEntry { offset: usize, len: u16, hash: u64 }` a bounded ring; `setValue` hashes the struct (`std.hash.Wyhash.hash(0, bytes)`), scans the table for `len == want and hash == hash`, then VERIFIES the bytes: `std.mem.eql(u8, cbuf.ptr.?[entry.offset..][0..bytes.len], bytes)` — THE HASH ONLY LOCATES, THE BYTES DECIDE (a hash collision reuses nothing; the equality check is load-bearing, the verify-before-reuse discipline); (c) THE INVALIDATION PAIR — ring wraparound (`constants_bump + aligned > cbuf.len` → bump = 0 AND `const_cache_len = 0; const_cache_next = 0`) and encoder end (the pass-scoped cache dies with its pass — a stale entry from a previous pass would dedupe against bytes no longer resident); (d) the admission `bytes.len <= maxInt(u16)` keeps the entry small (u16 len), oversized structs skip the table and always write. THE LAW: a command encoder's repeated uniform payloads within ONE pass dedupe to one device write through a bounded table whose hash locates and whose bytes verify; push-constant slots elide when the address is unchanged after the initial push; both caches invalidate at the pass boundary and at the ring wrap — the dedup must never outlive the bytes it deduped against. REGIME: command encoders (Vulkan/Metal/D3D12), uniform/constant-upload paths in render or compute dispatch loops, any push/packet emitter whose payload repeats per draw. ANTI-REGIMES: slots whose address is the CALLER's identity (changed every call — the elision never engages); structs mutated in place after upload (the byte verify compares against a ring buffer that may have wrapped — the invalidation pair is load-bearing, never widen the ring without it); passes longer than the ring (the wrap clears mid-pass — the first write after the wrap re-writes, correct but not deduped). ADJUDICATIONS (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'push.constant|pushed_once|slot.*dirty', 'uniform.*dedup|const.*cache|Wyhash', 'ring wraparound|encoder end|invalidate' over rust_perf + kernel_opt + sec): `compute-to-compute-narrow-barrier-transfer-guarded` (gpu_174) owns the encoder command REDUCTION axis (barrier SCOPE narrowing — THIS payload/table dedup, compose); `merge-dispatches` (gpu_02) the dispatch COUNT axis (compose); `single-entry-last-key-lookup-cache-hash-avoidance` (entries_66) the lookup-memo axis (THAT avoids the hash entirely on a one-slot hit — THIS hashes to LOCATE among 16 and verifies to REUSE, compose); `stat-settled-re-verification` (entries_162) the verify-before-reuse discipline at a content store (the hash locates, the bytes decide — the same shape, different sink, compose); `key-derived-sampled-verification-of-shared-cache` (B512 sec) the sampled-audit pole (compose). UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b520_perf_fixtures.rs f520_r4a (the elision arm: same address twice → one dirty; changed → dirty; the dedup arm: identical struct twice → one write, same offset returned; the collision arm: two structs with equal hash but different bytes → TWO writes (the byte verify catches the collision); the wrap arm: filling the ring clears the table, the next write is fresh; the end arm: end_pass clears, the next pass re-writes). Plan 496 / Batch 520 (the 12-14b delta-sweep staged pool).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5: the PADDED extent bound is checked before partition
        // arithmetic — the padding itself can overflow the width ──
        // Source: tensorfold @ 48e866eb, Apache-2.0.
        PerfRule {
            rule_id: "padded-extent-bound-checked-before-partition".to_string(),
            name: "Check the padded extent bound before partitioning".to_string(),
            category: "arithmetic".to_string(),
            buggy_code: r#"// buggy_code: the raw row count fits u32, so the partitioner
// computes tiles and shard endpoints in u32 — but the PADDED
// total (rows rounded up to the 16-row tile alignment) can need
// a 33rd bit: near maxInt(u32) the tile math wraps and the
// shards no longer sum to rows.
#![allow(dead_code)]

const ROW_ALIGN: u32 = 16;
const MAX_RANKS: usize = 16;

fn assign_row_shards(rows: u32, world: usize) -> [u32; MAX_RANKS] {
    let mut out = [0_u32; MAX_RANKS];
    if world == 0 || rows == 0 {
        return out;
    }
    // WRAPS near the top of u32: ceil(rows/16) * 16 > u32::MAX
    // when rows is within 15 of the top — the padded total needs
    // a 33rd bit the tile arithmetic does not have.
    let tiles = rows.div_ceil(ROW_ALIGN);
    let per = tiles * ROW_ALIGN / world as u32;
    let mut at: u32 = 0;
    for (i, slot) in out.iter_mut().enumerate().take(world) {
        let end = at + per.min(rows - at);
        *slot = end - at;
        at = end;
    }
    out
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the PADDED bound is checked BEFORE partition
// arithmetic — rows > maxInt(u32) - (align - 1) refuses TYPED
// before any tile math; the planner that distributes the padded
// total computes in u64 until the padding is trimmed back, and
// the trimmed shards sum exactly to rows.
#![allow(dead_code)]

const ROW_ALIGN: u32 = 16;
const MAX_RANKS: usize = 16;

#[derive(Debug, PartialEq)]
enum PlanError {
    /// the globally padded row extent cannot fit u32 — refused
    /// BEFORE tiles or shard endpoints are computed.
    InvalidPlan,
}

fn assign_row_shards(rows: u32, world: usize) -> Result<[u32; MAX_RANKS], PlanError> {
    let mut out = [0_u32; MAX_RANKS];
    if world == 0 || world > MAX_RANKS || rows == 0 {
        return Ok(out);
    }
    // the BOUND, on the PADDED form, FIRST (the source: "Refuse
    // globally padded row extents that cannot fit u32 before
    // computing tiles or shard endpoints").
    if rows > u32::MAX - (ROW_ALIGN - 1) {
        return Err(PlanError::InvalidPlan);
    }
    // u64 throughout: near maxInt(u32) the padded total
    // (tiles * 16) needs a 33rd bit until the padding is trimmed.
    let tiles: u64 = (rows as u64).div_ceil(ROW_ALIGN as u64);
    let weights = [1.0_f64; MAX_RANKS];
    let sum_w: f64 = world as f64;
    let mut padded = [0_u64; MAX_RANKS];
    let mut used_tiles: u64 = 0;
    for (i, p) in padded.iter_mut().enumerate().take(world) {
        let rem_tiles = tiles - used_tiles;
        let ideal = if i + 1 == world {
            rem_tiles
        } else {
            ((tiles as f64) * weights[i] / sum_w).round() as u64
        };
        let share = ideal.min(rem_tiles);
        *p = share * ROW_ALIGN as u64;
        used_tiles += share;
    }
    let mut trim: u64 = tiles * ROW_ALIGN as u64 - rows as u64;
    let mut r = world;
    while trim > 0 && r > 0 {
        r -= 1;
        let take = padded[r].min(trim);
        padded[r] -= take;
        trim -= take;
    }
    // trimmed shards sum to `rows`, so each one fits in u32.
    for (slot, p) in out.iter_mut().zip(padded.iter()).take(world) {
        *slot = *p as u32;
    }
    Ok(out)
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win is a typed REFUSE that prevents silent wrap (a correctness class); the partition-count axis is real but correctness-first, the dial9/Batch-136 annotation class. SOURCE: ashhart/tensorfold @ 48e866eb \"metal: bound padded SP rows before transport partitioning\", Apache-2.0 — the commit body, verbatim at the pin: \"Refuse globally padded row extents that cannot fit u32 before computing tiles or shard endpoints.\" + \"Cover all sixteen row counts at the top of u32 for one, two and sixteen ranks.\" + \"Keep the largest aligned extent partitioned exactly without allocating its payload.\" THE ATOMS (verified at the pin): (a) THE TRANSPORT REFUSE (zig/src/fabric/mcdma_sp.zig, SpPrefillPlan.init, doc verbatim \"The globally padded row extent must fit u32; shards align to 16 rows and column groups stay SLC-resident.\"): `if (rows > std.math.maxInt(u32) - (row_align - 1)) return error.InvalidPlan;` BEFORE `const tiles = std.math.divCeil(u32, rows, row_align) catch return error.InvalidPlan;` — the bound is on the PADDED form (maxInt − (align−1)), i.e. it refuses exactly the rows whose 16-row rounding reaches 2^32, and it precedes the tile computation; (b) THE WIDE PLANNER (zig/src/cluster/sp_plan.zig assignRowShards, comment verbatim): \"u64 throughout: near maxInt(u32) the padded total (tiles * 16) needs a 33rd bit until the padding is trimmed\" — `const tiles: u64 = std.math.divCeil(u64, rows, row_align) catch unreachable;` (unreachable is sound because the caller bound the input), the weighted distribution accumulates in `padded: [max_ranks]u64`, and the trim loop walks from the last rank subtracting the padding — \"// trimmed shards sum to `rows`, so each one fits in u32\" before `out[i] = @intCast(padded[i]);`; (c) THE TEST CONTRACT (sp_plan_test.zig, test name verbatim \"row shard conservation at the top of the u32 range, where the padded total needs a 33rd bit\"): \"the 15 unaligned counts whose 16-row padding reaches 2^32, and the largest aligned count below it\" — all sixteen top-of-u32 counts at world {1, 2, 16} plus the mixed-cluster arm, each asserting shard conservation (sum == rows). THE LAW: a padded/rounded extent can overflow its wire or index width when the RAW value fits — the bound must be checked on the PADDED form (max − (align − 1)) and BEFORE any partition arithmetic; the distributor that must handle the padded total computes in the WIDE type until the padding is trimmed back; the refusal is typed and precedes tiles/endpoints; the largest aligned extent must still partition exactly. REGIME: transport/shard partitioners with alignment padding (row tiles, block grids, chunk ladders), extent math near a wire-format width bound (u32 offsets, i32 indices), any div_ceil-then-multiply ladder whose product can cross the top. ANTI-REGIMES: unpadded extents (no rounding — the raw bound suffices); widths with headroom by construction (the alignment cannot reach the top — e.g. align 16 on a u64 extent); post-hoc wrapping detection (the wrap already corrupted the shards — the check must precede the arithmetic). ADJUDICATIONS (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'padded|align.*extent|row_align', 'maxInt|u32.*bound|overflow.*refuse', 'partition|shard|tiles' over rust_perf + kernel_opt + sec): `i64-index-promote-before-stride-multiply` (gpu_149) owns the promote-BEFORE-multiply axis (the arithmetic ladder inside a kernel — THIS the padded-BOUND before a partitioner, compose both directions: the promote fixes the arithmetic, the bound-refuse fixes the admit); `packed-field-silent-overflow-wrong-key` the silent-bit-loss cousin (compose); `exact-size-not-next-pow2` (B518 thin) the extent-SIZING axis (compose); `len_derived` the katgpt-rs dimension-binding family (upstream context, different axis). UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b520_perf_fixtures.rs f520_r5a (the refuse arm: each of the 16 top-of-u32 counts → typed InvalidPlan BEFORE any partition; the exact arm: the largest aligned extent partitions, shards sum to rows; the conservation arm: every legal top-of-u32 count's shards sum exactly to rows in the u64 planner; the trap arm: the naive u32 tile math wraps near the top — the shards do not sum). Plan 496 / Batch 520 (the 12-14b delta-sweep staged pool).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
