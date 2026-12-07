# Research 481 — MFlashKV (MiniMax-AI/MFlashKV) — flash-storage transport for sparse-attention serving: YES B− distill (rust_perf), 3 rules + 5 faces

**Status:** DISTILLED — mining staged as Plan 447 (plan-first; batch execution is the next session); model-based track RECORDED (no riir-train plan); modelless track: no katgpt-rs primitive

> ⚠ **Name-mislead warning:** "FlashKV" here means **flash STORAGE** (NVMe SSD) as the KV tier's transport — it is **NOT** KV-cache compression/quantization. Grep vocabulary for this family: `nvme-over-rdma`, `gpu-initiated-storage`, `storage-transport`, `doorbell`, `ordering-read`, `fenced-ring`.

**Provenance:** `MiniMax-AI/MFlashKV` @ `d9abc9d4d152347b2ddcc4bfca6352596f69c326` (MIT, © 2026 MiniMax-AI; shallow clone at `riir-refine/.raw/MFlashKV`, READ-ONLY, REMOVED at filing 2026-12-07; RE-CLONE + RE-PIN at the Plan-447 T0). Paper: "MFlashKV: LLM Model and Storage Infrastructure Co-Design for High-Performance Sparse Attention Serving" (MiniMax + PKU + UCAS; `docs/MFlashKV-MiniMax.pdf` in-repo) — the serving companion to MiniMax Sparse Attention (arXiv:2606.13392). Verdict gate: session `7f7e80ee-27c5-4d41-acec-9d65a0e9f5fd` — round 1 AGREE (four required edits), round 2 closing with all four folded verbatim. Inspection date: 2026-12-07 (m3).

## What the source is

A C++17 library letting accelerator kernels read/write 4 KiB NVMe blocks directly: each `IoLink` owns one NVMe I/O queue pair; a CUDA warp drives a RoCEv2 RC queue pair through DOCA GPUNetIO (SM90+), or an Ascend 950 AIV drives a UDMA queue. A Linux kernel module (`mflashkv_target.ko`) takes exclusive control of the SSD's NVMe controller on the storage host. Batches enqueue as submit/finish stage pairs on a native stream (CUDA-Graph replayable; device-side counts and per-request 64-byte `IoStatus`).

## Verdict

**Dual research+distill: YES B− distill** — route `rust_perf`, families io + caching; yield **3 rules + 5 count-neutral faces**.
- **Model-based track: recipe RECORDED, no riir-train plan** — no sparse-attention consumer exists in the fleet; ungoat discipline (no plan without a consumer).
- **Modelless track: no katgpt-rs primitive** — the mechanism is transport/IO plumbing, not a modelless inference primitive.

## Ranked candidates

1. **`ordering-read-then-fenced-ring`** (lead) — chained submission: payload writes → an ordering readback into private scratch (value UNUSED) → a FENCED ring/doorbell write, all as ONE work-request chain, never submit→await→ring. Pin evidence: `src/cuda/rdma.cuh:155-173` (`publish_nvme_sq`: "the small Read is the PCIe ordering round trip, and the fenced doorbell waits for it on NIC. No success CQE is requested here"; reads into `backend->ordering_scratch`, doorbell enqueued with `fence=true`). Rust shape: io_uring `IOSQE_IO_LINK` chains. **Two-regime rule:** visibility-only ordering → chain + fence; value-dependent ordering (the read's VALUE gates what follows) → await. Distinct from `in-order-pipe-credit-release-completion-collapse` (gpu_62 — on-device pipes) and `proxy-causality-fence-elision` (B272 — fence ELISION, the opposite move). Demotion test pre-registered in Plan 447.
2. **`exact-lru-headroom-no-pins`** — suggestion-only: in-flight/planned entries protected by reserved capacity headroom + exact recency order, replacing per-slot pin bookkeeping.
3. **`warm-cache-from-selection-union`** — suggestion-only, **written as a REGIME**: seed a cold cache at a session handoff from the union of blocks the last N tokens selected, N scaled to the preload budget. The upstream 512-token / 512-MiB / 84%-vs-49%-vs-18% figures are decision content, **never the rule's trigger**.

**Faces (count-neutral):** completion-collapse → gpu_62 · contiguous-write coalescing → `copy-plan-coalesces-contiguous-regions` (B463) · generation-bump lazy invalidation → `generation-token-invalidates-stale-async-results` (B462) + `generation-counter-stale-timer-invalidation` (entries_56) · reject-before-post feasibility → the admission-before-work genus · device-side graph params → `cuda-graph-scalar-via-device-pointer`.

## Dedup ledger (why the near-neighbours don't kill)

- `host-context-mirror-fenced-drain-avoidance` (gpu_124) — kernel_opt, on-device; does not submit work + ordering-read + fenced publish together.
- `staggered-segments-two-queue-fences` (gpu_82) — kernel_opt, on-device two-queue fencing; no ordering readback chained ahead of a publish.
- `page-reuse-fenced-behind-reader-completion` (gpu_138) — kernel_opt, on-device; fences REUSE behind a completion, not a publish behind a value-unused read.
- `in-place-write-through-input-emits-fence-consumer` (gpu_14) — kernel_opt, on-device producer/consumer fence; no single submission chain.
- `prefault-admission-keyed-to-ram-headroom` (entries_05) — RAM admission axis, not cache-capacity pin replacement.
- `memory-headroom-cgroup-honest-not-host-counter` (entries_119) — RAM accounting axis, not cache-capacity pin replacement.

## Lane mapping

- **riir-infer Plan 623 — refinement + a hypothesis to re-check** (NOT "corroboration HIGH"): MFlashKV runs RC QPs with UNSIGNALED RDMA WRITEs in production (`rdma.cuh:48`: "signal=false posts an unsignaled WQE (a CQE is generated only on error)"; the chain is retired by one later signaled WQE). A one-sided WRITE produces no completion entry by design, so our measured "RDMA WRITE never completes" may be a completion-signalling artifact of our probe (never requested/observed a write completion) rather than a wire limit. Recommended re-check: signal the sender's WR (or use WRITE_WITH_IMM) in a probe cell and re-adjudicate RC/WRITE — a possible RE-OPENER. The overlap claim stays closed-negative; the addendum is filed as an issue against Plan 623 **in riir-infer by that lane** (gated on RDMA hardware time), never edited from this repo.
- **NOT transferable:** the kernel-module NVMe controller takeover, the DOCA GPUNetIO posture, NVMe doorbell MMIO.

## Follow-up reading

Lives in the queue line (`.distill/001_mining_queue_snapshot.md`), not the plan: Janus, Mooncake, LMCache, BaM, SolidAttention, HiSparse, ECHO, CoPilotIO.
