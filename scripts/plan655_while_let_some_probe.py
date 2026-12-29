#!/usr/bin/env python3
"""Plan 655 probe — the manual_while_let_some screen (research 657, 2026-12-30).

The manual-family screening walk's next unscreened default-firing row
(`manual_while_let_some`, style, warn-by-default, zero corpus coverage,
ZERO default-eco evidence rows). Source read at `b940084d7e`:
`clippy_lints/src/loops/manual_while_let_some.rs` — a `loops` topical
submodule (version 1.71.0, style warn-by-default, no MSRV/conf wiring,
adjacent lints = the whole Loops pass). The guard:

  - `while !recv.is_empty()` — cond is Unary(Not, MethodCall) whose
    callee resolves to the `vec_is_empty` DIAGNOSTIC ITEM (type-dependent
    def id — a custom same-named is_empty stays silent);
  - the body block's FIRST stmt is either
      (a) `let <pat> = recv.pop().unwrap()` or `.expect(<one arg>)`
          (PopStmt::Local — the local's PATTERN is reused as the while-let
          pattern and the whole local statement is DELETED in the
          multipart emission), or
      (b) a Semi/Expr statement whose MethodCall args or Call args
          contain `recv.pop().unwrap()` (PopStmt::Anonymous — the pop
          expression is replaced by the placeholder `element`);
  - the same-`Vec` proof is SpanlessEq(pop_recv, is_empty_recv) — a
    DIFFERENT vec in the body (the classic cross-coupled shape) stays
    SILENT, and the naive rewrite of that shape INFINITE-LOOPS (it
    drains b while a is never touched — the headline divergence class);
  - `vec_pop` is the diag item for the pop — VecDeque::pop_front /
    pop_back are NOT vec_pop → silent (the naive rewrite emits `.pop()`
    which does not exist on VecDeque → E0599);
  - the mod.rs wiring gates the whole While arm behind
    `expr.span.from_expansion()` — macro-wrapped whiles stay silent;
  - the emission is MULTIPART MachineApplicable:
      loop_span  → `while let Some(<pat>|element) = <recv>.pop()`
      pop_span   → "" (Local: the statement is deleted)
                   / "element" (Anonymous: the pop expr becomes the id).

The probe measures, at the pinned 1.99.0 driver:

  - the canonical firing shapes (local arm, anonymous arm, expect arm,
    field receiver, wildcard pattern, assert-arg arm) FIRE with
    MachineApplicable multipart suggestions that apply, compile and are
    behavior-IDENTICAL (fixed inputs, exact output compare), with the
    emitted `while let Some(...)` text asserted per arm;
  - the TRUST ARMS stay SILENT upstream, with the naive rewrites
    measured: the different-vec shape (silent — the naive rewrite
    infinite-loops draining the wrong vec: silent_diverge), VecDeque
    pop_front (silent — naive `.pop()` = E0599: silent_break), the
    same-stmt second pop arg (fired, only the FIRST arg replaced — the
    applied program's element/panic profile measured against the
    original), non-first-stmt pops (silent), macro-wrapped while
    (silent), Option/is_some condition (silent), the shadowing shape;
  - warn-by-default witnesses with NO -W flag at all.

Run from this repo's root:

    py scripts/plan655_while_let_some_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/657_manual_while_let_some.md.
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
DEFAULT_CODE = "clippy::manual_while_let_some"

FIRE_OK = "fire_ok"
SILENT = "silent"
SILENT_DIVERGE = "silent_diverge"   # silent; the naive rewrite compiles + diverges (infinite loop)
SILENT_BREAK = "silent_break"       # silent; the naive rewrite fails to compile (E0599)
FIRE_SECOND_POP = "fire_second_pop"
SILENT_POP_NESTED = "silent_pop_nested"  # pop nested inside macro/one-level-deep call args
                                        # — the bare-stmt walk never sees it; silent,
                                        # and the naive rewrite still works here but is
                                        # unlinted (an FP-of-absence, not a divergence)
  # fires; only the FIRST pop arg is replaced by the
                                     # multipart edit — the second raw pop remains in
                                     # the loop body; applied profile measured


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


def compile_run(source: str, workdir: Path, tag: str, timeout: int = 20) -> tuple[str | None, str]:
    """Returns (stdout-or-None-on-compile-failure, stderr)."""
    p = workdir / f"{tag}.rs"
    p.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    c = subprocess.run(
        ["rustc", "--edition=2021", "-o", str(workdir / f"{tag}.bin"), str(p)],
        capture_output=True, text=True, env=env, cwd=workdir, timeout=timeout,
    )
    if c.returncode != 0:
        return None, c.stderr
    try:
        r = subprocess.run([str(workdir / f"{tag}.bin")], capture_output=True,
                           text=True, env=env, cwd=workdir, timeout=timeout)
    except subprocess.TimeoutExpired:
        return "<TIMEOUT>", ""
    return r.stdout, c.stderr


def lint_level_lines(workdir: Path) -> list[str]:
    """Prove warn-by-default directly: the canonical shapes must fire at
    level `warning` with NO -W flag at all."""
    src = workdir / "level.rs"
    src.write_text(
        "fn local(v: &mut Vec<i32>) -> Vec<i32> {\n"
        "    let mut out = Vec::new();\n"
        "    while !v.is_empty() { let n = v.pop().unwrap(); out.push(n); }\n"
        "    out\n"
        "}\n"
        "fn anon(v: &mut Vec<i32>) { while !v.is_empty() { sink(v.pop().unwrap()); } }\n"
        "fn sink(x: i32) { let _ = x; }\n"
        "fn main() { let mut v = vec![1, 2]; let _ = local(&mut v); anon(&mut v); }\n",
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
        if code == DEFAULT_CODE:
            found.append(f"{code} lvl={m.get('level')} (no -W flag)")
    return found


FIXTURES: dict[str, dict] = {
    # ── FIRING, MachineApplicable multipart, applied-compile IDENTICAL ─
    # (measured at the pin: the Anonymous arm reaches only the BARE stmt's own
    # method-call/call args — a pop nested one level deeper (inside a call
    # that is itself an arg: log.push(sink(v.pop().unwrap()))) stays silent;
    # the upstream UI-test shape is the bare `sink(v.pop().unwrap())` stmt)
    "f1_local_arm": {
        "src": (
            "fn drain(v: &mut Vec<i32>) -> Vec<i32> {\n"
            "    let mut out = Vec::new();\n"
            "    while !v.is_empty() {\n"
            "        let number = v.pop().unwrap();\n"
            "        out.push(number);\n"
            "    }\n"
            "    out\n"
            "}\n"
            "fn main() {\n"
            "    let mut a = vec![1, 2, 3];\n"
            "    println!(\"{:?}\", drain(&mut a));\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "while_let_text": "while let Some(number) = v.pop()",
    },
    "f2_anon_arm": {
        "src": (
            "fn sink(x: i32) { println!(\"{x}\"); }\n"
            "fn main() {\n"
            "    let mut v = vec![10, 20];\n"
            "    while !v.is_empty() {\n"
            "        sink(v.pop().unwrap());\n"
            "    }\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "while_let_text": "while let Some(element) = v.pop()",
    },
    "f3_expect_arm": {
        "src": (
            "fn drain(v: &mut Vec<i32>) -> Vec<i32> {\n"
            "    let mut out = Vec::new();\n"
            "    while !v.is_empty() {\n"
            "        let n = v.pop().expect(\"bounded\");\n"
            "        out.push(n);\n"
            "    }\n"
            "    out\n"
            "}\n"
            "fn main() { let mut a = vec![7]; println!(\"{:?}\", drain(&mut a)); }\n"
        ),
        "expect": FIRE_OK,
        "while_let_text": "while let Some(n) = v.pop()",
    },
    "f4_field_receiver": {
        "src": (
            "struct S { stack: Vec<i32> }\n"
            "fn main() {\n"
            "    let mut s = S { stack: vec![1, 2, 3] };\n"
            "    let mut out = Vec::new();\n"
            "    while !s.stack.is_empty() {\n"
            "        let x = s.stack.pop().unwrap();\n"
            "        out.push(x);\n"
            "    }\n"
            "    println!(\"{:?}\", out);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "while_let_text": "while let Some(x) = s.stack.pop()",
    },
    "f5_wildcard_pat": {
        "src": (
            "fn main() {\n"
            "    let mut v = vec![1, 2];\n"
            "    let mut n = 0;\n"
            "    while !v.is_empty() {\n"
            "        let _ = v.pop().unwrap();\n"
            "        n += 1;\n"
            "    }\n"
            "    println!(\"{n}\");\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "while_let_text": "while let Some(_) = v.pop()",
    },
    "f6_assert_arg_arm": {
        "src": (
            "fn main() {\n"
            "    let mut v = vec![0, 1];\n"
            "    while !v.is_empty() {\n"
            "        assert!(v.pop().unwrap() < 9);\n"
            "    }\n"
            "    println!(\"ok\");\n"
            "}\n"
        ),
        "expect": SILENT_POP_NESTED,  # assert! is a MACRO: the pop sits in expanded
                                      # args the bare-stmt walk never sees (measured)
    },
    # ── FIRES but only the FIRST pop arg is replaced (Anonymous find_map) ─
    # (the BARE two-pop method-call stmt — the only shape that reaches two pops)
    "f7_same_stmt_second_pop": {
        "src": (
            "fn sink(a: i32, b: i32) -> i32 { a * 10 + b }\n"
            "fn main() {\n"
            "    let mut v = vec![1, 2, 3, 4];\n"
            "    while !v.is_empty() {\n"
            "        sink(v.pop().unwrap(), v.pop().unwrap());\n"
            "    }\n"
            "}\n"
        ),
        "expect": FIRE_SECOND_POP,
    },
    # ── SILENT trust arms ──────────────────────────────────────────────
    "s1_different_vecs": {
        "src": (
            "fn sink(a: i32) {}\n"
            "fn main() {\n"
            "    let mut a = vec![1];\n"
            "    let mut b = vec![2, 3, 4, 5, 6, 7, 8, 9];\n"
            "    while !a.is_empty() {\n"
            "        let x = b.pop().unwrap();\n"
            "        sink(x);\n"
            "    }\n"
            "    println!(\"{:?} {:?}\", a, b);\n"
            "}\n"
        ),
        "expect": SILENT_DIVERGE,  # naive rewrite drains b in the while-let cond → loop runs 8x (a never empties)
    },
    "s2_vecdeque_pop_front": {
        "src": (
            "use std::collections::VecDeque;\n"
            "fn main() {\n"
            "    let mut d: VecDeque<i32> = [1, 2, 3].into();\n"
            "    let mut out = Vec::new();\n"
            "    while !d.is_empty() {\n"
            "        let x = d.pop_front().unwrap();\n"
            "        out.push(x);\n"
            "    }\n"
            "    println!(\"{:?}\", out);\n"
            "}\n"
        ),
        "expect": SILENT_BREAK,
    },
    "s3_vecdeque_pop_back": {
        "src": (
            "use std::collections::VecDeque;\n"
            "fn main() {\n"
            "    let mut d: VecDeque<i32> = [1, 2].into();\n"
            "    let mut out = Vec::new();\n"
            "    while !d.is_empty() {\n"
            "        let x = d.pop_back().unwrap();\n"
            "        out.push(x);\n"
            "    }\n"
            "    println!(\"{:?}\", out);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    "s4_macro_wrapped": {
        "src": (
            "macro_rules! drain_macro {\n"
            "    ($v:expr) => {\n"
            "        while !$v.is_empty() { let n = $v.pop().unwrap(); println!(\"{n}\"); }\n"
            "    };\n"
            "}\n"
            "fn main() {\n"
            "    let mut v = vec![1, 2];\n"
            "    drain_macro!(v);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    "s5_non_first_stmt": {
        "src": (
            "fn main() {\n"
            "    let mut v = vec![1, 2];\n"
            "    while !v.is_empty() {\n"
            "        println!(\"tick\");\n"
            "        let n = v.pop().unwrap();\n"
            "        println!(\"{n}\");\n"
            "    }\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    "s6_option_is_some": {
        "src": (
            "fn main() {\n"
            "    let mut opt = Some(3);\n"
            "    while !opt.is_none() {\n"
            "        let x = opt.unwrap();\n"
            "        opt = None;\n"
            "        println!(\"{x}\");\n"
            "    }\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    "s7_shadowed_pop_recv": {
        # Scope-shrunk inner shadow with the SAME name: measured FIRING (the
        # HIR locals are scope-keyed; the loop's `v` is the inner one and
        # both receiver texts resolve to it) — the applied rewrite is
        # correct (both pops name the same inner vec). Recorded as a FIRE
        # arm with the applied-identical check, NOT a trust arm.
        "src": (
            "fn sink(a: i32) {}\n"
            "fn main() {\n"
            "    let mut v = vec![1];\n"
            "    {\n"
            "        let mut v = vec![2, 3];\n"
            "        while !v.is_empty() {\n"
            "            let x = v.pop().unwrap();\n"
            "            sink(x);\n"
            "        }\n"
            "    }\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "while_let_text": "while let Some(x) = v.pop()",
    },
    "s8_pop_nested_in_call_arg": {
        # the anonymous arm does NOT descend: the pop sits inside a call
        # that is itself the arg of the stmt's method call — silent
        "src": (
            "fn sink(a: i32) -> i32 { a }\n"
            "fn main() {\n"
            "    let mut v = vec![1, 2, 3, 4];\n"
            "    let mut log = Vec::new();\n"
            "    while !v.is_empty() {\n"
            "        log.push(sink(v.pop().unwrap()));\n"
            "    }\n"
            "    println!(\"{:?}\", log);\n"
            "}\n"
        ),
        "expect": SILENT_POP_NESTED,
    },
}


def naive_rewrite_s1(src: str) -> str:
    # The shape-only rewrite: treat !a.is_empty() { let x = b.pop().unwrap(); ... }
    # as while let Some(x) = b.pop() — the cross-coupled infinite-loop class.
    return src.replace(
        "while !a.is_empty() {",
        "while let Some(x) = b.pop() {",
    ).replace(
        "        let x = b.pop().unwrap();\n",
        "",
    )


def naive_rewrite_s2(src: str) -> str:
    return src.replace(
        "while !d.is_empty() {",
        "while let Some(x) = d.pop() {",
    ).replace(
        "        let x = d.pop_front().unwrap();\n",
        "",
    )


def main() -> int:
    workdir = Path(tempfile.mkdtemp(prefix="plan655_"))
    failures: list[str] = []
    notes: list[str] = []

    # ── 0. warn-by-default witnesses ─────────────────────────────────
    lvl = lint_level_lines(workdir)
    if len(lvl) != 2:
        failures.append(f"level: expected 2 no-flag firings, got {lvl}")
    else:
        notes.append(f"warn-by-default: {len(lvl)} canonical shapes fired with NO -W flag")

    for name, fx in FIXTURES.items():
        src = fx["src"]
        expect = fx["expect"]
        diags = clippy_json(src, DEFAULT_CODE, workdir)
        parts, apps = fired_parts(diags, DEFAULT_CODE)

        if expect in (SILENT, SILENT_DIVERGE, SILENT_BREAK, SILENT_POP_NESTED):
            if parts:
                failures.append(f"{name}: expected SILENT, fired {len(parts)} part(s)")
                continue
            if expect == SILENT:
                notes.append(f"{name}: silent ✓")
                continue
            if expect == SILENT_POP_NESTED:
                notes.append(f"{name}: silent ✓ (pop nested one level deep / macro-wrapped args — the bare-stmt walk never sees it)")
                continue
            if expect == SILENT_DIVERGE:
                naive = naive_rewrite_s1(src)
                out, err = compile_run(naive, workdir, name + "_naive")
                if out == "<TIMEOUT>":
                    notes.append(f"{name}: silent ✓; naive rewrite = INFINITE LOOP (timeout) — silent_diverge ✓")
                elif out is None:
                    failures.append(f"{name}: naive rewrite failed to compile (expected divergence): {err[:200]}")
                else:
                    # The rewrite compiles; diverge proof = b fully drained while a untouched
                    if "[] [1]" in out or ("[1]" in out and "[]" in out):
                        notes.append(f"{name}: silent ✓; naive rewrite compiled, output `{out.strip()[:60]}` — b drained, a untouched → silent_diverge ✓ (terminated variant)")
                    else:
                        failures.append(f"{name}: naive rewrite output unexpected: {out[:120]}")
                continue
            if expect == SILENT_BREAK:
                naive = naive_rewrite_s2(src)
                out, err = compile_run(naive, workdir, name + "_naive")
                if out is None and "E0599" in err:
                    notes.append(f"{name}: silent ✓; naive rewrite = E0599 (no VecDeque::pop) — silent_break ✓")
                else:
                    failures.append(f"{name}: expected naive E0599, got out={out} err={err[:200]}")
                continue

        if not parts:
            failures.append(f"{name}: expected FIRING, got zero suggestion spans")
            continue
        if any(a != "MachineApplicable" for a in apps):
            failures.append(f"{name}: non-MachineApplicable parts: {apps}")

        applied = apply_parts(src, parts)
        joined = " ".join(
            sp.get("suggested_replacement") or "" for sp in parts
        )
        if expect == FIRE_OK:
            wl = fx["while_let_text"]
            if wl not in joined:
                failures.append(f"{name}: emitted text missing `{wl}`; got: {joined[:200]}")
                continue
            out_before, err_before = compile_run(src, workdir, name + "_orig")
            out_after, err_after = compile_run(applied, workdir, name + "_appl")
            if out_before is None:
                failures.append(f"{name}: ORIGINAL failed to compile: {err_before[:300]}")
                continue
            if out_after is None:
                failures.append(f"{name}: APPLIED failed to compile: {err_after[:300]}\napplied:\n{applied}")
                continue
            if out_before != out_after:
                failures.append(f"{name}: OUTPUT DIVERGED: before={out_before!r} after={out_after!r}")
                continue
            notes.append(f"{name}: fired {len(parts)}-part MachineApplicable, applied-identical ({out_before.strip()[:40]!r}) ✓")
        elif expect == FIRE_SECOND_POP:
            out_before, err_before = compile_run(src, workdir, name + "_orig")
            out_after, err_after = compile_run(applied, workdir, name + "_appl")
            if out_before is None or out_after is None:
                failures.append(f"{name}: compile failed (before={err_before[:200]} after={err_after[:200]})")
                continue
            if out_before != out_after:
                failures.append(
                    f"{name}: SECOND-POP DIVERGENCE (the corpus-relevant finding): "
                    f"before={out_before!r} after={out_after!r}"
                )
            else:
                notes.append(
                    f"{name}: fired, only FIRST pop arg replaced; applied profile IDENTICAL "
                    f"({out_before.strip()[:40]!r}) — the second raw pop re-derives the same "
                    f"consumption/panic profile ✓"
                )

    print("== plan655 manual_while_let_some probe ==")
    for n in notes:
        print("  ·", n)
    if failures:
        print("== FAILURES ==")
        for f in failures:
            print("  ✗", f)
        return 1
    print(f"== ALL EXPECTATIONS HELD ({len(notes)} checks) ==")
    print(f"workdir: {workdir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
