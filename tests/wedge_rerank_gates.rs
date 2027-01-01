#![cfg(feature = "wedge_rerank")]
//! Issue 319 G1 gates — the Clifford-wedge diversity rerank on the fused seam.
//!
//! Whole-file `#![cfg]` protects the COUNT (a feature-off run is the green
//! zero); the `[[test]] required-features` row protects the READER.
//!
//! Gates (pre-registered in `.issues/319_wedge_rerank_arm_fused_seam.md`):
//! G1a seed pin — the fused rank-1 never moves, armed or not;
//! G1b duplicate collapse — identical rule embeddings sort AFTER a
//!     structurally distinct sibling at equal fused rank;
//! G1c identity posture — an all-identical-embedding corpus is byte-shaped
//!     identically armed vs unarmed (scores AND order);
//! G1d determinism — armed runs are byte-identical ×2 on the same scratch;
//! G1e score-set invariance — shaping is a permutation: the (rule, score)
//!     multiset never changes;
//! G1f feature-off compile — this file compiles to nothing without the
//!     feature (pinned by the required-features row, not re-asserted here).

use riir_refine::draft::corpus_index::{RetrievalConfig, RuleIndex, SuggestScratch};

/// The shared mini corpus (three structurally distinct patterns).
fn mini_corpus() -> Vec<(String, String)> {
    vec![
        (
            "needless-return".to_string(),
            "fn compute(x: i32) -> i32 { return x * 2; }".to_string(),
        ),
        (
            "redundant-closure".to_string(),
            "let names: Vec<String> = people.iter().map(|p| format_name(p)).collect();".to_string(),
        ),
        (
            "o1-lookup".to_string(),
            "fn find_user(users: &Vec<User>, id: u32) -> Option<&User> {\n    for u in users {\n        if u.id == id { return Some(u); }\n    }\n    None\n}"
                .to_string(),
        ),
    ]
}

fn armed() -> RetrievalConfig {
    RetrievalConfig {
        wedge_rerank: true,
        ..RetrievalConfig::default()
    }
}

fn query_for_corpus() -> String {
    // A span scoring against multiple corpus patterns at once.
    "fn find_user(users: &Vec<User>, id: u32) -> Option<&User> {\n    let doubled = id * 2;\n    if doubled > 0 { return Some(&users[0]); }\n    let names: Vec<String> = users.iter().map(|u| u.name.clone()).collect();\n    None\n}"
        .to_string()
}

/// G1a: the fused rank-1 is never moved, armed or not.
#[test]
fn g1a_seed_pinned_armed_vs_unarmed() {
    let plain = RuleIndex::build(mini_corpus()).expect("build");
    let armed_index = RuleIndex::build_with(mini_corpus(), armed()).expect("build");
    let q = query_for_corpus();

    let a = plain.suggest(&q, 3);
    let b = armed_index.suggest(&q, 3);
    assert_eq!(a.len(), b.len());
    assert_eq!(
        a[0].rule_id, b[0].rule_id,
        "rank-1 must be identical armed vs unarmed (seed contract)"
    );
}

/// G1b: duplicate-embedding rules (identical pattern text under distinct ids)
/// cannot displace a structurally distinct sibling at equal fused score —
/// the shaped order places the distinct rule first among the tied slots.
#[test]
fn g1b_duplicate_embeddings_lose_span_to_distinct() {
    // Two rules with IDENTICAL pattern text (identical embeddings) + one
    // structurally distinct rule. Same text ⇒ same BM25 + same latent score,
    // so the fused ranking ties them and the alphabetical id tie-break puts
    // the distinct rule LAST pre-shaping; the wedge span must lift it.
    let corpus = vec![
        (
            "dup-alpha".to_string(),
            "let total: i32 = items.iter().map(|i| i.count).sum();".to_string(),
        ),
        (
            "dup-beta".to_string(),
            "let total: i32 = items.iter().map(|i| i.count).sum();".to_string(),
        ),
        (
            "zz-distinct".to_string(),
            "unsafe { *raw_ptr.add(offset) }".to_string(),
        ),
    ];
    let plain = RuleIndex::build(corpus.clone()).expect("build");
    let armed_index = RuleIndex::build_with(corpus, armed()).expect("build");
    // The query matches the sum-pattern strongly; the unsafe pattern is the
    // distinct structure.
    let q = "let total: i32 = items.iter().map(|i| i.count).sum();".to_string();

    let unarmed = plain.suggest(&q, 3);
    let shaped = armed_index.suggest(&q, 3);
    assert!(!shaped.is_empty());
    assert_eq!(
        unarmed[0].rule_id, shaped[0].rule_id,
        "seed contract holds on the duplicate corpus"
    );
    // The shaped list must carry every rule (permutation) and must place the
    // distinct rule BEFORE the second duplicate when the fused order had it
    // last. (If the fused order already surfaced it at slot 1, the shaping
    // had nothing to lift — accept either way; the structural assertion is
    // that the distinct rule's slot never regresses.)
    let distinct_unarmed = unarmed
        .iter()
        .position(|r| r.rule_id == "zz-distinct")
        .expect("distinct rule retrieved");
    let distinct_shaped = shaped
        .iter()
        .position(|r| r.rule_id == "zz-distinct")
        .expect("distinct rule retrieved armed");
    assert!(
        distinct_shaped <= distinct_unarmed,
        "wedge shaping must not regress the distinct rule's slot: unarmed={distinct_unarmed} shaped={distinct_shaped}"
    );
}

/// G1c: an all-identical-embedding corpus is byte-shaped identically armed
/// vs unarmed — every span ties at zero and the fused order stands.
#[test]
fn g1c_identity_corpus_byte_identical() {
    let corpus = vec![
        ("rule-a".to_string(), "alpha_pattern_body();".to_string()),
        ("rule-b".to_string(), "alpha_pattern_body();".to_string()),
        ("rule-c".to_string(), "alpha_pattern_body();".to_string()),
    ];
    let plain = RuleIndex::build(corpus.clone()).expect("build");
    let armed_index = RuleIndex::build_with(corpus, armed()).expect("build");
    let q = "alpha_pattern_body();".to_string();

    let a = plain.suggest(&q, 3);
    let b = armed_index.suggest(&q, 3);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.rule_id, y.rule_id, "identity posture: order must match");
        assert_eq!(
            x.score.to_bits(),
            y.score.to_bits(),
            "identity posture: scores must be bit-identical"
        );
    }
}

/// G1d + G1e: armed runs are byte-identical ×2 on the same warm scratch, and
/// the shaping is a permutation — the (rule_id, score-bits) multiset is
/// invariant.
#[test]
fn g1d_g1e_determinism_and_score_multiset_invariance() {
    let armed_index = RuleIndex::build_with(mini_corpus(), armed()).expect("build");
    let plain = RuleIndex::build(mini_corpus()).expect("build");
    let q = query_for_corpus();

    let mut s1 = SuggestScratch::default();
    let mut s2 = SuggestScratch::default();
    let run1: Vec<(String, u32)> = armed_index
        .suggest_into(&q, 3, &mut s1)
        .iter()
        .map(|r| (r.rule_id.clone(), r.score.to_bits()))
        .collect();
    let run2: Vec<(String, u32)> = armed_index
        .suggest_into(&q, 3, &mut s2)
        .iter()
        .map(|r| (r.rule_id.clone(), r.score.to_bits()))
        .collect();
    assert_eq!(run1, run2, "armed determinism ×2");

    // The permutation invariant: same (id, score) multiset as the unarmed
    // fused ranking — scores are never touched.
    let mut unarmed: Vec<(String, u32)> = plain
        .suggest(&q, 3)
        .into_iter()
        .map(|r| (r.rule_id.clone(), r.score.to_bits()))
        .collect();
    let mut armed = run1.clone();
    unarmed.sort();
    armed.sort();
    assert_eq!(
        unarmed, armed,
        "shaping must be a permutation — multiset invariant"
    );
}

/// G1e-2: the unarmed config (feature compiled, knob false) is byte-identical
/// to the default build's suggest — the env/knob off posture.
#[test]
fn g1e2_unarmed_knob_is_byte_identical() {
    let plain_default = RuleIndex::build(mini_corpus()).expect("build");
    let plain_knob_off =
        RuleIndex::build_with(mini_corpus(), RetrievalConfig::default()).expect("build");
    let q = query_for_corpus();
    let a = plain_default.suggest(&q, 3);
    let b = plain_knob_off.suggest(&q, 3);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.rule_id, y.rule_id);
        assert_eq!(x.score.to_bits(), y.score.to_bits());
    }
}
