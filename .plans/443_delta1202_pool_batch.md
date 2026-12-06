# Plan 443 — Batch 459: the 12-02 delta-sweep staged pool, slice A (the STRONG rows + faces)

**Status:** IN PROGRESS — slice A authoring
**Claimed:** zed-b459@m3, epoch 1796576734, expires 2026-12-08T17:10:00Z

The queue-head pool: `## STAGED LEADS ADDENDUM — 12-02 delta sweep` (amo-idle-1202@amo,
2026-12-02) + the T0 freshness receipt 2026-12-04T19:09Z (zed-90752f0a@amo — every pin
PIN-OK, ready-for-allocation: yes). This batch executes SLICE A (the four STRONG rows +
the faces + corroborations). SLICE B (the numerics sp-normalizer row + the serving/specdec
pair + thin rows) rides the NEXT mining window's head, re-staged in the snapshot landing row.

## Slice A — the rules

- [ ] T0 clone at pins + byte-verify every quote + tip-drift disclosure
      (tensorfold `952b54b2` [c824037d / dfbf558b / 9f943b43+9651da0b],
      llamacpp `0df4073` [9e213cd / 94f17f6 / 01d5774 / 3fcb10c + ca38ac3],
      mlx `b16ae445` [b16ae44 = the lead IS the pin])
- [ ] T1 dedup 3+ vocabularies at landing HEAD per candidate (pool greps were 12-02;
      B458 landed entries_126 since — re-grep the new-file neighbors)
- [ ] T2 R1 sec `keyless-mode-destructive-route-loopback-only` (tensorfold c824037d —
      docs/api.md + keyless_local.zig; suggest-only InputValidation; the B420/B329/B393/B398
      adjudications carried in-rule; house positive instances recorded never landed)
- [ ] T2 R2 kernel_opt `restrict-derived-load-hoist-breaks-pdl-dependency-wait` (llamacpp
      9e213cd + #24030; sm_90+ regime; NotBenchable-by-platform; the B425/gpu_172 +
      gpu_142 in-rule adjudications; gpu_142's regime line gains the exclusion clause)
- [ ] T2 R3 rust_perf `global-config-read-through-thread-local-shadow` (mlx b16ae44 #5024 —
      the three-tier read path + read-through promotion + wholesale invalidation; the
      entries_66 single-slot memo adjudication both directions; the tiny-map swap as the
      rule's second atom; NotBenchable-by-domain HERE, fixtures original)
- [ ] T2 R4 kernel_opt `chunk-tier-stable-segmentation-under-host-parameter-variation`
      (tensorfold 9f943b43+9651da0b — the remainder-extraction law; gpu_152 pure-grid owns
      the GRID side, corroborated same commits; adjacent-distinct adjudication in-rule)
- [ ] T2 faces: (a) fewrow NVFP4 instance on the fewrow family (llamacpp 94f17f6,
      count-neutral on entries_gpu_75/166 owners); (b) DropLeak failed-half release face
      (vllm be92092, on arc-refcount-across-raw-boundary B325 / the B439 WHEN-TO-LEAK
      rule); (c) mul_mat_scale skip-sentinel face-or-DROP at T0 (llamacpp 01d5774, the
      B427-R3 pad-rows family adjacent); (d) bind-scope wildcard face-or-rule at T0
      (tensorfold dfbf558b — kin B337 takeover / B329 inbound / B393 fence)
- [ ] T3 fixtures standalone-compiled AND executed pre-entry (debug AND -O, zero
      warnings): b459_perf (rust_perf), b459_fixtures (kernel_opt), b459_sec (sec)
- [ ] T4 gates: domain lib tests + clippy -D postures (default / rust_perf / kernel_opt /
      sec) + pins_manifest --write + retrieval floors BOTH lanes + fmt gate
- [ ] T5 count web one-landing (AGENTS §Role chains, README rows, .docs/11_domains,
      health_views, tests_02/04/05 witnesses, kernel-side rust_perf witness)
- [ ] T6 research note 476 + snapshot landing row + `feat: batch 459` commit + push +
      lease fold + teardown (.raw clones, /tmp)

## Slice B — staged for the NEXT window (not this batch)

`sp-normalizer-marked-leading-space-preserved-in-logprob-strings` (vllm 429733c, numerics/
correctness — sec route at T0) · `greedy-determinism-licenses-replayed-prefix-verification-skip`
(llamacpp a14280f — ONE-line diff, T0 body read owed before any rule) ·
`completion-observed-store-fence-elision` (vllm bf60474 — face-or-rule, the fence family
crowded) · thin rows (7650021 grid-stride / 7d58ebd vulkan topk / cdaf1d9 rpc supports_op /
eaa71ea first audio frame) — read at T0 if the slice wants them.

## Corroborations this batch (record, never re-land)

BF16 supports_op (llamacpp 3fcb10c = the entries_gpu_178 same-law ggml-host instance) ·
FlashInfer PCIe IPC capability refusal (vllm ca38ac3, capability-refusal family second
same-window instance) · verify-parity-position-pure-grid SECOND ENGINE INSTANCE
(tensorfold 9f943b43+9651da0b — rides R4's notes) · league/lane intel rows ride the
snapshot landing row, not the corpus.

## P113 upstream-state note

All slice-A leads are decision content (their landed decisions). No fix-shaped lead in
slice A; outbound-PR lane empty by construction. Caveats carried: young fast-moving repos
(re-cloned at the pins this batch; tips disclosed, never quoted past the pin).

NOTHING INVENTED — every quote read at the pin this batch; every corpus claim a live grep.
