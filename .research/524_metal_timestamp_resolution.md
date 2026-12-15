# Batch 528 — Does the GPU finish sampling before timestamp resolution?

**Decision** — Retain a measurement lead. No corpus entry, rewrite, performance claim or backend promotion. The independent research §5 fallback reviewer `/root/review528` returned AGREE in round 1 on 2026-12-15. The request_verdict tool was unavailable.

## Evidence and limits

In [wgpu issue 9414](https://github.com/gfx-rs/wgpu/issues/9414), ShaneBreazeale reported on 2026-11-23 that an M4 with wgpu 30.0.2 returned positive ordered timestamp pairs in 27/100 trials with inline resolution, 99/100 with an immediate second submission and 100/100 after waiting for the producing submission before resolving. This tests order and positivity only. A repeated pair could pass both checks.

At seal-render `9c8782a`, `crates/seal-render/src/bevy_canvas_gpu_timer.rs` rejects Metal after zero and repeated pairs on M5 Ultra with wgpu 29.0.4. Its resolve precedes the readback wait. Waiting for the readback cannot undo a stale resolve. Keep the existing refusal in place.

## Corpus decision

The kernel and Rust performance corpora have no exact resolve_query_set rule. Kernel entries_gpu_77 drains queued work before opening a profile window. Entries_gpu_143 tracks nested windows. Neither establishes sample freshness at resolution. Moving the wait can serialize unrelated work. A source match cannot establish the backend, staleness or permission to block, so no general transformation or standalone diagnostic ships. Corpus pins, retrieval scores, runtime docs and domain counts stay unchanged.

## Consumer test for seal-sprints sprint!024

On an exclusive Metal runner, keep adapter, device, query range, pass and workload order fixed. Compare inline resolution, a second submit without waiting and a second submit after waiting for the producer. Hold slots until readback. Collect 100 trials per arm with distinguishable light and heavy work. Report invalid, duplicated and lagged pairs separately. Check that duration tracks the current workload instead of its predecessor. Record host synchronization overhead separately. Any stale sample or inconclusive workload correspondence keeps Metal unmeasured. The probe alone cannot certify frame costs or replace the weakest-tier measurement.
