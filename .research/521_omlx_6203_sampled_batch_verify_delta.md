# Research 521 — omlx REVISIT delta: PR #6203 sampled-batch draft verify (jundot/omlx)

**Status:** DISTILLED — LANDED as Batch 543 (Plan 521, 2026-12-16): the ONE THIN RULE `sampler-kind-homogeneous-batched-verify-masked-fallback` (entries_gpu_212, category D — Dispatch, B−, suggestion-only NotBenchable-by-platform) + F1/F2 faces landed count-neutral on their owners + `fixtures/b521_fixtures.rs` (the router-twin model: mask-to-max, scalar hoist, kind routing, fallback, arity collapse, determinism — 8/8 standalone debug AND -O, the gate caught three model defects en route). T0 re-verification: every row verified at the fresh clone, 3 note corrections recorded in the plan — router param `draft_accept_lps_list`, `lp_all` lives at the fused_batch.py consumer, `fused_topk_logprobs` home omlx/utils/sampling.py:373; TV numbers disclosed as PR-body provenance, the three in-tree equivalence tests verified; the merge carried the draft-limits fix commit (`_clip_block_drafts`). Corpus 1256→1257 kernel (Dispatch 330→331), workspace total 2330→2331. **T2 ADJUDICATION: ONE THIN RULE + FACES** — the kind-routing predicate survives (NOT reducible to gpu_111's atomic engine admission — op-level kind partition + per-row non-atomic fallback is a distinct axis), the masking mechanics fold as clauses citing entries_87/gpu_126, F1 confirmed (sampling.py:373 docstring = gpu_183's log-space positive instance), F2 = face on gpu_123 (draw-order vs per-row-position keying). Gate receipt: lib 4186/0 default, clippy -D clean (21 mechanicals in the new file via cargo-refine), G1 PASS 362/0 ×2 + census reconciled + store re-emitted 1257 rows (the harness's range cap 1..=211 → 1..=212 + the names.len() pin 212→213 — the two-list same-commit law), pins_manifest --write, numbering PASS, dual_allocation 0/0/0, score-bench NOT owed (corpus-only suggestion delta, the B368 class).

**Verdict (gate session `f29145fb-1a69-432e-b578-bef880113f60`, r1 REVISE → r2 AGREE, all findings folded):** MARGINAL→B− corpus DELTA (0–1 rule; **faces-only pre-registered as an explicit allowed outcome** — the authoring read adjudicates between one thin rule + faces vs faces-only) / LANE INTEL MEDIUM-confirmatory / PRODUCT COVERAGE none-new (the MLX-serving family is already mined) / PROCEDURE NO.

## Source

- `github.com/jundot/omlx` PR #6203 "perf(speculative): vectorize sampled draft verification across the requests of a batch" (author bleugreen) — **MERGED 2026-12-14T04:09:36Z** into main (base `134e231b`, content commit `978fffb5`, merge `63e3e6d9`); pin `63e3e6d9c105143d2c887dfa2c723e6ba6561634`; **Apache-2.0 verified in-tree** at the pin; clone `.raw/omlx` inspected at the pin and REMOVED (batch T0 re-clones). 3 files, +321/−72: `omlx/patches/mlx_lm_mtp/batch_generator.py`, `omlx/patches/mlx_lm_mtp/fused_batch.py`, `tests/test_sampling.py`. Python/MLX — the transcription law applies (source language is never a gate; fixtures are original Rust).
- P113 upstream state: MERGED at the pin — their own landed decision. Decision content only; the outbound-PR lane is structurally inapplicable.

## The revisit lineage (this is the SEVENTH omlx engagement, not a first visit)

| Note | Batch | Window |
|---|---|---|
| `082` | — (first visit 2026-08-22) | MTP rollback + Metal host-orchestration; standing disposition MARGINAL C+ / LANE INTEL HIGH |
| `083` | Batch 71 | external distill |
| `099` | Batch 84 | v0.6.3 delta |
| `110` + `112` | Batch 94 | PR #3260 SSD expert streaming + soft-reap (8 kernel_opt D rules + 1 rust_perf io rule) |
| `138` | Batch 114 | ANE GDN prefill (restructure-first law) |
| League | — | `watch_coverage_gate.py:66` VOCAB carries `"omlx"` (mapped "oMLX"); `ane_heterogeneous_sources.md` row 5; `ane_channel_fraction_lane.md` @ `e467261ed` |

Corpus citations verified first-hand at recording HEAD: omlx is cited in `kernel_opt/corpus/entries_gpu_{01,06,07,08,09,10,20,24,79,98}.rs` + `rust_perf/corpus/entries_05.rs` (a case-insensitive grep also suggested `entries_gpu_51/148` — the case-sensitive read finds no hit there; those likely cite "oMLX" prose — disclosed, not adjudicated further).

## The delta: what PR #6203 does

The per-request Python loop over sampled spec-dec draft verification (`_advance_group` computing vocab-wide logprobs + accept/resample per row) becomes ONE kind-homogeneous masked batched pass:

1. **The router** `_verify_stochastic_batch(samplers, logits, drafts, draft_qs)` — all rows top-k → the sparse batched path; all rows nucleus-eligible (wide-vocab top-p-only) → the batched nucleus path; no rows top-k → the existing per-row path; **mixed kinds → the unchanged per-row loop** (per-row fallback, NOT atomic — every row's semantics preserved exactly).
2. **Parameter unification by masking** `_sparse_support(values, ks, samplers)` — `fused_topk_logprobs` at `max_k` over the whole `(B, ·, V)`; rows with `ks[i] < max_k` get trailing columns `-inf`; per-row `top_p`/`temperature` broadcast tensors ONLY when they actually differ, a scalar hoist when uniform (`temps[0] if len(set(temps)) == 1 else mx.array(...)`).
3. **Ragged draft densities** `_q_at_and_sup` — all-sparse pads ragged widths to max with −1/−inf sentinels; all-dense `take_along_axis`; **mixed sparse+dense falls back to per-row recursion** (kind-homogeneity at the draft-density level too).
4. **The lazy byproduct** — the router returns `(packets, lp_all)`; dense vocab-wide logprobs exist ONLY when the nucleus path computed them; `_advance_group`'s settled-verify redraw reuses `lp_all[index]` instead of recomputing per row, and rows with valid trailing flags skip redraw entirely (`host[:-1] if host[-1]`).
5. **One implementation** — the single-request functions delegate to the batched body with one row (`ids[None]`).
6. **The RNG disclosure (honest, load-bearing for us)** — one `mx.random.uniform(shape=(batch, k))` for all rows changes seeded multi-request OUTPUT while the distribution is unchanged; in-source distribution equivalence is proven three ways: total-variation vs the target density ≤ sampling noise over 20,480 trials (per-row 0.0071 / batched 0.0051); 100/100 seeded packet-identity vs main per sampler posture (sparse + dense); bit-exact mixed-sampler support equality.

Measured in-source (provenance, never transferable): verify calc −34…−81% at B=2→8 (M5 Ultra + M4 Max; the M4 Pro row disclosed in-source as x265-contaminated — the honest disclosure class); e2e step −1.3…−7.3%, tok/s +1…+12% on Qwen4-35B-A3B oQ4e-mtp. The fleet's league cells are Bonsai-2.5-27B on different lanes — the absolute-numbers caveat binds at full strength.

## Ranked candidates

| # | Pattern | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `sampler-kind-homogeneous-batched-verify-masked-fallback` — route a per-row sampled-verify loop by KIND homogeneity: all rows share one sampler kind → ONE masked batched pass (params mask-to-batch-max, scalar hoist when uniform, ragged candidate lists pad to max with sentinels, dense byproduct returned for the redraw consumer, single-row delegates to the batched body); mixed kinds → the unchanged per-row path. Two-regime: homogeneous-kind (batch) vs mixed (per-row). Regime: rows of a shared verify forward, stateless per-row sampler params. Anti-regimes: stateful per-position transforms (gpu_123's gate list — penalties/constraints/logit-bias; already gated out upstream of this router); greedy-mixed batches (omlx leaves them); replay/seeded surfaces must key RNG per (row, position) or accept the draw-order change. **FACE candidates folded as clauses:** ragged padding (entries_87/gpu_126 kinship), arity collapse (ambient), per-row `exact` flag (clause). | `batch_generator.py` `_verify_stochastic_batch` + `_sparse_support` + `_verify_on_support_batch` @ `63e3e6d9` | **B− (0–1 rule)** | Suggestion-only, **NotBenchable-by-platform** — the win is fused-MLX-op dispatch amortization on Metal; a CPU twin measures the wrong axis; the honest validator posture re-adjudicates at authoring. UPSTREAM: present at the pin (merged). The MAGNITUDE mechanism (N sequential framework-op dispatches → 1) is family-covered (the one-launch / dispatch-cost-sequential-measurement family); the RULE's claim to novelty is the routing predicate + masking mechanics + fallback + RNG disclosure ONLY — pre-registered honestly. |
| F1 | FACE on `topk-before-softmax-renorm-identity` (entries_gpu_183, nefon) | `fused_topk_logprobs(values, max_k, normalize=True)` over raw logits | FACE | The log-space POSITIVE INSTANCE: top-k on raw logits with normalize ≡ logprobs-then-top-k (log-softmax monotone on the selection set) — a real MLX serving instance strengthening the owner. |
| F2 | FACE-or-clause on `pre-sampled verify eligibility` (entries_gpu_123, mlxfast) — the RNG-keying law | the PR's "Notes for review" RNG-draw-order disclosure | FACE-or-clause | omlx changed the draw ORDER instead of keying per (row, position); gpu_123's law ("RNG keys use the per-request output index, exactly the key the ordinary path would use") is the replay-identity-preserving alternative. Compose, never merge. |
| D1 | DROP — single-implementation arity collapse | `_verify_on_support` delegates to `_verify_on_support_batch(ids[None], …)` | DROP | Ambient structure — no bounded fix-space beyond the delegation line itself; recorded as an in-rule clause of R1, never a rule. |
| D2 | DROP — dispatch-amortization-as-rule | the perf mechanism itself | DROP | Positive-instance face material on the omlx-owned `dispatch-cost-sequential-measurement-not-single-op` (gpu_07) + the whole-step/one-launch family; the B94-era omlx rules already carry the family. |

## Dedup evidence

**Cross-source cousins (both vocabularies grepped at recording HEAD):**
1. `topk-before-softmax-renorm-identity` (entries_gpu_183) — R4-of-the-PR (fused top-k logprobs) is its positive instance → FACE. Rule-id sweep found the owner directly.
2. `prefill-batch-atomic-fallback-individual` (entries_gpu_111, TensorFold) — owns ENGINE-level batch admission with an ATOMIC backend contract + queue-state gate; THIS routes by KIND homogeneity at the op level with per-row non-atomic fallback — adjacent family, distinct axis, compose-cite in-rule.
3. `ragged-batch-hybrid-feed-two-contracts` (entries_gpu_126, Locals — the same MLX batch-generator lineage) — owns the ragged FEED contract (padding + per-layer-kind metadata); the ragged draft-density padding here is a clause citing that kinship.
4. `batch-verify-optimistic-aggregate-fallback-individual` (rust_perf entries_06, agave) — correctness ladder; distinct.
5. `batch-mixed-length-pads-to-longest-group-by-length` (entries_87) — length-keyed grouping; THIS groups by sampler KIND — distinct partition key, cited.

**omlx self-dedup (the round-1 REVISE finding, executed per-file):** every omlx-cited rule read — B71 (rotated-ring-undo, gpu-api-thread-affinity, buffer-pool-clear-waits), B84 (outlier-span-sidecar, buffer-length-derived-from-allocation, concurrent-context-init, superseded-format-constructor), B94 (fill-gate-speculation-until-working-set-resident, defer-promoted-write, rollback-snapshot-covers-all-mutable-state, scratch-bank, sort-consumer-routes-by-physical-slot, row-addressable-operand, +3), B114 (the GDN prefill restructure-first law), gpu_98 (canary-admission, per-generation-plan-table, threadgroup-cap-halving, tp-rank-ambiguity), gpu_07 (tree-verify-recurrent-state-parent-reload, batch-width-routed-dual-tile-twins, same-input-gemv family, dispatch-cost-sequential-measurement). **None owns:** sampler-kind routing, masked parameter unification (mask-to-max + scalar hoist), batched sampled-verify across requests, or the redraw-path byproduct reuse. Closest omlx-owned neighbors compose: `tree-verify-recurrent-state-parent-reload` (verify STATE reload — not verify BATCHING), `fill-gate-speculation-until-working-set-resident` (capacity admission — not kind admission). Zero-owner greps under operator names: `sampler.?kind|kind.?homogen` ZERO; `scalar.?hoist` ZERO; `masked.*batch.*verify|mask-to-max` ZERO across `*.rs`/`*.md`.

## Lane intel — riir-infer 1179 (MEDIUM-confirmatory)

The PR is CONFIRMATORY reference material for 1179's PARKED serving-tier specdec-in-batch follow-on (the 2026-11-08 splash revisit row: "file ONLY after the single-stream beat lands"). Landed as a dated addendum row in the sibling issue — **riir-infer commit `b1e31712544a9f40d7961f9c88397b57dc472ba3`** (pushed to origin/develop 2026-12-14, detached on origin/develop so the sibling lane's local unpushed Omni work stayed untouched; the Issue-798 law satisfied — the record here cites the sibling commit). The addendum states outright that it does NOT fire 1179's re-open trigger (2) (omlx is not a serving-side consumer on OUR stack) and takes no claim. The validation recipe (TV check + 100/100 packet identity + the RNG disclosure) is the steal for the parked follow-on's gates. 1183 (DFlash2) is adjacent but already carries the oxil dual-drafter pointer — no second pointer filed.

## Honest caveats

- Thin source: one merged PR, 3 files; the delta yield was always going to be thin; faces-only is a pre-registered allowed outcome (verdict condition).
- All numbers are omlx's own on Qwen4-35B-A3B oQ4e-mtp — zero transferability to league cells; the M4 Pro row is in-source contaminated (disclosed in-source, cited as provenance only).
- The fixture (if the batch proceeds) is an original Rust twin of the ROUTER — predicate + mask arithmetic + fallback arms + the determinism clause — never the MLX ops.
- The authoring lane re-verifies quotes at a fresh T0 clone of the pin (`63e3e6d9`) — the recording-time clone is removed.

## Recording

- Plan `.plans/521_omlx_6203_sampled_batch_verify_delta.md` staged UNCLAIMED (both `.highwater`s bumped 520→521 in the allocation commit; `dual_allocation_gate` clean 0/0/0 pre-push at recording time).
- Queue delta row in `.distill/001_mining_queue_snapshot.md` (same commit as this note).
- Verdict gate: session `f29145fb-1a69-432e-b578-bef880113f60` — r1 REVISE (four findings: revisit framing, omlx self-dedup, plan numbering 502→521, the 1179 pointer wording) → r2 AGREE with the wording guard (the pointer must not read as trigger (2)) and the 51/148 oMLX case-sensitivity disclosure. Both applied.

NOTHING INVENTED — every quote verified at the pin `63e3e6d9c105143d2c887dfa2c723e6ba6561634` during the recording clone. Session: zed@m3, epoch 1797266000.
