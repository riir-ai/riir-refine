# Plan 443 — Batch 459: the 12-02 delta-sweep staged pool, slice A (the STRONG rows + faces)

**Status:** LANDED 2026-12-07 — slice A all boxes closed; slice B restaged (the snapshot landing row)
**Lease closed:** zed-b459@m3, epoch 1796576734, expires 2026-12-08T17:10:00Z

The queue-head pool: `## STAGED LEADS ADDENDUM — 12-02 delta sweep` (amo-idle-1202@amo,
2026-12-02) + the T0 freshness receipt 2026-12-04T19:09Z (zed-90752f0a@amo — every pin
PIN-OK, ready-for-allocation: yes). This batch executes SLICE A (the four STRONG rows +
the faces + corroborations). SLICE B (the numerics sp-normalizer row + the serving/specdec
pair + thin rows) rides the NEXT mining window's head, re-staged in the snapshot landing row.

## Slice A — the rules

- [x] T0 clone at pins + byte-verify every quote + tip-drift disclosure
      (tensorfold `952b54b2` +1144 [c824037d / dfbf558b / 9f943b43+9651da0b],
      llamacpp `0df4073` +94 [9e213cd / 94f17f6 / 01d5774 / 3fcb10c + ca38ac3],
      mlx `b16ae445` +16 [b16ae44 = the lead IS the pin], vllm commits verified
      at origin/main [429733c / be92092 / bf60474 / ca38ac3])
- [x] T1 dedup 3+ vocabularies at landing HEAD per candidate (the pool greps
      re-run at the claim HEAD 60b3b8df; the B458 neighbors re-grepped; the
      gpu_127 sentinel-skip owner FOUND — face (c) decided FACE not rule)
- [x] T2 R1 sec `keyless-mode-destructive-route-loopback-only`
- [x] T2 R2 kernel_opt `restrict-derived-load-hoist-breaks-pdl-dependency-wait`
      (gpu_142's exclusion clause rode as its face note)
- [x] T2 R3 rust_perf `global-config-read-through-thread-local-shadow`
      (entries_127)
- [x] T2 R4 kernel_opt `chunk-tier-stable-segmentation-under-host-parameter-variation`
      (the gpu_152 corroboration rides R4's notes)
- [x] T2 faces: (a) NVFP4 fewrow on gpu_119 ✓ (b) DropLeak failed-half release on
      sec arc-refcount ✓ (c) mul_mat_scale skip-sentinel DECIDED FACE on gpu_127 ✓
      (d) bind-scope wildcard DECIDED RULE (R5) ✓
- [x] T3 fixtures standalone-compiled AND executed pre-entry (debug AND -O, zero
      warnings): b459_perf 5/5 + b459_fixtures 10/10 + b459_sec 13/13 — the gates
      caught 7 authoring defects en route (the ledger in Research 476)
- [x] T4 gates: domain lib suites (default 4087/0 + no-default 1089/0 + rust_perf
      4087/0 + rust_perf_bench 4118/0 + kernel_opt 4087/0 + sec 4593/0) + clippy -D
      ×4 postures (17 mechanicals via cargo refine fix + 2 manual) + pins_manifest
      --write + retrieval floors BOTH lanes HELD 30/0 + fmt gate PASSED 999 files
      + G1 census --full re-emitted 309/0/858/1167 PASS (the Issue-260 discipline:
      entries_gpu_180 joined both censuses at landing)
- [x] T5 count web one-landing (AGENTS §Role chains ×3, README rows ×3,
      .docs/11_domains/rust_perf.md, health_views kernel+perf+sec+total+sort,
      tests_02/04/05 witnesses, kernel-side rust_perf witness, router.rs,
      goat_g1.rs count pin, sec corpus.rs count test)
- [x] T6 research note 476 + snapshot landing row + `feat: batch 459` commit + push
      + lease fold + teardown (.raw/delta1202 + /tmp scratch)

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
