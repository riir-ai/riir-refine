//! E0425 — cannot find name — the single-candidate rename playbook
//! (issue 270 T-A).
//!
//! The measured shape (capture 2026-12-11, rustc 1.99.0, `cargo check
//! --all-targets --message-format=json` — the fix-compile oracle's exact
//! posture; the bench-169 miss intake had rotted off every box, so the
//! census was regenerated — the record lives in `.issues/270`): rustc
//! hangs the typo suggestions off `help:` children whose spans are
//! IDENTICAL to the diagnostic's primary span (the unresolved name
//! itself), with `suggested_replacement` = the candidate and
//! applicability [`MaybeIncorrect`](Applicability::MaybeIncorrect) — cargo
//! fix declines them, so every rename here is net-new coverage
//! (`is_uncontested()` reads an empty `machine_applicable()` and agrees).
//! Note the parser keeps only LABELED top-level spans, and the E0425
//! primary span's label is null on 1.99.0 — so the typo's byte range is
//! taken from the suggestion span, never from `labeled_spans`.
//!
//! rustc's similar-name engine already does the ranking: with two similar
//! names in scope (`alpha`/`alphas` for the typo `alphaa`) it emits
//! exactly ONE suggestion — "exactly one candidate exists" is read off
//! the ORACLE, never self-ranked here.
//!
//! The fix is the rename: replace the typo'd name with rustc's candidate.
//! The driver rechecks every candidate, so a semantically wrong rename
//! costs one reverted attempt — the template's job is the feature law,
//! not compilation:
//!
//! **The feature-combination law (issue 270's verdict requirement): the
//! candidate must resolve under EVERY feature combination of the owning
//! crate — else refuse.** The bounded textual approximation (the
//! [`crate::text_scan`] doctrine — conservative, errs toward refusal):
//!
//! - The candidate's definition is located first — the oracle's own
//!   labeled span (`similarly named function \`food\` defined here`,
//!   byte-range = the name inside the definition) when rustc provides it
//!   (item candidates), a bounded decl/binding scan otherwise (local
//!   candidates, which carry no label span).
//! - LOCAL candidates: any cfg occurrence anywhere in the enclosing fn
//!   body refuses (a `#[cfg]`-stripped `let` inside the body is exactly
//!   the captured casualty shape a5: `#[cfg(not(feature))] let special
//!   = 10; let _ = specail;` suggests `special`, which does not exist
//!   under the feature posture).
//! - ITEM candidates: cfg in the attribute run directly above the
//!   definition refuses (the captured casualty shape a6:
//!   `#[cfg(not(feature))] pub fn cleanup` suggests `cleanup`). A cfg
//!   elsewhere in the file does not strip THIS item and is not
//!   consulted; the named blind spot is a cross-module feature-scoped
//!   re-binding (a gated `use` importing a DIFFERENT `name`) —
//!   textually invisible from the handed source.
//! - A definition that cannot be established at all (no label span, no
//!   in-fn binding, multiple textual decl matches) refuses.
//!
//! Refusal is admission-time (refuse, never apply-then-audit) and the
//! two-feature-set proof-tests below plant the casualty shapes and flip
//! them — removing the cfg from the same source MUST move the proposal
//! from empty to one candidate, so the refusal fails visibly if the
//! check is removed.
//!
//! Scope guard: the RENAME class only. rustc's other E0425 suggestion
//! classes — `consider importing` (an insert at bytes 0..0) and the
//! module-candidate phrasing — change module structure and stay misses.

use std::path::Path;

use super::{CompileProposer, FixCandidate, cand};
use crate::domains::rustc_errors::diag::RustcErrorDiag;

/// The rename-class suggestion messages all end "with a similar name
/// exists" (`a function/variable/constant/struct/... with a similar name
/// exists`). Import and module-candidate classes phrase differently.
const RENAME_MSG_NEEDLE: &str = "with a similar name exists";

/// `typo` → `candidate`: replace the unresolved name with rustc's own
/// single similar-name candidate, when the candidate provably resolves
/// under every feature combination (see the module docs).
pub struct E0425SimilarName;

impl CompileProposer for E0425SimilarName {
    fn name(&self) -> &'static str {
        "e0425-similar-name-rename"
    }

    fn code(&self) -> &'static str {
        "E0425"
    }

    fn propose(&self, diag: &RustcErrorDiag, file: &Path, source: &str) -> Vec<FixCandidate> {
        if diag.code != self.code() {
            return Vec::new();
        }
        let Some((pf, _)) = diag.primary.as_ref() else {
            return Vec::new();
        };
        // Exactly one rename-class suggestion spanning byte offsets — its
        // span IS the typo (measured identical to the diagnostic's primary
        // span). Two or more candidates: refuse, never rank.
        let mut candidates = diag.suggestions.iter().filter(|s| {
            s.file == *pf
                && s.message.contains(RENAME_MSG_NEEDLE)
                && s.byte_start.is_some()
                && s.byte_end.is_some()
                && s.applicability
                    != crate::domains::rustc_errors::diag::Applicability::HasPlaceholders
                && crate::text_scan::is_plain_ident(&s.replacement)
        });
        let Some(first) = candidates.next() else {
            return Vec::new();
        };
        if candidates.next().is_some() {
            return Vec::new();
        }
        let (bs, be) = (first.byte_start.unwrap_or(0), first.byte_end.unwrap_or(0));
        let Some(typo) = source.get(bs..be) else {
            return Vec::new(); // stale offsets / drift
        };
        let replacement = first.replacement.as_str();
        if !crate::text_scan::is_plain_ident(typo)
            || typo == replacement
            // The span↔message pin: the diagnostic names the typo'd ident
            // itself — a drifted span reads some OTHER text and refuses.
            || !diag.message.contains(&format!("`{typo}`"))
        {
            return Vec::new();
        }
        let is_local = first.message.contains("a local variable");
        // Item candidates: the oracle's own definition-label span
        // ("similarly named X `name` defined here", byte range = the name
        // inside the definition) — present only when the text at the range
        // IS the candidate (drift declines it to the decl scan).
        let oracle_def = diag.labeled_spans.iter().find_map(|ls| {
            if ls.file == *pf
                && !ls.is_primary
                && ls.label.contains("defined here")
                && source.get(ls.byte_start..ls.byte_end) == Some(replacement)
            {
                Some(ls.byte_start)
            } else {
                None
            }
        });
        if !self.definition_resolves_everywhere(replacement, is_local, bs, source, oracle_def) {
            return Vec::new();
        }
        vec![cand(
            diag,
            file,
            first.line_start,
            (bs, be),
            replacement.to_string(),
            self.name(),
        )]
    }
}

impl E0425SimilarName {
    /// `true` when the candidate's definition is provably ungated. The
    /// local path scans the use's enclosing fn (a cfg ANYWHERE in the body
    /// refuses); the item path prefers the oracle's definition-label span,
    /// falling back to a bounded whole-file decl scan (multiple matches
    /// refuse).
    fn definition_resolves_everywhere(
        &self,
        name: &str,
        is_local: bool,
        use_at: usize,
        source: &str,
        oracle_def: Option<usize>,
    ) -> bool {
        if is_local {
            let Some((fn_kw, _body_start, body_end)) =
                crate::text_scan::enclosing_fn_body(source, use_at)
            else {
                return false;
            };
            if crate::text_scan::region_has_cfg(source, fn_kw, body_end) {
                return false;
            }
            return binding_declared_in(name, source, fn_kw, body_end);
        }
        // Item path: the oracle's definition offset when present — its
        // attribute run must carry no cfg (the captured casualty shape
        // a6). Without it, the bounded decl scan locates the definition;
        // multiple matches refuse.
        match oracle_def {
            Some(def_at) => !crate::text_scan::attrs_above_contain_cfg(source, def_at),
            None => {
                let matches = decl_offsets(name, source);
                if matches.len() != 1 {
                    return false;
                }
                !crate::text_scan::attrs_above_contain_cfg(source, matches[0])
            }
        }
    }
}

/// `true` when `name` is declared as a plausible binding within
/// `src[start..end]` — `let name`, `let mut name`, a `name:` parameter,
/// or a nested item decl. Word-boundary checked on both sides. False
/// positives (a struct-literal field) are posture-invariant when the
/// region carries no cfg — the compile recheck owns compilation — so the
/// gate stays conservative only in the refuse direction.
fn binding_declared_in(name: &str, src: &str, start: usize, end: usize) -> bool {
    let Some(region) = src.get(start..end) else {
        return false;
    };
    let before_ok = |pos: usize| {
        src[..pos]
            .chars()
            .next_back()
            .map_or(true, |c| !(c.is_alphanumeric() || c == '_'))
    };
    let after_ok = |pos: usize| {
        src.get(pos..pos + 1).map_or(true, |c| {
            let ch = c.chars().next();
            !ch.is_some_and(|x| x.is_alphanumeric() || x == '_')
        })
    };
    for prefix in [
        "let mut ", "let ", "fn ", "const ", "static ", "struct ", "enum ", "type ",
    ] {
        let needle = format!("{prefix}{name}");
        let mut from = 0usize;
        while let Some(rel) = region[from..].find(&needle) {
            let abs = start + from + rel;
            if before_ok(abs) && after_ok(abs + needle.len()) {
                return true;
            }
            from += rel + 1;
        }
    }
    // Parameter binding: `name:` preceded by a non-ident char.
    let param = format!("{name}:");
    let mut from = 0usize;
    while let Some(rel) = region[from..].find(&param) {
        let abs = start + from + rel;
        if before_ok(abs) {
            return true;
        }
        from += rel + 1;
    }
    false
}

/// Whole-file declaration offsets for `name` — the item forms only (`fn`,
/// `const`, `static`, `struct`, `enum`, `type`, `mod`, `trait`), returned
/// as the offset of the NAME inside the decl. Used when the oracle's
/// definition label span is absent; multiple matches refuse upstream (a
/// free fn and a same-named method in one file is legal, so a unique
/// match is the only trustworthy shape).
fn decl_offsets(name: &str, src: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for prefix in [
        "fn ", "const ", "static ", "struct ", "enum ", "type ", "mod ", "trait ",
    ] {
        let needle = format!("{prefix}{name}");
        let mut from = 0usize;
        while let Some(rel) = src[from..].find(&needle) {
            let abs = from + rel;
            let before_ok = abs == 0
                || src[..abs]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
            if before_ok {
                out.push(abs + prefix.len());
            }
            from += rel + 1;
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::rustc_errors::diag::{Applicability, LabeledSpan, SuggestionSpan};

    /// An E0425 diag shaped exactly as `parse_error_diags` builds it from
    /// the captured JSON: NO labeled primary span (the typo's label is
    /// null — parse drops it), the rename suggestion carrying the typo's
    /// byte range, the definition label span present for items.
    fn item_diag(typo_at: usize, name_len: usize) -> RustcErrorDiag {
        RustcErrorDiag {
            code: "E0425".to_string(),
            message: "cannot find function `fod` in this scope".to_string(),
            primary: Some(("src/lib.rs".to_string(), 2)),
            suggestions: vec![SuggestionSpan {
                file: "src/lib.rs".to_string(),
                line_start: 2,
                byte_start: Some(typo_at),
                byte_end: Some(typo_at + name_len),
                replacement: "food".to_string(),
                applicability: Applicability::MaybeIncorrect,
                message: "a function with a similar name exists".to_string(),
            }],
            labeled_spans: vec![LabeledSpan {
                file: "src/lib.rs".to_string(),
                line_start: 1,
                is_primary: false,
                byte_start: 7,
                byte_end: 11,
                label: "similarly named function `food` defined here".to_string(),
            }],
            rendered: None,
        }
    }

    const CLEAN_FN_SRC: &str = "pub fn food() -> i32 { 1 }\npub fn probe() -> i32 { fod() }\n";

    fn local_diag(src: &str, typo: &str, repl: &str) -> RustcErrorDiag {
        let at = src.find(typo).unwrap();
        RustcErrorDiag {
            code: "E0425".to_string(),
            message: format!("cannot find value `{typo}` in this scope"),
            primary: Some(("src/lib.rs".to_string(), 3)),
            suggestions: vec![SuggestionSpan {
                file: "src/lib.rs".to_string(),
                line_start: 3,
                byte_start: Some(at),
                byte_end: Some(at + typo.len()),
                replacement: repl.to_string(),
                applicability: Applicability::MaybeIncorrect,
                message: "a local variable with a similar name exists".to_string(),
            }],
            labeled_spans: Vec::new(),
            rendered: None,
        }
    }

    #[test]
    fn renames_the_single_item_candidate() {
        let at = CLEAN_FN_SRC.find("fod").unwrap();
        let out =
            E0425SimilarName.propose(&item_diag(at, 3), Path::new("src/lib.rs"), CLEAN_FN_SRC);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].strategy_id, "e0425-similar-name-rename");
        assert_eq!(out[0].byte_span, (at, at + 3));
        assert_eq!(out[0].replacement, "food");
        let spliced = format!(
            "{}{}{}",
            &CLEAN_FN_SRC[..at],
            "food",
            &CLEAN_FN_SRC[at + 3..]
        );
        assert!(spliced.contains("{ food() }"), "{spliced}");
    }

    #[test]
    fn renames_the_single_local_candidate_when_the_fn_is_cfg_free() {
        let src = "pub fn probe() -> i32 {\n    let count = 3;\n    let _ = coutn;\n    count\n}\n";
        let out = E0425SimilarName.propose(
            &local_diag(src, "coutn", "count"),
            Path::new("src/lib.rs"),
            src,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].replacement, "count");
    }

    #[test]
    fn local_via_a_fn_parameter_binding_proposes() {
        let src = "pub fn probe(count: i32) -> i32 {\n    let _ = coutn;\n    count\n}\n";
        let out = E0425SimilarName.propose(
            &local_diag(src, "coutn", "count"),
            Path::new("src/lib.rs"),
            src,
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].replacement, "count");
    }

    #[test]
    fn refuses_more_than_one_candidate() {
        let at = CLEAN_FN_SRC.find("fod").unwrap();
        let mut diag = item_diag(at, 3);
        diag.suggestions.push(SuggestionSpan {
            file: "src/lib.rs".to_string(),
            line_start: 2,
            byte_start: Some(at),
            byte_end: Some(at + 3),
            replacement: "food2".to_string(),
            applicability: Applicability::MaybeIncorrect,
            message: "a function with a similar name exists".to_string(),
        });
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), CLEAN_FN_SRC),
            []
        );
    }

    #[test]
    fn refuses_import_and_module_candidate_classes() {
        let at = CLEAN_FN_SRC.find("fod").unwrap();
        let mut diag = item_diag(at, 3);
        diag.suggestions.clear();
        diag.suggestions.push(SuggestionSpan {
            file: "src/lib.rs".to_string(),
            line_start: 1,
            byte_start: Some(0),
            byte_end: Some(0),
            replacement: "use crate::inner::food;\n\n".to_string(),
            applicability: Applicability::MaybeIncorrect,
            message: "consider importing this function".to_string(),
        });
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), CLEAN_FN_SRC),
            []
        );
    }

    #[test]
    fn two_feature_set_proof_gated_local_refuses_flips_when_ungated() {
        // The captured casualty shape a5: the candidate binding sits under
        // a cfg inside the fn body.
        let gated = "pub fn probe() -> i32 {\n    #[cfg(not(feature = \"extra\"))]\n    let special = 10;\n    let _ = specail;\n    0\n}\n";
        assert_eq!(
            E0425SimilarName.propose(
                &local_diag(gated, "specail", "special"),
                Path::new("src/lib.rs"),
                gated
            ),
            [],
            "gated posture must refuse"
        );
        // The flip arm: the identical shape minus the cfg proposes —
        // removing the gate check reds this arm.
        let ungated =
            "pub fn probe() -> i32 {\n    let special = 10;\n    let _ = specail;\n    0\n}\n";
        let out = E0425SimilarName.propose(
            &local_diag(ungated, "specail", "special"),
            Path::new("src/lib.rs"),
            ungated,
        );
        assert_eq!(out.len(), 1, "ungated twin must propose");
        assert_eq!(out[0].replacement, "special");
    }

    #[test]
    fn two_feature_set_proof_gated_item_refuses_flips_when_ungated() {
        // The captured casualty shape a6: the candidate item's own
        // attribute run carries the cfg. No definition-label span on the
        // diag — the fallback decl scan locates it, exercising that path.
        let gated = "#[cfg(not(feature = \"simd\"))]\npub fn cleanup() -> i32 { 3 }\npub fn probe() -> i32 { cleaup() }\n";
        let at = gated.find("cleaup").unwrap();
        let mut diag = item_diag(at, 6);
        diag.message = "cannot find function `cleaup` in this scope".to_string();
        diag.suggestions[0].replacement = "cleanup".to_string();
        diag.suggestions[0].message = "a function with a similar name exists".to_string();
        diag.labeled_spans.clear();
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), gated),
            []
        );
        // Flip arm.
        let ungated = "pub fn cleanup() -> i32 { 3 }\npub fn probe() -> i32 { cleaup() }\n";
        let at2 = ungated.find("cleaup").unwrap();
        let mut diag2 = item_diag(at2, 6);
        diag2.message = "cannot find function `cleaup` in this scope".to_string();
        diag2.suggestions[0].replacement = "cleanup".to_string();
        diag2.labeled_spans.clear();
        let out = E0425SimilarName.propose(&diag2, Path::new("src/lib.rs"), ungated);
        assert_eq!(out.len(), 1, "ungated twin must propose");
        assert_eq!(out[0].replacement, "cleanup");
    }

    #[test]
    fn drift_between_span_and_message_refuses() {
        // The span bytes read `ood` (a valid ident) but the diagnostic
        // names `fod` — the span↔message pin refuses.
        let drifted = CLEAN_FN_SRC.replace("fod()", "food()");
        let at = CLEAN_FN_SRC.find("fod").unwrap(); // stale offsets
        let diag = item_diag(at, 3);
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), &drifted),
            []
        );
    }

    #[test]
    fn refuses_when_no_definition_is_establishable() {
        // The candidate appears NOWHERE as a decl in the source and the
        // diag carries no definition-label span.
        let src = "pub fn probe() -> i32 { fod() }\n";
        let at = src.find("fod").unwrap();
        let mut diag = item_diag(at, 3);
        diag.message = "cannot find function `fod` in this scope".to_string();
        diag.labeled_spans.clear();
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), src),
            []
        );
    }

    #[test]
    fn ambiguous_fallback_decl_scan_refuses() {
        // Two same-name decls (a free fn + a method) — the fallback scan
        // finds both and refuses (the oracle label is absent).
        let src = "pub fn food() -> i32 { 1 }\nstruct W;\nimpl W { pub fn food(&self) -> i32 { 2 } }\npub fn probe() -> i32 { fod() }\n";
        let at = src.find("fod").unwrap();
        let mut diag = item_diag(at, 3);
        diag.labeled_spans.clear();
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), src),
            []
        );
    }

    #[test]
    fn refuses_foreign_codes_and_missing_suggestions() {
        let at = CLEAN_FN_SRC.find("fod").unwrap();
        let mut diag = item_diag(at, 3);
        diag.code = "E0502".to_string();
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), CLEAN_FN_SRC),
            []
        );
        // No rename-class suggestion at all (the zzz shape).
        diag.code = "E0425".to_string();
        diag.suggestions.clear();
        assert_eq!(
            E0425SimilarName.propose(&diag, Path::new("src/lib.rs"), CLEAN_FN_SRC),
            []
        );
    }
}
