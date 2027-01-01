//! Wedge-diversity shaping of the final ranked rule list (Issue 319).
//!
//! The Clifford-wedge diverse-retrieval primitive (`ShardIndex::retrieve_diverse`
//! — katgpt-rs Plan 319 Super-GOAT, Research 299) shaped riir-rag's latent-KNN
//! channel until Issue 221 P2b replaced the substrate retriever with this
//! crate's fused seam. This module restores the signal ON the seam: after
//! `finalize_ranked` produces the fused ranking (relevance owns rank-1), a
//! greedy max-wedge-span pass reorders ONLY slots 1..k so the suggestion list
//! covers structurally distinct rule embeddings instead of clustering on
//! near-identical ones.
//!
//! # Why post-ranking, not pre-fusion
//!
//! The seam's fusion (`merge_retrieved_best`) is an ORDER-INVARIANT per-rule
//! max-fold — reordering the candidate pool before it cannot change any
//! output. The only placement that can shape a result is the final list, and
//! the seed contract (rank-1 pinned, slots 1..k only) preserves exactly what
//! the substrate's law protects: relevance ranking is never destroyed
//! (`rrf.rs`'s ordering law, mirrored).
//!
//! # Seed + tie contracts
//!
//! Slot 0 is NEVER moved (the fused ranking's winner). Ties in the greedy
//! span fold keep the LOWEST fused position (strict `>`, first-index) — the
//! same tie discipline as the substrate's `retrieve_diverse_inner`. With all
//! embeddings identical every span ties at 0 and the shaped order IS the
//! fused order (the identity posture the unarmed-equivalence gate pins).
//!
//! # Determinism + zero-alloc
//!
//! Pure arithmetic on caller-owned scratch (cleared per call, capacity
//! persists — the `SuggestScratch` discipline). The reorder is the classic
//! in-place permutation walk (swap `items[i]`/`items[order[i]]` + swap
//! `order` alongside until slot `i` holds its own element): no temp buffer,
//! no clones, O(n) amortized. No RNG, no HashMap-iteration order in any
//! output path.

use katgpt_core::linalg::geometric_product_wedge_into;

/// The rule list's wedge-shaping scratch (caller-owned, cleared per call —
/// the [`crate::draft::corpus_index::SuggestScratch`] discipline).
#[derive(Default)]
pub(crate) struct WedgeScratch {
    /// Per-slot greedy span accumulators (cleared per call).
    span: Vec<f32>,
    /// The slot permutation under construction — destroyed by the in-place
    /// reorder walk (cleared + refilled per call).
    order: Vec<usize>,
    /// Per-slot resolved rule embeddings (`None` = unavailable: the item
    /// keeps its fused position and is never selected into a later slot).
    dirs: Vec<Option<[f32; 8]>>,
}

impl WedgeScratch {
    /// Current `order` capacity — the G4 observable. Test-visible only:
    /// the arm's steady-state allocation law is asserted by the module
    /// battery, never read on a serving path.
    #[cfg(test)]
    pub fn order_capacity(&self) -> usize {
        self.order.capacity()
    }
}

/// Wedge L1 norm of two 8-D rule embeddings — the structural-divergence
/// signal. Shifts `[1, 2, 4]` mirror the substrate's D=8 convention
/// (`riir-neuron-db` `index::wedge_l1_norm_8`). Stack buffers: zero-alloc.
#[must_use]
pub(crate) fn wedge_l1_8(a: &[f32; 8], b: &[f32; 8]) -> f32 {
    let mut wedge_out = [0.0f32; 8];
    let mut scratch_u = [0.0f32; 8];
    let mut scratch_v = [0.0f32; 8];
    geometric_product_wedge_into(
        a,
        b,
        8,
        &[1, 2, 4],
        &mut wedge_out,
        &mut scratch_u,
        &mut scratch_v,
    );
    let mut acc = 0.0f32;
    for w in &wedge_out {
        acc += w.abs();
    }
    acc
}

/// Greedy max-wedge-span shaping of `items[1..]` in place — slot 0 (the
/// fused ranking's winner) is never moved.
///
/// `dir_of(item)` returns the item's 8-D rule embedding, or `None` when
/// unavailable (the item keeps its fused position and can never be selected
/// into a later slot).
pub(crate) fn wedge_shape_into<T>(
    items: &mut [T],
    dir_of: impl Fn(&T) -> Option<[f32; 8]>,
    scratch: &mut WedgeScratch,
) {
    let n = items.len();
    if n < 2 {
        return;
    }
    scratch.dirs.clear();
    scratch.dirs.resize(n, None);
    for (slot, item) in items.iter().enumerate() {
        scratch.dirs[slot] = dir_of(item);
    }
    // No seed embedding — nothing to diverge from; the fused order stands.
    let Some(seed) = scratch.dirs[0] else {
        return;
    };

    scratch.order.clear();
    scratch.order.resize(n, 0);
    for i in 0..n {
        scratch.order[i] = i;
    }
    scratch.span.clear();
    scratch.span.resize(n, f32::NEG_INFINITY);
    for c in 1..n {
        if let Some(dc) = scratch.dirs[c] {
            scratch.span[c] = wedge_l1_8(&seed, &dc);
        }
    }

    // Greedy expansion: each slot takes the remaining finite-span item with
    // the max accumulated span; strict `>` keeps ties at the lowest fused
    // position. Selected slots flip to NEG_INFINITY (never re-picked).
    let mut picked = 1usize;
    while picked < n {
        let mut best: Option<usize> = None;
        let mut best_span = f32::NEG_INFINITY;
        for c in picked..n {
            // Slots `..picked` of `order` hold already-chosen positions;
            // their spans were flipped below. Unusable (None) items sit at
            // NEG_INFINITY and are skipped by the same check.
            if scratch.span[scratch.order[c]] == f32::NEG_INFINITY {
                continue;
            }
            let s = scratch.span[scratch.order[c]];
            if s > best_span {
                best_span = s;
                best = Some(c);
            }
        }
        let Some(pick_slot) = best else {
            break; // every remaining item unusable — keep the fused tail.
        };
        // Move the winner into the next output slot of the permutation.
        scratch.order.swap(picked, pick_slot);
        let chosen = scratch.order[picked];
        scratch.span[chosen] = f32::NEG_INFINITY;
        if let Some(dp) = scratch.dirs[chosen] {
            for c in picked + 1..n {
                let cand = scratch.order[c];
                if let (Some(dc), true) =
                    (scratch.dirs[cand], scratch.span[cand] != f32::NEG_INFINITY)
                {
                    scratch.span[cand] += wedge_l1_8(&dp, &dc);
                }
            }
        }
        picked += 1;
    }

    // Apply the permutation in place — slot 0 is order[0] = 0 (pinned). The
    // classic walk: while slot i's source sits elsewhere, swap it in (and
    // swap `order` alongside); each swap places one element, O(n) amortized,
    // no temp buffer.
    for i in 1..n {
        while scratch.order[i] != i {
            let j = scratch.order[i];
            items.swap(i, j);
            scratch.order.swap(i, j);
        }
    }
}

/// The pure matcher behind the PROMOTE-ONLY env arm (the env-switch law):
/// arms on the exact `1` / `true` / `on`, never on any other value; unset /
/// junk = disarmed and the default build stays byte-identical.
#[must_use]
pub fn arms_from(raw: Option<&str>) -> bool {
    matches!(raw, Some("1" | "true" | "on"))
}

/// The env arm: `RIIR_REFINE_WEDGE_RERANK` read promote-only.
#[must_use]
pub fn env_arms() -> bool {
    arms_from(std::env::var("RIIR_REFINE_WEDGE_RERANK").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(i: usize) -> [f32; 8] {
        let mut d = [0.0f32; 8];
        d[i] = 1.0;
        d
    }

    #[test]
    fn wedge_antisymmetric_and_self_zero() {
        let a = [0.5, -1.0, 2.0, 0.3, -0.7, 1.1, -2.2, 0.9];
        let b = [1.5, 0.2, -0.8, 2.1, 0.4, -1.3, 0.6, -0.5];
        let ab = wedge_l1_8(&a, &b);
        let ba = wedge_l1_8(&b, &a);
        assert!(
            (ab - ba).abs() < 1e-5,
            "wedge L1 must be antisymmetric: {ab} vs {ba}"
        );
        assert!(wedge_l1_8(&a, &a) < 1e-5, "wedge of identical dirs is zero");
    }

    #[test]
    fn seed_is_pinned_and_distinct_rises_over_duplicates() {
        // items[0] = seed (dir e0). items[1] = duplicate embedding of the
        // seed (wedge 0 — stays late). items[2] = orthogonal (e1 — rises to
        // slot 1). items[3] = another e0 copy.
        let dirs: [[f32; 8]; 4] = [axis(0), axis(0), axis(1), axis(0)];
        let mut items: Vec<usize> = vec![0, 1, 2, 3];
        let mut scratch = WedgeScratch::default();
        wedge_shape_into(&mut items, |i| Some(dirs[*i]), &mut scratch);
        assert_eq!(items[0], 0, "seed pinned");
        assert_eq!(items[1], 2, "the orthogonal item rises to slot 1");
        // Slots 2..3: the two duplicate-embedding items, fused order kept
        // (their spans tie; first-index tie-break).
        assert_eq!(items[2], 1);
        assert_eq!(items[3], 3);
    }

    #[test]
    fn missing_directions_keep_positions() {
        let dirs: [Option<[f32; 8]>; 3] = [Some(axis(0)), None, Some(axis(1))];
        let mut items: Vec<usize> = vec![0, 1, 2];
        let mut scratch = WedgeScratch::default();
        wedge_shape_into(&mut items, |i| dirs[*i], &mut scratch);
        assert_eq!(items[0], 0, "seed pinned");
        assert_eq!(items[1], 2, "the shaped item rises");
        assert_eq!(items[2], 1, "the None item keeps its fused position");
    }

    #[test]
    fn all_none_is_a_noop() {
        let dirs: [Option<[f32; 8]>; 3] = [None, None, None];
        let mut items: Vec<usize> = vec![0, 1, 2];
        let mut scratch = WedgeScratch::default();
        wedge_shape_into(&mut items, |i| dirs[*i], &mut scratch);
        assert_eq!(items, vec![0, 1, 2], "no seed embedding — fused order kept");
    }

    #[test]
    fn identical_embeddings_preserve_fused_order() {
        // Every span ties at 0 → strict `>` keeps the fused order — the
        // identity posture the unarmed-equivalence gate pins.
        let dirs: [[f32; 8]; 4] = [axis(3); 4];
        let mut items: Vec<usize> = vec![0, 1, 2, 3];
        let mut scratch = WedgeScratch::default();
        wedge_shape_into(&mut items, |i| Some(dirs[*i]), &mut scratch);
        assert_eq!(items, vec![0, 1, 2, 3]);
    }

    #[test]
    fn single_item_and_empty_are_noops() {
        let mut one = vec![42usize];
        let mut scratch = WedgeScratch::default();
        wedge_shape_into(&mut one, |_| Some(axis(0)), &mut scratch);
        assert_eq!(one, vec![42]);
        let mut none: Vec<usize> = Vec::new();
        wedge_shape_into(&mut none, |_| Some(axis(0)), &mut scratch);
        assert_eq!(none.len(), 0);
    }

    #[test]
    fn permutation_correctness_on_a_shuffled_world() {
        // Five items with pairwise-distinct embeddings; the shape must be a
        // genuine permutation (seed pinned, every other slot distinct) and
        // deterministic across scratch reuse.
        let dirs: [[f32; 8]; 5] = [
            axis(0),
            [0.3, 0.9, -0.2, 0.1, 0.5, -0.4, 0.7, 0.2],
            axis(2),
            [0.3, 0.9, -0.2, 0.1, 0.5, -0.4, 0.7, 0.2], // duplicate of 1
            axis(1),
        ];
        let run = || {
            let mut items: Vec<usize> = vec![0, 1, 2, 3, 4];
            let mut scratch = WedgeScratch::default();
            wedge_shape_into(&mut items, |i| Some(dirs[*i]), &mut scratch);
            items
        };
        let first = run();
        assert_eq!(run(), first, "same input must be byte-identical output");
        assert_eq!(first[0], 0, "seed pinned");
        let mut seen = [false; 5];
        for &s in &first {
            seen[s] = true;
        }
        assert!(seen.iter().all(|&s| s), "shaping must be a permutation");
    }

    #[test]
    fn scratch_reuse_warm_capacity_and_repeat_identity() {
        let dirs: [[f32; 8]; 4] = [axis(0), axis(1), axis(0), axis(2)];
        let mut items: Vec<usize> = vec![0, 1, 2, 3];
        let mut scratch = WedgeScratch::default();
        wedge_shape_into(&mut items, |i| Some(dirs[*i]), &mut scratch);
        let first = items.clone();
        let cap = scratch.order_capacity();
        // Warm reuse: same input on the SAME scratch — identical result,
        // capacity retained (the G4 law).
        let mut items2: Vec<usize> = vec![0, 1, 2, 3];
        wedge_shape_into(&mut items2, |i| Some(dirs[*i]), &mut scratch);
        assert_eq!(first, items2);
        assert!(scratch.order_capacity() >= cap);
    }

    #[test]
    fn env_matcher_is_exact_literal() {
        assert!(arms_from(Some("1")));
        assert!(arms_from(Some("true")));
        assert!(arms_from(Some("on")));
        assert!(!arms_from(Some("0")));
        assert!(!arms_from(Some("yes")));
        assert!(!arms_from(Some("TRUE")), "case-exact — promote-only law");
        assert!(!arms_from(Some("")));
        assert!(!arms_from(None));
    }
}
