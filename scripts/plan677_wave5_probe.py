"""Inspect five wave-5 lint diagnostics using local, dependency-free fixtures."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from plan673_trait_dispatch_probe import run

CASES = {
    "empty_line_after_outer_attr": "#[inline]\n\npub fn f() {}",
    "needless_doctest_main": """/// ```
/// fn main() {
///     assert_eq!(2 + 2, 4);
/// }
/// ```
pub fn f() {}""",
    "suspicious_arithmetic_impl": """pub struct Bit(pub bool);
impl std::ops::Add for Bit {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}""",
    "write_literal": """pub fn f(w: &mut impl std::fmt::Write) -> std::fmt::Result {
    write!(w, "v={}", "a{b}")
}""",
    "single_range_in_vec_init": """pub fn f() -> Vec<std::ops::Range<usize>> {
    vec![0..4]
}""",
}


def inspect(src, lint):
    result = run("clippy-driver", "--edition=2024", "--crate-type=lib",
                 "--emit=metadata", "--out-dir", src.parent, "--error-format=json", src)
    rows = [json.loads(line) for line in result.stderr.splitlines()]
    diag, = [d for d in rows if (d.get("code") or {}).get("code") == "clippy::" + lint]
    edits = [s for msg in [diag, *diag["children"]] for s in msg["spans"]
             if s["suggested_replacement"] is not None]
    if lint == "write_literal":
        if len(edits) != 2 or any(s["suggestion_applicability"] != "MachineApplicable"
                                  for s in edits):
            raise ValueError(edits)
        original = edited = src.read_bytes()
        for span in sorted(edits, key=lambda s: s["byte_start"], reverse=True):
            edited = (edited[:span["byte_start"]] + span["suggested_replacement"].encode()
                      + edited[span["byte_end"]:])
        for source in (original, edited):
            src.write_bytes(source + b'fn main(){let mut s=String::new();'
                            b'f(&mut s).unwrap();print!("{s}");}')
            binary = src.with_suffix(".exe")
            run("rustc", "--edition=2024", src, "-o", binary)
            if run(binary).stdout != b"v=a{b}":
                raise ValueError(source)
    print(lint, [(s["suggestion_applicability"], s["suggested_replacement"]) for s in edits])


def doctest(root, source, label):
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)
        manifest = folder / "Cargo.toml"
        manifest.write_text('[package]\nname="doc_probe"\nversion="0.1.0"\nedition="2024"\n'
                            '[lib]\npath="lib.rs"\n', encoding="utf-8")
        (folder / "lib.rs").write_text(source, encoding="utf-8")
        result = run("cargo", "test", "--offline", "--doc", "--manifest-path", manifest,
                     "--target-dir", root / label)
        if b"1 passed; 0 failed" not in result.stdout:
            raise ValueError(result.stdout)
        print(label, "1 doctest passed")


if __name__ == "__main__":
    print(run("clippy-driver", "-V").stdout.decode().strip())
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        path = root / "fixture.rs"
        for key, body in CASES.items():
            path.write_text(body + "\n", encoding="utf-8")
            inspect(path, key)
        before = CASES["needless_doctest_main"]
        doctest(root, before, "before")
        doctest(root, before.replace("/// fn main() {\n", "").replace("/// }\n", ""), "after")
