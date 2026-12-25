//! Entries slice — Batch 615 (2026-12-26): the `DoSA++` sparse-attention
//! indexer batch, KERNEL half (Plan 590, Research 596 the controlling
//! record). Source: llm-sys/dosapp-artifact @
//! `48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18`, tree
//! `implementation/src/folded`; Apache-2.0 through its `SGLang` base, no
//! LICENSE at the artifact root. The source is CUDA; the shapes below are
//! original minimal Rust models of each law, with nothing translated.
//! `NotBenchable`-by-platform (sm100 kernels). Fixture preflight:
//! `corpus/fixtures/b615_fixtures.rs`, debug AND -O.

use crate::domains::kernel_opt::corpus::KernelRule;

/// Data table, not logic.
#[must_use]
pub fn entries() -> Vec<KernelRule> {
    vec![
        selection_group_scores_candidate_union(),
        quota_histogram_cap_from_pigeonhole(),
        coarse_score_record_rescores_boundary_cell(),
        gated_head_proxy_folds_by_tail_rate(),
    ]
}

fn selection_group_scores_candidate_union() -> KernelRule {
    KernelRule {
        rule_id: "selection-group-scores-candidate-union-inside-common-visibility".to_string(),
        gpu_concept: r"MECHANISM (cross-query candidate sharing for an exact rescore; category I — block-sparse selection): neighbouring queries of a sparse-attention indexer each propose their own candidate keys, and most proposals overlap. OR the keep-bitmaps of a small query group, gather every surviving key ONCE, and let every query of the group score the WHOLE union with its own exact heads. No membership mask is kept. THE LAW: a SELECTION may drop the mask because a candidate another member proposed can only raise the k-th exact score, never lower it; a key proposed by any member stays a candidate for that member. An attention gather may not do this, since an extra block changes its output. THE BOUND: share only inside the INTERSECTION of the members' visible intervals. Outside it a key stays in its proposer's private stream, otherwise an earlier query selects a key it must not see. COST: a key with c proposers costs 1 load instead of c, and 4 scores instead of c in a group of 4, so it pays when the gather, not the score, is the bottleneck. RESULT CONTRACT: selections are not bit-identical to the unshared run; recall against the exact top-k is equal or better. REGIME: consecutive prefill queries with overlapping proposals, tile-wide matrix hardware that scores a group in one pass. ANTI-REGIME: unrelated queries (the union is the sum, every score is extra), decode with one query, consumers that need the unshared ids reproduced. KINSHIP, compose never merge: `block-sparse-union-lists-packed-entry-token-major-values` (entries_gpu_117) owns the union list with one load per tile and KEEPS a per-row mask because it feeds attention; `verify-window-weight-load-amortization-exact` (entries_gpu_163) shares a weight load across positions. This rule owns only the mask-free selection case and its visibility bound. SOURCE: llm-sys/dosapp-artifact @ 48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18, dosa_plus_scan/bounded_common_pages_v4.cuh:239 'Union only inside the intersection of all four original visible intervals.' and bounded_common_v5.cuh:16 'Sharing is always union-any over the full live suffix.' Present upstream: decision content, never a PR. FIXTURE f615_r1: 200 random groups lose no member proposal and leak no unseen key; the tamper arms show the leak past the intersection and the loss when a member's bits are dropped. Batch 615 / Plan 590 / Research 596.".to_string(),
        ref_shape: r"// ref_shape: every query gathers its own candidates; a key that four
// neighbouring queries propose is loaded four times.
#![allow(dead_code)]

fn gather_per_query(proposals: &[Vec<bool>]) -> Vec<Vec<usize>> {
    proposals
        .iter()
        .map(|row| (0..row.len()).filter(|&key| row[key]).collect())
        .collect()
}

#[test]
fn a_shared_key_loads_once_per_query() {
    let proposals = vec![vec![false, true, true]; 4];
    let loads: usize = gather_per_query(&proposals).iter().map(Vec::len).sum();
    assert_eq!(loads, 8);
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: one gather for the group's union; keys outside the
// common visible interval stay private to their proposer.
#![allow(dead_code)]

struct Shared {
    common: Vec<usize>,
    solo: Vec<Vec<usize>>,
}

fn gather_group(proposals: &[Vec<bool>], visible: &[(usize, usize)]) -> Shared {
    let low = visible.iter().map(|v| v.0).max().unwrap_or(0);
    let high = visible.iter().map(|v| v.1).min().unwrap_or(0);
    let keys = proposals.first().map_or(0, Vec::len);
    let common = (low..high.min(keys))
        .filter(|&key| proposals.iter().any(|row| row[key]))
        .collect();
    let solo = proposals
        .iter()
        .map(|row| {
            (0..keys)
                .filter(|&key| row[key] && !(low..high).contains(&key))
                .collect()
        })
        .collect();
    Shared { common, solo }
}

#[test]
fn a_shared_key_loads_once_and_no_unseen_key_leaks() {
    let mut proposals = vec![vec![false, true, true, false]; 4];
    proposals[3][3] = true;
    let shared = gather_group(&proposals, &[(0, 3), (0, 3), (0, 3), (0, 4)]);
    assert_eq!(shared.common, vec![1, 2]);
    assert!(shared.solo[0].is_empty());
    assert_eq!(shared.solo[3], vec![3]);
}
"
        .to_string(),
    }
}

fn quota_histogram_cap_from_pigeonhole() -> KernelRule {
    KernelRule {
        rule_id: "quota-selection-histogram-cap-from-vote-pigeonhole".to_string(),
        gpu_concept: r"MECHANISM (exact most-voted selection without a sort; category B — compute): pick the Q most-voted ids out of N from V votes, ties to the smaller id, for example to choose which keys sit in a hot prefix. Count votes per id, histogram the COUNTS with everything above a cap C merged into the top bin, walk the bins down to the cutoff count, then keep ids strictly above the cutoff plus the first ties in id order. THE LAW: the merged top bin is still exact when C >= ceil(V / Q). More than Q ids with at least C votes would need more than V votes; exactly Q such ids spend every vote, so all of them hold exactly C and none is hidden above. The cutoff therefore never falls inside a bin that mixes different counts. A few hundred bins replace a sort over N ids. DETAILS THAT BREAK IT: leave zero counts out of the histogram, so when fewer than Q ids have votes the cutoff becomes zero and the smallest unvoted ids fill the quota; take ties by a prefix sum over ascending tiles, so the pick is deterministic; when query rows are sharded over devices, gather the published ids first and let each device vote over the same rows, because local votes give each device a different layout. REGIME: V and Q fixed or bounded before launch, integer counts. ANTI-REGIME: weighted or fractional votes (the count bound is gone), Q so small that V / Q bins cost more than a sort, V unknown when the buffer is sized. KINSHIP, compose never merge: `radix-select-ordered-key-topk` (entries_gpu_20) with its two-level counting-select rider selects on arbitrary keys through refinement passes; `decayed-frequency-eviction-recency-tiebreak-route-protection` (entries_gpu_10) is a cache-victim policy. This rule owns the single-pass cap derived from the vote budget. SOURCE: llm-sys/dosapp-artifact @ 48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18, dosa_plus/hot_prior.py `histogram`: 'Reserve bin zero for real zero votes and padding; positive counts occupy 1..256.' with 1536 rows x 2048 ids over a 12288 quota = exactly 256. The source states no reason for 256; the pigeonhole argument is ours. FIXTURE f615_r2: 300 random ballots equal the full sort, the exact-edge case holds, a cap below the bound picks wrong ids. Batch 615 / Plan 590 / Research 596.".to_string(),
        ref_shape: r"// ref_shape: a full sort of every id to pick a fixed quota.
#![allow(dead_code)]

fn most_voted(counts: &[u32], quota: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..counts.len()).collect();
    order.sort_by_key(|&id| (std::cmp::Reverse(counts[id]), id));
    order.truncate(quota);
    order.sort_unstable();
    order
}

#[test]
fn ties_go_to_the_smaller_id() {
    assert_eq!(most_voted(&[2, 5, 2, 2], 2), vec![0, 1]);
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: one capped histogram of the counts; the cap comes from
// the vote budget, so the merged top bin cannot hide a wrong pick.
#![allow(dead_code)]

fn most_voted(counts: &[u32], votes: usize, quota: usize) -> Vec<usize> {
    let cap = votes.div_ceil(quota.max(1)).max(1);
    let mut bins = vec![0usize; cap + 1];
    for &count in counts {
        bins[(count as usize).min(cap)] += 1;
    }
    let (mut above, mut cutoff) = (0usize, 0usize);
    for bin in (1..=cap).rev() {
        if above + bins[bin] >= quota {
            cutoff = bin;
            break;
        }
        above += bins[bin];
    }
    let mut ties = quota - above;
    let mut picked = Vec::with_capacity(quota);
    for (id, &count) in counts.iter().enumerate() {
        let count = count as usize;
        if count > cutoff {
            picked.push(id);
        } else if count == cutoff && ties > 0 {
            ties -= 1;
            picked.push(id);
        }
    }
    picked
}

#[test]
fn matches_the_sort_including_the_exact_edge() {
    assert_eq!(most_voted(&[2, 5, 2, 2], 11, 2), vec![0, 1]);
    // two ids hold every vote: cap 4 is still exact
    assert_eq!(most_voted(&[0, 4, 0, 4], 8, 2), vec![1, 3]);
    // fewer voted ids than the quota
    assert_eq!(most_voted(&[0, 0, 0, 3], 3, 2), vec![0, 3]);
}
"
        .to_string(),
    }
}

fn coarse_score_record_rescores_boundary_cell() -> KernelRule {
    KernelRule {
        rule_id: "coarse-score-record-rescores-only-the-boundary-cell".to_string(),
        gpu_concept: r"MECHANISM (compact candidate records with an exact selection; category N — dtype): a rescore stage that appends (f32 score, i32 id) per survivor writes 8 bytes each, then selects over them. Store a 20-bit order-preserving score CELL and the exact 20-bit id in 5 bytes instead: one byte plane for the low 8 bits and one 32-bit word with the high 12 bits over the id. Select on the cell. THE LAW: the cell keeps order between cells and loses it inside one, so every record strictly better than the boundary cell is final, and ONLY the records inside the cell holding rank K get their full-precision score recomputed. The result equals a full-precision selection. THE CODE: canonicalise -0 to +0, map the float to an ordered integer, drop 12 low bits. In the exact-score domain the code DESCENDS, a smaller code is a better score, which puts the all-ones sentinel for a non-finite score at the losing end; an ascending code would make that same sentinel win. Keep the code domain of approximate scores apart from the exact one, because the first needs an error radius and the second must have radius zero. LIMITS: the id must fit its field, check the key capacity at the entry since a wider id aliases another key silently. REGIME: many survivors per row, key count at most 2^20, a rescore available for a few hundred boundary rows. ANTI-REGIME: scores crowded into one cell (the rescore covers most records), consumers that read scores back at full precision, short contexts where fp32 records already fit; the source itself switches to fp32 records in its merged short path. KINSHIP, compose never merge: `radix-select-ordered-key-topk` (entries_gpu_20) owns the ordered-key transform and the select; `int8-screen-error-bound-certifies-exact-rescore` (entries_gpu_121) rescores an APPROXIMATE screen under an error bound, while here the stored score is exact and merely truncated. SOURCE: llm-sys/dosapp-artifact @ 48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18, dosa_plus_finish/common/record5_codec.cuh `pack_word`, h32_record5_codec.cuh `encode`, post/boundary.cuh `complete_pair64`. FIXTURE f615_r4: order over 200,000 random float pairs, 200 crowded-band selections equal full precision, code order alone picks the wrong row. Batch 615 / Plan 590 / Research 596.".to_string(),
        ref_shape: r"// ref_shape: 8 bytes per survivor, the full score kept only to rank it.
#![allow(dead_code)]

fn select(records: &[(f32, u32)], k: usize) -> Vec<u32> {
    let mut sorted = records.to_vec();
    sorted.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    sorted.truncate(k);
    let mut ids: Vec<u32> = sorted.into_iter().map(|(_, id)| id).collect();
    ids.sort_unstable();
    ids
}

#[test]
fn picks_the_best_scores() {
    assert_eq!(select(&[(1.0, 0), (3.0, 1), (2.0, 2)], 2), vec![1, 2]);
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: 5-byte records; cells above the boundary are final and
// only the boundary cell is rescored at full precision.
#![allow(dead_code)]

const INVALID: u32 = 0xF_FFFF;

// a smaller cell is a better score
fn encode(score: f32) -> u32 {
    if !score.is_finite() {
        return INVALID;
    }
    let bits = if score == 0.0 { 0 } else { score.to_bits() };
    let ordered = if bits >> 31 == 1 { !bits } else { bits ^ 0x8000_0000 };
    !ordered >> 12
}

fn pack(cell: u32, id: u32) -> (u8, u32) {
    ((cell & 0xFF) as u8, ((cell >> 8) << 20) | (id & 0xF_FFFF))
}

fn unpack(record: (u8, u32)) -> (u32, u32) {
    (((record.1 >> 20) << 8) | u32::from(record.0), record.1 & 0xF_FFFF)
}

fn select(records: &[(u8, u32)], k: usize, rescore: impl Fn(u32) -> f32) -> Vec<u32> {
    if k == 0 || records.len() < k {
        return records.iter().map(|&r| unpack(r).1).take(k).collect();
    }
    let mut cells: Vec<u32> = records.iter().map(|&r| unpack(r).0).collect();
    let boundary = *cells.select_nth_unstable(k - 1).1;
    let mut picked = Vec::with_capacity(k);
    let mut tied = Vec::new();
    for &record in records {
        let (cell, id) = unpack(record);
        if cell < boundary {
            picked.push(id);
        } else if cell == boundary {
            tied.push((rescore(id), id));
        }
    }
    tied.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let missing = k - picked.len();
    picked.extend(tied.iter().take(missing).map(|&(_, id)| id));
    picked.sort_unstable();
    picked
}

#[test]
fn one_cell_apart_scores_still_select_exactly() {
    let exact = [1.000_01f32, 1.000_02, 3.0, f32::NAN];
    assert_eq!(encode(exact[0]), encode(exact[1]));
    let records: Vec<(u8, u32)> =
        exact.iter().zip(0..).map(|(&s, id)| pack(encode(s), id)).collect();
    assert_eq!(select(&records, 2, |id| exact[id as usize]), vec![1, 2]);
}
"
        .to_string(),
    }
}

fn gated_head_proxy_folds_by_tail_rate() -> KernelRule {
    KernelRule {
        rule_id: "gated-head-proxy-folds-by-tail-activation-rate".to_string(),
        gpu_concept: r"MECHANISM (one-vector screen for a sum of gated heads; category I — block-sparse selection): a multi-head indexer scores a key as sum_h w_h * relu(q_h . k), so an exact scan costs one dot product per head per key. A linear proxy q~ . k screens the keys with ONE dot product and the exact score runs on the survivors only. THE LAW: fold each head by how often its gate is OPEN on high-scoring keys, q~ = sum_h w_h * p_h * q_h, where p_h is the active fraction of head h over the best 2 percent of a small exactly scored sample. Folding with p_h = 1 treats every gate as open and pays a key for a head that is really off: w_h < 0 with q_h . k < 0 contributes 0 exactly and a positive amount to the linear sum. Take the rates from the TAIL, not from all keys, because only the ranking near the cutoff matters. CUTOFF CLAUSE: the proxy threshold comes from a sample too, a 512-bin histogram of 4096 proxy scores with interpolation inside the bin that holds rank budget * samples / keys. That hits the budget on average and guarantees nothing, so keep a hard per-query cap behind it and an exact fallback for rows that overflow. A non-finite score or rate must disable the proxy for the row, never flow into it. REGIME: many gated heads over a long key set, a fixed candidate budget, an exact rescore after the screen. ANTI-REGIME: ungated heads (the fold is already exact), keys so few that the sample costs as much as the scan, callers that need a certificate: the screen is approximate and can miss a true winner. KINSHIP, compose never merge: `cauchy-schwarz-greedy-lm-head-bound-prune` (entries_gpu_184) and `int8-screen-error-bound-certifies-exact-rescore` (entries_gpu_121) screen under a proven bound; this screen has none. SOURCE: llm-sys/dosapp-artifact @ 48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18, dosa_plus_upstream/focus_pack_v2.cuh (rate = active / tail count, then weight * rate), focus_cut.cuh (the ceil(valid / 50) cut), rank_pack_v2.cuh (the histogram cutoff). FIXTURE f615_r7: on 40 random 16-head problems, recall of the true top 64 in a 256-key budget is 0.902 against 0.804 for the all-active fold, better on 35 of 40; synthetic data, not a claim about any model. Batch 615 / Plan 590 / Research 596.".to_string(),
        ref_shape: r"// ref_shape: the proxy assumes that every gate is open.
#![allow(dead_code)]

fn fold_all_active(heads: &[[f32; 4]], weights: &[f32]) -> [f32; 4] {
    let mut proxy = [0.0; 4];
    for (head, weight) in heads.iter().zip(weights) {
        for (slot, x) in proxy.iter_mut().zip(head) {
            *slot += weight * x;
        }
    }
    proxy
}

#[test]
fn a_closed_gate_is_rewarded() {
    // exact score: -1 * relu(-2) = 0, the proxy says +2
    let proxy = fold_all_active(&[[1.0, 0.0, 0.0, 0.0]], &[-1.0]);
    let key = [-2.0f32, 0.0, 0.0, 0.0];
    let score: f32 = proxy.iter().zip(&key).map(|(a, b)| a * b).sum();
    assert_eq!(score, 2.0);
}
"
        .to_string(),
        opt_pattern: r"// opt_pattern: weight each head by its open-gate rate over the best
// sampled keys, measured with the exact score.
#![allow(dead_code)]

fn dot(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn exact(heads: &[[f32; 4]], weights: &[f32], key: &[f32; 4]) -> f32 {
    heads.iter().zip(weights).map(|(h, w)| w * dot(h, key).max(0.0)).sum()
}

// None: a non-finite sample score or an empty sample, scan exactly instead
fn fold_by_tail_rate(
    heads: &[[f32; 4]],
    weights: &[f32],
    sample: &[[f32; 4]],
) -> Option<[f32; 4]> {
    let mut scored: Vec<(f32, &[f32; 4])> =
        sample.iter().map(|key| (exact(heads, weights, key), key)).collect();
    if scored.is_empty() || scored.iter().any(|(score, _)| !score.is_finite()) {
        return None;
    }
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.truncate(sample.len().div_ceil(50));
    let mut proxy = [0.0; 4];
    for (head, weight) in heads.iter().zip(weights) {
        let open = scored.iter().filter(|(_, key)| dot(head, key) > 0.0).count();
        let rate = open as f32 / scored.len() as f32;
        for (slot, x) in proxy.iter_mut().zip(head) {
            *slot += weight * rate * x;
        }
    }
    Some(proxy)
}

#[test]
fn a_head_that_is_off_in_the_tail_leaves_the_proxy() {
    let heads = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
    let sample = [[-2.0, 3.0, 0.0, 0.0], [2.0, 0.5, 0.0, 0.0]];
    let proxy = fold_by_tail_rate(&heads, &[-1.0, 1.0], &sample);
    assert_eq!(proxy, Some([0.0, 1.0, 0.0, 0.0]));
    assert_eq!(fold_by_tail_rate(&heads, &[-1.0, 1.0], &[]), None);
}
"
        .to_string(),
    }
}
