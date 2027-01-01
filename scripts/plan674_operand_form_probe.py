"""Replay cmp_owned and op_ref suggestions on independent Rust fixtures.

Each diagnostic is applied on its own, compiled under Rust 2024, and the
program's output is compared with the original's. `expected` holds the
original output first, then one entry per edit in source order.
"""

import json
from pathlib import Path
import tempfile

from plan673_trait_dispatch_probe import run

PLAIN_CMP = b"""
fn main() {
    let x: &str = &String::from("a");
    println!("{} {}", x.to_owned() == "a", x.to_string() != "b");
}
"""

# ToOwned changes the value, so the owned comparison folds case.
FOLDING = b"""
use std::borrow::Borrow;
#[derive(PartialEq)]
struct Raw(&'static str);
struct Folded(String);
impl Borrow<Raw> for Folded {
    fn borrow(&self) -> &Raw { &Raw("") }
}
impl ToOwned for Raw {
    type Owned = Folded;
    fn to_owned(&self) -> Folded { Folded(self.0.to_lowercase()) }
}
impl PartialEq<Raw> for Folded {
    fn eq(&self, other: &Raw) -> bool { self.0 == other.0.to_lowercase() }
}
fn main() {
    println!("{}", Raw("Key").to_owned() == Raw("KEY"));
}
"""

# Display has an effect, and the borrowed type has its own PartialEq.
DISPLAY = b"""
use std::cell::Cell;
use std::fmt;
thread_local!(static CALLS: Cell<u32> = const { Cell::new(0) });
struct Name(&'static str);
impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        CALLS.set(CALLS.get() + 1);
        f.write_str(self.0)
    }
}
impl PartialEq<str> for Name {
    fn eq(&self, other: &str) -> bool { self.0.len() == other.len() }
}
impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool { self.0.len() == other.len() }
}
fn main() {
    println!("{} {}", Name("abc").to_string() == "xyz", CALLS.get());
}
"""

PLAIN_REF = b"""
fn main() {
    let (a, b, c) = (String::from("q"), String::from("q"), "q");
    println!("{} {}", &a == &b, &a == c);
}
"""

# Copy operands whose impls differ by operand form.
FORMS = b"""
use std::ops::Add;
#[derive(Clone, Copy)]
struct M;
impl Add for M {
    type Output = &'static str;
    fn add(self, _: M) -> &'static str { "value" }
}
impl Add<&M> for &M {
    type Output = &'static str;
    fn add(self, _: &M) -> &'static str { "refs" }
}
impl Add<&M> for M {
    type Output = &'static str;
    fn add(self, _: &M) -> &'static str { "right ref" }
}
struct Left;
impl PartialEq<M> for Left {
    fn eq(&self, _: &M) -> bool { true }
}
impl PartialEq<&M> for Left {
    fn eq(&self, _: &&M) -> bool { false }
}
fn main() {
    let (a, b) = (M, M);
    println!("{} {} {}", &a + &b, a + &b, Left == &b);
}
"""

# Removing the references would move both operands out.
MOVE_ONLY = b"""
use std::ops::Add;
struct V(u8);
impl Add for V {
    type Output = u8;
    fn add(self, other: V) -> u8 { self.0 + other.0 }
}
impl Add for &V {
    type Output = u8;
    fn add(self, other: &V) -> u8 { self.0 + other.0 }
}
fn main() {
    let (a, b) = (V(1), V(2));
    println!("{} {}", &a + &b, &a + &b);
}
"""


def replay(case, lint, source, expected):
    with tempfile.TemporaryDirectory(prefix="operand-") as tmp:
        src = Path(tmp) / "case.rs"
        exe = src.with_suffix(".exe")
        src.write_bytes(source)
        result = run("clippy-driver", "--edition=2024", "--emit=metadata",
                     "--out-dir", tmp, "--error-format=json", src)
        edits = []
        for line in result.stderr.splitlines():
            diag = json.loads(line)
            if (diag.get("code") or {}).get("code") != "clippy::" + lint:
                continue
            # One suggestion can cover both operands, so keep its spans together.
            edits.append(sorted(
                ((s["byte_start"], s["byte_end"], s["suggested_replacement"].encode(),
                  s["suggestion_applicability"])
                 for note in [diag, *diag["children"]] for s in note["spans"]
                 if s["suggested_replacement"] is not None), reverse=True))
        variants = [source]
        for spans in sorted(edits, key=lambda spans: spans[-1][0]):
            text = source
            for lo, hi, replacement, applicability in spans:
                print(" ", applicability, source[lo:hi], "->", replacement)
                text = text[:lo] + replacement + text[hi:]
            variants.append(text)
        observed = []
        for variant in variants:
            src.write_bytes(variant)
            run("rustc", "--edition=2024", "-Awarnings", src, "-o", exe)
            observed.append(run(exe).stdout.decode().strip())
        if observed != expected:
            raise RuntimeError(f"{case}: recheck edit count and behavior {observed!r}")
        print(lint, case, observed)


if __name__ == "__main__":
    print(run("clippy-driver", "-V").stdout.decode().strip())
    replay("plain", "cmp_owned", PLAIN_CMP, ["true true"] * 3)
    replay("folding", "cmp_owned", FOLDING, ["true", "false"])
    replay("display", "cmp_owned", DISPLAY, ["false 1", "true 0"])
    replay("plain", "op_ref", PLAIN_REF, ["true true"] * 3)
    replay("forms", "op_ref", FORMS,
           ["refs right ref false", "value right ref false",
            "refs value false", "refs right ref true"])
    replay("move-only", "op_ref", MOVE_ONLY, ["3 3"])
