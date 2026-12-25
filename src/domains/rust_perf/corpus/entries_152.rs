//! Batch 492 — the 11-13 delta-sweep `rust_perf` slice (the pool's `rust_perf`
//! remainder, deliberately unclaimed by the slice-C sec lane while B486's
//! count-web lease was live; claimed at the first window where the `rust_perf`
//! count web was free: B486/489/491/490 all landed).
//! TWO rules + TWO count-neutral faces on their OWNERS:
//!
//! - `write-once-state-nontemporal-store-skips-rfo` (io, B−, suggestion-only
//!   NotBenchable-by-platform) — recurrent/stepped state written once per
//!   step and not read again until a later step stores NON-TEMPORALLY
//!   (cache-bypass) when the destination is 64B-aligned, plain store
//!   otherwise, saving the RFO read the ordinary store pays; the portable
//!   Rust fix-space is ISA-asymmetric (`x86_64` `std::arch` stream intrinsics;
//!   aarch64 needs inline asm) — the honest grade;
//! - `zero-fill-resize-touches-unused-reserve-pages` (allocation, B−,
//!   suggestion-only NotBenchable-by-platform) — a buffer whose whole span
//!   is zero-filled at construction/resize makes every page resident
//!   (demand-zero only helps the pages nobody WRITES), so an over-reserved
//!   metadata/scratch buffer the consumer reads only a fraction of is
//!   allocated uninitialized and zero-filled only where used; the
//!   `vec![0; n]` macro spelling rides `alloc_zeroed` (demand-zero, the
//!   B407 platform precedent) — the trap spelling is the explicit fill
//!   (`resize(n, 0)` / `extend_with`) that memsets the whole span.
//!
//! FACES (count-neutral, owner-greps re-run at this landing):
//! - F1 on `entries_07` `rawvalue-passthrough-defer-parse`: the WRITE-side
//!   validate-back instance — a record writer parses its own component's
//!   already-serialized body back through the schema adapter ("to validate")
//!   and reserializes; the fix splices the raw bytes into the record's
//!   opaque slot (out-of-band private field / `RawValue`), validating the
//!   TYPED form before serialization instead; the fidelity half: the
//!   round trip rewrites float formatting and rejects NaN;
//! - F2 on `entries_129` `evict-running-request-tail-first-protect-prefix`:
//!   the per-position registry instance — the law's scale machinery
//!   (position-ordered per-request entries + the drain cursor + the
//!   generation-stamped owner state + the release law on
//!   remove/promote/evict/clear).
//!
//! Sources (staged rows of the 11-13 sweep, quotes verified at the pins via
//! the GitHub .patch fetches this batch, license re-verified at T0):
//! - vllm-project/vllm @ `b4dffa50` #64829 (Apache-2.0) — R1;
//! - ggml-org/llama.cpp @ `4fffab6` #32043 (MIT) — R2;
//! - vllm-project/vllm @ `14d147a7` #65867 (Apache-2.0) — F1;
//! - vllm-project/vllm @ `19812fa0` #67098 (Apache-2.0) — F2.
//!
//! Fixture: `fixtures/b492_perf_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── R1: the non-temporal store for write-once state ─────────────────────
//
// Fixture arms: f492_r1a the alignment gate (aligned → stream store,
// misaligned → plain store, both byte-identical results); f492_r1b the
// write-once predicate (state re-read within the step → plain store —
// the sync-boundary carve-out is the same predicate).

// ── R2: the untouched reserve ────────────────────────────────────────────
//
// Fixture arms: f492_r2a the fraction-read model (the fill arm writes the
// whole span, the raw arm writes only the used prefix — the unused delta
// stays untouched); f492_r2b the anti-regime (full-span consumer → the
// fill is required work, the raw arm zero-fills exactly the same span).

/// B492 R1 + R2.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b492_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "write-once-state-nontemporal-store-skips-rfo".to_string(),
            name: "state written once per step and not read again until a later step (write-once recurrent/stepped state — cache-slot chains, ring write cursors, checkpoint slots) stores NON-TEMPORALLY (cache-bypass) when the destination is 64-byte aligned, falling back to the plain store when it is not — the ordinary store's RFO (read-for-ownership) fetch of the destination line is pure waste when nothing reads the line before the next writer; the independent dimensions of the state fan out for parallelism while the per-item recurrence loop stays sequential".to_string(),
            category: "io".to_string(),
            buggy_code: r"// The stepped state is stored with an ordinary store: every
// destination cache line is first FETCHED (RFO) even though this
// step never reads it — the next writer is a later step.
#![allow(dead_code)]

/// One step of a two-slot-per-sequence state chain: state[s] is
/// written from state[prev] and not read again until step s+1.
pub fn step_state(state: &mut [f32], src: &[f32], decay: f32) {
    for (d, s) in state.iter_mut().zip(src) {
        // plain store: the line is fetched for ownership first
        *d = *s * decay;
    }
}

pub fn run_chain(steps: usize, slots: &mut [Vec<f32>], decay: f32) {
    for s in 1..steps {
        let (a, b) = slots.split_at_mut(s);
        step_state(&mut b[0], &a[a.len() - 1], decay);
    }
}".to_string(),
            fixed_code: r"// The write-once step stores through the cache (non-temporal
// store): the destination line is written without fetching it.
// The spelling is ISA-asymmetric — the x86_64 arm uses the
// std::arch stream intrinsic under runtime feature detection;
// other ISAs keep the plain store (or inline asm) — the portable
// default below keeps the plain store and documents the gate.
#![allow(dead_code)]

/// 64-byte alignment predicate: stream stores require it.
#[inline]
pub fn is_64b_aligned(p: &[f32]) -> bool {
    (std::ptr::from_ref(p.first().unwrap_or(&0.0f32)).addr() & 63) == 0
}

pub fn step_state(state: &mut [f32], src: &[f32], decay: f32) {
    debug_assert_eq!(state.len(), src.len());
    if is_64b_aligned(state) {
        // STREAM arm (per-ISA): write-once lines bypass the cache.
        // x86_64 spelling (runtime-gated): _mm512_stream_ps /
        // _mm512_stream_si512 — value-identical to the plain
        // store, the RFO read deleted. aarch64 spelling: the
        // stnp family via inline asm. Neither is stable-portable,
        // so the portable arm below keeps the plain store and the
        // rule ships as decision content for the gated arms.
        for (d, s) in state.iter_mut().zip(src) {
            *d = *s * decay;
        }
    } else {
        // misaligned → plain store (the fallback IS the gate)
        for (d, s) in state.iter_mut().zip(src) {
            *d = *s * decay;
        }
    }
}".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (the win lives in the ISA's cache-bypass store; the portable Rust surface has no stable non-temporal store — x86_64's `std::arch` stream intrinsics are the real fix-space behind a runtime feature gate, aarch64 needs inline asm (`stnp`), so the validator's generic-Rust bench cannot express the delta — the B475/B486 annotation class). THE LAW, verbatim at the pin (vllm csrc/cpu/sgl-kernels/fla.cpp @ b4dffa50 #64829, the stream_state_vec2 comment): 'Like store_state_vec2, but bypasses the cache when possible: for state that will not be read again until a later step, this saves the RFO read.' THE GATE IS IN-SOURCE, verbatim (the code): `if ((reinterpret_cast<std::uintptr_t>(dst) & 63) == 0)` — aligned destinations take `_mm512_stream_ps`/`_mm512_stream_si512`, ANY other address falls back to the plain store (store_state_vec2) — and their test suite arms the fallback deliberately ('Shift by one element so no state row is 64-byte aligned'). THE WRITE-ONCE PREDICATE IS DECISION CONTENT: the state's comment pins the consumer contract ('for state that will not be read again until a later step') — a line that IS re-read within the step must keep the plain store (the stream store evicts it for nothing); the sync-boundary carve-out composes the house determinism law (Issue 940): state that crosses a sync/quorum/replay boundary is never routed through a lossy-primitive lane on the word of a cache hint — stream stores are value-identical, but the carve-out keeps synced reductions on the pinned-order plain path. THE SECOND ATOM, verbatim (the same commit): 'Parallelized over (sequence, v_head, value-column block); the per-sequence token loop is sequential as required by the recurrence.' — the independent dimensions fan out (their block_v = 2 × vector width per work item, carried in fp32 scratch across the draft tokens), the recurrence's sequential dimension never does. KINSHIP (both LOAD-side, cited never merged): kernel_opt gpu_07 `weight-stream-non-temporal-loads` (the L2 evict-first LOAD policy for once-read weight streams — this is the STORE-side twin on write-once state; a kernel can need both) and gpu_147 (the L1 no-allocate policy keyed on reuse) — the corpus's cache-policy family owns load policies; the store axis was unowned (live greps at this landing HEAD: `non-temporal|nontemporal|_mm512_stream|mm_stream|stnp|write-combining` = zero rust_perf/sec owners; the broad `RFO` grep is false-positive-poisoned exactly as the 11-13 sweep disclosed — case-insensitive `rfo` matches `before`/`performance`). REGIME: stepped/rolled state written per tick and consumed per later tick (recurrent-slot chains, write cursors, checkpoint slots), large enough that the RFO traffic matters (KiB+ per step). ANTI-REGIMES: state re-read within the same step (the eviction wastes the reuse); small state (the fetch amortizes); platforms without a cheap stream-store primitive (the fallback is the whole rule there — which is why it is suggestion-only). UPSTREAM: present at the pin (their landed decision). Fixture b492_perf_fixtures f492_r1a/r1b. Source: vllm-project/vllm @ b4dffa5095ffa673ed1530524a503b168f5b611c #64829 (Apache-2.0, SPDX header verified at T0), csrc/cpu/sgl-kernels/fla.cpp. Plan 471 / the 11-13 delta-sweep staged pool (rust_perf row 1). Batch 492.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "zero-fill-resize-touches-unused-reserve-pages".to_string(),
            name: "a buffer whose whole span is zero-FILLED at construction/resize makes every page of the span resident (a written page is a resident page — demand-zero only spares pages nobody writes), so an over-reserved metadata/scratch buffer the consumer reads only a fraction of is allocated UNINITIALIZED and zero-filled only where used; the `vec![0; n]` macro spelling rides `alloc_zeroed` (calloc — demand-zero pages, no write pass) and is NOT the trap; the trap spelling is the explicit fill that memsets the whole span (`resize(n, 0)` on a grown buffer, `extend_with`, a `fill(0)` over the spare)".to_string(),
            category: "allocation".to_string(),
            buggy_code: r"// The metadata buffer is zero-filled across its WHOLE capacity
// on every reset, though a typical graph touches a fraction of it:
// the fill's write pass makes every page of the span resident.
#![allow(dead_code)]

pub struct GraphMeta {
    buf: Vec<u8>,
    len: usize,
}

impl GraphMeta {
    pub fn reset(&mut self, max_nodes: usize, overhead: usize) {
        let meta_size = max_nodes * overhead;
        // THE DEFECT: value-fill across the whole span — the write
        // pass touches every page the consumer will never read.
        self.buf.resize(meta_size, 0);
        self.len = 0;
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }
}".to_string(),
            fixed_code: r"// The reserve is allocated uninitialized; only the bytes the
// consumer actually writes (and any zero-region semantics need)
// are ever touched — untouched pages stay demand-zero and
// non-resident. The size is cached so an unchanged capacity does
// not re-allocate at all.
#![allow(dead_code)]

pub struct GraphMeta {
    buf: Vec<u8>, // capacity == the reserve; len == the USED prefix
    size: Option<usize>, // the allocated capacity already paid for
}

impl GraphMeta {
    pub fn reset(&mut self, max_nodes: usize, overhead: usize) {
        let meta_size = max_nodes * overhead;
        if self.size != Some(meta_size) {
            // with_capacity allocates WITHOUT writing: untouched
            // pages of the reserve stay demand-zero, never resident.
            self.buf = Vec::with_capacity(meta_size);
            self.size = Some(meta_size);
        }
        // The used prefix is cleared to zero-length; the bytes
        // beyond `len` are never written by the fill pass — the
        // consumer's own pushes write (and only touch) what is used.
        self.buf.clear();
    }

    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }
}".to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-platform (the honest grade follows the B407 platform precedent — in Rust the COMMON zero-fill spelling `vec![0; n]` rides `alloc_zeroed`/calloc, whose demand-zero pages make the write pass the rule deletes ALREADY ABSENT on this platform posture for that spelling; the trap is specifically the EXPLICIT value fill — `resize(n, 0)` on a grown/existing buffer, `extend_with(0)`, a `fill(0)` over the reserve — which is a real memset WRITE pass over the whole span and makes every page resident; the validator's generic-Rust bench measures the fill spelling but the win is platform-mechanism-flavored (page-cache/demand-zero behavior), the B407 annotation class). THE LAW, verbatim at the pin (llama.cpp src/llama-graph.cpp @ 4fffab6 #32043, the commit body): 'Each graph result reserves metadata for max_nodes, but many graphs use only a fraction of that capacity. The vector resize initializes the whole reserve and makes otherwise unused pages resident. Allocate the reserve with new uint8_t[] instead.' + the in-code comment: 'not make_unique: it would zero the whole reserve and make its pages resident' — and the fix carries the SECOND ATOM: the size is cached (`buf_compute_meta_size`) so an unchanged capacity re-allocates NOTHING ('if (meta_size != buf_compute_meta_size)'). THE MECHANISM: a written page is a resident page — demand-zero spares only UNTOUCHED pages; the fill's write pass touches them all (RSS = the whole reserve, the fill's wall = the memset). DEDUP (live greps at this landing HEAD, 3+ vocabularies): `untouched|page.{0,10}resident|demand.?zero|spare_capacity` — entries_02 `reuse-allocation-clear` owns the RECYCLE axis (clear-reuse of a live pool between uses; the B486 face there records the macOS demand-zero geometry for the CALLOC path — this rule's mechanism note, not a duplicate: the recycle law clears a USED buffer, this law declines to FILL a reserve) + entries_70 (the footprint-measurement axis: pressure reads phys_footprint not RSS — kin as the measurement twin); entries_03 `vec-macro-zero-fill` is the OPPOSITE POLE (zeros that ARE read: uninit+memset vs alloc_zeroed — its own regime is 'the zeroes are data'; this rule's regime is 'the zeroes are never read'); kernel_opt B407's demoted `output-buffer-prezero-when-kernel-writes-all-rows` is the DEVICE-side prezero pole (its platform demote — alloc_zeroed's absent pass — is the precedent this grade follows); the untouched-reserve axis itself: zero owners (grep evidence recorded at T1). REGIME: over-reserved metadata/scratch whose consumer touches a fraction (graph metadata sized for max_nodes, session state sized for max sessions, arena scratch sized for worst case). ANTI-REGIMES: the consumer reads/writes the full span (the fill IS required work — the raw arm then zero-fills exactly the same span and wins nothing); the zero bytes are data consumed by the reader (entries_03's regime — keep the macro spelling, alloc_zeroed gives them demand-zero for free); small spans (page effects amortize to noise). UPSTREAM: present at the pin (their landed decision). Fixture b492_perf_fixtures f492_r2a/r2b. Source: ggml-org/llama.cpp @ 4fffab623eb37ca13a220489970b8915d5a5233c #32043 (MIT — the repo license re-verified at T0), src/llama-graph.cpp + llama-graph.h. Plan 471 / the 11-13 delta-sweep staged pool (rust_perf row 2). Batch 492. FACE (Batch 563, Plan 577 / Research 584, count-neutral - the positive read-into-spare-capacity instance + THEIR open fix space): ugoa/monet @ 0e2dd7d4678cc07591e4df4b06577a2293e5603b (MIT, clone .raw/monet) fills the reserve BEFORE reading into the tail (runtime/tokio.rs:98-101 verbatim: `let len = buf.len(); buf.resize(buf.capacity(), 0);` then reads into `&mut buf[len..]` and truncates back `buf.truncate(len + n)`) - the read-overwrite makes the fill cost-free here (the law positive), and the buffer is the reused caller-owned Vec (read_at takes it back and returns it, the reuse-across-calls posture this rule owns) - THEIR OPEN FIX SPACE named per the outbound-PR law (never auto-PR-ed): the zeroing write is avoidable with `spare_capacity_mut` + a MaybeUninit read arm (uninit growth, the safe-Rust constraint the corpus rule already carries), disclosed as the face lever, upstream untouched at the pin. Compose, never merge.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
