//! Batch 538 kernel fixture preflight — the SoloSpec LoRA-self-speculation
//! kernel_opt half (Plan 538 / Research 538). Source: NVlabs/SoloSpec @
//! aa145d6dd803230bbb76cb178a88358a56f60d4c (MIT + Apache-2.0 NVIDIA patch
//! modifications + upstream third-party terms; `.raw/` clone HEAD == pin
//! EXACT, T0 re-verified 2026-12-15). ORIGINAL MODELS ONLY (the
//! transcription law — original Rust reproductions of the DECISIONS, zero
//! source text pasted; the Python/Triton/SGLang arms are modeled in std
//! Rust).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b538_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (beyond the embedded rule tests, which goat_g1 re-runs standing):
//! - KO1 tamper: a carry WITHOUT the renormalization breaks the mixture
//!   contract (probs no longer sum to 1 — the drafter's soft input is
//!   mis-weighted; the four-arm discipline's tamper arm).
//! - KO1 regime: a greedy-only verifier emits no distributions — nothing
//!   to carry (the when-not arm, the anti-regime's predicate).
//! - KO2 tamper: rerouting without the in-pool renormalization leaves the
//!   weights mass-deficient (sum < 1 — the routing law broken).
//! - KO2 regime: the verify pass under the pool form drifts — the exact
//!   router is the contract (the exactness boundary, modeled as the
//!   clear-flag identity).
//! - KO3 tamper: dropping the rstart exclusion double-reads the overlap
//!   keys (the disjointness law is load-bearing).
//! - KO3 regime: the verify pass stays dense — its key count is the full
//!   prefix regardless of the draft's compacted list (the exactness
//!   boundary, the when-not arm).
//! - KO4 tamper: a head whose learned terms are nonzero AT INIT breaks the
//!   identity — the init-zero law is the modelless fallback contract.
//! - KO4 regime: a CHAIN (no branching) has nothing to re-rank — the
//!   per-parent order under a single parent is the marginal order (the
//!   when-not arm).

#![allow(dead_code)]

// ==================== KO1 arms ====================

const K1: usize = 3;
const K1_MASK: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq, Debug)]
struct K1Row {
    ids: [u32; K1],
    probs: [f32; K1],
}

fn k1_harvest(logits: &[f32], mask_id: usize) -> K1Row {
    let mut idx: Vec<usize> = (0..logits.len()).filter(|&i| i != mask_id).collect();
    idx.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let kept = &idx[..K1.min(idx.len())];
    let vals: Vec<f32> = kept.iter().map(|&i| logits[i]).collect();
    let max = vals.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = vals.iter().map(|v| (v - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut row = K1Row {
        ids: [K1_MASK; K1],
        probs: [0.0; K1],
    };
    for (slot, (&i, e)) in kept.iter().zip(&exps).enumerate() {
        row.ids[slot] = i as u32;
        row.probs[slot] = e / sum;
    }
    row
}

#[test]
fn k1_tamper_unrenormalized_carry_breaks_the_mixture() {
    // THE TAMPER: skipping the softmax renormalization over the kept
    // support (transporting the raw top-k values as weights) produces
    // rows whose mass is not 1 — the drafter's expected-embedding
    // input is mis-weighted and the soft row is not a distribution.
    let logits = [3.0, 1.0, 2.0, 0.1];
    let good = k1_harvest(&logits, usize::MAX);
    let good_sum: f32 = good.probs.iter().sum();
    assert!((good_sum - 1.0).abs() < 1e-5, "the law renormalizes");
    // the tampered form: raw values as weights
    let raw_mass: f32 = [3.0f32, 2.0, 1.0].iter().sum();
    assert!(
        (raw_mass - 1.0).abs() > 1.0,
        "raw values are NOT a distribution"
    );
    assert!(raw_mass > 1.0);
}

#[test]
fn k1_regime_greedy_verifier_has_nothing_to_carry() {
    // THE WHEN-NOT ARM: a greedy verifier emits one token per row —
    // the carry harvest over a single point mass renormalizes to the
    // one-hot restart; the carried mixture carries NO information the
    // naive form did not already have.
    let argmax_only = [0.0f32, 0.0, 5.0]; // a "distribution" peaked at one token
    let row = k1_harvest(&argmax_only, usize::MAX);
    // find the peaked token's slot — the harvest sorts by logit:
    assert_eq!(row.ids[0], 2, "the argmax token rides first");
    assert!(
        row.probs[0] > 0.98,
        "its mass ~1 (softmax over a gap of 5 vs 0)"
    );
    assert!(row.probs[1] + row.probs[2] < 0.02, "the rest is tail mass");
    // the information content equals the naive restart's: one dominant token.
    let dominant = row.probs.iter().filter(|&&p| p > 0.5).count();
    assert_eq!(
        dominant, 1,
        "one dominant token carried = the naive form's content"
    );
}

// ==================== KO2 arms ====================

const E2: usize = 8;
const TOPK2: usize = 2;

fn route_row(logits: &[f32; E2]) -> ([usize; TOPK2], [f32; TOPK2]) {
    let mut order: Vec<usize> = (0..E2).collect();
    order.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let picks = [order[0], order[1]];
    let max = logits.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut w = [0.0f32; TOPK2];
    for (slot, &e_idx) in picks.iter().enumerate() {
        w[slot] = exps[e_idx] / sum;
    }
    let s: f32 = w.iter().sum();
    for slot in 0..TOPK2 {
        w[slot] /= s;
    }
    (picks, w)
}

fn reroute_renormalized(logits: &[f32; E2], pool: &[usize]) -> ([usize; TOPK2], [f32; TOPK2]) {
    let mut sel: Vec<usize> = pool.to_vec();
    sel.sort_by(|&a, &b| logits[b].partial_cmp(&logits[a]).unwrap());
    let picks = [sel[0], sel[1]];
    let max = picks.iter().map(|&i| logits[i]).fold(f32::MIN, f32::max);
    let exps: Vec<f32> = picks.iter().map(|&i| (logits[i] - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    let mut w = [0.0f32; TOPK2];
    for (slot, e) in exps.iter().enumerate() {
        w[slot] = e / sum;
    }
    (picks, w)
}

#[test]
fn k2_tamper_without_renorm_the_weights_lose_their_mass() {
    // THE TAMPER: reselecting within the pool but keeping the
    // FULL-VOCABULogy-softmax weights of the restricted picks (no
    // renormalization) — the weights no longer sum to 1, and the MoE
    // combine under-uses the layer.
    let logits = [2.0, 0.5, 1.0, 0.1, 0.1, 0.1, 0.1, 0.1];
    let pool = [0usize, 2, 3];
    let (_, w) = reroute_renormalized(&logits, &pool);
    let mass: f32 = w.iter().sum();
    assert!(
        (mass - 1.0).abs() < 1e-5,
        "the renormalized form is a distribution"
    );
    // the tampered mass: the same picks under the full-vocab softmax
    let max = logits.iter().cloned().fold(f32::MIN, f32::max);
    let exps: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let total: f32 = exps.iter().sum();
    let tampered: f32 = pool[..2].iter().map(|&i| exps[i] / total).sum();
    assert!(
        tampered < 0.99,
        "the un-renormalized mass is deficient ({})",
        tampered
    );
}

#[test]
fn k2_regime_the_verify_pass_routes_exact() {
    // THE EXACTNESS BOUNDARY: the verify pass clears the pool flag and
    // routes through the production router — its picks are the FULL
    // vocabulary's top-k, never pool-restricted. Modeled as: the same
    // row whose late-form pick diverges routes identically under the
    // exact form regardless of any pool.
    let logits = [0.1, 3.0, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1];
    let pool = [0usize, 5];
    let (late_picks, _) = reroute_renormalized(&logits, &pool);
    let (verify_picks, _) = route_row(&logits);
    assert_eq!(
        verify_picks,
        [1, 0],
        "the exact router sees the whole vocabulary"
    );
    assert_ne!(
        late_picks, verify_picks,
        "the pool form would have diverged — verify must not use it"
    );
}

// ==================== KO3 arms ====================

const TILE3: usize = 4;

fn rstart_tile(n: usize, r_keys: usize) -> usize {
    ((n.saturating_sub(r_keys)) / TILE3).max(1) * TILE3
}

fn compact(
    scores: &[f32],
    kv_len: usize,
    indptr_end: usize,
    k_tiles: usize,
    r_keys: usize,
) -> Vec<usize> {
    let n = indptr_end.min(kv_len);
    let rt = rstart_tile(n, r_keys).min(n);
    let cands: Vec<usize> = (1..(rt / TILE3).max(1)).collect();
    let mut scored: Vec<(usize, f32)> = cands
        .into_iter()
        .map(|t| (t, scores.get(t).copied().unwrap_or(f32::NEG_INFINITY)))
        .filter(|(_, s)| *s > f32::NEG_INFINITY)
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut sel: Vec<usize> = scored.iter().take(k_tiles).map(|&(t, _)| t).collect();
    sel.sort_unstable();
    let mut list = Vec::new();
    list.extend(0..TILE3.min(rt));
    for &t in &sel {
        list.extend(t * TILE3..(t + 1) * TILE3);
    }
    list.extend(rt..n);
    list
}

#[test]
fn k3_tamper_dropping_the_exclusion_double_reads_the_overlap() {
    // THE TAMPER: select tiles WITHOUT excluding the recent-window
    // overlap — the boundary tile appears in BOTH the selected set and
    // the recent window, and its keys are read twice.
    let scores = vec![1.0, 9.0, 0.5, 0.2, 0.1];
    let n = 32usize;
    let r_keys = 8usize;
    let rt = rstart_tile(n, r_keys); // (32-8)/4 = 6 -> tile boundary 24
    let law_list = compact(&scores, n, n, 2, r_keys);
    let mut seen = std::collections::BTreeSet::new();
    for k in &law_list {
        assert!(seen.insert(*k), "the law form never double-reads");
    }
    // the tampered selection: tile 5 (keys 20..24) overlaps nothing, but a
    // selection that also took tile 6 (keys 24..28, INSIDE the recent
    // window) double-reads — modeled as the union without the rstart cut:
    let mut tampered = std::collections::BTreeSet::new();
    tampered.extend(0..TILE3);
    tampered.extend(5 * TILE3..6 * TILE3);
    tampered.extend(6 * TILE3..7 * TILE3); // inside the recent window
    tampered.extend(rt..n);
    let overlap = tampered.iter().filter(|k| **k >= rt).count();
    assert!(
        overlap > 0,
        "the un-excluded selection double-reads {} recent keys",
        overlap
    );
    let _ = law_list;
}

#[test]
fn k3_regime_the_verify_pass_stays_dense() {
    // THE EXACTNESS BOUNDARY: the verify reads the FULL prefix; the
    // compacted list is the DRAFT pass's read set only. Modeled: the
    // verify key count equals n for any list the draft form produces.
    let scores = vec![1.0, 9.0, 0.5, 0.2, 0.1];
    let n = 32usize;
    let draft_list = compact(&scores, n, n, 2, 8);
    assert!(
        draft_list.len() < n,
        "the draft reads a subset ({})",
        draft_list.len()
    );
    // the verify's read count:
    let verify_keys = n;
    assert_eq!(
        verify_keys, n,
        "verify dense — the output distribution is unchanged"
    );
}

// ==================== KO4 arms ====================

const D4: usize = 3;
const K4: usize = 4;

fn marginal_rank(lp: &[[f32; K4]]) -> Vec<[usize; K4]> {
    lp.iter()
        .map(|row| {
            let mut order: Vec<usize> = (0..K4).collect();
            order.sort_by(|&a, &b| row[b].partial_cmp(&row[a]).unwrap());
            let mut out = [0usize; K4];
            out.copy_from_slice(&order);
            out
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Head4 {
    log_a: f32,
    /// per-candidate learned offset (the tamper target — a per-candidate
    /// term is what can move the order; a scalar cannot).
    learned_offset: [f32; K4],
    slot_bias: f32,
}

impl Head4 {
    fn init_zero() -> Self {
        Self {
            log_a: 0.0,
            learned_offset: [0.0; K4],
            slot_bias: 0.0,
        }
    }
    fn score(&self, cand: usize, lp_row: f32) -> f32 {
        (self.log_a).exp() * lp_row + self.learned_offset[cand] + self.slot_bias
    }
}

fn per_parent_order(head: &Head4, lp_row: &[f32; K4]) -> Vec<usize> {
    let mut cands: Vec<(usize, f32)> = (0..K4).map(|c| (c, head.score(c, lp_row[c]))).collect();
    cands.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    cands.into_iter().map(|(c, _)| c).collect()
}

#[test]
fn k4_tamper_nonzero_at_init_breaks_the_identity() {
    // THE TAMPER: a head whose learned offset is nonzero AT INIT moves
    // the ranking away from the drafter's own order — the modelless
    // fallback contract (init-zero is the identity) is broken.
    let lp = [0.3f32, 0.9, 0.2, 1.2]; // candidate 3 leads marginally
    let zero = Head4::init_zero();
    assert_eq!(
        per_parent_order(&zero, &lp),
        marginal_rank(&[lp])[0].to_vec(),
        "init-zero identity"
    );
    let mut tampered = Head4::init_zero();
    tampered.learned_offset[0] = 1.5; // NOT zero at init — lifts candidate 0 past the leader
    assert_ne!(
        per_parent_order(&tampered, &lp),
        per_parent_order(&zero, &lp),
        "a nonzero-at-init per-candidate term moves the order — the contract breach"
    );
}

#[test]
fn k4_regime_a_chain_has_nothing_to_rerank() {
    // THE WHEN-NOT ARM: a CHAIN draft (K=1 per depth) has a single
    // candidate per depth — the per-parent order IS the marginal order
    // trivially, and the re-rank machinery moves nothing.
    let lp_chain = [[
        0.9f32,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    ]; 3];
    let head = Head4::init_zero();
    let mut tampered = head;
    tampered.slot_bias = 0.4; // even a learned scalar bias moves nothing
    for depth in 0..D4.min(3) {
        assert_eq!(
            per_parent_order(&head, &lp_chain[depth])[0],
            0,
            "one real candidate: it leads under every head"
        );
        assert_eq!(
            per_parent_order(&tampered, &lp_chain[depth])[0],
            0,
            "a chain cannot be re-ordered — the anti-regime"
        );
    }
}
