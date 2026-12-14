# Plan 497 — Batch 521: the 12-14b delta-sweep staged remainder pool

**Status:** IN PROGRESS — claimed 2026-12-14T04:4xZ by zed-3ed34f39@amo

**Claimed:** zed-3ed34f39@amo, 1797223418, expires 2026-12-16T04:43:38+00:00

The 12-14b sweep's remainder after Batch 520 took the five strongest rows: S1–S5 staged
UNCLAIMED in the snapshot addendum ("Staged for the NEXT lane"). The queue head was left
unclaimed by the boundary-1102nd finding (the "B519 sibling-owned" premise went stale;
no live mining lane exists — this amo lane is the next quiet lane). Sources: tensorfold
(S1–S3) + vllm (S4–S5), pins `fb7791df` / `edc3932` per the 12-14b sweep's own Pins-after.

**Posture:** zero-cargo until gates — amo runs one managed EXCLUSIVE job (c304a318, the
i1316 T4 latency-gated gate, attempt 3); T0 + authoring are read/write-only, the batch's
cargo gates route via `agent-mail rig run --shared --est` (queues behind the exclusive
job instead of racing it — a latency-gated gate false-fails under load, the Plan-337
discipline applied at the managed-job boundary). No GPU. Census 1-active-excl-self < cap 3.

## Scope (from the staged rows; re-graded at T0)

- S1 `simd-group-ownership-k-partition-roots` (kernel_opt candidate, B−, tensorfold `64cbf11a` mlx_tf) — rows own their SIMD groups (slice [[simdgroup_index_in_threadgroup]]), the K-partition ladder {SK=1/8/4 per projection class}, scratch sized by moeScratch() from routed-slot bounds, the 512-expert bucket-table guard, the SEPARATE prefill-library compile isolation. Dedup at stage: SK-ladder kin = entries_gpu_119 + gpu_78 (admission-by-shape) — the row-owns-simdgroup binding + 512-table guard unowned.
- S2 `tune-knob-enrollment-carries-exactness-evidence` (measurement-honesty candidate, B−, tensorfold `52fd096b`) — a default-off switch enrolled in a tuner catalog arrives WITH its exactness evidence: (a) reviewed-switch-table class identity + (b) a forced-path row proving the switched path EQUALS the default; catalog invariants keep the class honest. Dedup: the env-law family (gpu_192) owns DEMOTE/refuse spellings — THIS the tuner-catalog admission discipline → rust_perf measurement lane.
- S3 `batched-device-zero-single-command-buffer` (kernel_opt Dispatch candidate, C+, tensorfold `43c8ef2f` atom) — clear device-local recurrent state in ONE command buffer via fill (the batched submission), fallback admission per-buffer (alignment + availability + the odd-length filter). The LIFETIME half landed as B520 R1; THIS the dispatch half only.
- S4 `u64-bit-view-address-table` (thin rust_perf candidate, vllm `84987bf` #73558) — addresses may exceed INT64_MAX; store bits in a uint64 view for the kernel's signed table — bits cross, never a value cast. Kin gpu_149 (compose).
- S5 the SM107 exact-fp16 oracle branch (thin/thin, vllm `7dbd4e0` #68284) — a parity oracle's reference path follows the HARDWARE's precision contract per capability. Thin — face-or-drop at T0 (B444 capability family / entries_88 reference-round family).

## Tasks

- [ ] T0: blobless clones `.raw/b521-tensorfold` @ `fb7791df` + `.raw/b521-vllm` @ `edc3932`; pins verified; every staged quote byte-verified via git show at the cited commit (S1 `64cbf11a`, S2 `52fd096b`, S3 `43c8ef2f`, S4 `84987bf`, S5 `7dbd4e0`); drift/gone verdicts per row
- [ ] T0b: T1 dedup re-verification at landing HEAD (3+ vocabularies, the staged rows' own dedup notes re-run); S4/S5 rule-vs-face-or-drop adjudication
- [ ] T2: authoring — kernel_opt `entries_gpu_200.rs` (S1 + S3) + rust_perf `entries_169.rs` (S2 + S4-if-rule); registration: kernel mod.rs (mod decl + extend) + goat_g1 census (expected_corpus_files + per_file_entries, the BOTH-LISTS law) + router count + tests.rs chain + health_views; rust_perf mod.rs + tests chain + router + health_views the same shape; ALL suggestion-only NotBenchable(-by-platform/-by-domain) decision content, no GOAT cells expected (asserted)
- [ ] T3: fixtures `b521_kernel` + `b521_perf` — standalone rustc `-D warnings` debug AND `-C opt-level=3`, original models only, zero source text
- [ ] T4: gates — lib default + domain postures (kernel, rust_perf_bench) · retrieval floors 30/0 · clippy `-D` ×3 (default + no-default + domain) · fmt gate · numbering gate + claim lint · dual_allocation 0/0/0 · pins_manifest --write + prose agree · count web one-landing (AGENTS ×2, README ×2, .docs ×2, health_views line+tree, router, tests chains) — cargo gates via `agent-mail rig run --shared --est` while the exclusive job holds amo
- [ ] T5: verdict gate (delegated Claude verdict lane) BEFORE landing
- [ ] T6: landing commit (LANDED row at the queue-state top + plan status + lease folded) + teardown (`.raw/b521-*` + `/tmp/b521*`)
