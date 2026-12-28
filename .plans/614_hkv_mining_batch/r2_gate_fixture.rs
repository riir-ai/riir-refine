//! Plan 614 T1 — R2's gate fixture (proposal-012-class standalone reproduction).
//!
//! The law under test (riir-refine R2 `cross-tier-membership-cut-one-owner-per-position`,
//! transcribed from HKV engine.py:1229-1248 at pin 29b3046): when one logical
//! item can live in multiple cache tiers, EXACTLY ONE tier owns it keyed on
//! identity — a duplicated key changes the softmax.
//!
//! Failing-then-passing: the BUGGY arm (no membership cut) must show the
//! duplicated-key softmax change (output != single-owner ground truth); the
//! FIXED arm (the dedupe_cut spill filter: pos >= SINK && pos not in live_l2
//! && pos not in seen_sp — first-write-wins) must restore the ground truth.
//!
//! Standalone: `rustc --edition 2021 r2_dedupe_softmax_fixture.rs` then run
//! (debug AND -O). Exit 0 = the gate demonstrates both arms correctly.

const SINK: i64 = 2; // positions >= SINK are spill-eligible (the engine's cutoff)

// ── The model ──────────────────────────────────────────────────────────
// One attention head over a KV set: score_i = q . k_i, softmax(score),
// output = sum(p_i * v_i). Fixed 8-dim lanes, f32, sequential folds
// (the determinism law: pinned order, no platform-lane reduction).

#[derive(Clone, Copy, Debug)]
struct Item {
    pos: i64,
    key: [f32; 8],
    value: [f32; 8],
}

fn dot8(a: &[f32; 8], b: &[f32; 8]) -> f32 {
    let mut s = 0.0f32;
    for i in 0..8 {
        s += a[i] * b[i]; // sequential ascending fold — pinned
    }
    s
}

fn softmax_max(items: &[Item], q: &[f32; 8]) -> Vec<f32> {
    let mut scores: Vec<f32> = items.iter().map(|it| dot8(q, &it.key)).collect();
    let m = scores.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    for s in scores.iter_mut() {
        *s = (*s - m).exp();
        sum += *s;
    }
    for s in scores.iter_mut() {
        *s /= sum;
    }
    scores
}

fn attend(items: &[Item], q: &[f32; 8]) -> [f32; 8] {
    let p = softmax_max(items, q);
    let mut out = [0.0f32; 8];
    for (it, pi) in items.iter().zip(p.iter()) {
        for i in 0..8 {
            out[i] += pi * it.value[i]; // sequential ascending fold — pinned
        }
    }
    out
}

// ── The cut (R2's law) ────────────────────────────────────────────────
// The spill filter: keep an evicted position only if pos >= SINK and it is
// not live in L2 and it has not already been spilled (first-write-wins via
// the seen set — the engine's `not seen_sp.add(pos_v)` idiom).

fn dedupe_cut(live_l2: &[i64], evicted: &[Item]) -> Vec<Item> {
    let live: std::collections::HashSet<i64> = live_l2.iter().cloned().collect();
    let mut seen_sp: std::collections::HashSet<i64> = std::collections::HashSet::new();
    evicted
        .iter()
        .filter(|it| it.pos >= SINK && !live.contains(&it.pos) && seen_sp.insert(it.pos))
        .cloned()
        .collect()
}

fn max_abs_diff(a: &[f32; 8], b: &[f32; 8]) -> f32 {
    let mut m = 0.0f32;
    for i in 0..8 {
        m = m.max((a[i] - b[i]).abs());
    }
    m
}

fn main() {
    // The query and the single-owner ground-truth set: positions 0..=5,
    // each owned once (0..SINK = the sink tier, SINK.. = the live tier).
    let q: [f32; 8] = [
        0.5, -0.25, 0.125, 0.0625, -0.03125, 0.015625, 0.0078125, 0.00390625,
    ];
    let mk = |pos: i64| -> Item {
        let base = pos as f32;
        Item {
            pos,
            key: [
                base * 0.1,
                -base * 0.05,
                base * 0.025,
                0.5,
                -0.25,
                0.125,
                0.0625,
                0.03125,
            ],
            value: [
                0.2,
                base * 0.1,
                -base * 0.05,
                0.4,
                base * 0.02,
                0.1,
                -0.05,
                0.02,
            ],
        }
    };
    let truth_set: Vec<Item> = (0..=5).map(mk).collect();
    let truth = attend(&truth_set, &q);

    // The eviction scenario: position 4 is LIVE in L2 but ALSO appears in the
    // evicted batch (the duplicated key — the bug the cut must prevent), and
    // position 5 is a legitimate spill (evicted, not live). Position 1 is
    // below SINK (a sink-tier position, never spill-eligible) and appears in
    // the evicted batch too — the cut's pos >= SINK arm must drop it.
    let evicted_batch: Vec<Item> = vec![mk(1), mk(4), mk(5), mk(4)];
    // ^ pos 1 (below SINK — cut by the >= SINK arm), pos 4 (live in L2 — cut
    //   by the live_l2 arm), pos 5 (legitimate spill — KEPT), pos 4 AGAIN
    //   (within-batch duplicate — cut by the seen_sp arm).

    let live_l2: Vec<i64> = vec![4]; // pos 4 is live in L2

    // ── The buggy arm: no membership cut — the evicted batch joins the set raw.
    // The attention set gains pos 3, pos 4 (x2) and pos 5 as EXTRA rows next to
    // the ground-truth rows: duplicated keys change the softmax.
    let mut buggy_set = truth_set.clone();
    buggy_set.extend(evicted_batch.iter().cloned());
    let buggy = attend(&buggy_set, &q);

    // ── The fixed arm: the cut runs before the spilled rows join.
    let spilled = dedupe_cut(&live_l2, &evicted_batch);
    assert_eq!(
        spilled.len(),
        1,
        "the cut keeps exactly the legitimate spill (pos 5); got {spilled:?}"
    );
    assert_eq!(spilled[0].pos, 5, "the kept spill is pos 5");
    // The eviction moved ONLY the kept spills (pos 5) out of the live tier
    // INTO the spill tier — the cut's refusals mean those positions were
    // never evicted at all (pos 4 is live in L2; pos 1 is a below-SINK
    // sink-tier position), so their live rows stay. The post-eviction live
    // set drops the live-truth row of each KEPT spill; membership is
    // invariant overall: every position attended exactly once, ownership
    // reorganized.
    let spilled_positions: std::collections::HashSet<i64> =
        spilled.iter().map(|it| it.pos).collect();
    let mut fixed_set: Vec<Item> = truth_set
        .iter()
        .filter(|it| !spilled_positions.contains(&it.pos))
        .cloned()
        .collect();
    fixed_set.extend(spilled);
    let fixed = attend(&fixed_set, &q);
    let buggy_div = max_abs_diff(&buggy, &truth);
    let fixed_div = max_abs_diff(&fixed, &truth);

    // ── The gate ──────────────────────────────────────────────────────────
    // (a) FAILING: the duplicated-key set changes the softmax — measurable.
    assert!(
        buggy_div > 1e-4,
        "the buggy arm failed to demonstrate the duplicated-key softmax change (divergence {buggy_div})"
    );
    // (b) PASSING: the cut restores one-owner-per-position exactly.
    assert!(
        fixed_div <= 1e-6,
        "the fixed arm diverges from the single-owner ground truth ({fixed_div})"
    );
    // (c) the fixed arm IS the single-owner ground truth (bit-exact — the
    // cut restores the exact membership, order preserved).
    assert_eq!(fixed, truth, "the fixed arm IS the ground truth");

    println!("buggy divergence (duplicated keys change the softmax): {buggy_div:.6}");
    println!("fixed divergence after the dedupe_cut membership cut:      {fixed_div:.6}");
    println!("kept spill: pos 5 only; both gates green — failing-then-passing demonstrated");
}
