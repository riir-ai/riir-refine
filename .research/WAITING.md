# WAITING — mechanisms and parked issues awaiting a trigger

Per-repo row registry; canonical schema + full law: `katgpt-rs/.research/WAITING.md`
(research skill §1.56). States UNWIRED → CONSUMABLE → CONSUMED/RETIRED; `Trigger`
is a field, never a state. A parked-issue row IS the record of its removed issue;
when its trigger fires, file a NEW issue citing the row, then collapse the row.

## Parked issues

### BytePatch fuzzy rule recovery — UNWIRED (2026-12-31)
- **Is:** recover clippy rules the latent matcher misses at a fixed review depth, first with a deterministic control that inserts absent rules, then with a trained byte classifier only if misses remain. BytePatch was never trained. Best independent read (32 archives frozen, 25 built, 346 positive spans, amo b755e2b8): incumbent misses 264 at rank 1 and 234 at rank 5; six rules rescue 45 and 53, but only 3 and 4 beyond five rules, from one and two projects. Support against the incumbent passed; support over five rules failed.
- **Record:** issue 289 (file removed 2026-12-31, `git show 8a2f3965:.issues/289_bytepatch_fuzzy_rule_recovery.md`); `.docs/13_bytepatch/bytepatch_rule_recovery.md`; katgpt-rs Research 710 (`743aadc04`).
- **Trigger:** a cohort of independent projects, frozen before scoring, shows policy-eligible edits with a free slot at ranks 1 AND 5 that the current proposers plus the five-rule control miss, in enough projects to pass `scripts/recovery_support.py`. With no lost hits that means at least 3 improving projects at each depth (2 if the cohort has only 3). Reused cohorts never count.
- **Consumer:** T1 to T4 of this lane: labels, held-out split, GPU training in riir-train, offline scoring with `riir-infer-bytepatch`.
- **Substrate:** PARTIAL. `scripts/recovery_msrv.py`, `scripts/recovery_support.py`, `.docs/13_bytepatch/use_self_recovery.patch` and the riir-train trainer exist. The replay harness was scratch and is not in the tree. No serving hook.
- **Flip:** file a new issue with these bars. First recompute the remaining eligible misses against the current proposers.
  - Quality: strictly fewer misses at ranks 1 and 5 than BOTH the incumbent and the best simple control; one-sided 95% lower bound above zero at both, resampled by project; zero lost hits, displaced rules, unmatched insertions, blind labels or new clean false positives; no family regression; doc_markdown reported apart. A tie goes to the simpler method.
  - Cohort: all-target builds; every project needs positive and clean spans; a failed build stays in the denominator; never swap or add projects after seeing results; labels never enter ranking.
  - Cost: median at most 1.10x the incumbent over 12 balanced quiet release rounds. Five rules measured +4.64% (default) and +7.20% (MSRV 1.58); six +5.29% and +7.56%, worst 8.28%. Those binaries predate reader fix `38604dfb0` and all later proposer changes, so re-time.
  - Do not: widen admission to All mode; recover `use_self` inside trait impls without proof that the path resolves to the implementing type (a shadowing fixture changed its output from 2 to 1); treat proposer silence as proof that a slot may be evicted; edit automatically.
- **Checked:** 2026-12-31. No fresh cohort after 2026-12-20 in git log, issues or docs. Proposers changed since (`9149a9e0`, `ba4aaadd`, `b8590fa1`, `c6ba6980`); the ceiling has not been re-measured against them.
