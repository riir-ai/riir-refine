# Research 476 — Batch 459: the 12-02 delta-sweep staged pool, slice A (the mining record)

**Status:** LANDED 2026-12-07 (Plan 443; the batch record for the `## STAGED LEADS ADDENDUM — 12-02 delta sweep` pool + the 2026-12-04 T0 freshness receipt — this note is the LANDING record, the staged row is the verdict record)

## What landed (slice A)

FIVE rules + THREE count-neutral faces, all from the 12-02 leads-addendum pool
(amo-idle-1202@amo, 2026-12-02), T0 re-cloned at the pool pins 2026-12-07:

| domain | rule | source @ pin | grade |
|---|---|---|---|
| sec | `keyless-mode-destructive-route-loopback-only` | TensorFold `c824037d` (MIT) | suggest-only InputValidation |
| sec | `bind-scope-dialed-address-not-every-interface` | TensorFold `dfbf558b` (MIT) | suggest-only InputValidation (face-or-rule DECIDED RULE at T1 — the wildcard-BIND-SCOPE axis had zero owners) |
| kernel_opt | `restrict-derived-load-hoist-breaks-pdl-dependency-wait` (A) | llama.cpp `9e213cd` #33384 (MIT) | NotBenchable-by-platform |
| kernel_opt | `chunk-tier-stable-segmentation-under-host-parameter-variation` (E) | TensorFold `9f943b43`+`9651da0b` #5917 (MIT) | NotBenchable-by-domain |
| rust_perf | `global-config-read-through-thread-local-shadow` (caching) | mlx `b16ae445` #5024 (MIT) | NotBenchable-by-domain |

Faces: the `94f17f6` NVFP4 fewrow instance on `fewrow-mma-fragment-matvec-silicon-tiered-dispatch` (gpu_119) · the `01d5774` webgpu mul_mat_scale skip-sentinel pipeline-variant instance on `sentinel-id-skip-shrinks-work-set-zero-unowned-rows` (gpu_127) · the `be92092` failed-half release arm on `arc-refcount-across-raw-boundary` (sec, DropLeak).

Corroborations recorded (never re-land): `3fcb10c` BF16 supports_op = entries_gpu_178's same-law ggml-host instance · `ca38ac3` FlashInfer PCIe IPC capability refusal = the capability-refusal family's second same-window instance · `9f943b43`+`9651da0b` = verify-parity-position-pure-grid (gpu_152) SECOND ENGINE INSTANCE (rides R4's notes).

## Slice B — staged for the NEXT mining window (restaged in the snapshot landing row)

`sp-normalizer-marked-leading-space-preserved-in-logprob-strings` (vllm `429733c`) ·
`greedy-determinism-licenses-replayed-prefix-verification-skip` (llamacpp `a14280f`, the
ONE-line diff body-read at T0: `} else if (slot.spec_is_replay) {` drops
`&& slot.use_spec_rejection()`, with `server_accept_replay`'s own comment "a checkpoint
restore dropped tokens the target had accepted - re-accept them rather than verify
again") · `completion-observed-store-fence-elision` (vllm `bf60474`, face-or-rule —
the offloading-connector store-fence elision with its five-arm test matrix) · thin
rows (`7650021` grid-stride / `7d58ebd` vulkan topk / `cdaf1d9` rpc supports_op /
`eaa71ea` first audio frame).

## T0 receipts (2026-12-07, blobless clones `.raw/delta1202/`, removed at close)

| repo | pool pin | tip drift at T0 | quotes |
|---|---|---|---|
| TensorFold | `952b54b2` | +1144 | byte-verified at the pin (c824037d keyless_local.zig + cancel_ids.zig:102-109 + http_body.zig:10 + routes.zig wiring + api.md; dfbf558b bootstrap.zig + sock.zig:64-77 + the test block; 9f943b43/9651da0b prefill_steps.zig + the #5917 body + prefill_chunks_test.zig) |
| llama.cpp | `0df40737c` (tag b12939) | +94 | byte-verified at the pin (9e213cd common.cuh:158 + the macro pair + memcpy_1 doc + fattn-common 19 spellings; 94f17f6 stat; 01d5774 .cpp diff) |
| mlx | `b16ae445` (== lead b16ae44) | +16 | byte-verified at the pin (config.cpp three-tier get + the read-through comment + clear_cached_configs().fill({}) at every write path; config.h the CachedConfig enum + the ConfigDict vector swap) |
| vLLM | `9991f6d7` (the 4 commits resolve at origin/main tip) | unresolvable via shallow clone — the commits themselves verified | byte-verified (429733c detokenizer_utils.py + the 113-line test; be92092 model_manager.py pin_adapter reorder; bf60474 scheduler.py + the test matrix; ca38ac3 flashinfer_pcie_ipc_all_reduce.py) |

## The en-route defect ledger (the gates working)

1. **b459_fixtures (kernel): 3 authoring defects caught pre-entry** — the r4a
   falsifier's width-4096 expectation (2571 rows = ONE chunk, matching the
   source's own wording), the r4c price arm's width (512 makes both forms
   6 chunks; 4096 gives the honest 2 vs 1), the r4d tamper's shape (the
   single-step oracle can't see the disagreement — the honest arm is the
   full-walk tier comparison at a remainder in (32, 64]).
2. **The SAME two defects (r4c/r4d) landed in the rule's EMBEDDED opt_pattern** —
   caught by the G1 compile/run cascade (the standalone fixture gate and the
   cascade are independent catches; the cascade fired because the rule text
   and the fixture drifted apart). Fixed to the honest model, the cascade
   re-run 309/0.
3. **b459_perf (rust_perf): 3 arms re-derived en route** — the Hot::Num
   sentinel-skip (enum slots index-guard), the r3b lock-count arithmetic
   (the promoted rows are a tier too: 5 not 4), the r3c count (3 distinct
   names, not 5).
4. **b459_sec (sec): the bind fixture's interface check** — a NAME binds its
   RESOLVED address (the record carries the spelling, the socket takes the
   resolution); the contrast variant `InUse` carries the allow(dead_code).

## Gates

default lib 4087/0 · no-default 1089/0 · rust_perf 4087/0 · rust_perf_bench
4118/0 · kernel_opt 4087/0 · sec 4593/0 · clippy −D ×4 postures (default /
rust_perf / kernel_opt / sec; 17 mechanical doc_markdown findings fixed by
`cargo refine fix` compile-gated + 2 manual) · retrieval floors BOTH lanes
HELD 30/0 no re-pin · fmt gate PASSED 999 files · pins_manifest --write
(rust_perf 500→501 / notbenchable 344→345, kernel_opt 1165→1167, sec 121→123)
+ prose AGREE · G1 census --full re-emitted 309 green / 0 FAIL / 858
parse-only / 1167 rows (the Issue-260 discipline: entries_gpu_180 joined BOTH
censuses at landing — expected_corpus_files 1..=180 + the count pin 181 +
per_file_entries).

GOAT axis: EMPTY by grade (all suggestion-only; no proposer surface) —
battery NOT owed, asserted. Release-set binary rebuild NOT owed (no proposer
surface — the convention). Score-bench/freeze NOT owed (zero clippy_lints
delta — asserted).

Session: zed-b459@m3, epoch 1796576734. NOTHING INVENTED — every quote read
at the pin this batch.
