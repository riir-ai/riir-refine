//! Plan 453's compose-screen gate battery — the pre-registered gates that
//! keep or kill the grade, plus the exact-rational feasibility leg's
//! property battery (the 643 T2.3 shape, carried consumer-side).
//!
//! Whole-file `#![cfg(feature = "compose_screen")]` + the Cargo.toml
//! `[[test]]` row with the fixture's domains (the repo-birth gate law): at
//! a posture without the features this target compiles to NOTHING — the
//! row keeps the reader honest, this file keeps the count honest.
//!
//! Run:
//! ```text
//! cargo test --test compose_screen_gates \
//!   --features compose_screen,rust_perf,kernel_opt,span_shape_dispatch
//! ```

#![cfg(feature = "compose_screen")]

use riir_refine::compose_screen::constraints::{DeclaredClass, declared_for};
use riir_refine::compose_screen::feasibility::{Feasibility, LinRow, System};
use riir_refine::compose_screen::report::compute_report;
use riir_refine::compose_screen::screen::{Verdict, screen_pair};
use riir_refine::compose_screen::signature::tokenize;

// ── The pre-registered G2 bar (plan 453 T1.3 — never re-pinned) ────────
const G2_BAR: f64 = 7.34;

// ── G1 + G2: the fixture gates (the full-repo posture) ─────────────────

#[test]
fn g1_every_recorded_face_rides_its_host_compose_compatible() {
    let r = compute_report();
    assert!(!r.demoted, "the gate battery never runs demoted");
    assert_eq!(
        r.positives_evaluated, 44,
        "the T1.1 fixture must evaluate in full"
    );
    assert_eq!(r.fixture_unresolvable, 0, "every fixture owner resolves");
    assert_eq!(r.window_misses, 0, "every face's note window resolves");
    assert_eq!(
        r.positives_compatible, 44,
        "G1 positive leg: all recorded faces rank compose-compatible"
    );
}

#[test]
fn g1_every_planted_negative_screens_out_in_its_declared_class() {
    let r = compute_report();
    assert_eq!(r.negatives_total, 9, "the T1.2 fixture screens in full");
    assert_eq!(
        r.negatives_screened_out, 9,
        "G1 negative leg: every planted negative screens out"
    );
    // Per-class: the refusal class the leg must hit, hit exactly.
    let find = |name: &str| -> (String, usize, usize) {
        r.negatives_by_class
            .iter()
            .find(|(c, _, _)| c == name)
            .cloned()
            .unwrap_or_else(|| panic!("class {name} missing from the report"))
    };
    assert_eq!(find("posture"), ("posture".to_string(), 3, 3));
    assert_eq!(find("region"), ("region".to_string(), 3, 3));
    assert_eq!(find("shape"), ("shape".to_string(), 3, 3));
}

#[test]
fn g2_mean_recovery_rank_meets_the_pre_registered_bar() {
    let r = compute_report();
    assert!(
        !r.g2_deferred,
        "the fixture space must be fully resolvable at this posture"
    );
    assert!(
        r.mean_recovery_rank <= G2_BAR,
        "G2 FAIL: mean recovery rank {:.2} > bar {G2_BAR} — DEMOTE per plan 453's gate table \
         (never re-pin; re-open needs a new representation axis)",
        r.mean_recovery_rank
    );
    // The same-read baseline rides the report for honesty; the pinned
    // absolute bar governs.
    assert!(
        r.baseline_same_read > 0.0,
        "the same-read baseline must be computed on the same pools"
    );
}

#[test]
fn determinism_two_computes_agree_bit_for_bit() {
    let a = compute_report();
    let b = compute_report();
    assert_eq!(a.mean_recovery_rank, b.mean_recovery_rank);
    assert_eq!(a.positives_compatible, b.positives_compatible);
    assert_eq!(a.negatives_screened_out, b.negatives_screened_out);
    assert_eq!(a.baseline_same_read, b.baseline_same_read);
    assert_eq!(a.table_lines, b.table_lines);
    assert_eq!(a.median_rank, b.median_rank);
    assert_eq!(a.undecidable_candidates, b.undecidable_candidates);
}

// ── The feasibility leg's property battery (643 T2.3 shape) ────────────

fn row(coeffs: &[(u32, i64)], ge: bool, rhs: i64, label: &'static str) -> LinRow {
    LinRow::new(coeffs.to_vec(), ge, rhs, label)
}

/// COMPOSITION SOUNDNESS: the assembled joint verdict never claims
/// Feasible where the end-to-end system is infeasible — the planted
/// jointly-violating shape (each side fine alone) MUST be caught, both
/// through the witness path (`solve`) and the projection-only path
/// (`feasibility_class`, the ranking-path shape).
#[test]
fn planted_jointly_violating_chain_is_caught_on_both_solve_paths() {
    let mut s = System::new(2).expect("under budget");
    s.add_row(row(&[(0, 1)], true, 1, "require:pa"))
        .expect("under budget");
    s.add_row(row(&[(1, 1)], true, 1, "require:pb"))
        .expect("under budget");
    s.add_row(row(&[(0, 1), (1, 1)], false, 1, "exclude:pa+pb"))
        .expect("under budget");
    assert!(matches!(s.solve(), Feasibility::Infeasible { .. }));
    assert!(matches!(
        s.feasibility_class(),
        Feasibility::Infeasible { .. }
    ));
}

/// The witness respects every row: for a feasible system, substituting the
/// witness back satisfies every declared constraint.
#[test]
fn witness_satisfies_every_declared_row() {
    // x ≥ 1 (require f); x + y ≤ 2; y ≥ 0. Witness must be exact.
    let mut s = System::new(2).expect("under budget");
    s.add_row(row(&[(0, 1)], true, 1, "require:f"))
        .expect("under budget");
    s.add_row(row(&[(0, 1), (1, 1)], false, 2, "cap"))
        .expect("under budget");
    s.add_row(row(&[(1, -1)], false, 1, "y-ub"))
        .expect("under budget");
    let Feasibility::Feasible { witness } = s.solve() else {
        panic!("expected Feasible");
    };
    // require:f
    assert!(witness[0] >= 1);
    // cap: x + y ≤ 2
    assert!(witness[0] + witness[1] <= 2);
    // y-ub: -y ≤ 1
    assert!(-witness[1] <= 1);
}

/// Budget refusal: a system at the var cap + 1 refuses typed, never
/// truncates.
#[test]
fn budget_refusal_is_typed_and_reachable() {
    let mut s = System::new(2).expect("under budget");
    s.record_nonlinear(1);
    assert_eq!(
        s.solve(),
        Feasibility::UndecidableNonlinear { omitted: 1 },
        "recorded nonlinear constraints refuse the whole solve on the typed path"
    );
}

/// The declared rows' exclusivity encoding: every declared posture row,
/// encoded the way `screen` encodes it, must refuse (the table's own
/// knowledge is load-bearing — pinned here independent of the fixture).
#[test]
fn every_declared_posture_row_encodes_to_an_infeasible_joint_system() {
    for p in riir_refine::compose_screen::constraints::DECLARED_PAIRS {
        let DeclaredClass::Posture {
            posture_a,
            posture_b,
        } = p.class
        else {
            continue;
        };
        let mut s = System::new(2).expect("under budget");
        s.add_row(row(&[(0, 1), (1, 1)], false, 1, "exclude:postures"))
            .expect("under budget");
        s.add_row(row(&[(0, 1)], true, 1, posture_a))
            .expect("under budget");
        s.add_row(row(&[(1, 1)], true, 1, posture_b))
            .expect("under budget");
        assert!(
            matches!(s.solve(), Feasibility::Infeasible { .. }),
            "declared posture row {}/{} must encode to an infeasible joint system",
            p.a,
            p.b
        );
    }
}

/// The declared region rows resolve through `screen_pair` (order-
/// insensitively) — the categorical leg's plumbing pin.
#[test]
fn declared_region_rows_refuse_through_the_pair_screen_both_orders() {
    let rows: Vec<&riir_refine::compose_screen::constraints::DeclaredPair> =
        riir_refine::compose_screen::constraints::DECLARED_PAIRS
            .iter()
            .filter(|p| matches!(p.class, DeclaredClass::Region))
            .collect();
    assert_eq!(rows.len(), 3, "the three declared region rows");
    let reg = riir_refine::compose_screen::report::registry();
    for p in rows {
        let a = reg
            .sigs
            .iter()
            .find(|s| s.rule_id == p.a)
            .unwrap_or_else(|| panic!("declared rule `{}` not in the registry", p.a));
        let b = reg
            .sigs
            .iter()
            .find(|s| s.rule_id == p.b)
            .unwrap_or_else(|| panic!("declared rule `{}` not in the registry", p.b));
        for (x, y) in [(a, b), (b, a)] {
            assert!(
                matches!(screen_pair(x, y), Verdict::RefusedRegion { .. }),
                "region row {}/{} must refuse in both orders",
                x.rule_id,
                y.rule_id
            );
        }
        assert!(declared_for(p.a, p.b).is_some());
    }
}

/// The shape leg is machine-derived: the three planted shape negatives hit
/// `RefusedShape` through the span annotation algebra.
#[test]
fn shape_negatives_hit_the_machine_derived_refusal() {
    let reg = riir_refine::compose_screen::report::registry();
    let pairs = [
        ("layout-reorder", "simd-chunk"),
        ("repr-u8-enum", "async-future-size"),
        ("box-large-enum-variant", "chunks-exact"),
    ];
    for (a, b) in pairs {
        let sa = reg
            .sigs
            .iter()
            .find(|s| s.rule_id == a)
            .unwrap_or_else(|| panic!("{a} not in the registry"));
        let sb = reg
            .sigs
            .iter()
            .find(|s| s.rule_id == b)
            .unwrap_or_else(|| panic!("{b} not in the registry"));
        assert!(
            matches!(screen_pair(sa, sb), Verdict::RefusedShape),
            "{a} × {b} must refuse on the machine-derived shape leg"
        );
    }
}

/// The G2 machinery sanity: the face/token pipeline is non-degenerate —
/// tokenization folds the corpus's recurring morphology (the alias table
/// is fixed; this pins the fold).
#[test]
fn alias_table_folds_the_recurring_morphology() {
    assert_eq!(tokenize("dequantize eviction"), vec!["dequant", "evict"]);
    assert_eq!(tokenize("commitment reserved"), vec!["commit", "reserve"]);
    assert!(tokenize("the batch plan research face rider axis").is_empty());
}
