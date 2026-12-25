# Bench 191 — baking the handler pointer into recorded tokens

**Status:** RECORD — Plan 605 T5. The rule stays, with two regimes.

**Result:** on long random streams the baked pointer beats every alternative by 1.12x to 1.26x. On patterned streams it loses to an inlined `match`, taking up to 2.1x as long on the M5 and 2.5x on the i7, apart from a near tie on the i7 at 1M tokens in runs of 64.

## Cell

`.plans/p605_r5_cell.rs`: the same 32-byte tokens and handler bodies in every arm. Alternatives: inlined `match`, `match` that calls, handler table, and a two-entry hoist (two opcodes only). Medians of 15 interleaved rounds, three passes per machine, outputs asserted equal.

The bar was written into the cell before its first run: faster than EVERY alternative by more than 5%, on the random stream, at two of three sizes. Every pass on both machines met it, always at 100K and 1M tokens.

## Best alternative ÷ baked, range over three passes (above 1 means baked wins)

| opcodes | stream | tokens | Apple M5 Ultra | i7-13700K |
|---|---|---|---|---|
| 2 | random | 1,000 | 0.64–0.75 | 0.31–0.31 |
| 2 | random | 100,000 | 1.21–1.21 | 1.15–1.16 |
| 2 | random | 1,000,000 | 1.20–1.21 | 1.12–1.13 |
| 16 | random | 1,000 | 0.81–1.06 | 0.78–0.93 |
| 16 | random | 100,000 | 1.24–1.25 | 1.24–1.25 |
| 16 | random | 1,000,000 | 1.22–1.24 | 1.21–1.22 |
| 2 | runs of 64 | 1,000 | 0.74–0.75 | 0.73–0.73 |
| 2 | runs of 64 | 100,000 | 0.77–0.87 | 0.81–0.90 |
| 2 | runs of 64 | 1,000,000 | 0.78–0.87 | 0.96–1.00 |
| 16 | runs of 64 | 1,000 | 0.61–0.63 | 0.72–0.73 |
| 16 | runs of 64 | 100,000 | 0.55–0.67 | 0.80–0.89 |
| 16 | runs of 64 | 1,000,000 | 0.54–0.60 | 0.95–0.96 |
| 2 | period 16 | 1,000 | 0.68–0.73 | 0.41–0.41 |
| 2 | period 16 | 100,000 | 0.70–0.78 | 0.51–0.60 |
| 2 | period 16 | 1,000,000 | 0.69–0.70 | 0.85–0.89 |
| 16 | period 16 | 1,000 | 0.48–0.58 | 0.80–0.81 |
| 16 | period 16 | 100,000 | 0.50–0.61 | 0.80–0.83 |
| 16 | period 16 | 1,000,000 | 0.49–0.60 | 0.82–0.92 |

## Reading

- Random and long: the predictor cannot help, and the baked form has one load less before the branch.
- Patterned: the predictor makes the lookup free, and the inlined `match` also avoids the call.
- 1,000 random tokens replayed in a loop are partly memorised by the predictor. The result there is unstable and mostly a loss.
- The two-entry hoist was slower than the plain table on the M5. This is not the fixture of `dispatch-handler-pair-hoist`, whose M3 Max numbers were not re-measured here.

## Limits

- The handlers are one or two instructions, which favours the inlined `match`. Larger handlers were not measured.
- Neither machine was idle: both jobs used the exclusive lane with lent cores.
- rustc 1.99.0 on the M5, 1.93.0 on the i7.

## Validator pair

`batch616_baked_goat_cell` on the M5, exclusive lane, 8 opcodes, random stream, table against baked: ParetoDominant, zero allocations in both arms.

| tokens | table ns | baked ns | speedup |
|---|---|---|---|
| 100,000 | 630,571 | 431,250 | 1.46x |
| 300,000 | 2,087,461 | 1,298,916 | 1.61x |
| 1,000,000 | 6,890,923 | 4,334,375 | 1.59x |

These ratios are higher than the cell's own table ÷ baked at 16 opcodes (1.22x to 1.25x). The baked arms agree (4.3 against 4.6 ns per token at 1M); the validator's table arm is slower (6.9 against 5.7). The cause was not investigated, so quote the cell's lower figure.

Jobs: amo `01a2af49-5375-7121-86b0-87078bf9d28a` (cell) and `01a2af50-aa8c-7501-8061-981a3f913d61` (validator); 4090 `01a2af49-c98b-7f53-8913-2d786fccd675` and `01a2af4d-24a8-7271-afd5-38f4c9620b0b`. Session: zed-25@amo, 2026-12-26.
