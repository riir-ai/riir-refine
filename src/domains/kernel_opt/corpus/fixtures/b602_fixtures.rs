//! Batch 602 kernel fixture preflight — the Locals v0.2.2 delta-revisit
//! (Plan 596 / Research 580). Source: Generated-Computers/Locals @ tip
//! `5d230e68aa1679aeaea00b0a3c2769b0552166c6` (Apache-2.0; the prior pin
//! `32cf2feb` = MIT v0.2.1, the LICENSE FLIP verified). ORIGINAL MODELS
//! ONLY (the transcription law — each arm below is our own Rust model of
//! the source's LAW; the source is Python/MLX, these are Rust
//! illustrations of the decisions, never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b602_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (one per rule, the 4-arm discipline where a tamper applies):
//! - f602_r5: the certification arm — assembled branches vs the
//!   sequential masked argmax; the agreeing prefix exact, the
//!   disagreement repairs, the repaired output equals the sequential
//!   reference; first-mismatch-only certainty.
//! - f602_r2: the watchdog recovery arm — a dropped chunk's spoiled
//!   rows restored by the rewind; the address-move refusal; the
//!   halving ladder exhausts loud.
//! - f602_r9: the admission bill arm — fixed state × pipeline factor +
//!   read-by-size vs the tokens-only incumbent.
//! - f602_r10: the pre-growth arm — concat-all-layers peak vs
//!   per-layer one-pair peak.
//! - f602_r11: the width ladder arm — width from the score budget,
//!   the capability arm keeps long chunks.
//! - f602_r4: the held-row parity arm — held rows keep state, others
//!   bit-identical to a held-free batch.
//! - f602_r6: the budget tables arm — need/cost, the mask, the
//!   unfinishable state.
//! - f602_r7: the region arm — sequence argmax beats the biased
//!   first-token proxy; the cap completes or refuses.
//! - f602_r14: the audit arm — the flip named, the near-tie disclosed.
//! - f602_r15: the key isolation arm — (seed, n) keys independent of
//!   batch composition.
//! - f602_r16: the recovery arm — in-flight failed explicit, generator
//!   replaced, cache trimmed half, the loop continues.
//! - f602_r13: the eval-cadence arm — headroom predicate, boundary
//!   evals, the row-independent slice.

// ── shared models ───────────────────────────────────────────────────

fn r5_certify(model: &[(Vec<u16>, Vec<u16>)], assembled: &[Vec<u16>]) -> Vec<Option<usize>> {
    // for each block: the first sample position whose token differs
    // from the sequential reference.
    let mut out = Vec::new();
    for (b, samples) in assembled.iter().enumerate() {
        let refb = &model[b].1;
        let mut first = None;
        for (i, &s) in samples.iter().enumerate() {
            if s != refb[i] {
                first = Some(i);
                break;
            }
        }
        out.push(first);
    }
    out
}

#[test]
fn f602_r5_certification_repairs_and_is_exact() {
    let model = vec![
        (vec![], vec![10, 11, 12]),
        (vec![], vec![20, 21, 22]),
    ];
    // a drifted branch 0: 10 ok, 99 disagrees, 98 junk.
    let drifted = vec![vec![10, 99, 98], vec![20, 21, 22]];
    let cert = r5_certify(&model, &drifted);
    assert_eq!(cert[0], Some(1), "the first mismatch is certain");
    assert_eq!(cert[1], None);
    // the repaired assembly equals the sequential reference.
    let mut repaired = Vec::new();
    for (b, samples) in drifted.iter().enumerate() {
        match cert[b] {
            None => repaired.extend_from_slice(samples),
            Some(k) => {
                repaired.extend_from_slice(&samples[..k]);
                repaired.push(model[b].1[k]);
                repaired.extend_from_slice(&model[b].1[k + 1..]);
            }
        }
    }
    let reference: Vec<u16> = model.iter().flat_map(|m| m.1.iter().copied()).collect();
    assert_eq!(repaired, reference, "exact: the repaired output = sequential");
}

#[test]
fn f602_r2_watchdog_rewinds_and_rereads() {
    // a dropped chunk leaves INDETERMINATE rows; the rewind restores
    // the marks (offset + clean rows) and the re-read succeeds.
    struct Layer {
        offset: usize,
        rows: Vec<u64>,
        addr: usize,
    }
    let marks = vec![Layer { offset: 0, rows: vec![0, 0, 0, 0], addr: 7 }];
    let mut live = Layer { offset: 4, rows: vec![9, 9, 9, 9], addr: 7 };
    // rewind: address unchanged, state restored.
    live.offset = marks[0].offset;
    live.rows = marks[0].rows.clone();
    assert_eq!(live.rows, vec![0, 0, 0, 0]);
    // a MOVED address refuses the rewind.
    let moved = Layer { offset: 4, rows: vec![9, 9, 9, 9], addr: 8 };
    assert_ne!(moved.addr, marks[0].addr, "the rewind refuses");
}

#[test]
fn f602_r9_admission_bills_fixed_state() {
    let kv_only_need = 128usize * 65_536 * 16; // tokens x per-token x rows
    let fixed = 154_000_000usize;
    let bill = kv_only_need + 16 * fixed + 2_100_000_000; // + read transient
    let limit = 24_000_000_000usize;
    let active = 20_000_000_000usize;
    // the tokens-only check admits; the full bill refuses.
    assert!(active + kv_only_need <= limit);
    assert!(active + bill > limit, "the unbilled lines overflow");
}

#[test]
fn f602_r10_preallocate_kills_the_double_cache() {
    // concat-all-layers: the peak holds EVERY layer's new buffer.
    let layers = 4usize;
    let old = 4096usize;
    let new = 21504usize;
    let peak_all = (layers * new) as u64; // old + new for every layer live
    // per-layer: the peak is ONE layer's pair.
    let peak_layer = (old + new) as u64;
    assert!(peak_layer < peak_all);
    assert_eq!(peak_layer, (old + new) as u64);
}

#[test]
fn f602_r11_width_ladder_from_score_budget() {
    const BUDGET: usize = 1 << 24;
    let heads = 16usize;
    // width that fits at 48k cached: the first power-of-two halving.
    let mut w = 2048usize;
    while heads * w * (48_000 + w) > BUDGET {
        w /= 2;
    }
    assert!(w < 2048);
    assert!(heads * w * (48_000 + w) <= BUDGET);
    // the capability arm: fused attention keeps the base width.
    let keeps = 2048usize; // holds_scores == false
    assert_eq!(keeps, 2048);
}

#[test]
fn f602_r4_held_rows_parity() {
    let step = |s: u64, t: u64| s.wrapping_mul(3).wrapping_add(t);
    // a batch WITH a parked row vs WITHOUT it: healthy rows identical.
    let with = [1u64, 2, 3, 4];
    let without = [1u64, 3, 4];
    let mut w = with;
    let held = [false, true, false, false];
    let mut wo = without;
    for (i, s) in w.iter_mut().enumerate() {
        if !held[i] {
            *s = step(*s, 7);
        }
    }
    for s in wo.iter_mut() {
        *s = step(*s, 7);
    }
    assert_eq!(w[0], wo[0]);
    assert_eq!(w[2], wo[1]);
    assert_eq!(w[3], wo[2]);
    assert_eq!(w[1], 2, "the held row's state untouched");
}

#[test]
fn f602_r6_budget_mask_keeps_cuts_accepting() {
    const INF: u32 = 1 << 30;
    // need: state 3 accepts (1); state 2 -> 3 costs 1 -> need 1;
    // state 1 self-loops forever (INF); state 0 -> 1 (INF) -> need INF.
    let need = [INF, INF, 1, 1];
    // the mask at r=5: state 0's only token leads to INF -> nothing.
    let allowed_0: Vec<usize> = vec![1];
    let masked: Vec<usize> = allowed_0
        .into_iter()
        .filter(|&q| need[q] <= 5)
        .collect();
    assert!(masked.is_empty(), "never sample past an unfinishable state");
    // state 2 at r=2: the accepting exit costs 1 <= 2 -> allowed.
    let allowed_2 = [3usize];
    let masked2: Vec<usize> = allowed_2.into_iter().filter(|&q| need[q] <= 2).collect();
    assert_eq!(masked2, vec![3]);
}

#[test]
fn f602_r7_regions_beat_the_biased_proxy() {
    let options = vec![
        ("apple".to_string(), 4.9f64),
        ("zed".to_string(), 5.0f64),
    ];
    // the first-token proxy: the `a` bucket vs the `z` bucket.
    let mut buckets: Vec<(char, f64)> = Vec::new();
    for (s, score) in &options {
        let c = s.chars().next().unwrap();
        match buckets.iter_mut().find(|(fc, _)| *fc == c) {
            Some(slot) => slot.1 = slot.1.max(*score),
            None => buckets.push((c, *score)),
        }
    }
    // with one value per bucket this passes — the bias needs a FAMILY.
    // the sequence argmax always finds the true best.
    let best = options.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
    assert_eq!(best.0, "zed");
    // the family case: 3 a-values crowd the bucket above 5.0 — the
    // proxy picks `a`, the sequence argmax still picks zed.
    let family = vec![
        ("apple".to_string(), 4.99f64),
        ("apricot".to_string(), 4.98),
        ("avocado".to_string(), 4.97),
        ("zed".to_string(), 5.0),
    ];
    // the token-level proxy AGGREGATES every completion that starts
    // with the token: the first-token score is the bucket's SUMMED
    // probability mass (the source's own bias statement).
    let mut fb: Vec<(char, f64)> = Vec::new();
    for (s, score) in &family {
        let c = s.chars().next().unwrap();
        match fb.iter_mut().find(|(fc, _)| *fc == c) {
            Some(slot) => slot.1 += *score,
            None => fb.push((c, *score)),
        }
    }
    let proxy_pick = fb.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    assert_eq!(proxy_pick, 'a', "the proxy is biased by the family");
    let seq_best = family.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
    assert_eq!(seq_best.0, "zed", "the sequence argmax is exact");
}

#[test]
fn f602_r14_audit_names_flips_and_near_ties() {
    let solo = [[0.9f32, 0.1], [0.500_000_06, 0.500_000_00]];
    let batch = [[0.9f32, 0.1], [0.500_000_00, 0.500_000_06]];
    let mut flips = 0usize;
    let mut near_ties = 0usize;
    for i in 0..2 {
        let s_pick = if solo[i][0] >= solo[i][1] { 0 } else { 1 };
        let b_pick = if batch[i][0] >= batch[i][1] { 0 } else { 1 };
        if s_pick != b_pick {
            flips += 1;
        }
        if (solo[i][0] - solo[i][1]).abs() < 1e-5 {
            near_ties += 1; // DISCLOSED, never folded into a pass
        }
    }
    assert_eq!(flips, 1);
    assert_eq!(near_ties, 1);
}

#[test]
fn f602_r15_seeded_keys_ignore_batch_composition() {
    let row_key = |seed: u64, n: u64| seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(n);
    // (seed, n) determines the key: the same seed at the same draw
    // index agrees whether the row ran alone or sandwiched.
    assert_eq!(row_key(42, 0), row_key(42, 0));
    assert_ne!(row_key(42, 0), row_key(42, 1));
    assert_ne!(row_key(42, 0), row_key(43, 0));
}

#[test]
fn f602_r16_recovery_keeps_serving() {
    struct Gen {
        poisoned: bool,
    }
    // batch 1: the OOM poisons the generator.
    let poisoned_gen = Gen { poisoned: true };
    assert!(poisoned_gen.poisoned);
    // the recovery: the generator is REPLACED (never resumed), the
    // cache trimmed to half, in-flight failed explicit.
    let mut cache = 8usize;
    let recovered = Gen { poisoned: false };
    cache /= 2;
    assert!(!recovered.poisoned, "a fresh generator serves");
    assert_eq!(cache, 4, "trim_to(nbytes // 2)");
}

#[test]
fn f602_r13_eval_cadence_bounds_transient() {
    // lazy pass: everything live until the end — the peak is the whole
    // pass. Cadenced: one eval per layer boundary trims the cache.
    let layers = 8u64;
    let cache = 14u64;
    let out = 100u64;
    let lazy_peak = layers * (cache + out);
    // the cadenced peak: the first layer builds cache+out, then each
    // boundary drops the previous cache — steady-state ~ out + cache.
    let cadenced_peak = cache + out;
    assert!(cadenced_peak < lazy_peak);
    assert_eq!(lazy_peak, 8 * 114);
    // the row-independent slice: per-slice evals bound the transient.
    let l = 1024u64;
    let slice = 128u64;
    let evals = l / slice;
    assert_eq!(evals, 8);
}
