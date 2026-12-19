# Issue 297 — Plan 572 coldwave T0 claim residue (staged-unclaimed handoff)

**Status:** OPEN — Plan 572 staged UNCLAIMED per the verdict lane's close-out; this issue is the claimable unit carrying the T0 gate. Claim per the lease law (`**Claimed:**` line + push before implementing), then work PLAN 572's own task list — this issue does not restate it.

## What happened

The coldwave distill verdict landed complete on origin/develop (`94b2df4fc` — Research 578 + Plan 572 + the skill amendment katgpt-rs `19eb6d7de`, `.raw/coldwave` removed), but no lane claimed the batch. Plan 572's Status line reads OPEN — staged plan-first UNCLAIMED, claim rides the authoring lane's allocation commit (48 h lease, push the arbiter).

## The unit

Claim Plan 572 and execute its T0 chain:

- **T0** — re-clone `.raw/coldwave` at the pin `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (`git -C .raw/coldwave rev-parse HEAD` == pin; a moved tip = re-pin + re-verify every quote per row before any corpus edit).
- **T0b** — the verdict's unread residue (`frost_remote/src/net/` rollback body, `frost_physics/src/`, the three WGSL shaders, the R4 kernel_opt body reads, the sec FFI families for R7's adjudication).

Then T1–T4 per the plan. Yield target 3–5 rules + 2–3 faces; GOAT axis EMPTY by construction (suggestion-only, `bench_spec: None` — the Batch-136 annotation class); a candidate failing its gate at landing is DEMOTED in the landing commit (ungoat law).

## Constraints

- License: Coldwave License (Apache-2.0 + no-game-engine-product clause) — transcription-only, ORIGINAL fixtures, decision content only; outbound-PR empty by construction.
- The claim line goes on PLAN 572 (its Status line is the record); this issue tracks the residue only and closes when 572's T0/T0b are executed or the plan's claim lands.
