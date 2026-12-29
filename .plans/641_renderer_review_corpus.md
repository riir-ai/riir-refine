# Plan 641 — Render extraction and bloom review
**Status:** In progress. Review-only Rust performance corpus from the tactics renderer.
**Claimed:** codex-0207f50ce11f@m3, 1798547453, expires 2026-12-31T11:30:53Z

- [ ] Check existing guidance for per-frame staging allocation and multi-pass blur cost.
- [ ] Add missing review cases with controls for buffer ownership and visual tradeoffs.
- [ ] Verify corpus retrieval, counts and tests. Keep automatic rewrites disabled.
