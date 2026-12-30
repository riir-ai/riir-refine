# Plan 667 — Recheck the Copy clone suggestion on the pinned driver
**Status:** CLOSED 2026-12-31 — review only, no corpus change.
**Lease closed:** codex-667@amo, 1798670397, expires 2026-12-31T22:39:57Z

- [x] Reconcile Bench 094 Wave 5 with the earlier Plan 230 refusal.
- [x] Inspect the actual emitted replacement for an explicit Clone on a Copy type.
- [x] Compare observable clone calls and copied values against a canonical control.
- [x] Record eligibility and the queue decision.

Claim `76a0e7b8`. Bench 094 Wave 5 reports six warnings across six crates,
up from Plan 230's four across four. The local 662_t01 span file has no
`non_canonical_clone_impl` match. These counts motivate a synthetic probe.

Run `uv run --no-project --offline python scripts/plan667_clone_probe.py`.
Clippy 0.1.99 (b940084d7e), edition 2024, suggested replacing the function
body with `{ *self }`. That operation needs no derive, so Plan 230's
field-type concern does not explain this driver's suggestion.

| Independent edit | Applicability | Values | Clone calls counted |
|---|---|---|---|
| Original | — | 7, 9 | 1 |
| Counted implementation body | MaybeIncorrect | 7, 9 | 0 |
| Counted call site | MachineApplicable | 7, 9 | 0 |
| Plain call site | MachineApplicable | 7, 9 | 1 |

The counter measures explicit invocations of the custom implementation.
It is not a claim that Rust promises such effects for implicit copying.
Keep the body edit review-only because it removes observable work. Preserve
the existing scalar and reference restrictions on the separate
`clone_on_copy` proposer. Neither custom constructor is in that fix surface.
