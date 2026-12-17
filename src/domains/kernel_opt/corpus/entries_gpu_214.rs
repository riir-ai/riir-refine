//! Batch 551, Plan 543. Inference-only prefill scheduling.

use super::KernelRule;

pub fn entries() -> Vec<KernelRule> {
    vec![KernelRule {
        rule_id: "prefill-attention-tile-byte-budget".into(),
        gpu_concept: "Forward attention tiling (F). A fixed query block can exceed the per-tensor byte budget as the key history grows. \
            Count all batch lanes, query heads, keys and the extra sink column at the temporary's actual element width. \
            For multiple temporary types take the tightest row limit. Materialize shared inputs once, then evaluate each tile output before scheduling the next. \
            A lazy graph retaining all score or bias tensors defeats the bound even with tiny tiles. Preserve absolute query positions, all keys, relative bias, padding and sink semantics. \
            Keep the differentiable training path intact. The example returns None if one row cannot fit, so the caller can choose a different path. \
            This limit applies to each temporary, not total device memory. Smaller budgets add evaluation calls. \
            Compare padded and unpadded output to unsplit attention at the target precision, then measure allocator peak and time to first token together. \
            Unlike row-independent-pass-block-bounded-scratch the block shrinks with key extent. sdpa-backward-as-tiled-matmul-bounded-materialization covers the backward pass. \
            SUGGESTION-ONLY NotBenchable-by-domain. UPSTREAM: present, mlx-vlm #2941 a2301ac (MIT), models/inkling2/language.py.".into(),
        ref_shape: r"fn prefill(queries: usize, mut enqueue: impl FnMut(std::ops::Range<usize>), evaluate: impl FnOnce()) {
    for start in (0..queries).step_by(512) {
        enqueue(start..queries.min(start.saturating_add(512)));
    }
    evaluate();
}".into(),
        opt_pattern: r"fn prefill(
    queries: usize,
    [batch, heads, keys, width]: [usize; 4],
    budget: usize,
    evaluate_inputs: impl FnOnce(),
    mut evaluate_tile: impl FnMut(std::ops::Range<usize>),
) -> Option<()> {
    if queries == 0 { return Some(()); }
    let row = batch.checked_mul(heads)?.checked_mul(keys.checked_add(1)?)?.checked_mul(width)?;
    let rows = budget.checked_div(row)?;
    if rows == 0 { return None; }
    evaluate_inputs();
    for start in (0..queries).step_by(rows) {
        evaluate_tile(start..queries.min(start.saturating_add(rows)));
    }
    Some(())
}".into(),
    }]
}
