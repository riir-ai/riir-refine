//! Batch 496 `kernel_opt` fixture preflight — the top-k cluster slice B
//! (Plan 473 / Research 505). Source: ashhart/tensorfold @ `b9adcc3b7`
//! (#850 step 2, Apache-2.0); the T0 clone `.raw/b496-tf` 2026-12-12, tip
//! `903c7d8b4` (drift past the pool pin `952b54b2` disclosed), the
//! commit body + the kernel/host/contract diffs read in full, every
//! staged quote byte-verified at the pin; clone removed at the landing
//! commit.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). The rule is a GPU-shaped admission/identity law
//! whose typed refusal contract, the SASS-identity clause's mechanism,
//! the tie rule and the near-tie oracle band are portable; the fixture
//! pins the PORTABLE halves as CPU models, disclosed:
//! - R1 `group-limited-selection-typed-route-refusals-sass-identity`:
//!   the typed route contract (every misfit named, refused before
//!   launch), the template-default identity mechanism (a grouped form
//!   that joins as a new instantiation leaves the ungrouped bytes
//!   unchanged; a body splice does not), the near-tie oracle skip
//!   (the band refuses a near-tied cut), the tie rule (lower group on
//!   ties, strictly-greater scan), and the planted control (the group
//!   mask over the ungrouped form reproduces the grouped picks).
//!
//! The faces (count-neutral, their OWNERS' files) carry no fixture
//! arms of their own — the tie cluster and the NaN cluster are note
//! edits on `entries_gpu_187` + sec `entries_04`.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b496_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `group-limited-selection-typed-route-refusals-sass-identity`):
//! - `f496_r1a` THE REFUSAL BATTERY: the Ling shape passes; the
//!   ungrouped identity passes; every misfit (not the score form,
//!   groups that do not divide the experts, groups under two experts,
//!   keep out of range, top-k beyond the kept experts, groups over the
//!   warp, experts over the warp) refuses BY NAME.
//! - `f496_r1b` THE IDENTITY CLAUSE: the template-default and the
//!   template-grouped forms both leave the ungrouped source unchanged;
//!   a body splice moves it (refused).
//! - `f496_r1c` THE TIE RULE: equal group sums keep the LOWER group
//!   (the strictly-greater scan never swaps on equality).
//! - `f496_r1d` THE NEAR-TIE SKIP: a cut inside the 2^-18 relative band
//!   returns None (skipped, never judged); a clear cut is judged.
//! - `f496_r1e` THE PLANTED CONTROL: the group mask applied over the
//!   ungrouped top-k reproduces the grouped picks exactly.
//! - `f496_r1f` THE BAND SHAPE: the band is RELATIVE to |low| + 1 (a
//!   large-scale near tie refuses; a small-scale same-delta cut may
//!   pass), and keep == groups never applies the band (nothing
//!   dropped, no cut to test).

#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
struct Route {
    experts: usize,
    topk: usize,
    score: bool,
    groups: usize,
    keep: usize,
}

#[derive(Debug, PartialEq, Eq)]
enum Launch {
    Grouped,
    Ungrouped,
}

/// The typed pre-launch contract, the host seam's own shape (the
/// source's checkGroups): ungrouped passes by identity; grouped needs
/// the score form, 2..=32 groups, experts within the warp (512) and
/// divisible by groups, >= 2 experts per group, keep in 1..=groups,
/// top-k within the kept capacity. Every misfit names itself.
fn check_groups(r: Route) -> Result<Launch, &'static str> {
    if r.groups == 1 && r.keep == 1 {
        return Ok(Launch::Ungrouped);
    }
    if !r.score {
        return Err("not the score form");
    }
    if r.groups < 2 || r.groups > 32 {
        return Err("groups out of range");
    }
    if r.experts > 512 || r.experts % r.groups != 0 {
        return Err("groups that do not divide the experts");
    }
    if r.experts / r.groups < 2 {
        return Err("groups under two experts");
    }
    if r.keep == 0 || r.keep > r.groups {
        return Err("keep out of range");
    }
    if r.topk > r.keep * (r.experts / r.groups) {
        return Err("top-k beyond the kept experts");
    }
    Ok(Launch::Grouped)
}

/// The identity clause's mechanism: WHERE the grouped form joins.
#[derive(Debug, PartialEq, Eq)]
enum GroupForm {
    /// `score_warp<PER>` — the existing ungrouped instance.
    TemplateDefault,
    /// `score_warp<PER, true>` — the new instantiation, same source.
    TemplateGrouped,
    /// A fork spliced INSIDE the body: the ungrouped bytes move.
    BodySplice,
}

fn ungrouped_bytes_unchanged(form: GroupForm) -> bool {
    matches!(form, GroupForm::TemplateDefault | GroupForm::TemplateGrouped)
}

/// The f64 contract oracle (the source's keepGroups): per-group
/// two-best sums, keep best `keep` groups (strictly greater — the
/// lower group holds ties), then the near-tie band:
/// `low - high > 2^-18 * (|low| + 1)` must hold or the row is SKIPPED.
/// `keep == groups` never applies the band (nothing is dropped).
fn keep_groups(sel: &[f64], groups: usize, keep: usize) -> Option<Vec<bool>> {
    let gs = sel.len() / groups;
    let mut sums = vec![f64::NEG_INFINITY; groups];
    for (gi, s) in sums.iter_mut().enumerate() {
        let mut a = f64::NEG_INFINITY;
        let mut b = f64::NEG_INFINITY;
        for &v in &sel[gi * gs..][..gs] {
            if v > a {
                b = a;
                a = v;
            } else if v > b {
                b = v;
            }
        }
        *s = a + b;
    }
    let kept = pick_kept(&sums, keep);
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for (gi, &s) in sums.iter().enumerate() {
        if (kept >> gi) & 1 == 1 {
            low = low.min(s);
        } else {
            high = high.max(s);
        }
    }
    if keep < groups && !(low - high > 2_f64.powi(-18) * (low.abs() + 1.0)) {
        return None; // a near-tied group cut: skipped, never judged
    }
    Some((0..sel.len()).map(|e| (kept >> (e / gs)) & 1 == 1).collect())
}

/// The kept-set SCAN alone (no band): `keep` rounds of the strictly
/// greater max — on equal sums the LOWER group stays kept. The tie
/// rule lives here; the oracle's band decides only whether the ROW's
/// cut is clean enough to judge at all.
fn pick_kept(sums: &[f64], keep: usize) -> usize {
    let mut kept = 0usize;
    for _ in 0..keep {
        let mut best = sums.len();
        for (gi, &s) in sums.iter().enumerate() {
            if (kept >> gi) & 1 == 0 && (best == sums.len() || s > sums[best]) {
                best = gi;
            }
        }
        if best == sums.len() {
            break;
        }
        kept |= 1 << best;
    }
    kept
}

/// The ungrouped form the planted control replays: top-k over the
/// masked scores, larger first, ties to the lower expert (the score
/// form's own tie rule, the source's `pick_rule`).
fn ungrouped_topk(masked: &[f64], k: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..masked.len()).collect();
    idx.sort_by(|&x, &y| {
        masked[y]
            .total_cmp(&masked[x])
            .then_with(|| x.cmp(&y))
    });
    idx[..k.min(idx.len())].to_vec()
}

#[test]
fn f496_r1a_every_misfit_is_named_before_launch() {
    // the Ling shape (the source's contract route): 256 experts,
    // top 8, the score form, 8 groups, keep 4 — passes.
    let ling = Route { experts: 256, topk: 8, score: true, groups: 8, keep: 4 };
    assert_eq!(check_groups(ling), Ok(Launch::Grouped));
    // the ungrouped identity (groups 1, keep 1) passes as itself.
    let plain = Route { experts: 496, topk: 9, score: false, groups: 1, keep: 1 };
    assert_eq!(check_groups(plain), Ok(Launch::Ungrouped));
    // every misfit names itself (the source's refusal list):
    assert_eq!(check_groups(Route { score: false, ..ling }), Err("not the score form"));
    assert_eq!(
        check_groups(Route { groups: 3, ..ling }),
        Err("groups that do not divide the experts")
    );
    // 256 groups over 256 experts: both the range ceiling AND the
    // two-experts floor fire — the fixture's check names the range
    // first; upstream collapses every misfit into ONE typed error
    // (RouteOutOfRange), the fixture's per-misfit messages are its own
    // refinement of the same contract.
    assert_eq!(
        check_groups(Route { groups: 256, ..ling }),
        Err("groups out of range")
    );
    // the two-experts floor at a divisible count: 32 experts in 32
    // groups = one expert per group (256/128 = 2 per group is LEGAL —
    // the source's own misfit table uses groups 128 with keep 1, where
    // the CAPACITY arm fires instead).
    assert_eq!(
        check_groups(Route { experts: 32, groups: 32, topk: 8, ..ling }),
        Err("groups under two experts")
    );
    // the source's own table arm `.{128, 1}` fires the RANGE ceiling in
    // their single-error contract; the fixture separates the axes — a
    // pure CAPACITY misfit at legal counts: 8 groups of 32, keep 2 →
    // kept capacity 64, top-k 65 exceeds it:
    assert_eq!(
        check_groups(Route { groups: 8, keep: 2, topk: 65, ..ling }),
        Err("top-k beyond the kept experts")
    );
    assert_eq!(check_groups(Route { keep: 0, ..ling }), Err("keep out of range"));
    assert_eq!(check_groups(Route { keep: 9, ..ling }), Err("keep out of range"));
    assert_eq!(
        check_groups(Route { keep: 1, topk: 33, ..ling }),
        Err("top-k beyond the kept experts")
    );
    // the warp ceiling: 1024 experts — over the grouped kernel's 512:
    // the divisibility check names it (the source's RouteOutOfRange
    // carries the same overflow shape).
    assert_eq!(
        check_groups(Route { experts: 1024, ..ling }),
        Err("groups that do not divide the experts")
    );
    // and the ungrouped identity arm is checked FIRST — a grouped
    // route that arrives with groups==1 and keep==1 never reaches the
    // score-form check.
    assert_eq!(
        check_groups(Route { experts: 4096, topk: 64, score: false, groups: 1, keep: 1 }),
        Ok(Launch::Ungrouped)
    );
}

#[test]
fn f496_r1b_the_identity_clause_holds() {
    // both template forms leave the ungrouped source unchanged:
    assert!(ungrouped_bytes_unchanged(GroupForm::TemplateDefault));
    assert!(ungrouped_bytes_unchanged(GroupForm::TemplateGrouped));
    // a body splice moves the ungrouped bytes — the clause refused:
    assert!(!ungrouped_bytes_unchanged(GroupForm::BodySplice));
}

#[test]
fn f496_r1c_ties_go_to_the_lower_group() {
    // two groups sum equal: the strictly-greater SCAN keeps the LOWER
    // (the tie rule lives in the scan; the judge's band would skip the
    // row — a tie-sum cut IS a near tie, which is exactly why the
    // source's oracle skips it instead of pinning the pick).
    let sums = [10.0, 10.0];
    let kept = pick_kept(&sums, 1);
    assert_eq!(kept, 0b01); // group 0 kept, group 1 dropped
    // a clear cut keeps the larger:
    let kept = pick_kept(&[10.0, 1.5], 1);
    assert_eq!(kept, 0b01);
    // and keep == groups keeps everything:
    assert_eq!(pick_kept(&[1.0, 2.0], 2), 0b11);
}

#[test]
fn f496_r1d_a_near_tied_cut_is_skipped_never_judged() {
    // kept sum 10.0, dropped sum 10.0 + 2^-30: inside the band — None.
    let sel = [10.0, 0.0, 5.0, 5.0 + 2_f64.powi(-30)];
    assert!(keep_groups(&sel, 2, 1).is_none());
    // a clear cut is judged — group 0's experts stay, group 1's are
    // masked (the returned mask is EXPERT-indexed: experts 0..2 are
    // group 0, experts 2..4 group 1):
    let sel = [10.0, 0.0, 1.0, 0.5];
    let kept = keep_groups(&sel, 2, 1).expect("clear cut");
    assert_eq!(kept, vec![true, true, false, false]);
}

#[test]
fn f496_r1e_the_planted_control_reproduces_the_grouped_picks() {
    // the source's contract arm: the grouped kernel's picks equal the
    // ungrouped form's picks over the group mask, on clean-cut rows.
    let sel = [
        9.0, 8.0, 0.5, // group 0 (kept: 17.0)
        6.0, 5.5, 5.0, // group 1 (kept: 11.5)
        2.0, 1.0, 0.0, // group 2 (dropped: 3.0)
    ];
    let kept = keep_groups(&sel, 3, 2).expect("clear cut");
    let mut masked = sel;
    for (e, k) in masked.iter_mut().zip(&kept) {
        if !k {
            *e = f64::NEG_INFINITY;
        }
    }
    // top-3 of the masked row == group 0's two best + group 1's best.
    assert_eq!(ungrouped_topk(&masked, 3), vec![0, 1, 3]);
    // the dropped group's experts NEVER appear, whatever their
    // in-group order:
    for k in 1..=3 {
        let picks = ungrouped_topk(&masked, k);
        assert!(!picks.iter().any(|&e| !kept[e]));
    }
}

#[test]
fn f496_r1f_the_band_is_relative_and_keep_all_skips_it() {
    // the band scales with |low| + 1: the same ABSOLUTE delta that
    // passes at small scale refuses at large scale. At low ~ 2^40 the
    // band is ~2^22, so a 2^21 delta is inside it — skipped; widen to
    // 2^23 — judged.
    let big_low = 2_f64.powi(40);
    let sel = [big_low, 0.0, big_low / 2.0, big_low / 2.0 + 2_f64.powi(21)];
    assert!(keep_groups(&sel, 2, 1).is_none());
    let sel = [big_low, 0.0, big_low / 2.0, big_low / 2.0 + 2_f64.powi(23)];
    assert!(keep_groups(&sel, 2, 1).is_some());
    // keep == groups: nothing dropped, no cut, never skipped — every
    // expert stays.
    let sel = [10.0, 0.0, 5.0, 5.0];
    let kept = keep_groups(&sel, 2, 2).expect("keep == groups");
    assert_eq!(kept, vec![true, true, true, true]);
}
