//! `clippy::needless_raw_string_hashes` — reduce the hash count around a
//! raw string literal to the minimum its content requires (the
//! post-mining-intake solo lane, the intake row 2026-12-12 zed-f7fe10d0 —
//! the two `r#"…"#` spellings in sec `entries_04` that our own gate postures
//! flagged were the specimens; the manual heal landed the same day, this
//! rule closes the GAP for future sweeps).
//!
//! ## The firing surface (probe-pinned on the INSTALLED driver, clippy 1.99)
//!
//! The intake's sketch ("reduce iff the content holds no `"``"``"`) was
//! UNDER-inclusive — the measured surface (temp-crate probe, 2026-12-12)
//! is the exact quote-run fold, ported VERBATIM from upstream
//! (`rust-lang/rust-clippy` `clippy_lints/src/raw_strings.rs`, the
//! `map_clone`/`manual_range_patterns` algorithm-port precedent):
//!
//! - `req` = max over the content of `1 + (run of `#` immediately after
//!   each `"`)`, or 0 when the content holds no `"` at all.
//! - fire iff `req < max` (`max` = the literal's own hash count).
//! - suggestion = remove `max - req` hashes from BOTH sides (`req == 0`
//!   removes all — the `entries_04` class).
//!
//! Measured arms (all `-W clippy::needless_raw_string_hashes`):
//! `r#"plain"#` → `r"plain"` · `r##"hello"##` → `r"hello"` ·
//! `r###"world"###` → `r"world"` · `br#"bytes"#` → `br"bytes"` ·
//! `r##"say "hi" now"##` → `r#"say "hi" now"#` · `r###"x "# y"###` →
//! `r##"x "# y"##`. SILENT: `r#"say "hi" now"#` (already minimal) and
//! `r##"x "# y"##` (the reduction WOULD re-terminate — the fold's
//! defensive break at `req == max`).
//!
//! ## Why the rewrite is value-identity (the FIXABLE bar)
//!
//! A raw string's content is verbatim source (no escape processing), so
//! re-spelling only the delimiters keeps the VALUE byte-identical: the
//! new terminator `"#…#` (`req` hashes) is not reachable inside the
//! content by the fold's own definition (any `"`-run in content computes
//! `1 + run ≤ req`, equality = the defensive break = silence), and the
//! boundary case is sound — a content-TRAILING `"` is followed by the
//! new closing quote (not a `#`), so the parse re-terminates at the
//! intended delimiter with the content intact (`r##"x ""##` →
//! `r#"x ""#`, both `x "`, fixture-pinned).
//!
//! ## Group + gating
//!
//! Pedantic at the pinned driver (probed: `-W clippy::pedantic` fires it,
//! plain clippy is silent — the corpus gate postures that arm pedantic are
//! where it surfaces). Upstream's own suggestion is `MachineApplicable`.
//! Upstream carries the `allow-one-hash-in-raw-strings` config floor
//! (`req.max(1)`) — the installed 1.99 default posture does not floor
//! (the 1→0 arm fired, measured), so this proposer mirrors the default;
//! a consumer's clippy.toml that enables the config silences upstream's
//! 1→0 arm while ours still fires — the documented divergence, the
//! compile gate cannot arbitrate config.
//!
//! ## Guards (the bounded fix-space)
//!
//! - N == 0 (a bare `r"…"` — no hashes to remove) skips: that is
//!   `needless_raw_strings`' (restriction-group) territory, not this lint.
//! - Non-raw strings (`"…"`, `b"…"`, `c"…"`) skip — no raw spelling to
//!   shrink.
//! - The prefix must agree with the literal kind (`Lit::Str` ↔ `r`,
//!   `Lit::ByteStr` ↔ `br`, `Lit::CStr` ↔ `cr`) and the spelling must
//!   parse exactly (`prefix + #^N + " + content + " + #^N`) — anything
//!   else skips (defensive; the span text is the authority).
//! - The fold's defensive break pins `req == max` → `req < max` false →
//!   silent (upstream-exact).
//! - Attribute (`#[doc = r#"…"#]`) literals remain OUT of scope — the
//!   documented divergence (upstream's token pass covers those too).
//! - Macro-body literals ARE covered (the 12-17 `entries_15` measured miss:
//!   `syn::visit` does not descend into macro-argument token streams, so
//!   `vec![Row { f: r#"…"# }]`'s literals were invisible to the
//!   `ExprLit` visitor and the fix lane emitted zero edits on any
//!   macro-wrapped site — the intake's retrieval hypothesis was the
//!   symptom, the visitor scope the cause). The walk is token-level over
//!   each `syn::Macro`'s tokens (recursive into Groups), the byte-span
//!   slice the spelling authority, the SAME fold and refusals. The
//!   spelling-observable macros skip — `stringify!` captures the
//!   literal's source spelling, `paste!` builds identifiers from token
//!   text, `quote!`/`quote_spanned!` reproduce the token stream — a guard
//!   upstream lacks, so this surface is strictly narrower than
//!   upstream's fires-everywhere pass.
//! - Upstream also fires the `FormatArgs` implicit-args arm (`check_expr`'s
//!   `ExprKind::FormatArgs` leg) — out of scope with the same note.
//! - The born-lint axis is EMPTY: no corpus rule rewrites anything INTO a
//!   raw string (the `needless_option_as_deref` born-lint note's shape).

use super::{SourceEdit, edit, src};
use syn::visit::Visit;
use syn::{ExprLit, File, Lit};

/// Collect the lint's edits against the original source. Empty = no match.
pub(crate) fn collect_edits(source: &str, file: &File) -> Vec<SourceEdit> {
    let mut v = Collector {
        source,
        edits: Vec::new(),
    };
    v.visit_file(file);
    v.edits
}

struct Collector<'a> {
    source: &'a str,
    edits: Vec<SourceEdit>,
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_expr_lit(&mut self, e: &'ast ExprLit) {
        syn::visit::visit_expr_lit(self, e);
        let prefix = match &e.lit {
            Lit::Str(_) => "r",
            Lit::ByteStr(_) => "br",
            Lit::CStr(_) => "cr",
            _ => return,
        };
        let Some(text) = src(self.source, e) else {
            return;
        };
        let Some(rewritten) = reduce_hashes(prefix, &text) else {
            return;
        };
        self.edits.push(edit(e, rewritten));
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if spelling_observable_macro(&mac.path) {
            return;
        }
        walk_macro_tokens(&mac.tokens, self.source, &mut self.edits);
    }
}

/// The macros whose OBSERVABLE behavior keys on the literal's source
/// spelling (not its value) — the hash reduction would change what they
/// produce, so their args stay untouched. Last-segment match (the
/// `doc_sections` panic-family precedent — `::paste::paste!` matches).
fn spelling_observable_macro(path: &syn::Path) -> bool {
    path.segments.last().is_some_and(|s| {
        matches!(
            s.ident.to_string().as_str(),
            "stringify" | "paste" | "quote" | "quote_spanned"
        )
    })
}

/// Fold every raw-string literal token inside a macro's argument tokens.
/// `syn::visit` stops at macro boundaries (the `entries_15` blindness), so
/// this is the only path that sees them; the byte-span slice of each
/// literal token IS its spelling (the same authority the AST arm uses).
fn walk_macro_tokens(tokens: &proc_macro2::TokenStream, source: &str, edits: &mut Vec<SourceEdit>) {
    for tt in tokens.clone() {
        match tt {
            proc_macro2::TokenTree::Literal(lit) => {
                let range = lit.span().byte_range();
                let Some(text) = source.get(range.clone()) else {
                    continue;
                };
                let prefix = raw_prefix(text);
                let Some(rewritten) = prefix.and_then(|p| reduce_hashes(p, text)) else {
                    continue;
                };
                edits.push(SourceEdit {
                    start: range.start,
                    end: range.end,
                    replacement: rewritten,
                });
            }
            proc_macro2::TokenTree::Group(g) => {
                walk_macro_tokens(&g.stream(), source, edits);
            }
            _ => {}
        }
    }
}

/// The raw-string prefix of a source-sliced literal spelling, `None` for
/// every non-raw literal (`needless_raw_strings`' territory and the
/// normal-string majority). The caller's hash-presence check rides the
/// fold's own shape verification.
fn raw_prefix(text: &str) -> Option<&str> {
    for p in ["br", "cr", "r"] {
        if text.starts_with(p) && text[p.len()..].starts_with('#') {
            return Some(p);
        }
    }
    None
}

/// The upstream fold, ported verbatim (`raw_strings.rs::check_raw_string`):
/// `req` = max over content of `1 + (#-run after each quote)`, 0 when no
/// quotes; the defensive break pins `req` at `max` (the content would
/// re-terminate — reduction refused).
fn required_hashes(content: &str, max: u8) -> u8 {
    let mut following_quote = false;
    let mut req: u8 = 0;
    let mut acc: u8 = 0;
    // The trailing sentinel closes a quote-run that reaches the content's
    // end (upstream chains `once(&0)` for exactly this).
    for &b in content.as_bytes().iter().chain(std::iter::once(&0u8)) {
        match b {
            b'"' if !following_quote => {
                following_quote = true;
                req = 1;
            }
            b'#' => req = req.saturating_add(u8::from(following_quote)),
            _ => {
                if following_quote {
                    following_quote = false;
                    if req == max {
                        return max;
                    }
                    acc = acc.max(req);
                }
            }
        }
    }
    acc
}

/// Parse the literal's source spelling (`prefix + #^N + "content" + #^N`)
/// and return the reduced spelling when the content needs fewer hashes.
/// `None` = refuse (not the raw form, no hashes, or already minimal).
fn reduce_hashes(prefix: &str, text: &str) -> Option<String> {
    let rest = text.strip_prefix(prefix)?;
    let n = rest.bytes().take_while(|b| *b == b'#').count();
    if n == 0 {
        return None; // no hashes — needless_raw_strings' territory
    }
    let n_usize = n;
    // The closing side: `" + #^N` exactly at the end; the content is the
    // verbatim byte slice between the quotes.
    let content_end = text.len().checked_sub(n_usize + 1)?;
    if !text.is_char_boundary(content_end) || text.as_bytes()[content_end] != b'"' {
        return None;
    }
    if text.len() - content_end - 1 != n_usize
        || !text[content_end + 1..].bytes().all(|b| b == b'#')
    {
        return None;
    }
    let open = prefix.len() + n_usize;
    if open >= content_end || text.as_bytes()[prefix.len() + n_usize] != b'"' {
        return None;
    }
    let content = &text[open + 1..content_end];
    let max = u8::try_from(n).ok()?;
    let req = required_hashes(content, max);
    if req >= max {
        return None;
    }
    let hashes = "#".repeat(usize::from(req));
    Some(format!("{prefix}{hashes}\"{content}\"{hashes}"))
}

#[cfg(test)]
mod tests {
    fn fix(code: &str) -> Option<String> {
        super::super::propose_fix("needless_raw_string_hashes", code)
    }

    /// NOTE: fixtures are fn-wrapped (a bare top-level `let` is not a valid
    /// Rust FILE and `syn::parse_file` would refuse it), and every raw
    /// string token below is hash-minimal or hash-justified — our own gate
    /// postures arm pedantic and would flag needless hashes in these tests
    /// (the `entries_04` class this rule exists for).
    #[test]
    fn fires_and_drops_all_hashes_when_content_has_no_quotes() {
        // The entries_04 class: 1 hash → 0 (the measured upstream arm).
        assert_eq!(
            fix("fn f() -> &'static str { r#\"plain\"# }").as_deref(),
            Some("fn f() -> &'static str { r\"plain\" }")
        );
    }

    #[test]
    fn fires_on_multi_hash_no_quote_content() {
        assert_eq!(
            fix("fn f() { let a = r##\"hello\"##; }").as_deref(),
            Some("fn f() { let a = r\"hello\"; }")
        );
        assert_eq!(
            fix("fn f() { let a = r###\"world\"###; }").as_deref(),
            Some("fn f() { let a = r\"world\"; }")
        );
    }

    #[test]
    fn fires_reduce_to_required_with_quotes_in_content() {
        // The measured upstream arm: content holds quotes but no `"#` —
        // 2 → 1.
        assert_eq!(
            fix("fn f() { let a = r##\"say \"hi\" now\"##; }").as_deref(),
            Some("fn f() { let a = r#\"say \"hi\" now\"#; }")
        );
    }

    #[test]
    fn fires_reduce_with_hash_run_in_content() {
        // Content holds `"#` (a run of 1) — req = 2, max = 3 → reduce to 2.
        assert_eq!(
            fix("fn f() { let a = r###\"x \"# y\"###; }").as_deref(),
            Some("fn f() { let a = r##\"x \"# y\"##; }")
        );
    }

    #[test]
    fn silent_when_already_minimal() {
        // 1 hash, content with quotes but no `"#` — req = 1 = max.
        assert!(fix("fn f() { let a = r#\"say \"hi\" now\"#; }").is_none());
    }

    #[test]
    fn silent_when_reduction_would_reterminate() {
        // Content holds `"#` at max = 2 — the fold's defensive break.
        assert!(fix("fn f() { let a = r##\"x \"# y\"##; }").is_none());
    }

    #[test]
    fn content_trailing_quote_survives_value_identical() {
        // The boundary case: content ends with `"` — the new closing quote
        // follows it (not a `#`), so the parse re-terminates correctly.
        assert_eq!(
            fix("fn f() { let a = r##\"x \"\"##; }").as_deref(),
            Some("fn f() { let a = r#\"x \"\"#; }")
        );
    }

    #[test]
    fn byte_and_cstring_prefixes_reduce() {
        assert_eq!(
            fix("fn f() { let a = br#\"bytes\"#; }").as_deref(),
            Some("fn f() { let a = br\"bytes\"; }")
        );
        assert_eq!(
            fix("fn f() { let a = cr#\"cstr\"#; }").as_deref(),
            Some("fn f() { let a = cr\"cstr\"; }")
        );
    }

    #[test]
    fn silent_on_non_raw_and_zero_hash_raw() {
        // Plain strings: nothing to shrink.
        assert!(fix("fn f() { let a = \"abc\"; }").is_none());
        assert!(fix("fn f() { let a = b\"abc\"; }").is_none());
        assert!(fix("fn f() { let a = c\"abc\"; }").is_none());
        // Zero-hash raw: needless_raw_strings' territory, not ours.
        assert!(fix("fn f() { let a = r\"abc\"; }").is_none());
        // Already-minimal no-quote raws across prefixes.
        assert!(fix("fn f() { let a = br\"abc\"; }").is_none());
    }

    #[test]
    fn empty_content_reduces() {
        assert_eq!(
            fix("fn f() { let a = r#\"\"#; }").as_deref(),
            Some("fn f() { let a = r\"\"; }")
        );
    }

    #[test]
    fn untouched_bytes_survive() {
        let src =
            "// header\nfn f() {\n    // keep me\n    let a = r##\"deep\"##;\n    let b = 1;\n}\n";
        let out = fix(src).expect("fires");
        assert!(out.contains("// header\n"), "{out}");
        assert!(out.contains("    // keep me\n"), "{out}");
        assert!(out.contains("let b = 1;"), "{out}");
        assert!(out.contains("r\"deep\""), "{out}");
        assert_eq!(src.lines().count(), out.lines().count(), "{out}");
    }

    #[test]
    fn numeric_literals_untouched() {
        // The `#`-run parser must not touch anything that is not a raw
        // string literal (the `#` in `#!`-adjacent shapes, numeric tokens).
        assert!(fix("fn f() { let a = 1234567; }").is_none());
    }

    // ── the macro-args arm (the 12-17 entries_15 measured miss: syn's
    // default visit does not descend into macro-argument token streams,
    // so every macro-wrapped raw string was invisible to the ExprLit
    // visitor and the fix lane emitted zero edits on the file). ──

    #[test]
    fn fires_inside_macro_args() {
        // THE measured class: a struct row carrying a needless-hash raw
        // string inside `vec![]` (the corpus-file shape).
        let src = "struct Row { note: String }\nfn rows() -> Vec<Row> {\n    vec![Row { note: r#\"plain body\"#.to_string() }]\n}\n";
        assert_eq!(
            fix(src).as_deref(),
            Some(
                "struct Row { note: String }\nfn rows() -> Vec<Row> {\n    vec![Row { note: r\"plain body\".to_string() }]\n}\n"
            )
        );
    }

    #[test]
    fn fires_inside_nested_macro_groups() {
        // A literal two Groups deep (macro → bracket group → braces) —
        // the walk recurses through every delimited group.
        let src = "fn rows() -> Vec<Row> {\n    vec![Row { note: r#\"deep\"#.to_string() }]\n}\n";
        assert!(
            fix(src)
                .as_deref()
                .is_some_and(|out| out.contains("r\"deep\""))
        );
    }

    #[test]
    fn spelling_observable_macros_stay_silent() {
        // `stringify!` captures the literal's SOURCE SPELLING — the
        // reduction would change its output; same token-text exposure for
        // `paste!` ident building and the `quote!` token-stream builders.
        assert!(fix("const S: &str = stringify!(r#\"plain\"#);").is_none());
        assert!(fix("paste::paste! { const A: &str = r#\"plain\"#; }").is_none());
        assert!(fix("let ts = quote!(r#\"plain\"#);").is_none());
    }

    #[test]
    fn macro_args_keep_the_ast_arm_disjoint() {
        // A file with BOTH shapes: the AST arm fixes the plain-expression
        // literal, the macro walk fixes the wrapped one — two edits, one
        // pass, no double-fire.
        let src = "struct Row { a: String, b: String }\nfn rows() -> (String, Vec<Row>) {\n    let plain = r#\"top\"#;\n    (plain.to_string(), vec![Row { a: r#\"wrapped\"#.to_string(), b: String::new() }])\n}\n";
        let out = fix(src).expect("fires");
        assert!(out.contains("let plain = r\"top\";"), "{out}");
        assert!(out.contains("a: r\"wrapped\""), "{out}");
    }
}
