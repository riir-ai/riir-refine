# Bench 188 — i274 re-open: the shape-free signature re-scoring of the frozen bench-184 corpus (issue 279)

**Status:** RECORD — adjudicated under the issue-279 pre-registered bars, written BEFORE this run (`5ac99080`). Scoring-only over the committed corpus; zero LLM cells; no corpus mutation; the descriptions freeze law holds; 242's T1 hosted leg untouched (still owner-gated).

**Verdict: KILL BAR FIRED under the shape-free seam — the rebuild arm closes negative.** The frozen-seam validity gate PASSED exactly, so the read is sound.

## Run

- Corpus: `.benchmarks/184_i274_reply_corpus.tar.xz`, blake3 `2f968055e4193ea320c5e2a70410606ce7814ff4374ee0b18a7b9e324bd324f1` **re-verified before unpack** (b3sum, exact match).
- Driver: `examples/rule_rebuild_rescore` (landed with this record; the [[example]] row is `required-features = ["rule_rebuild_audit"]` — the cargo-refine bin cannot build on amo: `latent_retrieval` → `katgpt-device-verify` requires rustc 1.99.0 vs the repo's pinned 1.98.1 unified channel; disclosed, not fixed here — the pin raise is a deliberate repo-wide act per the toolchain file's own law).
- Posture: `cargo build --release --features rule_rebuild_audit --example rule_rebuild_rescore` (2m11s), run over the unpacked tree, cwd = repo root, REAL rustc oracle (`rustc --edition 2021 --test`). Exit 0; raw report persisted beside this record.
- Toolchain: rustc/clippy 1.98.1/1.98.0 (the repo pin, amo). Seeds: none (deterministic parse + rustc).
- Session: zed-9bfe24de@amo, epoch 1797215684, lease expires 2026-12-16T02:34:44+00:00.

## Validity gate (pre-registered): PASS

The re-run's frozen-seam columns reproduce bench 184's T3 headline exactly: desc 0/30 alpha/strict MATCH · ctrl 10/30 (clippy 9, rust_perf 1, kernel 0) · Δ −33.3 · undecided-shape desc 20 / ctrl 12 · undecided-signature desc 5 / ctrl 3 · fence-refusals desc 1 / ctrl 0 · vacuous-tests MATCHes ctrl 10 — all identical to the cell. No fixture drift since 12-11; the corpus resolution is faithful.

## The shape-free result (issue 279 seam: alpha_sf subset / alpha_sf_exact, parse-level, compile-independent)

| arm | parseable | alpha_sf | rate | alpha_sf_exact |
|---|---|---|---|---|
| description | 29/30 | 25 | 86.2% | 9 (31.0%) |
| control | 30/30 | 30 | 100.0% | 25 (83.3%) |

- sf-unparseable: desc 1/30 (3.4% — the `filter_next` fence-refusal), ctrl 0/30 — far under the 20% INCONCLUSIVE ceiling. **The bench-184 T4 inconclusive is resolved: this run is DECIDED.**
- **Δ_sf = 86.2 − 100.0 = −13.8 pts < 10 → KILL BAR FIRED.** Discordant pairs favor the control arm 4/0 (`needless_bool`, `unnecessary_lazy_evaluations`, `cast_lossless`, `needless_range_loop` — all clippy_lints desc-SF-miss/ctrl-SF-hit cells; zero desc-only-SF wins), one-sided sign test p = 0.0625 — the direction is against the descriptions regardless.
- Per-domain Δ_sf: clippy_lints desc 5/9 (55.6%) vs ctrl 10/10 → −44.4; rust_perf desc 10/10 vs ctrl 10/10 → 0.0; kernel_opt desc 10/10 vs ctrl 10/10 → 0.0. The whole miss mass is the clippy_lints doc-style family; the perf/kernel descriptions matched the contract 100% under the subset seam.

## The honest reading

The seam is FAIR by construction: `build_prompt` pins the same PUBLIC ITEM CONTRACT ("must define exactly these items (names and arities)") into BOTH arms' prompts byte-identically (`run_audit` passes `authored.signatures` to both `RedraftRequest`s). The control arm — which additionally saw the buggy module — honors the contract 30/30. The description arm misses it in 4/29 parseable cells: e.g. `needless_bool`'s authored surface is `fn f/1` (fixed arm `fn f(b: bool) -> bool { b }`) and the description reply wrote `check`/`gated`/`not_gated` instead. Even where names were kept (25/29), the fidelity advantage over the buggy-module baseline is zero-to-negative: the control arm reads 100% under the subset seam and its 10 exact-text MATCHes stand. The bench-184 T4 diagnosis (the frozen seam priced its own rigidity) was correct but incomplete — relaxing the seam does not rescue the arm; the residual miss class is the description writer's non-compliance with an explicitly pinned contract, which a consumer-side splice would refuse anyway (the UndecidedSignature class).

The whole miss mass sits in the clippy_lints doc-style family (Δ_sf −44.4 there; rust_perf and kernel_opt descriptions matched the contract 10/10 and 10/10 under the subset seam) — a corpus-family note for any future protocol, not a seam effect.

## Disposition (per the pre-registered kill line)

- The i274 rebuild arm CLOSES negative: record it, retire the instrument from the rebuild arm (the descriptions-freeze law holds — 242's descriptions v1 stay frozen, un-retired).
- 242's T1 hosted leg is UNCHANGED: still BLOCKED-OWNER (the credential touch), never counted as armed by this pass.
- Re-open bar for the rebuild arm, if ever: a NEW protocol pre-registration (different writer population, different sample, or a consumer demand) — never a re-run of this corpus under another seam retune.
- Teardown at landing: `/tmp/i274-rescore` + `/tmp/i274-rescore-target` + `/tmp/i274-rescore-report.*` (the corpus itself stays committed in `.benchmarks/184_i274_reply_corpus.tar.xz`).
