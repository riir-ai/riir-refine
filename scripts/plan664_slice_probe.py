"""Replay the pinned Clippy suggestion against a UTF-8 boundary matrix."""
import json
from pathlib import Path
import subprocess
import tempfile

LINT = "clippy::sliced_string_as_bytes"
SOURCE = b"pub fn prefix(s: &str, n: usize) -> &[u8] { s[..n].as_bytes() }"
CHECK = r'''
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for s in ["ab", "é", "ก", "🦀"] {
        for n in 0..=s.len()+1 {
            let result = std::panic::catch_unwind(|| prefix(s, n));
            let expected = if cfg!(edited) || s.is_char_boundary(n) {
                s.as_bytes().get(..n)
            } else {
                None
            };
            assert_eq!(result.ok(), expected, "{s} {n}");
        }
    }
}
'''


def main():
    with tempfile.TemporaryDirectory(prefix="slice-probe-") as tmp:
        src = Path(tmp) / "sample.rs"
        src.write_bytes(SOURCE)
        run = subprocess.run(["clippy-driver", "--crate-type=lib", "--emit=metadata",
                              "--error-format=json", "--out-dir", tmp, str(src)],
                             capture_output=True, check=True, timeout=30, encoding="utf-8")
        diagnostics = map(json.loads, run.stderr.splitlines())
        hit, = [d for d in diagnostics if (d.get("code") or {}).get("code") == LINT]
        edit, = [s for c in hit["children"] for s in c["spans"]
                 if s["suggested_replacement"] is not None]
        if edit["file_name"] != str(src) or edit["suggestion_applicability"] != "MaybeIncorrect":
            raise RuntimeError(edit)
        replacement = edit["suggested_replacement"].encode()
        changed = SOURCE[:edit["byte_start"]] + replacement + SOURCE[edit["byte_end"]:]
        exe = Path(tmp) / "sample.exe"
        for code, flags in [(SOURCE, []), (changed, ["--cfg", "edited"])]:
            src.write_bytes(code + CHECK.encode())
            subprocess.run(["rustc", "--edition=2024", *flags, str(src), "-o", str(exe)],
                           check=True, timeout=30)
            subprocess.run([str(exe)], check=True, timeout=10)
            print(code.decode(), "PASS")


if __name__ == "__main__":
    main()
