# Issue 266 — dirname-keying audit of the remaining fleet guards (the i265 follow-up class)

**Status:** OPEN — trigger-gated standing audit (no named incident today); filed 2026-11-29 (zed-dc1f9465@4090) from i265's close.

i265 proved the class on `deploy_token_guard.sh`: any guard that keys pins/rows by the checkout's **dirname** false-reds (or silently mis-keys) on every renamed checkout and worktree. The same latent shape may exist in the other fleet-invoked guards. This issue is the audit row — nothing is owed until its trigger fires.

- [ ] **Trigger:** (a) a false-red (or pin-miss) appears in any fleet guard from a renamed checkout/worktree posture, or (b) the next guard-tooling maintenance pass touches the named guards below — whichever first.

## The audit (when triggered)

For each named guard, ask one question: does any pin/row/registry lookup key on `basename <checkout-dir>` where the canonical key is the repo's CONTRACT name? If yes → the `repo_id()` treatment (`git remote get-url origin` basename, strip `.git`, dirname fallback outside a repo) or an explicit loud refusal naming the canonical clone — per i265's landed law (riir-deployer `560ae4f`):

- `riir-ai/scripts/ci_boundary_contract.sh` — the per-repo contract rows (repo identity resolution; note `sweep_population.open_repo` / `repo_alias.real` already own the alias seam — audit only the shell-side rows).
- Lockfile/allowlist checks keyed by repo name (`scripts/repo_registration_gate.py` class pins, `number_collisions_<repo>.txt` per-repo files, `sweep_advisory` known-extra `DOCS_GATE_KNOWN_EXTRA`).
- `guard_parallel.sh` + per-repo `ci_feature_guard.sh` lane drivers (i264/i265's own evidence: the sibling barrier and layer 6 already false-reded from worktree names).
- Any guard discovered mid-audit with the same shape (grep `basename` over the fleet's `scripts/*.sh` guard surfaces, contract repos only).

## Laws

- A pin fix must NOT widen what the pins excuse (i265's own constraint) — identity re-keying only, never row-content loosening.
- Canonical clones must be a fixed point (dirname == origin basename ⇒ zero behavior change) — verify per guard like i265's fixed-point check.
- Every fix ships its reproducer (renamed checkout RED→PASS pair) + the guard's own self-test arms green.
