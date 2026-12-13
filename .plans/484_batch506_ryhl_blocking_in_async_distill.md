# Batch 506 — the ryhl.io blocking-in-async RE-DISTILL (pool-exhausted; 1 new rule + pool corrections)

**Status:** CLOSED — Batch 506 LANDED (see the snapshot LANDED row); claim lease discharged by the landing; verdict session `567a60b6` r1 AGREE recorded below.

Queue state: Batch 505 LANDED; the Research 511 follow-up pool naming (ryhl.io + tutorial + mini-redis) was prose-level — T1 dedup proved the pool EXHAUSTED: ryhl.io mined (Research 180 / Batch 153: blocking-sleep-in-async + rayon-bridge-oneshot + the declined spawn-blocking-cpu-pool-choice annotation + the 10–100 µs fold), the coop-yield blog IS tokio.rs/blog/2020-04-preemption (already cited in entries_02 + entries_06), the tutorial consumed via B505's entries_158 cites, mini-redis consumed via entries_06's canonical-instance cite. The ONE unowned axis: the testing-visibility trap (multi-threaded runtime absorbs blocking up to ~#cores — local tests green, production thread exhaustion; join!/current_thread exposes it). Zero owner confirmed (grep vocabulary: multithreaded runtime / out of threads / testing locally — zero hits corpus-wide).

## Tasks

- [x] T0: fetched `https://ryhl.io/blog/async-what-is-blocking/` as markdown (POST-ONLY — the
      URL is the pin; no clone owed; no license on the page → short attributed quotes only).
- [x] T1: dedup greps at landing HEAD — THREE rounds: spawn_blocking/rayon/oneshot/cpu-bound
      (entries_158/entries_06 ownership), async-yield-point + coop vocabulary (entries_02/06
      own the 10–100 µs + the dynamic-yield axes; tokio.rs/blog/2020-04-preemption already
      cited), testing-visibility vocabulary (ZERO owner — the one open axis). Research 180
      found: the source is the ALREADY-MINED Batch 153 lineage; the R511 pool rows stale.
- [x] T2: verdict gate (`request_verdict`) BEFORE recording — session `567a60b6-ddec-47e7-a60e-273fc2671d98` round 1 **AGREE**, 8 conditions folded (C1 wording pins both halves + the #[tokio::test] default-flavor fact; C2 ZERO faces, cite both directions; C3 the B505 F1 face named adjacent-distinct in-rule; C4 the fourth anti-regime; C5 fixtures + count web; C6 the corrections shape; C7 the score-bench B368 posture accepted; C8 grade B−). The reviewer independently verified the premise on disk (the pool rows, the zero-owner re-grep, the highwaters, the batch-number arbitration).
- [x] T3: authored R1 `multithreaded-runtime-absorbs-blocking-tasks-in-tests`
      (measurement-honesty, B−, suggestion-only NotBenchable-by-domain) + the kin cites
      in-rule (C2: ZERO faces; blocking-sleep-in-async cited both directions as the
      code-level twin).
- [x] T4: fixtures b506_perf 11/11 standalone debug AND -O, zero warnings, ORIGINAL Rust
      arms only (f506_r1a the decision table incl. the C4 fourth anti-regime arm + the C3
      falsifier; f506_r1b the flavor matrix — the #[tokio::test] default = current_thread
      cell the trap's opt-in shape).
- [x] T5: standing gates — lib default 4183/0 (after pins_manifest --write: rust_perf 624,
      notbenchable 453); clippy -D touched surfaces clean (the entries_gpu_186 residual
      PRE-EXISTING per the B505 disclosure, unchanged); no-default clean; retrieval floors
      at the default posture 30/0 HELD no re-pin; count web one-landing (mod.rs header +
      registration + tests chains tests_02 ×3 / tests_04 ×1 / tests_05 ×4 + the kernel-side
      rust_perf witness + health_views ×2 + AGENTS §Role + README + .docs/11_domains +
      pins_manifest --write in the same commit).
- [x] T6: research note 512 (RECORD, born-complete) → verdict status; .research/.highwater
      511 → 512; R180 dated pool-delta line APPENDED; R511 status update; AGENTS §Role
      count bump; snapshot LANDED row + the pool-row corrections.
- [x] T7: teardown (/tmp/b506_perf* binaries + /tmp/i484 target dir) + commit
      `feat: batch 506: ...` + push; score-bench/freeze/release-binary adjudication: NOT
      owed (suggestion-only rust_perf delta, zero clippy_lints surface — the B368
      disclosure class, C7-accepted); en-route defect disclosed: the unbalanced `Some(`
      paren caught by the lib compile (the B505 lesson's own class, the record now cites
      the fixture gate AND the compile).

## Scope notes

- Never mine a sibling-blocked file: no sibling lane owns the tokio-prose pool (B505
  discharged its claim by landing; no Batch 506 claim exists at origin `1b0355df`).
- Lease: 48 h from the claim row's epoch; a foreign pushed claim naming Batch 506 / plan 484
  / ryhl.io supersedes on fetch — the push is the arbiter.
- m3 posture: on battery, interactive-ok, load 3.6/16; no timing cells expected (decision
  content); any demanded cell routes to a rig per Plan-337.
