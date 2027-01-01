//! The export gate (issue 320): some clippy lints fire only on EXPORTED
//! items, and one file cannot say whether an item is exported.
//!
//! clippy asks `effective_visibilities.is_exported`, which is `pub` all the
//! way up from the crate root, or re-exported by a `pub use` chain. A
//! proposer sees `pub` at the site only, so a `pub` type in a private module
//! was healed although clippy is silent there. The edit compiles, so the
//! compile gate kept it: dead code.
//!
//! [`ExportResolver`] walks the module tree from the crate root with `syn`
//! and answers the same question by name. No clippy run is needed, so the
//! gate also holds when the run has no clippy feed.
//!
//! ## What the pinned driver does (probe crate, 2027-01-01)
//!
//! | shape | clippy |
//! |---|---|
//! | `pub` type in a `pub` module, or at a lib, bin or test root | fires |
//! | private module + `pub use` (named, renamed, glob, through an alias module) | fires |
//! | `impl` in another module than its exported type | fires |
//! | `pub` type in a private or `pub(crate)` module, not re-exported | silent |
//! | the same, named by a `pub type` alias or returned by a `pub fn` | silent |
//! | type local to a fn body | silent |
//!
//! `cfg` is not evaluated: an item exported under any feature set counts as
//! exported, because clippy does report it with that feature on.
//!
//! ## The unknown case declines
//!
//! A module tree built by a macro (`cfg_if!`), or a file that no known crate
//! root reaches, gives no answer. Those edits are declined and counted, never
//! applied on a guess: a missed edit costs a manual fix, a wrong one is
//! silent.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use syn::{Item, UseTree, Visibility};

use super::lint_level::{Directive, attr_directives, crate_root_for, package_root};

/// Nesting bound for the module walk (a `#[path]` loop would not end).
const MAX_MODULE_DEPTH: usize = 64;

/// What a path resolves to inside the crate.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Target {
    Module(usize),
    /// An item by its defining module and name.
    Item(usize, String),
}

/// One `use` leaf: `name` is `None` for a glob.
#[derive(Debug)]
struct Import {
    public: bool,
    name: Option<String>,
    path: Vec<String>,
}

#[derive(Debug)]
struct Decl {
    public: bool,
    module: Option<usize>,
}

impl Decl {
    /// This declaration of `name` in module `id`.
    fn target(&self, id: usize, name: &str) -> Target {
        self.module
            .map_or_else(|| Target::Item(id, name.to_string()), Target::Module)
    }
}

/// The lookups made while answering one question (imports can be cyclic).
type Seen = HashSet<(usize, String, bool)>;

/// A module's place on disk: the file plus the inline `mod` path in it.
type Site = (PathBuf, Vec<String>);

#[derive(Debug, Default)]
struct Module {
    parent: Option<usize>,
    decls: HashMap<String, Vec<Decl>>,
    imports: Vec<Import>,
    /// Lint levels set on the `mod` item and at the top of its file.
    levels: Vec<Directive>,
}

/// One crate's module tree and the items its root exports.
#[derive(Debug, Default)]
struct CrateExports {
    modules: Vec<Module>,
    sites: HashMap<Site, Vec<usize>>,
    exported: HashSet<Target>,
}

/// Where the children of the module being read live on disk.
#[derive(Clone)]
struct Place {
    site: Site,
    /// The directory `mod child;` is looked up in.
    children: PathBuf,
    /// The directory a `#[path]` is relative to.
    path_base: PathBuf,
    depth: usize,
}

fn is_pub(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

/// An ident's name without the raw prefix (`r#type` lives in `type.rs`).
pub(super) fn plain(ident: &syn::Ident) -> String {
    let s = ident.to_string();
    s.strip_prefix("r#").map_or_else(|| s.clone(), String::from)
}

fn canonical(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn parse_disk(p: &Path) -> Option<syn::File> {
    syn::parse_file(&std::fs::read_to_string(p).ok()?).ok()
}

/// Every `path = "…"` on a `mod`, plain or inside a `cfg_attr`.
fn path_attrs(attrs: &[syn::Attribute]) -> Vec<String> {
    fn push(meta: &syn::Meta, out: &mut Vec<String>) {
        if let syn::Meta::NameValue(nv) = meta {
            if let syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) = &nv.value
            {
                if nv.path.is_ident("path") {
                    out.push(s.value());
                }
            }
        }
    }
    let mut out = Vec::new();
    for a in attrs {
        push(&a.meta, &mut out);
        if a.path().is_ident("cfg_attr") {
            let list = a.parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            );
            for m in list.into_iter().flatten().skip(1) {
                push(&m, &mut out);
            }
        }
    }
    out
}

fn flatten_use(tree: &UseTree, prefix: &[String], public: bool, out: &mut Vec<Import>) {
    let leaf = |ident: &syn::Ident| {
        // `a::{self}` names `a` itself.
        let mut path = prefix.to_vec();
        if ident != "self" || path.is_empty() {
            path.push(plain(ident));
        }
        path
    };
    match tree {
        UseTree::Path(p) => {
            let mut next = prefix.to_vec();
            next.push(plain(&p.ident));
            flatten_use(&p.tree, &next, public, out);
        }
        UseTree::Name(n) => {
            let path = leaf(&n.ident);
            out.push(Import {
                public,
                name: path.last().cloned(),
                path,
            });
        }
        UseTree::Rename(r) => out.push(Import {
            public,
            name: Some(plain(&r.rename)),
            path: leaf(&r.ident),
        }),
        UseTree::Glob(_) => out.push(Import {
            public,
            name: None,
            path: prefix.to_vec(),
        }),
        UseTree::Group(g) => {
            for t in &g.items {
                flatten_use(t, prefix, public, out);
            }
        }
    }
}

/// The name and visibility of an item that can be exported. Modules and
/// imports are read separately.
pub(super) fn named_item(item: &Item) -> Option<(&syn::Ident, &Visibility)> {
    Some(match item {
        Item::Struct(i) => (&i.ident, &i.vis),
        Item::Enum(i) => (&i.ident, &i.vis),
        Item::Union(i) => (&i.ident, &i.vis),
        Item::Fn(i) => (&i.sig.ident, &i.vis),
        _ => return None,
    })
}

impl CrateExports {
    fn load(root: &Path) -> Option<Self> {
        let parsed = parse_disk(root)?;
        let dir = root.parent()?.to_path_buf();
        let mut krate = Self::default();
        krate.add_module(
            &parsed.items,
            attr_directives(&parsed.attrs),
            None,
            &Place {
                site: (canonical(root), Vec::new()),
                children: dir.clone(),
                path_base: dir,
                depth: 0,
            },
        );
        krate.mark_surface();
        Some(krate)
    }

    fn add_module(
        &mut self,
        items: &[Item],
        levels: Vec<Directive>,
        parent: Option<usize>,
        place: &Place,
    ) -> usize {
        let id = self.modules.len();
        self.modules.push(Module {
            parent,
            levels,
            ..Module::default()
        });
        self.sites.entry(place.site.clone()).or_default().push(id);
        for item in items {
            match item {
                Item::Use(u) if u.leading_colon.is_none() => {
                    let imports = &mut self.modules[id].imports;
                    flatten_use(&u.tree, &[], is_pub(&u.vis), imports);
                }
                Item::Mod(m) if place.depth < MAX_MODULE_DEPTH => {
                    for child in self.add_child(m, id, place) {
                        self.declare(id, plain(&m.ident), is_pub(&m.vis), Some(child));
                    }
                }
                other => {
                    if let Some((ident, vis)) = named_item(other) {
                        self.declare(id, plain(ident), is_pub(vis), None);
                    }
                }
            }
        }
        id
    }

    fn declare(&mut self, id: usize, name: String, public: bool, module: Option<usize>) {
        self.modules[id]
            .decls
            .entry(name)
            .or_default()
            .push(Decl { public, module });
    }

    /// Load `mod m`: the inline body, or each file it may name (cfg-selected
    /// `#[path]` variants all count).
    fn add_child(&mut self, m: &syn::ItemMod, parent: usize, place: &Place) -> Vec<usize> {
        let name = plain(&m.ident);
        let depth = place.depth + 1;
        let paths = path_attrs(&m.attrs);
        if let Some((_, items)) = &m.content {
            let dir = paths
                .first()
                .map_or_else(|| place.children.join(&name), |p| place.path_base.join(p));
            let mut site = place.site.clone();
            site.1.push(name);
            let inner = Place {
                site,
                children: dir.clone(),
                path_base: dir,
                depth,
            };
            return vec![self.add_module(items, attr_directives(&m.attrs), Some(parent), &inner)];
        }
        // (file, directory of its own children)
        let mut files: Vec<(PathBuf, PathBuf)> = paths
            .iter()
            .map(|p| place.path_base.join(p))
            .map(|f| (f.clone(), f.parent().unwrap_or(Path::new("")).to_path_buf()))
            .collect();
        let dir = place.children.join(&name);
        files.push((place.children.join(format!("{name}.rs")), dir.clone()));
        files.push((dir.join("mod.rs"), dir));
        let mut out = Vec::new();
        for (file, children) in files {
            let Some(parsed) = parse_disk(&file) else {
                continue;
            };
            let inner = Place {
                path_base: file.parent().unwrap_or(Path::new("")).to_path_buf(),
                site: (canonical(&file), Vec::new()),
                children,
                depth,
            };
            let levels = attr_directives(m.attrs.iter().chain(&parsed.attrs));
            out.push(self.add_module(&parsed.items, levels, Some(parent), &inner));
        }
        out
    }

    /// Everything `name` can mean in module `id`. One name can be a module
    /// and a fn at once, and `pub use` re-exports only the meanings that are
    /// `pub` themselves: `public` keeps those. Other paths are not checked
    /// (the crate compiles, so a path that is written is allowed).
    fn lookup(&self, id: usize, name: &str, public: bool, seen: &mut Seen) -> Vec<Target> {
        if !seen.insert((id, name.to_string(), public)) {
            return Vec::new();
        }
        let module = &self.modules[id];
        let mut out: Vec<Target> = module
            .decls
            .get(name)
            .into_iter()
            .flatten()
            .filter(|d| d.public || !public)
            .map(|d| d.target(id, name))
            .collect();
        let imports = || module.imports.iter().filter(|i| i.public || !public);
        for i in imports().filter(|i| i.name.as_deref() == Some(name)) {
            out.extend(self.resolve(id, i, seen));
        }
        if out.is_empty() {
            for i in imports().filter(|i| i.name.is_none()) {
                for t in self.resolve(id, i, seen) {
                    if let Target::Module(m) = t {
                        out.extend(self.lookup(m, name, public, seen));
                    }
                }
            }
        }
        out
    }

    /// What an import written in module `from` names. A glob's module may be
    /// private; only its `pub` names come through.
    fn resolve(&self, from: usize, import: &Import, seen: &mut Seen) -> Vec<Target> {
        let mut at = vec![Target::Module(from)];
        for (n, seg) in import.path.iter().enumerate() {
            let last = n + 1 == import.path.len();
            let public = import.public && last && import.name.is_some();
            let mut next = Vec::new();
            for t in at {
                let Target::Module(m) = t else { continue };
                match seg.as_str() {
                    "crate" => next.push(Target::Module(0)),
                    "self" => next.push(Target::Module(m)),
                    "super" => next.extend(self.modules[m].parent.map(Target::Module)),
                    name => {
                        let found = self.lookup(m, name, public, seen);
                        // Edition 2015 paths start at the crate root.
                        if found.is_empty() && n == 0 && m != 0 {
                            next.extend(self.lookup(0, name, public, seen));
                        } else {
                            next.extend(found);
                        }
                    }
                }
            }
            at = next;
        }
        at
    }

    /// Follow `pub` declarations and `pub use` from the root.
    fn mark_surface(&mut self) {
        let mut public = HashSet::from([0usize]);
        let mut work = vec![0usize];
        while let Some(id) = work.pop() {
            let mut found: Vec<Target> = Vec::new();
            for (name, decls) in &self.modules[id].decls {
                for d in decls.iter().filter(|d| d.public) {
                    found.push(d.target(id, name));
                }
            }
            for i in self.modules[id].imports.iter().filter(|i| i.public) {
                found.extend(self.resolve(id, i, &mut Seen::new()));
            }
            for t in found {
                match t {
                    Target::Item(..) => {
                        self.exported.insert(t);
                    }
                    Target::Module(m) => {
                        if public.insert(m) {
                            work.push(m);
                        }
                    }
                }
            }
        }
    }

    /// The directives in effect at the top of module `id`, outermost first.
    fn levels(&self, id: usize) -> Vec<Directive> {
        let mut chain = vec![id];
        while let Some(parent) = self.modules[chain[chain.len() - 1]].parent {
            chain.push(parent);
        }
        chain
            .iter()
            .rev()
            .flat_map(|&m| self.modules[m].levels.iter().cloned())
            .collect()
    }

    /// Is the item `name`, as written at `site`, exported by this crate?
    fn exports(&self, site: &Site, name: &str) -> bool {
        self.sites.get(site).into_iter().flatten().any(|&id| {
            self.lookup(id, name, false, &mut Seen::new())
                .into_iter()
                .any(|t| self.exported.contains(&t))
        })
    }
}

/// The `path = "…"` values of a manifest's target tables.
fn manifest_target_paths(text: &str) -> Vec<String> {
    let mut in_target = false;
    let mut out = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_target = matches!(
                line.trim_matches(['[', ']']),
                "lib" | "bin" | "test" | "example" | "bench"
            );
        } else if in_target {
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "path" {
                    let value = value.split('#').next().unwrap_or("").trim();
                    out.push(value.trim_matches(['"', '\'']).to_string());
                }
            }
        }
    }
    out
}

/// Every crate root that may contain `file`. A file outside any package is
/// its own root.
fn candidate_roots(file: &Path) -> Vec<PathBuf> {
    let Some(pkg) = package_root(file) else {
        return vec![file.to_path_buf()];
    };
    let mut roots: Vec<PathBuf> = crate_root_for(&pkg, file).into_iter().collect();
    roots.push(pkg.join("src/main.rs"));
    if let Ok(text) = std::fs::read_to_string(pkg.join("Cargo.toml")) {
        roots.extend(manifest_target_paths(&text).iter().map(|p| pkg.join(p)));
    }
    // `tests/common/mod.rs` belongs to the `tests/*.rs` roots beside it.
    if let Ok(rel) = file.strip_prefix(&pkg) {
        let mut parts = rel.iter().filter_map(|c| c.to_str());
        if let (Some(dir @ ("tests" | "examples" | "benches")), true) =
            (parts.next(), parts.count() > 1)
        {
            let siblings = std::fs::read_dir(pkg.join(dir)).into_iter().flatten();
            roots.extend(
                siblings
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "rs")),
            );
        }
    }
    let mut seen = HashSet::new();
    roots
        .into_iter()
        .filter(|r| r.is_file())
        .map(|r| canonical(&r))
        .filter(|r| seen.insert(r.clone()))
        .collect()
}

/// Per-run resolver: each crate root's module tree is read once.
#[derive(Debug, Default)]
pub struct ExportResolver {
    crates: HashMap<PathBuf, Option<CrateExports>>,
}

impl ExportResolver {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The crates that may contain `file`, read on first use.
    pub(super) fn crates_of(&mut self, file: &Path) -> FileCrates<'_> {
        let abs = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        let roots = candidate_roots(&abs);
        for root in &roots {
            self.crates
                .entry(root.clone())
                .or_insert_with(|| CrateExports::load(root));
        }
        FileCrates {
            file: canonical(&abs),
            crates: roots
                .iter()
                .filter_map(|r| self.crates.get(r)?.as_ref())
                .collect(),
        }
    }
}

/// One file, seen from every crate that may contain it.
pub(super) struct FileCrates<'a> {
    file: PathBuf,
    crates: Vec<&'a CrateExports>,
}

impl FileCrates<'_> {
    /// Is `name`, as written in the file's inline module `inline`, exported
    /// by any of the crates?
    pub(super) fn exports(&self, inline: &[String], name: &str) -> bool {
        let site = (self.file.clone(), inline.to_vec());
        self.crates.iter().any(|c| c.exports(&site, name))
    }

    /// The lint directives the file's module inherits and sets, outermost
    /// first: every parent module's file, and the `mod` items on the way.
    pub(super) fn levels(&self) -> Vec<Directive> {
        let site = (self.file.clone(), Vec::new());
        self.crates
            .iter()
            .find_map(|c| Some(c.levels(*c.sites.get(&site)?.first()?)))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
