# Research 583 — Batch 561: the 12-17 delta sweep kernel remainder + the tensorfold scratch face-or-rule

**Status:** LANDED 2026-12-20 (Batch 561, Plan 576; session zed-m3-b561-mining@m3, claim epoch 1797733796).

## Scope

Plan 573's STILL STAGED row — the 12-17 delta sweep pool residue after Batch 553 consumed the pool head (cubecl host-import family + tensorfold split-exchange pair + the wgpu/mlx faces) and Batch 559 the rust_perf entries_192 pair. Eight rows: kernel_opt faces-or-thin (llamacpp `4e3b93a`/`4530d1c`/`622b721`/`3f4c934`, cubecl `d03b432`/`20a8b53`, mlx `7c34b3e`) + rust_perf face-or-rule (tensorfold `f224f547`).

## Adjudication (face-vs-rule, per row)

| Source | Pin | License | Verdict |
|---|---|---|---|
| cubecl `d03b432` — "fix(metal): prime compute encoder before executing indirect command buffer" #2524 | `d03b4328fbe1dbe0af451249e798b5ffb3120dbd` | MIT OR Apache-2.0 | **RULE** — `indirect-encoder-primed-per-pipeline-threadgroup-pair` (kernel_opt entries_gpu_219, Dispatch) |
| tensorfold `f224f547` — "Qwen4 CUDA: plan phase-aware transient scratch lifetimes" | `f224f5472b0c63f72e90c2b5a46e3cbdb491d8cb` | Apache-2.0 | **RULE** — `phase-keyed-inclusive-interval-scratch-plan` (rust_perf entries_194, allocation) |
| llamacpp `4e3b93a` — one-column MUL_MAT_ID store past expert rows #32159 | `4e3b93a467824eeff8a2e254e3c090c5d1762b53` | MIT | FACE on gpu_173 `pad-rows-duplicate-last-real-row-mask-state-writers` (the BOUND-SOURCE axis: extent, never the stride that coincides with it; three writer classes move together) |
| llamacpp `4530d1c` — MUL_MAT_ID tiles contiguous per expert #34805 | `4530d1c836d84d77a9956e2f2d7d575cf0ccb0b2` | MIT | FACE on gpu_148 `counting-sort-route-permute-one-kernel` (the TABLE-PARTITION instance: owner-local base offsets + accumulated counts) |
| llamacpp `622b721` — widen MoE MMQ tiles on Blackwell #34769 | `622b7215475570b353851d3792e893f6656daabe` | MIT | FACE on gpu_185 `batch-keyed-split-count-starves-long-request` (the per-unit sizing law's TILE-WIDTH-MINIMUM instance, arch-conditional) |
| llamacpp `3f4c934` — BF16 for SSM_CONV + GDN q/k/v #34215 | `3f4c934b9534bc311f8cc3ed8259e6c58455ac91` | MIT | FACE on gpu_51 `dtype-native-source-read-with-shared-admission-predicate` (the ADOPTION TRIAD: result-type contract + supports_op gates + cast-scratch work-size) |
| cubecl `20a8b53` — fold a valueless logit row into the online softmax normalizer #2515 | `20a8b537f3c2fe5232e6813fc35d37edb97878c3` | MIT OR Apache-2.0 | FACE on sec entries_04 `excluded-sumexp-complement-cancellation` (the COUNT-side pole vs the EXCLUDE-side; the two-exponent bound-safe form; once across plane merges) |
| mlx `7c34b3e` — keep two-pass attention partials in float16 range #5127 | `7c34b3e4fdd193858574f44180fd28369430a684` | MIT | FACE on ane `ane-fp16-norm-pow2-prescale-overflow` (the STORE-BOUNDARY MEAN-NORMALIZE instance; the combine factor carries the block sum) |

Counts: kernel_opt 1266 → 1267, rust_perf 723 → 724, workspace total 2392 → 2394. Faces count-neutral.

## T0

Blobless clones `.raw/b561-{llamacpp,cubecl,mlx,tensorfold}` this session (2026-12-20), full SHAs resolved + recorded above, commit bodies + diffs read in full, every load-bearing quote byte-verified at the pins. Licenses re-verified in-tree at each clone HEAD.

## Dedup (3+ vocabularies, at claim HEAD `c756bc204`, re-grepped at landing)

- Priming: indirect command buffer / executeCommandsInBuffer / inheritPipeline / priming over kernel_opt = 6 files read (gpu_86 static-ICB replay, gpu_143/182/184, gpu_169, gpu_134), zero owner of the budget-observation axis. The priming atom unowned — rule-shaped confirmed.
- Scratch plan: phase-keyed / scratch lifetime / first-fit across kernel_opt + rust_perf — the hits read in full (gpu_121 commit-caps, entries_110 pool face, entries_36 arena-count, gpu_203 lifetime contract, entries_06 pool recycle), zero owner of interval packing.
- Face owners verified live: pad-rows (gpu_173), counting-sort-route-permute (gpu_148), batch-keyed-split-count (gpu_185), dtype-native (gpu_51), excluded-sumexp (sec entries_04), pow2-prescale-overflow (ane corpus R2).

## Gates (all green)

- Fixtures `b561_fixtures.rs` 13/13 standalone debug AND -O, zero warnings (the gate caught THREE model defects en route: the r2a interval set packed only 1.09x under over-chained lifetimes — re-chained to a sequential launch graph; the r2c alignment pair was disjoint and packed at offset 0 — made intersecting so separation is forced; the r2f retained peak legitimately may reach the sum — the `< separate` clause dropped as dishonest).
- lib default 4238/0; kernel corpus 549/0; rust_perf corpus 264/0; clippy -D ×5 postures clean (default / rust_perf / no-default / sec / ane / rust_perf_bench); fmt bare-per-file on every touched file; retrieval floors 31/0 (461 s, the Issue-170 lane, no re-pin); G1 cascade `--full --emit-status`: 364 green / 0 FAIL / 903 parse-only (disclosed), store re-emitted 1267 rows; pins_manifest --write (1267 kernel / 724 perf / 180 benchable / 543 notbenchable, total 2394).

## Count web (one landing)

health_views (perf 724 + kernel 1267 + total 2394), README domain table, AGENTS §Role (both domain heads), .docs/11_domains (both files' head rows + now-N), rust_perf mod.rs narrative head, kernel mod.rs KERNEL_CATEGORIES (Dispatch +1 with the B310-era HEADER DRIFT REPAIR disclosed — the header sat at 326 while the measured truth was 331), the four kernel count-assertion messages (tests.rs ×4), the Plan 003 per-category table (Dispatch 331→332), the router total pin (1267), rust_perf tests_04/05 count pins (724), tests_02 annotation pins (680), goat_g1 census lists (1..=219 + per_file_entries + names.len() 220).

## Teardown

`.raw/b561-{llamacpp,cubecl,mlx,tensorfold}` removed at the landing; `/tmp/b561_fixtures.rs` scratch removed; `/tmp/b561-target` the batch's isolated target dir (removed with the plan close).

## Deviations (disclosed)

- The claim row pre-registered TWO rule-shaped candidates (d03b432 + f224f547) and "the rest faces onto named owners" — held exactly: no third rule was opened; `20a8b53`'s sink-fold law landed as the count-side pole face on the sec numerics family rather than a kernel rule (the cubecl surface is tile-machinery, the fleet's home-firing surface is the numerics family both poles live in).
- The kernel D-category header was stale at 326 (measured truth 331) — the B310-era pin-drift class; repaired to 332 in the same commit with the disclosure in-rule.
