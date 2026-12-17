# Plan 547 — Clippy map and flatten decisions
**Status:** Active. Issue 288 claimed in `264292a5`. [Research 547](../.research/547_clippy_flatten.md) reproduces the gap. Verification job `01a2831d-9002-7770-a166-da217cc0508a` queued on amo, driver `/tmp/p547.ewqCRP/check.sh`. Local code and test awaiting verification.
**Claimed:** codex-ba2cc7faac31@amo, 1797495754, expires 2026-12-19T08:21:00Z

- [x] Compare receiver and closure return types with existing corpus coverage.
- [x] Reproduce the four cases. Reuse Batch 155 and the existing typed suggestion lane.
- [ ] Run the CLI suite, lint and both fixer modes. Corpus pins and freeze tables are unchanged.
- [ ] Record research and update documentation and queue.
