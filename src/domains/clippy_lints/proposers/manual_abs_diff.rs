//! `clippy::manual_abs_diff` — `if a > b { a - b } else { b - a }` →
//! `a.abs_diff(b)` (batch 619, plan 610 — the `manual_abs_diff` mining lane;
//! reservation holder zed-2d064141@amo's T0 diagnostic recorded the probe
//! matrix, this lane's T1 completed the pinned-source read and the fixture
//! battery, T2 authors the row).
//!
//! ## The firing surface (probe-pinned on the INSTALLED driver, clippy
//! 0.1.99 / rustc 1.99.0, fresh builds, 2026-12-28)
//!
//! The lint fires on the if-else whose arms are the two mirrored
//! subtractions of the condition's operands — all EIGHT condition forms of
//! the four ordering operators (`a > b`, `b > a`, `a < b`, `b < a`, `a >=
//! b`, `b >= a`, `a <= b`, `b <= a`) fire, paren-wrapped arms
//! (`{ (a - b) }`) and a paren-wrapped condition (`if (a > b)`) fire, and
//! the shape fires nested inside another if. The EMITTED form is uniform:
//! the receiver is the FIRST ARM's LEFT operand and the argument is its
//! right — `if b > a { b - a } else { a - b }` → `b.abs_diff(a)` and
//! `if a <= b { b - a } else { a - b }` → `b.abs_diff(a)`, i.e. always
//! `greater.abs_diff(lesser)` after normalizing the condition (probe:
//! every one of the eight forms emits the first-arm-left receiver).
//! Cast operands fire with the paren-form receiver (`(x as u8).abs_diff(b)`
//! — `as` binds tighter than `.` only in operator position; the method
//! must not group into the cast type, the `is_postfix_safe` cast
//! exclusion).
//!
//! - COMPLEXITY group, WARN-BY-DEFAULT at the installed driver (the
//!   group-mute census: `-A clippy::complexity` silences it, `-A
//!   clippy::style` does NOT — probe 2026-12-28), so every corpus gate
//!   posture sees it without arming flags.
//! - Upstream's suggestion is the plain `L.abs_diff(R)` text (help:
//!   replace with `abs_diff`), applied by `cargo clippy --fix`.
//! - Silent shapes (probe-pinned): SIGNED operands (i8/i64/i128/isize —
//!   `abs_diff` on signed ints returns the UNSIGNED type, so the rewrite
//!   changes the fn's return type), FLOATS (no `abs_diff` on `f32`/`f64`
//!   at 1.99), `!=` conditions, the INCONSISTENT arm order
//!   (`if a > b { b - a } else { a - b }` — the value-flip shape upstream
//!   refuses), statement-block arms, match shapes, DIRECT call/method
//!   operands (`c.take()`, `f()` — upstream is evaluation-count aware),
//!   custom `Sub` types without `abs_diff`, MSRV < 1.60 consumers (the
//!   lint itself goes MSRV-aware-silent there and `incompatible_msrv`
//!   fires on the hand fix).
//! - `Duration::abs_diff` (1.81) exists but takes a `Duration` — outside
//!   this integer pattern's reach; floats carry no `abs_diff` at all.
//!
//! ## Why the rewrite is value-identical on u8 (the FIXABLE bar)
//!
//! `u8::abs_diff`'s pinned body (`core/src/num/uint_macros.rs` at the
//! 1.99.0 source surface, `#[stable(feature = "int_abs_diff", since =
//! "1.60.0")]`):
//!
//! ```text
//! pub const fn abs_diff(self, other: Self) -> Self {
//!     if size_of::<Self>() == 1 {
//!         (self as i32).wrapping_sub(other as i32).unsigned_abs() as Self
//!     } else {
//!         if self < other { other - self } else { self - other }
//!     }
//! }
//! ```
//!
//! For every u8 pair `(a, b)` the i32-widened `unsigned_abs` of the
//! difference is the mathematical `|a - b|`, and the manual shape's
//! subtraction only runs in the non-overflow direction (`a > b` ⇒ `a - b`
//! fits; else `b - a` fits) — the two spellings return the same value for
//! EVERY pair, under BOTH overflow postures (probe: identical lint counts
//! and a 5-case boundary parity test `(0,255)/(255,0)/(128,128)/…` green
//! with `-C overflow-checks=on` and off). The `size_of == 1` arm is the
//! lint's own motivation — the wide-typed form lets LLVM emit `psadbw`
//! when the loop autovectorizes, a PERF identity on top of the value one.
//! The wider unsigned bodies are the branch form — LITERALLY the manual
//! shape — which is why this rule stays u8-only without losing any value
//! guarantee: the wider shapes are upstream-fired but stay for
//! clippy/manual in v1 (the plan-610 scope; widening is a trivial
//! follow-up, the typed-proof machinery is width-generic).
//!
//! ## Guards (the bounded fix-space)
//!
//! - BOTH operands must be PROVABLY u8 at the syntax level (the
//!   `manual_is_multiple_of` machinery narrowed to one width): a `: u8`
//!   typed fn parameter, a typed `let (: u8)` binding (the scan is
//!   deliberately name-based — shadowing a u8-typed name with a signed or
//!   custom-typed binding false-fires, and that class is E0308/E0599 under
//!   PLAIN check, i.e. verify-backstopped; a shadow by another UNSIGNED
//!   width is still value-correct because every unsigned `abs_diff` body
//!   is the manual shape), a `u8`-suffixed int literal, an `as u8` cast,
//!   or arithmetic unification (one proven-u8 side proves the result).
//!   Everything else (untyped/ambiguous literals, field accesses, method
//!   returns, generics, custom types) stays SILENT — the residual
//!   divergence vs the type-aware oracle is conservative, the
//!   `manual_is_multiple_of` precedent.
//! - BOTH operands must pass the shared [`is_pure_expr`] whitelist (plus
//!   the int-`as` cast, a value transform with zero effects and zero
//!   traps) — the T0-recorded `Cell::take` counterexample class: the
//!   pattern duplicates each operand into the condition and an arm, and a
//!   side-effecting operand's evaluation count/order must not be
//!   rearranged by a syntax-blind proposer. Upstream is type-count aware
//!   and silent there; this guard closes the same gap from the syntax
//!   side.
//! - The arm order must be CONSISTENT with the condition (`greater - lesser`
//!   first): the flipped shape computes the wrapped WRONG value today and
//!   upstream refuses it — rewriting it would silently fix (change) a
//!   broken computation instead of flagging it.
//! - Statement-block arms (`{ let d = a - b; d }`) refuse (upstream
//!   silent); the else arm must be a block holding exactly the mirrored
//!   subtraction — `else if` chains refuse v1 (upstream may fold them;
//!   conservative).
//! - Attributes on the if refuse (the cfg-swapped rewrite class).
//! - Self-recursion guard (the Issue 031 H1 class, `manual_is_multiple_of`'s
//!   twin): `if self > b { self - b } else { b - self }` inside
//!   `fn abs_diff` would rewrite to a call of itself — infinite recursion
//!   the compile gate is structurally blind to (it compiles fine).
//!   Refused like the model rule's `is_multiple_of` twin.
//! - MSRV note: `abs_diff` stabilized 1.60; the corpus's pinned driver
//!   (1.99/1.91 floor) is inside the window, and the lint's own
//!   MSRV-awareness is the outer gate — a pre-1.60 consumer never gets
//!   the oracle anchor. The emitted `u8::abs_diff` call compiles from
//!   1.60; the verify gate is the sanctioned revert path for anything
//!   older (never exercised at the workspace pin).
//!
//! Born-lint axis: EMPTY — no corpus rule rewrites anything INTO the
//! if-else subtraction shape (the born-lint note convention).

use std::collections::HashSet;

use super::helpers::{is_postfix_safe, is_pure_expr};
use super::{SourceEdit, edit, src};
use quote::ToTokens;
use syn::visit::Visit;
use syn::{BinOp, Expr, ExprIf, File, ItemFn, Lit, Stmt};

/// Collect the lint's edits against the original source. Empty = no match.
pub(crate) fn collect_edits(source: &str, file: &File) -> Vec<SourceEdit> {
    let mut v = Collector {
        source,
        edits: Vec::new(),
        fn_stack: Vec::new(),
        u8_idents: Vec::new(),
    };
    v.visit_file(file);
    v.edits
}

struct Collector<'a> {
    source: &'a str,
    edits: Vec<SourceEdit>,
    /// Innermost-last stack of enclosing function names (Issue 031 H1).
    fn_stack: Vec<String>,
    /// Innermost-last stack of per-fn ident sets whose type is PROVABLY
    /// `u8` at the syntax level (typed fn parameters + typed `let`
    /// bindings). Guards the signed/ambiguous-integer classes — see the
    /// module doc. The scan is name-based (the `manual_is_multiple_of`
    /// disclosure): a shadow by another UNSIGNED width stays value-correct;
    /// a shadow by a signed/custom type breaks check-visibly and the
    /// verify gate reverts it.
    u8_idents: Vec<HashSet<String>>,
}

/// Is this a path type naming exactly `u8`?
fn is_u8_path(ty: &syn::Type) -> bool {
    let syn::Type::Path(tp) = ty else {
        return false;
    };
    tp.path.get_ident().is_some_and(|id| id == "u8")
}

/// Collect the fn's provably-u8 idents: typed parameters + typed `let`
/// bindings (body-wide, name-based — see the field doc).
fn collect_u8_idents(sig: &syn::Signature, body: Option<&syn::Block>) -> HashSet<String> {
    let mut set = HashSet::new();
    for input in &sig.inputs {
        if let syn::FnArg::Typed(pat) = input {
            if let syn::Pat::Ident(pi) = &*pat.pat {
                if is_u8_path(&pat.ty) {
                    set.insert(pi.ident.to_string());
                }
            }
        }
    }
    if let Some(body) = body {
        collect_u8_lets(&body.stmts, &mut set);
    }
    set
}

fn collect_u8_lets(stmts: &[Stmt], set: &mut HashSet<String>) {
    for stmt in stmts {
        match stmt {
            Stmt::Local(local) if let syn::Pat::Type(pt) = &local.pat => {
                if is_u8_path(&pt.ty) {
                    if let syn::Pat::Ident(pi) = &*pt.pat {
                        set.insert(pi.ident.to_string());
                    }
                }
            }
            // Nested fns carry their own scopes; merge is conservative.
            Stmt::Item(syn::Item::Fn(inner)) => {
                let nested = collect_u8_idents(&inner.sig, Some(&inner.block));
                set.extend(nested);
            }
            _ => {}
        }
    }
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_item_fn(&mut self, i: &'ast ItemFn) {
        self.fn_stack.push(i.sig.ident.to_string());
        self.u8_idents
            .push(collect_u8_idents(&i.sig, Some(&i.block)));
        syn::visit::visit_item_fn(self, i);
        self.u8_idents.pop();
        self.fn_stack.pop();
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        self.fn_stack.push(i.sig.ident.to_string());
        self.u8_idents
            .push(collect_u8_idents(&i.sig, Some(&i.block)));
        syn::visit::visit_impl_item_fn(self, i);
        self.u8_idents.pop();
        self.fn_stack.pop();
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        self.fn_stack.push(i.sig.ident.to_string());
        let body = i.default.as_ref();
        self.u8_idents.push(collect_u8_idents(&i.sig, body));
        syn::visit::visit_trait_item_fn(self, i);
        self.u8_idents.pop();
        self.fn_stack.pop();
    }

    fn visit_expr_if(&mut self, i: &'ast ExprIf) {
        syn::visit::visit_expr_if(self, i);
        if !i.attrs.is_empty() {
            return;
        }
        let Some((greater, lesser)) = normalized_ordering(&i.cond) else {
            return;
        };
        // Peel redundant operand parens ONCE (the condition side may carry
        // them, the arms may not — `(a) > b { a - b }` and `(x as u8) > b`
        // are the peeled shapes; the EMISSION uses the peeled text).
        let greater = peel_parens(greater);
        let lesser = peel_parens(lesser);
        let (Some(arm1), Some(arm2)) = (arm_expr(&i.then_branch), else_arm_expr(i)) else {
            return;
        };
        // Consistency: the first arm must subtract the condition's greater
        // side from the lesser one, and the else arm the mirror. The
        // flipped shape computes the wrapped WRONG value today; upstream
        // refuses it and so do we (the fix would silently repair a broken
        // computation).
        if !is_subtraction_of(arm1, greater, lesser) || !is_subtraction_of(arm2, lesser, greater) {
            return;
        }
        // (the arms are peeled inner exprs — attrs live on the block's
        // statement, which the single-expr-arm contract already refuses
        // via the `(e, None)` tuple shape: an attributed statement parses
        // with attrs on the Stmt, and syn's Stmt::Expr carries none, so a
        // `#[cfg]`-attributed arm body arrives as a STMT WITH ATTRS + expr
        // — which the one-stmt slice match still admits. Guard on the
        // block's stmt attrs instead: refuse any attribute anywhere in
        // the two arm blocks.)
        if has_attrs(&i.then_branch) || else_has_attrs(i) {
            return;
        }
        // The u8 proof + purity on BOTH operands (the T0 `Cell::take`
        // hazard: the pattern duplicates each operand into the condition
        // and an arm — a side-effecting operand's evaluation must not be
        // rearranged).
        let u8 = self.u8_idents.last();
        if !provable_u8(greater, u8) || !provable_u8(lesser, u8) {
            return;
        }
        if !operand_safe(greater) || !operand_safe(lesser) {
            return;
        }
        let (Some(recv), Some(arg)) = (src(self.source, greater), src(self.source, lesser)) else {
            return;
        };
        // Issue 031 H1: `if self > b { self - b } else { b - self }` inside
        // `fn abs_diff` rewrites to an infinite self-call — refuse.
        if recv == "self" && self.fn_stack.last().is_some_and(|f| f == "abs_diff") {
            return;
        }
        let recv_text = if is_postfix_safe(greater) {
            recv
        } else {
            format!("({recv})")
        };
        self.edits
            .push(edit(i, format!("{recv_text}.abs_diff({arg})")));
    }
}

/// Peel paren layers, then accept ONLY the four ordering operators;
/// returns `(greater, lesser)` per the operator's direction (`a > b` and
/// `a >= b` → `(a, b)`; `a < b` and `a <= b` → `(b, a)`). `==`/`!=`/logic
/// ops mean something else — `None`.
fn normalized_ordering(cond: &Expr) -> Option<(&Expr, &Expr)> {
    let mut cur = cond;
    while let Expr::Paren(p) = cur {
        cur = &p.expr;
    }
    let Expr::Binary(b) = cur else {
        return None;
    };
    let (left, right) = match b.op {
        BinOp::Gt(_) | BinOp::Ge(_) => (&b.left, &b.right),
        BinOp::Lt(_) | BinOp::Le(_) => (&b.right, &b.left),
        _ => return None,
    };
    Some((left, right))
}

/// The `then` block must hold EXACTLY one expression statement (bare or
/// paren-wrapped, peeled) — statement arms refuse (upstream silent).
fn arm_expr(block: &syn::Block) -> Option<&Expr> {
    let [Stmt::Expr(e, None)] = block.stmts.as_slice() else {
        return None;
    };
    Some(peel_parens(e))
}

/// The else arm must be a BLOCK holding exactly one expression — `else if`
/// chains refuse v1 (upstream may fold them; conservative).
fn else_arm_expr(i: &ExprIf) -> Option<&Expr> {
    let (_, else_e) = i.else_branch.as_ref()?;
    let Expr::Block(b) = else_e.as_ref() else {
        return None;
    };
    arm_expr(&b.block)
}

fn peel_parens(mut e: &Expr) -> &Expr {
    while let Expr::Paren(p) = e {
        e = &p.expr;
    }
    e
}

/// Any attribute attached anywhere inside the arm block (the cfg-swapped
/// arm class — the rewrite would drop the attribute). Walked through the
/// syn tree because `syn::Expr` does not carry `attrs` uniformly in
/// statement position.
fn has_attrs(block: &syn::Block) -> bool {
    struct Seeker {
        found: bool,
    }
    impl<'ast> syn::visit::Visit<'ast> for Seeker {
        fn visit_attribute(&mut self, _i: &'ast syn::Attribute) {
            self.found = true;
        }
    }
    let mut s = Seeker { found: false };
    syn::visit::Visit::visit_block(&mut s, block);
    s.found
}

fn else_has_attrs(i: &ExprIf) -> bool {
    let (_, else_e) = i.else_branch.as_ref().unwrap();
    if let Expr::Block(b) = else_e.as_ref() {
        has_attrs(&b.block)
    } else {
        true // else-if chains refuse anyway
    }
}

/// Is `e` a subtraction binary whose left/right operand texts equal
/// `want_left`/`want_right`'s? (Token equality after paren-peeling — the
/// arms may carry redundant parens the condition doesn't: the probe-pinned
/// upstream surface peels them.)
fn is_subtraction_of(e: &Expr, want_left: &Expr, want_right: &Expr) -> bool {
    let Expr::Binary(b) = e else {
        return false;
    };
    if !matches!(b.op, BinOp::Sub(_)) {
        return false;
    }
    src_equality(peel_parens(&b.left), peel_parens(want_left))
        && src_equality(peel_parens(&b.right), peel_parens(want_right))
}

/// Text equality of two expressions' source slices (any pure-whitespace
/// normalization is intentionally absent — a formatting-different spelling
/// of the same operand refuses, conservative).
fn src_equality(a: &Expr, b: &Expr) -> bool {
    // Token-stream string equality — same byte fidelity for the shapes this
    // matcher admits (idents, literals, casts, paren/arithmetic compositions
    // contain no comments).
    a.to_token_stream().to_string() == b.to_token_stream().to_string()
}
/// Can the operand's type be proven `u8` from syntax alone? See the module
/// doc. Anything unproven stays silent.
fn provable_u8(e: &Expr, u8_idents: Option<&HashSet<String>>) -> bool {
    match e {
        Expr::Paren(p) => provable_u8(&p.expr, u8_idents),
        Expr::Cast(c) => is_u8_path(&c.ty) && operand_safe(&c.expr),
        Expr::Lit(l) => match &l.lit {
            Lit::Int(i) => i.suffix().trim_start_matches('_') == "u8",
            _ => false,
        },
        // Arithmetic operands unify — one provably-u8 side proves the
        // result (`a + 1` with `a: u8` is u8).
        Expr::Binary(b)
            if matches!(
                b.op,
                BinOp::Add(_) | BinOp::Sub(_) | BinOp::Mul(_) | BinOp::Div(_) | BinOp::Rem(_)
            ) =>
        {
            provable_u8(&b.left, u8_idents) || provable_u8(&b.right, u8_idents)
        }
        Expr::Path(p) => p
            .path
            .get_ident()
            .is_some_and(|id| u8_idents.is_some_and(|set| set.contains(id.to_string().as_str()))),
        _ => false,
    }
}

/// The T0 hazard guard: the pattern duplicates each operand into the
/// condition and an arm, so the operand must be side-effect-free — the
/// shared purity whitelist PLUS the integer `as` cast (a value transform
/// with zero effects and zero traps; the shared whitelist predates this
/// rule and stays untouched). Parens peel first (a `Paren(Cast)` operand
/// is the cast, not an opaque wrapper).
fn operand_safe(e: &Expr) -> bool {
    let e = peel_parens(e);
    if is_pure_expr(e) {
        return true;
    }
    matches!(e, Expr::Cast(c) if is_pure_expr(c.expr.as_ref()))
}

#[cfg(test)]
mod tests {
    use super::super::propose_fix;

    // ── FIRES ──

    #[test]
    fn plain_gt_form_fires() {
        let input = "fn f(a: u8, b: u8) -> u8 { if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(out.contains("a.abs_diff(b)"), "fix not produced: {out}");
        assert!(!out.contains("if a > b"), "if remains: {out}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn reversed_condition_emits_first_arm_left() {
        // `if b > a { b - a }` — the receiver is the FIRST ARM's left.
        let input = "fn f(a: u8, b: u8) -> u8 { if b > a { b - a } else { a - b } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(out.contains("b.abs_diff(a)"), "receiver flipped: {out}");
    }

    #[test]
    fn lt_form_emits_first_arm_left() {
        let input = "fn f(a: u8, b: u8) -> u8 { if a < b { b - a } else { a - b } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(
            out.contains("b.abs_diff(a)"),
            "lt form receiver wrong: {out}"
        );
    }

    #[test]
    fn weak_operators_fire() {
        for (cond, expect) in [
            ("a >= b { a - b } else { b - a }", "a.abs_diff(b)"),
            ("a <= b { b - a } else { a - b }", "b.abs_diff(a)"),
        ] {
            let input = format!("fn f(a: u8, b: u8) -> u8 {{ if {cond} }}");
            let out = propose_fix("manual_abs_diff", &input).expect("matched");
            assert!(out.contains(expect), "{cond} -> missing {expect}: {out}");
        }
    }

    #[test]
    fn paren_arms_and_condition_fire() {
        let input = "fn f(a: u8, b: u8) -> u8 { if (a > b) { (a - b) } else { (b - a) } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(out.contains("a.abs_diff(b)"), "paren form lost: {out}");
        assert!(!out.contains("(a - b)"), "paren arm remains: {out}");
    }

    #[test]
    fn suffixed_literals_fire() {
        let input = "fn f() -> u8 { if 10u8 > 5u8 { 10u8 - 5u8 } else { 5u8 - 10u8 } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(
            out.contains("10u8.abs_diff(5u8)"),
            "literal receiver lost: {out}"
        );
    }

    #[test]
    fn cast_operand_parenforms_the_receiver() {
        // Probe-exact: upstream emits `(x as u8).abs_diff(b)` — the method
        // must not group into the cast type.
        let input = "fn f(x: i32, b: u8) -> u8 { if (x as u8) > b { (x as u8) - b } else { b - (x as u8) } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(
            out.contains("(x as u8).abs_diff(b)"),
            "cast receiver lost: {out}"
        );
    }

    #[test]
    fn typed_let_bindings_fire() {
        let input = "fn f(x: u8, y: u8) -> u8 { let a: u8 = x; let b: u8 = y; if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(out.contains("a.abs_diff(b)"), "typed-let fire lost: {out}");
    }

    #[test]
    fn arithmetic_operand_parenforms() {
        // Upstream parity: pure arithmetic operands fire with the paren
        // form `(a + 1).abs_diff(b + 1)` (probe 2026-12-28); the eval
        // count is preserved (condition copy + arm copy on BOTH sides of
        // the rewrite).
        let input = "fn f(a: u8, b: u8) -> u8 { if a + 1 > b + 1 { a + 1 - (b + 1) } else { b + 1 - (a + 1) } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(
            out.contains("(a + 1).abs_diff(b + 1)"),
            "arith form lost: {out}"
        );
    }

    #[test]
    fn nested_if_fires_on_the_inner_shape() {
        let input = "fn f(a: u8, b: u8) -> u8 { if a != b { if a > b { a - b } else { b - a } } else { 0 } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(out.contains("a.abs_diff(b)"), "nested fire lost: {out}");
        // The OUTER if stays (its shape is not the lint's).
        assert!(out.contains("if a != b"), "outer if rewritten: {out}");
    }

    // ── REFUSES ──

    #[test]
    fn signed_operands_refuse() {
        // Signed `abs_diff` returns the UNSIGNED type — the rewrite would
        // change the fn's return type (the upstream-silent class).
        let input = "fn f(a: i8, b: i8) -> i8 { if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "signed fired: {out:?}");
    }

    #[test]
    fn float_operands_refuse() {
        let input = "fn f(a: f32, b: f32) -> f32 { if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "float fired: {out:?}");
    }

    #[test]
    fn unsuffixed_literals_refuse() {
        let input = "fn f() -> u8 { if 10 > 5 { 10 - 5 } else { 5 - 10 } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "ambiguous literal fired: {out:?}");
    }

    #[test]
    fn wider_unsigned_refuses_v1() {
        // The plan-610 u8-only scope: upstream fires usize; the wider
        // shapes stay for clippy/manual v1 (the disclosed conservative
        // divergence — the widening is width-generic follow-up work).
        let input = "fn f(a: usize, b: usize) -> usize { if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(
            out.is_none(),
            "usize fired outside the u8-only scope: {out:?}"
        );
    }

    #[test]
    fn inconsistent_arm_order_refuses() {
        // The value-flip shape computes the wrapped WRONG value today;
        // upstream refuses and so do we (the fix would silently repair a
        // broken computation).
        let input = "fn f(a: u8, b: u8) -> u8 { if a > b { b - a } else { a - b } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "inconsistent arms fired: {out:?}");
    }

    #[test]
    fn ne_condition_refuses() {
        let input = "fn f(a: u8, b: u8) -> u8 { if a != b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "!= fired: {out:?}");
    }

    #[test]
    fn statement_arm_refuses() {
        let input = "fn f(a: u8, b: u8) -> u8 { if a > b { let d = a - b; d } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "stmt arm fired: {out:?}");
    }

    #[test]
    fn call_operand_refuses() {
        // The T0 `Cell::take` hazard class: the pattern duplicates each
        // operand into the condition and an arm; a side-effecting operand's
        // evaluation must not be rearranged. Upstream is evaluation-count
        // aware and silent; so are we.
        let input =
            "fn f() -> u8 { 9 } fn g(b: u8) -> u8 { if f() > b { f() - b } else { b - f() } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "call operand fired: {out:?}");
    }

    #[test]
    fn field_access_operand_refuses() {
        // Unprovable type at the syntax level (parse-valid fixture).
        let input = "struct S { x: u8 } fn f(s: &S, b: u8) -> u8 { if s.x > b { s.x - b } else { b - s.x } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "field access fired: {out:?}");
    }

    #[test]
    fn custom_type_refuses() {
        let input = "#[derive(Clone, Copy, PartialEq, PartialOrd)] struct W(u8); fn f(a: W, b: W) -> W { if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "custom type fired: {out:?}");
    }

    #[test]
    fn self_recursion_inside_abs_diff_refuses() {
        // Issue 031 H1 twin: an INHERENT `fn abs_diff(&self, …)` whose body
        // matches on the receiver — the rewrite would emit
        // `<receiver>.abs_diff(..)`, which resolves to the impl's own
        // method and recurses forever (compiles fine, diverges). Exercised
        // through the typed-self shape (`self: u8` parses; the u8-proof
        // would pass and the fn-name guard must stop it).
        let input = "struct W;\nimpl W { fn abs_diff(self: u8, b: u8) -> u8 { if self > b { self - b } else { b - self } } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "self-recursion fired: {out:?}");
    }

    #[test]
    fn else_if_chain_refuses() {
        let input =
            "fn f(a: u8, b: u8) -> u8 { if a > b { a - b } else if b > a { b - a } else { 0 } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "else-if chain fired: {out:?}");
    }

    #[test]
    fn attributed_arm_refuses() {
        let input =
            "fn f(a: u8, b: u8) -> u8 { if a > b { #[allow(unused)] a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "attributed arm fired: {out:?}");
    }

    #[test]
    fn attributed_if_refuses() {
        let input = "fn f(a: u8, b: u8) -> u8 { #[cfg(unix)] if a > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "attributed if fired: {out:?}");
    }

    #[test]
    fn shadowed_unsigned_width_stays_value_correct() {
        // The name-based scan's disclosed class: the binding is shadowed by
        // another UNSIGNED width (typed inner bindings — an UNTYPED shadow
        // is an ambiguous literal at the syntax level and refuses, the
        // next test) — the emitted call is still value-correct (every
        // unsigned abs_diff body IS the manual branch form), so the fire
        // stands; a shadow by a SIGNED/custom type breaks check-visibly
        // and the verify gate reverts it (the module doc).
        // Parse-only fixture: the mixed-width comparison would not
        // compile — the point is the name-based scan's disclosed class,
        // not a compilable witness.
        let input = "fn f(x: u8) -> u8 { let a: u8 = x; let b: u8 = 3; { let a: u16 = 5; if a > b { a - b } else { b - a } } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(
            out.contains("a.abs_diff(b)"),
            "shadowed-unsigned fire lost: {out}"
        );
    }

    #[test]
    fn shadowing_by_untyped_binding_refuses() {
        // The inner shadow is UNTYPED — an ambiguous integer at the syntax
        // level; the u8 proof must not ride the outer binding's name.
        let input = "fn f(x: u8) -> u8 { let a: u8 = x; { let a = 5; let b = 3; if a > b { a - b } else { b - a } } }";
        let out = propose_fix("manual_abs_diff", input);
        assert!(out.is_none(), "untyped shadow fired: {out:?}");
    }

    #[test]
    fn paren_wrapped_condition_operand_fires() {
        // The condition operand carries redundant parens the arm lacks —
        // upstream fires (the paren-peel parity) and the emitted form uses
        // the PEELED text.
        let input = "fn f(a: u8, b: u8) -> u8 { if (a) > b { a - b } else { b - a } }";
        let out = propose_fix("manual_abs_diff", input).expect("matched");
        assert!(
            out.contains("a.abs_diff(b)"),
            "paren-cond operand lost: {out}"
        );
        assert!(!out.contains("(a).abs_diff"), "unpeeled receiver: {out}");
    }
}
