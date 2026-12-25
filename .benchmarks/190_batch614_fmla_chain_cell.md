# Bench 190 — how many accumulator chains an f32 dot product needs on Apple M5 Ultra

**Status:** RECORD — Plan 587 T5 ran, the pre-registered falsifier FIRED, and R1 is promoted under a corrected law.

**Result:** five fused chains or four split chains reach the plateau. The pre-registered guess was about 16. Going from one fused chain to the plateau is 4.5x.

## Cell

`.plans/p587_t5_cell.rs`, std only, `-C opt-level=3 -C target-cpu=native`, n = 3840 f32 (30 KiB for both arrays, L1-resident). It calibrates itself: the clock from a dependent `eor` chain, FP throughput from a register-only `fmla` loop, load throughput from a load-only loop. Each arm takes 41 interleaved samples. Values are checked against an f64 reference (G1) and the timed region allocates nothing (G4).

## Third pass, median

| U | fused ns | fused vec ops/cycle | split ns | split vec ops/cycle |
|---|---|---|---|---|
| 1 | 707.3 | 0.321 | 527.0 | 0.430 |
| 2 | 382.8 | 0.592 | 299.5 | 0.757 |
| 3 | 255.5 | 0.888 | 206.8 | 1.097 |
| 4 | 194.1 | 1.168 | 157.4 | 1.440 |
| 5 | 157.5 | 1.440 | 159.0 | 1.426 |
| 6 | 158.0 | 1.435 | 157.8 | 1.437 |
| 8 | 155.9 | 1.455 | 156.1 | 1.452 |
| 12 | 157.4 | 1.441 | 157.5 | 1.440 |
| 16 | 155.9 | 1.454 | 156.8 | 1.446 |
| 24 | 156.4 | 1.450 | 160.3 | 1.414 |
| 32 | 264.2 | 0.858 | 264.4 | 0.858 |

Scalar loop: 1868 ns. Load-only loop: 2.86 q-loads per cycle, so at most 1.43 multiply-adds. Register-only `fmla`: 0.324 per cycle on one chain (latency about 3.1 cycles), 3.84 to 3.95 at 16 chains.

## Reading

Vector ops per cycle ≈ min(U / L, loads per cycle / 2, FP pipe rate), so the knee is ceil(L × the smaller of the last two).

| arm | L × rate | predicted | measured |
|---|---|---|---|
| fused | 3.1 × 1.43 = 4.4 | 5 | 5 |
| split | 2.3 × 1.43 = 3.3 | 4 | 4 |

The falsifier said: if the plateau sits at U=8, the 16-chain assumption was wrong. On the registered grid it does sit at 8, and the finer grid puts it at 5. The FP pipes do sustain nearly 4 per cycle. The assumption failed because a dot product's two loads per multiply-add cap it first.

## Limits

- The box was not quiet. The job held the exclusive lane but lent cores to co-tenants (load about 15 on 30 cores), and no `bench_preflight` line was taken. The three passes ran within seconds of each other. Dot medians agree within about 0.3%.
- Clock median and best differ by 3.4%, so per-cycle figures carry that much uncertainty.
- The finer grid was chosen after a contended smoke run at U in {1, 2, 4, 8, 16, 32}, so U=5 is not a blind prediction.
- The split latency comes from its own U=1 arm, not a separate probe.
- Below the knee the law over-predicts by 9 to 15%.
- U=32 is excluded. rustc left that loop rolled, with accumulators on the stack.
- One chip. No L2 or DRAM sizes and no GEMV.

## Validator pair

`batch614_r1_goat_cell`, one vector chain against eight, portable Rust without `target-cpu=native`. ParetoDominant, 3 of 3:

| n | one chain | eight chains | speedup | allocs |
|---|---|---|---|---|
| 256 | 51 ns | 17 ns | 3.00x | 0 → 0 |
| 1024 | 203 ns | 56 ns | 3.62x | 0 → 0 |
| 4096 | 817 ns | 183 ns | 4.46x | 0 → 0 |

This prices the pair. It does not locate the knee. Exclusive lane, job `01a2af2b-8330-7662-8f32-1510cd794310`.

Job `01a2af21-3f78-7492-a7a2-d666c4c51e49` on amo, 2026-12-26 04:35 +07. Session: zed-25@amo.
