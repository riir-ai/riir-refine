//! Plan 641. Render extraction and post-processing review patterns.
//! Source sites and measurement scope live in Research 646. No automatic edits.
use crate::domains::rust_perf::PerfRule;

pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "render-instance-staging-reuse".into(),
            name: "Reuse the returned instance vector across frame extractions".into(),
            category: "allocation".into(),
            buggy_code: r#"fn scene_draw(out: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let instances: Vec<_> = out.iter().map(|i| [i[0], i[1], i[2], i[3] * 2.0]).collect();
    instances
}"#.into(),
            fixed_code: include_str!("fixtures/render_instances.rs").into(),
            context_notes: Some("Review only. NotBenchable without a producer/consumer lifetime trace. Check that the draw-list builder runs every frame. Reuse capacity only after the renderer returns ownership. Rotate owned packets if extraction overlaps drawing. Keep conversions and draw order intact. A one-off collect or a still-live snapshot is a counterexample. Measure allocations after warmup and bound retained peak capacity.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "render-light-grid-staging".into(),
            name: "Skip unchanged light-grid snapshots before copying into staging".into(),
            category: "caching".into(),
            buggy_code: r#"fn extract_light(grid: &[[f32; 3]], n: usize) -> Vec<[f32; 3]> {
    let mut light = Vec::new();
    if grid.len() >= n * n {
        light.extend_from_slice(&grid[..n * n]);
    }
    light
}"#.into(),
            fixed_code: include_str!("fixtures/render_light.rs").into(),
            context_notes: Some("Review only. NotBenchable without grid revision and upload traces. Reusing a Vec avoids allocation but still copies the grid. Skip that copy only with an authoritative snapshot identity covering the solve, scene, origin, lighting inputs and dimensions. Invalidate on reset. Preserve the last immutable snapshot for outstanding consumers. Without reliable identity, copy each update. Check upload bytes separately from host copies.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "bloom-mip-pass-budget".into(),
            name: "Count fullscreen bloom draws separately from instanced scene draws".into(),
            category: "complexity".into(),
            buggy_code: r#"fn bloom(encoder: &mut Encoder, t: &Targets, blur_pl: &Pipeline) {
    for (i, mip) in t.mips.iter().enumerate() {
        full(encoder, "blur h", blur_pl, &t.blur_bg[2 * i], &[&mip.horizontal]);
        full(encoder, "blur v", blur_pl, &t.blur_bg[2 * i + 1], &[&mip.vertical]);
    }
}"#.into(),
            fixed_code: include_str!("fixtures/bloom_passes.rs").into(),
            context_notes: Some("Review only. NotBenchable without GPU timings and matched captures. Two separable Gaussian draws per mip give ten at five levels. An existing single Kawase downsample per mip gives five only if there is no separate upsample chain. Count actual submissions including any upsampling, composite and final passes separately. Keep Gaussian unless matched-scene image review and GPU timings justify a change. Fewer passes alone do not prove a speedup or visual equivalence.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
