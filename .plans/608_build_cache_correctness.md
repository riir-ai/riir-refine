# Plan 608 — Build cache correctness mining
**Status:** Batch 617 source count repaired. Full guard rerun queued on amo.
**Claimed:** codex-ebca3bf4872b@m3, 1798270371, expires 2026-12-28T07:32:51Z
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

- [ ] Verify the full feature guard on corrected Batch 617 commit `e46e35d7`, including the Batch 616 fixture exception.

Amo exclusive job `01a2b144-f668-7a81-ab29-ea22f58ffcb1` registered for `396674ad` with 15 pinned sibling checkouts, including the static deploy-token guard. The command requires cargo-hack and runs `bash scripts/ci_feature_guard.sh` without a layer filter. Await the completion receipt before closing the verification lease.

Layer 5c of `f58ffcb1` counted 778 source records against 781 runtime entries. Four Batch 617 decisions shared one initializer. Commit `e46e35d7` restores one initializer per decision. A standalone harness ran the production walker and compared all four records before and after in default and rust_perf_bench postures. Both counted 781 and preserved all values. Exclusive amo rerun `01a2b165-e9d7-7921-becf-1e0415a5e68d` is registered with 15 pinned siblings, 55m estimate and 3h timeout. Completion goes to codex-ebca3bf4872b@m3.
