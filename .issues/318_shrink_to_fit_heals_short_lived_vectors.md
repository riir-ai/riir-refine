# Issue 318: `cargo refine fix` applies `shrink-to-fit-after-build` to short-lived vectors

**Status:** OPEN — wrong heals, reverted by hand in the target repo; found 2026-12-31
**Claimed:** katgpt-rs-15@amo, 1798733345, expires 2027-01-01T16:09:05Z

`cargo-refine 0.7.1` (build `2c57fe6d16ad`), `cargo refine fix .` on the public repo
`katopz/ajian-motion-rs` at `7045c0c`. The only three edits of the run were
`out.shrink_to_fit();` before a function's tail, and all three were wrong:

| function | the vector | why it does not pay |
|---|---|---|
| `src/check.rs` `markers` | about 65 small rows | local to one check, dropped at its end |
| `src/check.rs` `runs` | 0 to a few pairs | called for every contact mask, consumed by a `for` at the call |
| `src/net.rs` `base64_decode` | the decoded model, `with_capacity(len / 4 * 3 + 3)` | at most 5 spare bytes; converted to `f32` and dropped at once |

Each adds a call, and for the first two usually a reallocation and a copy, to give back
memory that is freed moments later. The compile gate cannot see this: the code
builds and the tests pass.

The corpus already says so: `.docs/11_domains/rust_perf.md` marks the rule NotBenchable,
"memory win, not speed; the realloc may even make build slower". The proposers' module
note for `filter-count-to-any` says "never give a losing rewrite a `--fix` path".
This rule has one since Plan 049 T0.0c.

- [ ] Decide: suggestion only (preferred, as for the other NotBenchable rules), or keep
      the `fix` path behind evidence that the vector is long-lived (stored in a
      struct field or a static, or returned from a `pub` constructor).
- [ ] Never fire when the capacity hint is within a few elements of the final length
      by construction (`with_capacity(expr)` that the loop fills).
- [ ] Fixtures: the three functions above stay unchanged under `cargo refine fix`.
- [ ] The generation-5 eval rows that expect this edit
      (`src/score_bench/generations.rs`) follow the decision.
