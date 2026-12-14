# Research 518 — Batch 519: the 12-14 delta-sweep staged pool

**Status:** DISTILLED — landed (Batch 519 / Plan 495; the snapshot LANDED row is the receipt)

## Shape

The 12-14 delta sweep (window 2026-12-13T22:30Z → 2026-12-14T01:40Z, ~3h after the 12-13d sweep's close pins) ran on m3 post-WP3-gate quiet (load 3.3/16, zero cargo/zero-GPU throughout). Blobless shallow-since clones `.raw/leads1214` — {llamacpp 4, vllm 2, tensorfold 26, bevy 6 non-merge in-window}, every clone honored `--shallow-since` on the FIRST try (oldest floors 15:43-08:00..23:23Z, all ≥ window-open, verified per repo). cubecl's shallow-since hit the reproducible server-4 class → depth-60 fallback whose TIP `72de2c76` reads 2026-12-13T21:41+01:00 = 20:41Z, PRE-window-open → PROVEN ZERO (the tip predates window-open; empty `--since` is genuine — verified both directions). 6 tip-zeros by ls-remote byte-match (mlx `afac18fc` / wgpu `f872ef5` trunk / uzu `ece22497` / splash `2589261f` / lithos `6653b7df` / advisory-db `9af89d8d`).

## The prism anomaly (watch row)

The league fork's master tip READS `5ea87dda` — an AUGUST 2026 upstream point (webgpu argsort/top-k #27538), NOT December fork wip; no new prism-b* scored tag (ladder tops prism-b12368-cefef7c); the scored-opponent pin stands b12368. Master appears rewound/reset vs the 12-13d pin while active league work shows on codex/* branches (`codex/upstream-perf-{cuda,metal,hexagon}`, `codex/sched-host-weight-guard-20261212`, `codex/qdc-upstream-consolidated-20261209`) — cause unknown (reset or league-tip ref move). Watch-only; the perf-rematch charter's owner call.

## Landed (4 rules + 6 faces)

- **RK1 `per-device-capability-kernel-image-split-refuses-unbuildable-width`** (kernel_opt, Dispatch, B+ lead) — llamacpp `3997020` #34190: two translation units = two JIT device images (the enumerated NW 8/16 dpas axis + static_assert); a device builds only its own capability class; the IGC crash building the 16-wide kernels for acm-g10 (DG2 has no 2D block loads — the toolchain CRASHES instead of rejecting) is the crash-vs-reject boundary; the lazy-JIT half: each device's first MoE prefill compiled half the kernels it can never run; the host selector compiles in exactly one image.
- **RP1 `resource-uncharges-before-the-success-reply`** (rust_perf, io, B+) — tensorfold `acd0b6eb`: the DELETE detach uncharges + unlists in the SAME critical section that answers; a 204 that leaves the bytes charged lies to the next reader ("expected 0, found 32", deterministic window, 64× repeat test).
- **RP2 `position-independent-single-row-projection-memo`** (rust_perf, caching, B) — tensorfold `8b234359`: block 0's one-row projections memoized by full token id (≤512); the bit-stability admission REFUSES under `--myelin` ("a reused projection would keep the old kernel's bits"); feature-off byte-identity; the audit diagnostic serializes off the async queue.
- **RP3 `visibility-gated-skip-preserves-its-change-flags`** (rust_perf, complexity, B) — bevy `dd2c413` #26969: the change flags consumed BEFORE the visibility filter; a skipped tick's dirty state evaporates at frame end (the permanent-staleness one-way trap); the first-frame hole (visibility uninitialized) same class; the skip on the work stays.
- Faces (count-neutral): F-GPU-1 gpu_138 ← tf `e361d3b3`+`9654055a` (the HIP grid-z half — the loud-refusal third platform + the per-run decode re-base); F-GPU-2 gpu_01 ← tf `e8c4c48a`+`3f5bc281` #7645 (the smem-tree→butterfly pairing fold, partial[512]→[16], per-warp partial + cross-warp sum, `precise`); F-GPU-3 gpu_150 ← bevy `b039963` #26944 (the prepass-render key — keyed (target, msaa.samples()), the per-consumer config axis); F-RP-1 entries_77 ← llamacpp `0094a78` #34509 (the device-image reuse — host setup > GPU work, grow-only extents, one format per object); F-RP-2 entries_58 ← tf `4841c001` #7490 (the FITQ owner-through-late-startup + one-shot clear); F-SEC-1 sec entries_09 ← tf `fd74f58d` (the dependent-knob-validated-before-disabled-return).

## THE CENSUS EN-RANGE REPAIR 2 (the batch's gate finding)

The goat_g1 expected-file range sat at `1..=196` (names.len == 197, Batch 507's pin) through B511's `entries_gpu_197` and B518's `entries_gpu_198` — BOTH files shipped absent from the census store, the B379/B404 blind-list class twice more. Repaired with entries_gpu_199's join: range `1..=199`, len assert 200, the backfill named in the comment chain. Post-repair census: **344 fixture-bearing rules across 100 files / 344 green / 0 FAIL / 880 parse-only / 1224 store rows, extracted == structural OK, G1 PASS.**

## Gates

lib default 4185/0 · lib rust_perf_bench 4224/0 · lib sec 4710/0 · retrieval floors (Issue-170 lane) 30/0 · clippy `-D` clean (default + sec + no-default) · fmt PASS (0 unpinned; 1 PRE-EXISTING FORMATTED-RECORD finding on b518_sec_fixtures.rs at HEAD, verified NOT this batch's — the B518 lane's residue, disclosed not repaired) · numbering PASS · dual_allocation 0/0/0 · claim lint clean (3 live) · pins_manifest --write (kernel 1224 / rust_perf 665[489 nb] / sec 154) + prose agree · count web one-landing (AGENTS ×2, README ×2, .docs ×2, health_views line+tree 2262, router 1224, tests.rs re-pin rows ×5 + Dispatch category 317 + kernel-side witness, rust_perf witness ×5, annotated pins 621 ×3) · fixtures b519_kernel 6/6 + b519_perf 13/13 standalone rustc `-D warnings` debug AND -O.

## Teardown

`.raw/leads1214` + `/tmp/b519*` + the fixture scratch binaries at the landing commit. NOTHING INVENTED — every quote byte-verified at the pins via `git show`. Session: zed-43d6d10d@m3, epoch 1797212132.
