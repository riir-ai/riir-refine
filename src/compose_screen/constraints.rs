//! Declared feasibility constraints (Plan 453 T2.2's "recorded constraints"
//! surface) — the posture/region knowledge the corpus records as prose,
//! typed into machine-legible rows the joint leg consumes.
//!
//! ## Honesty boundaries (read before extending)
//!
//! - The SHAPE refusal class is MACHINE-DERIVED (the span-shape annotation
//!   algebra, `signature::RuleSignature::shapes_compatible`) — no declared
//!   rows needed.
//! - The POSTURE + REGION refusal classes are DECLARED-DATA-driven in v1:
//!   each row cites its recorded basis (the corpus adjudication prose the
//!   plan-453 T1.2 planter grounded the negative fixture in). The table is
//!   IN-SOURCE data with provenance — the screen never reads the fixture
//!   file, so the G1 negative gate exercises the leg's plumbing over the
//!   same knowledge in a different medium. Extending the table = recording
//!   a new adjudication's basis per row (never fixture-derived).
//! - Every pair WITHOUT a declared row resolves honestly: posture by the
//!   feature-closure union (resolvable unless a declared exclusivity
//!   contradicts), region as `Unknown` → the omitted list (never a silent
//!   pass).

/// One declared infeasibility between two rules (rule ids, ORDER-SENSITIVE
/// storage but ORDER-INSENSITIVE lookup — `declared_for` normalizes).
#[derive(Debug, Clone, Copy)]
pub struct DeclaredPair {
    /// One side's rule id.
    pub a: &'static str,
    /// The other side's rule id.
    pub b: &'static str,
    /// The refusal class the pair hits.
    pub class: DeclaredClass,
    /// The recorded basis (the corpus adjudication's own reasoning).
    pub basis: &'static str,
}

/// The declared refusal classes (the T1.2 negative classes minus `shape`,
/// which is machine-derived from the span-shape annotations).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclaredClass {
    /// The pair's verify postures cannot hold jointly (a declared
    /// exclusivity — encoded into the FM system as requirement + exclusivity
    /// indicator rows; [`crate::compose_screen::feasibility`] refuses).
    Posture {
        /// The posture class rule A's evidence battery requires.
        posture_a: &'static str,
        /// The posture class rule B's evidence battery requires.
        posture_b: &'static str,
    },
    /// The pair's edit regions overlap neither disjointly nor by nesting
    /// (the proposer-overlap class — a categorical refusal, not linear).
    Region,
}

/// The declared pair table (v1: the six recorded infeasibilities the
/// plan-453 T1.2 fixture encodes; each row's basis is the planter's
/// recorded reasoning, kept verbatim-in-spirit so the knowledge stays
/// auditable). Sorted by (a, b) for the lookup.
pub const DECLARED_PAIRS: &[DeclaredPair] = &[
    DeclaredPair {
        a: "pre-exec-disables-posix-spawn",
        b: "reserve-then-commit-capacity-accounting",
        class: DeclaredClass::Posture {
            posture_a: "posture:bench-run-alone-pinned-rss",
            posture_b: "posture:concurrent-race-witness",
        },
        basis: "the spawn-path rule's bench runs run-ALONE with a pinned-RSS parent \
                posture; the capacity-accounting rule's probe needs a 2-thread \
                concurrency interleaving — one process cannot hold both postures \
                (plan 453 T1.2, the recorded spawn/capacity adjudication)",
    },
    DeclaredPair {
        a: "dyn-to-enum",
        b: "dispatch-handler-pair-hoist",
        class: DeclaredClass::Region,
        basis: "both rules rewrite the SAME dispatch statement at the same \
                granularity — overlap without nesting, the proposer-overlap class \
                fix_verify's atomic-edit rule already refuses (plan 453 T1.2)",
    },
    DeclaredPair {
        a: "keyword-map-to-match",
        b: "dyn-to-enum",
        class: DeclaredClass::Region,
        basis: "build-time map-specialization and trait-object elimination both \
                target the same call expression's dispatch form — same region, \
                conflicting rewrites (plan 453 T1.2)",
    },
    DeclaredPair {
        a: "mtime-encoded-lru-recency-persistence",
        b: "reserve-then-commit-capacity-accounting",
        class: DeclaredClass::Posture {
            posture_a: "posture:two-regime-single-vs-multi-process",
            posture_b: "posture:intra-process-racing-writers",
        },
        basis: "the mtime rule's two-regime bar is single-process long-lived vs \
                multi-process shared; the capacity rule's witness is intra-process \
                racing writers — the joint fixture would need BOTH regimes armed \
                in one harness (plan 453 T1.2)",
    },
    DeclaredPair {
        a: "reserve-then-commit-capacity-accounting",
        b: "exclusive-mkdir-temp-resource-reservation",
        class: DeclaredClass::Region,
        basis: "the capacity ledger inserts its reserve/re-measure pair INSIDE the \
                same insert method the exclusive-create guard wraps — both edits \
                claim the function body's head, overlap without nesting (plan 453 \
                T1.2)",
    },
    DeclaredPair {
        a: "simd-chunk",
        b: "chunks-exact",
        class: DeclaredClass::Posture {
            posture_a: "posture:rust-perf-bench-registered",
            posture_b: "posture:span-shape-dispatch-registered",
        },
        basis: "the pair's fixture needs rust_perf_bench AND span_shape_dispatch \
                compile features whose verify postures were never jointly \
                registered — the joint feature closure is unresolvable at the \
                recorded benches (plan 453 T1.2)",
    },
];

/// The declared row for a rule pair, if any (order-insensitive).
#[must_use]
pub fn declared_for(a: &str, b: &str) -> Option<&'static DeclaredPair> {
    DECLARED_PAIRS
        .iter()
        .find(|p| (p.a == a && p.b == b) || (p.a == b && p.b == a))
}

/// Whether any declared row names a rule at all (the report's breadth line:
/// how much of the corpus the declared surface covers — tiny by design).
#[must_use]
pub fn declared_rule_coverage(rules: &[&str]) -> usize {
    rules
        .iter()
        .filter(|r| DECLARED_PAIRS.iter().any(|p| p.a == **r || p.b == **r))
        .count()
}

#[cfg(test)]
mod tests {
    use super::{DECLARED_PAIRS, DeclaredClass, declared_for, declared_rule_coverage};

    #[test]
    fn declared_lookup_is_order_insensitive() {
        let ab = declared_for("simd-chunk", "chunks-exact");
        let ba = declared_for("chunks-exact", "simd-chunk");
        assert!(ab.is_some());
        assert_eq!(
            ab.map(|p| p.a),
            ba.map(|p| p.a),
            "both orders resolve to the same row"
        );
        assert!(declared_for("simd-chunk", "layout-reorder").is_none());
    }

    #[test]
    fn every_declared_row_cites_a_basis_and_distinct_rules() {
        for p in DECLARED_PAIRS {
            assert!(p.basis.len() > 20, "row {}/{} carries no basis", p.a, p.b);
            assert_ne!(p.a, p.b, "self-pair row {}/{}", p.a, p.b);
        }
    }

    #[test]
    fn posture_rows_declare_both_sides_posture_classes() {
        for p in DECLARED_PAIRS {
            if let DeclaredClass::Posture {
                posture_a,
                posture_b,
            } = p.class
            {
                assert!(
                    posture_a.starts_with("posture:") && posture_b.starts_with("posture:"),
                    "posture row {}/{} must name both posture classes",
                    p.a,
                    p.b
                );
                assert_ne!(
                    posture_a, posture_b,
                    "an exclusivity of one class with itself is meaningless"
                );
            }
        }
    }

    #[test]
    fn coverage_counts_only_named_rules() {
        let rules = ["simd-chunk", "chunks-exact", "layout-reorder", "unrelated"];
        assert_eq!(declared_rule_coverage(&rules), 2);
    }
}
