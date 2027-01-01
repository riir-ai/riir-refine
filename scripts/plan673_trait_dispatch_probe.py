"""Replay two Clippy suggestions on independent, local Rust fixtures."""

import json
from pathlib import Path
import subprocess
import tempfile

DEFAULT = b"""
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[derive(Default)]
struct Plain;
struct Traced;
impl Default for Traced {
    fn default() -> Self {
        CALLS.fetch_add(1, Relaxed);
        Self
    }
}
fn main() {
    let _: Plain = Plain::default();
    let _: Traced = Traced::default();
    println!("{}", CALLS.load(Relaxed));
}
"""

ORDER = b"""
use std::cmp::Ordering;
#[derive(Eq, PartialEq)]
struct Key(u8);
impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) }
}
impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}
fn main() {
    for other in [0, 1, 2] {
        println!("{:?} {:?}", Key(1).partial_cmp(&Key(other)), Ord::cmp(&Key(1), &Key(other)));
    }
}
"""
SHADOW = ORDER + b"""
impl Key {
    fn cmp(&self, other: &Self) -> Ordering { other.0.cmp(&self.0) }
}
"""


def run(*args):
    return subprocess.run(args, check=True, capture_output=True, timeout=30)


def replay(case, lint, source, applicability, expected):
    with tempfile.TemporaryDirectory(prefix="dispatch-") as tmp:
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
            spans = [s for note in [diag, *diag["children"]] for s in note["spans"]
                     if s["suggested_replacement"] is not None]
            span, = spans
            if span["suggestion_applicability"] != applicability:
                raise RuntimeError(f"{case}: recheck suggestion applicability")
            edits.append((span["byte_start"], span["byte_end"],
                          span["suggested_replacement"].encode()))
        # Replay each diagnostic independently so a change in one impl
        # cannot mask the effects of another.
        variants = [source]
        for lo, hi, replacement in sorted(edits):
            print(case, applicability, lo, source[lo:hi], replacement)
            variants.append(source[:lo] + replacement + source[hi:])
        observed = []
        for variant in variants:
            src.write_bytes(variant)
            run("rustc", "--edition=2024", src, "-o", exe)
            observed.append(run(exe).stdout.decode().strip())
        if observed != expected:
            raise RuntimeError(f"{case}: recheck edit count and behavior {observed!r}")
        print(case, observed)


if __name__ == "__main__":
    print(run("clippy-driver", "-V").stdout.decode().strip())
    replay("defaults", "default_constructed_unit_structs", DEFAULT,
           "MachineApplicable", ["1", "1", "0"])
    agree = "Some(Greater) Greater\nSome(Equal) Equal\nSome(Less) Less"
    diverge = "Some(Less) Greater\nSome(Equal) Equal\nSome(Greater) Less"
    replay("ordering", "non_canonical_partial_ord_impl", ORDER,
           "Unspecified", [agree, agree])
    replay("shadow", "non_canonical_partial_ord_impl", SHADOW,
           "Unspecified", [agree, diverge])
