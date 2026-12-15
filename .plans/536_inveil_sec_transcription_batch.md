# Plan 536: InVeil sec transcription batch (R1/R2/R3 from the PBFT + Tenderbake violations)

**Status:** CLAIMED — authoring lane engaged (see the `**Claimed:**` line below; STAGED history: plan-first, the claim rides the authoring lane's allocation commit — the push is the arbiter)
**Claimed:** zed-826d7366@amo, 1797378587, expires 2026-12-17T23:49Z

Controlling record: `riir-refine/.research/536_InVeil_Agentic_Protocol_Verification_Distill.md` (verdict YES B− corpus, gate sessions `f9b60859` r1 AGREE + `bbcd782c` close AGREE). Source: github.com/verse-lab/InVeil (Apache-2.0) + arXiv:2612.22330v1, pin `42ff1c9eada0d815972577d3b9ce71c5009b5c23`. Nominal Batch 530 window. Zero GPU; the cargo half needs a free window.

## Phase 0 — T0 re-clone + quote re-verification (the R3 gate)

- [ ] T0.1 Re-clone `.raw/InVeil` (shallow, blob:none) — prefer the SAME pin `42ff1c9e`; if the tip moved, record the two-pin diff (`git diff --stat 42ff1c9e..HEAD`) and re-grade touched rows.
- [ ] T0.2 Byte-verify the R1/R2 quotes: `results/counterexamples/pbft-counterexamples/counterexamples/README.md` (the "counting messages, not senders" + "new view ignores the latest stable checkpoint" passages) + `benchmark/bft/pbft/reference/tlc/counterexample/senders_viewchange.diff` (the sender-projection fix shape).
- [ ] T0.3 **THE R3 GATE:** byte-verify the Tenderbake quote — `results/counterexamples/tenderbake-counterexamples/` (the violation README's `updateEndorsable` "locks only when an Endorse message is handled in phase E or E_, though Endorse messages can be handled earlier" passage, and the `get_decision`-reads-the-lock line). **If the quote is not found at the pin, R3 IS DROPPED and the batch proceeds on R1/R2 alone.**
- [ ] T0.4 Sweep the unread residue for extra atoms (cheap pass): `results/counterexamples/etcd-raft/README.md`, `results/counterexamples/I3DP/` (already annotated — confirm nothing new), `skills/veil-refinement-chain/SKILL.md`-class files (procedure-axis record only).

## Phase 1 — dedup + adjudication re-verification

- [ ] T1.1 Re-run the dedup greps at landing HEAD, 3+ vocabularies per candidate (R1: `quorum|sender|distinct|multiplicit|authority count`; R2: `checkpoint|low.?water|adopt|handover|sequence`; R3: `phase|handling path|kind.?scoped|effect write`) over `src/domains/*/corpus` — zero owners required to author; any hit read and adjudicated in-row.
- [ ] T1.2 R3 near-duplicate check vs the B424 lean-svm/percolator sec rules (`account-pair-aliasing-distinct-key`, `account-revival-tombstone-close-discipline`, `share-pool-first-depositor-boundary-states`, `cpi-callee-id-unpinned`) — adjudication both directions in-rule before R3 is promoted to an entry.
- [ ] T1.3 Named in-rule adjudications: R1 vs `shard-record-binds-plan-digest-exactly-one` (identity binding ≠ authority counting) + the webhook raw-bytes signature rule (authenticity ≠ multiplicity); R2 vs the nonce/replay-floor vocabulary; R3 vs kernel_opt `new-quant-mode-refused-where-kernels-absent` (dispatch completeness, consumer-side ≠ producer-side effect-write coverage — cite never merge).

## Phase 2 — authoring (sec domain, consensus/ledger state-machine family)

- [ ] T2.1 R1 `quorum-counts-distinct-senders-not-message-multiplicity` — B− LEAD, suggestion-only, NotBenchable-by-domain, bench_spec None; buggy/fixed/regime/anti-regime arms from the PBFT violation; the fix shape cites the upstream sender-projection diff.
- [ ] T2.2 R2 `authority-transition-adopts-latest-committed-state` — B−/C+, same posture; two-regime (handover that re-derives state vs adopts the committed prefix); anti-regime where the new authority provably cannot serve stale sequence numbers (fresh log by construction).
- [ ] T2.3 R3 `effect-write-scoped-to-canonical-handling-path` — ONLY if T0.3 passed; B−/C+, same posture; carry the B424 adjudications from T1.2.
- [ ] T2.4 All entries carry: source quotes at the pin, the trace evidence (44/47/26-step), `context_notes` with the honest regime conditions, and the "model flaw, protocol unaffected" scoping note.

## Phase 3 — fixtures

- [ ] T3.1 Fixtures (landing-batch naming, `b530_*` unless the lane renumbers) standalone-compiled AND executed debug AND -O BEFORE entry; four-arm discipline per law (buggy/fixed/all-safe/tamper).
- [ ] T3.2 R3's fixture MUST demonstrate the effect landing on ONE handling path and NOT another (the Tenderbake shape: same message kind received via two paths, state write fires on one) — a fixture that only shows "kind X writes state" does not carry the law and the entry drops to annotation.

## Phase 4 — gates + pins

- [ ] T4.1 sec corpus tests + clippy `-D` at the touched postures + retrieval floors both lanes + fmt (bare, touched files).
- [ ] T4.2 Count pins one-landing: `pins_manifest --write` + AGENTS + README + `.docs/11_domains/sec.md` + health_views + the count web (counts re-derived live, never hand-typed).
- [ ] T4.3 freeze/score-bench NOT owed (zero clippy_lints delta — sec corpus only); binary rebuild NOT owed (suggestion-only, no proposer surface).

## Phase 5 — records + landing

- [ ] T5.1 Mark Research 536 `**Status:**` → LANDED line appended (keep DISTILLED history), queue snapshot LANDING row.
- [ ] T5.2 Commit + push on develop; `dual_allocation_gate.py` re-run immediately before the commit; `.raw/InVeil` removed at the landing commit.

## Honest yield expectation

1–2 rules + records after ~50% falsification (R1 near-certain; R2 strong; R3 lives or dies at T0.3 and may fold to annotation at T1.2). Yield-inflation named up front: the temptation to split R1 into "quorum counting" + "Byzantine duplicate messages" is refused — one law, one entry.
