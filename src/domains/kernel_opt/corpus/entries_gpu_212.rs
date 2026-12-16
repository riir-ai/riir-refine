//! Batch 543 — the omlx #6203 sampled-batch verify delta (`entries_gpu_212`;
//! Plan 521; Research 521 is the controlling record, delta verdict gate session
//! `f29145fb-1a69-432e-b578-bef880113f60` r1 REVISE → r2 AGREE — MARGINAL→B− corpus
//! delta, faces-only pre-registered as an allowed outcome, PROCEDURE NO, the SEVENTH
//! omlx engagement). Source: github.com/jundot/omlx PR #6203 "perf(speculative):
//! vectorize sampled draft verification across the requests of a batch" (author
//! bleugreen) — MERGED 2026-12-14T04:09:36Z into main (base `134e231b`, content
//! `978fffb5`, merge `63e3e6d9`); pin `63e3e6d9c105143d2c887dfa2c723e6ba6561634`;
//! Apache-2.0 verified in-tree at the pin. T0 fresh shallow clone 2026-12-14
//! (Omlx@m3): HEAD == pin EXACT, every Research-521 row verified, THREE note
//! corrections carried (the router's 4th param is `draft_accept_lps_list` —
//! `draft_qs` is the caller's local name in `fused_batch.py:433`; `lp_all` lives at
//! the CONSUMER `fused_batch.py:434/:460/:461`, not in `batch_generator.py`;
//! `fused_topk_logprobs` is DEFINED in omlx/utils/sampling.py:373); the merge
//! carried a SECOND commit (63e3e6d9 "fix(speculative): preserve live draft limits
//! in batched verification" — the `_clip_block_drafts` machinery,
//! batch_generator.py:4463-4474); the PR's total-variation numbers (20,480 trials /
//! 0.0071 / 0.0051) are PR-body provenance NOT tree bytes — the three in-tree
//! equivalence TESTS verified instead (packet identity + `_capture_rng` seed replay;
//! sparse-support `mx.array_equal` + `isneginf` trailing-mask assert; the
//! heterogeneous-q handler). 3 files, +321/−72. Python/MLX — the transcription law
//! applies (source language is never a gate; the fixture is ORIGINAL Rust).
//! Dedup re-verified at the claim HEAD `05308774d` AND again at renewal HEAD
//! `1f0ae6f4`: the six cross-source cousins own their axes (`gpu_183` / `gpu_111` /
//! `gpu_126` / `gpu_123` / `entries_06` / `entries_87`); the omlx self-dedup greps ZERO
//! (`sampler.?kind|kind.?homogen`, `scalar.?hoist`, `mask.to.max`); the loose
//! `masked.*batch.*verify` pattern grazes two ADJACENT non-owners (`gpu_117`
//! verified-rows-masked `MoE` routing — row-count masking under a cost model;
//! `gpu_173` union-neutral pad law — pad-value algebra); B526/B541/B542's new
//! entries swept (`entries_gpu_206–211` + `entries_13/176`) — none owns the delta.
//! **T2 THE PRE-REGISTERED OUTCOME ADJUDICATION (executed 12-14, router body read
//! at T0): ONE THIN RULE + FACES** — the kind-routing predicate does NOT reduce to
//! the `gpu_111/gpu_126` kinship (`gpu_111` owns ENGINE-level batch admission with an
//! ATOMIC backend contract + queue-state gate; THIS routes by KIND homogeneity at
//! the OP level with a PER-ROW NON-ATOMIC fallback — adjacent family, distinct
//! axis, compose); the masking mechanics DO reduce to the kinship → they fold as
//! clauses citing owners (below). **F1 FACE count-neutral on `gpu_183`'s
//! `topk-before-softmax-renorm-identity`** (the sampling.py:373 log-space positive
//! instance — landed on the owner this batch). **F2 FACE count-neutral on `gpu_123`'s
//! `pre-sampled-verify-extends-speculative-eligibility`** (the RNG draw-order
//! instance — landed on the owner this batch).
//!
//! Rule: `sampler-kind-homogeneous-batched-verify-masked-fallback` (R1, the one
//! thin rule). Fixture: `fixtures/b521_fixtures.rs` (the router-twin model).

use super::KernelRule;

pub fn entries() -> Vec<KernelRule> {
    vec![
        // == R1 — the kind-homogeneous batched verify routing law ==
        KernelRule {
            rule_id: "sampler-kind-homogeneous-batched-verify-masked-fallback".to_string(),
            gpu_concept: r"MECHANISM (sampler-kind-homogeneous batched verify routing; category D — dispatch / batch-admission axis): a per-row sampled draft-verify loop whose rows carry STATELESS per-row sampler params routes by KIND homogeneity — when every row shares ONE sampler kind, ONE masked batched pass replaces the N sequential per-row dispatches; when kinds MIX, the unchanged per-row loop stays (per-row NON-atomic fallback — every row's semantics preserved individually, no queue state, no backend contract). The router (three-way predicate): all rows top-k → the sparse batched path; all rows nucleus-eligible (wide-vocab top-p-only) → the batched nucleus path; no rows top-k → the existing per-row path; mixed kinds → the unchanged per-row loop. THE MASKING MECHANICS (folded as clauses citing owners — they reduce to the kinship): (a) mask-to-max parameter unification — the batched top-k runs at max_k over the whole (B, ·, V) and rows with ks[i] < max_k get trailing columns −inf so each row's own selection is untouched (the ragged pad-to-max pattern = entries_87's batch-mixed-length-pads-to-longest-group-by-length at the PARAMETER plane — the partition key is KIND, not length; the ragged draft-density padding = gpu_126's ragged-batch-hybrid-feed-two-contracts feed contract, cited); (b) scalar hoist — per-row top_p/temperature broadcast tensors are built ONLY when they actually differ, a scalar when uniform (`temps[0] if len(set(temps)) == 1 else mx.array(...)`, batch_generator.py:4536-4537 + :4735-4736 — the uniform-value ambient atom); (c) the dense byproduct — the router returns (packets, lp_all) and the vocab-wide logprobs exist ONLY when the nucleus path computed them; the settled-verify redraw consumes lp_all[index] instead of recomputing per row, and rows with valid trailing flags skip redraw entirely (`host[:-1] if host[-1]` — the memoized dense compute for the consuming reader; entries_66's single-entry-last-key-lookup-cache-hash-avoidance memo kinship, cite only); (d) arity collapse — the single-request functions delegate to the batched body with one row (`ids[None]`, batch_generator.py:4665 — ambient structure, an in-rule clause, never its own rule). THE RNG DISCLOSURE (load-bearing, honest): one `mx.random.uniform(shape=(batch, k))` for ALL rows (batch_generator.py:4635) changes seeded multi-request OUTPUT while the distribution is unchanged — the draw ORDER moved; in-source distribution equivalence is proven three ways and ALL THREE verified in-tree at T0 (packet identity per sampler posture with seed replay + RNG-state capture, test_shared_verify_filter_preserves_packet_and_rng; sparse-support bit-equality `mx.array_equal` with the `isneginf` trailing-mask assert, test_batched_sparse_support_matches_per_row_mixed_params; the heterogeneous-q handler, test_batched_stochastic_verify_skips_logprobs_and_handles_heterogeneous_q) — the PR's total-variation figures (20,480 trials / 0.0071 / 0.0051) are PR-body provenance, never tree bytes. Replay/seeded surfaces must key RNG per (row, position) — gpu_123's law (F2's face landed on the owner this batch) — or accept the draw-order change. THE MAGNITUDE MECHANISM IS FAMILY-COVERED (disclosed pre-registered): N sequential framework-op dispatches → 1 is the one-launch / dispatch-cost-sequential-measurement family (gpu_07's dispatch-cost-sequential-measurement-not-single-op + the whole-step law); the RULE's claim to novelty is ONLY the routing predicate + the masking mechanics + the fallback + the RNG disclosure. KINSHIP (adjudicated at claim HEAD, both directions): prefill-batch-atomic-fallback-individual (gpu_111) owns ENGINE-level batch admission with an ATOMIC backend contract + queue-state gate — THIS routes by KIND homogeneity at the OP level with a PER-ROW NON-ATOMIC fallback (adjacent family, distinct axis — compose, never merge); ragged-batch-hybrid-feed-two-contracts (gpu_126) owns the ragged FEED contract (padding + per-layer-kind metadata) — the ragged draft-density padding here is a clause citing that kinship; batch-verify-optimistic-aggregate-fallback-individual (rust_perf entries_06) owns the correctness ladder — distinct; batch-mixed-length-pads-to-longest-group-by-length (entries_87) groups by LENGTH — THIS groups by KIND (distinct partition key, cited). ANTI-REGIMES: stateful per-position transforms (penalties/constraints/logit-bias — gpu_123's gate list, already gated out upstream of this router); greedy-mixed batches (the source leaves them on the per-row path); a backend contract that demands atomicity. Regime: rows of a shared verify forward, stateless per-row sampler params (serving-side sampled speculative verification). Suggestion-tier, NotBenchable-by-platform (the win is fused-MLX-op dispatch amortization on Metal — a CPU twin measures the wrong axis; the honest validator posture). MEASURED (source-reported, provenance never transferable — the fleet's league cells are Bonsai-2.5-27B on different lanes, the absolute-numbers caveat binds at full strength): verify calc −34…−81% at B=2→8 (M5 Ultra + M4 Max; the M4 Pro row disclosed in-source as x265-contaminated — the honest disclosure class); e2e step −1.3…−7.3%, tok/s +1…+12% on Qwen4-35B-A3B oQ4e-mtp. UPSTREAM: present at the pin (merged) — their own landed decision, decision content only, the outbound-PR lane structurally inapplicable. Source: github.com/jundot/omlx PR #6203 (author bleugreen) MERGED 2026-12-14T04:09:36Z — base 134e231b, content 978fffb5, merge 63e3e6d9 (the merge also carried a draft-limits fix commit, _clip_block_drafts — disclosed); Apache-2.0 in-tree; omlx/patches/mlx_lm_mtp/batch_generator.py `_verify_stochastic_batch` (the router, :4713 — its 4th param is draft_accept_lps_list; the recording note's `draft_qs` is the CALLER's local name, fused_batch.py:433) + `_sparse_support` (:4515) + `_q_at_and_sup` (:4566); fused_batch.py the consumer (:434 host_arr, lp_all; :460 host[:-1] if host[-1]; :461 the redraw's lp_all[index]); omlx/utils/sampling.py:373 fused_topk_logprobs (F1's face owner-instance). T0 fresh clone 2026-12-14 (Omlx@m3) HEAD == pin EXACT, every Research-521 row verified, 3 note corrections recorded in the plan. Batch 543 / Plan 521 / Research 521.".to_string(),
            ref_shape: r"// naive: one Python/MLX op dispatch PER ROW per verify step --
// rows of one batch pay the sequential per-row loop even when every
// row uses the same sampler kind.
for i in range(len(samplers)):
    if ks[i]:
        pkt = _stochastic_verify_tokens_sparse(
            sampler_i, logits[i], drafts[i], qs[i], ks[i], normalize=True)
    else:
        pkt = _verify_stochastic(sampler_i, _logprobs(logits[i]), drafts[i], qs[i])
    packets.append(pkt)
# N rows x per-step: N vocab-wide logprob passes + N acceptance
# reductions, each its own dispatch -- the batch dimension idles.
".to_string(),
            opt_pattern: r"// optimized: route by KIND homogeneity -- one masked batched
// pass when all rows share a kind, the unchanged per-row loop when they mix.
ks = [_sparse_top_k(s) for s in samplers]
if all(ks):
    # one fused top-k at max_k over the whole (B, ., V); rows with fewer
    # k get -inf trailing columns (their own selection untouched), and
    # per-row temps/top_p broadcast ONLY when they differ -- a scalar
    # when uniform.
    ids, logp = _sparse_support(logits, ks, samplers, normalize=True)
    packet = _verify_on_support_batch(ids, logp, drafts, qs)
    return packet, None            # (packets, lp_all) -- lp_all is None: no dense pass ran
if all(_nucleus_verify_eligible(s, vocab) for s in samplers):
    lp = _logprobs(logits)         # the dense byproduct: computed once, reused by the redraw
    ...
    return packet, lp
if not any(ks):
    ... per-row path ...
# mixed kinds: the unchanged per-row loop -- every row's semantics preserved.
return per_row_loop(), None
".to_string(),
        },
    ]
}
