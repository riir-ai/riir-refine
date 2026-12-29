#!/usr/bin/env python3
"""Plan 649 probe — the manual_filter_map screen (Research 652, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_filter_map`, complexity, warn-by-default, zero corpus coverage,
ZERO default-eco evidence rows). Source read at `b940084d7e`: the lint
lives in `methods/filter_map.rs` — the topical file shared with
`manual_find_map` and the two flatten lints (`option_filter_map` /
`result_filter_map`) that INTERCEPT the param-direct `|x| x.unwrap()`
shapes first. MANUAL_FILTER_MAP owns: field receivers, acceptable-method
chains, `expect`/`unwrap_or` endings, and the `matches!` arm.

The guard is a typeck/resolution conjunction: real-`Iterator` resolution
on the map receiver, the Option/Result ADT diagnostic check on the
filter receiver (`expr_ty(receiver).peel_refs().ty_adt_def()` +
`get_diagnostic_name`), `matching_root_macro_call` for `matches!`, the
panic/`unreachable!` else-arm requirement on the map side, closure-param
correspondence through `SpanlessEq` (+ the filter-side deref strip),
`expr_adjustments` deref-COUNT in the emission (`"*".repeat(derefs)`),
and the `.ok()` insertion on the Result arm.

This probe measures, at the pinned 1.99.0 driver:

  - the canonical firing shapes FIRE with MachineApplicable suggestions
    that apply, compile and are behavior-IDENTICAL (exact output
    compare), with the emitted suggestion text asserted (the
    `filter_map(|x| ...)` collapse, the `.ok()` insertion, the
    typeck-derived `*o` deref prefix, the matches!→match emission);
  - the DISTINCT-NAME closure-param resolution fires (local-id +
    SpanlessEq correspondence, not text equality);
  - the SIDE-EFFECT filter arm fires with **MaybeIncorrect** and the
    applied suggestion DIVERGES (once-vs-twice evaluation, counted);
  - the eager `unwrap_or(default)` arm fires with **MachineApplicable**
    and the applied suggestion STILL DIVERGES — upstream's own MA
    suggestion drops the eagerly-evaluated default argument (the
    screen's strongest honest finding);
  - the TRUST ARMS stay SILENT upstream: a custom inherent
    `is_some`/`expect` on a non-Option ADT (fire-and-breaks class), a
    non-Iterator receiver with inherent `filter`/`map`
    (fire-and-breaks E0599), `Option::filter().map()` (the non-Iterator
    std shape), `unwrap_or_else` (not in the accepted set), a
    non-panic else arm, a unit-variant / no-binding matches!, the
    map-side-no-binding match body, the "filter provides a reference"
    SpanlessEq refusal, and a custom same-named `matches!` macro whose
    naive shape rewrite measurably CORRUPTS the result;
  - the adjacent `manual_find_map` row fires with its own lint code
    (same machinery, recorded).

Run from this repo's root:

    py scripts/plan649_filter_map_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/652_manual_filter_map.md.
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

FIRE_OK = "fire_ok"
SILENT = "silent"
DIVERGE = "diverge"          # fires; applied suggestion compiles + diverges (disclosed)
SILENT_DIVERGE = "silent_diverge"  # silent; the NAIVE shape rewrite diverges
RECORD_FIRE = "record_fire"  # fires; record code + repl, applied must be identical
RECORD_SILENT = "record_silent"

DEFAULT_CODE = "clippy::manual_filter_map"

ATOM = (
    "use std::sync::atomic::{AtomicUsize, Ordering};\n"
    "static N: AtomicUsize = AtomicUsize::new(0);\n"
)


def counted_to_opt(body: str) -> str:
    return ATOM + f"fn to_opt(n: i32) -> Option<i32> {{\n    N.fetch_add(1, Ordering::SeqCst);\n{body}\n}}\n"


TO_OPT_PLAIN = "fn to_opt(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } }\n"
TO_RES_PLAIN = "fn to_res(n: i32) -> Result<i32, ()> { if n > 0 { Ok(n) } else { Err(()) } }\n"

ENUM_DEF = "#[derive(Clone)]\nenum E { A(i32), B }\n"

CUSTOM_MATCHES_MACRO = (
    "#[allow(unused_macros)]\n"
    "macro_rules! matches {\n"
    "    ($x:expr, E::A($v:ident)) => {\n"
    "        match $x { E::A(v0) => v0 % 2 == 0, _ => false }\n"
    "    };\n"
    "}\n"
)

CUSTOM_INHERENT_IS_SOME = (
    "struct W { inner: i32 }\n"
    "impl W {\n"
    "    fn is_some(&self) -> bool { self.inner > 0 }\n"
    "    fn expect(&self, _: &str) -> i32 { self.inner }\n"
    "}\n"
)

NON_ITER_CHAIN = (
    "struct K { v: Vec<Option<i32>> }\n"
    "struct K2 { v: Vec<Option<i32>> }\n"
    "impl K {\n"
    "    fn filter(self, _f: impl Fn(&Option<i32>) -> bool) -> K2 { K2 { v: self.v } }\n"
    "}\n"
    "impl K2 {\n"
    "    fn map(self, _f: impl Fn(&Option<i32>) -> i32) -> i32 { self.v[0].unwrap_or(0) }\n"
    "}\n"
)

FIXTURES: dict[str, dict] = {
    # ── FIRING, MachineApplicable, applied-compile IDENTICAL ──────────
    # field receiver + clone chain + expect: escapes the flatten
    # intercept (is_method on a closure requires the receiver to BE the
    # param); the issue_8920 class
    "f1_field_clone_expect": {
        "src": (
            "struct S { f: Option<i32> }\n"
            "fn main() {\n"
            "    let v = vec![S { f: Some(1) }, S { f: None }, S { f: Some(3) }];\n"
            "    let s: i32 = v.iter().filter(|x| x.f.is_some())\n"
            "        .map(|x| x.f.clone().expect(\"m\")).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|x| x.f.clone())",
    },
    # iter_mut deref-count arm: the emission MUST carry the typeck
    # derived `*o` prefix (expr_adjustments Deref count)
    "f2_iter_mut_deref": {
        "src": (
            "fn main() {\n"
            "    let mut v: Vec<Option<i32>> = vec![Some(1), None, Some(3)];\n"
            "    let s: i32 = v.iter_mut().filter(|o| o.is_some())\n"
            "        .map(|o| o.unwrap_or(0)).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|o| *o)",
    },
    # matches! arm, map body = if let + unreachable else: emits the
    # match form (IfLetOrMatch parse → match emission)
    "f3_matches_iflet": {
        "src": (
            ENUM_DEF
            + "fn main() {\n"
            "    let s: i32 = [E::A(1), E::B, E::A(3)].into_iter()\n"
            "        .filter(|x| matches!(x, E::A(_)))\n"
            "        .map(|x| if let E::A(v) = x { v } else { unreachable!() }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|x| match x { E::A(v) => Some(v), _ => None })",
    },
    # matches! arm, map body already a match: same emission
    "f4_matches_match_body": {
        "src": (
            ENUM_DEF
            + "fn main() {\n"
            "    let s: i32 = [E::A(1), E::B, E::A(3)].into_iter()\n"
            "        .filter(|x| matches!(x, E::A(v)))\n"
            "        .map(|x| match x { E::A(v) => v, _ => unreachable!() }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|x| match x { E::A(v) => Some(v), _ => None })",
    },
    # distinct closure-param names + the filter-side deref strip: the
    # SpanlessEq/local-id resolution (upstream test row 1); the map
    # param's own name carries into the emission
    "f5_distinct_names_call": {
        "src": (
            TO_OPT_PLAIN
            + "fn main() {\n"
            "    let s: i32 = (0..4).filter(|n| to_opt(*n).is_some())\n"
            "        .map(|a| to_opt(a).expect(\"m\")).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|a| to_opt(a))",
    },
    # Result arm with the .ok() insertion (upstream test row 3 class,
    # ref pattern + unwrap_or)
    "f6_ok_unwrap_or": {
        "src": (
            TO_RES_PLAIN
            + "fn main() {\n"
            "    let s: i32 = (0..4).filter(|&n| to_res(n).is_ok())\n"
            "        .map(|a| to_res(a).unwrap_or(0)).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|a| to_res(a).ok())",
    },
    # acceptable-method chain on a param-direct filter (clone + expect):
    # escapes the flatten intercept (body segment is expect, not unwrap)
    "f7_chain_clone_expect": {
        "src": (
            "fn main() {\n"
            "    let s: i32 = vec![Some(1), None, Some(3)].into_iter()\n"
            "        .filter(|x| x.is_some())\n"
            "        .map(|x| x.clone().expect(\"m\")).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "filter_map(|x| x.clone())",
    },
    # ── DIVERGENCE RECORDS (fires; applied compiles but diverges) ─────
    # side-effect filter arm: MaybeIncorrect + the once-vs-twice note;
    # applied suggestion calls to_opt 4× instead of 7×
    "r1_side_effect_maybeincorrect": {
        "src": (
            counted_to_opt("    if n > 0 { Some(n) } else { None }")
            + "fn main() {\n"
            "    let s: i32 = (0..4).filter(|n| to_opt(*n).is_some())\n"
            "        .map(|a| to_opt(a).expect(\"m\")).sum();\n"
            "    println!(\"{} {}\", s, N.load(Ordering::SeqCst));\n"
            "}\n"
        ),
        "expect": DIVERGE,
        "applic": "MaybeIncorrect",
    },
    # eager unwrap_or default: fires **MachineApplicable** (the filter
    # receiver is a plain param path — no side-effect note) and the
    # applied suggestion STILL drops the eagerly-evaluated default call
    "r2_eager_default_drop": {
        "src": (
            ATOM
            + "fn fresh() -> i32 { N.fetch_add(1, Ordering::SeqCst); 0 }\n"
            "fn main() {\n"
            "    let s: i32 = vec![Some(1), None, Some(3)].into_iter()\n"
            "        .filter(|x| x.is_some())\n"
            "        .map(|x| x.unwrap_or(fresh())).sum();\n"
            "    println!(\"{} {}\", s, N.load(Ordering::SeqCst));\n"
            "}\n"
        ),
        "expect": DIVERGE,
        "applic": "MachineApplicable",
    },
    # ── ADJACENT LINT (same machinery, different code) ────────────────
    "f8_find_map_adjacent": {
        "src": (
            TO_OPT_PLAIN
            + "fn main() {\n"
            "    let v = (0..4).find(|n| to_opt(*n).is_some())\n"
            "        .map(|a| to_opt(a).expect(\"m\"));\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": RECORD_FIRE,
        "code": "clippy::manual_find_map",
        "repl": "find_map(|a| to_opt(a))",
    },
    # ── TRUST ARMS (upstream SILENT) ──────────────────────────────────
    # custom inherent is_some/expect on a NON-Option ADT: the ADT
    # diagnostic check; a shape-only matcher emits `filter_map(|x| x)`
    # whose item type is W — fire-and-breaks (E0308 at the consumer)
    "t1_custom_inherent_adt": {
        "src": (
            CUSTOM_INHERENT_IS_SOME
            + "fn main() {\n"
            "    let s: i32 = vec![W { inner: 1 }, W { inner: 0 }].into_iter()\n"
            "        .filter(|x| x.is_some())\n"
            "        .map(|x| x.expect(\"m\")).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # non-Iterator receiver with inherent filter/map: the
    # real-Iterator resolution check; shape-only fires
    # `k.filter_map(...)` → E0599
    "t2_non_iterator_chain": {
        "src": (
            NON_ITER_CHAIN
            + "fn main() {\n"
            "    let k = K { v: vec![Some(1), None, Some(3)] };\n"
            "    let s: i32 = k.filter(|x| x.is_some()).map(|x| x.unwrap_or(0));\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # Option::filter().map(): the std non-Iterator shape; shape-only
    # emits `opt.filter_map(...)` → E0599
    "t3_option_filter_std": {
        "src": (
            "fn main() {\n"
            "    let opt: Option<Option<i32>> = Some(Some(1));\n"
            "    let s: i32 = opt.filter(|x| x.is_some())\n"
            "        .map(|x| x.unwrap_or(2)).unwrap_or(0);\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # unwrap_or_else: not in {unwrap, expect, unwrap_or} — silent
    "t4_unwrap_or_else": {
        "src": (
            "fn main() {\n"
            "    let s: i32 = vec![Some(1), None, Some(3)].into_iter()\n"
            "        .filter(|x| x.is_some())\n"
            "        .map(|x| x.unwrap_or_else(|| 0)).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # non-panic else arm: the root-macro requirement on the map side
    "t5_nonpanic_else": {
        "src": (
            ENUM_DEF
            + "fn fallback() -> i32 { 7 }\n"
            "fn main() {\n"
            "    let s: i32 = [E::A(1), E::B, E::A(3)].into_iter()\n"
            "        .filter(|x| matches!(x, E::A(_)))\n"
            "        .map(|x| if let E::A(v) = x { v } else { fallback() }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # unit variant in matches!: no single-subpat TupleStruct — silent
    "t6_unit_variant": {
        "src": (
            ENUM_DEF
            + "fn main() {\n"
            "    let s: i32 = [E::A(1), E::B, E::A(3)].into_iter()\n"
            "        .filter(|x| matches!(x, E::B))\n"
            "        .map(|x| if let E::B = x { 0 } else { unreachable!() }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # map-side match body with a WILDCARD arm pattern: no binding →
    # expr_uses_local fails — silent
    "t7_wildcard_map_body": {
        "src": (
            ENUM_DEF
            + "fn main() {\n"
            "    let s: i32 = [E::A(1), E::B, E::A(3)].into_iter()\n"
            "        .filter(|x| matches!(x, E::A(_)))\n"
            "        .map(|x| match x { E::A(_) => 1, _ => unreachable!() }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # the upstream no_lint class: "filter provides a reference" — the
    # filter closure binds n (a &T), the map closure binds a value —
    # NOT equivalent under the deref-aware correspondence
    "t8_filter_ref_mismatch": {
        "src": (
            "fn to_opt<T>(_: T) -> Option<T> { unimplemented!() }\n"
            "fn main() {\n"
            "    let _ = (0..4).filter(|n| to_opt(n).is_some())\n"
            "        .map(|a| to_opt(a).unwrap_or(0));\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # custom same-named matches! macro: the root-macro resolution; the
    # NAIVE shape rewrite measurably corrupts (keeps odd-A items the
    # custom macro filtered out)
    "t9_custom_matches_macro": {
        "src": (
            CUSTOM_MATCHES_MACRO
            + ENUM_DEF
            + "fn main() {\n"
            "    let s: i32 = [E::A(2), E::A(1), E::B, E::A(4)].into_iter()\n"
            "        .filter(|x| matches!(x, E::A(v)))\n"
            "        .map(|x| if let E::A(v) = x { v } else { unreachable!() }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
        "expect": SILENT_DIVERGE,
        # the naive shape rewrite a text-keyed matcher would emit
        "alt": (
            ENUM_DEF
            + "fn main() {\n"
            "    let s: i32 = [E::A(2), E::A(1), E::B, E::A(4)].into_iter()\n"
            "        .filter_map(|x| match x { E::A(v) => Some(v), _ => None }).sum();\n"
            "    println!(\"{}\", s);\n"
            "}\n"
        ),
    },
}


def lint_level_lines(workdir: Path) -> list[str]:
    """clippy-driver's -W help does not list clippy lints at this driver —
    prove warn-by-default directly: the canonical shape must fire at
    level `warning` with NO -W flag at all."""
    src = workdir / "level.rs"
    src.write_text(
        "fn main() {\n"
        "    let s: i32 = vec![Some(1), None, Some(3)].into_iter()\n"
        "        .filter(|x| x.is_some())\n"
        "        .map(|x| x.clone().expect(\"m\")).sum();\n"
        "    println!(\"{}\", s);\n"
        "    let f = vec![Some(1), None, Some(3)].into_iter()\n"
        "        .find(|x| x.is_some())\n"
        "        .map(|x| x.clone().expect(\"m\"));\n"
        "    println!(\"{:?}\", f);\n"
        "}\n",
        encoding="utf-8",
    )
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "--error-format=json", "level.rs"],
        capture_output=True, text=True, env=env, cwd=workdir,
    )
    found = []
    for line in out.stderr.splitlines():
        try:
            m = json.loads(line)
        except json.JSONDecodeError:
            continue
        if m.get("$message_type") != "diagnostic":
            continue
        code = (m.get("code") or {}).get("code") or ""
        if code in ("clippy::manual_filter_map", "clippy::manual_find_map"):
            found.append(f"{code} lvl={m.get('level')} (no -W flag)")
    return found


def clippy_json(source: str, code: str, workdir: Path) -> list[dict]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "-W", f"clippy::{code.split('::')[-1]}",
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
    return diags


def fired_parts(diags: list[dict], code: str) -> tuple[list[dict], list[str]]:
    parts: list[dict] = []
    apps: list[str] = []
    for d in diags:
        if (d.get("code") or {}).get("code") != code:
            continue
        for child in d.get("children", []):
            for sp in child.get("spans", []):
                if sp.get("suggestion_applicability") is not None:
                    parts.append(sp)
                    apps.append(sp["suggestion_applicability"])
    return parts, apps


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
    with tempfile.TemporaryDirectory(prefix="plan649-probe-") as td:
        workdir = Path(td)

        for line in lint_level_lines(workdir):
            print(f"level: {line}")
        if len(lint_level_lines(workdir)) != 2:
            fails.append("manual_filter_map/manual_find_map: not warn-by-default at this driver")

        for name, fx in FIXTURES.items():
            src = fx["src"]
            expect = fx["expect"]
            code = fx.get("code", DEFAULT_CODE)
            diags = clippy_json(src, code, workdir)
            parts, apps = fired_parts(diags, code)
            fired = bool(parts)

            if expect in (SILENT, SILENT_DIVERGE, RECORD_SILENT):
                if fired:
                    fails.append(f"{name}: expected silent, measured FIRE ({apps})")
                    continue
                print(f"{name:30s} SILENT (expected)")
                if expect == SILENT_DIVERGE and fx.get("alt"):
                    orig_out = compile_run(src, workdir, "orig")
                    alt_out = compile_run(fx["alt"], workdir, "alt")
                    if orig_out is None or alt_out is None:
                        fails.append(f"{name}: naive-rewrite compile failed")
                        continue
                    if orig_out == alt_out:
                        fails.append(f"{name}: naive rewrite did NOT diverge "
                                     f"({orig_out.strip()!r} both)")
                        continue
                    print(f"{'':30s}   naive rewrite DIVERGES: {orig_out.strip()!r} -> {alt_out.strip()!r}")
                continue

            if not fired:
                fails.append(f"{name}: expected fire, measured silent")
                continue

            if fx.get("applic") and fx["applic"] not in apps:
                fails.append(f"{name}: applicability {fx['applic']} not present ({apps})")
                continue
            if fx.get("repl") and not any(fx["repl"] in (p.get("suggested_replacement") or "") for p in parts):
                got = [p.get("suggested_replacement") for p in parts]
                fails.append(f"{name}: replacement drifted (wanted {fx['repl']!r}, got {got!r})")
                continue

            applied = apply_parts(src, parts)
            orig_out = compile_run(src, workdir, "orig")
            app_out = compile_run(applied, workdir, "applied")
            if orig_out is None or app_out is None:
                fails.append(f"{name}: compile failed "
                             f"(orig={'ok' if orig_out else 'FAIL'}, "
                             f"applied={'ok' if app_out else 'FAIL'})")
                continue

            if expect == DIVERGE:
                if orig_out == app_out:
                    fails.append(f"{name}: expected divergence, outputs identical "
                                 f"({orig_out.strip()!r})")
                    continue
                print(f"{name:30s} fire, applied compiles + DIVERGES "
                      f"({orig_out.strip()!r} -> {app_out.strip()!r}) — disclosed")
                continue

            if orig_out != app_out:
                fails.append(f"{name}: behavior DIVERGED ({orig_out.strip()!r} vs {app_out.strip()!r})")
                continue
            print(f"{name:30s} fire, applied-compile IDENTICAL ({orig_out.strip()!r})")

    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print(f"\nVERDICT PASS — the manual_filter_map screen held at "
          f"{TOOLCHAIN} ({len(FIXTURES)} fixtures)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
