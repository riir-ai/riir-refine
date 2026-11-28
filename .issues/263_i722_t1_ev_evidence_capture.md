# Issue 263 — i722 T1 slice: the `ev:` landing-evidence capture writer (train 722 is the spec of record)

**Status:** IN IMPLEMENTATION — the T1 slice of riir-train Issue 722 (the design verdict AGREE'd there, 3 rounds, session `d541dc4a`; commits `5c92f2bc7` → `2cd242438` → `aeaa5104e`). **This issue is the refine-side tracking pointer, not a second spec** — the mechanism, constraints, field set, caps, gate pins and posture all live in `../riir-train/.issues/722_i677_successor_store_write_time_freeze.md`; where the two disagree, train 722 wins.

**Claimed:** zed-dc9b67d4@4090, 1796009540, expires 2026-12-01T06:00:00+00:00

## Scope (the T1 slice)

One new module `src/traj_evidence.rs` (behind `latent_retrieval`, beside `traj_store`):

- `ev:{blake3_12(row_key)}:{event_id}` records in the EXISTING `trajectories.kv` — `row_key = traj:{lint_key}:{shape_hash}` (the store's own identity fn), `event_id = blake3(run_id ‖ path ‖ blake3(pre-hunk) ‖ blake3(post-hunk))` (content-addressed, idempotent per run; the full pre-truncation hunk digests drive the id).
- Capture at the post-last-verify-round seam of the `--fix --verify` lane (the `batch_state` derivation in the heal bin — per-edit kept/reverted already computed there); hunks from the lane's own applied-edit record: original-coordinates pre-side (inverse-mapped through earlier passes' splices) + final-coordinates post-side (the existing forward `map_through_splices` chain) — never from diffing the final file; `shared_with` + `disclosed` for genuine overlaps (cross-pass nested edits).
- Fields per train 722: repo identity (origin remote, toplevel fallback), branch + HEAD at write, `pre_blob_digest` vs `head_blob_digest` (blake3 of the pre-run file bytes vs `git cat-file blob HEAD:<rel>` — the clean/dirty bit; unreadable HEAD ⇒ dirty, disclosed), outcome kind (`kept`/`reverted` wired; `declined` enum variant present, its seam is the decline path — not wired this slice, disclosed), byte-capped hunks (≤ 4 KiB/side; context-first shedding, then whole-line truncation with `truncated` + full digests retained).
- Caps per (row, kind): first `EV_KEEP_FIRST` (16) kept outright by capture sequence + a deterministic no-RNG bottom-K-by-event-id-hash reservoir of `EV_RESERVOIR` (16) over the rest; eviction deletes only over-cap records (refine stays the store's single writer; `traj:`/`learn:`/`corpus:`/`scorerun:` never touched).
- Posture: rides `latent_retrieval` (already in the release set — the fleet binary writes `ev:`), demote `RIIR_REFINE_TRAJ_EVIDENCE=0` (the exact literal; anything else is on).
- Golden gates (module tests): event-id determinism/idempotence, byte-cap truncation, inverse-span mapping (pure shift / inside-replacement clamp / spanning), hunk context bounds, overlap grouping, first-K + reservoir eviction determinism, per-kind cap isolation, write-once divergence refusal, capture-off demote parse, JSON round-trip, and a store-level gate asserting `scan_prefix(b"traj:")` is untouched by evidence writes.

## Non-goals this slice

- T2 (the train builder's `ev:` arm + the train-owned `.i722/verdicts.jsonl` verdict ledger) — train-side, next slice.
- T3/T4 (the fresh-window gate cell; the 677 T2 unblock) — window-time-gated, train-owned.
- The `declined` outcome seam (the decline path's capture) — enum + doc support only.

## Tasks

- [x] T0 design verdict — CLOSED AGREE at train 722 (3 rounds; the falsifier never fired).
- [ ] T1 the capture writer + gates + seam wiring (this issue's implementation; the acceptance gates are the module tests above + the T1 pins recorded in train 722: byte cap 4096, KEEP_FIRST 16, RESERVOIR 16, context 3 lines, format version 1).
