//! Entries slice — Batch 626 (2026-12-29): the CerebralCoding/refract delta
//! `kernel_opt` half (Plan 613 / Research 617 the controlling record —
//! verdict YES B−, gate session `e4ad4a92` r1 REVISE → r2 AGREE; delta pin
//! `710fa4f3c3a4fdde93343bff5f2e3c8032e62bc8` v0.5.12-experimental,
//! Apache-2.0, vs first-visit pin `45411d91` = 99 commits). T0b ADJUDICATED
//! (2026-12-26): R1′ KEEP (B) + R3′ KEEP (B−), faces-only NOT taken — the
//! pre-registered double-fold outcome refused by the evidence. TWO rules +
//! 16 count-neutral faces folded on their owners in the same commit (each
//! face's quote + owner re-verified at the pin, face-walk record in the
//! plan). The shape below is an ORIGINAL minimal Rust model of the law (Zig/
//! Metal source never pasted). `NotBenchable`-by-platform (Metal/UMA mmap
//! wrap + MTP drafter KV lanes; the validator prices neither; the B526
//! posture). Fixture preflight: `corpus/fixtures/b626_fixtures.rs`, debug
//! AND -O.

use crate::domains::kernel_opt::corpus::KernelRule;

/// Data table, not logic.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![
        file_backed_mmap_gpu_wrap_headroom_admission_fallback(),
        target_hidden_drafter_kv_refresh_fused_draft_chain(),
    ]
}

#[allow(clippy::too_many_lines)] // the concept carries the full adjudication (the corpus convention)
fn file_backed_mmap_gpu_wrap_headroom_admission_fallback() -> KernelRule {
    KernelRule {
        rule_id: "file-backed-mmap-gpu-wrap-headroom-admission-fallback".to_string(),
        gpu_concept: r"MECHANISM (zero-copy weight residency — the FILE-BACKED mmap GPU-wrap admission ladder; category: memory access, load-time): weights streamed from a file-backed page-aligned mmap can be wrapped for GPU access ZERO-COPY — the GPU reads host pages the OS owns — but the wrap is an ADMISSION decision at OPEN, priced against the machine's headroom, with a graceful fallback that leaves the CPU mmap serving. THE LAW (refract 0.5.12 muse lane, source metal_weights.zig:705-741 + :778, re-verified at the pin 2026-12-28): the loader maps Zone 0 page-aligned (`std.posix.mmap(... .{ .READ = true, .WRITE = true }, .{ .TYPE = .PRIVATE }, fd, aligned_base)`) — the source header names the win verbatim: 'Zero-copy mmap Zone 0 for warm startup (~3-5x faster!): non-stacked weights bind tight page-aligned allocSharedNoCopy sub-buffers directly into zone0_mmap while stacked banks stream from zone0_mmap (or pread fallback when mmap is unavailable)' — then wraps each qualifying sub-span as a shared Metal buffer WITHOUT a copy (`dev.allocSharedNoCopy(sub_ptr, sub_len) catch return null` at :778; device.zig:141 → buffer.zig:72 initNoCopy; bridge.m:827 `[dev newBufferWithBytesNoCopy:pointer length:options:deallocator:nil]` with `MTLResourceStorageModeShared` + hazard-untracked). THREE contract halves, each load-bearing: (1) FLIP LEGALITY IS FILE-BACKED-SPECIFIC — the mmap is a read-only file mapped PRIVATE+WRITE so the GPU may write through its shared view while the file stays the backing store; clean pages, no copy-on-write dirtying, nothing written by GPU or CPU into a heap buffer — the legality claim is about FILE-BACKED page state, never a heap buffer; (2) THE ADMISSION IS ONE-SHOT AT OPEN WITH A GRACEFUL FALLBACK — the wrap refuses per-sub-span when the device refuses (`catch return null`), the pread/CPU-mmap path keeps serving (the fallback IS the error arm), and the admission prices the whole-map span once against device limits (`max_buffer_length` per sub-span, buffer.zig:74-77 `BufferSizeExceedsDeviceMax`) — a wrap that cannot land never blocks the load; (3) THE GATE STAYS THE SOURCE'S OWN BOUND, DISCLOSED — working-set-based headroom (scheduler/budget.zig `DEFAULT_WORKING_SET_NUM 4 / DEN 5` = 80% of recommendedMaxWorkingSetSize) is carried as decision content with the honest caveat: it is a headroom ADMIT gate at open, NOT a lifetime holding bound, and this rule does NOT claim RAM-share superiority for it (that claim would contradict gpu_101's measured revert without its own evidence). THE ANTI-REGIME IS MEASURED (entries_119's GB10 negative): file-backed mmap GPU access on a DISCRETE/ATS-class device stalls 4.33–46.47 ms/launch vs <0.08 ms CPU gather — the wrap scopes to UMA/no-ATS paths (Apple-Silicon shared-storage view of host pages); discrete GPUs pay the transfer once into private memory instead of page-walking file-backed host memory. KINSHIP, compose never merge: gpu_216 `imported-host-memory-per-word-visibility-contract` is the HEAP sibling — a heap buffer handed to the device with per-word visibility semantics; THIS is the FILE-BACKED wrap arm (the source of the bytes is a file the OS re-backs, so eviction is free — a property a heap import does not have); entries_05 `prefault-admission-keyed-to-ram-headroom` owns the ADMISSION axis (one-time at-open pricing by headroom — this rule is its file-backed instance); gpu_101 `residency-hold-gated-ram-fraction-not-working-set` owns the HOLDING axis (what the OS must keep RESIDENT for the device — a clean read-only file-backed mapping cannot wire ~181 GB the way a residency set can; the OS evicts and the file re-backs, so the two rules disagree at different decision points, not with each other); entries_206 `persistent-residency-default-gates-on-system-ram` owns the boot-default RAM gate (the residency sibling); entries_119 `file-backed-mmap-gpu-ats-walk-stall` owns the anti-regime measurement. DECISION CONTENT: (a) a file-backed mapping that the GPU may read through is a REAL residency claim only on UMA — on discrete paths the same wrap is a page-walk stall class; (b) the admission is per-loader-at-open (never per-request): the wrap either lands once at load or the fallback owns the lane; (c) the fallback must be the CPU path that already worked — never a second, speculative GPU path; (d) the mmap is mapped PRIVATE+WRITE even though the CONTENT is read-only — the write bit licenses the GPU's shared view to fault pages in without COW; (e) sub-span wrapping is page-aligned and bounded by the device's max buffer length; a span the device cannot wrap is skipped, not fatal. REGIME: weight/state loading from a file-backed mmap on Apple-Silicon-class UMA devices where warm-start latency is dominated by the copy that zero-copy deletes; any loader whose fallback is pread/scratch-buffer staging. ANTI-REGIME: discrete/ATS devices (entries_119's measured stall — pread or one-time private upload instead); heap buffers (gpu_216's contract, different legality); a consumer that mutates the wrapped region expecting device-private state (the CPU and GPU share one page set — coherence is the POINT, not a hazard to avoid); Windows/Linux where the mapping primitive differs (the law is the ADMISSION+FALLBACK shape, not the mmap spelling). FIXTURE f626_r1: the admission ladder wraps in-limit spans zero-copy, falls back per-span on device refusal (the CPU view keeps serving), the flip legality is pinned to file-backed state (a heap buffer refuses the wrap arm), and the anti-regime classifier routes a discrete/ATS device to the pread lane. Source: CerebralCoding/refract @ `710fa4f3c3a4fdde93343bff5f2e3c8032e62bc8` (Apache-2.0), src/muse/metal_weights.zig:705-741 (the Zone-0 mmap + header verbatim above) + :778 (the catch-null fallback), src/metal/device.zig:141 (allocSharedNoCopy), src/metal/buffer.zig:72-77 (initNoCopy + max_buffer_length), src/metal/bridge.m:827-843 (newBufferWithBytesNoCopy, MTLResourceStorageModeShared) — every quote byte-verified at the pin 2026-12-28 (the T0b record's rfrt_io.zig:583-590 / metal_weights.zig:1880-1883 cites were stale layout spellings; the sites above are the verified ones). Batch 626 / Plan 613 / Research 617.".to_string(),
        ref_shape: r#"// naive: weights load through a CPU mmap, then EVERY tensor that the
// GPU will touch is copied into a device buffer at load — the whole
// copy is the load's warm-start cost, paid again every restart.
#![allow(dead_code)]

enum WeightSource {
    CpuMmap { bytes: Vec<u8> },
    DeviceOwned { bytes: Vec<u8> }, // the copy the wrap deletes
}

struct NaiveLoader {
    device_max: usize,
}

impl NaiveLoader {
    /// Every tensor: copy to device, even the huge resident ones.
    fn load(&self, tensor: &[u8]) -> WeightSource {
        debug_assert!(tensor.len() <= self.device_max);
        WeightSource::DeviceOwned {
            bytes: tensor.to_vec(), // the copy — warm start pays it
        }
    }

    /// The CPU view is DEAD after load: two storages, one used.
    fn serve(&self, src: &WeightSource) -> usize {
        match src {
            WeightSource::DeviceOwned { bytes } => bytes.len(),
            WeightSource::CpuMmap { bytes } => bytes.len(),
        }
    }
}

#[test]
fn every_tensor_pays_the_full_copy() {
    let loader = NaiveLoader { device_max: 1 << 20 };
    let weights = vec![7_u8; 4096];
    let src = loader.load(&weights);
    // the device buffer duplicates the whole tensor at load time
    assert_eq!(loader.serve(&src), 4096);
    match src {
        WeightSource::DeviceOwned { bytes } => assert_eq!(bytes.len(), 4096),
        _ => panic!("naive path always copies"),
    }
}
"#
        .to_string(),
        opt_pattern: r"// optimized: map the file page-aligned PRIVATE+WRITE once, wrap each
// in-limit span ZERO-COPY (the GPU reads the OS-owned pages), and fall
// back per-span on refusal — the CPU view keeps serving either way.
#![allow(dead_code)]

enum WrapOutcome {
    /// GPU reads the file-backed pages directly — no copy exists.
    ZeroCopy,
    /// Device refused the span; the CPU mmap keeps serving.
    CpuFallback,
}

struct WrapDevice {
    max_span: usize,
    /// UMA/no-ATS = file-backed GPU reads are sane; discrete/ATS = stall class.
    uma_no_ats: bool,
}

impl WrapDevice {
    fn wrap(&self, span_len: usize) -> Option<WrapOutcome> {
        if !self.uma_no_ats {
            return None; // the anti-regime: entries_119's measured stall
        }
        if span_len == 0 || span_len > self.max_span {
            return None; // per-span refusal — never fatal
        }
        Some(WrapOutcome::ZeroCopy)
    }
}

struct WrapLoader<'d> {
    device: &'d WrapDevice,
    /// The file-backed mapping: PRIVATE+WRITE even though content is
    /// read-only — the write bit licenses the GPU's shared view without COW.
    mapped_len: usize,
    file_backed: bool,
}

impl<'d> WrapLoader<'d> {
    /// One-shot at-open admission for one sub-span (page-aligned upstream).
    fn admit_span(&self, off: usize, len: usize) -> WrapOutcome {
        // Flip legality FIRST: a heap-backed buffer has no file to re-back
        // evicted pages — it must never take the zero-copy arm.
        if !self.file_backed {
            return WrapOutcome::CpuFallback;
        }
        // A span outside the mapping cannot wrap either.
        if off + len > self.mapped_len {
            return WrapOutcome::CpuFallback;
        }
        debug_assert!(off % 4096 == 0 || off + len <= self.mapped_len);
        match self.device.wrap(len) {
            Some(o) => o,
            // the fallback IS the error arm: CPU mmap keeps serving
            None => WrapOutcome::CpuFallback,
        }
    }

    /// Both outcomes serve the SAME bytes — one storage, two readers.
    fn serve(&self, o: &WrapOutcome, bytes: &[u8]) -> usize {
        let _ = o;
        bytes.len()
    }
}

#[test]
fn in_limit_spans_wrap_zero_copy() {
    let dev = WrapDevice { max_span: 8192, uma_no_ats: true };
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: true };
    assert!(matches!(loader.admit_span(0, 4096), WrapOutcome::ZeroCopy));
}

#[test]
fn refusal_falls_back_and_the_cpu_view_serves() {
    let dev = WrapDevice { max_span: 4096, uma_no_ats: true };
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: true };
    let out = loader.admit_span(0, 8192); // over the device max
    assert!(matches!(out, WrapOutcome::CpuFallback));
    // the same bytes serve under BOTH outcomes — the fallback is graceful
    let bytes = vec![1_u8; 8192];
    assert_eq!(loader.serve(&out, &bytes), 8192);
    assert_eq!(loader.serve(&WrapOutcome::ZeroCopy, &bytes), 8192);
}

#[test]
fn discrete_ats_device_refuses_the_whole_wrap() {
    // entries_119's anti-regime: 4.33-46.47 ms/launch stalls on GB10
    let dev = WrapDevice { max_span: 8192, uma_no_ats: false };
    assert!(dev.wrap(4096).is_none());
}

#[test]
fn heap_backed_state_is_not_a_file_backed_flip() {
    // the legality half: the flip is about FILE-BACKED page state;
    // a heap buffer has no file to re-back it, so the wrap arm refuses.
    let dev = WrapDevice { max_span: 8192, uma_no_ats: true };
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: false };
    let out = loader.admit_span(0, 4096);
    // debug_assert guards the legality contract; the model routes heap
    // state to the CpuFallback arm rather than claiming zero-copy.
    assert!(matches!(out, WrapOutcome::CpuFallback));
}
"
        .to_string(),
    }
}

fn target_hidden_drafter_kv_refresh_fused_draft_chain() -> KernelRule {
    KernelRule {
        rule_id: "target-hidden-drafter-kv-refresh-fused-draft-chain".to_string(),
        gpu_concept: r"MECHANISM (speculative drafting — the TARGET-HIDDEN drafter-KV correction at the post-verify boundary; category: dispatch + serving control): after a draft/verify round, the drafter's KV rows for the ACCEPTED positions are stale relative to what the target actually computed — the correction is to REWRITE those rows from the TARGET's captured verified post-norm hiddens, fused into the SAME command buffer that issues the next draft, never as a separate re-ingest round trip. THE LAW (refract 0.5.12 qwen3.8 MTP lane, source drafter.zig:301-315 + :2991 + :3549-3553 + :5305-5315, re-verified at the pin 2026-12-28): the pending-refresh carrier's doc names the mechanism verbatim: 'Contiguous accepted draft tokens `[d_0 .. d_{count-1}]` paired with Target's exact verified post-`final_norm` hiddens (`verify_normed_hidden_buf[0..count]`) for zero-drift KV refresh fused at the start of the next `draftCoarse2ChainZeroDrift` GPU CommandBuffer' — the chain kernel's own doc repeats the contract: 'Re-ingests accepted draft tokens `[d_0..d_{a-1}]` paired with Target's exact verified hiddens (`refresh_opt`) via fused KV-only batch at the start of the SAME CommandBuffer. Pins `self.pos = step_kv_base + 1` (step 0 exact Target-hidden KV entry only -> zero drift!)'. The verify side fills the carrier ONLY on accepted work (`if (outcome.accepted_count > 0)` → memcpy the accepted tokens + `target.lastHiddenSlice(0, use_normed_target_hidden)`), so a zero-acceptance round carries a zero-count refresh and the chain runs the incumbent path. FOUR contract halves: (1) THE DATA PATH IS A REWRITE, NOT A RE-INGEST — the target's OWN captured post-norm hiddens become the drafter's KV rows; there is no token-sequence replay through the drafter's ingest pipeline, no second prefill-shaped pass, and the rewrite rides the next draft's command buffer (fused KV-only batch at its start) — compose with gpu_222's forge Catchup face, which buckets WHICH catchup dispatches run by accept count over a re-ingest path (different data path, same decision point); (2) THE STEP-0 POSITION PIN IS A CENSUS-SIDE CONTRACT, NOT A CORRECTNESS CLAIM — the target verifies every draft, so stale drafter KV costs ACCEPTANCE RATE, never output correctness; the pin `slots[si].pos = step_kv_base + 1` ('step 0 exact Target-hidden KV entry only -> zero drift!') is the acceptance-census posture — this rule carries NO throughput or parity claim (the regrade framing); (3) THE SCOPE CARVE IS COARSE-2 ONLY — the refresh arms on the coarse-2 MTP path (`step_used_mtp_coarse2` gating the carrier fill at :5307); the legacy MTP path keeps its positional rollback (`rollbackTo` at :3140, used :3849/:5334) and never takes the rewrite; (4) THE CARRIER IS ZERO-COUNT-CLOSED — accepted_count == 0 leaves the refresh empty and the next chain verbatim incumbent; a partial acceptance refreshes exactly the accepted prefix. KINSHIP, compose never merge: gpu_222 `indirect-dispatch-gate-stops-draft-chain-device-side` owns the device-side gate that STOPS a draft chain mid-verify (acceptance-bucketed catchup dispatch, forge vocabulary); entries_177 `deferred-drafter-state-sync` defers the INACTIVE drafter's state sync (bounded buffers, flush at switch/stop/cap) — THIS CORRECTS the ACTIVE drafter's KV after acceptance (opposite directions per the B544 kinship convention, compose both ways); B526 `cascade-drafter-min-yield-arbitration` owns the free-vs-trained drafter ARBITRATION floor this lane's controller re-instantiates (the MTP-track face); the specdec-gate family (gpu_161 trio + gpu_124 + gpu_204) owns the serving-side acceptance gates over the same round. REGIME: any draft/verify serving loop where the drafter holds its own KV cache and the target's verified hidden states are ALREADY CAPTURED at the verify boundary (MTP twins, cascade drafters, assisted-generation stacks with a normed-hidden tap). ANTI-REGIME: drafters whose KV the target overwrites wholesale each round (no stale-row class); verify boundaries that do NOT capture hidden states (the rewrite needs the target's own hiddens — an ingest-replay path is forge Catchup's lane, not this one); correctness-bearing uses of the step-0 pin (a stale drafter KV must never be able to change EMITTED tokens — if it can, the verifier contract is broken upstream); the legacy rollback path (positional `rollbackTo` is the incumbent there — this rule never claims it). FIXTURE f626_r2: the step-0-KV drift reproducer (a stale drafter KV row diverges from the refreshed twin at the census level), the refreshed twin rewrites exactly the accepted prefix from the target's captured hiddens, the zero-acceptance round carries no refresh (byte-identical incumbent path), the coarse-2 scope refuses the legacy path (rollback stays), and the fixture asserts NO output parity (acceptance-census only — the plan's own bar). Source: CerebralCoding/refract @ `710fa4f3c3a4fdde93343bff5f2e3c8032e62bc8` (Apache-2.0), src/qwen38/drafter.zig:301-315 (the carrier docs verbatim above) + :2991 (the step-0 pin + its comment) + :3549-3553 (the chain doc) + :5305-5315 (the accepted_count>0 fill + lastHiddenSlice) + :3140/:3849/:5334 (the legacy rollbackTo carve) — every quote byte-verified at the pin 2026-12-28. Batch 626 / Plan 613 / Research 617.".to_string(),
        ref_shape: r"// naive: after each verify round the drafter's KV rows for accepted
// positions stay STALE — the next round re-ingests the accepted token
// sequence through the drafter's full pipeline (a prefill-shaped pass)
// to rebuild them, or skips the correction entirely and pays the
// acceptance rate.
#![allow(dead_code)]

struct NaiveDrafter {
    /// KV row per position; rows for accepted positions are STALE here.
    kv_rows: Vec<u64>,
}

impl NaiveDrafter {
    /// Round: verify happened elsewhere; accepted = which drafts survived.
    /// The naive path EITHER replays the whole ingest (expensive) or
    /// does nothing (acceptance decay).
    fn post_verify(&mut self, accepted: usize, target_hiddens: &[u64]) -> usize {
        if accepted == 0 {
            return 0; // stale rows carry forward — acceptance decays
        }
        // re-ingest: a prefill-shaped pass over the accepted tokens
        let mut work = 0;
        for (row, &hidden) in self.kv_rows.iter_mut().zip(target_hiddens).take(accepted) {
            *row = hidden.wrapping_add(0xDEAD); // simulate a rebuild pass
            work += 1;
        }
        work // the cost of a separate correction round trip
    }
}

#[test]
fn naive_correction_pays_a_separate_pass() {
    let mut d = NaiveDrafter { kv_rows: vec![1, 2, 3, 4] };
    let n = d.post_verify(2, &[10, 20, 30, 40]);
    assert_eq!(n, 2); // the re-ingest pass ran
    // rows rebuilt through a SECOND pipeline, not from captured state
    assert_eq!(d.kv_rows[0], 10u64.wrapping_add(0xDEAD));
}
"
        .to_string(),
        opt_pattern: r"// optimized: the verify boundary CAPTURES the target's post-norm
// hiddens beside the accepted tokens; the next draft's command buffer
// starts with a FUSED KV-only rewrite of exactly the accepted prefix —
// no re-ingest pass, no separate round trip, zero-acceptance carries
// nothing.
#![allow(dead_code)]

struct PendingRefresh {
    tokens: Vec<u32>,
    /// Target's own verified post-norm hiddens, captured at verify.
    hiddens: Vec<u64>,
}

struct RefreshingDrafter {
    kv_rows: Vec<u64>,
    coarse2_armed: bool,
}

impl RefreshingDrafter {
    /// Verify side: fill the carrier ONLY on accepted work.
    fn capture(&self, accepted: usize, toks: &[u32], target_hiddens: &[u64]) -> PendingRefresh {
        if accepted == 0 || !self.coarse2_armed {
            return PendingRefresh { tokens: vec![], hiddens: vec![] };
        }
        PendingRefresh {
            tokens: toks[..accepted].to_vec(),
            hiddens: target_hiddens[..accepted].to_vec(),
        }
    }

    /// The next chain's FIRST stage: rewrite accepted KV rows in place,
    /// fused — returns rows touched (0 = incumbent path, byte-identical).
    fn rewrite_kv(&mut self, refresh: &PendingRefresh) -> usize {
        for (row, &hidden) in self
            .kv_rows
            .iter_mut()
            .zip(&refresh.hiddens)
        {
            *row = hidden; // the target's own state, verbatim
        }
        refresh.hiddens.len()
    }
}

#[test]
fn refreshed_rows_carry_the_targets_own_hiddens() {
    let mut d = RefreshingDrafter { kv_rows: vec![7, 7, 7, 7], coarse2_armed: true };
    let r = d.capture(3, &[5, 6, 7, 8], &[100, 200, 300, 400]);
    let touched = d.rewrite_kv(&r);
    assert_eq!(touched, 3);
    assert_eq!(&d.kv_rows[..3], &[100, 200, 300]);
    assert_eq!(d.kv_rows[3], 7); // the un-accepted row untouched
}

#[test]
fn zero_acceptance_carries_no_refresh() {
    let mut d = RefreshingDrafter { kv_rows: vec![1, 2, 3], coarse2_armed: true };
    let r = d.capture(0, &[9, 9, 9], &[9, 9, 9]);
    assert!(r.tokens.is_empty() && r.hiddens.is_empty());
    assert_eq!(d.rewrite_kv(&r), 0); // incumbent path, byte-identical
    assert_eq!(d.kv_rows, vec![1, 2, 3]);
}

#[test]
fn legacy_path_never_takes_the_rewrite() {
    // the scope carve: legacy MTP keeps positional rollback
    let legacy = RefreshingDrafter { kv_rows: vec![1], coarse2_armed: false };
    let r = legacy.capture(1, &[4], &[40]);
    assert!(r.hiddens.is_empty()); // carrier closed off the coarse-2 path
}

#[test]
fn step0_pin_is_census_side_not_parity() {
    // THE BAR: no output-parity claim. The refreshed twin and the stale
    // twin may emit identical tokens (the target verifies everything);
    // what differs is the ACCEPTANCE CENSUS, which this fixture models
    // as a count, never as an emitted-token identity.
    let mut stale = RefreshingDrafter { kv_rows: vec![1, 1], coarse2_armed: true };
    let mut fresh = RefreshingDrafter { kv_rows: vec![1, 1], coarse2_armed: true };
    let r_fresh = fresh.capture(2, &[3, 4], &[50, 60]);
    let _ = fresh.rewrite_kv(&r_fresh);
    let _ = stale.rewrite_kv(&PendingRefresh { tokens: vec![], hiddens: vec![] });
    // both stacks are VALID verifiers — the census (acceptance) is the
    // only observable this rule prices, and the fixture refuses to
    // assert emitted-token equality between them.
    assert_eq!(fresh.kv_rows.len(), stale.kv_rows.len()); // shape only
}
"
        .to_string(),
    }
}
