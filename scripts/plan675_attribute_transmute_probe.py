"""Check diagnostic preservation across cfgs and inspect identity transmute edits."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from plan673_trait_dispatch_probe import run

SOURCE = b"""
#[cfg_attr(strict, must_use)]
pub struct Receipt;
#[must_use]
pub fn issue() -> Receipt { Receipt }
#[must_use = "inspect the receipt"]
pub fn explicit() -> Receipt { Receipt }
pub fn number(x: u32) -> u32 { unsafe { std::mem::transmute::<u32,u32>(x) } }
pub fn owned(x: String) -> String { unsafe { std::mem::transmute::<String,String>(x) } }
fn main() { issue(); explicit(); }
"""


def diagnostics(path, strict):
    flags = ["--cfg", "strict"] if strict else []
    result = run("clippy-driver", "--edition=2024", "--emit=metadata",
                 "--out-dir", path.parent, "--error-format=json", *flags, path)
    for line in result.stderr.splitlines():
        diag = json.loads(line)
        key = (diag.get("code") or {}).get("code")
        if key:
            yield key, [s for note in [diag, *diag["children"]] for s in note["spans"]
                        if s["suggested_replacement"] is not None]


def main():
    print(run("clippy-driver", "-V").stdout.decode().strip())
    with TemporaryDirectory(prefix="plan675-") as tmp:
        path = Path(tmp) / "case.rs"
        path.write_bytes(SOURCE)
        rows = list(diagnostics(path, True))
        if [edits for key, edits in rows if key == "clippy::useless_transmute"] != [[], []]:
            raise RuntimeError("identity transmute diagnostic or edit count changed")
        [edit], = [edits for key, edits in rows if key == "clippy::double_must_use"]
        if (edit["suggestion_applicability"], edit["suggested_replacement"]) != ("MachineApplicable", ""):
            raise RuntimeError("attribute suggestion changed")
        changed = SOURCE[:edit["byte_start"]] + SOURCE[edit["byte_end"]:]
        for source, expected in [(SOURCE, [4, 2]), (changed, [3, 1])]:
            path.write_bytes(source)
            counts = [sum(key == "unused_must_use" for key, _ in diagnostics(path, strict))
                      for strict in (True, False)]
            print("unused_must_use strict/plain", counts)
            if counts != expected:
                raise RuntimeError(f"expected {expected}, got {counts}")


if __name__ == "__main__":
    main()
