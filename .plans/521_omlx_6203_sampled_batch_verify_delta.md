# Plan 521 — omlx #6203 sampled-batch verify DELTA batch (revisit; Research 521)

**Status:** STAGED — CLAIMED (delta verdict gate session `f29145fb-1a69-432e-b578-bef880113f60` r2 AGREE; the B525/Plan 501 head LANDED `e4fc9849` 2026-12-14T14:32Z — authoring unblocked; re-derive the free batch/plan numbers at claim, the push is the arbiter).
**Claimed:** Omlx@m3, 1797310746, expires 2026-12-16T15:39:00+00:00

- [ ] T0 — fresh shallow clone `.raw/omlx` at the pin `63e3e6d9c105143d2c887dfa2c723e6ba6561634` (Apache-2.0 re-verified in-tree), quote re-verification of every Research 521 row at THAT T0 (the recording-time clone is removed; a shortfall reads as staging, never failure).
- [ ] T1 — dedup re-verification at claim HEAD: the six cross-source cousins (gpu_183 / gpu_111 / gpu_126 / gpu_123 / entries_06 / entries_87) + the omlx self-dedup greps (`sampler.?kind|kind.?homogen`, `scalar.?hoist`, `masked.*batch.*verify|mask-to-max` — expected ZERO) + one sweep for anything a sibling batch landed since recording (B525 landed 13 rules — re-grep the new entries files).
- [ ] T2 — THE PRE-REGISTERED OUTCOME ADJUDICATION: one thin rule (`sampler-kind-homogeneous-batched-verify-masked-fallback`, kernel_opt Dispatch, B−, suggestion-only NotBenchable-by-platform) vs **faces-only** — read the router body at T0; if the routing predicate + masking mechanics reduce to instances of the gpu_111/gpu_126 kinship, fold to faces (F1 on gpu_183 mandatory either way; F2 gpu_123 RNG-keying face-or-clause) and record the outcome in this plan + Research 521.
- [ ] T3 — entry authoring into the next free kernel_opt `entries_gpu_*` file (ls the corpus dir AND the .plans dir — the B518 collision lesson; B525 landed `entries_gpu_204/205`, so expect 206) + ORIGINAL Rust router-twin fixture (predicate + mask arithmetic + fallback arms + determinism clause; never MLX ops) standalone debug AND -O.
- [ ] T4 — standing gates: fixtures green, lib compile at the touched postures, clippy -D clean on touched surfaces, fmt, numbering gate, claim lint, dual_allocation gate, pins_manifest (--write only if the corpus genuinely moved — faces-only folds count-neutral), count web one-landing IF the corpus moved.
- [ ] T5 — score-bench/freeze/release NOT owed (suggestion-only corpus delta, zero clippy_lints surface — the B368 disclosure class, disclosed at landing).
- [ ] T6 — research note 521 update (landing addendum: outcome adjudication + gate results + the batch number) + queue-snapshot LANDED row + AGENTS/README/.docs counts only if the corpus moved.
- [ ] T7 — verdict/numbering gates + teardown (`.raw/omlx` + /tmp scratch) in the landing commit.
- [ ] T8 — commit+push on develop; conventional prefix `feat(corpus)` / `docs(distill)` per content.

Constraints carried from the verdict: router-only fixture; no GOAT cells owed; faces-only is an allowed outcome recorded honestly; the riir-infer 1179 addendum (`b1e31712`) needs no further sibling work from this batch.
