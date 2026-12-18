# 561 — weird-silicon `03-lop3-net`: LOP3.LUT-compiled gate networks, and the Metal answer

**Status:** LANDED — Batch 557 (kernel_opt entries_gpu_217 + rust_perf entries_190 + the count-neutral face on entries_05/B83; the landing commit is the record; the pre-registered T3 falsifier NOT FIRED — R1 survives at 1.8–2.9× at -O, 4 reads; the Metal G2 POC cell stays OFFERED-not-filed, owner call)

## Source

`github.com/alesha-pro/weird-silicon`, scoped to `03-lop3-net/` — PIN `063d4e43b0018a066648b13bc0c42a55a02f220c` (tip 2026-12-16T21:13+03:00, MIT in-tree). ~2,500 lines: `lop3_net/compiler.py` (864) + `lop3_net/layers.py` (339) read in full this session; `train.py` (406), `benchmark_cpp.cu` (283), `benchmark_and_profile.py` (605), `metrics/`, `sass/` skimmed — re-verify rows at the batch lane's T0. Same author lineage as the twice-distilled maya-inkling (B379) + llm.asm (B436) sources. Verdict gate: delegated-owner session `13e91c04-43ba-49b6-9432-d9ea78ee5cca` — round 1 REVISE (a real dedup miss caught: the bit-slice vocabulary grep missed the rust_perf domain; fixed below), round 2 AGREE, record = round 2.

## What it is

Neural networks (difflogic-class differentiable logic-gate nets — Petersen et al. NeurIPS 2022 "Deep Differentiable Logic Gate Networks" is the credited prior art; the corpus claim below is CORPUS-UNIQUENESS, never literature novelty) compiled DIRECTLY into NVIDIA SM86 `LOP3.LUT` SASS instruction immediates. Trained weights become code: 0 bytes weight VRAM, 0 weight `LDG`, 0 spills, 114.2 KiB I-cache resident (fashion-MNIST, 6,493/7,312 instructions = LOP3.LUT), 7.76–8.73B samples/sec on RTX 3090. Mechanics, verified at the pin:

- The gate relaxation: 8-parameter trilinear over all 256 three-input truth tables, `m = 4a + 2b + c` matching PTX `T_a=0xF0 / T_b=0xCC / T_c=0xAA`; compile-time snap `imm8 |= (θ_m > 0) << m` (layers.py:94-99).
- SWAR bit-slicing: 32 samples packed per uint32, warp-tiled layout with compile-time byte offsets (layers.py:23-45, `pack_bits_swar`) — "Guarantees 100% coalesced 128-byte warp loads AND compile-time constant byte offsets → ZERO IMAD.WIDE pointer arithmetic".
- The vote epilogue: bit-sliced carry-save popcount (full adder = `lop3 imm8=0x96` xor + `0xE8` maj; Wallace/CSA tree, compiler.py:50-110) + bit-parallel argmax (comparator `0xB2`, MUX `0xCA`, compiler.py:247-267) — all 32 samples classify in registers, zero horizontal reduction, zero per-sample branch.
- Measured co-execution (their instruments, self-reported, four non-privileged measurements disclosed incl. the ncu `ERR_NVGPUCTRPERM` block): inference reads 0.0% DRAM BW (SM=100%) vs 26.7–34.7% for cuBLAS FP16 MLPs; an LLM decode stream retains 98.8–100.3% of solo bandwidth beside the LOP3 sidecar vs 62.4–83.2% beside FP16 MLPs. Honest capacity ceiling: ~3.8k gates inside the 128 KiB SM86 I-cache → 2.8–5.3% accuracy gap vs dense FP16 MLPs; fixed-wire, not shift/flip invariant.

## The Metal answer (the owner's ask — grounded in the AGX ISA docs)

Source: dougallj.github.io/applegpu/docs.html (G13/M1 ISA, reverse-engineered, live-fetched this session). The decisive facts:

1. **AGX has `bitop` — a 2-input truth-table op**: a 4-bit `tt` encoding selects among all 16 two-input boolean functions with per-source invert (`result |= ~a&~b / a&~b / ~a&b / a&b` by tt bits). LOP3's 2-input little brother (16 functions vs 256).
2. **No 3-input truth-table op exists** in the documented AGX inventory (iadd/imadd, bfi/bfeil/extr/shlhi/shrhi, asr, bitop, bitrev, native `popcount`, ffs, fmadd float, icmpsel, icmp/fcmp_ballot). No MSL inline-asm — the route is MSL → AIR → AGX through the compiler.
3. **Density**: each learned LUT3 gate decomposes into ~2–3 AGX bitops (xor-of-3 = 2 ops; maj = 3; MUX/comparator 2–3; avg ≈ 2.5 — ESTIMATE from bitop semantics, not a measurement; the AIR→AGX backend may CSE/reassociate literal boolean expressions, so the realized count can land below or differ — the discount stays an estimate until measured).
4. **Residency**: unmeasured on AGX — Apple's instruction-cache size is undocumented and G13 ≠ M5-class silicon; the SM86 3.8k-gate figure does NOT transfer. The G2 cell (below) measures where an unrolled gate kernel hits the i-cache knee, metallib code size as the proxy. (An earlier ~1.5k-gate 2.5x-derived figure was WITHDRAWN at verdict round 1.)
5. **Transfers 1:1**: SWAR bit-slicing (pure AND/OR/XOR/NOT), the bit-sliced CSA popcount (native `popcount` as a cheaper epilogue where a count-for-display suffices), bit-parallel argmax comparators, and the zero-VRAM property — weights-as-code is architecture-independent: on Metal the weights live in the metallib (code, not buffers), so zero weight buffers and the zero-DRAM co-execution property follow the same way.
6. **Specialization route**: `MTLFunctionConstantValues` — one MSL template + per-net function constants (the imm8 truth tables as constants) gives weights-as-code WITHOUT text-generated MSL; cleaner than the `compose_msl_source` string-patching precedent (riir-infer's f16-B twin), same zero-buffer result.
7. **Does not transfer**: the per-gate imm8 baked into the instruction ENCODING (Metal compiles from MSL text; no immediate control), and SASS-level census (no cuobjdump for AIR; the honest audit is metallib code size, optionally the applegpu disassembler on a compiled archive).
8. **Scope note on the ISA claims**: absent from the G13 (M1) docs; **unverified on G16+** — the M5 Ultra fleet boxes are newer silicon.

### The offered (not filed) G2 POC cell — owner call

Port the compiler to emit MSL (SWAR u32 bit-slicing, 2–3-bitop gate decomposition, native popcount where applicable), measure on bmo-exclusive M5 Ultra: (a) gates/sec vs an FP16 MLP on the same MNIST-class task; (b) metallib size as the residency budget, locating the i-cache knee; (c) the co-execution duel against the resident-router decode posture (riir-infer issue 1165) reading retained DRAM BW%. Pre-registered bars belong in an riir-infer issue IF the owner wants the POC — this verdict files nothing for it.

## Dedup (corrected at verdict round 1 — the round-1 "zero hits" claim was WRONG and is withdrawn)

Greps re-run this session at landing HEAD, both domains, paginated to exhaustion:

| Pattern | Owner | Adjudication |
|---|---|---|
| `bitplane`/bit-plane transpose + boolean word-parallel eval | **`bitplane-transpose-repeated-predicate-scan`** (rust_perf entries_05, Batch 83 / Research 097, arXiv:2608.26368; MEASURED ParetoDominant ~2x, 64 values/word op, honest-gap note: scalar arm auto-vectorizes so only the layout half survives) | **OWNS the bit-sliced boolean-evaluation LAYOUT axis on CPU.** The round-1 R1 draft (bit-sliced eval vs per-sample, 32/register) was this rule's already-measured axis — withdrawn. The gate-graph shape (arbitrary learned 3-input wiring, multi-layer DAG) lands as a FACE on this rule, never a second owner. |
| bit-sliced selection | `bit-sliced-radix-select-median` (rust_perf entries_161, Batch 509 / Research 517 — ttsort) | Owns bit-sliced k-th/median SELECTION; distinct from vote epilogue (count+argmax over class scores); named, not re-owned. |
| `truth.?table` | Research 302 (uv marker ISOP distill) | Different class — sum-of-products cover extraction with roundtrip/prime/irredundant tests (Quine-McCluskey); its own dedup line already noted our `lop3-int4-to-half2-dequant` truth-table mention as a kernel bit-op. Checked-and-adjudicated. |
| LOP3 dequant | `lop3-int4-to-half2-dequant` (B92 + Metal riders B242/B249/B379/B398) | Owns the LOP3 DEQUANT recipe; its riders already record the Metal-side gap for dequant ("Metal has no LOP3, so the plant is a plain AND+OR" — qmv2). Different class from gate networks. |
| constant-LUT avoidance | `lut-free-bit-spread-vadd4-unpack` (B127) | Opposite move (keep the LUT out of the hot loop) vs weights-into-instructions; distinct axis. |
| SWAR digit/sign decode + text skips | B116 / B243 / B447 | None own bit-sliced CIRCUIT evaluation. |
| popcount rules | gpu_20 tie bitmap, gpu_89 popcount-dot, gpu_194 mask compaction | Count-for-selection/compaction, never bit-sliced multi-bit arithmetic results. |
| `carry.?save\|wallace\|full.?adder\|harley.?seal\|bit-parallel argmax` (reviewer's own round-2 grep over src/.docs/.research) | ZERO owners | The epilogue class is unowned. |

## Ranked candidates (yield 2 rules + 1 face after ~50% falsification)

### R2 — `logic-gate-network-compiled-into-kernel-immediates-zero-vram` — B, family seed (kernel_opt)
Weights become code: the trilinear LUT3 relaxation + snap-to-truth-table is the training bridge; the kernel's instruction budget IS the weight budget (I-cache/metalib size as the model-size bound); SWAR bit-sliced eval + ping-pong wire banks + zero weight buffers as the inference shape; the zero-DRAM co-execution property with retained-BW% scoring as the measurement instrument (folded here from the round-1 R3 per verdict); Metal analog recorded in-rule with the corrections above (bitop 2-input, no 3-input LUT, MTLFunctionConstantValues route, CSE disclosure, G13-only ISA scope). Suggestion-only NotBenchable-by-platform (SM86 SASS/metallib; no validator hosts the compiler). Provenance: difflogic (Petersen NeurIPS 2022) cited as the class's prior art — corpus-uniqueness, never novelty.

### R1 — `bit-sliced-vote-epilogue-csa-tree-bit-parallel-argmax` — B−, benchable-shaped (rust_perf, beside B83)
The narrowed delta (round-1 R1 withdrawn, this is the survivor): the class-vote epilogue — a Wallace/CSA tree over bit-sliced 1-bit wires producing a BIT-SLICED multi-bit count, then bit-parallel argmax (comparator + MUX producing bit-sliced winner indices), so all 64 samples (u64 lanes) classify with zero horizontal reduction and zero per-sample branch. **Lineage (verdict round 2 addition): CSA-tree popcount over bit-sliced words is the Harley-Seal construction (Muła, Kurz, Lemire — SIMD population count); cited the same way difflogic is for R2 — corpus-uniqueness, never novelty.** Fixture (pre-registered in Plan 559): THREE arms — (a) gate-graph + epilogue bit-sliced, (b) the realistic Rust incumbent: B83's bitplane layout → transpose BACK to per-sample words → native `count_ones` per sample → scalar argmax, (c) fully per-sample evaluation; u64 lanes; bit-exact vs the per-sample oracle. **Face-or-rule pre-registration: if the epilogue loses to arm (b) — B83's auto-vectorization honest-gap class — R1 dies to a face on B83 and the batch proceeds on R2 alone.**

### Face — on `bitplane-transpose-repeated-predicate-scan` (count-neutral)
"The learned-gate-graph DAG instance — same word-parallel boolean mechanism, the wiring topology is the model; ping-pong wire banks minimize register pressure." Rides the same commit as R1/R2.

## Per-family fusion map

- **refine** (this repo): the 2 rules + face land in the corpora — the row's home.
- **reflex**: engine heads are modelless CPU µs-class (embed → pick_domain → drafter); a GPU boolean sidecar adds latency, not capability — NOT-TRANSFERABLE.
- **instinct**: the tetris critic owns a 1 ms CPU serve bar; GPU round-trip out of envelope — NOT-TRANSFERABLE.
- **rethink**: ESC enforcement + encoder serving; a gate head answers nothing the rate guard or encoder lanes need — NOT-TRANSFERABLE.
- **Game runtime (riir-ai)**: cognition is CPU ECS at 20 Hz; per-tick GPU round-trip is a loss; a batched offline/burst classification seat (kin-bond/threat census re-class) is thin — fusion note only, no plan.
- **riir-train (Path 0.5, checked)**: the trilinear-relaxation training is commodity PyTorch (no optimizer/loss/schedule innovation) — no Plan; it rides inside R2 as the bridge. No consumer demand for a trained gate head exists in the stack today.

## Lane intel

MEDIUM. No league lane moves — decode/prefill are kernel work; the drift-guard already samples posture through the exact twin (Bench 1254). The deliverable is the Metal answer above + the OFFERED G2 POC cell (owner call, nothing filed).

## Caveats

- Source numbers self-reported (their four non-privileged instruments disclosed in-source; ncu blocked by `ERR_NVGPUCTRPERM` — disclosed) — provenance, never bars.
- Unread residue (re-verify rows at the batch lane's T0): `train.py` body, `benchmark_cpp.cu`, `benchmark_and_profile.py`, `metrics/`, `sass/`.
- The AGX ISA facts are G13/M1 reverse-engineered docs — on M5-class (G16+) unverified; every Metal claim in this note carries that scope.
- The ~2.5 bitop/gate figure is an estimate; the compiler's CSE/reassociation may change the realized count.
- The source is young and fast-moving (tip moved to 2026-12-16 the day before this verdict) — re-clone + re-pin at T0.

## Recording

Plan 559 (`.plans/559_weird_silicon_lop3_net_batch.md`) staged plan-first, UNCLAIMED — the claim rides the authoring lane's allocation commit. Queue row appended to `.distill/001_mining_queue_snapshot.md` in the same unit. Teardown: `.raw/weird-silicon` removed at the recording commit.

NOTHING INVENTED — every quote read at the pin or the live AGX docs this session; every corpus claim a live grep this session. Session: zed@m3, epoch 1797564282. Verdict gate session `13e91c04-43ba-49b6-9432-d9ea78ee5cca` (r1 REVISE → r2 AGREE).

## §Delta 2026-12-18 — the owner's rust-cuda ask ("we have rust-gpu/rust-cuda — can we just cuda -> rust?")

Read live this session: repo README + crate inventory + `rust-toolchain.toml` + guide `features.md` + the 2025-08-11 status update at main tip, and `crates/cuda_std/src/lib.rs` re-verified directly — **the features.md table LAGS the source at tip** (it still lists Atomics ❌ / Warp functions ❌); the atomics/warp/asm facts below are grounded in the SOURCE, verified 2026-12-18. Verdict gate session `204e9c32-c451-482a-be22-65d7cda5d81b` — r1 REVISE caught exactly this stale-table error (the reviewer fetched `cuda_std` source; every correction folded), record = this revision. rust-cuda = the rebooted (2025-01-27) rust-gpu-org ecosystem for writing CUDA kernels IN Rust via `rustc_codegen_nvvm` (rustc → NVVM IR → PTX) + `cust` (driver runtime) + `cuda_std`; README self-declares "early development — expect bugs, safety issues, and things that don't work".

Verdict: **NO-GO as the fleet's CUDA lane today; WATCH row.**

1. **The runtime half of "cuda -> rust" is already done** — cudarc 0.19 (driver + nvrtc, cuda-13030) hosts every fleet CUDA lane (riir-infer-gpu `ternary_gemv_cuda_raw`/qwen38, riir-infer-laya `laya-riir-cuda` sm_89, riir-ai riir-gpu); kernels are CUDA C source strings nvrtc-compiled at runtime with the desk-side t916 compile smoke gate. rust-cuda's `cust` overlaps at lower maturity (driver API partial per features.md, cuBLAS ❌ in-progress).
2. **The kernel-authoring half is expressible but no better** (r1 correction — "inexpressible" was WRONG and is withdrawn): cuda_std DOES ship device atomics (block/device/system-scoped load/store/fetch/CAS + fences, `atomic/`) and warp intrinsics (reduce/match/vote/shuffle, `warp.rs`) despite features.md; and `asm_experimental_arch` (lib.rs feature list) opens a raw-PTX escape — `lop3.b32` / `mma.sync` / `ld.global.nc` are writable today as `unsafe asm!`. But MMA/WMMA and cache-hint loads have NO typed APIs (grep over the lib source found none) — they ride raw `asm!` on an experimental feature, i.e. the same raw-PTX authoring the CUDA C incumbent already gives, now carrying a pinned nightly. An equal path with extra cost, never a gain.
3. **Toolchain + CI cost**: exact-pinned `nightly-2026-04-02` (codegen backends version-lock to ONE rustc) vs our 1.99.0 stable lockstep — a second toolchain lane per touching crate; NVVM is LLVM-7.1-based (i128 ops emulated — the Aug-2025 update's own limitation); upstream CI is COMPILE-ONLY ("GitHub Actions runners do not have NVIDIA GPUs... not full runtime testing") vs our 4090-executed gates; a rewrite has zero perf claim — the ungoat law; league numbers at risk for a language preference.
4. **The LOP3 answer needs no rust-cuda** (r1 wording fix — inline PTX works in BOTH languages): the 4090 (sm_89) has `lop3.b32` native — the full 256-function 3-input LUT as ONE instruction, writable as inline PTX in either CUDA C or rust-cuda `asm!`; the CUDA C incumbent already carries the typed toolchain around it (nvrtc sm_89, Nsight, the mined kernel_opt corpus vocabulary), so the rust-cuda path adds cost and removes nothing. Metal stays untouched — m3/amo/bmo have no CUDA hardware; rust-cuda can never reach the Metal question.

The sanctioned "Rust-authored GPU kernels" substrate stays **CubeCL** (in-tree, wgpu/CUDA over cudarc, the riir-gpu twins pattern). Watch re-keyed per r1: typed MMA/WMMA + cache-hint-load APIs landing in cuda_std beyond `asm!` · `asm_experimental_arch` going stable or the pin gaining a stable track · upstream CI executing kernels on real GPUs. Until then: watch, not adopt, not mine. NOTHING INVENTED — every fact a live fetch this session (lib.rs re-verified directly; warp.rs/atomic bodies per the reviewer's fetch at tip). Session: zed@m3, epoch 1797565216.
