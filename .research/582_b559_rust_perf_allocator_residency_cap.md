# 582 — Batch 559: the 12-17 delta sweep's remaining rust_perf rows

**Status:** LANDED — Batch 559 executed under Plan 573; rust_perf 720 → 722 (+2 rules, +2 count-neutral kernel faces).

## Source + T0

- trymirai/uzu @ `ce09ce37402a92875ba91471b86e4df6cecfe2c2` "tlsf block allocator" (2026-12-15, MIT in-tree) — R1.
- ggml-org/llama.cpp @ `f48d38cc2985ac28cab5e6414623ddaedcee496d` "ggml-alloc : don't insert zero-size blocks into the free list (#34898)" (MIT) — R1's zero-size clause.
- ashhart/tensorfold @ `ecb85050ad66eca23a5fcbf2f73b6732007e1ed8` "qwen4 cuda: an opt-in byte cap for the host residency of PLE table reads" (Apache-2.0) — R2.
- ashhart/tensorfold @ `e70cacde08c483e775455f24f979ad57407cd3a6` "dsv41: enable interruptible idle warm turns with zero-GPU yield deferral" — F1.
- trymirai/uzu @ `59e2a0a30ea86466aeeefa6d31d4869d47fef9cb` "Use more workers for MoE gate/up on M5 Pro and Max (#1442)" — F2.
- T0: blobless `--shallow-since=2026-12-10` clones `.raw/b559-{uzu,llama.cpp,tensorfold}` 2026-12-19 (claude-da702a82@amo); every commit body + diff read first-hand; licenses read at tip (uzu MIT, llama.cpp MIT, tensorfold Apache-2.0).

## Adjudication (dedup at claim HEAD `1e8194c0`, 3+ vocabularies per lead)

| lead | staged read | verdict | owner / reason |
|---|---|---|---|
| uzu `ce09ce3` TLSF | B− allocation candidate, zero owners | **RULE** R1 `two-level-segregated-fit-suballocator-bounded-empty-cache` (allocation) | `tlsf\|segregated` = 0; entries_160 bulk-owner routing, gpu_18 aliasing scratch, arena-count packing are adjacent axes (compose) |
| llama.cpp `f48d38c` zero-size | B− thin | **CLAUSE folded into R1** | same invariant guarded at the other pole (uzu asserts `size > 0` at allocate; ggml no-ops the release) — too thin standalone, load-bearing inside the free-list law |
| tensorfold `ecb85050` PLE cap | face-or-? | **RULE** R2 `mapped-table-residency-byte-cap-refuse-on-failed-release` (io) | `madvise-random-for-key-gather-tables` owns the access hint, entries_37 one-shot load bypass, gpu_47 one-shot DONTNEED sweep — none owns a continuous per-row residency CEILING with the refusal semantics |
| tensorfold `e70cacde` warm turns | face-or-thin | **FACE** F1 on gpu_91 `warm-background-pass-quiet-hold-yield-chunking-cut-invariance` | the zero-GPU yield unwind (deferred retirement drained at idle) + the ops-after-yield == 0 receipt — sharpens the owner's FACE 1 |
| uzu `59e2a0a` MoE workers | face | **FACE** F2 on gpu_98 `per-generation-plan-table-unmeasured-generation-fallback` | the measured key gains the part-size (core-count ≥ 20) + variant axes; unmeasured combos keep the 4× incumbent |

Staged-cite corrections: the staged "entries_110 per-length-thread-pool" kin for `59e2a0a` was the wrong host — `per-length-thread-pool-selection` keys CPU pools by length; the measured per-silicon table owner is gpu_98.

## Landing

- `entries_192` ×2 (both suggestion-only NotBenchable-by-domain, `bench_spec: None` — the Batch-136 annotation class).
- Faces ×2 count-neutral, appended to the owners' `gpu_concept` text only (the G1 status store is keyed on pair digests — `ref_shape`/`opt_pattern` untouched, no re-emit owed).
- Fixtures `fixtures/b559_perf_fixtures.rs` 7/7 standalone rustc debug AND -O, zero warnings (the gate caught one authoring defect: the incumbent-cache tamper's distinct sizes summed under the cap, so the arm proved nothing — re-scaled to 64 KiB steps). The four embedded buggy/fixed snippets compiled + executed standalone as `--test` (4/4, zero warnings).
- Count web one-landing: mod.rs head + wiring, tests_02 (676→678 ×3), tests_04/05 + kernel witness (720→722), health_views (perf 722, total 2391), pins_manifest `--write`, README, AGENTS, `.docs/11_domains/rust_perf.md`.

## Residue recorded (not landed)

- uzu's large-buffer exact-match reuse (buffers above `min_backing_buffer_size` cached whole and reused only on exact size) is noted inside R1, not split out — a sizing policy of the same allocator.
- tensorfold `ecb85050`'s "bound created before the GPU load, handed over once both exist" is a two-resource construction-order clause — kin to the corpus's errdefer/ownership families; recorded in R2's notes only.
- Still staged (grep-verified unlanded at authoring): the 12-17 sweep's kernel_opt faces-or-thin rows llamacpp `4e3b93a`/`4530d1c`/`622b721`/`3f4c934`, cubecl `d03b432`/`20a8b53`, mlx `7c34b3e` (`e31e681`, `0482f049`, `eb96eaf3` already landed in B553), and the rust_perf tensorfold `f224f547` phase-keyed scratch lifetimes — the next pool batch.
