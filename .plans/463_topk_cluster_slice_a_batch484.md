# Plan 463: Batch 484 — the top-k cluster slice A of the 11-13 delta-sweep pool

**Status:** open — claim pushed pre-T0; slice A = uzu f271cdf → llamacpp 57d0482 → tensorfold 6a62797e + the tie/NaN face clusters
**Claimed:** katgpt-rs-d5@amo, 1796959200, expires 2026-12-12T16:00Z
**Pool:** `.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 11-13 delta sweep" (zed-d2d18aff-c2@m3, 2026-11-13) — kernel_opt 21 + rust_perf 4 + sec 3; queue re-derivation + lead-row T0 receipt at the snapshot head (zed-t0-prep@amo, 2026-12-10)
**Nominal batch:** 484 (482 = client_rust landed, 483 = flint landed)
**Dedup posture:** dedup-at-mining binds; the gpu_20 radix rider family (B107/111/115/251/427) is CITED, never re-owned; Issue-940 tie-rule-pinning is the doctrine the tie cluster corroborates

## Tasks

- [ ] T0' clone the three slice sources at lead pins (blobless/shallow, ephemeral `.raw/`): uzu `f271cdfc3e0fd63edef0842779029550191763ad` (T0 receipt done — re-verify the staged quotes at the re-clone), llamacpp `57d0482` (#31084), tensorfold `6a62797e`; read each body in full; byte-verify every quote per row (T0 receipt law: the receipt is provenance, the re-clone binds)
- [ ] T0b face-host reads: the tie-rule pair (tensorfold `71db94b9` lane-level-highest + `b9adcc3b` group-level-lowest — already in-row) and the NaN-at-selection cluster (llamacpp `10d4846`, tensorfold `80e0fd72`, vllm `0f0b352d`, wgpu `4fe54b0`, CONTRAST cubecl `02fb15a` keep-NaN) — GitHub API commit bodies + live owner-host greps; keep-vs-sanitize split is decision content
- [ ] T1 dedup re-verification at landing HEAD: (a) uzu radix vs gpu_20 packed-key riders — the distinct claim is two-pass 8-bit byte-histogram + in-kernel tie-column contract + single-dispatch k≤512 regime (cite gpu_20 family in-rule); (b) llamacpp deterministic scan-rank vs the Issue-940 determinism law + the corpus's atomic-compaction space (deterministic-tie-compaction unowned — re-grep at 3+ vocabularies); (c) tensorfold block-bounded top-k prune vs B243 block-skip (dispatch domain) + gpu_51/B323 persistent-topk + B374 exact-lower-bound-prune (shader); (d) group-limited-topk unowned re-grep
- [ ] T2 author R1 `radix-topk-single-dispatch-two-pass-byte-histogram` (kernel_opt, next entries_gpu_ id) + ORIGINAL Rust CPU-twin fixture (transcription law): one pass per row-group, two 8-bit histogram passes find the exact k-th, ties-to-lowest-index pinned per Issue-940, k bounded; the declining-frequency caveat in-rule per the T0 receipt
- [ ] T2 author R2 `deterministic-scan-tie-rank-replaces-atomic-compaction` + fixture: count-above/tied in contiguous chunks, rank via an ordered scan, write each kept element exactly once in column order — byte-identical across runs; the anti-regime (the atomic version is faster when determinism is not required) in-rule
- [ ] T2 author R3 `block-bounded-topk-prune-max-vs-kth-vector-compare` + fixture: skip a whole block on one max-vs-kth compare; NON-FINITE CHECK PRESERVED in skipped blocks (the law's own clause — the correctness half is load-bearing, not optional)
- [ ] T3 bench adjudication per rule at authoring: benchable-shaped rules get a pre-registered CPU-twin cell (the corpus validator prices ns/iter + allocs; GPU-only laws with no Rust-modeled decision content are graded NotBenchable-by-platform honestly, never rigged); demote clauses armed; bench_preflight PROVENANCE on any timing row; quiet/low-load window per the Plan-337 law (amo at load 18.4 — cells route to bmo via rig run when the box is busy)
- [ ] T4 count-neutral faces on their OWNERS: tie-rule-pinning pair → the Issue-940 hosts (gpu_20 rider notes + the determinism doc) — each site pins its own tie rule, never a global; NaN-at-selection keep-vs-sanitize → sec Numerics family (softmax_collapse host) + the B352 wide-reduction host; only faces whose owner is re-read live land, never invented
- [ ] T5 standing gates: fixtures standalone debug AND -O; `cargo test --lib` green; clippy −D ×3 postures (default / no-default / the batch posture); retrieval floors — `cargo test --lib --features latent_retrieval retrieval_` at the DEFAULT posture + pins_manifest floors; `py scripts/pins_manifest.py --write` (corpus moved); count web one-landing (AGENTS + README + `.docs/11_domains/` + health_views + the corpus pins + the kernel-side witness)
- [ ] T6 research note (next `.research/` number) → DISTILLED/RECORD; AGENTS.md rust_perf/kernel_opt/sec counts bumped in the same landing; snapshot LANDED row + lease fold (RESHAPE the claim line to `**Lease closed:**`)
- [ ] T7 batch verdict gate (request_verdict negotiation, verdict recorded in the landing commit) + numbering gate (`py ../katgpt-rs/scripts/numbering_gate.py .`) + commit/push + teardown (`.raw/` clones rm'd, /tmp scratch removed, df reported)

## Laws carried

- NOTHING INVENTED — every quote at the pin; ORIGINAL Rust fixtures only (transcription law).
- The receipts bind: the 11-13 rows are staging-grade, T0 re-verification at THIS lane binds; the T0 receipt (snapshot head) did uzu's read but the re-clone re-verifies.
- Dedup-at-mining: zero-owner proofs re-grepped at landing HEAD at 3+ vocabularies; kinship cited in-rule both directions.
- Batch discipline: plan-first (this file), claim-first (pushed pre-T0), commit+push at landing, `Session:` line in the commit body.
