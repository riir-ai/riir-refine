# Plan 497 — Batch 521: the 12-14b delta-sweep staged remainder pool

**Status:** COMPLETE — landed (see the LANDED row in `.distill/001_mining_queue_snapshot.md` for the landing commit hash; verdict session 0545977d r1 AGREE-with-conditions, all discharged; lease folded at the landing)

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

- [x] T0: blobless clones `.raw/b521-tensorfold` @ `fb7791df` (HEAD cbb2e25b, +27 past pin) + `.raw/b521-vllm` @ `edc3932` (HEAD bded28aa, +6); pins resolved as ancestors; every staged quote byte-verified via git show at the cited commit (S1 `64cbf11a`, S2 `52fd096b`, S3 `43c8ef2f`, S4 `84987bf`, S5 `7dbd4e0`); 0 GONE / 0 real drift; anchor corrections transcribed (ladder at model_qk_flags.zig:24-36, guard at model_layer_mlp.zig:135-136, build arms at engines/mlx_tf/build.zig:120/:129-136/:141-147, zeroBuffers INTRODUCED at 43c8ef2f — bf6e200a the DESCENDANT lifetime refinement)
- [x] T0b: dedup re-verified at HEAD by the author lanes (3+ vocabularies per rule); S4 graded B− thin rule (layout); S5 face-or-drop DECIDED (below)
- [x] T2: authoring — kernel_opt `entries_gpu_200.rs` (S1 + S3, both Dispatch) + rust_perf `entries_169.rs` (S2 measurement + S4 layout); registration: kernel mod.rs + goat_g1 census BOTH lists (range 1..=200, names.len 201) + kernel router 1226 + kernel tests chain + the cross-domain rust_perf witness 670; rust_perf mod.rs + tests_02/04/05 chains; health_views line (perf 670 / kernel 1226) + tree 2271; AGENTS ×2 + README ×2 + .docs kernel_opt+rust_perf heads; ALL suggestion-only NotBenchable(-by-platform/-by-domain), no GOAT cells, asserted
- [x] T3: fixtures — kernel `b521_fixtures.rs` 10/10 #[test] debug AND -O; perf `b521_perf_fixtures.rs` main-report family 21/21 printed-PASS checks at debug AND -O (its --test compile exits 0/0 — the main() report IS the harness, no green-zero); defects caught en route: zero-length-buffer routing (kernel), the `as i64` round-trip false premise (perf — same-width as IS bit-preserving, rebuilt to the signed-domain-consumer hazard)
- [x] T4: gates — lib default 4185/0 · rust_perf_bench 4224/0 · kernel 4185/0 · sec 4710/0 · retrieval_precision_regression_gate PASS · clippy -D ×3 CLEAN (4 authoring defects repaired: 2 unnecessary_hashes + 2 doc_markdown) · fmt PASS (my corpus mod.rs formatted; the PRE-EXISTING unpinned examples/rule_rebuild_rescore.rs from the sibling f9778da8 landing healed en-route rustfmt-only, disclosed) · numbering PASS after repairs (the .benchmarks/.highwater 187→188 bump + the legacy ratchet 11→12 re-pin, below) · claim lint clean · dual 0/0/0 · pins_manifest --write (1226/670[494]) + prose agree
- [x] T5: verdict gate session `0545977d-6e3b-4909-92b4-6e31c19f84e5` r1 AGREE with conditions — all discharged (below)
- [x] T6: landing + teardown (this commit)

## Skipped / routed (with reasons)

- [-] S5 the SM107 exact-fp16 oracle branch (vllm `7dbd4e0` #68284, thin/thin) — face-or-drop DECIDED at T0 + verdict r1 condition 2: recorded as a FACE CANDIDATE on the capability family (the B444 axis — entries_gpu_178's mode×capability precision law; entries_88's reference-round is the inverse direction), NOT landed this batch (test-fixture policy, not production fix-space). Route: the next capability-family lane claims it with a fresh T0 read of the vllm test file (tests/kernels/attention/test_minimax_m3.py, the oracle keyed current_platform.is_device_capability(107)).
- License fact-check → `.issues/286_tensorfold_license_mislabels_post_relicense.md` (verdict r1 condition 3): the corpus's MIT-citing tensorfold rows ALL sit at POST-relicense pins (the first-hand ancestry census in the issue — every checked pin descends e3ac0eaad "Apache-2.0 from 0.6.0"); my batch's three cites are Apache-2.0 first-hand at the pin; the repair sweep is routed to the issue, not this pass.
- Numbering ratchet 11→12 re-pinned UP with the reason (the .issues/279 blind re-file pair — 279_b499_metal_cell_tracked_unblock b30884f2 × 279_i274_reopen_shape_free_rescoring 5ac99080, both removed, the 245/232 class) + the `.benchmarks/.highwater` 187→188 bump (the i274 allocation f9778da8 landed without its bump) — the verdict r1 condition 4 route executed as repairs; the re-pin row in katgpt-rs `number_collisions_riir-refine.txt` is the record.

## Verdict

Verdict gate session `0545977d-6e3b-4909-92b4-6e31c19f84e5` r1 **AGREE with conditions** (2026-12-14) — all four discharged at the landing: (1) the S4 duplicate comment line fixed; (2) the S5 `- [-]` row above; (3) issue 286 filed with the ancestry census; (4) the ratchet re-pin + highwater bump landed.
