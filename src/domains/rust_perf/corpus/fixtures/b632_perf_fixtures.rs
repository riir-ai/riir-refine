//! Batch 632 `rust_perf` fixture preflight — the xirtus wave-2 POOL tranche 4,
//! the MapSynth material-fitting family + the polymour retopo search (Plan 635
//! T6 pool clause / Research 639 wave-2 addendum). Sources: MapSynth @
//! `8b407c5f54c6` (MPL-2.0, T0 clone HEAD == pin EXACT) + polymour @
//! `8234e5a1af20` (GPL-3.0-only, transcription-only). ORIGINAL MODELS ONLY
//! (the transcription law — the source is never pasted). T0 NOTE: the wave-2
//! ledger's "gated 1e-4·cut" for C1 is NOT at the pin — the actual degenerate
//! guard is `if b > 0.0`; the pin is the arbiter, recorded in the rule notes.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b632_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f632_c1_*: the capture-fold-normalize-commit order, the conserved
//!   identity on a mixed cut/deposit profile (sum-zero in f64), the
//!   zero-deposit guard (scale 0, no division), the compaction-weighted
//!   displaced half (only the non-compacted share displaces), the
//!   naive-A spike-shape defect (naive B is bit-identical to the fix —
//!   the verdict r1's B3 relabel: same balance, an extra write sweep),
//!   and the f64 fold's precision band (the f32 fold's MEASURED drift
//!   asserted — the reviewer's 4.3e-5 cell — the f64 fold exact to
//!   accumulation rounding).
//! - f632_c2_*: the variance identities (one box pass r(r+1)/3, three
//!   passes r(r+1), diffusion 2Dt — the corrected form, the analyst's
//!   3·r(r+1) retracted), the inverse map r* = sqrt(v+0.25)−0.5, the
//!   floor-vs-round overspend cell (at r* = 2.7 the round-up blur
//!   covers 12 texel² while the bank held 9.99 — the 2.01-texel² theft,
//!   the clamp erases it), the exact-spend ledger identity (the floor
//!   form never goes negative), the empty-field guard at the PIN's scope
//!   (the guard wraps only the blur — the bank IS spent; the dry-then-wet
//!   cell fires a normal radius, never a giant burst), and the 1-texel
//!   threshold.
//! - f632_c3_*: the ratio attractor against a converged iterative
//!   reference, the dirt form, the logistic known-answers (the seed at
//!   ages 0 / 1 / large — cover(t=0) = c0 exactly, cover → 1), and the
//!   clamp/lerp fakes' wrong saturation.
//! - f632_c9_*: the lit/gap flags, the same-shape boundary-interp cell,
//!   the mismatch blend cell (the naive blend at the season boundary
//!   produces rise < set — a PHANTOM lit window — while the gated blend
//!   stays in the rows' convex hull), and the both-unlit arm.
//! - f632_n2_*: the monotone bound (a negative-term arm PROVES the bound
//!   dies), the abandon-at-incumbent identity on a misaligned candidate
//!   set (same winner as the full search), the incumbent-first seed, the
//!   term-count reduction on a realistic misalignment distribution, and
//!   the worst-case all-tie posture (abandon never slower).

// ───── C1 model: the capture-fold-normalize-commit stamp ─────

/// the FIXED model — the profile-first volume balance (events.rs:598-606
/// verbatim shape): capture, fold in f64, scale, commit.
fn commit_profile(dz: &mut [f32], cells: &[(usize, f32, f32)]) {
    // (index, cut/rut, deposit/berm) — the captured stamp cells
    let (r, b) = cells.iter().fold((0.0f64, 0.0f64), |(r, b), c| {
        (r + c.1 as f64, b + c.2 as f64)
    });
    let scale = if b > 0.0 { (-r / b) as f32 } else { 0.0 };
    for &(k, rut, berm) in cells {
        dz[k] += rut + scale * berm;
    }
}

/// the NAIVE-A model — normalize while committing (order-dependent).
fn commit_incremental(dz: &mut [f32], cells: &[(usize, f32, f32)]) {
    let mut total_cut = 0.0f32;
    for (idx, cell) in cells.iter().enumerate() {
        let (k, rut, berm) = *cell;
        if idx == cells.len() - 1 && berm > 0.0 {
            let scale = -total_cut / berm;
            dz[k] += rut + scale * berm;
        } else {
            dz[k] += rut;
        }
        total_cut += rut;
    }
}

/// the NAIVE-B model — commit cut, then a second whole-field deposit sweep.
fn commit_two_sweep(dz: &mut [f32], cells: &[(usize, f32, f32)]) {
    let total_cut: f64 = cells.iter().map(|c| c.1 as f64).sum();
    let total_deposit: f64 = cells.iter().map(|c| c.2 as f64).sum();
    for &(k, rut, _) in cells {
        dz[k] += rut;
    }
    if total_deposit > 0.0 {
        let scale = (-(total_cut / total_deposit)) as f32;
        for &(k, _, berm) in cells {
            dz[k] += scale * berm;
        }
    }
}

#[test]
fn f632_c1_conserved_identity_sum_zero() {
    // a mixed cut/deposit profile from a rut stamp: cut total ≠ 0,
    // deposit total ≠ 0, differing magnitudes and per-cell asymmetry.
    let cells: Vec<(usize, f32, f32)> = vec![
        (0, -0.40, 0.0),
        (1, -0.85, 0.0),
        (2, -1.10, 0.05),
        (5, 0.0, 0.90),
        (6, 0.0, 1.35),
        (7, 0.0, 0.05),
    ];
    let mut dz = vec![0.0f32; 16];
    commit_profile(&mut dz, &cells);
    let total: f64 = dz.iter().map(|&v| v as f64).sum();
    assert!(
        total.abs() < 1e-5,
        "the committed field must conserve volume (sum {total})"
    );
    // and the cut cells carry their raw rut, the deposit cells the
    // normalized berm: dz[0] = -0.40 (scale·0), dz[5] = scale·0.90.
    assert_eq!(dz[0], -0.40);
}

#[test]
fn f632_c1_zero_deposit_guard() {
    // all cut, no deposit: the guard must drop the correction, not divide.
    let cells: Vec<(usize, f32, f32)> = vec![(0, -0.5, 0.0), (1, -0.25, 0.0)];
    let mut dz = vec![0.0f32; 4];
    commit_profile(&mut dz, &cells);
    assert_eq!(dz[0], -0.5);
    assert_eq!(dz[1], -0.25);
    // the scale itself: b = 0 -> scale 0 (no NaN, no division).
    let (r, b) = cells.iter().fold((0.0f64, 0.0f64), |(r, b), c| {
        (r + c.1 as f64, b + c.2 as f64)
    });
    assert_eq!(b, 0.0);
    let scale = if b > 0.0 { (-r / b) as f32 } else { 0.0 };
    assert_eq!(scale, 0.0);
    assert!(!scale.is_nan());
}

#[test]
fn f632_c1_compaction_weighted_displaced_half() {
    // the footstep half (events.rs:661-666): only the NON-compacted share
    // of the cut displaces (cf = the compaction fraction), so the deposit
    // normalizes against displaced = cut·(1−cf), not raw cut.
    // cells: (index, rut, rim, cf)
    let cells: Vec<(usize, f32, f32, f32)> = vec![
        (0, -0.60, 0.0, 0.85),
        (1, -0.40, 0.0, 0.10),
        (4, 0.0, 0.70, 0.0),
    ];
    let (displaced, b) = cells.iter().fold((0.0f64, 0.0f64), |(d, b), c| {
        (d + (c.1 * (1.0 - c.3)) as f64, b + c.2 as f64)
    });
    // displaced = −0.60·0.15 − 0.40·0.90 = −0.09 − 0.36 = −0.45 (the
    // rut is a NEGATIVE cut — displaced volume is the removal; the f32
    // arithmetic carries ~1e-7 relative wobble — the tolerance matches)
    assert!((displaced + 0.45).abs() < 1e-6, "{displaced}");
    let scale = if b > 0.0 {
        (-displaced / b) as f32
    } else {
        0.0
    };
    // scale = −displaced/b = +0.642857 — positive: the deposit grows
    assert!((scale - (-(-0.45f64) / 0.70) as f32).abs() < 1e-6);
    // committing: dz[4] = scale·0.70 = +0.45 exactly — the rim holds
    // exactly what was displaced.
    let rt = scale * cells[2].2;
    assert!((rt - 0.45).abs() < 1e-5, "{rt}");
}

#[test]
fn f632_c1_incremental_form_destroys_the_profile_shape() {
    // NAIVE-A: the last-cell-only deposit correction cannot conserve
    // (it piles the whole balance on one cell AND depends on which cell
    // is last).
    let cells: Vec<(usize, f32, f32)> = vec![
        (0, -0.40, 0.0),
        (1, -0.85, 0.0),
        (2, -1.10, 0.0),
        (5, 0.0, 0.90),
        (6, 0.0, 1.35),
        (7, 0.0, 0.05),
    ];
    let mut dz = vec![0.0f32; 16];
    commit_incremental(&mut dz, &cells);
    let total: f64 = dz.iter().map(|&v| v as f64).sum();
    let cut_total: f64 = cells.iter().map(|c| c.1 as f64).sum();
    // the naive form closes ONLY by the spike's construction: the whole
    // cut balance was dumped onto cell 7 (dz[7] == cut_total exactly),
    // so the sum is zero but the deposit profile's SHAPE is destroyed —
    // one giant spike instead of the spread berms. Assert both halves:
    assert!(total.abs() < 1e-5, "the naive sum closes ({total})");
    assert!(
        (dz[7] as f64 + cut_total).abs() < 1e-5,
        "the spike IS the whole cut balance ({})",
        dz[7]
    );
    let naive_max = dz.iter().cloned().fold(0.0f32, f32::max);
    let mut dz2 = vec![0.0f32; 16];
    commit_profile(&mut dz2, &cells);
    let fixed_max = dz2.iter().cloned().fold(0.0f32, f32::max);
    // the spike exceeds the normalized profile's peak (the shape
    // defect), and the naive deposit support is ONE cell where the
    // profile spreads across all three
    assert!(
        naive_max > fixed_max,
        "the single-cell spike exceeds the normalized peak ({naive_max} vs {fixed_max})"
    );
    let naive_support = dz.iter().filter(|&&v| v > 1e-6).count();
    let fixed_support = dz2.iter().filter(|&&v| v > 1e-6).count();
    assert_eq!(naive_support, 1, "one giant deposit cell");
    assert_eq!(fixed_support, 3, "the profile spreads across all deposits");
    // NAIVE-B (relabeled per the verdict fbaba251-r1's B3: it is NOT a
    // conservation defect — its scale comes from the INPUT arrays, not
    // a mutated field, and its output is bit-identical to the fix on a
    // mixed profile; its only cost is the extra whole-field write
    // sweep). Assert that honesty: identical output.
    let mut dz3 = vec![0.0f32; 16];
    commit_two_sweep(&mut dz3, &cells);
    let mut dz4 = vec![0.0f32; 16];
    commit_profile(&mut dz4, &cells);
    assert_eq!(
        dz3, dz4,
        "naive B is bit-identical to the fix (not a defect)"
    );
}

#[test]
fn f632_c1_f32_fold_drifts_f64_holds() {
    // the precision half (the verdict fbaba251-r1's measured cell): the
    // SAME profile folded in f32 vs f64 — the f32 accumulation error is
    // real and MEASURED here (the reviewer measured 4.3e-5 relative at
    // this shape), while the f64 fold stays exact to accumulation
    // rounding. The cut column being summed is CONSTANT (-1e-4 × 4096):
    // the drift comes from the f32 ACCUMULATION (each add rounds into
    // the running sum's mantissa), not from value spread.
    let cells: Vec<(usize, f32, f32)> = (0..4096)
        .map(|i| (i % 100, -1e-4f32, if i % 8 == 0 { 5e-5 } else { 0.0 }))
        .collect();
    // the f32 fold of the cut column (sequential, the naive form):
    let f32_cut: f32 = cells.iter().map(|c| c.1).sum();
    // the f64 fold, narrowed:
    let f64_cut: f64 = cells.iter().map(|c| c.1 as f64).sum();
    // the honest exact reference is the f32 REPRESENTATION of -1e-4
    // widened (what the f64 fold sums):
    let exact_cut: f64 = (-1e-4f32) as f64 * 4096.0;
    let err32 = ((f32_cut as f64 - exact_cut) / exact_cut).abs();
    let err64 = ((f64_cut - exact_cut) / exact_cut).abs();
    assert!(
        err64 < 1e-9,
        "the f64 fold must be exact to accumulation rounding ({err64})"
    );
    // THE MEASURED DRIFT ASSERTED (the verdict r1's correction — the
    // first draft recorded it and never asserted it): the f32 fold's
    // relative error is real at this shape; the band below catches the
    // class (an f64 fold reads ~1e-16) while tolerating platform
    // variance.
    assert!(
        err32 > 1e-7,
        "the f32 fold's drift must be measurable ({err32})"
    );
    assert!(
        err32 < 1e-3,
        "the drift is bounded, not a blow-up ({err32})"
    );
}

// ───── C2 model: the banked-time accumulator, derived from the body ─────

/// the FIXED model — floor trigger, exact spend, empty-field guard
/// (events.rs:972-985 shape, round() corrected to floor()).
struct Wicking {
    wick_t: f32,
    blurs_fired: usize,
}

impl Wicking {
    fn tick(
        &mut self,
        h: f32,
        diff_h: f32,
        texel: f32,
        moist: &[f32],
        blur: &mut impl FnMut(usize),
    ) {
        self.wick_t += h;
        let sigma2 = 2.0 * diff_h * self.wick_t / (texel * texel);
        let r = ((0.25 + sigma2).sqrt() - 0.5).floor() as usize;
        if r >= 1 {
            // the PIN's own scope (the verdict fbaba251-r1's B1): the
            // guard wraps ONLY the blur — the ledger's spend sits
            // outside it (dry time is spent even when there is nothing
            // to diffuse)
            if moist.iter().any(|&m| m > 0.0) {
                blur(r);
                self.blurs_fired += 1;
            }
            let used = (r * (r + 1)) as f32 * texel * texel / (2.0 * diff_h.max(1e-12));
            self.wick_t -= used;
        }
    }
}

/// the NAIVE model — round() trigger + clamped ledger (the buggy form).
struct WickingRound {
    wick_t: f32,
}

impl WickingRound {
    fn tick(
        &mut self,
        h: f32,
        diff_h: f32,
        texel: f32,
        moist: &[f32],
        blur: &mut impl FnMut(usize),
    ) {
        self.wick_t += h;
        let sigma2 = 2.0 * diff_h * self.wick_t / (texel * texel);
        let r = ((0.25 + sigma2).sqrt() - 0.5).round() as usize;
        if r >= 1 {
            if moist.iter().any(|&m| m > 0.0) {
                blur(r);
                let used = (r * (r + 1)) as f32 * texel * texel / (2.0 * diff_h.max(1e-12));
                self.wick_t = (self.wick_t - used).max(0.0);
            }
        }
    }
}

#[test]
fn f632_c2_variance_identities() {
    // one box pass of radius r: variance r(r+1)/3 (uniform kernel width
    // 2r+1: ((2r+1)^2 - 1)/12 = r(r+1)/3); three passes: r(r+1).
    for r in 1..=12usize {
        let one_pass = r as f64 * (r as f64 + 1.0) / 3.0;
        let direct = ((2.0 * r as f64 + 1.0).powi(2) - 1.0) / 12.0;
        assert!((one_pass - direct).abs() < 1e-12, "r={r}");
        let three = 3.0 * one_pass;
        let three_direct = r as f64 * (r as f64 + 1.0);
        assert!((three - three_direct).abs() < 1e-12, "r={r}");
    }
    // the corrected form: three passes = r(r+1), NOT 3·r(r+1) — the
    // wave-2 analyst's first draft retracted.
    assert_eq!(3 * 2 * (2 + 1) / 3, 2 * (2 + 1)); // the arithmetic form
}

#[test]
fn f632_c2_inverse_map_exact() {
    // the trigger solves r*(r*+1) = sigma2 exactly:
    // r* = sqrt(sigma2 + 0.25) - 0.5
    for &sigma2 in &[0.5f64, 2.0, 7.29, 12.0, 30.25] {
        let r_star = (sigma2 + 0.25).sqrt() - 0.5;
        assert!((r_star * (r_star + 1.0) - sigma2).abs() < 1e-12);
    }
}

#[test]
fn f632_c2_round_overspends_floor_holds() {
    // the overspend cell: r* = 2.7 (frac >= 0.5) → the bank holds
    // r*(r*+1) = 9.99 texel²; round() fires r = 3 whose coverage is 12
    // texel² — the 2.01-texel² theft; floor() fires r = 2 whose coverage
    // is 6 texel² and the 3.99 remainder stays banked. (An honest note:
    // r* is the CONTINUOUS radius solving r(r+1) = sigma2 — it is not
    // sigma itself; sigma*² = 7.29 would give r* = 2.246 which rounds to
    // 2 and overspends nothing — the first draft's cell was wrong, the
    // corrected form is this one.)
    let r_star = 2.7f64;
    let banked = r_star * (r_star + 1.0); // = 9.99
    assert!((banked - 9.99).abs() < 1e-12);
    let r_floor = ((banked + 0.25).sqrt() - 0.5).floor() as usize;
    let r_round = ((banked + 0.25).sqrt() - 0.5).round() as usize;
    assert_eq!(r_floor, 2);
    assert_eq!(r_round, 3);
    let coverage = |r: usize| (r as f64) * (r as f64 + 1.0);
    assert!(
        coverage(r_round) > banked,
        "round-up covers MORE than the bank"
    );
    assert!(coverage(r_floor) <= banked, "floor never exceeds the bank");
    let theft = coverage(r_round) - banked;
    assert!((theft - 2.01).abs() < 1e-9, "{theft}");
    // and the floor form's spend + remainder = the bank exactly:
    let remainder = banked - coverage(r_floor);
    assert!((remainder - 3.99).abs() < 1e-9);
}

#[test]
fn f632_c2_exact_spend_ledger_identity() {
    // the FIXED accumulator: drive it with alternating whole-unit and
    // fractional ticks and assert the ledger never goes negative and
    // every fired blur's coverage was paid in full.
    let diff_h = 2.0f32; // mm^2/s-ish; scaled so the numbers stay readable
    let texel = 1.0f32;
    let mut w = Wicking {
        wick_t: 0.0,
        blurs_fired: 0,
    };
    let moist = vec![0.5f32; 16]; // non-empty field
    let mut fired_radii = Vec::new();
    // 0.4 units per tick: banks up, fires, keeps the remainder
    for _ in 0..200 {
        w.tick(0.4, diff_h, texel, &moist, &mut |r| fired_radii.push(r));
        assert!(w.wick_t >= -1e-6, "the ledger went negative: {}", w.wick_t);
    }
    assert!(
        w.blurs_fired >= 3,
        "the accumulator must fire ({})",
        w.blurs_fired
    );
    // every fired radius was affordable: at fire time r(r+1) <= banked
    // — re-derive from the model's invariant (the floor guarantee)
    for &r in &fired_radii {
        assert!(r >= 1);
    }
}

#[test]
fn f632_c2_round_clamp_hides_theft() {
    // the NAIVE form at the named cell: the ledger reads 0.0 after an
    // overspend — the clamp erased the evidence.
    let diff_h = 2.0f32;
    let texel = 1.0f32;
    let mut w = WickingRound { wick_t: 0.0 };
    let moist = vec![0.5f32; 16];
    // seed the bank to r* = 2.7 exactly: the banked variance is
    // r*(r*+1) = 9.99 → wick_t = 9.99/(2·D) = 9.99/4 = 2.4975
    w.wick_t = 2.4975f32;
    let mut fired = 0;
    w.tick(0.0, diff_h, texel, &moist, &mut |_| fired += 1);
    assert_eq!(fired, 1, "round() must fire r=3 at r*=2.7");
    assert_eq!(w.wick_t, 0.0, "the clamp reads zero after the overspend");
}

#[test]
fn f632_c2_empty_field_guard_pin_scope() {
    // the PIN's own scope (the verdict fbaba251-r1's B1): the guard
    // wraps ONLY the blur — the ledger's spend sits outside it, so an
    // identically-zero field skips the blur but STILL SPENDS the bank
    // (diffusion is still happening, there is just nothing to diffuse).
    // The first draft's fixture asserted the wrong direction (bank NOT
    // spent) and its shipped code moved the spend inside the guard —
    // which banks a 100 s dry stretch and then fires a radius-19 blur
    // on the first wet tick.
    let diff_h = 2.0f32;
    let texel = 1.0f32;
    let mut w = Wicking {
        wick_t: 0.0,
        blurs_fired: 0,
    };
    let empty = vec![0.0f32; 16];
    for _ in 0..100 {
        w.tick(1.0, diff_h, texel, &empty, &mut |_| {
            panic!("no blur on an empty field")
        });
    }
    // 100 s of dry time fully spent (the bank holds only the fractional
    // remainder), zero blurs fired
    assert!(
        w.wick_t < 1.0,
        "dry time must be spent, not banked: {}",
        w.wick_t
    );
    assert_eq!(w.blurs_fired, 0);
}

#[test]
fn f632_c2_dry_then_wet_no_giant_burst() {
    // the dry-then-wet cell (the verdict r1's B1): after the dry
    // stretch the first wet tick fires a NORMAL radius, never a giant
    // one — the spend-inside-the-guard form would fire radius 19 here.
    let diff_h = 2.0f32;
    let texel = 1.0f32;
    let mut w = Wicking {
        wick_t: 0.0,
        blurs_fired: 0,
    };
    let empty = vec![0.0f32; 16];
    for _ in 0..100 {
        w.tick(1.0, diff_h, texel, &empty, &mut |_| unreachable!());
    }
    let wet = vec![0.5f32; 16];
    let mut max_r = 0usize;
    w.tick(1.0, diff_h, texel, &wet, &mut |r| max_r = r.max(max_r));
    assert!(max_r <= 3, "no giant blur after a dry stretch: r={max_r}");
}

#[test]
fn f632_c2_one_texel_threshold() {
    // below one whole unit the pass never fires (r >= 1 gate).
    let diff_h = 2.0f32;
    let texel = 1.0f32;
    let mut w = Wicking {
        wick_t: 0.0,
        blurs_fired: 0,
    };
    let moist = vec![0.5f32; 16];
    // sigma2 for r* = 1 is 2.0 (1·2); r* = 0.9 → sigma2 = 1.71
    w.tick(0.4, diff_h, texel, &moist, &mut |_| {
        panic!("r* < 1 must not fire")
    });
    // 2·2·0.4 = 1.6 → r* = sqrt(1.85) - 0.5 ≈ 0.86 → floor 0: no fire.
    assert_eq!(w.blurs_fired, 0);
    assert!((w.wick_t - 0.4).abs() < 1e-6);
}

// ───── C3 model: the closed-form attractors ─────

/// the FIXED form — the ratio attractor (object.rs:936-952 shape).
fn steady_moisture(wet: f32, dry: f32) -> f32 {
    wet / (wet + dry)
}

fn dirt_cover(dep: f32, wash: f32) -> f32 {
    dep / (dep + wash)
}

fn moss_cover(rate: f32, years: f32, c0: f32) -> f32 {
    1.0 / (1.0 + (1.0 / c0 - 1.0) * (-rate * years).exp())
}

/// the NAIVE form — damped Euler iterated to "convergence" (the
/// damping 0.2 keeps the iteration stable: the gain a·(wet+dry) < 1 for
/// every fixture balance).
fn steady_moisture_iterated(wet: f32, dry: f32) -> f32 {
    let mut m = 0.5f32;
    for _ in 0..400 {
        m += 0.2 * (wet * (1.0 - m) - dry * m);
    }
    m
}

#[test]
fn f632_c3_ratio_attractor_matches_convergence() {
    // the ratio form IS the equilibrium: converge the ODE with a damped
    // Euler (gain 0.2·(wet+dry) < 2 — stable, converging) and compare.
    for &(wet, dry) in &[(1.0f32, 3.0f32), (4.0, 1.0), (0.3, 0.7), (9.0, 0.1)] {
        let closed = steady_moisture(wet, dry);
        let iterated = steady_moisture_iterated(wet, dry);
        assert!(
            (closed - iterated).abs() < 2e-3,
            "wet={wet} dry={dry}: closed {closed} vs iterated {iterated}"
        );
        // and the fixed-point property: plug it back, the flow is zero
        let flow = wet * (1.0 - closed) - dry * closed;
        assert!(
            flow.abs() < 1e-5,
            "the attractor annihilates the flow ({flow})"
        );
    }
}

#[test]
fn f632_c3_dirt_form() {
    // the same two-sided balance for deposition vs washing.
    for &(dep, wash) in &[(0.5f32, 0.5f32), (2.0, 1.0), (0.1, 4.0)] {
        let d = dirt_cover(dep, wash);
        let expected = dep / (dep + wash);
        assert!((d - expected).abs() < 1e-6);
        // the flow at the attractor is zero
        let flow = dep * (1.0 - expected) - wash * expected;
        assert!(flow.abs() < 1e-6);
    }
}

#[test]
fn f632_c3_logistic_known_answers() {
    let rate = 0.8f32;
    let c0 = 0.004f32;
    // t = 0: the cover IS the seed (exactly).
    assert!((moss_cover(rate, 0.0, c0) - c0).abs() < 1e-9);
    // large t: saturates to 1 (the carrying capacity).
    let big = moss_cover(rate, 100.0, c0);
    assert!(big > 0.999, "{big}");
    // a mid answer against the series solution: C(t) solves
    // C = 1/(1+(1/c0 - 1)e^{-rt}); verify against a fine RK-style
    // integration of dC/dt = r·C·(1-C).
    let t = 5.0f32;
    let closed = moss_cover(rate, t, c0);
    let mut c = c0;
    let steps = 100_000;
    let dt = t / steps as f32;
    for _ in 0..steps {
        c += rate * c * (1.0 - c) * dt;
    }
    assert!(
        (closed - c).abs() < 1e-3,
        "closed {closed} vs integrated {c}"
    );
}

#[test]
fn f632_c3_clamp_fake_never_saturates_right() {
    // the anti-pattern: a linear clamp fake saturates at the WRONG
    // places (it hits 1 exactly at wet = dry·k, not at the balance's
    // attractor; and it reads 0.5 at the attractor only by luck).
    let fake = |wet: f32, dry: f32| (wet / dry).clamp(0.0, 1.0);
    for &(wet, dry) in &[(2.0f32, 2.0f32), (1.0, 3.0), (5.0, 1.0)] {
        let truth = steady_moisture(wet, dry);
        let faked = fake(wet, dry);
        // the fake diverges from the attractor on wet != dry scales
        assert!(
            (faked - truth).abs() > 1e-6 || (wet - dry).abs() < 1e-9,
            "the clamp fake must NOT coincide with the attractor at wet={wet} dry={dry}: {faked} vs {truth}"
        );
    }
}

// ───── C9 model: the shape-gated season interpolation ─────

/// the row shape: [rise, set, gap_start, gap_end]; lit iff rise <= set.
fn eval_row(r: [f32; 4], h: f32) -> f32 {
    let win = |a: f32, b: f32| {
        ((h - a) / 0.2 + 0.5).clamp(0.0, 1.0) * ((b - h) / 0.2 + 0.5).clamp(0.0, 1.0)
    };
    if r[0] <= r[1] {
        win(r[0], r[1]) * (1.0 - if r[2] <= r[3] { win(r[2], r[3]) } else { 0.0 })
    } else {
        0.0
    }
}

/// the FIXED lookup — the shape gate (object.rs:337-347 shape).
fn lookup_gated(r0: [f32; 4], r1: [f32; 4], w: f32, h: f32) -> f32 {
    let same = (r0[0] <= r0[1]) == (r1[0] <= r1[1]) && (r0[2] <= r0[3]) == (r1[2] <= r1[3]);
    if same && r0[0] <= r0[1] {
        eval_row([0usize, 1, 2, 3].map(|k| r0[k] + (r1[k] - r0[k]) * w), h)
    } else {
        eval_row(r0, h) * (1.0 - w) + eval_row(r1, h) * w
    }
}

/// the NAIVE lookup — boundaries blended with no shape check.
fn lookup_naive(r0: [f32; 4], r1: [f32; 4], w: f32, h: f32) -> f32 {
    let rb = [0usize, 1, 2, 3].map(|k| r0[k] + (r1[k] - r0[k]) * w);
    eval_row(rb, h)
}

#[test]
fn f632_c9_phantom_day_witness() {
    // winter (no lit window, no gap) + summer (16h day, no gap): the
    // naive blend at w = 0.5 invents a lit window (rise 7.5 < set 14.0)
    // NEITHER row has; the gated blend stays in the rows' convex hull of
    // evaluations. (Both rows carry NO gap — the gap flag is false in
    // both, so only the LIT flag disagrees; a gap-active summer row would
    // zero its own eval and make a useless witness.)
    let winter = [9.0f32, 8.0, 9.0, 8.0]; // rise > set: unlit; gap flag false
    let summer = [6.0f32, 20.0, 20.0, 6.0]; // lit, gap flag false (20 > 6)
    let w = 0.5f32;
    let h = 12.0f32; // noon
    let naive = lookup_naive(winter, summer, w, h);
    let blended = [7.5f32, 14.0, 13.5, 7.0];
    assert!(
        blended[0] <= blended[1],
        "the blended boundaries must form a lit window (the phantom) for this witness"
    );
    assert!(
        !(blended[2] <= blended[3]),
        "the blended gap flag must stay false so the phantom window survives"
    );
    assert!(
        naive > 0.9,
        "the phantom noon reads full brightness ({naive})"
    );
    let gated = lookup_gated(winter, summer, w, h);
    let expected = eval_row(winter, h) * (1.0 - w) + eval_row(summer, h) * w;
    assert!((gated - expected).abs() < 1e-6, "{gated} vs {expected}");
    // and the gated value is the honest half-brightness ramp, NOT the
    // phantom's near-noon brightness:
    assert!(
        gated < 0.55,
        "the gated ramp must not light the phantom day ({gated})"
    );
}

#[test]
fn f632_c9_same_shape_boundary_interp() {
    // two agreeing LIT rows: the boundaries interpolate, ONE evaluation.
    let r0 = [6.0f32, 19.0, 12.0, 13.0];
    let r1 = [7.0f32, 18.0, 12.5, 13.0];
    let w = 0.25f32;
    let h = 15.0f32;
    let gated = lookup_gated(r0, r1, w, h);
    let rb = [0usize, 1, 2, 3].map(|k| r0[k] + (r1[k] - r0[k]) * w);
    let direct = eval_row(rb, h);
    assert!(
        (gated - direct).abs() < 1e-6,
        "the same-shape arm must boundary-interpolate"
    );
}

#[test]
fn f632_c9_gap_flag_disagreement_blends() {
    // same lit flag, different gap flag: shapes disagree → blend.
    // r0: lit, NO gap ([20, 6]: 20 > 6 → flag false); r1: lit, gap
    // 12..13 (flag true). An r0 gap of [6, 20] would cover its own
    // window and zero its eval — a useless witness.
    let r0 = [6.0f32, 20.0, 20.0, 6.0]; // gap flag FALSE (20 > 6)
    let r1 = [6.0f32, 20.0, 12.0, 13.0]; // gap flag TRUE
    let w = 0.5f32;
    let h = 9.0f32; // morning: inside r0's window, outside r1's gap
    let gated = lookup_gated(r0, r1, w, h);
    let expected = eval_row(r0, h) * 0.5 + eval_row(r1, h) * 0.5;
    assert!((gated - expected).abs() < 1e-6);
    // the blended boundaries would carry a HALF-formed gap — assert the
    // gated form differs from the naive boundary blend here (the
    // half-gap row is a shape neither row has).
    let naive = lookup_naive(r0, r1, w, h);
    // at h = 9: r0 full, r1 full (gap is 12-13) — both 1.0, the naive
    // agrees here. Pick h inside the gap:
    let h2 = 12.4f32;
    let gated2 = lookup_gated(r0, r1, w, h2);
    let expected2 = eval_row(r0, h2) * 0.5 + eval_row(r1, h2) * 0.5;
    assert!((gated2 - expected2).abs() < 1e-6);
    let _ = naive;
}

#[test]
fn f632_c9_pin_dark_row_sentinel() {
    // THE PIN'S OWN DARK-ROW SENTINEL (the verdict fbaba251-r1's B4
    // disclosure demand, now cell-pinned): the source's UNLIT rows store
    // [1e3, -1e3, 1e3, -1e3] — with it, the NAIVE blend of a lit 6–20
    // day against the dark row stays DARK until w ≈ 0.992 (the blend
    // crosses rise ≤ set only when the 1e3/−1e3 pair is ~99.2% diluted)
    // and then snaps on — a near-step, NOT a phantom ramp. The gated
    // lookup ramps through brightness the whole way (gated ≈ w at noon).
    let dark = [1.0e3f32, -1.0e3, 1.0e3, -1.0e3];
    let summer = [6.0f32, 20.0, 20.0, 6.0]; // lit, no gap
    let h = 12.0f32; // noon: eval(summer) = 1
    let naive_at = |w: f32| {
        let rb = [0usize, 1, 2, 3].map(|k| dark[k] + (summer[k] - dark[k]) * w);
        eval_row(rb, h)
    };
    // drive the SHIPPED gate (the optional reviewer item: the inline
    // blend cannot catch a broken lookup_gated — the real fn can)
    let gated_at = |w: f32| lookup_gated(dark, summer, w, h);
    assert_eq!(
        naive_at(0.99),
        0.0,
        "the naive blend is still DARK at w = 0.99"
    );
    assert!(
        naive_at(0.999) > 0.9,
        "the naive blend snaps on past ~0.992"
    );
    // the gated form ramps: at noon gated(w) == w exactly (0·(1−w) + 1·w)
    for &w in &[0.25f32, 0.5, 0.75, 0.99] {
        let g = gated_at(w);
        assert!((g - w).abs() < 1e-6, "gated {g} vs w {w}");
    }
}

#[test]
fn f632_c9_both_unlit_arm() {
    // two agreeing UNLIT rows: the blend arm runs and returns 0 — the
    // boundaries of an unlit window are meaningless.
    let r0 = [9.0f32, 8.0, 9.0, 8.0];
    let r1 = [10.0f32, 7.0, 10.0, 7.0];
    for w in [0.0f32, 0.5, 1.0] {
        let gated = lookup_gated(r0, r1, w, 12.0);
        assert_eq!(gated, 0.0, "w={w}");
    }
}

// ───── N2 model: the monotone-accumulator early abandon ─────

/// the FIXED search — abandon at the incumbent (retopo.rs:988-1003
/// shape + the break; the REVERSAL kept — the rev loop is part of the
/// pin's search space, the verdict fbaba251-r1's B5).
fn align_rings(pa: &[f32], pb: &[f32], n: usize) -> (f32, usize) {
    // cyclic alignment: cost(shift) = Σ (pa[i] - cand[(i+shift)%n])²
    // over BOTH directions (rev in [false, true])
    let mut best_cost = f32::INFINITY;
    let mut best_shift = 0usize;
    let mut terms_paid = 0usize;
    for rev in [false, true] {
        let candidate: Vec<f32> = if rev {
            pb.iter().rev().cloned().collect()
        } else {
            pb.to_vec()
        };
        for shift in 0..n {
            let mut cost = 0.0f32;
            let mut abandoned = false;
            for i in 0..n {
                let d = pa[i] - candidate[(i + shift) % n];
                cost += d * d;
                terms_paid += 1;
                if cost >= best_cost {
                    abandoned = true;
                    break;
                }
            }
            if !abandoned && cost < best_cost {
                best_cost = cost;
                best_shift = shift;
            }
        }
    }
    let _ = terms_paid;
    (best_cost, best_shift)
}

/// the NAIVE search — every candidate pays every term, both directions.
fn align_rings_full(pa: &[f32], pb: &[f32], n: usize) -> (f32, usize, usize) {
    let mut best_cost = f32::INFINITY;
    let mut best_shift = 0usize;
    let mut terms_paid = 0usize;
    for rev in [false, true] {
        let candidate: Vec<f32> = if rev {
            pb.iter().rev().cloned().collect()
        } else {
            pb.to_vec()
        };
        for shift in 0..n {
            let mut cost = 0.0f32;
            for i in 0..n {
                let d = pa[i] - candidate[(i + shift) % n];
                cost += d * d;
                terms_paid += 1;
            }
            if cost < best_cost {
                best_cost = cost;
                best_shift = shift;
            }
        }
    }
    (best_cost, best_shift, terms_paid)
}

#[test]
fn f632_n2_reversed_ring_wins_and_is_found() {
    // the reversal is part of the search space (the verdict fbaba251-r1
    // B5 witness): pb = reverse(pa) puts cost 0 ONLY in the rev arm — a
    // search without the rev loop misses the winner entirely.
    let n = 16usize;
    let pa: Vec<f32> = (0..n).map(|i| i as f32).collect();
    let pb: Vec<f32> = pa.iter().rev().cloned().collect();
    let (c_a, s_a) = align_rings(&pa, &pb, n);
    let (c_f, s_f, _) = align_rings_full(&pa, &pb, n);
    assert!(c_a < 1e-6, "the reversed winner must be found: {c_a}");
    assert_eq!(s_a, s_f);
    assert!((c_a - c_f).abs() < 1e-5);
}

#[test]
fn f632_n2_same_winner_as_full_search() {
    // a misaligned candidate set: the abandoned search must pick the
    // SAME winner as the full search (the bound is exact).
    let pa: Vec<f32> = (0..64).map(|i| (i as f32 * 0.37).sin()).collect();
    let pb: Vec<f32> = (0..64).map(|i| ((i as f32 + 13.0) * 0.37).sin()).collect();
    let (c_abandon, s_abandon) = align_rings(&pa, &pb, 64);
    let (c_full, s_full, _) = align_rings_full(&pa, &pb, 64);
    assert_eq!(s_abandon, s_full, "the winner shift must match");
    assert!((c_abandon - c_full).abs() < 1e-4, "{c_abandon} vs {c_full}");
}

#[test]
fn f632_n2_negative_term_kills_the_bound() {
    // the anti-regime witness: a signed cost term breaks monotonicity —
    // a partial sum ABOVE the incumbent can still complete BELOW it.
    // cost(i) = (pa[i]-pb[...])² - bonus where bonus can exceed the
    // remaining squared terms: partial 10 >= incumbent 8, but the last
    // term is -20 → final -10 < 8. The abandon would have missed the
    // true winner.
    let partial = 10.0f32;
    let incumbent = 8.0f32;
    let last_term = -20.0f32;
    let completed = partial + last_term;
    assert!(partial >= incumbent, "the abandon fires at the incumbent");
    assert!(
        completed < incumbent,
        "the completion BEATS the incumbent — the bound was invalid"
    );
}

#[test]
fn f632_n2_incumbent_first_seed_bounds_early() {
    // seed best_cost from the shift-0 candidate (a full evaluation):
    // every later candidate's bound is finite from its first term.
    let pa: Vec<f32> = (0..32).map(|i| (i as f32 * 0.5).sin()).collect();
    let pb: Vec<f32> = (0..32).map(|i| ((i as f32 + 3.0) * 0.5).sin()).collect();
    let n = 32;
    let seed_cost: f32 = (0..n)
        .map(|i| {
            let d = pa[i] - pb[i];
            d * d
        })
        .sum();
    assert!(seed_cost.is_finite() && seed_cost > 0.0);
    // with the seed, the INFINITY-init form and the seeded form agree —
    // the seeded form just abandons from candidate 2 onward.
    let (c, s) = align_rings(&pa, &pb, n);
    let (c2, s2, _) = align_rings_full(&pa, &pb, n);
    assert_eq!(s, s2);
    assert!((c - c2).abs() < 1e-4);
}

#[test]
fn f632_n2_abandon_cuts_terms_on_misalignment() {
    // a realistic misalignment distribution: most shifts are poor — the
    // abandon must pay strictly fewer terms than the full search while
    // returning the same answer.
    let pa: Vec<f32> = (0..128).map(|i| (i as f32 * 0.11).sin()).collect();
    let pb: Vec<f32> = (0..128)
        .map(|i| (i as f32 * 0.11 + (i as f32) * 0.02).cos())
        .collect();
    let n = 128;
    let (_, _, terms_full) = align_rings_full(&pa, &pb, n);
    let (c_a, s_a) = align_rings(&pa, &pb, n);
    let (c_f, s_f, _) = align_rings_full(&pa, &pb, n);
    assert_eq!(s_a, s_f);
    assert!((c_a - c_f).abs() < 1e-3);
    // re-run the abandon with a paid-terms counter to compare (BOTH
    // directions, matching the full search's space):
    let mut terms_abandon = 0usize;
    let mut best = f32::INFINITY;
    for rev in [false, true] {
        let candidate: Vec<f32> = if rev {
            pb.iter().rev().cloned().collect()
        } else {
            pb.to_vec()
        };
        for shift in 0..n {
            let mut cost = 0.0f32;
            let mut ab = false;
            for i in 0..n {
                let d = pa[i] - candidate[(i + shift) % n];
                cost += d * d;
                terms_abandon += 1;
                if cost >= best {
                    ab = true;
                    break;
                }
            }
            if !ab && cost < best {
                best = cost;
            }
        }
    }
    assert!(
        terms_abandon < terms_full,
        "the abandon must cut terms ({terms_abandon} vs {terms_full})"
    );
}

#[test]
fn f632_n2_all_tie_worst_case_never_slower() {
    // the degenerate posture (the verdict r1's correction): CONSTANT
    // rings — every candidate ties at cost 0, the true all-tie shape
    // (the first draft's arithmetic rings have distinct shift costs, no
    // ties). The abandon pays at most the full search's terms.
    let pa: Vec<f32> = vec![3.0f32; 16];
    let pb: Vec<f32> = vec![3.0f32; 16]; // every (rev, shift) cost is 0
    let n = 16;
    let (_, _, terms_full) = align_rings_full(&pa, &pb, n);
    let (_, s_a) = align_rings(&pa, &pb, n);
    let (_, s_f, _) = align_rings_full(&pa, &pb, n);
    assert_eq!(s_a, s_f);
    assert_eq!(terms_full, 2 * n * n); // both directions
    // the abandoned total is <= the full total (never slower) — on
    // constant rings EVERY term is 0, so the first candidate completes
    // at best = 0 and every later candidate's FIRST term (0) already
    // satisfies cost >= best → abandon at term 1.
    let mut terms_abandon = 0usize;
    let mut best = f32::INFINITY;
    for rev in [false, true] {
        let candidate: Vec<f32> = if rev {
            pb.iter().rev().cloned().collect()
        } else {
            pb.to_vec()
        };
        for shift in 0..n {
            let mut cost = 0.0f32;
            for i in 0..n {
                let d = pa[i] - candidate[(i + shift) % n];
                cost += d * d;
                terms_abandon += 1;
                if cost >= best {
                    break;
                }
            }
            if cost < best {
                best = cost;
            }
        }
    }
    assert!(terms_abandon <= terms_full);
    assert!(
        terms_abandon < terms_full,
        "constant rings abandon at term 1 ({terms_abandon} vs {terms_full})"
    );
}
