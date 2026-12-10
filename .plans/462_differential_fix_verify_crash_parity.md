# Plan 462: Differential Fix Verify — Crash-Class Parity + Pinned Probe Battery (Rosetta fusion)

**Status:** open — all tasks pending (`- [-]` = deferred with reason)
**Verdict gate:** delegated negotiation session `05574def-38a2-49ab-98ce-a65f595df7bc` — round 1 REVISE folded BEFORE any corpus edit (P104 re-scoped, G2 two-bar split, scored-fraction floor added, overflow-check arming added).
**Research:** `.research/496_Rosetta_Differential_Execution_Verifier.md` (arXiv:2612.12500, HACKE-RC/rosetta @ `97eb35a57db41699d18c1ffc3a342d9f9d94a79e`, Apache-2.0)
**Feature:** `behav_verify` (opt-in; implies `fix_verify`; env `RIIR_REFINE_BEHAV_VERIFY` PROMOTE-ONLY per the env-switch law — arms on exact `1`/`true`/`on`)
**Shipped substrate consumed:** `src/behavioural_equivalence.rs` (the refuter + Dom corpus + LCG battery), `src/steer_retry.rs` (`SteerVerifier` trait + bounded guidance), `src/oracle_quiet.rs` (the Reason taxonomy), `src/fix_verify.rs` (the keep/revert loop + RefusalTally), `src/adoption_gate.rs` (OutcomeRow)

## Pre-registered bars + falsifiers (read before any corpus edit)

- **G1 (fixture):** N faithful twin pairs stay `Equivalent`; M seeded defects (off-by-one return, swapped branch, payload-divergent panic pair, exit-code divergence, hard-abort pair) each read `Divergent` on the RIGHT axis; two runs byte-identical verdicts + battery digests; every `Unsupported` counts as unscored, never a pass. The payload-divergent pair MUST read `Equivalent` before T1 and `Divergent` after — that A/B is the blindness proof. The driver compiles with `-C overflow-checks=on -C debug-assertions=on` (T1.1) so the arithmetic class can actually panic — today's `-O` driver wraps it silently, which is itself part of the blindness proof.
- **G2 (value), TWO pre-registered bars — the t51/Bench-039 fixture corpus alone proves wiring, not the new work, so it is NOT the G2 target:**
  - **(a) Wiring bar:** on a pinned real `fix_verify` run, the kept edits the T2 leg SCORES and any kept edit REVERTED on `Divergent`. Today zero kept edits are behavior-scored (the refuter runs only in the hosted lane), so every scored-and-caught divergence is new coverage the incumbent cannot see.
  - **(b) Delta bar:** on the same run, the count of kept-edit pairs the CURRENT refuter would read `Equivalent`/`Unsupported` that the crash-class/abort arms flip to `Divergent` — the corpus-level twin of the G1 payload A/B, isolating what the four deltas add over the shipped refuter.
- **G2.5 (scored-fraction floor):** pre-registered FLOOR on the share of kept edits scored vs `Unsupported`, measured on the same pinned real run (target ≥ 25% scored; the exact number is pinned at T2.4's audit line BEFORE the value run). A floor miss is a finding, not a pass: the lane either widens the driver surface (deref adaptation for signature-changing fixes) or re-scopes the feature honestly in the landing note.
- **G3 (no regression):** feature-off byte-identical boots; `VerifyReport` refusal tally untouched when the feature is off.
- **G4 (alloc):** the verify lane's hot path stays within the standing alloc discipline (the driver build/run is a cold subprocess — disclosed, not counted).
- **Promotion law:** `behav_verify` stays opt-in until G1–G4 pass AND a real-consumer cell runs; any T-task failing its gate at landing is demoted in the landing commit (ungoat).

## Phase T1 — driver upgrades (`behavioural_equivalence.rs`)

- [ ] T1.1 Panic-payload classes: downcast the `catch_unwind` payload (`&str`/`String`/type-name) into a crash class instead of the `"<panic>"` literal; same payload class on both sides = equivalent-on-that-axis, different classes = `Divergent`. Compile the driver with `-C overflow-checks=on -C debug-assertions=on` (the plain `rustc -O` posture wraps arithmetic silently — with the checks armed, overflow-vs-assertion becomes a real payload class, the closest stable-Rust stand-in for Rosetta's UBSan tier, at zero extra driver cost). Keep the sentinel byte-shape stable for existing fixtures' generated rows (the Bench-114 convention: generated rows stay byte-identical unless a fixture is re-pinned).
- [ ] T1.2 Exit/abort-class arm: the driver emits a `CASE <i>` marker per case; a hard abort truncates the stream, `compile_and_run` reads the truncation as `CrashAt(i)`, and case i is re-run per-side in two tiny subprocesses to attribute the crash class (`Return`/`Panic(class)`/`Abort`/`Exit(code)`). Whole-arm env-gated `RIIR_REFINE_BEHAV_SUBPROCESS=1` (promote-only) so the cheap in-process arm is measurable alone first.
- [ ] T1.3 Battery digest: BLAKE3 over the canonical case table, surfaced on the verdict (`battery_digest`); falsifier: one case added or removed flips the digest and a pin fires (the battery is load-bearing, not decorative).
- [ ] T1.4 Fixture battery: faithful twins N + seeded defects M (the G1 list); two-run byte-identity; `Unsupported`-never-pass assertion retained.
- [ ] T1.5 `cargo refine` fix lane on the touched files; fmt gate row; module docs updated with the crash-class contract.

## Phase T2 — `fix_verify` wiring (feature `behav_verify`)

- [ ] T2.1 Feature row + env latch (`behav_verify` implies `fix_verify`; the Cargo `[[bin]]`/release-set posture unchanged — NOT in the release set until the GOAT passes).
- [ ] T2.2 Kept-edit behavioral leg: for each kept edit whose file resolves a comparable fn (`target_fn`), run `check(pre_edit_module, post_edit_module, …)` AFTER the compile gate; `Divergent` reverts the edit and the `RevertRecord` carries the counterexample (input + original + candidate outputs, byte-bounded) — this revert is the ONE implementation of "`Divergent` is never Kept" (T4.2 reads it, never re-implements it). Signature-changing fixes (the `ptr_arg` `&Vec<u8>` → `&[u8]` class): the driver's `Borrow` adaptation covers same-value reborrow; arity/domain changes bucket as `Unsupported` WITH the reason counted in the scored-fraction audit (never silently, never a pass). `Unsupported` disclosed as unscored.
- [ ] T2.3 OutcomeRow + traj evidence: the behavioral verdict stamps beside `oracle_quiet` (report-only metadata; the outcome digest never moves).
- [ ] T2.4 The P104 audit gains a SIBLING behavior line (P104 itself is the compile-side UNVERIFIED-KEPT audit — never conflated): kept+scored+equivalent / kept+scored+divergent-reverted / kept+unscored / **scored-fraction** (scored ÷ kept, the G2.5 floor's audit line, its number pinned BEFORE the value run); a kept edit never certifies behavior unless `Equivalent`.
- [ ] T2.5 Cost disclosure + budget: driver wall per scored fn in the run roll-up; `RIIR_REFINE_BEHAV_MAX_PER_RUN` (default 64 scored fns; exceeded = loud disclosed skip, never silent).
- [ ] T2.6 Failure-matrix rows in `tests/fix_verify_failure_matrix.rs` posture (divergent-revert, unscored-skip, budget-skip, feature-off identity).

## Phase T3 — steer channel (Rosetta CEGAR → the existing loop)

- [ ] T3.1 `SteerFailureCategory::Behavioral` with bounded fields (counterexample input + original output + candidate output, capped per `steer_retry::SteerGuidance::FIELD_MAX_BYTES` — the steer-side constant, not hosted_expert's separate cap); the digest never moves.
- [ ] T3.2 `DifferentialVerifier`: a `SteerVerifier` impl whose reject arm converts `Verdict::Divergent` into the new category; the steered prompt carries the counterexample verbatim (the silence class `oracle_quiet` exists for); `STEER_RETRY_ROUNDS` respected.
- [ ] T3.3 Gates: convergence within cap on a seeded-correct candidate; typed termination (`Refused`/`NotEditable`) on an unfixable stub — never spin; G2 bars pinned BEFORE the value run.

## Phase T4 — `oracle_quiet` + ordering

- [ ] T4.1 `Reason::OrphanIdentifier`: identifiers introduced by the fix that resolve against neither pre-patch tokens nor declared deps nor std (the anti-invention gate's shape; the P98 E0433 class); classifier wired into `classify`/`classify_span_free`; false-positive ceiling test (a legitimate same-file rename passes, M/M cheat patches flagged).
- [ ] T4.2 Verdict ordering: READ the T2.2 revert — the adoption gate records a reverted-on-divergence edit as never-Kept, and the behavioral verdict precedes quality/attestation stamps (Gate 3's law). One implementation (the revert), one reader (the gate) — no second copy of the law.
- [ ] T4.3 Pre-compile refusal tier for hosted content (static refuse BEFORE compile; process-invocation-count falsifier: cheat fixtures must never spawn cargo) — `- [-]` DEFERRED unless T2 proves the need; re-open trigger recorded here.
- [ ] T4.4 Sandbox carrier for hosted-content splices — `- [-]` DEFERRED (infra; bwrap/sandbox-exec per-OS carrier work; rides only if a real hosted-content incident demands it).

## Phase T5 — GOAT + docs + landing

- [ ] T5.1 Full GOAT run: G1 fixtures + G2 value cell + G3 feature-off identity + G4 disclosure; the release-set decision recorded (stays opt-in until the gate + a real-consumer cell).
- [ ] T5.2 Score-bench append; AGENTS.md + README feature rows + `.docs/11_domains` note on landing; queue-snapshot line updated to LANDED.
- [ ] T5.3 `py ../katgpt-rs/scripts/numbering_gate.py .` + re-run the dual-allocation gate after any rebase, before push.
