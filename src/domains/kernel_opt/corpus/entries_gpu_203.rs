//! Batch 524 — the 12-14c delta-sweep staged pool HEAD slice, `kernel_opt`
//! half (`entries_gpu_203`; Plan 500; the `.distill/001_mining_queue_snapshot.md`
//! staged-leads addendum (12-14c) is the controlling record). Sources: T0
//! clones `/tmp/b524-llamacpp` (ggml-org/llama.cpp, MIT) + `/tmp/b524-tf`
//! (ashhart/tensorfold, Apache-2.0 — the i286 relicense lineage), 2026-12-14;
//! every quote byte-verified at the pinned shas (all ancestors of the
//! pins-after tips). GOAT axis EMPTY by domain (CUDA MMVQ + Metal 4
//! residency shapes are outside the validators; `kernel_verify` is a STUB)
//! — per-rule `NotBenchable` annotations, the Batch-136 taxonomy posture.
//! Dedup re-verified at claim HEAD (3+ vocabularies per rule, zero owners
//! on both laws' axes; the hits adjudicated adjacent: `gpu_190`'s
//! elided-intermediate admission, `gpu_06`'s dequant scatter, `gpu_02`'s
//! consumer-shaped outputs, `gpu_28`'s pack-once). SL-1's env-gate posture
//! CORRECTED at T0: `GGML_CUDA_CONVERT_SCRATCH` is DEFAULT-ON demote-only
//! (the staged row's "promote-only" was wrong — the landed gate reads
//! `env == nullptr || atoi(env) != 0`).
//!
//! Rules: `producer-writes-consumer-layout-convert-scratch` (the A− lead,
//! llamacpp 8d406b0) and `constant-pages-never-rewrite-live-bytes`
//! (tensorfold e0a59e36e). Fixture: `fixtures/b524_fixtures.rs`.

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── SL-1 — the producer-side consumer-layout convert scratch: a
        // fused producer writes its output ALSO in the consumer's quantized
        // layout (zero per-consumer quantize), the scratch lifetime is ONE
        // graph_compute call, and every consumer refuses rows not written
        // THIS call ── Source: ggml-org/llama.cpp @ 8d406b0 (#34122), MIT.
        KernelRule {
            rule_id: "producer-writes-consumer-layout-convert-scratch".to_string(),
            gpu_concept: r#"MECHANISM (the producer-side consumer-layout convert scratch; category C — Fusion, the producer/consumer-layout arm): when a quantized-consumer kernel (MMVQ) reads a fused producer's output (RMS_NORM→MUL), every consumer pass re-quantizes the same rows — the producer instead writes its output ONCE, in the consumer's layout, into a scratch reserved for exactly that consumer class, and the whole quantize work disappears from the consumer side. THE SPECIMEN (ggml-org/llama.cpp @ 8d406b0, #34122 "CUDA: write the q8_1 rows of RMS_NORM*w for the matmuls that read it", MIT): graph_optimize reserves the scratch with add_scratch, verbatim (ggml/src/ggml-cuda/common.cuh:1474-1477): "A producer node can also write its output converted to another type, for the matmuls that read it (now: q8_1 rows of a fused RMS_NORM -> MUL for MMVQ). graph_optimize reserves the scratch with add_scratch. producer->extra points to the scratch, scratch->extra points back to the producer." — the back-pointers make the pair navigable from both ends, and the accessor asserts the shape ("extra of a MUL must be its convert scratch"). THE LIFETIME CONTRACT IS THE LAW'S LOAD-BEARING HALF: the producer stamps what it wrote ("the producer sets the op_params of the scratch when it writes converted rows"), and the stamp is CLEARED at the end of the graph_compute call that wrote them, verbatim (common.cuh:1519): "at the end of graph_compute: the rows are not valid outside the call that wrote them" — the clear is real (memset of the op_params + the written-list drop, called at ggml-cuda.cu:3628). THE CONSUMER REFUSES BY THE STAMP, never by faith: the lookup gate (fusion.cu:3356) reads back NROWS and TYPE and returns nullptr unless the rows were written THIS call for ALL of src1 — a stale scratch from a previous call, a partial write, or a type mismatch all refuse to the consumer's own quantize path (mmvq.cu:1684: "the producer of src1 may have written the q8_1 rows already" — the miss falls through to the normal quantize_row_q8_1_cuda). THE WRITE SIDE IS THE FUSED KERNEL'S EPILOGUE, not a second pass: the fused RMS_NORM→MUL kernel quantizes each block as it produces it (norm.cu:251-297 — amax over the cast values, warp_reduce_max<8>, q = roundf(v/d), one char4 per lane, ds = (d, d*sum) on the block leader), zeroed padding blocks ride the same store, and the admission on the launch side is honest ("with convert.data set: launches only if the q8_1 rows can be written too, returns whether it launched" — a non-writable shape returns false and NOTHING is stamped). THE STATIC CONSTRAINTS ARE THE FORMAT CONTRACT: norm.cu:172-173, verbatim: "only q8_1 conversion is supported" and "q8_1 output needs the vec path, 8 lanes per block" — the convert epilogue exists exactly for the one consumer layout the lane geometry serves. THE EXTERNAL-USE HAZARD IS WALKED, NOT ASSUMED: a fused kernel can write the DST of later nodes (bias, GLU, shared expert) while it reads src1, so the scratch must outlive every node that depends on the producer, verbatim (fusion.cu:3366-3368): "Keep the scratch alive over the nodes that depend on j, so those dsts do not overlap it" — `ggml_cuda_convert_chain_end` walks a BOUNDED horizon (constexpr int horizon = 8) accumulating the dependency chain and returns its end; the scratch is only freed after the last reader in the producer's own split. THE POSTURE GATES ARE TWO: the env latch is static-init and DEMOTE-ONLY, verbatim (fusion.cu:3391-3395): "return env == nullptr || atoi(env) != 0;" — GGML_CUDA_CONVERT_SCRATCH defaults ON, the exact literal 0 demotes; and the lane is disarmed under the opt-in concurrent-stream graph-OPTIMIZATION pass at RESERVATION time (ggml-cuda.cu:3664-3676, graph_optimize checks enable_graph_optimization before ggml_cuda_convert_add_scratch), verbatim: "the concurrent-stream reordering can move the matmuls past the end of the scratch lifetime" — the reordering pass moves work across the very boundary the one-call lifetime contract draws, so the optimization declines rather than lies; graph CAPTURE is not the disarm: the captured kernels keep reading the scratch and the capture records the scratch's address in the graph-properties diff so a moved scratch forces a re-capture (ggml-cuda.cu:3186, "[TAG_CONVERT_SCRATCH] the scratch is not a src of any node, but the captured kernels use its data"). DECISION CONTENT: (a) the conversion is written ONCE at the producer in the consumer's own layout — the consumer-side quantize pass is deleted where the stamp hits, never where it does not; (b) the scratch is a one-graph_compute-call resource: stamp on write, clear at call end, and the consumer's freshness gate (nrows == all of src1 AND type match) makes a stale or partial scratch REFUSE, not serve garbage — the fail-closed direction is the lookup, not the write; (c) the dependency-chain horizon keeps the scratch alive over nodes whose dst the fused kernel also writes — the elided-intermediate hazard of fusion admission, made SAFE here by a walked lifetime instead of a refusal; (d) the format constraint is compile-time (the static_asserts) and the lane geometry that serves it is named in the assert text; (e) two posture gates — a demote-only env latch and a decline under the concurrent-stream graph-OPTIMIZATION pass (armed at reservation, in graph_optimize) — keep the lane off exactly where its lifetime contract cannot hold; CUDA graph CAPTURE stays compatible: the captured kernels keep reading the scratch and the capture records the scratch's address in the graph-properties diff so a moved scratch forces a re-capture (ggml-cuda.cu:3186). REGIME: quantized-consumer pipelines fed by fused producers (MMVQ-class matmuls after norm/mul producers), any graph executor with split-ordered evaluation where a producer→consumer conversion can ride the producer's epilogue. ANTI-REGIME: consumers reading a scratch without a freshness stamp (stale rows serve silently); scratch lifetime spanning evaluation calls (the concurrent-stream graph-OPTIMIZATION hazard is the named refusal — capture itself is served, see the posture gates); conversion formats the producer's lane geometry cannot produce (the vec-path constraint); promoting the win by re-quantizing anyway (the scratch without the consumer lookup is pure overhead). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'convert scratch|CONVERT_SCRATCH|consumer layout|write.*converted.*rows', 'q8_1 rows|producer writes|quantize.*consumer', 'scratch lifetime|stale scratch|freshness', every hit read): `fusion-reused-intermediate-refusal` (gpu_190) owns the fusion ADMISSION axis — an elided intermediate with an external use refuses the fusion; THIS is the compose half: the external use of a producer's output is SERVED when the lifetime is walked and stamped (the scratch is an extra output the fused kernel DOES write), refused when it is not — cite both directions, never merge; `write-in-consumer-layout-dequant-scatter` family (`gpu_06`'s dequant scatter "delete the transpose pass") owns the DEQUANT-direction write-into-consumer-layout (f32 consumers) — THIS the QUANTIZE-direction (the consumer wants a LOWER-precision layout the producer can emit in its epilogue) — adjacent, compose; `consumer-selected-output-shapes` (`gpu_02`'s boundary law) owns producing each component in the shape its consumer reads — THIS adds the LIFETIME+STAMP contract the boundary law does not carry; `routed-activation-pack-once-shared-operand` (gpu_28) owns pack-once for shared operands — the pack-once direction, no consumer-layout conversion, no lifetime stamp; `fused-intermediates-never-born` (gpu_112) + `pack-time consumer-canonical` (gpu_125) own the never-born and pack-time poles — THIS is the RUNTIME-write-time pole. GRADE A−: a producer/consumer fusion law with an in-source lifetime contract, a refuse-by-stamp consumer gate, a walked dependency horizon and TWO honest posture gates — decision content × novelty (zero owners) × dedup clean × the layout axis is the corpus's first quantize-direction consumer-layout rule; suggestion-only, the win lives in CUDA MMVQ serving shapes the validator cannot host (kernel_verify STUB). NotBenchable-by-platform (the Batch-136 taxonomy posture) — the CPU-expressible fixture models the STAMP/CLEAR/REFUSE contract, never the GPU bytes. NO GOAT cells owed, asserted. P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ggml-org/llama.cpp @ 8d406b0 (#34122), MIT — ggml/src/ggml-cuda/common.cuh (the TAG_CONVERT_SCRATCH contract block 1474-1525 + ggml_cuda_convert_scratch accessor), ggml/src/ggml-cuda/fusion.cu (add_scratch reserve + back-pointers 3446-3452, the consumer lookup freshness gate 3356-3363, ggml_cuda_convert_chain_end horizon=8 walk 3366-3389, the env latch 3391-3395), ggml/src/ggml-cuda/norm.cu (the static_asserts 172-173, the write epilogue 251-297, the launch-side admission 656-705, the op_params stamp site 989-1015), ggml/src/ggml-cuda/ggml-cuda.cu (the clear call 3628-3629, the graph-optimization disarm 3670-3676), ggml/src/ggml-cuda/mmvq.cu (the lookup + fall-through 1684-1692). T0 clone /tmp/b524-llamacpp 2026-12-14 — HEAD e1d0e16f7, AHEAD of the pins-after tip 6f577412 (drift disclosed as in SL-5); 8d406b0 ancestor-verified, quotes byte-verified at 8d406b0. No tests ride the commit (the only executable pin is the existing quantize-equality oracle). Staged-row CORRECTION recorded: the env gate is demote-only, never promote-only. Batch 524 / Plan 500 (the 12-14c staged pool HEAD slice). FACES (count-neutral ×2, Batch 528 / Plan 525 / Research 525 — davidtai/turbonax @ aa0091957f28c48d1923234ad29e6eeda053dca2, Apache-2.0 + MIT components, tip == pin at the T0 clone 2026-12-15): (F1 the PRODUCER-SIDE FUSED QUANTIZE instance of this rule's write-in-the-consumer's-layout law) the MoE Stage-1 cooperative GEMM's epilogue applies SwiGLU, rotates each 256-block with the signed Hadamard transform and QUANTIZES with the F rule before store — verbatim docs/kernels/hint8-moe.md: "Its epilogue applies SwiGLU, rotates each 256-block with the signed Hadamard transform and quantizes it with the F rule. It writes int8 activations [pairs, inter] and block scales [inter/256, pairs]" — the separate quantizer pass's read+write round-trip deleted at the producer, the same one-write economics this rule's q8_1 scratch buys; the honesty note rides along (their fused Stage-1 test allows one code + 1e-3 × max(|s|, 1) scale drift where the code comment says "bit-exact" — the comment-vs-test mismatch, recorded never a rule). (F2 the CONSUMER-K-ORDER QUANTIZER instance) qmm_int8's quantizer writes the activation in the CONSUMER KERNEL'S OWN transposed 4×4 K order so the integer products never change — verbatim docs/kernels/qmm.md: "The register layout reads K in a fixed 4 × 4 transposed order inside each 16-value block, and the quantizer writes the activation in the same order, so the integer products do not change" — the producer adopting the consumer's LAYOUT ORDER, not merely its type: the stride geometry is the contract, exactly this rule's consumer-layout arm taken one level deeper (order, not just dtype)."#.to_string(),
            ref_shape: r"// ref_shape: every consumer pass re-quantizes the same rows — the
// producer is fused, the conversion is not; a stale scratch (or a
// half-written one) is consumed without a stamp, serving garbage.
#![allow(dead_code)]

struct Rows {
    // f32 rows the fused producer emits
    vals: Vec<f32>,
}

/// every consumer re-quantizes from scratch — the producer wrote f32 only
fn consumer_quantize(rows: &Rows) -> Vec<i8> {
    rows.vals.iter().map(|v| quant_one(*v)).collect()
}

fn quant_one(v: f32) -> i8 {
    let amax = v.abs().max(1e-9);
    let d = amax / 127.0;
    (v / d).round().clamp(-127.0, 127.0) as i8
}

/// a scratch the producer half-writes; the consumer consumes it UNSTAMPED
struct StaleScratch {
    rows: Vec<i8>,
    written: bool, // half the rows landed; nothing checks
}

fn consume_scratch_unchecked(s: &StaleScratch, _n_needed: usize) -> Vec<i8> {
    s.rows.clone() // reads rows that were never written this call
}
"
            .to_string(),
            opt_pattern: r"// optimized: the producer writes the converted rows ONCE in its own
// epilogue, stamps what it wrote (nrows + type), clears the stamp at the
// end of the call that wrote them, and the consumer refuses unless the
// stamp says THIS call wrote ALL the rows it needs.
#![allow(dead_code)]

struct ConvertScratch {
    rows: Vec<i8>,
    // GGML_CUDA_CONVERT_PARAM_NROWS / _TYPE — the one-call stamp
    stamp: Option<(usize, u16)>,
}

struct ProducerCtx {
    written_this_call: Vec<usize>, // the clear list
}

impl ProducerCtx {
    /// the producer's epilogue: write + stamp (one call's rows, one type)
    fn convert_scratch_set(s: &mut ConvertScratch, nrows: usize, ty: u16, ctx: &mut ProducerCtx) {
        assert!(nrows > 0);
        s.stamp = Some((nrows, ty));
        ctx.written_this_call.push(0); // the scratch's id; cleared at call end
    }

    /// at the end of graph_compute: the rows are not valid outside the
    /// call that wrote them — memset the stamps, drop the list
    fn convert_scratch_clear(scratch: &mut [ConvertScratch], ctx: &mut ProducerCtx) {
        for s in scratch {
            s.stamp = None;
        }
        ctx.written_this_call.clear();
    }
}

/// the consumer's freshness gate: refuse unless THIS call wrote ALL rows
fn convert_lookup(
    s: &ConvertScratch,
    ty: u16,
    nrows_needed: usize,
) -> Option<&[i8]> {
    let (nrows, wrote_ty) = s.stamp?;
    if nrows != nrows_needed || wrote_ty != ty {
        return None; // stale / partial / wrong type → the consumer quantizes
    }
    Some(&s.rows)
}

fn consumer_via_scratch<'a>(s: &'a ConvertScratch, ty: u16, n: usize) -> Option<&'a [i8]> {
    convert_lookup(s, ty, n) // hit: zero per-consumer quantize; miss: fall through
}
"
            .to_string(),
        },
        // ── SL-5 — the constant-pages no-rewrite law: an append-only page
        // pool replaces a wrapping constant ring — a queued reader's bytes
        // are never rewritten; pages join residency before any reader
        // commits; recycling waits for the idle point; all-live refuses
        // loud ── Source: ashhart/tensorfold @ e0a59e36e, Apache-2.0.
        KernelRule {
            rule_id: "constant-pages-never-rewrite-live-bytes".to_string(),
            gpu_concept: r#"MECHANISM (the constant-pages no-rewrite law; category A — memory access, the constant-staging axis): a command encoder's constant memory is read by QUEUED dispatches whose completion the encoder cannot see, so a wrapping constant ring (bump allocator that resets to zero at exhaustion) REWRITES bytes some in-flight dispatch still reads — the inputs of a queued kernel change under it, silently. The law: constant staging must be APPEND-ONLY across the live window, pages become writable only at the idle point where every committed reader completed, and exhaustion refuses loud instead of overwriting. THE SPECIMEN (ashhart/tensorfold @ e0a59e36e "perf(mlx_tf): exact encoder caching, precomputed Ergo RoPE, and MoE/MLA dispatch overlap", Apache-2.0; the commit body states the law verbatim: "Metal 4 constants no longer wrap: the 2 MiB ring becomes up to 16 pages of 2 MiB. A full page moves on to the next, made resident before any command buffer that reads it commits, so bytes a queued dispatch still reads are never rewritten. Pages are reused only at the idle point, where every committed reader completed. With all pages live the encoder stops instead of overwriting."): the reserve law, verbatim (engines/mlx_tf/src/metal_encode_cache.zig:40): "`len` fresh bytes, moving to the next page instead of wrapping; null when all pages hold live bytes." — the bump walks the current page, a page boundary moves to the NEXT page (page += 1, bump = 0), never wraps to page 0; the pool cap is explicit (`pub const max_const_pages: usize = 16;`, the old 2 MiB ring became 2 MiB per page). THE RESIDENCY JOIN IS ORDERED BEFORE THE FIRST READER: verbatim (metal_encode_cache.zig:47-48): "the new page joins the residency set before any command buffer that reads it commits" — `owner.commitResidency()` runs between the buffer allocation and its first staging use, so a paging device never faults a reader the encoder already queued. THE RECYCLE LAW IS THE IDLE POINT: verbatim (metal_encode_cache.zig:34-36): "Every committed reader completed and none is being encoded: all pages are writable from their start." — `recycle()` resets page=0/bump=0 and the call site shows when that predicate holds (metal4.zig:416-420: the reset arm runs only when `self.waited_tick == self.tick` — the encoder waited on THIS tick's commands, i.e. nothing is in flight). THE EXHAUSTION ARM IS A LOUD REFUSE, verbatim (metal_encode_cache.zig:129-130): "overwriting bytes a queued dispatch still reads would change its inputs, so running out stops here" then `@panic("Metal constant pages full before an idle GPU")` — the panic text names the violated invariant. THE DEDUP AROUND IT IS BYTE-EXACT: the per-encoder constant cache hits only on an exact payload ("hit requires e.len == bytes.len and e.hash == h and std.mem.eql(u8, e.ptr[0..bytes.len], bytes)" — FNV-1a locates, the memcmp DECIDES — the hash-is-a-detector law), the EncoderCache module doc states the composite ("Per-encoder dedup of pipeline, slot and constant binds, and constant pages no queued reader can see rewritten"), and the same commit's RoPE inv-freq precompute rides the same cache discipline (fillInvFreq once per model init, the per-row table 0-ULP identical). The commit's host tests stage constants across three command buffers under page pressure and "checks every dispatch still reads its own bytes"; exhaustion and page-allocation failure refuse. DECISION CONTENT: (a) append-only across the live window — the ring's wrap-to-zero is the defect; a full page advances, it never wraps; (b) residency before the first reader commits — the allocation and the residency join are one ordered pair, not two independent steps; (c) the recycle predicate is the IDLE POINT (every committed reader completed AND none being encoded) — anything weaker rewrites live bytes; (d) exhaustion refuses by NAME (the panic text is the invariant), never by wrapping; (e) the byte-verified dedup (FNV locates, memcmp decides) keeps the page pool from growing on repeat payloads. REGIME: command-encoder constant/uniform staging on GPUs where queued dispatches outlive the enqueue call (Metal argument buffers, push constants over ring buffers, any bump-allocated uniform pool), residency-managed buffers, encoders that reset per frame/tick. ANTI-REGIME: a wrapping ring with no reader-tracking (the defect); recycling on a weaker predicate (frame boundary, encoder flush, timer) while readers are in flight; silently evicting the oldest page (same defect with extra steps); hashing-only dedup without the byte check (a hash collision serves the wrong constants). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'constant pages|const pages|never rewrite|live bytes', 'residency before|commitResidency|joins the residency', 'append-only|wrap.*ring|bump.*reset', every hit read): `version-snapshot-reader-before-next-publisher` (gpu_162) owns the HOST-side publish/reader ordering (a reader pins the state before the next publisher lands) — THIS the DEVICE-side constant-bytes law (the reader is a queued GPU dispatch, the publisher is the encoder's bump allocator) — the same never-rewrite-live-bytes invariant one plane down, compose; `table-reached-buffers-declare-residency` (gpu_134) owns the RESIDENCY-DECLARATION axis (buffers reached by a table declare residency) — THIS orders the join BEFORE the first reader commit and adds the recycle predicate; `stream-through-load-no-l1-allocate-once-read` (gpu_146-family) owns once-read stream policy — different axis (cache policy, not staging lifetime); `fitq-owner-through-late-startup` (the entries_58-face host family, gpu-adjacent) owns reserve-now-or-demote under late startup — the exhaustion-refuses arm's admission cousin; `fusion-reused-intermediate-refusal` (gpu_190) — its "never writes" vocabulary is the elided-intermediate axis, no staging lifetime, cite-not-merge. GRADE B+: a staging-lifetime law with an in-source idle-point predicate, a named refusal, an ordered residency join and byte-exact dedup — decision content × novelty (zero owners) × dedup clean; suggestion-only, the win lives in Metal 4 encoder shapes the validator cannot host (kernel_verify STUB). NotBenchable-by-platform (the Batch-136 taxonomy posture) — the CPU fixture models the page/residency/recycle/refuse contract. NO GOAT cells owed, asserted. P113: upstream's own landed decision — outbound-PR lane empty by construction. Source: ashhart/tensorfold @ e0a59e36e (Apache-2.0) — engines/mlx_tf/src/metal_encode_cache.zig (max_const_pages 16, reserve 40-61, recycle 34-38, the panic 129-131, the byte-checked cache 115-148, the EncoderCache doc), engines/mlx_tf/src/metal4.zig (the idle-point recycle call site 416-420), engines/mlx_tf/src/ergo_ref.zig (fillInvFreq/ropeTableWithInvFreq 90-104), the commit body (the law paragraph) + the host tests (const_pages_host_test.zig + exact_accel_host_test.zig, 522 lines — the delayed-reader three-command-buffer stage). T0 clone /tmp/b524-tf 2026-12-14, pin tip 82540a566 is 5 commits behind live HEAD (drift disclosed, all quotes ancestor-verified at the pin), quotes byte-verified at the pin. Batch 524 / Plan 500 (the 12-14c staged pool HEAD slice)."#.to_string(),
            ref_shape: r"// ref_shape: a wrapping constant ring — at exhaustion the bump resets
// to page 0 and REWRITES bytes a queued dispatch still reads; residency
// is joined after the first reader is queued; recycle runs on a frame
// boundary, not the idle point.
#![allow(dead_code)]

struct ConstRing {
    buf: Vec<u8>,
    bump: usize,
}

impl ConstRing {
    fn reserve_wrap(&mut self, len: usize) -> usize {
        if self.bump + len > self.buf.len() {
            self.bump = 0; // wraps: rewrites bytes a queued reader still reads
        }
        let off = self.bump;
        self.bump += len;
        off
    }
    // residency joined at frame end, after readers are queued
    fn frame_end(&mut self) {
        self.bump = 0; // recycle on a timer, not the idle point
    }
}
"
            .to_string(),
            opt_pattern: r"// optimized: append-only pages — a full page advances, never wraps;
// a new page joins residency BEFORE any reader commits; recycle only at
// the idle point (every committed reader completed, none being encoded);
// all-live refuses with the invariant named.
#![allow(dead_code)]

const MAX_PAGES: usize = 16;
const PAGE_LEN: usize = 2 * 1024 * 1024;

struct Pages {
    pages: [Option<Vec<u8>>; MAX_PAGES],
    page: usize,
    bump: usize,
}

impl Pages {
    /// `len` fresh bytes, moving to the next page instead of wrapping;
    /// None when all pages hold live bytes.
    fn reserve(
        &mut self,
        len: usize,
        owner: &mut dyn FnMut() -> Option<Vec<u8>>,
    ) -> Option<(usize, usize)> {
        if len > PAGE_LEN {
            return None;
        }
        loop {
            if self.pages[self.page].is_none() {
                // the new page joins the residency set before any command
                // buffer that reads it commits
                let made = owner()?;
                self.pages[self.page] = Some(made);
            }
            let p = self.pages[self.page].as_ref()?;
            if self.bump + len <= p.len() {
                let off = self.bump;
                self.bump += (len + 63) & !63;
                return Some((self.page, off));
            }
            if self.page + 1 == MAX_PAGES {
                return None; // Metal constant pages full before an idle GPU
            }
            self.page += 1;
            self.bump = 0;
        }
    }

    /// Every committed reader completed and none is being encoded: all
    /// pages are writable from their start. The CALLER proves the idle
    /// point (waited_tick == tick), the pool never guesses it.
    fn recycle_at_idle(&mut self) {
        self.page = 0;
        self.bump = 0;
    }
}
"
            .to_string(),
        },
    ]
}
