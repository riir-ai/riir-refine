# Research 601 — jundot/omlx v0.8.9 delta distill (return visit #6)

**Status:** DISTILLED — pending owner decision

- **Source:** https://github.com/jundot/omlx/releases/tag/v0.8.9 — tag pin `v0.8.9` = commit `7053ba8ec993290e17856c317e184a20a4a016f7` (lightweight tag → commit object; verified via ls-remote + clone checkout). Apache-2.0, LICENSE verified at the pin.
- **Inspected:** 2026-12-23, amo, zero cargo, zero GPU. Blobless clone `.raw/omlx`, checkout at `7053ba8e`; teardown at the recording commit (re-clone + re-pin at the authoring lane's T0 — the repo moves fast, ~263 non-merge commits landed in the 10 days to this tag).
- **Verdict gate:** delegated-owner round 1 AGREE, session `6bcf8e17-c123-44c6-b2db-4780f2df8b04` (reviewer independently verified pin, license, R1/R2/R3 quote sites, owner slugs, numbering, and re-ran wide dedup greps — zero leaf-only/child-count owners found).
- **Prior coverage (the return-visit law, checked BEFORE grading):** 6th window on the family. Corpus citations verified by grep this session: B84 rider (entries_gpu_06 `assigned-columns-only-staging-dequant`, PR #3110; entries_gpu_08 header PRs #2966/#3133), B94 (entries_gpu_10 header, PR #3260 SSD expert streaming), B114 riders (entries_gpu_01/06/08/09 @ `e467261`), B543 (entries_gpu_212 `sampler-kind-homogeneous-batched-verify-masked-fallback`, PR #6203). Earlier windows (B71 Research 082/083) cited in the entries headers. Delta scope: everything at `7053ba8e` NOT covered by those pins, graded from the release's own PR list.

## Verdict

**YES B− corpus DELTA** (mixed kernel_opt + rust_perf transcription batch — the omlx family's 6th window; nominal Batch re-derives at claim; `.plans/595` staged plan-first UNCLAIMED) / **lane-intel MEDIUM** (plan-623 multi-host dist-prefill reference design; 1253 specdec watch-only) / **product-coverage family-deepening** (no famous-lib seeding; the KV-lifecycle + prefix-cache families gain their second engine instance wave) / **procedure NO** (serving features, no repeatable agent procedure).

## Ranked candidates (staged pool — rules 3 + face-or-rule 1; expected landing 2–3 rules after falsification, faces 7 staged → 4–6 expected)

| # | pattern | file @ pin | grade | notes |
|---|---|---|---|---|
| R1 | `group-chunk-layer-sweep-amortizes-streamed-weight-loads` | `apps/omlx-cuda-helper/omlx_cuda_helper/streaming.py:419` (`run_group` "Run consecutive chunks, each layer on all of them before the next layer") + `worker.py:458,472` (`count = job.group if self.stream is not None` / `job.group = fits`) | B− lead, kernel_opt Dispatch/host-orchestration, NotBenchable-by-domain | Hold K chunk activations, sweep layers over the GROUP: each streamed layer moves once per group instead of once per chunk — the measured V1→V2 delta is exactly this amortization (2% of layers streamable → 65%, release-note provenance). Adaptive group sizing: `_fit(...)` derives group width from measured per-token activation growth (`grown / (own * tokens)`) against the stage budget; per-chunk `chunk.layers` tracking. UPSTREAM present (merged) → decision content. Kin: `banded-launch-order-shares-weight-tiles` (launch-order permutation WITHIN kernels for L2 — adjacent-distinct, stream-level group ordering over held activations); chunkwise-recurrence families own recurrence chunking, not weight-reload amortization. |
| R2 | `persistent-chain-store-evicts-leaves-child-count-gated` | `omlx/cache/paged_ssd_cache.py` — `lru_leaf` (~:1415 post-patch) verbatim "Least recently used block that no indexed block continues. A prefix match starts at the root and stops at the first miss, so a chain is evicted from its tail"; `_children: Counter` (:1294, inc :1321, dec :1328–1330) | B−, rust_perf caching, NotBenchable-by-domain | A prefix-chain store's eviction candidates are LEAF blocks only (child-count-gated) — evicting a block another stored chain continues loses everything beyond the hole at first-miss. Compose cite: #6677's cap-overflow fix (evict oldest tail-index parent `popitem(last=False)` + `difference_update(evicted)`, never `_tail_index.clear()` wholesale — zero corpus owner on the clear-all-vs-evict-one axis). MANDATORY in-rule adjudication: entries_129 R4 `evict-running-request-tail-first-protect-prefix` (per-request ordering under pressure vs shared-store candidate-set integrity — adjacent-distinct, compose), entries_133 `two-class-eviction-unleased-before-leased`, entries_99 whole-entry adopt/drop. |
| R3 | `stream-copy-piecewise-ends-before-next-piece` | `apps/omlx-cuda-helper/omlx_cuda_helper/streaming.py:132` (LayerStream docstring: "Every copy to the GPU is one small piece that ends before the next one starts: longer ones hold up the kernels that run meanwhile") + `_Layout.__init__` piece construction (`size = min(tensor.nbytes - done, checkpoint.READ_BYTES - skip)`) | B−, rust_perf io, NotBenchable-by-domain | Split a stream copy into bounded pieces that each END before the next starts, so concurrent kernels get the copy engine between pieces. TWO-REGIME PAIR with B463 `copy-plan-coalesces-contiguous-regions` (bulk→coalesce) + B480's interrupt-threshold face (batch-up) — the transfer-shaping family's third regime (concurrent-compute→split). ⚠ T0: the reviewer confirmed the docstring site but not the bounded-piece loop in code — authoring re-reads `_Layout`/`_copy` before the rule cites the code bound. |
| R4 | copy-window-scales-with-verifier-capacity (face-or-rule at T0) | `omlx/patches/mlx_lm_mtp/batch_generator.py` `_widest_copy` (#6161): drafter window keyed to the target's `_omlx_mtp_wide_copy_rows` one-pass capacity, `rows = min(_SHARED_COPY_ROWS, rows // state.batch_rows)` shared budget division, commit-alignment clipping (`rows = min(rows, align - committed % align)`), greedy single-row carve-out | B− face-or-rule | vs B427 `copy-drafts-verified-never-trusted-single-request-steps` (entries_gpu_173 — owns copy-verify-never-trust + single-request steps) + `verify-width-named-scalars-supported-width-list` (owns the VERIFIER-side width). The DRAFTER-side window coupling is the new atom; pre-registered fallback = face on B427's host. |

**Faces (count-neutral, on their OWNERS):**

- F1 entries_104 `transform-settings-in-content-cache-key` ← #6888 (numerics revision joins the block-hash key — `cache_revision` hashed into `compute_block_hash`; same tokens under a different numerics config are different cached VALUES. Second engine instance).
- F2 B542 `config-bound-checked-at-intake-not-at-use` ← #6846 (sampling params validated at intake — `_validate_sampling_params` range table with typed field-named refusal; invalid value → 400 for THAT request, not engine death; + feeds the staged Locals-revisit R16 isolation row as its second instance).
- F3 gpu_198 `capability-gate-allow-list-not-deny-fallthrough` ← #5994 "drop blanket NAX catch" (the blanket catch routed L=1 batched decode off the row-exact path — deny-fallthrough class instance, their own fix).
- F4 gpu_04 `lm-head-loss-positions-only` ← #6103 (`model.norm(h)[:, 1:]` → `model.norm(h[:, 1:])` — slice-before-normalize on the DRAFTER side; the owner owns the loss side. One-line fix + test).
- F5 B427 copy-drafts host ← #6876 (second drafter family — Muse Glimmer — gains context-copy drafting; corroboration face).
- F6 STAGED-FEED row (no new slot): the KV/weight transient-copy wave #6878 (copy-only-unsaved-tokens from the block-aligned store start `_finished_row_store_start`) / #6666 (free-old-batch-layer-by-layer at row finish) / #6419 (extract banks as views, not copies) / #6712 (`_reserve_columns` pre-reserve before growth + `mx.get_cache_memory() >= _EARLY_GROWTH_MIN_BYTES → _sync_and_clear_cache()`) / #6867 (stale pooled index bank — per-chunk index copies, 1.7 GB @128K) / #6853 (quantize drafter without a full copy) / #6852 (MTP weights unloaded when off) / #6864 (free 1.2 GB at load, not first token) = SECOND ENGINE INSTANCE feed for the staged Locals-revisit pool (R10 `kv-preallocated-to-target-stops-transient-double-cache` + R9 admission-bills-fixed-state). The batch that lands THAT pool consumes these as instances/faces — never parallel candidates.
- F7 face-or-thin vs ane B445 `iosurface-variable-weights-mutable-without-recompile`: #6925's `take()` in-place parameter rebind on a rotating upload-buffer ring (`array[...] = weights` — the layer object and its compiled kernels survive the rotation) + the `begin()` exactness guard (reading an upload buffer on the CPU moved it → RuntimeError) — the Metal/CUDA-side sibling of the mutable-weights law.

**Thin rows (staged C+/drop-lean, decided at authoring):** #6898 `to_singleton()` batch-drain container-form (the count-keyed row-exact fast path is defeated by the wrapper TYPE — `shape[0] == 1` at the model level while a B>1 container holds the row); #6703 one-failed-SSH-check-≠-offline (single-sample liveness flip); #6924/#6925 placement planner (fastest-link-last-stage, `_spread` streamed layers, unpinned-RAM demotion `correct()`, `_KEEPS_UP_BPS` 8 GB/s streamed_last gating) = qualified-configuration lane intel, corpus-MARGINAL by construction.

## Dedup evidence (greps at landing HEAD `ab08994d`, 3+ vocabularies per atom, hits read)

- layer-major/chunk-group/sweep → entries_gpu_117/61/200/05/138 hits read: recurrence-chunking or launch-order mechanisms, none owns weight-reload amortization over held activations. `banded-launch-order-shares-weight-tiles` the only weight-sharing ORDER law — different level, cite-never-merge.
- ring rebind / upload-buffer → gpu_10/152/41/137 + ane B445 (the mutable-weights OWNER — F7's face target). No rotating-ring rebind owner in kernel_opt.
- piecewise copy / split transfer → B463 coalesce owner confirmed; zero split-for-concurrency owner.
- leaf / child-count / chain evict → entries_129 R4 (tail-first owner, per-request axis), entries_133, entries_99; zero leaf-only child-count owner (reviewer's independent wide re-grep concurs).
- wholesale clear-on-cap → zero owner.
- singleton / batch-drain container → gpu_137/171/26/38 hits read, unrelated.
- copy window / verify width → B427 owner confirmed (entries_gpu_173); `verify-width-named-scalars` adjacent (verifier side).
- cache-revision / settings-in-key → entries_104 owner confirmed.
- slice-before-epilogue → gpu_04 owner confirmed.
- request-isolation / intake validation → B542 owner confirmed; staged Locals R16 gets the second instance.

## Lane intel (mandatory output)

1. **riir-infer plan-623 multi-host dist prefill** — Prefill Accelerator V2 is the disaggregated-prefill reference design: a helper that cannot hold all weights streams LAYERS (weights-streaming stage) with chunk-group amortization; the Mac-helper shape (#6924) is homogeneous Mac↔Mac disaggregation = the amo↔bmo bridge lane's class (m3 takes no jobs; bmo's bridge is to amo — corrected at the verdict gate); "There is no new setting, and streaming does not change the output" = the bit-exact streaming claim. Recommendation named-not-filed: the plan-623 queue picks this up as a reference-design row (chunk-group sweep + ring rebind + piecewise copy are the transferable atoms; NOT transferable: the CUDA-helper PC↔Mac shape, oQ quant formats, their absolute tok/s).
2. **riir-infer 1253 specdec (CLOSED negative)** — #6161/#6876 copy-drafting corroborates the closed lane's re-open bar (a CLASS change = a modelless copy-drafter exists in production elsewhere); our measured negative (0/256 free-run acceptance on the vendor twin) untouched — watch-only, no re-open.
3. **League** — NO scored row moves (oMLX = the Apple-runtime watch surface already; V2's prefill/decode numbers are cross-silicon provenance never headroom).

## Caveats

- Fast-moving source: re-clone + re-pin at the authoring lane's T0; every quote re-verified there (the tag pin `7053ba8e` is the record; my clone is the working copy, removed at the recording commit).
- Read depth: 10 PRs at hunk granularity (#6925/6924/6161/6878/6712/6677/6665/6888/6846/6103/5994/6898 — the deep reads), 8 more at stat/title level (#6666/6419/6867/6853/6852/6864/6876/6819/6662) — re-read rows at the batch T0 before any rule cites them. #6878's `start is None → row.clear()` full-drop branch UNTRACED — T0 reads the full function.
- R3's code bound rests on the docstring + `_Layout` piece construction read; reviewer confirmed the docstring site only — T0 confirms the loop.
- All measured numbers release-note provenance (self-reported, cross-silicon) — never bars.
- Live counts at recording: rust_perf 738 (grep-derived, matches the AGENTS pin); kernel_opt grep-derived 1154 vs AGENTS-stated 1273 — my grep's file-glob undercounting, disclosed; `pins_manifest` binds at landing.
- Yield honesty: 3 rules + 1 face-or-rule + 7 faces staged; expected landing 2–3 rules + 4–6 faces after falsification (the gate's nit on the arithmetic folded: staged pool deliberately over-provisions, the falsifier historically takes the weakest third).

## Queue slot

One line in `.distill/001_mining_queue_snapshot.md` (same commit); plan `.plans/595_omlx_v089_delta_batch.md` staged plan-first UNCLAIMED — the authoring lane claims per the lease law before the first corpus edit.

NOTHING INVENTED — every quote read at the pinned tag this session; every corpus claim a live grep at HEAD `ab08994d`. Session: zed@amo, epoch 1798207100.
