use super::*;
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

    /// (applied, declined) for one lint on one file.
    fn run(&self, lint: &str, path: &str) -> (usize, usize) {
        let file = self.0.join(path);
        let src = std::fs::read_to_string(&file).unwrap();
        let parsed = syn::parse_file(&src).unwrap();
        let edits = collect_edits(lint, &src, &parsed);
        let (kept, declined) = ExportResolver::new().retain_exported(&file, &parsed, lint, edits);
        (kept.len(), declined)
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

#[test]
fn a_loose_file_is_its_own_root() {
    let file = std::env::temp_dir().join(format!("i320_loose_{}.rs", std::process::id()));
    std::fs::write(&file, ty("W")).unwrap();
    assert_eq!(candidate_roots(&file), vec![file.clone()]);
    std::fs::remove_file(&file).unwrap();
}
