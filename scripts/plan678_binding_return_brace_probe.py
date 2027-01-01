"""Replay match_single_binding, nonstandard_macro_braces and new_ret_no_self.

Each diagnostic is applied on its own, compiled under Rust 2024, and the
program's output is compared with the original's.
"""

import json
from pathlib import Path
import tempfile

from plan673_trait_dispatch_probe import run

GUARD = """
struct Guard(u8);
impl Guard {
    fn value(&self) -> u8 { self.0 }
    fn part(&self) -> &u8 { &self.0 }
}
impl Drop for Guard {
    fn drop(&mut self) { print!("drop{} ", self.0); }
}
"""

MATCH_CASES = {
    "plain value": """
fn main() { let a = 3; match a + 1 { b => println!("{b}") } }
""",
    "wildcard on a call": """
fn f() -> u8 { print!("call "); 1 }
fn main() { match f() { _ => println!("body") } }
""",
    "wildcard on a place": """
fn main() { let s = String::from("a"); match s { _ => println!("body") } println!("{s}"); }
""",
    "copied out of a guard": GUARD + """
fn main() { match Guard(1).value() { v => println!("use{v}") } }
""",
    "borrowed from a guard": GUARD + """
fn main() { match Guard(1).part() { v => println!("use{v}") } }
""",
    "guard bound": GUARD + """
fn main() { match Guard(1) { g => println!("use{}", g.0) } println!("after"); }
""",
    "lock held for the arm": """
use std::sync::Mutex;
fn main() {
    let m = Mutex::new(1);
    match *m.lock().unwrap() { v => println!("{v} {}", m.try_lock().is_ok()) }
}
""",
    "value position": GUARD + """
fn main() { let n = match Guard(1).value() { v => { print!("use{v} "); v + 1 } }; println!("{n}"); }
""",
    "outer name shadowed": """
fn main() { let v = 1; match v + 1 { v => println!("{v}") } println!("{v}"); }
""",
}

BRACE_CASES = {
    "vec and println": """
fn main() { let v = vec!{1, 2}; println!["{}", v.len()]; }
""",
    "statement braces": """
fn main() { println!{"a"} println!{"b"} }
""",
    "tail braces": """
fn f() -> String { format!{"a"} }
fn main() { println!("{}", f()); }
""",
    "statement braces then a unary": """
fn f() -> i32 { let x = 2; println!{"a"} -x }
fn main() { println!("{}", f()); }
""",
    "user macro of a standard name": """
macro_rules! vec { ($($t:tt)*) => { stringify!($($t)*) }; }
fn main() { println!("{}", vec!{a b}); }
""",
    "seen as tokens by another macro": """
macro_rules! shape {
    (vec ! { $($t:tt)* }) => { "braces" };
    (vec ! [ $($t:tt)* ]) => { "brackets" };
}
fn main() { println!("{}", shape!(vec!{1})); let _ = vec!{1}; }
""",
}

RETURN_CASES = {
    "returns another type": """
pub struct A;
pub struct B;
impl A { pub fn new() -> B { B } }
fn main() { let _ = A::new(); println!("ok"); }
""",
}


def diagnostics(lint, src, tmp):
    result = run("clippy-driver", "--edition=2024", "--emit=metadata", "-Aclippy::all",
                 f"-Wclippy::{lint}", "--out-dir", tmp, "--error-format=json", src)
    for line in result.stderr.splitlines():
        diag = json.loads(line)
        if (diag.get("code") or {}).get("code") == "clippy::" + lint:
            yield diag


def output(src, exe):
    """The program's output, or the compiler's error codes."""
    import subprocess
    built = subprocess.run(["rustc", "--edition=2024", "-Awarnings", "--error-format=short",
                            str(src), "-o", str(exe)],
                           capture_output=True, text=True, encoding="utf-8", errors="replace")
    if built.returncode:
        return "NO BUILD " + built.stderr.splitlines()[0].split(": ", 1)[1]
    return run(exe).stdout.decode().strip()


def replay(lint, name, source):
    source = source.encode()
    with tempfile.TemporaryDirectory(prefix="p678-") as tmp:
        src = Path(tmp) / "case.rs"
        exe = Path(tmp) / "case.exe"
        src.write_bytes(source)
        found = list(diagnostics(lint, src, tmp))
        before = output(src, exe)
        print(f"[{lint}] {name}: {len(found)} report(s), before: {before!r}")
        for diag in found:
            spans = sorted(
                ((s["byte_start"], s["byte_end"], s["suggested_replacement"].encode(),
                  s["suggestion_applicability"])
                 for note in [diag, *diag["children"]] for s in note["spans"]
                 if s["suggested_replacement"] is not None), reverse=True)
            if not spans:
                print("   no edit offered")
                continue
            text = source
            for lo, hi, new, _ in spans:
                text = text[:lo] + new + text[hi:]
            src.write_bytes(text)
            after = output(src, exe)
            verdict = "same" if after == before else "DIFFERENT"
            shown = spans[0][2].decode().replace("\n", " ")
            print(f"   {spans[0][3]} {verdict}: {after!r}  <- {shown[:90]}")


if __name__ == "__main__":
    for lint, cases in (("match_single_binding", MATCH_CASES),
                        ("nonstandard_macro_braces", BRACE_CASES),
                        ("new_ret_no_self", RETURN_CASES)):
        for name, source in cases.items():
            replay(lint, name, source)
