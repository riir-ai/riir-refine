//! Entries slice — Batch 607 (2026-12-24): the owner perf-notes batch
//! (Plan 603 — issue 306, the owner's 2026-12-24 ask routed to the mining
//! queue). NOT a distill — no external T0 pin; the source is the owner's
//! own single-box note, carried as provenance, never a bar. THE
//! `rust_perf` HALF: ONE rule:
//!
//! - `path-ord-sort-by-encoded-bytes` (complexity) — sorting paths pays
//!   `Path`'s component-wise `Ord` walk per comparison; sorting the
//!   encoded bytes once is a flat memcmp per comparison, and an ordered
//!   container built from the nearly-sorted feed normalizes iteration by
//!   `Path::Ord` regardless — never where the sorted sequence's
//!   Path-order semantics are read (the divergence caveat is the decision
//!   content).
//!
//! The dist half of the batch (two suggestion-tier manifest rules) lives
//! in `src/domains/dist/`. Fixtures:
//! `corpus/fixtures/b607_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O. Dedup greps re-run at authoring HEAD
//! `db46c6c1`; results recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── complexity: the path sort's key domain ──
        PerfRule {
            rule_id: "path-ord-sort-by-encoded-bytes".to_string(),
            name: "sorting paths pays Path::Ord's component-wise walk per comparison; sorting the encoded bytes once is a flat memcmp per comparison — build the ordered container from the nearly-sorted feed, never where the sorted Path-order semantics are read".to_string(),
            category: "complexity".to_string(),
            buggy_code: r#"// A recording replay indexes 1M events by path. The ordered
// container is fed in Path order — every comparison walks
// Path::Ord's COMPONENT list (compare component counts, then each
// component's bytes, then decide), the branchiest compare on the
// whole read, and the drop-unread-sorts half: sorts whose order
// nobody observes still pay the same walk.
use std::collections::BTreeSet;
use std::path::PathBuf;

fn index_events(paths: Vec<PathBuf>) -> BTreeSet<PathBuf> {
    let mut sorted = paths;
    sorted.sort_by(|a, b| a.cmp(b)); // component-wise compare per step
    sorted.into_iter().collect()
}
"#.to_string(),
            fixed_code: r#"// The byte domain compare is one memcmp per comparison — no
// component walk. The container normalizes iteration by
// Path::Ord regardless of insertion order, so the final set is
// IDENTICAL; only the construction cost moved. And a sort whose
// order nobody reads is dropped outright.
use std::collections::BTreeSet;
use std::path::PathBuf;

fn index_events(paths: Vec<PathBuf>) -> BTreeSet<PathBuf> {
    let mut sorted = paths;
    sorted.sort_by(|a, b| {
        a.as_os_str()
            .as_encoded_bytes()
            .cmp(b.as_os_str().as_encoded_bytes())
    });
    sorted.into_iter().collect()
}
"#.to_string(),
            context_notes: Some(r#"Grade B, SUGGESTION-ONLY at the apply tier (the order-observability caveat is the decision content — the healer never auto-applies it; not in FIXABLE_RULES), MEASURED at the standalone fixture (the compare-cost wall is expressible std-only; bench_spec stays None and the fixture cell carries the measured pair — the entries_204 R1 posture). SOURCE: the owner's 2026-12-24 perf note (Batch 607 / Plan 603, issue 306 routed to the mining queue) — single-box measurement carried as PROVENANCE, never a bar: sorting raw bytes first (as_os_str().as_encoded_bytes()) and building the BTreeSet from the nearly-ordered list made a 1M-event read ~15% faster; sorts nobody reads were dropped outright; answers verified unchanged over 3,000 random recordings. T0 rows: `OsStr::as_encoded_bytes` is 1.74+ stable — MSRV note carried in-rule (consumers below 1.74 keep the incumbent; no std alternative). THE LAW: `Path`'s `Ord` compares COMPONENT-by-component — the compare is a small loop with branchy decisions per comparison; the encoded-byte compare is one flat memcmp per comparison. When the sorted output feeds an ORDERED CONTAINER (BTreeSet/BTreeMap — whose iteration and lookup normalize by `Path::Ord` regardless of insertion order), the sort exists only to make B-tree insertion cheap (nearly-ascending inserts walk the right edge; shuffled inserts split everywhere), so the KEY DOMAIN can move to bytes for free: byte-nearly-sorted is nearly ascending in Path order too (the divergence cases are a tail, not a reshuffle). THE ORDER-OBSERVABILITY CAVEAT (load-bearing — never propose the swap past it): byte order is NOT Path order. Divergence example: "a.b" vs "a/b" — byte compare: '.' (0x2E) < '/' (0x2F) so "a.b" sorts first; Path::Ord compares component lists lexicographically so "a" < "a.b" and "a/b" sorts first. SAFE when: the sort feeds a BTreeSet/BTreeMap build (iteration re-normalizes), or the consumer genuinely wants byte order. UNSAFE when: the sorted SEQUENCE is read as Path order — direct iteration of the sorted Vec, binary search by Path key (bsearch-sorted-slice consumers), range queries, dedup-by-adjacent where the neighbor relation is Path-defined, or anything the divergence tail can flip. In doubt → the suggestion carries the caveat verbatim, never a blind fix. THE DROP HALF: a sort whose result nobody observes is deleted, not re-keyed (the container identity arm proves the pre-sort is dead work). RUST SHAPE: `sort_by(|a, b| a.as_os_str().as_encoded_bytes().cmp(b.as_os_str().as_encoded_bytes()))`; `as_encoded_bytes()` on the OsStr, never `to_string_lossy` (allocation + lossy is not order-preserving) and never raw `Debug` bytes (they carry escaping). REGIME: ingest/index paths fanning many file paths into ordered containers or dedup passes (recording replay, corpus walkers, asset indexes, cache-key sets). ANTI-REGIMES: small sets (n < ~1k — the walk is invisible); sorts whose output is directly consumed as Path order; Windows-origin path sets where separator/case semantics already diverge byte-vs-component MORE often (the tail is bigger — measure, never assume); feeds where stability across runs is required and the byte order would reorder the divergence tail run-to-run (it does not — byte compare is deterministic — but the OBSERVED order changes vs the incumbent; name it at the call site). COMPOSE-CITES (adjudicated in-rule, never merge): entries_103 `sort-key-lazy-when-comparisons-per-item-low` owns the KEY-MATERIALIZATION axis (don't build full sort keys when comparisons-per-item is low — THIS owns the KEY-DOMAIN axis: which comparator, not when to materialize; both compose on a hot path sort); entries_02 `btreemap-sorted-iteration` owns the CONTAINER-CHOICE axis (HashMap+sort-per-query → BTreeMap — different lever entirely, cited); entries_01 `bsearch-sorted-slice` owns the BINARY-SEARCH consumer — the named UNSAFE class: a byte-sorted Vec under a Path binary search is a WRONG-INDEX bug, compose-cite as the boundary. DEDUP (re-run at authoring HEAD db46c6c1, 3+ vocabularies over src/): grep `encoded_bytes|as_os_str` over rust_perf rule_id/name lines → ZERO owners; `path.*sort|sort.*path` over rule ids → sort-unstable/sort-by-key/sort-key-lazy/bsearch-sorted-slice only (all adjudicated above); `BTreeSet` in corpus → container-choice families (entries_101/120/121/133/144), no key-domain owner. UPSTREAM: n/a — owner note, no external repo (decision content from the fleet's own measurement). FIXTURE: corpus/fixtures/b607_perf_fixtures.rs f607_r1_compare_cost (the two sorts over the same deterministically-shuffled 200k-path feed; the never-slower bar bytes ≤ 1.5x Path-Ord wall — a regression floor with load margin, the measured pair printed, never a tuned-to-point bar) + f607_r1_divergence (["a.b","a/b"]: the byte order and the Path order asserted EXPLICITLY DIFFERENT — the caveat is load-bearing, not prose) + f607_r1_container_identity (BTreeSet from shuffled / byte-sorted / Path-sorted insertion all iterate identically — the pre-sort is dead work for the container, the drop-half's proof). Batch 607 / Plan 603 (issue 306, owner ask)."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
