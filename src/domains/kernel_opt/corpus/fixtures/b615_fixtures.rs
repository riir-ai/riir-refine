//! Batch 615 `kernel_opt` fixture preflight — the DoSA++ sparse-attention
//! indexer batch (Plan 590 / Research 596; source
//! llm-sys/dosapp-artifact @ `48494e3a8e658eeb6ced1e7fc8fb2d5f9a15fc18`).
//! ORIGINAL MODELS ONLY: each arm is our own Rust model of the law, with
//! no source code or source strings.
//!
//! Compiled AND executed before entry with
//! `rustc --edition 2021 --test b615_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Pre-registered falsifiers (Plan 590, before any corpus edit):
//! - R1 dies if a key some member proposed and may see is missing from
//!   that member's candidates after sharing.
//! - R6 (landed as a face) dies if the write gate changes the selection.
//! - R7 dies if the rate-weighted fold never beats the all-active fold on
//!   heads with a non-linear gate.

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
}

/// Exact order: higher score first, ties to the smaller id.
fn topk(mut scored: Vec<(f32, usize)>, k: usize) -> Vec<usize> {
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.truncate(k);
    scored.into_iter().map(|(_, id)| id).collect()
}

// ── R1: cross-query candidate union, one gather per shared key ──────────

const GROUP: usize = 4;

struct GroupCase {
    proposals: [Vec<bool>; GROUP],
    visible: [(usize, usize); GROUP],
    scores: [Vec<f32>; GROUP],
}

struct Gathered {
    common: Vec<usize>,
    solo: [Vec<usize>; GROUP],
}

impl Gathered {
    fn loads(&self) -> usize {
        self.common.len() + self.solo.iter().map(Vec::len).sum::<usize>()
    }
    fn candidates(&self, query: usize) -> Vec<usize> {
        let mut ids = self.common.clone();
        ids.extend(&self.solo[query]);
        ids
    }
}

fn group_case(rng: &mut Rng, keys: usize) -> GroupCase {
    let visible: [(usize, usize); GROUP] =
        std::array::from_fn(|q| (q * 3, keys - (GROUP - 1 - q) * 5));
    let scores: [Vec<f32>; GROUP] =
        std::array::from_fn(|_| (0..keys).map(|_| rng.unit()).collect());
    let shared: Vec<bool> = (0..keys).map(|_| rng.below(8) == 0).collect();
    let proposals = std::array::from_fn(|q| {
        (0..keys)
            .map(|key| {
                let seen = key >= visible[q].0 && key < visible[q].1;
                let own = rng.below(32) == 0;
                seen && ((shared[key] && rng.below(4) != 0) || own)
            })
            .collect()
    });
    GroupCase {
        proposals,
        visible,
        scores,
    }
}

fn share_inside_intersection(case: &GroupCase) -> Gathered {
    let low = case.visible.iter().map(|v| v.0).max().unwrap_or(0);
    let high = case.visible.iter().map(|v| v.1).min().unwrap_or(0);
    let mut out = Gathered {
        common: Vec::new(),
        solo: Default::default(),
    };
    for key in 0..case.scores[0].len() {
        if key >= low && key < high {
            if case.proposals.iter().any(|p| p[key]) {
                out.common.push(key);
            }
        } else {
            for (solo, proposed) in out.solo.iter_mut().zip(&case.proposals) {
                if proposed[key] {
                    solo.push(key);
                }
            }
        }
    }
    out
}

fn select(case: &GroupCase, query: usize, ids: &[usize], k: usize) -> Vec<usize> {
    topk(
        ids.iter().map(|&id| (case.scores[query][id], id)).collect(),
        k,
    )
}

#[test]
fn f615_r1_shared_gather_keeps_every_member_proposal() {
    let mut rng = Rng(0x9E37_79B9);
    let mut saved = 0usize;
    for _ in 0..200 {
        let case = group_case(&mut rng, 512);
        let shared = share_inside_intersection(&case);
        let separate: usize = case
            .proposals
            .iter()
            .map(|p| p.iter().filter(|&&bit| bit).count())
            .sum();
        assert!(shared.loads() <= separate);
        saved += separate - shared.loads();
        for q in 0..GROUP {
            let ids = shared.candidates(q);
            // the pre-registered falsifier: no proposed key may go missing
            for (key, &bit) in case.proposals[q].iter().enumerate() {
                assert!(!bit || ids.contains(&key), "member proposal lost");
            }
            // no key outside the member's own visible range may appear
            assert!(
                ids.iter()
                    .all(|&id| id >= case.visible[q].0 && id < case.visible[q].1)
            );
            // extra candidates can only raise the k-th exact score
            let own: Vec<usize> = (0..512).filter(|&key| case.proposals[q][key]).collect();
            let k = own.len().min(16);
            let alone = select(&case, q, &own, k);
            let together = select(&case, q, &ids, k);
            let kth = |picked: &[usize]| case.scores[q][picked[k - 1]];
            assert!(kth(&together) >= kth(&alone));
        }
    }
    assert!(saved > 0, "overlapping proposals must save loads");
}

#[test]
fn f615_r1_shared_key_with_c_proposers_loads_once() {
    let keys = 64;
    let mut proposals: [Vec<bool>; GROUP] = std::array::from_fn(|_| vec![false; keys]);
    for (query, row) in proposals.iter_mut().enumerate() {
        row[10] = true; // four proposers
        row[20] = query < 2; // two proposers
        row[30] = query == 3; // one proposer
    }
    let case = GroupCase {
        proposals,
        visible: [(0, keys); GROUP],
        scores: std::array::from_fn(|_| vec![0.0; keys]),
    };
    let shared = share_inside_intersection(&case);
    assert_eq!(shared.common, vec![10, 20, 30]);
    // separate gathers: 4 + 2 + 1 loads; shared: 3; evaluations: 3 keys x 4 queries
    assert_eq!(shared.loads(), 3);
    assert_eq!(shared.common.len() * GROUP, 12);
}

#[test]
fn f615_r1_tamper_union_past_the_intersection_leaks_an_unseen_key() {
    let keys = 64;
    let mut proposals: [Vec<bool>; GROUP] = std::array::from_fn(|_| vec![false; keys]);
    proposals[3][60] = true; // only query 3 may see key 60
    let mut scores: [Vec<f32>; GROUP] = std::array::from_fn(|_| vec![0.1; keys]);
    scores[0][60] = 9.0;
    let case = GroupCase {
        proposals,
        visible: [(0, 58), (0, 59), (0, 60), (0, 61)],
        scores,
    };
    let naive: Vec<usize> = (0..keys)
        .filter(|&key| case.proposals.iter().any(|p| p[key]))
        .collect();
    assert_eq!(
        select(&case, 0, &naive, 1),
        vec![60],
        "the naive union leaks a future key"
    );
    let shared = share_inside_intersection(&case);
    assert!(shared.common.is_empty());
    assert!(!shared.candidates(0).contains(&60));
    assert!(shared.candidates(3).contains(&60));
}

#[test]
fn f615_r1_tamper_dropping_one_member_changes_its_selection() {
    let keys = 64;
    let mut proposals: [Vec<bool>; GROUP] = std::array::from_fn(|_| vec![false; keys]);
    proposals[2][40] = true;
    proposals[0][5] = true;
    let mut scores: [Vec<f32>; GROUP] = std::array::from_fn(|_| vec![0.1; keys]);
    scores[2][40] = 5.0;
    let case = GroupCase {
        proposals,
        visible: [(0, keys); GROUP],
        scores,
    };
    let full = share_inside_intersection(&case);
    assert_eq!(select(&case, 2, &full.common, 1), vec![40]);
    let dropped: Vec<usize> = (0..keys)
        .filter(|&key| [0, 1, 3].iter().any(|&q: &usize| case.proposals[q][key]))
        .collect();
    assert_ne!(select(&case, 2, &dropped, 1), vec![40]);
}

// ── R2: exact quota selection from a capped count histogram ─────────────

fn ballot(counts: &[u32], quota: usize, cap: u32) -> Vec<usize> {
    // bins 1..=cap; a zero count stays out of the histogram
    let mut bins = vec![0usize; cap as usize + 1];
    for &count in counts {
        bins[count.min(cap) as usize] += 1;
    }
    let mut above = 0usize;
    let mut cutoff = 0u32;
    for bin in (1..=cap).rev() {
        if above + bins[bin as usize] >= quota {
            cutoff = bin;
            break;
        }
        above += bins[bin as usize];
    }
    // strictly above the cutoff, then cutoff ties in ascending id order
    let mut ties = quota - above;
    let mut picked = Vec::with_capacity(quota);
    for (id, &count) in counts.iter().enumerate() {
        if count > cutoff {
            picked.push(id);
        } else if count == cutoff && ties > 0 {
            ties -= 1;
            picked.push(id);
        }
    }
    picked
}

fn ballot_oracle(counts: &[u32], quota: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..counts.len()).collect();
    order.sort_by_key(|&id| (std::cmp::Reverse(counts[id]), id));
    order.truncate(quota);
    order.sort_unstable();
    order
}

fn pigeonhole_cap(total: usize, quota: usize) -> u32 {
    total.div_ceil(quota).max(1) as u32
}

#[test]
fn f615_r2_capped_histogram_matches_the_full_sort() {
    let mut rng = Rng(0xB5AD_4ECE);
    for round in 0..300 {
        let keys = 256 + rng.below(256);
        let quota = 32 + rng.below(64);
        let mut counts = vec![0u32; keys];
        let ballots = 1 + rng.below(4096);
        for _ in 0..ballots {
            // alternate flat and heavily skewed vote traffic
            let id = if round % 2 == 0 {
                rng.below(keys)
            } else {
                rng.below(keys).min(rng.below(keys)).min(rng.below(keys)) / 4
            };
            counts[id] += 1;
        }
        let cap = pigeonhole_cap(ballots, quota);
        assert_eq!(ballot(&counts, quota, cap), ballot_oracle(&counts, quota));
    }
}

#[test]
fn f615_r2_cap_is_exact_at_the_pigeonhole_edge() {
    let (keys, quota, cap) = (64usize, 8usize, 16u32);
    // exactly `quota` keys hold exactly `cap` votes: every ballot is spent
    let mut counts = vec![0u32; keys];
    for id in (1..keys).step_by(8) {
        counts[id] = cap;
    }
    assert_eq!(
        pigeonhole_cap(counts.iter().sum::<u32>() as usize, quota),
        cap
    );
    assert_eq!(ballot(&counts, quota, cap), ballot_oracle(&counts, quota));
    // fewer voted keys than the quota: the rest fill by smallest id
    let mut sparse = vec![0u32; keys];
    sparse[50] = 3;
    assert_eq!(ballot(&sparse, quota, cap), vec![0, 1, 2, 3, 4, 5, 6, 50]);
}

#[test]
fn f615_r2_tamper_cap_below_the_bound_picks_wrong_keys() {
    let (keys, quota) = (64usize, 8usize);
    let mut counts = vec![0u32; keys];
    for (id, count) in counts.iter_mut().enumerate().take(32) {
        *count = 4 + u32::from(id >= 24) * 8; // the last eight hold 12 votes
    }
    let total = counts.iter().sum::<u32>() as usize;
    let right = pigeonhole_cap(total, quota);
    assert_eq!(ballot(&counts, quota, right), (24..32).collect::<Vec<_>>());
    // cap 4 merges 4-vote and 12-vote keys in one bin
    assert_ne!(ballot(&counts, quota, 4), ballot_oracle(&counts, quota));
}

#[test]
fn f615_r2_tamper_rank_local_votes_diverge() {
    let quota = 1;
    let rank_a = [3u32, 0, 2, 0];
    let rank_b = [0u32, 3, 2, 0];
    let pooled: Vec<u32> = rank_a.iter().zip(&rank_b).map(|(a, b)| a + b).collect();
    assert_ne!(ballot(&rank_a, quota, 8), ballot(&rank_b, quota, 8));
    assert_eq!(ballot(&pooled, quota, 8), vec![2]);
}

// ── R4: packed (coarse score cell, exact id) record ─────────────────────

const INVALID: u32 = 0xF_FFFF;

/// Descending cell: a smaller code is a better score; 12 low bits dropped.
fn cell(score: f32) -> u32 {
    let mut bits = score.to_bits();
    if bits & 0x7FFF_FFFF == 0 {
        bits = 0;
    }
    let ordered = if bits >> 31 == 1 {
        !bits
    } else {
        bits ^ 0x8000_0000
    };
    !ordered >> 12
}

fn encode(score: f32) -> u32 {
    if score.is_finite() {
        cell(score)
    } else {
        INVALID
    }
}

fn pack(code: u32, id: u32) -> (u8, u32) {
    (code as u8, ((code >> 8) << 20) | (id & 0xF_FFFF))
}

fn unpack(record: (u8, u32)) -> (u32, u32) {
    (
        ((record.1 >> 20) << 8) | u32::from(record.0),
        record.1 & 0xF_FFFF,
    )
}

/// Whole cells better than the boundary cell are final; the boundary cell
/// is rescored exactly. Returns the ids and the number of rescored rows.
fn select_records(records: &[(u8, u32)], exact: &[f32], k: usize) -> (Vec<usize>, usize) {
    let mut codes: Vec<u32> = records.iter().map(|&r| unpack(r).0).collect();
    codes.sort_unstable();
    let boundary = codes[k - 1];
    let mut picked = Vec::with_capacity(k);
    let mut tied = Vec::new();
    for &record in records {
        let (code, id) = unpack(record);
        if code < boundary {
            picked.push(id as usize);
        } else if code == boundary {
            tied.push((exact[id as usize], id as usize));
        }
    }
    let rescored = tied.len();
    picked.extend(topk(tied, k - picked.len()));
    picked.sort_unstable();
    (picked, rescored)
}

#[test]
fn f615_r4_record_round_trips_and_orders_scores() {
    for code in [0u32, 1, 0xFF, 0x100, 0x800, 0xF_F7FF, INVALID] {
        for id in [0u32, 1, 0xFF, 0x7_FFFF, 0xF_FFFF] {
            assert_eq!(unpack(pack(code, id)), (code, id));
        }
    }
    let mut rng = Rng(0xC2B2_AE35);
    for _ in 0..200_000 {
        let a = f32::from_bits(rng.next() as u32);
        let b = f32::from_bits(rng.next() as u32);
        if a.is_finite() && b.is_finite() && a > b {
            assert!(encode(a) <= encode(b), "{a} vs {b}");
        }
    }
    // every finite score ranks ahead of the sentinel; the zeros share a cell
    assert!(encode(f32::MIN) < INVALID && encode(f32::MAX) < encode(f32::MIN));
    assert_eq!(encode(0.0), encode(-0.0));
    assert_eq!(encode(f32::NAN), INVALID);
}

#[test]
fn f615_r4_boundary_cell_rescore_equals_full_precision() {
    let mut rng = Rng(0x1656_67B1);
    for _ in 0..200 {
        // a narrow band forces many scores into one cell
        let exact: Vec<f32> = (0..600).map(|_| 1.0 + rng.unit() * 0.01).collect();
        let records: Vec<(u8, u32)> = exact
            .iter()
            .enumerate()
            .map(|(id, &s)| pack(encode(s), id as u32))
            .collect();
        let k = 1 + rng.below(300);
        let mut oracle = topk(exact.iter().copied().zip(0..).collect(), k);
        oracle.sort_unstable();
        let (picked, rescored) = select_records(&records, &exact, k);
        assert_eq!(picked, oracle);
        assert!(
            rescored < exact.len() / 2,
            "only the boundary cell is rescored"
        );
    }
}

#[test]
fn f615_r4_tamper_code_order_alone_is_not_exact() {
    // both scores fall in one cell; the better one has the larger id
    let exact = [1.000_01f32, 1.000_02];
    assert_eq!(encode(exact[0]), encode(exact[1]));
    let records: Vec<(u8, u32)> = exact
        .iter()
        .enumerate()
        .map(|(id, &s)| pack(encode(s), id as u32))
        .collect();
    let mut by_code = records.clone();
    by_code.sort_by_key(|&r| unpack(r));
    assert_eq!(
        unpack(by_code[0]).1,
        0,
        "code order alone picks the worse row"
    );
    assert_eq!(select_records(&records, &exact, 1).0, vec![1]);
    // an id past 20 bits aliases another key silently
    assert_eq!(unpack(pack(5, 1 << 20)).1, 0);
}

// ── R7: activation-rate folding of gated heads into one proxy ───────────

const HEADS: usize = 16;
const DIM: usize = 16;

struct GatedHeads {
    heads: Vec<[f32; DIM]>,
    weights: [f32; HEADS],
}

fn dot(a: &[f32; DIM], b: &[f32; DIM]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl GatedHeads {
    fn exact(&self, key: &[f32; DIM]) -> f32 {
        self.heads
            .iter()
            .zip(&self.weights)
            .map(|(h, w)| w * dot(h, key).max(0.0))
            .sum()
    }
    fn fold(&self, rates: &[f32; HEADS]) -> [f32; DIM] {
        let mut folded = [0.0; DIM];
        for ((head, weight), rate) in self.heads.iter().zip(&self.weights).zip(rates) {
            for (slot, x) in folded.iter_mut().zip(head) {
                *slot += weight * rate * x;
            }
        }
        folded
    }
    /// Per-head active fraction over the best 2% of an evenly spaced sample.
    fn tail_rates(&self, keys: &[[f32; DIM]], samples: usize) -> [f32; HEADS] {
        let stride = keys.len() / samples;
        let sample: Vec<&[f32; DIM]> = keys.iter().step_by(stride).take(samples).collect();
        let scored = sample
            .iter()
            .enumerate()
            .map(|(i, k)| (self.exact(k), i))
            .collect();
        let tail = topk(scored, samples.div_ceil(50));
        std::array::from_fn(|h| {
            let active = tail
                .iter()
                .filter(|&&i| dot(&self.heads[h], sample[i]) > 0.0)
                .count();
            active as f32 / tail.len() as f32
        })
    }
}

fn gated_problem(rng: &mut Rng, keys: usize) -> (GatedHeads, Vec<[f32; DIM]>) {
    let heads = (0..HEADS)
        .map(|_| std::array::from_fn(|_| rng.signed()))
        .collect();
    let weights = std::array::from_fn(|_| rng.signed());
    let keys = (0..keys)
        .map(|_| std::array::from_fn(|_| rng.signed()))
        .collect();
    (GatedHeads { heads, weights }, keys)
}

fn recall(
    problem: &GatedHeads,
    keys: &[[f32; DIM]],
    proxy: &[f32; DIM],
    k: usize,
    budget: usize,
) -> f32 {
    let truth = topk(
        keys.iter()
            .enumerate()
            .map(|(i, x)| (problem.exact(x), i))
            .collect(),
        k,
    );
    let kept = topk(
        keys.iter()
            .enumerate()
            .map(|(i, x)| (dot(proxy, x), i))
            .collect(),
        budget,
    );
    truth.iter().filter(|id| kept.contains(id)).count() as f32 / k as f32
}

#[test]
fn f615_r7_tail_rates_beat_the_all_active_fold() {
    let mut rng = Rng(0x27D4_EB2F);
    let (mut all_active, mut folded, mut wins) = (0.0f32, 0.0f32, 0);
    let trials = 40;
    for _ in 0..trials {
        let (problem, keys) = gated_problem(&mut rng, 4096);
        let rates = problem.tail_rates(&keys, 512);
        let naive = recall(&problem, &keys, &problem.fold(&[1.0; HEADS]), 64, 256);
        let ours = recall(&problem, &keys, &problem.fold(&rates), 64, 256);
        all_active += naive;
        folded += ours;
        wins += i32::from(ours > naive);
    }
    let (naive, ours) = (all_active / trials as f32, folded / trials as f32);
    println!("R7 recall: all-active {naive:.4}, tail-rate {ours:.4}, wins {wins}/{trials}");
    assert!(ours > naive, "pre-registered falsifier: {ours} vs {naive}");
}

#[test]
fn f615_r7_all_active_fold_rewards_a_suppressed_head() {
    // weight < 0 and activation < 0: the gate gives 0, the linear fold +2
    let mut heads = vec![[0.0; DIM]; HEADS];
    heads[0][0] = 1.0;
    let mut weights = [0.0; HEADS];
    weights[0] = -1.0;
    let problem = GatedHeads { heads, weights };
    let mut key = [0.0; DIM];
    key[0] = -2.0;
    assert_eq!(problem.exact(&key), 0.0);
    assert_eq!(dot(&problem.fold(&[1.0; HEADS]), &key), 2.0);
    assert_eq!(dot(&problem.fold(&[0.0; HEADS]), &key), 0.0);
}

/// Sampled histogram cutoff: interpolate inside the bin holding the rank.
fn sampled_cutoff(sample: &[f32], population: usize, budget: usize) -> f32 {
    let low = sample.iter().copied().fold(f32::INFINITY, f32::min);
    let high = sample.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let step = ((high - low) / 512.0).max(1e-10);
    let mut bins = [0usize; 512];
    for &s in sample {
        bins[(((s - low) / step) as usize).min(511)] += 1;
    }
    let target = (budget as f32 * sample.len() as f32 / population as f32)
        .max(1.0)
        .min(sample.len() as f32);
    let mut above = 0usize;
    for bin in (0..512).rev() {
        let count = bins[bin];
        if (above + count) as f32 >= target {
            let part = ((above + count) as f32 - target) / count.max(1) as f32;
            return low + (bin as f32 + part.clamp(0.0, 1.0)) * step;
        }
        above += count;
    }
    low
}

#[test]
fn f615_r7_sampled_cutoff_is_an_estimate_that_needs_a_cap() {
    let mut rng = Rng(0x1234_5678);
    let (mut over, mut under) = (0, 0);
    for _ in 0..100 {
        let scores: Vec<f32> = (0..32_768).map(|_| rng.unit() + rng.unit()).collect();
        let sample: Vec<f32> = scores.iter().copied().step_by(8).collect();
        let cutoff = sampled_cutoff(&sample, scores.len(), 4096);
        let kept = scores.iter().filter(|&&s| s >= cutoff).count();
        assert!((3500..4700).contains(&kept), "kept {kept}");
        over += i32::from(kept > 4096);
        under += i32::from(kept < 4096);
    }
    assert!(
        over > 0 && under > 0,
        "the budget is hit on average, never guaranteed"
    );
}

// ── F-R6: a seed threshold gates writes and leaves the selection alone ──

#[test]
fn f615_f6_seed_threshold_gates_writes_only() {
    let mut rng = Rng(0xDEAD_BEEF);
    let k = 32;
    for _ in 0..200 {
        // coarse scores force ties at the threshold
        let scores: Vec<f32> = (0..1024).map(|_| rng.below(200) as f32).collect();
        let mut seed: Vec<f32> = scores[..256].to_vec();
        seed.sort_by(|a, b| b.total_cmp(a));
        let tau = seed[k - 1];
        let scored = |keep: &dyn Fn(f32) -> bool| -> Vec<(f32, usize)> {
            scores
                .iter()
                .copied()
                .zip(0..)
                .filter(|&(s, _)| keep(s))
                .collect()
        };
        let full = topk(scored(&|_| true), k);
        let gated = scored(&|s| s >= tau);
        assert!(gated.len() < scores.len());
        assert_eq!(topk(gated, k), full);
        // tamper: a threshold above the true k-th score loses rows
        let kth = scores[full[k - 1]];
        assert_ne!(topk(scored(&|s| s > kth), k), full);
    }
}

// ── F-R5: a fixed-capacity replay reads the live extent ─────────────────

fn valid_interval(begin: usize, end: usize, live: usize, capacity: usize) -> bool {
    live <= capacity && begin <= end && end <= live
}

#[test]
fn f615_f5_live_extent_bounds_a_fixed_capacity_replay() {
    let capacity = 64;
    let live = 40;
    let mut rows = vec![1.0f32; capacity];
    rows[live..].fill(99.0); // residue of a longer previous replay
    let sum = |end: usize| rows[..end].iter().sum::<f32>();
    assert_eq!(sum(live), 40.0);
    assert_ne!(
        sum(capacity),
        40.0,
        "the capacity reader consumes stale rows"
    );
    assert!(valid_interval(0, live, live, capacity));
    assert!(!valid_interval(0, capacity, live, capacity));
    assert!(!valid_interval(0, 10, capacity + 1, capacity));
}
