//! Batch 508 `rust_perf` fixture preflight — the mlx-serve v26.12.3 delta
//! (Plan 487 / Research 515). Source: ddalcu/mlx-serve @
//! 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta
//! window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT):
//! ORIGINAL MODELS ONLY (the transcription law — original reproductions
//! of the DECISIONS, zero source text pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b508_perf b508_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f508_r1a`  the R1 admission-bill DECISION TABLE over modelled rows:
//!   a 0 sentinel bills the static figure; measured < static bills the
//!   measured figure (admission widens); measured > static bills the
//!   static figure (never narrows a published default). The two-sizer
//!   arms: one sizer billing the clamped figure beside one billing the
//!   static figure fires the #1694 shrink hazard; both billing the same
//!   figure is clean. The provenance arm: the load's own delta is the
//!   admissible clamp source; a sampled estimate is refused.
//! - `f508_r2a`  the R2 scoped-allocator DECISION TABLE: a bulk transient
//!   owner at/over the 256 KiB threshold on a retaining host allocator
//!   routes page-backed (free returns pages); a hot per-step buffer
//!   stays on the fast allocator; Debug/test builds fall back so leak
//!   checking stays intact; a non-retaining platform needs no scope.
//!   The threshold arm: a 200 KiB parse under 256 KiB stays fast (both
//!   sides priced — at-threshold routes page-backed). The misroute arm:
//!   a hot per-step buffer routed page-backed reads MISROUTED — the
//!   mmap-per-step cost the scope exists to avoid.
//! - `f508_r4a`  the R4 compat-fallback observability DECISION TABLE:
//!   first sight logs info + the counter increments; a repeat demotes
//!   to debug + the counter STILL increments; metrics absent skips the
//!   counter but the first-sight log stays info; the strict opt-out
//!   returns the typed error in the CALLING API's shape (no fallback,
//!   no counter, no log). The collision arm: a hash collision demotes
//!   a LOG line only — the metric never loses a count.

#![allow(dead_code)]

use std::process::exit;

static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ════════════════════════════════════════════════════════════════════
// R1 vocabulary — the admission-bill clamp (modelled, std-only).
// ════════════════════════════════════════════════════════════════════

/// The one-directional clamp of the law: min(measured, static), the
/// 0 sentinels first. Decision content — the fixture asserts the
/// ARITHMETIC of the verdict, never a wall-clock.
fn billed_resident(measured: u64, static_bill: u64) -> u64 {
    if measured == 0 {
        return static_bill; // measurement absent -> the static bill
    }
    if static_bill == 0 {
        return measured; // no static default -> the measured delta
    }
    measured.min(static_bill) // widening-only clamp
}

/// Where the clamp's measurement came from (the provenance axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClampSource {
    /// stamped by the load as the delta across this model's own weight
    /// load — the admissible source.
    OwnLoadDelta,
    /// a sampled estimate (an every-Nth-alloc probe) — an under-measured
    /// sample admits past real capacity while wearing a measurement's
    /// authority: refused as a clamp source.
    SampledEstimate,
}

fn clamp_source_admissible(src: ClampSource) -> bool {
    matches!(src, ClampSource::OwnLoadDelta)
}

/// The two-sizer agreement axis (the #1694 shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SizerAgreement {
    /// both sizers bill the same figure — no hazard.
    Agreement,
    /// one bills the clamped figure, the other the static figure —
    /// the widened chunk's reserve pairs with the static figure and
    /// the re-decided context shrinks.
    Disagreement,
}

fn sizer_pair_hazard(bill_a: u64, bill_b: u64) -> SizerAgreement {
    if bill_a == bill_b {
        SizerAgreement::Agreement
    } else {
        SizerAgreement::Disagreement
    }
}

// ════════════════════════════════════════════════════════════════════
// R2 vocabulary — the scoped bulk-owner allocator (modelled).
// ════════════════════════════════════════════════════════════════════

const LARGE_THRESHOLD: usize = 256 * 1024;

/// The owner classes the scope distinguishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OwnerClass {
    /// known bulk transient: tokenizer JSON parse / tables / SSD-tier
    /// safetensors staging.
    BulkTransient,
    /// hot per-step decode buffers — never page-backed.
    HotPerStep,
}

/// The host allocator's large-free behavior (the retention axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HostAllocator {
    /// macOS libmalloc-class: keeps freed large regions as dirty pages
    /// (even across `malloc_zone_pressure_relief`).
    RetainsLargeFrees,
    /// returns large frees to the OS anyway — no retention to fix.
    ReturnsLargeFrees,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BuildMode {
    DebugOrTest,
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    /// page-backed: `free()` unmaps and returns the pages to the OS.
    PageBacked,
    /// the fast allocator (under-threshold bulk + hot per-step).
    Fast,
    /// the caller's fallback (Debug/tests, non-retaining platforms) —
    /// "no scope needed" in the table's vocabulary.
    Fallback,
}

/// The scoped gate as a runtime model of the source's comptime gate.
fn scoped_route(owner: OwnerClass, bytes: usize, host: HostAllocator, mode: BuildMode) -> Route {
    if mode == BuildMode::DebugOrTest || host == HostAllocator::ReturnsLargeFrees {
        return Route::Fallback;
    }
    match owner {
        OwnerClass::BulkTransient if bytes >= LARGE_THRESHOLD => Route::PageBacked,
        _ => Route::Fast,
    }
}

/// The misroute audit: a page-backed route on a HOT per-step owner is
/// the mmap-per-step cost the scope exists to avoid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Audit {
    Ok,
    Misrouted,
}

fn audit_route(route: Route, owner: OwnerClass) -> Audit {
    match (route, owner) {
        (Route::PageBacked, OwnerClass::HotPerStep) => Audit::Misrouted,
        _ => Audit::Ok,
    }
}

// ════════════════════════════════════════════════════════════════════
// R4 vocabulary — the compat-fallback observability contract (modelled).
// ════════════════════════════════════════════════════════════════════

const WORDS: usize = 64; // 64 x u64 = 4096 hashed bits (the source's set)

/// FNV-1a 64 — a deterministic std-only stand-in for the source's
/// Wyhash; the SLOT ARITHMETIC (word = h>>6 truncated to the word
/// count, bit = low bits) is the decision content, not the hash choice.
fn h64(id: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in id.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The 4096-bit hashed first-sight set (fetchOr semantics, modelled
/// non-atomically — single-threaded fixture).
struct SeenBits {
    bits: [u64; WORDS],
}

impl SeenBits {
    fn new() -> Self {
        Self { bits: [0; WORDS] }
    }

    fn slot_of(id: &str) -> (usize, u64) {
        let h = h64(id);
        let word = ((h >> 6) as usize) % WORDS;
        let bit = 1u64 << (h & 63);
        (word, bit)
    }

    /// true = first sight (the returned previous bits did not carry ours).
    fn first_sight(&mut self, id: &str) -> bool {
        let (word, bit) = Self::slot_of(id);
        self.first_sight_at(word, bit)
    }

    /// The slot-level form — what a hash COLLISION does to firstSight:
    /// a different id landing in an already-set slot reads already-seen.
    fn first_sight_at(&mut self, word: usize, bit: u64) -> bool {
        let prev = self.bits[word];
        self.bits[word] = prev | bit;
        prev & bit == 0
    }

    /// A non-stamping membership probe (for the strict-arm assertion).
    fn contains(&self, id: &str) -> bool {
        let (word, bit) = Self::slot_of(id);
        self.bits[word] & bit != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LogLevel {
    Info,
    Debug,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FallbackDecision {
    /// the default is served, observably.
    ServeDefault { level: LogLevel, counted: bool },
    /// the strict opt-out: typed error in the CALLING API's shape —
    /// no fallback, no counter, no log, nothing stamped.
    StrictTypedError,
}

/// The modelled handler over a forced slot (the collision arm keys on
/// it; the id-form derives the slot and delegates).
fn handle_unknown_model_at(
    seen: &mut SeenBits,
    counter: &mut Option<u64>,
    word: usize,
    bit: u64,
    strict: bool,
) -> FallbackDecision {
    if strict {
        return FallbackDecision::StrictTypedError;
    }
    let level = if seen.first_sight_at(word, bit) {
        LogLevel::Info
    } else {
        LogLevel::Debug
    };
    if let Some(c) = counter.as_mut() {
        *c += 1; // counted REGARDLESS of level
    }
    FallbackDecision::ServeDefault {
        level,
        counted: counter.is_some(),
    }
}

fn handle_unknown_model(
    seen: &mut SeenBits,
    counter: &mut Option<u64>,
    id: &str,
    strict: bool,
) -> FallbackDecision {
    let (word, bit) = SeenBits::slot_of(id);
    handle_unknown_model_at(seen, counter, word, bit, strict)
}

fn main() {
    // ── f508_r1a — the admission-bill decision table. ───────────────
    // 1. No measurement (the 0 sentinel) -> billed at the static bill.
    report(
        "f508_r1a_1_no_measurement_bills_static",
        billed_resident(0, 900) == 900,
        "a 0 sentinel must bill the static figure",
    );

    // 2. measured < static -> billed at the measured figure (admission
    //    widens past the conservative static default).
    report(
        "f508_r1a_2_lower_measured_widens",
        billed_resident(600, 900) == 600,
        "a lower measured must bill at measured — admission widens",
    );

    // 3. measured > static -> billed at the STATIC figure (the clamp
    //    never narrows below the static bill / re-tightens a default).
    report(
        "f508_r1a_3_higher_measured_never_narrows",
        billed_resident(1200, 900) == 900,
        "a higher measured must bill at static — never re-tightens",
    );

    // 4. The #1694 pairing hazard: the chunk-pin sizer bills the
    //    clamped figure while the context-limit sizer bills static —
    //    the hazard FIRES.
    report(
        "f508_r1a_4_sizer_disagreement_fires_hazard",
        sizer_pair_hazard(billed_resident(600, 900), 900) == SizerAgreement::Disagreement,
        "one sizer on the clamp + one on static must read Disagreement (#1694)",
    );

    // 5. Both sizers call the SAME function — no hazard.
    let clamped = billed_resident(600, 900);
    report(
        "f508_r1a_5_sizer_agreement_clean",
        sizer_pair_hazard(clamped, clamped) == SizerAgreement::Agreement,
        "both sizers billing the same figure must read Agreement",
    );

    // 6. Provenance: the load's own delta is the admissible clamp source.
    report(
        "f508_r1a_6_own_load_delta_admissible",
        clamp_source_admissible(ClampSource::OwnLoadDelta),
        "the load's own weight-load delta must be the admissible source",
    );

    // 7. Provenance: a sampled estimate is REFUSED (an under-measured
    //    sample can admit past real capacity).
    report(
        "f508_r1a_7_sampled_estimate_refused",
        !clamp_source_admissible(ClampSource::SampledEstimate),
        "a sampled estimate must be refused as a clamp source",
    );

    // ── f508_r2a — the scoped-allocator decision table. ─────────────
    // 8. Bulk transient >= threshold on a retaining allocator ->
    //    page-backed (free returns pages to the OS).
    let r = scoped_route(
        OwnerClass::BulkTransient,
        2 * 1024 * 1024,
        HostAllocator::RetainsLargeFrees,
        BuildMode::Release,
    );
    report(
        "f508_r2a_8_bulk_transient_page_backed",
        r == Route::PageBacked && audit_route(r, OwnerClass::BulkTransient) == Audit::Ok,
        "a bulk transient owner >= threshold on a retaining host must route page-backed",
    );

    // 9. A hot per-step buffer -> the fast allocator (never page-backed).
    report(
        "f508_r2a_9_hot_per_step_stays_fast",
        scoped_route(
            OwnerClass::HotPerStep,
            16 * 1024,
            HostAllocator::RetainsLargeFrees,
            BuildMode::Release,
        ) == Route::Fast,
        "a hot per-step buffer must stay on the fast allocator",
    );

    // 10. Debug/test builds -> the fallback (leak checking intact) —
    //     even for a qualifying bulk transient owner.
    report(
        "f508_r2a_10_debug_test_fallback",
        scoped_route(
            OwnerClass::BulkTransient,
            2 * 1024 * 1024,
            HostAllocator::RetainsLargeFrees,
            BuildMode::DebugOrTest,
        ) == Route::Fallback,
        "Debug/test builds must fall back so leak checking stays intact",
    );

    // 11. A non-retaining platform -> no scope needed (the fallback).
    report(
        "f508_r2a_11_non_retaining_platform_no_scope",
        scoped_route(
            OwnerClass::BulkTransient,
            2 * 1024 * 1024,
            HostAllocator::ReturnsLargeFrees,
            BuildMode::Release,
        ) == Route::Fallback,
        "a platform whose allocator returns large frees needs no scope",
    );

    // 12. The threshold arm, both sides: a 200 KiB parse under the
    //     256 KiB threshold stays fast; at-threshold routes page-backed.
    report(
        "f508_r2a_12_threshold_split_both_sides",
        scoped_route(
            OwnerClass::BulkTransient,
            200 * 1024,
            HostAllocator::RetainsLargeFrees,
            BuildMode::Release,
        ) == Route::Fast
            && scoped_route(
                OwnerClass::BulkTransient,
                LARGE_THRESHOLD,
                HostAllocator::RetainsLargeFrees,
                BuildMode::Release,
            ) == Route::PageBacked,
        "under-threshold stays fast AND at-threshold routes page-backed",
    );

    // 13. The misroute arm: a hot per-step buffer routed page-backed
    //     reads MISROUTED — the mmap-per-step cost the scope avoids.
    report(
        "f508_r2a_13_hot_per_step_page_backed_is_misrouted",
        audit_route(Route::PageBacked, OwnerClass::HotPerStep) == Audit::Misrouted,
        "a page-backed hot per-step buffer must audit MISROUTED",
    );

    // ── f508_r4a — the compat-fallback observability table. ─────────
    // 14. First sight -> info + the counter increments.
    let mut seen = SeenBits::new();
    let mut counter = Some(0u64);
    let d = handle_unknown_model(&mut seen, &mut counter, "alpha", false);
    report(
        "f508_r4a_14_first_sight_info_counted",
        d == FallbackDecision::ServeDefault {
            level: LogLevel::Info,
            counted: true,
        } && counter == Some(1),
        "a first-sight fallback must log info AND increment the counter",
    );

    // 15. A repeat -> debug + the counter STILL increments.
    let d = handle_unknown_model(&mut seen, &mut counter, "alpha", false);
    report(
        "f508_r4a_15_repeat_debug_counter_still_increments",
        d == FallbackDecision::ServeDefault {
            level: LogLevel::Debug,
            counted: true,
        } && counter == Some(2),
        "a repeat fallback must demote to debug AND still increment",
    );

    // 16. Metrics absent -> the counter is skipped but the first-sight
    //     log stays info.
    let mut seen = SeenBits::new();
    let mut counter: Option<u64> = None;
    let d = handle_unknown_model(&mut seen, &mut counter, "gamma", false);
    report(
        "f508_r4a_16_metrics_absent_log_still_info",
        d == FallbackDecision::ServeDefault {
            level: LogLevel::Info,
            counted: false,
        } && counter.is_none(),
        "metrics-absent must skip the counter but keep the first-sight log at info",
    );

    // 17. The strict opt-out -> the typed error in the CALLING API's
    //     shape: no fallback, no counter, nothing stamped.
    let mut seen = SeenBits::new();
    let mut counter = Some(0u64);
    let d = handle_unknown_model(&mut seen, &mut counter, "delta", true);
    report(
        "f508_r4a_17_strict_typed_error_no_fallback",
        d == FallbackDecision::StrictTypedError && counter == Some(0) && !seen.contains("delta"),
        "the strict opt-out must return the typed error with nothing counted or stamped",
    );

    // 18. The collision arm: a hash collision (a DIFFERENT id forced
    //     into an already-set slot) demotes the LOG line to debug only —
    //     the metric never loses a count.
    let mut seen = SeenBits::new();
    let mut counter = Some(0u64);
    let _ = handle_unknown_model(&mut seen, &mut counter, "alpha", false);
    let (word, bit) = SeenBits::slot_of("alpha");
    let d = handle_unknown_model_at(&mut seen, &mut counter, word, bit, false);
    report(
        "f508_r4a_18_collision_demotes_log_only",
        d == FallbackDecision::ServeDefault {
            level: LogLevel::Debug,
            counted: true,
        } && counter == Some(2),
        "a collision must demote the log line only — the metric still counts",
    );

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b508_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
