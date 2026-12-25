//! Batch 615 `rust_perf` fixture preflight — the DoSA++ pair-swap prefix
//! (Plan 590 / Research 596; source llm-sys/dosapp-artifact @
//! `48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18`). ORIGINAL MODEL ONLY.
//!
//! Compiled AND executed before entry with
//! `rustc --edition 2021 --test b615_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.

/// Buggy: a stable partition moves nearly every row after the first gap.
fn partition_permutation(hot: &[bool]) -> Vec<usize> {
    let picked = (0..hot.len()).filter(|&id| hot[id]);
    let rest = (0..hot.len()).filter(|&id| !hot[id]);
    picked.chain(rest).collect()
}

/// Fixed: only a hot row outside the prefix and the hole it fills move.
fn pair_swap_permutation(hot: &[bool]) -> Vec<usize> {
    let prefix = hot.iter().filter(|&&bit| bit).count();
    let mut permutation: Vec<usize> = (0..hot.len()).collect();
    let holes = (0..prefix).filter(|&id| !hot[id]);
    let outside = (prefix..hot.len()).filter(|&id| hot[id]);
    for (hole, id) in holes.zip(outside) {
        permutation.swap(hole, id);
    }
    permutation
}

fn moved(permutation: &[usize]) -> usize {
    permutation
        .iter()
        .enumerate()
        .filter(|(slot, id)| slot != *id)
        .count()
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn f615_r3_hot_rows_fill_the_prefix_with_minimal_moves() {
    let mut state = 0x9E37_79B9u64;
    for _ in 0..300 {
        let len = 1 + (next(&mut state) % 400) as usize;
        let hot: Vec<bool> = (0..len).map(|_| next(&mut state) % 3 == 0).collect();
        let prefix = hot.iter().filter(|&&bit| bit).count();
        let permutation = pair_swap_permutation(&hot);
        assert!(permutation[..prefix].iter().all(|&id| hot[id]));
        assert!(permutation[prefix..].iter().all(|&id| !hot[id]));
        // its own inverse: one table maps both ways
        assert!((0..len).all(|slot| permutation[permutation[slot]] == slot));
        let misses = (prefix..len).filter(|&id| hot[id]).count();
        assert_eq!(moved(&permutation), 2 * misses);
        assert!(moved(&permutation) <= moved(&partition_permutation(&hot)));
    }
}

#[test]
fn f615_r3_one_gap_moves_two_rows_not_the_whole_table() {
    let mut hot = vec![false; 10_000];
    hot[1..100].fill(true);
    hot[9_999] = true;
    assert_eq!(moved(&pair_swap_permutation(&hot)), 2);
    assert_eq!(moved(&partition_permutation(&hot)), 10_000);
}

#[test]
fn f615_r3_edges() {
    assert!(pair_swap_permutation(&[]).is_empty());
    assert_eq!(moved(&pair_swap_permutation(&[true; 9])), 0);
    assert_eq!(moved(&pair_swap_permutation(&[false; 9])), 0);
}

#[test]
fn f615_r3_tamper_prefix_order_is_not_kept() {
    // the anti-regime: a consumer that needs ascending ids in the prefix
    let hot = [false, true, true, true];
    assert_eq!(pair_swap_permutation(&hot), vec![3, 1, 2, 0]);
    assert_eq!(partition_permutation(&hot), vec![1, 2, 3, 0]);
}
