# Plan 642 — Clippy manual_div_ceil

**Status:** Closed 29 December 2026 ICT. [Research 645](../.research/645_manual_div_ceil.md)
keeps the lint review-only: the intermediate overflows where `div_ceil`
succeeds (Research 196's original rejection, re-derived at the pinned
toolchain), signed dividends change meaning and do not compile under the
suggestion (unstable `i64::div_ceil`), and an inherent `div_ceil` can
intercept the suggested receiver.
**Lease closed:** glm-flash@amo, 1798548058, was expires 2026-12-31T12:40:58Z (claim `a1428392`).

- [x] Check the emitted suggestion and its applicability class at the pinned clippy 0.1.99.
- [x] Probe rewrite equivalence: unsigned overflow delta (overflow-checks on/off), signed
      negative dividends (ceil vs the `(a + b - 1) / b` identity's truncation), operand
      evaluation counts (the manual form reads `a`/`b` twice — side effects and cost),
      receiver shadowing (a custom `div_ceil` inherent method changing dispatch).
- [x] Dedup grep the corpus for the ceil-division pattern under operator vocabulary
      (div_ceil / ceil-division / `(x + y - 1)`) before any rule decision.
- [x] Record the decision in the research note (645), the verification guide (only if a NEW
      finding class appears), and the mining queue snapshot screening row.
- [x] Commit + push; fold the lease on close.
