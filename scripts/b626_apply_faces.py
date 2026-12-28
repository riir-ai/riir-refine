#!/usr/bin/env python3
"""Batch 626 face-fold applier — inserts the 16 count-neutral face paragraphs
into their owner rules' gpu_concept strings (Plan 613 / Research 617).
Each face text is quote-safe for BOTH raw and escaped Rust strings
(no double quotes, no backslashes)."""
import os, sys

BASE = "src/domains/kernel_opt/corpus"
SEC = "src/domains/sec/corpus"

FACES = {
    ("entries_gpu_222", "indirect-dispatch-gate-stops-draft-chain-device-side"):
        " FACE (Batch 626, Plan 613 / Research 617 — the in-kernel EV cost-model predicate, count-neutral, CerebralCoding/refract @ 710fa4f3 Apache-2.0, quotes byte-verified at the pin 2026-12-28): beside THIS rule's device-side gate plumbing (which STOPS a chain and zeroes dead grids), the qwen3.8 MTP gate carries the V2 cost model IN-KERNEL — the keep/stop decision prices the next draft step's expected value directly: next_cum·p_next·cur_total_ms <= (1+acc)·delta_ms (qwen38_gdn.metal:12159-12173, the gated_v2 kernel qwen38_rescore_sort_sample_mtp_gated_v2_f32 at :12004; MtpGateV2Config at src/qwen38/drafter.zig:323) — a concentration-ladder n_eff (0.88→0.38 across steps) × EMA accepted rate × per-step decay feeds p_next, next_verify_delta_ms is the marginal verify latency (+1 draft token), and the gate stops when the marginal expected value of one more draft token goes negative; greedy sampling keeps the V1 threshold gating (min_cum_prob) unchanged. The gate is the same device-side no-host-round-trip law at the POLICY layer: the predicate runs inside the rescore kernel's simd-uniform epilogue and writes ctrl_buf — the host reads nothing per step. Count-neutral."
        " FACE 2 (Batch 626, same plan — the hardware IndirectGate dispatch plumbing, engine #2 of THIS rule's law, count-neutral): the gate side (which dead steps' indirect grids get zeroed) moved INTO the Metal pipeline layer itself — src/metal/pipeline.zig:293-302 ComputeEncoder.setIndirectGate arms a shared u32[4]-slot grid buffer (slots_ptr [*][4]u32, start_slot + max_slots bounds-checked, error.PrivateBufferNotCpuAccessible on a non-CPU-accessible buffer), and the gate kernel zeroes dead steps' grids in one simd-strided pass (qwen38_gdn.metal:12186-12193: device uint4* ind4; start_slot = (step_idx+1)*slots_per_step; ind4[s] = uint4(0u, 0u, 0u, 0u)) — the stopped chain's later steps dispatch ZERO threadgroups through the same indirect args the live steps share, no host round trip, no second buffer. THIS rule's law instantiated on a second engine's plumbing; the u32[4] grid-slot shape is the new fact. Count-neutral.",

    ("entries_gpu_52", "argmax-epilogue-replaces-output-materialization"):
        " FACE (Batch 626, Plan 613 / Research 617 — the ZERO-logits-DRAM greedy-verify head, count-neutral, refract @ 710fa4f3): THIS rule's argmax-at-the-source law taken to the verify head — qwen38_gdn.metal:10907-10909: '3. Fused Split-K Per-Row INT8 LM Head + Batched Argmax (ZERO logits DRAM!) Eliminates 16-64 MiB logits write + barrier + 16-64 MiB read on every greedy verify!' (kernel qwen38_lm_head_argmax_nax_f16_stage1; small-M twin at :11062; dispatch gdn_fast_dispatch.zig:3192 keys m>=17&&m<=64 on the SR stage-1) — the lm-head projection and the batched argmax fuse so no logits tensor ever exists: M=17..64 twin sweeps share 32-col tiles off one weight read, and the muse twin carries the same law (muse_glimmer.metal:5265: 'Eliminates 26 MB (M=16) .. 103 MB (M=64) of logits DRAM write+read!'). Count-neutral (the family's zero-materialization pole, second engine).",

    ("entries_gpu_163", "verify-window-weight-load-amortization-exact"):
        " FACE (Batch 626, Plan 613 / Research 617 — the M=17..64 single-read static-tile SR arm, the WEIGHTS-side sibling of THIS rule's exactness contract, count-neutral, refract @ 710fa4f3): where THIS rule shares ONE weight read across k speculative positions per row with per-row exact accumulators, the qwen3.8 verify head does the same at the TILE level — qwen38_gdn.metal:12201-12208: '24. Single-Read M=17..64 Static-Slice BLOCK_K=128 Split-K W8A8-PC NAX — 32x32 (4 SGs = 4 K-splits, 16 KiB SRAM) for M=17..32 — 64x32 (8 SGs = 2 M-halves x 4 K-splits, 32 KiB SRAM) for M=33..64 — Reads all 28.88 GiB weights ONCE instead of 2x-3x across x2..x8 batching!' (kernels qwen38_w8a8_pc_sr_32x32_sg4_f32 :12657 / qwen38_w8a8_pc_sr_64x32_sg8_f32 :12675; admission hybrid_photon.zig:3479-3483 useSingleReadW8A8Pc: m>=17 && m<=64 && (k%128)==0 && hasW8A8PcSingleRead; Q38W8A8SrParams.flags bit 1 = x_padded = alignUp(m, 32/64) at :12217). The in-source comment inconsistency is carried, never resolved: the 64x32 kernel's comment claims '0 B SRAM' (:12673) while the wave-2 header (:12205) prices 32 KiB and the body stages a 16 KiB tg_partials — tile-size/SRAM claims from that comment block are unverified. Count-neutral.",

    ("entries_gpu_158", "certified-prefilter-omission-bound-escalate-exact"):
        " FACE (Batch 626, Plan 613 / Research 617 — the uncertified-contrast THIRD instance, count-neutral, refract @ 710fa4f3): the exact contrast THIS rule's certificate exists to refuse, now on a third engine — the qwen3.8 DFlash-2 drafter's selector runs a 2-bit coarse G64 NAX prefilter → Split-V Top-32 → EXACT HINT8 rescore of the surviving 32 candidates (qwen38_dflash2.metal:3555-3556 '11d. Coarse-2 (Q2-G64) Bank-Conflict-Free 16 KiB 8-SG Split-K NAX Matmul'; dispatch dflash2.zig:7889-7893 'compressed Q2/Q4 NAX prefilter + exact I8 Top-32 rescore'; qwen4 twin session.zig:7831 'Fast 2-bit coarse lm_head (159 MB, ~0.29 ms) -> Split-V Top-32 -> Exact HINT8 rescore (~0.015 ms)') — recall is preserved by the exact rescore over the coarse pass's survivors, and the head carries NO omission bound: nothing certifies the coarse prefilter cannot drop a true top-1 outside the top-32 — precisely the uncertified shortlist shape whose refusal (escalate-exact or refuse) is THIS rule's whole point. The TurboNAX face is instance one, HKV fixed-budget the negative, this the third. Count-neutral.",

    ("entries_gpu_197", "load-time-quant-format-unification"):
        " FACE (Batch 626, Plan 613 / Research 617 — the load-time quant-format UNIFY-and-PREWARM pole, count-neutral, refract @ 710fa4f3): THIS rule unifies quant formats at load for the KERNEL SET; the DFlash-2 lane does it for LATENCY PLACEMENT — dflash2.zig:5120 'Convert all 47 per-row I8 linear matrices to Clip-MSE Affine Q4-G64 in ONE concurrent GPU CB' (~1.8 GB → ~1.0 GB), and the conversion is deliberately OFF the Request-1 critical path: prewarmQ4 (:6322) runs the compress as a prewarm job, never blocking first-token; the result cache is keyed on the full identity (DFlash2FastLmHeadCache.matches(handle, offset, rows, cols, is_q2), :5168/:5183) so a re-opened head reuses the compressed form without re-converting. Same load-time axis, the placement half (prewarm vs blocking) is the new fact beside THIS rule's unification law. Count-neutral.",

    ("entries_gpu_192", "topk-merge-bitonic-replaces-quadratic-ranking"):
        " FACE (Batch 626, Plan 613 / Research 617 — the fused-stats bitonic, the Issue-940 tie-rule instance, count-neutral, refract @ 710fa4f3): the qwen3.8 decode head merges THIS rule's bitonic top-k with the FULL-VOCAB stats in the SAME reduction — qwen38_gdn.metal:9209 q38_bitonic_sort_256 (in-threadgroup, K capped 64→128), :9550 qwen38_topk_splitv_stats_stage1_f32 whose header names the fusion ('Split-V GPU Top-K + Full-Vocab sum_exp(inv_temp * (z - max_z))'), penalties applied GPU-side; barriers only at j>=64/k>64, simdgroup_barrier below. The tie rule is pinned first-index, verbatim :9226: 'const bool v1_better = (v1 > v0) || (v1 == v0 && id1 < id0);' — the Issue-940 first-index face, load-bearing because the consumer reads the sorted order. The host twin (hybrid_photon.zig:3906-3908: 'Single-token decode with GPU Bitonic Split-V Top-K + full-vocab sum_exp (and optional GPU penalties). Eliminates ~1 MB/step CPU FP32 logit scans on non-greedy single-stream decode!'). Count-neutral.",

    ("entries_gpu_148", "counting-sort-route-permute-one-kernel"):
        " FACE (Batch 626, Plan 613 / Research 617 — the fused TopK+bucket-sort+worklist pole, count-neutral, refract @ 710fa4f3): THIS rule's one-kernel counting-sort route permute at batched-verify scale — qwen4_moe.metal:12841: 'Eliminates 40 moe_router_topk dispatches + 40 global barriers per batched verify step!' (kernel qwen4_moe_router_topk_bucket_sort_sparse :12843; the multi-TG ladder hist qwen4_moe_bucket_hist_multi :12594 → prefix :12629 → scatter :12808 → indirect dispatch args + worklist; dispatch session.zig:15392-15400 encodeMoeRouterTopkBucketSortSparse 'Fused TopK + Bucket-Sort (+ sparse indirect args)'; a single-TG fused arm exists for E<=256, K<=32). Where THIS rule permutes one launch's route, this face removes 40 launches + 40 barriers per verify step (155→233 kernels in the file across the wave). Count-neutral.",

    ("entries_gpu_117", "splitk-tier-ladder-per-tier-ceiling-min-partition-inputs"):
        " FACE (Batch 626, Plan 613 / Research 617 — the K-divisibility SG-count dial, count-neutral, refract @ 710fa4f3): the muse lane picks the SG count by K's divisibility and pays the SRAM halving for TG residency — muse_glimmer.metal:3327-3330: '3b2. Balanced BLOCK_K=128, NUM_SGS=4 (8 KiB SRAM) Narrow W8A8 NAX GEMM for Muse — Eliminates 25% 8-SG Split-K imbalance on Muse K=6656 (52/4=13), K=19968 (156/4=39), and K=4096 (32/4=8), while doubling TG residency (8 KiB vs 16 KiB SRAM)!' (kernels narrow_stacked4_bk128_sg4 :3475, narrow_16x32_bk64_sg8 :4057; the M=33..64 zero-SRAM arm :4365; measured Muse imbalance −25% on K=6656/19968/4096). The K-ragged class routes to the SG4 ladder rung instead of paying a ragged 8-SG split; entries_172's occupancy-derived smem-fit loop is the search-side sibling. Count-neutral.",

    ("entries_gpu_19", "prefix-reuse-key-must-mirror-the-restore-predicate"):
        " FACE (Batch 626, Plan 613 / Research 617 — the 8-slot self-contained checkpoint, count-neutral, refract @ 710fa4f3): THIS rule's restore-predicate mirror taken to slot capacity and state coverage — qwen4/session.zig:40 'pub const MAX_PREFIX_CHECKPOINTS: usize = 8;' (was 4 at the first-visit pin) and :869 'has_qsa_kv: bool = false,' — each checkpoint is SELF-CONTAINED (KV snapshot + DFlash-2 checkpoint + header tokens + cached per-step top-64/argmax rows) with a block-sparse QSA state half (has_qsa_kv) whose absence invalidates the slot (:2145 'if (!ck.has_qsa_kv) ck.valid = false;'), a SWA rollback slack (SNAP_SWA_ROLLBACK_SLACK=256, muse_backend.zig:1615), and exact reuse gated to greedy/unseeded sampling only. The restore predicate mirrors the checkpoint's own state coverage — exactly THIS rule's mirror law at a second engine. Count-neutral.",

    ("entries_gpu_161", "measured-round-cost-spec-controller"):
        " FACE (Batch 626, Plan 613 / Research 617 — the closed-form K* selector over a MEASURED table, count-neutral, refract @ 710fa4f3): THIS rule's measured-round-cost law as a CLOSED FORM — muse_backend.zig:228: 'for Muse Glimmer 1.5 DFlash-2, maximizing (1 + E[A(k)]) / (draft_ms + ctx_ms + T_verify(1 + k))' over MUSE_VERIFY_STEP_TIME_MS[0..15] = [16]f64 measured at :219 (47.0…50.30 ms, the source's own measured table, config-labeled) — K* = argmax over the table with a bounded best_rate seed at k=0 (:235/:245). The measured table IS the cost model input (no runtime re-measure loop); gpu_204's timed-posture reading and gpu_124's round-cost controller are the runtime-measure siblings. Count-neutral.",

    ("entries_gpu_206", "cascade-drafter-min-yield-arbitration"):
        " FACE (Batch 626, Plan 613 / Research 617 — the arbitration floor re-instantiated on the MTP track, count-neutral, refract @ 710fa4f3): THIS rule's min-yield arbitration floor, now beside a qwen3.8 MTP controller whose SUBSTRATE is byte-unchanged — q38p_backend.zig:103 the rate pick '(1.0 + cum_accept) / (base_overhead + Q38_VERIFY_STEP_TIME_MS[k])' (cum_accept EMA-fed at :95-101), NOVEL_SKIP_STREAK_THRESHOLD = 3 (:119 — the research slate's 4 was wrong at the pin), mtp_cur_k = 6 (:142, 4 when unsynced :207); the measured step-time tables re-tuned (slope ~0.32 ms/token vs the old ~0.6) and adaptiveMtpMinSuffix carries an EMA floor 3..5. The arbitration claim: the cascade block and suffix_draft.zig are EMPTY diffs at the delta pin — the floor itself moved nowhere; the MTP track re-instantiates the same min-yield arbitration for its own track. gpu_124/gpu_204/gpu_161's measured-cost family owns the table-driven half. Count-neutral.",

    ("entries_gpu_206", "verify-window-state-single-read-register-resident"):
        " FACE (Batch 626, Plan 613 / Research 617 — the M=1 fused conv+GDN replay extension, count-neutral, refract @ 710fa4f3): THIS rule's register-resident verify window, taken deeper into the conv+GDN body — qwen38_gdn.metal:15765/:15808 replay_acc in the kernel params, :15821 kernel qwen38_gdn_conv_commit_replay_f32, :16119 'if (replay_acc == 0u)' gates the IN-REGISTER pending replay of accepted steps (dual-buffered staging, 2 steps/barrier round); batched per-slot ping-pong kernels m8/m17 (gdn_metal.zig:713/:727) and a single-dispatch conv_commit_replay; the host side carries max_slot_m < 2 || > 17 refusal (:1337-1341). Same seam as THIS rule (state read once into registers), the accepted-step replay fused beside it. Count-neutral.",

    ("entries_gpu_206", "residency-set-dirty-flag-batched-commit"):
        " FACE (Batch 626, Plan 613 / Research 617 — the atomic dirty-flag + Metal-4 batched-commit extension, count-neutral, refract @ 710fa4f3): THIS rule's dirty-flag batched commit hardened at the bridge layer — src/metal/bridge.m:23 'typedef void (*RefractQueueCommitFn)(__unsafe_unretained id, SEL, const id<MTL4CommandBuffer> __unsafe_unretained *, NSUInteger);' (the Metal-4 batched commit IMP taking a count), :37 '_Atomic bool residency_dirty;' + :38 '_Atomic bool has_deferred_bufs;' + :40 '_Atomic uint32_t active_cmd_count;' (the bool flag → acquire/release atomics), :114 the commit_fn slot + :698 the wiring — the residency flush now rides the queue-commit path itself (flush at the same boundary the batch commits), the flag's cross-thread reads are acquire/release rather than relaxed. Count-neutral.",

    ("entries_gpu_176", "two-pass-fused-multi-reduction-logits-sampler"):
        " FACE (Batch 626, Plan 613 / Research 617 — the exact-sum spill extractor, count-neutral, refract @ 710fa4f3): the sampler reuse pole of THIS rule's multi-reduction family — speculative.zig:1012-1020: 'Fast 1-pass SIMD top_p spill extractor reusing GPU-computed max_logit (topk_vals[0]), finiteness flag ((flag & 1) == 0), and exact full-vocab full_sum_exp. Eliminates Pass 1 finiteness/argmax scan and all tail @exp() evaluations when top_p < 1.0 spills past TOPK_SPLITV_MAX_K (64). Returns false if even a 10-nat band does not cover top_p * full_sum_exp (caller falls back to full extractFilteredSupport).' — the exactness gate before trust is the excluded-sumexp complement law's consumer discipline (sec entries_04): a computed full_sum_exp is trusted only inside its exactness band, and an honest false falls back to the full pass. The reusable scratch replaces ~6 MB/step dense f64 allocs. Count-neutral.",

    ("entries_gpu_174", "compute-to-compute-narrow-barrier-transfer-guarded"):
        " FACE (Batch 626, Plan 613 / Research 617 — the storage-split barrier kill, count-neutral, refract @ 710fa4f3): THIS rule's narrow-barrier scope at the STORAGE layer — qwen38_gdn.metal:7992-8000 the SdpaHd256Gqa32NaxShared union: 'float s_nax[32][16]; // 2,048 B (separate from p_nax -> kills 1 barrier/tile!)' and 'uint rs_sg[8]; // 32 B (zero-barrier skip-rescale flag for interior tiles!)' — the old pin held s+p in ONE 26,880 B union whose every-tile handoff paid a barrier; the split gives each plane its own slot so the rescale-skip flag rides simd-uniform state with zero barriers on interior tiles. One fewer barrier per tile inside the same narrow compute-to-compute scope THIS rule admits. Count-neutral.",

    (SEC_PATH := None, None): None,  # placeholder removed below
}

SEC_FACE = (
    # F13's alternate home is NOT used — the face folds on gpu_176 (kernel family).
    None,
)

def insert_face(path: str, rule_id: str, face: str) -> bool:
    src = open(path, encoding="utf-8").read()
    rid_anchor = 'rule_id: "%s"' % rule_id
    i = src.find(rid_anchor)
    if i < 0:
        print("MISS rule_id in %s: %s" % (path, rule_id))
        return False
    # the gpu_concept for THIS rule: the first gpu_concept after the rule_id
    g = src.find("gpu_concept:", i)
    if g < 0:
        print("MISS gpu_concept for %s in %s" % (rule_id, path))
        return False
    # find the string start after 'gpu_concept: '
    s = src.find(":", g) + 1
    while src[s] in " \t\n":
        s += 1
    if src.startswith('r#"', s):
        close = src.find('"#', s + 3)
        insert_at = close
    elif src.startswith('r"', s):
        close = src.find('"', s + 2)
        insert_at = close
    elif src[s] == '"':
        # escaped string: scan respecting \" escapes
        j = s + 1
        while True:
            c = src[j]
            if c == "\\":
                j += 2
                continue
            if c == '"':
                break
            j += 1
        insert_at = j
    else:
        print("UNKNOWN string form at %s:%d" % (path, s))
        return False
    if face in src[max(0, s - 200):insert_at + len(face)]:
        print("ALREADY present: %s :: %s" % (path, rule_id))
        return True
    new = src[:insert_at] + face + src[insert_at:]
    open(path, "w", encoding="utf-8").write(new)
    print("OK: %s :: %s" % (os.path.basename(path), rule_id))
    return True

def main():
    ok = 0
    total = 0
    for (fname, rule_id), face in FACES.items():
        if fname is None or face is None:
            continue
        sub = SEC if fname.startswith("entries_0") and not fname.startswith("entries_gpu") else BASE
        path = os.path.join(sub, fname + ".rs")
        total += 1
        if insert_face(path, rule_id, face):
            ok += 1
    print("done: %d/%d" % (ok, total))

if __name__ == "__main__":
    main()
