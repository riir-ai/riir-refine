# Issue 288 — map_flatten loses type-directed edits
**Status:** Open. Plan 547 reproduced two remaining warnings on cargo-refine 5c8f4bfbe288.
**Claimed:** codex-ba2cc7faac31@amo, 1797495900, expires 2026-12-19T08:25:00Z

- [ ] Preserve the compiler-selected method for Option, Result and iterator calls when a verified suggestion is available.
- [ ] Replay the four-site example through the fixer and re-lint. The aggregate fix percentage alone cannot establish that a file is clean.

In an edition 2021 crate, map a checked addition over Some(3i32) and map
an Ok constructor over Result<i32, ()>, then flatten each. Include two
iterators returning Option and arrays. Clippy 1.99 emits and_then twice,
filter_map and flat_map. Both auto and explicit JSON modes of the fixer
kept only the iterator edits. Compilation rolled back both E0599 edits.
