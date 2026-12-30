"""Replay Clippy's actual format-borrow edits against rustc (Plan 663)."""
import json
from pathlib import Path
import subprocess
import tempfile

LINT = "clippy::useless_borrows_in_formatting"
CASES = [
    ('"{}", &s', True, None),
    ('"{}", &n', True, None),
    ('"{:?}", &t', True, None),
    ('"n = {}", &(n + 1)', True, None),
    ('"{:p}", &n', False, None),
    ('"{:?}", n', False, None),
    ('"{0} {0:p}", &n', True, "E0277"),
    ('"{}", &t.len()', True, None),
    ('"{}", &t[..]', False, None),
    ('"{}", &&n', True, None),
]


def check(path, driver, expected=None):
    cmd = [driver, "--edition=2024", "--crate-type=lib", "--emit=metadata",
           "--out-dir", str(path.parent), "--error-format=json", "-Aunused"]
    if driver == "clippy-driver":
        cmd.append("-W" + LINT)
    run = subprocess.run(cmd + [str(path)], capture_output=True, timeout=30,
                         encoding="utf-8", errors="strict")
    items = [json.loads(line) for line in run.stderr.splitlines()]
    errors = [d for d in items if d["level"] == "error" and d.get("code")]
    if expected:
        if (run.returncode != 1 or len(errors) != 1 or errors[0]["code"]["code"] != expected
                or "Pointer" not in errors[0]["message"]):
            raise RuntimeError("Expected Pointer failure: " + run.stderr)
    else:
        run.check_returncode()
    return items


def main():
    with tempfile.TemporaryDirectory(prefix="format-borrow-") as tmp:
        path = Path(tmp) / "sample.rs"
        for args, fires, error in CASES:
            src = ('pub fn demo(n: i32, s: &str, t: String) { println!(' + args + '); }').encode()
            path.write_bytes(src)
            check(path, "rustc")
            items = check(path, "clippy-driver")
            hits = [d for d in items if (d.get("code") or {}).get("code") == LINT]
            if len(hits) != int(fires):
                raise RuntimeError(f"{args}: expected {int(fires)} warnings, got {hits}")
            if fires:
                edit, = [span for child in hits[0]["children"] for span in child["spans"]
                         if span["suggested_replacement"] is not None]
                if edit["suggestion_applicability"] != "MachineApplicable" or edit["file_name"] != str(path):
                    raise RuntimeError(str(edit))
                replacement = edit["suggested_replacement"].encode()
                path.write_bytes(src[:edit["byte_start"]] + replacement + src[edit["byte_end"]:])
                check(path, "rustc", error)
            print(args, error or ("compiled edit" if fires else "no warning"))


if __name__ == "__main__":
    main()
