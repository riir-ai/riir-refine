"""Replay Clippy's actual byte edits and compare observable Rust behavior."""
import json
from pathlib import Path
import subprocess
import tempfile

SOURCE = b"""use std::cell::Cell;
fn main() {
    let pass = std::env::args().len() > 1;
    let cell = Cell::new(false);
    let value = Some(cell.replace(true)).filter(|_| cell.get());
    let owned = Some(String::from("owned")).filter(|_| pass);
    let plain = Some(7).filter(|_| pass);
    let dependent = Some(7).filter(|n| *n > 2);
    println!("{value:?} {owned:?} {plain:?} {dependent:?}");
}
"""


def run(*args):
    return subprocess.run(args, check=True, capture_output=True, timeout=30).stdout


def main():
    print(run("clippy-driver", "-V").decode().strip())
    with tempfile.TemporaryDirectory(prefix="some-filter-") as directory:
        src = Path(directory) / "probe.rs"
        exe = src.with_suffix(".exe")
        src.write_bytes(SOURCE)
        diagnostics = subprocess.run(["clippy-driver", "--edition=2024", "--emit=metadata",
                          "--out-dir", directory, "--error-format=json", src], check=True, capture_output=True, timeout=30).stderr
        edits = []
        for line in diagnostics.splitlines():
            diag = json.loads(line)
            if (diag.get("code") or {}).get("code") != "clippy::some_filter":
                continue
            span, = [s for child in [diag, *diag["children"]] for s in child["spans"]
                     if s["suggested_replacement"] is not None]
            lo, hi = span["byte_start"], span["byte_end"]
            if span["suggestion_applicability"] != "MaybeIncorrect":
                raise RuntimeError("Recheck the upstream applicability before updating this screen")
            print(SOURCE[lo:hi].decode(), span["suggestion_applicability"], span["suggested_replacement"])
            edits.append((lo, hi, span["suggested_replacement"].encode()))
        if len(edits) != 3 or any(b"|n|" in SOURCE[a:b] for a, b, _ in edits):
            raise RuntimeError("Expected three edits and no edit to the dependent predicate")
        edited = SOURCE
        for lo, hi, replacement in sorted(edits, reverse=True):
            edited = edited[:lo] + replacement + edited[hi:]
        for source, first in ((SOURCE, "Some(false)"), (edited, "None")):
            src.write_bytes(source)
            run("rustc", "--edition=2024", src, "-o", exe)
            for args, tail in [((), 'None None Some(7)'), (("pass",), 'Some("owned") Some(7) Some(7)')]:
                actual = run(exe, *args).decode().strip()
                print(actual)
                if actual != f"{first} {tail}":
                    raise RuntimeError("Re-adjudicate the behavior matrix")


if __name__ == "__main__":
    main()
