//! `unfulfilled_lint_expectations` — the delete-the-dead-expect playbook
//! (issue 270 T-B; the Tier-1 batch verdict C3 routed the code here, NOT
//! the P21 rustc-lint allowlist: the T0 capture + the 2026-12-11
//! regeneration both measure NO MachineApplicable child — the primary
//! span's `suggested_replacement` is null and the children are prose).
//!
//! Reachability law: the fix-compile oracle is plain `cargo check
//! --all-targets --message-format=json` and the lint is ALLOW-by-default,
//! so this diagnostic reaches the playbook only when the crate itself
//! opts in (`#![deny(unfulfilled_lint_expectations)]`, a `#[deny]` above
//! the expect, or `-D warnings` in the caller's RUSTFLAGS — the
//! "lint-denied" posture of the motivating screenshot). Unopted crates
//! never surface it; the playbook is inert there, never a guess.
//!
//! The measured shape (rustc 1.99.0): ONE diagnostic PER unfulfilled
//! lint, primary span = exactly the lint name inside `#[expect(...)]`
//! (the multi-lint attr `#[expect(dead_code, unused_mut)]` emits two
//! diagnostics — one per lint — which the driver's per-line dedupe
//! collapses to one row per iteration; removing one lint per keep and
//! rechecking converges over two iterations). The diagnostic's JSON
//! carries NO lint name — the message is the fixed prose "this lint
//! expectation is unfulfilled" and the primary span's label is null
//! (parse drops unlabeled spans) — so the lint's position is recovered
//! from the oracle's own `rendered` text: the caret underline row, whose
//! pad encodes the 1-based column and whose `^` count the width
//! (`3 | #[expect(dead_code)]` / `  |          ^^^^^^^^^`). Tabs on the
//! line refuse (column math is char-based; a tab makes it unprovable).
//!
//! The fix is the deletion: single-lint attrs lose the whole
//! `#[expect(...)]`; multi-lint attrs lose ONLY the named segment plus
//! one adjacent comma+space. A fulfilled sibling lint stays (the captured
//! e3 shape: `#[expect(dead_code, unused_mut)]` where only `dead_code` is
//! unfulfilled — `unused_mut` still fires and keeps its expectation).
//!
//! The feature-casualty law (the Tier-1 batch's `unused_mut` gate
//! inverted): refuse when the expectation is FEATURE-LOAD-BEARING —
//! a cfg anywhere in (a) the attribute run directly above the expect,
//! (b) a `cfg_attr` wrapper around the expect (the opener text between
//! `#[` and `expect(` is anything but exactly `expect`), or (c) the
//! covered item's own region. The captured e4/e5 shapes: an ungated
//! `#[expect(unused_mut)]` over a body whose mutation lives inside
//! `#[cfg(feature)]` fires unfulfilled ONLY under the feature posture;
//! deleting it there exposes a NEW lint warning in the ungated posture
//! while the compile gate (measured under the feature) stays green —
//! exactly the `fix_verify` P13 casualty class at admission time.
//! `cfg_attr`-set expects ARE reported on 1.99.0 (captured), so the
//! wrapper refusal is load-bearing, not defensive.

use std::path::Path;

use super::{CompileProposer, FixCandidate, cand};
use crate::domains::rustc_errors::diag::RustcErrorDiag;

/// The playbook's own code spelling (a lint name, not an E-code — the
/// conversion-ledger inventory keys on this and never on name prefixes).
pub const UNFULFILLED_LINT_EXPECTATIONS: &str = "unfulfilled_lint_expectations";

/// The fixed diagnostic prose (measured; a changed message is a changed
/// oracle and refuses here).
const MESSAGE_NEEDLE: &str = "this lint expectation is unfulfilled";

/// Delete the unfulfilled lint expectation the diagnostic names.
pub struct LintExpectUnfulfilled;

impl CompileProposer for LintExpectUnfulfilled {
    fn name(&self) -> &'static str {
        "lint-expect-unfulfilled-remove"
    }

    fn code(&self) -> &'static str {
        UNFULFILLED_LINT_EXPECTATIONS
    }

    fn propose(&self, diag: &RustcErrorDiag, file: &Path, source: &str) -> Vec<FixCandidate> {
        if diag.code != self.code() {
            return Vec::new();
        }
        if !diag.message.contains(MESSAGE_NEEDLE) {
            return Vec::new();
        }
        let Some((_pf, line)) = diag.primary.as_ref() else {
            return Vec::new();
        };
        // The lint's char column + width, read off the oracle's rendered
        // caret underline (the FIRST caret row is the primary's).
        let Some(rendered) = diag.rendered.as_deref() else {
            return Vec::new();
        };
        let Some((col0, caret_len)) = caret_underline(rendered) else {
            return Vec::new();
        };
        // Locate the line in the source and map the char range to bytes.
        // Tabs refuse (char columns are unprovable under tab rendering).
        let Some(line_off) = line_byte_offset(source, *line) else {
            return Vec::new();
        };
        let Some(line_text) = source[line_off..].lines().next() else {
            return Vec::new();
        };
        if line_text.contains('\t') {
            return Vec::new();
        }
        let Some((lint_start, lint_end)) = char_range_bytes(line_text, col0, caret_len) else {
            return Vec::new();
        };
        let lint_abs_start = line_off + lint_start;
        let lint_abs_end = line_off + lint_end;
        let Some(lint_text) = source.get(lint_abs_start..lint_abs_end) else {
            return Vec::new();
        };
        if !is_lint_path(lint_text) {
            return Vec::new();
        }
        // Locate the plain `#[expect(...)]` attribute enclosing the lint
        // name. A `cfg_attr` wrapper (anything but exactly `expect`
        // between the opener and the call) refuses here.
        let Some(attr) = enclosing_expect_attr(source, lint_abs_start) else {
            return Vec::new();
        };
        // The casualty law, all three classes at admission time: cfg in
        // the attribute run directly above the expect, a cfg_attr wrapper
        // (refused in `enclosing_expect_attr`), or a cfg anywhere in the
        // covered item's region (unestablishable region refuses).
        if crate::text_scan::attrs_above_contain_cfg(source, attr.bracket_start)
            || covered_item_region_has_cfg(source, attr.bracket_end)
        {
            return Vec::new();
        }
        // Split the attr's segments and find the named lint.
        let segments = match split_segments(source, attr.open_paren + 1, attr.close_paren) {
            Some(segs) => segs,
            None => return Vec::new(),
        };
        let Some(seg) = segments.iter().find(|s| s.text == lint_text) else {
            return Vec::new();
        };
        let (del_start, del_end) = if segments.len() == 1 {
            // Single-lint attr: delete it whole (`#[expect(...)]`).
            (attr.bracket_start, attr.bracket_end + 1)
        } else if let Some(comma) = comma_after(source, seg.end, attr.close_paren) {
            // A later segment exists: delete this segment through its
            // following comma and the separator space.
            let after = source[comma + 1..]
                .chars()
                .take_while(|c| *c == ' ')
                .count();
            (seg.start, comma + 1 + after)
        } else {
            // The last segment: delete back through the preceding comma
            // and separator space.
            let Some(comma) = comma_before(source, attr.open_paren + 1, seg.start) else {
                return Vec::new();
            };
            (comma, seg.end)
        };
        if del_end <= del_start || source.get(del_start..del_end).is_none() {
            return Vec::new();
        }
        vec![cand(
            diag,
            file,
            *line,
            (del_start, del_end),
            String::new(),
            self.name(),
        )]
    }
}

/// A located plain `#[expect(...)]` attribute.
struct ExpectAttr {
    /// Offset of the `#` of `#[expect`.
    bracket_start: usize,
    /// Offset of the `]` closing the attribute.
    bracket_end: usize,
    /// Offset of the `(` after `expect`.
    open_paren: usize,
    /// Offset of the matching `)`.
    close_paren: usize,
}

/// Find the plain `#[expect(` attribute enclosing `at`, scanning back for
/// the LAST `expect(` before it and requiring the opener text between `#[`
/// and `expect` to be EXACTLY `expect` (a `cfg_attr` wrapper refuses —
/// `None`). Paren-matches forward to the call's close, then expects the
/// attribute's `]`.
fn enclosing_expect_attr(source: &str, at: usize) -> Option<ExpectAttr> {
    let head = source.get(..at)?;
    let call = head.rfind("expect(")?;
    let bracket = head[..call].rfind("#[")?;
    // The plain form: `#[` sits IMMEDIATELY before `expect` — anything
    // between (a `cfg_attr(...)` wrapper's arm text) refuses.
    if bracket + 2 != call {
        return None;
    }
    let open_paren = call + "expect(".len() - 1;
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut close_paren = None;
    for (i, b) in bytes[open_paren..].iter().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    close_paren = Some(open_paren + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let close_paren = close_paren?;
    // The attribute's `]` follows the call's `)` directly (whitespace
    // between is tolerated).
    let after = source[close_paren + 1..].trim_start();
    if !after.starts_with(']') {
        return None;
    }
    let bracket_end = close_paren + 1 + (source[close_paren + 1..].len() - after.len());
    Some(ExpectAttr {
        bracket_start: bracket,
        bracket_end,
        open_paren,
        close_paren,
    })
}

/// A trimmed segment of the expect list: a plain lint path.
struct Segment {
    /// Absolute byte range of the UNTRIMMED segment text (the deletion
    /// anchors).
    start: usize,
    end: usize,
    /// The trimmed text (the lint path).
    text: String,
}

/// Split `src[start..end]` (the interior of the expect parens) on
/// top-level commas. Any paren/bracket/quote inside refuses (an unknown
/// shape — reason args, tuple lints); every segment must be a plain lint
/// path or the whole parse refuses.
fn split_segments(source: &str, start: usize, end: usize) -> Option<Vec<Segment>> {
    let interior = source.get(start..end)?;
    let mut out = Vec::new();
    let mut seg_start = 0usize;
    for (i, c) in interior.char_indices() {
        match c {
            '(' | ')' | '[' | ']' | '"' => return None,
            ',' => {
                let raw = &interior[seg_start..i];
                let text = raw.trim();
                if !is_lint_path(text) {
                    return None;
                }
                out.push(Segment {
                    start: start + seg_start,
                    end: start + i,
                    text: text.to_string(),
                });
                seg_start = i + 1;
            }
            _ => {}
        }
    }
    let raw = &interior[seg_start..];
    let text = raw.trim();
    if text.is_empty() && !out.is_empty() {
        // trailing comma form — the tail after the last comma is empty;
        // accept only when nothing precedes (a lone empty interior) is
        // impossible here, so refuse.
        return None;
    }
    if !is_lint_path(text) {
        return None;
    }
    out.push(Segment {
        start: start + seg_start,
        end: start + interior.len(),
        text: text.to_string(),
    });
    Some(out)
}

fn comma_after(source: &str, from: usize, until: usize) -> Option<usize> {
    source[from..until].find(',').map(|rel| from + rel)
}

fn comma_before(source: &str, from: usize, until: usize) -> Option<usize> {
    source[from..until].rfind(',').map(|rel| from + rel)
}

/// Whether the ITEM the attribute sits on carries a cfg anywhere — the
/// covered region from the attribute's `]` forward: skip whitespace and
/// further attribute lines, then to the item's first `{` (brace-matched)
/// or `;`, whichever comes first. Unestablishable bounds refuse (`None` →
/// the caller refuses; the string-literal hazard's failure mode is a
/// wider region or a refusal, never a silent pass).
fn covered_item_region_has_cfg(source: &str, attr_end: usize) -> bool {
    let Some(region) = covered_item_region(source, attr_end) else {
        return true;
    };
    crate::text_scan::region_has_cfg(source, region.0, region.1)
}

/// The covered region as `(start, end)`, or `None` when unestablishable.
fn covered_item_region(source: &str, attr_end: usize) -> Option<(usize, usize)> {
    let rest = source.get(attr_end + 1..)?;
    let mut skip = rest.len() - rest.trim_start().len();
    // Absorb further attribute lines above the item (they belong to the
    // item and are inside the cfg scan's region).
    loop {
        let line_end = rest[skip..].find('\n').map(|p| skip + p)?;
        let line = rest[skip..line_end].trim_start();
        if line.starts_with("#[") {
            skip = line_end + 1;
        } else {
            break;
        }
    }
    let item_at = attr_end + 1 + skip;
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut seen_open = false;
    for (i, b) in bytes[item_at..].iter().enumerate() {
        match b {
            b';' if !seen_open => return Some((attr_end + 1, item_at + i + 1)),
            b'{' => {
                depth += 1;
                seen_open = true;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((attr_end + 1, item_at + i + 1));
                }
            }
            _ => {}
        }
    }
    None // ran off the end without a terminator — refuse
}

/// Parse the FIRST caret underline row of a rendered diagnostic:
/// returns `(0-based char column, caret count)`. The canonical shape is
/// `  |          ^^^^^^^^^` — after the `|`: one separator space, then
/// `(column-1)` pad spaces, then the carets. A row whose post-`|` text is
/// not exactly spaces-then-carets refuses.
fn caret_underline(rendered: &str) -> Option<(usize, usize)> {
    for line in rendered.lines() {
        let Some(bar) = line.find('|') else {
            continue;
        };
        let after = &line[bar + 1..];
        let carets = after.trim_start_matches(' ');
        if carets.is_empty() || !carets.chars().all(|c| c == '^') {
            continue;
        }
        let pad = after.len() - carets.len();
        if pad < 1 {
            continue; // no separator space — not the canonical shape
        }
        return Some((pad - 1, carets.chars().count()));
    }
    None
}

/// The byte offset where the 1-based `line` starts, or `None` past EOF.
fn line_byte_offset(source: &str, line: usize) -> Option<usize> {
    if line <= 1 {
        return Some(0);
    }
    let mut off = 0usize;
    for (i, l) in source.split('\n').enumerate() {
        if i + 1 == line {
            return Some(off);
        }
        off += l.len() + 1;
    }
    None
}

/// Map a 0-based char column + char count on `line_text` to byte offsets.
fn char_range_bytes(line_text: &str, col0: usize, len: usize) -> Option<(usize, usize)> {
    let mut start = None;
    let mut end = None;
    for (i, (bi, _c)) in line_text.char_indices().enumerate() {
        if i == col0 {
            start = Some(bi);
        }
        if i == col0 + len {
            end = Some(bi);
            break;
        }
    }
    let start = start?;
    Some((start, end.unwrap_or(line_text.len())))
}

/// A plain lint path: `ident(::ident)*` (e.g. `dead_code`,
/// `clippy::needless_return`).
fn is_lint_path(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    s.split("::").all(|p| crate::text_scan::is_plain_ident(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::rustc_errors::diag::{Applicability, LabeledSpan, SuggestionSpan};

    const DENY: &str = "#![deny(unfulfilled_lint_expectations)]\n";

    /// Build the diag the way parse + render produce it for a `#[expect]`
    /// on `line`, with the caret under `col` (1-based) of width `width`.
    fn ulfe_diag(line: usize, col: usize, width: usize, src_for_render: &str) -> RustcErrorDiag {
        let src_line = src_for_render
            .split('\n')
            .nth(line - 1)
            .unwrap_or("")
            .to_string();
        let pad = " ".repeat(col - 1);
        let marks = "^".repeat(width);
        let rendered = format!(
            "error: this lint expectation is unfulfilled\n --> src/lib.rs:{line}:{col}\n  |\n{line} | {src_line}\n  | {pad}{marks}\n"
        );
        RustcErrorDiag {
            code: UNFULFILLED_LINT_EXPECTATIONS.to_string(),
            message: MESSAGE_NEEDLE.to_string(),
            primary: Some(("src/lib.rs".to_string(), line)),
            suggestions: Vec::new(),
            labeled_spans: Vec::new(),
            rendered: Some(rendered),
        }
    }

    #[test]
    fn deletes_a_whole_single_lint_attr() {
        let src = format!("{DENY}\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let diag = ulfe_diag(3, 10, 9, &src); // dead_code at col 10, 9 wide
        let out = LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].strategy_id, "lint-expect-unfulfilled-remove");
        let (s, e) = out[0].byte_span;
        assert_eq!(&src[s..e], "#[expect(dead_code)]");
        let spliced = format!("{}{}{}", &src[..s], "", &src[e..]);
        assert!(spliced.contains("\npub fn used()"), "{spliced}");
        assert!(!spliced.contains("#[expect"), "{spliced}");
    }

    #[test]
    fn removes_only_the_first_segment_of_a_multi_lint_attr() {
        let src = format!(
            "{DENY}\n#[expect(dead_code, unused_mut)]\npub fn used() -> i32 {{ let mut q = 1; q += 1; q }}\n"
        );
        let diag = ulfe_diag(3, 10, 9, &src); // dead_code
        let out = LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src);
        assert_eq!(out.len(), 1);
        let (s, e) = out[0].byte_span;
        assert_eq!(&src[s..e], "dead_code, ");
        let spliced = format!("{}{}{}", &src[..s], "", &src[e..]);
        assert!(spliced.contains("#[expect(unused_mut)]"), "{spliced}");
    }

    #[test]
    fn removes_only_the_last_segment_of_a_multi_lint_attr() {
        let src = format!(
            "{DENY}\n#[expect(dead_code, unused_mut)]\npub fn used() -> i32 {{ let mut q = 1; q += 1; q }}\n"
        );
        let diag = ulfe_diag(3, 21, 10, &src); // unused_mut at col 21, 10 wide
        let out = LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src);
        assert_eq!(out.len(), 1);
        let (s, e) = out[0].byte_span;
        assert_eq!(&src[s..e], ", unused_mut");
        let spliced = format!("{}{}{}", &src[..s], "", &src[e..]);
        assert!(spliced.contains("#[expect(dead_code)]"), "{spliced}");
    }

    #[test]
    fn the_fulfilled_sibling_lint_stays() {
        // The captured e3 shape: dead_code unfulfilled, unused_mut
        // fulfilled — the removal anchors ONLY on the caret's lint.
        let src = format!(
            "{DENY}\n#[expect(dead_code, unused_mut)]\npub fn used() -> i32 {{ let mut q = 1; q += 1; q }}\n"
        );
        let out = LintExpectUnfulfilled.propose(
            &ulfe_diag(3, 10, 9, &src),
            Path::new("src/lib.rs"),
            &src,
        );
        assert_eq!(out.len(), 1);
        let spliced = format!(
            "{}{}{}",
            &src[..out[0].byte_span.0],
            "",
            &src[out[0].byte_span.1..]
        );
        assert!(spliced.contains("#[expect(unused_mut)]"));
        assert!(!spliced.contains("dead_code"));
    }

    #[test]
    fn tool_lint_path_form_removes_cleanly() {
        let src =
            format!("{DENY}\n#[expect(clippy::needless_return)]\npub fn used() -> i32 {{ 5 }}\n");
        let diag = ulfe_diag(3, 10, 23, &src); // clippy::needless_return, 23 chars
        let out = LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src);
        assert_eq!(out.len(), 1);
        let (s, e) = out[0].byte_span;
        assert_eq!(&src[s..e], "#[expect(clippy::needless_return)]");
    }

    #[test]
    fn two_feature_set_proof_cfg_attr_wrapper_refuses() {
        // The captured e5 shape: the expect is set through cfg_attr.
        let src = format!(
            "{DENY}\n#[cfg_attr(not(feature = \"extra\"), expect(dead_code))]\npub fn used() -> i32 {{ 5 }}\n"
        );
        let diag = ulfe_diag(3, 33, 9, &src); // dead_code inside the cfg_attr
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn two_feature_set_proof_cfg_above_attr_refuses_and_flips() {
        let gated = format!(
            "{DENY}#[cfg(feature = \"x\")]\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n"
        );
        let diag = ulfe_diag(4, 10, 9, &gated);
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &gated),
            []
        );
        // Flip arm: same shape, no cfg — proposes.
        let ungated = format!("{DENY}\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let diag2 = ulfe_diag(3, 10, 9, &ungated);
        assert_eq!(
            LintExpectUnfulfilled
                .propose(&diag2, Path::new("src/lib.rs"), &ungated)
                .len(),
            1
        );
    }

    #[test]
    fn two_feature_set_proof_cfg_inside_item_refuses_and_flips() {
        // The captured e4 casualty: the lint fires only under the feature
        // posture; deleting the expect there exposes a new warning in the
        // ungated posture while this posture's gate stays green.
        let gated = format!(
            "{DENY}\n#[expect(unused_mut)]\npub fn f() -> i32 {{\n    let mut y = 2;\n    #[cfg(feature = \"extra\")]\n    {{\n        y += 1;\n    }}\n    y\n}}\n"
        );
        let diag = ulfe_diag(3, 10, 10, &gated); // unused_mut at col 10
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &gated),
            []
        );
        // Flip arm: the identical item minus the cfg proposes.
        let ungated = format!(
            "{DENY}\n#[expect(unused_mut)]\npub fn f() -> i32 {{\n    let mut y = 2;\n    y\n}}\n"
        );
        // NOTE: under the ungated source the lint WOULD fire (y never
        // mutated), so no unfulfilled diagnostic exists there — the flip
        // arm proves the REFUSAL comes from the cfg scan, not the shape:
        // an ungated source whose lint stays silent (a mutated binding)
        // proposes.
        let ungated_silent = format!(
            "{DENY}\n#[expect(unused_mut)]\npub fn f() -> i32 {{\n    let mut y = 2;\n    y += 1;\n    y\n}}\n"
        );
        let diag2 = ulfe_diag(3, 10, 10, &ungated_silent);
        let out = LintExpectUnfulfilled.propose(&diag2, Path::new("src/lib.rs"), &ungated_silent);
        assert_eq!(out.len(), 1, "ungated silent twin must propose");
        let (s, e) = out[0].byte_span;
        assert_eq!(&ungated_silent[s..e], "#[expect(unused_mut)]");
    }

    #[test]
    fn tabs_on_the_line_refuse() {
        let src = format!("{DENY}\n#[expect(dead_code)]\t\npub fn used() -> i32 {{ 1 }}\n");
        let diag = ulfe_diag(3, 10, 9, &src);
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn no_rendered_refuses() {
        let src = format!("{DENY}\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let mut diag = ulfe_diag(3, 10, 9, &src);
        diag.rendered = None;
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn caret_text_not_a_lint_path_refuses() {
        // The caret points at prose, not a lint segment.
        let src =
            format!("{DENY}\n// dead_code\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let diag = ulfe_diag(3, 4, 9, &src); // points at "dead_code" in the comment line
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn foreign_codes_and_wrong_messages_refuse() {
        let src = format!("{DENY}\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let mut diag = ulfe_diag(3, 10, 9, &src);
        diag.code = "E0425".to_string();
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
        diag.code = UNFULFILLED_LINT_EXPECTATIONS.to_string();
        diag.message = "something else entirely".to_string();
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn reason_style_segments_refuse() {
        // `reason = "..."` inside the attr is an unknown shape.
        let src = format!(
            "{DENY}\n#[expect(dead_code, reason = \"todo\")]\npub fn used() -> i32 {{ 1 }}\n"
        );
        let diag = ulfe_diag(3, 10, 9, &src);
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn line_out_of_range_refuses() {
        let src = format!("{DENY}\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let diag = ulfe_diag(99, 10, 9, &src);
        assert_eq!(
            LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src),
            []
        );
    }

    #[test]
    fn the_primary_caret_row_is_taken_not_the_notes() {
        // A rendered carrying the note's SECOND underline (the deny site)
        // must anchor on the FIRST (primary) row.
        let src = format!("{DENY}\n#[expect(dead_code)]\npub fn used() -> i32 {{ 1 }}\n");
        let mut rendered = String::from(
            "error: this lint expectation is unfulfilled\n --> src/lib.rs:3:10\n  |\n3 | #[expect(dead_code)]\n  |          ^^^^^^^^^\n  |\nnote: the lint level is defined here\n --> src/lib.rs:1:9\n  |\n1 | #![deny(unfulfilled_lint_expectations)]\n  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\n\n",
        );
        let _ = &mut rendered;
        let mut diag = ulfe_diag(3, 10, 9, &src);
        diag.rendered = Some(rendered.clone());
        let out = LintExpectUnfulfilled.propose(&diag, Path::new("src/lib.rs"), &src);
        assert_eq!(out.len(), 1);
        let (s, e) = out[0].byte_span;
        assert_eq!(&src[s..e], "#[expect(dead_code)]");
    }

    // Silence the unused-import lint for the Applicability/SuggestionSpan
    // imports the diag builder does not exercise.
    #[allow(dead_code)]
    fn _imports_kept(
        a: Applicability,
        s: SuggestionSpan,
        l: LabeledSpan,
    ) -> (Applicability, SuggestionSpan, LabeledSpan) {
        (a, s, l)
    }
}
