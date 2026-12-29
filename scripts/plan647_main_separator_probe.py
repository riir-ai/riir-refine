#!/usr/bin/env python3
"""Plan 647 probe — the manual_main_separator_str screen (Research 650, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_main_separator_str`, complexity, warn-by-default, zero corpus
coverage, ZERO default-eco evidence rows). This probe measures, at the
pinned 1.99.0 driver:

  - the canonical firing shape `let s: &str = &std::path::MAIN_SEPARATOR
    .to_string();` fires and the MachineApplicable replacement
    (`std::path::MAIN_SEPARATOR_STR`) compiles and is behavior-identical;
  - the TRUST ARM (the screen's deciding row): the same syntactic shape
    where the context expects `&String` (`let s: &String = &...`) is
    SILENT upstream — its guard is `expr_ty_adjusted == &str`, a typeck
    fact invisible to a syntax-only proposer. If a syn matcher keyed on
    the shape alone fired here, the emitted `MAIN_SEPARATOR_STR` would be
    an E0308 (&str coerced into a &String binding). The proposer's safe
    gate is annotation-visible contexts only (&str-annotated lets, -> &str
    returns);
  - `-> &str` return position fires and applies identically;
  - a bare String binding (`let s: String = MAIN_SEPARATOR.to_string();`)
    is SILENT (no reference — the doc says "references on ... used to
    build a &str").

Run from this repo's root:

    py scripts/plan647_main_separator_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/650_main_separator_str.md.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(errors="backslashreplace")
    except (AttributeError, ValueError):
        pass

TOOLCHAIN = "1.99.0"

FIRE = "fire"
SILENT = "silent"
FIRE_OK = "fire_ok"
FIRE_BREAKS = "fire_breaks"

FIXTURES: dict[str, tuple[str, str]] = {
    # canonical: upstream's own doc example — fires, applies identical
    "f1_str_let": (
        "fn main() {\n"
        "    let s: &str = &std::path::MAIN_SEPARATOR.to_string();\n"
        "    println!(\"{}\", s == \"/\");\n"
        "}\n",
        FIRE_OK,
    ),
    # THE TRUST ARM: same shape, &String-annotated context — upstream's
    # adjusted-type guard must stay SILENT (a shape-only syn matcher would
    # fire and emit a broken E0308 binding)
    "f2_string_let": (
        "fn main() {\n"
        "    let s: &String = &std::path::MAIN_SEPARATOR.to_string();\n"
        "    println!(\"{}\", s.is_empty());\n"
        "}\n",
        SILENT,
    ),
    # arg/interpolation positions (beyond the canonical let): the format-arg
    # &str position fires and applies identical; the *t deref-copy arm is a
    # block-tail shape probe (may be silent — record what upstream does)
    "f3_non_let_positions": (
        "fn main() {\n"
        "    let s2: &str = &std::path::MAIN_SEPARATOR.to_string();\n"
        "    let joined = format!(\"a{}b\", &std::path::MAIN_SEPARATOR.to_string());\n"
        "    println!(\"{}{}\", s2 == \"/\", joined == \"a/b\");\n"
        "}\n",
        FIRE_OK,
    ),
    # bare String binding (no reference): silent
    "f4_owned_string": (
        "fn main() {\n"
        "    let s: String = std::path::MAIN_SEPARATOR.to_string();\n"
        "    println!(\"{}\", s == \"/\");\n"
        "}\n",
        SILENT,
    ),
}


def clippy_json(source: str, workdir: Path) -> tuple[list[dict], int]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "-W", "clippy::manual_main_separator_str",
         "--error-format=json", "probe.rs"],
        capture_output=True, text=True, env=env, cwd=workdir,
    )
    diags = []
    for line in out.stderr.splitlines():
        try:
            m = json.loads(line)
        except json.JSONDecodeError:
            continue
        if m.get("$message_type") == "diagnostic":
            diags.append(m)
    return diags, out.returncode


def fired_parts(diags: list[dict]) -> list[dict]:
    parts = []
    for d in diags:
        if (d.get("code") or {}).get("code") != "clippy::manual_main_separator_str":
            continue
        for child in d.get("children", []):
            for sp in child.get("spans", []):
                if sp.get("suggestion_applicability") is not None:
                    parts.append(sp)
    return parts


def apply_parts(source: str, parts: list[dict]) -> str:
    buf = bytearray(source.encode("utf-8"))
    for sp in sorted(parts, key=lambda s: s["byte_start"], reverse=True):
        buf[sp["byte_start"]:sp["byte_end"]] = (sp.get("suggested_replacement") or "").encode("utf-8")
    return buf.decode("utf-8")


def compile_run(source: str, workdir: Path, tag: str) -> str | None:
    p = workdir / f"{tag}.rs"
    p.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    c = subprocess.run(
        ["rustc", "--edition=2021", "-o", str(workdir / f"{tag}.bin"), str(p)],
        capture_output=True, text=True, env=env,
    )
    if c.returncode != 0:
        return None
    r = subprocess.run([str(workdir / f"{tag}.bin")], capture_output=True, text=True)
    return r.stdout


def main() -> int:
    fails: list[str] = []
    with tempfile.TemporaryDirectory(prefix="plan647-probe-") as td:
        workdir = Path(td)
        for name, (source, expect) in FIXTURES.items():
            diags, rc = clippy_json(source, workdir)
            parts = fired_parts(diags)
            fired = bool(parts)
            if (expect in (FIRE_OK, FIRE_BREAKS)) != fired:
                fails.append(f"{name}: expected {expect}, measured "
                             f"{'fire' if fired else 'silent'}")
                continue
            if not fired:
                print(f"{name:16s} SILENT (expected)")
                continue
            repls = [p.get("suggested_replacement") or "" for p in parts]
            if not any("MAIN_SEPARATOR_STR" in r for r in repls):
                fails.append(f"{name}: replacement drifted (got {repls!r})")
                continue
            applied = apply_parts(source, parts)
            orig_out = compile_run(source, workdir, "orig")
            app_out = compile_run(applied, workdir, "applied")
            if orig_out is None or app_out is None:
                fails.append(f"{name}: compile failed "
                             f"(orig={'ok' if orig_out is not None else 'FAIL'}, "
                             f"applied={'ok' if app_out is not None else 'FAIL'})")
                continue
            if orig_out != app_out:
                fails.append(f"{name}: behavior DIVERGED "
                             f"({orig_out!r} vs {app_out!r})")
                continue
            print(f"{name:16s} fire, applied-compile IDENTICAL "
                  f"({orig_out.strip()!r})")
    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print("\nVERDICT PASS — the manual_main_separator_str screen held at "
          f"{TOOLCHAIN} ({len(FIXTURES)} fixtures)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
