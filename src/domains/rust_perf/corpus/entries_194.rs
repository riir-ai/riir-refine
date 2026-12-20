//! Batch 561 — the 12-17 delta sweep remainder `rust_perf` half
//! (`entries_194`; Plan 576 / Research 583 — tensorfold
//! `f224f547` "Qwen4 CUDA: plan phase-aware transient scratch
//! lifetimes"). Source: ashhart/tensorfold @
//! `f224f5472b0c63f72e90c2b5a46e3cbdb491d8cb` (2026-12-16; Apache-2.0,
//! LICENSE + NOTICE verified this lane — the SAME repo pin as B559's
//! `entries_192`, T0 blobless clone `.raw/b561-tensorfold` this session;
//! the commit body + `docs/recipes/qwen4-cuda-scratch.md` +
//! `scratch_lifetime.zig` + `cuda_scratch.zig` read in full, every
//! load-bearing quote byte-verified at the pin). Fixtures:
//! `fixtures/b561_perf_fixtures.rs` — the planner protocol model
//! (pack-vs-separate, alias/alignment/extent refusals, the inclusive
//! endpoint arm, the zero-byte descriptor, determinism) standalone
//! rustc debug AND -O. The batch's `kernel_opt` half (`entries_gpu_219`,
//! cubecl `d03b432`) and the six count-neutral faces on their owners
//! (llamacpp `4e3b93a`/`4530d1c`/`622b721`/`3f4c934`, cubecl
//! `20a8b53`, mlx `7c34b3e`) are this batch's siblings.

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ══ phase-keyed-inclusive-interval-scratch-plan ══
        PerfRule {
            rule_id: "phase-keyed-inclusive-interval-scratch-plan".into(),
            name: "a multi-phase forward pass's transient scratch is planned by INCLUSIVE execution-phase intervals — each buffer carries (bytes, alignment, first_phase, last_phase) keyed on the GPU's launch phases, never on host allocation/launch-return times — and buffers whose lifetimes never INTERSECT share one workspace through a deterministic first-fit pack (stable descriptor order + lowest available aligned address, peak packed instead of the sum), with an independent validator re-checking every plan (power-of-two alignment, inclusive intervals, extent arithmetic, capacity, every overlapping-lifetime pair) before launch".into(),
            category: "allocation".into(),
            buggy_code: r#"//! ANTI-PATTERN: every transient of the pass takes its own broad
//! allowance from the bump arena for the whole call — the reservation
//! is the SUM of every buffer whether or not their lifetimes overlap,
//! and nothing re-checks the layout the kernels actually get.
//! ORIGINAL model; the law is cited to ashhart/tensorfold
//! (scratch_lifetime.zig + cuda_scratch.zig, f224f547) in context_notes.
struct Arena { used: usize, buf: []u8 }

fn forward(arena: *Arena, m: usize) !void {
    // 13 transients, each reserved for the WHOLE call:
    for (0..13) |i| {
        _ = try arena.take(round_up(sizes[i](m))); // sum, not peak
    }
    // ... kernels write views[i] with no alias re-check ...
}
"#
                .into(),
            fixed_code: r#"//! optimized: each transient declares an INCLUSIVE phase interval
//! (first write .. last consumer — a write-only result's last use is
//! its writer; inclusive endpoints protect inputs read by the same
//! launch that first writes an output). The planner is a PURE
//! deterministic first-fit in descriptor order: lowest available
//! aligned address that does not intersect any prior lifetime's
//! bytes; zero-byte inactive descriptors consume no space; the pack's
//! peak (not the sum) is the workspace. An independent validator
//! re-checks alignment, extent, capacity and every overlapping pair
//! before the launch.
//!
//! const Request = struct { bytes: usize, alignment: usize, first: u8, last: u8 };
//! fn intersects(a: Request, b: Request) bool {
//!     return a.first <= b.last and b.first <= a.last;
//! }
//! fn overlaps(a: usize, an: usize, b: usize, bn: usize) bool {
//!     if (an == 0 or bn == 0) return false;
//!     return if (a <= b) b - a < an else a - b < bn;
//! }
fn plan(requests: []const Request, offsets: []usize, cap: usize) !Stats {
    var peak: usize = 0;
    var separate: usize = 0;
    for (requests, 0..) |r, i| {
        offsets[i] = 0;
        if (r.bytes == 0) continue; // zero-byte inactive descriptors consume no space
        separate += align_to(separate, r.alignment) + r.bytes;
        var at: usize = 0;
        while (true) {
            var next = at;
            for (requests[0..i], offsets[0..i]) |prior, off| {
                if (r.intersects(prior) and overlaps(at, r.bytes, off, prior.bytes)) {
                    next = @max(next, align_to(off + prior.bytes, r.alignment));
                }
            }
            if (next == at) break; // lowest aligned address that fits
            at = next;
        }
        offsets[i] = at;
        peak = @max(peak, at + r.bytes);
    }
    try validate(requests, offsets, cap); // independent second implementation
    return .{ .peak = peak, .separate = separate };
}
"#
                .into(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the win is DEVICE-MEMORY reservation on a GPU serving posture — no validator axis; the dial9/B136 annotation class; the counted-arms protocol model is the fixture). THE LAW (every quote byte-verified at the T0 clone `.raw/b561-tensorfold` @ f224f547): the planner + validator pair is the two-implementation discipline — 'scratch_lifetime.plan is a pure deterministic first-fit planner in descriptor order. It checks power-of-two alignment, inclusive intervals, extent arithmetic, capacity and every pair of overlapping lifetimes. Zero-byte inactive descriptors consume no space. The encoder independently rejects live aliases before launching. Neither the planner nor its validator allocates host memory.' THE INTERVAL KEY IS EXECUTION PHASE, NOT HOST TIME: 'Intervals below are inclusive GPU execution phases, rather than host allocation or launch-return times.' and 'Inclusive endpoints protect inputs read by the same launch that first writes an output.' — the phase table spelled per transient (upload 0 / prep 1 / pool 2 / scores 3 / select 4 / chunks 5 / merge 6 / gate 7 / trace 8 / consume 9; e.g. scores = [3,4], partial maxima = [5,6], merged attention = [6,7] with the internal gate else [6,9]). THE WRITER-LAST-USE RULE: 'A write-only result's last use is its writer.' THE DETERMINISM CLAUSE: 'Stable input order and lowest available aligned address make the plan independent of allocator state.' THE TRACE ARM: intervals WIDEN (retain through the last phase) so observations see original intermediates — 'Trace mode retains every active transient through phase 9' — widening never changes the pack's correctness, only its peak. THE OUTER RESERVATION stays conservative on purpose ('The outer reservation deliberately keeps every bump allocation alive through its boundary writeback'); the PHASE PLAN is the hot path's smaller envelope ('normal QSA execution uses its smaller phase plan'). THE AUDIT TABLE is the artifact of record: every transient a row (Buffer | Bytes | First write | Last consumer) — the plan is derivable, reviewable, and re-runnable. KINSHIPS (adjudicated at claim HEAD, re-grepped at landing HEAD): `launch-cost-scales-with-allocation-count-pack-one-arena` (entries_36, B335) owns the ALLOCATION-COUNT axis — one arena AT LOAD so launches stop walking the allocation table; THIS owns WHICH transients share bytes WHEN inside an arena (the interval plan is downstream of the arena, compose). `bounded-batch-buffer-pool` (entries_06) + the recycle family own CROSS-CALL reuse keyed on CAPACITY; THIS packs ONE call's transients keyed on LIFETIME INTERSECTION — different axis, compose. `producer-writes-consumer-layout-convert-scratch` (entries_gpu_203, B524) owns the scratch LIFETIME CONTRACT at the graph-call boundary (stamp on write, clear at call end, refuse-by-stamp consumer); THIS owns the INTRA-CALL interval packing — compose (that rule's stamp/clear is the boundary this plan optimizes within). `constant-pages-never-rewrite-live-bytes` (entries_gpu_203's sibling) owns append-only page recycling — distinct. The phase-keyed faces (entries_gpu_121's commit-cap arm, entries_110's pool face) own PHASE-KEYED COMMIT/POOL axes beside this PHASE-KEYED LIFETIME axis — the phase key is shared vocabulary, the planned quantity is not; compose all. kernel_opt's fail-closed-page-pool-tlb-flush-before-remap (B507) owns the POOL flush gate — compose (the pool is the backing store this plan slices). DEDUP at landing HEAD: grep phase-keyed/scratch-lifetime/first-fit across both corpora = the hits above read in full, zero owner of interval-packing; entries_gpu_173's first-fit hit is a work-mapping clause, entries_192's is this batch's predecessor file. SOURCE: ashhart/tensorfold @ `f224f5472b0c63f72e90c2b5a46e3cbdb491d8cb` (Apache-2.0). REGIME: any serving/inference forward whose transients are carved from a bump arena or workspace pool, with per-phase lifetimes derivable from the launch graph — MoE layers (router/expert/activation transients), attention staging (scores/selection/partial views), prefill scratch; the saving is the peak-vs-separate gap (the source's audit reports reservation bytes per M). ANTI-REGIMES: lifetimes NOT statically derivable (data-dependent branches a descriptor table cannot express — keep the conservative reservation); transients aliased across streams without the event-join the source carries ('The paired EXL3 path queues an event join before the mix ... No arena bytes are reclaimed before that stream dependency'); debugging postures that need every intermediate alive (use the trace-retention widening, not a second plan). bench_spec None with the disclosure (the peak-vs-separate ratio is measured by the counted-arms protocol model, fixtures/b561_perf_fixtures.rs). Plan 576 / Research 583. Batch 561.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        }
    ]
}
