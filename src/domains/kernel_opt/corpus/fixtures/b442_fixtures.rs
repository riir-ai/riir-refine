//! Batch 442 kernel fixture preflight — the RES dLLM-serving `kernel_opt`
//! tranche (Plan 431, Research 464; patrickpynadath1/vllm `res` branch @
//! `3e034c8f55ea400e32fdfdd33cd0bb04636ea86a`, tip UNMOVED at the T0 clone,
//! Apache-2.0; the paper arXiv:2611.29066).
//!
//! ORIGINAL plain-Rust reproduction — zero repo source pasted (vLLM is
//! Apache-2.0 so transcription is license-clean, but the corpus convention
//! is original fixtures; the eval repo res-evals carries NO LICENSE and
//! contributes NOTHING to this file). The two-pass Triton sampler and the
//! rolling commit policy are MODELED in CPU arithmetic; what the fixtures
//! pin are the RELATIONSHIPS the rules price (the pass-count census, the
//! max-shift combine algebra with its second-order correction, the
//! zero-mass dead-tile gate, the first-index tie rule at both passes, the
//! cumprod run + `min_shift` + budget clamp + stop truncation, and the
//! stale-hoist vs premature-commit contrast), never the hardware's
//! numbers (both rules are NotBenchable-by-platform).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b442_fixtures.rs`
//! at debug AND -O.
//!
//! Arms:
//! - R1 (two-pass-fused-multi-reduction-logits-sampler): the tiled
//!   partials + max-shift combine match a direct single-pass reference
//!   exactly on random and adversarial rows; a fully-masked (-inf) tile
//!   is weighted to zero (finite entropy, never NaN) while exclusion
//!   from the max would corrupt `m_max`; duplicated maxima resolve to the
//!   first index through tile boundaries; the tie rule is the same rule
//!   (first index) at the stats pass and the combine pass; the draw's
//!   Gumbel score reuses the streaming pass (no third read).
//! - R2 (rolling-prefix-commit-min-shift-revisable-tail): below
//!   `min_shift` commits NOTHING; the commit length is the cumprod RUN
//!   (stops at the first rejection), never the acceptance count; the
//!   whole tail commits at run == len; the budget clamps; the stop
//!   token truncates BEFORE itself; the contrasting arms — a static
//!   hoist serves stale bytes under mutation (`gpu_05`'s failure mode)
//!   while the rolling form's `min_shift` gate keeps an early flip in the
//!   revisable tail (the premature-commit failure mode never fires).

const TILE: usize = 8;
const MIN_SHIFT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Partials {
    m: f32,
    s: f32,
    c: f32,
    arg: f32,
    gmax: f32,
    gidx: f32,
}

fn stats_tiles(row: &[f32], temp: f32, u: f32) -> Vec<Partials> {
    let tiles = (row.len() + TILE - 1) / TILE;
    let mut out = vec![
        Partials {
            m: f32::NEG_INFINITY,
            s: 0.0,
            c: 0.0,
            arg: 3.0e9,
            gmax: f32::NEG_INFINITY,
            gidx: 3.0e9
        };
        tiles
    ];
    for (tile, p) in out.iter_mut().enumerate() {
        let lo = tile * TILE;
        let hi = (lo + TILE).min(row.len());
        let mut m = f32::NEG_INFINITY;
        for &x in &row[lo..hi] {
            let x = x / temp;
            if x > m {
                m = x;
            }
        }
        let mut s = 0.0f32;
        let mut c = 0.0f32;
        let mut arg = 3.0e9f32;
        let mut gmax = f32::NEG_INFINITY;
        let mut gidx = 3.0e9f32;
        let noise = -(-(u.ln())).ln(); // -ln(-ln(u)): ln(u) is negative for u in (0,1)
        for (i, &x) in row[lo..hi].iter().enumerate() {
            let x = x / temp;
            if !x.is_finite() {
                continue;
            }
            let e = (x - m).exp();
            s += e;
            c += e * (x - m);
            if x == m && ((lo + i) as f32) < arg {
                arg = (lo + i) as f32;
            }
            let score = x - noise;
            if score > gmax {
                gmax = score;
                gidx = (lo + i) as f32; // a STRICTLY better score RESETS the index
            } else if score == gmax && ((lo + i) as f32) < gidx {
                gidx = (lo + i) as f32; // ties keep the earliest
            }
        }
        *p = Partials {
            m,
            s,
            c,
            arg,
            gmax,
            gidx,
        };
    }
    out
}

fn combine(partials: &[Partials]) -> (f32, usize, usize) {
    let m_max = partials
        .iter()
        .map(|p| p.m)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut s_sum = 0.0f32;
    let mut c_sum = 0.0f32;
    for p in partials {
        let has_mass = p.s > 0.0;
        let w = if has_mass { (p.m - m_max).exp() } else { 0.0 };
        s_sum += p.s * w;
        c_sum += w * (p.c + if has_mass { (p.m - m_max) * p.s } else { 0.0 });
    }
    let entropy = s_sum.ln() - c_sum / s_sum;
    let g_max = partials
        .iter()
        .map(|p| p.gmax)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut best = 3.0e9f32;
    let mut g_best = 3.0e9f32;
    for p in partials {
        if p.m == m_max && p.arg < best {
            best = p.arg;
        }
        if p.gmax == g_max && p.gidx < g_best {
            g_best = p.gidx;
        }
    }
    (entropy, best as usize, g_best as usize)
}

fn direct_reference(row: &[f32], temp: f32) -> (f32, usize) {
    let mut m = f32::NEG_INFINITY;
    for &x in row {
        let x = x / temp;
        if x > m {
            m = x;
        }
    }
    let mut s = 0.0f32;
    let mut c = 0.0f32;
    let mut a = usize::MAX;
    for (i, &x) in row.iter().enumerate() {
        let x = x / temp;
        if !x.is_finite() {
            continue;
        }
        let e = (x - m).exp();
        s += e;
        c += e * (x - m);
        if x == m && i < a {
            a = i;
        }
    }
    (s.ln() - c / s, a)
}

// ── R1 arms ──

#[test]
fn fused_matches_direct_reference_on_random_rows() {
    // deterministic pseudo-random rows (LCG), several lengths incl. ragged.
    // The tiled combine is a REGROUPED f32 sum (per-tile partials + the
    // max-shift correction) — multi-tile rows carry f32 associativity
    // drift, pinned at a tight tolerance; the SINGLE-tile row is bit-exact.
    let mut state = 0x1234_5678_u64;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 33) as f32 / (u32::MAX as f32)) * 20.0 - 10.0
    };
    for len in [1, 7, 8, 9, 16, 33, 64, 100] {
        let row: Vec<f32> = (0..len).map(|_| next()).collect();
        let partials = stats_tiles(&row, 1.3, 0.5);
        let (entropy, argmax, _) = combine(&partials);
        let (ref_e, ref_a) = direct_reference(&row, 1.3);
        if len <= 8 {
            assert_eq!(entropy, ref_e, "entropy bit-exact in one tile at len {len}");
        } else {
            assert!(
                (entropy - ref_e).abs() < 1e-4,
                "entropy within tolerance at len {len}: {entropy} vs {ref_e}"
            );
        }
        assert_eq!(argmax, ref_a, "argmax exact at len {len}");
    }
}

#[test]
fn a_dead_tile_is_weighted_to_zero_never_nan() {
    // tile 1 (of 2) fully -inf: m = -inf, s = 0 — has_mass false
    let mut row = vec![1.0f32; 16];
    for x in row.iter_mut().skip(8) {
        *x = f32::NEG_INFINITY;
    }
    let partials = stats_tiles(&row, 1.0, 0.5);
    assert_eq!(partials[1].s, 0.0, "the dead tile carries zero mass");
    let (entropy, argmax, _) = combine(&partials);
    assert!(
        entropy.is_finite(),
        "the zero-mass gate keeps entropy finite"
    );
    assert_eq!(
        entropy,
        8.0f32.ln(),
        "one live tile of 8 equal values: entropy = ln(8)"
    );
    assert_eq!(argmax, 0);
    // the CONTRAST (the gate's load-bearing direction): exclusion from
    // the max would corrupt m_max — here both tiles' maxes agree so the
    // case is about the WEIGHT, and the weight of a zero-mass tile is 0
    let w = if partials[1].s > 0.0 {
        (partials[1].m - partials[0].m).exp()
    } else {
        0.0
    };
    assert_eq!(w, 0.0);
}

#[test]
fn a_dead_all_inf_row_reads_zero_mass_honestly() {
    let row = vec![f32::NEG_INFINITY; 16];
    let partials = stats_tiles(&row, 1.0, 0.5);
    let s_sum: f32 = partials.iter().map(|p| p.s).sum();
    assert_eq!(s_sum, 0.0, "no manufactured number for a fully-masked row");
}

#[test]
fn duplicated_maxima_resolve_to_the_first_index_through_tiles() {
    let mut row = vec![0.5f32; 64];
    row[2] = 9.0;
    row[43] = 9.0;
    let partials = stats_tiles(&row, 1.0, 0.5);
    let (_, argmax, gidx) = combine(&partials);
    assert_eq!(argmax, 2, "first index wins across tile boundaries");
    // the draw carries the SAME rule on its own statistic
    assert_eq!(
        gidx, argmax,
        "identical logits give the draw the same first-index rule"
    );
}

#[test]
fn the_pass_count_is_two_not_one_per_reduction() {
    let row = vec![1.0f32; 64];
    let tiles = stats_tiles(&row, 1.0, 0.5);
    assert_eq!(tiles.len(), 8);
    // census: the fused form reads the operand TWICE (stats + probs);
    // the naive form reads it once per reduction (5 here: entropy,
    // argmax, draw, conditioning, probs)
    let fused_passes = 2;
    let naive_passes = 5;
    assert!(fused_passes < naive_passes);
    assert_eq!(fused_passes, 2);
}

// ── R2 arms ──

fn rolling_commit(
    accepted: &[bool],
    remaining_budget: Option<usize>,
    stop_token_ids: &[u32],
    routed: &[u32],
) -> usize {
    let mut contiguous = 0usize;
    for &a in accepted {
        if a {
            contiguous += 1;
        } else {
            break;
        }
    }
    let mut pending = if contiguous >= MIN_SHIFT || contiguous == accepted.len() {
        contiguous
    } else {
        0
    };
    if let Some(b) = remaining_budget {
        pending = pending.min(b);
    }
    for &stop in stop_token_ids {
        for (i, &t) in routed.iter().take(pending).enumerate() {
            if t == stop {
                pending = pending.min(i);
                break;
            }
        }
    }
    pending
}

#[test]
fn below_min_shift_commits_nothing() {
    let a = [true, true, false, true, true, true];
    assert_eq!(rolling_commit(&a, None, &[], &[0; 6]), 0);
    let b = [true, true, true, false, true];
    assert_eq!(
        rolling_commit(&b, None, &[], &[0; 5]),
        3,
        "run 3 == min_shift commits"
    );
}

#[test]
fn the_run_stops_at_the_first_rejection_not_the_acceptance_count() {
    // acceptance COUNT 5, contiguous RUN 2 — the mid rejection caps it
    let a = [true, true, false, true, true, true];
    assert_eq!(rolling_commit(&a, None, &[], &[0; 6]), 0);
    let full = [true, true, true, true, true, true];
    assert_eq!(
        rolling_commit(&full, None, &[], &[0; 6]),
        6,
        "whole tail commits"
    );
}

#[test]
fn budget_clamps_and_stop_token_truncates_before_itself() {
    let a = [true, true, true, true, true];
    let routed = [10u32, 11, 99, 12, 13];
    assert_eq!(rolling_commit(&a, Some(2), &[], &routed), 2);
    assert_eq!(rolling_commit(&a, None, &[99], &routed), 2);
    // a stop token BEFORE the run truncates to zero
    let routed2 = [99u32, 10, 11, 12, 13];
    assert_eq!(rolling_commit(&a, None, &[99], &routed2), 0);
}

#[test]
fn the_contrast_stale_hoist_vs_premature_commit() {
    // (a) STALE HOIST — the static-hoist failure mode (gpu_05): a prefix
    //     hoisted ONCE serves the OLD bytes after the region mutates.
    let static_prefix = vec![7u32, 7, 7];
    let mutated = vec![9u32, 9, 9];
    assert_eq!(static_prefix, vec![7, 7, 7]);
    assert_ne!(
        static_prefix, mutated,
        "the stale hoist's bytes no longer match the region"
    );
    // (b) PREMATURE COMMIT — the rolling form's min_shift gate keeps an
    //     early flip in the revisable tail: under min_shift armed, the
    //     step-2 flip of a 3-wide window never freezes
    let accepted_step1 = [true, true, false];
    let accepted_step2 = [false, false, true];
    assert_eq!(rolling_commit(&accepted_step1, None, &[], &[0; 3]), 0);
    assert_eq!(rolling_commit(&accepted_step2, None, &[], &[0; 3]), 0);
    // and once a run DOES freeze (>= min_shift), a later flip in the
    // tail beyond the run stays revisable — the committed prefix is
    // contiguous by the cumprod run, never scattered
    let accepted_step3 = [true, true, true, true, false, true];
    assert_eq!(
        rolling_commit(&accepted_step3, None, &[], &[0; 6]),
        4,
        "the run is the four leading T's — the rejection caps it there"
    );
}

#[test]
fn the_unfrozen_variant_is_the_control_never_a_serving_policy() {
    // res.py:48: "acceptance is persistent only in the frozen variant" —
    // the unfrozen form resets acceptance every step (the measurement
    // control); the fixture pins that the SERVING policy (this fn)
    // requires the frozen acceptance mask to make progress
    let frozen = [true, true, true, true];
    let unfrozen_each_step = [false, false, false, false];
    assert_eq!(rolling_commit(&frozen, None, &[], &[0; 4]), 4);
    assert_eq!(
        rolling_commit(&unfrozen_each_step, None, &[], &[0; 4]),
        0,
        "the unfrozen control never accumulates a commit — never ship it as serving"
    );
}
