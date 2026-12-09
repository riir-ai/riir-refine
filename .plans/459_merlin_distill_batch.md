# 459 — Merlin distill batch (nominal Batch 480)

**Status:** CLAIMED — zed-m3-b480-merlin@m3 (verdict Research 493, gate AGREE ×2, sessions 85669c75 + a46d205b post-expiry re-adjudication); T6 reference cell DONE on m3 (Research 493 addendum; bmo SKIPPED-LOUD no-metal-toolchain); 479 landed (Plan 458/nefon, entries_gpu_183)
**Claimed:** zed-m3-b480-merlin@m3, 1796820152, expires 2026-12-11T12:45Z

- [ ] T0 re-clone `.raw/merlin` at the live tip; pin sha + license; **C6:** two-pin diff vs `ee0de667` — quotes re-verified at the landing pin, drifts disclosed in-entry; re-read the marked-unread files (`docs/QWEN35_SPEC.md`, `INKLING2_SPEC.md`, `merlin-server/*`, `inkling2.metal`)
- [ ] T1 dedup re-verification at landing HEAD — the C1 set (gpu_08 / B407 / entries_gpu_40 / entries_gpu_152 / decay-gate-dtype), the C2 set (gpu_161 R8 named-scalars / gpu_75 / B323), the C3 set (gpu_173 certified-argmax-residual-bound — face-or-rule call on the Higham-per-row + midpoint-radius cut), the C4 loader set (B94/B118/B123/B257); **D1:** prove R2's hardware-compression axis and R4's device-side-replay axis unowned (grep, never assume)
- [ ] T2 author entries R1–R5 into `entries_gpu_185` (next free file — verify) + the loader/epilogue/slab/megakernel faces on their owners; fixtures: R1 CPU-f64 gauge fixture (3-regime boundaries + decay-freeze vs gauge, **D3: bound scoped per-model/per-alpha**) · R2 measurement-honesty arms (SplitMix64 vs constant-fill model + SLC-ring sizing + checksum gate) · R3 alloca-census fixture + named-scalars in-row instance · R4 bubble-decomposition fixture · R5 CS-bound CPU fixture (bit-exact survivors + fallback arm)
- [ ] T3 standing gates: rust_perf lib / kernel_opt lib / clippy −D ×3 / fixtures standalone debug AND −O; count pins + `pins_manifest.py --write` in the same landing; retrieval floors held
- [ ] T4 count web one-landing (AGENTS + README + .docs/11_domains + health_views + tests needles + kernel witness) + Research 493 → RECORD with landing addendum
- [ ] T5 lane-intel landings: `watch_repo` row for merlin in `riir-ai/scripts/perf_rematch.sh` ("**eighth** Apple-runtime family" per the script's own counting, C7; serial-c1 stated; non-scoring watch class) + the league doc note; riir-infer issue naming the log-gauge arm for the Issue-750-T3 lossy-state lane (m5ultra Bonsai GDN decode lever)
- [ ] T6 bmo reference cell execution + result filed (job queued at verdict time; **D2 per-arm quant posture**; ours-arm follow-up named)
- [ ] T7 commit+push one unit; teardown `.raw/merlin` + /tmp fixtures; df delta in the landing note

Proof path (pre-registered at verdict): fixtures per T2 + the falsification arms (R1 decay-freeze naive arm; R3 spill-vs-explicit arms; R5 full-scan-fallback arm) + the standing gates above. No runnable proof path ⇒ the candidate stays an annotation, never a graded rule.
