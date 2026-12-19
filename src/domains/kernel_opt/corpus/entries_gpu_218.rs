//! Batch 558 — the coldwave engine transcription `kernel_opt` half
//! (`entries_gpu_218`; Plan 572 / Research 578 — R4
//! `gpu-compaction-preserves-order-prefix-scan-not-atomic-append`).
//! Source: Coldwave-Engine/coldwave @
//! `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (v0.5.0 tip 2026-12-18;
//! Coldwave License = Apache-2.0 + no-game-engine-product clause —
//! transcription-only GO, ORIGINAL fixtures, decision content only).
//! T0 re-clone `.raw/coldwave` HEAD == pin EXACT 2026-12-19 (this
//! lane); the header + scan body verified verbatim at the pin (the
//! reader sheet). Fixtures: `../rust_perf/corpus/fixtures/b558_fixtures.rs` (`f558_r4_order` — the append reorders across
//! arrival permutations, the scan output IS the filtered input order
//! for every interleaving; the same file carries the batch's other
//! domains' arms, the B557 cross-domain fixture convention). The
//! shader half (R1 + R3 + the R6 face), the `rust_perf` half
//! (`entries_191`), and the sec half (`entries_18`) are this batch's
//! sibling files.

use crate::domains::kernel_opt::KernelRule;

#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![KernelRule {
        rule_id: "gpu-compaction-preserves-order-prefix-scan-not-atomic-append".into(),
        gpu_concept: "SUGGESTION-ONLY NotBenchable-by-domain (an ordering-correctness law — the fixture-falsification proof path; the dial9/Batch-136 annotation class). THE LAW (verified verbatim at the pin): where the consumer of a GPU compaction depends on element ORDER, the compact writes go through a per-block INCLUSIVE PREFIX SCAN + stable select — never an atomic append, whose slot is claimed in COMPLETION order and may reorder coplanar surfaces or alpha. Source header verbatim (frost_gfx/src/cull.wgsl:1-2): 'A workgroup owns a run. Scan each 64-instance block in order; no atomic append may reorder coplanar surfaces or alpha. Each run keeps its original base offset.' The mechanism (the scan body verified at the pin): keep = select(0u, 1u, visible(...)); the Hillis-Steele inclusive scan over the keep flags (stride-doubling, two workgroup barriers per stride — the R3 uniform-load bound above it is what makes those barriers provably reached); each kept instance writes at first + written + prefix[lane] - 1; written += prefix[63] carries the block total — no atomics anywhere, so the compaction output IS the filtered input order for every scheduling interleaving. THE ORDER-LOAD-BEARING CONSUMER CLASS: draw order (coplanar z-fighting resolution, alpha blend order, deterministic overlays), stable-indexed downstream passes, replay/diff tooling that reads the compacted set — anywhere the output POSITION carries meaning. KINSHIPS (the three-owner adjudication read in full at claim HEAD; re-grepped at landing HEAD per the dedup-at-mining bind): `expert-major-work-map-token-scatter-clamped` (entries_gpu_12, Batch 97) is the ATOMIC-APPEND POLE and the two-regime pair — compose, never merge: where destinations SELF-ADDRESS (each entry carries its own (token,slot) id and the downstream matmul row writes its fixed destination), the append's order is deliberately unspecified and still correct — that rule's regime, and its own in-rule note pre-draws the boundary ('adding a sort would be the regression' THERE); where the consumer's order IS the id (coplanar surfaces, alpha — output position carries meaning), the append's unspecified order is the correctness hazard and the compaction goes prefix-scan + stable select — THIS rule's regime. `sort-consumer-routes-by-physical-slot` (entries_gpu_10, B94) — the same external-order need at a more expensive mechanism: compose (when a bounded key domain exists, the prefix scan replaces the sort; that rule owns the pay-a-sort arm, THIS the scan arm). `gpu-resident-moe-routing-no-host-sync` (entries_gpu_18) — compose: its map builder is 'TWO prefix-scan passes, ZERO atomics' (the scan-offset builder this rule's law motivates); that rule owns the NO-HOST-SYNC axis, THIS the ORDER axis. Also adjacent in the five named scan families (read in full at claim HEAD — none owns the append-reorders axis): threadgroup-scope-reduction-single-writer (gpu_65: atomics-vs-fold writer SCOPE, not order), moe-router-row-threshold-bit-identical-tile-routing (gpu_185: reduction-order bit-identity, not element compaction), sentinel-id-skip-shrinks-work-set (gpu_127: a host-side compact map, no ordering semantics). DEDUP at landing HEAD: atomic-append/append-reorder phrase greps 0 owners (the line-level hits are the tile-list atomicAdd append-CONSUME pattern with no reorder axis, and an infallible-append slab rule). SOURCE: Coldwave-Engine/coldwave @ `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (Coldwave License — transcription-only). REGIME: any GPU compaction/stream-compaction whose output order a consumer can observe — instance culling for draw, alpha-sorted transparency, list compaction feeding stable-indexed passes, GPU particle/bin removal under deterministic replay. ANTI-REGIMES: self-addressing scatter (gpu_12's regime — order is dead weight there); consumers that re-sort downstream anyway; tiny workgroups where the scan's barriers cost more than the reorder risk (a disclosure, not a license — the ORDER consumer decides). Fixture: `../rust_perf/corpus/fixtures/b558_fixtures.rs` f558_r4_order (append reorders across arrival permutations; scan == filtered input order, permutation-invariant). Plan 572 / Research 578. Batch 558.".into(),
        ref_shape: r"//! ANTI-PATTERN: the visibility compaction claims each kept instance's
//! output slot with an atomic increment — the slot lands in COMPLETION
//! order, so coplanar surfaces and alpha-blended draws can reorder
//! between runs. ORIGINAL model; the law is cited to
//! Coldwave-Engine/coldwave (cull.wgsl) in gpu_concept.
struct AppendSlot(atomic<u32>);

fn compact_append(keep: array<bool, 64>, append: &AppendSlot) -> array<u32, 64> {
    var out: array<u32, 64>;
    for (var i = 0u; i < 64u; i++) {
        if (keep[i]) {
            let slot = atomicAdd(&append.0, 1u); // completion order
            out[i] = slot;
        }
    }
    return out;
}
"
            .into(),
        opt_pattern: r"// optimized: one workgroup owns one block. The keep flags go through
// an inclusive Hillis-Steele prefix scan (stride-doubling, two barriers
// per stride), each kept instance writes first + written + prefix - 1,
// and the block total carries to the next block. NO atomics — the
// output order is the input order for every interleaving.
//
// var<storage, read_write> prefix: array<u32, 64>;
// var<uniform>     count  : u32;   // broadcast bound — see the
//                                 // workgroup-uniform-load rule (R3)
fn compact_scan(keep: array<bool, 64>, first: u32, written: u32) -> u32 {
    var prefix: array<u32, 64>;
    let keep_u = select(0u, 1u, keep[lane]);
    prefix[lane] = keep_u;
    workgroupBarrier();
    var stride = 1u;
    loop {
        if (stride >= 64u) { break; }
        var before = 0u;
        if (lane >= stride) { before = prefix[lane - stride]; }
        workgroupBarrier();
        prefix[lane] = prefix[lane] + before;
        workgroupBarrier();
        stride = stride * 2u;
    }
    if (keep[lane]) {
        out[first + written + prefix[lane] - 1u] = first + lane;
    }
    return written + prefix[63]; // the next block's base
}
"
            .into(),
    }]
}
