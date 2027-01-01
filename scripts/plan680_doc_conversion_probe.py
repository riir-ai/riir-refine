"""Compare pinned Clippy fixes with rustdoc missing_docs and Rust dispatch."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

from plan678_binding_return_brace_probe import diagnostics, replay, run


def rustdoc(src, tmp):
    try:
        run("rustdoc", "--edition=2024", "-Dmissing_docs", "-o", tmp, src)
    except subprocess.CalledProcessError as exc:
        if b"missing documentation for a function" in exc.stderr:
            return "missing_docs"
        raise
    return "ok"


def check_doc(attribute):
    with TemporaryDirectory() as tmp:
        src = Path(tmp) / "case.rs"
        original = f"//! Example\n{attribute}\npub fn item() {{}}\nfn main() {{}}\n".encode()
        src.write_bytes(original)
        before = rustdoc(src, tmp)
        reports = list(diagnostics("empty_docs", src, tmp))
        print(repr(attribute), before, len(reports), "reports")
        if before != "ok" or len(reports) != int(attribute in ("///", '#[doc = ""]')):
            raise RuntimeError("unexpected documentation diagnostic")
        for report in reports:
            for note in [report, *report["children"]]:
                edits = [s for s in note["spans"] if s["suggested_replacement"] is not None]
                if edits:
                    raise RuntimeError("driver now offers a fix, review it separately")
            # No suggested span. Test deletion as an independent negative control.
            src.write_bytes(original.replace((attribute + "\n").encode(), b"", 1))
            if rustdoc(src, tmp) != "missing_docs":
                raise RuntimeError("deletion no longer trips missing_docs")
            print("no suggested edit, manual deletion fails missing_docs")



if __name__ == "__main__":
    print(run("clippy-driver", "-V").stdout.decode().strip())
    for attr in ["///", '#[doc = ""]', "/// Detail\n///", "/// Detail"]:
        check_doc(attr)
    for name, body in [("direct", "self.0"), ("macro", "read!(self)"),
                       ("associated", "Self::VALUE")]:
        replay("from_over_into", name, """
struct A(u8);
impl A { const VALUE: u8 = 7; }
macro_rules! read { ($v:expr) => { $v.0 }; }
impl Into<u8> for A { fn into(self) -> u8 { BODY } }
fn main() { let n: u8 = A(7).into(); println!("{n}"); }
""".replace("BODY", body))
    replay("from_over_into", "token dispatch", """
struct A(u8);
macro_rules! read { (val) => { 9 }; ($v:expr) => { $v.0 }; }
impl Into<u8> for A { fn into(self) -> u8 { read!(self) } }
fn main() { let n: u8 = A(7).into(); println!("{n}"); }
""")
