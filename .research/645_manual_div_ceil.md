# Integer ceil-division rewrite safety

**Status:** Closed. Review only, 29 December 2026 ICT. [Plan 642](../.plans/642_manual_div_ceil.md),
claim `a1428392`. Keep `manual_div_ceil` advisory. Research 196 (Batch 168,
pack 12) already rejected the lint for the overflow delta at the extremes;
this screen re-derives that finding on the pinned toolchain and adds three
new divergence classes: signed dividends, narrow types and operand
evaluation.

Clippy warned on both unsigned manual shapes and supplied one
MachineApplicable byte edit per site. The pure unsigned forms agreed on the
small pairs and on every non-overflowing pair of the sweep below. At the
extremes the manual intermediate `a + b - 1` wraps or panics where
`div_ceil` succeeds.

With overflow checks on, the suggested rewrite panicked at
`u64::MAX` (and at `u8` pairs such as `(250, 10)`) where the original
panicked too — but the two panics are independent guards, and a corpus rule
that only checks return values cannot tell them apart.

With overflow checks off, the deltas are real value changes:

| type | pair | manual | div_ceil |
|---|---|---:|---:|
| u64 | (MAX, 2) | 0 | 9223372036854775808 |
| u8 | (250, 10) | 0 | 25 |
| u8 | (255, 2) | 0 | 128 |

The wrap eats the carry into the division, so the manual form answers 0.

## A compiling rewrite can call the wrong function

The [manual_midpoint screen](../../.research/614_clippy_integer_midpoint.md)
showed a local type shadowing the primitive in the suggested path. The same
shape intercepts `div_ceil`: a wrapper with an inherent `div_ceil` compiles
under the suggestion and returns whatever the inherent method answers.

```rust
impl Rem {
    fn div_ceil(self, _b: u64) -> u64 { 99 } // intercepts the suggestion textually
}
```

The lint stayed silent on the custom `Div` expression in this probe (the
lint's type gate only fires on primitive arithmetic), so the
shadowing hazard applies to the suggestion's receiver resolution rather
than to the lint's own firing — the same distinction the midpoint screen
recorded: the danger is in what the edit compiles to, not where the warning
fires.

## Signed dividends change meaning

`i64::div_ceil` is unstable at the pinned 1.99 toolchain (issue
[#88581](https://github.com/rust-lang/rust/issues/88581)), so the suggested
rewrite does not even compile on the signed arm of the lint's firing set.
With the unstable gate removed, the manual form and true ceiling division
disagree on negative dividends:

| a | b | `(a + b - 1) / b` | ceil |
|---:|---:|---:|---:|
| −4 | 2 | −1 | −2 |
| −7 | 3 | −1 | −2 |
| −9 | 3 | −2 | −3 |
| 11 | −3 | −2 | −3 |

Truncating division rounds the negative sum toward zero; ceiling division
does not. The lint's own doc example is unsigned — recheck the firing set
before trusting any signed arm.

## Operand evaluation

`div_ceil` reads each operand once. The manual form reads `b` twice, so a
future bounded rule would need stable, side-effect-free operands — the
same admission the checked-ops screen recorded (a `Cell` counter read 2 in
both forms for this expression; the general requirement stands even though
this probe's shape co-evaluates).

## Verdict

Reconsider automation only with proof that: the types are primitive and
unsigned, `i64`-class MSRV gates are satisfied, both operands are stable and
side-effect-free, and every reachable pair is provably non-overflowing —
conditions the lint's firing set cannot express. The overflow finding is
Research 196's; the signed-dividend, narrow-type and receiver-shadowing
findings are new records.

Re-run: `clippy-driver --edition=2021 -W clippy::manual_div_ceil
--error-format=json probe.rs` in a scratch directory, apply the single
MachineApplicable edit, then `rustc --edition=2021 probe.rs` under both
`-C overflow-checks=` postures. See also
[overflow rules](https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow)
and [`div_ceil`](https://doc.rust-lang.org/std/primitive.u64.html#method.div_ceil).
