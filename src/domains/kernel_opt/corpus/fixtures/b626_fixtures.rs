//! Batch 626 `kernel_opt` fixture preflight — the CerebralCoding/refract
//! delta batch (Plan 613 / Research 617). Source: refract @
//! `710fa4f3c3a4fdde93343bff5f2e3c8032e62bc8` (Apache-2.0). ORIGINAL MODELS
//! ONLY (the transcription law — the Zig/Metal source is never pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b626_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f626_r1 (file-backed-mmap-gpu-wrap-headroom-admission-fallback):
//!   the ABSENCE arm (no admission ladder = every tensor copied),
//!   the FALLBACK-REFUSAL arm (device refusal falls to the CPU view,
//!   never fatal), the HEADROOM-TAMPER arm (a cap moved below the
//!   span demotes that span, never the load), and the LEGALITY-FLIP
//!   arm (heap-backed state cannot take the file-backed wrap).
//! - f626_r2 (target-hidden-drafter-kv-refresh-fused-draft-chain):
//!   the STEP-0-KV DRIFT reproducer (stale rows diverge from the
//!   refreshed twin at census level), the refreshed twin rewrites
//!   exactly the accepted prefix from captured target hiddens, the
//!   ZERO-ACCEPTANCE arm carries nothing (incumbent path), the
//!   DFLASH/SUFFIX-TRACK CARVE-OUT arm (legacy rollback path refuses
//!   the rewrite), and the NO-PARITY arm (the fixture refuses to
//!   assert emitted-token identity between twins — census only).

// ─────────────────────────────────────────────────────────────
// f626_r1 — the file-backed wrap admission ladder
// ─────────────────────────────────────────────────────────────

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum WrapOutcome {
    ZeroCopy,
    CpuFallback,
}

struct WrapDevice {
    max_span: usize,
    uma_no_ats: bool,
}

impl WrapDevice {
    fn wrap(&self, span_len: usize) -> Option<WrapOutcome> {
        if !self.uma_no_ats {
            return None;
        }
        if span_len == 0 || span_len > self.max_span {
            return None;
        }
        Some(WrapOutcome::ZeroCopy)
    }
}

struct WrapLoader<'d> {
    device: &'d WrapDevice,
    mapped_len: usize,
    file_backed: bool,
}

impl<'d> WrapLoader<'d> {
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
        match self.device.wrap(len) {
            Some(o) => o,
            None => WrapOutcome::CpuFallback,
        }
    }

    /// The naive absence arm: every tensor copied at load.
    fn naive_copy(&self, len: usize) -> usize {
        len // the copy the wrap deletes
    }

    /// Byte passes at load: zero-copy = the wrap only; fallback = one copy.
    fn load_traffic(&self, spans: &[(usize, usize)]) -> (usize, usize) {
        let mut zero_copy_bytes = 0;
        let mut copied_bytes = 0;
        for &(off, len) in spans {
            match self.admit_span(off, len) {
                WrapOutcome::ZeroCopy => zero_copy_bytes += len,
                WrapOutcome::CpuFallback => copied_bytes += len,
            }
        }
        (zero_copy_bytes, copied_bytes)
    }
}

#[test]
fn f626_r1_absence_arm_every_tensor_copies() {
    // Without the admission ladder the naive path copies EVERY tensor.
    let dev = WrapDevice { max_span: 8192, uma_no_ats: true };
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: true };
    let total: usize = [4096, 4096].iter().sum();
    assert_eq!(loader.naive_copy(total), 8192); // full copy
    let (zc, copied) = loader.load_traffic(&[(0, 4096), (4096, 4096)]);
    assert_eq!(zc, 8192); // the ladder deletes the whole copy
    assert_eq!(copied, 0);
}

#[test]
fn f626_r1_fallback_refusal_arm_not_fatal() {
    // A span the device cannot wrap falls to the CPU view — the load
    // completes either way; the fallback IS the error arm.
    let dev = WrapDevice { max_span: 4096, uma_no_ats: true };
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: true };
    let (zc, copied) = loader.load_traffic(&[(0, 4096), (4096, 8192)]);
    assert_eq!(zc, 4096); // the in-limit span wrapped
    assert_eq!(copied, 8192); // the refused span fell back, load survived
}

#[test]
fn f626_r1_headroom_tamper_arm_demotes_only_the_span() {
    // Tamper: the device cap moves BELOW one span — only that span
    // demotes; the load never blocks and other spans keep wrapping.
    let dev = WrapDevice { max_span: 1024, uma_no_ats: true }; // tampered down
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: true };
    let (zc, copied) = loader.load_traffic(&[(0, 512), (4096, 4096)]);
    assert_eq!(zc, 512); // the small span still wraps
    assert_eq!(copied, 4096); // the big span demoted, nothing fatal
}

#[test]
fn f626_r1_legality_flip_arm_heap_cannot_wrap() {
    // The flip legality is FILE-BACKED-specific: heap-backed state has
    // no file to re-back evicted pages, so the wrap arm must refuse it
    // rather than claim zero-copy. Modeled: the loader's file_backed
    // flag routes heap state to CpuFallback (the load-time assert).
    let dev = WrapDevice { max_span: 8192, uma_no_ats: true };
    let loader = WrapLoader { device: &dev, mapped_len: 16384, file_backed: false };
    let out = loader.admit_span(0, 4096);
    assert_eq!(out, WrapOutcome::CpuFallback);
}

#[test]
fn f626_r1_anti_regime_discrete_ats_routes_to_pread() {
    // entries_119's measured GB10 negative: file-backed GPU ATS walks
    // stall 4.33-46.47 ms/launch vs <0.08 ms CPU gather. The classifier
    // routes a discrete/ATS device to the pread lane wholesale.
    let dev = WrapDevice { max_span: 1 << 30, uma_no_ats: false };
    let loader = WrapLoader { device: &dev, mapped_len: 1 << 20, file_backed: true };
    let (zc, copied) = loader.load_traffic(&[(0, 4096), (4096, 4096)]);
    assert_eq!(zc, 0); // nothing wraps on the anti-regime class
    assert_eq!(copied, 8192); // everything takes the staging path
}

// ─────────────────────────────────────────────────────────────
// f626_r2 — the target-hidden drafter-KV refresh
// ─────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
struct PendingRefresh {
    tokens: Vec<u32>,
    hiddens: Vec<u64>,
}

impl PendingRefresh {
    fn empty() -> Self {
        Self { tokens: vec![], hiddens: vec![] }
    }
}

struct RefreshingDrafter {
    kv_rows: Vec<u64>,
    coarse2_armed: bool,
}

impl RefreshingDrafter {
    fn capture(&self, accepted: usize, toks: &[u32], target_hiddens: &[u64]) -> PendingRefresh {
        if accepted == 0 || !self.coarse2_armed {
            return PendingRefresh::empty();
        }
        PendingRefresh {
            tokens: toks[..accepted].to_vec(),
            hiddens: target_hiddens[..accepted].to_vec(),
        }
    }

    fn rewrite_kv(&mut self, refresh: &PendingRefresh) -> usize {
        for (row, &hidden) in self.kv_rows.iter_mut().zip(&refresh.hiddens) {
            *row = hidden;
        }
        refresh.hiddens.len()
    }
}

/// The verify boundary models the TARGET's captured post-norm hiddens.
fn verify_capture_hiddens(n: usize) -> Vec<u64> {
    (0..n).map(|i| 1000 + i as u64).collect()
}

#[test]
fn f626_r2_step0_drift_reproducer_vs_refreshed_twin() {
    // THE DRIFT: a stale twin's accepted-position KV rows diverge from
    // the refreshed twin's. The census models row identity — the stale
    // twin carries pre-verify rows; the refreshed twin carries the
    // target's own hiddens. The divergence is at the KV row level
    // (acceptance-census state), NEVER an emitted-token claim.
    let stale = RefreshingDrafter { kv_rows: vec![1, 2, 3, 4], coarse2_armed: true };
    let mut fresh = RefreshingDrafter { kv_rows: vec![1, 2, 3, 4], coarse2_armed: true };
    let hiddens = verify_capture_hiddens(4);
    let r = fresh.capture(3, &[7, 8, 9, 10], &hiddens);
    let touched = fresh.rewrite_kv(&r);
    assert_eq!(touched, 3);
    // refreshed rows = the target's own state
    assert_eq!(&fresh.kv_rows[..3], &[1000, 1001, 1002]);
    // stale rows keep their pre-verify values — the drift exists
    assert_eq!(&stale.kv_rows[..3], &[1, 2, 3]);
    assert_ne!(&fresh.kv_rows[..3], &stale.kv_rows[..3]);
}

#[test]
fn f626_r2_refresh_rewrites_exactly_the_accepted_prefix() {
    let mut d = RefreshingDrafter { kv_rows: vec![0, 0, 0, 0], coarse2_armed: true };
    let hiddens = verify_capture_hiddens(4);
    let r = d.capture(2, &[5, 6, 7, 8], &hiddens);
    assert_eq!(r.tokens, vec![5, 6]); // only the accepted tokens carried
    assert_eq!(r.hiddens, vec![1000, 1001]); // only their hiddens
    d.rewrite_kv(&r);
    assert_eq!(&d.kv_rows[..2], &[1000, 1001]);
    assert_eq!(&d.kv_rows[2..], &[0, 0]); // un-accepted rows untouched
}

#[test]
fn f626_r2_zero_acceptance_carries_nothing() {
    let mut d = RefreshingDrafter { kv_rows: vec![1, 2, 3], coarse2_armed: true };
    let before = d.kv_rows.clone();
    let r = d.capture(0, &[9, 9, 9], &verify_capture_hiddens(3));
    assert!(r.tokens.is_empty() && r.hiddens.is_empty());
    assert_eq!(d.rewrite_kv(&r), 0);
    assert_eq!(d.kv_rows, before); // byte-identical incumbent path
}

#[test]
fn f626_r2_dflash_suffix_track_carve_out() {
    // The scope carve: the legacy track (rollbackTo / suffix-draft
    // cascade lane) never takes the rewrite — its carrier is closed.
    let legacy = RefreshingDrafter { kv_rows: vec![1, 2], coarse2_armed: false };
    let r = legacy.capture(2, &[4, 5], &verify_capture_hiddens(2));
    assert_eq!(r, PendingRefresh::empty()); // the legacy path stays incumbent
}

#[test]
fn f626_r2_no_parity_claim() {
    // THE BAR (the plan's own clause): the step-0 fixture must NOT
    // claim output parity. Both twins are valid verifiers; the rule
    // prices the ACCEPTANCE CENSUS only. This test asserts census-shape
    // facts and REFUSES to compare emitted tokens (modeled as absent).
    let mut fresh = RefreshingDrafter { kv_rows: vec![9, 9], coarse2_armed: true };
    let r = fresh.capture(1, &[3], &verify_capture_hiddens(1));
    fresh.rewrite_kv(&r);
    // census-shape facts: the refresh happened and carried the target
    // state; no emitted-token equality is asserted anywhere here.
    assert_eq!(fresh.kv_rows[0], 1000);
    // and the refresh carrier is census-side state, not output state:
    assert_eq!(r.tokens.len(), 1);
    assert_eq!(r.hiddens.len(), 1);
}

#[test]
fn f626_r2_step0_pin_models_the_position_contract() {
    // The step-0 pin: the next chain's step 0 reads the exact
    // Target-hidden KV entry (pos = step_kv_base + 1) — modeled as the
    // refresh landing AT the accepted-prefix base, one row per accept.
    let mut d = RefreshingDrafter { kv_rows: vec![0; 6], coarse2_armed: true };
    let hiddens = verify_capture_hiddens(6);
    let accepted = 4;
    let r = d.capture(accepted, &[1, 2, 3, 4, 5, 6], &hiddens);
    d.rewrite_kv(&r);
    // rows [0..accepted] = the target's state at those positions;
    // step 0 of the next chain reads row `step_kv_base + 1` = the first
    // accepted row — the exact Target-hidden entry.
    let step_kv_base = 0usize;
    let step0_row = d.kv_rows[step_kv_base + 1 - 1]; // the pinned entry
    assert_eq!(step0_row, 1000); // the target's own hidden, verbatim
}
