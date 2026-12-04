# Plan 439 — Rivet Actors corpus batch (nominal Batch 452; Research 472)

**Status:** STAGED → CLAIMED 2026-12-04T12:15Z (zed-sprint329-cont@m3) — T0b/T1 DONE, T2 authored + fixtures GREEN standalone; T3 (GOAT cell) + T4 (gates) routed to a quiet rig (m3 saturated); claim row in the queue snapshot.
**Claimed:** zed-sprint329-cont@m3, 1796378500, expires 2026-12-06T12:15Z
(Claim slot — the placeholder text below is historical: the gate grammar reads any `**Claimed:**`-prefixed line as claim-shaped, so a placeholder must not carry the prefix — reshape to `**Claimed:** <session>, <epoch>, expires <ISO-UTC>` at T0, nothing after the expiry token.)

## Tasks

- [ ] T0 — claim row + lease: append the CLAIM line to the queue snapshot (session, epoch, lease expiry 48 h), fill this file's `**Claimed:**` line, push BEFORE any corpus edit; verify no foreign claim on plan 439 or a conflicting batch number at the same fetch.
- [ ] T0b — re-clone `.raw/rivet` at the pin `e0c3f070e76b3553e96800d03b091fcec0c647cc` + rev-parse verify; every quote in Research 472 byte-re-verified at the clone (the five mechanism files + the grep sites; fast-moving repo — the two-pin diff recorded if the tip moved).
- [ ] T1 — dedup re-verification, both vocabularies, at landing HEAD: `read.ahead|readahead` (window-sizing law — gpu_31 + entries_54 are the named non-owners), `hitchhik|inside.*commit` (R2), `Notify|notified` (R3), `centraliz|choke|one client` (R4), `prepare-fallible|three.phase` (R5 vs B427); record one evidence line per rule.
- [ ] T2 — authoring: R1 `adaptive-read-ahead-window-miss-driven-grow-shrink` (io; the LEAD) + R2 `prefetch-metadata-persisted-inside-own-commits` (io, decision content) + R3 `notify-enable-before-poll-race` (concurrency, suggestion-only NotBenchable) + R4 `egress-clients-built-at-one-construction-site` (sec, suggestion-only) + R5 face-or-rule vs B427 + F1 face (`constant-time-secret-compare` positive instance) + F2 face (AddressClass typed table on the egress families) + F3 face (depot coalescing on B365/B414); the four-arm fixture discipline (falsifier fails / all-safe passes / tamper caught) per domain; R1's fixture = the pure window state machine over deterministic miss streams.
- [ ] T3 — R1 GOAT cell: the model-FS page-fetch-count axis (B440 precedent) — fixed-distance vs adaptive window on (sequential / sequential+strays / random) streams; pre-registered bars BEFORE the run; G1 exact counts; if the cell fails the pre-registered bars, R1 lands NotBenchable/decision-content or drops per the ungoat law (same-commit demotion, never a deferred note).
- [ ] T4 — gates: domain lib tests at the landed feature posture; fixtures standalone-compiled AND executed debug AND -O; `scripts/pins_manifest.py --write` (the count moves in the same landing); count web one-landing (AGENTS domain counts + README + health_views); retrieval floors; fmt gate; clippy `-D` postures; dual_allocation; numbering pre-push.
- [ ] T5 — docs: Research 472 verdict line already landed (this unit); queue snapshot CLAIM + LANDING rows; `.research/472` cite blocks updated with the landing commits; `.raw/rivet` REMOVED at the landing commit.
- [ ] T6 — commit + push (conventional prefix, develop, `Session:` trailer).

## Notes

- The hosting-infrastructure half is OUT OF SCOPE here — seal-sprints Proposal 004 owns it (its own gates + verdict).
- SlateDB (the vendored fork) is a SEPARATE distill candidate — do not fold it into this batch.
- Yield forecast: 3 rules + 2–3 faces after ~50% falsification (Research 472); 5 is the ceiling.
