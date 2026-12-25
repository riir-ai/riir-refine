//! `clippy::manual_range_contains` — `x >= 3 && x <= 5` →
//! `(3..=5).contains(&x)` (+ the exclusive `x > lo && x < hi` →
//! `(lo..hi).contains(&x)` twin and both mirrored operand orders)
//! (Batch 158 / Plan 149 — the frontier-lead mining pack IV; family fixture
//! verified to fire exactly this lint under all+pedantic+nursery, 2026-09-18).
//!
//! ## Why the rewrite is identity (the FIXABLE bar)
//!
//! `lo <= x && x <= hi` ≡ `(lo..=hi).contains(&x)` for EVERY `PartialOrd`
//! by std's own definition — `RangeInclusive::contains` is
//! `matches!(start.partial_cmp(item), Less | Equal) &&
//! matches!(item.partial_cmp(end), Less | Equal))`, i.e. exactly
//! `!(start > item) && !(item > end)`… the same two leg comparisons
//! (NaN: both sides `None`→false on both forms; ±∞: equal both sides).
//! The exclusive twin `lo < x && x < hi` ≡ `(lo..hi).contains(&x)`
//! identically (`Range::contains` = strictly-less both legs).
//!
//! The COMPILE-DIRECTION hole — a custom `E: PartialOrd<L>` (mixed types)
//! compiles the original but needs `L: PartialOrd<E>` for the range form —
//! is closed by SIGNATURE DERIVATION (the `slice_param_heads_over`
//! pattern): the shared operand must be a fn/impl-method param with an
//! EXPLICIT numeric/char/bool annotation, never rebound, and the bounds
//! must be LITERALS (int/float/char, optional sign). Then both range ends
//! unify with the operand's scalar type and every comparison impl in play
//! is same-type — the rewrite compiles and is value-identical whenever
//! the input did. Documented narrower-than-clippy divergence: variable
//! bounds (`x >= lo && x <= hi` with `lo`/`hi` bindings — clippy fires,
//! type-aware) refuse pending the same derivation for both bound idents.
//!
//! Shape: the `&&` of EXACTLY two comparison sub-expressions whose shared
//! operand text is byte-identical (the `identity_op` operand-text
//! precedent) and appears on the LEFT of both (`x >= lo && x <= hi` /
//! `x > lo && x < hi`) or the RIGHT of both (`lo <= x && hi >= x` /
//! `lo < x && hi > x`). Mixed >=/< pairs (`x >= lo && x < hi`) refuse —
//! no std range type is half-closed. Guards: leading-`&` operands refuse
//! (the emit would need `&&x`); attrs/turbofish N/A (plain comparisons);
//! comments inside the deleted glue (the operators + `&&`) refuse — the
//! three operand texts ride VERBATIM.
//!
//! The rewritten expr has the same `bool` type in every context the
//! original appeared in (if/while conditions, tail expressions, args,
//! nested `&&`/`||` chains — the emit replaces the whole `&&` node).

use std::collections::BTreeMap;

use syn::visit::Visit;
use syn::{BinOp, Expr, ExprBinary, File, ImplItemFn, ItemFn};

use super::helpers::{byte_range, drops_interior_comment, scalar_param_heads_over};
use super::{SourceEdit, edit};

/// The scalar annotations `manual_range_contains` admits (the clean
/// same-type `PartialOrd` set — no `&str`/`String`: cross-type str
/// comparisons are `PartialOrd<&str>`/`PartialOrd<str>` impl pairs the range
/// form does not mirror).
const RANGE_SCALARS: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
    "f64", "bool", "char",
];

/// Collect the lint's edits against the original source. Empty = no match.
pub(crate) fn collect_edits(source: &str, file: &File) -> Vec<SourceEdit> {
    let mut v = Collector {
        source,
        edits: Vec::new(),
        proven: BTreeMap::new(),
    };
    v.visit_file(file);
    // The OR-chain walk revisits every inner `||` node of a chain; each
    // node's flatten yields the same pair candidates. Dedup by byte span —
    // the && lane never overlaps (each node IS its own rewrite), so the
    // dedup is a no-op there.
    let mut seen = std::collections::BTreeSet::<(usize, usize)>::new();
    let mut out = Vec::with_capacity(v.edits.len());
    for e in v.edits {
        let key = (e.start, e.end);
        if seen.insert(key) {
            out.push(e);
        }
    }
    out.shrink_to_fit();
    out
}

struct Collector<'a> {
    source: &'a str,
    edits: Vec<SourceEdit>,
    /// Signature-proven scalar bindings of the enclosing fn (type text).
    proven: BTreeMap<String, String>,
}

impl<'ast> Visit<'ast> for Collector<'ast> {
    fn visit_item_fn(&mut self, f: &'ast ItemFn) {
        self.visit_body(&f.sig, &f.block);
    }

    fn visit_impl_item_fn(&mut self, f: &'ast ImplItemFn) {
        self.visit_body(&f.sig, &f.block);
    }

    // A binding in a nested constant can shadow a proven runtime parameter.
    fn visit_expr_const(&mut self, _: &'ast syn::ExprConst) {}
    fn visit_item_const(&mut self, _: &'ast syn::ItemConst) {}
    fn visit_item_static(&mut self, _: &'ast syn::ItemStatic) {}

    fn visit_expr_binary(&mut self, b: &'ast ExprBinary) {
        syn::visit::visit_expr_binary(self, b);
        if matches!(b.op, BinOp::Or(_)) {
            self.push_or_edits(b);
            return;
        }
        if let Some(replacement) = self.try_rewrite(b) {
            self.edits.push(edit(b, replacement));
        }
    }
}

impl<'ast> Collector<'ast> {
    fn visit_body(&mut self, sig: &'ast syn::Signature, block: &'ast syn::Block) {
        // Range::contains and RangeInclusive::contains are non-const on Rust 1.99.
        if sig.constness.is_some() {
            return;
        }
        let saved = std::mem::replace(
            &mut self.proven,
            scalar_param_heads_over(sig.inputs.iter(), block),
        );
        self.visit_block(block);
        self.proven = saved;
    }

    fn try_rewrite(&self, b: &ExprBinary) -> Option<String> {
        if !matches!(b.op, BinOp::And(_)) {
            return None;
        }
        let (l, lop) = as_cmp(&b.left)?;
        let (r, rop) = as_cmp(&b.right)?;

        // Form A — shared operand on the LEFT of both comparisons:
        // `x >= lo && x <= hi` (inclusive) / `x > lo && x < hi` (exclusive).
        let formed = match (lop, rop) {
            (BinOp::Ge(_), BinOp::Le(_)) => Some((l.0, r.0, l.1, r.1, true)),
            (BinOp::Gt(_), BinOp::Lt(_)) => Some((l.0, r.0, l.1, r.1, false)),
            _ => None,
        };
        let (lx, rx, lo, hi, inclusive) = match formed {
            Some(tuple) => tuple,
            // Form B — shared operand on the RIGHT of both:
            // `lo <= x && hi >= x` (inclusive) / `lo < x && hi > x` (exclusive).
            None => match (lop, rop) {
                (BinOp::Le(_), BinOp::Ge(_)) => (l.1, r.1, l.0, r.0, true),
                (BinOp::Lt(_), BinOp::Gt(_)) => (l.1, r.1, l.0, r.0, false),
                _ => return None,
            },
        };
        self.emit(b, lx, rx, lo, hi, inclusive)
    }

    /// The NEGATED twin (the 2026-12-22 intake's toll-block class —
    /// `x < 3 || x > 5` → `!(3..=5).contains(&x)`, probe-pinned
    /// `MachineApplicable` on the installed 0.1.99 AND the 0.1.100 drivers):
    /// an OR chain whose ADJACENT element pair is one below-leg + one
    /// above-leg on a byte-identical operand. The PAIR span is rewritten
    /// in place; the rest of the chain rides untouched — upstream fires
    /// one finding per pair, the same span shape.
    ///
    /// Families (probe-measured, the pinned driver): operand-left
    /// `(Lt, Gt)` → inclusive and `(Lt, Ge)` → exclusive, both pair
    /// orders; the byte-mirrors with the operand right `(Gt, Lt)` →
    /// inclusive and `(Gt, Le)` → exclusive. EVERYTHING else refuses —
    /// the `<=`-leg families do NOT fire upstream (probe-measured
    /// silent), and mixed operand sides / half-open mixes have neither an
    /// upstream firing nor a std range type.
    ///
    /// THE NaN DIVERGENCE (why floats refuse here but ride the `&&` twin):
    /// `!(lo..=hi).contains(&x)` is TRUE for NaN while
    /// `x < lo || x > hi` is FALSE — negation flips the partial-cmp-None
    /// case. Upstream is typeck-aware and never fires on floats; this arm
    /// refuses the float scalar class (and any float literal bound) via
    /// the same signature derivation — the documented
    /// narrower-than-clippy bound.
    ///
    /// Non-adjacent same-operand legs (`x < 3 || y < 2 || x > 5`) form no
    /// chain-adjacent pair and refuse by construction. Every node of a
    /// chain flattens to the same element list, so pair candidates recur
    /// per node and collapse in [`collect_edits`]'s byte-span dedup — one
    /// edit per pair.
    fn push_or_edits(&mut self, b: &ExprBinary) {
        let elems = flatten_or(b);
        for i in 0..elems.len().saturating_sub(1) {
            // as_cmp unwraps parens: ((lhs, rhs), op) per leg
            let Some(((al, ar), aop)) = as_cmp(elems[i]) else {
                continue;
            };
            let Some(((bl, br), bop)) = as_cmp(elems[i + 1]) else {
                continue;
            };
            // Role table, not a leg-order table: each leg classifies as
            // the BELOW leg (`x < lo` / `lo > x`) or the ABOVE leg
            // (`x > hi` / `x >= hi` / `hi < x` / `hi <= x`) by its op +
            // operand position, and the pair needs one of each with
            // byte-identical operands. The `<=`-leg spellings refuse —
            // upstream is silent there (probe-measured) and the inclusive
            // bound would need arithmetic.
            let Some((x_lo_pair, x_hi_pair, lo, hi, inclusive)) = or_pair(al, ar, aop, bl, br, bop)
            else {
                continue;
            };
            if let Some(replacement) = self.emit_or(
                (x_lo_pair, lo),
                (x_hi_pair, hi),
                inclusive,
                elems[i],
                elems[i + 1],
            ) {
                // the pair's byte span: leg_l.start .. leg_r.end — the edit
                // constructor spans the WHOLE node, so build it by hand
                let start = byte_range(elems[i]).start;
                let end = byte_range(elems[i + 1]).end;
                self.edits.push(SourceEdit {
                    start,
                    end,
                    replacement,
                });
            }
        }
    }

    /// The OR arm's emission: the [`Collector::emit`] checks (byte-
    /// identical operand texts, bare single-segment ident, proven scalar,
    /// literal bounds, comment-free glue) over the PAIR span, wrapped in
    /// the negation.
    fn emit_or(
        &self,
        leg_a: (&Expr, &Expr),
        leg_b: (&Expr, &Expr),
        inclusive: bool,
        leg_l: &Expr,
        leg_r: &Expr,
    ) -> Option<String> {
        let (lx, lo) = leg_a;
        let (rx, hi) = leg_b;
        let x = self.source.get(byte_range(lx))?;
        if x != self.source.get(byte_range(rx))? {
            return None;
        }
        let x_ident = ident_text(unwrap_parens(lx))?;
        if x != x_ident {
            return None;
        }
        let ty = self.proven.get(x_ident.as_str())?;
        if !RANGE_SCALARS.contains(&ty.as_str()) || ty.starts_with('f') {
            return None; // proven scalar; floats refuse — the NaN flip
        }
        let lo_text = literal_text(lo, self.source)?;
        let hi_text = literal_text(hi, self.source)?;
        if matches!(unwrap_parens(lo), Expr::Lit(l) if matches!(l.lit, syn::Lit::Float(_)))
            || matches!(unwrap_parens(hi), Expr::Lit(l) if matches!(l.lit, syn::Lit::Float(_)))
        {
            return None;
        }
        // Comments inside the deleted pair glue (the `||` and its
        // whitespace) refuse; the emitted texts (operand, both bounds)
        // are the keep-list.
        let span_l = byte_range(leg_l);
        let span_r = byte_range(leg_r);
        let pair = span_l.start..span_r.end;
        if drops_interior_comment(
            self.source,
            pair,
            &[span_l.clone(), byte_range(lo), byte_range(hi)],
        ) {
            return None;
        }
        let dots = if inclusive { "..=" } else { ".." };
        Some(format!("!({lo_text}{dots}{hi_text}).contains(&{x})"))
    }

    /// Build the replacement when the shared-operand + bounds checks pass.
    fn emit(
        &self,
        and: &ExprBinary,
        lx: &Expr,
        rx: &Expr,
        lo: &Expr,
        hi: &Expr,
        inclusive: bool,
    ) -> Option<String> {
        let lx_range = byte_range(lx);
        let rx_range = byte_range(rx);
        let x = self.source.get(lx_range.clone())?;
        // One shared value: the operand TEXTS must be byte-identical (the
        // identity_op operand-text precedent).
        if x != self.source.get(rx_range.clone())? {
            return None;
        }
        // A bare ident — paren-wrapped forms refuse (the shape check
        // unwraps parens, but the EMIT requires the bare text so the
        // replacement is exactly `(lo..=hi).contains(&ident)`).
        let x_ident = ident_text(unwrap_parens(lx))?;
        if x != x_ident {
            return None;
        }
        let ty = self.proven.get(x_ident.as_str())?;
        if !RANGE_SCALARS.contains(&ty.as_str()) {
            return None;
        }
        // Bounds: literals only (sign-wrapped numerics + char literals).
        let lo_text = literal_text(lo, self.source)?;
        let hi_text = literal_text(hi, self.source)?;
        // Comments inside the deleted glue (the operators + `&&`) refuse;
        // the three emitted operand texts ride verbatim, so their ranges
        // are the keep-list (the SECOND x occurrence's bytes do not ride —
        // but a bare ident span cannot contain a comment, so it needs no
        // keep entry).
        let low_span = byte_range(lo);
        let high_span = byte_range(hi);
        if drops_interior_comment(
            self.source,
            byte_range(and),
            &[lx_range.clone(), low_span, high_span],
        ) {
            return None;
        }
        let dots = if inclusive { "..=" } else { ".." };
        Some(format!("({lo_text}{dots}{hi_text}).contains(&{x})"))
    }
}

/// A comparison sub-expression: `((lhs, rhs), op)` after paren unwrap.
fn as_cmp(e: &Expr) -> Option<((&Expr, &Expr), BinOp)> {
    let Expr::Binary(b) = unwrap_parens(e) else {
        return None;
    };
    let op @ (BinOp::Ge(_) | BinOp::Gt(_) | BinOp::Le(_) | BinOp::Lt(_)) = b.op else {
        return None;
    };
    Some(((&b.left, &b.right), op))
}

fn unwrap_parens(mut e: &Expr) -> &Expr {
    while let Expr::Paren(p) = e {
        e = &p.expr;
    }
    e
}

/// The bare ident of a single-segment plain path.
fn ident_text(e: &Expr) -> Option<String> {
    let Expr::Path(p) = e else { return None };
    if p.qself.is_some() || p.path.leading_colon.is_some() || p.path.segments.len() != 1 {
        return None;
    }
    if !p.path.segments[0].arguments.is_none() {
        return None;
    }
    Some(p.path.segments[0].ident.to_string())
}

/// Which side of the band one OR leg excludes.
#[derive(PartialEq, Clone, Copy)]
enum Role {
    /// `x < lo` / `lo > x` — the leg excludes below the band.
    Below,
    /// `x > hi` / `x >= hi` / `hi < x` / `hi <= x` — above the band;
    /// the bool rides whether the band is inclusive (strict above-leg).
    Above,
}

#[allow(clippy::type_complexity)] // the leg-tuple plumbing is the shape
fn or_pair<'a>(
    al: &'a Expr,
    ar: &'a Expr,
    op_a: BinOp,
    bl: &'a Expr,
    br: &'a Expr,
    op_b: BinOp,
) -> Option<(&'a Expr, &'a Expr, &'a Expr, &'a Expr, bool)> {
    // operand-right spellings flip the op: b > x reads as x < b. Table
    // keyed on (op, operand side): (Lt, L) Below · (Gt, L) Above-incl ·
    // (Ge, L) Above-excl · (Le, L) refuse · (Gt, R) Below · (Lt, R)
    // Above-incl · (Le, R) Above-excl · (Ge, R) refuse.
    // (Lt, L) Below · (Gt, L) Above-incl · (Ge, L) Above-excl · everything
    // else refuses — the `<=` family (Le anywhere, Ge as an operand-right
    // spelling) upstream-silent
    let role = |op: &BinOp| match op {
        BinOp::Lt(_) => Some((Role::Below, false)),
        BinOp::Gt(_) => Some((Role::Above, true)),
        BinOp::Ge(_) => Some((Role::Above, false)),
        _ => None,
    };
    // operand side: for operand-left legs the operand is lhs; the op alone
    // cannot tell — the PROVEN ident disambiguates, but or_pair is
    // proven-blind (the caller's emit_or checks provenance). The operand
    // side is decided TEXTUALLY: the operand is whichever side is a bare
    // single-segment ident in BOTH legs, byte-identical.
    let (a_op, a_other, a_side_right) = {
        let l = ident_text(unwrap_parens(al));
        let r = ident_text(unwrap_parens(ar));
        match (l, r) {
            (Some(_), None) => (al, ar, false),
            (None, Some(_)) => (ar, al, true),
            _ => return None,
        }
    };
    let (b_op, b_other, b_side_right) = {
        let l = ident_text(unwrap_parens(bl));
        let r = ident_text(unwrap_parens(br));
        match (l, r) {
            (Some(_), None) => (bl, br, false),
            (None, Some(_)) => (br, bl, true),
            _ => return None,
        }
    };
    if a_side_right != b_side_right {
        return None; // mixed operand sides refuse
    }
    // normalize the op to operand-left reading for the role table
    let norm = |op: &BinOp, right: bool| -> Option<(Role, bool)> {
        let (r, incl) = role(op)?;
        if right {
            // b > x ≡ x < b: Gt-right reads Below-…; b < x ≡ x > b: Lt-right
            // reads Above-incl; b <= x ≡ x >= b: Le-right reads Above-excl;
            // b >= x ≡ x <= b: Ge-right refuses (the <= family)
            match op {
                BinOp::Gt(_) => Some((Role::Below, false)),
                BinOp::Lt(_) => Some((Role::Above, true)),
                BinOp::Le(_) => Some((Role::Above, false)),
                _ => None,
            }
        } else {
            Some((r, incl))
        }
    };
    let (role_a, incl_a) = norm(&op_a, a_side_right)?;
    let (role_b, incl_b) = norm(&op_b, b_side_right)?;
    if role_a == role_b {
        return None;
    }
    // operands byte-identical; bounds oriented by role
    let (lo, hi, inclusive) = if role_a == Role::Below {
        (a_other, b_other, incl_b)
    } else {
        (b_other, a_other, incl_a)
    };
    Some((a_op, b_op, lo, hi, inclusive))
}

/// Flatten an OR chain into its element expressions (right-recursion walk:
/// `a || b || c` parses `((a || b) || c)` — the left spine unwinds).
fn flatten_or(b: &ExprBinary) -> Vec<&Expr> {
    let mut out = Vec::new();
    flatten_push(unwrap_parens(&b.left), &mut out);
    flatten_push(unwrap_parens(&b.right), &mut out);
    out
}

fn flatten_push<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    if let Expr::Binary(inner) = e {
        if matches!(inner.op, BinOp::Or(_)) {
            flatten_push(unwrap_parens(&inner.left), out);
            flatten_push(unwrap_parens(&inner.right), out);
            return;
        }
    }
    out.push(e);
}

/// The source text of a bound: a numeric/char literal, optionally/// The source text of a bound: a numeric/char literal, optionally
/// sign-wrapped. Everything else refuses (variables, calls, fields — the
/// documented narrower-than-clippy divergence).
fn literal_text(e: &Expr, source: &str) -> Option<String> {
    let r = byte_range(e);
    let text = source.get(r)?;
    match unwrap_parens(e) {
        Expr::Lit(l) => match &l.lit {
            syn::Lit::Int(_) | syn::Lit::Float(_) | syn::Lit::Char(_) => Some(text.to_string()),
            _ => None,
        },
        Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => match &*u.expr {
            Expr::Lit(l) => match &l.lit {
                syn::Lit::Int(_) | syn::Lit::Float(_) => Some(text.to_string()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::propose_fix;

    // ── the NEGATED-OR families (the 2026-12-22 intake's toll-block
    // class; probe-pinned MachineApplicable on 0.1.99 + 0.1.100) ──

    #[test]
    fn or_toll_block_both_pairs_fire() {
        let source = "fn toll(x: u32, y: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x < 3 || x > 5 || y < 2 || y > 4 }";
        let out = propose_fix("manual_range_contains", source).expect("matched");
        assert!(
            out.contains("!(3..=5).contains(&x)"),
            "x pair not rewritten: {out}"
        );
        assert!(
            out.contains("!(2..=4).contains(&y)"),
            "y pair not rewritten: {out}"
        );
        assert!(out.contains("||"), "the chain join must survive: {out}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn or_single_pair_inclusive_both_orders() {
        let a = propose_fix(
            "manual_range_contains",
            "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x < 3 || x > 5 }",
        )
        .expect("matched");
        assert!(a.contains("!(3..=5).contains(&x)"), "{a}");
        // the mirrored leg order: x > 5 || x < 3
        let b = propose_fix(
            "manual_range_contains",
            "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x > 5 || x < 3 }",
        )
        .expect("matched");
        assert!(b.contains("!(3..=5).contains(&x)"), "{b}");
        // the operand-right byte-mirror: 3 > x || 5 < x
        let c = propose_fix(
            "manual_range_contains",
            "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); 3 > x || 5 < x }",
        )
        .expect("matched");
        assert!(c.contains("!(3..=5).contains(&x)"), "{c}");
        syn::parse_file(&a).expect("re-parses");
        syn::parse_file(&b).expect("re-parses");
        syn::parse_file(&c).expect("re-parses");
    }

    #[test]
    fn or_exclusive_family_fires() {
        // x < 3 || x >= 6 → !(3..6); both orders + the right mirror
        let a = propose_fix(
            "manual_range_contains",
            "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x < 3 || x >= 6 }",
        )
        .expect("matched");
        assert!(a.contains("!(3..6).contains(&x)"), "{a}");
        let b = propose_fix(
            "manual_range_contains",
            "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= 6 || x < 3 }",
        )
        .expect("matched");
        assert!(b.contains("!(3..6).contains(&x)"), "{b}");
        syn::parse_file(&a).expect("re-parses");
        syn::parse_file(&b).expect("re-parses");
    }

    #[test]
    fn or_falsification_arms() {
        // floats refuse — the NaN flip (the documented divergence from the
        // && twin, which admits floats)
        assert!(
            propose_fix(
                "manual_range_contains",
                "fn f(x: f64, hits: &mut Vec<f64>) -> bool { hits.push(x as u8 as u64 as i32 as i64 as f64 as f32 as f64); x < 3.0 || x > 5.0 }"
            )
            .is_none_or(|o| !o.contains("!((3.0)..=") && !o.contains("!(3.0")),
            "float OR must refuse"
        );
        // the <= family refuses (upstream-silent, probe-measured)
        assert!(
            propose_fix(
                "manual_range_contains",
                "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x <= 2 || x > 5 }"
            )
            .is_none_or(|o| !o.contains("contains(&x)")),
            "<= family must refuse"
        );
        // different operands refuse
        assert!(
            propose_fix(
                "manual_range_contains",
                "fn f(x: u32, y: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x < 3 || y > 5 }"
            )
            .is_none_or(|o| !o.contains("contains(&")),
            "cross-operand pair must refuse"
        );
        // one-leg-only shapes refuse (a single comparison is not a pair)
        assert!(
            propose_fix(
                "manual_range_contains",
                "fn f(x: u32, hits: &mut Vec<u8>) -> bool { hits.push(x); x < 3 }"
            )
            .is_none(),
            "a lone leg must refuse"
        );
    }

    #[test]
    fn preserves_const_ranges_and_restores_outer_runtime_bindings() {
        let source = r"
pub const fn is_thermal_lod(b: u8) -> bool { b >= 6 && b <= 9 }
impl T { const fn valid(b: u8) -> bool { b > 6 && b < 9 } }
fn constants(b: u8) {
    const C: bool = { let b = 7u8; b >= 6 && b <= 9 };
    static S: bool = { let b = 7u8; b >= 6 && b <= 9 };
    let _ = const { let b = 7u8; b >= 6 && b <= 9 };
}
fn check(b: u8) -> bool {
    fn nested(x: u8) -> bool { x == 0 }
    b >= 6 && b <= 9
}
";
        let fixed = propose_fix("manual_range_contains", source).expect("runtime comparison");
        assert_eq!(
            fixed,
            source.replace("    b >= 6 && b <= 9\n", "    (6..=9).contains(&b)\n")
        );
    }

    #[test]
    fn inclusive_left_form_fires() {
        let out = propose_fix(
            "manual_range_contains",
            "fn in_band(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= 3 && x <= 5 }",
        )
        .expect("matched");
        assert!(
            out.contains("(3..=5).contains(&x)"),
            "not rewritten to contains: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn inclusive_right_form_fires() {
        let out = propose_fix(
            "manual_range_contains",
            "fn in_band(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); 3 <= x && 5 >= x }",
        )
        .expect("matched");
        assert!(
            out.contains("(3..=5).contains(&x)"),
            "not rewritten to contains: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn exclusive_left_form_fires() {
        let out = propose_fix(
            "manual_range_contains",
            "fn in_open(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x > 3 && x < 5 }",
        )
        .expect("matched");
        assert!(
            out.contains("(3..5).contains(&x)"),
            "not rewritten to exclusive contains: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn float_and_char_params_fire() {
        let out = propose_fix(
            "manual_range_contains",
            "fn band(x: f32, hits: &mut Vec<f32>) -> bool { hits.push(x); x >= 0.0 && x <= 1.0 }",
        )
        .expect("matched");
        assert!(
            out.contains("(0.0..=1.0).contains(&x)"),
            "float band not rewritten: {out}"
        );
        let out = propose_fix(
            "manual_range_contains",
            "fn zone(c: char, hits: &mut Vec<char>) -> bool { hits.push(c); c >= 'a' && c <= 'z' }",
        )
        .expect("matched");
        assert!(
            out.contains("('a'..='z').contains(&c)"),
            "char band not rewritten: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn negative_bounds_ride_verbatim() {
        let out = propose_fix(
            "manual_range_contains",
            "fn band(x: i32, hits: &mut Vec<i32>) -> bool { hits.push(x); x >= -3 && x <= -1 }",
        )
        .expect("matched");
        assert!(
            out.contains("(-3..=-1).contains(&x)"),
            "negative bounds must ride verbatim: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn while_condition_fires() {
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, hits: &mut Vec<u8>) { hits.push(x); while x >= 3 && x <= 5 { break; } }",
        )
        .expect("matched");
        assert!(
            out.contains("while (3..=5).contains(&x)"),
            "while condition not rewritten: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn tail_of_conjunction_chain_fires() {
        // `a && x>=3 && x<=5` groups as `(a && x>=3) && x<=5` — no pair.
        // But `x>=3 && x<=5 && a` groups as `(x>=3 && x<=5) && a` — the
        // inner pair fires.
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, a: bool, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= 3 && x <= 5 && a }",
        )
        .expect("matched");
        assert!(
            out.contains("(3..=5).contains(&x) && a"),
            "conjunction tail not rewritten: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn mixed_pair_refuses() {
        let out = propose_fix(
            "manual_range_contains",
            "fn half(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= 3 && x < 5 }",
        );
        assert!(out.is_none(), "half-open pair must refuse: {out:?}");
    }

    #[test]
    fn differing_operands_refuse() {
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, y: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= 3 && y <= 5 }",
        );
        assert!(out.is_none(), "differing operands must refuse: {out:?}");
    }

    #[test]
    fn unproven_operand_refuses() {
        // A local binding — no signature derivation, refuse.
        let out = propose_fix(
            "manual_range_contains",
            "fn go(hits: &mut Vec<u8>) -> bool { let x = 3u8; hits.push(x); x >= 3 && x <= 5 }",
        );
        assert!(out.is_none(), "unproven operand must refuse: {out:?}");
    }

    #[test]
    fn variable_bounds_refuse() {
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, lo: u8, hi: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= lo && x <= hi }",
        );
        assert!(out.is_none(), "variable bounds must refuse: {out:?}");
    }

    #[test]
    fn non_numeric_param_refuses() {
        // &str params are in the scalar derivation's output set but NOT in
        // the range set (cross-type str comparisons).
        let out = propose_fix(
            "manual_range_contains",
            "fn zone(s: &str, hits: &mut Vec<u8>) -> bool { hits.push(1); s >= \"a\" && s <= \"z\" }",
        );
        assert!(out.is_none(), "&str operand must refuse: {out:?}");
    }

    #[test]
    fn leading_ref_operand_refuses() {
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); &x >= &3 && &x <= &5 }",
        );
        assert!(out.is_none(), "leading-& operands must refuse: {out:?}");
    }

    #[test]
    fn comment_in_glue_refuses() {
        let out = propose_fix(
            "manual_range_contains",
            "fn in_band(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x >= 3 /* lo */ && x <= 5 }",
        );
        assert!(
            out.is_none(),
            "comment in deleted glue must refuse: {out:?}"
        );
    }

    #[test]
    fn or_chain_fires() {
        // The 2026-11-era contract REFUSED the OR form ("the outside-range
        // form — never ours"); the 2026-12-22 intake's toll-block class +
        // the probe-pinned MachineApplicable upstream firing (0.1.99 AND
        // 0.1.100) supersede it — the negated-OR families above. This arm
        // keeps the contract flip visible.
        let out = propose_fix(
            "manual_range_contains",
            "fn out(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); x < 3 || x > 5 }",
        )
        .expect("the negated-OR families fire since the 2026-12-25 extension");
        assert!(out.contains("!(3..=5).contains(&x)"), "{out}");
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn impl_method_param_derivation() {
        let out = propose_fix(
            "manual_range_contains",
            "struct G;\nimpl G {\n    fn band(&self, x: u16, hits: &mut Vec<u16>) -> bool { hits.push(x); x >= 7 && x <= 9 }\n}",
        )
        .expect("matched");
        assert!(
            out.contains("(7..=9).contains(&x)"),
            "impl-method param not rewritten: {out}"
        );
        syn::parse_file(&out).expect("re-parses");
    }

    #[test]
    fn rebound_param_refuses() {
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, hits: &mut Vec<u8>) -> bool { let x = 1u8; hits.push(x); x >= 3 && x <= 5 }",
        );
        assert!(out.is_none(), "rebound param must refuse: {out:?}");
    }

    #[test]
    fn paren_operand_texts_ok() {
        // Paren-wrapped shared operand: text is `(x)` — the bare-ident
        // check unwraps for shape, but the EMIT requires the bare text,
        // so this refuses (conservative).
        let out = propose_fix(
            "manual_range_contains",
            "fn go(x: u8, hits: &mut Vec<u8>) -> bool { hits.push(x); (x) >= 3 && (x) <= 5 }",
        );
        assert!(
            out.is_none(),
            "paren-wrapped operand text must refuse: {out:?}"
        );
    }
}
