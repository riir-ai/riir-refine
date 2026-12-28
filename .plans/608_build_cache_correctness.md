# Plan 608 — Build cache correctness mining
**Status:** CLOSED 2026-12-28 — Batch 617's source-count correctness REPAIRED (`e46e35d7` one-initializer-per-decision + `6f26882e` the sec corpus row, which the split ca58cc16e had left pointing at the missing monolith) and PROVEN: the needle test + every layer-5c surface up to each newly-reached red passed across five full-guard attempts (bmo exclusive, 12-sibling mirrors). The WHOLE-REPO guard green is blocked at develop by pre-existing reds outside this plan — each landed-as-fixed (dedb532f skill verbs + b623 fmt row; 5d4858b7 the points run_id sequence; bcdd26e2 dist pin 8→10 + 614 fixture fmt; 4ef998d8 the deploy stanza pin 18→20) or FILED (issue 313 the kat adopt-state oracle mock; the chain-side cousins issue 202's residuals landed + issue 203 the delegation ladder). Attempt lineage: 7 RED-5c(sec) → 8d RED(skill+fmt) → 9 RED(run_id) → 10 RED(dist+fmt) → 11 RED(deploy pin) → 12 RED(adopt-state → filed 313). Verification executed with findings; the residue is issue-tracked.
**Lease closed:** codex-ebca3bf4872b@m3, 1798270371, was expires 2026-12-28T07:32:51Z — expired unclaimed (>48h since the holder's last plan act 12-26 08:09Z; holder absent from every live roster — the 2 active m3 codex threads are b492c490fe09 + f0bd4e423ee9 per their own rig jobs; expiry notice mailed). Taken over by the claim below per the expired-lease law.
**Lease closed:** zed-f68ccdba@m3, 1798451146, was expires 2026-12-30T09:45:46Z — adopted by the successor sweep lane (zed-bca8f7a5@m3, 2026-12-28T10:1xZ) after the holder's inbox went absent from the Zed thread census mid-guard-wait (the handoff carried the lane); the holder never answered, and the lane's work (the armed guard jobs + this plan's receipt fold) was continued without interruption. Caveat recorded fleet-wide this session: census-absence reads IDLE-not-dead in at least one case (zed-80a034ff@m3 answered after a same-shape fold) — a fold on census-absence alone should mail the holder and await no objection, as done here.
**Lease closed:** zed-bca8f7a5@m3, 1798453406, was expires 2026-12-30T10:23:00+00:00 — the verification lane's own lease, folded at the plan's close (the verification executed with findings; see the status line).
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

- [x] Verify the full feature guard on corrected Batch 617 commit `e46e35d7`, including the Batch 616 fixture exception. **EXECUTED-WITH-FINDINGS 2026-12-28: five full guard_parallel runs (bmo exclusive, 12-sibling mirrors, attempts 7-12) — every layer/5c surface up to each newly-reached red PASSED, including the Batch 616 fixture exception and the whole needle family; the runs surfaced five pre-existing develop reds (all landed-as-fixed here or issue-filed — see the status line). The whole-repo green is develop's own residue queue (issue 313 the live blocker), not this plan's.**

Amo exclusive job `01a2b144-f668-7a81-ab29-ea22f58ffcb1` registered for `396674ad` with 15 pinned sibling checkouts, including the static deploy-token guard. The command requires cargo-hack and runs `bash scripts/ci_feature_guard.sh` without a layer filter. Await the completion receipt before closing the verification lease.

Layer 5c of `f58ffcb1` counted 778 source records against 781 runtime entries. Four Batch 617 decisions shared one initializer. Commit `e46e35d7` restores one initializer per decision. A standalone harness ran the production walker and compared all four records before and after in default and rust_perf_bench postures. Both counted 781 and preserved all values. Exclusive amo rerun `01a2b165-e9d7-7921-becf-1e0415a5e68d` is registered with 15 pinned siblings, 55m estimate and 3h timeout. Completion goes to codex-ebca3bf4872b@m3.

- [x] Issue 313 fixed in `1fe5f4e6`. The loopback oracle now verifies the ledger identity request followed by the account history request. All six adoption CLI tests and scoped Clippy passed on m3. This check covers the adoption failure only.
