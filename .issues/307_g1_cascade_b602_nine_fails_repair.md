# Issue 307: the G1 cascade's 9 pre-existing entries_gpu_224 fails (Batch 602) — repair lane

**Status:** OPEN — filed 2026-12-24 at Batch 608's landing (the first full `kernel_goat_g1 --full` cascade since Batch 602 exposed them; Batch 608's own rule is green, the store re-emitted 1288 rows with the fails recorded — the Issue-260 store law held this time).
**Claimed:** zed-e7b26c3d@amo, 1798098969, expires 2026-12-26T08:03:00+00:00

## What happened

Batch 602 (Plan 596 / Research 580, the Locals v0.2.2 delta-revisit, commit `5220ef2f`) landed 13 rules in `entries_gpu_224` with "G1 gate batch602 green, store 1287 rows" in its record — but the committed `g1_status.tsv` was last touched at Batch 601 (`64b83271`): the B602 landing never committed a store re-emit and never ran a `--full` cascade. Batch 608's landing ran the full cascade (the corpus-touching landing law, plan 601 T5) and **9 of the 13 B602 rules fail**:

**Compile defects (5):**
1. `parallel-branch-certified-by-sequential-argmax-recompute-on-disagree` — opt arm: E0308 mismatched types + E0425 `sequential_streams` not found in scope.
2. `metal-watchdog-dropped-chunk-rewind-reread-from-marks` — opt arm: E0502 borrow conflict on `l.scalars`.
3. `kv-preallocated-to-target-stops-transient-double-cache` — opt arm: E0308 + E0382 borrow of moved value `grown`.
4. `budget-aware-mask-shortest-completions-bellman-ford` — opt arm: E0308 mismatched types.
5. `one-request-failure-must-not-poison-shared-engine` — opt arm: E0277 `Gen` doesn't implement `Debug` + `Job: Clone` unsatisfied.

**Assert-value defects (4):**
6. `exact-few-path-regions-enumerate-argmax-truncation-certified` — REF arm test fails: greedy mispick asserts "z" == "a" (the oracle direction or the fixture's data is wrong).
7. `per-row-sampling-one-pass-seeded-noise-key-isolated` — opt arm: seeded-noise key assertion off by one ulp-class (…163 vs …162 — the hash input likely lost a field).
8. `prefill-chunk-width-shrinks-as-score-buffer-grows` — opt arm: width-ladder assertions read 1024 vs expected 2048 (the model's boundary arithmetic).
9. `prompt-pass-eval-cadence-bounds-transient-when-headroom-short` — opt arm: `g.peak >= 114` fails + an equality — the eval-cadence numbers.

Probe evidence: every failing rule's strings extracted from the CURRENT corpus and compiled standalone (`rustc --edition 2021 --test`) — all 9 reproduce at HEAD content (byte-identical to `600e225d`); NOT caused by Batch 608. Secondary finding: the G1 **pair posture** (`pair_source` = ref + `mod __opt { use super::*; <opt> }`) rejects every opt arm whose string carries a leading `#![allow(dead_code)]` inner attribute after the harness's `use` item (E0722-class) — the cascade falls back to per-arm (the deciding posture), so this is a disclosed harness shape, not a rule defect; rules relying on pair-green should not assume the pair arm decides.

## Repair plan

- [ ] T1 — fix the 5 compile defects in `entries_gpu_224`'s opt strings (the models stay; the missing derives / borrow / type fixes are mechanical — re-derive against the rule's own LAW, never weaken a model to make it compile).
- [ ] T2 — fix the 4 assert defects: re-derive each assertion from the rule's documented model (the B602 fixture file `b602_fixtures.rs` arms are the independent reference — they were executed green standalone at B602; reconcile each rule string's test against its fixture arm).
- [ ] T3 — `kernel_goat_g1 --full --emit-status` green (0 fail), store committed.
- [ ] T4 — the process gap: the corpus-touching kernel landing law says `--full --emit-status` runs AT the landing; B602 recorded a green it never ran. Add the standing check: a corpus-touching kernel landing's store commit must be NEWER than the corpus commit it lands with (a simple mtime/ordering assertion in the landing checklist is enough; a heavier gate is overkill while the discipline holds).
- [ ] T5 — the AGENTS.md B602 entry's "G1 gate batch602 green, store 1287 rows" claim gets a correction note (the claim was unexecuted, this issue is the record).

**Lease:** none yet — claim with `**Claimed:**` before implementing (48 h; the push is the arbiter).

Session: zed-e7b26c3d@amo, epoch 1798098803.
