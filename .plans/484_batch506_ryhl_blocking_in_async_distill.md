# Batch 506 — the ryhl.io blocking-in-async RE-DISTILL (pool-exhausted; 1 new rule + pool corrections)

**Status:** IN FLIGHT — claimed (epoch 1797157610); scope AMENDED 2026-12-13T~10:4xZ after T1 dedup (see the snapshot amendment row).

Queue state: Batch 505 LANDED; the Research 511 follow-up pool naming (ryhl.io + tutorial + mini-redis) was prose-level — T1 dedup proved the pool EXHAUSTED: ryhl.io mined (Research 180 / Batch 153: blocking-sleep-in-async + rayon-bridge-oneshot + the declined spawn-blocking-cpu-pool-choice annotation + the 10–100 µs fold), the coop-yield blog IS tokio.rs/blog/2020-04-preemption (already cited in entries_02 + entries_06), the tutorial consumed via B505's entries_158 cites, mini-redis consumed via entries_06's canonical-instance cite. The ONE unowned axis: the testing-visibility trap (multi-threaded runtime absorbs blocking up to ~#cores — local tests green, production thread exhaustion; join!/current_thread exposes it). Zero owner confirmed (grep vocabulary: multithreaded runtime / out of threads / testing locally — zero hits corpus-wide).

## Tasks

- [x] T0: fetched `https://ryhl.io/blog/async-what-is-blocking/` as markdown (POST-ONLY — the
      URL is the pin; no clone owed; no license on the page → short attributed quotes only).
- [x] T1: dedup greps at landing HEAD — THREE rounds: spawn_blocking/rayon/oneshot/cpu-bound
      (entries_158/entries_06 ownership), async-yield-point + coop vocabulary (entries_02/06
      own the 10–100 µs + the dynamic-yield axes; tokio.rs/blog/2020-04-preemption already
      cited), testing-visibility vocabulary (ZERO owner — the one open axis). Research 180
      found: the source is the ALREADY-MINED Batch 153 lineage; the R511 pool rows stale.
- [ ] T2: verdict gate (`request_verdict`) BEFORE recording — the re-distill verdict + the
      pool-correction plan + the R1 grade.
- [ ] T3: author R1 `multithreaded-runtime-absorbs-blocking-tasks-in-tests`
      (measurement-honesty, suggestion-only NotBenchable-by-domain) + kin cites on
      blocking-sleep-in-async (face-grade or in-rule cite, per verdict).
- [ ] T4: fixtures b506_perf standalone debug AND -O, ORIGINAL Rust arms only.
- [ ] T5: standing gates — lib default, clippy -D at default + no-default (+ touched-surface
      postures), pins_manifest --write in the same commit as the corpus change, count web
      one-landing (AGENTS + README + .docs/11_domains + health_views + mod.rs header +
      tests chains), retrieval floors at the default posture per the corpus-delta law,
      numbering gate.
- [ ] T6: research note 512 (the re-distill verdict: ALREADY-MINED finding + the new axis;
      the R180/R511 follow-up-pool rows corrected) → verdict status; AGENTS §Role count bump;
      snapshot LANDED row + the pool-row corrections.
- [ ] T7: teardown + commit `feat: batch 506: ...` + push; score-bench/freeze/release-binary
      adjudication recorded (expected NOT owed — suggestion-only rust_perf delta, the B368
      disclosure class; the maintained-binary m3 rebuild is a separate per-box item).

## Scope notes

- Never mine a sibling-blocked file: no sibling lane owns the tokio-prose pool (B505
  discharged its claim by landing; no Batch 506 claim exists at origin `1b0355df`).
- Lease: 48 h from the claim row's epoch; a foreign pushed claim naming Batch 506 / plan 484
  / ryhl.io supersedes on fetch — the push is the arbiter.
- m3 posture: on battery, interactive-ok, load 3.6/16; no timing cells expected (decision
  content); any demanded cell routes to a rig per Plan-337.
