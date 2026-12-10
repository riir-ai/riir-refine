# Bench 181 — B483 T3: the R1 `bitwise-crc-loop-to-nibble-table` pre-registered FOUR-ARM cell (plan 451 / Research 485, verdict r1 condition 1)

**Verdict: WIN — the table arms beat the bitwise loop at every size (nibble 1.55–1.58×, byte-table 2.05–2.16×), the fold-to-C+ clause does NOT fire, R1 stays B-grade BENCHABLE-shaped. The crc32fast reference margin (313–387×) is DISCLOSED honestly — the rule claims a NO-DEP fix for the hand-rolled-checksum caller class, never a beat-the-crate claim.**

## Protocol (per the pre-registration)

- Arms: (1) the bitwise 8-step reflected loop (the incumbent/trigger), (2) the 16-entry nibble table (the fix, the IEEE second-index-from-original-state shortcut), (3) the classic 256-entry byte table, (4) `crc32fast` REFERENCE (the honest baseline).
- Sweep-first (the T0 kill-gate): exhaustive equivalence — ALL 256 byte values × 256 initial states × 6 message lengths (raw pre-xorout states), BOTH polynomials (IEEE 0xEDB8_8320 + Castagnoli 0x82F6_3B78), plus the 4 known-answer anchors (CRC-32/CRC-32C "123456789", incl. the crc32fast arm itself) — **EQUIV PASS**.
- Sizes n = 1K/16K/262K deterministic pseudorandom messages (SplitMix64 seed 0xB483_…0001 ^ n); interleaved (A,B) chunked timing (8 MiB work budget per round, 15 rounds), MEDIAN-of-rounds ns/byte per arm; digest cross-check on the timed data (all four arms bit-identical, asserted in-cell).

## Results (median ns/byte, ratios vs bitwise)

| n | bitwise | nibble (×) | byte256 (×) | crc32fast (×) |
|---|---|---|---|---|
| 1 024 | 3.58–3.67 | 2.27–2.33 (**1.56–1.58×**) | 1.67–1.71 (**2.08–2.16×**) | 0.010–0.012 (313–318×) |
| 16 384 | 3.59–3.73 | 2.31–2.36 (**1.55–1.58×**) | 1.71–1.76 (**2.08–2.12×**) | 0.009–0.010 (380–387×) |
| 262 144 | 3.55–3.65 | 2.29–2.34 (**1.55–1.57×**) | 1.72–1.75 (**2.05–2.09×**) | 0.010 (368–376×) |

Five release runs (one build, five invocations — the per-run spread shown is the min–max band across runs; run-to-run stability ≈ ±2%): every run WIN-or-tie at every n for BOTH table arms, verdict-stable. The nibble form (the rule's fix) carries 2 lookups + shifts per byte vs 8 dependent shift/xor/and/neg steps; the byte-table classic beats it further at one lookup — the rule prices the ONE-CACHE-LINE form (64 B vs 1 KiB, the fixture's f483_r1e layout law) and the source's own reasoning: the nibble table is the no-serializing two-load form whose table stays line-resident, the classic 4-line table trades footprint for one fewer lookup. Both forms the rule teaches; the cell prices both.

## The crc32fast disclosure (the honesty clause)

crc32fast at ~0.01 ns/B (SIMD-folding slices + its own 16× tables + per-crate setup) is ~370× faster than the bitwise loop and ~160× faster than the scalar nibble model — the DECLINING-FREQUENCY caveat in-rule is the honest reading: modern code calls crc32fast (or a CRC32C hardware intrinsic); THIS rule's hit surface is the HAND-ROLLED checksum that never took the dependency (file formats, save games, network protocols, telemetry frames). The cell prices the no-dep fix for that caller class. No beat-the-crate claim is made or implied.

## PROVENANCE (the box-state law)

- `PROVENANCE: power=AC Power load=5.97–5.98 swap=3838.25M canary=skipped powermode=0(auto) ane=ok` — bench_preflight.sh PASSED (riir-reflex scripts copy, the fleet-standard line); the preflight re-run bracketed the measured runs (load 5.9x at all three reads).
- Box: amo (M5 Ultra, 30 cores), the runs executed alone on the timing lane (the box's other consumers were cargo compile lanes, no timing neighbor); `CARGO_TARGET_DIR=/tmp/b483tgt` (the batch's isolated target).
- Build: the worktree at claim 739835f5 + the batch authoring (the example `examples/b483_flint_crc_cell.rs` — the cell IS the landed example, release profile, rustc stable).

## Verdict gates

- G1 (equivalence): EQUIV PASS (above) — the fixtures carry the standing gates (f483_r1a–r1e, debug AND -O green).
- G2 (win-or-tie vs bitwise at every n): PASS — both table arms win at every size, every run.
- G3 (the fold-to-C+ clause): NOT FIRED — R1 stays B-grade BENCHABLE-shaped; the batch lands with the measured record in the rule's notes.
- G4: not asserted this cell (the models are allocation-free by construction — no heap in any arm; the corpus validator's alloc axis does not apply to bench_spec None rules).
