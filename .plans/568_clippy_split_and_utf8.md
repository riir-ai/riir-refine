# Plan 568 — Clippy split limits and UTF-8 round trips
**Status:** Closed. [Research 572](../.research/572_clippy_split_and_utf8.md) reproduces two behavior changes. No automatic edits admitted.
**Lease closed:** codex-3d17a5e69cc9@m3, 1797596328, expires 2026-12-20T12:18:48Z

- [x] Test needless_splitn and string_from_utf8_as_bytes on ordinary calls and method resolution counterexamples.
- [x] Compare compiler suggestions at two optimization levels and record the admission decision.
