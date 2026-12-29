#!/usr/bin/env python3
r"""Plan 656 probe — the manual_c_str_literals screen (research 658, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_c_str_literals`, style, warn-by-default, zero corpus coverage,
ZERO default-eco evidence rows). Source read at `b940084d7e` — the pinned
driver's own commit — `src/tools/clippy/clippy_lints/src/methods/manual_c_str_literals.rs`
(the source lives in rust-lang/rust, NOT the rust-clippy repo). The guard:

  - THREE entry points:
      (1) `check_as_ptr`: a Cooked ByteStr or Str literal receiver of
          `.as_ptr()` (`.cast()` ancestors peeled), SKIPPED when the parent
          call is a `CStr::` function (double-lint suppression) — emission
          on the RECEIVER span, applicability **HasPlaceholders** always,
          plus the "types of c\"\".as_ptr() and b\"\".as_ptr() can differ and
          is platform dependent" note;
      (2) `check`: `CStr::from_bytes_with_nul[(_unchecked)](<lit>)` with a
          Cooked ByteStr or Str literal arg (from_expansion-gated), and
          `CStr::from_ptr(<bytestring>.as_ptr() [cast-peeled])` — the
          unwrap/expect wrapper, `_unchecked`, and from_ptr emissions are
          MachineApplicable (span = the wrapper call / the call / the whole
          call respectively); BARE `from_bytes_with_nul` is
          **HasPlaceholders** (error handling must be removed);
      (3) the callee identity is the `c_str` LANG ITEM via TypeRelative
          resolution (`cx.tcx.lang_items().c_str()`) — a custom same-named
          `CStr` inherent stays SILENT (typeck territory);
  - edition >= 2021 gate (pre-2021 `c"..."` lexes as ident + string) and
    MSRV `C_STR_LITERALS` (1.77);
  - `rewrite_as_cstr` requires semantic NUL-termination of the LAST byte
    only — interior NULs are UNGUARDED — and strips the NUL from the
    SOURCE-CALLSITE snippet by known suffix classes (raw NUL byte, `\x00`,
    `\0`); the `\u{0}` textual form finds no known suffix → returns None.
    C string literals have BYTE-escape semantics (as in byte literals), so
    `\xff` round-trips — the non-ASCII class is NOT a break.
  - the from_expansion gate sits at the DISPATCH level: check_methods
    routes through `method_call(expr)`, which requires the receiver and
    every arg to be non-expansion — `check_as_ptr` never sees a
    macro-generated receiver;
  - the late pass emits ZERO lint diagnostics on a type-errored crate
    (measured: the E0308 + abort only) — the from_ptr-without-cast shape
    (c_char == i8 here; as_ptr() gives *const u8) and the Str-arg shape
    (&str ≠ &[u8]) are structurally unreachable-as-fire.

The probe measures, at the pinned 1.99.0 driver (clippy 0.1.99 b940084d7e):

  - the canonical MA firing shapes applied-compile IDENTICAL (unwrap,
    expect, unchecked, from_ptr-with-cast, `\x00` suffix, raw NUL byte,
    escaped quote) with the emitted `c"..."` text asserted per arm;
  - the HasPlaceholders arms recorded (bare from_bytes_with_nul whose
    forced apply breaks the Result typing; standalone `.as_ptr()` on byte
    and str literals where the applied form changes the pointee type —
    E0308 on `*const u8` annotations);
  - the hazard classes: interior-NUL MA applied-break (the emitted
    `c"a\0b"` is a compile error — interior NUL in a C string literal),
    non-ASCII `\xff` MA applied-break (out-of-range hex escape), the
    custom same-named `CStr` inherent fire-and-breaks (upstream silent via
    the lang item; a shape-only naive rewrite applied = E0308);
  - the trust arms: edition-2018 silence, not-NUL-terminated silence,
    the Str-arg shape (ill-typed → late pass silent), raw byte string
    silence, macro-wrapped constructor arg silence (from_expansion),
    macro-generated as_ptr receiver silence (dispatch gate),
    `CString::new` boundary silence, from_ptr-without-cast (ill-typed on
    this triple → late pass silent), double-lint suppression count == 1,
    and the three diagnostic message classes;
  - warn-by-default witnesses with NO -W flag at all.

Run from this repo's root:

    py scripts/plan656_c_str_literals_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/658_manual_c_str_literals.md.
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
DEFAULT_CODE = "clippy::manual_c_str_literals"

# Expectation classes
FIRE_OK = "fire_ok"                  # fires MachineApplicable; applied compiles + stdout identical
FIRE_HP = "fire_hp"                  # fires but HasPlaceholders (no auto-fix); forced apply recorded
FIRE_HP_GARBAGE = "fire_hp_garbage"  # fires HasPlaceholders with a garbage macro-source suggestion
FIRE_BREAK = "fire_break"            # fires MachineApplicable; the applied program FAILS to compile
SILENT = "silent"                    # upstream silent
SILENT_NAIVE_BREAK = "silent_naive_break"  # silent; the naive shape rewrite applied = compile error


def clippy_json(source: str, workdir: Path, edition: str = "2021", with_flag: bool = True) -> list[dict]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    cmd = ["clippy-driver", f"--edition={edition}", "--error-format=json"]
    if with_flag:
        cmd += ["-W", "clippy::manual_c_str_literals"]
    cmd += ["probe.rs"]
    out = subprocess.run(cmd, capture_output=True, text=True, env=env, cwd=workdir)
    diags = []
    for line in out.stderr.splitlines():
        try:
            m = json.loads(line)
        except json.JSONDecodeError:
            continue
        if m.get("$message_type") == "diagnostic":
            diags.append(m)
    return diags


def our_diags(diags: list[dict]) -> list[dict]:
    return [d for d in diags if (d.get("code") or {}).get("code") == DEFAULT_CODE]


def sugg_spans(diags: list[dict]) -> list[dict]:
    parts: list[dict] = []
    for d in diags:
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


def compile_run(source: str, workdir: Path, tag: str, edition: str = "2021",
                timeout: int = 20) -> tuple[str | None, str]:
    """Returns (stdout-or-None-on-compile-failure, stderr)."""
    p = workdir / f"{tag}.rs"
    p.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    c = subprocess.run(
        ["rustc", f"--edition={edition}", "-o", str(workdir / f"{tag}.bin"), str(p)],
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


def first_error_line(stderr: str) -> str:
    for line in stderr.splitlines():
        if line.startswith("error"):
            return line.strip()[:160]
    return (stderr.strip()[:160] or "<no error text>")


PRELUDE = "use std::ffi::CStr;\n"

FIXTURES: dict[str, dict] = {
    # ── FIRING, MachineApplicable, applied-compile IDENTICAL ──────────
    "f1_unwrap": {
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"foo\\0").unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"foo"',
        "applied_line": "    let s = c\"foo\";\n",
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "f2_expect": {
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"foo\\0").expect("greeting");\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"foo"',
        "applied_line": "    let s = c\"foo\";\n",
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "f3_unchecked": {
        "src": PRELUDE
        + 'fn main() {\n    let s = unsafe { CStr::from_bytes_with_nul_unchecked(b"foo\\0") };\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"foo"',
        "applied_line": "    let s = unsafe { c\"foo\" };\n",
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "f4_from_ptr_cast": {
        "src": "use std::ffi::{c_char, CStr};\n"
        + 'fn main() {\n    let s = unsafe { CStr::from_ptr(b"foo\\0".as_ptr().cast::<c_char>()) };\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"foo"',
        "applied_line": "    let s = unsafe { c\"foo\" };\n",
        "msg_class": "calling `CStr::from_ptr` with a byte string literal",
    },
    "f5_x00_suffix": {
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"foo\\x00").unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"foo"',
        "applied_line": "    let s = c\"foo\";\n",
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "f6_raw_nul_byte": {
        # a LITERAL NUL byte pasted in the source — the snippet-suffix
        # branch `sugg.as_bytes()[quote_pos - 1] == b'\0'`
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"foo\x00").unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"foo"',
        "applied_line": "    let s = c\"foo\";\n",
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "f7_esc_quote": {
        # rfind('"') must land on the CLOSING quote past the escaped one
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"a\\"b\\0").unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"a\\"b"',
        "applied_line": "    let s = c\"a\\\"b\";\n",
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    # ── FIRING, HasPlaceholders — recorded, forced apply measured ─────
    "h1_bare_from_bytes": {
        # error handling must be removed → HasPlaceholders; the forced
        # apply changes the bound type Result→&CStr and breaks the match
        "src": PRELUDE
        + 'fn main() {\n    let r = CStr::from_bytes_with_nul(b"foo\\0");\n'
        + '    match r {\n        Ok(s) => println!("ok {}", s.to_str().unwrap()),\n'
        + '        Err(e) => println!("err {e:?}"),\n    }\n}\n',
        "expect": FIRE_HP,
        "sugg_text": 'c"foo"',
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "h2_as_ptr_byte": {
        # standalone as_ptr on a byte literal; the applied form changes
        # the pointee type (the note) → E0308 on the *const u8 annotation
        "src": "use std::ffi::c_char;\n"
        + 'fn main() {\n    let p: *const u8 = b"foo\\0".as_ptr();\n'
        + '    let q = p as *const c_char;\n    let _ = q;\n}\n',
        "expect": FIRE_HP,
        "sugg_text": 'c"foo"',
        "msg_class": "manually constructing a nul-terminated string",
    },
    "h3_as_ptr_str": {
        # the Str-literal branch of check_as_ptr (str::as_ptr is valid)
        "src": "use std::ffi::c_char;\n"
        + 'fn main() {\n    let p: *const u8 = "foo\\0".as_ptr();\n'
        + '    let q = p as *const c_char;\n    let _ = q;\n}\n',
        "expect": FIRE_HP,
        "sugg_text": 'c"foo"',
        "msg_class": "manually constructing a nul-terminated string",
    },
    # ── FIRING + BREAK — upstream's own MA emission breaks the build ──
    "b1_interior_nul": {
        # LAST byte is NUL → fires MA; the emitted c"a\0b" keeps the
        # interior NUL → compile error (interior NUL in a C string literal)
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"a\\0b\\0").unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": FIRE_BREAK,
        "sugg_text": 'c"a\\0b"',
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    "b2_non_ascii_escape": {
        # \xff round-trips: C string literals have BYTE-escape semantics
        # (as in byte literals, \xHH spans 0x00..=0xFF), so `c"\xff"` is
        # valid — MEASURED applied-identical, NOT a break class
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"\\xff\\0").unwrap();\n'
        + '    println!("{:?}", s.to_bytes());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": 'c"\\xff"',
        "applied_line": '    let s = c"\\xff";\n',
        "msg_class": "calling `CStr::new` with a byte string literal",
    },
    # ── TRUST ARMS — upstream silent ──────────────────────────────────
    "t1_edition2018": {
        "src": PRELUDE
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"foo\\0").unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": SILENT,
        "edition": "2018",
    },
    "t2_custom_cstr": {
        # lang-item identity: a custom same-named CStr inherent stays
        # silent; the naive shape rewrite applied = E0308 (&CustomCStr
        # expected, &std::ffi::CStr found)
        "src": "mod ffi { pub struct CStr;\n"
        + "    impl CStr { pub fn from_bytes_with_nul_unchecked(_: &[u8]) -> &'static CStr { &CStr } }\n"
        + "}\nuse ffi::CStr;\n"
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul_unchecked(b"foo\\0");\n'
        + '    let _: &CStr = s;\n}\n',
        "expect": SILENT_NAIVE_BREAK,
        "sugg_text": 'c"foo"',
    },
    "t3_not_nul_terminated": {
        # rewrite_as_cstr returns None (no trailing NUL)
        "src": PRELUDE
        + 'fn main() {\n    let r = CStr::from_bytes_with_nul(b"foo");\n'
        + '    println!("{:?}", r.is_err());\n}\n',
        "expect": SILENT,
    },
    "t4_str_arg_u0_suffix": {
        # the Str branch is only reachable on ill-typed code (&str is not
        # &[u8]) — and this triple's late pass emits ZERO lint diagnostics
        # on a type-errored crate (measured: only the E0308 + abort), so
        # the shape is structurally silent; the \u{0} textual suffix would
        # also return None. Recorded as a NOTE arm: never a suggestion.
        "src": PRELUDE
        + 'fn main() {\n    let r = CStr::from_bytes_with_nul("foo\\u{0}");\n'
        + '    let _ = r;\n}\n',
        "expect": SILENT,  # sugg-must-be-absent is the load-bearing half
        "note_only": True,
    },
    "t5_raw_byte_string": {
        # br"foo\0" holds the TEXT backslash-zero, not a NUL byte; also
        # the Raw style is excluded upstream
        "src": PRELUDE
        + 'fn main() {\n    let r = CStr::from_bytes_with_nul(br"foo\\0");\n'
        + '    println!("{:?}", r.is_err());\n}\n',
        "expect": SILENT,
    },
    "t6_macro_constructor_arg": {
        # from_expansion gate on the constructor arg
        "src": PRELUDE
        + "macro_rules! lit { () => { b\"foo\\0\" } }\n"
        + 'fn main() {\n    let s = CStr::from_bytes_with_nul(lit!()).unwrap();\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": SILENT,
    },
    "t7_cstring_new_boundary": {
        # CString::new is NOT a CStr-fn entry point (the lint's message
        # names `CStr::new` but the guard keys the c_str lang item only)
        "src": "use std::ffi::CString;\n"
        + 'fn main() {\n    let c = CString::new(b"foo\\0");\n'
        + '    println!("{:?}", c.is_ok());\n}\n',
        "expect": SILENT,
    },
    "t8_from_ptr_no_cast": {
        # WITHOUT the cast the original is ill-typed on this triple
        # (c_char == i8; as_ptr() gives *const u8 → E0308) and the late
        # pass emits ZERO lint diagnostics on a type-errored crate — the
        # shape is structurally unreachable-as-fire (NOT a guard). The
        # cast-bearing f4 arm is the reachable form.
        "src": PRELUDE
        + 'fn main() {\n    let s = unsafe { CStr::from_ptr(b"foo\\0".as_ptr()) };\n'
        + '    println!("{}", s.to_str().unwrap());\n}\n',
        "expect": SILENT,
        "note_only": True,  # the load-bearing halves: no lint diag + the E0308
    },
    "t9_macro_as_ptr": {
        # the from_expansion gate sits at the DISPATCH level: check_methods
        # routes through method_call(expr), which requires the receiver and
        # every arg to be non-expansion — so check_as_ptr never runs on a
        # macro-generated receiver. SILENT (the garbage-suggestion quirk is
        # unreachable).
        "src": "macro_rules! lit { () => { b\"foo\\0\" } }\n"
        + "fn main() {\n    let p = lit!().as_ptr();\n    let _ = p;\n}\n",
        "expect": SILENT,
    },
}


def main() -> int:
    results: list[tuple[bool, str]] = []
    with tempfile.TemporaryDirectory(prefix="p656probe") as td:
        workdir = Path(td)

        for name, fx in FIXTURES.items():
            src = fx["src"]
            edition = fx.get("edition", "2021")
            diags = our_diags(clippy_json(src, workdir, edition=edition))
            parts = sugg_spans(diags)
            expect = fx["expect"]
            ok = True
            detail = ""

            if expect in (SILENT, SILENT_NAIVE_BREAK) or fx.get("note_only"):
                # the load-bearing halves: no lint diagnostics at all; and
                # for the ill-typed note arms, the compile error recorded
                if diags:
                    ok = False
                    detail = f"expected SILENT, got {len(diags)} diag(s)"
                if parts:
                    ok = False
                    detail += f"; unexpected suggestion {parts[0].get('suggested_replacement')!r}"
                if ok and fx.get("note_only"):
                    _, err_o = compile_run(src, workdir, f"{name}_orig", edition)
                    if err_o and "E0308" in err_o:
                        detail = "note: ill-typed original (E0308) — late pass emitted zero lints"
                    elif err_o:
                        detail = f"note: original compile error ({first_error_line(err_o)})"
                    else:
                        detail = "note: original compiles; no lint fired"
            else:
                if not diags:
                    ok = False
                    detail = "expected FIRING, got none"
                else:
                    msg_ok = any(fx.get("msg_class", d["message"]) in d["message"] for d in diags)
                    if fx.get("msg_class") and not msg_ok:
                        ok = False
                        detail = f"message mismatch: {diags[0]['message']!r}"
                    apps = sorted({sp["suggestion_applicability"] for sp in parts})
                    want_app = ("MachineApplicable" if expect in (FIRE_OK, FIRE_BREAK)
                                else "HasPlaceholders")
                    if apps != [want_app]:
                        ok = False
                        detail = f"applicability {apps} != [{want_app}]"
                    got_text = parts[0].get("suggested_replacement") if parts else None
                    if got_text != fx.get("sugg_text"):
                        ok = False
                        detail = f"sugg {got_text!r} != {fx.get('sugg_text')!r}"

                    if expect == FIRE_OK and ok:
                        applied = apply_parts(src, parts)
                        if fx.get("applied_line") is not None and fx["applied_line"] not in applied:
                            ok = False
                            detail = "applied source lost the expected line"
                        else:
                            out_o, _ = compile_run(src, workdir, f"{name}_orig", edition)
                            out_a, _ = compile_run(applied, workdir, f"{name}_appl", edition)
                            if out_o is None:
                                ok = False
                                detail = "ORIGINAL failed to compile (unexpected)"
                            elif out_a is None:
                                ok = False
                                detail = "applied failed to compile"
                            elif out_o != out_a:
                                ok = False
                                detail = f"stdout diverged {out_o!r} vs {out_a!r}"
                            else:
                                detail = f"applied-identical stdout={out_o!r}"

                    elif expect == FIRE_HP and ok:
                        forced = apply_parts(src, parts)
                        out_f, err_f = compile_run(forced, workdir, f"{name}_forced", edition)
                        if out_f is None:
                            detail = f"HP: forced apply breaks compile ({first_error_line(err_f)})"
                        else:
                            detail = "HP: forced apply compiles (type change silent here)"

                    elif expect == FIRE_HP_GARBAGE and ok:
                        detail = "HP garbage sugg recorded (advisory-only)"

                    elif expect == FIRE_BREAK and ok:
                        applied = apply_parts(src, parts)
                        out_a, err_a = compile_run(applied, workdir, f"{name}_appl", edition)
                        if out_a is not None:
                            ok = False
                            detail = "BREAK arm: applied program COMPILED (expected failure)"
                        else:
                            detail = f"BREAK: applied fails ({first_error_line(err_a)})"
                            fx["_measured_break"] = detail

            if expect == SILENT_NAIVE_BREAK:
                if diags:
                    ok = False
                    detail = "expected silent, fired"
                else:
                    naive = src.replace('CStr::from_bytes_with_nul_unchecked(b"foo\\0")', 'c"foo"')
                    out_n, err_n = compile_run(naive, workdir, f"{name}_naive", edition)
                    if out_n is not None:
                        ok = False
                        detail = "naive rewrite COMPILED (expected E0308)"
                    else:
                        detail = f"silent + naive breaks ({first_error_line(err_n)})"

            if fx.get("note_original_compile") and ok:
                pass  # retired: the from_ptr-no-cast note arm measures via note_only

            results.append((ok, f"{name}: {'PASS' if ok else 'FAIL'} — {detail}"))

        # ── double-lint suppression: from_ptr(...) yields exactly ONE diag
        src = ("use std::ffi::{c_char, CStr};\n"
               + 'fn main() {\n    let s = unsafe { CStr::from_ptr(b"foo\\0".as_ptr().cast::<c_char>()) };\n'
               + '    println!("{}", s.to_str().unwrap());\n}\n')
        n = len(our_diags(clippy_json(src, workdir)))
        results.append((n == 1, f"t10_double_lint_suppression: {'PASS' if n == 1 else 'FAIL'} — {n} diag(s), want 1"))

        # ── warn-by-default witness: NO -W flag at all
        src = (PRELUDE
               + 'fn main() {\n    let s = CStr::from_bytes_with_nul(b"foo\\0").unwrap();\n'
               + '    let p = b"bar\\0".as_ptr();\n    let _ = (s, p);\n'
               + '    println!("{}", s.to_str().unwrap());\n}\n')
        diags = our_diags(clippy_json(src, workdir, with_flag=False))
        levels = sorted({d.get("level") for d in diags})
        results.append((len(diags) >= 2 and levels == ["warning"],
                        f"t11_warn_by_default: {'PASS' if len(diags) >= 2 and levels == ['warning'] else 'FAIL'}"
                        f" — {len(diags)} diag(s) at {levels}, no -W flag"))

    passed = sum(1 for ok, _ in results if ok)
    for ok, line in results:
        print(("  ok  " if ok else "  FAIL") + " " + line)
    print(f"\nplan656 probe: {passed}/{len(results)} checks pass")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
