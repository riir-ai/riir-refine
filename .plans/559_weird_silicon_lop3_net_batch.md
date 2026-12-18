# 559 — weird-silicon `03-lop3-net` transcription batch (R2 kernel_opt + R1 rust_perf + B83 face)

**Status:** CLAIMED (zed-b559-lop3@4090, epoch 1797568342, expires 2026-12-20T04:45Z) — verdict MARGINAL C+, Research 561, delegated-owner session `13e91c04-43ba-49b6-9432-d9ea78ee5cca` r2 AGREE 2026-12-18; nominal Batch 557 (B556 in flight under zed-1f396ea7@4090, disjoint content — same-box same-tree coordination law: the landing rebase-until-landed on the corpus test-chunk + count pins)

**Claimed:** zed-b559-lop3@4090, 1797568342, expires 2026-12-20T04:45Z

Source: `alesha-pro/weird-silicon` @ `063d4e43b0018a066648b13bc0c42a55a02f220c` (tip 2026-12-16, MIT in-tree), scoped to `03-lop3-net/`. Nominal Batch: re-derive at claim (the one-head law; 542/547 were the live claims at the verdict).

## Goal

Land the two staged rules + one face from Research 561: the compiled-gate-network family seed (kernel_opt), the bit-sliced vote epilogue (rust_perf, beside B83), and the gate-graph DAG face on `bitplane-transpose-repeated-predicate-scan`.

- [ ] T0 — re-clone `.raw/weird-silicon` at the pin (or re-pin if the tip moved; two-pin diff), byte-verify every Research 561 quote (`export_imm8` layers.py:94-99, `pack_bits_swar` :23-45, `_CSAEmitter` compiler.py:50-165 + :247-267, the README SASS census rows); T0b close the unread residue: `train.py` body, `benchmark_cpp.cu`, `benchmark_and_profile.py`, `metrics/`, `sass/`.
- [ ] T1 — dedup re-verification at landing HEAD, both domains, paginated to exhaustion (the round-1 lesson): `bitplane|bit.?slic|carry.?save|wallace|harley|argmax|truth.?table|logic.?gate|difflogic` over kernel_opt + rust_perf + ane; the owners (B83, B509, R302, the lop3 dequant family, gpu_20/89/194) re-adjudicated in-row.
- [ ] T2 — author `entries_gpu_196`-class slot (kernel_opt): R2 `logic-gate-network-compiled-into-kernel-immediates-zero-vram` — B, family seed, suggestion-only NotBenchable-by-platform; decision content: weights-as-code (instruction budget IS the weight budget), the trilinear LUT3 relaxation + imm8 snap as the training bridge, SWAR eval + ping-pong wire banks, zero-DRAM co-execution with retained-BW% scoring folded from the verdict's R3, the Metal analog with all four corrections (bitop 2-input truth table, no 3-input LUT on G13 docs / unverified G16+, MTLFunctionConstantValues specialization route, compiler-CSE disclosure, residency unmeasured until G2); difflogic (Petersen NeurIPS 2022) + Harley-Seal lineage cited; adjudications in-rule vs B83 (layout owner, compose), B509 (selection axis), the lop3 dequant family (different class), lut-free-bit-spread (opposite move).
- [ ] T2b — author the rust_perf rule beside B83: R1 `bit-sliced-vote-epilogue-csa-tree-bit-parallel-argmax` — B−, benchable-shaped; the CSA tree (xor + maj full adders) producing a bit-sliced multi-bit count + bit-parallel argmax (comparator + MUX) over u64 lanes; Harley-Seal lineage cited.
- [ ] T2c — the count-neutral FACE on `bitplane-transpose-repeated-predicate-scan` (entries_05): "the learned-gate-graph DAG instance — same word-parallel boolean mechanism, the wiring topology is the model; ping-pong wire banks minimize register pressure."
- [ ] T3 — fixtures (`b560_perf`, standalone-compiled AND executed debug AND -O, original code only): R1's THREE-arm cell — (a) gate-graph + epilogue bit-sliced u64; (b) the realistic incumbent: B83's bitplane layout → transpose BACK to per-sample words → native `count_ones` per sample → scalar argmax; (c) fully per-sample evaluation; bit-exact vs the per-sample oracle over exhaustive small-net fixtures (all-256-input exhaustive for ≤3-input heads + seeded random nets). **PRE-REGISTERED decision: if arm (a) does not beat arm (b), R1 dies to a face on B83 (the honest-gap class — B83's auto-vectorization note) and the batch proceeds on R2 alone.** R2's fixture = the CPU model of the pipeline (pack → gate-graph SWAR eval → CSA popcount → bit-parallel argmax) proving bit-exactness vs per-sample evaluation, never a GPU claim.
- [ ] T4 — gates: rust_perf lib + kernel_opt lib + default lib; clippy −D (default + no-default + the touched-feature postures); retrieval floors both lanes; fmt bare-per-file on touched files.
- [ ] T5 — count pins one-landing: `pins_manifest --write` + the count web (AGENTS §Role, README, .docs/11_domains heads, health_views, the narrative chains, the annotated/benchable counters if they move, the kernel-side rust_perf witness).
- [ ] T6 — Research 561 status line update (DISTILLED → LANDED pointer + batch number) + this file's status + the queue-snapshot LANDING row, one unit.
- [ ] T7 — landing commit + `dual_allocation_gate` pre-push + teardown (`.raw/weird-silicon` removed at close).
- [ ] T8 — verdict-gate session id carried into the landing row (`13e91c04-43ba-49b6-9432-d9ea78ee5cca`); the Metal G2 POC cell stays OFFERED-not-filed (owner call) — never opened from this batch.

## Falsifiers (pre-registered)

- R1: arm (a) ≤ arm (b) at any size → face only (the T3 clause).
- R2: none owed (NotBenchable-by-platform, fixture model is the executed evidence) — but the T3 bit-exactness fixture failing to match per-sample evaluation kills the rule's inference-shape claim, and with it the batch.
- The face: count-neutral, no falsifier beyond the adjudication wording.
