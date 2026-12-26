# Plan 608 — Build cache correctness mining
**Status:** IN PROGRESS — Forge and Cargo candidate pool from the 2026-12-26 queue head.
**Claimed:** codex-cache@m3, 1798268327, expires 2026-12-28T06:58:47Z

- [ ] Read source patches and licenses at the pinned commits.
- [ ] Compare each decision with existing corpus entries, including 99, 149 and 150.
- [ ] Record the research and reviewer verdict.
- [ ] Author surviving entries, parse tests and count pins.
- [ ] Run G1/G2/G3, score and retrieval gates for any corpus change.
- [ ] Update docs, AGENTS and queue as applicable. Commit and push.

## Mining checkpoint

- [x] Read source patches and licenses at the pinned commits.
- [x] Compare each decision with existing corpus entries, including 99, 149 and 150.
- [x] Record the research and reviewer verdict.
- [x] Author surviving entries, parse tests and count pins.

Claim `50d5d76e`. Research 613 records the four rulings. Candidate patch `p608_candidate.patch` applies to this checkout via `git apply`. The proposed Batch 617 and entries_214 numbers require rechecking on landing. No change to the shipped corpus or standing pins at this checkpoint.
