# Bench 187 — Batch 510 R1 GOAT cell: `stat-settled re-verification` (Plan 488 / Research 516)

**Status:** LANDED (cell PASS at both postures — R1 stands as a rule; the demotion clause did not fire)

## Pre-registration

The three-arm shape + the G-bars were written into `.plans/488` T2's amendment BEFORE the cell ran (zed-7a7b9266@amo, 2026-12-14, the amendment commit carries them). The demotion clause: the ledger hashing ≥ the incumbent on the clean warm pass, or any (b) arm escaping its catcher → R1 = face on the re-digest-all incumbent, batch stays suggestion-grade.

## Cell

`tmp/r1_cell.rs` (standalone, std-only, `rustc --edition 2021` direct compile) — the model reproduces subrosa's DECISIONS at pin `02146cb950750e4c58e775708b0b5304ec02d020` in portable Rust (zero source text pasted): the six-field stat tuple `(dev, ino, size, mtime_ns, ctime_ns, mode)`; take-kind known() = FULL tuple equality → digest from the record, no byte read; seal-kind known() = (size, mtime) only (the re-link tolerance); `settle()` gates on `ctime < floor`; `change_now()` = the two-change coarse-clock dance on the lock file; the tree digest folds (name, exec, size, content-digest) — the TUPLE IS NOT the state identity; discard + refund + cold rebuild on tree mismatch; the verify lane reads every byte.

Model tree: 64 files × 4096 B; ×3 runs, every run re-seeded from canonical bodies (a previous run's mutations must not leak into the next run's arms — the seed-outside-loop bug was caught by the cell itself and fixed before the verdict; the failing arm was (b1) reading idempotent mutations, not a mechanism break).

## Results (debug AND -O, identical; 2026-12-14, amo, AC, load ~11/30 disclosed — the axis is byte COUNTS, load-invariant)

| arm | ledger bytes hashed | incumbent bytes hashed | verdict |
|---|---|---|---|
| (c) clean warm pass | **0** | 262,144 | G2 WIN (the settled pass hashes nothing) |
| (a) stat-changed-bytes-same | **4,096** (exactly the touched file) | 262,144 | G1-a hold (the touched file must NOT skip; skip decision deterministic from the tuple) |
| (b1) post-seal preserved-mtime mutation | 4,096 re-read → tree mismatch → **discard + refund + cold rebuild** (262,144) | — | G1-b hold (ctime moves on Unix; the take catches) |
| (b2) in-window preserved-mtime mutation | seal **absorbs** (stale digest carried + the moved ctime settles into the record) → later takes stay WRONG (disclosed) → verify lane **catches** (full read, names the file) → eviction repair = full cold acquire | — | G1-b2 hold (the doc's residual, modeled precisely) |
| G3 cold parity (no stat record) | 262,144 | 262,144 | parity asserted |
| G4 determinism | ×3 identical totals (both postures) | | hold |

## Findings of record

1. **The (b2) residual is deeper than the pre-registration assumed** (discovered by the model, honestly recorded): the seal's (size,mtime)-only match not only carries the stale digest — the settle() writes the MUTATED ctime into the record, so every LATER take trusts the file completely; the mutation is invisible until `sr store verify` (the source's own sentence: "a write in place of a file of the take that sets the modification time back" stays until verify reads the slot). The repair is the source's own path: remove the tree, the next acquire rebuilds from bytes. The rule text carries this precision: the take-window class is caught by the next take (ctime moves); the seal-window class is caught ONLY by the verify lane.
2. **Tuple-vs-identity separation is load-bearing**: the source's tree digest folds (name, exec, size, content-digest) — an mtime touch moves the tuple (→ re-hash) without moving the state identity (→ the restore still succeeds). The cell's first draft folded the tuple into the tree and arm (a) failed — the model corrected to the source's semantics before the verdict (a modeling bug, not a mechanism break).
3. **The verdict's R1 dedup quote lives on entries_05** (`resume-revalidates-provenance-before-reuse`: "revalidate every identity input ... re-digest each cached part, before any reuse") while the verdict named entries_99 — both are incumbents: entries_05 owns re-digest-ALL (the cost incumbent R1 refines), entries_99 owns the all-or-nothing adoption transaction (R1 keeps: mismatch = discard + refund). The demotion face target corrects to entries_05 (compose entries_99).

## Verdict

**G1–G4 PASS — R1 `stat-settled re-verification` stands as a rust_perf rule (caching/io, BENCHABLE-shaped on the bytes-hashed axis).** The demotion clause did not fire. The cell binary rides the b510 fixture preflight as arm f510_r1a (the fixture law: standalone debug AND -O, zero warnings — both proven here).
