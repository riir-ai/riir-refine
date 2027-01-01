# 664 — Lumen Mining Source (lumiscia/lumen)
**Status:** LANDED — Batch 650 (Plan 669), 2027-01-01: R1 and R3 in sec `entries_25`, R2 in kernel_opt `entries_gpu_235`, R4 and F1 to F5 as faces on their owners.

**Source:** https://github.com/lumiscia/lumen @ `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (HEAD 2026-12-28, "chore: version packages (#975)"), Apache-2.0, v0.9.0 self-described heavy beta, 1,161 commits, active commercial backing (Lumiscia LLC). Shallow clone `.raw/lumen` (removed at filing). Release profile lto=true + codegen-units=1. Repo-wide clippy deny set, CI, docs, fuzz dir.

**What it is:** node-based GPU-accelerated video renderer. Compositions are typed node graphs (JSON) rendered on Linux Vulkan / macOS Metal / browser WebGPU; encode via Vulkan Video (h264_vulkan/hevc_vulkan/av1_vulkan), optional CUDA/NVENC (cudarc driver FFI), VideoToolbox on macOS (CVPixelBufferPool). `crates/ffmpeg` links ffmpeg-sys-next IN-PROCESS (not subprocess); `crates/gpu` opens a wgpu device that SHARES itself with FFmpeg; `crates/server` is an embeddable render library + HTTP job server (admission semaphores, WS progress).

## Verdict

**YES B− corpus / LEAGUE-INTEL HIGH (riir-reframe video + serve lanes) / procedure NO.** Session `daa322c6-029a-4d11-8e28-5f26d4445189`, 2 rounds, AGREE r2 (REVISE r1 corrections folded — R4 symlink law, R2 access[0]/writeback timing, F1 no_proxy+redirect, F3 fail semantics, F4 classifier location, NVIDIA constraint scope; reviewer independently verified at the same pin).

## Ranked candidates

All quotes read at the pin. All decision-content-only — the source IS upstream (P113 N/A, never PR leads). NotBenchable-by-domain unless noted; no GOAT cells owed.

| # | Pattern | File @ pin | Domain | Grade |
|---|---|---|---|---|
| R1 | **In-process media-input allowlist** (the strongest item): `format_whitelist` + `protocol_whitelist` + `pattern_type=none` dict options on `avformat_open_input`; allowlist comment names the exfil demuxers that must stay out (hls/dash/concat/image2/imf/mlv/vobsub/rtsp/sap/sdp); `mov` external data references noted safe only because `enable_drefs` is never set. The probe-driven bypass arm is the load-bearing half: `image2` is picked by probing the file's BYTES, not by extension or format_whitelist, so a renamed file can reach any image decoder FFmpeg has → post-open codec-ID refusal (`IMAGE2_CODECS`) + real-file precondition (`pattern_type=none` on a missing file opens an empty stream successfully) + 3-extension cap (jpg/jpeg/bmp; `.y` opens `.U/.V` siblings, `.svg/.raw` pick decoders by name alone). EINVAL rewritten to typed UNSUPPORTED_INPUT | crates/ffmpeg/src/format.rs:195-230, 253-287 | sec, InputValidation, suggest-only | B−, new family (media-decode trust; corpus ffmpeg surface ≈ zero) |
| R2 | **Borrowed-foreign-image sync writeback**: consuming an FFmpeg-owned `AVVkFrame` = read the owner's own sync words (`img[0]`, `sem[0]`, `sem_value[0]`, `layout[0]` — never `access[0]`; a conservative `ALL_COMMANDS`/`MEMORY_WRITE` source scope stands in), wait+signal the SAME semaphore at value/value+1, copy under the recorded layouts, then WRITE BACK `layout=TRANSFER_SRC_OPTIMAL`, `access=TRANSFER_READ`, `queue_family=IGNORED`, `sem_value=value+1` into the owner's struct — only on the submit-success path (a failed submit returns early, owner struct untouched), both read and writeback inside the `lock_frame`/`unlock_frame` window. Next consumer of the owner's borrow sees fresh state | crates/ffmpeg/src/gpu/vulkan.rs:281-424 | kernel_opt, Dispatch/correctness, suggest-only | B− |
| R3 | **Request-failure messages drop the credential-bearing URL**: reqwest errors Display the URL; `.without_url()` before any message/to_string because signed query params ride the URL; cause rebuilt from the source chain. LIMIT (stated): `.without_url()` cleans only reqwest's own message — the rebuilt source chain is still printed unredacted | crates/server/src/media_staging.rs:419-429 | sec, SensitiveData/InputValidation, suggest-only | C+ |
| R4 (FACE) | **Atomic-replace preserves destination metadata**, count-neutral on `fsync-before-rename-atomic-save`: partial tempfile inherits the EXISTING file's mode (`0o666` fallback), symlink destinations RESOLVE to the target (the link survives — the target is replaced, never the link), dangling/non-regular targets refused, interrupt checked between render-done and persist ("Publication starts here"), tests pin mode+symlink. Face scope: REPLACING AN EXISTING FILE ONLY — the owner rule's 0o600 is a safe default for a NEW private file; it goes wrong when a save replaces a file that had a different mode, because the replacement silently changes that mode. Disclosure: lumen's path shows NO fsync — not a durability example | crates/cli/src/partial.rs:11-82, 93-210 | rust_perf io, face | face |
| F1 (FACE) | **SSRF at the resolver seam**, count-neutral on `egress-resolve-pinned-address-validate` (sec entries_02): custom reqwest `Resolve` impl filters resolved ADDRESSES at DNS-resolve time (allowlisted hosts pass; others must be public per an enumerated special-purpose-block table incl. CGNAT/benchmarking; IPv6 `to_canonical()` mapped-v4; empty set → typed NonPublicHost carried through the error source chain). The two halves that make the guard work: `.no_proxy()` ("A proxy would resolve the media host itself, out of reach of the resolver") + custom `redirect::Policy` re-running `check_media_url` on EVERY hop with a MAX_MEDIA_REDIRECTS cap | crates/server/src/media_staging.rs:57-70, 225-263, 388-455 | sec, face | face |
| F2 (FACE) | **Admission semaphore taken BEFORE body read** ("a check past it is refused without being parsed"); check slots sized to render slots | crates/server/src/http/state.rs:33-35 | face on `request-amplification-guard-before-expensive-path` | face |
| F3 (FACE) | **Trusted pipeline-cache seed**, count-neutral on `driver-pipeline-cache-sealed-adapter-keyed` (rust_perf entries_78): wgpu PIPELINE_CACHE bytes collected offline (Collect mode), digest-pinned via env pair, 32 MiB cap, "never comes from a composition or an asset" (trust provenance — deployment artifact vs runtime-integrity axes). Fail semantics: ONLY a validation error (incompatible seed) warns + `Ok(None)` fresh-compile; OOM/internal errors return `Err`; a bad digest or size disables with a warning | crates/gpu/src/pipeline_cache.rs | rust_perf, face | face |
| F4 (FACE) | **Retryable-by-shortage classifier**, count-neutral on `batch-retry-ladder-classifies-failure-before-permanent-state` (rust_perf entries_64); kin `transient-executable-busy-bounded-spawn-retry` (entries_202): `is_shortage` (crates/engine/src/error.rs:797-820) — ErrorKind match (OutOfMemory/WouldBlock/Interrupted/ResourceBusy) runs on EVERY platform; the errno table (ENOMEM/EMFILE/ENFILE/EAGAIN/EBUSY) is `#[cfg(unix)]` — say so, never portable-errno logic | crates/engine/src/error.rs:795-820 | rust_perf, face | face |
| F5 (FACE) | **Progress wake discipline**: WS wakes fire per stage AND per progress delta, but status ALWAYS updates ("frames_wake_sockets_per_stage_and_delta_but_always_update_the_status") | crates/server/src/http/state.rs:327 | face on rust_perf entries_02's Batch-510 face (tiered-drop + wake-on-empty-edge) | face |

**Drops (recorded, the gate worked):**
- R5 effect-fenced fallback ladder (`VideoEncoderChoice::open`, crates/ffmpeg/src/encode/choice.rs) — DROPPED: the "can't fall back, because frames have already been written" line is a DOC COMMENT on `open` explaining the structural shape (open-once before frames), not an enforced fence; no bounded fix-space.
- R6 GpuEncoder planning (encode_target.rs:107-126 derives the renderer's output-surface mode from the encoder ladder) — DROPPED from corpus, kept as lane intel (domain-narrow planning shape).

## Dedup evidence

- R1: `protocol_whitelist|format_whitelist|demuxer|image2` over all corpora — hits read and classified: rust_perf entries_77's `cl_image2d` device-image staging is a false positive (different axis); zero owners of the media-input allowlist axis. NOT a zero claim — "hits read, different axis".
- R2: `foreign image|layout writeback|borrowed image|AVVkFrame|sem_value|writeback` — "writeback" returns many kernel_opt hits, ALL cache/DRAM writeback (different axis); zero owners of the borrowed-image sync-word axis. Cousins: `cross-queue-output-retention-until-completion` (kernel_opt entries_gpu_63, lifetime axis), `submission-outcome-unknown-retains-operands-until-confirmed` (sec entries_11, lifetime axis) — compose-cite, not merge.
- R3: `without_url|signed query|query param` — no owners; redaction-audit owns log-side, argv-exposure owns command-side; the error-Display axis is unowned.
- R4: atomic-save family owns the durability axis; destination-metadata axis unowned (face, not a rule).
- F1: resolver-seam is the same law as entries_02's egress-resolve in its strongest form (filter at resolve time so the connection never opens) — face, never a new rule.

## Source check at a5230aa9

Both the checkout and remote HEAD matched the recorded pin. The CLI fallback comment in `crates/ffmpeg/src/encode/choice.rs:98` contains a comma after “back”, and the admission comment ends at `http/state.rs:35`. The release subject includes parentheses around #975. Rechecked the quoted text with comment markers and line wrapping removed. Repeated the dedup searches above. R3 also matches the query-parameter discussion in sec entries_04, which does not strip a URL from an error before formatting.

## Corrections at authoring (Batch 650, 2027-01-01)

Every quote in the entries was matched against the checkout by script. Five points in this note did not survive the re-read:

- **F1, mapped IPv4.** The note lists `to_canonical()` among the guards. At the pin the IPv6 rule refuses everything outside `2000::/3`, so mapped internal addresses are refused without it. It only lets PUBLIC mapped addresses through. Removing it broke no test until one was written for that direction.
- **F2, slots.** "Check slots sized to render slots" is right for `check_slots`. The admission semaphore taken before the body is sized to running plus waiting (`http/state.rs:94-99`).
- **F4, the errno table.** Three of its five codes already have an ErrorKind. What it adds is EMFILE and ENFILE, which std gives no kind.
- **F5, location.** The behaviour is `types.rs:324-338`. `http/state.rs:327` is its test.
- **Plan counts.** The plan expected rust_perf +1. R4 landed as a face, so rust_perf does not move.

Nearest owners found by the wider search and cited in the rules: `auth-header-not-marked-sensitive` and `credential-material-in-command-argv` (R3).

## Yield estimate

3 rules (R1, R2, R3) + up to 6 count-neutral faces (R4, F1–F5) after ~50% coordinator falsification. No GOAT cells owed (nothing benchable on an existing validator; no measured-GOAT shape).

## Lane intel — riir-reframe (LEAGUE INTEL HIGH)

reframe-video runs bounded ffmpeg SUBPROCESS children today, already passing `-protocol_whitelist file,pipe` (`../riir-reframe/crates/reframe-video/src/segment.rs:42` — verified). Lumen demonstrates the IN-PROCESS posture end-to-end:

1. **The GPU-encode recipe**: wgpu adapter `as_hal` → open a Vulkan device with VIDEO_ENCODE/DECODE queue families → `create_device_from_hal` → hand raw handles + queue families into FFmpeg's `AVVulkanDeviceContext` (`crates/gpu/src/vulkan_video.rs` + `crates/ffmpeg/src/gpu/vulkan.rs::VulkanDevice::from_raw`, ownership pinned via `user_opaque` + custom `free`). Frames are submitted through the RENDERER's own queue (the `VulkanRenderQueue` trait keeps the render queue externally synchronized). HW frames ctx NV12/P010, `initial_pool_size=8`. CUDA: cudarc external-memory import of Vulkan opaque-fd buffers (zero-copy render→NVENC). Metal: CVPixelBufferPool + CVMetalTextureCache.
2. **The measured vendor constraint** (provenance, never a bar for us; quality.rs:153-158 verbatim): "NVIDIA's Vulkan H.264 encode can stall forever at a GOP boundary with more than one frame in flight on more than one queue, with or without B-frames. Zero-copy encodes use the one encode queue lumen lists on the shared device. CPU-upload encodes create their own device with every queue, and `limit_queues` does nothing on FFmpeg 8.0" — `from_raw` enforces one queue per video-encode family; the CPU-upload workaround is `async_depth=1`.
3. **The in-process posture's security PRICE is exactly R1** — reframe's subprocess posture gets process isolation free, but the demuxer-allowlist discipline applies to BOTH postures. Concrete queue item for the reframe lane (recorded as HARDENING, never a vulnerability claim): reframe passes `-protocol_whitelist file,pipe` but has NO `format_whitelist` anywhere in its Rust code (grep verified empty).
4. **Serve-lane lifts**: seeded pipeline cache (reframe-wgpu compiles WGSL per boot — boot-latency lever on the 4090), atomic partial publish with mode preservation (reframe's resumable segments write outputs), admission-before-parse, resolver-seam SSRF (the stronger form of reframe's existing dial-seam guards), encoder fallback ladder + retryable taxonomy for reframe's job.rs.

**Recommendation recorded here; the reframe lane files its own updates — never edited from this batch.**

## Coverage axis

The media-decode trust family is NEW (corpus ffmpeg surface ≈ zero). Not famous-lib — young product; coverage noted, never inflated. Follow-up pool if the family seeds: ffmpeg-next/ffmpeg-sys-next issues, gstreamer-rs decode postures, image-rs untrusted-decode limits.

## Procedure axis

**NO** — the docs are operator runbooks for THEIR product (self-hosting, windows, support matrix); no agent-facing repeatable procedure we would adopt.

## Honest caveats + not-checked rows

- Young beta source (0.9.0, APIs "still change between releases") — mitigated by pin discipline and transcription-only rules that never track the source.
- Face-heavy yield — the count must not inflate; grades above are the negotiated ones.
- All performance claims (NVIDIA stall, Vulkan Video throughput) are THEIR measured reports — provenance only, no headroom claim for our lanes.
- **Author's reading, unverified at the pin:** the CUDA interop paths (cudarc driver FFI details), the Metal paths, the wasm byte-range container indexer (crates/wasm/src/demux.rs — JS holds the file, wasm asks for byte ranges, no decoded pixels cross the boundary; genuinely interesting architecture, routes nowhere for us today), star/commit counts.

## Queue slot

Batch 669 (Plan 669, same commit). Priority: R1 leads the batch (the family seed), R2 second, R3 rides along; faces fold onto their owners in the same batch.
