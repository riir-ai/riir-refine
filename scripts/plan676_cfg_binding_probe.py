"""Replay Clippy's rustfmt attribute edits and inspect binding diagnostics."""
import json
from pathlib import Path
from subprocess import CalledProcessError
from tempfile import TemporaryDirectory

from plan673_trait_dispatch_probe import run

ATTR = "clippy::deprecated_cfg_attr"
NAME = "clippy::just_underscores_and_digits"
BODY = b"""
fn next(_1: u8) -> u8 { let _1 = _1 + 1; _1 }
fn main() {
    let (_2, __3) = (next(1), 2);
    let apply = |_4: u8| _4 + 1;
    println!("{_2} {__3} {}", apply(4));
}
"""


def inspect(path, active):
    flags = ["--cfg", "rustfmt"] if active else []
    try:
        result = run("clippy-driver", "--edition=2024", "--emit=metadata",
                     "--out-dir", path.parent, "--error-format=json", *flags, path)
    except CalledProcessError as error:
        if b"cannot find attribute `rustfmt_skip`" not in error.stderr:
            raise
        return None
    rows = []
    for line in result.stderr.splitlines():
        diag = json.loads(line)
        key = (diag.get("code") or {}).get("code")
        if key in (ATTR, NAME):
            edits = [s for note in [diag, *diag["children"]] for s in note["spans"]
                     if s["suggested_replacement"] is not None]
            rows.append((key, edits, diag["spans"][0]))
    return rows


def check(path, attr, legacy=False):
    source = attr + BODY
    path.write_bytes(source)
    rows = inspect(path, False)
    bindings = [span for key, edits, span in rows if key == NAME and not edits]
    names = [source[s["byte_start"]:s["byte_end"]] for s in bindings]
    if sorted(names) != sorted([b"_1", b"_1", b"_2", b"__3"]) or len(rows) != 5:
        raise ValueError(rows)
    [edit], = [edits for key, edits, _ in rows if key == ATTR]
    if (edit["suggestion_applicability"], edit["suggested_replacement"]) != (
            "MachineApplicable", "#[rustfmt::skip]"):
        raise ValueError(edit)
    if (inspect(path, True) is None) != legacy:
        raise ValueError("unexpected rustfmt cfg outcome")
    changed = (source[:edit["byte_start"]] + edit["suggested_replacement"].encode()
               + source[edit["byte_end"]:])
    if changed != b"#[rustfmt::skip]" + BODY:
        raise ValueError(changed)
    path.write_bytes(changed)
    for active in (False, True):
        after = inspect(path, active)
        if after is None or [key for key, _, _ in after] != [NAME] * 4:
            raise ValueError(after)
    print(attr.decode(), "=> #[rustfmt::skip], both cfgs compile, four names without edits")


if __name__ == "__main__":
    print(run("clippy-driver", "-V").stdout.decode().strip())
    with TemporaryDirectory(prefix="plan676-") as tmp:
        case = Path(tmp) / "case.rs"
        check(case, b"#[cfg_attr(rustfmt, rustfmt_skip)]", legacy=True)
        check(case, b"#[cfg_attr(rustfmt, rustfmt::skip)]")
        check(case, b"#[cfg_attr(rustfmt, /* preserve me */ rustfmt::skip)]")
