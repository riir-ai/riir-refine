//! Const-context decline for proposers whose replacement calls a non-const API.
//!
//! `Option::map`, `u64::from`, `?`, `Result::ok` and friends are not callable
//! in const contexts on the pinned toolchain, so the rewrite is E0015/E0658
//! there. Measured 2026-12-26 on 1.99.0 with a runtime twin as the positive
//! control: clippy itself stays silent in const context for `cast_lossless`,
//! `from_str_radix_10`, `manual_map`, `manual_ok_err`, `manual_unwrap_or` and
//! `question_mark`; it still fires for `assert_is_empty`, `manual_checked_ops`
//! and `unnecessary_unwrap`, where only OUR replacement is the invalid part.
//!
//! Absent by design: `manual_range_contains` refuses every const form in its
//! own scope walk; `manual_clamp` and `mem_replace_with_default` only match
//! source shapes that are already non-const. Drop a lint from the list when
//! its replacement API becomes const.

use super::SourceEdit;
use super::helpers::byte_range;
use std::ops::Range;
use syn::File;
use syn::visit::Visit;

const NON_CONST_REPLACEMENTS: &[&str] = &[
    "assert_is_empty",
    "cast_lossless",
    "from_str_radix_10",
    "manual_checked_ops",
    "manual_map",
    "manual_ok_err",
    "manual_unwrap_or",
    "question_mark",
    "unnecessary_unwrap",
];

/// Drop the edits of a non-const-replacement lint that land in const context.
pub(super) fn retain_applicable(lint_name: &str, file: &File, edits: &mut Vec<SourceEdit>) {
    if edits.is_empty() || !NON_CONST_REPLACEMENTS.contains(&lint_name) {
        return;
    }
    let mut scopes = Scopes::default();
    scopes.visit_file(file);
    edits.retain(|edit| !scopes.is_const_at(edit.start));
}

/// Evaluation scopes in visit order. Scopes nest and are recorded before
/// their children, so the LAST one containing an offset is the innermost.
#[derive(Default)]
struct Scopes(Vec<(Range<usize>, bool)>);

impl Scopes {
    fn is_const_at(&self, offset: usize) -> bool {
        self.0
            .iter()
            .rev()
            .find(|(range, _)| range.contains(&offset))
            .is_some_and(|(_, is_const)| *is_const)
    }

    fn push<T: syn::spanned::Spanned>(&mut self, node: &T, is_const: bool) {
        self.0.push((byte_range(node), is_const));
    }
}

impl<'ast> Visit<'ast> for Scopes {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.push(&f.block, f.sig.constness.is_some());
        syn::visit::visit_item_fn(self, f);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        self.push(&f.block, f.sig.constness.is_some());
        syn::visit::visit_impl_item_fn(self, f);
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.push(block, f.sig.constness.is_some());
        }
        syn::visit::visit_trait_item_fn(self, f);
    }

    fn visit_item_const(&mut self, c: &'ast syn::ItemConst) {
        self.push(&c.expr, true);
        syn::visit::visit_item_const(self, c);
    }

    fn visit_impl_item_const(&mut self, c: &'ast syn::ImplItemConst) {
        self.push(&c.expr, true);
        syn::visit::visit_impl_item_const(self, c);
    }

    fn visit_trait_item_const(&mut self, c: &'ast syn::TraitItemConst) {
        if let Some((_, expr)) = &c.default {
            self.push(expr, true);
        }
        syn::visit::visit_trait_item_const(self, c);
    }

    fn visit_item_static(&mut self, s: &'ast syn::ItemStatic) {
        self.push(&s.expr, true);
        syn::visit::visit_item_static(self, s);
    }

    fn visit_expr_const(&mut self, c: &'ast syn::ExprConst) {
        self.push(&c.block, true);
        syn::visit::visit_expr_const(self, c);
    }

    fn visit_expr_repeat(&mut self, r: &'ast syn::ExprRepeat) {
        self.push(&r.len, true);
        syn::visit::visit_expr_repeat(self, r);
    }

    fn visit_type_array(&mut self, a: &'ast syn::TypeArray) {
        self.push(&a.len, true);
        syn::visit::visit_type_array(self, a);
    }

    fn visit_variant(&mut self, v: &'ast syn::Variant) {
        if let Some((_, discriminant)) = &v.discriminant {
            self.push(discriminant, true);
        }
        syn::visit::visit_variant(self, v);
    }

    fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
        self.push(&c.body, false);
        syn::visit::visit_expr_closure(self, c);
    }

    fn visit_expr_async(&mut self, a: &'ast syn::ExprAsync) {
        self.push(&a.block, false);
        syn::visit::visit_expr_async(self, a);
    }
}

#[cfg(test)]
mod tests {
    use super::super::propose_fix;
    use super::NON_CONST_REPLACEMENTS;

    const MAP: &str = "match O { Some(v) => Some(v + 1), None => None }";

    #[test]
    fn every_listed_lint_declines_in_const_fn_and_fires_in_the_runtime_twin() {
        let cases = [
            (
                "assert_is_empty",
                "fn f(v: &Vec<u32>) { assert!(v.is_empty()); }",
            ),
            ("cast_lossless", "fn f(x: u8) -> u64 { x as u64 }"),
            (
                "from_str_radix_10",
                "fn f(s: &str) -> Result<u32, std::num::ParseIntError> { u32::from_str_radix(s, 10) }",
            ),
            (
                "manual_checked_ops",
                "fn f(a: u64, b: u64) -> u64 { if b == 0 { 0 } else { a / b } }",
            ),
            (
                "manual_map",
                "fn f(m: &Option<u64>) -> Option<u64> { match m { Some(v) => Some(*v), None => None } }",
            ),
            (
                "manual_ok_err",
                "fn f(r: Result<u8, u8>) -> Option<u8> { match r { Ok(v) => Some(v), Err(_) => None } }",
            ),
            (
                "manual_unwrap_or",
                "fn f(o: Option<u8>) -> u8 { match o { Some(v) => v, None => 7 } }",
            ),
            (
                "question_mark",
                "fn f(o: Option<u8>) -> Option<u8> { let Some(v) = o else { return None }; Some(v + 1) }",
            ),
            (
                "unnecessary_unwrap",
                "fn f(o: Option<i32>) -> i32 { if o.is_some() { o.unwrap() } else { 0 } }",
            ),
        ];
        assert_eq!(cases.map(|(lint, _)| lint), NON_CONST_REPLACEMENTS);
        for (lint, runtime) in cases {
            assert!(
                propose_fix(lint, runtime).is_some(),
                "{lint}: runtime twin must fire"
            );
            let in_const = format!("const {runtime}");
            assert_eq!(propose_fix(lint, &in_const), None, "{lint}");
        }
    }

    #[test]
    fn const_items_and_blocks_decline() {
        for source in [
            format!("const A: Option<u8> = {MAP};"),
            format!("static A: Option<u8> = {MAP};"),
            format!("impl S {{ const A: Option<u8> = {MAP}; }}"),
            format!("trait T {{ const A: Option<u8> = {MAP}; }}"),
            format!("impl S {{ pub const fn a(&self) -> Option<u8> {{ {MAP} }} }}"),
            format!("fn a() -> Option<u8> {{ const {{ {MAP} }} }}"),
        ] {
            assert_eq!(propose_fix("manual_map", &source), None, "{source}");
        }
        for source in [
            "fn a() { let _ = [0u8; N as usize]; }",
            "struct S { a: [u8; N as usize] }",
            "enum E { A = N as isize }",
        ] {
            assert_eq!(propose_fix("cast_lossless", source), None, "{source}");
        }
    }

    #[test]
    fn runtime_scopes_nested_in_const_still_fire() {
        for source in [
            format!("static A: LazyLock<Option<u8>> = LazyLock::new(|| {MAP});"),
            format!("const fn a() {{ fn b() -> Option<u8> {{ {MAP} }} }}"),
            format!("const _: () = {{ impl S {{ fn b(&self) -> Option<u8> {{ {MAP} }} }} }};"),
        ] {
            let fixed = propose_fix("manual_map", &source).expect(&source);
            assert!(fixed.contains("O.map(|v| v + 1)"), "{fixed}");
        }
    }

    #[test]
    fn const_sibling_does_not_hide_the_runtime_site() {
        let source = format!("const A: Option<u8> = {MAP};\nfn b() -> Option<u8> {{ {MAP} }}");
        let fixed = propose_fix("manual_map", &source).expect("runtime site fires");
        assert_eq!(
            fixed,
            format!("const A: Option<u8> = {MAP};\nfn b() -> Option<u8> {{ O.map(|v| v + 1) }}")
        );
    }
}
