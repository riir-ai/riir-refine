//! Typed interface signatures per rule (Plan 453 T2.1) — extracted from
//! EXISTING metadata only (domain, category/concept, span-shape annotation,
//! benchability, verify posture, territory tokens). No new metadata
//! collection; the alias + stop tables are FIXED (authored once from the
//! corpus's recurring vocabulary — never fixture-fitted, no weights).
//!
//! Territory tokens are the pairing axis's cheap half: the canonicalized
//! kebab vocabulary a rule (or a face record) lives in. The typed match
//! scores their overlap; the feasibility legs (posture/region/shape) refuse
//! or omit — the score never overrides a refusal.

/// One rule's typed interface. Built once per rule per run; the token
/// surface borrows the rule's own strings (the caller keeps the corpus
/// alive beside the registry).
#[derive(Debug, Clone)]
pub struct RuleSignature {
    /// The rule id (the corpus key).
    pub rule_id: String,
    /// The retrieval domain id (`clippy`, `rust_perf`, `kernel_opt`, …).
    pub domain: &'static str,
    /// The category tokens when the domain records one (perf `category`).
    pub categories: Vec<&'static str>,
    /// Span-shape claims (the raw `SpanShapeSet` bits when the rule is
    /// annotated; `None` = UNANNOTATED — admits every shape, the safe
    /// default the annotation roll-out ships with).
    pub shape_bits: Option<u16>,
    /// Whether the rule carries a microbenchmark spec (perf only; other
    /// domains fold to [`Benchability::Unmeasured`]).
    pub benchability: Benchability,
    /// Territory tokens (canonicalized): rule-id kebab tokens + name/
    /// concept tokens. Sorted, deduped — set semantics.
    pub tokens: Vec<String>,
    /// The rule's corpus order (file order — the deterministic tie-break).
    pub corpus_index: usize,
}

/// The bench-spec half of the signature (existing metadata only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Benchability {
    /// A microbenchmark spec is recorded (`bench_spec: Some`, perf only).
    BenchSpec,
    /// The domain records the rule as not hostable in a temp-crate bench.
    NotBenchable,
    /// The domain carries no bench-spec surface (clippy, kernel, sec,
    /// docker, dist) — honestly unknown, never inferred.
    Unmeasured,
}

/// The domain's verify posture — the feature set a verify run of this
/// domain's rules requires (the `feature_closure` shape, in-process; the
/// CONSTRAINT half lives in [`crate::compose_screen::constraints`]).
///
/// The names are the crate's own opt-in verify features; the joint leg
/// unions them across a pair and resolves the union through the declared
/// exclusivity rows.
#[must_use]
pub fn domain_verify_features(domain: &str) -> &'static [&'static str] {
    match domain {
        "clippy" => &["clippy_verify"],
        "rust_perf" => &["rust_perf_verify"],
        "kernel_opt" => &["kernel_verify"],
        "docker" => &["docker_verify"],
        // sec / dist / rustc_errors: suggestion-only surfaces — no verify
        // feature exists, the honest empty set.
        _ => &[],
    }
}

/// The FIXED morphological alias table (T2.1). Canonical form for the
/// corpus's recurring token variants; anything unmapped passes through.
/// Authored once from the corpus's vocabulary shape — never fitted to the
/// fixture, never extended per-run.
const ALIASES: &[(&str, &str)] = &[
    ("dequantize", "dequant"),
    ("dequantization", "dequant"),
    ("quantize", "quant"),
    ("quantization", "quant"),
    ("memoize", "memo"),
    ("memoization", "memo"),
    ("memoized", "memo"),
    ("eviction", "evict"),
    ("allocate", "alloc"),
    ("allocation", "alloc"),
    ("allocations", "alloc"),
    ("hashed", "hash"),
    ("hashing", "hash"),
    ("prefetching", "prefetch"),
    ("prefetcher", "prefetch"),
    ("specialization", "specialize"),
    ("specialized", "specialize"),
    ("devirtualization", "devirtualize"),
    ("snapshots", "snapshot"),
    ("checkpointing", "checkpoint"),
    ("rollbacks", "rollback"),
    ("thresholds", "threshold"),
    ("residence", "residency"),
    ("resident", "residency"),
    ("prefixes", "prefix"),
    ("caching", "cache"),
    ("cached", "cache"),
    ("commits", "commit"),
    ("committed", "commit"),
    ("commitment", "commit"),
    ("reserved", "reserve"),
    ("reservation", "reserve"),
    ("reservations", "reserve"),
    ("verification", "verify"),
    ("verified", "verify"),
    ("windows", "window"),
    ("regions", "region"),
    ("dispatches", "dispatch"),
    ("prefaulting", "prefault"),
];

/// The FIXED stop-word list (T2.1): structural vocabulary every note and
/// id carries, carrying no territory signal.
const STOPWORDS: &[&str] = &[
    "a",
    "an",
    "the",
    "this",
    "that",
    "of",
    "on",
    "in",
    "for",
    "to",
    "with",
    "by",
    "at",
    "from",
    "is",
    "are",
    "be",
    "its",
    "it",
    "and",
    "or",
    "not",
    "no",
    "never",
    "always",
    "per",
    "one",
    "two",
    "three",
    "own",
    "same",
    "other",
    "more",
    "new",
    "first",
    "second",
    "third",
    "instance",
    "variant",
    "axis",
    "half",
    "face",
    "rider",
    "batch",
    "plan",
    "research",
    "count",
    "neutral",
    "arm",
    "pole",
    "law",
    "rule",
    "rules",
    "host",
    "note",
    "compose",
    "composing",
    "beside",
    "lands",
    "into",
    "onto",
    "over",
    "under",
    "when",
    "where",
    "while",
    "their",
    "they",
    "them",
    "which",
    "who",
    "whose",
    "both",
    "all",
    "each",
    "any",
    "some",
    "such",
    "only",
    "so",
    "than",
    "then",
    "once",
    "here",
    "there",
    "also",
    "just",
    "can",
    "will",
    "now",
    "atop",
    "was",
    "were",
    "shall",
    "should",
    "must",
    "may",
    "might",
    "does",
    "did",
    "done",
    "doing",
    "being",
    "been",
    "have",
    "had",
    "having",
    "he",
    "she",
    "his",
    "her",
    "him",
    "we",
    "us",
    "our",
    "you",
    "your",
    "s",
    "t",
    "d",
    "ll",
    "m",
    "o",
    "re",
    "ve",
    "y",
    "ain",
    "aren",
    "couldn",
    "didn",
    "doesn",
    "hadn",
    "hasn",
    "haven",
    "isn",
    "ma",
    "mightn",
    "mustn",
    "needn",
    "shan",
    "shouldn",
    "wasn",
    "weren",
    "won",
    "wouldn",
];

/// Tokenize a text surface into canonical territory tokens: split on
/// non-alphanumeric characters and underscores, alias-folded, stop-filtered,
/// lowercased, length ≥ 2, numbers dropped. Sorted + deduped (set
/// semantics). Owned `String`s — the signature outlives the borrow-free
/// call sites and the corpus's strings are already owned per entry.
#[must_use]
pub fn tokenize(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bytes = text.as_bytes();
    let mut word_start: Option<usize> = None;
    // Chain a sentinel non-word byte so a trailing word flushes.
    for (i, b) in bytes
        .iter()
        .copied()
        .chain(std::iter::once(b'\n'))
        .enumerate()
    {
        let is_word = b.is_ascii_alphanumeric() || b == b'_';
        if is_word {
            if word_start.is_none() {
                word_start = Some(i);
            }
            continue;
        }
        if let Some(s) = word_start.take() {
            // Split the word on underscores at explicit offsets, so every
            // part's slice is exact.
            let word = &text[s..i];
            let wb = word.as_bytes();
            let mut part_start = 0usize;
            for (k, cb) in wb.iter().copied().chain(std::iter::once(b'_')).enumerate() {
                if cb == b'_' {
                    if k > part_start {
                        push_token(&mut out, &word[part_start..k]);
                    }
                    part_start = k + 1;
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn push_token(out: &mut Vec<String>, part: &str) {
    let lower = part.to_ascii_lowercase();
    if lower.len() < 2 {
        return;
    }
    // Digit-led tokens ("2nd", "3x", "16bit") carry no territory signal.
    if lower.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return;
    }
    if STOPWORDS.contains(&lower.as_str()) {
        return;
    }
    if let Some((_, canonical)) = ALIASES.iter().find(|(k, _)| *k == lower) {
        out.push((*canonical).to_string());
    } else {
        out.push(lower);
    }
}

/// Score a face surface against a rule's territory: the count of distinct
/// shared canonical tokens. Zero is a legal score (the ranking still orders
/// by it) — the feasibility legs, not the score, refuse.
#[must_use]
pub fn territory_overlap(face_tokens: &[String], rule_tokens: &[String]) -> u32 {
    let mut hits = 0u32;
    let mut i = 0usize;
    let mut j = 0usize;
    while i < face_tokens.len() && j < rule_tokens.len() {
        match face_tokens[i].cmp(&rule_tokens[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                hits += 1;
                i += 1;
                j += 1;
            }
        }
    }
    hits
}

impl RuleSignature {
    /// Shape-compat check against the span-shape annotation algebra
    /// (`SpanShapeSet::intersects`): two ANNOTATED rules with disjoint
    /// masks cannot ride one span; any unannotated side admits.
    #[must_use]
    pub fn shapes_compatible(a: &Self, b: &Self) -> bool {
        match (a.shape_bits, b.shape_bits) {
            (Some(x), Some(y)) => (x & y) != 0,
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Benchability, RuleSignature, domain_verify_features, territory_overlap, tokenize};

    #[test]
    fn tokenize_splits_kebab_and_underscore_and_folds_aliases() {
        // `batch` is stop-worded by design (every note carries it).
        let t = tokenize("kv-dequant materialization_batch_threshold-gate");
        assert_eq!(
            t,
            vec!["dequant", "gate", "kv", "materialization", "threshold"]
        );
    }

    #[test]
    fn stop_words_and_numbers_never_surface() {
        let t = tokenize("The 2nd face lands on this rule's 4 windows");
        assert_eq!(t, vec!["window"]);
    }

    #[test]
    fn territory_overlap_counts_distinct_shared_tokens() {
        let a = tokenize("dequant-once row reuse axis");
        let b = tokenize("kv-dequant-materialization-batch-threshold-gate");
        assert_eq!(territory_overlap(&a, &b), 1);
        let c = tokenize("dequant threshold batch");
        assert_eq!(territory_overlap(&c, &b), 2);
    }

    #[test]
    fn shape_compat_admits_any_unannotated_side() {
        let mk = |bits: Option<u16>| RuleSignature {
            rule_id: String::new(),
            domain: "rust_perf",
            categories: Vec::new(),
            shape_bits: bits,
            benchability: Benchability::Unmeasured,
            tokens: Vec::new(),
            corpus_index: 0,
        };
        // Disjoint annotated masks refuse.
        assert!(!RuleSignature::shapes_compatible(
            &mk(Some(0b001)),
            &mk(Some(0b010))
        ));
        // Overlapping annotated masks admit.
        assert!(RuleSignature::shapes_compatible(
            &mk(Some(0b011)),
            &mk(Some(0b010))
        ));
        // Any unannotated side admits (the fail-open annotation default).
        assert!(RuleSignature::shapes_compatible(
            &mk(None),
            &mk(Some(0b010))
        ));
        assert!(RuleSignature::shapes_compatible(&mk(None), &mk(None)));
    }

    #[test]
    fn domain_verify_postures_name_the_crate_verify_features() {
        assert_eq!(domain_verify_features("rust_perf"), &["rust_perf_verify"]);
        assert_eq!(domain_verify_features("clippy"), &["clippy_verify"]);
        assert!(
            domain_verify_features("sec").is_empty(),
            "suggestion-only domains carry the honest empty set"
        );
    }
}
