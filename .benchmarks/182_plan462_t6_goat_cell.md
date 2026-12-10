# 182 — plan 462 T6.1: the behav_verify GOAT cell (pinned real fix_verify run)

**Verdict: LANDED HONEST — G1/G3 PASS, G2.5 FLOOR MISS (finding, per the pin), G6 UNSEEN, G2(b) 0 flips, G5 vacuous 1:1. `behav_verify` STAYS OPT-IN (the pre-written release-set decision; the promotion law holds — no promotion claim).** One code correction landed with the record: the audit line's scored-fraction formula counted resolution failures on BOTH sides (a 0%-resolved run printed "50%") — fixed + test-pinned in the same landing.

**Cell execution:** bmo exclusive, job `01a260a6→01a26176-b9e9→01a26186-b691` (v1–v7; v1 dead-inbox notify cancelled, v2 amo mirror lag, v3 +riir-auth transitive closure, v4 bmo github route partial for the pin → the amo pin mirror `~/git/octocrab-pin.git` branch `pin` == the sha, v5 bare-HEAD unset, v6 exit 0 but artifacts lost to the completion trap, v7 exit 0 with durable collection at `/Users/katopz/git/.plan462-t6-artifacts`). Every gate red in v1–v6 was a delivery defect, never a lane verdict; v7 = the cell of record, byte-consistent with v6 (deterministic: same 57342-byte runA log, same g6_real_rows=0).

**PROVENANCE: bench_preflight MISSING — the script lives in riir-reflex, not riir-refine; the cell records the box state it can attest: bmo exclusive (the exclusive lane guarantees an empty quiet rig by construction — the rig's own exclusive grant), M5 Ultra, AC. The latency bars this cell reads are COUNTS, not wall-clock (G2 counts, G2.5 a share, G6 byte-identity), so the missing preflight does not unseat any verdict; disclosed, never silent.**

## The pinned run (all pins honored — `.plans/462` §"T6.1 pre-run pins")

| pin | value | honored |
|---|---|---|
| target tree | octocrab @ `34346515cc7b` (probe-measured 17 clippy diagnostics) | ✓ (clone verified HEAD == the sha, loud-refused otherwise) |
| G2.5 floor | scored ÷ kept ≥ 0.25 exact | **MISS — 0/1 attempts reached a verdict** (below) |
| G6 replay set | all reverts when ≤ 64 | n/a — the run produced ZERO divergence reverts → **UNSEEN** (the plan's own arm; never a pass) |
| posture | release `fix_verify,behav_verify`, `RIIR_REFINE_BEHAV_VERIFY=1`, `RIIR_REFINE_BEHAV_SUBPROCESS=1` | ✓ (both binaries' `--version` stamped in the artifacts; the leg armed and printed) |
| G2(b) comparator | pre-T1 `739835f57` fix_verify-only, identical fresh tree | ✓ — runB kept the SAME single edit (byte-identical diff); 0 flips (no divergences existed to flip) |

## Run A (the value run) — the census

- scanned 355 files · 2747 spans · 2747 retrieval-cited · **856 skipped allow-by-default at crate level** (octocrab enables neither the lints nor their groups — the lint-level disclosure held: uninlined_format_args ×521, doc_markdown ×105, use_self ×166, semicolon_if_nothing_returned ×30, …) · 9 oracle-anchored (0 corpus-covered, 9 no-corpus-rule).
- proposed 3 edits · compile-gated: **kept 1** (`from_response.rs:23` `needless_return`), **reverted 2** (`http_client.rs:232` `new_without_default` whole-file; `cache.rs:171` `match_ref_pats`) — the compile gate's own catch, unrelated to behavior.
- **behav audit: 1 attempt · 0 verdicts · 1 `no-comparable-fn` · driver wall 0 ms.** The kept edit sits inside `impl<T: DeserializeOwned> FromResponse for T` — a METHOD, unreachable by the driver by contract (T2.2: methods are unscored, never a guess). The leg correctly declined to score it; the wall is 0 ms because the driver never invoked — the single attempt died at fn resolution, before any `check()`.

## The G2.5 adjudication — the floor miss is the finding

The pin: "target ≥ 25% scored; a floor miss is a finding, not a pass: the lane either widens the driver surface (deref adaptation for signature-changing fixes) or re-scopes the feature honestly in the landing note."

**Measured: 0% actually-scored (0 of 1 attempts reached a verdict) vs the pinned 0.25 — FLOOR MISS.** Root cause read: the target's single keepable edit landed inside an impl method, and the driver surface is deliberately free-fn-only. On a method-dense external crate the resolvable population can be EMPTY — the honest scope of the current driver. **Decision recorded (the re-scope arm): `behav_verify` stays opt-in**, the driver surface stays free-fn-only for now; widening (method support via receiver plumbing, or a free-fn-dense target class) is future work gated on a real consumer, never a silent floor pass.

## The false-green the cell caught in the audit line itself

`render_behav_audit` printed `scored-fraction 50%` for a 0%-resolved run: the formula was `scored/(scored+unscored)`, but `behav_unscored` counts attempts that failed resolution — a SUBSET of `behav_scored` — so the same edit rode both sides (1/(1+1) = 50%). The loud-zero class exactly (a gate satisfied by a fraction that cannot exist). **Fixed in the same landing:** the fraction is now `(attempts − unscored)/attempts` via `checked_div`; the behav matrix carries the cell's exact shape as a regression arm (1 attempt + 1 no-comparable-fn → **"scored-fraction 0%"**, never 50%; 4/1 → 75%). Arm 6's pinned 100% shape unaffected.

## Gate table

| gate | verdict | evidence |
|---|---|---|
| G1 fixtures | **PASS** | behav matrix 2/2 (incl. arms 7–10: idempotency both directions, replay byte-identity + corrupted-digest falsifier, UNSEEN arm, readout) + failure matrix 13/13 (incl. G3 feature-off identity) — at the cell's own build |
| G2(a) wiring | **PASS** (as wiring) | the leg ran inside the real fix loop at the pinned posture, disclosed the one keepable edit, declined it honestly |
| G2(b) delta | 0 flips (no divergences) | runA/runB byte-identical kept set (same 563-byte diff); the comparator has no behavioral leg, so every caught divergence would have been a flip — there were none |
| G2.5 floor | **MISS (finding)** | 0/1 verdicts vs ≥ 0.25 pinned; re-scope arm taken (above) |
| G3 no-regression | **PASS** | failure-matrix identity arms; the audit line prints only when the leg is armed (disarmed boots byte-identical) |
| G4 alloc/cost | **disclosed** | driver wall 0 ms (no driver invocation — the attempt died at resolution); the driver-subprocess cost class never engaged on this tree |
| G5 flywheel | vacuous 1:1 | 0 reverts → 0 intake rows (the `--misses` behav lane reads empty); both falsifiers untripped (no dropped row, no duplicate) |
| G6 replay | **UNSEEN** | zero divergence reverts — the plan's own arm; never a pass, never hidden |

**Release-set decision (pre-written, stands): `behav_verify` stays opt-in** — out of `RELEASE_FEATURES`, not in any default set, until the gate passes AND a real-consumer cell runs. The gate did not pass (G2.5 MISS + G6 UNSEEN); no promotion is claimed, none is due.

## Artifacts

bmo `/Users/katopz/git/.plan462-t6-artifacts/` (durable): provenance.txt, build/version logs for both binaries, g1_behav_matrix.log, g1_failure_matrix.log, runA/runB fix logs (the full roll-ups incl. the audit line), runA/runB diffs + diffstats, runA/runB `.refine` state dirs, g6_real_rows.txt, runA_misses.log. Local collection: m3 `/tmp/plan462-artifacts/` (session scratch — the durable copy is the bmo dir).

Session: zed-f702cf59@m3, epoch 1796910821 lineage; cell v7 job `01a26186-b691` on bmo.
