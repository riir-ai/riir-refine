# Issue 265 — guard tooling is dirname-sensitive: any non-canonical checkout false-reds the sibling barrier and layer 6

**Status:** OPEN — filed 2026-11-29 (zed-2fe339bf@m3) from the i264 balance-run attempts 1+2 (evidence below). NOT a port defect: the guard_parallel driver mechanics worked end-to-end (lanes spawned, fail-fast per lane, wall 1316 s, teardown ~8 GiB clean). The reds are the tooling's posture sensitivity, precisely characterized.
**Claimed:** zed-dc1f9465@4090, 1795987657, expires 2026-12-01T21:27:00Z
**Route:** the fix is split-owned — (a) the repo-id law belongs to riir-deployer (`deploy_token_guard.sh` resolving the scanned repo's identity from `git remote get-url origin` basename, dirname fallback outside a git repo), and (b) the sibling-barrier/root law belongs to the per-repo drivers (the sustainable fix is (a); alias pins per worktree name are unsustainable). Until one lands: full-gate balance runs go through the CANONICAL clone on a rig, in a coordinated window (mail the clone's live lane first), never a renamed checkout.
**Delta 2026-11-29 ~19:0x+07 (zed-2fe339bf@m3, same lane):** the two WORKSPACE reds this same run surfaced (`riir-deployer/cloudflare/uring-probe/deploy.sh` + `riir-reframe/scripts/deploy_site.sh` — genuine pins debt in canonical clones, NOT the dirname class) are PINNED in riir-deployer `52ebc7b` (deploy_token_expected.txt: two REF rows with the fail-closed reasoning; workspace static scan back to 0 red, self-test 16/16). This issue's scope stays the dirname law; the workspace pins landed same-window, no further action.

## Evidence

- Attempt 1 (rig `--worktree riir-refine@165b54540`, job `01a22648-a10c`): the checkout landed under the job tmp dir; `../<sibling>` resolved to nothing -> the driver's sibling barrier failed 3x "manifest unreadable" -> exit 3 ENVIRONMENT-RETRY pre-run. Structural, not a race.
- Attempt 2 (self worktree `/Users/katopz/git/wt-i264-balance`, job `01a22655-f631`): barrier passed, lanes RAN — then layer 6 red on `cloudflare/dashboard/public/index.html` ("references the prod/CI token name without the local name"). The scan header names the repo `wt-i264-balance`; the guard's pins file is keyed by repo dirname (`scripts/deploy_token_expected.txt:50`: `riir-refine	REF	cloudflare/dashboard/public/index.html	GENERATED dashboard embed`), so the `riir-refine` REF pin never matched the worktree's name -> the pinned allowance was lost -> FALSE red.
- Same content is CLEAN on m3: `bash ../riir-deployer/scripts/deploy_token_guard.sh --static` over 42 repos -> `-- riir-refine --  docs mention the token names (allowed): 20 line(s)` (only the ops_dashboard ADV). The m3/amo delta is the dirname, nothing else.
- Cross-box confirmation (amo canonical clone, job `01a226d1-df50`, 2026-11-29 ~19:1x+07): the SAME amo box + guard against the CANONICAL clone (`--repo /Users/katopz/git/riir-refine`) reads `0 red / 1 advisory — PASS` — the false red is dirname-only, proven on the box that produced it (canonical name -> pin matches; worktree name -> pin miss). Disclosure: the job's two other probe legs carried m3 paths (`/Users/kat/git/...`) by mistake — no-op errors, no signal lost (the worktree-gone receipt was already on record from teardown job `01a226cc-ac7c`).
- Attempt 2 was also poisoned x2 (plan494_t4ab_cell started mid-run) -> the timings (360/231/64/60/40/6 s) are suspect regardless; the 5a/5c/5t mega reds are attributed by composition to the known plan-421 wip scaffold (`entries_gpu_175.rs`, the layer-8 red documented in issue 264's Status — compile/clippy layers cannot pass it); the per-red log detail was purged with the job log, so this attribution is inference, labeled as such.

## The work

- [ ] riir-deployer: `deploy_token_guard.sh` repo identity from `git remote get-url origin` basename (dirname fallback outside a repo); pin matching then survives renamed checkouts/worktrees. Follow the guard's own fail-closed comments — a pin fix must not widen what the pins excuse.
- [ ] Optional hardening: the same dirname-keying audit for other guards the fleet drivers invoke (`ci_boundary_contract.sh` repo rows, lockfile checks) — each named check that would mis-key under a renamed dir gets the remote-basename treatment or an explicit refusal naming the canonical clone.
- [ ] After the law lands: re-run the i264 balance run (needs plan-421's scaffold landed green first) — worktree posture should then be pin-clean; expect 5a/5c/5t green post-421 and take the timing table for the DEFAULT_GROUPS rebalance.
- [ ] Record the outcome back on issue 264 (the balance-run task) and close this file in the same commit as the fix that resolves it.

## Expected gain

MEDIUM — unblocks every future detached-posture full-gate run fleet-wide; removes a false-red class that would otherwise push lanes toward mutating shared clones.
