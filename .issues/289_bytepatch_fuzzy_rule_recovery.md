# 289 — Can BytePatch recover missed Rust rule matches?
**Status:** T1 in progress · offline POC · 2026-12-17 · riir-refine retrieval lane
**Claimed:** codex-byte289@m3, 1797496246, expires 2026-12-19T08:30:46Z

Adapt the conditional classifier idea from [riir-rethink Issue 073](../../riir-rethink/.issues/073_bytepatch_esc_veto.md) to [Research 710](../../katgpt-rs/.research/710_Pixel_RGB_Chained_Head_Fusion.md). Can raw bytes identify applicable clippy_lints and rust_perf rules beyond the existing matcher at a fixed review budget? The verb checkpoint and RGB kernel timings provide no evidence of code recall or speed.

- [ ] T1 Freeze the [matcher](../src/draft/latent_matcher.rs) and independently label real spans. Separate rules absent from retrieval, rules ranked too low and structural rejections. Count verified opportunities in each group before training. Stop if support is inadequate.
- [ ] T2 Hold out repositories and template families before augmentation. Keep clones, renamed variants and fixed counterparts together. Include already optimized near matches and unrelated code. Pin splits, candidate budget, minimum support, false-positive and latency limits before fitting.
- [ ] T3 Compare incumbent, character n-grams, identifier-normalized AST fingerprints, bytes alone and conditional recovery. Train separately on GPU in riir-train and score offline with riir-infer-bytepatch. Use only observable misses or validation-calibrated ambiguity at dispatch. Predict rule family or clean, abstain on ties, weak evidence or artifact mismatch. Bind BLAKE3 pins to corpus, matcher, encoding and checkpoint. Preserve incumbent hits and all structural, proposer and compile checks.
- [ ] T4 Report paired outcomes by family on held-out code. Count new verified sites per million lines separately from rank improvements, lost hits, recall@5, top-1 precision, clean false positives, compile and semantic test results, full scan latency and peak memory. Require incremental verified discoveries over the best qualifying simple control within budget and no lost verified hits. A tie favors the simpler method. No automatic edits or serving dependency here.
- [ ] T5 Before removing this issue, commit and push the result to Research 710 in katgpt-rs, including negative or inconclusive outcomes. Replace the live issue link with durable benchmark and commit references, measured deltas, limitations and verdict. Verify the write-back on origin/develop and cite its hash in the riir-refine closure commit.

## T1 coverage census at d2322b767 (2026-12-17)

The historical 20 labels in `.benchmarks/data/049_t01/spans.jsonl` are stale
for this matcher. Intersect each row’s recorded `lints` set with the 122
distinct literal `lint_name` fields inside `build_seed_corpus` in
`src/domains/clippy_lints/corpus.rs`. Keep a row once per nonempty intersection.
Of 2,128 rows, 1,066 qualify across six repositories (1,063 distinct
`code_blake3` values). Of those, 1,046 have a null historical label and 187
have multiple eligible lints. Retain all eligible labels for replay and group
duplicate hashes before splitting. Report doc_markdown separately (518 rows).

This measures vocabulary coverage only. It does not establish proposability,
ranking, structural acceptance or rust_perf support. Replay the frozen matcher
against the full intersections before estimating recoverable misses.
