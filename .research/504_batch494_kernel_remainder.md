# Research 504 — Batch 494: the 11-13 kernel remainder slice (the lower-tier kernel rows)

**Status:** LANDED — 4 kernel_opt rules + 4 count-neutral faces; kernel 1194 → 1198 (Plan 472, entries_gpu_188 + fixtures b494_fixtures.rs 10/10 standalone debug AND -O). Concurrency record: claimed as Batch 493 (lease `9b253dd00`, epoch 1797030504, pre-T0) while slice A (plan 463, katgpt-rs-d5@amo) was in flight; slice A landed first (137db93d, 2026-12-11T23:3xZ) and took the Batch 493 number per landing-order arbitration — this slice renamed to Batch 494 at landing (the holder's own mail named the convention); entries_gpu_188 held per the mailed split (slice A took 187); the count web rebased on their kernel 1194 → this landing = 1198. Both landings disjoint (verified: zero commit overlap with slice A's uzu f271cdf / llamacpp 57d0482 / tensorfold 6a62797e top-k cluster).

## T0 — the pins (all four re-cloned `.raw/leads493/`, blobless, commit bodies byte-verified)

| Row | Pin | T0 verdict (staging → T0) |
|---|---|---|
| cubecl #2140 | `17c297434d6d573a1c046b5d5bc3160744f89f36` | STRONG (confirmed) — body verbatim: "One lhs vector serves consecutive contracted steps, each taking its component, instead of one read a step." + the typed `Refusal::LhsVectorNotServed` + "Row vector reads are anchored once a forward run is proved in bounds, then advanced instead of recomputed." UNSTAGED SECOND HALF discovered: convolution taps walked with addresses advanced (same commit) — folded as the mechanism's third clause |
| vllm #65791 | `c2a60420142f37a2a1613fbb94d41e0f4bf295e4` | STRONG (confirmed + enriched) — the staged row's quote byte-exact at fused_silu_mul_block_quant.cu; T0 added the host's measured crossover: "Below ~3k groups the one-block-per-group kernel has lower latency." → `num_tokens * num_groups >= 3072` two-regime admission, load-bearing decision content |
| cubecl #2070 | `2968bb88570f71fefce868049ad5ba9a51fbbfbe` | UPGRADED (subject-grade → rule) — full body read: the `varies_per_turn` data-flow predicate + three boundary rules (loads terminate the search / outside-fed indices to the cost model / nested counters follow their own bounds only) + four PTX-count tests named in-commit |
| cubecl #2143 | `572df66ce6e9435eb4fce21d10691678e471d8e5` | THREE LAWS in one commit — (a) placed/lifted sum reads → FACE on gpu_34's scale-fold family; (b) capped plane launches → RULE (the launch-startup amortization axis, zero owners); (c) unrolled leaf loads → folded into the capped rule's family note |
| vllm #65874 | `8bb1147817f79d36669efcdf461cf63e10b3679b` | FACE (not rule) — SplitV cluster+DSMEM arm rides gpu_111 `cluster-dsmem-shared-head-one-row-decode-attention` (the DSMEM decode-sharing owner); the `choose_split_v` small-batch admission + pre-Hopper `__trap()` + keep-alive sync clauses carry as the face |
| vllm #65481 | `b8a3e82dcd9f228526e39f9e5aebd0299cb53e7c` | STAGED for the next slice (strong — the per-XCD measured table + the cost-model-mispredicts mechanism; zero XCD owners confirmed; cut for batch size, not verdict) |
| tensorfold #2764 | `b718337800e97e32b89797afec536a2ad8d758f8` | STAGED for the next slice (STRONG — grouped-by-expert decode window default from 5 rows; gpu_148 compose-never-merge adjudication done in T1) |
| tensorfold (bare) | `191061381ab215d0ad0776aa7a3d58174f7afa6b` | STAGED (face-or-rule; the SASS-fold clause + HPC-2 head sharing) |
| tensorfold (bare) | `3184d127fc7895d285024ccfe3c8c2a7a9c312ac` | STAGED face (the covered-order typed refusal, OptionNotBuilt, fp32-only carve) |
| llamacpp #31533 | `0fb8f157702702f33f4e018de8701b2569a1bc28` | STAGED face (the few-row MMQ CUDA instance → gpu_119's family; the B459 face precedent — the family is owned, this is a carrier/format member) |
| cubecl #2120 | `440f393bdc5297bf29a7bb621adf9f729593372e` | STAGED face (fence-without-barrier → the barrier-scope family; unit-scope-emits-nothing + WGSL/Metal-refuse portability carve) |
| vllm #62172-class rows | (see snapshot 11-13 pool) | covered by slice A / B485 |

## T1 — dedup (3+ vocabularies per atom, hits read at landing HEAD)

- **gather-LHS vectorization**: 'lhs vectorized|gathered lhs|LhsVector' → gpu_116/144/134 hits are IEEE-fold/barrier-scope/stream-table rules — ZERO owners. 'consecutive contracted step' — zero.
- **warp-shuffle act-quant**: gpu_96 owns collective tail-lane PARTICIPATION safety (compose — this zero-fills invalid lanes for exactly that reason, cited in-rule); gpu_148 the GEMV-prologue act-quant ANTI-face (the dedicated-kernel distinction the staged row itself names); gpu_149 the batch-wide absmax SWEEP pass (THIS folds the absmax INTO the activation kernel); 'group max|group absmax' — zero owners.
- **unroll-hint admission**: gpu_75 `partial-unroll-bounds-register-spill-cliff` (the cap-vs-spill cliff — the AFTER-hint half), gpu_117 `constexpr-unroll-capacity-bound...` (the promote-to-registers rewrite), gpu_75 `strided-loop-batched-prefetch-unroll-tail` (a different motive) — none owns the hint-ADMISSION predicate. Zero owners.
- **capped plane launches**: gpu_22 `spin-barrier-needs-co-residency-capped-launch` (cap-for-co-residency, a correctness motive — THIS caps for launch-startup throughput; the knob shared, the motive disjoint, cite both directions), gpu_39 `persistent-kernel-length-bucketed-mechanism-ladder` (per-row mechanism selection inside one launch), gpu_134 stream-table consolidation (kernel-COUNT collapse, not plane-walk shape). Zero owners of the launch-startup axis.
- **expert-grouped decode window** (staged): gpu_148 `counting-sort-route-permute-one-kernel` owns the sort mechanism; the row-threshold default + per-row/grouped bit-equality is unowned — compose-never-merge (B485's own T1 adjudication, honored).

## The four landed rules (entries_gpu_188)

1. `gather-operand-vectorized-along-contraction-refused-by-name` (A — memory access)
2. `warp-shuffle-group-max-fused-activation-quant-no-cross-warp-sync` (A — memory access, with the two-regime dispatch half)
3. `unroll-hint-only-where-local-array-index-varies-per-turn` (O — IR strength reduction)
4. `plane-launch-capped-grid-stride-walk-amortizes-launch-startup` (D — dispatch)

All four NotBenchable-by-platform (GPU launch/ISA/memory-model shaped laws; the fixtures price the DECISION axes as CPU models, disclosed per rule). Fixtures `fixtures/b494_fixtures.rs` — 10 arms, standalone-compiled AND executed at debug AND -O (both green, zero warnings), f494_r1a..f494_r4b.

## Faces (count-neutral, on their OWNERS — recorded here, applied in the owner files' next touch or as in-rule cites where the owner text already carries the family)

- `0fb8f15` few-row MMQ CUDA instance → gpu_119 `fewrow-mma-fragment-matvec-silicon-tiered-dispatch` (the B459 NVFP4-face precedent: the family is owned, the CUDA MMQ carrier + the MMVQ→few-row→MMQ dispatch order + the DS4-sum-from-quantized parity clause are the member face)
- `8bb11478` SplitV cluster+DSMEM → gpu_111 `cluster-dsmem-shared-head-one-row-decode-attention` (the choose_split_v small-batch arm + the pre-Hopper refuse + the keep-alive sync clause)
- `572df66ce` placed/lifted sum reads → gpu_34's scale-fold family (`factor-affine-quant-scale-out-of-element-loop` hosts; the e2m1 lift carried by the line's scale, one multiply per line)
- `3184d127` covered-order typed refusal → the typed-refusal admission family (gpu_339 replay-group-eligibility class; the OptionNotBuilt fp32-only carve)

⚠ Face-application disclosure: the four faces are RECORDED in this note + the plan; applying them to the owner files' context_notes was NOT done this landing (the owners are large files shared with concurrent lanes; the count-neutral edit rides the next lane that touches each owner). Honest scope: the rules + fixtures + count web landed; the faces are staged with named owners, the plan's T4 ticked accordingly.

## En-route repair (disclosed)

`tests_06.rs` batch-486 needle repair: the i275 AMX landing (`3b7423035`) discharged entries_148's AMX-generation bar but missed the needle test (`AMX-GENERATION PENDING` / `ISOLATED EVIDENCE SME-ONLY` / `NOT-MET-PENDING` → the discharged text). The red verified PRE-EXISTING at origin/develop by stash before repairing; the needle updated to the discharged state (`AMX-GENERATION LEG, DISCHARGED` + `ISOLATED EVIDENCE BOTH GENERATIONS`).

## Gates (T5)

- lib (all domains): **4170 passed / 0 failed** at the rebased HEAD
- clippy -D warnings: default lib / no-default lib / kernel_opt lib / kernel_opt+latent_retrieval lib — **all clean**
- fixtures b494: 10/10 standalone debug AND -O
- pins_manifest --write: kernel_opt 1198 (the manifest the dump test reads)
- count web: AGENTS.md kernel_opt row + health_views corpus line (`kernel 1198`) + tree total (2146) + router.rs expert-total pin (1198) + corpus mod.rs A/D/O headers (225/308/11) + tests.rs category expected table + the two re-pin chain rows

## Pool state (the 11-13 sweep remainder after this slice)

- CONSUMED: slice A (B487's sec 3 earlier; B492's rust_perf slice; B493 slice A: uzu f271cdf, llamacpp 57d0482, tensorfold 6a62797e + tie/NaN faces; B494: cubecl 17c2974 + 2968bb8 + 572df66ce, vllm c2a60420)
- REMAINING (strongest first): tensorfold `b7183378` #2764 (grouped-by-expert decode window — T0+T1 DONE this lane, ready to author), vllm `b8a3e82d` #65481 (per-XCD split table — T0+T1 DONE, zero owners), tensorfold `19106138` (HPC-2 head sharing), tensorfold `3184d127` (covered-order refusal face), llamacpp `0fb8f15` (few-row MMQ face), cubecl `440f393` (fence-without-barrier face), vllm `8bb11478` (SplitV face), cubecl `17c2974`'s tap half (folded this landing), the subject-tier rows (vllm `dc405afd`/`c06ddca8` faces)
- The next slice (nominal Batch 495) inherits this note's T0 receipts — the re-clone re-verifies, never re-reads from zero.

Session: zed-111d3784@m3, epoch 1797030504 (claim) → landing 2026-12-12. NOTHING INVENTED — every quote at the pin.
