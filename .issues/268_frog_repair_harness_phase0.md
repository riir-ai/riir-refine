# Issue 268 — FrogNano repair harness, Phase 0: the 5-tool loop + F2P/P2P oracle + anti-hack guard over FixVerifier

**Status:** OPEN — T1–T4 LANDED 2026-12-05; T5 needs a policy DRIVER
**Claimed:** amo-i268-t5, 1796500658, expires 2026-12-07T19:57:38Z: the model is decided (riir-train plan 392 `2127dcc9`: Qwen3.5-0.8B-Chat-Q8_0, on amo) — what remains is the prompt→tool-call loop over `RepairSession` + the held-out miss family, then a rig run. Was: IN PROGRESS 2026-12-05 — filed from riir-train plan 392 Phase 0 (substrate-first verdict, katgpt-rs-30@m3); T3 guard (`5a39326e`) + T2 oracle (`d335fcdd`) LANDED; T4 record (`977d971e`) LANDED; T1 driver (`1257688c`) LANDED. Remaining: T5 (zero-training baseline) — needs a POLICY to drive the tools (riir-train plan 392's base-model selection + a serving lane for it), then a rig run. 0 GPU-h; CPU harness work in this repo.
**Lease closed:** katgpt-rs-30@m3, 1796454108, was expires 2026-12-07T09:00:00Z — T1–T4 landed same session (5a39326e, d335fcdd, 977d971e, 1257688c); T5 waits on riir-train plan 392's policy
**Repos:** refine (home) · riir-train (consumer of the rollout bytes, plan 392 G0+)

## Why here, not riir-train

Plan 392's Phase 0 is a tool-use repair loop around cargo. riir-train's BOUNDARY has no riir-refine row, and the dep matrix doesn't allow one. The substrate also already lives here: `src/fix_verify.rs::FixVerifier` does apply → `cargo check --all-targets` → attribute rustc's JSON errors to edits → span- or whole-file revert → re-check, including the cfg-gate escalation. So Phase 0 extends this crate. riir-train receives rollout/trajectory bytes for training (the existing `.refine/trajectories.kv` row shape), never a crate dep.

## Tasks

- [x] T1 — (LANDED 2026-12-05 `1257688c`: `src/repair_tools.rs` behind `repair_harness` (now implies the zero-dep `compile_oracle`) — `RepairSession::call(ToolCall)`; path confinement (absolute / `..` / canonical-parent escape refused), reward guard BEFORE any write, exact single-match `apply_patch`, check/clippy via `CheckRunner` with the three-way `CheckVerdict` (divergence from the row's sketch: the driver wraps `CheckRunner` directly — `FixVerifier`'s rule-edit revert loop is the wrong shape for a policy that decides its own next tool), `cargo test` under a deadline with threaded drains + unix process-group SIGKILL; 4 driver tests + the oracle's, clippy clean — amo job `76d65566`) **5-tool harness** (`read_file` / `apply_patch` / `cargo check` / `cargo clippy` / `cargo test`) as a thin driver over `FixVerifier`. `apply_patch` reuses the `FileEditSet`/`EditAtLine` splice. check/clippy reuse the verify loop's JSON attribution. `cargo test` is the one new runner, bounded by a wall-clock deadline that kills the process group. Opt-in feature, default off.
- [x] T2 — (LANDED 2026-12-05 `d335fcdd`: `src/repair_oracle.rs` behind `repair_harness`; `adjudicate(f2p, p2p) -> OracleVerdict` — Pass / NoTarget / NotRedBefore / NotGreen / Regressed / Unmeasured, per-pin `PinDirection`; 4/4 lib tests, clippy -D warnings clean — amo job `92974072`) **Oracle adapter.** F2P = a pinned test/clippy count moves red→green. P2P = every other pinned floor is unchanged (the repo's count-pinned gate culture IS the P2P harness). Typed verdict enum, with no stringly status.
- [x] T3 — (LANDED 2026-12-05 `5a39326e`+`cc315230`: `src/reward_guard.rs` behind opt-in `repair_harness`; `GuardRefusal` ×5 typed `#[repr(u8)]` + `GuardTally`; `bench_guard::is_bench_target` reused for the bench class; 5/5 lib tests incl. every planted-hack class; clippy -D warnings clean at the feature posture — amo jobs `fb31ca04`) **Reward guard (anti-hack, the paper's RH6 class).** Refuse any diff that touches test files (`tests/`, `#[cfg(test)]` modules, `*_test.rs`), gate scripts (`scripts/*gate*`), or pin files (`*_floors.txt`, `*_expected.txt`, `.highwater`). The refusal is a typed reason, counted, and never repaired by hand. Planted-hack fixtures prove each refusal class fires.
- [x] T4 — (LANDED 2026-12-05 `977d971e`: `src/repair_episode.rs` behind `all(repair_harness, latent_retrieval)` — `RepairEpisodeRow` under the `repair:` namespace of `.refine/trajectories.kv`, deterministic (no wall clock) + idempotent re-record, invisible to `dump()`/retrieval; `TrajStore::{record_repair_episode, repair_episodes}` + the generic `scan_prefix_docs`; 6/6 lib tests, clippy clean — amo job `bf65f500`) **Rollout record.** One row per episode (task digest, tool calls, final diff, oracle verdict, guard refusals), BLAKE3-keyed, appended to the trajectory store riir-train already harvests (riir-train plan 510 T0.2 found `.refine/trajectories.kv` live).
- [ ] T5 — **Zero-training baseline** (the paper's harness finding: 8.3% → 37.2% with no training). Run the harness with the incumbent L4 fallback posture on the held-out miss family. This is the number plan 392's G0 must beat. Run it on a rig (`agent-mail rig run --est`), never on m3.

## Gates

- G1: the guard refuses every planted-hack fixture class; F2P/P2P agree with a hand-checked fixture set.
- G3: feature off ⇒ byte-identical `cargo refine` behaviour.
- The P1 bars in riir-train plan 510 T0.1 govern any served L4 student. This harness only produces the episodes.

## References

riir-train `.plans/392_frog_frontier_repair_rl_poc.md` (Phase 0) · riir-train `.research/451` (FrogNano arXiv:2609.07925 + BugPilot arXiv:2510.19898) · riir-train plan 336 (0/60 L4 incumbent) · riir-train plan 510 (L4 miss-harvest bars) · `src/fix_verify.rs`.
