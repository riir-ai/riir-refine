# Plan 585 — Clippy drain rewrites
**Status:** In progress. Evaluate collection ownership and capacity before admission.
**Claimed:** codex-ab8042c0ce52@m3, 1797831445, expires 2026-12-23T05:37:25Z

- [ ] Deduplicate drain_collect and extend_with_drain against existing research and rules.
- [ ] Replay emitted edits on controls, partial drains and observable collection state.
- [ ] Admit only proven rewrites. Run corpus gates, update pins and measure retrieval if entries change.
- [ ] Record evidence, sync docs and mining queue, commit and push.
