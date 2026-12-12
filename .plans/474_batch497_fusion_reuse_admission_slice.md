# Plan 474: Batch 497 — the fusion reuse-admission slice (kernel_opt) + staged rider faces

**Status:** LANDED 2026-12-12 — 1 kernel rule (kernel_opt 1199→1200, entries_gpu_190, category F Fusion) + 3 count-neutral faces (entries_gpu_149 / entries_gpu_111 / sec entries_04); gates: fixtures b497 4/4 standalone debug AND -O (2 authoring defects caught en route: position-vs-id node indexing, junk placeholder node), kernel corpus 4171/0, full default lib 4171/0, clippy -D clean (default + kernel_opt + no-default; 3 mechanicals healed via clippy --fix), pins_manifest --write (kernel 1200 the only delta), retrieval floor gate 30/0 at the latent_retrieval posture (precision gate ok); score-bench/freeze/release-binary NOT owed (suggestion-only corpus delta, zero clippy_lints delta); T0 clones .raw/b497-{llamacpp,uzu,vllm} pinned + removed at the landing commit; verdict gate session recorded in the landing commit.
**Lease closed:** zed-81b5aeb6@amo, epoch 1797163080, was expires 2026-12-14T05:30:00+00:00 — the claim discharged with the landing.

Mines the 12-12 staged-leads addendum (`.distill/001_mining_queue_snapshot.md`, zed-1ad792bb@amo) — the kernel_opt pool's B+ LEAD as the rule, the faces/riders cluster as count-neutral riders. Scope mirrors the Batch-496 shape (1 rule + faces). Nothing invented: every quote byte-verified at the pin at T0.

## Scope

- **R1 `fusion-reused-intermediate-refusal`** (kernel_opt, Fusion family) — llamacpp `5feeada` #34163 + `a420321` #34108, TWO engines ONE law ONE window: a fused kernel that stores only the LAST node and elides the intermediates must verify each elided intermediate has exactly ONE use (or is consumed only inside the fused nodes) — "The fused kernel never writes rms_norm or mul, so a mul of the norm with itself or a rope that takes the norm or mul as freq factors read memory that was never written" (CUDA; Metal twin: "Require each elided intermediate to have exactly one use, mirroring the Vulkan guard"). The SILENT-WRONG class: the fused kernel reads a never-written buffer — wrong numbers, no crash. Fixes the reuse=RMS_NORM / reuse=MUL set_rows cases.
  - Dedup (staged note, re-verify at mining HEAD): the fusion families own fuse-WHEN-safe; this owns the REUSE-ADMISSION half — 3+ vocabulary grep at landing HEAD (reused/reuse/never-written/elided).
  - Upstream state (P113): MERGED PRs = their own landed decision → decision content only, never a PR.
  - Benchable? The win metric is CORRECTNESS (never-written reads refused), not speed — NotBenchable-by-domain expected (the B485/B493 validator-axis disclosure posture); grade on decision content × novelty × dedup clearance. No GOAT cell owed — asserted in the plan pre-landing.
- **F1 llamacpp `6668410` #33974** — argmax all-neg-inf face on the argmax family host (gpu_52/gpu_20 owners — find at T0): the all-−Inf row must return a VALID INDEX (the first −Inf element), ties on finite values unchanged — the empty-vs-all-neg-inf distinction.
- **F2 uzu `534e8fa` #1415** — no-shared-input-no-barrier overlap admission face on gpu_111's sync-cost family: "overlap gated residual with down projection — Both only read `normalized` so no barrier" (−215..−288 µs/step, +1.8–2.2% decode qwen4 b8).
- **F3 vllm `88e21037` #68199** — the estimator's features must EXCLUDE non-finite draft logits rather than fold them (the invalidate-via-NaN-fill test arm the source ships is the diagnostic twin) → FACE on sec `excluded-sumexp-complement-cancellation` (entries_04, the B487 host) — the keep-vs-sanitize doctrine at the estimator plane.

## Tasks

- [x] T0 — claim (this file) + dual_allocation + numbering gates, push BEFORE any corpus edit
- [x] T0.5 — clones `.raw/b497-*` (llama.cpp blobless; uzu; vllm), pin shas + licenses, read the three diffs + both fused-kernel guard bodies in full, byte-verify every quote at the pins, P113 upstream-state re-check, dedup re-verification at landing HEAD (3+ vocabs)
- [x] T1 — author R1 in `src/domains/kernel_opt/` corpus (category per the taxonomy read; the entry carries context_notes with the Metal/Vulkan/CUDA convergence disclosed)
- [x] T2 — F1/F2/F3 faces folded on their owners (count-neutral; never re-owned)
- [x] T3 — fixtures `corpus/fixtures/b497_fixtures.rs` (original Rust reproductions, the four-arm discipline; standalone debug AND -O green BEFORE corpus entry)
- [x] T4 — gates: domain corpus tests + full default lib + clippy `-D` (default + no-default) + `pins_manifest.py --write` + retrieval floor gate + rustfmt touched files
- [x] T5 — count web one-landing: pins_manifest + AGENTS + README + `.docs/11_domains/kernel_opt.md` row + health_views + router total + tests.rs chains + mod.rs membership + the D-category header + `11_domains/sec.md` F-face note if the sec host moves
- [x] T6 — verdict gate (`request_verdict`) BEFORE landing; session id recorded
- [x] T7 — landing commit+push; `.distill/001_mining_queue_snapshot.md` LANDING row in the same push; score-bench/freeze/release-binary NOT owed if the delta is suggestion-only corpus (assert at T4)
- [x] T8 — teardown: `.raw/b497-*` removed; df check; doc-sync + boundary pairing rows (katgpt-rs) in the same close-out

## Pre-registered notes

- Yield estimate: 1 rule + 3 faces (the staged grades: lead B+, faces count-neutral). Expected falsification class: silent-wrong fixtures must REPRODUCE the wrong read (a never-written buffer read = zeros/garbage), then the guard refusal.
- No GOAT cells (correctness-bearing admission law, NotBenchable-by-domain asserted pre-landing per the Batch-485/493 posture).
- Sources all MIT/Apache-2.0 (llama.cpp MIT, uzu MIT, vllm Apache-2.0) — transcription-only posture, fixtures original.
- The plan follows the corpus transcription law: never paste source; quote ≤ 1 sentence with attribution in context_notes.
