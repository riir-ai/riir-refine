# Plan 678 — Screen Clippy match_single_binding, new_ret_no_self and nonstandard_macro_braces
**Status:** CLOSED 2027-01-01. [Research 672](../.research/672_binding_return_brace_screen.md) keeps all three candidates review-only.
**Lease closed:** katgpt-rs-e2@amo, 1798819896, expires 2027-01-03T16:11:36Z

- [x] Check corpus coverage, the Bench 094 counts and upstream guidance for the three lints.
- [x] Replay the pinned driver's own suggestions: scrutinee lifetime and drop order for `match_single_binding`, delimiter semantics for `nonstandard_macro_braces`, and whether `new_ret_no_self` gives an edit at all.
- [x] Record the admission decision for each and update the queue.
