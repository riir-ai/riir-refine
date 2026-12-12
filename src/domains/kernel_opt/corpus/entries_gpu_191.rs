//! Batch 498 — the in-graph moe-cache slice, rule half (Plan 475).
//! ONE rule from the 12-12 delta-sweep staged pool (`.distill/
//! 001_mining_queue_snapshot.md`, staged zed-1ad792bb@amo):
//! ggml-org/llama.cpp `ade310008` (#33963, tag b13146, merged
//! 2026-12-10), MIT. T0 clone `.raw/b498-llamacpp` 2026-12-12,
//! verified MERGED into master (P113: the source's OWN landed
//! decision — decision content, never an outbound-PR surface), the
//! commit body + the full diff read (12 files, +1729/−13), every
//! quote byte-verified at the pin; clone removed at the landing
//! commit.
//!
//! Faces (count-neutral, their OWNER's file — this file never carries
//! a face): the uzu W8/Hadamard FP32-epilogue cluster (F1
//! corrections-not-narrowed `730cb0f2` #1418 + F2 round-once
//! unification `f12a03d1` #1425, both verified merged into the
//! 0.7.14 tag) folded on `entries_gpu_51`'s rht-epilogue host in the
//! same batch (commit `5952f740`).
//!
//! NOTHING INVENTED: every quote read at the pinned clone this
//! session. ORIGINAL Rust CPU-twin fixtures only (the transcription
//! law): the decision shape re-authored std-only, never a GPU timing
//! claim — NotBenchable-by-platform (the win metric is eliminated
//! host round trips per layer under graph-capture serving; the corpus
//! validator prices ns/iter + allocs, it cannot price a graph-
//! structure + async-stream integration; the Batch-485/493/496
//! validator-axis disclosure posture; the plan pre-registered no GOAT
//! cells — re-asserted at T1 on the taxonomy read).
//!
//! Fixture: `fixtures/b498_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry; six arms — the admission
//! gate, the ownership handoff, the victim ballot, the two-pass
//! zero-rows contract, the join/capture ordering, the parity tables —
//! plus the planted host-lane/in-graph-lane control).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── H: MoE dispatch — the expert cache's lookup+fill moves INTO
        // the graph: state as device tensors the ops update in place,
        // fills from pinned host memory on side streams, per-node
        // event joins, capture never ends over an open op, two-pass
        // consumption off the assign planes; the host lane stays the
        // byte-compatible fallback and the states converge at the
        // ownership boundaries ──
        // Source: ggml-org/llama.cpp @ ade310008 (#33963, tag b13146),
        // src/llama-moe-cache.{h,cpp} + ggml/src/ggml-cuda/
        // internal-ops.{cu,cuh} + ggml-cuda.cu.
        KernelRule {
            rule_id: "in-graph-moe-cache-lookup-and-fill".to_string(),
            gpu_concept: "MECHANISM (the in-graph expert-cache lookup+fill law; category H — MoE dispatch): a device-resident expert cache whose LOOKUP ran on the host (the slot map a host weight the scheduler copies with a copy callback — a split boundary at every layer's lookup — and every miss uploaded host-to-device with a round trip PER LAYER) moves its whole state INTO DEVICE TENSORS the graph's own ops update in place, so small batches look up AND fill the cache within the graph: 'batches of up to 8 tokens look up the cache and copy the missing experts on the device, within the graph, without a round trip to the host per layer. This is used without a CPU share and not with mmap'd experts, also when they are pinned in place; `LLAMA_MOE_CACHE_IN_GRAPH=0` turns it off.' (ggml-org/llama.cpp #33963 docs/moe-cache.md @ ade310008, MIT, merged — P113: the source's OWN landed decision, decision content, never a PR.) THREE CUSTOM OPS OVER ONE IN-PLACE STATE — 'the experts of a group of layers share its slots, with one LRU list per frequency class; its state is in tensors that the ops update in place' (internal-ops.cu; the kernels 'read host memory at its host address and use warps of 32 lanes'): map I32 [n_expert, n_layer], lru I32 (key/prev/next/class per slot, head/tail per class, the slots in use, then the LOG of the last assign: hits, misses, tokens, then (expert, slot) of each), crf F32 + last_use I64, clock I64 (per-layer tokens + the global hit/miss counters), decay F32 (host-built parity tables). (1) ggml_internal_cache_assign — 'give a cache slot to each selected expert of a layer', result I32 [n_ids, 4]: the slot, the expert to copy to it (-1 cached), the slot if cached, the slot if copied; 'a miss takes an empty slot, else the least recently used slot of each class with the max age/2^class' — one block, the list updates serial, a warp ballot with lane c scanning class c, empty-slot-first ('the max score, the lower class on ties'), the layer's own SELECTED entries skipped by the walk while an unselected entry of ANOTHER layer is an evictable candidate (the group shares one cache per class — the layer check exists so an other-layer entry is never skipped even when its expert is also selected here); misses sorted 'in expert order, so that consecutive experts often get consecutive slots'; the lists prefetched before the serial updates ('the kernels between two layers evict the lists from the caches, load them in parallel before the serial updates'). (2) ggml_internal_cache_book — 'the part of ggml_internal_cache_assign that its result does not need, in place on lru: the CRF and the promotion of the hits, then the misses again so that the lists end as if the hits were promoted first, the clock, the counters' — DEFERRED to its own side stream so the slots result never depends on it; the contract: 'must run before the next assign on the same state'. (3) ggml_internal_cache_fill — 'copy rows from host memory to rows of a tensor': the device reads the experts AT THEIR HOST ADDRESS (admission: 'the fill op reads the host experts at their host address (none if the model has no data), so they must be in host memory of the device' — ggml_backend_dev_host_buffer_type, then per tensor cudaPointerGetAttributes attr.type == cudaMemoryTypeHost && attr.devicePointer == host; 'the device must be able to read the host memory at its host address, a graph that is only measured has none'), vectorized int4 with several loads in flight, and 'the result is fills, in place: a node that reads the copied rows takes their rows from the result, so that it follows the copy'. SIDE-STREAM OVERLAP + CAPTURE SAFETY: 'the copies run on side streams next to the nodes after them, until a node takes the result of one of them: the cached rows are read while the missing ones are copied, and the copies of a layer run next to each other' — three round-robin fill streams + one book stream ('side streams of the copies, the one after them is for the book ops'), per-node EVENT joins (a reader of an open fill's result through views, a writer overlapping an open fill's rows, or a node touching an open book's state tensors joins first; 'a copy to the rows of an open copy runs after it'), never a device sync; the graph-chunk capture gate reads the async state — 'a concurrent region must join before its capture can end' is now `... && !ggml_cuda_internal_async_open(*cuda_ctx)` — a capture never ends over an open fill/book, and a fused group may only join at its first node (the fusion skip asserts the fused nodes read no open fill). TWO-PASS CONSUMPTION: 'two passes: the cached experts are computed while the missing ones are copied, then the copied ones' — pass 1 reads the assign's cached plane, pass 2 the copied plane, the two expert builds summed ('the cached experts first, so that they are computed while the missing ones are copied, each pass gives zero for the other experts'); THE ZERO-ROWS PRECONDITION: 'the rows of the experts that a pass skips must be zero: a bias would make them count for the input scale of the down projection, and a LoRA adds its delta for all the selected experts' — so two_pass = no biases && no LoRAs, else the single-plane path reads the plain slot plane and the copy joins inline. THE ARMING IS NARROW AND IN ONE PLACE: 'small ubatches look up and fill the cache within the graph (see build_lookup), but not with a CPU share (the CPU needs the misses) or Hadamard-folded experts, and the trace needs the selected experts on the host // LLAMA_MOE_CACHE_IN_GRAPH=0 keeps the lookup of the host for all ubatches'; per-graph lookup_in_graph: 1..=8 tokens ('by the size of the ubatch, which all the layers of a graph share'), no eval callback ('not with an eval callback: it can stop the graph between the lookup and the copies'), and min(n_tokens*n_used, n_expert) <= n_slots; supports_in_graph probes the BACKEND once at load (assign+book supported, every expert tensor in the device's host buffer type, every fill supported) — capability at load, never a per-graph guess. HOST-DEVICE STATE OWNERSHIP: 'a graph looks up all the layers of the group on one side: the host (lru and the slot maps) or the device // the state is copied to the other side before a graph that looks up there (see input)' — a graph input uploads while host_newer / downloads while dev_newer at set_input; the host copy-callback lane REFUSES while dev_newer: 'a graph that looks up this group on the device: the host does not know the cache'; the hit/miss stats drain from the device counters at download; the destructor downloads first ('the MoE cache reads its counters from the devices' before the buffers free). NUMERIC PARITY ACROSS THE BOUNDARY, AS DATA: the host's decay became std::fma — 'fma rounds the same on the host and on the device, a separate multiply and add may or may not be contracted' — and the device reads host-built TABLES once ('decay() for d < n_decay, then the least CRF of each class: the device reads them, its exp2 and log2 round differently'; the class boundaries found by a bit-level binary search over positive-float order), never re-derives them on the device. DECISION CONTENT: the enforcement site is the graph build (which side owns this graph's lookup) + the load-time capability probe; every refusal falls back to the host lane byte-compatibly (the copy-callback path unchanged), and the two states converge at the handoff boundaries. REGIME: device-backed caches of expensive host-resident entries (expert weights) under graph-capture serving with small decode batches and a backend that reads pinned host memory. ANTI-REGIME: large batches (the host lane amortizes — 'large batches only read the cache, so the experts used in generation stay in it'); mmap'd/unmapped experts (the fill cannot read their pages); a CPU share armed (the host needs the miss list); bias or LoRA on the two-pass arm (the zero-rows precondition fails — single-plane still applies). KINSHIP (greps over src/domains/kernel_opt/corpus/ at landing HEAD, 3+ vocabularies, every hit read): compute-experts-before-router-lookup-fixup (entries_gpu_152, B337) is the OPTIMISTIC pole of the readiness-trust axis — one submission against a device-side slot snapshot, the host discards lies and rebuilds missing rows; readiness-partitioned-expert-resident-missing-submit (entries_gpu_155, B357) is the KNOWN-PENDING pole — the scheduler owns the reads, gates per-slot off data-carried sentinels, boundary-splits the passes; THIS is the THIRD pole — DEVICE-AUTONOMOUS: the residency resolution itself (assign) runs in-graph on device-owned state, so 'the host does not know the cache' at all; the two-pass consumption COMPOSES with B357's (both split resident-then-missing, but the split's authority differs: scheduler-known sentinels vs the assign op's own output planes); expert-miss-computes-on-cpu-overlap-gpu-cache (entries_gpu_160, B379) places a miss's COMPUTE on the CPU-pool-vs-copy-lane free-first choice — host/driver-tier placement of miss work, compose (this moves the miss's COPY in-graph); expert-cache-write-path-regime-gated (entries_gpu_79, B79) gates the same cache's WRITE path by batch regime — compose (the ubatch gate here is the same shape at the lookup tier); slru-probation-protected-promote-on-second-touch (rust_perf entries_35, B255) owns the host eviction POLICY of this same cache (superseded upstream by the frequency-classed LRU this rule reads) — policy vs integration tier; speculative-expert-prefetch-prev-step-routing (entries_gpu_156) warms L2 fire-and-forget from the previous step's routing — compose; captured-graph-bakes-buffer-addresses (entries_gpu_07) + shape-bucketed-graph-cache-lru (entries_gpu_57) own the capture machinery the async_open gate protects (a new capture-boundary gate their carriers must carry); cuda-graph-scalar-via-device-pointer (entries_gpu_01) owns capture-safe scalars via device pointers — adjacent (state-in-tensors generalizes the same discipline to a whole cache); mapped-host-kv-capacity-tier-zero-copy (entries_gpu_183) owns device-reads-host-memory for a drafter's KV — adjacent axis, different object. NotBenchable-by-platform (the win metric is eliminated host round trips per layer under graph-capture serving — a graph-structure + async-stream integration on a CUDA device backend; the corpus validator prices ns/iter + allocs on CPU models, no moe-cache host, no capture; the admission gates, the ownership protocol, the victim ballot, the two-pass zero-rows contract, the join/capture ordering and the parity tables ARE the CPU-testable fixtures — the Batch-485/493/496 validator-axis disclosure posture; the plan pre-registered NO GOAT cells, re-asserted at T1 on this taxonomy read: no latency axis a CPU fixture prices honestly). Fixture b498 F1-F6: the admission gate (ubatch bound, host-readable experts, the CPU-share/trace/Hadamard exclusions, the exact-literal env demote), the ownership handoff (upload-before-device-graph / download-before-host-graph / the copy-callback refusal while dev_newer / the destructor download), the victim ballot (empty-first, per-class max age/2^class, lower class on ties, same-layer selected entries skipped by the walk — unselected entries of other layers evictable, the group shares one cache per class), the two-pass zero-rows contract (pass1+pass2 equals the single-plane result when skipped rows are zero; a bias leaks — the precondition refuses the two-pass arm), the join/capture ordering (a reader joins an open fill; an overlapping destination serializes; the capture chunk cannot end while ops are open), the parity tables (fma decay == table decay below n_decay; the class-boundary search finds the least CRF per class; boundary-counting == floor-log2 classification) + the planted control (a served batch's final slot map and hit/miss counters byte-equal across the host lane and the in-graph lane on the same state history). Source: ggml-org/llama.cpp @ ade310008647ae40fd48287d0eab6563c061fc31 (#33963, tag b13146, merged 2026-12-10), MIT — docs/moe-cache.md; src/llama-moe-cache.{h,cpp} (build_assign/build_book/build_fill/supports_in_graph/upload/download/input/lookup_in_graph/build_lookup + the two-pass planes + moe_cache_lru::device_tables); src/llama-graph.cpp (the biases lookup flag); src/llama-context.cpp (the destructor reset); ggml/src/ggml-cuda/internal-ops.{cu,cuh} (cache_assign/cache_book/cache_fill kernels + ggml_cuda_internal_async); ggml/src/ggml-cuda/ggml-cuda.cu (the capture gate + per-node joins + the fused-group assert); tests/test-moe-cache-ops.cpp (the host reference of the ops). Quotes verbatim at the pin. Batch 498 / Plan 475.".to_string(),
            ref_shape: r"// ref_shape: the expert cache lookup runs on the HOST, once per
// layer: the slot map is a host weight the scheduler copies with a
// copy callback (a graph split at every layer's lookup), the host
// plans hits and misses on its own copy of the state, and every miss
// uploads host->device before the layer's experts run — a
// synchronous round trip PER LAYER even at batch 1, and one split
// per layer, however small the batch.
#![allow(dead_code)]

pub struct HostCache {
    pub n_slots: usize,
    pub slot_map: Vec<i32>, // host: slot of each expert, -1 = uncached
    pub crf: Vec<f32>,      // host recency counters
    pub uploads: usize,
}

impl HostCache {
    // every layer calls this; each upload blocks the whole graph.
    pub fn plan_layer(&mut self, ids: &[usize], upload: &mut dyn FnMut(usize)) -> Vec<i32> {
        let mut slots = vec![-1i32; ids.len()];
        for (i, &e) in ids.iter().enumerate() {
            if self.slot_map[e] >= 0 {
                slots[i] = self.slot_map[e];
                self.crf[e] += 1.0; // the host recomputes recency itself
            } else {
                let s = self.victim(); // the host picks the victim
                self.slot_map[e] = s;
                slots[i] = s;
                upload(e); // BLOCKING: host -> device, per layer per miss
                self.uploads += 1;
            }
        }
        slots
    }

    fn victim(&mut self) -> i32 {
        // one plain host-side recency scan; the slot map copy forces
        // the graph to split — the device cannot capture across it.
        (0..self.n_slots).next().unwrap_or(0) as i32
    }
}

pub struct LayerLookupSplit {
    pub graph_splits_per_layer: usize,       // 1: the slot-map copy callback
    pub host_round_trips_per_miss: usize,    // 1: every miss, every layer
}
".to_string(),
            opt_pattern: r"// opt_pattern: the whole cache state lives in device tensors the
// graph's own ops update IN PLACE; for ubatches of up to 8 tokens the
// graph itself looks up (assign), fills the missing experts from
// their host address (fill, on side streams), and books the counters
// later (book, on its own stream) — no host round trip per layer, no
// split at the lookup; readers join the fills by event and the graph
// capture never ends while an op is still open.
#![allow(dead_code)]

pub const N_CLASS: usize = 8;
pub const MAX_IN_GRAPH: usize = 8;

pub struct DevState {
    pub map: Vec<i32>,        // [n_expert] slot per expert, -1 uncached
    pub key_of: Vec<i32>,     // [n_slots] layer*expert per slot, -1 empty
    pub head: [i32; N_CLASS], // per-class LRU heads
    pub crf: Vec<f32>,
    pub last_use: Vec<i64>,
    pub clock: i64,
    pub decay: Vec<f32>,      // host-built tables: exp2 parity AS DATA
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Assign {
    pub slot: i32,
    pub copy_expert: i32, // -1: already cached
    pub slot_cached: i32, // the slot if cached, else -1
    pub slot_copied: i32, // the slot if copied, else -1
}

// ONE serial pass on the device: dedupe the selected experts, give
// each miss an empty slot or the per-class LRU victim with max
// age/2^class (lower class on ties; the walk skips same-layer SELECTED
// entries — unselected entries of other layers are evictable), log
// hits and misses for the deferred book.
pub fn assign(st: &mut DevState, il: usize, ids: &[usize], n_slots: usize) -> Vec<Assign> {
    let _ = (st, il, ids, n_slots);
    Vec::new() // modeled in fixtures/b498_fixtures.rs
}

// the consumer: two passes off the assign planes — the cached experts
// now (while the fills run), the copied experts after they join; each
// pass gives zero for the other experts, legal ONLY while the skipped
// rows are zero (no bias, no LoRA), else one pass reads the plain
// slot plane and the copy joins inline.
pub fn experts_two_pass(pass1: &[f32], pass2: &[f32]) -> Vec<f32> {
    pass1.iter().zip(pass2).map(|(a, b)| a + b).collect()
}

// fills copy the missing experts' rows from their HOST address on
// side streams; a reader joins by event before reading; the capture
// chunk cannot end while any fill/book is open (the async_open gate).
pub struct AsyncOps {
    pub open_fills: usize,
    pub book_open: bool,
}

impl AsyncOps {
    pub fn capture_may_end(&self) -> bool {
        self.open_fills == 0 && !self.book_open
    }
}
".to_string(),
        },
    ]
}
