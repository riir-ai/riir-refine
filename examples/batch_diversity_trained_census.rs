//! Issue 222 T2-unblock axis (a) — the trained-diversity separation census.
//!
//! The question the cell answers: does the Issue-126 trained two-tower
//! RULE-side space (64-D ψ directions, trained span-similarity supervision)
//! show batch Div separation the 8-D hashed modelless embedder cannot (its
//! measured saturation: every multi-entry batch 0.98–1.0, corpus-relative
//! spread ≤ 1.8%)? Real corpus, both arms side by side, report-only,
//! exit 0 on every successful read — the T2 correlation cell re-opens only
//! on real separation, and this cell is its gatekeeper.
//!
//! Run: `cargo run --release --example batch_diversity_trained_census
//! --features batch_diversity_trained`

#![cfg(feature = "batch_diversity_trained")]

fn main() {
    let tables = riir_refine::draft::rule_embed::embedded_tables();
    println!(
        "trained tables: {} ψ rows, dim {}, buckets {}, tau {}",
        tables.rule_count(),
        tables.dim,
        tables.buckets,
        tables.tau
    );

    let (tau, k) = (
        riir_refine::domains::batch_diversity::DEFAULT_TAU,
        riir_refine::domains::batch_diversity::DEFAULT_KNN_K,
    );

    let modelless = riir_refine::domains::batch_diversity::report_all(tau, k);
    let trained = riir_refine::domains::batch_diversity::trained_report_all(tau, k, tables);

    for (m, (t, cov)) in modelless.iter().zip(trained.iter()) {
        println!("== domain {} ==", m.domain);
        println!(
            "  modelless 8-D : total {:>4}  corpus_div {:.4}  batch div spread {:.4}..{:.4} (med {:.4})  ratio spread {:.4}..{:.4} (c={})",
            m.total,
            m.corpus_div,
            div_min(m),
            div_max(m),
            div_median(m),
            m.ratio_stats.min,
            m.ratio_stats.max,
            m.ratio_stats.count,
        );
        println!(
            "  trained 64-D  : covered {:>4} (uncovered {}, counted loud)  corpus_div {:.4}  batch div spread {:.4}..{:.4} (med {:.4})  ratio spread {:.4}..{:.4} (c={})",
            cov.covered,
            cov.uncovered,
            t.corpus_div,
            div_min(t),
            div_max(t),
            div_median(t),
            t.ratio_stats.min,
            t.ratio_stats.max,
            t.ratio_stats.count,
        );
        // The verdict columns the T2 gatekeeper reads: how much of the
        // batch population escapes the 8-D saturation band, and the
        // within-domain ratio spread of the trained arm.
        let m_sat = m.rows.iter().filter(|r| r.n >= 2 && r.div >= 0.98).count();
        let t_sat = t.rows.iter().filter(|r| r.n >= 2 && r.div >= 0.98).count();
        let m_multi = m.rows.iter().filter(|r| r.n >= 2).count();
        let t_multi = t.rows.iter().filter(|r| r.n >= 2).count();
        println!(
            "  saturation    : modelless {}/{} batches in the ≥0.98 band; trained {}/{}",
            m_sat, m_multi, t_sat, t_multi,
        );
    }
    println!(
        "verdict input (report-only): real separation = trained spread materially wider than the modelless band; \
         only that re-opens the T2 correlation pre-registration (the issue's own law — never a forced correlation over noise)."
    );
}

fn div_min(r: &riir_refine::domains::batch_diversity::DomainReport) -> f32 {
    let mut v: Vec<f32> = r
        .rows
        .iter()
        .filter(|row| row.n >= 2)
        .map(|row| row.div)
        .collect();
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    v[0]
}

fn div_max(r: &riir_refine::domains::batch_diversity::DomainReport) -> f32 {
    r.rows
        .iter()
        .filter(|row| row.n >= 2)
        .map(|row| row.div)
        .fold(0.0_f32, f32::max)
}

fn div_median(r: &riir_refine::domains::batch_diversity::DomainReport) -> f32 {
    let mut v: Vec<f32> = r
        .rows
        .iter()
        .filter(|row| row.n >= 2)
        .map(|row| row.div)
        .collect();
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        v[mid]
    } else {
        f32::midpoint(v[mid - 1], v[mid])
    }
}
