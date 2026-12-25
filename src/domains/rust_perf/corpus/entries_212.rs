//! Entries slice — Batch 615 (2026-12-26): the `DoSA++` sparse-attention
//! indexer batch, `rust_perf` half (Plan 590, Research 596 the controlling
//! record). Source: llm-sys/dosapp-artifact @
//! `48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18` (Apache-2.0 through its
//! `SGLang` base). The code below is an original Rust model of the law.
//! Suggestion-only. Fixture: `corpus/fixtures/b615_perf_fixtures.rs`,
//! debug AND -O. The kernel half is `kernel_opt` `entries_gpu_227`.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "pair-swap-hot-prefix-permutation".to_string(),
        name: "to make a selected set of rows contiguous at the front of a table, swap each selected row outside the prefix with an unselected hole inside it instead of rebuilding the table with a stable partition - only two rows move per misplaced row, everything already in place stays, and the permutation is its own inverse so one map translates ids both ways".to_string(),
        category: "layout".to_string(),
        buggy_code: r"/// A stable partition: one gap near the front shifts every later row.
fn hot_first(hot: &[bool]) -> Vec<usize> {
    let picked = (0..hot.len()).filter(|&id| hot[id]);
    let rest = (0..hot.len()).filter(|&id| !hot[id]);
    picked.chain(rest).collect()
}
"
        .to_string(),
        fixed_code: r"/// Swap the k-th hole inside the prefix with the k-th hot row outside it.
fn hot_first(hot: &[bool]) -> Vec<usize> {
    let prefix = hot.iter().filter(|&&bit| bit).count();
    let mut permutation: Vec<usize> = (0..hot.len()).collect();
    let holes = (0..prefix).filter(|&id| !hot[id]);
    let outside = (prefix..hot.len()).filter(|&id| hot[id]);
    for (hole, id) in holes.zip(outside) {
        permutation.swap(hole, id);
    }
    permutation
}
"
        .to_string(),
        context_notes: Some("DECISION CONTENT, suggestion-only, NotBenchable (metric mismatch, `bench_spec`: None): a microbench of this function would time building the permutation, while the win is the number of rows the caller moves afterwards, which depends on its row size and on how stable the hot set is. THE LAW: with H selected rows, the holes inside [0,H) and the selected rows outside it are equal in number; pair them in ascending order and swap. Exactly 2 rows move per misplaced row, the result is deterministic, and permutation[permutation[i]] == i. REGIME: a hot set recomputed often that changes little, wide rows (cache lines or more), a consumer that only needs the set contiguous. ANTI-REGIMES: a consumer that needs ascending ids inside the prefix (a stable partition keeps that order, swaps do not - the fixture pins it); tiny rows, where a sequential rewrite is cheaper than scattered swaps; a caller that gathers the whole table into a new buffer anyway, where only the inverse-map property remains. HONEST NOTE: the source is that last case. It gathers every key and builds a separate inverse table, so the reduced movement and the self-inverse use are our generalisation, not something it measures. KINSHIP, compose never merge: `involutory-xor-overlay-undo` (entries_207) is an undo law on values, not a row order; the kernel rule `quota-selection-histogram-cap-from-vote-pigeonhole` (entries_gpu_227) picks the set this rule places. DEDUP (3 vocabularies over both corpora: pair-swap, stable partition, hot-first / own inverse): no owner. SOURCE: llm-sys/dosapp-artifact @ 48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18, dosa_plus/hot_prior.py: 'every HOT id outside [0, 12288) is pair-swapped with a non-HOT hole inside it, in ascending order on both sides' (`pair_lists` + `apply_pairs`). Present upstream, never a PR. FIXTURE f615_r3: 300 random sets fill the prefix with exactly 2 moves per miss; one gap in 10,000 rows moves 2 rows against 10,000. Batch 615 / Plan 590 / Research 596.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}
