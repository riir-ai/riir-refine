"""Check ref-argument diagnostics and replay Clippy's expect edit on both paths."""
import json
from pathlib import Path
import subprocess
import tempfile

SOURCE = b"""
pub fn length(ref s: String) -> usize { s.len() }
pub fn borrowed(s: &str) -> usize { s.len() }
pub fn value(x: Option<u32>, message: fn() -> String) -> u32 {
    x.expect(&message())
}
"""
CHECK = b"""
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static CALLS: AtomicUsize = AtomicUsize::new(0);
fn message() -> String {
    CALLS.fetch_add(1, SeqCst);
    String::from("missing")
}
fn main() {
    assert_eq!(length(String::from("abc")), borrowed("abc"));
    assert_eq!(value(Some(7), message), 7);
    let success = CALLS.swap(0, SeqCst);
    std::panic::set_hook(Box::new(|_| {}));
    let err = std::panic::catch_unwind(|| value(None, message)).unwrap_err();
    assert!(err.downcast_ref::<String>().is_some_and(|s| s.contains("missing"))
        || err.downcast_ref::<&str>().is_some_and(|s| s.contains("missing")));
    println!("{success} {}", CALLS.load(SeqCst));
}
"""


def edits(diagnostics, name):
    hit, = [d for d in diagnostics if (d.get("code") or {}).get("code") == "clippy::" + name]
    return [s for c in [hit, *hit["children"]] for s in c["spans"]
            if s["suggested_replacement"] is not None]


def main():
    with tempfile.TemporaryDirectory(prefix="ref-expect-") as tmp:
        src = Path(tmp) / "probe.rs"
        exe = Path(tmp) / "probe.exe"
        src.write_bytes(SOURCE)
        result = subprocess.run(
            ["clippy-driver", "--edition=2024", "--crate-type=lib", "--emit=metadata",
             "--error-format=json", "--out-dir", tmp, str(src)],
            check=True, capture_output=True, encoding="utf-8", timeout=30)
        diagnostics = [json.loads(line) for line in result.stderr.splitlines()]
        if edits(diagnostics, "toplevel_ref_arg"):
            raise RuntimeError("ref argument gained a suggestion, review again")
        edit, = edits(diagnostics, "expect_fun_call")
        start, end = edit["byte_start"], edit["byte_end"]
        if (edit["file_name"] != str(src) or SOURCE[start:end] != b"expect(&message())"
                or edit["suggestion_applicability"] != "MachineApplicable"):
            raise RuntimeError(edit)
        changed = SOURCE[:start] + edit["suggested_replacement"].encode() + SOURCE[end:]
        for code, expected in [(SOURCE, "1 1"), (changed, "0 1")]:
            src.write_bytes(code + CHECK)
            subprocess.run(["rustc", "--edition=2024", str(src), "-o", str(exe)],
                           check=True, timeout=30)
            counts = subprocess.run([str(exe)], check=True, capture_output=True,
                                    encoding="utf-8", timeout=10).stdout.strip()
            if counts != expected:
                raise RuntimeError((counts, expected))
            print("message calls (Some None)", counts)


if __name__ == "__main__":
    main()
