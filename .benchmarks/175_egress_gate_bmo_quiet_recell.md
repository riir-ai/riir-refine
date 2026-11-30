# Bench 175 — Plan 429: the bmo quiet-window latency re-cell (the Phase-1 open item)

**Status:** DONE — the re-cell ran to exit 0 on bmo (r3, job `01a22cdc…21a03`, cell wall 49 s, guest-exit 0) and its rows are recorded **PROVENANCE ONLY, LOAD-INVALID**: the r3 preflight **REFUSED** the publish posture ("REFUSE — load average 6.28 exceeds MAX_LOAD=6.0 — a sibling session is on the box", quoted verbatim), so per the box-state law no latency number here is a bar — exactly the framing the runner committed to ("Rows are PROVENANCE ONLY (never a bar), as bench 173 framed them", `run_bmo_cell.sh` header) and bench 173 applied to m3's rows. What the re-cell DID establish cleanly: the **verifier-instruction identity** — `jev_connect` 23,204 and `jev_sendmsg` 22,634 processed insns on bmo, **byte-identical to bench 173's in-venue (m3) counts**, the instruction-level reproduction across box and hypervisor; parity 500/500 @ 0 LSB again; the enforcement + hot-swap smoke green again. The quiet posture DID hold once — r1's preflight PASSED (`PROVENANCE: power=AC Power load=1.68 swap=1006.00M canary=skipped powermode=0(auto) ane=ok`) — but r1's cell never ran (the ship-set incident, below). No attempt has both a run cell and a passed preflight; the record ships with that stated, and a future quiet-window re-run (re-open trigger below) upgrades the rows in place.
**Date:** 2026-11-30
**Plan:** [429_llm_asm_ebpf_jev_egress_gate_poc.md](../.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md) — the Phase-1 open item ("the bmo quiet-window latency re-cell", verdict DO)
**Source:** alesha-pro/llm.asm `05-ebpf-jev/` @ pin `677cd6c893ae884842c21d3776f44d4b0663148d` (MIT; TIP UNMOVED at the batch T0)
**Venue:** bmo (Apple silicon, macOS), apple `container` 1.7.1 (pinned), the custom kernel 6.18.56 arm64 (`CONFIG_BPF_LSM=y`, bench 172's tar, BLAKE3 `ff60d8e8…`), boot arg `lsm=lockdown,capability,landlock,yama,apparmor,bpf` — the bench-173 venue, moved to the quiet runner via a 28 MB source-free ship set (12 artifacts, BLAKE3-verified independently on bmo before every attempt)

## 1. Three attempts (the honest story)

| attempt | job | what happened |
|---|---|---|
| r1 | `01a22c2f…aee58c62` | Steps 0–3 GREEN (integrity 12/12, runtime pinned 1.7.1, kernel set, **preflight PASSED at load 1.68 — the quiet posture held**), then the job ABORTED at step-4 staging: the runner copied `run_shipped.sh` from bmo's **shared clone** (`$HOME/git/riir-refine`), which was not at `d8590aeb` — `cp` failed under `set -eu` before the container ran. Design flaw recorded: a committed-script dependency on a shared mutable clone; fixed by deleting the line (the ship set already pins `run_shipped.sh`, `MANIFEST.blake3 08055535…`) — commit `6db59daf`. |
| r2 | `01a22ccb…99094` | EXIT 3 at the step-1 pre-install guard — **correctly**: r1's formula (`1.7.1_3`, Cellar 18:40) was never uninstalled (r1 died before its own teardown), and this lane's bare-ssh re-checks had mis-read `brew` as absent (PATH artifact: the non-login ssh shell lacks `/opt/homebrew/bin`; stderr suppressed, `\|\| echo none` printed a lie). The forwarded end-mail's reading was the correct one. Lesson recorded in the plan: a bare-ssh observation of an absent binary is a PATH artifact until `command -v` proves the PATH. The orphan (formula + app-support dir + 5 runtime daemons, zero user containers, zero other-lane claims — installed 18:40, up 2h48m) torn down deliberately as r1's own leftover, verified gone. |
| r3 | `01a22cdc…21a03` | **Exit 0.** Integrity 12/12 → runtime 1.7.1 pinned → kernel set → settle + provenance (REFUSED at load 6.28 — a sibling session; quoted, load-invalid) → the cell: image fetch (47.5 MB + 66.2 MB init), apt deps, **parity 500 vectors max diff 0 LSB**, 5 modes × 10,000 hook samples, enforcement smoke, hot-swap gen 2 — cell wall 49 s — same-job teardown (formula uninstalled, image removed, tree removed, "container formula: gone"). |

## 2. The verifier-instruction identity (the clean result)

| program | bmo r3 processed insns | m3 venue (bench 173) | the source publishes (README) |
|---|---|---|---|
| `jev_connect` | **23,204** | 23,204 | 21,457 (pre-hardening) / 23,125 |
| `jev_sendmsg` | **22,634** | 22,634 | — |
| `jev_open` | 6,315 | — (not recorded in 173) | — |
| `jev_exec` | 6,215 | — | — |
| `jev_fork` | 91 | — | — |

The two programs bench 173 recorded reproduce **exactly** on the other box — same worktree bytes (the ship set's BLAKE3 pins), same kernel tar, different host hardware and hypervisor. This is the instruction-level identity statement, and it is the re-cell's load-independent result.

## 3. The latency rows (PROVENANCE ONLY — the r3 preflight REFUSED the posture; never a bar)

`jev-latency`, 10,000 connected UDP `connect(127.0.0.1:19998)` calls per mode, CLOCK_MONOTONIC_RAW, hook entry → ring record population (before submission/return); syscall includes clock reads. Unit ns.

| mode | hook p50 | hook p95 | hook p99 | syscall p50 | syscall p99 | denied |
|---|---|---|---|---|---|---|
| noop | 125 | 292 | 417 | 500 | 7,666 | 0 |
| rule_fsm | 125 | 292 | 417 | 500 | 6,791 | 0 |
| oblivious_gbdt | 250 | 417 | 542 | 583 | 6,209 | 0 |
| stateless_mlp | 1,917 | 2,500 | 2,667 | 2,750 | 9,958 | 0 |
| **recurrent_jev** | **2,834** | **5,792** | **7,000** | 5,666 | 19,959 | 0 |
| (unattached syscall) | 167 | 292 | 334 | — | — | — |

Beside the source's KVM-guest claims (recurrent 5.65 µs p50 / 12.25 µs p99 — README, their box): same order of magnitude, ~2× under at p50 on this venue — **different venue, different box, never pooled, and load-invalid here besides** (the recurrent mode's model is the shipped pack, `model_sha256 afa761ac…` = `data/ebpf_jev_model.bin`; the stateless row its own pack `49e2e935…`). The honest re-open trigger: a bmo window with load < 6.0 re-runs `run_bmo_cell.sh` (the runner is idempotent: integrity → pin → kernel → cell → teardown) and replaces this section's rows in place.

## 4. Enforcement + hot-swap smoke (venue-consistent with bench 173)

`enforcement_smoke.json`: the clean session ALLOWED (4 packets through), the tainted child DENIED (`denied_errno 1` = EPERM, **0 packets** — the wire witness from bench 174's lesson counts the deny as an absence), both ring rows captured with the expected feature vectors, `reload_generation: 2` (the `--reload-weights` hot-swap live, gen 1→2, decision continuity per bench 173's T1.5).

## 5. Box-state provenance (both attempts, verbatim)

- **r1 (PASSED — the quiet posture held; the cell did not run):** `PROVENANCE: power=AC Power load=1.68 swap=1006.00M canary=skipped powermode=0(auto) ane=ok` — `✓ preflight PASSED` (`bench_preflight @ 5c57038`; the canary-SKIPPED warn is the posture's own, not this lane's).
- **r3 (REFUSED — the cell ran; no latency claim may be published):** `REFUSE — load average 6.28 exceeds MAX_LOAD=6.0 — a sibling session is on the box` / `PROVENANCE: power=AC Power load=6.28 swap=998.00M canary=skipped powermode=0(auto) ane=ok` / `✗ preflight REFUSED — do not publish a latency number from this box now`. The idle-noise sample shows the decay from the sibling's burst (6.28/29.41/26.00 1/5/15 at sample start).
- `pmset -g powermode` is not a valid argument on this OS build — harmless (`|| true`); bench_preflight reports powermode itself (`0 (Automatic)`).

## 6. Teardown (measured)

bmo, by the job itself (r3 step 5): runtime stopped, image removed, formula uninstalled (`1.7.1_3`, 34 files / 694.6 MB), tree removed, `container formula: gone`; this lane then purged the work dir (`run_bmo_cell.sh --purge`). m3, per plan T1.6's law ("the custom kernel + runtime stay on m3 only until bench 175 ships its copy to bmo, then come down with it"): `/tmp/p429-ship` (28 MB) removed, the custom kernel tar + the `container` runtime came down with the landing — the df delta rides the landing commit. The venue survives as ARTIFACTS ONLY: the ship-set recipe (`scripts/ebpf_acceptance/run_bmo_cell.sh` + `run_shipped.sh`), the committed runner scripts, and bench 170–174's records.

## 7. Artifacts (collected from bmo before the purge)

`cell.txt` (rc=0 wall=49s) · `latency_smoke.json` · `enforcement_smoke.json` · `verifier_report.txt` · `verify_stdout.log` · `guest.log` · `preflight.txt` (r3, REFUSED) · `power.txt` · `idle_noise.txt` — held at `/tmp/p429-175-out/` on m3; r1's trio (`idle_noise/power/preflight` @ load 1.68) was overwritten by r3's run of the same runner into the same `out/` (the r1 preflight line is preserved verbatim above from the r1 log and the end-mail forward — the PASSED posture of record for the pre-cell legs).
