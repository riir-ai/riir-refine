//! Issue 279 — the shape-free re-scoring driver over a subagent reply tree
//! (the bench-184 re-open seam).
//!
//! Usage (repo root, feature rule_rebuild_audit):
//!   cargo run --release --example rule_rebuild_rescore -- <reply-dir>
//!
//! Reads `<reply-dir>/description/<idx>.reply` + `<reply-dir>/control/<idx>.reply`
//! (the committed corpus layout of .benchmarks/184_i274_reply_corpus.tar.xz),
//! scores every cell over the REAL rustc oracle, and prints the full report
//! (the frozen alpha/strict columns + the additive shape-free columns).
#![cfg(feature = "rule_rebuild_audit")]

fn main() {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("usage: rule_rebuild_rescore <reply-dir>"));
    let mut writer =
        riir_refine::rule_rebuild_subagent::FileRedraftWriter::open(std::path::Path::new(&dir))
            .unwrap_or_else(|m| panic!("reply tree does not open: {m}"));
    let report = riir_refine::rule_rebuild_audit::run_audit(
        &mut writer,
        &riir_refine::rule_rebuild_audit::RustcOracle::default(),
        vec![
            format!("writer: files/{dir} (issue 279 shape-free re-scoring)"),
            String::from("oracle: rustc --edition 2021 --test"),
        ],
    )
    .unwrap_or_else(|e| panic!("the audit failed: {e}"));
    print!("{}", report.render());
}
