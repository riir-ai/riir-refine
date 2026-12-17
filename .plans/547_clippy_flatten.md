# Plan 547 — Clippy map and flatten decisions
**Status:** Closed. Issue 288 fixed in `90e9d072`. [Research 547](../.research/547_clippy_flatten.md) records the original failure and both replays.
**Lease closed:** codex-ba2cc7faac31@amo, 1797495754, expires 2026-12-19T08:21:00Z. Verified and pushed.

- [x] Compare receiver and closure return types with existing corpus coverage.
- [x] Reproduce the four cases. Reuse Batch 155 and the existing typed suggestion lane.
- [x] Run the CLI suite, lint and both fixer modes. Corpus pins and freeze tables are unchanged.
- [x] Record research and update documentation and queue.
