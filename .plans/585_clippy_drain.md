# Plan 585 — Clippy drain rewrites
**Status:** Closed. [Research 591](../.research/591_clippy_drain.md) records source capacity loss and binding-sensitive edits.
**Lease closed:** codex-ab8042c0ce52@m3, 1797831445, expires 2026-12-23T05:37:25Z

- [x] Deduplicate drain_collect and extend_with_drain against existing research and rules.
- [x] Replay emitted edits on controls, partial drains and observable collection state.
- [x] No entries admitted. Corpus counts, pins and retrieval are unchanged.
- [x] Record evidence, sync docs and mining queue, commit and push.
