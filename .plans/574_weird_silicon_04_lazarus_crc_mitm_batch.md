# Plan 574 — weird-silicon `04-lazarus-crc`: the meet-in-the-middle CRC search-algebra batch

**Status:** CLAIMED (04-lazarus-crc@m3, epoch 1797708360, expires 2026-12-21T19:26:00+00:00) — verdict MARGINAL C+ **conditional** (Research 579 is the controlling record; delegated-owner gate session `62f397f3-f59a-4212-aed3-077759f49a35` r1 REVISE → r2 AGREE 2026-12-20); nominal Batch 560 + `entries_193` re-derived at claim 2026-12-19T19:26Z (B559 landed `d5fd639fd` — Plan 573's allocator batch first-allocated `entries_192`; tip at claim `bce709e97`; fixtures follow the batch: `b560_perf_fixtures.rs`)

**Claimed:** 04-lazarus-crc@m3, 1797708360, expires 2026-12-21T19:26:00+00:00

Source: `github.com/alesha-pro/weird-silicon` scoped to `04-lazarus-crc/` — PIN `063d4e43b0018a066648b13bc0c42a55a02f220c` (single squashed commit; the SAME pin as Research 561/riir-infer 063 — one pinned clone covers every weird-silicon surface). MIT in-tree. Name-collision hazards carried in Research 579 §Name collisions AND in the rule doc comments (Lazarus ≠ the Microsoft backdoor paper; "meet-in-the-middle" spelled out, never the MITM acronym).

## ⛔ Pre-registered outcome gate (BEFORE any corpus edit — the verdict's condition)

- **The GOAT cell must show the operation-count win** (enumeration arm = |P|^k full-file CRC byte-passes vs the meet-in-the-middle arm = 2·|P^(k/2)| hole-local CRCs + basis precompute + table probes) **with exact CRC parity** — bit-identical solution indices vs brute force on constructed fixtures, duplicate-key collision arms included (≥2 chain hits → both SHA-checked, `sha_checks == 2` class).
- **On cell failure: the grade drops to MARGINAL C− RECORD-ONLY** (Research 579 stays, rules demote, NO corpus edit) — never face-only. Home-firing is ~zero (disclosed per the B483 weak-home-firing precedent); the C+ rests entirely on the cell.
- The cell REUSES the `examples/b483_flint_crc_cell.rs` harness posture (verified present) — never a second CRC fixture harness.

## The cancellable boundary (negatively tested)

The rule fires only where the combining operation is **cancellable** — XOR over GF(2) or modular addition. A negative fixture arms a NON-invertible combine (max, and OR) under the same target-search shape and must show the rule **declining to fire** — pinned so the rule text cannot widen to "any associative op".

## Phases

### Phase 0 — T0/T1: provenance + dedup

- [ ] T0 — clone state: `.raw/weird-silicon` should still exist (Plan 559 T7 owns its removal; if gone, re-clone + re-pin at `063d4e43`); re-verify every Research 579 quote at the pin (join.cpp / core.py / engine.py — 721 lines, fast).
- [ ] T1 — dedup re-verification at landing HEAD, 3+ vocabularies both domains (`meet-in-the-middle`, `half-space`, `delta join`, `birthday`, `composable target`): B483 `bitwise-crc-loop-to-nibble-table` (entries_147) adjacent-distinct adjudication in-rule; B431 kumo pair (packed-sort-key / k-of-n jump skip) cited never merged; `verify-once-at-trust-boundary` positive-instance record only.

### Phase 1 — T2/T3: authoring + fixtures

- [ ] T2 — author `src/domains/rust_perf/corpus/entries_NNN.rs` (next free entries number — `entries_191.rs` exists (coldwave B558), so re-derive at claim; likely `entries_192.rs`), wire mod.rs, one rule:
  - `composable-target-search-meets-in-middle-hash-join` (search/complexity): product-space enumeration under a cancellable composable target statistic → split axes in half, precompute half-space deltas into a chained hash table, probe the complement; every cheap-checksum hit is a candidate confirmed cryptographically (full-file check) before emission. Enabling atom in-rule: the GF(2) delta-shift basis (32 `crc32_combine(1<<b, 0, suffix)` rows per hole — per-candidate whole-file re-hashing collapses to hole-local CRC + ≤32 XORs). Regime: cancellable statistic (XOR-GF(2), modular sum), independent per-axis pools, known target, |P|^k infeasible but 2|P^(k/2)| + join feasible. Anti-regime: non-invertible combines (max/OR/min — the negative fixture pins the decline); dependent axes; small product spaces where enumeration is already cheap. Doc comment carries BOTH name-collision lines (Lazarus ≠ Microsoft 025; "meet-in-the-middle" never the acronym). UPSTREAM: present-by-construction (their own landed solver — decision content, never a PR). Bench_spec: the cell (below), honest home-firing disclosure in context_notes.
  - Face-or-second-rule decision (front-loaded): `checksum-delta-shift-across-fixed-suffix-gf2-basis` as a second rule on the CRC family vs a count-neutral FACE on `bitwise-crc-loop-to-nibble-table` — decide at T2 from the cell's delta-shift arm measurements; if face, the face text folds into entries_147's context_notes (compose-never-merge).
- [ ] T3 — fixtures `fixtures/b574_perf_fixtures.rs` (four-arm discipline, standalone-compiled AND executed debug AND -O BEFORE entry):
  - **GOAT cell arm (a) enumeration**: nested |P|^k full-file CRC enumeration at bench scale (|P| = 16, k = 4, 64-byte files — the arm must complete; op-count axis = CRC32 byte-passes counted, wall ns recorded as secondary).
  - **GOAT cell arm (b) meet-in-the-middle**: basis precompute + half-space table + probe; byte-passes counted the same way.
  - **Exactness arm**: MITM solution indices == brute-force enumeration solution indices on constructed fixtures, including a duplicate-key CRC collision fixture (two distinct candidate tuples with equal full-file CRC → both SHA-checked, exactly one emitted or none).
  - **Negative arms**: max-combine and OR-combine under the same shape → the rule's predicate DECLINES (fixture asserts the decline path).
  - **Honesty arms**: missing-candidate → no reconstruction; empty-pool → refuse.
  - **Bar (pre-registered)**: op-count ratio ≥ 20× at the fixture scale (theoretical 128× at |P|=16; wall disclosed beside, never the bar). Ratio < 20× or any exactness failure → the outcome gate fires → C− record-only, no corpus edit.

### Phase 2 — T4–T6: gates, pins, records

- [ ] T4 — gates: rust_perf lib + default lib; clippy −D (default + no-default + the touched-feature postures); retrieval floors both lanes; fmt bare-per-file on touched files.
- [ ] T5 — count pins one-landing: pins_manifest --write; AGENTS §Role + README + .docs/11_domains heads; health_views; the rust_perf mod.rs narrative head; the kernel-side rust_perf witness.
- [ ] T6 — records: Research 579 Status → LANDED with the cell receipt; this plan's `- [x]`; queue-snapshot LANDING row; verdict-gate session id `62f397f3-f59a-4212-aed3-077759f49a35` carried into the landing row.

### Phase 3 — T7: landing + teardown

- [ ] T7 — dual_allocation gate pre-push; landing commit; **teardown: `.raw/weird-silicon` removal ONLY IF Plan 559's T7 has not already removed it** (the clone is 559's to tear down while that batch is in flight; if 559 landed/removed it, nothing to do — never double-delete; record which lane removed it).
