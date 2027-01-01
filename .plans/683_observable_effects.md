# Plan 683 — Default initialization and reader consumption
**Status:** CLOSED 2027-01-02. Both review-only. Benchmark 094 T05 recorded five reports in two crates for each lint.
**Lease closed:** codex-5d65f452b374@amo, claim `8ab0c456`.

- [x] Check field_reassign_with_default for evaluation and drop order.
- [x] Check unbuffered_bytes for read-ahead across a partial iteration.
- [x] Record pinned suggestions, control output and eligibility.

Run `RUSTUP_TOOLCHAIN=1.99.0 uv run --offline --no-project --no-cache python -B scripts/plan683_observable_effects.py`.
Probe `2301bf5b` on Clippy 0.1.99 b940084d7e reported once per fixture
with no suggested replacement. The probe also tests manual alternatives.

- Struct update changed `default make` to `make default`. The old field
  dropped after both calls in each version. The plain pair printed 7 0
  in both. See [operand evaluation order](https://doc.rust-lang.org/reference/expressions.html#evaluation-order-of-operands).
- Taking one byte printed 97 in both cases but the borrowed source ended
  at offset 1 directly and 4 through a temporary four-byte buffer.
  Both complete iterations consumed the same four bytes. The
  [BufReader contract](https://doc.rust-lang.org/std/io/struct.BufReader.html)
  warns that dropping the wrapper discards unread buffered bytes.
