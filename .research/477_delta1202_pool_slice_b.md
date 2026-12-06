# Research 477 — the 12-02 delta-sweep staged pool, SLICE B (Batch 460 / Plan 444)

**Status:** LANDED 2026-12-07 (zed-b460@m3, epoch 1796583335 — claim dc61e4c8 pushed pre-work, discharged by the landing).

## The slice

Batch 459's landing row restaged slice B as the next mining window's head. This batch landed it:

- **R1 `marker-compensation-gated-on-verified-strip-pipeline`** (sec InputValidation suggest-only) — vllm @ `429733c` #70583 (Apache-2.0). sec 123→124. The gate: a compensation derived from a config-DECLARED marker is admitted only when the decode half VERIFIABLY performs the loss (the enumerated whitelist: Replace(marker→" ") → space-keeping middle steps → leading-Strip start ≥ 1); the missing-id guard rides it.
- **R2 `checkpoint-replay-reaccepts-never-reverifies`** (kernel_opt D) — llamacpp @ `a14280f` #33373 (MIT). The ONE-line gate drop + `server_accept_replay`'s own comment. The dispatch condition keys on the replay STATE alone; recorded tokens re-ACCEPTED (sampler advanced over each position — the discarded sample call IS the advance), never re-verified; greedy determinism licenses the temp-0 skip, temp>0 re-verification re-draws and diverges; accepted == draft+1 so the checkpoint-restore path is never taken.
- **R3 `remote-capability-reported-by-query-never-blanket-supported`** (kernel_opt D) — llamacpp @ `cdaf1d9` #32532 (MIT). The proxy capability-truthfulness law: per-node queries FROM the backing implementation, exact key + coarse key AND-ed over the family (answers unseen shapes), never a blanket constant; one-at-a-time for cache misses; the reserve graph in one round trip.
- **R4 `store-fence-keys-on-write-candidate-superset`** (rust_perf concurrency, NotBenchable-by-domain) — vllm @ `bf60474` #68860 (Apache-2.0). rust_perf 501→503 / notbenchable 345→347. The fence-predicate completeness law: every write path in the window (own load destinations, sibling-unknown allocations, zeroing ids, CoW destinations, the forward's block table incl. reservations), never the tracked subset; the asymmetry pins the superset direction; completed stores exempt; null slots are not blocks.
- **R5 `streaming-first-chunk-emits-before-the-batch-threshold`** (rust_perf io, NotBenchable-by-domain) — llamacpp @ `eaa71ea` #33512 (MIT). The stream-head-vs-steady-batch split: first emission at one frame, steady chunks at the throughput batch, flush bypasses; a uniform threshold adds its full window to head latency.
- **F1** the grid-stride STRIDE/OFFSET AGREEMENT face on `grid-stride-loop` (entries_popcorn) — llamacpp @ `7650021` #33140 (MIT): the start offset carried the 2x elements-per-thread multiplier, the stride did not — overlapping writes + redundant iterations; stride = elements_per_thread x total coverage. Count-neutral.
- **F2** the softplus-log1p face on `kl-penalty-exp-minus-d-cancellation` (sec) — llamacpp @ `7d58ebd` #32957 (MIT): `log(1.0f + exp(val))` → `log1p(exp(val))` in topk_moe, the log1p twin of the expm1 arm. Count-neutral.
- Thin rows read at T0: `7650021` → F1 above; `7d58ebd` → F2 above + the pattern-generalization half (denom node SCALE-vs-CLAMP keyed-offset matcher → a pattern function classifying the denom op) recorded never landed (weak); `cdaf1d9` → R3; `eaa71ea` → R5. All four consumed, nothing dropped.

## T0 receipts (2026-12-07, blobless clones `.raw/delta1202/`, removed at close)

| repo | tip at T0 | commits resolved | quotes |
|---|---|---|---|
| vllm | `b338d208` (moved past the 12-07 pool pin `9991f6d7`) | 429733c, bf60474 | byte-verified (429733c detokenizer_utils.py + the 113-line test; bf60474 scheduler.py + the five-arm test matrix) |
| llama.cpp | `8e821c7` (moved past the pool pin `0df40737c`) | a14280f, 7650021, 7d58ebd, cdaf1d9, eaa71ea | byte-verified (a14280f the one-line diff + server_accept_replay body + its comment; 7650021 the stride one-liner; 7d58ebd the comp diff + the host matcher diff; cdaf1d9 the commit body verbatim; eaa71ea the gen/impl diffs + the helper contract) |

The thin-row 7-char prefixes were staged without full SHAs and resolved at the clone (llamacpp history is complete in a blobless clone).

## The en-route defect ledger (the gates working)

1. **b460_sec r1e (the fixture): the restore-idempotence misread** — the draft's tamper arm assumed an ungated restore double-spaces a strip-then-replace decode; the model (like upstream's `_restore_leading_spaces`) measures EXISTING leading spaces, so that layout is safe. The honest tamper is the rewriting-middle / no-decoder layouts (decode never dropped a space; the ungated restore invents one: "_a" → " _a"). Fixed to the honest class.
2. **b460 r2d (the fixture): the missing final push** — `accept_replay` returned draft tokens only; the real function returns draft+1 (the final position sampled fresh). Fixed; r2a's expectation updated to [7,8,9,200].
3. **b460 r3c (the fixture): the always-true device** — the arm's `b` op needed an honest false; the device model refused only op 42. Fixed to `s.op != 4` (then embedded arms to the same shape).
4. **b460_perf r5a (the fixture): the tail-chunk math** — total 30 leaves a 1-frame remainder that waits (the threshold holds); the draft asserted a 6th chunk. Fixed to [1,7,7,7,7] with 1 buffered (the flush arm covers the remainder).
5. **The G1 cascade, catch 1: the AND-narrowing arm's device model** — the embedded opt arm's `b` node (op 4) was inside the device's SUPPORTED set (`op != 42`), so the honest-false assert failed. Fixed: the device refuses op 4 too.
6. **The G1 cascade, catch 2: the coarse-cache short-circuit sequence** — the rewrite put the false evidence (shape 999) in the SAME coarse family as the true node; the coarse key short-circuits before the device query, so the false never enters the family (the coarse answer is optimistic-for-support by design — upstream's accepted cost). The honest AND-narrowing demo uses a separate family: op-4's false node queried first, then an unseen op-4 shape answers false with no round trip. Fixed to that model; the embedded arm now exercises exact replay + AND narrowing + the miss query.

## Gates

default lib 4087/0 · no-default 1089/0 · rust_perf 4087/0 · rust_perf_bench 4118/0 · kernel_opt 4087/0 · sec 4593/0 · clippy −D ×4 postures clean (5 mechanical doc_markdown findings + the fixture edits' leftovers fixed via `cargo refine fix` compile-gated) · retrieval floors BOTH lanes HELD 30/0 no re-pin (246s/244s) · fmt gate PASSED (2 unpinned formatted: router.rs + tests_05.rs) · pins_manifest --write (kernel_opt 1167→1169, rust_perf 501→503 / notbenchable 345→347, sec 123→124) + prose AGREE · G1 census --full PASS 311 green / 0 FAIL / 858 parse-only / 1169 rows + the status store re-emitted same commit (the Issue-260 discipline: entries_gpu_181 joined BOTH censuses at landing — expected_corpus_files 1..=181 + the count pin 182 + per_file_entries).

Count web one-landing: AGENTS (the three domain heads + the table rows) · README table · .docs/11_domains (rust_perf.md + kernel_opt.md + sec.md live rows) · health_views (kernel 1169 / perf 503 / sec 124 + the tree total 2003) · tests_02 annotated 455→457 ×3 · tests_04/05 re-pins ×5 + the kernel-side witness · the kernel Dispatch category 292→294 (mod.rs header + tests.rs) + the 37 pins_manifest assert chains re-pinned · router.rs total pin · the batch1 stub-concept pin moved to prefix form (the B125 lesson).

GOAT axis: EMPTY by grade (all suggestion-only / decision-content, no proposer surface) — battery NOT owed, asserted. Score-bench/freeze NOT owed (zero clippy_lints delta — asserted). Release-set binary rebuild NOT owed (no proposer surface — the convention).

## What remains

Nothing staged from slice B — the 12-02 delta-sweep pool is fully consumed (slice A: B459; slice B: this batch). The next mining slot opens a NEW distill verdict or the post-mining intake. The meshoptimizer seal body-LOD quadric issue stays sibling-owned (plan 442 T7, unchanged).
