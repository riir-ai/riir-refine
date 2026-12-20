//! Batch 550, Plan 528. The host decides which samples and depth summaries are valid.

use super::KernelRule;

pub fn entries() -> Vec<KernelRule> {
    vec![
        KernelRule {
            rule_id: "gpu-timer-disjoint-invalidates-pending-queries".into(),
            gpu_concept: "GPU timer query validity (K, measurement). A CPU clock around draw submission measures host work and queue pressure.                 To tune GPU work, bracket only that pass on the device and poll availability on later frames.                 Skip instrumentation when every query slot is busy. A disjoint event invalidates the outstanding interval, including queries whose results are still pending.                 Retire those slots before reuse. Keep wall latency as a separate metric. Missing support, invalid samples and a non-increasing timestamp pair supply no tuning evidence.                 The timestamp ordering check also appears in mmorpg-render bevy_canvas_gpu_timer.rs. It cannot detect a disjoint clock by itself.                 This decision concerns validity, not a measured speedup. UPSTREAM: present-by-construction.                 gokayfem/glsl-studies @ fbd8580b87b6b29578f3a4a0f9249128a7de64c9 (MIT), prompt.md L108.                 gokayfem/shader-skills @ 6b5b79a60355a65126fede68501b22306bfc43be (MIT), frame-budgets.md L17–21.".into(),
            ref_shape: r"fn gpu_time_ns(wall_ns: u64, elapsed: Option<u64>, disjoint: bool) -> u64 {
    elapsed.unwrap_or(wall_ns)
}".into(),
            opt_pattern: r"fn poll_gpu_ns(pending: &mut [Option<(bool, u64)>], disjoint: bool) -> Option<u64> {
    if disjoint {
        pending.fill(None);
        return None;
    }
    // Each occupied slot holds a readiness bit and elapsed nanoseconds.
    let ready = pending.iter_mut().find(|q| matches!(q, Some((true, _))))?;
    let (_, elapsed) = ready.take()?;
    (elapsed > 0).then_some(elapsed)
}".into(),
        },
        KernelRule {
            rule_id: "depth-pyramid-per-query-class".into(),
            gpu_concept: "Depth pyramid placement (L, layout). An occlusion test may reject an object only if every covered location hides it.                 Store the farthest depth over a conservative footprint on the culling grid, here power-of-two. Include uncovered pixels as far.                 A screen trace needs the nearest potential hit in the pixel block and then descends for confirmation.                 Use a screen-aligned hierarchy where pixel >> level identifies that block, pad odd edges or allocate ceil-sized levels.                 Sharing the nearest summary can hide visible geometry. Sharing the farthest can skip a hit.                 For conventional increasing depth, nearest is min and farthest max. Reverse-Z swaps the operators.                 Independent channels can share storage only with compatible footprints.                 shader_perf exact-pot-hiz-single-dispatch-lds-cascade describes the build scheduling. The consumer selects the reduction and grid before scheduling.                 UPSTREAM: present-by-construction. gokayfem/shader-skills @ 6b5b79a60355a65126fede68501b22306bfc43be (MIT),                 worlds/landscape-engine/crates/solstice-render/src/gi/depth_pyramid.rs L1–6.".into(),
            ref_shape: r"fn summarize(a: u32, b: u32, trace: bool, reverse_z: bool) -> u32 {
    a.max(b)
}".into(),
            opt_pattern: r"fn summarize(a: u32, b: u32, trace: bool, reverse_z: bool) -> u32 {
    if trace != reverse_z { a.min(b) } else { a.max(b) }
}".into(),
        },
    ]
}
