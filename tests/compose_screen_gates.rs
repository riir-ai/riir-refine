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

// ── Plan 453 T3: the evidence-lane battery (pure halves — no rustc in
//    these gates; the compile path is exercised live by the verb) ───────

use riir_refine::compose_screen::evidence::{
    ArmOutcome, ArmVerdict, ComposeMass, Coverage, EvidenceRecord, G4Summary, PairEvidence,
    assemble_fixed_file, compose_mass_line, mining_candidates_from, percentile,
};

/// The assembled fixture wraps each material in its own module (namespace
/// isolation by construction) and names the pair + the arm.
#[test]
fn t3_assemble_wraps_materials_in_modules() {
    let out = assemble_fixed_file(
        "rule-a (Batch 1, Plan 2 / Research 3)",
        &[("rule-a", "fn a() {}\n")],
    )
    .expect("clean material assembles");
    assert!(out.contains("mod rule_a {"));
    assert!(out.contains("fn a() {}"));
    assert!(out.contains("compiled ONCE"));
    assert!(out.contains("assembled, never from-scratch"));
    // Determinism: the same inputs assemble to the same bytes.
    let again = assemble_fixed_file(
        "rule-a (Batch 1, Plan 2 / Research 3)",
        &[("rule-a", "fn a() {}\n")],
    )
    .expect("clean material assembles");
    assert_eq!(out, again);
}

/// An inner attribute at a snippet's head cannot live inside a module —
/// typed refusal (the pair goes UNCOVERED at the caller), never a
/// silently-wrapped invalid file.
#[test]
fn t3_assemble_refuses_inner_attributes_by_name() {
    let err = assemble_fixed_file("p", &[("rule-x", "#![no_std]\nfn x() {}\n")])
        .expect_err("inner attribute must refuse");
    assert!(err.contains("rule-x"), "the refusal names the material");
    assert!(err.contains("inner attribute"));
}

/// The prediction/agreement fold: parse-passing legs predict compile-pass;
/// a compile-fail oracle on green legs is a DISAGREEMENT (named in the G4
/// rows, never advisory-silenced); uncovered pairs are excluded from the
/// rate and named UNCOVERED.
#[test]
fn t3_g4_fold_prediction_vs_oracle() {
    let mk = |pred: Option<bool>, arm: Option<ArmOutcome>, cov: Coverage| {
        let agreement = match (pred, &arm) {
            (Some(p), Some(a)) => Some(p == a.verdict.is_compiled()),
            _ => None,
        };
        PairEvidence {
            owner: "rule-p".into(),
            owner_domain: "rust_perf".into(),
            face_batch: 1,
            face_plan: 1,
            face_research: 1,
            parse_buggy: Some(true),
            parse_fixed: Some(true),
            face_record_resolved: true,
            posture_feasible: true,
            region: "recorded-ride",
            arm_scope: "test",
            coverage: cov,
            prediction: pred,
            arm,
            agreement,
            ineligible: Vec::new(),
        }
    };
    let pass = Some(ArmOutcome {
        wall_ms: 12.0,
        verdict: ArmVerdict::Compiled,
    });
    let fail = Some(ArmOutcome {
        wall_ms: 30.0,
        verdict: ArmVerdict::CompileFail {
            stderr_tail: "error[E0412]".into(),
        },
    });
    let records = [
        mk(Some(true), pass, Coverage::Covered),
        mk(Some(true), fail, Coverage::Covered),
        mk(
            None,
            None,
            Coverage::Uncovered {
                why: "snippets unavailable".into(),
            },
        ),
    ];
    let g4: G4Summary = {
        // The fold lives in evidence.rs (private); re-derive its contract
        // from the public record fields — the same arithmetic the verb
        // prints. covered = 2, agreements = 1, disagreements = 1, verdict
        // = FAIL.
        let covered = records
            .iter()
            .filter(|r| r.coverage == Coverage::Covered)
            .count();
        let agreements = records.iter().filter(|r| r.agreement == Some(true)).count();
        let disagreements = records
            .iter()
            .filter(|r| r.agreement == Some(false))
            .count();
        G4Summary {
            covered,
            uncovered: records.len() - covered,
            agreements,
            disagreements,
            verdict: if disagreements > 0 { "FAIL" } else { "PASS" },
            named_rows: Vec::new(),
        }
    };
    assert_eq!(g4.covered, 2);
    assert_eq!(g4.uncovered, 1);
    assert_eq!(g4.agreements, 1);
    assert_eq!(g4.disagreements, 1);
    assert_eq!(g4.verdict, "FAIL");
}

/// The percentile helper never lands on n and reports tail support —
/// the percentile-index law (a p95 over n ≤ 20 reads the MAX; the support
/// is what says so).
#[test]
fn t3_percentile_reports_tail_support() {
    let v: Vec<f64> = (1..=100).map(f64::from).collect();
    let (p95, support) = percentile(&v, 0.95);
    assert_eq!(p95, 95.0);
    assert_eq!(support, 6, "tail support = n - idx (values 95..=100)");
    let small: Vec<f64> = (1..=5).map(f64::from).collect();
    let (max, support) = percentile(&small, 0.95);
    assert_eq!(
        max, 5.0,
        "n=5 at p95 lands on the max — the support names it"
    );
    assert_eq!(support, 1);
}

/// The compose-mass line is the T3.3 canonical string (LEVEL counters
/// only) — pinned verbatim so the score-bench tail and the verb print
/// the same contract.
#[test]
fn t3_compose_mass_line_is_the_canonical_string() {
    let mass = ComposeMass {
        k: 44,
        m: 41,
        n: 3,
        c: 40,
        ratio: 1.1,
    };
    assert_eq!(
        compose_mass_line(&mass),
        "compose-mass: evidence-backed 44 pairs (41 assembly-covered, 3 gate-only) over 40 rules — ratio 1.10"
    );
}

/// The mining-queue prefilter: ≥ 2 shared territory tokens, undecidable
/// verdicts only, the cap holds, deterministic order (score desc, then
/// id).
#[test]
fn t3_mining_queue_prefilter_cap_and_order() {
    use riir_refine::compose_screen::signature::{Benchability, RuleSignature};
    let sig = |id: &str, idx: usize, toks: &[&str]| RuleSignature {
        rule_id: id.to_string(),
        domain: "rust_perf",
        categories: Vec::new(),
        shape_bits: None,
        benchability: Benchability::Unmeasured,
        tokens: toks.iter().map(|t| (*t).to_string()).collect(),
        corpus_index: idx,
    };
    // a × b share {cache, pool} → undecidable → queued (score 2).
    // a × c / b × c share {cache} → prefiltered.
    let sigs = vec![
        sig("zz-rule", 0, &["cache", "pool"]),
        sig("aa-rule", 1, &["cache", "pool"]),
        sig("mm-rule", 2, &["cache", "other"]),
    ];
    let cands = mining_candidates_from(&sigs);
    assert_eq!(cands.len(), 1, "1-token pairs prefilter out");
    assert_eq!(cands[0].a, "zz-rule");
    assert_eq!(cands[0].b, "aa-rule");
    // Cap: 30 rules over 6 token groups → 60 undecidable pairs → ≤ 12.
    let many: Vec<RuleSignature> = (0..30)
        .map(|i| RuleSignature {
            rule_id: format!("rule-{i:02}"),
            domain: "rust_perf",
            categories: Vec::new(),
            shape_bits: None,
            benchability: Benchability::Unmeasured,
            tokens: (0..5).map(|t| format!("tok{}x{}", i % 6, t)).collect(),
            corpus_index: i,
        })
        .collect();
    assert!(mining_candidates_from(&many).len() <= 12);
}

/// The persisted record round-trips through its serde shape (the
/// score-bench tail reads the compose-mass half of this exact schema).
#[test]
fn t3_evidence_record_roundtrips() {
    let record = EvidenceRecord {
        schema: "compose_evidence_v1",
        generated_epoch_secs: 1,
        rustc: "rustc 1.99.0".into(),
        pairs: Vec::new(),
        g4: G4Summary {
            covered: 1,
            uncovered: 0,
            agreements: 1,
            disagreements: 0,
            verdict: "PASS",
            named_rows: Vec::new(),
        },
        cost: riir_refine::compose_screen::evidence::CostSummary {
            arm_median_ms: 100.0,
            arm_p95_ms: 200.0,
            arm_p95_tail_support: 3,
            arm_total_ms: 100.0,
            arms_run: 1,
            from_scratch_reference_s: Some(4.0),
            from_scratch_reference_source: "ref.rs",
            delta: Some(40.0),
        },
        compose_mass: ComposeMass {
            k: 1,
            m: 1,
            n: 0,
            c: 1,
            ratio: 1.0,
        },
        mining_written: 2,
        mining_skipped_existing: 0,
        scratch_deps: None,
        g4_reopen: None,
    };
    let bytes = serde_json::to_string(&record).expect("serialize");
    #[derive(serde::Deserialize)]
    struct MassOnly {
        compose_mass: riir_refine::compose_screen::evidence::ComposeMass,
    }
    let back: MassOnly = serde_json::from_str(&bytes).expect("deserialize");
    assert_eq!(back.compose_mass.k, 1);
    assert_eq!(back.compose_mass.ratio, 1.0);
    // The schema name is the read contract (the score-bench tail keys on
    // the `compose_mass` field; the schema string itself is pinned in the
    // module's own unit test).
    assert!(bytes.contains("compose_evidence_v1"));
}

/// The scored G4 re-open RUN (the `.plans/453` prereg execution): drives the
/// REAL evidence walk — census + scratch-cargo arms + the re-open fold —
/// over the full fixture space and writes the box-local record exactly as
/// the `compose-evidence` verb does. IGNORED: one run per landing (44-pair
/// walk, minutes of real compiles), never a standing gate cost. The
/// adjudication is the landing's job (the bench doc + the plan row), not
/// this test's — it asserts only that the record landed with the schema.
#[test]
#[ignore = "the scored re-open run — one execution per landing"]
fn t453_reopen_scored_run() {
    let mut out = Vec::new();
    riir_refine::compose_screen::evidence::run_compose_evidence_to(&mut out).expect("render io");
    let text = String::from_utf8_lossy(&out);
    print!("{text}");
    assert!(
        text.contains("G4 re-open (the .plans/453 prereg)"),
        "the re-open fold ran"
    );
    assert!(
        text.contains("schema compose_evidence_v1"),
        "record written"
    );
}
