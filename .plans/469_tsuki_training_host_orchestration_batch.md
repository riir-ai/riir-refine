# Plan 469: Tsuki pure-Rust RLVR host-orchestration transcription batch (nominal Batch 490)

**Research:** [502_tsuki_pure_rust_rlvr_distill.md](../.research/502_tsuki_pure_rust_rlvr_distill.md)
**Status:** STAGED — verdict AGREE round 2 (session `d3ff61e3-9723-432c-be73-c476d18b16a1`); batch execution rides a free window after this claim
**Source:** github.com/raspy135/Tsuki @ `30ff7feae401f88439d5949af16921a6f3725ff6` (MIT, tip 2026-12-10) — shallow clone removed at the verdict commit, re-clone at T0
**Claimed:** zed@m3 (Tsuki distill lane), 1797005319, expires 2026-12-13T00:00:00+00:00

## Task

### Phase 0 — re-clone + re-pin (the young-repo law)

- [ ] T0.1 Re-clone `.raw/Tsuki` at the verdict pin `30ff7feae401f88439d5949af16921a6f3725ff6`; verify HEAD == pin; if the tip moved, run the two-pin diff and re-verify EVERY Research-502 quote at the pin (the note carries the load-bearing quote list; byte-verify per row).
- [ ] T0.2 License re-check (MIT in `Cargo.toml`); confirm the `tsuki/` Python mirror stays excluded; confirm the smalltide crates are NOT present (the kernel half is out of scope — Research 502's disclosure).

### Phase 0b — unread residue reads

- [ ] T0b.1 `self_distill.rs` body (skill consolidation + hindsight episode shapes — D3 corroboration row finalize).
- [ ] T0b.2 `store.rs` gate internals (eval-gate thresholds, verdict taxonomy — D2 corroboration row finalize).
- [ ] T0b.3 `verifiers.rs` anti-loop + tool-schema bodies (the anti-loop candidate's face-or-drop decision + F1's env-keep-list completeness).
- [ ] T0b.4 `collect.rs` + `scheduler.rs` + `probe_loop.rs` + `chat_template.rs` (annotation pass; anything above C+ stages in the same batch under the size discipline).
- [ ] T0b.5 `distiller.rs` reverse-block reader body (D4's face-or-drop decision; the entries_115 adjacency read in-rule).

### Phase 1 — dedup re-verification at landing HEAD

- [ ] T1.1 Re-run every candidate's vocabulary greps at 3+ variants at landing HEAD (`woodbury|null.?space`, `sketch.?basis|sufficient.?stat`, `unembed|sparse.?pullback`, `frozen.?route|route.?lineariz`, `env_clear|minimal.?env`, `loo|leave.?one.?out`); read every hit; compose-cites adjudicated in-rule.
- [ ] T1.2 R5's precision arm (verdict round 2 addition): author the fixture check that the Gram-subtraction LOO result matches the rebuild-per-query recompute (the t48 shape) within a stated tolerance — the arm is the rule's own falsifier for ill-conditioned full Grams.
- [ ] T1.3 R4 face-or-rule final call: promote to a rule ONLY if a fixture in OUR tree reproduces a measured BF16-merge fidelity cliff; else the face stands on entries_gpu_04.

### Phase 2 — authoring

- [ ] T2.1 `entries` slice (rust_perf): R1 `fixed-shape-sufficient-statistics-over-stored-stream` (B− LEAD, NotBenchable-by-domain, bench_spec None) + R2 `sparse-top-k-pullback-over-dense-vocab-transpose` (benchable-shaped with the TWO-baseline cell — full dense transpose AND gather+small-GEMM; pre-registered fold to C+ if the sparse form only wins against the full transpose) + R5 `loo-ridge-critic-gram-subtraction` (C+, mandatory t48 rebuild-per-query + Sherman-Morrison in-tree cites, face-fallback if the form is covered).
- [ ] T2.2 kernel_opt slice: R3 `frozen-reference-routing-for-training-side-probes` (B−/C+, gpu_18 serve-side cousin cited in-rule, the training-side probe axis distinct).
- [ ] T2.3 Faces: R4 f32-side-branch-eval-fidelity on entries_gpu_04's side-branch family + F1 env-cleared-minimal-env spawn on B373 (strip-vs-clear axis) + F2 temp-dir positive instance (record, never a rule) + the anti-loop face-or-drop from T0b.3.
- [ ] T2.4 D1/D2/D3/D4 stay lane-intel rows in Research 502 — never corpus entries (no Rust fix-space / corroboration class).

### Phase 3 — fixtures

- [ ] T3.1 Standalone-compiled AND executed BEFORE entry, debug AND -O, four-arm discipline per rule (buggy/fixed/all-safe/tampered); R2's cell carries the two-baseline harness + the 1e-4 top-64-support KL tolerance arm; R5's fixture carries the T1.2 precision arm; R3's fixture arms frozen-vs-live route probe divergence (systematic drift vs avalanche jitter, the source's `--route-ab` contrast).

### Phase 4 — gates

- [ ] T4.1 Domain lib tests + default lib + no-default; clippy −D ×3 postures; retrieval floors BOTH lanes held (no re-pin unless a new annotated class moves them); fmt (touched files only, bare rustfmt).
- [ ] T4.2 `pins_manifest --write` in the same commit as the corpus change (never run-to-pass); count web one-landing (AGENTS + README + .docs/11_domains heads + health_views + the corpus-length witnesses + the kernel-side rust_perf witness).
- [ ] T4.3 GOAT cells: run ONLY if the T0 consumer census justifies (R2/R5 are the benchable-shaped rows; the cell = the two-baseline form at the real vocab shape with bench_preflight PROVENANCE); else bench_spec None asserted for every rule (the Batch-136 annotation posture) and T4.3 closes with the assertion.

### Phase 5 — records + landing

- [ ] T5.1 Research 502 status → RECORD; plan boxes closed; queue-snapshot LANDING row (nominal Batch 490); this plan's status line updated before commit.
- [ ] T5.2 `dual_allocation_gate.py` re-run post-fetch pre-push (0/0/0 expected).
- [ ] T5.3 Teardown: `.raw/Tsuki` removed (if re-cloned), /tmp fixture scratch removed, the isolated `CARGO_TARGET_DIR` removed — counted in the landing Summary with `df -h /` avail.

### Phase 6 — lane follow-up (separate lane, blocked)

- [-] T6.1 The riir-train Method-B A/B issue — **BLOCKED until riir-train 735's CE gradcheck closes** (the zed-285f6163@4090 lane owns it, exp 2026-12-16T18:00Z); file THEN under its own lease, carrying Research 502's pre-registered bars verbatim (incl. the NO-VERDICT gate on backward-arm comparisons and the FD-verified-reference G1). Deferred with reason: sibling read-only from this lane + both leases active at verification time.

## Constraints

- All fixtures ORIGINAL minimal reproductions (MIT transcription posture; never paste source verbatim).
- The smalltide kernel half is OUT of scope (not in the clone; never a rule source).
- Batch size discipline: 3 rules + ~4 faces; anything above C+ staged for a later window, never forced.
- The 11-13 staged pool (nominal Batch 482) and the forge Batch 489 claim are UNTOUCHED — this batch is nominally 490 and takes no pool rows.
