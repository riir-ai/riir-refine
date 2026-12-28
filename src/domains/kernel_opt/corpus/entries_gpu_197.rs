//! Batch 511 — the maya-inkling-mini third-delta ik2 transcription
//! (Plan 478 / Research 429 §Delta 2026-12-12). THREE `kernel_opt` rules in
//! `entries_gpu_197` — R1 `iq-superblock-per-warp-subblock-split-cache-line-share`
//! (the LEAD, face-or-rule DECIDED RULE at T1: the WARP-level inverse of
//! `pin-lane-to-quant-sub-block-coalesce-byte-loads`'s lane-pinning —
//! warps partitioned ACROSS sub-blocks so the warp SET shares one
//! super-block cache line), R2 `load-time-quant-format-unification` (RULE:
//! many GGUF quant formats → ONE planar `Q8_0` layout at load, lossless,
//! DISTINCT from `entries_05`'s consumption-order repack [format preserved]
//! and `entries_06`'s no-op-transform elision [THIS transforms on purpose]
//! and `gpu_54`'s admission-side const-generic unification), R4
//! `coalesced-128-bit-store-f16-dequant-prefill` (RULE candidate decided at
//! authoring: the store-side coalescing law — zero corpus owners; the
//! conservative `MAYA_PREFILL_FAST_DEQUANT` default-off posture carries
//! in-rule as the lossy-surface notes). R3 is NEVER a rule (the verdict):
//! the bit-exact grouped verify-window identity lands as ONE count-neutral
//! face on the exactness family owner `verify-parity-position-pure-grid`
//! (`gpu_152`) — the shared-body `CHECK_X` template is the construction-side
//! half `gpu_152` already owns. R5 `mapped-host-ring-peer-handoff` is a
//! suggestion-only NotBenchable-by-platform rule (the fleet has no dual-GPU
//! ik2; compose `gpu_18`'s output-buffer-rotation-pool + the B119 NCCL LL
//! face — receive-credit for BANDWIDTH modes vs THIS mapped-host
//! signalling). F-a (lane-parity dispatch default) rides the B380
//! expert-miss owner `gpu_160`; F-b (the measured-negative package) rides the
//! lossy-surface/measurement-honesty owners — BOTH landed as faces in this
//! same commit (count-neutral). T0 re-clone `.raw/maya-inkling-mini`
//! 2026-12-13, tip == pin `262540e4` EXACT (e819852f NOT an ancestor — the
//! two-history-rewrite hazard checked at T0); EVERY Research 429 §Delta
//! quote byte-verified at the tip (the R1 kernel-doc block :7517-7523, the
//! INKLING2-MINI.md rows :148/:172/:173/:174, SETTINGS.md:106/:110/:2924,
//! the three negative-commit bodies 5bca06a6/73c2f2a0/1b73a0bf). The unread
//! residues CLOSED at T0: `iq_superblock_mma` all 7 TY arms (:7576-7875),
//! the down kernels + `IqDownStep` prefetch (:7890-8020), the grouped
//! verify-window kernel (:7986-8058), `ik2_ablate.hpp` (242 lines),
//! `project_res`(_k) (:10421-10451), the ring/lane handoff paths
//! (:3679-3713, :2170-2194, :3884-3930). T1 dedup at landing HEAD (3+
//! vocabularies each, live greps): the named hosts ALL live (`gpu_01`
//! pin-lane + dequant-once family, `gpu_12` sibling-projections + `gpu_01`
//! fuse-gate-up, `gpu_152` verify-parity + `gpu_148`, `gpu_150`
//! batch-wide-column-tile-actmax-scale-pass, `gpu_18` output-buffer-rotation);
//! ZERO owners of the new axes (`per-warp subblock|super-block cache line`,
//! load-time format-unification REPACK [`gpu_54`'s hit is admission-side],
//! `STG.E.128|store coalesc`, `mapped-host ring|host memory both map`).
//! NOTHING INVENTED: ORIGINAL Rust CPU-twin fixtures only (the
//! transcription law) — every rule NotBenchable-by-platform on this fleet
//! (no CUDA `sm_75`+ tensor-core MMA die; no dual-GPU ik2), no GOAT cells
//! owed, asserted, the Batch-136 taxonomy. Fixture:
//! `fixtures/b511_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── R1: the warp-set shares one super-block cache line ──
        // Source: alesha-pro/maya-inkling-mini @ 262540e4 (MIT), ik2_kernels.cu
        // :7517-7523 (the block layout law) + :7562-65 (the whole-super-block
        // law) + :7576-7875 (iq_superblock_mma, all 7 TY arms read).
        KernelRule {
            rule_id: "iq-superblock-per-warp-subblock-split-cache-line-share".to_string(),
            gpu_concept: "Partition WARPS across the SUB-BLOCKS of one quant super-block — each of the SPLIT=8 warps owns one of the 8 sub-blocks (ib = warp id) of the SAME 256-value block, stepping through super-blocks in stride — so the warp SET collectively reads each super-block's cache line ONCE (every warp touches a DISJOINT byte range of the same one or two 128-byte lines) and the whole warp set shares the per-super-block metadata (the d scale, the qh high bits, the sub-block scales) with zero re-reads. THE ENABLING PRECONDITION IS THE EVEN-BYTE-SIZE LAW (in-rule as the admission face): every 256-value IQ block has an even byte size (IQ1_S 50 / IQ1_M 56 / IQ2_XXS 66 / IQ2_XS 74 / IQ2_S 82 / IQ3_XXS 98 / IQ3_S 110; IQ4_NL and Q2_0 18 for the down side), so every 16-bit and 32-bit field inside a block is 2-BYTE ALIGNED — that is what licenses __ldg u16/u32 loads directly over the packed bytes (no byte-tearing, no misalign faults) and makes the warp-disjoint sub-ranges line-clean. THE DEQUANT-METADATA AMORTIZATION rides the same shape: one metadata read per 256 weights instead of 8x, all 8 sub-blocks of the super-block processed per tile (16 mma16816 per tile at two mma calls per 4-value group), and the FP32 scale applied ONCE at the end (the accumulate-then-scale law — the sub-block scales ride the FP16 mantissa alignment 0x3000/0xB000 bias trick so the products stay exact, and the outer d-scale multiplies the reduced accumulator once). THE CROSS-LANE SHUFFLE CONTRACT: scales and packed keys that live in one lane's word are broadcast with one __shfl_sync over the 4-lane quad (qshfl(v, src_t) on the (tid & 28) | src_t lane map) rather than re-loaded — L1 traffic traded for warp-local traffic at zero extra latency. The grouped verify-window twin (CHECK_X=true) runs the IDENTICAL body so T=1 and T=2..8 verify windows produce the same bits (gpu_152 owns the grid-side half of that law). THE DOWN-SIDE TWINS apply the same partition at different widths (IQ4_NL SPLIT=8 at 610 GB/s, Q2_0 SPLIT=4 with the single-PRMT pair decode) — the sub-block count per format picks the warp count, never a fixed shape. Regime: quantized expert/weight blocks of 256 values (or any power-of-two sub-block count) with even byte sizes, on tensor-core paths where the warp count per tile is free to assign. ANTI-REGIMES: odd-byte-size or sub-byte-packed formats (the 2-byte-alignment admission fails — byte loads or a repack first); sub-block counts that exceed the warp budget (SPLIT must fit __launch_bounds__); formats whose per-sub-block metadata differs per WARP (no share to win); single-warp kernels (nothing to partition). ⛔ ADJUDICATIONS (T1, live greps 3+ vocabularies at landing HEAD): `pin-lane-to-quant-sub-block-coalesce-byte-loads` (gpu_01) — THAT pins LANES to sub-blocks WITHIN one warp so each lane's 8 consecutive bytes fall in 2 u32 words (a within-warp coalescing remap); THIS partitions WARPS across sub-blocks ACROSS the block (a between-warp line-share) — the warp-level inverse, a different partition axis, compose-cite both directions never merge; the dequant-once family (gpu_01/03/06/07) — activation staging amortization; THIS amortizes dequant METADATA loads (d/qh/scales per super-block) and defers the FP32 scale to one outer apply — the metadata axis, compose; `j16-warp-fragment-direct-no-smem-tile` (gpu_106) — fragment-layout axis, unrelated to the line-share partition. UPSTREAM: PRESENT at the pin, decision content, never a PR lead. NotBenchable-by-platform (no sm_75+ tensor-core die in the fleet; the source's own numbers — 610 GB/s down-side — are provenance never a bar). Detector: none at landing (the warp/sub-block partition is call-graph + layout knowledge; vocabulary-gated, deferred). Fixture: b511_fixtures.rs f511_r1a-c (the even-byte-size admission ladder, the warp-disjoint byte-range union covering the block exactly once, the accumulate-then-scale bit-exact twin vs per-sub-block scaling). Plan 478 / Research 429 §Delta (gate session 06f2c610 r2 AGREE). Batch 511.".to_string(),
            ref_shape: r"// NAIVE: each warp loads the ENTIRE 256-value super-block's metadata
// and processes ALL 8 sub-blocks — 8 warps re-read the same super-block's
// scale/d/qh words 8x, and every warp's first sub-block access misses the
// same cache line the other 7 warps already pulled (L2 absorbs it, the L1
// and the issue slots do not).
struct SuperBlock {
    d: f32,
    qh: u32,
    scales: [u8; 8],
    qs: [[u8; 25]; 8], // the packed sub-block bytes
}

fn gate_up_naive(sb: &SuperBlock, x: &[f32; 256], warp: usize) -> [f32; 4] {
    let mut acc = [0.0f32; 4];
    // every warp walks ALL 8 sub-blocks: 8x the metadata reads, 8x the
    // line touches per warp-set.
    for (ib, sub) in sb.qs.iter().enumerate() {
        let scale = dequant_scale(sb.scales[ib], sb.qh, ib);
        for (g, chunk) in sub.chunks(25).enumerate() {
            for (i, &q) in chunk.iter().enumerate() {
                let w = decode_nibble(q, i, sb.qh, ib, g);
                acc[g & 3] += scale * w * x[ib * 32 + g * 8 + i % 8];
            }
        }
    }
    acc.map(|v| v * sb.d) // the outer scale, applied per warp redundantly
}".to_string(),
            opt_pattern: r"// OPTIMIZED: warp `split` owns sub-block ib = split of EVERY
// super-block — the warp set's byte ranges over one super-block are
// DISJOINT and adjacent (each block is 50-110 even bytes, so the 8
// warps together cover the block in one or two 128B lines the FIRST
// warp's miss pulls and the rest hit), the metadata is read ONCE per
// super-block per warp (its own sub-block's slice), and the FP32
// d-scale applies once to the per-warp partial before the cross-warp
// reduction. The lane map inside the warp is unchanged: (gr, t) owns
// rows (r, r_up) and 8-value group t.
struct SuperBlock {
    d: f32,
    qh: u32,
    scales: [u8; 8],
    qs: [[u8; 25]; 8],
}

fn gate_up_warp_split(
    sb: &SuperBlock,
    x: &[f32; 256],
    split: usize, // == ib: the warp's OWN sub-block, fixed for the kernel
) -> [f32; 4] {
    let sub = &sb.qs[split]; // ONE sub-block: the warp's only weight bytes
    let scale = dequant_scale(sb.scales[split], sb.qh, split);
    let mut acc = [0.0f32; 4];
    // the warp still strides ALL super-blocks of the row — the share is
    // per super-block, the coverage is total.
    for (g, chunk) in sub.chunks(25).enumerate() {
        for (i, &q) in chunk.iter().enumerate() {
            let w = decode_nibble(*q, i, sb.qh, split, g);
            acc[(g + split) & 3] += w * x[split * 32 + g * 8 + i % 8];
        }
    }
    acc.map(|v| v * scale * sb.d) // sub-block scale + ONE outer d apply
}

// The warp-set partials reduce in one fixed order (the source's
// SPLIT-ladder shared-memory reduction): the result is bit-identical
// to the naive compose because the accumulation ORDER is pinned, not
// reassociated — the win is the line share and the 8x metadata cut,
// never a different sum.".to_string(),
        },
        // ── R2: the load-time format-unification repack ──
        KernelRule {
            rule_id: "load-time-quant-format-unification".to_string(),
            gpu_concept: "Repack the MANY mixed quant formats a model ships (per-tensor: BF16, Q5_K, IQ4_XS, Q8_0 blocks; per-layer different) into ONE uniform planar layout at LOAD time, losslessly, so the serving kernel set collapses to the one layout's kernel and the multi-projection consumers fuse. THE LAW HAS THREE LOAD-BEARING HALVES: (1) LOSSLESSNESS IS THE GATE — the repack is format-preserving in VALUE (KLD 0.000000 vs the scalar reference, the source's own gate) and reversible in STRUCTURE (planar Q8_0: scales and quant bytes in separate planes); a lossy transform here is a DIFFERENT rule (the lossy-surface families own it) and the format-unification claim dies. (2) THE KERNEL-SET BOUND IS THE WIN AXIS: N mixed formats × their decode kernels + per-format launch shapes collapse to ONE planar kernel over every tensor that was repacked — the per-token launch count drops and the load-time cost pays once per weight byte instead of per token. (3) THE FUSION ENABLING IS THE POINT: the uniform layout is what makes multi-projection fusion legal (wqkvrg/wqrg — q/k/v/rot/gate and wq/rg share one fused launch because their weights now share one kernel's expectations), cutting per-token launches further and eliminating the intermediate full-precision copy (the source's 926 MiB FP16 drafter-head copy eliminated). THE ADMISSION: repack only tensors whose lifetime is read-dominated (weights — loaded once, read every token); repack only when VRAM fits both copies transiently (the load spike is bounded by the largest single tensor); keep a `0` escape that serves the raw GGUF blocks unchanged (the byte-identity demote path — the source's own IK2_REPACK_DENSE=0). The fusion half rides as a face on the sibling-projection fusion family (gpu_12's tiled sibling + gpu_01's GEMV twin — the multi-projection qkv arm, one-launch-over-shared-input, dependent-chain form), never merged: THIS rule owns the repack that makes fusion legal, THAT family owns the fused kernels themselves. Regime: model-load paths serving mixed-quant checkpoints on runtimes with narrow kernel sets; weight servers re-packing once at boot. ANTI-REGIMES: read-once or streaming tensors (the repack cost never amortizes); VRAM-tight loads (the transient double-copy spikes); formats whose planar form needs padding the consumer cannot read; consumers that re-serialize the original format per request (the repack is wasted). ⛔ ADJUDICATIONS (T1, live greps): `weight-tile-consumption-order` (entries_05, rust_perf) — repack for CONTIGUOUS READS with the format preserved; THIS unifies the FORMAT set itself — compose (a load-time unification usually also improves consumption order; the axes are layout-vs-format); `gpu-upload-repack-skipped-when-layout-matches` (entries_06) — elides a transform that does nothing; THIS transforms losslessly ON PURPOSE (the elision rule's own skip-when-matching clause is what the unified layout satisfies after the first load); gpu_54's const-generic-microkernel format-unification comment — ADMISSION-side (13 decode formats → one const-generic kernel at compile time); THIS is LOAD-time data-plane repack — adjacent-cite, different stage. UPSTREAM: PRESENT at the pin (IK2_REPACK_DENSE default auto-on, SETTINGS.md:110, the 926 MiB line INKLING2-MINI.md:172), decision content, never a PR lead. NotBenchable-by-platform (the win is launch-count + memory, host-orchestration priced; no validator axis on this fleet). Detector: none at landing (the format census is checkpoint-schema knowledge; vocabulary-gated, deferred). Fixture: b511_fixtures.rs f511_r2a-c (the lossless round-trip, the kernel-set bound arithmetic, the raw-serves escape). Plan 478 / Research 429 §Delta. Batch 511. FACE (Batch 626, Plan 613 / Research 617 — the load-time quant-format UNIFY-and-PREWARM pole, count-neutral, refract @ 710fa4f3): THIS rule unifies quant formats at load for the KERNEL SET; the DFlash-2 lane does it for LATENCY PLACEMENT — dflash2.zig:5120 'Convert all 47 per-row I8 linear matrices to Clip-MSE Affine Q4-G64 in ONE concurrent GPU CB' (~1.8 GB → ~1.0 GB), and the conversion is deliberately OFF the Request-1 critical path: prewarmQ4 (:6322) runs the compress as a prewarm job, never blocking first-token; the result cache is keyed on the full identity (DFlash2FastLmHeadCache.matches(handle, offset, rows, cols, is_q2), :5168/:5183) so a re-opened head reuses the compressed form without re-converting. Same load-time axis, the placement half (prewarm vs blocking) is the new fact beside THIS rule's unification law. Count-neutral.".to_string(),
            ref_shape: r"// NAIVE: serve the checkpoint's formats as shipped — every tensor
// keeps its native quant, so the runtime carries one decode kernel per
// format and every token's projection pass dispatches per-format.
enum Quant {
    Bf16(Vec<f32>),
    Q5K { scales: Vec<u8>, qs: Vec<u8> },
    Iq4Xs { scales: Vec<u8>, qs: Vec<u8> },
    Q8_0 { scales: Vec<f32>, qs: Vec<i8> },
}

struct Layer {
    q: Quant, k: Quant, v: Quant, rot: Quant, gate: Quant, o: Quant,
}

// per token: 6 projections × per-format kernels; the drafter head keeps
// its full-precision copy because the formats do not fuse.
fn project_token(layer: &Layer, x: &[f32]) -> Vec<f32> {
    let mut y = Vec::new();
    for t in [&layer.q, &layer.k, &layer.v, &layer.rot, &layer.gate, &layer.o] {
        match t {
            Quant::Bf16(w) => y.extend(matvec_f32(w, x)),
            Quant::Q8_0 { scales, qs } => y.extend(matvec_q8(scales, qs, x)),
            // ... one arm per format, one dispatch per arm
            _ => y.extend(matvec_other(t, x)),
        }
    }
    y
}".to_string(),
            opt_pattern: r"// OPTIMIZED: at LOAD, every dense projection repacks into ONE planar
// Q8_0 layout — lossless (the values round-trip exactly), the kernel
// set collapses to the planar matvec, and the six projections FUSE
// into one launch over the shared input.
struct PlanarQ8 {
    scales: Vec<f32>,  // plane 1: one scale per 32-value block
    qs: Vec<i8>,       // plane 2: the quant bytes, block-planar
}

fn repack_to_planar(q: &Quant) -> Option<PlanarQ8> {
    match q {
        // every source format dequantizes to its exact values, then
        // re-quantizes to planar Q8_0 with the round-trip asserted
        // lossless for that tensor (the gate: max|Δ| == 0 on the
        // dequantized view).
        Quant::Bf16(w) => planar_from_f32(w),
        Quant::Q8_0 { scales, qs } => Some(PlanarQ8 {
            scales: scales.clone(),
            qs: qs.clone(),
        }),
        _ => planar_from_generic(q),
    }
}

struct Layer {
    q: PlanarQ8, k: PlanarQ8, v: PlanarQ8, rot: PlanarQ8, gate: PlanarQ8, o: PlanarQ8,
}

fn project_token_fused(layer: &Layer, x: &[f32]) -> Vec<f32> {
    // ONE launch: q/k/v/rot read the same input through the SAME
    // planar kernel (wqkvrg shape); gate/o fuse the same way (wqrg).
    fused_qkvrg_matvec(
        [&layer.q, &layer.k, &layer.v, &layer.rot],
        x,
    )
}".to_string(),
        },
        // ── R4: the coalesced 128-bit store f16 dequant prefill ──
        KernelRule {
            rule_id: "coalesced-128-bit-store-f16-dequant-prefill".to_string(),
            gpu_concept: "The PREFILL-side dequant writes its FP16 output as coalesced uint4 (STG.E.128) — four FP16 values per store instruction, one lane one uint4, the write stream as wide as the read stream — instead of scalar FP16 stores. THE LAW: dequant kernels are symmetric streams (every weight byte read maps to a fixed FP16 output), so the OUTPUT side can be planned as exactly as the input side: decode in registers, pack 4 halves into a uint4 in register (the byte_perm/PRMT pair the source's decode uses), store once per quad. The win halves the store instruction count and keeps the write coalescing perfect (adjacent lanes write adjacent 8-byte pairs — the 128-bit store is the widest fully-coalesced form). THE OWNERSHIP DECISION (face-or-rule decided RULE at authoring per the plan): the corpus owns the LOAD-side faces (gpu_150's batch-wide-column-tile-actmax-scale-pass rides uint4 loads; the research's own note names the store side 'the open ownership question') and the zero-owner greps confirm it — the store-side coalescing law is NEW. THE CONSERVATIVE-DEFAULT POSTURE carries in-rule as the lossy-surface notes (not a demotion — the source's own cells are bit-identical): the fast IQ2_XXS/IQ2_S FP16 decode kernels ship opt-in (MAYA_PREFILL_FAST_DEQUANT=1) 'until their same-answers check has passed on every card family; by default ggml's path' — a bit-identity CLAIM still gated behind per-card-family verification, which is exactly the fleet's env-switch/lossy doctrine (the lossy-surface promotion rule's conservative pole: bit-identity proven on one family is not deployed-path proof on all). Regime: prefill/prompt-pass dequant kernels writing FP16 weight or activation tiles; any symmetric decode stream whose output width is a multiple of 8 bytes. ANTI-REGIMES: decode streams with data-dependent output shapes (the packed store needs a fixed quad); consumers reading the dequant output as scalars one-at-a-time (the wider store buys nothing); scattered outputs (no coalescing to win). ⛔ ADJUDICATIONS (T1): `batch-wide-column-tile-actmax-scale-pass` (gpu_150) — the LOAD-side uint4 arm (the trip-count agreement); THIS is the STORE-side twin — compose, the pair completes the symmetric-stream law; `decode-stream-no-cache-pollution`-class rules (gpu_07's weight-stream law) — the READ half of streaming dequant; compose. UPSTREAM: PRESENT at the pin (INKLING2-MINI.md:174 'Prefill uses coalesced uint4 (STG.E.128) FP16 decode kernels (decode_f16_iq256, decode_f16_iq4nl, decode_f16_q2_0)'; the opt-in posture 35e4e0d6 + SETTINGS.md:106), decision content, never a PR lead. NotBenchable-by-platform. Detector: none at landing. Fixture: b511_fixtures.rs f511_r4a-b (the packed-store twin's bit-identity + the store-count arithmetic). Plan 478 / Research 429 §Delta. Batch 511.".to_string(),
            ref_shape: r"// NAIVE: the prefill dequant writes one scalar FP16 per decoded
// weight — four store instructions and four separated halfword writes
// per uint4 the read side fetched.
fn decode_f16_scalar(qs: &[u8], scales: &[f32], out: &mut Vec<u16>) {
    for (blk, q) in qs.chunks(32).enumerate() {
        let d = scales[blk];
        for (i, &b) in q.iter().enumerate() {
            let lo = decode_nib(b, 0, d);
            let hi = decode_nib(b, 1, d);
            out.push(to_f16(lo)); // store 1
            out.push(to_f16(hi)); // store 2
        }
    }
}".to_string(),
            opt_pattern: r"// OPTIMIZED: decode into registers, pack the quad, store once —
// the write stream is uint4-wide and perfectly coalesced (lane i
// writes out[i*4..i*4+4]).
#[derive(Clone, Copy)]
#[repr(C)]
struct U4(pub u16, pub u16, pub u16, pub u16);

fn decode_f16_uint4(qs: &[u8], scales: &[f32], out: &mut [U4]) {
    for (blk, q) in qs.chunks(32).enumerate() {
        let d = scales[blk];
        for (quad, pair) in q.chunks(2).enumerate() {
            let lo0 = decode_nib(pair[0], 0, d);
            let hi0 = decode_nib(pair[0], 1, d);
            let lo1 = decode_nib(pair[1], 0, d);
            let hi1 = decode_nib(pair[1], 1, d);
            out[quad] = U4(to_f16(lo0), to_f16(hi0), to_f16(lo1), to_f16(hi1));
            // ONE 128-bit store per quad — 4x fewer stores, same bytes.
        }
    }
}".to_string(),
        },
        // ── R5: the mapped-host ring peer handoff (suggestion-only) ──
        KernelRule {
            rule_id: "mapped-host-ring-peer-handoff".to_string(),
            gpu_concept: "Hand a layer's visit between two GPUs through a RING IN HOST MEMORY BOTH CARDS MAP (cudaHostAlloc portable + mapped, cudaHostGetDevicePointer on both devices gives ONE host buffer visible from both device address spaces) instead of P2P copies or staged cudaMemcpy: GPU 0's kernel writes the payload (x rows + router log-weights) and the visit counter into its mapped view; GPU 1's kernel reads the same words through its own mapped view, woken by a cudaEvent recorded on the writer's stream (event-wake, never polling). THE RING LAW: kMailSlots slots rotate (slot = visit_counter % slot_count) so the writer never blocks on a slow reader — a slot is reusable once the reader has passed it, tracked by the visits' low 32 bits ('the visit that used the slot last is then visible as well — 0 only on the first turn'): each record carries the writer's visit number and the reader accepts records with number > last_seen, the wrap guarded (v - kMailSlots when v > kMailSlots). THE LAUNCH SHAPE: the mailboxes live in the SAME mapped buffer as the payload (one allocation, layout-recorded offsets), the error slot rides the ring too. THE LANE TWINS: the CPU-offload lane-parity mode's mailboxes use the same mapped-host mechanism (the CPU lane's mailboxes in mapped host memory) — one mechanism, two transport partners (GPU↔GPU and GPU↔CPU). Regime: dual-GPU inference handoffs where the driver's P2P is absent, broken, or slower than NVMe-class host round-trips; producer-consumer kernel pairs already event-synchronized. ANTI-REGIMES: single-GPU paths (no partner); P2P available and fast (the copy engines beat host memory); payloads larger than the ring (stream, don't ring); consumers that poll host memory from the CPU (the wake is a device event, the CPU is not the partner). ⛔ ADJUDICATIONS (T1): `output-buffer-rotation-pool` (gpu_18) + its B119 NCCL LL peer-exchange face — buffer-rotation RECEIVE-CREDIT for bandwidth-mode data planes; THIS is mapped-host SIGNALLING/handoff replacing P2P copies (the control-plane wake + slot-rotation law, not a bandwidth copy) — fresh axis, compose; gpu_111's custody-queue/device-work senses — unrelated. UPSTREAM: PRESENT at the pin (SETTINGS.md:2924 IK2_PEER_DIRECT_SIGNAL; ik2_main.cu:3683-3709 the alloc + dual device-pointer setup; two_send_mail :2923 the slot rotation + event wake; b1aabb88/86b6017f the commits), decision content, never a PR lead. SUGGESTION-ONLY NotBenchable-by-platform (the fleet has no dual-GPU ik2 deployment; the source's own 2x-V100 numbers are provenance). Detector: none at landing. Fixture: b511_fixtures.rs f511_r5a (the slot-rotation + wrap guard model). Plan 478 / Research 429 §Delta. Batch 511.".to_string(),
            ref_shape: r"// NAIVE: GPU 0 finishes the layer's visit and GPU 1 receives it
// through a staged copy chain — device-to-host, host-to-device, one
// cudaMemcpy per direction per layer, the CPU's copy engine the
// middleman, every handoff two API calls and two syncs.
fn layer_handoff_staged(payload: &[f32]) -> Vec<f32> {
    let mut host = vec![0.0f32; payload.len()];
    host.copy_from_slice(payload); // D2H
    // (the CPU in the middle: sync, then...)
    let mut gpu1_in = vec![0.0f32; payload.len()];
    gpu1_in.copy_from_slice(&host); // H2D
    gpu1_in
}".to_string(),
            opt_pattern: r"// OPTIMIZED: one mapped ring both devices see; the writer posts
// payload + visit number into the next slot, records an event, and
// the reader's stream waits on the event — zero copies through the
// CPU, zero polls.
const SLOTS: usize = 4;

struct Ring {
    payload: Vec<[f32; 4]>,   // SLOTS × payload words (mapped)
    visits: Vec<u64>,         // SLOTS × the writer's visit number
    last_seen: u64,           // the reader's high-water mark
    write_idx: usize,
}

impl Ring {
    fn send(&mut self, payload: &[f32; 4], visit: u64) {
        let s = (visit as usize) % SLOTS;
        self.payload[s] = *payload;
        self.visits[s] = visit; // the post IS the signal (mapped words)
        self.write_idx = s;
    }

    fn recv(&mut self) -> Option<&[f32; 4]> {
        let s = self.write_idx;
        let v = self.visits[s];
        // the wrap guard: accept only strictly-newer visits (the low
        // 32 bits wrap; a reused slot's stale record is older).
        if v > self.last_seen {
            self.last_seen = v;
            Some(&self.payload[s])
        } else {
            None // the event wake owns ordering; this is the belt
        }
    }
}".to_string(),
        },
    ]
}
