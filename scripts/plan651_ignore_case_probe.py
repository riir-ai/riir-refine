#!/usr/bin/env python3
"""Plan 651 probe — the manual_ignore_case_cmp screen (research 654, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_ignore_case_cmp`, perf, warn-by-default, zero corpus coverage,
ZERO default-eco evidence rows). Source read at `b940084d7e`:
`clippy_lints/src/manual_ignore_case_cmp.rs` — a STANDALONE top-level
module (version 1.84.0, no conf/MSRV wiring, no adjacent lint in the
file). The guard: `Binary(Eq|Ne)` with BOTH sides resolving via
`get_ascii_type` — either a `to_ascii_lowercase`/`to_ascii_uppercase`
method call whose receiver ty (peel_refs, typeck) is char/u8/Vec/
String/str/slice/OsStr/OsString, or a literal; SAME case direction
required for two method sides; the `&` deref prefix computed from the
RIGHT side only (needs_ref_to_cmp types + Char/Byte literals); the
emission `{!}{left_recv}.eq_ignore_ascii_case({&}{right_recv})` drops
the outer to_ascii_* calls on both sides — sound by the identity
`eq_ignore_ascii_case(x, y) <=> x.to_ascii_lowercase() ==
y.to_ascii_lowercase()` (str/char/OsStr), which is why Unicode
`to_lowercase` must stay OUTSIDE the guard.

The screen's headline suspicion was REFUTED by the probe: the scalar
`u8::eq_ignore_ascii_case` takes `other: &u8` (library/core/src/num/mod.rs
at the pin — the `&[u8]` signature belongs to the `[u8]` SLICE method,
which `&Vec<u8>` reaches by deref coercion), so the guard's `&` prefix
is exactly right and the applied suggestion compiles + is behavior-
identical on all three u8 shapes upstream's own UI test annotates as
firing. The measured honest findings are instead: the macro-wrapped
shape fires with a CONSERVATIVE MaybeIncorrect downgrade carrying REAL
call-site snippet text (snippet_with_context's source_callsite fallback
— applied would be identical, no `..` placeholders); and four naive-
rewrite corruption/break classes live on the SILENT shapes (Unicode
to_lowercase, mixed direction, Deref receiver, custom receiver type).

This probe measures, at the pinned 1.99.0 driver:

  - the canonical firing shapes FIRE with MachineApplicable suggestions
    that apply, compile and are behavior-IDENTICAL (exact output
    compare), with the emitted suggestion text asserted (the `&` deref
    prefix for u8/String/char right sides, its ABSENCE for str/slice/
    byte-str right sides, the `!` negation for `!=`, and the
    chain-DROPPING emission on the chained shape) — INCLUDING the three
    u8 shapes (scalar pair, byte literal right, byte literal left),
    where the applied suggestion compiles + identical (the suspected
    break class REFUTED: the scalar u8::eq_ignore_ascii_case takes
    &u8);
  - the TRUST ARMS stay SILENT upstream, with the naive rewrites
    measured: mixed-direction + Unicode-to_lowercase + Deref-receiver
    (silent_diverge — compiles, output changes) and the custom plain
    receiver (silent_break — E0599); plus two-literal silence and the
    associated-fn-call silence (upstream TODO);
  - the macro-wrapped shape fires with a CONSERVATIVE MaybeIncorrect
    downgrade carrying the REAL call-site snippet text (no `..`
    placeholders — snippet_with_context's source_callsite fallback);
    applied it compiles + is behavior-identical, so the downgrade is
    pure conservatism — disclosed; and the receiver-in-macro shape
    fires MachineApplicable with an applied-identical result.

Run from this repo's root:

    py scripts/plan651_ignore_case_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/654_manual_ignore_case_cmp.md.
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
DEFAULT_CODE = "clippy::manual_ignore_case_cmp"

FIRE_OK = "fire_ok"
SILENT = "silent"
SILENT_DIVERGE = "silent_diverge"  # silent; the naive rewrite compiles + diverges
SILENT_BREAK = "silent_break"      # silent; the naive rewrite fails to compile (E0599)
MACRO_FIRE = "macro_fire"          # fires; conservative MaybeIncorrect downgrade,
                                   # REAL call-site snippets, applied identical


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


def compile_run(source: str, workdir: Path, tag: str) -> tuple[str | None, str]:
    """Returns (stdout-or-None-on-compile-failure, stderr)."""
    p = workdir / f"{tag}.rs"
    p.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    c = subprocess.run(
        ["rustc", "--edition=2021", "-o", str(workdir / f"{tag}.bin"), str(p)],
        capture_output=True, text=True, env=env,
    )
    if c.returncode != 0:
        return None, c.stderr
    r = subprocess.run([str(workdir / f"{tag}.bin")], capture_output=True, text=True)
    return r.stdout, c.stderr


def lint_level_lines(workdir: Path) -> list[str]:
    """Prove warn-by-default directly: the canonical shapes must fire at
    level `warning` with NO -W flag at all (`clippy-driver -W help` does
    not list clippy lints at this driver)."""
    src = workdir / "level.rs"
    src.write_text(
        "fn g(a: &str, b: &str) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
        "fn h(x: u8, y: u8) -> bool { x.to_ascii_lowercase() == y.to_ascii_lowercase() }\n"
        "fn i(c: char) -> bool { c.to_ascii_lowercase() == 'a' }\n"
        "fn main() { let _ = g(\"a\", \"A\") && h(65, 97) && i('A'); }\n",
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


SIGMA = "\u03a3"    # Greek capital sigma
SIGMA_L = "\u03c3"  # Greek small sigma
SHARP_S = "\u00df"  # German sharp s

FIXTURES: dict[str, dict] = {
    # ── FIRING, MachineApplicable, applied-compile IDENTICAL ──────────
    "f1_str_pair": {
        "src": (
            "fn lower(a: &str, b: &str) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() {\n"
            "    println!(\"{} {} {}\", lower(\"Rust\", \"rUsT\"), lower(\"\", \"\"), lower(\"aa\", \"A\"));\n"
            "}\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(b)",
    },
    "f2_str_literal_right": {
        "src": (
            "fn f(a: &str) -> bool { a.to_ascii_lowercase() == \"abc\" }\n"
            "fn main() { println!(\"{} {}\", f(\"ABC\"), f(\"zz\")); }\n"
        ),
        "expect": FIRE_OK,
        "repl": 'a.eq_ignore_ascii_case("abc")',
    },
    "f3_char_literal_right": {
        "src": (
            "fn f(c: char) -> bool { c.to_ascii_lowercase() == 'a' }\n"
            "fn main() { println!(\"{} {}\", f('A'), f('Z')); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "c.eq_ignore_ascii_case(&'a')",
    },
    "f4_string_pair": {
        "src": (
            "fn f(a: String, b: String) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(\"Hello\".into(), \"hELLO\".into()), f(\"x\".into(), \"y\".into())); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(&b)",
    },
    "f5_ne_negation": {
        "src": (
            "fn f(a: &str, b: &str) -> bool { a.to_ascii_lowercase() != b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(\"a\", \"A\"), f(\"a\", \"b\")); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "!a.eq_ignore_ascii_case(b)",
    },
    "f6_slice_pair": {
        "src": (
            "fn f(a: &[u8], b: &[u8]) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(b\"Rust\", b\"rUsT\"), f(b\"a\", b\"b\")); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(b)",
    },
    "f7_bytestr_literal_right": {
        "src": (
            "fn f(a: &[u8]) -> bool { a.to_ascii_lowercase() == b\"abc\" }\n"
            "fn main() { println!(\"{} {}\", f(b\"ABC\"), f(b\"zz\")); }\n"
        ),
        "expect": FIRE_OK,
        "repl": 'a.eq_ignore_ascii_case(b"abc")',
    },
    "f8_char_pair": {
        "src": (
            "fn f(a: char, b: char) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f('a', 'A'), f('x', 'y')); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(&b)",
    },
    "f9_vec_pair": {
        "src": (
            "fn f(a: Vec<u8>, b: Vec<u8>) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(b\"AB\".to_vec(), b\"ab\".to_vec()), f(b\"a\".to_vec(), b\"b\".to_vec())); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(&b)",
    },
    "f10_upper_pair": {
        "src": (
            "fn f(a: &str, b: &str) -> bool { a.to_ascii_uppercase() == b.to_ascii_uppercase() }\n"
            "fn main() { println!(\"{} {}\", f(\"rust\", \"RUST\"), f(\"a\", \"b\")); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(b)",
    },
    "f11_osstr_pair": {
        "src": (
            "use std::ffi::OsStr;\n"
            "fn f(a: &OsStr, b: &OsStr) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(OsStr::new(\"Rust\"), OsStr::new(\"rUsT\")), f(OsStr::new(\"a\"), OsStr::new(\"b\"))); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.eq_ignore_ascii_case(b)",
    },
    # the UI-test chained shape: the emission DROPS the outer
    # to_ascii_lowercase on BOTH sides (the receiver snippets) — sound by
    # eq_ignore(x, y) <=> x.to_ascii_lowercase() == y.to_ascii_lowercase()
    "f12_chain_unicode_upper_inner": {
        "src": (
            "fn f(a: &str, b: &str) -> bool { a.to_uppercase().to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            f"fn main() {{ println!(\"{{}} {{}} {{}}\", f(\"{SHARP_S}\", \"SS\"), f(\"a\", \"A\"), f(\"ab\", \"ac\")); }}\n"
        ),
        "expect": FIRE_OK,
        "repl": "a.to_uppercase().eq_ignore_ascii_case(b)",
    },
    # receiver INSIDE a local macro, comparison outside — the UI-test
    # `wrongly_unmangled_macros` shape; the receiver snippet keeps the
    # call-site ctxt so the suggestion stays MachineApplicable
    "f13_macro_receiver": {
        "src": (
            "struct S<'a> { inner: &'a str }\n"
            "macro_rules! dot_inner { ($s:expr) => { $s.inner } }\n"
            "fn f(a: &str, b: &str) -> bool {\n"
            "    let a = S { inner: a };\n"
            "    let b = S { inner: b };\n"
            "    dot_inner!(a).to_ascii_lowercase() == dot_inner!(b).to_ascii_lowercase()\n"
            "}\n"
            "fn main() { println!(\"{} {}\", f(\"a\", \"A\"), f(\"a\", \"b\")); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "dot_inner!(a).eq_ignore_ascii_case(dot_inner!(b))",
    },
    # ── FIRING, MachineApplicable, applied-compile IDENTICAL ──────────
    # the three u8 arms upstream's own UI test annotates as FIRING: the
    # scalar u8::eq_ignore_ascii_case takes `other: &u8` (the &[u8]
    # signature belongs to the [u8] slice method), so the guard's `&`
    # prefix is exactly right — the suspected fire-and-breaks class is
    # REFUTED (probe-measured: applied compiles + identical).
    "t1_u8_pair": {
        "src": (
            "fn f(x: u8, y: u8) -> bool { x.to_ascii_lowercase() == y.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(65, 97), f(65, 66)); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "x.eq_ignore_ascii_case(&y)",
    },
    "t2_byte_literal_right": {
        "src": (
            "fn f(x: u8) -> bool { x.to_ascii_lowercase() == b'a' }\n"
            "fn main() { println!(\"{} {}\", f(65), f(98)); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "x.eq_ignore_ascii_case(&b'a')",
    },
    "t3_byte_literal_left": {
        "src": (
            "fn f(y: u8) -> bool { b'a' == y.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{} {}\", f(65), f(98)); }\n"
        ),
        "expect": FIRE_OK,
        "repl": "b'a'.eq_ignore_ascii_case(&y)",
    },
    # ── SILENT + naive-rewrite corruption classes ─────────────────────
    # Unicode to_lowercase is deliberately outside (the guard names only
    # to_ascii_lowercase/to_ascii_uppercase); a naive matcher keying on
    # to_lowercase and emitting the lint's advertised form corrupts.
    "t4_unicode_lowercase": {
        "src": (
            "fn f(a: &str, b: &str) -> bool { a.to_lowercase() == b.to_lowercase() }\n"
            f"fn main() {{ println!(\"{{}} {{}} {{}}\", f(\"{SIGMA}\", \"{SIGMA_L}\"), f(\"Rust\", \"rUsT\"), f(\"a\", \"b\")); }}\n"
        ),
        "expect": SILENT_DIVERGE,
        "naive": (
            "fn f(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }\n"
            f"fn main() {{ println!(\"{{}} {{}} {{}}\", f(\"{SIGMA}\", \"{SIGMA_L}\"), f(\"Rust\", \"rUsT\"), f(\"a\", \"b\")); }}\n"
        ),
    },
    # mixed case direction: the guard requires l_lower == r_lower; the
    # original compares lower(a) to upper(b) — a naive rewrite corrupts.
    "t5_mixed_direction": {
        "src": (
            "fn f(a: &str, b: &str) -> bool { a.to_ascii_lowercase() == b.to_ascii_uppercase() }\n"
            "fn main() { println!(\"{} {}\", f(\"a\", \"a\"), f(\"a\", \"A\")); }\n"
        ),
        "expect": SILENT_DIVERGE,
        "naive": (
            "fn f(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }\n"
            "fn main() { println!(\"{} {}\", f(\"a\", \"a\"), f(\"a\", \"A\")); }\n"
        ),
    },
    # the Deref-receiver shape: receiver ty is Word (not accepted) even
    # though the call autoderefs to str — research 634's `shadow` arm;
    # the naive autoderef-aware rewrite compiles (the inherent lookalike
    # wins dispatch) and corrupts (`true -> false`).
    "t6_deref_receiver": {
        "src": (
            "use std::ops::Deref;\n"
            "struct Word(&'static str);\n"
            "impl Deref for Word { type Target = str; fn deref(&self) -> &str { self.0 } }\n"
            "impl Word { fn eq_ignore_ascii_case(&self, _: &str) -> bool { false } }\n"
            "fn shadow(w: &Word, y: &str) -> bool { w.to_ascii_lowercase() == y.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{}\", shadow(&Word(\"ABC\"), \"abc\")); }\n"
        ),
        "expect": SILENT_DIVERGE,
        "naive": (
            "use std::ops::Deref;\n"
            "struct Word(&'static str);\n"
            "impl Deref for Word { type Target = str; fn deref(&self) -> &str { self.0 } }\n"
            "impl Word { fn eq_ignore_ascii_case(&self, _: &str) -> bool { false } }\n"
            "fn shadow(w: &Word, y: &str) -> bool { w.eq_ignore_ascii_case(y) }\n"
            "fn main() { println!(\"{}\", shadow(&Word(\"ABC\"), \"abc\")); }\n"
        ),
    },
    # a custom receiver TYPE with an inherent to_ascii_lowercase
    # lookalike: silent (the receiver-type check), and the naive rewrite
    # has no eq_ignore_ascii_case to call — E0599 (fire-and-breaks class)
    "t7_custom_receiver_plain": {
        "src": (
            "struct W(i32);\n"
            "impl W { fn to_ascii_lowercase(&self) -> W { W(self.0 + 1) } }\n"
            "impl PartialEq for W { fn eq(&self, o: &W) -> bool { self.0 == o.0 } }\n"
            "fn f(a: &W, b: &W) -> bool { a.to_ascii_lowercase() == b.to_ascii_lowercase() }\n"
            "fn main() { println!(\"{}\", f(&W(1), &W(2))); }\n"
        ),
        "expect": SILENT_BREAK,
        "naive": (
            "struct W(i32);\n"
            "impl W { fn to_ascii_lowercase(&self) -> W { W(self.0 + 1) } }\n"
            "impl PartialEq for W { fn eq(&self, o: &W) -> bool { self.0 == o.0 } }\n"
            "fn f(a: &W, b: &W) -> bool { a.eq_ignore_ascii_case(&b) }\n"
            "fn main() { println!(\"{}\", f(&W(1), &W(2))); }\n"
        ),
    },
    # ── plain SILENT arms ──────────────────────────────────────────────
    "t8_two_literals": {
        "src": "fn main() { println!(\"{}\", \"abc\" == \"ABC\"); }\n",
        "expect": SILENT,
    },
    # the associated-fn call shape (char::to_ascii_lowercase(&b)) is a
    # Call, not a MethodCall — upstream's own TODO silence
    "t9_assoc_fn_shape": {
        "src": (
            "fn f(a: char, b: char) -> bool { a.to_ascii_lowercase() == char::to_ascii_lowercase(&b) }\n"
            "fn main() { println!(\"{} {}\", f('a', 'A'), f('x', 'y')); }\n"
        ),
        "expect": SILENT,
    },
    # ── the macro-wrapped shape: the WHOLE comparison inside a macro ──
    # expansion. snippet_with_context falls back to the SOURCE CALLSITE
    # text (the receiver tokens keep call-site spans), so the downgrade
    # to MaybeIncorrect is CONSERVATIVE and the replacement carries REAL
    # call-site snippets — applied it compiles + is identical (no `..`
    # placeholders, no auto-apply hazard).
    "t10_macro_wrapped": {
        "src": (
            "macro_rules! cmp { ($a:expr, $b:expr) => { $a.to_ascii_lowercase() == $b.to_ascii_lowercase() } }\n"
            "fn main() { println!(\"{}\", cmp!(\"a\", \"A\")); }\n"
        ),
        "expect": MACRO_FIRE,
        "repl": '"a".eq_ignore_ascii_case("A")',
    },
}


def main() -> int:
    fails: list[str] = []
    with tempfile.TemporaryDirectory(prefix="plan651-probe-") as td:
        workdir = Path(td)

        levels = lint_level_lines(workdir)
        for line in levels:
            print(f"level: {line}")
        if len(levels) != 3:
            fails.append(f"warn-by-default: expected 3 no-flag firings, measured {len(levels)}")

        for name, fx in FIXTURES.items():
            src = fx["src"]
            expect = fx["expect"]
            diags = clippy_json(src, DEFAULT_CODE, workdir)
            parts, apps = fired_parts(diags, DEFAULT_CODE)
            fired = bool(parts)

            if expect in (SILENT, SILENT_DIVERGE, SILENT_BREAK):
                if fired:
                    fails.append(f"{name}: expected silent, measured FIRE ({apps})")
                    continue
                print(f"{name:34s} SILENT (expected)")
                if expect == SILENT_DIVERGE:
                    orig_out, _ = compile_run(src, workdir, "orig")
                    naive_out, _ = compile_run(fx["naive"], workdir, "naive")
                    if orig_out is None or naive_out is None:
                        fails.append(f"{name}: naive-rewrite compile failed")
                        continue
                    if orig_out == naive_out:
                        fails.append(f"{name}: naive rewrite did NOT diverge "
                                     f"({orig_out.strip()!r} both)")
                        continue
                    print(f"{'':34s}   naive rewrite DIVERGES: "
                          f"{orig_out.strip()!r} -> {naive_out.strip()!r}")
                elif expect == SILENT_BREAK:
                    orig_out, _ = compile_run(src, workdir, "orig")
                    naive_out, naive_err = compile_run(fx["naive"], workdir, "naive")
                    if orig_out is None:
                        fails.append(f"{name}: the ORIGINAL failed to compile")
                        continue
                    if naive_out is not None:
                        fails.append(f"{name}: naive rewrite compiled ({naive_out.strip()!r})")
                        continue
                    if "E0599" not in naive_err:
                        fails.append(f"{name}: naive-rewrite failure is not E0599")
                        continue
                    print(f"{'':34s}   naive rewrite BREAKS (E0599 — no eq_ignore_ascii_case)")
                continue

            if not fired:
                fails.append(f"{name}: expected fire, measured silent")
                continue

            if expect == MACRO_FIRE:
                if apps != ["MaybeIncorrect"]:
                    fails.append(f"{name}: expected MaybeIncorrect, measured {apps}")
                    continue
                repl = parts[0].get("suggested_replacement") or ""
                if not any(fx["repl"] in (p.get("suggested_replacement") or "") for p in parts):
                    fails.append(f"{name}: replacement drifted (wanted {fx['repl']!r}, "
                                 f"got {[p.get('suggested_replacement') for p in parts]!r})")
                    continue
                applied = apply_parts(src, parts)
                orig_out, _ = compile_run(src, workdir, "orig")
                app_out, _ = compile_run(applied, workdir, "applied")
                if orig_out is None or app_out is None:
                    fails.append(f"{name}: compile failed "
                                 f"(orig={'ok' if orig_out else 'FAIL'}, "
                                 f"applied={'ok' if app_out else 'FAIL'})")
                    continue
                if orig_out != app_out:
                    fails.append(f"{name}: applied MaybeIncorrect suggestion DIVERGED "
                                 f"({orig_out.strip()!r} vs {app_out.strip()!r})")
                    continue
                print(f"{name:34s} fire, MaybeIncorrect (conservative) with REAL "
                      f"call-site snippets — applied identical ({orig_out.strip()!r})")
                continue

            if "MachineApplicable" not in apps:
                fails.append(f"{name}: MachineApplicable not present ({apps})")
                continue
            if fx.get("repl") and not any(fx["repl"] in (p.get("suggested_replacement") or "") for p in parts):
                got = [p.get("suggested_replacement") for p in parts]
                fails.append(f"{name}: replacement drifted (wanted {fx['repl']!r}, got {got!r})")
                continue

            if fx.get("repl") and not any(fx["repl"] in (p.get("suggested_replacement") or "") for p in parts):
                got = [p.get("suggested_replacement") for p in parts]
                fails.append(f"{name}: replacement drifted (wanted {fx['repl']!r}, got {got!r})")
                continue

            applied = apply_parts(src, parts)
            orig_out, _ = compile_run(src, workdir, "orig")
            app_out, _ = compile_run(applied, workdir, "applied")

            if orig_out is None or app_out is None:
                fails.append(f"{name}: compile failed "
                             f"(orig={'ok' if orig_out else 'FAIL'}, "
                             f"applied={'ok' if app_out else 'FAIL'})")
                continue
            if orig_out != app_out:
                fails.append(f"{name}: behavior DIVERGED ({orig_out.strip()!r} vs {app_out.strip()!r})")
                continue
            print(f"{name:34s} fire, applied-compile IDENTICAL ({orig_out.strip()!r})")

    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print(f"\nVERDICT PASS — the manual_ignore_case_cmp screen held at "
          f"{TOOLCHAIN} ({len(FIXTURES)} fixtures)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
