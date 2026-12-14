# Plan 496 — Batch 520: the 12-14b delta-sweep staged pool

**Status:** LANDED (claimed 2026-12-14T02:4xZ, landed 2026-12-14T03:4xZ by zed-6d5c806e@m3; lease discharged at the landing; verdict session recorded at the landing commit)

The 12-14b sweep (window 2026-12-14T01:40Z → 02:35Z, run by the B520 lane itself on m3
post-`ab4759a25`; census 2-active < cap throughout, zero GPU) found exactly two movers:
tensorfold ×10 (01:45Z..02:13Z) and vllm ×5 (02:08Z..02:31Z); llamacpp + bevy proven
zero at their tips (`0f8f3d7b` 23:54Z / `32cacb4b` 00:22Z, both PRE-window-open, depth
fallbacks verified both directions — the server-4 shallow-since class); 4 tip-zeros
byte-match (mlx `afac18fc` / wgpu `f872ef5` / uzu `ece22497` / splash `2589261f`);
lithos + cubecl ls-remote auth-prompted this pass (the renamed-org/rate class, disclosed,
not looped; last known pins lithos `6653b7d` / cubecl `72de2c76`).

## Landed

- [x] R1 sec `submission-outcome-unknown-retains-operands-until-confirmed` (tensorfold `bf6e200a` + `e11f73b6`) — the DMA-ownership law: reserve BEFORE queue work (allocation failure precedes any submission), record on success OR unknown outcome, defer free until confirmed, destroy-once
- [x] R2 sec `recv-retries-after-readiness-consumed-by-correlator` (vllm `2af61a3` #74104) — POLLIN readiness can be consumed between the poll and the recv by an internal stale-reply discard; recv retries the typed transient, the deadline bounds the loop
- [x] R3 rust_perf `pinned-double-buffer-overlaps-copy-with-hash` (vllm `edc3932` #70719) — digest pipeline streams through TWO pinned staging buffers (copy chunk i+1 while hashing chunk i on a side stream), chunk = min(cap, largest contiguous nbytes), per-worker stream/buffer locality, sync fallback warning-once, digest == serial
- [x] R4 rust_perf `encoder-constant-table-dedup-verifies-bytes` (tensorfold `43c8ef2f`) — push-constant elision on unchanged slots + uniform dedup by hash-LOCATE + byte-VERIFY (the hash only locates, bytes re-compared), invalidated on ring wraparound + encoder end
- [x] R5 rust_perf `padded-extent-bound-checked-before-partition` (tensorfold `48e866eb`) — the globally padded extent must fit u32 BEFORE tiles/shard endpoints; planner computes in u64 ("needs a 33rd bit until the padding is trimmed"); typed refuse `rows > maxInt(u32) − (align−1)`
- [x] Fixtures `b520_sec` (R1+R2) + `b520_perf` (R3+R4+R5) — standalone rustc debug AND -O, exit 0
- [x] Staged rows for the NEXT lane (in the snapshot addendum): K-partition SIMD-ownership roots (64cbf11a), the tune-catalog enrollment law (52fd096b), the batched vkCmdFillBuffer zero (43c8ef2f atom), the uint64-bit-view address table (84987bf #73558), the SM107 exact-fp16 oracle branch (7dbd4e0 #68284, thin), SP-plan K-roots/shard-conservation details
- [x] Gates: lib ×3 postures · clippy `-D` ×3 · fmt · numbering + claim lint + dual-allocation · pins_manifest --write + count web one-landing
- [x] Verdict gate (the delegated verdict lane) + landing commit + lease folded
- [x] Teardown: `.raw/leads1214b` + `/tmp/b520*` at the landing commit

## Skipped (with reasons)

- vllm `b64e9a4` #71208 — CI-only + the repo's own agent-skills docs; zero decision content.
