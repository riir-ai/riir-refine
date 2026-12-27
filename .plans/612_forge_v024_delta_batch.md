# Plan 612 — Forge v0.2.4 delta batch (nominal Batch 621)

**Status:** LANDED 2026-12-26 — Batch 621 (claim `83260ab9f` zed-5d15e7eb@m3 exp 2026-12-28T16:15Z; 4 rules at the landing commit `9c085cf35`; the deferred FACES LANDED 2026-12-27 as the count-neutral completion pass — F1-F6 + the R4 fold + R6/R7 ± faces + the #1509 bijection, 11 insertions over 11 host files, count web unchanged, corpus 4305 green, floors 31/0 HELD)

Source: 0xtlt/forge v0.2.3 (`1a743bd2`) → v0.2.4 (commit pin `8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9`), MIT OR Apache-2.0. Forge mined four times prior (B489/491/603/617); this batch covers the post-`1a743bd2` window MINUS what B617 landed (#1775 → `entries_214::install-content-identity-only-for-path-independent-outputs` + the entries_171 linker-settings example). Candidate-pool row consumed by B617 — do not re-read its forge/huacnlee rows as open.

- [x] T0 — re-clone `.raw/forge` at commit pin `8df6d5b6` (NOT the tag object `c1e37760`); never trust a leftover `.raw/` clone (stale-clone hazard); record sha + license; `rm` at the landing.
- [x] T0b — byte-verify every quote in research 616 at the pin (all anchors are stated there; the round-2 gate re-anchored the corrected rows, the rest re-verify at the batch clone).
- [x] T1 — dedup re-verification at the LANDING HEAD with the "installation"/"manifest"/"settings" vocabularies, reading `entries_171` and `entries_214` DIRECTLY (the round-1 vocabulary-miss lesson — grep under both the source's and the corpus's terms, plus read the family's newest landed entries).
- [x] T1b — RECORD the fold-or-keep decisions for R1 (fold to face on entries_171 if the two-channel split fails adjudication) and R4 (fold to face if the margin axis reads as an entries_93 retune) BEFORE any corpus edit.
- [x] T2 — entry authoring: 2–4 rules (centre 3: R5 flagship B, R3 B−, then R1 or R4; R8 C+ counts toward the 2–4 if it lands as a rule) + 5–7 faces (F1 entries_149 ← #1728; F2 entries_150 ← #1768; F3 sec trust-walk ← #1585; F4 sec hangup ← #1670; F5 entries_210/162 ← #1515; F6 #1578 category-vs-property; ± R6 → sec probe-unknown-tri-state face unless its refused-unit-local-reuse half passes its own falsifier; ± R7 witness-outside-key face). All suggestion-only NotBenchable-by-domain; no GOAT cells.
- [x] T3 — fixtures + falsification arms + pre-registered gates per research 616 §Gates (R5 replay-vs-derived + ambiguity + shadow arms; R3 concurrent-replacement + crash-drops + conditional hold/retry; R1 toggle-changes-reuse AND store-key-unchanged; R4 margin band 0.5%/97%/20% reproduction). Fixtures are ORIGINAL minimal reproductions — never paste forge source.
- [x] T4 — standing gates: default lib, clippy −D across postures, fmt bare-per-file, `scripts/pins_manifest.py --write` + the one-landing count web, retrieval floors, dual_allocation + numbering gate.
- [x] T5 — docs updates: AGENTS.md + README corpus heads, `.docs/` domain rows, health_views counts — the one-landing count web.
- [x] T6 — score-bench NOT owed (zero clippy_lints delta); freeze tables NOT owed (outside FIXABLE_RULES) — verify both, record.
- [x] T7 — commit + push on `develop` (`feat:`); queue snapshot landing line in the same commit; `rm -rf .raw/forge`.

Batch number: nominal **Batch 621** (618/620 screened out; 619/620 reserved by other lanes — re-check the queue head at claim time; if 619–621 are taken, take the next free number; never reuse).

Entry slots: next rust_perf entries file number (read `src/domains/rust_perf/corpus/` at authoring; the sec faces route to their named owners' entries files).
