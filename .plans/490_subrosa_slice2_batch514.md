# Plan 490 — subrosa slice 2: the staged pool + the held rust_perf rows (Batch 514 nominal)

**Status:** LANDED — Batch 514 (the landing commit; 513 = omarchy-ane, plan 486, zed-668442ce@m3's live claim; 512 = this lane's sec batch, landed `9f245210`); the plan COMPLETE at this landing
**Lease closed:** zed-7a7b9266@amo, 1797185472, expires 2026-12-15T18:11:12+00:00 (the batch COMPLETE — one landing; folded per the fold law)

Source: rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` (v0.2.0, Apache-2.0; Research 516 is the verdict — BOTH-HALVES RECORD; `.raw/subrosa` torn down at the 512 landing, T0 re-clones at the pin).

**The pool** (all from Research 516's staged pool + plan 488's T0 note — "verdict-grade thin, re-read at mine time"; each candidate decides RULE / FACE / DROP at authoring):

- [x] T0 — re-clone `.raw/subrosa` @ the pin; read the six candidates' sources (2-lane pattern or direct — the trees are small: `src/store/gc.rs` + `gc/`, `src/sys/fs/flush.rs`, the hardlink-seal guard site in `src/store/`, the OOM lane, the recorded-durations lane, the peer-metadata site in `src/exec/team.rs` or the store)
- [x] T1 — dedup re-verification at HEAD (3+ vocabularies per candidate, sec + rust_perf + kernel_opt; the verdict's zero-owner claims are a claim, re-run)
- [x] T2 — author the survivors (batch bar 4-6 rules; grade honestly — the staged pool is thin by the verdict's own note):
  - `sweep-pins GC liveness` (store/gc.rs — Batch ≤10k victims + the operation-lock list + late-ops take-back; io correctness)
  - `hardlink-write-through-seal guard` ("a write through a hard link reached the file" → refuse placing anything; could ride R1's family per the verdict)
  - `ordered two-pass durability` (sys/fs/flush.rs — WRITE-pass then one wait-pass, dir-sync once; io)
  - `oom-reserved-rerun-once` (plan 488 T0 held row)
  - `recorded-duration-longest-first-unknown-imputed` (plan 488 T0 held row; adjudicate vs parallel-tail-longest-first entries_120)
  - `peer-metadata speculation one-strike` (plan 488 T0 held row)
- [x] T3 — fixtures b514_perf: ORIGINAL models, standalone rustc debug AND -O at -D warnings, pre-entry
- [x] T4 — verdict gate (request_verdict) BEFORE the landing; standing gates + pins_manifest --write + count web one-landing
- [x] T5 — research-note residue update (516 gets a slice-2 line) + queue-snapshot LANDED row + commit+push on develop + teardown `.raw/subrosa` + /tmp scratch (Cleanup-at-completion)

Lane-intel riders (advisory): the riir-deployer portability-scan follow-up (offered, not filed); the `sr` trial owner-gated offer stands.
