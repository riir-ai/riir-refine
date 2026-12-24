//! Batch 508 — the mlx-serve v26.12.3 delta `rust_perf` half (Plan 487 /
//! Research 515).
//!
//! Source: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb
//! (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD
//! == pin EXACT, every quote byte-verified).
//!
//! THREE rules, all decision-content/suggestion-only
//! Not-benchable-by-domain (`bench_spec` unset — these compile only under
//! non-bench postures):
//! - R1 `measured-resident-clamped-at-static-bill` (measurement-honesty,
//!   A− LEAD) — the admission bill clamps ONE-directionally at
//!   min(measured, static), BOTH sizers (chunk pin, context limit) must
//!   bill the SAME figure (#1694), and the clamp source is the load's
//!   own delta, never a sample.
//! - R2 `bulk-owner-page-backed-scoped-allocator` (allocation) — bulk
//!   transient owners ≥ 256 KiB route page-backed at the ALLOCATION
//!   SITE so `free()` returns pages to a retaining host allocator; hot
//!   per-step buffers stay on the fast allocator; Debug/tests fall
//!   back so leak checking stays intact.
//! - R4 `compat-fallback-observable-once` (measurement-honesty) — a
//!   compatibility fallback is OBSERVABLE: first-sight info / repeat
//!   debug over a 4096-bit hashed set (a collision only demotes a log
//!   line), an always-incrementing counter, and the strict opt-out in
//!   the CALLING API's own error shape.
//!
//! Fixture: `fixtures/b508_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B508.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b508_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the A− LEAD (zero corpus owner at dedup: greps
        // resident_bill / admission pin / static bill / measured resident /
        // sized_resident hit only an unrelated "admission pins the load
        // shapes" wasm comment in validators/interp.rs). KIN:
        // capacity-exceeded-silent-fallback-not-refusal (B330) owns the
        // silent-fallback REFUSAL axis, not a billing clamp;
        // reserve-then-commit-capacity-accounting (entries_58) owns the
        // reserve/commit split — compose both directions, never a face. ──
        PerfRule {
            rule_id: "measured-resident-clamped-at-static-bill".to_string(),
            name: "an admission bill clamps ONE-directionally at min(measured, static) — a lower measured widens admission, a higher one never narrows below the static bill, and BOTH sizers (chunk pin, context limit) must bill the SAME figure or the widened chunk's reserve pairs with the static figure and the re-decided context shrinks".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE NARROWING TRAP: the bill uses max so a measured resident HIGHER
// than the static bill re-tightens a published default — the
// measurement participates in the tightening direction. The law is
// one-directional: min(measured, static) — a higher measured never
// narrows the bill below the static figure.
fn billed_resident_narrows(measured: u64, static_bill: u64) -> u64 {
    if measured == 0 {
        return static_bill;
    }
    measured.max(static_bill) // WRONG direction: re-tightens on a high read
}

// THE PAIRING TRAP (the #1694 shape): the chunk-pin sizer bills the
// clamped figure (admission widens on a lower measured) while the
// context-limit sizer still bills the STATIC figure — the widened
// chunk's reserve pairs with the static figure and the re-decided
// context SHRINKS.
fn chunk_pin_bill(measured: u64, static_bill: u64) -> u64 {
    measured.min(static_bill) // widening clamp — fine ON ITS OWN
}
fn context_limit_bill(_measured: u64, static_bill: u64) -> u64 {
    static_bill // static only — the pair now bills DIFFERENT figures
}

// THE PROVENANCE TRAP: the clamp source is a SAMPLED estimate rather
// than the load's own delta — an under-measured sample admits past
// real capacity while wearing a measurement's authority.
let measured_resident = sample_resident_every_64th_alloc(); // NOT the load's delta
let chunk_bill = chunk_pin_bill(measured_resident, static_bill);"#
                .to_string(),
            fixed_code: r#"// THE FIXED POSTURE: min(measured, static), the 0 sentinels first,
// the clamp source pinned to the load's own delta, and BOTH sizers
// billing the SAME figure.
fn billed_resident(measured: u64, static_bill: u64) -> u64 {
    if measured == 0 {
        return static_bill; // no measurement -> the static bill
    }
    if static_bill == 0 {
        return measured; // no static default -> the measured delta
    }
    measured.min(static_bill) // widening-only clamp: lower widens,
                              // higher never narrows below static
}

// Provenance: the measurement is stamped by the load as the delta
// across THIS model's own weight load — never a sampled estimate
// (an under-measured sample could admit past real capacity).
// let measured_resident = load_delta_after_this_models_weight_load();

// BOTH sizers (chunk pin, context limit) call the SAME function —
// the widened chunk's reserve and the re-decided context read the one
// figure, so the #1694 shrink cannot form.
let static_bill = published_default_resident();
let chunk_pin_bill = billed_resident(measured_resident, static_bill);
let context_limit_bill = billed_resident(measured_resident, static_bill);
debug_assert_eq!(chunk_pin_bill, context_limit_bill);"#
                .to_string(),
            context_notes: Some("GRADE: A− decision content, suggestion-only NotBenchable-by-domain — the win metric is ADMISSION-HONESTY (a booking pair that can admit past real capacity or shrink a decided context), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchor src/sdk/config/model.zig:1322-1324 (pub fn sizedResident) + docstring 1317-1321 — attributed verbatim: \"The resident a sizer bills: the measured delta where it is lower, the static bill elsewhere — and the static bill when no measurement exists. Both sizers (chunk pin, context limit) must bill the SAME resident, or a widened chunk's reserve pairs with the static figure and the re-decided context shrinks (#1694).\" Body: \"if (self.measured_resident == 0) return self.resident_bill;\" / \"if (self.resident_bill == 0) return self.measured_resident;\" / \"return @min(self.measured_resident, self.resident_bill);\". Provenance anchor src/sdk/prefill_chunk.zig:192 doc — attributed verbatim: \"stamped by the load as the delta across this model's own weight load\". THE LAW (the decision content is the PAIR): (a) ONE-DIRECTIONAL CLAMP — a load-time measurement participates in the ADMISSION BILL only in the widening direction: min(measured, static) bills the lower measured (admission widens past the conservative static default) while a HIGHER measured never narrows the bill below the static figure (never re-tightens a published default); a measured==0 sentinel bills the static bill (measurement absent -> static), a static==0 sentinel falls through to measured. Corollary: an UNDER-measured resident can admit past real capacity, so the measurement MUST be the load's own delta over this model's weight load (prefill_chunk.zig:192) — never a sampled estimate. (b) TWO-SIZER AGREEMENT — BOTH sizers (chunk pin, context limit) must bill the SAME resident figure: if one bills the clamped figure and the other the static figure, the widened chunk's reserve pairs with the static figure and the re-decided context SHRINKS (upstream #1694 — the bug the invariant exists to prevent). REGIME: admission/booking surfaces with a static default + a live measurement refinement (model-resident booking, quota sizing, pool admission from a static config + a live probe). ANTI-REGIMES: measurement absent (the 0 sentinel bills static — the clamp never fabricates a figure); measured > static (stays at static — the clamp never re-tightens a published default); no live measurement exists at all (static-only booking, no pairing hazard). ADJUDICATIONS both directions (dedup verified at landing HEAD): capacity-exceeded-silent-fallback-not-refusal (B330) owns the silent-fallback REFUSAL-CHOICE axis at capacity — THIS owns the BILLING-PAIR arithmetic once a static default + a measurement coexist, compose on a server that does both; reserve-then-commit-capacity-accounting (entries_58, mined from sccache) owns the RESERVE/COMMIT split (account the reserve BEFORE the commit) — THIS owns the clamp direction + the two-sizer agreement over the figure the reserve uses, compose both directions (a booking can need the reserve law AND the same-figure law). GREPS run (zero corpus owners): resident_bill / admission pin / static bill / measured resident / sized_resident — only an unrelated \"admission pins the load shapes\" wasm comment in validators/interp.rs. UPSTREAM: n/a — v26.12.3 tagged release; #1694 is the in-source lineage note. Fixture b508_perf f508_r1a (decision table: 0-sentinel -> billed at static; measured < static -> billed at measured (admission widens); measured > static -> billed at static (never narrows); two-sizer disagreement -> the #1694 shrink hazard fires, agreement -> clean; provenance arm: the load's own delta is the admissible clamp source, a sampled estimate is refused). Plan 487 / Research 515. Batch 508.".to_string()),
            // Not benchable: admission-honesty metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — allocation (zero corpus owner at dedup: greps
        // page_allocator / bulk.owner / large.page / mmap.allocat /
        // scoped allocat / malloc_zone hit only entries_03 (dispose law),
        // entries_36 (device arena), entries_15 (pinned staging) — none
        // owns allocator-site routing). ADJUDICATIONS in-rule: compose
        // pinned-staging-release-to-system (entries_15, B200 — the
        // explicit seam-end release vs THIS allocation-site routing);
        // compose arena-for-device-memory-launch-cost (entries_36, B256);
        // distinct from cross-thread-free-allocator-contention-override-
        // global-allocator (B425 dial9 — the CONTENTION axis). ──
        PerfRule {
            rule_id: "bulk-owner-page-backed-scoped-allocator".to_string(),
            name: "bulk TRANSIENT owners at/over the size threshold route through a page-backed allocator AT THE ALLOCATION SITE so free() returns their pages to a retaining host allocator, while hot per-step buffers stay on the fast allocator and Debug/tests fall back so leak checking stays intact".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// THE GLOBAL-OVERRIDE TRAP: routing EVERY allocation through the
// page-backed allocator puts the hot per-step decode buffers behind
// mmap/munmap — the per-step cost the scoped form exists to avoid.
// (An override of the GLOBAL allocator is the same trap at scale.)
let buf = page_backed.alloc(layout_16k)?; // hot per-step: mmap each step
drop(buf);                                // munmap each step

// THE RETENTION TRAP: bulk one-shot parses left on the fast allocator —
// on macOS, libmalloc keeps freed Malloc Large regions as dirty pages
// (even across malloc_zone_pressure_relief), so the resident set a
// burst of large parses grew never returns to the OS.
let json_parse = fast.alloc(2 * MB)?; // freed below — the pages STAY
drop(json_parse);                     // dirty pages retained by libmalloc

// THE LEAK-CHECKER TRAP: the page-backed route stays armed in
// Debug/tests — frees through the page allocator bypass the leak
// checker's view of the fallback, so the tests stop seeing leaks."#
                .to_string(),
            fixed_code: r#"// THE FIXED POSTURE: a SCOPED allocator — only the known bulk
// transient owners at/over the threshold route page-backed; hot
// per-step buffers stay on the fast allocator; Debug/tests fall back
// unchanged so leak checking stays intact.
const LARGE_THRESHOLD: usize = 256 * 1024;

enum Route {
    /// page-backed: free() unmaps and returns the pages to the OS
    PageBacked,
    /// the fast allocator (small bulk + every hot per-step buffer)
    Fast,
    /// the caller's fallback (Debug/tests, non-retaining platforms)
    Fallback,
}

fn scoped_route(
    owner: Owner,
    bytes: usize,
    host_retains_large_frees: bool,
    debug_or_test: bool,
) -> Route {
    // the source's comptime gate, as a runtime model:
    //   if (comptime builtin.os.tag != .macos or builtin.mode == .debug
    //       or builtin.is_test) return fallback;
    if debug_or_test || !host_retains_large_frees {
        return Route::Fallback; // leak checking intact / no retention to fix
    }
    match owner {
        Owner::BulkTransient if bytes >= LARGE_THRESHOLD => Route::PageBacked,
        _ => Route::Fast, // under-threshold bulk + hot per-step stay fast
    }
}
// The threshold split is the decision content: a 200 KiB parse under a
// 256 KiB threshold stays on the fast allocator — both sides priced.
// A hot per-step buffer routed page-backed is the MISROUTE (the
// mmap-per-step cost the scope exists to avoid) — audit it."#
                .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-domain — the win metric is RETURNED-PAGES/RESIDENT-FOOTPRINT at bulk-owner free time (macOS libmalloc retention), no portable latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchor src/sdk/util/large_page_allocator.zig:1-8 (module doc) + LARGE_THRESHOLD + scoped(fallback). Attributed verbatim: \"Scoped allocator for bulk transient owners (tokenizer JSON parse / tables, SSD-tier safetensors staging buffers) that backs allocations >= LARGE_THRESHOLD with std.heap.page_allocator (mmap/munmap) while forwarding smaller ones to std.heap.c_allocator.\" + \"On macOS, libmalloc keeps freed Malloc Large regions as dirty pages in Malloc Large (empty) (even across malloc_zone_pressure_relief). Routing only these known bulk owners through page_allocator returns their pages to the OS on free without putting hot per-step decode buffers behind mmap, and falls back to fallback in Debug/tests so leak checking stays intact.\" + the scoped gate \"if (comptime builtin.os.tag != .macos or builtin.mode == .debug or builtin.is_test) return fallback;\" + \"LARGE_THRESHOLD: usize = 256 * 1024\". THE LAW: bulk TRANSIENT owners (known large one-shot parses/staging: tokenizer JSON parse, tables, SSD-tier safetensors staging) route through a PAGE-BACKED allocator AT THE ALLOCATION SITE so free() unmaps and returns pages to the OS on a retaining host allocator — while hot per-step decode buffers STAY on the fast allocator (mmap/munmap per step is the cost the scope exists to avoid); the THRESHOLD split (256 KiB) is the decision content — at-threshold routes page-backed, under-threshold stays fast; the Debug/test gate falls back UNCHANGED so leak-checker coverage stays intact (page_allocator frees bypass the leak checker's view of the fallback). REGIME: macOS libmalloc-class allocators that retain freed LARGE regions as dirty pages; known bulk transient owners at/over threshold. ANTI-REGIMES: hot per-step buffers (never page-back them — the mmap-per-step cost); platforms whose allocator already returns large frees to the OS (no retention, no scope needed); Debug/tests (fallback unchanged, leak checking intact); small allocations generally (fast allocator). ADJUDICATIONS both directions (dedup verified at landing HEAD): pinned-staging-release-to-system (entries_15, B200 tensorfold) owns the EXPLICIT SEAM-END release call — the caller empties the staging pin at a named seam; THIS owns ALLOCATION-SITE ROUTING — free() does the return implicitly; both own return-pages-to-OS with different mechanisms, compose (entries_15's seam can free THROUGH the scoped allocator); arena-for-device-memory-launch-cost (entries_36, B256) owns the ALLOCATION-COUNT amortization axis (one arena against per-launch walks) with no return-to-OS content, distinct; cross-thread-free-allocator-contention-override-global-allocator (B425 dial9) owns the CONTENTION axis (a global-allocator override against cross-thread frees) — THIS routes named owners at their sites and never overrides the global allocator, zero contention content, distinct both directions; the B398-family large-page retention note checked at dedup — no owner of allocator-site routing found. GREPS run (zero corpus owners): page_allocator / bulk.owner / large.page / mmap.allocat / scoped allocat / malloc_zone — entries_03 (the dispose law), entries_36 (the device arena), entries_15 (pinned staging) are the nearest hits and own different axes. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b508_perf f508_r2a (decision table: bulk transient >= threshold on a retaining allocator -> page-backed, hot per-step -> fast allocator, Debug/test -> fallback, non-retaining platform -> no scope needed; threshold arm: 200 KiB under 256 KiB stays fast and at-threshold routes page-backed; misroute arm: a hot per-step buffer routed page-backed reads MISROUTED — the mmap-per-step cost the scope exists to avoid). Plan 487 / Research 515. Batch 508.".to_string()),
            // Not benchable: returned-pages metric, platform-bound.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — measurement-honesty (zero corpus owner at dedup: greps
        // seen.ids / hashed bits / logged.once / unknown model / firstSight /
        // demoted.to.debug over the domains — zero). ADJUDICATION in-rule:
        // compose capacity-exceeded-silent-fallback-not-refusal (B330 — the
        // refusal-vs-fallback CHOICE axis at capacity; THIS the
        // OBSERVABILITY contract once a fallback is taken);
        // probe-unknown-tri-state (B422) the probe verdict axis, cited. ──
        PerfRule {
            rule_id: "compat-fallback-observable-once".to_string(),
            name: "a COMPATIBILITY fallback must be OBSERVABLE — the first sight of each distinct trigger logs info, repeats demote to debug over a hashed first-sight set (a collision only demotes a log line), the fallback total increments in metrics regardless of log level, and the strict opt-out restores the typed error in the CALLING API's own error shape".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE SILENT FALLBACK: the unknown model name is folded to the default
// with NO first-sight log and NO counter — an operator cannot count
// how much traffic is being silently degraded, and a repeat storm is
// indistinguishable from the first hit.
if !known_model(requested) {
    return serve(DEFAULT_MODEL); // silent: no log, no metric
}

// THE COUNTER-FOLLOWS-LOG TRAP: the total increments only when the log
// line is emitted — once repeats demoted the level to debug, the
// metric went quiet with it and silent degradation became uncountable.
if first_sight(requested) {
    info!("unknown model {requested}; serving the default");
    model_fallback_total.inc(); // repeats are NEVER counted
} else {
    debug!("unknown model {requested} again");
    // ...and no counter here — the storm is invisible
}

// THE SERVER-SHAPED-ERROR TRAP (the strict opt-out done wrong): the
// opt-out returns the SERVER's generic error shape — the calling SDK
// cannot recognize it as not-found and raises the wrong error.
if strict_model_ids {
    return Err(server_generic_404()); // not the CALLING API's own shape
}"#
                .to_string(),
            fixed_code: r#"// THE FIXED POSTURE: three observability legs — first-sight info /
// repeat debug over a hashed first-sight set, an always-incrementing
// counter, and the strict opt-out in the CALLING API's error shape.
// Site comment of record: "Unknown name — fall back to the default
// model rather than 404, so off-the-shelf SDK clients keep working,
// unless the operator opted out."
if !known_model(requested) {
    if strict_model_ids {
        // the 404 in the calling API's OWN error shape, so its SDK
        // raises its not-found error — the error shape is the client
        // SDK's vocabulary, not the server's.
        return Err(calling_api_not_found(requested));
    }
    // first sight of each distinct id logs info; repeats demote to
    // debug over a 4096-bit hashed set (64 x u64 atomic fetchOr — a
    // collision only demotes a LOG line, never hides the metric).
    let level = if fallback_seen.first_sight(requested) {
        Level::Info
    } else {
        Level::Debug
    };
    log!(level, "unknown model {requested}; serving the default");
    // the fallback TOTAL increments REGARDLESS of log level — silent
    // degradation stays countable even after the log went quiet.
    if let Some(m) = g_metrics {
        m.model_fallback_total.inc();
    }
    return serve(DEFAULT_MODEL);
}"#
                .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-domain — the win metric is OBSERVABILITY of a compatibility fallback (a countable silent-degradation), no latency axis the validator hosts. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; T0 re-clone HEAD == pin EXACT). Anchor src/host/http/router.zig:598-602 (the fallback site) + :939 + :957-965 (sendUnknownModel + SeenIds + noteModelFallback). Attributed verbatim: \"// Unknown name — fall back to the default model rather than 404, so off-the-shelf SDK clients keep working, unless the operator opted out.\" + \"/// `--strict-model-ids`: the 404 in the calling API's own error shape, so its SDK raises its not-found error.\" + \"/// Unknown ids that have already logged at info, as 4096 hashed bits. A collision only demotes a new id's line to debug.\" + the SeenIds firstSight body \"const h = std.hash.Wyhash.hash(0, id); const bit = @as(u64, 1) << @as(u6, @truncate(h)); return self.bits[@as(u6, @truncate(h >> 6))].fetchOr(bit, .monotonic) & bit == 0;\" + \"fn noteModelFallback(...): const level: log.Level = if (fallback_seen.firstSight(requested)) .info else .debug;\" + \"if (http_server.g_metrics) |m| m.model_fallback_total.inc();\". THE LAW: a COMPATIBILITY fallback (serving a default instead of erroring, so off-the-shelf SDK clients keep working) must be OBSERVABLE on three legs: (a) the FIRST sight of each distinct fallback trigger logs at the operator-visible level (info), repeats demote to debug — the demotion rides a 4096-bit hashed first-sight set (64 x u64, atomic fetchOr; a hash collision only DEMOTES a later id's log line, never hides the metric); (b) the fallback TOTAL increments in metrics REGARDLESS of log level (g_metrics-absent skips the counter but never the first-sight log level) — silent degradation stays COUNTABLE even after the log went quiet; (c) the OPT-OUT arm restores the typed error: --strict-model-ids returns the 404 in the CALLING API's own error shape so its SDK raises its not-found error — the error shape is the client SDK's vocabulary, not the server's. REGIME: any compatibility fallback with a default (unknown-name -> default-model, unknown-flag -> default, unknown-locale -> fallback-locale). ANTI-REGIMES: the fallback is the product decision with no silent window (already logged/counted by design elsewhere); erroring is correct (typed refusal wins — the B330 capacity axis); one-shot scripts (no repeat population to demote). ADJUDICATIONS both directions (dedup verified at landing HEAD): capacity-exceeded-silent-fallback-not-refusal (B330) owns the REFUSAL-VS-FALLBACK CHOICE axis at capacity — THIS owns the OBSERVABILITY CONTRACT once a fallback is taken (first-sight logging + the always-incrementing counter + the strict opt-out), compose on a server that does both (capacity exceeded AND unknown-name fall back); probe-unknown-tri-state (B422) owns the probe VERDICT axis (Confirmed/Refused/Unknown — a capability probe that must never silently zero) — cited, adjacent: the tri-state probe refuses to fold an unknown into a negative verdict, THIS folds an unknown NAME into a DEFAULT deliberately and makes the fold countable; the observability legs are shared, the decision axes are opposite. GREPS run (zero corpus owners): seen.ids / hashed bits / logged.once / unknown model / firstSight / demoted.to.debug over the domains — zero. UPSTREAM: n/a — v26.12.3 tagged release. Fixture b508_perf f508_r4a (decision table: first sight -> info + counter; repeat -> debug + counter STILL increments; metrics absent -> counter skipped but the first-sight log stays info; strict opt-out -> typed 404 in the caller's shape with no fallback, no counter, no log; collision arm: a hash collision demotes a LOG line only — the metric never loses a count). Plan 487 / Research 515. Batch 508.".to_string()),
            // Not benchable: observability metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
