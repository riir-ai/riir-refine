# 572 — coldwave engine transcription batch (shader_perf + rust_perf + sec)
**Status:** CLOSED — LANDED Batch 558 (2026-12-19, zed-57652081@amo; the queue snapshot's LANDING row + Research 578's LANDED row are the records).
**Lease closed:** zed-57652081@amo, epoch=1797695943, was expires=2026-12-21T15:59:03+00:00 — scope DISCHARGED same session (T0–T7 all executed; the landing commit is the record).

Distill source: Coldwave-Engine/coldwave @ PIN `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (v0.5.0,
tip 2026-12-18) — controlling record `.research/578_coldwave_engine_distill.md`; verdict AGREE
round 2, session `0340ea0f-d064-4d7f-a3fe-cfb9c916e12e`. License: Coldwave License (Apache-2.0 +
no-game-engine-product clause) — transcription-only GO, ORIGINAL fixtures, decision content only
(outbound-PR empty by construction). The skill amendment is ALREADY LANDED (katgpt-rs `19eb6d7de`).

Pre-registered bars: GOAT axis EMPTY by construction (determinism/correctness/decision-content
axes — the Batch-136 annotation class; every rule suggestion-only, `bench_spec: None`).
Yield target 3–5 rules + 2–3 faces after ~50% falsification; a candidate failing its gate at
landing is DEMOTED in the landing commit (ungoat law). MEASURED YIELD: 7 rules + 1 face — all
candidates survived (no falsification losses; the R6 host re-point at adjudication was the only
shape change).

- [x] T0 — re-clone `.raw/coldwave` at the pin `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`
      (`git -C .raw/coldwave rev-parse HEAD` == pin; a moved tip = re-pin + re-verify every
      quote per row before any corpus edit). DONE 2026-12-19: HEAD == pin EXACT.
- [x] T0b — unread residue (the verdict's disclosure): `frost_remote/src/net/` rollback body,
      `frost_physics/src/`, `shaders/{ao,clouds,occlusion}.wgsl`, the R4 scan families'
      kernel_opt body reads (entries_gpu_65/96/127/176/185), the sec ffi families
      (ffi-callback/out-param/arc-refcount) for R7's adjudication. `frost_script` (the Fusion
      compiler) is EXCLUDED from this batch — its own verdict if a future window wants it.
      DONE (the reader sheet; the shaders' real path is `crates/frost_gfx/src/{effects,shaders}/`).
- [x] T1 — dedup re-verification at landing HEAD, 3+ vocabularies per candidate, owners named
      in-row (the research note's greps are the round-1 evidence; dedup-at-mining binds).
      DONE (the corpus-adjudication sheet: all greps expected-clean; R4's three cross-file
      owners + R5's four kin + R7's families adjudicated in-row).
- [x] T2 — authoring: R1 `discard-variant-mip-flicker-split-by-mask-and-samples` (shader_perf
      LEAD, grade B); R2 `replay-checksum-canonicalizes-nan-bits` (rust_perf, B−; in-rule
      adjudication names `ane-host-lut-bridge-replays-chain-nan-narrowing` as the adjacent
      replacement-side owner); R3 `workgroup-uniform-load-broadcasts-barrier-reach-bound`
      (shader_perf, B−); R4 `gpu-compaction-preserves-order-prefix-scan-not-atomic-append`
      (face-or-rule gate vs the scan families — RESOLVED RULE); R5 `both-quartiles-agree-paired-verdict`
      (face-or-rule gate vs entries_79/entries_96 — RESOLVED RULE); R6 the branch-arm face on
      `loop-carried-sample-to-explicit-lod` (count-neutral) — RE-POINTED at adjudication: the
      branch arm is owned by `branch-divergent-sample-select` (BranchCoherence); the face landed
      THERE (the legality-frame instance); R7 the flat-number FFI shim + opaque provenance tile
      (sec, 2 rules after T0b adjudication — both RULE).
- [x] T3 — fixtures: ORIGINAL minimal reproductions per rule (WGSL stand-ins for the shader
      rules, plain Rust for the checksum/quartile rules, Rust FFI-stand-in for R7);
      standalone-compiled AND executed at debug AND -O BEFORE entry; the four-arm discipline
      where a buggy/fixed pair exists (R1's fixture models the split DECISION — the flicker
      itself is not reproducible headlessly, disclosed in the fixture header). DONE: b558 9/9
      both postures, zero warnings (one fixture authoring defect caught + fixed pre-entry).
- [x] T4 — gates: lib tests at default + the touched domains' postures; clippy -D at the
      touched postures; `rustfmt <file>` per touched file (never `cargo fmt --all`);
      retrieval floor gates for the touched domains (re-pin only on a measured miss);
      `pins_manifest --write` + the count web one-landing (AGENTS + README + .docs +
      health_views + the domain test heads) — zero clippy_lints delta asserted, so
      freeze/score-bench NOT owed. DONE: lib 4238/0 default + 4764/0 sec + 1120/0 no-default;
      clippy -D ×3 postures clean; retrieval floors 31/0 held; the count web landed with the
      B557 pin-drift absorption disclosed (kernel 1266 / perf 720 / sec 175 / shader 28).
- [x] T5 — records: research note 578 → LANDED row appended with the landing hash; the queue
      snapshot LANDING line; any new bench number per numbering law if a cell runs. DONE
      (no cell ran — the GOAT axis was empty by construction, no bench number allocated).
- [x] T6 — landing: dual_allocation pre-push; commit + push on develop; teardown
      `rm -rf .raw/coldwave` in the landing commit. DONE (dual_allocation 0/0/0; teardown at
      the landing).
- [x] T7 — lane-intel follow-through: the mmorpg-render discard+mipmapped-sample hazard census —
      recorded in the research note, NOT filed by this batch; the optimize-game or mmorpg-render
      lane files it when it runs (the verdict names file+content only). DONE (the census found
      ONE live instance — the ink-cutout fragment's textureSample+discard beside the full mip
      chains; the watch row lives in Research 578).
