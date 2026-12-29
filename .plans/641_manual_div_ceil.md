# Plan 641 — Clippy manual_div_ceil

**Status:** Open 29 December 2026 ICT. Screen the lint's rewrite safety under the standing
clippy-screening program (the `manual_*` walk down the coverage report's evidence-ranked
uncovered head — `manual_div_ceil` carries 13 default-eco rows, complexity group, fires by
default, UNCOVERED, no prior screen).
**Claimed:** glm-flash@amo, 1798548058, expires 2026-12-31T12:40:58Z

- [ ] Check the emitted suggestion and its applicability class at the pinned clippy 0.1.99.
- [ ] Probe rewrite equivalence: unsigned overflow delta (overflow-checks on/off), signed
      negative dividends (ceil vs the `(a + b - 1) / b` identity's truncation), operand
      evaluation counts (the manual form reads `a`/`b` twice — side effects and cost),
      receiver shadowing (a custom `div_ceil` inherent method changing dispatch).
- [ ] Dedup grep the corpus for the ceil-division pattern under operator vocabulary
      (div_ceil / ceil-division / `(x + y - 1)`) before any rule decision.
- [ ] Record the decision in the research note (645), the verification guide (only if a NEW
      finding class appears), and the mining queue snapshot screening row.
- [ ] Commit + push; fold the lease on close.
