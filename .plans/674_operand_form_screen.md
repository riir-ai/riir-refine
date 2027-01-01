# Plan 674 — Screen Clippy cmp_owned and op_ref
**Status:** CLOSED 2027-01-01. [Research 668](../.research/668_operand_form_screen.md) keeps both candidates review-only.
**Lease closed:** katgpt-rs-e2@amo, 1798813912, expires 2027-01-03T14:31:52Z

- [x] Check corpus coverage, the Bench 094 counts and upstream guidance for `cmp_owned` and `op_ref`.
- [x] Replay the pinned driver's own suggestions on plain controls, observable conversions, operator dispatch that differs by operand form, and move-only operands.
- [x] Record the admission decision for each and update the queue.
