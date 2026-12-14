//! Batch 496 — the top-k cluster slice B, rule half (Plan 473).
//! ONE rule from the 11-13 delta-sweep pool's remaining head, the row
//! Research 503 deliberately left for this lane: ashhart/TensorFold
//! `b9adcc3b7` #850 step 2 (Apache-2.0, commit-dated 2026-11-06). T0 re-clone
//! `.raw/b496-tf` 2026-12-12, tip `903c7d8b4` (drift past the pool pin
//! `952b54b2` disclosed), the commit body + the kernel/host/contract
//! diffs read in full, every quote byte-verified at the pin. T1 dedup
//! at landing HEAD found the owner the 11-13 sweep's grep sample
//! missed: `entries_gpu_104` (B250, llama.cpp `f2f667b0` #29181) owns
//! the GROUP-SCORING MECHANISM (top-2-sum per group, keep the best
//! groups, mask the rest to -inf) as a graph-fusion with pattern-match
//! admission — the mechanism is CITED, never re-owned. THIS rule owns
//! the three atoms `gpu_104` does not carry: (a) the TYPED PRE-LAUNCH
//! ROUTE-CONTRACT refusal battery at the host dispatch seam (the
//! route shape is validated BEFORE the kernel exists in the stream —
//! not a runtime pattern match over a graph), (b) the TEMPLATE-DEFAULT
//! SASS-IDENTITY clause (the grouped form joins as a new template
//! instantiation beside the ungrouped kernels, whose bytes the PR
//! pins unchanged), (c) the NEAR-TIE GROUP-CUT ORACLE SKIP (an f64
//! contract skips rows whose kept/dropped group sums are within a
//! relative band, as near-tied picks are — determinism guarded at
//! the oracle, not the kernel). Faces (count-neutral, their OWNERS'
//! files — this file never carries a face): the deterministic
//! tie-selection cross-repo cluster → `entries_gpu_187`'s
//! `deterministic-scan-tie-rank-replaces-atomic-compaction`; the
//! NaN-at-selection keep-vs-sanitize cluster → sec `entries_04`'s
//! `excluded-sumexp-complement-cancellation`.
//!
//! NOTHING INVENTED: every quote read at the pinned clone this session.
//! ORIGINAL Rust CPU-twin fixtures only (the transcription law): the
//! decision shape re-authored std-only, never a GPU timing claim —
//! NotBenchable-by-platform (the win metric is the grouped
//! expert-selection pass on CUDA/Metal; the typed refusal contract,
//! the SASS-identity clause's mechanism and the near-tie band are
//! CPU-testable and ARE the fixtures).
//!
//! Fixture: `fixtures/b496_fixtures.rs` (standalone-compiled AND
//! executed at debug AND -O before entry).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── D: dispatch — a group-limited expert-selection route is
        // admitted by TYPED PRE-LAUNCH CONTRACT CHECKS at the host
        // dispatch seam, compiled as a NEW TEMPLATE INSTANTIATION beside
        // the ungrouped kernels whose bytes stay pinned, and guarded by
        // an f64 oracle that SKIPS rows whose group cut is a near tie. ──
        KernelRule {
            rule_id: "group-limited-selection-typed-route-refusals-sass-identity".to_string(),
            gpu_concept: "MECHANISM (group-limited expert selection — route admission + kernel identity + oracle determinism; category D — dispatch): a MoE router's group-limited top-k (the DeepSeek-V3/Ling shape: score groups, keep the best `keep` groups, pick inside them) joins a serving router NOT as a runtime pattern match over a captured graph but as (a) a TYPED PRE-LAUNCH route contract at the host dispatch seam, (b) a NEW TEMPLATE INSTANTIATION whose siblings' bytes the PR pins unchanged, and (c) an f64 contract oracle that REFUSES-TO-JUDGE rows whose group cut is a near tie. THE SOURCE (ashhart/TensorFold @ `b9adcc3b7bf40a40badf62572809797b88f70e6d`, 'cuda moe glue: group-limited selection in the sigmoid score form', #850 step 2, Apache-2.0; T0 re-clone 2026-12-12 at the pin, tip 903c7d8b4 drift disclosed, the body + all three diffs read): the kernel half — 'Before the picks, every lane's experts are scored by group (equal groups of ne / groups), each group by the sum of its two best values, and the `keep` best groups are kept (lower group on ties); the rest go to -inf.' — the per-group best-two is a lane-local top-2 ladder (a >= b, shift-in on greater) folded across lanes by a shuffle butterfly ('b = fmaxf(fminf(a, oa), fmaxf(b, ob)); a = fmaxf(a, oa);'), lane `gi` records group gi's sum (`__fadd_rn`), and the kept set is chosen by `keep` rounds of warp reduce — the largest ordered-key sum, then `__reduce_min_sync` over the tied lanes so the LOWEST GROUP wins ties — then experts outside kept groups are set to -inf before the picks, weights and shared slots 'follow the score form unchanged'. Up to 512 experts / 32 groups (one warp lane per group). (a) THE TYPED ROUTE CONTRACT (the host, moe_glue.zig `checkGroups`, refused BEFORE launch — the commit: 'Grouped routes outside the kernel's form (not the score form, groups that do not divide the experts, groups under two experts, keep out of range, top-k beyond the kept experts) are refused before launch, with a host test.'): ungrouped (groups == 1 and keep == 1) passes by identity; a grouped route must be the SCORE form, groups in 2..=32, experts within the warp's 512 and DIVISIBLE by groups, at least two experts per group, keep in 1..=groups, and top-k within the kept capacity (topk <= keep * experts/groups) — every misfit one typed error (RouteOutOfRange), the caller routes around, never a silent grouped launch on a shape the kernel cannot serve. (b) THE SASS-IDENTITY CLAUSE (the commit: 'score_warp gains a GROUPS template parameter; the existing instances take the default and keep their source path, so the ungrouped kernels' bytes are unchanged (SASS identity in the PR).'): the grouped path joins as `score_warp<PER, true>` — a NEW instantiation of the SAME source, dispatched from the shared seam only when groups > 1 — so the grouped capability costs the ungrouped routes nothing, by construction pinned in the PR, never a copy of the kernel body. (c) THE NEAR-TIE ORACLE SKIP (contract_moe.zig `keepGroups`): the f64 oracle computes every group's two-best sum, keeps the best `keep` groups ('lower group on ties' — the scan keeps `best` only on strictly greater), measures the CUT ('the cut: the weakest kept group against the strongest dropped one'), and returns false — the row is SKIPPED from the contract, not judged — unless `low - high > 0x1p-18 * (@abs(low) + 1)`: 'rows whose group cut is a near tie are skipped, as near-tied picks are'. The planted control rides the same contract: 'a planted control that runs the ungrouped kernel against it' — the grouped kernel is judged against the ungrouped form WITH the group mask applied, so the grouped path proves the same picks the mask would force. DECISION CONTENT: the enforcement SITE is the host dispatch seam (a route-shape contract), not the graph matcher — a serving router knows its route BEFORE the graph exists, and a misfit route must refuse by name at that seam, never fall through to a grouped launch the kernel cannot serve. REGIME: serving MoE routers whose selection is group-limited (the grouped shape: equal groups, group-limited top-k) with a host-side route seam; grouped and ungrouped routes sharing one kernel source. ANTI-REGIME: a single-tier selection (no grouping — the ungrouped identity arm); a grouped route admitted by runtime graph shape alone (gpu_104's axis); a grouped form spliced into the ungrouped kernel body (the SASS identity dies). KINSHIP (grep over src/domains/kernel_opt/corpus/, 3+ vocabularies at landing HEAD, every hit read): grouped-expert-routing (entries_gpu_104, B250, llama.cpp `f2f667b0` #29181) owns the GROUP-SCORING MECHANISM (top-2-sum per group, keep the best groups, mask to -inf) as a GRAPH-FUSION — pattern-match over the cgraph's 14-op subgraph, the fusion admitted by whole-pattern match with matcher-side refusals (kept-groups-hold-all-used-experts, n_groups > warp width, the bias arm routes around) — THE MECHANISM IS ITS OWN, compose never merge: gpu_104 fuses an EXISTING graph's group mask into a topk kernel; THIS admits a GROUPED ROUTE at the host seam before launch, pins the ungrouped kernels' bytes through a template default, and guards the contract oracle's determinism with the near-tie skip; the two can coexist on one router (a fused graph whose route was admitted by the typed seam); the scoring identities also agree ('lower group on ties' here vs gpu_104's 'rank with deterministic ties (lower index wins)') — the tie rules are pinned at both sites, the Issue-940 doctrine (the F1 face). deterministic-scan-tie-rank-replaces-atomic-compaction (entries_gpu_187, B493) owns the SELECTION-EMIT determinism (ties counted in the selection pass, ranked through scans, written once in column order) — compose: that law governs HOW the kept set is written, this how the kept SET is admitted; radix-select-ordered-key-topk (entries_gpu_20, B107) owns the vocab-scale radix select and already carries the uzu lowest-column tie rider (B493) — compose; block-bounded-topk-prune-max-vs-kth-vector-compare (entries_gpu_187, B493) owns the block-skip prune inside one row's top-k — different axis (within-row pruning vs across-group admission). NotBenchable-by-platform (the win metric is the grouped expert-selection pass on CUDA — the source carries no E2E number and the corpus validator prices ns/iter+allocs, no CUDA MoE host; the typed contract, the SASS-identity mechanism and the near-tie band are CPU-testable and ARE the fixtures — the Batch-485/493 validator-axis disclosure posture). P113: the grouped kernel + the refusals are the source's OWN landed decision (upstream at the pin) — outbound-PR surface EMPTY. Fixture b496 F1-F4: the typed refusal battery (each misfit named), the SASS-identity clause's mechanism (a template default leaves the ungrouped path byte-identical, a body splice does not), the near-tie oracle skip (the band refuses a near tie, admits a clear cut), the tie rule (lower group on ties, strictly-greater scan) + the planted-control equivalence arm (the grouped mask over the ungrouped form reproduces the grouped picks). Source: ashhart/TensorFold @ b9adcc3b7bf40a40badf62572809797b88f70e6d, Apache-2.0 — zig/kernels/cuda/moe_glue.cu (keep_groups + score_warp<PER, true> + tf_moe_topk_sigmoid_score_groups), zig/src/cuda/moe_glue.zig (Route.groups/keep + checkGroups + the refusal test), zig/tests/cuda/contract_moe.zig (keepGroups + the near-tie band + the planted control). Batch 496 / Plan 473.".to_string(),
            ref_shape: r#"// ref_shape: the grouped route is admitted by SHAPE SILENCE — the
// host dispatches whatever arrives, a misfit silently launches the
// grouped kernel it cannot serve, the grouped path is a spliced copy
// of the ungrouped body (the ungrouped bytes move), and the contract
// oracle judges near-tied group cuts whose picks are scheduling dice.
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

/// THE DEFECT: no contract — every misfit below falls through to a
/// grouped launch, and the caller never learns the route was refused.
fn route_launch(r: Route) -> Launch {
    if r.groups > 1 {
        // not the score form? still launches. groups don't divide the
        // experts? still launches. one expert per group? still launches.
        // keep out of range? still launches. top-k beyond the kept
        // groups' capacity? still launches.
        Launch::Grouped
    } else {
        Launch::Ungrouped
    }
}

/// THE DEFECT: the grouped path is a COPY of the ungrouped body — the
/// ungrouped kernel's bytes move when the grouped form lands.
fn spliced_grouped_body(score_warp_source: &str) -> String {
    format!("{score_warp_source} + grouped fork inside the body")
}

/// THE DEFECT: the oracle judges every row — near-tied group cuts
/// (kept sum ~ dropped sum) read as clean picks, the contract's
/// verdict is scheduling noise on those rows.
fn judge_all_rows(rows: &[(f64, f64)]) -> usize {
    rows.iter().filter(|&&(low, high)| low > high).count()
}

#[test]
fn every_misfit_falls_through_silently() {
    let base = Route { experts: 256, topk: 8, score: true, groups: 8, keep: 4 };
    // not the score form: silently grouped.
    assert_eq!(route_launch(Route { score: false, ..base }), Launch::Grouped);
    // groups don't divide the experts: silently grouped.
    assert_eq!(route_launch(Route { groups: 3, ..base }), Launch::Grouped);
    // one expert per group: silently grouped.
    assert_eq!(route_launch(Route { groups: 256, ..base }), Launch::Grouped);
    // keep out of range (0 and beyond groups): silently grouped.
    assert_eq!(route_launch(Route { keep: 0, ..base }), Launch::Grouped);
    assert_eq!(route_launch(Route { keep: 9, ..base }), Launch::Grouped);
    // top-k beyond the kept groups' capacity (keep 1 of 8 groups of
    // 32 = 32 experts, top-k 33): silently grouped.
    assert_eq!(route_launch(Route { keep: 1, topk: 33, ..base }), Launch::Grouped);
}

#[test]
fn the_oracle_judges_near_ties() {
    // A near tie (kept a hair above dropped, 2^-30 apart) is judged as
    // a clean pick; its MIRROR (dropped a hair above kept) reads as a
    // reject — same-quality cuts, opposite verdicts: the contract's
    // verdict on near ties is scheduling dice.
    let rows = [
        (10.0_f64 + 2_f64.powi(-30), 10.0), // judged a clean pick
        (10.0, 10.0_f64 + 2_f64.powi(-30)), // judged a reject
    ];
    assert_eq!(judge_all_rows(&rows), 1);
}
"#.to_string(),
            opt_pattern: r#"// opt_pattern: the route is admitted by a TYPED PRE-LAUNCH contract
// at the dispatch seam (each misfit named), the grouped form joins as
// a new template instantiation beside the ungrouped kernels (their
// bytes pinned by the default), and the f64 oracle SKIPS rows whose
// group cut is a near tie — the contract judges only clean cuts.
// (No inner attribute here: the pair posture embeds this string inside
// `mod __opt`, where an inner attribute is illegal; the ref arm's own
// `#![allow(dead_code)]` at file top covers the pair.)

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
    Grouped { groups: usize, keep: usize },
    Ungrouped,
}

/// THE CONTRACT, verbatim in-source shape: ungrouped passes by
/// identity; grouped needs the score form, 2..=32 groups, experts
/// within the warp and divisible by groups, >= 2 experts per group,
/// keep in 1..=groups, top-k within the kept capacity.
fn check_groups(r: Route) -> Result<Launch, &'static str> {
    if r.groups == 1 && r.keep == 1 {
        return Ok(Launch::Ungrouped);
    }
    if !r.score {
        return Err("not the score form");
    }
    if !(2..=32).contains(&r.groups) {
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
    Ok(Launch::Grouped { groups: r.groups, keep: r.keep })
}

/// THE IDENTITY CLAUSE's mechanism: the grouped form is a NEW
/// instantiation of the same source (a template default selects it),
/// never a fork inside the body — the ungrouped source is untouched.
#[derive(Debug, PartialEq, Eq)]
enum GroupForm {
    /// `score_warp<PER>` — the ungrouped instance, source path unchanged.
    TemplateDefault,
    /// `score_warp<PER, true>` — the new instantiation, same source.
    TemplateGrouped,
    /// A fork spliced INSIDE the body: the ungrouped bytes move.
    BodySplice,
}

fn grouped_joins_as(form: GroupForm) -> bool {
    form == GroupForm::TemplateGrouped
}

fn ungrouped_bytes_unchanged(form: GroupForm) -> bool {
    matches!(form, GroupForm::TemplateDefault | GroupForm::TemplateGrouped)
}

/// The near-tie band's relative threshold, exactly 2^-18 (the rule's
/// pinned constant; the decimal spelling is bit-exact for a power of
/// two — Rust has no hex-float literals).
const NEAR_TIE_BAND: f64 = 0.000_003_814_697_265_625;

/// THE ORACLE: per-group two-best sums, keep best `keep` groups
/// (strictly-greater scan — the lower group holds ties), then the
/// near-tie band: `low - high > 2^-18 * (|low| + 1)` must hold or the
/// row is SKIPPED (false), never judged on a near-tied cut.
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
    let mut kept = 0usize;
    for _ in 0..keep {
        // strictly greater: on equal sums the LOWER group stays kept.
        let mut best = groups;
        for (gi, &s) in sums.iter().enumerate() {
            if (kept >> gi) & 1 == 0 && (best == groups || s > sums[best]) {
                best = gi;
            }
        }
        if best == groups {
            break;
        }
        kept |= 1 << best;
    }
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for (gi, &s) in sums.iter().enumerate() {
        if (kept >> gi) & 1 == 1 {
            low = low.min(s);
        } else {
            high = high.max(s);
        }
    }
    if keep < groups && !(low - high > NEAR_TIE_BAND * (low.abs() + 1.0)) {
        return None; // a near-tied group cut: skipped, never judged
    }
    Some((0..sel.len()).map(|e| (kept >> (e / gs)) & 1 == 1).collect())
}

#[test]
fn every_misfit_is_named_before_launch() {
    let base = Route { experts: 256, topk: 8, score: true, groups: 8, keep: 4 };
    // the Ling shape passes.
    assert_eq!(
        check_groups(base),
        Ok(Launch::Grouped { groups: 8, keep: 4 })
    );
    // ungrouped passes by identity.
    assert_eq!(
        check_groups(Route { groups: 1, keep: 1, ..base }),
        Ok(Launch::Ungrouped)
    );
    // each misfit names itself:
    assert_eq!(
        check_groups(Route { score: false, ..base }),
        Err("not the score form")
    );
    assert_eq!(
        check_groups(Route { groups: 3, ..base }),
        Err("groups that do not divide the experts")
    );
    // 256 groups is out of the 2..=32 range: named (the range clause
    // fires first, in the contract's documented order).
    assert_eq!(
        check_groups(Route { groups: 256, ..base }),
        Err("groups out of range")
    );
    // one expert per group (32 groups of 32 experts): named.
    assert_eq!(
        check_groups(Route { groups: 32, experts: 32, ..base }),
        Err("groups under two experts")
    );
    assert_eq!(check_groups(Route { keep: 0, ..base }), Err("keep out of range"));
    assert_eq!(check_groups(Route { keep: 9, ..base }), Err("keep out of range"));
    assert_eq!(
        check_groups(Route { keep: 1, topk: 33, ..base }),
        Err("top-k beyond the kept experts")
    );
}

#[test]
fn the_identity_clause_holds() {
    // the grouped form joins as the template instantiation:
    assert!(grouped_joins_as(GroupForm::TemplateGrouped));
    // the ungrouped bytes are unchanged under BOTH template forms:
    assert!(ungrouped_bytes_unchanged(GroupForm::TemplateDefault));
    assert!(ungrouped_bytes_unchanged(GroupForm::TemplateGrouped));
    // a body splice moves them — refused.
    assert!(!ungrouped_bytes_unchanged(GroupForm::BodySplice));
    assert!(!grouped_joins_as(GroupForm::BodySplice));
}

#[test]
fn ties_go_to_the_lower_group() {
    // two groups sum equal: the strictly-greater scan holds the LOWER
    // group (deterministic mask construction) — and the near-tie band
    // then SKIPS the row: an exactly-tied cut is never judged, so the
    // tie preference never rides the verdict.
    let sel = [
        10.0, 0.0, // group 0: 10.0
        5.0, 5.0, // group 1: 10.0 (a tie with group 0)
    ];
    assert!(keep_groups(&sel, 2, 1).is_none());
    // the input-permuted twin (the tie roles swapped) skips too — the
    // verdict is not input-order dice.
    let sel = [
        5.0, 5.0, // group 0: 10.0
        10.0, 0.0, // group 1: 10.0
    ];
    assert!(keep_groups(&sel, 2, 1).is_none());
}

#[test]
fn a_near_tied_cut_is_skipped_never_judged() {
    // kept sum 10.0, dropped sum 10.0 + 2^-22: inside the 2^-18 band
    // relative to |low| + 1 — the oracle returns None (skip).
    let sel = [
        10.0, 0.0, // group 0 kept: 10.0
        5.0, 5.0 + 2_f64.powi(-22), // group 1 dropped: 10.0 + 2^-22
    ];
    assert!(keep_groups(&sel, 2, 1).is_none());
    // a clear cut (dropped far below) is judged:
    let sel = [10.0, 0.0, 1.0, 0.5];
    let kept = keep_groups(&sel, 2, 1).expect("clear cut");
    // the mask is per-EXPERT: group 0's experts (0, 1) kept, group 1's
    // (2, 3) dropped.
    assert!(kept[0] && kept[1] && !kept[2] && !kept[3]);
}

#[test]
fn the_planted_control_reproduces_the_grouped_picks() {
    // the grouped mask applied over the ungrouped form must reproduce
    // the grouped picks: mask experts outside the kept groups to -inf,
    // then the ordinary top-k runs on the masked scores.
    let sel = [
        9.0, 8.0, 0.5, // group 0 (kept: sums 17.0)
        6.0, 5.5, 5.0, // group 1 (kept: sums 11.5)
        2.0, 1.0, 0.0, // group 2 (dropped: sums 3.0)
    ];
    let kept = keep_groups(&sel, 3, 2).expect("clear cut");
    let mut masked = sel;
    for (e, k) in masked.iter_mut().zip(&kept) {
        if !k {
            *e = f64::NEG_INFINITY;
        }
    }
    // the top-3 of the masked row are exactly group 0's two best and
    // group 1's best — the picks the grouped kernel must produce.
    let mut idx: Vec<usize> = (0..masked.len()).collect();
    idx.sort_by(|&x, &y| masked[y].total_cmp(&masked[x]));
    assert_eq!(idx[..3], vec![0, 1, 3]);
}
"#.to_string(),
        },
    ]
}
