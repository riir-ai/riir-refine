"""Replay both Clone diagnostics independently against a canonical control."""

import json
from pathlib import Path
import subprocess
import tempfile


SOURCE = b"""\
use std::sync::atomic::{AtomicUsize, Ordering};
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[derive(Copy)]
struct Counted(u8);
impl Clone for Counted {
    fn clone(&self) -> Self {
        CALLS.fetch_add(1, Ordering::SeqCst);
        *self
    }
}
#[derive(Copy)]
struct Plain(u8);
impl Clone for Plain {
    fn clone(&self) -> Self { *self }
}
fn main() {
    println!("{} {} {}", Counted(7).clone().0, Plain(9).clone().0, CALLS.load(Ordering::SeqCst));
}
"""


def run(*args):
    return subprocess.run(args, check=True, capture_output=True, timeout=30)


def main():
    print(run("clippy-driver", "-V").stdout.decode().strip())
    with tempfile.TemporaryDirectory(prefix="clone-screen-") as tmp:
        src = Path(tmp) / "probe.rs"
        exe = Path(tmp) / "probe.exe"
        src.write_bytes(SOURCE)
        diagnostics = run("clippy-driver", "--edition=2024", "--emit=metadata",
                          "--out-dir", tmp, "--error-format=json", src).stderr
        edits = {}
        for line in diagnostics.splitlines():
            d = json.loads(line)
            code = (d.get("code") or {}).get("code")
            if code not in ("clippy::non_canonical_clone_impl", "clippy::clone_on_copy"):
                continue
            span, = [s for c in [d, *d["children"]] for s in c["spans"]
                     if s["suggested_replacement"] is not None]
            lo, hi = span["byte_start"], span["byte_end"]
            original = SOURCE[lo:hi]
            if span["file_name"] != str(src) or original in edits:
                raise RuntimeError(span)
            changed = SOURCE[:lo] + span["suggested_replacement"].encode() + SOURCE[hi:]
            edits[original] = (code, span["suggestion_applicability"], changed)

        body = b"{\n        CALLS.fetch_add(1, Ordering::SeqCst);\n        *self\n    }"
        cases = {
            body: ("clippy::non_canonical_clone_impl", "MaybeIncorrect", b"7 9 0"),
            b"Counted(7).clone()": ("clippy::clone_on_copy", "MachineApplicable", b"7 9 0"),
            b"Plain(9).clone()": ("clippy::clone_on_copy", "MachineApplicable", b"7 9 1"),
        }
        if edits.keys() != cases.keys():
            raise RuntimeError(edits.keys())
        variants = [("original", SOURCE, b"7 9 1")]
        for original, (code, applicability, expected) in cases.items():
            actual, grade, changed = edits[original]
            if (code, applicability) != (actual, grade):
                raise RuntimeError((actual, grade))
            variants.append((f"{code} {grade} {original[:10]!r}", changed, expected))
        for label, source, expected in variants:
            src.write_bytes(source)
            run("rustc", "--edition=2024", src, "-o", exe)
            got = run(exe).stdout.strip()
            if got != expected:
                raise RuntimeError((label, got, expected))
            print(label, got.decode())


if __name__ == "__main__":
    main()
