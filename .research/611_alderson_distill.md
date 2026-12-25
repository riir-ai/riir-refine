# Research 611 — Alderson distill (divergentlabs/alderson + the aldersond Rust sidecar)

**Status:** LANDED as Batch 613, 2026-12-26 (`.plans/606_alderson_batch.md` carries the execution record and one premise correction; verdict gate session `159887ca-b04d-4bd1-b179-dda8187dfd7c`, 3 rounds, r1 REVISE → r2 REVISE → r3 AGREE, 2026-12-25)

## Source

- Repo: https://github.com/divergentlabsxyz/alderson — PIN `f305633fec14af2b0315b51bbfb06b68ee7d5e4c` (HEAD; merge PR #2 2026-12-24T18:36+01:00 — the repo is ONE day old), Apache-2.0 in-tree.
- HF model: https://huggingface.co/divergentlabs/alderson — the weights bundle (ONNX graphs + `alderson-v1.safetensors` + `tokenizer.json` + SHA-256 manifest).
- Inspection: 2026-12-25, shallow clone `.raw/alderson`, REMOVED at the recording commit (re-clone + re-pin at the batch lane's T0).
- Surface: 5 Rust files (~3.6k LOC: engine 1291, hooks 1021, sql_guard 644, envoy_grpc 294, main 367) + Python runtime/canonicalizer/syntax_verifier (~4.7k LOC) + `evals/sql_in_text.py` (120 labeled cases, syntax/python/http modes). Release profile tuned (opt-3 + thin LTO + codegen-units 1 = they benchmark). RFC-2104 HMAC vectors tested in-tree.

## What it is (and the riir-infer answer)

Alderson is **NOT an LLM** — a 4.54M-param streaming security classifier (SQLi/WAF/host/cloud-IAM telemetry → tier/block) served by the Rust sidecar `aldersond` (axum HTTP + tonic gRPC Envoy ext_authz; `ort` 2.0-rc ONNX Runtime + `tokenizers` 0.21 + mimalloc). Pipeline: normalize/redact → inline syntax verification → encoder.onnx → state_step.onnx (2 KB f16 state per entity) → tenant calibration → OCSF/Prometheus/webhook alerts.

**Can riir-infer run it? NO as-is.** riir-infer consumes GGUF/ternary/dense LLM forwards it implements natively (production surface Bonsai/ternary + qwen3.8 per the 2026-10-26 owner model-scope law); there is no ONNX-runtime lane, and Alderson is a security classifier, not a language model. A port is feasible at laya-lane scale (tokenizers crate + tiny transformer forward + recurrent state step + calibration tables over the shipped safetensors — the muse_glimmer T1/T2 precedent), but it has **zero consumer in the fleet**: our edges are CF Workers + axum loopback, no Envoy ext_authz surface, and WAF/host/IAM telemetry is not game traffic. The profit axis (seal-*/rethink/refine/infer) is unmet ⇒ **not now; nothing filed in riir-infer**. Re-open trigger: a serving lane asks for inline request-threat scoring on our own edge.

## Verdict

**YES B− corpus, STAGED** (nominal Batch ~612+; mixed sec + rust_perf transcription, fixtures original Rust) / **lane-intel NONE** (a security-telemetry classifier has no inference-perf surface; no league row moves; no sibling issue filed) / **product-coverage MODEST** — the webhook family gains its OUTBOUND produce-side pole (the corpus owns the INBOUND verify-coverage pole, Batch 258) and the PII-redaction family gains a placement variant / **procedure NO** (the three-mode eval harness is repo-specific; a skill would restate the note) / **GOAT axis**: empty for R1 (suggestion-tier, the Batch-136 annotation class); R2′ carries a measurable axis — the pre-registered FN reduction on the mining population.

All candidates are decision content — their own landed code at the pin (outbound-PR lane empty by construction).

## Ranked candidates (post-gate shape)

| # | Candidate | Domain | Grade | Content |
|---|---|---|---|---|
| R1 | `signed-webhook-timestamp-and-body` | sec | B− LEAD, suggest-only | hooks.rs:660–700 — HMAC-SHA256 over `"{ts}.{body}"`, `sha256=` prefix header, ts in a separate header: the replay-defense signing shape for alert delivery. Novelty rests on `webhook_raw_bytes.rs:15–16`'s own carve-out ("the timestamp/nonce binding are per-scheme decisions") — the outbound produce side owns the binding the inbound rule deliberately declined. NO `FIXABLE_SEC` membership, NO `collect_edits` arm. Buggy arm = webhook POST with no signature or body-only signature. Fallback pre-registered: T0 fold ⇒ faces-only close = MARGINAL C+ record. |
| R2′ | `keyed_state_cap` guard-branch-body recall refinement | sec (detector refinement, NOT a new rule) | B− (pre-registered promotion to **B** if the population miss count reads ≥2 independent repos) | hooks.rs:345–373 — `if cd.len() >= 10_000 { cd.clear(); } cd.insert(key, ts)` on a tenant-keyed map: the clear-at-cap wipes ALL cooldowns; a fresh-key flood re-arms alerts for every honest entity; `try_send` drop never sees it. BOTH current silencing checks cover the shape: `drain_guard` (any `remove/retain/extract_if/drain/clear` in the fn, line 100/209) AND `len_cap_guard` (any `.len()` ≥ cap-like, lines 310–313; `cap_like` accepts any integer literal, line 428). The refinement: a length check counts as a cap guard ONLY when its branch refuses the insert (return/break/continue, or insert in `else`); a then-branch that empties the SAME receiver and falls through to the insert counts as NEITHER cap guard NOR drain guard — it fires. Strict same-receiver matching (path-exact; rebinding/aliasing stays silent). **Six fixtures, pre-registered**: (a) refuse-then-insert stays silent (the line-590 `capped_twin_is_silent` shape is the FP pass gate); (b) alderson's clear-arm shape FIRES; (c) unconditional drain stays silent; (d) `remove`/`retain` stays silent; (e) `if len >= N { evict_one } then insert` FIRES as the shed-oldest class — reported in its OWN EVICT T0 bucket, never summed with CLEAR; if EVICT proves noisy the pre-decided fallback demotes (e) to an F1-face mention and keeps R2′ scoped to clear/drain; (f) `clear()` on a DIFFERENT map inside the cap branch stays silent. **Miss count runs on the MINING POPULATION** (the repos refine already scans; alderson counted as the first CLEAR-bucket instance) — never on the corpus fixtures, which were built under the current detector (a 0 there proves nothing). Demote to face ONLY if the population count is 0. FP check pre-registered: every corpus/example fixture `len_cap_guard` currently silences must stay silenced iff it carries a refuse branch. |
| F1 | Policy-contrast face on `keyed_state_cap` | sec | face | engine.rs:727–728 — `max_entities` 100k + `actor_order.pop_front()` FIFO evict-oldest-INSERTED: bounded-BUT-evicts, the shed/evict policy the anchor rejects for admission-gated security tables. Content = the full-table policy choice (refuse-new vs evict-idle vs shed-oldest) and which class each store deserves (cooldown maps = security tables where wipe-all doubly rewards; entity-state stores = memory-boundedness where eviction is a design choice with its own hazards). NEVER phrased "done right". R2′ and F1 cite the same anchor, adjudicated both directions in-rule. |
| F2 | SensitiveData placement face | sec | face | canonicalizer.py:139–270 — syntax-safe redaction (scrub only when the replacement preserves token syntax, "so zero exploit recall is lost"), placed BEFORE scoring AND before alert output — the placement is the content, second instance beside redaction-audit + luhn-before-redact. |
| F3 | `execution-artifact-trust-ladder` face | sec | face | main.rs:53,267 — startup SHA-256 manifest verify with the explicit operator `--skip-sha256` opt-out: positive instance of the opt-in-naming-the-risk arm. |
| F4 | webhook complement note | sec | note (folds into R1) | the sender-side signing half as the webhook family's complement arm beside `webhook-signature-over-raw-bytes` (inbound coverage) + `constant-time-secret-compare` (compare primitive). |
| ANN | mimalloc global allocator | rust_perf | annotation, record only | beside the allocator family (B446-class); positive instance, never landed. |

**Drops (recorded, never landed):** fail-closed ext_authz (Envoy `failure_mode_allow` decides — no sidecar-side rule); sql_guard prose-context FP guard (classifier design, no Rust fix-space); all ONNX/model pipeline shapes (framework-bound); the benchmark numbers (SOCBench NOT in-repo — the headline 99.6% balanced accuracy is unreproducible from the clone); entries_02/entries_70 drop-counted-dedup angle (owned — bounded backpressure / slow-consumer coalescing; note only).

**Yield:** 1 new rule (R1) + 1 detector refinement (R2′) + 4–5 faces after ~50% falsification (in-family with the InVeil/open-daytona/vrooom YES B− precedents).

## Dedup evidence (both vocabularies, live greps this session at landing HEAD)

- `webhook|hmac` → `sec/proposers/webhook_raw_bytes.rs` (Batch 258 — INBOUND verify-coverage axis; R1 is the OUTBOUND complement, carve-out cited) + `secret_ct_eq.rs` (compare primitive). Different axes.
- `cooldown|flood` → `sec/corpus/entries_01.rs` counter-example face only (which QUOTES the `keyed_state_cap` anchor — the owner is `sec/proposers/keyed_state_cap.rs`, Batch 327, firezone/sanstun, Research 364/Plan 332; the r1 attribution to entries_01 was the miss the gate caught).
- `try_send|drop.newest` → entries_02/06/27/58/106/130/157 producer-suspend families (read; the drop-counted-dedup axis owned, demoted to note).
- `redact|scrub` → `luhn_before_redact.rs` (Batch 330) + `audit_hit_fingerprint.rs` + `sensitive_data_boundary.rs` (family owned; the placement variant distinct).
- `signature` (rust-side hits) → FFI/ptr false positives only.
- Nothing stages as a duplicate; dedup-at-mining binds (the batch plan re-verifies against `keyed_state_cap.rs`, `webhook_raw_bytes.rs`, the luhn family, and entries_02/70).

## Caveats

- Repo ONE day old at inspection; research preview; may be AI-authored (polish level; the ort-1.23.2 PR by "SICG1" shows at least one external contributor) — no effect on decision content, disclosed.
- All benchmark numbers self-reported; SOCBench not shipped in the repo; the zero-FP claims unverifiable from the clone.
- Small surface (9.2k LOC total) — one batch, not a pool.
- Python canonicalizer carries the most mechanism (1,470 lines) — transcription law applies; fixtures are original Rust.
- Shallow clone: provenance via tree reads at the pin, no git archaeology.
- The T0 population miss-count is a best-effort static sweep, not a proof (caveat carried in the plan).

## Recording

This note + `.plans/606_alderson_batch.md` + the `.distill/001` queue line landed in one `docs:` commit; `.raw/alderson` removed at the same commit; `.research/.highwater` 610→611 and `.plans/.highwater` 605→606 bumped in the same commit; `dual_allocation_gate` run before push. Verdict gate: session `159887ca-b04d-4bd1-b179-dda8187dfd7c` — r1 REVISE (keyed_state_cap ownership + detector recall framing + F1 reframe + R1 carve-out rest), r2 REVISE (the len_cap_guard second silencing path + guard-branch-body fix + mining-population miss count + FP check + single grade), r3 AGREE (EVICT/CLEAR separate buckets, strict same-receiver + sixth fixture, yield = 1 rule + 1 refinement + 4–5 faces).

NOTHING INVENTED — every quote read at the pinned clone this session; every corpus claim a live grep at landing HEAD.
