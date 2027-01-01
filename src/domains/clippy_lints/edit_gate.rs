//! The edit gate: may the fix lane apply this clippy edit here?
//!
//! The compile gate cannot answer two questions, because a wrong answer
//! still compiles:
//!
//! - **Is the item exported?** Some lints fire on exported items only
//!   (issue 320, [`super::export_gate`]).
//! - **Did the project turn the lint off?** An `allow` or `expect` can sit
//!   on any enclosing item, module or parent file (issue 321).
//!
//! Both are asked at the place clippy REPORTS, which is not always where the
//! edit goes: a missing `Default` impl is reported on `fn new` and inserted
//! after the `impl` block. [`Kept::site`] carries that place, so the
//! `--repo-posture` check can match a diagnostic too.
//!
//! ## Where the pinned driver honours `allow` (probed 2027-01-01)
//!
//! | attribute on | `new_without_default` | `len_without_is_empty` | `missing_errors_doc` |
//! |---|---|---|---|
//! | the reported fn | silent | silent | silent |
//! | the `impl` or `mod` around it | silent | silent | silent |
//! | the type | fires | silent | |

use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;

use syn::parse::{ParseStream, Parser};
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::export_gate::{ExportResolver, FileCrates, named_item, plain};
use super::lint_level::{Directive, LintLevels, attr_directives};
use crate::edit_emitter::RuleEdit;

/// The lints whose clippy premise is an exported item, and which edit a site
/// the proposer reads as `pub`. Lints with the OPPOSITE premise (silent on
/// exported items: `needless_pass_by_ref_mut`, `wrong_self_convention`)
/// refuse every `pub` site, so they are already on the safe side.
pub const EXPORT_GATED_LINTS: [&str; 4] = [
    "len_without_is_empty",
    "missing_errors_doc",
    "missing_panics_doc",
    "new_without_default",
];

/// One file as the fix lane sees it in the current pass.
#[derive(Clone, Copy)]
pub struct FileView<'a> {
    pub path: &'a Path,
    pub source: &'a str,
    pub parsed: &'a syn::File,
    /// The crate's and the file's own directives.
    pub levels: &'a LintLevels,
}

/// An edit that passed, and the byte range clippy reports it on.
pub struct Kept {
    pub edit: RuleEdit,
    pub site: Range<usize>,
}

/// The gate's answer for one lint on one file.
#[derive(Default)]
pub struct Judged {
    pub kept: Vec<Kept>,
    /// Declined: no `pub` path from the crate root.
    pub unexported: usize,
    /// Declined: the project allows or expects the lint there.
    pub turned_off: usize,
}

/// Per-run gate; the crates' module trees are read once.
#[derive(Debug, Default)]
pub struct EditGate {
    exports: ExportResolver,
}

impl EditGate {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Judge the edits `lint` proposed on `view`.
    pub fn judge(&mut self, view: &FileView, lint: &str, edits: Vec<RuleEdit>) -> Judged {
        let mut out = Judged::default();
        if edits.is_empty() {
            return out;
        }
        let crates = self.exports.crates_of(view.path);
        let scopes = Scopes::collect(view);
        let off = |at: &Range<usize>| scopes.levels_at(view, &crates, at).turned_off(lint);
        let targets = Targets::collect(view.parsed, lint);
        for edit in edits {
            let target = targets.owner(edit.edit.start);
            if EXPORT_GATED_LINTS.contains(&lint) && !target.is_some_and(|t| t.exported(&crates)) {
                out.unexported += 1;
                continue;
            }
            let site = target.map_or(edit.edit.start..edit.edit.end, |t| t.site.clone());
            let on_type = target
                .filter(|_| lint == "len_without_is_empty")
                .and_then(|t| targets.types.iter().find(|(name, _)| *name == t.name));
            if off(&site) || on_type.is_some_and(|(_, range)| off(range)) {
                out.turned_off += 1;
                continue;
            }
            out.kept.push(Kept { edit, site });
        }
        out
    }
}

/// An `impl` block or a fn that an export-gated lint can be about.
struct Target {
    /// Where an edit for it can start.
    span: Range<usize>,
    /// What clippy reports: the fn itself.
    site: Range<usize>,
    name: String,
    /// The inline `mod` path inside the file.
    inline: Vec<String>,
    /// Declared inside a fn body, so nobody outside can name it.
    local: bool,
}

impl Target {
    fn exported(&self, crates: &FileCrates) -> bool {
        !self.local && crates.exports(&self.inline, &self.name)
    }
}

/// The targets of one export-gated lint in one file (empty for others).
struct Targets<'a> {
    /// The reported method for the lints about an `impl` block.
    method: Option<&'a str>,
    out: Vec<Target>,
    types: Vec<(String, Range<usize>)>,
    inline: Vec<String>,
    /// Item names declared by the enclosing fn bodies, innermost last.
    locals: Vec<HashSet<String>>,
}

impl<'a> Targets<'a> {
    fn collect(file: &syn::File, lint: &'a str) -> Self {
        let mut targets = Self {
            method: match lint {
                "new_without_default" => Some("new"),
                "len_without_is_empty" => Some("len"),
                _ => None,
            },
            out: Vec::new(),
            types: Vec::new(),
            inline: Vec::new(),
            locals: Vec::new(),
        };
        if EXPORT_GATED_LINTS.contains(&lint) {
            targets.visit_file(file);
        }
        targets
    }

    /// The innermost target an edit starting at `at` belongs to. The impl
    /// lints insert at the block's end, the doc lints at or after the fn's
    /// start.
    fn owner(&self, at: usize) -> Option<&Target> {
        self.out
            .iter()
            .filter(|t| {
                if self.method.is_some() {
                    t.span.start < at && at <= t.span.end
                } else {
                    t.span.contains(&at)
                }
            })
            .min_by_key(|t| t.span.len())
    }

    fn push(&mut self, span: Range<usize>, site: Range<usize>, name: String) {
        self.out.push(Target {
            span,
            site,
            local: self.locals.iter().any(|l| l.contains(&name)),
            name,
            inline: self.inline.clone(),
        });
    }
}

impl<'ast> Visit<'ast> for Targets<'_> {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        if let Some((ident, _)) = named_item(item) {
            self.types.push((plain(ident), item.span().byte_range()));
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        self.inline.push(plain(&m.ident));
        syn::visit::visit_item_mod(self, m);
        self.inline.pop();
    }

    fn visit_block(&mut self, b: &'ast syn::Block) {
        let names = b.stmts.iter().filter_map(|s| match s {
            syn::Stmt::Item(i) => named_item(i).map(|(ident, _)| plain(ident)),
            _ => None,
        });
        self.locals.push(names.collect());
        syn::visit::visit_block(self, b);
        self.locals.pop();
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if self.method.is_none() {
            let span = f.span().byte_range();
            self.push(span.clone(), span, plain(&f.sig.ident));
        }
        syn::visit::visit_item_fn(self, f);
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let method = i.items.iter().find_map(|item| match item {
            syn::ImplItem::Fn(f) if self.method.is_some_and(|m| f.sig.ident == m) => Some(f),
            _ => None,
        });
        if let (Some(f), syn::Type::Path(p)) = (method, &*i.self_ty) {
            if let Some(name) = p.path.get_ident() {
                self.push(i.span().byte_range(), f.span().byte_range(), plain(name));
            }
        }
        syn::visit::visit_item_impl(self, i);
    }
}

/// Every node of the file that sets a lint level, outermost first.
struct Scopes<'a> {
    source: &'a str,
    found: Vec<(Range<usize>, Vec<Directive>)>,
}

impl<'a> Scopes<'a> {
    fn collect(view: &FileView<'a>) -> Self {
        let mut scopes = Self {
            source: view.source,
            found: Vec::new(),
        };
        // Most files set no level inside; the walk reads attributes as text.
        if ["allow", "expect"].iter().any(|w| view.source.contains(w)) {
            scopes.visit_file(view.parsed);
        }
        scopes
    }

    /// All directives in effect on `at`: crate, parent modules, file, items.
    fn levels_at(&self, view: &FileView, crates: &FileCrates, at: &Range<usize>) -> LintLevels {
        let mut directives = view.levels.directives.clone();
        directives.extend(crates.levels());
        for (range, set) in &self.found {
            if range.start <= at.start && at.end <= range.end {
                directives.extend(set.iter().cloned());
            }
        }
        LintLevels { directives }
    }

    /// Record the levels a node's leading attributes set. `syn` has no common
    /// accessor for attributes, so they are read back from the node's text.
    fn enter(&mut self, span: Range<usize>) {
        let Some(text) = self.source.get(span.clone()) else {
            return;
        };
        if !text.starts_with(['#', '/']) {
            return;
        }
        let leading = |input: ParseStream| {
            let attrs = syn::Attribute::parse_outer(input)?;
            input.parse::<proc_macro2::TokenStream>()?;
            Ok(attrs)
        };
        let set = attr_directives(&leading.parse_str(text).unwrap_or_default());
        self.add(span, set);
    }

    fn add(&mut self, span: Range<usize>, set: Vec<Directive>) {
        if !set.is_empty() {
            self.found.push((span, set));
        }
    }
}

impl<'ast> Visit<'ast> for Scopes<'_> {
    fn visit_item(&mut self, i: &'ast syn::Item) {
        let span = i.span().byte_range();
        match i {
            // These two can hold inner attributes as well.
            syn::Item::Mod(m) => self.add(span, attr_directives(&m.attrs)),
            syn::Item::Fn(f) => self.add(span, attr_directives(&f.attrs)),
            _ => self.enter(span),
        }
        syn::visit::visit_item(self, i);
    }

    fn visit_impl_item(&mut self, i: &'ast syn::ImplItem) {
        self.enter(i.span().byte_range());
        syn::visit::visit_impl_item(self, i);
    }

    fn visit_trait_item(&mut self, i: &'ast syn::TraitItem) {
        self.enter(i.span().byte_range());
        syn::visit::visit_trait_item(self, i);
    }

    fn visit_stmt(&mut self, s: &'ast syn::Stmt) {
        // An item statement is read by `visit_item`.
        if !matches!(s, syn::Stmt::Item(_)) {
            self.enter(s.span().byte_range());
        }
        syn::visit::visit_stmt(self, s);
    }

    fn visit_arm(&mut self, a: &'ast syn::Arm) {
        self.enter(a.span().byte_range());
        syn::visit::visit_arm(self, a);
    }

    fn visit_field(&mut self, f: &'ast syn::Field) {
        self.enter(f.span().byte_range());
        syn::visit::visit_field(self, f);
    }

    fn visit_variant(&mut self, v: &'ast syn::Variant) {
        self.enter(v.span().byte_range());
        syn::visit::visit_variant(self, v);
    }
}

#[cfg(test)]
mod tests;
