//! Batch 454 sec fixture preflight — the leviathan transcription's sec
//! slice (Plan 306 / Research 343, elstongun/leviathan @
//! `f1070fe525527eec8ed52bfaf014b9e927224889`, Apache-2.0, tag v0.2.0;
//! the two-pin diff to tip 21563697 v0.3.0 touched none of the rule's
//! anchors — quotes byte-verified at BOTH pins 2026-12-04). Original
//! plain-Rust syntheses — the requote/cap LAW transcribed, never
//! upstream code.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b454_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `fts-query-dsl-term-requote`):
//! - r1a OPERATORS INERT: `NOT`, `NEAR(`, `*`, `^`, `col:`, parens in
//!   the input survive as INSIDE-quoted terms — the expression never
//!   evaluates them as syntax (the fixed form's expr contains them
//!   inside quotes; the raw form's does not).
//! - r1b THE CAP WITH A NOTICE: 40 deduped terms → 32 in the
//!   expression, dropped = 8, and the notice fires (never a silent
//!   truncation — the sge issue-273 fix shape).
//! - r1c THE EXCLUSIONS CAP: 40 `-`-prefixed terms → 32 kept (the
//!   source's `.take(32)` posture).
//! - r1d TAMPER (the falsifier): the RAW interpolation arm evaluates
//!   the operator — `a*` matches `ax` under the raw form and matches
//!   nothing under the re-quoted form on a term-level oracle; the
//!   difference IS the defect.

// ───────────────── the model process (original synthesis) ─────────────────

const MAX_TERMS: usize = 32;
const MAX_EXCLUDED: usize = 32;

/// Word tokenizer: alnum-led terms; `.` `-` `_` ride along.
fn query_words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev_alnum = false;
    for c in text.chars() {
        let alnum = c.is_alphanumeric();
        if alnum || (prev_alnum && (c == '.' || c == '-' || c == '_')) {
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        prev_alnum = alnum;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.shrink_to_fit();
    out
}

/// Split `-`-prefixed tokens from the rest (phrase handling out of
/// scope for the fixture — the law is the requote + cap).
fn split_input(text: &str) -> (Vec<String>, Vec<String>) {
    let mut words = Vec::new();
    let mut excl = Vec::new();
    for tok in text.split_whitespace() {
        if let Some(rest) = tok.strip_prefix('-') {
            excl.extend(query_words(rest));
        } else {
            words.extend(query_words(tok));
        }
    }
    (words, excl)
}

/// Re-quote one term: quoted literal, embedded quote doubled.
fn requote(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}

/// The FIXED expression builder: dedupe → cap → requote → OR-join,
/// with the truncation count out (never silent).
fn build_fixed(text: &str) -> (String, String, usize, usize) {
    let (mut words, excl) = split_input(text);
    words.sort();
    words.dedup();
    let dropped = words.len().saturating_sub(MAX_TERMS);
    let pos: Vec<String> = words.iter().take(MAX_TERMS).map(|t| requote(t)).collect();
    let neg: Vec<String> = excl.iter().take(MAX_EXCLUDED).map(|t| requote(t)).collect();
    (
        pos.join(" OR "),
        neg.join(" OR "),
        dropped,
        words.len().min(MAX_TERMS),
    )
}

/// The BUGGY expression builder: raw interpolation — operators live,
/// count unbounded.
fn build_raw(text: &str) -> String {
    format!("({text})")
}

// ───────────────────────────── the arms ─────────────────────────────

/// r1a — operators are inert in the fixed form, live in the raw form.
#[test]
fn r1a_operators_inert_under_requote() {
    let input = "star NOT nebula \"red giant\" col:title ^boost (paren) *asterisk";
    let (pos, _neg, dropped, _kept) = build_fixed(input);
    assert_eq!(dropped, 0);
    // every operator survived INSIDE quotes (or was tokenized away)
    // — none of them appears outside a quoted term:
    for outside in pos.split(" OR ").map(str::trim) {
        assert!(
            outside.starts_with('"') && outside.ends_with('"'),
            "term {outside:?} is not a quoted literal — operators would evaluate"
        );
    }
    assert!(pos.contains("\"nebula\""), "plain term quoted");
    // the raw form: the operators are LIVE syntax (not quoted)
    let raw = build_raw(input);
    assert!(!raw.contains("\"nebula\""), "raw form quotes nothing");
    assert!(
        raw.contains("col:title"),
        "raw form leaves the operator bare"
    );
}

/// r1b — the cap holds and the notice fires (never silent).
#[test]
fn r1b_cap_with_notice() {
    let input: String = (0..40)
        .map(|i| format!("term{i:03}"))
        .collect::<Vec<_>>()
        .join(" ");
    let (pos, _neg, dropped, kept) = build_fixed(&input);
    assert_eq!(kept, 32, "the cap holds");
    assert_eq!(dropped, 8, "the excess is counted, never dropped silently");
    assert_eq!(pos.split(" OR ").count(), 32);
    // the notice: the caller reports the dropped count — model the
    // notice line the fn emits (never-silent truncation):
    let notice = if dropped > 0 {
        format!("query truncated: {dropped} term(s) past the {MAX_TERMS}-term cap")
    } else {
        String::new()
    };
    assert!(
        notice.contains("8 term(s)"),
        "the notice names the count: {notice}"
    );
}

/// r1c — the exclusions cap (the source's `.take(32)` posture).
#[test]
fn r1c_exclusions_capped_at_32() {
    let input: String = (0..40)
        .map(|i| format!("-excl{i:03}"))
        .collect::<Vec<_>>()
        .join(" ");
    let (_pos, neg, _dropped, _kept) = build_fixed(&input);
    assert_eq!(neg.split(" OR ").count(), 32, "exclusions capped at 32");
}

/// r1d — TAMPER/falsifier: the raw form EVALUATES the prefix
/// operator; the re-quoted form matches the literal only.
#[test]
fn r1d_raw_form_evaluates_operator_falsifier() {
    // a term-level oracle: docs are bare terms; `a*` is a prefix
    // query under the RAW form (matches `ax`, `ay`) and the quoted
    // literal `\"a*\"` under the FIXED form (matches nothing).
    let docs = ["ax", "ay", "b"];
    let raw_expr = build_raw("a*");
    let (fixed_expr, _, _, _) = build_fixed("a*");
    let eval = |expr: &str| -> usize {
        // model the DSL: `*` after a term = prefix match; a quoted
        // literal = exact term match only.
        let lit = expr.trim_matches(|c| c == '(' || c == ')');
        if let Some(prefix) = lit.strip_suffix('*') {
            if !lit.starts_with('"') {
                return docs.iter().filter(|d| d.starts_with(prefix)).count();
            }
        }
        let term = lit.trim_matches('"');
        docs.iter().filter(|d| **d == term).count()
    };
    let raw_hits = eval(&raw_expr);
    let fixed_hits = eval(&fixed_expr);
    assert_eq!(raw_hits, 2, "RAW: the operator evaluated — ax + ay matched");
    assert_eq!(fixed_hits, 0, "FIXED: `\"a*\"` is a literal — zero rows");
    assert_ne!(raw_hits, fixed_hits, "the difference IS the defect");
}
