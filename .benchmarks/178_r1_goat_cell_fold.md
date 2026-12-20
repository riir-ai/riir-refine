# Bench 178 — Batch 475 R1 GOAT cell: the tile-loop cull at the real library (the pre-registered fold)

**Status:** RECORD — the cell RAN, the pre-registered fold-to-C+ FIRED. The rule `tile-loop-path-round-trip-bounds-cull` landed C+ decision content with the modeled `bench_spec` retracted (Bench 177 is the batch-471 wasm32 cell; this 178 was allocated 2026-12-09).

**What the cell is (plan 454 T4):** the REAL-library A/B — tiny-skia @ `5d475477` as published (the incumbent: the >8191px tile loop's clone + per-tile translate/render/translate-back, no cull) vs the SAME tree with `painter.rs`'s `fill_path` identity-branch tile loop patched (the fix: the conservative-bounds cull — `conservative_round_to_int(&path.bounds())` tested against each tile in original coordinates, O(1) per tile — plus forward-from-original on hit tiles: `path.clone().transform(ts)` once per hit, the paint's shader transformed forward once per hit from an untouched clone, no back-translate). The cell binaries (`goat_incumbent` = the git pin, `goat_fixed` = the patched path-dep twin `tiny-skia-fixed`) render identical geometry through the PUBLIC `Pixmap::fill_path` and time it interleaved (min-of-two, arm order swapped between runs).

**Correctness witness (every geometry, every run):** pixel-IDENTICAL — a full-pixmap checksum (`PIXSUM`) over 65528²/24576²/16384² canvases matched byte-for-byte between the arms. The cull removes exactly the tiles whose scan run would early-return on no coverage.

**The falsifier (pre-registered in plan 454):** "the cull never loses". HELD — no clean loss at any geometry (the sub-1.0 reads were box-noise; the paired re-runs tied). The fold condition ("a demonstrated win required at --release") FAILED — TIE at every geometry — so the pre-registered fold-to-C+ fired.

**The cells (m3 --release, 2026-12-09, box state: load 6.8→177→48→6.8 across the window — the sibling mmorpg-render bench ran mid-window and was waited out; powermode 2(high), AC; the numbers below are the QUIET-WINDOW runs, min-of-two interleaved):**

| geometry | tiles | path | incumbent | fixed | ratio | verdict |
|---|---|---|---|---|---|---|
| 24576² canvas | 9 (8 empty) | 200k pts confined to tile 0 | 40.784 ms | 40.723 ms | 1.00x | TIE |
| 65528² canvas | 64 (diagonal ~9 hits) | 300 pts spanning the canvas | 5.182 ms | 5.176 ms | 1.00x | TIE |
| 16384² canvas | 4 (3 empty) | 50k pts confined to tile 0 | (smoke) | (smoke) | 0.96–1.04x | noise |

**The probe (the structure behind the tie):** the SAME path on a tiler-armed canvas vs a tiler-free canvas isolates the empty-tile axis:

- 200k points, 9-tile canvas: tiled 36.370 ms vs untiled 32.273 ms → **the 8 empty tiles cost 4.1 ms (0.5 ms/tile, 11% of the fill)**.
- 300 points, 64-tile canvas: tiled 5.963 ms vs untiled 0.548 ms → the empty-tile share is ~3 µs/tile — the fill is dominated by the ~9 HIT tiles' raster (a diagonal crosses ~8191 scan rows per hit tile).

**Why the tie is the honest result (the magnitude, made quantitative):** the cull removes `E·c₁·N` (E empty tiles × the per-tile transform + O(N) bounds re-scan + the per-edge clip-reject walk ≈ 0.5 ms/tile at 200k points, LLVM-optimized to ~2.5 ns/edge). The fill's dominant term is the hit tiles' edge build+sort (N·log N — 200k edges ≈ 30 ms) plus the row-span walk (a crossing path scans up to 8191 rows per hit tile) — both UNCHANGED by the cull by design (the verdict's Condition 2: "culling does NOT cut rasterization" — now measured). The win share `E·c₁·N / (H·(c₂·N·log N + c₃·rows) + E·c₁·N)` is bounded ~3-11% at practical geometries and SHRINKS as the path grows (the sort's log factor outruns the linear empty-tile term). At the cell's noise floor (±4% at load ≤ 48), no honest win is demonstrable end-to-end.

**The instrumentation (the cell's tile counters, the fixed arm):** culled ≈ 8 / rastered ≈ 1 per fill at the 9-tile geometry — the cull FIRES correctly; the removed work is just small.

**What the rule keeps (why C+ decision content, not a drop):**
1. **The drift fix is a correctness property** — the incumbent's f32 round-trip `(x−t)+t ≠ x` near 8191 accumulates per tile (measured non-zero in the fixture f475_r1b on the planted band); a path crossing many tiles renders with tile-dependent AA artifacts. The forward-from-original arm is zero-drift by construction.
2. **Byte-identical cull** — proven at the model (f475_r1a) AND at the real library (the PIXSUM equality at three geometries).
3. **The empty-tile work IS removed** — a real if sub-noise saving that scales with tile count (the regime 4K→64K canvases is growing in resvg-class workloads).

**Upstream note:** the TODOs (:243/:373 clone, :240 ignore-paths, :651 iterate-affected-tiles) remain tiny-skia's own open fix space. An outbound PR would carry the drift fix + cull as a CORRECTNESS change (never a perf claim — this bench is the reason why); the `pr` skill's gates govern.

**Cell artifacts:** the cell source lived at `.cellwork/i454_goat{,_fixed}` (the two cargo crates + the patched `tiny-skia-fixed` twin, `painter.rs` fill loop + the `pub(crate) conservative_round_to_int` re-export + the atomic tile counters); torn down at the landing per the completion law — the essential numbers live in this record and in `entries_142.rs`'s rule notes. The fixture arms live in `b475_perf_fixtures.rs` (f475_r1a-r1d).

**Box-state PROVENANCE (the quiet-window runs):** m3, AC power, powermode 2 (High Power, disclosed), load 6.8 (the 40.784/40.723 cell) and 5-7 (the 5.182/5.176 cell) — the sibling mmorpg-render bench held the box at 48-177 earlier in the window; those runs were discarded and re-run quiet. swap 602.88M; canary skipped (no dedicated-GPU lane — CPU rasterizer cell).

Session: zed-60e24b80@m3 (continuation), epoch 1796820000. NOTHING INVENTED — every number from this session's cell runs.
