#!/usr/bin/env python3
"""Plan 648 probe — the manual_split_once screen (Research 651, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_split_once`, complexity, warn-by-default, zero corpus coverage,
ZERO default-eco evidence rows). Source read at `b940084d7e`: the lint
lives in `methods/str_splitn.rs` (the splitn topical file) and its guard
is a HIR/typeck+dataflow conjunction — adjusted-type `str` receiver
(peel-refs), real-`Iterator` trait resolution on next/nth/skip, itertools
`NextTuple` PATH resolution, `Option::unwrap` diag-item, const-evaluated
nth index, MSRV 1.52, the indirect arm's five structural facts (mut-bound
iter local, two consecutive same-scope immutable DISTINCT-name bindings,
same unwrap-kind, `!local_used_after_expr` dataflow), and the rsplitn
component SWAP (field 0 / `(y, x)` map / swapped multipart names).

This probe measures, at the pinned 1.99.0 driver:

  - the canonical firing shapes (`nth(1).unwrap()`, `nth(1)` bare map arm,
    `skip(1).next().unwrap()`, `nth(1)?`, the indirect two-next pair,
    rsplitn direct + indirect) FIRE and their MachineApplicable edits
    apply, compile and are behavior-IDENTICAL (fixed inputs, exact
    output compare) — with the rsplitn emitted FIELD INDEX asserted
    to be `.0` (the component swap, the correctness-bearing transform);
  - the TRUST ARMS stay SILENT upstream: a custom type with inherent
    `splitn`/`nth` (fire-and-breaks if a shape-only matcher fired — the
    emitted `.split_once()` would be E0599), a slice receiver (slices
    have `splitn` but no `split_once`), a local `next_tuple` lookalike
    (the itertools PATH check), the third-usage dataflow arm, same-name
    indirect bindings, and the shadowing shape;
  - `nth(n)` with a non-const local is RECORDED either way (const-eval
    territory — `ConstEvalCtxt::eval_local` may accept it).

The itertools-firing `next_tuple()` arm is NOT probed here (needs the
dep; standalone rustc/clippy-driver cannot link it) — the direct arms
cover the transform surface and the lookalike trust arm covers the path
resolution hazard.

Run from this repo's root:

    py scripts/plan648_split_once_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/651_manual_split_once.md.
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
RECORD = "record"

QMARK_FN = "fn f(s: &str) -> Option<&str> {{\n{body}\n    None\n}}\nfn main() {{\n    println!(\"{{}}\", f(\"a.b.c\").unwrap_or(\"none\"));\n}}\n"

CUSTOM_INHERENT = (
    "struct Sp;\n"
    "struct SpIter;\n"
    "impl SpIter {\n"
    "    fn nth(self, _i: usize) -> Option<&'static str> { Some(\"x\") }\n"
    "}\n"
    "impl Sp {\n"
    "    fn splitn(self, _n: usize, _p: char) -> SpIter { SpIter }\n"
    "}\n"
)

CUSTOM_NEXT_TUPLE = (
    "struct Tp;\n"
    "struct TpIter;\n"
    "impl TpIter {\n"
    "    fn next_tuple(self) -> Option<(&'static str, &'static str)> { Some((\"x\", \"y\")) }\n"
    "}\n"
    "impl Tp {\n"
    "    fn splitn(self, _n: usize, _p: char) -> TpIter { TpIter }\n"
    "}\n"
)


def qmark(body: str) -> str:
    return QMARK_FN.format(body=body)


FIXTURES: dict[str, tuple[str, str, str | None]] = {
    # canonical direct arm: fires, replacement is the .unwrap().1 shape,
    # applied-compile identical
    "f1_nth_unwrap": (
        "fn main() {\n"
        "    let v = \"a=b=c\".splitn(2, '=').nth(1).unwrap();\n"
        "    println!(\"{}\", v);\n"
        "}\n",
        FIRE_OK,
        ".split_once('=').unwrap().1",
    ),
    # the unwrap_kind=None arm: fires into the .map(|x| x.1) shape
    "f2_nth_bare": (
        "fn main() {\n"
        "    let v = \"a=b=c\".splitn(2, '=').nth(1);\n"
        "    println!(\"{}\", v.unwrap_or(\"none\"));\n"
        "}\n",
        FIRE_OK,
        ".split_once('=').map(|x| x.1)",
    ),
    # skip(1).next() spelling of the same arm
    "f3_skip_next": (
        "fn main() {\n"
        "    let v = \"a=b=c\".splitn(2, '=').skip(1).next().unwrap();\n"
        "    println!(\"{}\", v);\n"
        "}\n",
        FIRE_OK,
        None,
    ),
    # the ? arm (TryTraitBranch desugar)
    "f4_qmark": (
        qmark("    let v = s.splitn(2, '.').nth(1)?;\n    println!(\"{}\", v);\n"),
        FIRE_OK,
        None,
    ),
    # rsplitn: fires with the component SWAP — the emitted field MUST be .0
    "f5_rsplitn_swap": (
        "fn main() {\n"
        "    let v = \"a=b=c\".rsplitn(2, '=').nth(1).unwrap();\n"
        "    println!(\"{}\", v);\n"
        "}\n",
        FIRE_OK,
        ".rsplit_once('=').unwrap().0",
    ),
    # the indirect two-next pair: a MULTIPART suggestion (let rewrite +
    # two deletions) — applied-compile identical
    "f6_indirect_unwrap": (
        "fn main() {\n"
        "    let mut iter = \"a.b.c\".splitn(2, '.');\n"
        "    let l = iter.next().unwrap();\n"
        "    let r = iter.next().unwrap();\n"
        "    println!(\"{}|{}\", l, r);\n"
        "}\n",
        FIRE_OK,
        None,
    ),
    # rsplitn indirect: the multipart names are SWAPPED ((r, l)) —
    # assert applied behavior identical only (names vary)
    "f7_indirect_rsplitn": (
        "fn main() {\n"
        "    let mut iter = \"a.b.c\".rsplitn(2, '.');\n"
        "    let r = iter.next().unwrap();\n"
        "    let l = iter.next().unwrap();\n"
        "    println!(\"{}|{}\", l, r);\n"
        "}\n",
        FIRE_OK,
        None,
    ),
    # non-const nth index: ConstEvalCtxt::eval_local territory — RECORD
    "f8_nonconst_nth": (
        "fn main() {\n"
        "    let n = 1;\n"
        "    let v = \"a=b=c\".splitn(2, '=').nth(n);\n"
        "    println!(\"{}\", v.unwrap_or(\"none\"));\n"
        "}\n",
        RECORD,
        None,
    ),
    # TRUST ARM: inherent splitn/nth on a custom type — upstream must be
    # SILENT (the str receiver + Iterator checks); a shape-only matcher
    # firing here emits `.split_once()` on a type that has none (E0599)
    "f9_custom_inherent": (
        CUSTOM_INHERENT
        + "fn main() {\n"
        "    let v = Sp.splitn(2, '=').nth(1);\n"
        "    println!(\"{}\", v.unwrap_or(\"none\"));\n"
        "}\n",
        SILENT,
        None,
    ),
    # TRUST ARM: slice receiver — slices have splitn but no split_once
    # (the upstream test's own don't-lint row)
    "f10_slice_recv": (
        "fn main() {\n"
        "    let v = [0, 1, 2].splitn(2, |&x| x == 1).nth(1).unwrap();\n"
        "    println!(\"{:?}\", v);\n"
        "}\n",
        SILENT,
        None,
    ),
    # TRUST ARM: a local inherent next_tuple — the itertools PATH check
    # must keep this silent
    "f11_local_next_tuple": (
        CUSTOM_NEXT_TUPLE
        + "fn main() {\n"
        "    let (_, _) = Tp.splitn(2, '=').next_tuple().unwrap();\n"
        "    println!(\"done\");\n"
        "}\n",
        SILENT,
        None,
    ),
    # TRUST ARM: third usage after the indirect pair — the
    # `!local_used_after_expr` dataflow check must keep this silent
    "f12_third_usage": (
        qmark(
            "    let mut iter = s.splitn(2, '.');\n"
            "    let l = iter.next()?;\n"
            "    let r = iter.next()?;\n"
            "    let third = iter.next()?;\n"
            "    println!(\"{}|{}|{}\", l, r, third);\n"
        ),
        SILENT,
        None,
    ),
    # TRUST ARM: same-name indirect bindings (the DISTINCT-name check)
    "f13_same_name": (
        qmark(
            "    let mut iter = s.splitn(2, '.');\n"
            "    let same_name = iter.next()?;\n"
            "    let same_name = iter.next()?;\n"
            "    println!(\"{}\", same_name);\n"
        ),
        SILENT,
        None,
    ),
    # TRUST ARM: the shadowing shape (the second statement is not an
    # iter usage at all)
    "f14_shadow": (
        qmark(
            "    let mut iter = s.splitn(2, '.');\n"
            "    let becomes_shadowed = iter.next()?;\n"
            "    let becomes_shadowed = \"d\";\n"
            "    println!(\"{}\", becomes_shadowed);\n"
        ),
        SILENT,
        None,
    ),
}


def clippy_json(source: str, workdir: Path) -> tuple[list[dict], int]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "-W", "clippy::manual_split_once",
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
        if (d.get("code") or {}).get("code") != "clippy::manual_split_once":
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
    measured: list[str] = []
    with tempfile.TemporaryDirectory(prefix="plan648-probe-") as td:
        workdir = Path(td)
        for name, (source, expect, repl_hint) in FIXTURES.items():
            diags, rc = clippy_json(source, workdir)
            parts = fired_parts(diags)
            fired = bool(parts)
            if expect is RECORD:
                measured.append(
                    f"{name}: {'FIRES' if fired else 'silent'} "
                    f"({len(parts)} part(s)) — const-eval territory, recorded"
                )
                continue
            if (expect == FIRE_OK) != fired:
                fails.append(f"{name}: expected {expect}, measured "
                             f"{'fire' if fired else 'silent'}")
                continue
            if not fired:
                print(f"{name:22s} SILENT (expected)")
                continue
            if repl_hint is not None:
                repls = [p.get("suggested_replacement") or "" for p in parts]
                if not any(repl_hint in r for r in repls):
                    fails.append(f"{name}: replacement drifted "
                                 f"(wanted {repl_hint!r}, got {repls!r})")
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
            print(f"{name:22s} fire, applied-compile IDENTICAL "
                  f"({orig_out.strip()!r})")
    for m in measured:
        print(m)
    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print(f"\nVERDICT PASS — the manual_split_once screen held at "
          f"{TOOLCHAIN} ({len(FIXTURES)} fixtures)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
