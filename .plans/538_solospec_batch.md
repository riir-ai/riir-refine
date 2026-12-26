# Plan 538: SoloSpec mining batch — the LoRA self-speculation serving stack

**Date:** 2026-12-15
**Research:** [.research/538_SoloSpec_NVlabs.md](../.research/538_SoloSpec_NVlabs.md) · research half [riir-infer .research/59](../../riir-infer/.research/59_SoloSpec_LoRA_Self_Speculation.md) · training recipe [riir-train plan 762](../../riir-train/.plans/762_solospec_lora_self_drafter_recipe.md)
**Source:** NVlabs/SoloSpec @ `aa145d6dd803230bbb76cb178a88358a56f60d4c` (MIT + Apache-2.0 patch mods + upstream third-party terms)
**Status:** LANDED 2026-12-15 — Batch 538 complete: entries_gpu_210 ×4 + faces ×2 (gpu_173, sec entries_09) + N1-N6 header notes; fixtures b538 8/8 + embedded arms 23 green debug AND -O; G1 full cascade 362 green / 0 FAIL, store re-emitted 1253 rows; lib 4186/0; clippy -D clean; count web one-landing; landing `9f6a6508`; verdict gate session `59a40803-e4c2-473b-a9b9-207b7b7d164c` r1 AGREE (verified first-hand, zero blockers, nits folded); T7 teardown done (`.raw/SoloSpec` 18M + /tmp scratch removed, df 109→106Gi)
**Lease closed:** zed-c580564b@amo, 1797374898, was expires 2026-12-17T22:48:18Z — the lease's own batch LANDED 2026-12-15 in the same session window (landing `9f6a6508`, verdict gate session `59a40803` r1 AGREE, T7 teardown done per the Status line); the claim line was left unfolded at that landing — folded 2026-12-17 by the B545 lane's corpus-hygiene pass (zed-40ad90dc@m3, `7146760a8` the claim-HEAD verification), the work verified landed on origin/develop before the fold. No open task remains on this plan.

---

## Goal

Land the SoloSpec corpus slate: 4 rules (R1 prediction-carry B; R2 block-shared-MoE-routing B−; R3 sparse-draft-tiles B−; R5 parent-conditioned-tree-rescore B−) + 1 face (F1 hedge on entries_gpu_173) + 1 face-or-note (F2 unsupported-controls) + 6 notes (N1–N6). All suggestion-only NotBenchable-by-platform/-by-domain — no GOAT cells owed. Entries files expected: kernel_opt `entries_gpu_210` + rust_perf none (all four rules are kernel_opt; verify ABSENT at HEAD before allocating — the B518 ls-the-corpus-dir lesson; RENUMBERED 209→210 2026-12-15: B503 slice 2 [Plan 481, zed-e2cf4a8c@amo] allocated entries_gpu_209 first — first-allocation wins, renumber + citation rewrite per the discipline).

- [x] T0 — re-clone `.raw/SoloSpec` at the pin `aa145d6dd803230bbb76cb178a88358a56f60d4c`; LICENSE/THIRD-PARTY re-verify; **re-derive EVERY quote including the 98,777-line `serving/sglang_qwen38/patches/sglang-solospec.patch` — UNREAD at verdict (a vendored engine tree); nothing from it is checked**; per-row quote re-verification of R1 (arms.py carry), R2 (paper App A.3 — the repo may not carry Eq 9 in code; verify against the sglang patch), R3 (paper §3.5 + the sglang patch's sparse-attention arm), R5 (litetree_head.py + litetree.patch), F1 (test_gumbel_scalars.py + the hedge kernels), F2 (serving/README request-controls + sampling-seed-range.patch), N1–N6 sites.
- [x] T1 — dedup re-verify at landing HEAD: the verdict's greps (A1-A3/B1/C1/D2-D4/E1/G1/H1) re-run; the F1 face host (entries_gpu_173 `gumbel-noise-keyed-seed-position-id-shared-draft-verify`) grep-confirmed unchanged; the F2 adjudication vs B515 `noop-config-option-refused-by-name` + B412 `retired-mode-named-refusal-not-deletion` decided face-or-rule with the two nearest BY TRIGGER TEXT cited.
- [x] T2 — authoring: entries file(s) with the four rules (fixtures are ORIGINAL Rust reproductions — never pasted source; the transcription law), the F1 face on its owner, the F2 adjudication, the N1–N6 notes in the file header/annotations; upstream-state tokens per row (UPSTREAM: present-by-construction except N2 — its P113 proof `git log -S` owed BEFORE any outbound-PR thought).
- [x] T3 — fixtures: standalone rustc debug AND -O, zero warnings; the R1 carry model (shift + top-k renormalize + mask fallback), the R2 pool model (ν decay + reserve slots + in-pool gate renorm), the R3 tile-cache model (harvest-from-verify + dense verify), the R5 rescore model (init-zero ranking preservation + the stub clause); tamper arms per the four-arm discipline.
- [x] T4 — standing gates: lib postures, clippy -D touched surfaces, retrieval floors (corpus delta), fmt, numbering gate, claim lint, dual_allocation pre-push, pins_manifest --write + prose agree, count web one-landing.
- [x] T5 — score-bench/freeze/release NOT owed (corpus-only suggestion delta — the B368 disclosure class, disclosed).
- [x] T6 — research 538 → landing addendum (the verdict rows consumed); AGENTS/README/.docs count web; queue snapshot LANDED row. (BOX FLIPPED at the 415d1fdf-style landed-plans sync, handoff@amo 2026-12-26: the landing 9f6a6508 stat carries every deliverable — .research/538_SoloSpec_NVlabs.md + AGENTS/README/.docs/health_views/router/tests/pins_manifest count web + the snapshot rows; T7 teardown done per the Status line)
- [x] T7 — verdict gate at landing (Protocol A re-check incl. P113); teardown `.raw/SoloSpec` + /tmp scratch at the landing commit; lease fold.

## Honest caveats

- All grades pre-falsification; R2/R3/R5 are NotBenchable-by-platform (Python/CUDA source) — decision content only; F2 may demote to a face at T1's adjudication.
- The paper's numbers (AL 4.2–8.3, 3.07× AR) are provenance in every rule's context_notes — never bars.
- The adopting lane (riir-infer) owns the runtime wiring; riir-train plan 762 owns training; this batch owns the corpus transcription only.
