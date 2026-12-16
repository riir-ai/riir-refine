# Plan 536: InVeil sec transcription batch (R1/R2/R3 from the PBFT + Tenderbake violations)

**Status:** CLOSED-PASS 2026-12-16 — Batch 539 / Plan 536 COMPLETE; verdict session `64ca4427` r1 **AGREE** (condition folded: this status line is the final wording; the reviewer's on-report items — gate-log `01a27fe6-e930...c571ad`, count 159 in AGENTS, rule bodies — stand disclosed, not blocking). **Lease closed:** zed-826d7366@amo (authoring, claim 1797378587, exp 2026-12-17T23:49Z) + zed-48d34b4b@amo (the context-overflow continuation — T3 checkpoint `360b1da1`, T4/T5 execution, gate fixes `b9639a26`, doc-lint fixes `4a07ae52`+`9cd59654`+`79805edd`), folded 2026-12-16T17:4xZ at the green gate; scope complete, nothing left in-lease.

Controlling record: `riir-refine/.research/536_InVeil_Agentic_Protocol_Verification_Distill.md` (verdict YES B− corpus, gate sessions `f9b60859` r1 AGREE + `bbcd782c` close AGREE). Source: github.com/verse-lab/InVeil (Apache-2.0) + arXiv:2612.22330v1, pin `42ff1c9eada0d815972577d3b9ce71c5009b5c23`. Nominal Batch 530 window. Zero GPU; the cargo half needs a free window.

## Phase 0 — T0 re-clone + quote re-verification (the R3 gate)

- [x] T0.1 Re-clone `.raw/InVeil` (shallow, blob:none) — SAME pin `42ff1c9e`; tip unmoved (HEAD == origin/main == pin, two-pin diff 0).
- [x] T0.2 Byte-verified the R1/R2 quotes: PBFT counterexamples README.md (R1 "Counting messages, not senders" + the Byzantine two-slot consequence, lines 22-24; R2 "The new view ignores the latest stable checkpoint" + the Castro–Liskov §4.4 fix reference, lines 11-20) + `senders_viewchange.diff` (the 3-site `Cardinality({vcm.i : …})` sender-projection fix, byte-verified).
- [x] T0.3 **THE R3 GATE: PASSED** — the Tenderbake `updateEndorsable` passage found VERBATIM in `results/counterexamples/tenderbake-counterexamples/counterexamples/README.md` at the pin (the research had carried it project-page-sourced only; the gate was the open risk and it cleared — R3 LIVES). The `get_decision`-reads-the-lock line + the 26-step observer trace verified beside it.
- [x] T0.4 Unread-residue sweep: etcd-raft (fairness gap — no fix-space, matches the recorded drop), I3DP (non-inductive invariant — matches the annotation), tlaps-bench (ZooKeeper/PirateShip — benchmark-property violations, "do not by themselves establish bugs in the Apache ZooKeeper implementation", correctly never candidates). ONE new atom found: Tenderbake issue 2 (the pQC check compares the WRONG predecessor anchor — `head(p).header.pred` vs the required `hash(head(p))` — and requires a certificate's FORMATION round to equal the carrying message's round; a progress defect). RECORDED never landed (anti-yield-inflation; stages a future candidate — see the entries_12 header).

## Phase 1 — dedup + adjudication re-verification

- [x] T1.1 Dedup re-greps at landing HEAD, 3+ vocabularies per candidate over all domains' corpora — ZERO owners of any of the three classes (hits read: quorum-sync determinism comments, nonce-entropy RNG vocabulary, a match-arm-ownership perf rule — all distinct).
- [x] T1.2 R3 near-duplicate check vs the B424 lean-svm/percolator sec rules (entries_03: `division-rounds-against-the-account`, `account-revival-tombstone-close-discipline`, `share-pool-first-depositor-boundary-states`, `account-pair-aliasing-distinct-key`, `cpi-callee-id-unpinned`) — all ledger arithmetic/lifecycle/dispatch-identity axes; R3's effect-write-coverage axis is distinct. Adjudication carried in-rule (producer-side write coverage vs consumer-side dispatch identity — cite never merge).
- [x] T1.3 Named in-rule adjudications landed: R1 vs `shard-record-binds-plan-digest-exactly-one` (identity binding ≠ authority counting) + the webhook raw-bytes signature rule (authenticity ≠ multiplicity); R2 vs the nonce/replay-floor vocabulary (`predictable-rng-for-secret-material` owns nonce GENERATION entropy, not floor advancement — distinct) + the B461/B465 quiescence/transfer family (in-flight custody vs committed-prefix adoption — compose); R3 vs B424 + `new-quant-mode-refused-where-kernels-absent` (gpu_178 — dispatch completeness consumer-side vs effect-write coverage producer-side, cite never merge) + `noop-config-option-refused-by-name` (the reader-side cousin at a config surface, compose).

## Phase 2 — authoring (sec domain, consensus/ledger state-machine family)

- [x] T2.1 R1 `quorum-counts-distinct-senders-not-message-multiplicity` — B− LEAD, suggestion-only, NotBenchable-by-domain, bench_spec None; buggy/fixed arms from the PBFT violation; the fix shape cites the upstream sender-projection diff (all THREE quorum sites carried — the partial-fix-leaves-the-cap-bypassable clause in-law).
- [x] T2.2 R2 `authority-transition-adopts-latest-committed-state` — B−/C+, same posture; two-regime (handover that re-derives state vs adopts the committed prefix); anti-regime where the new authority provably cannot serve stale sequence numbers (fresh log by construction — the fixture carries the arm).
- [x] T2.3 R3 `effect-write-scoped-to-canonical-handling-path` — T0.3 PASSED so the entry LANDED; B−/C+, same posture; B424 adjudications carried from T1.2.
- [x] T2.4 All entries carry: source quotes at the pin, the trace evidence (44/47/26-step), `context_notes` with the honest regime conditions (in the `sec_concept` field per house style), and the "model flaw, protocol unaffected" scoping (the in-tree README's own framing carried in the research + the batch-history doc).

## Phase 3 — fixtures

- [x] T3.1 Fixtures `b539_sec_fixtures.rs` (the lane renumbered 530→539 — Batch 538 landed mid-window) — 22/22 PASS standalone-compiled AND executed debug AND -O, exit 0 both postures, zero warnings; the gate caught 3 authoring defects en route (a usize/u64 mismatch, an unused instance, and the cap-arm modeling error — the cap's harm direction is cap-BURNING by one author, not pass-through; fixed to the honest two-arm read).
- [x] T3.2 R3's fixture demonstrates the effect landing on ONE handling path and NOT another (arms f539_r3_1..4: the observer P_ path collects the quorum, the lock stays None, the process advances and `get_decision` reads the never-written state; arms 5-6 the canonical path locks and the decision is justified; arms 7-8 the fixed shared-routine form; arm 9 the fail-closed refusal). The law is carried.

## Phase 4 — gates + pins

- [x] T4.1 sec corpus tests + clippy `-D` at the touched postures + retrieval floors both lanes + fmt (bare, touched files) — **GREEN at v8g `01a27fe6-e930` (exit 0, amo shared, main-clone at `79805edd`): sec lib 4711/0 (v8f log), clippy −D at sec + all-features clean, pooled retrieval suite 4877/0 (span_source_defaults + retrieval_sweep_report + rerank_sweep all ok, 387.6s), fmt clean (rustfmt --check + the B541 landing's notripwire adjudication for b539_sec_fixtures born-clean).** The road: T4 was held on the sprint520 r16 exclusive window (coordination honored, zero cargo until closure); then v1–v8g iterated through the exclusive-vs-shared lane swap (sprint!533's shared-for-correctness posture), the mirror-staging learning curve (10-sibling closure via cargo metadata; the runner's cd-into-repo recipe), TWO foreign B541 checkpoint defects (the paren + the bench_spec cfg — zed-3fc40dc3 fixed both, my gate legs caught them), the B541 T4 interlock (12 count-web failures under f45292cc's takeover, repaired at their landing `dc9d6b5fc`), and my own 8 doc_lazy_continuation (the `+ arXiv:` markdown bullet root) + doc_markdown (bare InVeil) fixes.
- [x] T4.2 Count pins one-landing: `pins_manifest --write` + AGENTS + README + `.docs/11_domains/sec.md` + health_views + the count web (counts re-derived live, never hand-typed) — **LANDED `b9639a26` (sec 156→159 across the web) + B541's landing `dc9d6b5fc` wrote the reconciled manifest (sec 159, notbenchable 510); the post-green --write re-run produced ZERO diff — idempotence proven.**
- [x] T4.3 freeze/score-bench NOT owed (zero clippy_lints delta — sec corpus only); binary rebuild NOT owed (suggestion-only, no proposer surface).

⚠ T4 history: HELD behind the sprint520 r16 exclusive window (coordination honored); discharged 2026-12-16T17:37Z at v8g green. Partial state at hold time: entries_12 + fixtures compile-and-pass at the standalone posture (T3.1); lib-level clippy at `--all-features` green through the doc-lint fixes; the remaining T4 rows ran after the window closed.

## Phase 5 — records + landing

- [x] T5.1 Research 536 `**Status:**` → LANDED (line 3, the full receipt; DISTILLED history kept at line 5); queue snapshot LANDING row in place (the landing receipt written at the authoring checkpoint, amended by the landing).
- [x] T5.2 Commit + push on develop (the landing commits: checkpoint `360b1da1` + gate fixes `b9639a26`/`4a07ae52`/`9cd59654`/`79805edd`; `dual_allocation_gate.py` re-run pre-commit: 0/0/0); `.raw/InVeil` removed + `/tmp/b539_sec_{dbg,opt}` removed at the close.

## Honest yield expectation

1–2 rules + records after ~50% falsification (R1 near-certain; R2 strong; R3 lives or dies at T0.3 and may fold to annotation at T1.2). Yield-inflation named up front: the temptation to split R1 into "quorum counting" + "Byzantine duplicate messages" is refused — one law, one entry.
