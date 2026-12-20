# Issue 300 — Isolate registry staging and bind the marker to the archived revision
**Status:** OPEN — Release tooling only. No publication.
**Claimed:** codex-10a54354849c@m3, 1797792891, expires 2026-12-22T18:54:51Z

The staging script deletes a predictable directory before building. Two runs with identical arguments can delete each other's files. The archive and marker resolve the input ref separately, so a moving branch can mislabel the staged source.

- [ ] Allocate a private directory per invocation and resolve the commit once.
- [ ] Exercise offline manifest staging and verify failure behavior without publishing.
- [ ] Preserve the existing release checks and document the fix.
