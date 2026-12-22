# Research 597: vLLM PR #75697 reasoning-aware Mamba prefix-cache eviction — distill verdict

**Status:** RECORD — LANDED as Batch 599 (plan 591, the landing commit carries the record; T0 re-pin HEAD == `1c17655286` EXACT two-pin delta empty, 17/17 quotes byte-verified, `template_reasoning.py` read in full C2-clean, P113 OPEN-draft unchanged, C3 fold test run: R2 survives separate — pool landed 2 rules + 2 faces)

> **Source:** [vLLM PR #75697](https://github.com/vllm-project/vllm/pull/75697) "[Core][Mamba] Reasoning-aware eviction for Mamba prefix caching" — **DRAFT**, author Thomas Parnell (tdoublep, IBM Research Zurich), RFC [#75847](https://github.com/vllm-project/vllm/pull/75847) the design record. **Pinned at PR head `1c17655286c6096fbf3070a3d382099858a05d2f`** (base `e96f2ae0`; 16 files, +1241/−81; `mergeable_state: dirty` / needs-rebase at verdict time; created 2026-12-18, updated 2026-12-21). Apache-2.0.
> **Inspected:** 2026-12-23 — the full patch read via the GitHub files API at the pinned head: `vllm/v1/core/block_pool.py` (+14/−6, `refresh_blocks`), `vllm/v1/core/single_type_kv_cache_manager.py` (+265/−70, the policy + `_lineage`), `vllm/entrypoints/openai/chat_completion/template_reasoning.py` (+253 new, the probe — body UNREAD at verdict, plan T0 row), plumbing (sampling_params, protocols, parser adapters). No `.raw` clone this pass — the batch T0 re-clones at the pin for byte-verify per the standing law.
> **Session:** zed-amo-i75697-distill@amo, epoch 1797960424 (recording act)
> **Verdict gate:** delegated-owner round 1 **AGREE**, session `56fa4fba-b4f0-4d5f-a8aa-6f758631797b` — seven conditions folded into Plan 591 as named gates (C1 T0 re-pin/byte-verify · C2 R1 scoping · C3 R2 general-form-or-fold · C4 entries_129 compose-never-merge both directions · C5 F1 face-not-rule · C6 highwaters/dual_allocation · C7 the extra dedup vocabularies — ALL executed this session, below).

## Verdict

**YES B− corpus — STAGED transcription batch (nominal Batch window re-derives at claim) / lane-intel LOW / product-coverage family EXTENSION / procedure NO.**

- **Domain routing:** `rust_perf` caching — NOT kernel_opt. The tempting wrong domain: "Mamba/prefix cache" smells GPU; the state manager is host-side cache POLICY (queue ordering, tables, prediction fields), no kernel body anywhere in the diff.
- **Benchability:** all rules suggestion-only **NotBenchable-by-domain** — the win metric is multi-turn serving TTFT / computed-prompt-tokens under a chat workload; no validator host prices it (the Batch-136 annotation class, `bench_spec: None`, never a demotion). GOAT axis EMPTY by construction, named.
- **P113 posture (the reviewer's scope ask):** the PR is DRAFT/unmerged — neither ABSENT nor PRESENT in P113's fix-shaped-lead sense. The honest label: **upstream decision OPEN (draft under review)** — the mechanisms are the author's PROPOSED decision, transcribed as decision content; the outbound-PR lane is N/A (their own PR is in flight; nothing of ours to send). A merged/rebased PR re-pins at batch T0; a reshaped policy table shrinks the pool honestly.
- **Transcription law:** Python source, original Rust fixtures. License clean (Apache-2.0).

## The mechanism (read at the pin)

For hybrid models with sparse Mamba retention (`prefix_cache_retention_interval=0`), at most two states per request are cached: the **prompt state** (last block boundary of the prompt) and the **output state** (end of output). Which state the NEXT request resumes from depends on the chat template — keep reasoning → output state; drop reasoning at each new user message → the tool loop's first prompt state after a final answer; always drop → prompt state. Plain LRU ignores all of it.

The policy (`MambaManager.cache_blocks_on_free`, docstring verbatim): *"Cache the held latest decode-crossed boundary state, then, at a finish, refresh the states the next request is predicted to resume from and deprioritize the request's other states. The prediction comes from `SamplingParams.reasoning_reuse` … and, when reasoning is dropped at each new user message, from whether the output ends in a tool call. Unset or `always`: refresh the request's own prompt state. Only normal finishes apply the prediction: a preempted request resumes itself, and an aborted one has no follow-up to predict."*

| `reasoning_reuse` | prompt state | output state | chain base |
|---|---|---|---|
| None / `always` | refreshed (evict-last) | normal LRU | — |
| `never` | refreshed | demoted | — |
| `within_tool_loop`, tool call | demoted once an output state exists | normal LRU | refreshed, never demoted |
| `within_tool_loop`, final answer | demoted | demoted | refreshed, never demoted |

Supporting mechanisms, all verified in the patch:

1. **The pre-aging defect (the teeth):** code comment verbatim — *"Prompt states are freed early in decode, so they are pre-aged by it."* The prompt state's LRU age runs the whole decode, so it evicts before every end-of-output state — yet it is the resume point for output-not-replayed traffic.
2. **`BlockPool.refresh_blocks`** (docstring verbatim): *"Move free blocks to the evict-last end of the free queue, as if just freed."* — the counterpart of `deprioritize_blocks`; both factored through a shared `_remove_free_blocks`.
3. **`_pending_demotions`**: a finishing request still HOLDS its decode state, so its demotion is deferred — *"Deprioritize cached blocks: now if free, else once their request has freed them"* — drained at `new_step_starts` with the evicted-and-reused guard (`if block.block_hash != block_hash: continue  # evicted and reused meanwhile`) and a 2-step wait bound.
4. **`_lineage`** (merged from #69626's `_tips` superseded-state table + new chain-base records): keyed by each finished request's newest cached state; holds `prev` (one-turn rollback fallback), `base` (chain base), the continuation record (`num_tokens`, `num_hashed_blocks`, `last_block_hash`, `tail_hash`), `extended` (shared fork point → dropped to normal LRU: *"Shared fork point: stop tracking so it stays in normal LRU"*). One rule decides what a lineage keeps in normal LRU: newest state, one-turn fallback, chain base; two-turns-behind deprioritized unless it is the base (`stale != base`).
5. **The exact continuation check** (`_inherited_base`): a later request continues the previous one iff its prompt starts with the previous request's first `num_tokens` tokens — checked via chained block hashes (*"Block hashes are chained, so equal hashes of the last full hash block mean an equal prefix; `tail_hash` is the Python hash of the tokens past it"*), plus the base-still-cached requirement. Stop-token edge: *"A stop token may be rendered differently when the output is replayed (e.g. an end-of-message token instead of end-of-turn)"* → `num_tokens -= 1` for `FINISHED_STOPPED`.
6. **The prediction fields:** `reasoning_reuse ∈ {None, always, never, within_tool_loop}` + `tool_call_end_token_ids` (empty list = could not call tools; None = unknown; `_TOOL_CALL_END_WINDOW = 8` trailing output tokens). The frontend infers them by rendering a short probe conversation (with tool-result + user-message follow-ups) through the model's renderer, cached per (template, chat_template_kwargs, reasoning_effort) — C2: our rules NEVER own this plumbing.
7. **Tool-call vs final answer:** `_ends_in_tool_call` — one of the end tokens among the last 8 output tokens.

**The two honest negatives inside the PR (regime-condition evidence):**
- `kept`/`always` initially demoted the prompt state once a decode state existed → *"cost up to 16% more recomputed prompt tokens on recorded Claude Code traces. `kept` now behaves as unset"* (commit 19f11d4) — template-verbatim reuse is NOT trusted because clients rewrite history.
- `VLLM_MAMBA_CHAIN_BASE_MIN_GAP=1` dropped (23d1e75): *"made no difference beyond noise on any geometry, and did not remove the loss on large-block geometries."*

**Measured cells (author-reported, GB200 ×1, Qwen4-35B-A3B; Nemotron-3-Super-120B-A12B-FP8 for exp 4; provenance never bars):** exp 1 Q&A tool loop −33.2% computed prompt tokens / −14.3% mean TTFT / −18.6% p90 TTFT; exp 2 Claude Code replay (user turns) −20.4% / −50.8% / −45.8%; exp 3 outputs never replayed −28.0% / −27.4%; exp 4 Nemotron within noise (8,320-token blocks: *"83% of loops stay within one block"*… *"Only 3% of outputs cross a block boundary"* — the large-block NEUTRAL regime); exp 5 AgentX +15.7% total tok/s / +47.1% p90 interactivity / −26.2% mean TTFT. Limitation stated: the Rust frontend (which `vllm serve` uses by default) does not forward the two fields yet — every request behaves as `None` there.

## Ranked candidates

| # | Pattern | Grade | Dedup evidence (both vocabularies) |
|---|---|---|---|
| R1 | `finish-time-eviction-reprioritization-keyed-on-predicted-resume` — LRU position is assigned at cache time; usefulness is decided at the CONSUMER's arrival. When the next request's resume point is predictable, finish-time re-prioritization (refresh evict-last the predicted-resume states, demote provably-unreusable ones, defer demotions until freed with the hash guard) beats age ordering. The pre-aging defect is the teeth. C2: owns the eviction decision keyed on ANY typed reuse prediction — never the probe or token plumbing | **B lead** | `evict-last|deprioritiz|refresh_blocks|eviction.?priority` → 10 files, all read: entries_129/133/134 (eviction families — selection-under-shortage / class scans / quiescence), gpu_156/204/31/143/48/08 (kernel planes). `requeue|recency|free.?queue` (C7) → entries_109 `merge-returning-batch-sorted-into-aged-queue` owns queue-MAINTENANCE order (aged-queue batch absorption — cite-never-merge, adjacent: refresh/demote are lifecycle-event re-rankings of individual states, not batch absorption). Zero owner on prediction-keyed finish-time re-prioritization |
| R2 | `chain-base-continuation-protection` — the conversation chain's first divergence-point state (the tool loop's first prompt state) is the OLDEST state yet the resume point for every later turn that drops the chain's content; plain LRU evicts it first. Track lineage with EXACT chained-hash continuation records; refresh + never-demote the base at every finish in the chain. C3: general form = first-divergence-point protection, the tool loop ONE instance; folds into R1 at T0 if inseparable from vLLM's MambaManager | **B−** | C7 found REAL cousins, recorded FIRST-CLASS: `prompt-cache-branch-point-never-superseded` (gpu_101, B249) owns the RETROSPECTIVE branch-point policy (a state resumed-again after a longer state extended it is never superseded, LRU-only) — R2's axis is the PROSPECTIVE predicted base refreshed at finish; adjacent-distinct, MANDATORY in-rule adjudication both directions. Also `kept-state-born-supersede-attribution` (gpu_101), entries_129's anchor-pin FACE (the live turn's continuation point, born-matched), entries_gpu_110 relocate-before-evict (the placement ladder). None owns prediction-keyed base protection |
| F1 | `template-verbatim-reuse-not-trusted` — **FACE (C5: face NOT rule)**, measurement-honesty: the PR's own measured negative (16% recompute regression under `kept` demotion) is the evidence; the law: template-implied reuse never licenses demoting the fallback; only provably-absent (`never`) or structurally-predictable (tool-loop) reuse does | face | folds as a regime clause in R1's rule text + the face row |
| F2 | `refresh_blocks` = the deprioritize counterpart — rider face on the eviction family (entries_129's host): a re-rank hook beside selection-under-shortage; entries_129 compose-never-merge BOTH directions named in-rule (C4) | face | count-neutral |

**Yield:** 2 rules + 1–2 faces staged → **1–2 rules + 1–2 faces after ~50% falsification** (the honest band; R2's fold-into-R1 is the named shrink path).

## Dedup summary (all greps at landing HEAD, this session)

1. `evict.?last|deprioritiz|refresh_blocks|eviction.?priority` → 10 files; owners named above; no finish-time re-prioritization owner.
2. `prefix.?cach|prompt.?state|resume.?state|superseded` → entries_89 pair (B376 `hybrid-state-prefix-snapshot-reuse` + `snapshot-state-kv-prefix-consistency-drop-invalid` — the reuse-ADMISSION/validity halves; THIS the eviction half), entries_58 reserve-then-commit (capacity admission), others unrelated.
3. `mamba|hybrid.?state|chain.?base|tool.?loop|reasoning` → entries_89 (hybrid-state reuse), sec corpus (prompt-injection contexts — unrelated), tests.
4. `predict(ed)?.?(resum|reuse)|next.?request|eviction.?re.?prior` → idle-rank doorbell / wired-residency / discretionary-growth / mDNS hits — all unrelated.
5. C7a `lru|recency|aging|touch|bump|requeue|free.?queue` → entries_109 (aged-queue absorption — queue maintenance, cite-never-merge), entries_121 (rivet prefetch recency — different plane), entries_69/133 (tiered eviction families). No re-rank-at-finish owner.
6. C7b `fork.?point|divergence.?point|common.?prefix|branch.?point` → **`prompt-cache-branch-point-never-superseded` + `kept-state-born-supersede-attribution` (gpu_101)** — the real cousins, adjudicated above; `alternation-prefix-collapse-at-build` (regex common-prefix — unrelated); entries_135 sparse-group junction pin (offload boundary, different axis); `.research/346` read per C7 — unrelated (modded-nanogpt exact-match scatter staging).
7. First contact: PR created 2026-12-18, after the 12-17 sweep window (vllm pin `20c2094c5`); zero prior rows in the snapshot for #75697 / reasoning_reuse.

## Lane-intel (LOW, recorded not filed)

- No scored league row moves — multi-turn TTFT is not a league cell (our rows are single-request decode/prefill).
- Home surface: B376's entries_89 pair is the reuse-ADMISSION/validity discipline; #75697 is the EVICTION half of the same conversation-state lifecycle (restore vs keep vs evict). Compose note for any future hybrid multi-turn serving lane; **no issue filed** (no consumer lane exists).
- Watch line: the PR states *"the Rust frontend, which `vllm serve` uses by default, does not forward the two fields yet"* — vLLM now ships a Rust frontend by default; surface for the already-staged FUTURE-DISTILL vLLM-Rust-tree row (12-02 sweep), watch-only.
- The template probe (render a probe conversation to infer reuse behavior) is a reference DESIGN for any future template-aware serving lane in the fleet — recorded, never a rule.

## Product-coverage (family extension)

The rust_perf caching family deepens by one axis (eviction re-prioritization beside admission/validity/selection/class-scan). No famous-lib family seeded (vLLM is Python + a Rust frontend we do not consume). Follow-up pool: none needed beyond the existing vLLM KV-offload lineage (B459–465) + the vLLM-Rust watch row.

## Procedure axis

**NO.** The probe-render inference is source plumbing keyed to vLLM's chat-template stack, not a repeatable agent procedure; no skill amend or new SKILL.md.

## Caveats

1. **DRAFT + merge conflicts + needs-rebase** — the design may change before landing; quote vintage at pin `1c17655286`; C1 makes the T0 re-pin + byte-verify a gate; the pool can legitimately shrink if reviewers reshape the policy table (the `_lineage` merge and the two honest negatives are the most stable content).
2. The prediction mechanism is frontend plumbing — C2 keeps the rules decision-shaped (eviction keyed on a typed prediction), never orphan-shaped on vLLM field names.
3. Single-source author numbers (one GB200, their workloads) — provenance never bars; no maintainer review yet.
4. `template_reasoning.py` body UNREAD at verdict (the probe's 253 lines) — plan T0 row; nothing cites it in fixed_code.
5. Chain-base generality: tool-loop vocabulary is chat-specific — C3 forces the general first-divergence-point form; if the T0 read finds R2 inseparable from MambaManager, it folds into R1 and the batch becomes 1 rule + faces.
6. python3.12-class `hash(tuple(...))` tail_hash is a PYTHON-hash equality check inside an exact-prefix protocol (the block-hash chain carries the load; the tail hash is a cheap reject) — the Rust fixture must not present it as cryptographic; noted for the authoring lane.

## Landing (Batch 599)

LANDED 2026-12-23 (zed-e64126d0@amo): rust_perf 736→738 (`entries_200` — R1 + R2, both caching, suggestion-only NotBenchable-by-domain; F1 count-neutral face folded on R1; F2 count-neutral face on entries_129's host); fixtures b591 16/16 standalone debug AND -O; count web one-landing; retrieval floors HELD; `.raw/vllm-pr75697` torn down at landing.

## Queue slot

Plan **591** staged plan-first **UNCLAIMED** (`.plans/591_vllm_75697_reasoning_aware_eviction_batch.md`); the authoring lane claims per the lease law (the push is the arbiter). Highwaters bumped in the recording commit (.research 596→597, .plans 590→591); `dual_allocation_gate.py` owed pre-push.

NOTHING INVENTED — every quote read at the pinned PR head via the GitHub files API this session; every corpus claim a live grep this session.
