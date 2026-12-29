//! `clippy::derivable_impls` — a manual `impl Default` whose body is
//! provably derive-equal → delete the impl + `#[derive(Default)]` on the
//! type (Batch 634 / Plan 644 — the staged pack lead from Research 647; the
//! screen's committed probe `scripts/plan643_derivable_impls_probe.py`
//! VERDICT PASS 11/11 at the pinned 1.99.0 driver, 2026-12-29; complexity
//! group, warn-by-default — the probe rows fired on a no-flags run).
//!
//! ## Why the rewrite is derive-equality (the FIXABLE bar)
//!
//! `#[derive(Default)]` generates exactly the impl the fixture carries
//! when every field initializer is its field type's zero `Default`: the
//! recognized-expression set admits only spellings that are
//! construction-identical to what derive emits — integer literal `0`
//! (a bare integer literal cannot infer to a float, so in a compiling
//! input it cannot name a float field), a float literal with an all-zero
//! mantissa and no exponent, `false`, `None`, `""`, `String::new()` /
//! `Vec::new()`, and any ≥2-segment zero-arg plain path ending
//! `::default` (`Default::default()` included — equal by definition;
//! probe f11's mixed body). The probe applied the measured suggestion to
//! every firing shape and the result compiled and printed byte-identical
//! output.
//!
//! ## Guards (the bounded fix-space — narrower than clippy by design)
//!
//! - **The attribute-above refusal** — the probe's one REAL divergence
//!   class: upstream FIRES with attributes above the impl, but its delete
//!   span starts at the `impl` keyword, so the attribute ORPHANS onto the
//!   next item — inert for `rustfmt::skip`/`allow` (probe f9), a
//!   COMPILATION CHANGE for cfg on 32-bit-pointer targets (probe f7: the
//!   applied form re-homes the cfg above `fn main`; on a
//!   `target_pointer_width = "32"` build the gated item switches). Any
//!   attribute (`impl.attrs` non-empty — doc comments above the impl are
//!   attrs too, probe f8) or plain comment in the source gap above the
//!   impl refuses. Narrower-than-clippy, never the wrong direction.
//! - **Impl shape**: the trait is exactly `Default` (one segment, no
//!   args, not `unsafe`), NO generics and NO where clause (probe f2's
//!   generic impl is upstream SILENT — the derive would add the bound
//!   delta), the self type is a bare one-segment ident (generic args
//!   refuse), and the impl carries exactly ONE item: `fn default() ->
//!   Self` — no receiver, no generics, no where, no qualifiers — with a
//!   single tail-expression body.
//! - **Body forms**: brace `Self { .. }` / `Type { .. }` (no `..` rest,
//!   at least one field), tuple constructor `Self(..)` / `Type(..)`, and
//!   for enums the unit-variant path `Type::Variant` / `Self::Variant`
//!   (probe f3/f4, both orderings; exactly two segments; the variant must
//!   exist in the same-file enum; enum variants WITH fields refuse v1).
//!   Every field expression must be recognized — probe f5's non-default
//!   literal and f6's unknown constructor are upstream SILENT (parity
//!   refusals). A bare path naming a unit struct, `Some(..)`, `true`,
//!   exponent-carrying or nonzero float literals, and every other
//!   expression shape refuse.
//! - **Same-scope type declaration**: the struct/enum must sit in the
//!   impl's own item scope — the file's top level or the same `mod` body
//!   (the score-bench ladder wraps fixtures in `mod gen_N`, so module
//!   bodies are the load-bearing posture). Fn-body and deeper-nested
//!   impls refuse v1 (the narrower direction). The
//!   `#[derive(Default)]` insert lands at the type's span start as a NEW
//!   derive attr line (existing derives keep their own line — legal
//!   either way), and for enums the `#[default]` insert lands at the
//!   returned variant's span start (the probe's byte-offset law: the
//!   variant the BODY returns, never the first declared).
//! - The delete covers the impl span plus ONE trailing newline (the
//!   upstream f7-applied shape leaves `attr\n\n` before the next item).
//!   Comments inside the impl span refuse (the
//!   `drops_interior_comment` law — upstream's rewrite deletes them
//!   outright).

use syn::spanned::Spanned;
use syn::{
    Expr, ExprCall, ExprLit, ExprPath, ExprStruct, File, Item, ItemEnum, ItemImpl, ItemStruct, Lit,
};

use super::SourceEdit;
use super::helpers::byte_range;
use crate::edit_emitter::{comment_marker_positions, drops_interior_comment, line_indent};

/// Collect the lint's edits against the original source. Empty = no match.
/// The walk covers the file's item scopes and TOP-LEVEL `mod` bodies — the
/// score-bench ladder wraps every fixture in `mod gen_N` (the
/// stratification posture), and real code keeps `impl Default` inside
/// module bodies routinely. Fn-body and deeper-nested impls refuse v1 (the
/// narrower direction), and the type lookup is SAME-SCOPE (`impl Default
/// for X` resolves X in the enclosing scope).
pub(crate) fn collect_edits(source: &str, file: &File) -> Vec<SourceEdit> {
    let mut edits = Vec::new();
    collect_scope(source, &file.items, 0, &mut edits);
    edits
}

/// One item scope: every `impl Default` in `items`, recursing into
/// `mod` bodies. `scope_start` is the byte just past the scope's opening
/// brace (0 for the file) — the gap scan's left edge for the scope's
/// FIRST item.
fn collect_scope(source: &str, items: &[Item], scope_start: usize, edits: &mut Vec<SourceEdit>) {
    for (idx, item) in items.iter().enumerate() {
        match item {
            Item::Impl(imp) => {
                let prev_end = if idx == 0 {
                    scope_start
                } else {
                    items[idx - 1].span().byte_range().end
                };
                if let Some(mut site) = try_rewrite(source, imp, prev_end, items) {
                    edits.append(&mut site);
                }
            }
            Item::Mod(m) => {
                if let Some((brace, inner)) = &m.content {
                    collect_scope(source, inner, brace.span.open().byte_range().end, edits);
                }
            }
            _ => {}
        }
    }
}

/// The syntax-proven shape of one firing site, or `None` to refuse.
fn try_rewrite(
    source: &str,
    imp: &ItemImpl,
    prev_end: usize,
    scope: &[Item],
) -> Option<Vec<SourceEdit>> {
    let (type_ident, body) = impl_gate(imp)?;
    let shape = body_shape(body)?;

    let range = byte_range(imp);
    // Comments above the impl (in the gap the deletion leaves attached to
    // the NEXT item) refuse; the attr gate already covered doc comments,
    // which are attrs.
    if !comment_marker_positions(&source[prev_end..range.start]).is_empty() {
        return None;
    }
    // Comments INSIDE the deleted span would be wiped — the house law.
    if drops_interior_comment(source, range.clone(), &[]) {
        return None;
    }

    // The type's declaration must sit in the impl's OWN scope (a compiling
    // `impl Default for X` resolves X there).
    let type_item = scope.iter().find_map(|it| match it {
        Item::Struct(s) if s.ident == type_ident => Some(ItemOrEnum::Struct(s)),
        Item::Enum(e) if e.ident == type_ident => Some(ItemOrEnum::Enum(e)),
        _ => None,
    })?;

    let mut edits = Vec::with_capacity(3);
    // Delete the impl span plus ONE trailing newline (the upstream
    // f7-applied shape).
    let mut end = range.end;
    if source[end..].starts_with("\r\n") {
        end += 2;
    } else if source[end..].starts_with('\n') {
        end += 1;
    }
    edits.push(SourceEdit {
        start: range.start,
        end,
        replacement: String::new(),
    });

    // The `#[derive(Default)]` insert rides the type's span start (a NEW
    // derive attr line; existing derives keep their own line).
    let tr = type_item.range();
    let indent = line_indent(source, tr.start);
    edits.push(SourceEdit {
        start: tr.start,
        end: tr.start,
        replacement: format!("#[derive(Default)]\n{indent}"),
    });

    match type_item {
        ItemOrEnum::Struct(_) => {
            if !matches!(shape, Body::Brace(_) | Body::Tuple(_))
                || !struct_body_ok(&shape, &type_ident)
            {
                return None;
            }
        }
        ItemOrEnum::Enum(e) => {
            let Body::VariantPath(vp) = shape else {
                return None;
            };
            if vp.qself.is_some()
                || vp.path.leading_colon.is_some()
                || vp.path.segments.len() != 2
                || !vp.path.segments.iter().all(|s| s.arguments.is_none())
            {
                return None;
            }
            let first = &vp.path.segments[0].ident;
            if *first != type_ident && *first != "Self" {
                return None;
            }
            let variant = &vp.path.segments[1].ident;
            let declared = e.variants.iter().find(|v| &v.ident == variant)?;
            let vr = byte_range(declared);
            let vind = line_indent(source, vr.start);
            edits.push(SourceEdit {
                start: vr.start,
                end: vr.start,
                replacement: format!("#[default]\n{vind}"),
            });
        }
    }

    Some(edits)
}

/// The type item the impl targets — struct or enum, matched by ident.
enum ItemOrEnum<'a> {
    Struct(&'a ItemStruct),
    Enum(&'a ItemEnum),
}

impl ItemOrEnum<'_> {
    fn range(&self) -> std::ops::Range<usize> {
        match self {
            ItemOrEnum::Struct(s) => byte_range(*s),
            ItemOrEnum::Enum(e) => byte_range(*e),
        }
    }
}

/// The body shapes the recognized set admits, keyed for the enum arm.
enum Body<'a> {
    Brace(&'a ExprStruct),
    Tuple(&'a ExprCall),
    VariantPath(&'a ExprPath),
}

fn body_shape(body: &Expr) -> Option<Body<'_>> {
    match body {
        Expr::Struct(s) if s.attrs.is_empty() && s.qself.is_none() => Some(Body::Brace(s)),
        Expr::Call(c) if c.attrs.is_empty() => Some(Body::Tuple(c)),
        Expr::Path(p) if p.attrs.is_empty() => Some(Body::VariantPath(p)),
        _ => None,
    }
}

/// The impl-shape gate: trait `Default`, no generics, no where clause, one
/// `fn default() -> Self` with a single tail expression. Returns the self
/// type's ident and the body expression.
fn impl_gate(imp: &ItemImpl) -> Option<(String, &Expr)> {
    if !imp.attrs.is_empty() || imp.unsafety.is_some() {
        return None;
    }
    if imp.generics.lt_token.is_some()
        || !imp.generics.params.is_empty()
        || imp.generics.where_clause.is_some()
    {
        return None;
    }
    // `impl Default for X` — the trait slot is a plain one-segment path.
    let trait_path = &imp.trait_.as_ref()?.1;
    if trait_path.leading_colon.is_some() || trait_path.segments.len() != 1 {
        return None;
    }
    let seg = &trait_path.segments[0];
    if seg.ident != "Default" || !seg.arguments.is_none() {
        return None;
    }
    // Self type: a bare one-segment ident (generic args refuse — probe f2).
    let syn::Type::Path(st) = &*imp.self_ty else {
        return None;
    };
    if st.qself.is_some() || st.path.leading_colon.is_some() || st.path.segments.len() != 1 {
        return None;
    }
    let self_seg = &st.path.segments[0];
    if !self_seg.arguments.is_none() {
        return None;
    }
    let type_ident = self_seg.ident.to_string();

    // Exactly ONE item: `fn default() -> Self`, single tail-expression body.
    if imp.items.len() != 1 {
        return None;
    }
    let syn::ImplItem::Fn(f) = &imp.items[0] else {
        return None;
    };
    if !f.attrs.is_empty() || f.defaultness.is_some() {
        return None;
    }
    let sig = &f.sig;
    if !sig.inputs.is_empty()
        || sig.asyncness.is_some()
        || sig.unsafety.is_some()
        || sig.constness.is_some()
        || sig.variadic.is_some()
    {
        return None;
    }
    if sig.generics.lt_token.is_some()
        || !sig.generics.params.is_empty()
        || sig.generics.where_clause.is_some()
    {
        return None;
    }
    let syn::ReturnType::Type(_, out) = &sig.output else {
        return None;
    };
    let syn::Type::Path(op) = &**out else {
        return None;
    };
    if op.qself.is_some()
        || op.path.leading_colon.is_some()
        || op.path.segments.len() != 1
        || op.path.segments[0].ident != "Self"
        || !op.path.segments[0].arguments.is_none()
    {
        return None;
    }
    if f.block.stmts.len() != 1 {
        return None;
    }
    let syn::Stmt::Expr(body, None) = &f.block.stmts[0] else {
        return None;
    };
    Some((type_ident, body))
}

/// Every field/arg expression is a recognized zero-Default spelling.
fn struct_body_ok(body: &Body<'_>, type_ident: &str) -> bool {
    match body {
        Body::Brace(s) => {
            if s.rest.is_some() || !path_is_type_or_self(&s.path, type_ident) {
                return false;
            }
            !s.fields.is_empty()
                && s.fields
                    .iter()
                    .all(|f| f.attrs.is_empty() && recognized_default(&f.expr))
        }
        Body::Tuple(c) => {
            let Expr::Path(func) = &*c.func else {
                return false;
            };
            if !func.attrs.is_empty()
                || func.qself.is_some()
                || func.path.leading_colon.is_some()
                || func.path.segments.len() != 1
                || !func.path.segments[0].arguments.is_none()
            {
                return false;
            }
            let ident = &func.path.segments[0].ident;
            if *ident != type_ident && *ident != "Self" {
                return false;
            }
            !c.args.is_empty() && c.args.iter().all(recognized_default)
        }
        Body::VariantPath(_) => false,
    }
}

fn path_is_type_or_self(path: &syn::Path, type_ident: &str) -> bool {
    path.leading_colon.is_none()
        && path.segments.len() == 1
        && path.segments[0].arguments.is_none()
        && (path.segments[0].ident == type_ident || path.segments[0].ident == "Self")
}

fn recognized_default(e: &Expr) -> bool {
    match e {
        Expr::Lit(ExprLit { lit, attrs }) if attrs.is_empty() => match lit {
            Lit::Int(i) => is_zero_int_token(&i.token().to_string()),
            Lit::Float(f) => is_zero_float_token(&f.token().to_string()),
            Lit::Bool(b) => !b.value(),
            Lit::Str(s) => s.value().is_empty(),
            _ => false,
        },
        Expr::Path(p) => is_none_or_default_path(p),
        Expr::Call(c) => is_zero_arg_ctor_call(c),
        _ => false,
    }
}

/// `None` — the bare one-segment path (the `::default` forms arrive as
/// CALLS, so the path arm is None-only; a bare fn-item path never
/// compiles as a field initializer anyway).
fn is_none_or_default_path(p: &ExprPath) -> bool {
    p.qself.is_none()
        && p.path.leading_colon.is_none()
        && p.path.segments.len() == 1
        && p.path.segments[0].arguments.is_none()
        && p.path.segments[0].ident == "None"
}

/// Zero-arg call whose callee is a plain path naming a recognized
/// construction identity: exactly `String::new()` / `Vec::new()`, or any
/// ≥2-segment path ending `::default` (`Default::default()`,
/// `String::default()`, `u32::default()`, … — equal by definition). A
/// one-segment callee (`newly()`) and any turbofish refuse.
fn is_zero_arg_ctor_call(c: &ExprCall) -> bool {
    if !c.args.is_empty() {
        return false;
    }
    let Expr::Path(func) = &*c.func else {
        return false;
    };
    if !func.attrs.is_empty()
        || func.qself.is_some()
        || func.path.leading_colon.is_some()
        || !func.path.segments.iter().all(|s| s.arguments.is_none())
    {
        return false;
    }
    let segs = &func.path.segments;
    if segs.len() == 2
        && (segs[0].ident == "String" || segs[0].ident == "Vec")
        && segs[1].ident == "new"
    {
        return true;
    }
    segs.len() >= 2 && segs.last().is_some_and(|s| s.ident == "default")
}

/// Integer-literal token: the leading number part (digits + `_`) is all
/// `0` and the remainder is a width suffix — empty or letter-headed
/// (`0`, `0u32`, `0_u64`, `0_000`). The suffix head must not be `e`/`E`
/// (the exponent head refuses), and the whole-token digit filter would
/// keep the suffix's own digits (`u32` → `32`) — hence the split.
fn is_zero_int_token(tok: &str) -> bool {
    let number: String = tok
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '_')
        .collect();
    let rest = &tok[number.len()..];
    zero_digits(&number) && suffix_ok(rest)
}

/// Float-literal token: the leading number part (digits, `.`, `_`) is all
/// zeros and the remainder a width suffix — empty or letter-headed
/// (`0.0`, `0.`, `0f32`, `0.0f64`). Exponent forms refuse — the `e`/`E`
/// stops the number part and the suffix-head rule rejects it (the
/// documented narrower direction).
fn is_zero_float_token(tok: &str) -> bool {
    let number: String = tok
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '_' || *c == '.')
        .collect();
    let rest = &tok[number.len()..];
    zero_digits(&number) && suffix_ok(rest)
}

/// The literal's number part: at least one digit, every digit `0`
/// (`_` and `.` are the int/float separators, skipped).
fn zero_digits(number: &str) -> bool {
    let mut count = 0usize;
    for c in number.chars() {
        if c == '_' || c == '.' {
            continue;
        }
        if !c.is_ascii_digit() || c != '0' {
            return false;
        }
        count += 1;
    }
    count > 0
}

/// Empty, or a width suffix headed by a letter that is not the exponent
/// head (`u32`, `i8`, `f64` — never `e10`).
fn suffix_ok(rest: &str) -> bool {
    match rest.chars().next() {
        None => true,
        Some(c) => c.is_ascii_alphabetic() && !c.eq_ignore_ascii_case(&'e'),
    }
}

#[cfg(test)]
mod tests {
    use super::super::propose_fix;

    const RULE: &str = "derivable_impls";

    #[test]
    fn struct_two_part_edit() {
        let src = "struct Conf {\n    name: String,\n    retries: u32,\n    verbose: bool,\n}\n\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new(), retries: 0, verbose: false }\n    }\n}";
        let out = propose_fix(RULE, src).expect("matched");
        let expected = "#[derive(Default)]\nstruct Conf {\n    name: String,\n    retries: u32,\n    verbose: bool,\n}\n\n";
        assert_eq!(out, expected, "byte shape drifted: {out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn enum_last_variant_gets_default_attr() {
        let src = "#[derive(Debug)]\nenum Mode {\n    Fast,\n    Slow,\n    Auto,\n}\n\nimpl Default for Mode {\n    fn default() -> Self {\n        Mode::Auto\n    }\n}";
        let out = propose_fix(RULE, src).expect("matched");
        // The derive insert rides the enum's span start — above the
        // existing `#[derive(Debug)]` attr (which syn includes in the
        // item's span); the `#[default]` insert lands at the variant the
        // BODY returns, never the first declared.
        assert!(
            out.starts_with("#[derive(Default)]\n#[derive(Debug)]\nenum Mode {"),
            "derive insert drifted: {out:?}"
        );
        assert!(out.contains("#[default]\n    Auto"), "{out:?}");
        assert!(!out.contains("impl Default"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn enum_first_variant_gets_default_attr() {
        let src = "enum Mode {\n    Fast,\n    Slow,\n}\n\nimpl Default for Mode {\n    fn default() -> Self {\n        Self::Fast\n    }\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(
            out.starts_with("#[derive(Default)]\nenum Mode {"),
            "{out:?}"
        );
        assert!(out.contains("#[default]\n    Fast"), "{out:?}");
        assert!(!out.contains("impl Default"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn tuple_struct_ctor_body() {
        let src = "struct Point(u32, bool);\n\nimpl Default for Point {\n    fn default() -> Self {\n        Point(0, false)\n    }\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(
            out.starts_with("#[derive(Default)]\nstruct Point(u32, bool);"),
            "{out:?}"
        );
        assert!(!out.contains("impl Default"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn mixed_body_with_default_call() {
        let src = "struct Mix {\n    label: String,\n    seen: bool,\n}\n\nimpl Default for Mix {\n    fn default() -> Self {\n        Self { label: String::new(), seen: Default::default() }\n    }\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(out.contains("#[derive(Default)]\nstruct Mix"), "{out:?}");
        assert!(!out.contains("impl Default"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn recognized_field_literals_fire() {
        // int 0 (suffix + underscore forms), 0.0, false, "", None,
        // Vec::new() — every recognized spelling in one body.
        let src = "struct Lots {\n    a: u32,\n    b: f64,\n    c: bool,\n    d: String,\n    e: Option<u8>,\n    f: Vec<u8>,\n    g: u64,\n}\n\nimpl Default for Lots {\n    fn default() -> Self {\n        Self { a: 0u32, b: 0.0, c: false, d: \"\", e: None, f: Vec::new(), g: 0_u64 }\n    }\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(out.contains("#[derive(Default)]\nstruct Lots"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn trailing_items_survive_the_delete() {
        // The impl sits mid-file: an item after it keeps its own bytes, and
        // the delete swallows exactly one trailing newline (the
        // upstream f7-applied shape).
        let src = "struct Conf {\n    name: String,\n}\n\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new() }\n    }\n}\n\nfn main() {\n    let _ = Conf::default();\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(out.contains("#[derive(Default)]\nstruct Conf"), "{out:?}");
        assert!(out.contains("fn main()"), "{out:?}");
        assert!(!out.contains("impl Default"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn ladder_wrap_scoped_fires() {
        // The score-bench ladder's `mod gen_N` stratification wrap is the
        // load-bearing posture: both the impl and the type live inside the
        // module body, and the walk + the insert ride the module scope.
        let src = "mod gen_0 {\nstruct Conf {\n    name: String,\n}\n\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new() }\n    }\n}\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(
            out.contains("mod gen_0 {\n#[derive(Default)]\nstruct Conf"),
            "{out:?}"
        );
        assert!(!out.contains("impl Default"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn enum_inside_mod_wrap_fires() {
        let src = "mod gen_0 {\nenum Mode {\n    Fast,\n    Slow,\n}\n\nimpl Default for Mode {\n    fn default() -> Self {\n        Mode::Slow\n    }\n}\n}";
        let out = propose_fix(RULE, src).expect("matched");
        assert!(out.contains("#[default]\n    Slow"), "{out:?}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn cross_scope_type_refuses() {
        // The impl sits inside the mod while the type sits outside — not a
        // compiling pair, and the same-scope lookup refuses.
        let src = "struct Outer {\n    x: u32,\n}\n\nmod m {\nimpl Default for Outer {\n    fn default() -> Self {\n        Outer { x: 0 }\n    }\n}\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn fn_body_nested_impl_refuses() {
        // Deeper than a mod body — fn-body items refuse v1 (the narrower
        // direction; the walk never descends into blocks).
        let src = "fn f() {\n    struct Local {\n        x: u32,\n    }\n    impl Default for Local {\n        fn default() -> Self {\n            Self { x: 0 }\n        }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    // ── the silent matrix (upstream parity + the refusal classes) ────────

    #[test]
    fn generic_impl_refuses() {
        // Probe f2: upstream SILENT — the derive would add a T: Default
        // bound the manual impl does not carry. Parity refusal via the
        // generic-args + generics gates.
        let src = "struct Wrap<T> {\n    v: Option<T>,\n}\n\nimpl<T> Default for Wrap<T> {\n    fn default() -> Self {\n        Self { v: None }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn nondefault_body_refuses() {
        // Probe f5: `5` is not derive-equal — upstream SILENT. Parity.
        let src = "struct Tuned {\n    retries: u32,\n}\n\nimpl Default for Tuned {\n    fn default() -> Self {\n        Self { retries: 5 }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn unknown_ctor_refuses() {
        // Probe f6: a bare unit-struct constructor is not in the
        // recognized set — upstream SILENT. Parity.
        let src = "struct Handle;\n\nstruct Res {\n    h: Handle,\n}\n\nimpl Default for Res {\n    fn default() -> Self {\n        Self { h: Handle }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn cfg_above_impl_refuses() {
        // Probe f7 FIRES upstream — the cfg orphan changes compilation on
        // 32-bit-pointer targets. THE attribute-above refusal.
        let src = "struct Conf {\n    name: String,\n}\n\n#[cfg(target_pointer_width = \"64\")]\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new() }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn rustfmt_skip_above_impl_refuses() {
        // Probe f9 FIRES upstream; the delete would orphan the attribute
        // onto the next item. THE attribute-above refusal.
        let src = "struct Conf {\n    name: String,\n}\n\n#[rustfmt::skip]\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new() }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn doc_comment_above_impl_refuses() {
        // Probe f8: upstream SILENT (documented = intentional); the
        // refusal is parity AND the orphan discipline.
        let src = "struct Conf {\n    name: String,\n}\n\n/// All fields zero.\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new() }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn plain_comment_above_impl_refuses() {
        // A non-doc comment in the gap re-attaches to the next item after
        // the delete — same orphan class, refused.
        let src = "struct Conf {\n    name: String,\n}\n\n// manual zero-default\nimpl Default for Conf {\n    fn default() -> Self {\n        Self { name: String::new() }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn comment_inside_impl_refuses() {
        // The delete would wipe it — the drops_interior_comment law.
        let src = "struct Conf {\n    name: String,\n}\n\nimpl Default for Conf {\n    fn default() -> Self {\n        /* zero */ Self { name: String::new() }\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn other_recognized_refusals_hold() {
        // true / Some(..) / nonzero float / exponent float / arbitrary
        // call — none are derive-equal or in the recognized set.
        for (field, ty) in [
            ("true", "bool"),
            ("Some(0)", "Option<u8>"),
            ("0.5", "f64"),
            ("0.0e5", "f64"),
            ("newly()", "String"),
        ] {
            let src = format!(
                "struct X {{\n    f: {ty},\n}}\n\nimpl Default for X {{\n    fn default() -> Self {{\n        Self {{ f: {field} }}\n    }}\n}}"
            );
            assert!(
                propose_fix(RULE, &src).is_none(),
                "recognized set admitted {field}"
            );
        }
    }

    #[test]
    fn multi_statement_and_extra_item_impls_refuse() {
        let two_stmts = "struct A {\n    x: u32,\n}\n\nimpl Default for A {\n    fn default() -> Self {\n        let x = 0;\n        Self { x }\n    }\n}";
        assert!(propose_fix(RULE, two_stmts).is_none());
        let extra_item = "struct B {\n    x: u32,\n}\n\nimpl Default for B {\n    const NAME: &str = \"B\";\n    fn default() -> Self {\n        Self { x: 0 }\n    }\n}";
        assert!(propose_fix(RULE, extra_item).is_none());
    }

    #[test]
    fn receiver_and_qualifier_shapes_refuse() {
        let with_recv = "struct C {\n    x: u32,\n}\n\nimpl Default for C {\n    fn default(&self) -> Self {\n        Self { x: 0 }\n    }\n}";
        assert!(propose_fix(RULE, with_recv).is_none());
        let unsafe_impl = "struct D {\n    x: u32,\n}\n\nunsafe impl Default for D {\n    fn default() -> Self {\n        Self { x: 0 }\n    }\n}";
        assert!(propose_fix(RULE, unsafe_impl).is_none());
    }

    #[test]
    fn enum_with_fields_and_missing_type_refuse() {
        let variant_with_fields = "enum E {\n    A(u32),\n    B,\n}\n\nimpl Default for E {\n    fn default() -> Self {\n        E::A(0)\n    }\n}";
        assert!(propose_fix(RULE, variant_with_fields).is_none());
        let no_decl =
            "impl Default for Ghost {\n    fn default() -> Self {\n        Ghost\n    }\n}";
        assert!(propose_fix(RULE, no_decl).is_none());
    }

    #[test]
    fn bare_unit_struct_body_refuses() {
        // A bare path naming a unit struct is not in the recognized set
        // (narrower than upstream's omission — the never-wrong direction).
        let src =
            "struct U;\n\nimpl Default for U {\n    fn default() -> Self {\n        U\n    }\n}";
        assert!(propose_fix(RULE, src).is_none());
    }

    #[test]
    fn seed_is_clean() {
        // A plain struct with no Default impl never fires.
        assert!(propose_fix(RULE, "struct Conf {\n    name: String,\n}").is_none());
    }
}
