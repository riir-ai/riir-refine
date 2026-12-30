# Plan 663 — Recheck formatting borrows on Clippy 0.1.99
**Status:** CLOSED 2026-12-30 — Clippy 0.1.99 fires. Keep review-only because one suggested edit fails compilation.
**Lease closed:** zed-1b61e3a3@m3, 1798620084, expires 2027-01-01T08:41:24Z

- [x] Reconcile the two current manifests with the local coverage tool.
- [x] Probe positive and negative formatting cases with the pinned driver and record applicability.
- [x] Record the mining disposition and close the lease.

## Evidence

Claim `ee326b8c`. The installed CLI used 049_t01 and 094_t04. The checkout
binary used 049_t01 and 094_t05. I joined the tracked 662_t01 span lint names
directly to 094_t05's default_fired_histogram. Of 126 local and 202 ecosystem
names, 18 overlap (nine when restricted to the local top 30).
`useless_borrows_in_formatting` has 33 ecosystem warnings and zero local spans.

Run `python3 scripts/plan663_format_borrow_probe.py` from the repo root.
With Clippy 0.1.99 (b940084d7e), all ten originals compiled. Three controls
were silent. Seven edits were MachineApplicable and six compiled. In
`println!("{0} {0:p}", &n)` with `n: i32`, the actual replacement `n`
fails E0277 because the second use needs Pointer. The standalone pointer
case stayed silent. This supersedes the Batch 171 inert classification on
this driver. No semantic equivalence claim for the six compiling edits.

#OwnerGate

Claude CLI verdict DO (2026-12-30, isolated example). Retain review-only
and document the counterexample. I rejected the verdict's extrapolation
to all 33 warnings because the replay used synthetic fixtures.
