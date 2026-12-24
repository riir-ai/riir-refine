# 594 — softspace-local-ai mining batch (D4 lattice KV pack · involutory XOR undo · io_uring fixed buffers)

- [x] Batch open (2026-12-23). Verdict: YES B− corpus, lane intel MODERATE, coverage YES, procedure NO — research note `.research/600_softspace_local_ai_verdict.md`, gate session `4677fdf5-6ff1-4e9f-8866-09ade17c4918` (AGREE r1, fallback sub-agent reviewer path; conditions C1-C4 folded there and here).
- Source: `libdense/softspace-local-ai` @ `7c6ca829d8a188dabbc7380e729c5c8f4c10b011` (Apache-2.0). Clone deleted at filing; RE-CLONE at the pin before authoring (stale `.raw` = untrusted). Expected yield: **1-2 rules** (coordinator falsification ~50% assumed).

## Phase 1 — re-verification (before any corpus edit)
- [x] Re-clone `.raw/softspace-local-ai` at `7c6ca829d8a188dabbc7380e729c5c8f4c10b011`; re-verify HEAD + license.
- [x] Re-run dedup greps at landing HEAD (both vocabularies; corpus may have moved since 2026-12-23): lattice/VQ (`lattice|voronoi|vector-quant|nearest-lattice` — expect zero owners; MUST cite `codebook-nearest-midpoint-rank-branch-free` entries_gpu_137 as the adjacent-genus adjudication, C2), XOR undo (`involutory|xor-rollback|A ^ B ^ B` — expect zero), io_uring (`IORING_REGISTER_BUFFERS|READ_FIXED|fixed_buf` — expect zero; family owner `sq-overflow-lane-drains-before-next-submit` entries_136).
- [x] Re-read the three mechanism files at the pin: `engines/qwen4_1t/kv_cavity_o1.cuh:129-230`, `engines/qwen4_1t/hwm1_n2_mlora.cuh:141-145+406-513`, `engines/jolt_dsv41/dsv41_iouring_merlin.c:113-180`. Any moved line = update the cites or drop the row.

## Phase 2 — entry authoring (3 rules max; drops stay dropped)
- [x] **R1 `kv-4d-lattice-d4-dualshell-pack`** (kernel_opt, arithmetic/quant): nearest-D4 (round + worst-gap parity repair) + dual-shell 2×/1×-step pack, exact 16 bits = 4.0 bits/elem, 4th parity recovered `(u0^u1^u2)&1`. Regime: 4-elem groups, MSE-bound decode attention, bounded ranges + group scale. Anti-regime: dim<4, outlier-heavy per-channel rows, trellis/spectral codecs. **C2: adjudicate vs `codebook-nearest-midpoint-rank-branch-free` (compose-never-merge, 1-D rank vs 4-D coset pack). C4: name the dual-shell encode cost (~2× scalar encode; amortized on write-once/read-many KV).** Faces folded in-rule: FWHT-4 pre-rotate → `pre-rotate-once-exploit-orthogonality` (entries_gpu_177, exact id per C3); branchless spread3 → Morton part1By2 family (B458).
- [x] **R2 `involutory-xor-overlay-undo`** (rust_perf, concurrency/allocation): mount/unmount as XOR-delta involution, composable overlays on a shared base. **C1: cite ONLY the unmount-XOR half (`kernel_mlora_n5_xor_u32` + `unmount_n5_xor`) — the source's mount is a full-copy against a zero base with O(base) storage; present the delta≪base / N-overlay two-regime as the distilled generalization, never as a demonstrated mechanism; carry the zero-base + O(base)-storage disclosure in-rule.** Two-regime honest: delta≈base single overlay ⇒ memcpy checkpoint wins (XOR 2R+1W vs memcpy 1R+1W). Adjacent genera cited-not-owners: `lazy-rollback-journaled-window-replay` (journal pole), `capacity-gated-exact-undo-loud-degrade` (availability axis), `append-cache-rewind-overwrite-in-place`, `chunk-boundary-state-checkpoint-bitwise-backward`, `mtp-ring-rebase-covers-rollback-window`.
- [x] **R3 `iouring-registered-fixed-buffers-unprivileged`** (rust_perf io): registered ≤RLIMIT_MEMLOCK fixed slabs + `READ_FIXED`, 0 per-I/O page pinning; **NotBenchable-by-platform (Linux)** decision content, B446 annotation precedent; io_uring family member 2 (coverage: pool = tokio-uring, monoio, glommio).
- [x] Fixtures: ORIGINAL minimal Rust reproductions (never paste source); all three standalone-compiled AND executed debug AND -O before entry.

## Phase 3 — gates (the proof path; ungoat binds)
- [x] R1 G1: pack∘unpack round-trip bit-exact on the packed domain + exhaustive small-domain parity check (clamped range, even-parity set).
- [x] R1 G2: MSE-vs-rate, D4-dual-shell vs scalar Q4_0 at the SAME 4 bits on synthetic KV-like fixtures (post-RoPE-distribution rows), deterministic interleaved arms + an ENCODE-COST leg (C4). The source's 1.964× claim is NEVER cited as evidence. Falsifier: no same-rate win on our fixtures → demote at landing (grade struck, tier Withdrawn, queue line updated same commit).
- [x] R2 G2: bytes-touched + op-count axes, deterministic interleaved arms; the delta≈base arm EXPECTED to favor memcpy (disclosed, not hidden).
- [x] R3: decision-content fixture only; Linux-locked annotation; no timing claim.
- [x] Corpus count pins + `py scripts/pins_manifest.py --write` if counts moved; retrieval floors re-measured (31/0 HELD both lanes, no re-pin); score-bench NOT appended (zero clippy_lints delta, outside FIXABLE_RULES — verified per the B607/B609 precedent).

## Phase 4 — recording
- [x] Research note `.research/600` status line updated (DISTILLED → LANDED/DONE with the batch ref + landing numbers).
- [x] AGENTS.md rule counts + queue snapshot line updated in the same commit; `docs:`/`feat:` on `develop`; Session line.
- [x] Lane-intel handoff: file the KV-VQ challenger lane note to **riir-infer** (landed as issue 1366 — renumbered from 1364 at landing, the number was independently allocated upstream, first-allocation wins; push `9f6cd7a5`) (Q8KV family context; per-family retention law; FP8-KV datum pointer) — a sibling `docs:`/issue, never a code edit from this repo.
- [x] `rm -rf .raw/softspace-local-ai` at the landing commit (cleanup = part of the batch).

## Honest caveats
- Source receipts are self-reported; headline claims (1T context, 2.8T@3070, 0.79 ns proofs) are quarantined — the batch measures, never trusts. Provenance: pseudonymous, 2 commits, AI-slop wrapper; Apache-2.0 transcription is clean (fixtures are ours).
- KV-cache VQ is a published class (KVQuant 2401.18079, CommVQ 2506.18879, VQLLM, vLLM RFC #75463, QuIP#, AQLM) — no newness/PR claims; class lineage in the note.
