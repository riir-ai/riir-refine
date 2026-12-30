//! Batch 459 — the 12-02 delta-sweep staged pool's `kernel_opt` slice (Plan
//! 443; the pool record: `.distill/001_mining_queue_snapshot.md` "STAGED
//! LEADS ADDENDUM — 12-02 delta sweep" + the 2026-12-04 T0 freshness
//! receipt). TWO rules, `entries_gpu_180`:
//!
//! R2 `restrict-derived-load-hoist-breaks-pdl-dependency-wait` (category A —
//! memory access): ggml-org/llama.cpp @ `9e213cd93379af130455fd4e8f2b80e5efd7a42c`
//! ("CUDA: do not use __restrict__ in FA vec helpers with PDL" #33384, Fixes
//! #33126, MIT; T0 re-clone 2026-12-07 at the pool pin `0df40737c` tag
//! b12939, tip drift +94 disclosed, every quote byte-verified at the pin —
//! common.cuh:158 "PDL and __restrict__ need to be mutually exclusive" + the
//! `GGML_CUDA_RESTRICT` `empty/__restrict`__ pair + the `ggml_cuda_memcpy_1`
//! doc-comment law + the fattn-common.cuh `vec_dot_KQ_t/vec_dot_fattn_vec_KQ`_*
//! sites, 19 `GGML_CUDA_RESTRICT` spellings in the diff).
//!
//! R4 `chunk-tier-stable-segmentation-under-host-parameter-variation`
//! (category E — parallelism): ashhart/TensorFold @ `952b54b2` pool pin,
//! commits `9f943b43` ("inkling2 metal: a prompt row's kernels no longer
//! depend on the Mac's prompt chunk" #5917) + `9651da0b` ("prefill chunk
//! ends in one pure function, with a test of their shape at 128, 512 and
//! 4096 rows"); Apache-2.0; T0 re-clone 2026-12-07, tip drift +1144 disclosed,
//! every quote byte-verified at the pin — `prefill_steps.zig`'s stepEnd +
//! `short_prompt_cap` 256 / `align_rows` 128 / `small_rows` 64 + the #5917 body
//! ("The same rows then form the same small chunk at every chunk size... The
//! cost is one extra small forward") + `prefill_chunks_test.zig`'s
//! shapes-across-chunk-sizes oracle. `gpu_152` `verify-parity-position-pure-grid`
//! owns the GRID side and is CORROBORATED by the same two commits (recorded
//! on its notes, count-neutral); THIS owns the SEGMENTATION side.
//!
//! ALL NotBenchable-by-platform (the B425 annotation class: the win metrics
//! are nvcc codegen hoisting on `sm_90`+ PDL launches and cross-Mac decode
//! bit-parity on Metal; the mutual-exclusion macro identity, the
//! wait-ordering contract, the tier-stability oracle and the remainder law
//! are CPU-testable and ARE the fixtures).
//!
//! TWO count-neutral faces land this batch on their OWNERS (the face texts
//! ride the owner entries + the gate tests):
//! F1 — the llamacpp `94f17f6` few-row MMQ NVFP4 wave on
//! `fewrow-mma-fragment-matvec-silicon-tiered-dispatch` (`gpu_119`, the
//! fewrow family's named owner);
//! F2 — the llamacpp `01d5774` webgpu `mul_mat_scale` skip-sentinel instance
//! on `sentinel-id-skip-shrinks-work-set-zero-unowned-rows` (`gpu_127`,
//! Batch 281 — the -1-skip contract's pipeline-variant selection clause).
//!
//! Fixture arms EMBEDDED in `opt_pattern` (the cascade-green posture) AND
//! the standalone preflight `fixtures/b459_fixtures.rs` executed BEFORE
//! entry (debug AND -O). NOTHING INVENTED — every quote read at the clones
//! at the pins (`.raw/delta1202/`).
use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // -- A: memory access -- an exclusivity/read-only pointer annotation
        // on a helper a dependency-wait launch inlines licenses the compiler
        // to hoist the loads above the wait as non-coherent reads; PDL and
        // restrict are MUTUALLY EXCLUSIVE, and the gate is compile-time. --
        KernelRule {
            rule_id: "restrict-derived-load-hoist-breaks-pdl-dependency-wait".to_string(),
            // FACE (Batch 647, Plan 666 / Research 662, count-neutral — the COMMAND-CUT-AT-ATTENTION-TILE-ROW-ENDS instance): incoai/splash @ `24e2656` (#1152, pin 0f6074d4f, the commit read first-hand) — "A command cuts a prompt where an attention tile's rows end" (`const uint32_t tileFloor = (floor + 7) / 8 * 8;` the Scheduler's kTileRows floor; the tile-row cut is a CORRECTNESS witness, not a tuning choice: "of it starts on a tile, so a score's bits do not follow the requests" — a cut INSIDE a tile moves the tile boundaries and the attention scores' bits drift, measured 1.21 logprob) — the placement-boundary law's third witness beside the restrict/PDL exclusion (a scheduling choice that crosses a kernel-internal boundary changes the numbers, compose).
            gpu_concept: "MECHANISM (annotation-vs-wait exclusivity; category A - memory access). THE LAW: an exclusivity/read-only pointer annotation (`__restrict__`, noalias, readonly params) on a helper that a PROGRAMMED DEPENDENT LAUNCH kernel INLINES licenses the compiler to emit the annotated loads as non-coherent (read-only) loads and HOIST them above the launch's dependency wait (griddepcontrol.wait) - so the kernel reads its input before the producing kernel has finished writing it. The annotation and the dependency wait are MUTUALLY EXCLUSIVE, and the gate is COMPILE-TIME: a macro that expands the annotation to EMPTY exactly when (PDL enabled AND the architecture honors the wait), else to the annotation - never a runtime branch, never a blanket removal that forfeits the annotation on every other build. THE SOURCE (ggml-org/llama.cpp @ 9e213cd93379af130455fd4e8f2b80e5efd7a42c, 'CUDA: do not use __restrict__ in FA vec helpers with PDL' #33384, Fixes #33126, MIT; T0 re-clone 2026-12-07 at the pool pin 0df40737c/tag b12939, tip drift +94 disclosed, quotes byte-verified at the pin): the commit body verbatim - 'ggml_cuda_memcpy_1 and the vec FA dot product / dequantize helpers take __restrict__ pointers. Once inlined, nvcc emits the Q loads of flash_attn_ext_vec as read-only (ld.global.nc) loads and hoists them above ggml_cuda_pdl_sync() (griddepcontrol.wait). With PDL the vec kernel calls ggml_cuda_pdl_lc() at its start, so it can then read Q before the producing kernel has finished.'; the WITNESS is the silent-quality-degradation class - 'On GB10 this shows up as a Gemma-4 MTP draft acceptance drop with an F8_E4M3 KV cache (single-token draft decode uses the F8 vec kernel), fixed by GGML_CUDA_PDL=0' (no crash, no error: the acceptance rate quietly falls); the REMEDY verbatim in common.cuh:158 - '// PDL and __restrict__ need to be mutually exclusive, see https://github.com/ggml-org/llama.cpp/pull/24030' + the macro pair `# if (defined(GGML_CUDA_USE_PDL) && __CUDA_ARCH__ >= GGML_CUDA_CC_HOPPER)` -> `# define GGML_CUDA_RESTRICT` (empty) `# else` -> `# define GGML_CUDA_RESTRICT __restrict__` - and the memcpy helper's doc comment gains the law: 'With PDL the source may be written by the previous kernel, __restrict__ would let the compiler hoist the load above ggml_cuda_pdl_sync() as a read-only (non-coherent) load, see GGML_CUDA_RESTRICT.'; the vec FA dot/dequant sites (vec_dot_KQ_t typedef + vec_dot_fattn_vec_KQ_f16/bf16/f8_e4m3 + difattn) all spell GGML_CUDA_RESTRICT - 19 spellings in the diff, the macro moved ABOVE its first consumer in the same commit (the definition must precede the use). THE WITNESS AXES, named: (a) the failure is ACCEPTANCE-RATE/quality drift, never a fault - a perf-tuning session reading only tok/s misses it; (b) the fix is a BUILD-POSTURE gate (PDL && arch), so the annotation's value (alias-based scheduling on every non-PDL build) is preserved - the anti-remedy is deleting the annotation repo-wide. ADJUDICATIONS (in-rule, both directions): `proxy-causality-fence-elision` (gpu_172, B425, category A) owns FENCE PLACEMENT/causality - the fence is the missing link of a producer->consumer chain through proxy surfaces; THIS owns the ALIASING-PROMISE axis - the restrict annotation is what LICENSES the non-coherent load the wait cannot order (a fence cannot repair a load the compiler hoisted away; the promise must go); compose on a PDL launch that also uses proxy surfaces. `ring-scan-grouped-load-ahead-wrap-step-same-fold-order` (gpu_142, category A) uses `__restrict__` as its read-only PREMISE for the load-ahead walk - its in-rule regime line gains the exclusion clause when this rule lands (the face note rides its entry, count-neutral): a ring-scan helper reading a peer-written buffer under PDL must spell the empty annotation. `pdl-admission-by-image-set-marker` (Batch 257) owns WHEN a launch admits PDL - THIS owns what the inlined helpers may promise once it does; compose. `launch-invariant-guard-checks-once-at-dispatch` (gpu_169) owns launch-contract placement - orthogonal (dispatch-time checks vs compile-time annotation policy). REGIME: kernels launched with programmatic dependent launch (or any cross-kernel dependency wait: griddepcontrol, launch-completion events) whose inlined helpers carry restrict/noalias/read-only annotations on buffers a PRIOR kernel in the same stream writes; sm_90+ class (the arch gate is load-bearing). ANTI-REGIME: no dependency wait (the annotation is safe and valuable - the else arm); helpers NOT inlined (a real call boundary re-reads memory anyway); buffers written by the SAME kernel. NotBenchable-by-platform (the harm is nvcc codegen on CUDA PDL launches; the macro identity, the wait-ordering contract and the two-regime boundary are CPU-testable and ARE the fixtures - the acceptance-rate witness stays source-reported provenance). P113: their own landed decision (the macro is upstream at the pin) - outbound-PR surface EMPTY. Fixture b459 F4 (R2a the wait-ordering contract: elided-annotation reads observe the producer's bytes, kept-annotation reads the stale snapshot under the hoist model; R2b the no-wait regime: kept annotation legal everywhere; R2c the macro identity table incl. the arch conjunct; R2d tamper - a gate missing the arch conjunct elides on pre-Hopper builds, forfeiting the annotation for nothing). Plan 443 (the 12-02 delta-sweep staged pool, slice A). Batch 459.".to_string(),
            ref_shape: r#"// ref_shape: the helper promises read-only exclusivity; the launch
// waits for its producer. The annotation licenses the hoist — the
// helper's load is emitted as a non-coherent read and may run BEFORE
// the wait orders the producer's writes. Quality drifts silently.
#![allow(dead_code)]

/// Compile-time posture: this build arms programmatic dependent launch.
const PDL_ENABLED: bool = true;
/// The architecture floor that honors the dependency wait.
const ARCH_HONORS_WAIT: bool = true;

/// THE DEFECT: the annotation is unconditional.
macro_rules! restrict_annotation {
    () => {
        "__restrict__" // spelled on every build
    };
}

/// Modeled compiler behavior: an annotated load in an inlined helper
/// may be hoisted above the dependency wait as a non-coherent read.
fn helper_load_annotated(producer_done: bool, buf: &[u8]) -> u8 {
    // the modeled hoist: with the annotation, the load is pulled above
    // the wait — it observes the PRE-producer snapshot
    let _ = producer_done; // the wait this load escaped
    buf[0] // reads whatever was there before the producer ran
}

fn decode_step(producer_done: bool, q: &[u8]) -> u8 {
    // the kernel calls the launch-start wait, then the inlined helper
    // (the annotation says the buffer cannot change under us — the
    // compiler believes it and hoists)
    let _wait = if PDL_ENABLED && ARCH_HONORS_WAIT { producer_done } else { true };
    helper_load_annotated(_wait, q)
}

#[test]
fn annotated_load_reads_the_stale_snapshot_under_pdl() {
    // the producer WRITES the byte the step needs; the annotated load
    // observes the pre-producer value (modeled: the stale byte)
    let stale = [0xAA_u8; 4];
    let produced = [0x55_u8; 4];
    // the hoisted read sees the pre-producer buffer...
    assert_eq!(helper_load_annotated(false, &stale), 0xAA);
    // ...so the decode step computes on the WRONG input even though the
    // producer's bytes are on the wire — the silent-quality class
    let got = if true { stale[0] } else { produced[0] }; // the hoist decided
    assert_eq!(got, 0xAA, "the hoisted load never saw the producer's byte");
    let _ = produced;
}
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the compile-time mutual-exclusion macro — the
// annotation is spelled only where no dependency wait can be hoisted
// across; the PDL posture spells EMPTY. (The macro identity IS the
// fixture: the gate is testable as a function of (pdl, arch).)
#![allow(dead_code)]

const PDL_ENABLED: bool = true;
const ARCH_HONORS_WAIT: bool = true;

/// THE LAW: PDL and restrict are mutually exclusive. Empty exactly when
/// (PDL && the arch honors the wait) — never a runtime branch, never a
/// blanket removal.
const fn restrict_annotation(pdl: bool, arch_ok: bool) -> &'static str {
    if pdl && arch_ok {
        "" // the wait orders the loads; no read-only promise
    } else {
        "__restrict__" // no wait to escape: the annotation's value stands
    }
}

/// The helper under the gated annotation: an UNANNOTATED load stays at
/// its program point — after the wait.
fn helper_load_gated(wait_fired: bool, buf: &[u8]) -> u8 {
    assert!(wait_fired, "the load runs only after the dependency wait");
    buf[0]
}

fn decode_step(producer_done: bool, q: &[u8]) -> u8 {
    let wait = PDL_ENABLED && ARCH_HONORS_WAIT;
    // the launch-start wait; the gated helper's loads cannot hoist past it
    helper_load_gated(producer_done || !wait, q)
}

#[test]
fn the_macro_identity_is_the_compile_time_gate() {
    // PDL + honoring arch: empty (the wait is load-bearing)
    assert_eq!(restrict_annotation(true, true), "");
    // every other posture: the annotation stands (its value preserved)
    assert_eq!(restrict_annotation(false, true), "__restrict__");
    assert_eq!(restrict_annotation(true, false), "__restrict__");
    assert_eq!(restrict_annotation(false, false), "__restrict__");
}

#[test]
fn gated_load_observes_the_produced_bytes() {
    // the empty annotation keeps the load at its program point: after
    // the wait, so the producer's bytes are what the helper reads
    let produced = [0x55_u8; 4];
    assert_eq!(decode_step(true, &produced), 0x55);
}

#[test]
fn no_wait_posture_keeps_the_annotation_and_its_value() {
    // the else arm: no PDL — the annotation stands and the read is a
    // plain coherent load either way (the two-regime boundary)
    assert_eq!(restrict_annotation(false, true), "__restrict__");
}

#[test]
fn tamper_gate_missing_the_arch_conjunct_elides_where_the_wait_is_not_honored() {
    // THE TAMPER: gate on PDL alone. Pre-Hopper builds (arch_ok = false)
    // forfeit the annotation for NOTHING — no wait exists there to
    // justify the elision; the gate needs BOTH conjuncts.
    let bad_gate = |pdl: bool| if pdl { "" } else { "__restrict__" };
    assert_eq!(bad_gate(true), "");
    // the honest gate refuses the elision when the arch conjunct fails
    assert_eq!(restrict_annotation(true, false), "__restrict__");
}
"#
            .to_string(),
        },
        // -- E: parallelism -- when a kernel TIER is keyed on chunk SIZE, the
        // segmentation must place size-class boundaries at FIXED row
        // positions so the same rows take the same tier at every host chunk
        // width — cross-host bit-parity by construction, priced honestly. --
        KernelRule {
            rule_id: "chunk-tier-stable-segmentation-under-host-parameter-variation".to_string(),
            gpu_concept: "MECHANISM (tier-stable segmentation; category E - parallelism). THE LAW: when a kernel TIER (decode-shaped vs prefill-shaped kernels; small-chunk vs large-chunk paths) is keyed on CHUNK SIZE, the chunker must place the size-class boundaries at FIXED ROW POSITIONS - whole-grid blocks plus a bounded remainder extracted as a chunk of its own - so the same rows land in the same tier at EVERY host chunk width; otherwise two hosts running different chunk sizes (or the same host across profile changes) split the same prompt differently and a tier boundary inside the remainder makes the rows' arithmetic differ (a merge order, a rounding path) - cross-host token divergence from a host-side knob. THE SOURCE (ashhart/TensorFold @ 952b54b2 pool pin, commits 9f943b43 + 9651da0b, Apache-2.0; T0 re-clone 2026-12-07, tip drift +1144 disclosed, quotes byte-verified at the pin): the defect, #5917's body verbatim - 'The last chunk of a prompt (or of a segment up to a stream cut) is its remainder, so one Mac fed the final rows of, say, a 2571-row prompt as an 11-row chunk and another as part of one 2571-row chunk. A chunk of 64 rows or fewer takes the decode kernels: decode attention splits its keys by decodeChunkCapped of the chunk's last position, where the prompt kernels use 1024-key chunks from position 0, and the two merges round differently. The prompt's last row gives the first token, so tokens could differ between Macs.'; the FIX verbatim - 'stepEnd now ends a long prompt's segment with its remainder past the last whole 128-row block as a chunk of its own whenever that remainder takes the small kernels (64 rows or fewer). The same rows then form the same small chunk at every chunk size, and every other chunk has more than 64 rows and starts on its segment's 128-row query-tile grid.'; the LAW constants in prefill_steps.zig - short_prompt_cap = 256 (a prompt whose cached+new rows fit is fed in small steps regardless), align_rows = 128 ('Every prompt chunk (128, 512 or 4096 rows) is a multiple of this, so chunks keep their segment's query-tile grid'), small_rows = 64 ('A chunk of at most this many rows takes the decode-shaped kernels'); the TIER-SELECTION boundary is the decode/prefill plan (attention_plan.split_rows); the HONEST PRICE verbatim - 'The cost is one extra small forward for such a prompt on a 4096 or 512-row Mac; no kernel or Metal source changes'; the pure-function step, 9651da0b - 'No behaviour change: feed()'s step (a short prompt in batch_rows steps, else the Mac's prompt chunk) and its cut at the stream's first mark move unchanged into metal_exl3/prefill_steps.zig' and the oracle test 'feeds the same prompts through stepEnd at 128, 512 and 4096-row chunks and models each row's attention as the backend' (shapes() records per-row {decode, split, tile} and asserts EQUALITY across chunk sizes); the stream-cut interplay: the segmentation applies PER SEGMENT (the remainder law holds within a segment between marks). THE CORROBORATION rides the same commits on the GRID side: gpu_152 verify-parity-position-pure-grid owns 'a row's kernel shape is a pure function of its own position' - THIS owns the SEGMENTATION side (where chunks END), that the GRID side (how rows map to tiles inside a chunk); the two compose and are adjudicated adjacent-distinct in-rule (a pure-grid grid with a tier-flipping segmentation still diverges; a tier-stable segmentation with a host-parameter-dependent grid still diverges). ADJUDICATIONS (in-rule): `length-keyed-dispatch-cut-invariance` (the cut-invariance family) owns dispatch keyed on LENGTH with cut-invariant cuts - THIS keys on chunk SIZE CLASS and fixes the SEGMENTATION; `verify-parity-position-pure-grid` (gpu_152, the corroboration + the compose, above); `verify-ubatch-full-prestage-lane-token-gate-broadcast` (gpu_102-family) owns verify-band staging - different axis (band staging vs chunk boundaries). REGIME: prefill pipelines whose kernel tier flips on chunk size (decode-shaped small-chunk kernels vs prefill-shaped tile kernels) served across hosts/profiles with different chunk widths; stream-cut segmentation feeding the same law per segment. ANTI-REGIME: a single tier (no size class - any chunking works); chunk size fixed fleet-wide (no host parameter to vary); the tier keyed on something chunk-independent (position, layer). NotBenchable-by-domain (the win metric is cross-host decode bit-parity on Metal - the shapes oracle IS the fixture; the one-extra-small-forward price is counted, never benchmarked). P113: their own landed decision - outbound-PR surface EMPTY. Fixture b459 F5 (R4a the tier-stability oracle: the same 2571-row prompt segmented at widths 128/512/4096 gives EVERY row the same tier under the fixed law, the buggy remainder-rides-with-chunk form flips the tail rows' tier between widths; R4b the boundary identity: every non-remainder chunk starts on the 128-row grid and exceeds the small bound; R4c the honest price: the fixed form counts exactly one extra chunk vs the buggy form on a remainder-bearing width; R4d tamper - a remainder bound tighter than the tier bound (<=32 vs <=64) leaves the 33..64 rows tier-flipping, the bound and the tier must agree). Plan 443 (the 12-02 delta-sweep staged pool, slice A). Batch 459. FACE (Batch 624, Plan 615 / Research 619, count-neutral — the CHUNK-SIZE-BOUNDED-BY-PIPELINE-DEPTH arm folded, ml-explore/mlx #5217 merge `692952e7` commit `797a9cdd` + #5229 `e79c4dac`/`44e09a7e`, MIT): the stability law keys tiers on FIXED row positions; the JACCL arm keys the SIZE STEP-UP itself on pipeline depth — 'require at least 4 chunks (msg >= 4 * buf_sz) before stepping up to 128 KB, 256 KB, or 512 KB bounce buffers ... eliminating the 1-chunk unpipelined drops where CPU copy/reduction and RDMA could not overlap' (#5217 `797a9cdd`), the balanced 3-4-slice tiling so every tile keeps SEND_PIPE = 2 full without 1-chunk trailing tiles starving the RING_RECV_BUFFERS = 6 receive queue (`e79c4dac`), and the peer_buffer_size cap trading chunk size against the startup-copy/drain bubbles (`44e09a7e`). Compose, never merge: the stability axis (tier boundaries stable under host parameter variation) vs this arm's depth axis (a chunk exists to FILL the pipe — a message with fewer chunks than the pipe is deep pays the step-up in unpipelined drops).".to_string(),
            ref_shape: r#"// ref_shape: the remainder rides with the host's chunk width — the
// tail rows land in a DIFFERENT tier depending on the width the Mac
// picked. Cross-host bit divergence from a host-side knob.
#![allow(dead_code)]

const SMALL_ROWS: usize = 64; // rows <= this take the decode-shaped tier

/// THE DEFECT: chunk ends = host width, cut only by the segment end.
/// A 2571-row prompt at width 128 ends with an 11-row chunk (decode
/// tier); at width 4096 the same rows ride a big prefill chunk — the
/// tier (and its merge order) differs per host.
fn step_end_buggy(at: usize, len: usize, rows: usize) -> usize {
    (at + rows).min(len)
}

/// The tier a chunk takes: size-class keyed.
fn tier(n_rows: usize) -> &'static str {
    if n_rows <= SMALL_ROWS {
        "decode"
    } else {
        "prefill"
    }
}

fn chunk_tiers_buggy(len: usize, rows: usize) -> Vec<(usize, &'static str)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < len {
        let end = step_end_buggy(at, len, rows);
        out.push((end - at, tier(end - at)));
        at = end;
    }
    out
}

#[test]
fn the_tail_rows_tier_flips_with_the_host_width() {
    let len = 2571; // 20*128 + 11: a remainder the width decides
    let at128 = chunk_tiers_buggy(len, 128);
    let at4096 = chunk_tiers_buggy(len, 4096);
    // width 128: the tail is an 11-row DECODE chunk...
    assert_eq!(at128.last().copied(), Some((11, "decode")));
    // ...width 4096: the same rows ride the ONE 2571-row PREFILL chunk —
    // the same rows, a different tier, a different merge order
    assert_eq!(at4096.last().copied(), Some((2571, "prefill")));
    assert_ne!(at128.last(), at4096.last(), "the tail tier is width-dependent");
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: size-class boundaries at FIXED row positions — every
// long segment ends with its sub-small remainder (past the last whole
// align block) as a chunk of its own, so the same rows form the same
// small chunk at every width. Priced honestly: one extra small forward.
#![allow(dead_code)]

const ALIGN_ROWS: usize = 128; // every chunk keeps the segment's tile grid
const SMALL_ROWS: usize = 64; // rows <= this take the decode-shaped tier
const SHORT_PROMPT_CAP: usize = 256; // short prompts feed in small steps

fn tier(n_rows: usize) -> &'static str {
    if n_rows <= SMALL_ROWS {
        "decode"
    } else {
        "prefill"
    }
}

/// The fixed step: a long segment's last sub-small remainder (past the
/// last whole ALIGN block) ends as a chunk of its own.
fn step_end(at: usize, seg_end: usize, rows: usize) -> usize {
    let short = seg_end <= SHORT_PROMPT_CAP;
    let step = if short { SMALL_ROWS } else { rows };
    let mut end = (at + step).min(seg_end);
    if !short {
        let left = seg_end - at;
        let tail = left % ALIGN_ROWS;
        if tail > 0 && tail <= SMALL_ROWS && left > tail {
            end = end.min(seg_end - tail);
        }
    }
    end
}

fn chunk_tiers(len: usize, rows: usize) -> Vec<(usize, &'static str)> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < len {
        let end = step_end(at, len, rows);
        assert!(end > at, "progress");
        out.push((end - at, tier(end - at)));
        at = end;
    }
    out
}

#[test]
fn the_same_rows_take_the_same_tier_at_every_width() {
    let len = 2571;
    let w128 = chunk_tiers(len, 128);
    let w512 = chunk_tiers(len, 512);
    let w4096 = chunk_tiers(len, 4096);
    // per-row tier equality across widths (the shapes-oracle law)
    let rows_of = |v: &[(usize, &'static str)]| -> Vec<&'static str> {
        let mut out = Vec::new();
        for (n, t) in v {
            out.extend(std::iter::repeat(*t).take(*n));
        }
        out
    };
    assert_eq!(rows_of(&w128), rows_of(&w512));
    assert_eq!(rows_of(&w128), rows_of(&w4096));
    // and the tail is the SAME small chunk everywhere
    assert_eq!(w128.last(), w512.last());
    assert_eq!(w128.last(), w4096.last());
}

#[test]
fn grid_chunks_exceed_the_small_bound_and_start_on_the_align_grid() {
    // every non-remainder chunk is > SMALL_ROWS and starts on the
    // segment's 128-row grid (the boundary identity)
    let mut at = 0;
    let len = 2571;
    let rows = 512;
    while at < len {
        let end = step_end(at, len, rows);
        let n = end - at;
        if n <= SMALL_ROWS {
            // the ONLY small chunk is the segment-tail remainder
            let left = len - at;
            let tail = left % ALIGN_ROWS;
            assert!(n == tail.min(SMALL_ROWS) || len <= SHORT_PROMPT_CAP);
        } else {
            assert_eq!(at % ALIGN_ROWS, 0, "grid chunks start on the grid");
        }
        at = end;
    }
}

#[test]
fn the_price_is_one_extra_small_forward() {
    // counted, never benchmarked: the fixed form runs exactly ONE more
    // chunk than the buggy form on a remainder-bearing width — width
    // 4096 turns 2571 rows into one buggy chunk vs the fixed pair
    // (the 2560-row grid chunk + the 11-row remainder chunk)
    let len = 2571;
    let rows = 4096;
    let mut at = 0;
    let mut fixed_chunks = 0;
    while at < len {
        at = step_end(at, len, rows);
        fixed_chunks += 1;
    }
    let mut at = 0;
    let mut buggy_chunks = 0;
    while at < len {
        at = (at + rows).min(len);
        buggy_chunks += 1;
    }
    assert_eq!(fixed_chunks, 2);
    assert_eq!(buggy_chunks, 1);
    assert_eq!(fixed_chunks, buggy_chunks + 1);
}

#[test]
fn tamper_remainder_bound_tighter_than_the_tier_leaves_rows_flipping() {
    // extract only remainders <= 32 while the tier bound is 64: the
    // 33..64 tail rows stay width-dependent (the bound and the tier
    // must agree). Same short-prompt step as the honest law — the ONLY
    // difference is the bound.
    let step_end_bad = |at: usize, seg_end: usize, rows: usize| -> usize {
        let short = seg_end <= SHORT_PROMPT_CAP;
        let step = if short { SMALL_ROWS } else { rows };
        let mut end = (at + step).min(seg_end);
        if !short {
            let left = seg_end - at;
            let tail = left % ALIGN_ROWS;
            if tail > 0 && tail <= 32 && left > tail {
                end = end.min(seg_end - tail);
            }
        }
        end
    };
    // a remainder in (32, 64]: the honest law extracts it at EVERY
    // width (stable); the tampered law does not (width-dependent again)
    let len = 2600; // 20*128 + 40 — the tail remainder is 40 rows
    let h128 = chunk_tiers(len, 128);
    let h4096 = chunk_tiers(len, 4096);
    let rows_of = |v: Vec<(usize, &'static str)>| -> Vec<&'static str> {
        let mut out = Vec::new();
        for (n, t) in v {
            out.extend(std::iter::repeat(t).take(n));
        }
        out
    };
    assert_eq!(rows_of(h128), rows_of(h4096), "the honest law is stable");
    let b128 = {
        let mut out = Vec::new();
        let mut at = 0;
        while at < len {
            let end = step_end_bad(at, len, 128);
            out.push((end - at, tier(end - at)));
            at = end;
        }
        out
    };
    let b4096 = {
        let mut out = Vec::new();
        let mut at = 0;
        while at < len {
            let end = step_end_bad(at, len, 4096);
            out.push((end - at, tier(end - at)));
            at = end;
        }
        out
    };
    assert_ne!(
        rows_of(b128),
        rows_of(b4096),
        "the tamper reintroduces width-dependence"
    );
}
"#
            .to_string(),
        },
    ]
}
