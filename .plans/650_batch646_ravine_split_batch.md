# 650 — Batch 646: ravine split batch (kernel_opt + shader_perf + rust_perf)

**Status:** OPEN — verdict recorded, mining not started
**Claimed:** zed-amo-i650@amo, 1798586582, expires 2026-12-31T23:23:02Z

Verdict: YES B− (research note `.research/653_ravine_procedural_webgpu_verdict.md`, gate session `688e9629-6efd-4702-8caf-f32a46160d4f` — REVISE r1 folded in full; conditional bar: fewer than 3 surviving rules ⇒ faces-only batch).

Source: diffusionstudio/procedural-webgpu-vegitation ("ravine") @ `0aa45e9ddb3008472da2518be7f75d680aa9022c`, MIT. `.raw/procedural-webgpu-vegitation` KEPT for this batch — verify `git -C .raw/procedural-webgpu-vegitation rev-parse HEAD` == pin before any quote; if drifted, delete + re-clone at the pin (stale .raw = UNTRUSTED). Cleanup (`rm -rf .raw/procedural-webgpu-vegitation`) rides THIS batch's landing, not the verdict.

- [ ] Verify `.raw` HEAD == `0aa45e9d`; re-read the candidate files at the pin (the verdict read ~14 representative files; 43 shaders / 18 flora submodules unverified)
- [ ] Dedup re-verification at mine-time corpus HEAD (the verdict's evidence is at `77d370e6`; especially re-grep counting-sort + prefix-scan + capacity families — the first greps missed `kernel_opt/corpus/` as a directory once already)
- [ ] Author rule: two-phase wrapped advection (shader_perf SampleBudget; quote `lod((st−vel·b)·scale+0.5,…)` exactly — half-offset AFTER scaling; in-rule clause: each phase's weight is zero when it wraps)
- [ ] Author rule: analytic cubic B-spline from 4 linear taps (shader_perf; MUST carry the in-source reason in-rule: slope continuity matters because the glitter path magnifies tiny tilts; compose-cite gpu_208's neptune APIC B-spline face)
- [ ] Author rule: wasm arena pre-sizing (rust_perf allocation; NARROW form — dead backing blocks in linear memory, pages never shrink; anti-regime: hard-coded counts go stale; compose entries_06's Batch-550 vegetation face; NotBenchable-by-platform)
- [ ] Author rule: quantize-in-sqrt-domain packed channels (rust_perf layout; 24-byte vertex — never say 16; decode `powi(2)` at `radius()`)
- [ ] Author face: tag-dispatched 4th normal byte (the `shoot`/`form` unguarded-accessor hazard is the anti-regime half; promote to a second rule only if the delta survives re-read)
- [ ] Author face: parcel splat fixed-point atomic on entries_gpu_208 (WGSL instance; record the NO-clamp-before-conversion divergence vs the neptune face) + tent-kernel flux pre-weight as splat-family cite
- [ ] Author face (thin): media-boundary clamp in interpolation (wind.wgsl `windUVW`)
- [ ] Adjudicate CONDITIONAL: log-spaced depth-bin ordering — mint ONLY on the delta (log-distance key `4095−694·log2(1+d/0.14)`, cull pad incl. defocus+shutter, 16-bins-per-lane two-level scan, the atomicAdd arrival-order hazard in-rule) with a DISTINCT-FROM line for entries_gpu_148 (owner + 5 faces) and a compose line for coldwave B558; if the delta reads thin ⇒ face on gpu_148
- [ ] Adjudicate CONDITIONAL: guaranteed-buffer batch partitioning — VERTEX/INDEX buffers only (default `maxBufferSize` 256 MiB; default `maxStorageBufferBindingSize` 128 MiB stated separately); evidence = `src/tests.rs:648/684/704` assertions, not the lib.rs comment
- [ ] Fixtures: original minimal Rust reproductions per rule; standalone-compiled AND executed pre-entry, debug AND -O, zero warnings (the four-arm discipline)
- [ ] Standing gates: corpus tests, clippy `-D` ×3 postures, pins_manifest `--write` (count web one-landing), fmt per-file (never `cargo fmt --all`), numbering + dual_allocation, G1 cascade + store re-emit if kernel_opt rows land
- [ ] Update count pins (AGENTS/README/.docs head rows + health_views) in the same landing as the corpus change
- [ ] Lane-intel: file the seal-sprints follow-up as a QUESTION — seal-render waterfall/water/grass ambient lanes; state BOTH constraints in the issue (waterfall's closed-form/no-steady-state-CPU law + per-run uniform UV flow; a stateful shallow-water sim and spatially-varying advection go against that design) — never a list of transferable techniques. Mention seal-tactics wasm uploads + riir-retro probe irradiance as intel lines. riir-refab/riir-reframe: no mapping (recorded).
- [ ] Score-bench NOT owed if zero clippy_lints surface (the B369 precedent) — verify and state
- [ ] Cleanup at landing: `rm -rf .raw/procedural-webgpu-vegitation` + `df -h /` avail in the close-out Summary
- [ ] Commit+push on develop (`feat:`), verdict session id quoted in the landing note
