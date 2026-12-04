# Plan 438 — workerd / Durable Objects transcription batch (Research 471)

**Status:** CLAIMED — zed-m3-workerd-distill@m3, epoch 1796345565
- [ ] T0 — re-clone workerd at the pin `2358d163…` (re-pin if the tip moved; two-pin diff) + re-fetch the four DO doc pages (compatibility-date-sensitive)
- [ ] T0b — unread residue: `src/workerd/io/actor-sqlite.h`, `worker-entrypoint.c++` (gate impls), `hibernation-manager*.c++`, `repl/*` + `factory/worker-factory*.c++` (unique-key handover)
- [ ] T1 — dedup re-verification (3+ vocabularies per candidate against the live corpora)
- [ ] T2 — authoring: R1 `await-boundary-breaks-write-coalescing-window` (rust_perf io) + R2 `idle-detector-renewed-by-outbound-traffic-never-expires` (rust_perf concurrency/measurement) + R3 face-or-rule + F1 face on `deadline-enforcer-runs-out-of-process`
- [ ] T3 — fixtures b451 (four-arm discipline; original Rust, never pasted source)
- [ ] T4 — gates (lib + clippy × postures + retrieval floors + fmt); score-bench NOT owed (zero clippy_lints delta expected — re-assert)
- [ ] T5 — count pins one-landing (pins_manifest --write + AGENTS/README/.docs heads + health_views)
- [ ] T6 — landing + teardown (`rm -rf .raw/workerd`) + Research 471 status → RECORD

All rules suggestion-only NotBenchable-by-domain (`bench_spec: None`) — the annotation class, Batch-136 precedent; no GOAT cells owed.
