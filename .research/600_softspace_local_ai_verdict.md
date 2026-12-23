# 600 — softspace-local-ai Distill Verdict (D4 lattice KV pack, involutory XOR undo, io_uring fixed buffers)

**Status:** DISTILLED — pending owner decision (batch plan `594_softspace_local_ai_mining_batch.md` filed same commit; corpus untouched until the batch lands)

## Source

- `github.com/libdense/softspace-local-ai` @ `7c6ca829d8a188dabbc7380e729c5c8f4c10b011`, **Apache-2.0**, 2 commits (drop-and-publish), pseudonymous "aquarius lab / merlin numa"; Zenodo preprint v1.0.0 (8 pp) is the repo's own monograph (`paper/SOFTSPACE_LOCAL_AI_PREPRINT.md` in-tree). Companion repo `libdense/hyperfactored-ipr` cited but not read.
- Inspected 2026-12-23, zed@amo. Clone `.raw/softspace-local-ai` deleted at filing; re-clone at the pinned sha if any quote needs re-verification.
- **Provenance caveats (read before trusting anything):** the marketing wrapper is heavy AI-slop — the paper's own epigraph is *"May I remind you again this is a dream, and in dreams you can do anything you darn please"*; headline claims (1-trillion-token O(1) context in 56.88 MiB; a 2.8T-param model on an RTX 3070 at ~94% cosine folding; 1M code audits in 45.9 ms; "0.79 ns universal 2^64 safety proofs") are **self-reported receipts, never independently reproduced here**; nothing was built or run this session. Every grade below rests ONLY on the code read. The model names it rides (`qwen4-35b-a3b`, `deepseek-v4.1-flash`) are real in-world models (anemll B598, TensorFold entries_21) — the repo leverages them without demonstrating them.

## What is real (code-read verified)

1. **D4 dual-shell lattice KV packer** — `engines/qwen4_1t/kv_cavity_o1.cuh:129-230` (1807-line file, group-32 Q4_0 pages + opt-in FWHT-4 → D4 arm, 36 KiB/page layout shared by both). `sm_opt_ag01_nearest_d4` = textbook Conway-Sloane nearest-lattice-point (round each coordinate; if the sum is odd, nudge the worst-gap coordinate ±1). `kv_o1_clamp_d4_i4` = parity-preserving clamp with exact-L2 delta repair. `kv_o1_pack_d4_coset` = **dual-shell**: quantize at 2× pre-scale (0.5 step) and at 1× (1.0 step), keep the lower-MSE shell in bit 15, pack 4 coords into exact 16 bits = **4.0 bits/elem with zero LUTs**; the 4th nibble's LSB is dropped and recovered as `(u0^u1^u2)&1` — algebraically exact on the even-parity lattice (sum(q_i+8) ≡ 0 mod 2). Unpack is branch-light arithmetic.
2. **Involutory XOR undo** — `engines/qwen4_1t/hwm1_n2_mlora.cuh:141-145,406-513`: `kernel_mlora_n5_xor_u32` (payload ^= delta) + `unmount_n5_xor` re-applies the same delta (`A^B^B==A`), verified `memcmp==0`; Lean `qwen4_n5_xor_kv_rewind_exact` proves the involution. **C1 disclosure (reviewer condition):** at this pin the MOUNT side is a full-copy `cudaMemcpy` of the payload as the delta "against a zero base" (`:488`), and `d_xor_backup` is allocated FULL-SIZE — the tree witnesses the unmount-XOR half + the degenerate delta≈base instance (which is the rule's own named anti-regime), never an O(delta) mount into a live base. The two-regime below is the DISTILLED GENERALIZATION, not a demonstrated mechanism.
3. **io_uring registered fixed buffers** — `engines/jolt_dsv41/dsv41_iouring_merlin.c:113-180`: 4×1 MiB `posix_memalign` slabs registered via `IORING_REGISTER_BUFFERS`, deliberately sized under the default 8 MiB `RLIMIT_MEMLOCK` so `IORING_OP_READ_FIXED` succeeds unprivileged (0 page-pinning per I/O), with a graceful plain-`READ` fallback.
4. Also real but DROPPED as rules (see table): wrap-sound tnum known-bits (transcribed Linux-BPF tnum + CGO'22 — upstream-covered; their own ref 5), H32-Q3 Lloyd-Max bitplanes (textbook), sheaf-ipr/eqsat/o(changed) incremental seal (ambient; incremental-computation family owned by the ajika batches B365/366). The Lean modules (`lean/`, 21 files) contain NO `sorry` terms (grep: 8 hits, all doc-comments) but prove only small packing/bijection identities — honest, shallow.

## Published prior-art class (fetched live 2026-12-23)

KV-cache **vector quantization is a published family** — KVQuant (arXiv:2401.18079, NeurIPS'24), CommVQ (arXiv:2506.18879, Apple), VQLLM residual VQ (ENLSP-IV'24), vLLM RFC #75463 "VecInfer" (framing: vLLM's sub-FP8 KV options "are all scalar quantizers"; VQ is the challenger class), QuIP# (E8 lattice, weights), AQLM (additive VQ). The D4 rule is an **instance of a published class** — corpus-admissible decision content; class lineage carried here; **no newness or outbound-PR claim is made** (the source is C11/CUDA; decision content only).

## Verdict

**YES B− corpus** (2 rules + 1 platform-locked candidate + faces) · **lane intel MODERATE** · **product coverage YES** (seeds the lattice-VQ family at 0 + io_uring family 1→2) · **procedure NO**. Yield after ~50% coordinator falsification: **1-2 rules**. Verdict gate: fallback path — native sub-agent reviewer session `4677fdf5-6ff1-4e9f-8866-09ade17c4918`, **AGREE r1** with 4 conditions (C1-C4) all folded below; default `request_verdict` backend unavailable this session (Claude CLI missing — recorded per the reviewer-unavailable protocol, an equal verdict never a weaker one).

### Ranked candidates

| # | pattern | file @ pin | grade | upstream |
|---|---|---|---|---|
| 1 | `kv-4d-lattice-d4-dualshell-pack` — nearest-D4 + parity repair + dual-shell 4.0 bits/elem | kv_cavity_o1.cuh:129-230 | BENCHABLE-shaped lead (kernel_opt) | origin = this repo (textbook Conway-Sloane upstream); decision content only |
| 2 | `involutory-xor-overlay-undo` — mount/unmount as XOR-delta involution, composable overlays | hwm1_n2_mlora.cuh:141-145,406-513 (C1: cite the kernel + `unmount_n5_xor` ONLY) | BENCHABLE-shaped (rust_perf concurrency/allocation); B−/C+ on its own per reviewer note | absent as a mechanism; origin repo |
| 3 | `iouring-registered-fixed-buffers-unprivileged` | dsv41_iouring_merlin.c:113-180 | decision content, **NotBenchable-by-platform (Linux)** — B446 precedent | absent; origin repo |
| — | tnum known-bits | abstract_n3a_ipr.h | DROP — upstream-covered (BPF tnum + CGO'22) | covered |
| — | H32-Q3 Lloyd-Max bitplanes | kimi_k31_h32_lattice_codec.h | DROP — textbook scalar quant | covered |
| — | sheaf-ipr / eqsat / o(changed) seal | coprocessor/* | DROP — ambient; ajika family owns incremental-computation | covered |

Faces (count-neutral, compose on owners): FWHT-4 pre-rotate-before-quant → `pre-rotate-once-exploit-orthogonality` (entries_gpu_177 — exact id per C3); branchless `spread3` Skilling-Hilbert → Morton part1By2 family (B458); ARX-MAC32 homemade-MAC shape → sec anti-pattern candidate at authoring only.

### Dedup evidence (live greps this session, both vocabularies)

- Lattice/VQ: `lattice|voronoi|E8|vector-quant|codebook` over `src/domains/` — zero RULE owners; all "lattice" hits are other senses (fixed-point integer lattice entries_137; beam-search lattice entries_12; dataflow lattice entries_120; latticed_mesh shader). **C2 (reviewer condition): the D4 rule's in-rule adjudication must name `codebook-nearest-midpoint-rank-branch-free` (entries_gpu_137, B304) — the corpus's quant-side nearest-neighbor classification rule; compose-never-merge (1-D codebook rank vs 4-D even-parity coset pack).** Quant anti-regime owners exist: mxfp4 (gpu_147), Q1_0 bit-serial (gpu_96), prism min-max (gpu_173), fp8-block (gpu_178).
- XOR undo: `involutory|xor-rollback|A ^ B ^ B|delta-undo` — zero owners. Adjacent genera, cited not owners: `lazy-rollback-journaled-window-replay` (gpu_152 — the journal+replay pole; XOR is the involutory pole), `capacity-gated-exact-undo-loud-degrade` (availability axis vs mechanism axis), `append-cache-rewind-overwrite-in-place` (pointer rollback), `chunk-boundary-state-checkpoint-bitwise-backward` (training checkpoints), `rollback-snapshot-covers-all-mutable-state`, `mtp-ring-rebase-covers-rollback-window`.
- io_uring: family = 1 rule (`sq-overflow-lane-drains-before-next-submit`, rust_perf entries_136, Linux-NotBenchable annotation); `IORING_REGISTER_BUFFERS|READ_FIXED|fixed_buf` — zero rule owners (entries_42's "read_fixed" is a fixture helper, not io_uring).

### Regime conditions + pre-registered gates (the batch's proof path; ungoat law binds)

1. **D4 rule**: regime = 4-elem groups (head_dim % 4), MSE-bound decode attention, bounded per-group ranges + group scale; anti-regime = dim<4 groups, outlier-heavy per-channel rows, trellis/spectral codecs. **C4 (reviewer condition): dual-shell encode evaluates BOTH shells (~2× scalar Q4_0 encode cost) — carry the encode-amortization premise explicitly (KV is write-once/read-many) and add an encode-cost leg to the G2 cell.** Gates: G1 pack∘unpack round-trip bit-exact on the packed domain + exhaustive small-domain parity check; G2 MSE-vs-rate D4-dual-shell vs scalar Q4_0 at the SAME 4 bits on synthetic KV-like (post-RoPE-distribution) fixtures, deterministic, interleaved arms — the source's claimed 1.964× MSE reduction lives only in their paper and is **never cited as evidence**; falsifier: no win at same rate on our fixtures → demote at landing.
2. **XOR rule**: two-regime honestly framed — delta ≪ base ⇒ mount AND unmount O(delta) (checkpoint restore is O(base)); N composable overlays on one shared base ⇒ O(base+Σδ) vs O(N×base); undo order-independent + `memcmp==0` verification; single overlay with delta≈base ⇒ memcpy checkpoint wins (XOR = 2R+1W vs memcpy 1R+1W — the disclosed anti-regime, which is also what the source's own code demonstrates). Fixture: bytes-touched + op-count axes, deterministic.
3. **io_uring rule**: decision-content fixture, Linux-locked annotation (no io_uring on macOS), B446 precedent for the annotation class.

### Lane intel (MODERATE; live-state verified this session)

- **riir-infer KV quant family**: Q8KV FOSCAR lane (riir-infer Issue 1211, T3 closed PASS; the family's law "bandwidth-governed, not ALU-governed" pinned at Bench 1211), lossy-KV **per-family conditional retention** promotion law (riir-infer AGENTS.md), the FP8-KV retention datum recorded 2026-12-23 (riir-refine `.distill/001` picom-codenv row @ `2da72d64`: FP8 KV suite −0.6% vs BF16). The D4/FWHT-4 VQ@4bit class is the **published challenger to scalar KV quant** (vLLM RFC #75463's own framing) — an UNMEASURED challenger arm for the Q8KV lane's quality/retention axis. Any lane work filed from this mapping routes to **riir-infer** (substrate owns KV quant), never katgpt-rs. NOT transferable, each with its reason: their tok/s (RTX 3070 self-reported, unbuildable-scale claims), the 1T-o(1)-cavity architecture (no league lane exists for trillion-token context), Kimi 13.45× folding at 94% cosine (quality-destroying — our retention gates would refuse it; recorded as measured-negative-class by our bars, never asserted).
- **Specdec**: exact XOR rollback for rejected drafts = lane-note only (riir-infer MTP lanes closed negative on acceptance rate, never on rollback cost).
- **Decision family rows**: refine = this distill lane. rethink / instinct / reflex = no mapping (the source is inference-substrate; ESC/seat/arena surfaces untouched — nothing in the tree touches decision serving).
- **Product coverage**: lattice-VQ quant family 0 → seeds it (follow-up pool: QuIP#, AQLM, CommVQ, VQLLM, KVQuant); io_uring family 1 → 2 (pool: tokio-uring, monoio, glommio). Coverage never inflates the grade; the pools live in the batch plan.
- **Procedure**: NO — `scripts/verify_all.py` (7 gates) is repo-verification machinery; our gate culture (ci_feature_guard / bench_preflight / calibration-gate) owns the trigger; no SKILL.md.

## Queue slot

Batch plan `594_softspace_local_ai_mining_batch.md` (same commit): dedup re-verification → 3 entries + faces → gates → count pins → research note update → docs/AGENTS/queue updates → commit+push. Lead with rule 1 (D4 pack).
