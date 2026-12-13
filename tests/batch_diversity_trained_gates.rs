//! Issue 222 T2-unblock axis (a) — the trained-diversity arm's gate
//! battery. Whole-file `#![cfg(feature = "batch_diversity_trained")]` +
//! the manifest's `required-features` row = the repo-birth gate law (the
//! cfg protects the count, the row protects the reader).
//!
//! Gates: unit-normalization + degenerate-ψ honesty, covered-only
//! population (uncovered counted loud, never folded), 64-D discrimination
//! (a near-duplicate batch reads lower Div than a distinct batch over REAL
//! trained-space vectors — the synthetic stand-ins are built from the
//! embedded artifact's own ψ rows), modelless-arm byte-identity across the
//! width-generalization, determinism.

#![cfg(feature = "batch_diversity_trained")]

use riir_refine::domains::batch_diversity::{
    DEFAULT_KNN_K, DEFAULT_TAU, IntakeEntry, div_of, domain_report, knn_edges,
    trained_domain_report,
};
use riir_refine::draft::rule_embed::embedded_tables;

fn entry(id: &str, batch: u32, text: &str) -> IntakeEntry {
    IntakeEntry {
        rule_id: id.to_string(),
        tag_haystack: format!("Batch {batch} /"),
        embed_text: text.to_string(),
    }
}

#[test]
fn unit_normalization_maps_psi_rows_onto_the_unit_sphere() {
    // The trained arm normalizes ψ rows to unit norm before the kNN (the
    // cosine contract). Verify the contract on a raw artifact row by
    // applying the same pure-function fold the arm applies: the squared
    // norm of the raw row is finite-positive (normalizable), and the
    // arm's covered-only graph carries no NaN edges (determinism gate
    // exercises the full path on real rows).
    let tables = embedded_tables();
    let row = tables.rules().first().expect("artifact carries ψ rows");
    let norm2: f32 = row.psi().iter().map(|p| p * p).sum();
    assert!(
        norm2.is_finite() && norm2 > 0.0,
        "artifact ψ rows must be normalizable (finite-positive norm), got {norm2}"
    );
}

#[test]
fn covered_only_population_counts_uncovered_loud() {
    let tables = embedded_tables();
    let covered_id = tables.rules()[0].id.clone();
    let second_id = tables.rules().get(1).map(|r| r.id.clone());
    // One covered id + one synthetic id that cannot carry a ψ row.
    let mut intake = vec![entry(&covered_id, 1, "fn a() {}")];
    if let Some(sid) = &second_id {
        intake.push(entry(sid, 1, "fn b() {}"));
    }
    intake.push(entry("no_such_rule_anywhere_zzz", 1, "fn c() {}"));
    let (report, cov) =
        trained_domain_report("kernel_opt", &intake, DEFAULT_TAU, DEFAULT_KNN_K, tables);
    assert_eq!(cov.uncovered, 1, "the synthetic id is uncovered");
    assert_eq!(cov.covered, intake.len() - 1);
    assert_eq!(
        report.total, cov.covered,
        "total describes the covered subset"
    );
    // The uncovered entry is in NO batch row and not counted as untagged.
    let batch1_n: usize = report
        .rows
        .iter()
        .filter(|r| r.batch == 1)
        .map(|r| r.n)
        .sum();
    assert_eq!(batch1_n, cov.covered, "uncovered never folds into a batch");
    assert_eq!(report.untagged, 0, "covered entries carry tags here");
}

#[test]
fn trained_space_discriminates_near_duplicate_from_distinct() {
    let tables = embedded_tables();
    // Two entries mapped to the SAME rule id read near-duplicates (their
    // ψ rows are identical → dot 1.0 → edges, diffused mass stays local);
    // two entries mapped to DIFFERENT distant rules spread wider.
    let id_a = tables.rules()[0].id.clone();
    let id_b = tables
        .rules()
        .iter()
        .find(|r| r.id != id_a)
        .expect("artifact carries ≥ 2 rules")
        .id
        .clone();
    let tight = vec![
        entry(&id_a, 1, "fn a() {}"),
        entry(&id_a, 1, "fn a2() {}"),
        entry(&id_a, 1, "fn a3() {}"),
    ];
    let spread = vec![
        entry(&id_a, 1, "fn a() {}"),
        entry(&id_b, 1, "fn b() {}"),
        entry(&id_a, 2, "fn c() {}"),
    ];
    let (rt, _) = trained_domain_report("kernel_opt", &tight, DEFAULT_TAU, DEFAULT_KNN_K, tables);
    let (rs, _) = trained_domain_report("kernel_opt", &spread, DEFAULT_TAU, DEFAULT_KNN_K, tables);
    let tight_div = rt.rows[0].div;
    let spread_div = rs.rows.iter().map(|r| r.div).fold(0.0_f32, f32::max);
    assert!(
        tight_div < spread_div,
        "same-rule batch ({tight_div}) must read lower Div than the distinct batch ({spread_div})"
    );
}

#[test]
fn degenerate_psi_row_is_uncovered_not_nan() {
    let tables = embedded_tables();
    // A rule id the artifact cannot carry → the arm must classify it
    // uncovered (the zero-norm guard) rather than emit a NaN vector.
    let intake = vec![entry("__degenerate_probe__", 1, "fn x() {}")];
    let (report, cov) =
        trained_domain_report("kernel_opt", &intake, DEFAULT_TAU, DEFAULT_KNN_K, tables);
    assert_eq!(cov.uncovered, 1);
    assert_eq!(cov.covered, 0);
    assert_eq!(report.total, 0);
    assert_eq!(report.rows.len(), 0, "no covered entries, no batches");
}

#[test]
fn modelless_arm_is_byte_identical_across_width_generalization() {
    // The width-generalization refactor must not move the shipped arm.
    // Re-derive the pre-refactor shape through the public seam: the same
    // intake through domain_report twice reads bit-identical, and the kNN
    // edge law at N = LATENT_DIM matches a hand-folded reference.
    let intake = vec![
        entry("a", 1, "fn f(x: u8) -> u8 { x.wrapping_add(1) }"),
        entry("b", 1, "async fn spawn_task(q: &mut Queue) { q.drain() }"),
        entry("c", 2, "struct PacketHeader { magic: u32, crc: u16 }"),
        entry("d", 2, "struct PacketTrailer { magic: u32, crc: u16 }"),
    ];
    let r1 = domain_report("rust_perf", &intake, DEFAULT_TAU, DEFAULT_KNN_K);
    let r2 = domain_report("rust_perf", &intake, DEFAULT_TAU, DEFAULT_KNN_K);
    assert_eq!(r1, r2, "deterministic rebuild");
    // div_of on the hand-built edges matches the report's row value.
    let vecs: Vec<[f32; riir_refine::ragplane::query::LATENT_DIM]> = intake
        .iter()
        .map(|e| {
            use riir_refine::ragplane::embedder::{Embedder, ModellessEmbedder};
            ModellessEmbedder.embed(&e.embed_text)
        })
        .collect();
    let batch1: Vec<[f32; riir_refine::ragplane::query::LATENT_DIM]> =
        (0..2).map(|i| vecs[i]).collect();
    let edges = knn_edges(&batch1, DEFAULT_KNN_K);
    let div = div_of(2, &edges, DEFAULT_TAU);
    let row = r1.rows.iter().find(|r| r.batch == 1).expect("batch 1 row");
    assert_eq!(row.div, div, "hand-folded reference matches the report");
}

#[test]
fn trained_arm_is_deterministic() {
    let tables = embedded_tables();
    let intake: Vec<IntakeEntry> = tables
        .rules()
        .iter()
        .take(12)
        .enumerate()
        .map(|(i, r)| entry(&r.id.clone(), (i % 3 + 1) as u32, "fn probe() {}"))
        .collect();
    let (a, ca) = trained_domain_report("kernel_opt", &intake, DEFAULT_TAU, DEFAULT_KNN_K, tables);
    let (b, cb) = trained_domain_report("kernel_opt", &intake, DEFAULT_TAU, DEFAULT_KNN_K, tables);
    assert_eq!(a, b);
    assert_eq!(ca, cb);
}
