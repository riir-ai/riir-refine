# Bench 177 — Batch 471 R1 wasm32-no-simd128 primary cell + the upstream carry-corner finding

**Batch:** 471 / Plan 449 / Research 483 (slint-ui/slint `internal/renderers/software/` @ `5be8ace9d017fca5527bf98d444715538b254fc6`).
**Date:** 2026-12-08. **Box:** m3 (Apple M3 Max, 16 cores), macOS 27.2.1.
**PROVENANCE:** power=AC Power load=4.19 swap=495.44M canary=skipped powermode=2(high) ane=ok — bench_preflight.sh PASSED; a RELATIVE A/B under one JIT, interleaved rounds absorb the disclosed moderate load.

## The pre-registration (Research 483 §"R1 pre-registered bench", written BEFORE any run)

- PRIMARY = wasm32 WITHOUT simd128 (the no-SIMD tier), SWAR vs the natural per-byte loop, win-or-tie required.
- u32 AND u64 word variants (wasm32 usize = 4 bytes, i64 native — the gate-r2 nit).
- Runtime + version pinned in the record. aarch64 NEON = disclosed control (loss expected, never claimed against).
- Demote clause: primary loses/ties-losing → R1 demotes to decision content, batch folds to C+.

## Posture pins

| axis | value |
|---|---|
| target | wasm32-wasip1 (the wasm32-unknown-unknown codegen tier + WASI clock; std::time::Instant) |
| simd128 | ABSENT — `rustc --target wasm32-wasip1 --print cfg`: bulk-memory, multivalue, mutable-globals, sign-ext, nontrapping-fptoint, reference-types, crt-static — NO simd128 |
| rustc | 1.99.0 (b940084d7 2026-09-28), opt-level 3, codegen-units 1 |
| runtime | wasmtime 45.0.1 (83166ba31 2026-06-05) — the JIT is part of the claim |
| harness | 4096 × 32-byte groups (128 KiB), 500 iters × 5 interleaved rounds, median; both arms identical LCG inputs; black_box at both ends; exhaustive 256×256 + mixed-byte cross-check gates BEFORE timing |

## Results — wasm32-no-simd128 PRIMARY

| arm | ns/group | ratio vs per-byte |
|---|---|---|
| scalar per-byte baseline | 17.14 | 1.000 |
| SWAR source-form, u32 words | 9.57 | 0.558 |
| SWAR corrected form, u32 words | 10.41 | 0.607 |
| SWAR corrected form, **u64 words** | **5.70** | **0.333** |

Verdict-stable ×3 (ratios 0.3337 / 0.3334 / 0.3327, ±0.03%). **WIN — the demote clause did NOT fire; R1 stands BENCHABLE at the primary.** The corrected form costs ~5% over the source form (one extra AND per half-word) and still wins by ~3×. The u64 nit was decisive: 8-byte words nearly halve the time again — Cranelift leaves the per-byte `/255` a division-class op, so the SWAR margin dwarfs the native one.

## Results — aarch64 native (the DISCLOSED CONTROL, expected loss)

| arm | ns/group | ratio |
|---|---|---|
| scalar per-byte (LLVM NEON auto-vectorized) | 1.78 | 1.000 |
| SWAR source-form (usize = 8 bytes) | 3.00 | 1.68 |
| SWAR corrected (usize) | 3.15 | 1.77 |
| SWAR corrected (u64) | 3.15 | 1.77 |

Loss, exactly as pre-registered — gpu_27's Batch-204 NEON negative reproduced (per-byte auto-vectorizes). The regime is the no-SIMD tier ONLY.

## THE UPSTREAM CARRY-CORNER FINDING (the batch's headline)

The source's form `(((t + ((t>>8)&LOW) + ONES) >> 8) + (add&LOW)) & LOW` has a cross-lane carry corner: `(t>>8)` leaves the NEXT lane's garbage low byte in each lane's high half; when a lane's `(div+add)` sum exceeds 16 bits while that garbage byte is 255, the add's carry escapes into the neighbor lane, +1-corrupting a byte that never wrapped.

- **Their own exhaustive test cannot see it** (`scale_add_is_exact`, simd.rs:333–345: all 256×256 factor×byte with UNIFORM inputs `[x; 32]`, add `[3; 32]`). The blind spot is structural: with uniform bytes, the carry-corner `v = x·f` values are unreachable — the exact values needed (64769 = 239×271, 65024 = 2⁹×127) both need a factor > 255.
- **Measured:** 2,000,000 random mixed-byte tuples native → **22,804 divergent tuples** (~1.1% of tuples carry ≥1 corrupted byte ≈ P(garbage=255)·P(div+add wraps) per lane pair); 200,000 tuples under wasm32 → 1,583; 200,000 native on the same corrected binary → 2,320.
- **The fix is one mask:** `((((t + ((t>>8)&LOW) + ONES) >> 8) & LOW) + (add&LOW)) & LOW` — masking the shifted high halves before the add makes every lane carry-free (div+add ≤ 510 stays inside the 16-bit lane). **0 divergences** in the same walks, uniform exhaustive preserved, both word widths. The rule carries the corrected form.
- Transcription-only posture: the finding is recorded, never PR'd (outbound-PR FAIL-CLOSED on the triple license).

## Gates executed with this cell

- Fixture gate: `b471_perf_fixtures.rs` 7/7 standalone `rustc --edition 2021 --test` debug AND -O, zero warnings (f471_r1a uniform exhaustive both forms/widths; r1b mixed-byte corrected-exact + source-form divergence range-pinned; r1c the deterministic corner construction; r1d width equivalence; r3/r4/r5 the suggestion-only mechanism pins).
- Default lib 4097/0; rust_perf_bench lib 4133/0; clippy −D ×2 postures clean; retrieval floors 30/0 HELD no re-pin; pins_manifest --write (rust_perf 562→566, notbenchable 396→400); fmt gate PASS; score-bench appended (109 runs).
- Freeze-table regen NOT owed: the freeze `atoms()` factory reads `build_seed_corpus()` (clippy_lints) — zero clippy_lints delta in this batch.

## Honest notes

- The harness binary is `.raw/b471_bench` (removed at landing; the record + the fixture carry the exact arms).
- wasmtime CLI timing includes module setup outside the timed loops (Instant inside the process); arms share it symmetrically.
- powermode=2 (High Power) at the run — disclosed; relative ratios, not absolute bars.

Session: zed-sweep@m3, epoch 1796760000.
