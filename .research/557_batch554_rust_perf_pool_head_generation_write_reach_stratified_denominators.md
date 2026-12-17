# 557 — Batch 554: the 12-17 delta sweep's rust_perf pool head

**Status:** LANDED — Batch 554 executed; rust_perf 714 → 717 (+3 rules, +4 count-neutral faces on their owners).

## Source + T0

- ml-explore/mlx @ `61e4d2d5f0b5ca01eaa6c4760960f394f05d2481` "Make config::update reach threads that already read a key (#5143)" (2026-12-17, MIT in-tree) — R1.
- ml-explore/mlx @ `b8f99ef985aef30aa5c2ceb0f301312df9ef9f26` "[Metal] Don't hold the residency lock during refresh (#5138)" (MIT) — R3.
- vllm-project/vllm @ `150ddcc` "[Spec Decode] Per-position acceptance rate over the drafts that reached each position (#67610)" (Apache-2.0) — R2 (+ its `vllm/benchmarks/latency.py:104-106` seeded-inputs rider → the F5 face on entries_98) + `6b5f943` (#74129, the handoff sort → F2) + `bb79da0` (#73551, the split-factor workspace → F3) + `c4cfd87` (#74683, the i32 weight-offset wrap → F4).
- T0: blobless clones `.raw/b554-{mlx,vllm}` at the 12-17 sweep pins (mlx `807cf1d88`, vllm `20c2094c5`) 2026-12-17; drift disclosed (mlx tip +2, vllm tip +69 — zero file overlap on any lead commit; the leads are ancestors of the pins); quotes byte-verified by two reader sheets (`/tmp/b554-sheet-mlx.md` 328 lines, `/tmp/b554-sheet-vllm.md` 269 lines).

## Staged-claim corrections carried (the reader sheets)

1. **R1** — the "scoped clear" is `scoped_configs().back().clear()` — the BACK fast-copy dict only; the front `scoped_update` dicts survive (load-bearing for the scoped-wins test :106-124). Commit body EMPTY (motivation lives in the 4 TEST_CASEs, incl. the motivating `MLX_METAL_RUNTIME_COMPILE` runtime-compile-switch case). All memory orders relaxed (factual note, not asserted).
2. **R2** — the reach census PRE-EXISTED in the parent (the commit adds the DENOMINATOR EXPORT, not the reach counting); the commit is HALF PYTHON (the staged "Rust metrics rule" read corrected — the law is cross-stack: doc + Python log + Rust log + both bench readers); commit body trailers-only (motivation lives in the doc paragraph + the `SpecDecodingProm` docstring).
3. **R3** — NO measured numbers (motivation is the in-diff comment verbatim) and NO tests. THREE enabling halves decomposed: (A) snapshot-release scope, (B) per-instance lock tier, (C) shared_ptr ownership — all three required; the staged face-or-rule resolved RULE (the corpus owns none of the three together).
4. **Sweep-stage cite errors corrected at authoring**: the config-shadow owner is `entries_127` (not the staged row's entries_157); the sort-access owner is `entries_115` (not entries_166); R3's staged "kin entries_161 lock-choice" cite pointed at the ttsort batch — the real kin are entries_02 (tokio-guard-across-await) + entries_166 (deferred-path-lock-custody-scoped-to-call).

## Landing

- `entries_189` ×3 (ALL suggestion-only NotBenchable-by-domain, no GOAT cells — the Batch-136 annotation class):
  - `thread-local-config-caches-self-invalidate-by-generation` (caching) — write-reachability by epoch, not by sweep; LAZY self-invalidation at each thread's OWN next read; the back-dict-only precision clause (scoped wins survive foreign updates).
  - `stratified-rate-denominators-by-reach-cohort` (measurement-honesty) — the denominator is the REACH cohort (a draft of length n counts at 0..n-1 only); unreached stratum NaN/absent never zero; the denominator counter ships beside the numerator with the same labels; global means stay global by design.
  - `refresh-snapshots-under-lock-slow-work-per-instance-locked` (concurrency) — snapshot under the coarse lock → unlock → per-instance slow work under per-instance locks → re-lock; the documented coarse-before-instance order; ownership that survives the unlock.
- Faces ×4 count-neutral on their OWNERS: entries_115 `sort-access-batch-by-storage-key` ← vllm `6b5f943` (the unconditional HANDOFF sort; sort-the-output-never-the-producer's-selection-order clause; the victims-unchanged falsifier discipline); entries_155 `kv-growth-demand-doubling` ← vllm `bb79da0` (sticky workspace sized by the runtime split factor; the stride-and-bound move-together clause); entries_gpu_149 `i64-index-promote-before-stride-multiply` ← vllm `c4cfd87` (the HOST-CPU pole; DeepSeek-V3 trigger numbers 7,486,832,640 > 2^31; the sibling-twins-patched-together clause); entries_98 `benchmark-input-distribution-realism` ← vllm `150ddcc`'s latency.py rider (the SEED axis: a bench whose metric depends on random inputs must seed them).
- Fixtures `b554_perf_fixtures.rs` 20/20 standalone rustc debug AND -O, zero warnings (the gate caught 4 authoring defects en route: the reach census's grand total is TOKENS not attempts; the mean-accepted-length arithmetic 2.0 not 2.25; a race-tight tamper bound; a reference-drop no-op in the ownership arm — all repaired pre-entry).
- Gates: default lib 4222/0; rust_perf_bench lib 4261/0; clippy -D ×3 postures clean (28 doc-markdown mechanicals healed via the rulewright's own fix lane, 34 edits compile-gated); fmt gate PASSED (1152 files); retrieval gate suite 31/0 (floors HELD, no re-pin); pins_manifest --write (717/538); G1 census PASS 363 green / 0 FAIL + the status store re-emitted 1264 rows (the Issue-260 rule discharged — the gpu_149 face is count-neutral); count web one-landing (tests_02 annotated 670→673 ×3 sites + serde; tests_04 + tests_05 ×4 + the long-chain re-pin; kernel tests.rs witness 19045; health_views corpus line + tree total 2373→2376; batch537 manifest-pin comment; mod.rs head + entries_189 wiring; AGENTS + README + .docs/11_domains).

## Residue recorded (not landed)

- R2's prefix-order parse guard (per-pos counters matched before totals — their names extend the totals' names): a name-collision hazard the corpus owns generically in the io families — recorded, never a rule.
- The NaN-formatting parity clause (Python prints "nan", Rust "NaN" — the log matches Python): a rendering detail, folded into R2's notes.
- R2's internal breaking change (the Rust accumulator `spec_num_drafts: u64` → `spec_draft_tokens_per_pos: Vec<u64>`): the wire-shape cost of the law, disclosed in-rule.
- The 12-17 sweep's remaining rust_perf rows (uzu ce09ce3 TLSF allocator, llamacpp f48d38c zero-size free-list blocks, vllm c4cfd87 landed as F4, tensorfold e70cacde/ecb85050, uzu 59e2a0a) stay staged for the next pool batch; the sec pool (the tensorfold agent-policy cluster + c6e6f67f) and the kernel_opt faces-or-thin rows are the other remaining heads.
