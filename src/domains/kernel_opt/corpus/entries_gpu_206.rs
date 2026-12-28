//! Batch 526 — the refract distill batch (`entries_gpu_206`; Plan 522;
//! Research 522 is the controlling record, verdict gate session `396a5eb4`
//! r1 AGREE with four amendments folded). Source: CerebralCoding/refract @
//! `45411d9185639475f4484611fa91a935e4c2c718` (Apache-2.0, Zig 0.17.1 +
//! Metal 4/MPP-NAX inference engine for Apple Silicon), T0 re-cloned and
//! tip==pin verified 2026-12-14; every quote byte-verified at the pin.
//! R1's keep-as-rule-on-G1 is PRE-COMMITTED at the verdict gate (the G2
//! near-tie expectation <= 1.05x is named in the rule; if the f32 synthetic
//! cannot exercise state re-reads at M <= 16, NotBenchable-by-platform is
//! recorded, never a tie reported as a measurement). R2/R3 are host-side
//! Metal-4 orchestration — NotBenchable-by-platform (the corpus's Metal
//! validators exercise shaders, not `MTLResidencySet` commit pacing).
//! Dedup re-verified at claim HEAD `a3e031ea` (zero owners on the state-side
//! verify-window axis, the cascade-arbitration axis, and the residency-commit
//! axis; the near hits adjudicated adjacent in-rule). R4's 256 MiB blit
//! chunking folds as R3's face (gate amendment 2). F1-F6 faces are
//! count-neutral riders on their owners (`gpu_04`, the B504 epilogue family,
//! the Issue-940 batched-parity family, `gpu_19`, `gpu_20` + the B493 uzu rider,
//! the B176 FWHT family). Fixture: `fixtures/b526_fixtures.rs`.
//!
//! Rules: `verify-window-state-single-read-register-resident` (the B lead,
//! `qwen38_gdn.metal` section 2b2), `cascade-drafter-min-yield-arbitration`
//! (drafter.zig :1596-1604 + `suffix_draft.zig`), and
//! `residency-set-dirty-flag-batched-commit` (bridge.m :30/:124-182/:812).

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        // == R1 — the verify-window state single-read ==
        KernelRule {
            rule_id: "verify-window-state-single-read-register-resident".to_string(),
            gpu_concept: r#"MECHANISM (the verify-window state single-read; category D — memory access, the state-side verify-window arm): a GDN (gated delta net) verify pass over M speculative tokens repeats per step the same physical access — read the recurrent state S_h, update it, write it back — and at M steps that is 2xM DRAM round-trips of a state every step also re-reads. The law: load S_h ONCE into per-thread registers before the step loop, keep all M steps' reads/updates/writes register-resident, and write state_out ONCE after the last step. THE SPECIMEN (CerebralCoding/refract @ 45411d91, Apache-2.0, kernels/qwen38_gdn.metal section 2b2 `qwen38_gdn_verify_pingpong_hd128_f32`): the kernel header pins the contract, verbatim (:553-556): "512 threads/head (16 SGs): reads `state_in` ONCE into `float s_reg[32]`, runs all `seq_len` steps in registers (zero DRAM S_h re-reads, zero WY padding/solve overhead), writes `state_out` ONCE, and fuses parallel Gated RMSNorm across all M tokens!" — the register ring does exactly that (s_reg loaded at :619-622, the per-step decay-then-delta update rides `s_reg[k] * decay` and `fma(K_c[t][r0 + k], delta_j, s_reg[k])` at :635-649, no DRAM touch inside the M loop), and the sibling decode kernel's header names the WIN SHAPE for the M=1 case the same law halves (:438): "Reads S_h ONCE into `float s_reg[32]` (halving state reads: 288 vs 432 MiB/tok across 48L)". TWO CONTRACTS ride along, both load-bearing: (1) PING-PONG vs IN-PLACE safety — "Safe both for ping-pong (`state_in != state_out`) and in-place (`state_in == state_out`)" (:556) because every thread reads only its own s_reg copy before any write lands, so a separate out buffer gives ZERO-BLIT rollback (the speculative window discarded by pointing at the untouched old state); (2) the EPILOGUE FUSION — the gated RMSNorm runs across all M tokens in the same kernel ("fuses parallel Gated RMSNorm across all M tokens", the section-2b2 path), so the M verify outputs never round-trip DRAM either. DEDUP: weight-side verify-window amortization is OWNED by gpu_04 (the B402 mlxfast weight-single-read verify-window family — F1 there is this source's measured instance); the STATE side — reading/updating the recurrent state once across the window — has no owner: gpu_08's journal-replay owns COMMIT replay, lithos-B223 owns commit-by-recompute, gpu_150-G's snapshot-per-position owns EARLY-EXIT, all adjacent axes. The bench posture is PRE-REGISTERED: the G2 cell (M=16 batched vs 16 serial M=1 steps) is expected NEAR-TIE <= 1.05x on our register-resident decode; KEEP-AS-RULE-ON-G1 IS PRE-COMMITTED (bit-identity vs the serial M-loop decides rule-hood, the bench never does); if the synthetic cannot produce a state re-read at all, record NotBenchable-by-platform, never a tie as a measurement. Suggestion-tier. Source: refract @ 45411d91 — qwen38_gdn.metal :553-556 (the contract), :619-649 (the register ring), :438 (the M=1 halving figure). Batch 526 / Research 522 / Plan 522. FACE (Batch 626, Plan 613 / Research 617 — the M=1 fused conv+GDN replay extension, count-neutral, refract @ 710fa4f3): THIS rule's register-resident verify window, taken deeper into the conv+GDN body — qwen38_gdn.metal:15765/:15808 replay_acc in the kernel params, :15821 kernel qwen38_gdn_conv_commit_replay_f32, :16119 'if (replay_acc == 0u)' gates the IN-REGISTER pending replay of accepted steps (dual-buffered staging, 2 steps/barrier round); batched per-slot ping-pong kernels m8/m17 (gdn_metal.zig:713/:727) and a single-dispatch conv_commit_replay; the host side carries max_slot_m < 2 || > 17 refusal (:1337-1341). Same seam as THIS rule (state read once into registers), the accepted-step replay fused beside it. Count-neutral."#.to_string(),
            ref_shape: r"// naive: a verify pass over M speculative steps round-trips the
// recurrent state to DRAM every step -- 2*M accesses of the same
// buffer, M of them re-reads of what step t-1 just wrote.
fn verify_naive(state: &mut [f32], steps: &[Step]) -> Vec<f32> {
    let mut outs = Vec::with_capacity(steps.len());
    for step in steps {
        for k in 0..state.len() {
            state[k] = state[k] * step.decay[k] + step.delta[k];
        }
        outs.push(step.read(state)); // reads DRAM state again
    }
    outs
}
".to_string(),
            opt_pattern: r"// optimized: the whole M-step window is register-resident -- the
// state is loaded ONCE, every step reads/writes the registers, and
// state_out is stored ONCE (ping-pong out buffer => zero-blit rollback).
fn verify_window(state_in: &[f32], steps: &[Step]) -> (Vec<f32>, Vec<f32>) {
    let mut s_reg = state_in.to_vec(); // the ONE load (device: registers)
    let mut outs = Vec::with_capacity(steps.len());
    for step in steps {
        for k in 0..s_reg.len() {
            s_reg[k] = s_reg[k].mul_add(step.delta[k], s_reg[k] * step.decay[k]);
        }
        outs.push(step.project(&s_reg)); // register operand
    }
    (outs, s_reg) // the ONE store; dropping `outs` rolls the window back
}
".to_string(),
        },
        // == R2 — the cascade drafter's min-yield arbitration ==
        KernelRule {
            rule_id: "cascade-drafter-min-yield-arbitration".to_string(),
            gpu_concept: r#"MECHANISM (the cascade drafter's min-yield arbitration; category E — host orchestration around the GPU, the draft-supply axis): speculative decoding with TWO drafters of different cost classes — a model-free suffix drafter (n-gram continuation over accepted text, near-zero marginal cost) and a trained block-diffusion drafter (DFlash-2, real per-step model cost) — needs a per-step ARBITER, and the arbiter's unit of decision is the PROPOSED LENGTH, not a confidence score: the free drafter proposes first, and the trained drafter runs the step ONLY when the free proposal falls below the minimum-yield gate. THE SPECIMEN (CerebralCoding/refract @ 45411d91, Apache-2.0, src/qwen38/drafter.zig the `.cascade` arm): the gate is one conjunction, verbatim (:1602): "if (prop.shouldUse() and prop.len >= c.min_suffix_draft)" — a free proposal shorter than `min_suffix_draft` (pinned `min_suffix_draft: usize = 2` at :1158, clamped up by the suffix drafter's own `min_draft`: `const min_suf = @max(c.min_suffix_draft, c.suffix.config.min_draft)` :1597, and the proposal never even generated when the remaining budget cannot supply it) hands the step to the trained drafter's ingest-and-draft path (:1604-1627); an accepted proposal skips the trained model ENTIRELY that step. THE ADAPTIVE HALF lives in the suffix drafter's own stats (src/generation/suffix_draft.zig): an acceptance-rate EMA with a hard floor — `min_hit_rate: f32 = 0.25` (:38, validated at :56) — below which the drafter TIGHTENS ITS OWN BAR, verbatim (:553-557): "if (self.stats.ema_accept_rate < self.config.min_hit_rate)" raises `effective_min_match` (the continuation length it will vouch for), and a run of total misses compounds it ("consecutive_zero_accepts >= 2" adds up to 3 more, :556-557) — the free drafter asks for LESS trust exactly when its acceptance history says it deserves less, so the arbitration degrades toward the trained drafter smoothly instead of oscillating. A confidence floor guards the gate itself (`min_confidence: f32 = 0.55`, :36). DEDUP: the closest family is the mlx-serve specdec-gate trio (B398 — `specdec-gate-sticky-decline-tail-match-re-enable`, `-metric-normalized-by-drafts-per-round`, `-threshold-arch-normalized`): ALL are single-drafter enable/decline hysteresis on one draft stream; the CASCADE ARBITRATION between a free and a trained drafter on the per-step proposal-length gate, plus the EMA-tightens-the-proposal-bar axis, has no owner — compose-cite, never merge. Distinct from trained-drafter acceptance gates (gpu_161 family — THAT owns gates over one drafter's output, THIS the two-drafter supply decision). NotBenchable-by-platform (the decision is a host-side per-step predicate over drafter internals; no corpus validator constructs a two-drafter cascade). Suggestion-tier. Source: refract @ 45411d91 — drafter.zig :1158 (the pin), :1596-1604 (the gate), suffix_draft.zig :36-38 (the floors), :553-559 (the EMA tightening). Batch 526 / Research 522 / Plan 522. FACE (Batch 626, Plan 613 / Research 617 — the arbitration floor re-instantiated on the MTP track, count-neutral, refract @ 710fa4f3): THIS rule's min-yield arbitration floor, now beside a qwen3.8 MTP controller whose SUBSTRATE is byte-unchanged — q38p_backend.zig:103 the rate pick '(1.0 + cum_accept) / (base_overhead + Q38_VERIFY_STEP_TIME_MS[k])' (cum_accept EMA-fed at :95-101), NOVEL_SKIP_STREAK_THRESHOLD = 3 (:119 — the research slate's 4 was wrong at the pin), mtp_cur_k = 6 (:142, 4 when unsynced :207); the measured step-time tables re-tuned (slope ~0.32 ms/token vs the old ~0.6) and adaptiveMtpMinSuffix carries an EMA floor 3..5. The arbitration claim: the cascade block and suffix_draft.zig are EMPTY diffs at the delta pin — the floor itself moved nowhere; the MTP track re-instantiates the same min-yield arbitration for its own track. gpu_124/gpu_204/gpu_161's measured-cost family owns the table-driven half. Count-neutral."#.to_string(),
            ref_shape: r"// naive: run BOTH drafters every step and merge -- the trained
// drafter's cost is paid even when the free drafter had a good step.
fn draft_step(cascade: &Cascade, tok: u32) -> Vec<u32> {
    let free = cascade.suffix.propose(MAX_K); // always proposed
    let trained = cascade.dflash2.draft_step(tok); // always paid
    if free.len() >= trained.len() { free } else { trained }
}
".to_string(),
            opt_pattern: r"// optimized: the free drafter's proposal LENGTH is the arbiter --
// short-or-missing proposal hands JUST that step to the trained model;
// the free drafter tightens its own bar as its acceptance EMA decays.
fn draft_step(cascade: &Cascade, tok: u32) -> Vec<u32> {
    let free = if cascade.remaining_budget() >= cascade.min_suffix_draft {
        cascade.suffix.propose(cascade.remaining_budget())
    } else {
        Proposal::default() // too little budget to ever clear the gate
    };
    if free.should_use() && free.len() >= cascade.min_suffix_draft {
        cascade.stats.suffix_hits += 1;
        free.tokens() // trained drafter skipped this step entirely
    } else {
        if cascade.stats.ema_accept_rate < MIN_HIT_RATE {
            cascade.tighten_effective_min_match(); // ask for less trust
        }
        cascade.dflash2.ingest_and_draft_step(tok) // the paid path
    }
}
".to_string(),
        },

        // == R3 — the residency-set dirty-flag batched commit ==
        KernelRule {
            rule_id: "residency-set-dirty-flag-batched-commit".to_string(),
            gpu_concept: r#"MECHANISM (the residency-set dirty-flag batched commit; category E — host orchestration around the GPU, the Metal-4 residency axis): Metal 4's MTLResidencySet replacements (`addAllocation`/`removeAllocation`) are cheap bookkeeping, but `commit` is the driver transition — and a host loop that commits per buffer (allocation-heavy inference: per-tensor scratch, per-layer weights, per-session KV) pays N driver transitions for one logical residency epoch. The law: accumulate mutations behind a dirty flag and commit ONCE at the next encode boundary, with the deferred-removal path — the only correctness-sensitive half — drained under the device lock and the actual memory release OUTSIDE it so the lock never covers deallocation work. THE SPECIMEN (CerebralCoding/refract @ 45411d91, Apache-2.0, src/metal/bridge.m): the flag is one bool beside the set (`bool residency_dirty;` :30); adds set it (`[rset addAllocation:alloc]; residency_dirty = true;` :163-171), and the flush is the guarded single commit, verbatim (:124-130): "if (dev_box->rset != nil && dev_box->residency_dirty) { [dev_box->rset commit]; residency_dirty = false; pending_removes = 0; }" — flushed at the encode boundary before submission (:1553, the submit path) and at queue teardown (:735); buffer creation adds WITHOUT committing (:766) so a burst of N allocations costs ONE commit at the next encode. THE DEFERRED HALF is the correctness load: a free of a buffer whose command buffer may still be queued cannot drop residency immediately — those frees go to an overflow list, the buffer STAYS RESIDENT until the device goes idle, then the drain removes them all and commits under the lock (:142-148: "[rset removeAllocation:b] ... [rset commit]; residency_dirty = false") while the CFRelease runs AFTER the lock is dropped (:151-158 — the unlock precedes the autoreleasepool release), and the idle point is the active-command counter hitting zero (:184-203: `dev_box_decrement_active_cmd_n` drains deferred when `active_cmd_count == 0`). The immediate-remove path BUDGETS its commits: pending removes batch to 64 or 1 MiB before forcing the flush (:813-816: "if (dev_box->pending_removes >= 64 || alloc_sz >= (1ULL << 20))" flush), so steady-state churn never commits per free. THE R4 FACE (gate amendment 2, folded here — the same host-side Metal resource-batching axis): `encode_blit_copy_chunks` caps each blit at 256 MiB and loops (:1447-1455: "const uint64_t max_chunk = 256ULL * 1024ULL * 1024ULL;" + the while loop) — large resource operations batch into bounded units on the same orchestration surface. DEDUP: gpu_20's residency law (B107-class `tensor-op-strided-device-operand-binding`) owns BINDING-BY-RESIDENCY (what is resident when a kernel runs), NOT commit amortization — distinct axis; the B507 fail-closed page-pool owns VMremap flushes (virtual-memory mapping, not residency sets); no owner on dirty-batched residency commits. NotBenchable-by-platform (commit pacing is driver-internal; no corpus validator observes MTLResidencySet transitions). Suggestion-tier. Source: refract @ 45411d91 — bridge.m :30 (the flag), :124-130 (the flush), :142-158 (the drain + the release-outside-the-lock), :184-203 (the idle point), :766 (add-no-commit), :813-816 (the remove budget), :1447-1455 (the R4 face). Batch 526 / Research 522 / Plan 522. FACE (Batch 626, Plan 613 / Research 617 — the atomic dirty-flag + Metal-4 batched-commit extension, count-neutral, refract @ 710fa4f3): THIS rule's dirty-flag batched commit hardened at the bridge layer — src/metal/bridge.m:23 'typedef void (*RefractQueueCommitFn)(__unsafe_unretained id, SEL, const id<MTL4CommandBuffer> __unsafe_unretained *, NSUInteger);' (the Metal-4 batched commit IMP taking a count), :37 '_Atomic bool residency_dirty;' + :38 '_Atomic bool has_deferred_bufs;' + :40 '_Atomic uint32_t active_cmd_count;' (the bool flag → acquire/release atomics), :114 the commit_fn slot + :698 the wiring — the residency flush now rides the queue-commit path itself (flush at the same boundary the batch commits), the flag's cross-thread reads are acquire/release rather than relaxed. Count-neutral."#.to_string(),
            ref_shape: r"// naive: commit residency on every mutation -- N allocations in a
// model load pay N driver transitions, and frees drop residency
// (and release memory) while the buffer's command buffer is in flight.
fn alloc_scratch(dev: &Device, len: usize) -> Buffer {
    let buf = dev.new_buffer(len);
    dev.residency_set.add(&buf);
    dev.residency_set.commit(); // per-buffer driver transition
    buf
}
fn free_scratch(dev: &Device, buf: Buffer) {
    dev.residency_set.remove(&buf);
    dev.residency_set.commit();
    drop(buf); // in-flight dispatch may still read it
}
".to_string(),
            opt_pattern: r"// optimized: mutations ride a dirty flag; ONE commit at the encode
// boundary; frees defer to the idle point, drain+commit under the
// lock, release the memory OUTSIDE it, and churn batches to a budget.
fn alloc_scratch(dev: &mut Device, len: usize) -> Buffer {
    let buf = dev.new_buffer(len);
    dev.residency_set.add(&buf); // no commit: the dirty flag only
    buf
}
fn encode_and_flush(dev: &mut Device, work: impl FnOnce()) {
    work();
    if dev.residency_dirty {
        dev.residency_set.commit(); // the ONE transition per epoch
        dev.residency_dirty = false;
    }
}
fn free_scratch(dev: &mut Device, buf: Buffer) {
    dev.deferred.push(buf); // stays resident until the idle point
    dev.pending_removes += 1;
    if dev.pending_removes >= 64 {
        dev.flush_residency(); // budgeted, not per-free
    }
}
fn on_all_commands_complete(dev: &mut Device) {
    let drained: Vec<Buffer> = dev.take_deferred();
    {
        let _guard = dev.lock();
        for b in &drained {
            dev.residency_set.remove(b);
        }
        dev.residency_set.commit();
        dev.residency_dirty = false;
    } // the lock drops BEFORE the releases run
    for b in drained {
        drop(b);
    }
}
".to_string(),
        },
    ]
}
