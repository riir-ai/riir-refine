# Plan 541: ReFlex findings-transcription batch — sec consensus/retry/config-bound rules from the ReFlex verified-systems findings

**Lease closed:** zed-amo-idle-b542@amo, 1797450261, was expires 2026-12-18T19:10:00Z — the batch LANDED same session 2026-12-16T~21:3xZ (entries_13 ×5 + the KAD-03 face, all five candidates SURVIVED re-derivation; landing commit carries the full record). Reshaped per the fold law 2026-12-16.

**Status:** STAGED-UNCLAIMED — plan-first per the distill law; verdict gate session `d9b927a6-45bb-4b4d-84ac-4543355a18c6` (r1 REVISE discharged → r2 recorded at the staging landing). Research 541 is the verdict of record. Nominal batch: next free at execution (541 in flight on amo = Lachesis; expect 542+).

**Date:** 2026-12-16

Unclaimed — claim by appending a well-formed `**Claimed:** <session>, <epoch>, expires <ISO-UTC>` line under the Status line before the first corpus edit (48 h expiry, the push is the arbiter; the queue snapshot row should name the claim too).

## Scope

Transcribe the decision-content rules from reflex-prover/reflex's verified-systems findings (Research 541 @ pin `c7f6215aba402981b3d754dd486fe4e33db06de3`) into `src/domains/sec/corpus/` (next free entries slot, expected `entries_13.rs` — re-derive at T0). Five candidates + one face (Research 541's ranked table), grades RE-DERIVED from the per-case `docs/ghost-log/*/findings.md` files — the verdict graded the summary table only, and re-derivation is this plan's first gate. Method transcription is OUT of scope (it lives in the `ghostlog-verify` skill + riir-chain issue 195's pilot, never the corpus).

## Tasks

- [x] **T0 — re-clone + re-pin + read the findings.** `git clone --depth 1 https://github.com/reflex-prover/reflex .raw/reflex541`; pin HEAD (expect `c7f6215…` or newer — a moved pin is disclosed in the research note header); read ALL of `docs/ghost-log/{raftrs,openraft,deltars,quinn,qdrant,libp2p,smoltcp,tikv}/findings.md` + the delta-rs commit-loop port map; re-grade every candidate row from the actual witnesses. Any candidate whose findings doc does not carry the witness the table claims → drop the row (the ungoat law, recorded in the landing).
- [x] **T1 — dedup re-verification (both vocabularies).** Per candidate: source terms (retry/create-race, config bound, saturating credit, request correlation, replay revalidation) + corpus operator spellings (`ambiguous`, `outcome-unknown`, `intake`, `bound`, `saturat`, `correlat`, `replay`, `idempotent`). Zero-hit-passes / hit-reads-and-adjudicates. Expected collisions adjudicated: B423 `ambiguous-outcome-staging-retention`, B520 `submission-outcome-unknown-retains-operands-until-confirmed`, B520 `recv-retries-after-readiness-consumed-by-correlator`, B331 `batch-retry-ladder-classifies-failure-before-permanent-state`.
- [x] **T2 — upstream-state checks (P113).** Each fix-shaped row: `git log -S<mechanism-token>` / issue-link status at the pinned upstream — landed = decision content only, open = possible PR lead (recorded, never auto-filed; the outbound lane needs its own gates).
- [x] **T3 — author `entries_13.rs`** (house PerfRule-anatomy / SecEntry shape): buggy/fixed fixture arms = ORIGINAL minimal Rust reproductions (never pasted source), regime conditions in-rule (the external-system shapes named per row), suggestion-only posture disclosed per row (`NotBenchable-by-domain` where the win metric lives in a runtime the validator cannot host — expected for most rows).
- [x] **T4 — fixtures standalone-compiled AND executed** debug AND `-O` (`fixtures/b<N>_sec.rs`, N = the nominal batch): the gate must catch at least one planted model defect or the fixture battery is re-audited before landing (the standing bar).
- [x] **T5 — standing gates:** lib green; clippy `-D` at touched postures; `pins_manifest.py --write` (count web: sec count + notbenchable count move together); retrieval floors re-run; `goat_g1 --full --emit-status` if the sec fixture population is in the census (the Issue-260 standing rule); score-bench ONLY if a proposer/scorer surface moved (expected NOT owed — corpus-only suggestion delta).
- [x] **T6 — count web one-landing:** AGENTS.md §Role rule counts, README counts, `.docs/11_domains/sec.md`, `health_views`, tests pins — every derived counter moved in the same commit.
- [x] **T7 — research note + queue:** Research 541 Status stays `DISTILLED` until this batch lands, then one line in the note's Recording section; queue snapshot batch row updated at landing; highwaters bumped in the allocation commits only.
- [x] **T8 — landing:** commit+push on develop (conventional prefix; Session line in the body); `rm -rf .raw/reflex541` in the SAME commit (the .raw hygiene law); verdict-gate session id carried in the landing note.

## Pre-registered outcomes

- **PASS bar:** ≥ 2 of the 5 candidates survive re-derivation with witnesses + dedup clearance and land as suggestion-only sec rules; the KAD-03 face lands on `quorum-counts-distinct-senders-not-message-multiplicity`.
- **DEMOTE bar:** a candidate whose witness or regime conditions fail re-derivation is dropped IN the landing commit (grade struck, queue line updated) — never a deferred note.
- **NEGATIVE bar:** fewer than 2 survive → the batch does not open; Research 541's verdict is demoted to procedure-only + lane-intel in the same commit as the queue update, and the `ghostlog-verify` skill + riir-chain issue 195 pilot stand unaffected (they do not depend on the corpus yield).

## Excluded (recorded, not deferred)

- The ghost-log/refinement METHOD: never a corpus row, never a new refine domain (Research 541 routing). Its homes are the skill + the riir-chain pilot.
- TM-01 and the TCP-06..13 window classes: thin as rules; drops recorded in Research 541.
- OR-01: lane NOTE only — the cross-domain face on rust_perf `epoch-guarded-selection-identity` was refused by the verdict gate (different decision surface).
