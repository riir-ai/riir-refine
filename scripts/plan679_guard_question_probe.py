"""Replay complete Clippy suggestions on Rust 2024 pattern and return fixtures."""
from pathlib import Path
from tempfile import TemporaryDirectory

from plan678_binding_return_brace_probe import diagnostics, output, run


def guard(condition, fallback="_ => 3"):
    return f"""#![deny(unreachable_patterns)]
fn f(n: Option<u8>) -> u8 {{
    match n {{
        Some(x) if {condition} => 1,
        {fallback}
    }}
}}
fn main() {{ for n in [None, Some(1), Some(2)] {{ print!("{{}}", f(n)); }} }}
"""


def question(expression, error="u8"):
    return f"""fn f(n: Result<u8, u8>) -> Result<u8, {error}> {{
    {expression}
}}
fn main() {{ for n in [Ok(1), Err(2)] {{ print!("{{:?}}", f(n)); }} }}
"""


def check(lint, case, text):
    with TemporaryDirectory(prefix="p679-") as tmp:
        src, exe = Path(tmp) / "probe.rs", Path(tmp) / "probe.exe"
        original = text.encode()
        src.write_bytes(original)
        found = list(diagnostics(lint, src, tmp))
        before = output(src, exe)
        if before.startswith("NO BUILD"):
            raise RuntimeError(before)
        expected = 0 if case == "conversion" else 1
        if len(found) != expected:
            raise RuntimeError(f"{case}: unexpected diagnostic count {len(found)}")
        applied = 0
        print(case, len(found), before)
        for diag in found:
            for note in [diag, *diag["children"]]:
                edits = [s for s in note["spans"] if s["suggested_replacement"] is not None]
                if not edits:
                    continue
                data = original
                end = len(data)
                for span in sorted(edits, key=lambda s: s["byte_start"], reverse=True):
                    lo, hi = span["byte_start"], span["byte_end"]
                    if not 0 <= lo <= hi <= end:
                        raise ValueError("overlapping edits")
                    data = data[:lo] + span["suggested_replacement"].encode() + data[hi:]
                    end = lo
                src.write_bytes(data)
                applied += 1
                level = "MaybeIncorrect" if lint == "redundant_guards" else "MachineApplicable"
                if len(edits) != 2 or any(s["suggestion_applicability"] != level for s in edits):
                    raise RuntimeError(f"{case}: inspect the new multipart suggestion")
                after = output(src, exe)
                lost = b"/*keep*/" in original and b"/*keep*/" not in data
                if lost != case.endswith("note"):
                    raise RuntimeError(f"{case}: comment handling changed")
                if case == "fallback":
                    if not after.startswith("NO BUILD error: unreachable pattern"):
                        raise RuntimeError(f"{case}: inspect the fallback arm again")
                elif before != after:
                    raise RuntimeError(f"{case}: output changed to {after}")
                print(level, after, "lost comment" if lost else "")
        if applied != expected:
            raise RuntimeError(f"{case}: expected {expected} suggestions, got {applied}")


if __name__ == "__main__":
    print(run("clippy-driver", "-V").stdout.decode().strip())
    for label, source in [
        ("literal", guard("x == 1")),
        ("fallback", guard("x == 1", "Some(1) => 2, _ => 3")),
        ("guard note", guard("x /*keep*/ == 1")),
        ("range", guard("matches!(x, 1..=2)")),
    ]:
        check("redundant_guards", label, source)
    for label, source in [
        ("identity", question("Ok(n?)")),
        ("return note", question("Ok(/*keep*/ n?)")),
        ("conversion", question("Ok(n?)", "u16")),
    ]:
        check("needless_question_mark", label, source)
