# Batch 482 — Prometheus client_rust distill (Research 495)

**Claimed:** zed-cdf01790@m3, 1796885019, expires 2026-12-12T07:00:00+00:00

**Status:** STAGED — verdict gate round 1 AGREE (session `8a075fb0-a02b-4206-ad46-caf3e7dae354`, 3 conditions folded into Research 495); batch execution (corpus authoring) is THIS plan's unit. Yield target: 2 rules (entries_146 rust_perf + 1 sec rule) + 5 count-neutral faces.

Source: `prometheus/client_rust` @ `d363408a0bb780765e9e9f32a75bba0c3e51500a` (dual Apache-2.0/MIT). Re-clone at the pin at T0 (`.raw/client_rust`, shallow) — the clone was removed at the recording; quotes re-verified against the fresh clone.

## Tasks

- [ ] T0: fresh `.raw/client_rust` clone at the pin `d363408a`; every load-bearing quote re-verified (exemplar.rs:218-274, histogram.rs:326-343/:551-560, counter.rs:190-211, text.rs:159-250, prometheus_text.rs:419-492/:529-545); tip drift check vs the pin (the repo moves — disclose + re-pin per the drift law)
- [ ] T1: dedup re-verification at landing HEAD, 3+ vocabularies per candidate (R1 `exemplar|slot vector|per-observe map`; R2 `monotonic|ascending|constructor validation`) + **every FACE owner grep re-run** (verdict-r1 condition 4: entries_144-R1 for F1; the bufwriter-batched family for F2; the B415 hex-encode-lut family for F3; entries_01 bsearch-sorted-slice + precompute-table for F4/F5) — a missing owner demotes the face to an annotation, never a mis-filed face
- [ ] T2: author R1 `exemplar-slot-vector-over-hashmap` (rust_perf, entries_146 next-free file re-derived at authoring): decision-content, bench_spec None asserted (NotBenchable-by-model, the Batch-136 class); the rule text carries the verdict-r1 conditions VERBATIM — (a) the dominant cost is the outer write lock taken on EVERY observe (even `label_set: None`), the lock split (outer read / per-slot cells) recorded as the bigger fix, the map→Vec swap the secondary half never oversold; (b) the map is bucket-count-bounded (no sec angle); fixture = original synthesis, the last-writer-wins contract + the bounded map arm + the tamper (a map-growth arm proving the bound), standalone-compiled AND executed debug AND -O pre-entry
- [ ] T3: author R2 `histogram-bucket-bounds-monotonic-unvalidated` (sec InputValidation, suggest-only): the harm scope names CALLER-SUPPLIED bounds only (verdict-r1 condition — the built-in helpers sort); the ascending-`le` spec requirement the load-bearing citation, client_golang panic contrast unverified-here noted; fixture = the mis-classified-observation arm + the non-ascending-le arm + the sorted-input control + the tamper
- [ ] T4: the 5 faces count-neutral on their OWNERS (F1→entries_144-R1, F2/F3/F4/F5 per the T1 greps) — face text cites the pin `d363408a` + line numbers
- [ ] T5: standing gates — rust_perf + sec fixtures standalone debug AND -O zero warnings; lib default/rust_perf/sec postures; clippy −D ×3; retrieval floors BOTH lanes HELD; fmt (touched files); pins_manifest --write (rules +2: rust_perf 594→595, sec 125→126) landed WITH the corpus change; count web one-landing (AGENTS + README + .docs/11_domains + health_views + the tests_NN count pins + corpus mod.rs header); batch482 presence test in tests_06
- [ ] T6: score-bench NOT owed (zero clippy_lints delta — asserted); freeze NOT owed (asserted); release-set binary rebuild NOT owed (suggestion-only/decision-content delta, no proposer surface — the B368 disclosure); GOAT cells NOT owed (no benchable rule — asserted at landing)
- [ ] T7: records one-landing — Research 495 status → RECORD + the landing addendum (the yield outcome); this plan's boxes closed + the lease folded (`**Lease closed:**` row per the closing law); the queue-snapshot LANDING row
- [ ] T8: commit + push `feat: Batch 482 — ...` on develop; teardown (`.raw/client_rust` + /tmp scratch removed, df counted in the landing row); the G4 alloc gate N/A (no runtime code touched — corpus-only batch)

## Notes

- The verdict-stage evidence lives in Research 495 (born-complete, the ranked table + dedup greps + the AGREE conditions folded). This plan executes the batch; any T1/T2 divergence from the verdict's table is recorded in the landing addendum, never silently.
- Both rules suggestion/decision-content grade: no timing cells, no box-state PROVENANCE owed (asserted at T5/T6).
- The outbound-PR eligibility (R2's open fix space) is RECORDED ONLY — no PR act from this batch (the `pr`/`outbound-pr` skills own that lane).
