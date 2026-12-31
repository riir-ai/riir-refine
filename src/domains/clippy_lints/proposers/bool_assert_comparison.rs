//! `clippy::bool_assert_comparison` — `assert_eq!(x, true)` → `assert!(x)`
//! (the post-mining-intake solo lane III, the intake row 2026-12-17
//! zed-continuation@amo — the i073 housekeeping pass's no-corpus-rule miss:
//! the two `assert_eq!(x, true/false)` spellings in rethink
//! `tests/i073_t3_veto_gates.rs:172-173` the rulewright emitted zero edits
//! on; the manual heal landed the same hour, this rule closes the GAP for
//! future sweeps).
//!
//! ## The firing surface (probe-pinned on the INSTALLED driver, clippy
//! 0.1.99, 2026-12-17)
//!
//! All six macro variants fire (`assert_eq!` / `assert_ne!` /
//! `debug_assert_eq!` / `debug_assert_ne!`, BOTH literal positions —
//! `assert_eq!(true, x)` → `assert!(x)`), the truth-table per macro:
//! `_eq!` + `true` → positive, `_eq!` + `false` → negated, `_ne!` +
//! `false` → positive, `_ne!` + `true` → negated (each is the
//! double-negation-free form; the two other literal/macro pairings are
//! the same lint's own firing surface — `_ne!(x, false)` is the no-op
//! spelling of `_eq!(x, true)`).
//!
//! - Warn-by-default STYLE group (`clippy-driver -W help`: `warn`; the
//!   groups section seats it in `clippy::style`) — the plain
//!   `cargo clippy` probe fired all 11 specimens with no arming flags,
//!   so every corpus gate posture sees it: SWEEP-HEAD value (the
//!   `needless_raw_string_hashes` hygiene-lane posture contrast).
//! - Upstream's suggestion is `MachineApplicable`; the binary-payload
//!   arm emits the PAREN form (`assert_eq!(y == x, false)` →
//!   `assert!(!(y == x))`, probe-measured) — `!` binds TIGHTER than
//!   every binary operator, so an unparenthesized splice regroups
//!   (`!y == x` parses `(!y) == x`, a silent wrong-condition rewrite);
//!   the paren form is the only honest spelling for the negation arm.
//! - Message args are CARRIED verbatim (`assert_eq!(x, true, "m")` →
//!   `assert!(x, "m")` — probe-measured, upstream fires with the
//!   message kept).
//!
//! ## Why the rewrite is pass-behavior identical (the FIXABLE bar)
//!
//! For boolean `c`, `assert!(c)` and `assert_eq!(c, true)` share the same pass path
//! (`assert_eq!(a, b)` is defined by std as exactly
//! `assert!(*a == *b)`), same condition, same evaluation order, same
//! evaluation count. The PANIC OUTPUT differs — and that difference IS
//! the lint's stated purpose: on failure `assert_eq!` prints
//! `left: <value>` / `right: <value>` while `assert!` prints only the
//! stringified condition; the `assert_is_empty` precedent (Batch 230)
//! pinned the same reasoning in the opposite direction. The negation
//! arm's parens are value-transparent (a parenthesized expression has
//! the Debug rendering shape of its content in the `assert!` panic
//! string only — the pass path is untouched).
//!
//! ## Guards (the bounded fix-space)
//!
//! - An indexed payload refuses even through grouping. The index output
//!   can implement `PartialEq<bool>` without supporting boolean negation.
//! - Exactly ONE side is a bare bool literal; BOTH sides literal
//!   (`assert_eq!(true, true)`) refuses — that is
//!   `assertions_on_constants`' territory and the rewrite would
//!   manufacture a constant assertion.
//! - The payload is the OTHER side verbatim (source text splice — the
//!   receiver-verbatim precedent). A payload that already starts with
//!   `!` in a NEGATION arm (`assert_eq!(!x, false)` → would be
//!   `assert!(!!x)`) is refused v1 — the double-negation spelling has a
//!   cleaner hand form (`assert!(x)`) this proposer does not invent
//!   (the doc'd narrower-than-clippy divergence).
//! - Tight-binding payloads splice unparenthesized into the negation
//!   arm (path, field, method call, call, index, paren, literal,
//!   unary, macro, await — the `is_postfix_safe` whitelist, the same
//!   precedence class: every one of these binds tighter than `!`).
//!   Binary payloads take the paren form (probe-exact). EVERY OTHER
//!   payload shape (closure, cast, range, block, control flow, tuple,
//!   array, let-expr) refuses — a type-blind proposer cannot prove a
//!   bool-typed payload there and the paren-form sanity is unproven
//!   (the compile gate behind `--fix --verify` is the backstop, never
//!   the guard).
//! - `>= 2` args accepted: args[2..] (the message/format args) are
//!   carried VERBATIM from the source. A comment anywhere inside the
//!   replaced macro span that is not inside a carried arg refuses (the
//!   `drops_interior_comment` law — the emitter deletes dropped gaps).
//! - The macro path is EXACTLY one segment from the four-name set; a
//!   qualified or aliased spelling refuses (macro-family parity with
//!   `assert_is_empty`).
//! - Born-lint axis: EMPTY — no corpus rule rewrites anything INTO an
//!   `assert_*!(…, bool)` spelling (the born-lint note convention).

use syn::visit::Visit;
use syn::{Expr, ExprMacro, File, Lit, StmtMacro};

use super::helpers::{byte_range, is_postfix_safe};
use super::uninlined_format_args::all_expr_args;
use crate::edit_emitter::{SourceEdit, drops_interior_comment, edit, src};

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

/// One macro operand, parsed ONCE: the expression (owned — the payload's
/// bytes are read from the source via its span) + its bare-bool-literal
/// value when the operand IS one.
struct Operand {
    expr: Expr,
    literal: Option<bool>,
}

impl Collector<'_> {
    fn scan_macro(&mut self, mac: &syn::Macro) {
        if let Some(replacement) = self.try_rewrite(mac) {
            self.edits.push(edit(mac, replacement));
        }
    }

    /// The whole-macro rewrite when every guard passes — `None` refuses.
    fn try_rewrite(&self, mac: &syn::Macro) -> Option<String> {
        let (family, negates_on_false) = assert_family(mac)?;
        let args = all_expr_args(mac)?;
        if args.len() < 2 {
            return None;
        }
        let lhs = parse_operand(&args[0])?;
        let rhs = parse_operand(&args[1])?;
        // One side must be a bare bool literal; both sides literal refuses
        // (assertions_on_constants' territory — never manufacture a
        // constant assertion).
        let (negate, payload) = match (lhs.literal, rhs.literal) {
            (Some(lit), None) => (polarity(lit, negates_on_false), &rhs.expr),
            (None, Some(lit)) => (polarity(lit, negates_on_false), &lhs.expr),
            _ => return None,
        };
        // Grouping preserves the index output type. Both polarities need
        // a boolean even though assert_eq! only required PartialEq<bool>.
        // A comparison *using* an index still produces a boolean.
        let mut root = payload;
        loop {
            root = match root {
                Expr::Paren(p) => &p.expr,
                Expr::Group(g) => &g.expr,
                Expr::Index(_) => return None,
                _ => break,
            };
        }
        // The payload's own bytes survive verbatim; a `!`-headed payload in
        // a negation arm would emit `!!` — refused v1 (the hand form is
        // `assert!(x)`, not invented here).
        if negate && matches!(payload, Expr::Unary(u) if matches!(u.op, syn::UnOp::Not(_))) {
            return None;
        }
        // Precedence: `!` binds tighter than every binary operator — a
        // negated binary payload MUST take the paren form (probe-exact:
        // `assert!(!(y == x))`). Tight-binding shapes splice bare with the
        // `!` prefix; every other shape refuses (a type-blind proposer
        // cannot prove a bool-typed payload there).
        let text = src(self.source, payload)?;
        let body = match payload {
            Expr::Binary(_) if negate => format!("!({text})"),
            e if negate && !is_postfix_safe(e) => return None,
            _ if negate => format!("!{text}"),
            _ => text,
        };
        // The whole macro span is re-spelled; only the payload's own bytes
        // (plus carried message args) survive verbatim — a comment anywhere
        // else would drop.
        let mut kept = vec![byte_range(payload)];
        for a in &args[2..] {
            kept.push(arg_byte_range(&a.toks)?);
        }
        if drops_interior_comment(self.source, byte_range(mac), &kept) {
            return None;
        }
        let mut out = format!("{family}!({body}");
        for a in &args[2..] {
            let range = arg_byte_range(&a.toks)?;
            let text = self.source.get(range.clone())?;
            out.push_str(", ");
            out.push_str(text.trim_end_matches(','));
        }
        out.push(')');
        Some(out)
    }
}

/// The negation flag: the positive arms are `_eq!(x, true)` and
/// `_ne!(x, false)` (the probe-measured truth table) — every other
/// literal/macro pairing negates: eq+true→false · eq+false→true ·
/// ne+false→false · ne+true→true.
fn polarity(literal: bool, negates_on_false: bool) -> bool {
    literal == negates_on_false
}

/// The macro family (the fixed macro name) + whether `_ne` is the variant
/// (`true`) or `_eq` (`false`). Qualified/aliased paths refuse — the path
/// must be EXACTLY one segment (a `std::assert_eq!` or shadowed spelling
/// resolves a DIFFERENT macro than the bare name; rewriting it to the bare
/// `assert!` could hijack a file-local `macro_rules!` shadow).
fn assert_family(mac: &syn::Macro) -> Option<(&'static str, bool)> {
    if mac.path.segments.len() != 1 {
        return None;
    }
    let name = mac.path.segments.last()?.ident.to_string();
    Some(match name.as_str() {
        "assert_eq" => ("assert", false),
        "assert_ne" => ("assert", true),
        "debug_assert_eq" => ("debug_assert", false),
        "debug_assert_ne" => ("debug_assert", true),
        _ => return None,
    })
}

/// Byte range of a raw token slice (first token's start .. last token's
/// end) — `Spanned` is not implemented for `Vec<TokenTree>`, and the
/// message args are carried verbatim so their exact source span is what
/// the comment-kept check reads.
fn arg_byte_range(toks: &[proc_macro2::TokenTree]) -> Option<std::ops::Range<usize>> {
    let start = toks.first()?.span().byte_range().start;
    let end = toks.last()?.span().byte_range().end;
    Some(start..end)
}

fn parse_operand(arg: &super::uninlined_format_args::ExprMacroArg) -> Option<Operand> {
    let toks: proc_macro2::TokenStream = arg.toks.iter().cloned().collect();
    let expr: Expr = syn::parse2(toks).ok()?;
    let literal = match &expr {
        Expr::Lit(lit) => match &lit.lit {
            Lit::Bool(b) => Some(b.value),
            _ => None,
        },
        _ => None,
    };
    Some(Operand { expr, literal })
}

impl<'a> Visit<'a> for Collector<'a> {
    fn visit_expr_macro(&mut self, m: &'a ExprMacro) {
        syn::visit::visit_expr_macro(self, m);
        self.scan_macro(&m.mac);
    }

    fn visit_stmt_macro(&mut self, m: &'a StmtMacro) {
        syn::visit::visit_stmt_macro(self, m);
        self.scan_macro(&m.mac);
    }
}

#[cfg(test)]
mod tests {
    fn fix(code: &str) -> Option<String> {
        super::super::propose_fix("bool_assert_comparison", code)
    }

    // ── the probe-measured firing arms (installed driver 0.1.99) ──

    #[test]
    fn fires_eq_true() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_eq!(ok, true); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(ok); ok }")
        );
    }

    #[test]
    fn fires_eq_false_negated() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_eq!(ok, false); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(!ok); ok }")
        );
    }

    #[test]
    fn fires_ne_false_positive() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_ne!(ok, false); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(ok); ok }")
        );
    }

    #[test]
    fn fires_ne_true_negated() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_ne!(ok, true); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(!ok); ok }")
        );
    }

    #[test]
    fn debug_twins_carry_the_prefix() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { debug_assert_eq!(ok, true); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { debug_assert!(ok); ok }")
        );
        assert_eq!(
            fix("fn f(ok: bool) -> bool { debug_assert_ne!(ok, true); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { debug_assert!(!ok); ok }")
        );
    }

    #[test]
    fn mirrored_literal_first_order_fires() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_eq!(true, ok); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(ok); ok }")
        );
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_ne!(false, ok); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(ok); ok }")
        );
    }

    #[test]
    fn binary_payload_takes_the_paren_form_negated() {
        // Probe-exact: `!` binds tighter than `==` — the unparenthesized
        // splice would regroup to `(!y) == x`, a silent wrong-condition
        // rewrite. The paren form is the only honest spelling.
        assert_eq!(
            fix("fn f(a: bool, b: bool) -> bool { assert_eq!(a == b, false); a }").as_deref(),
            Some("fn f(a: bool, b: bool) -> bool { assert!(!(a == b)); a }")
        );
        assert_eq!(
            fix("fn f(a: bool, b: bool) -> bool { assert_ne!(a && b, true); a }").as_deref(),
            Some("fn f(a: bool, b: bool) -> bool { assert!(!(a && b)); a }")
        );
    }

    #[test]
    fn binary_payload_positive_splices_bare() {
        assert_eq!(
            fix("fn f(a: bool, b: bool) -> bool { assert_eq!(a == b, true); a }").as_deref(),
            Some("fn f(a: bool, b: bool) -> bool { assert!(a == b); a }")
        );
    }

    #[test]
    fn field_payload_splices_bare_negated() {
        // Field access binds tighter than `!` — no parens (probe: upstream
        // emits `assert!(!t.f)`).
        assert_eq!(
            fix(
                "pub struct T { pub f: bool }\nfn g(t: &T) -> bool { assert_eq!(t.f, false); t.f }"
            )
            .as_deref(),
            Some("pub struct T { pub f: bool }\nfn g(t: &T) -> bool { assert!(!t.f); t.f }")
        );
    }

    #[test]
    fn message_args_carried_verbatim() {
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_eq!(ok, true, \"with a message\"); ok }")
                .as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(ok, \"with a message\"); ok }")
        );
    }

    // ── the refusal arms ──

    #[test]
    fn indexed_values_may_compare_to_bool_without_being_bool() {
        for assertion in [
            r#"assert_eq!(report["profiles"]["gpu64"]["pass"], false)"#,
            r#"assert_eq!(true, (report["pass"]))"#,
            r#"debug_assert_ne!(report[0], false, "expected a pass")"#,
            r#"debug_assert_eq!(false, ((report[0])))"#,
            r#"assert_ne!(true, report["pass"])"#,
        ] {
            let source = format!("fn f(report: serde_json::Value) {{ {assertion}; }}");
            assert!(fix(&source).is_none(), "{assertion}");
        }
    }

    #[test]
    fn index_inside_a_comparison_does_not_block_the_boolean_result() {
        let source = "fn f(xs: &[u8]) { assert_eq!(xs[0] > 0, false); }";
        assert_eq!(
            fix(source).as_deref(),
            Some("fn f(xs: &[u8]) { assert!(!(xs[0] > 0)); }")
        );
    }

    #[test]
    fn silent_on_plain_assert_and_eq_forms() {
        // `assert!(..)` is the OUTPUT, not an input; `debug_assert!` likewise.
        assert!(fix("fn f(ok: bool) -> bool { assert!(ok); ok }").is_none());
        assert!(fix("fn f(ok: bool) -> bool { debug_assert!(ok); ok }").is_none());
    }

    #[test]
    fn silent_when_neither_side_is_a_bool_literal() {
        assert!(fix("fn f(a: bool, b: bool) -> bool { assert_eq!(a, b); a }").is_none());
        // A NEGATED literal-side is not a literal (`!true` parses Unary).
        assert!(fix("fn f(a: bool, b: bool) -> bool { assert_eq!(a, !true); a }").is_none());
    }

    #[test]
    fn silent_when_both_sides_literal() {
        // assertions_on_constants' territory — never manufacture a constant
        // assertion.
        assert!(fix("fn f() { assert_eq!(true, true) }").is_none());
        assert!(fix("fn f() { assert_eq!(false, true) }").is_none());
    }

    #[test]
    fn literal_false_payload_arm_pairing_complete() {
        // `_ne!(x, true)` ≡ `_eq!(x, false)` — every literal/macro pairing
        // the truth table covers fires; the table's other half is above.
        assert_eq!(
            fix("fn f(ok: bool) -> bool { assert_ne!(true, ok); ok }").as_deref(),
            Some("fn f(ok: bool) -> bool { assert!(!ok); ok }")
        );
    }

    #[test]
    fn negated_payload_refused_v1() {
        // `assert_eq!(!x, false)` → `assert!(!!x)` is legal but ugly; the
        // hand form `assert!(x)` is not invented here (the doc'd
        // narrower-than-clippy divergence).
        assert!(fix("fn f(ok: bool) -> bool { assert_eq!(!ok, false); ok }").is_none());
    }

    #[test]
    fn non_tight_binding_negated_payload_refused() {
        // Negated BINARY payloads paren-form regardless of operator
        // (`assert!(!(x != 0))` is the correct splice); the refusal class is
        // the shapes outside whitelist ∪ binary — control flow, casts,
        // closures (a type-blind proposer cannot prove a bool-typed
        // payload there; the paren sanity is unproven).
        assert_eq!(
            fix("fn f(x: u8) -> bool { assert_eq!(x != 0, false); x == 0 }").as_deref(),
            Some("fn f(x: u8) -> bool { assert!(!(x != 0)); x == 0 }")
        );
        assert!(
            fix("fn f(a: bool) -> bool { assert_eq!(if a { true } else { false }, false); a }")
                .is_none()
        );
    }

    #[test]
    fn interior_comment_refuses() {
        // The payload survives, the literal side does not — a comment there
        // would be deleted by the splice.
        assert!(fix("fn f(ok: bool) -> bool { assert_eq!(ok /* why */, true); ok }").is_none());
    }

    #[test]
    fn qualified_or_aliased_path_refuses() {
        assert!(fix("fn f(ok: bool) -> bool { std::assert_eq!(ok, true); ok }").is_none());
    }

    #[test]
    fn untouched_bytes_survive() {
        let src = "// header\nfn f(ok: bool, done: bool) -> bool {\n    // keep me\n    assert_eq!(ok, true);\n    assert_eq!(done, false);\n    ok && done\n}\n";
        let out = fix(src).expect("fires");
        assert!(out.contains("// header\n"), "{out}");
        assert!(out.contains("    // keep me\n"), "{out}");
        assert!(out.contains("assert!(ok);"), "{out}");
        assert!(out.contains("assert!(!done);"), "{out}");
        assert_eq!(src.lines().count(), out.lines().count(), "{out}");
    }

    #[test]
    fn corpus_atom_round_trips() {
        // The corpus row's own atom (build_seed_corpus asserts it compiles
        // and fires ALONE at the oracle; this pins the rewrite text).
        let buggy = "pub fn bac_a(ok: bool) -> bool {\n    assert_eq!(ok, true);\n    ok\n}";
        let fixed = "pub fn bac_a(ok: bool) -> bool {\n    assert!(ok);\n    ok\n}";
        assert_eq!(fix(buggy).as_deref(), Some(fixed));
    }
}
