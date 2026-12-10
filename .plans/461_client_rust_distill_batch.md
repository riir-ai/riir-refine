# Batch 482 — Prometheus client_rust distill (Research 495)

**Lease closed:** zed-cdf01790@m3, 1796885019, was expires 2026-12-12T07:00:00+00:00 — DISCHARGED by the landing (all boxes closed 2026-12-10, commit `f564fd1f`; this row replaces the **Claimed:** line per the closing law).

**Status:** LANDED — Batch 482, 2026-12-10 (commit `f564fd1f`; rust_perf 594→595 + sec 125→126; the yield outcome + the en-route catches in the addendum below).

Source: `prometheus/client_rust` @ `d363408a0bb780765e9e9f32a75bba0c3e51500a` (dual Apache-2.0/MIT). T0 re-clone at the pin — HEAD == pin EXACT (the tip unmoved since the verdict inspection), every load-bearing quote re-verified (10/10 grep-pinned; the encode_histogram cumulative loop cite CORRECTED from the verdict-stage :529-545 [the test section] to :262-287 [the real encoder] — the B474-style line-cite correction, disclosed in the landing row).

## Tasks

- [x] T0: fresh `.raw/client_rust` clone at the pin `d363408a`; every load-bearing quote re-verified (exemplar.rs:218-274, histogram.rs:326-343/:551-560, counter.rs:190-211, text.rs:159-250, prometheus_text.rs:262-287 [cite corrected from :529-545] + :419-492); tip drift check vs the pin — EXACT, no drift
- [x] T1: dedup re-verification at landing HEAD, 3+ vocabularies per candidate + **every FACE owner grep re-run** (verdict-r1 condition 4): all five owners confirmed LIVE — entries_144-R1 (histogram-observe-atomic-cells-cas-sum), entries_02 (bufwriter-batched), entries_85 (hex-encode-lut-two-chars-not-format-per-byte), entries_01 (bsearch-sorted-slice + precompute-table); no face demoted
- [x] T2: R1 `exemplar-slot-vector-over-hashmap` authored (entries_146): decision-content, bench_spec None (cfg-gated per the PerfRule convention — caught by the E0560 compile, fixed pre-landing); the C1 conditions verbatim in-rule (the lock split the bigger fix; the map bucket-count-bounded); fixture b482_perf f482_r1a-r1e (identity/bounded/order/tamper/lock-scope), standalone debug AND -O green
- [x] T3: R2 `histogram-bucket-bounds-monotonic-unvalidated` authored (sec corpus, InputValidation): the C2 harm scope verbatim (caller-supplied bounds; the helpers sort); fixture b482_sec f482_r2a-r2d (sorted control/mis-classification/duplicates/tamper), standalone debug AND -O green
- [x] T4: the 5 faces count-neutral on their OWNERS — incl. the entries_01 bsearch face converting `context_notes: None → Some` (its FIRST notes; +1 annotated, +1 −1 unannotated in the count web — the B446-F6 class)
- [x] T5: standing gates ALL GREEN — lib 4127/0 · sec-posture 4634/0 · latent_retrieval 4291/0 · clippy −D default/no-default/sec (the doc-markdown mechanicals healed via the rulewright's own fix lane, 22 edits compile-gated; the needless-raw-string-hash on the new sec buggy_code de-hashed); retrieval floors HELD no re-pin; fmt (13 touched files bare-rustfmt'd); pins_manifest --write (595/427/126) landed WITH the corpus change; count web one-landing (health_views ×3 + README ×2 + AGENTS ×2 + .docs both + tests_02 ×4 [549→551] + tests_04 + tests_05 ×4 + the kernel-side witness 594→595 + the corpus mod.rs header); batch482 presence test in tests_06
- [x] T6: score-bench NOT owed (zero clippy_lints delta — asserted); freeze NOT owed (asserted); release-set binary rebuild NOT owed (corpus-only, no proposer surface — the B368 disclosure); GOAT cells NOT owed (no benchable rule — asserted)
- [x] T7: records one-landing — Research 495 status → RECORD + the landing addendum; this plan's boxes closed + the lease folded (this row); the queue-snapshot LANDING row; the en-route repair RIDDEN (the B481-lane's missing corpus-mod.rs header row repaired in the same commit)
- [x] T8: commit + push `feat: Batch 482 — ...` on develop (`f564fd1f`); teardown (`.raw/client_rust` removed at the recording; /tmp fixture binaries removed at close; df counted); the G4 alloc gate N/A (corpus-only batch)

## Notes

- The verdict-stage evidence lives in Research 495 (born-complete, the ranked table + dedup greps + the AGREE conditions folded). This plan executes the batch; any T1/T2 divergence from the verdict's table is recorded in the landing addendum, never silently.
- Both rules suggestion/decision-content grade: no timing cells, no box-state PROVENANCE owed (asserted at T5/T6).
- The outbound-PR eligibility (R2's open fix space) is RECORDED ONLY — no PR act from this batch (the `pr`/`outbound-pr` skills own that lane).
