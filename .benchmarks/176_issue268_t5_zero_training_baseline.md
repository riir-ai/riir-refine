# Bench 176 — Issue 268 T5: the zero-training repair baseline (plan 392 G0 floor)

**Date:** 2026-12-06 · **Rig:** amo (rig job, never m3) · **Session:** amo-i268-t5 (lease 1796500658)
**Verdict:** **0.0% (0/20) — the raw chat model cannot act under the 5-tool contract.** The
number plan 392's G0 (and Phase 2's training) must beat; the L4-seam floor stays `decline`
(0% by construction), so any served student needs > 0 to matter.

## Posture

- Policy: `Qwen3.5-0.8B-Chat-Q8_0` (plan 392's decided base model), llama-server build
  (`/tmp/i268-llama-build`, Metal, -ngl 99, ~310 t/s gen), loopback :8090.
- Serving: `enable_thinking: false` (the no-think posture, `cc0f6b7e`), temperature 0.0,
  max_tokens 2048, 16 rounds/task, obs cap 8 KiB.
- Tasks: 20 (19 pedantic-group discoveries at current-HEAD worktrees of 7 small fleet
  repos + 1 revert-repair from riir-reflex 347d787^), F2P = `clippy:<lint>` count → 0
  under `-W clippy::pedantic` (posture-matched prep/tool/grader), P2P = `clippy:total`
  no-regression. Counts are site-deduped (lib+libtest duplicates count once).
- Harness: `repair_baseline` (`753693a7`-grade runner; episodes recorded into the repo's
  real `repair:` trajectory namespace for riir-train).

## Result

| metric | value |
|---|---|
| pass (F2P red→green ∧ no P2P regression) | **0 / 20 (0.0%)** |
| verdict histogram | not-green: 20 |
| episodes reaching `done` | 0 / 20 (all hit the 16-round cap) |
| tool calls | read_file 305 · cargo_check 15 · apply_patch **0** · clippy 0 · test 0 |
| malformed replies | 0 (the no-think fix held) |
| failed calls | 0 |
| guard refusals | 0 (nothing to guard — no writes attempted) |
| lint-count movement | zero on all 20 F2P pins |

## Diagnosis (the load-bearing finding)

The model is a **read-loop**: 305 `read_file` calls, mostly the SAME path re-read
(greedy decode at temperature 0.0 replays the identical assistant/user tail), never
transitioning to `apply_patch`. A one-shot probe confirms the contract is learnable
shape-wise — with a synthetic transcript the model emits well-formed
`{"action":"read_file",…}` objects, and a malformed-schema probe emitted
`{"patch":"13:13"}` (it invents keys when the transcript lacks the alternation) — so
the wire format is not the blocker; **acting on the observation is**. The 0.8B chat
model under this contract explores but never commits an edit.

## Cell artifact (superseded first run, kept for the record)

The FIRST cell (same tasks, pre-`cc0f6b7e` serving) also scored 0.0% for a different
reason: the default template's thinking block consumed the whole generation budget
(19/20 turns `finish=length` with empty `content` → 19/20 episodes stopped on
malformed). Both cells agree on the headline (0%), but only the no-think cell measures
policy behavior; the first measured a serving artifact.

## Cross-check vs the program's priors

- Plan 336's L4 incumbent: 0/60 EM — this cell's 0/20 with a HARNESS (tools, oracle,
  16 rounds) says the raw-0.8B floor is also 0 with everything the paper's harness
  finding (8.3%→37.2%) would want in place, on real fleet lint tasks. The FrogNano
  harness lift does NOT transfer for free to a 0.8B chat model on real repos; their
  tasks were their own synthetic distribution.
- Plan 392 Phase 1's GO gate ("GO iff p̂ > 0") now has a measured modelless-with-harness
  floor: **p̂ = 0 at 0.8B chat, 16 rounds, greedy**. Phase 2's DPPO bar ("monotone reward
  by update ~50") starts from a policy that never emits the edit action — the RL signal
  exists (binary oracle + the harness's dense partial credit) but exploration must first
  discover `apply_patch` at all. Cheap follow-up axis before any GPU spend: a prompt/
  contract variant cell (file-pointer observations, one-shot patch format, temperature
  0.7) to see whether the read-loop is contract-shaped or capability-shaped — harness
  lifts are the paper's own cheapest lever.

## Reproduce

```sh
# serve
/tmp/i268-llama-build/bin/llama-server -m /Users/katopz/git/riir-train/data/Qwen3.5-0.8B-Chat-Q8_0.gguf \
  --host 127.0.0.1 --port 8090 -ngl 99 --threads 6
# run (20 tasks, /tmp/i268-tasks/tasks.jsonl; mining: examples/repair_mine_tasks.rs --lints pedantic-group)
cargo run --release --features repair_harness,latent_retrieval --example repair_baseline -- \
  --tasks /tmp/i268-tasks/tasks.jsonl --endpoint http://127.0.0.1:8090/v1 \
  --model qwen3.5-0.8b-chat --run-id t5-baseline --max-rounds 16 \
  --store-root /Users/katopz/git/riir-refine
```
llama-build was torn down post-run; rebuild ≈ 35 min (cmake + make llama-server, Metal).
