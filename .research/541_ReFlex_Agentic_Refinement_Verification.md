# Research 541 — ReFlex (reflex-prover) distill verdict

**Status:** DISTILLED — LANDED as Batch 542 (2026-12-16, entries_13 ×5 + the KAD-03 face, all five candidates SURVIVED the T0 re-derivation)

## Source + provenance

- **Repo:** github.com/reflex-prover/reflex — "ReFlex: Verify real-world distributed systems, fast and cheap". MIT (LICENSE). Shallow clone `.raw/reflex` at PIN `c7f6215aba402981b3d754dd486fe4e33db06de3` (135 MB, 4,042 commits, 108★/14 forks, active; clone REMOVED at this recording commit — batch T0 re-clones at the pin or a re-pinned newer HEAD with the drift note). Inspected 2026-12-16.
- **Provenance chain (from docs/overview.md §Origins):** IronFleet (SOSP'15, microsoft/Ironclad/ironfleet) → AutoMan (stonysystems) → stonysystems/tla-rs → ReFlex. The transpiler + native runtime are the tla-rs line; the ghost-log refinement framework is the ReFlex addition.
- **Read:** `README.md`, `docs/overview.md`, `docs/verified-systems.md` (the full bug table), `docs/ghost-log/agent-playbook.md` (full), `docs/ghost-log/verification-guide.md` (TOC + section headings), `src/` + `crates` layout, `Cargo.toml` feature rows. **UNREAD:** the 10 per-case `findings.md` files, `src/protocol/*.rs` bodies, `transpiler/` + `runtime/`, the per-case roadmaps — re-derived at mine time (Plan 541 T0).
- **Wave context:** the THIRD formal-verification source distilled in one week — Lachesis (Research 540, Lean PTX model), InVeil (Research 536, TLA+ protocol verification → B539 sec rules), now ReFlex (Verus refinement). ReFlex is the only one of the three that verifies EXISTING unmodified-behavior code.

## What the source is

A Verus-based **flexible-refinement** framework + an agent playbook: port the existing Rust component into the ReFlex crate with logic unchanged (every differing line in a `port-audit.md` ledger), record each effect into a **ghost log** whose *permission* names one enabled spec action with its writes in order and messages (permission BEFORE the first record; every recorded write/message must be the next one the permission allows), prove **StateMatch** (`view(concrete) == replay(log)`) + **IOMatch** (host-sent/received == log messages) through handle-typed ghost state (`Tracked<GLog<P>>` behind wrappers, tickets for interleaved actions), then compose all nodes' logs into one run of the distributed spec (`theorem_exec_<case>` over per-call + per-packet premises only) and inherit the spec's safety proof.

Results (docs/verified-systems.md): 10 systems verified (raft-rs, OpenRaft, TiKV transaction layer, smoltcp TCP socket, libp2p Kademlia, timely progress, quinn streams/flow-control, delta-rs commit loop, Qdrant ConsensusStateMachine, PQSee), **72 bugs (53 previously unknown)**, each with an upstream witness/issue/PR; cost = one Claude subscription, 8–42 h per system, human review ≈ 2.2% of the proof (spec, views, trusted contracts, scope, port ledger — collected per case in a `surface/` audit index). Limits (stated by the authors): safety only (no liveness); component-scope proofs with storage/transports/clocks as stated trusted contracts; no equivalence proof of port↔upstream (ledger + differential tests are evidence, not proof); shared-memory concurrency only where a case models it.

The agent playbook (`docs/ghost-log/agent-playbook.md`) is the procedure artifact: 9 phases (calibrate → claim → spec+safety proof → port → StateMatch → record effects → I/O boundary → compose top theorem → evidence/handoff), each ending in a named check, with anti-reward-hacking rules (no `assume`/`admit`/`external_body` on protocol logic; a failed proof is information — reproduce the violation on unmodified upstream and record a finding before fixing; negative controls that MUST fail; "report what ran" with commit/command/version/exit code) and an explicit stop-and-ask list.

## Verdict

**YES B− corpus (findings-transcription lane) / LANE INTEL HIGH / procedure YES — ONE new fleet skill `ghostlog-verify`.**

Verdict gate: session `d9b927a6-45bb-4b4d-84ac-4543355a18c6` r1 REVISE (two required conditions: de-owner-gate the pilot into a filed verdict-gated unit + record the Verus-scope decision as a verdict; plus the saturating-grep precision nit, the skill rename, the OR-01 face-or-note call) — all discharged in this note; r2 recorded at the landing commit.

## Domain routing

`sec` primary — the consensus-safety/distributed-integrity family (InVeil B539 seeded it 2026-12-14 with `quorum-counts-distinct-senders-not-message-multiplicity` + `authority-transition-adopts-latest-committed-state` + `effect-write-scoped-to-canonical-handling-path`; B520 added `submission-outcome-unknown-retains-operands-until-confirmed` + `recv-retries-after-readiness-consumed-by-correlator`). ReFlex is the SECOND source of the family with DIFFERENT instances. Tempting wrong routes refused: `kernel_opt` (zero kernel content); a NEW "verification" refine domain (the method is a procedure, not fix-shaped rules — the distill law forbids treating an unlanded domain as mineable; nothing here needs one).

## Ranked candidates (pre-falsification — grades RE-DERIVED from the findings docs at mine time)

| # | Candidate | Source bugs | Grade | Delta vs landed cousins |
|---|---|---|---|---|
| 1 | `retry-after-ambiguous-create-reverifies-outcome-ownership` | DL-01, DL-02 (delta-rs) | B | A retry after an ambiguous create misattributes its OWN commit to another writer (duplicate rows / false conflict). `ambiguous-outcome-staging-retention` (B423) owns staging retention on ambiguity; `submission-outcome-unknown-retains-operands-until-confirmed` (B520) owns operand retention on unknown outcome — NEITHER owns the ownership-confusion of one's own committed op on retry. |
| 2 | `config-bound-checked-at-intake-not-at-use` | KAD-10/11/12, TCP-02/03 | B | Config values accepted then overflowing at use (pending timeout, TTL, keep-alive, buffer size). Zero config-bound-at-intake rules in the sec corpus. |
| 3 | `externally-driven-counter-saturates-at-credit-checks` | QUIC-02 | B− | Connection-level flow-control credit adds without saturation under peer-reset floods. Saturating-grep precision (gate discharge): `saturat` over `src/domains/` hits only `rustc_errors` + `batch_diversity` — **zero in sec**, zero as corpus rules anywhere. |
| 4 | `response-binds-to-request-instance-not-reused-slot` | R-01 (raft-rs #600) | B− | Delayed heartbeat responses for a REUSED read context falsely confirm a pending read. `recv-retries-after-readiness-consumed-by-correlator` (B520) owns correlator-eaten readiness + the retry; this owns stale-response-binding-to-a-reused-instance. |
| 5 | `replayed-op-revalidation-must-not-reject-own-recorded-decision` | QD-01, QD-02 (Qdrant) | C+ | Crash-replay re-validates and REJECTS an operation already half-applied before the crash. Adjacent to `batch-retry-ladder-classifies-failure-before-permanent-state` (B331) — that owns failure classification before permanent state; this owns replay-idempotency of one's own recorded decision. |
| F1 | FACE on `quorum-counts-distinct-senders-not-message-multiplicity` | KAD-03 | face | Duplicate DESTINATION counted once-per-entry toward quorum while contacted once — the dedup-keying instance of the distinct-senders law. |
| N1 | NOTE (lane-intel row, NOT a face — gate discharge) | OR-01 (#2245) | note | Stale replication stream combining old entries with a newer term's commit. Cross-domain face on rust_perf `epoch-guarded-selection-identity` (B407) REFUSED by the gate: B407 owns in-process selection identity (take fails loud on mutation), OR-01 owns network resume-without-revalidation — adjacent mechanism, different decision surface. Recorded as a lane note only. |
| Drop | TM-01 (buffered-never-flushed), TCP-06..TCP-13 | — | drop | TM-01 is liveness-shaped (no bounded fix-space); the TCP window classes are real but per-bug documented — thin as rules, honest drops recorded for transparency. |

Upstream state: every fix-shaped row carries an upstream issue/PR witness in the source's table (e.g. tikv/raft-rs #600/#595/#511, openraft #2245/#2167, smoltcp #1227–#1235, libp2p PR #6728, quinn #2650, delta-rs #4851) — the transcription-only posture (rules carry the CLASS; outbound-PR leads re-checked at mine time per P113; several upstream fixes are already landed = decision content only).

## Dedup evidence (run this session)

- **Corpus:** grep `refinement|ghost.log|formal.verif|TLA|verus` over `src/domains/*` → only false prose hits (shader_perf). No verification/refinement family exists; none needed.
- **sec family adjacency (read at source):** entries_11/12 carry the B520+B539 rules named in the routing section — adjacent, not covering; each candidate's delta stated above.
- **Saturating precision (gate discharge):** `saturat` over `src/domains/` → `rustc_errors/corpus_interacting.rs` + `rustc_errors/driver.rs` + `batch_diversity.rs` only — zero sec, zero as rule vocabulary. Claim stated as "zero in sec".
- **Workspace surface:** 6 `.proofs/` Lean instances prove STATIC invariants (riir-ai AGENTS.md: "prove only the static invariants the runtime depends on; do NOT attempt to prove dynamic properties"); 14 hand-written `*_spec_match.rs` tests in riir-chain pair Rust against Lean specs on FINITE SAMPLES. ReFlex = full-behavior refinement proofs of existing code — the systematic dynamic upgrade of the finite-sample practice. Grep `verus|refinement` across katgpt-rs/riir-ai/riir-chain `.research/` → attention-paper false hits only. No workspace surface claims this.

## Lane intel (HIGH) — the surfaces ReFlex maps onto

All live-state verified this session (2026-12-16):

1. **riir-chain QuePaxa shadow + catchup quorum** — `quepaxa_control`/`quepaxa_bandit` features live in Cargo.toml (plan 071, receipts-only shadow, G2 value-parity proven). A randomized consensus control-plane is exactly ReFlex's target class. `RiirChainProof` (Lean, 92 theorems) proves quorum determinism / slashing monotonicity as STATIC theorems; the catchup/quorum RUNTIME composition is empirically gated (`block_quorum_gates.rs`, `catchup_e2e.rs`, the `*_spec_match.rs` finite-sample pairs).
2. **riir-infer-dist (plan 623)** — ~3,000 LOC (transport 299 / handshake 60 / stage 650 / runner 930 / multi 1044), Phase 2 landed with residues. The AGENTS.md wire laws are MEASURED, never proven: "recv rings ≤ 3 MB or runtime-probed, never hard-coded", "UC is the wire shape (RC refused)", "a dead peer surfaces as a poll TIMEOUT, never a WC error", "GIDs are not IPv4-mapped on TB". The stage/handshake/resume/kill state machine is a ReFlex-shaped target.
3. **riir-net (riir-ai) + mmorpg-remake lite-promote** — RelayCore drain-deadline + egress coalescing (sprint!470); the lite-promote first-accept-wins + epoch-conflict law (sprint!021) — test-gated, unproven.
4. **The spec-match practice upgrade** — the 14 finite-sample `*_spec_match.rs` tests are exactly the gap ReFlex systematizes: finite samples → all behaviors, hand-written pairings → ghost-log refinement with a small audit surface.

**Profit axis (recorded, gate discharge):** the pilot profits **riir-refine** directly (proves the transcribed verification procedure + the `ghostlog-verify` skill's value — refine surfaces) and **riir-infer** directly via the T2 target below. riir-chain's own correctness profits the game product indirectly (the settlement rail game outcomes flow through) — noted honestly, and the spec availability is why it is the shakedown target despite the indirect axis.

**Not-transferable (each a stated limit, not a guess):** safety-only proofs (no liveness); component-scope with host/storage/clock trusted contracts; no port↔upstream equivalence proof; shared-memory concurrency only where modeled. A verification campaign costs a Claude subscription + Verus toolchain + 8–42 h per system.

## The recorded Verus-scope decision (gate condition 2 — a verdict, not an open owner question)

**Verdict recorded here (negotiated in gate session `d9b927a6`, r1→r2):** Verus may enter as a **SCOPED PILOT inside ONE private repo's `.proofs/`** — riir-chain (never katgpt-rs: the C4 private-proofs law binds the public tier; riir-chain is private). Conditions: pinned Verus toolchain recorded beside the source pin; a pilot gate mirroring `scripts/proof_gate.sh`'s discipline (build clean + zero `assume`/`admit`/`external_body` on protocol logic + an axiom/external-body budget + negative controls that MUST fail); zero fleet-wide convention change — the Lean convention (static invariants, `EXPECTED_THEOREMS` budgets, toolchain pins) is untouched until the pilot's own gate passes AND pays its kill bar (issue 195). On pilot failure: record NEGATIVE, demote in the same commit (the ungoat law).

## Procedure axis — the `ghostlog-verify` skill (ONE new fleet skill)

- **Trigger:** "formally verify an existing Rust component against a protocol spec", "prove the code refines the spec", owner names ghost-log / ReFlex / flexible refinement. **Dedup vs standing skills (gate-checked):** nearest by trigger text — `chain-sec` (riir-ai: "touching src/programs/ or the CPI dispatch path, before binding the mainnet KAT ledger… hygiene pass" — checklist AUDIT-tier, not proof-tier), `security-audit` (katgpt-rs: "focused reviews of wire, FFI, or secrets surfaces… six-phase audit" — trust-boundary review), `specdec-verify` (katgpt-rs — speculative-decoding gates; shares only the word "verify"). None claims spec-level refinement proof. Name avoids BOTH collisions the gate flagged: "flexrefine" rejected (fleet reads `refine` as riir-refine/cargo-refine), "reflex-verify" rejected (riir-reflex = the decision-serving repo) → **`ghostlog-verify`**.
- **Home:** `katgpt-rs/.agents/skills/ghostlog-verify/SKILL.md` + the global symlink (fleet-global craft — the targets span riir-chain/riir-infer/riir-ai).
- **Content:** the PROCEDURE transcribed (phases with checks, the five standing laws, stop-and-ask list, negative-controls requirement, final-report shape, fleet mapping to our surfaces + the scoped-pilot verdict reference) — never pasted source text. Frontmatter: one-line colon-free description, `yaml.safe_load`-checked before push (gate discharge).
- **Leakage note:** the playbook's negative-control + no-assume discipline is the same family as `grammar-not-answers`' echo/leak gates — cited as the governing doctrine inside the skill, not reinvented.

## Recording

- Queue line appended to `.distill/001_mining_queue_snapshot.md` (same commit).
- Batch plan: `.plans/541_reflex_findings_transcription_batch.md` (plan-first; nominal batch = next free at execution — 541 is in flight on amo as the Lachesis batch, expect 542+).
- Pilot issue: riir-chain `.issues/195_reflex_pilot_quorum_catchup.md` (the verdict-gated smallest-target unit with cost cap + kill bar).
- Skill: `../katgpt-rs/.agents/skills/ghostlog-verify/SKILL.md` (separate repo commit).
- `.raw/reflex` REMOVED at this commit; all quotes re-verify at Plan 541 T0 re-clone.

## Recording — the pilot LANDED (2026-12-17, zed-a1bfe780@m3)

- **riir-chain issue 195: GATE GREEN — the Verus scoped pilot is a GO at its pre-registered scope.** Merge `0c9ee32f` on riir-chain develop (pilot commits 97f67cf3 / 0a4b109e / cc38b291 rebased on 8674782a); issue file REMOVED per the noise rule — riir-chain HISTORY.md 2026-12-17 is the record. Landing verdict: delegated session `c48261b3-1998-47d1-ac64-e4502197721e` round 1 AGREE.
- **Scope wording (the verdict's requirement): PORT-VERIFIED + PARITY-BOUND — never "riir-chain source verified".** The refinement is proved on the port (`.proofs/verus/src/port/`); its link to the shipped fold helpers is the parity lane (strong but empirical).
- Gate receipt: riir-chain `.proofs/verus/verification-summary.md` — 194 verified / 0 errors ×2 (verus 0.2026.12.13.c2ee748), top theorem `theorem_exec_run_round` composes (host premises only), 6/6 negative controls rejected (incl. the verdict-added falsifiers: the 33-distinct max-over-all claim and the honest-minority agreement claim), parity lane 231 cases byte-identical vs the real crates on the merged tip, constraints hold (no assume/admit/external_body on protocol logic; port ledger ≈ 1.0% vs the 15% bar; ≈ 26 h of the 42 h cap).
- Measured value (riir-chain `.proofs/verus/findings.md` F1): three SPEC-side bugs caught — hand-written spec statements that were mathematically false; the verifier refused them. The method's value proposition reproduced on the first shakedown.
- Fleet-wide posture UNCHANGED (the scope decision stands): Verus lives in riir-chain `.proofs/` only; the `ghostlog-verify` skill transcribes the procedure; a second surface (T3 riir-infer-dist) is NOT filed until the work queue asks. Kill-bar/cap lessons: none fired; the toolchain pin + provisioning recipe are recorded in riir-chain `.proofs/verus/TOOLCHAIN.md` + `parity/README.md` (the blake3 rlib must be built by the same rustc release the verus binary reports).

## Caveats

1. The corpus yield is CONDITIONAL on the findings-docs mining pass (Plan 541 T0) — this verdict graded the summary table + playbook + overview; candidate grades may shift a band either way at re-derivation, and the plan pre-registers that re-derivation as its first task.
2. The sec rules' regime conditions are external-system-shaped (quorum/credit/TCP/retry) — most land suggestion-only **NotBenchable-by-domain** (the dial9/B136 annotation class). B− rests on decision content; it is NOT a GOAT-cell claim.
3. Cost + toolchain: any actual verification campaign is verdict-gated through issue 195's pre-registered cap and kill bar; a second proof toolchain (Verus) exists only inside the scoped pilot until its gate pays.
4. 108★/14 forks is a young project; pin drift is expected — every future citation re-clones and re-pins (the batch T0 law).

## Recording — Batch 542 landing (2026-12-16, zed-amo-idle-b542@amo)

- LANDED: `entries_13.rs` ×5 suggest-only NotBenchable-by-domain (C1 delta-rs D1 retry-ownership [InputValidation], C2 config-bound-at-intake KAD-11/12/13+TCP-02/03 [InputValidation], C3 quinn Q5 credit-check-vs-saturating-counter [Numerics], C4 raftrs Finding 9 request-instance binding [InputValidation], C5 qdrant E1b/E1c replay-revalidation [InputValidation]) + the KAD-03 FACE count-neutral on entries_12's `quorum-counts-distinct-senders-not-message-multiplicity` — sec 159 → 164, workspace total 2325 → 2330.
- **Pin drift disclosed (the caveat-4 expectation):** the clone moved `c7f6215a` → `e244672c` (3 commits; ONLY qdrant/findings.md changed, +84 additive lines from the new theorem run #39 — the re-derivation read at the NEW head, strictly more evidence).
- **Corrections carried in-rule (the T0 re-derivation's findings):** (a) the research note's case ids are the SUMMARY's — findings-doc ids are KAD-11/12/13 (the doc's KAD-10 is a different bug) + E1b/E1c + D1/D2; (b) `R-01` = raftrs Finding 9 and the verdict's "(raft-rs #600)" is NOT SUPPORTED anywhere in the docs — struck; (c) the quinn premise was INVERTED in the verdict's line — the counter's adds ARE saturating, the CHECK's arithmetic is not (the rule carries the corrected mechanism); (d) C1 grounds on D1 alone (DL-02→D2 is a different law — no fault injected); (e) C5's E1c was FIXED upstream post-pin (#11569) — decision content only.
- Upstream postures per the P113 law: delta-rs D1 unreported (open fix space, recorded never auto-filed); libp2p KAD-11/12/13 open + smoltcp TCP-02 #1235 open + TCP-03 unreported; quinn Q5 unreported (port fix verifies, 352 upstream tests green on the patched tree); raftrs Finding 9 not-reported-by-decision with the etcd SIBLING fix LANDED (raft#397); qdrant E1b #12177 open.
- Gates: fixtures b542_sec standalone debug AND -O, 0 warnings, both postures exit 0 (the gate caught THREE model defects en route: the C4 advance semantics [pop the prefix up-to-and-including, not the first match], the C5 crash-window state [the abort lands before the op's own change — the doc's TWO-active-replica shape], and the C3 absent-work class [the `let _ =` discarded verdict let -O delete the overflow panic — bound + black_box]); lib 4711/0 at the sec posture + 0 failed at default; clippy -D clean at both postures; retrieval floors HELD 30/0 latent (270 s, no re-pin); pins_manifest --write (sec 164); count web one-landing (AGENTS §Role, README feature row, .docs/11_domains/sec.md, tests.rs one-landing chain 164, health_views line 164 + total 2330); score-bench NOT owed (corpus-only suggestion delta, the B368/B515 class); the method axis EXCLUDED per the verdict (ghostlog-verify skill + riir-chain issue 195 pilot are the homes).
- Session: zed-amo-idle-b542@amo, epoch 1797450261; lease exp 2026-12-18T19:10Z (folded at landing).
