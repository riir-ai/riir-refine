# 311 — the blueprint dual-arm census is structurally stalled: zero armed-arm rows in 260 recorded campaigns — the instrument arm was never turned on anywhere

**Status:** OPEN — filed 2026-12-27 (zed-5d15e7eb@m3, the riir-refine idle housekeeping queue-sweep lane) from the issue 232 gate-state re-read.
**Claimed:** zed-70ea92ba@m3, 1798382980, expires 2026-12-29T14:49:40Z

## The census (2026-12-27 14:3xZ, all-repo blueprint_history.jsonl sweep, 31 stores incl. `~/.refine` + 30 sibling checkouts)

- **260 total campaigns across 20 repos; armed-arm campaigns = 0; incumbent-arm = 260.** Every recorded campaign since the history surface existed (epoch range 1794165914 → 1798382062) reads `arm: incumbent` — the metaplan D arm (the armed plan vs the incumbent's A/B) has never produced a single row on any box.
- Outcome-bearing campaigns: 53, carrying 106 rule-strata rows over 33 distinct rules (fresh-window census ts > 1796806214: 53 campaigns / 20 repos / 106 outcomes / 33 rules — vs the 12-24 read's 43 / 14 / 411 / 38 on the per-rule outcomes metric; the strata-written+reverted metric here reads different denominators, disclosed).
- All-time rules with ≥1 written/reverted stratum: 54; at ≥10: 7 (doc_markdown 34, shrink-to-fit-after-build 27, vec-with-capacity 25, manual_is_multiple_of 21, doc_lazy_continuation 11, chunks_exact_to_as_chunks 11, collapsible_if 11).
- Issue 232's floor (≥10 armed AND ≥10 unarmed rules × ≥20 fresh outcomes each) is unreachable **not because the accrual is too slow but because one arm is structurally zero**: no lane anywhere has ever run a `--fix` with an armed plan arm. The 12-24/12-21/12-17 re-reads all recorded "the ARMED arm carries zero campaigns since the prereg (all rows read `arm: incumbent`)" and stamped UNDECIDABLE — the cell cannot converge by waiting.

## The finding

The 232 gate is a two-arm census whose second arm has no producer. The fix is NOT more census passes (three passes measured the same zero); it is either:

1. **Turn the arm on**: identify the metaplan's armed-arm producer (`--fix` against an armed plan row — the blueprint lane's D arm) and run ONE deliberate armed campaign on a real repo to seed the other side of the floor; or
2. **Retire the cell honestly**: record that the A/B design's second arm was never armed in practice, close 232 with that verdict (the census stays available as an incumbent-only accrual surface), and re-open only if a lane starts producing armed rows.

Deliberately NOT re-tuning the floor counts: the floor is the pre-registration; the deficit is in the producer, not the bar.

## Route

The metaplan/blueprint lane's own docs name the arm design — the armed-arm producer seam lives in the `--fix` campaign row (`arm:` field, v1 schema above). Any lane that can run a deliberate armed campaign claims this issue and executes option 1; option 2 is the fallback if the producer seam is unrunnable.
