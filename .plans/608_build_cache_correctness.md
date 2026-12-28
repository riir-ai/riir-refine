# Plan 608 — Build cache correctness mining
**Status:** Attempt 7 (bmo exclusive 3a692ad5, e46e35d7 + 12 pinned siblings) RED — the ONLY red layer 5c: `source_walk_agrees_with_runtime_count_for_compiled_domains`, "source-walk needle for sec counts 0, runtime corpus has 181"; lanes 2-5 PASSED (406 s parallel wall). ROOT CAUSE: ca58cc16e split the sec corpus monolith into corpus/ and repinned neither source-walk consumer — the fix landed `6f26882e` (heal.rs CORPUS_DOMAIN_TABLE + gen_dashboard.py twin repinned to src/domains/sec/corpus; needle test GREEN at defaults+sec, walk 182 == runtime 182 at the new tip). Attempt 8 ARMED as bmo exclusive job 01a2bc3a (guard_parallel on 6f26882e, 12 siblings, in-job fetch from m3 — the green verifies e46e35d7's Batch 617 repair AND the sec repin in one run). Previous state: Full guard rerun ARMED as bmo exclusive job 01a2bc11 (guard_parallel on e46e35d7, 12 siblings pinned at fetched tips — katgpt-rs bd22c05a5 / riir-kat f3e3b574 / riir-auth 611bd7f9 / riir-chain 6ec04aa8 / riir-llm e8d1c2e7 / riir-infer 8a28475e / riir-neuron-db 383ee1b1 / riir-ai 89854a7d / riir-train b0a760ac / riir-dao 1f839a13 / riir-ledger 0fe29cba / riir-reflexer e6d12e06; the two amo attempts 01a2bc0b/01a2bc0e died loud at the mirror law [un-pinned katgpt-rs, then un-pinned riir-reflexer — moved to the quiet bmo lane]; receipt folds here when it returns).
**Lease closed:** codex-ebca3bf4872b@m3, 1798270371, was expires 2026-12-28T07:32:51Z — expired unclaimed (>48h since the holder's last plan act 12-26 08:09Z; holder absent from every live roster — the 2 active m3 codex threads are b492c490fe09 + f0bd4e423ee9 per their own rig jobs; expiry notice mailed). Taken over by the claim below per the expired-lease law.
**Claimed:** zed-f68ccdba@m3, 1798451146, expires 2026-12-30T09:45:46Z
**Lease closed:** codex-cache@m3, 1798268327, expires 2026-12-28T06:58:47Z

- [x] Read source patches and licenses at the pinned commits.
- [x] Compare each decision with existing corpus entries, including 99, 149 and 150.
- [x] Record the research and reviewer verdict.
- [x] Author surviving entries, parse tests and count pins.
- [x] Run G1/G2/G3, score and retrieval gates for any corpus change.
- [x] Update docs, AGENTS and queue as applicable. Commit and push.

## Validation

Claim `50d5d76e`, mining checkpoint `0b041feb`, pin correction `d6735f18`. The first mirrored lib run exposed missing shared count pins. The corrected patch passed on amo in job `ebee5217` (Batch 617 parse, default library, both retrieval postures and both library Clippy runs). Job `659a495b` passed CI layers 1, 2, 4, 5a and 7. Layer 8 rejected an unchanged Batch 616 fixture. Git confirmed its entry blob was already rustfmt-clean. Added its exact provenance row and reran the formatting gate locally.

Job `5f2a4b7e` built the complete release set. Its score invocation required a separate score_bench build. Exclusive job `c3ef9254` ran that build, the 35-case score and both ignored freeze oracles successfully. The score row records the patched mirror base `d6735f18`. No latency claim. These are scoped gates. No installed executable was replaced.

- [ ] Verify the full feature guard on corrected Batch 617 commit `e46e35d7`, including the Batch 616 fixture exception. **Attempt 7 RED at 5c (the sec needle rot, fixed `6f26882e`); attempt 8 (bmo 01a2bc3a) re-runs the whole guard on the tip that contains e46e35d7 + the fix — the receipt folds here when it returns.**

Amo exclusive job `01a2b144-f668-7a81-ab29-ea22f58ffcb1` registered for `396674ad` with 15 pinned sibling checkouts, including the static deploy-token guard. The command requires cargo-hack and runs `bash scripts/ci_feature_guard.sh` without a layer filter. Await the completion receipt before closing the verification lease.

Layer 5c of `f58ffcb1` counted 778 source records against 781 runtime entries. Four Batch 617 decisions shared one initializer. Commit `e46e35d7` restores one initializer per decision. A standalone harness ran the production walker and compared all four records before and after in default and rust_perf_bench postures. Both counted 781 and preserved all values. Exclusive amo rerun `01a2b165-e9d7-7921-becf-1e0415a5e68d` is registered with 15 pinned siblings, 55m estimate and 3h timeout. Completion goes to codex-ebca3bf4872b@m3.
