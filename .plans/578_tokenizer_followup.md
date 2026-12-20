# Plan 578 — Batch 564 tokenizer follow-up
**Status:** LANDED — Batch 564, 718f47fa4. Two suggestions, no automatic rewrites.
**Lease closed:** codex-bdf5dc85805a@m3, 1797774250, expires 2026-12-22T13:44:10+00:00

- [x] Verify the pinned tokenizer implementation and deduplicate against the current corpus.
- [x] Independently review R4 and R7 for distinct bounded decisions.
- [x] Record dispositions and verify any admitted corpus change before publication.

## Review evidence

Pinned huggingface/tokenizers at a2b598011f64c92e6b9b54193481d477e862cd64. Both independent reviews found distinct decisions.

- R4. In tk-encode/src/models/bpe/tables.rs lines 90–208 and 263–273, reorder both axes by minimum producer rank with deterministic external ID ties. Preserve the original payload per pair. The one-key dense slots, sparse blocks and static hash in entries_72, entries_60 and entries_33 lack this ordering. The fixture compares all 515 × 515 keys and checks repeated products, flags, sentinel width and overflow lookup.
- R7. In tk-encode/src/vocab/buckets.rs lines 131–210 and 293–449, index starts by the first byte after a safe shared prefix. Try lengths in descending order and resume one byte after a rejected start. Generic scans, single needles, WordPiece and pretoken transitions in entries_30, entries_31, entries_71 and entries_195 have different contracts. The fixture verifies overlaps, boundary rejection and scalar fallback. Full long-key comparison is a local safeguard beyond the upstream fingerprint.

Amo job b33b07f2 passed debug and optimized fixtures, three Clippy configurations, default and rust_perf_bench library tests (4,244 and 4,283 passed), and both retrieval configurations (31 passed each). The prose gate refused the changed count sentence. After restoring its expected wording, the local compiled manifest and prose gate passed with the same Rust files. No benchmark spec or speed claim. A consumer must price construction, memory and lookup together.
