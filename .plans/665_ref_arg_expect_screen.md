# Plan 665 — Screen top-level ref arguments and eager expect messages
**Status:** CLOSED 2026-12-30 — both lints remain review-only.
**Lease closed:** codex-665@amo, 1798626972, expires 2027-01-01T09:36:12Z

- [x] Check Wave 5 and local evidence for both lints.
- [x] Compile originals and replay emitted edits with observable controls.
- [x] Record the admission decision for each lint.

Claim `c3a8df9f`. Bench 094 merged Wave 5 histogram lists six
`toplevel_ref_arg` warnings and five `expect_fun_call` warnings, each
across two crates. Neither lint appears in the local 662_t01 span labels.
These counts rank candidates. The examples below are synthetic.

Run `uv run --no-project --offline scripts/plan665_ref_expect_probe.py`.
Clippy 0.1.99 (b940084d7e) warned on a top-level ref String parameter
and stayed silent on the borrowed control. It emitted no replacement.
A reference parameter changes the caller's ownership contract.

For `x.expect(&message())` the MachineApplicable suggestion compiled.
On Some(7) the result stayed 7 but message calls fell from one to zero.
On None both forms called message once and panicked with the expected
text. A fixer would need to establish that skipping evaluation is safe.
No corpus or runtime change.
