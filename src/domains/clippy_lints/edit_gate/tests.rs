use std::path::PathBuf;

use super::*;
use crate::domains::clippy_lints::lint_level::LevelResolver;
use crate::domains::clippy_lints::proposers::collect_edits;

const PKG: &str = "[package]\nname = \"x\"\nversion = \"0.0.0\"\nedition = \"2021\"\n";

/// A scratch package, removed on drop.
struct Pkg(PathBuf);

impl Pkg {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!("i320_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pkg = Self(dir);
        pkg.write("Cargo.toml", PKG);
        for (path, text) in files {
            pkg.write(path, text);
        }
        pkg
    }

    fn write(&self, path: &str, text: &str) {
        let p = self.0.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// The gate's answer for one lint on one file.
    fn judge(&self, lint: &str, path: &str) -> Judged {
        let file = self.0.join(path);
        let source = std::fs::read_to_string(&file).unwrap();
        let parsed = syn::parse_file(&source).unwrap();
        let view = FileView {
            path: &file,
            source: &source,
            parsed: &parsed,
            levels: &LevelResolver::new().levels_for(&file, &parsed),
        };
        EditGate::new().judge(&view, lint, collect_edits(lint, &source, &parsed))
    }

    /// (applied, not exported).
    fn run(&self, lint: &str, path: &str) -> (usize, usize) {
        let j = self.judge(lint, path);
        assert_eq!(j.turned_off, 0, "{lint} {path}");
        (j.kept.len(), j.unexported)
    }

    /// (applied, turned off).
    fn levels(&self, lint: &str, path: &str) -> (usize, usize) {
        let j = self.judge(lint, path);
        assert_eq!(j.unexported, 0, "{lint} {path}");
        (j.kept.len(), j.turned_off)
    }

    fn new_wd(&self, path: &str) -> (usize, usize) {
        self.run("new_without_default", path)
    }
}

impl Drop for Pkg {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ty(name: &str) -> String {
    format!(
        "pub struct {name} {{ pub x: u8 }}\nimpl {name} {{\n    pub fn new() -> Self {{\n        {name} {{ x: 1 }}\n    }}\n}}\n"
    )
}

const APPLIED: (usize, usize) = (1, 0);
const DECLINED: (usize, usize) = (0, 1);

#[test]
fn private_module_declines_and_reexport_applies() {
    // The issue's reproducer and the positive control, one crate apart by
    // the `pub use` line only.
    let w = ty("Ziggurat");
    let hidden = Pkg::new(
        "hidden",
        &[("src/lib.rs", "mod random;\n"), ("src/random.rs", &w)],
    );
    assert_eq!(hidden.new_wd("src/random.rs"), DECLINED);
    let shown = Pkg::new(
        "shown",
        &[
            ("src/lib.rs", "mod random;\npub use random::Ziggurat;\n"),
            ("src/random.rs", &w),
        ],
    );
    assert_eq!(shown.new_wd("src/random.rs"), APPLIED);
}

#[test]
fn reexport_spellings_apply() {
    let w = ty("W");
    for (n, root) in [
        "pub mod m;\n",
        "#[doc(hidden)]\npub mod m;\n",
        "mod m;\npub use m::*;\n",
        "mod m;\npub use self::m::W as Renamed;\n",
        "mod m;\npub use crate::{m::{W as A, W}};\n",
        "pub mod a { pub(crate) mod k { pub use crate::m::W; } pub use k::W; }\nmod m;\n",
        "mod m;\npub mod q { use crate::m::{self}; pub mod r { pub use super::m::W; } }\n",
        "mod m;\nmod a { pub use crate::m::W; }\npub use a::W;\n",
        "mod m;\nmod a { pub use super::m::*; }\npub use a::W;\n",
        "mod m;\npub mod prelude { pub use super::m::W; }\n",
    ]
    .iter()
    .enumerate()
    {
        let p = Pkg::new(&format!("re{n}"), &[("src/lib.rs", root), ("src/m.rs", &w)]);
        assert_eq!(p.new_wd("src/m.rs"), APPLIED, "{root}");
    }
}

#[test]
fn unexported_spellings_decline() {
    let w = ty("W");
    for (n, root) in [
        "mod m;\nuse m::W;\n",
        "pub(crate) mod m;\n",
        "mod m;\npub(crate) use m::W;\n",
        "mod m;\npub type Alias = m::W;\n",
        "mod m;\npub fn leak() -> m::W { m::W::new() }\n",
        "mod m;\nmod a { pub use crate::m::W; }\n",
        // `m` is a private module and a pub fn: only the fn is re-exported.
"mod m;\nmod a { mod i { pub fn m() {} } pub use self::i::m; mod m { pub use crate::m::W; } }\npub use a::m;\n",
        "mod m;\nmod a { use crate::m; pub fn m() {} }\npub use a::m as f;\n",
        "mod m;\npub use std::string::String as W;\n",
        // Not reached by the walk: no answer, so no edit.
        "cfg_if::cfg_if! { if #[cfg(unix)] { pub mod m; } }\n",
    ]
    .iter()
    .enumerate()
    {
        let p = Pkg::new(&format!("un{n}"), &[("src/lib.rs", root), ("src/m.rs", &w)]);
        assert_eq!(p.new_wd("src/m.rs"), DECLINED, "{root}");
    }
}

#[test]
fn inline_modules_and_distant_impls() {
    let w = ty("W");
    let root = format!("mod a {{\n{w}}}\npub mod b {{\n{}}}\n", ty("V"));
    let p = Pkg::new("inline", &[("src/lib.rs", &root)]);
    assert_eq!(p.new_wd("src/lib.rs"), (1, 1));
    // The impl sits in a private module; its type is exported from the root.
    let p = Pkg::new(
        "far",
        &[
            ("src/lib.rs", "mod far;\npub struct W { pub x: u8 }\n"),
            (
                "src/far.rs",
                "use crate::W;\nimpl W {\n    pub fn new() -> Self {\n        W { x: 1 }\n    }\n}\n",
            ),
        ],
    );
    assert_eq!(p.new_wd("src/far.rs"), APPLIED);
}

#[test]
fn local_type_shadows_an_exported_one() {
    let src = format!("{}pub fn f() {{\n{}}}\n", ty("W"), ty("W"));
    let p = Pkg::new("local", &[("src/lib.rs", &src)]);
    assert_eq!(p.new_wd("src/lib.rs"), (1, 1));
    // The same one level deeper: the inner impl sits inside the outer's `new`.
    let src = format!(
        "pub struct W;\nimpl W {{\n    pub fn new() -> Self {{\n{}        W\n    }}\n}}\n",
        ty("L")
    );
    let p = Pkg::new("local_deep", &[("src/lib.rs", &src)]);
    assert_eq!(p.new_wd("src/lib.rs"), (1, 1));
}

#[test]
fn module_files_nest_and_follow_path_attrs() {
    let w = ty("W");
    let p = Pkg::new(
        "nest",
        &[
            (
                "src/lib.rs",
                "pub mod a;\npub mod b;\n#[path = \"odd/name.rs\"]\npub mod c;\n\
                 #[cfg_attr(unix, path = \"odd/unix.rs\")]\npub mod d;\n",
            ),
            ("src/a.rs", "pub mod deep;\n"),
            ("src/a/deep.rs", &w),
            ("src/b/mod.rs", "pub mod deep;\nmod shut;\n"),
            ("src/b/deep.rs", &w),
            ("src/b/shut.rs", &w),
            ("src/odd/name.rs", "pub mod kid;\n"),
            ("src/odd/kid.rs", &w),
            ("src/odd/unix.rs", &w),
        ],
    );
    for f in [
        "src/a/deep.rs",
        "src/b/deep.rs",
        "src/odd/kid.rs",
        "src/odd/unix.rs",
    ] {
        assert_eq!(p.new_wd(f), APPLIED, "{f}");
    }
    assert_eq!(p.new_wd("src/b/shut.rs"), DECLINED);
}

#[test]
fn every_target_root_counts() {
    let w = ty("W");
    let p = Pkg::new(
        "roots",
        &[
            ("src/lib.rs", "mod shared;\n"),
            (
                "src/main.rs",
                &format!("pub mod shared;\nmod own;\nfn main() {{}}\n{w}"),
            ),
            ("src/shared.rs", &w),
            ("src/own.rs", &w),
            ("tests/t.rs", &format!("pub mod common;\n{w}")),
            ("tests/common/mod.rs", &w),
            ("code/entry.rs", "pub mod part;\n"),
            ("code/part.rs", &w),
        ],
    );
    for f in [
        "src/main.rs",
        "src/shared.rs",
        "tests/t.rs",
        "tests/common/mod.rs",
    ] {
        assert_eq!(p.new_wd(f), APPLIED, "{f}");
    }
    assert_eq!(p.new_wd("src/own.rs"), DECLINED);
    assert_eq!(p.new_wd("code/part.rs"), DECLINED);
    p.write(
        "Cargo.toml",
        &format!("{PKG}\n[lib]\npath = \"code/entry.rs\" # moved\n"),
    );
    assert_eq!(p.new_wd("code/part.rs"), APPLIED);
}

#[test]
fn the_other_gated_lints() {
    let src = "pub struct L(pub Vec<u8>);\nimpl L {\n    pub fn len(&self) -> usize {\n        self.0.len()\n    }\n}\n\
               /// Doc.\npub fn e() -> Result<u8, std::fmt::Error> {\n    Ok(1)\n}\n\
               pub fn p(x: Option<u8>) -> u8 {\n    x.unwrap()\n}\n";
    let p = Pkg::new(
        "gated",
        &[
            ("src/lib.rs", "pub mod m;\nmod h;\n"),
            ("src/m.rs", src),
            ("src/h.rs", src),
        ],
    );
    for lint in EXPORT_GATED_LINTS
        .iter()
        .filter(|l| **l != "new_without_default")
    {
        assert_eq!(p.run(lint, "src/m.rs"), APPLIED, "{lint}");
        assert_eq!(p.run(lint, "src/h.rs"), DECLINED, "{lint}");
    }
}

#[test]
fn other_lints_pass_unread() {
    let p = Pkg::new(
        "other",
        &[
            ("src/lib.rs", "mod m;\n"),
            ("src/m.rs", "pub fn f() -> u8 {\n    return 1;\n}\n"),
        ],
    );
    assert_eq!(p.run("needless_return", "src/m.rs"), APPLIED);
}

#[test]
fn import_cycles_end() {
    let w = ty("W");
    let p = Pkg::new(
        "cycle",
        &[
            (
                "src/lib.rs",
                "mod a;\nmod b;\npub use a::*;\npub use a::Missing;\n",
            ),
            ("src/a.rs", "pub use crate::b::*;\npub use crate::a::*;\n"),
            (
                "src/b.rs",
                &format!("pub use crate::a::*;\n#[path = \"b.rs\"]\nmod again;\n{w}"),
            ),
        ],
    );
    assert_eq!(p.new_wd("src/b.rs"), APPLIED);
}

/// `needless_return` and the two impl lints, with a slot for attributes.
fn sample(head: &str, on_mod: &str, on_impl: &str, on_fn: &str, on_type: &str) -> String {
    format!(
        "{head}\n{on_mod}\npub mod m {{\n    /// Doc.\n    {on_type}\n    pub struct W(pub u8);\n    {on_impl}\n    impl W {{\n        /// Doc.\n        {on_fn}\n        pub fn new() -> Self {{\n            return W(1);\n        }}\n    }}\n}}\n"
    )
}

#[test]
fn an_allow_on_any_enclosing_node_declines() {
    for lint in ["new_without_default", "needless_return"] {
        let a = format!("#[allow(clippy::{lint})]");
        let head = format!("#![allow(clippy::{lint})]");
        for (n, src) in [
            sample(&head, "", "", "", ""),
            sample("", &a, "", "", ""),
            sample("", "", &a, "", ""),
            sample("", "", "", &a, ""),
            sample("", "", "", &a.replace("allow", "expect"), ""),
            sample("", "", "", "#[allow(clippy::style)]", ""),
            sample("", "", "", "#[allow(clippy::all, reason = \"x\")]", ""),
            sample("", "", "", "#[allow(warnings)]", ""),
            sample(&a.replace("#[allow", "#![warn"), &a, "", "", ""),
        ]
        .iter()
        .enumerate()
        {
            let p = Pkg::new(&format!("off_{lint}{n}"), &[("src/lib.rs", src)]);
            assert_eq!(p.levels(lint, "src/lib.rs"), DECLINED, "{src}");
        }
        for (n, src) in [
            sample("", "", "", "", ""),
            sample("", "", "", "", &a),
            sample(
                "#![allow(clippy::pedantic, clippy::len_zero)]",
                "",
                "",
                "",
                "",
            ),
            sample(&head, "", "", &a.replace("allow", "warn"), ""),
            sample(
                "#![deny(clippy::style)]\n#![allow(warnings)]",
                "",
                "",
                "",
                "",
            ),
        ]
        .iter()
        .enumerate()
        {
            let p = Pkg::new(&format!("on_{lint}{n}"), &[("src/lib.rs", src)]);
            assert_eq!(p.levels(lint, "src/lib.rs"), APPLIED, "{src}");
        }
    }
}

#[test]
fn len_without_is_empty_reads_the_type_too() {
    let src = |on: &str| {
        format!(
            "{on}\npub struct L(pub Vec<u8>);\nimpl L {{\n    pub fn len(&self) -> usize {{\n        self.0.len()\n    }}\n}}\n"
        )
    };
    let on = Pkg::new("lentype0", &[("src/lib.rs", &src(""))]);
    assert_eq!(on.levels("len_without_is_empty", "src/lib.rs"), APPLIED);
    let off = src("#[allow(clippy::len_without_is_empty)]");
    let off = Pkg::new("lentype1", &[("src/lib.rs", &off)]);
    assert_eq!(off.levels("len_without_is_empty", "src/lib.rs"), DECLINED);
}

#[test]
fn a_parent_file_and_its_mod_item_reach_the_module() {
    let w = ty("W");
    let allow = "allow(clippy::new_without_default)";
    let p = Pkg::new(
        "parents",
        &[
            (
                "src/lib.rs",
                &format!("pub mod a;\n#[{allow}]\npub mod b;\npub mod c;\n"),
            ),
            (
                "src/a.rs",
                &format!("#![{allow}]\npub mod kid;\npub mod loud;\npub mod mid;\n"),
            ),
            ("src/a/kid.rs", &w),
            ("src/a/mid.rs", "pub mod low;\n"),
            ("src/a/mid/low.rs", &w),
            (
                "src/a/loud.rs",
                &format!("#![warn(clippy::new_without_default)]\n{w}"),
            ),
            ("src/b.rs", &w),
            ("src/c.rs", &w),
        ],
    );
    let run = |f| p.levels("new_without_default", f);
    assert_eq!(run("src/a/kid.rs"), DECLINED);
    assert_eq!(run("src/a/mid/low.rs"), DECLINED);
    assert_eq!(run("src/b.rs"), DECLINED);
    assert_eq!(run("src/a/loud.rs"), APPLIED);
    assert_eq!(run("src/c.rs"), APPLIED);
}

#[test]
fn the_manifest_reaches_every_file() {
    let p = Pkg::new("manifest", &[("src/lib.rs", &ty("W"))]);
    assert_eq!(p.new_wd("src/lib.rs"), APPLIED);
    p.write(
        "Cargo.toml",
        &format!("{PKG}\n[lints.clippy]\nnew_without_default = \"allow\"\n"),
    );
    assert_eq!(p.levels("new_without_default", "src/lib.rs"), DECLINED);
}

#[test]
fn statements_arms_and_neighbours() {
    let src = "pub fn f(x: u8) -> u8 {\n    #[allow(clippy::needless_bool)]\n    let a = if x > 1 { true } else { false };\n    let b = if x > 2 { true } else { false };\n    match x {\n        #[allow(clippy::needless_bool)]\n        1 => u8::from(if a { true } else { false }),\n        _ => u8::from(if b { true } else { false }),\n    }\n}\n";
    let p = Pkg::new("stmts", &[("src/lib.rs", src)]);
    assert_eq!(p.levels("needless_bool", "src/lib.rs"), (2, 2));
}

#[test]
fn the_site_is_what_clippy_reports() {
    let p = Pkg::new("site", &[("src/lib.rs", &ty("W"))]);
    let j = p.judge("new_without_default", "src/lib.rs");
    let text = ty("W");
    assert!(text[j.kept[0].site.clone()].starts_with("pub fn new()"));
    assert!(j.kept[0].edit.edit.start > j.kept[0].site.end);
}
