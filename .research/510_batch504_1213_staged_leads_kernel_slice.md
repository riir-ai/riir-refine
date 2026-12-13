# Research 510 — Batch 504: the 12-13 staged-leads kernel slice (cubecl `#[likely_uniform]` + llamacpp routed-slot index width + hexagon narrow-consumer epilogue fusion)

**Status:** DISTILLED — landed as Batch 504 (Plan 482), verdict recorded at the landing commit
**Pool:** `.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 12-13 delta sweep" (zed-7810781d@m3, 2026-12-13T~04:3xZ — the ~19.5h window after the 12-12b sweep's close)
**Claim:** zed-7810781d-successor@m3, epoch 1797136482, pushed `4ead6bf6e` (the push is the arbiter; two amo i281 commits interleaved on fetch, rebase clean)
**Corpus:** kernel_opt 1211 → 1214 (3 rules, entries_gpu_195) + 4 count-neutral faces on their owners; total 2186 → 2189

## T0 — clones, pins, quote verification

`.raw/leads1213b/` blobless shallow-since 2026-12-11:

| repo | pin | license | HEAD state |
|---|---|---|---|
| tracel-ai/cubecl | `6ef45d13e28b51b24c035f1f07d6400168e5e40b` #2454 + `f9868a4bef6ed301ffc93e6092abd2a8f620734d` #2406 | Apache-2.0 (LICENSE-APACHE in-tree, dual MIT) | HEAD == pin EXACT (the pin IS origin/main's tip at clone time) |
| ggml-org/llama.cpp | `b7eeced21d8310ff20ff920138e25fd64bfa070d` #34505 + `8612d6819788aa8a8e454b16a1f648e3e8b917fe` #34506 | MIT | pins present in the shallow window |
| vllm-project/vllm | `a38bef81d6f4f0bc4f48c3567f6db8e6fab2b7bf` #71490 + `80cb7043f6e1c8a7554a677054de3c93a3a408d2` #71803 | Apache-2.0 | pins present |
| ashhart/tensorfold | `bd80c7c0adb25d503508121a76aa28585beed62a` | Apache-2.0 (LICENSES/ dir for third-party components) | pin present |

Every quote byte-verified at its pin. The staging's three disclosed gaps read clean at T0: R1's PRE-snapshot files (`pre.rs` + `comptime_short_circuit.rs`) read IN FULL; FACE-3's diff (`linear.py` + `vision.py`) read IN FULL; FACE-4's diff (`artifact.rs`) read clean — the shallow-clone scaffold noise did not recur in the blobless clone.

**TWO staging corrections carried:**
1. FACE-1's owner is `entries_97` (the rule lives at `src/domains/rust_perf/corpus/entries_97.rs:36`) — the staging's entries_96 cite corrected en route.
2. R1's commit message names `Iterable::expand_with_no_speculate` — the PRE-RENAME spelling from the stacked commits (the PR was authored as `#[no_speculate]`, renamed to `#[likely_uniform]` inside the squash); the landed API is `expand_with_likely_uniform`. Quoted with the rename noted.

**Staging-grade drops: none** — all 7 rows survived their body reads.

## The three rules

### R1 `likely-uniform-branch-loop-hint-skips-speculative-pre` (cubecl #2454, category D)

The uniform-branch hint vs speculative code motion: a source `#[likely_uniform]` on a branch/loop whose condition or bound is plane-uniform keeps the optimizer's speculative PRE from crossing the boundary. The mechanism paragraph (cubecl-book, verbatim at the pin) names the failure mode ("When each branch reads different memory, such as one input out of many, that turns one read into a read per branch") and the hint's semantics ("The optimizer treats that branch as uniform for speculative code motion, so it does not speculate across the branch. The hint does not require the condition to be uniform for correctness."). THE HINT IS PERF-ONLY — a wrong hint forfeits a hoist, never breaks execution.

The machinery (all read in full): the attribute parses on if/for/while/loop; the IR unit attribute keyed "likely_uniform" (`dict_key!(LIKELY_UNIFORM_ATTR, ...)`); `Iterable::expand_with_likely_uniform` (default ignores; the runtime range/slice/indexed/adapter/tile iterables mark the loops they create, never body loops); `WhileBuilder::new_with_likely_uniform`; `register_range_loop` RE-SETS the marker on the range→while rewrite; `copy_likely_uniform` at all three branch→scf to_scf sites; the PRE guard gates on `!is_likely_uniform(ctx, region_op)` BEFORE `is_region_terminator_divergent` — the solver's verdict is bypassed by the attribute. The proof: `pre_likely_uniform_branch_keeps_shape_conditional` — unmarked the hoisted `cube.shape` lands in the entry (entry 1 / then 0), marked it stays in the arm (entry 0 / then 1), total 1 either way.

Grade B. NotBenchable-by-platform. Zero corpus owners (the sweep's greps re-run at 3+ vocabularies at authoring HEAD — the `speculat` corpus vocabulary is all speculative-DECODE; `broadcast-uniform-skip-reduce` gpu_02 is a REDUCTION law; `hoist-group-invariant-scale-out-of-word-loop` gpu_01 is the MANUAL hoist, the inverse posture; gpu_172's elect-sync owns the DEVICE-side issue form).

### R2 `routed-slot-index-width-covers-global-slot-domain` (llamacpp #34505, category O)

The routed-domain index-width law: a locally-computed gather index derived from a router/dispatch table must cover the ROUTED DOMAIN's cardinality, never the per-call row count or a sibling variant's dtype. The specimen: `kernel_moe_reorder_b` computed `ushort activation_idx = router_idx / map_ratio;` over a uint router table whose producer writes `post_router[out_pos] = n * topK + k;`; past 65,535 routed token-expert slots every row wraps and the GEMM reads ANOTHER TOKEN'S activations — "test-backend-ops MUL_MAT_ID q8_0 n_mats=16 n_used=16 n=65536 (1M routed rows) fails with ERR 1.87 on the X2-90". THE VARIANT-DIVERGENCE TELL: the f16 variant already used uint — the two variants of ONE reorder kernel disagreed on their local index width, and only the narrow one was the defect.

Grade B− (decision content — the win metric is correctness; NotBenchable-by-model). Adjacent-DISTINCT from gpu_149's `i64-index-promote-before-stride-multiply` both directions (that rule's PRODUCT wraps in the address math; this rule's VALUE wraps before the address forms); gpu_138's gridDim.z ceiling is a different silent 65,535 wall; gpu_185's u16 pair-table is the deliberate-narrow-with-typed-guard OPPOSITE posture.

### R3 `narrow-consumer-chain-fuses-into-on-chip-producer-epilogue` (llamacpp #34506, category C)

The narrow consumer chain absorbed into the producer's on-chip epilogue: token-major SSM_CONV runs in-place VTCM epilogue stages with segment-based output routing, and the downstream Q/K RMS_NORM+SCALE (L2Norm) ops fuse INTO SSM_CONV — "to eliminate DDR round-trips and 48 ops per forward pass on Qwen3.5 / GDN models" (commit body verbatim). The admission machinery is the transferable law (every gate a correctness proof, every refusal a `continue`): token-major + not-already-L2; conv_dst not OUTPUT-flagged; single-use per consumer (`htp_graph_tensor_uses != 1 → refuse`); q/k destinations disjoint + disjoint from the producer's own I/O; equal eps; zero scales default to 1; the fused-count cap; AND THE GRAPH-LEVEL LAW — "// Graph-level check: every other user of conv_dst must be a view strictly in [k_end, d_inner)" — the elided-intermediate independence law (gpu_190's) re-instantiated at the producer-epilogue site. The segment descriptor table routes each slice to its own destination (Q and K fuse into ONE epilogue without merging outputs).

Grade B (the slice lead — the measured two-atom win, round-trips + 48 ops/forward, source-reported; NotBenchable-by-platform — Hexagon HTP, no validator host). Kinship: gpu_72 is the CONSUMER-side fold direction (compose both directions); gpu_163's splitk-consumed-in-place is the reduce absorbed into a consumer's READ vs this chain absorbed into a producer's WRITE; gpu_03's epilogue-must-be-workgroup-local binds the epilogue this extends.

## The four faces (count-neutral, on their owners)

1. **entries_97 `output-buffer-prezero-when-kernel-writes-all-rows`** ← vllm `a38bef8` #71490: the single-token sampler count is OUTPUT-ONLY (`num_sampled = 1 if IS_SINGLE_TOKEN else tl.load(...)`), `new_ones` → `new_empty`; the in-source test `test_single_token_sampled_counts_ignore_stale_buffer` (a stale-7s buffer sliced [:4], the chunked-prefill flip arm) is the write-completeness canary's second shape. The staging's entries_96 cite corrected.
2. **entries_133 `two-class-eviction-unleased-before-leased`** ← tensorfold `bd80c7c0`: the eligibility predicate threads BOTH policy orders (`victimEligible` with the inline filter in mainIn + the decayed twin); the test name is the law verbatim: "cache pool: unbacked first victim cannot hide backed capacity under either policy" — both policies × both orderings of the backed entry.
3. **entries_gpu_175 `affine-bias-term-trailing-group-axis-mma-hi-lo-sums`** ← vllm `80cb704` #71803: the fp32-dense sibling — the vision bias joins the SAME kernel's epilogue (never a separate pass), the `_unfused` identity inline-asm is the rounding-order barrier ('Adding to a tl.dot result folds the addend into its MMA, which changes the rounding order; this keeps the add separate.'), added ONCE after the loop. The staging's "bias-in-K-group" phrasing corrected (bias-in-epilogue-of-the-same-kernel).
4. **entries_gpu_03 `fast-math-contraction-behind-feature-flag`** ← cubecl `f9868a4` #2406: the BACKEND-GLOBAL default is the third pole — Metal compiled every kernel with the driver's fast-math default (`setFastMathEnabled(!source_forbids_contraction(source))`), so the same IR disagreed with CUDA/HIP/CPU numerically; the parity fix makes the backend safe-math (`MTLMathMode::Safe` + Precise functions) and keeps contraction per-kernel via the source pragma. The staging's "per-kernel opt-in" framing corrected (the two-layer posture: backend-global safe math + per-kernel contraction intent).

## Gates (the landing record)

- Corpus: kernel_opt 1211 → 1214 (entries_gpu_195: mod+extend, KERNEL_CATEGORIES D/O/C +1 each, goat_g1 census `1..=195` + `names.len() == 196` + the chain note, per_file_entries macro +1). rust_perf stays 622; total 2186 → 2189.
- Count web one-landing: README.md:96 + AGENTS.md §kernel_opt (the B504 row prepended) + `.docs/11_domains/kernel_opt.md` (prepended, the B501 row de-"now"-ed) + `router.rs:480` count-pin comment + `corpus/tests.rs` 5 assert-message chains (B504 row prepended + the ABSENT B501 chain row BACKFILLED — the en-route repair, the Issue-260 census-adjacent class: B501's landing skipped the tests.rs chains entirely, found at authoring) + `pins_manifest.py --write` (1211→1214) + `health_views.rs` (the `kernel 1214` line pin + the total 2186→2189 — the "manifest-driven" line is, the TEST pins are not).
- Fixture: `fixtures/b504_fixtures.rs` 13/13 arms standalone debug AND -O (the gate caught THREE authoring defects en route: the eq harness took values by value and moved a non-Copy enum — converted to `&T`; two raw-string conversions broke blocks carrying inner quotes — restored to `r#"..."#`; and the corpus-side pair posture hit E0659-class type shadowing — the R3 opt redefined `ForwardCensus` while borrowing the ref's `forward_naive` whose signature takes the ROOT type — the definition moved to the ref arm, the opt borrows through the glob per the pair discipline).
- Lib: 4183 passed / 0 failed (default posture, full). rust_perf lib 456/0. The G1 harness: census OK, population 342 fixture rules / 99 files (floors 248/72 HELD), R1/R2/R3 executed GREEN.
- Clippy: default + no-default + all-features lib, `-D warnings` — all three clean.
- fmt gate PASS (1077 files); numbering gate PASS (claim lint clean, 0 malformed).
- G1 full-run disclosure: the m3 box shows 13 PRE-EXISTING fixture-compile FAILs at HEAD (identical under `git stash` — B479/B480/B485/B490/B493/B494/B496-era rules: fp32-log-gauge / constant-fill / zero-spill / cauchy-schwarz / zero-kv-cross-attention / epilogue-transform / moe-router-row-threshold / segment-stage-chain / scale-bias-pair / frozen-reference / gather-operand / plane-launch / group-limited — the standalone rustc posture now hits E0599 `f16::to_f32`/`from_f32` + E0308 shape drift; a TOOLCHAIN-DRIFT class, NOT this batch's — none of the 13 are this batch's rules, all 3 of mine pass). The whole-population `--emit-status` is structurally filter-refused, so the store refresh queues on amo (the bmo exclusives block it) as a follow-up at the landing sha; the store's last refresh (5a693f1d7) is the B501-slice-1 precedent.

## P113

All three rules: the source's own landed decisions (cubecl's shipped API; llamacpp's merged fixes) — decision content, never outbound-PR candidates.

## Yield

3 rules + 4 faces from the staged 7-row pool (no drops). The 12-13 sweep's disclosed residue stands: tensorfold's ~318 unread non-merge commits (subject-triaged only) — the next sweep or a targeted TF lane deepens.

Session: zed-7810781d-successor@m3, epoch 1797136482
