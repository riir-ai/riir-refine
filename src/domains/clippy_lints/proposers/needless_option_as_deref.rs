//! `clippy::needless_option_as_deref` — `Option<&T>::as_deref()` is
//! type-identical to the receiver itself (`as_deref` re-refs the inner
//! deref, and the inner is ALREADY a reference), so the call is a pure
//! method-name deletion (the post-mining-intake solo lane, the
//! riir-deployer `container_probe.rs` measured gap — 2×
//! machine-applicable occurrences, the intake row 2026-11-28
//! zed-b0a76d7c).
//!
//! ## Why the rewrite is type-identity (the FIXABLE bar)
//!
//! std defines `impl Deref for &T { type Target = T }` and
//! `Option::<&T>::as_deref` as `self.as_ref().map(Deref::deref)` — the
//! map re-refs the `&T`, yielding `Option<&T>` again: the SAME type,
//! the SAME value. Deleting `.as_deref()` cannot change compilation or
//! semantics for a receiver that is genuinely `Option<&T>`. The
//! receiver-ident's type is proven parse-only (the `into_iter_on_ref`
//! provenance precedent): an enclosing-fn PARAM whose declared type is
//! EXACTLY `Option<Reference>` — single-segment `Option` wrapping a
//! shared `Type::Reference` — and the ident never rebound in the body
//! (`body_rebinds`, the shared soundness leg).
//!
//! ## The edit form
//!
//! Clippy's own help is the pure deletion ("try: `opt_str`",
//! `MachineApplicable` — probed 2026-12-05, clippy 1.99, temp-crate run:
//! the no-op `Option<&str>` arm fires with `help: try`, the legitimate
//! `Option<String>` arm stays silent, exactly 1 warning). The edit
//! replaces `[receiver.start, method.end)` with the ident verbatim —
//! chain tails (`.unwrap_or(..)`, `match`, `is_none_or`) splice cleanly
//! because the deletion leaves one expression boundary exactly where the
//! call was (the `into_iter_on_ref` splice convention).
//!
//! ## Guards (the bounded fix-space — narrower than clippy, by design)
//!
//! - `Option<String>` receivers REFUSE: `as_deref` there is the
//!   legitimate `String → &str` conversion (`clone_on_copy`'s
//!   String-refusal symmetry). The declared-type gate IS the
//!   discriminator — the parse-only proposer cannot infer, so a
//!   receiver whose annotation is absent (locals, call results, fields,
//!   chains) is unproven and refuses (the documented divergence; real
//!   clippy is typeck-aware, ours fires only the proven subset).
//! - `Option<&mut T>` refuses in v1 (the shared-ref shape is the
//!   measured population; the mut twin is the same no-op but unmeasured).
//! - Locals refuse in v1 even when annotated (the shadowing classes —
//!   a second `let` of the same name flips the type mid-body — out-weigh
//!   the measured gain; the `into_iter_on_ref` unproven-local refusal is
//!   the precedent).
//! - Multi-segment `Option` paths (`std::option::Option<&str>`) refuse —
//!   the conservative direction (the container-head convention).
//! - Method args or a turbofish present refuse (`as_deref` takes none —
//!   their presence means a different call shape).
//! - Provenance does not cross closure boundaries (a same-named closure
//!   param would shadow the fn provenance silently).
//! - The `for`-head refusal class of `into_iter_on_ref` does not apply
//!   here (the deletion cannot birth a new lint — the result type is
//!   unchanged), and the born-lint axis is EMPTY: no corpus rule rewrites
//!   anything INTO `.as_deref()`.

use std::collections::BTreeSet;

use syn::visit::Visit;
use syn::{Expr, ExprMethodCall, File, ItemFn};

use super::SourceEdit;
use super::helpers::{body_rebinds, byte_range};

/// Collect the lint's edits against the original source. Empty = no match.
pub(crate) fn collect_edits(source: &str, file: &File) -> Vec<SourceEdit> {
    let mut scan = Scan {
        source,
        proven: BTreeSet::new(),
        edits: Vec::new(),
    };
    scan.visit_file(file);
    scan.edits
}

struct Scan<'a> {
    /// the original source (the arg-group scan indexes it)
    source: &'a str,
    /// enclosing-fn params proven `Option<&T>`-typed (cleared in closures)
    proven: BTreeSet<String>,
    edits: Vec<SourceEdit>,
}

/// True when the declared type is EXACTLY `Option<&T>`: a single-segment
/// `Option` path (no qself, no leading colon, one segment) whose single
/// generic argument is a SHARED `Type::Reference`. `Option<String>` — the
/// legitimate `as_deref` conversion — refuses here by construction;
/// `Option<&mut T>` refuses (the v1 shared-ref posture); nested
/// `Option<Option<&str>>` refuses (the inner is not a reference).
fn option_shared_ref(ty: &syn::Type) -> bool {
    let syn::Type::Path(p) = ty else { return false };
    if p.qself.is_some() || p.path.leading_colon.is_some() || p.path.segments.len() != 1 {
        return false;
    }
    let seg = &p.path.segments[0];
    if seg.ident != "Option" {
        return false;
    }
    let syn::PathArguments::AngleBracketed(args) = &seg.arguments else {
        return false;
    };
    if args.args.len() != 1 {
        return false;
    }
    let syn::GenericArgument::Type(inner) = &args.args[0] else {
        return false;
    };
    matches!(inner, syn::Type::Reference(r) if r.mutability.is_none())
}

/// Names proven by the enclosing fn's signature: plain typed params only
/// (ref patterns / subpatterns refuse), each verified never rebound in the
/// body (a mid-body `let x = ..` shadow would flip the type — refuse).
fn proven_params(
    inputs: &syn::punctuated::Punctuated<syn::FnArg, syn::token::Comma>,
    block: &syn::Block,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for arg in inputs {
        let syn::FnArg::Typed(p) = arg else { continue };
        let syn::Pat::Ident(pi) = &*p.pat else {
            continue;
        };
        if pi.by_ref.is_some() || pi.subpat.is_some() {
            continue;
        }
        if !option_shared_ref(&p.ty) {
            continue;
        }
        let name = pi.ident.to_string();
        if body_rebinds(block, &name) {
            continue;
        }
        out.insert(name);
    }
    out
}

/// A plain single-segment ident path expression (`x`).
fn plain_ident(e: &Expr) -> Option<String> {
    let Expr::Path(p) = e else { return None };
    if p.qself.is_some()
        || p.path.leading_colon.is_some()
        || p.path.segments.len() != 1
        || !p.path.segments[0].arguments.is_none()
    {
        return None;
    }
    Some(p.path.segments[0].ident.to_string())
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item_fn(&mut self, f: &'ast ItemFn) {
        let saved = std::mem::take(&mut self.proven);
        self.proven.extend(proven_params(&f.sig.inputs, &f.block));
        syn::visit::visit_item_fn(self, f);
        self.proven = saved;
    }

    fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
        // a closure param of the same name would shadow the fn provenance —
        // provenance does not cross the boundary (documented refusal)
        let saved = std::mem::take(&mut self.proven);
        syn::visit::visit_expr_closure(self, c);
        self.proven = saved;
    }

    fn visit_expr_method_call(&mut self, m: &'ast ExprMethodCall) {
        syn::visit::visit_expr_method_call(self, m);
        if m.method != "as_deref" || !m.args.is_empty() || m.turbofish.is_some() {
            return;
        }
        let Some(name) = plain_ident(&m.receiver) else {
            return;
        };
        if !self.proven.contains(&name) {
            return;
        }
        // The end bound consumes the ARG GROUP: the method token alone
        // leaves a bare `()` behind and births a call expression (the
        // fire tests caught exactly that), and the empty-Punctuated span
        // is not reliable. The args are guard-EMPTY, so the source text
        // after the method ident must be `(` ... `)` modulo whitespace —
        // scan for it; any other shape refuses (conservative).
        let mstart = byte_range(&m.method).end;
        let bytes = self.source.as_bytes();
        let mut i = mstart;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'(' {
            return;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b')' {
            return;
        }
        self.edits.push(SourceEdit {
            start: byte_range(m.receiver.as_ref()).start,
            end: i + 1,
            replacement: name,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::propose_fix;

    #[test]
    fn param_fires_and_deletes() {
        let src =
            "pub fn f(opt_str: Option<&str>) -> &str {\n    opt_str.as_deref().unwrap_or(\"?\")\n}";
        let out = propose_fix("needless_option_as_deref", src).expect("matched");
        assert!(out.contains("opt_str.unwrap_or"), "deletion missing: {out}");
        assert!(!out.contains("as_deref"), "old name survived: {out}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn match_tail_splices() {
        // the measured deployer shape: the call feeds a match scrutinee
        let src = "pub fn f(s: Option<&str>) -> String {\n    match s.as_deref() {\n        Some(\"0\") => \"zero\".to_string(),\n        _ => \"other\".to_string(),\n    }\n}";
        let out = propose_fix("needless_option_as_deref", src).expect("matched");
        assert!(
            out.contains("match s {"),
            "match-tail splice missing: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn option_string_param_refuses() {
        // the LEGITIMATE conversion — String → &str — must never fire
        let src = "pub fn f(s: Option<String>) -> &str {\n    s.as_deref().unwrap_or(\"?\")\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn unproven_local_refuses() {
        // locals are out of v1 provenance (documented) — even annotated
        let src = "pub fn f() -> &str {\n    let s: Option<&str> = Some(\"a\");\n    s.as_deref().unwrap_or(\"?\")\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn call_result_refuses() {
        let src = "pub fn f() -> String {\n    std::env::var_os(\"X\").as_deref().unwrap_or_default().to_string_lossy().into_owned()\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn mut_ref_param_refuses() {
        // v1 shared-ref posture only (documented) — the call shape exists,
        // the TYPE gate is what refuses
        let src = "pub fn f(s: Option<&mut String>) -> Option<&mut String> {\n    s.as_deref()\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn multi_segment_option_refuses() {
        let src = "pub fn f(s: std::option::Option<&str>) -> &str {\n    s.as_deref().unwrap_or(\"?\")\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn field_receiver_refuses() {
        // unproven receiver shape (struct field) — parse-invisible type
        let src = "pub struct S<'a> { s: Option<&'a str> }\npub fn f(x: &S) -> &str {\n    x.s.as_deref().unwrap_or(\"?\")\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn closure_body_refuses() {
        // provenance does not cross closure boundaries
        let src =
            "pub fn f(s: Option<&str>) -> Option<&str> {\n    let g = || s.as_deref();\n    g\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn rebinding_refuses() {
        // a mid-body shadow flips the type — the soundness leg refuses
        let src = "pub fn f(s: Option<&str>) -> &str {\n    let s: Option<String> = s.map(String::from);\n    s.as_deref().unwrap_or(\"?\")\n}";
        assert!(propose_fix("needless_option_as_deref", src).is_none());
    }

    #[test]
    fn fix_is_fixpoint_stable() {
        let src =
            "pub fn f(opt_str: Option<&str>) -> &str {\n    opt_str.as_deref().unwrap_or(\"?\")\n}";
        let first = propose_fix("needless_option_as_deref", src).expect("matched");
        assert!(propose_fix("needless_option_as_deref", &first).is_none());
    }
}
