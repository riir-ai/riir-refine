# Issue 274: The subagent rebuild arm — description-fidelity via fresh agent sessions (242's sanctioned no-token lane)

**Status:** Open — filed per issue 242's verdict note ("a fresh-agent-subagent rebuild arm would match the paper's protocol without a new token but measures something different from the designed seat-bound T1 — taking it up means a SEPARATE issue + verdict round with the description-less control, never counted as arming T1"): the paper-faithful arm of the iWSP text-bottleneck metric (arXiv:2611.18114, distill katgpt-rs Research 678) where the writer is OUR OWN subagent plane — no credential touch, no manifest row, no egress consent, no spend cap. Measures a DIFFERENT consumer than 242's seat-bound T1 (our GLM agent family — the same class as the corpus's own consumers — vs the escalation chain's hosted seat); the paired Δ answers the same question (do the corpus's descriptions carry re-derivable signal beyond the task prompt?) on the arm the fleet can run today. Report-only; never pooled with T1's future read; no promotion path.

**Claimed:** zed-39e31568@m3, 1796886852, expires 2026-12-12T07:14:00Z

## Why this is runnable when 242's T1 is not

242's T1 hosted leg is blocked on a CREDENTIAL TOUCH (`RIIR_HOSTED_EXPERT_TOKEN` + the R1 `hosted_expert` manifest row + `RIIR_REFINE_CODE_EGRESS=snippet`) — verified twice (2026-11-21, re-verified 2026-11-28, delegated verdict AGREE session `bb3c6df0`), and per the 2026-11-11 gating decree that is the one class of gate that stays with the owner. The subagent arm needs none of it: the writer is the agent fleet's own `spawn_agent` plane, the fresh-session law IS the paper's protocol ("describe an interpretable model in ≤200 words → a fresh agent session rebuilds it from the description ALONE"), and the entire scoring half is ALREADY LANDED (the `rule_rebuild_audit` feature: the loader + sample/digest pins, the alpha/strict/compiled columns, the pre-registered verdict ranking, the fence-refusal class, and `build_prompt`'s TWO arms — Description AND Control — with `run_audit` driving the paired run).

## What already exists (consume, never rebuild)

- The frozen 30-rule sample (digest `a5ad3f9f…`, 10/10/10 clippy_lints / rust_perf / kernel_opt) + the frozen ≤200-word descriptions (`assets/rule_rebuild_audit/descriptions_v1.json`, digest `de09306a…`) — reused UNCHANGED (a description change re-freezes as a new digest version, never in-place).
- `RedraftRequest` / `build_prompt` (`src/rule_rebuild_audit.rs` L1044-1084): the two-arm prompt builder carrying the pinned `APPLICATION_STEP` + the PUBLIC ITEM CONTRACT — the subagent arm sends THIS prompt verbatim, byte for byte.
- `RebuildWriter` trait + `run_audit(writer, oracle, cap_lines)` (L1087-1100, L1356): the scoring entry already runs the paired arms over ANY writer — the hosted seat is one writer; a file-ingest writer is another.
- `score_arm` (L1236): the verdict ranking (MATCH = compiled AND tests pass (or vacuous) AND (alpha OR strict); compiled-but-neither = UNDECIDED-shape; splice-fail = UNDECIDED-signature; else NO MATCH) + `extract_rust_block`'s fence-refusal class (zero/>1 blocks = typed refusal).

## Tasks

- [ ] **T1 — prompt emission + file-ingest writer** (same crate, same opt-in feature `rule_rebuild_audit`; new module file if the host file is past the ~2048-line discipline): `--rule-rebuild-audit --emit-prompts <dir>` writes the 60 prompt files (arm kind, rule index, prompt text) + a per-prompt contamination assertion at emit time (the prompt text must not contain the authored fixed arm's text — a grep-level check, loud refusal on overlap); `--rule-rebuild-writer files --redraft-dir <dir>` = a new `RebuildWriter` impl that reads the lane's reply files: file present → `extract_rust_block` on the raw reply (real answers keep the REAL fence-refusal class); file ABSENT → typed run refusal (an infra failure — never a silent NO MATCH; the `declined:` semantics stay the hosted seat's).
- [ ] **T2 — the 60-cell subagent rebuild run** (agent lane, m3): for each prompt file, spawn ONE FRESH subagent session (no session reuse — the fresh-session law; the fleet's serving model, model id disclosed in the record) with the prompt verbatim as its message; persist each RAW reply to `<redraft-dir>/<arm>/<rule_index>.reply` BEFORE any extraction. Parallel batches (disjoint cells), bounded wall. NO corpus context added beyond the prompt file's bytes.
- [ ] **T3 — the paired scoring read:** `--rule-rebuild-audit --rule-rebuild-writer files --redraft-dir <dir>` → the AuditReport (per-rule rows, per-domain rates, paired Δ) — report-only, exit 0.
- [ ] **T4 — the record + adjudication:** `.benchmarks/NNN_*` record (prompt + reply BLAKE3 digests per cell, the model id, wall time, the Δ table); the bars below pre-registered BEFORE the run.

## Bars (pre-registered, mirroring 242's, THIS ARM ONLY)

- **Kill bar:** description-arm fix-match − control-arm fix-match Δ < 10 points ⇒ the subagent arm CLOSES NEGATIVE (the corpus's descriptions carry no re-derivable signal for this consumer either) — recorded with the negative; the finding is ADVERSARIAL EVIDENCE FOR 242's seat-bound T1 (a different consumer may still pass; never pooled, never a substitute).
- **Pass bar:** Δ ≥ 10 points with per-rule variance naming specific low-fidelity rule families ⇒ the actionable outcome is better `context_notes` candidates — report-only, no corpus mutation, no gate wiring until a defect-showing bar is met in a NEW pre-registration (the Issue-565 negative-result precedent).

## Disclosures

- **Cost:** 60 bounded subagent sessions (internal compute; no external spend, no cap file — 242's ≤$10 cap was the hosted seat's spend bound). The record discloses wall time + the exact model id.
- **Contamination guard (grammar-not-answers doctrine):** the oracle-labeled fixtures are the TEST; the description (arm A) or the buggy module (arm B) is the only teachable input. The emit-time assertion (T1) is the mechanical half; the lane's prompt discipline (verbatim bytes, nothing added) is the procedural half. A leak found at scoring time VOIDS the run — never adjudicated through it.
- **Fresh-session law:** one NEW subagent session per cell — no memory of the corpus, no tools granted beyond answering; replies persist verbatim before extraction (the audit trail is the raw reply file, digests in the bench record).
- **Consumer separation:** this arm NEVER counts as arming 242's T1 and never pools with it; both records cite their own consumer class.
- **Feature posture:** opt-in `rule_rebuild_audit` only, never default/release-set; zero corpus change; zero new deps.
