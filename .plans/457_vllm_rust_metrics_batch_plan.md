# Plan 457 — Batch 478: the vllm Rust metrics write-path transcription

**Status:** EXECUTED — batch landed; the R1 GOAT cell QUEUED on bmo (job 01a25987, exclusive lane behind the foreign i1272 exclusive; the pre-registered ladder binds at its result)

- [x] T0 — re-clone `.raw/vllm` (blobless sparse `rust/` subtree) at the CURRENT tip; **re-pin**: tip == the verdict pin `2ef14f90f01ff9db39141c957f6935e6480ea898` EXACT (EMPTY two-pin diff on `rust/src/metrics` — upstream unmoved); license re-verified (Apache-2.0); every Research-491 quote byte-verified at the pin (the verbatim blocks); T0b residue READ (offloading.rs L136-443 the 49-entry static DEFINITIONS table + L655-859 tests — mechanism-light, nothing new; the offloading tests' doc comment confirms F2's drop semantics).
- [x] T1 — dedup re-verification at landing HEAD, 3+ vocabularies per candidate (all zero-owner re-confirmed; entries_88's staged bool-impostor row still staged — R2's adjacent-cite stands).
- [x] T2 — authoring, `entries_144` (THREE rules + faces):
  - [x] R1 `histogram-observe-atomic-cells-cas-sum` — the entries_01 `mutex-to-atomic` EXTENSION shape with the in-rule cite; **C1 in-rule** (the torn-average limit verbatim); two-regime note carried; bench_spec PRESENT (sizes 1/2/4/8/16 — the C2 ≥16 arm in).
  - [x] R2 `untagged-variant-order-narrow-first-tolerant-sibling-preservation` — ordering law + tolerant-decode blast radius; adjacent cites (entries_88 staged row, sec B374); F3 the clock-fallback face in-notes.
  - [x] R3 `family-series-co-created-at-first-sample` — absent-vs-zero law; T1 re-greps cited.
  - [x] R4 `label-set-deterministic-sorted-join` — **FACE landed on `entries_101` hasher-choice** (both halves carried: the sorted join + the exporter's stale-series removal duty; the promotion clause recorded in the face text).
  - [x] F1 observe-side sampled-event admission → `entries_100` face (landed); F2 silent-drop-at-wire-boundary → carried in the module doc + offloading's own test doc-cite (the sec lane may take it later); F4 set-once config late-call → in R1's notes.
- [x] T3 — fixtures `b478_perf_fixtures.rs` standalone debug AND `-O`: **7/7 green both postures, zero warnings** — the gate caught THREE authoring defects en route (the missing `Payload::` prefixes; the mis-modeled +Inf arm [two lessons: raw-cell vs fold, then SINGLE-SCRAPE-PASS semantics — the law is one snapshot, both values from it; the separate-counter control tears within one pass]); final arms: r1a dyadic exact-sum + r1b derived-vs-separate-counter scrape-consistency + r1c torn-average disclosure + r2a ordering + r2b sibling-preservation + r3 co-creation + the provenance witness.
- [x] T4 — standing gates: rust_perf lib 448/0 · default lib 4113/0 · no-default 1099/0 · rust_perf_bench lib 4150 passed with ONLY the pre-existing batch470 div255 GOAT cell red (stash-verified PASSES at HEAD without my diff — the B475/B476/B477-landing-disclosed load-sensitive class, their lane's; m3 load 40-51 all window) · clippy `-D` default lib clean (9 doc-backtick lints caught + fixed en route) · no-default clippy clean · fmt (touched files) · the batch478 gate test landed in tests_06 (the C2 ≥16 arm asserted IN the bench_spec; R2/R3 bench_spec None asserted).
- [x] T4b — the R1 GOAT cell QUEUED on bmo: `agent-mail rig run bmo --exclusive --est 40m --timeout 2h` job **01a25987-bc56-7034-b5ef-330c1e1360c4** (behind the foreign i1272 exclusive; mail to zed-continuation@m3 at start/end); the cell checks out origin/develop AT EXECUTION TIME (the landed tree); the pre-registered ladder binds at its result (BENCHABLE / two-regime per C2 / NotBenchable-by-model the Batch-136 class).
- [x] T5 — records: pins_manifest --write landed WITH the corpus change (587→590 / 420→422 / 167→168); the count web one-landing (AGENTS + README + `.docs/11_domains/rust_perf.md` + health_views perf 590/total 2098 + tests_02 ×3 sites 542→545 + tests_04/05 587→590 ×5 + kernel witness 587→590 + corpus mod.rs header + entries_144 header); Research 491 → RECORD (+ the landing addendum); the plan's boxes closed here.
- [x] T6 — landing (this commit) + `dual_allocation_gate.py` clean (run at the verdict) + teardown (`.raw/vllm` removed; /tmp fixture binaries removed; df counted in the Summary).
- [x] T7 — the follow-up pool row rides the snapshot LANDING row (prometheus/client_rust [the REPLACED baseline], OTel Rust SDK metrics, metrics.rs, vector.dev Rust sinks, tokio-rs/console internals).

## Gate conditions carried (session `04b7dde9-422c-4088-b786-dc493011eecd`, round 1 AGREE)

1. **C1 (in-rule):** R1's consistency law limited — count ≡ +Inf bucket guaranteed; `_sum` vs `_count` NOT consistent (torn scrape may read average low). In the rule text.
2. **C2 (cell):** ≥16-thread high-contention arm in the GOAT cell; CAS-retry erosion → two-regime landing.
3. **C3 (posture):** the cell on bmo via `agent-mail rig run --exclusive`; bench_preflight PROVENANCE recorded; busy rig ≠ fold.
4. **(Non-binding, adopted)** R4 starts as a face; promotion only with both halves carried.
5. **(Non-binding, adopted)** the coverage figure counts landed rules only (3 → ~5–6).
