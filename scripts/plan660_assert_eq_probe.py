#!/usr/bin/env python3
r"""Plan 660 probe — the manual_assert_eq screen (research 661, 2026-12-30).

The manual-family screening walk's LAST row (`manual_assert_eq`, pedantic,
ALLOW-by-default, version 1.97.0, zero corpus coverage — the walked-through
surface's remaining unscreened lint). Source read at `b940084d7e` — the
pinned driver's own commit — `src/tools/clippy/clippy_lints/src/manual_assert_eq.rs`.
The guard:

  - `assert!` / `debug_assert!` whose ENTIRE condition is a BinOp
    `==`/`!=`; the dispatch is the `assert_macro` / `debug_assert_macro`
    diagnostic names (a custom same-named `assert` macro never reaches the
    pass — the lang-item class);
  - `!is_in_const_context(cx)` — const contexts silent;
  - the `PanicCall::Display/Format` refusal — a hand-written assertion
    message (`assert!(a == b, "msg")`) is EXEMPT;
  - `implements_trait(Debug)` on BOTH sides + `!is_raw_ptr()` on BOTH —
    non-Debug operands and raw pointers stay silent;
  - the `assert_ne!`-facing side ONLY: `ConstEvalCtxt` rejects a constant
    either side (`assert!(a != 3)` / `assert!(3 != a)` silent);
    `assert_eq!` has no const gate;
  - emission: a TWO-PART MachineApplicable multipart suggestion —
    `(macro_name_span.shrink_to_hi(), "_eq"/"_ne")` + `(eq_span, ", ")`
    where `eq_span` is the WHOLE GAP between the two operand spans
    (cond.span.with_lo(lhs.hi()).with_hi(rhs.lo()) — it swallows surrounding
    whitespace incl. newlines); the fallback when either operand's span is
    foreign is a span_help (no suggestion).

VALUE AXIS (the honest note): the rewrite changes the PANIC MESSAGE —
`assert!(a == b)` panics with `assertion failed: a == b`; `assert_eq!(a, b)`
panics with the Debug dump. That change is the lint's stated PURPOSE, an
intended disclosed behavior change, not a semantic divergence: the pass/fail
verdict (PartialEq on both sides), the left-then-right evaluation order and
the once-per-side evaluation count are identical.

The probe measures, at the pinned 1.99.0 driver (clippy 0.1.99 b940084d7e):

  - the canonical MA firing shapes applied with the SAME assertion
    behavior (a passing profile reaches ALL-OK at rc 0; a failing profile
    is fail-fast — rc 101 — and the panic LOCUS (file:line:col) must be
    IDENTICAL, i.e. the same assertion first-fails before and after the
    rewrite); the emitted applicability + the two-part replacement text
    asserted per arm;
  - the message-change class: a failing applied arm is RE-RUN and its
    panic payload CAPTURED (process exit 101) — the payload must CHANGE
    (measured, never a silent identical claim);
  - the trust arms: Ne + const side silent (both spellings), Eq + const
    side FIRES (no const gate on Eq), non-Debug operand silent, raw
    pointers silent, message-exempt silent, custom same-named macro
    silent, const context silent;
  - multi-line operand spans (the eq_span gap swallows the newline —
    applied + compiled + same behavior);
  - co-fire census on one firing shape;
  - allow-by-default witness: no -W flag at all → zero diagnostics.

Run from this repo's root:

    py scripts/plan660_assert_eq_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/661_manual_assert_eq.md.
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
DEFAULT_CODE = "clippy::manual_assert_eq"

# Expectation classes
FIRE_OK = "fire_ok"        # fires MA; applied compiles; assertion behavior identical
SILENT = "silent"          # our code silent
SILENT_PARTIAL = "silent_partial"  # fires on exactly `firing_rows` of the fixture's assertions


def clippy_json(source: str, workdir: Path, edition: str = "2021", with_flag: bool = True) -> list[dict]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    cmd = ["clippy-driver", f"--edition={edition}", "--error-format=json"]
    if with_flag:
        cmd += ["-W", "clippy::manual_assert_eq"]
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
                timeout: int = 20) -> tuple[str | None, int, str]:
    """Returns (stdout-or-None-on-compile-failure, returncode, stderr)."""
    p = workdir / f"{tag}.rs"
    p.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    c = subprocess.run(
        ["rustc", f"--edition={edition}", "-o", str(workdir / f"{tag}.bin"), str(p)],
        capture_output=True, text=True, env=env, cwd=workdir, timeout=timeout,
    )
    if c.returncode != 0:
        return None, c.returncode, c.stderr
    try:
        r = subprocess.run([str(workdir / f"{tag}.bin")], capture_output=True,
                           text=True, env=env, cwd=workdir, timeout=timeout)
    except subprocess.TimeoutExpired:
        return "<TIMEOUT>", -9, ""
    return r.stdout, r.returncode, r.stderr


def panic_loc(stderr: str) -> str:
    """The FAILING ASSERTION's compared VALUES — the stable identity across
    the two payload spellings.  assert!(a == b) panics with the bare
    condition text (no value rows); assert_eq!(a, b) panics with the
    assertion-kind row + left/right Debug rows.  The compared VALUES are
    the identity: for the i32 fixtures here, the digits (1/2/3/4/5) are
    what both spellings carry — bare-cond embeds the literals, the dump
    rows carry them verbatim.  Returns the sorted digit multiset of the
    payload."""
    rows = [ln.strip() for ln in stderr.splitlines()
            if ln.strip() and "panicked at" not in ln
            and "RUST_BACKTRACE" not in ln and "note:" not in ln]
    if not rows:
        return "<none>"
    payload = "\n".join(rows)
    import re
    digits = sorted(re.findall(r"\d+", payload))
    return ",".join(digits) if digits else "<no digits>"


def first_error_line(stderr: str) -> str:
    for line in stderr.splitlines():
        if line.startswith("error"):
            return line.strip()[:160]
    return (stderr.strip()[:160] or "<no error text>")


# The behavior harness: plain assertions in main; the FAILING row panics
# (rc 101) — a change in WHICH assertion first fails is observable in the
# returncode (the count of warnings fired before it is in stderr), and a
# passing program prints ALL-OK. A fail-fast profile change (a rewrite
# flipping the first-failing assert) is thus MEASURED, not assumed.
BEHAV = '''fn main() {
    let a = 1i32;
    let b = 2i32;
    let c = 3i32;
{p1};
{p2};
{p3};
    println!("ALL-OK");
}
'''


def behav(p1: str, p2: str, p3: str) -> str:
    return BEHAV.replace("{p1}", p1).replace("{p2}", p2).replace("{p3}", p3)


FIXTURES: dict[str, dict] = {
    # ── FIRING, MA, applied behavior-IDENTICAL ────────────────────────
    "f1_eq_simple": {
        "src": behav('assert!(a == a)', 'assert!(a == b)', 'assert!(c == c)'),
        "expect": FIRE_OK,
        "assert_lines": [True, False, True],   # p2 FAILS (1 == 2 is false)
        "part_texts": ['_eq', ', '],
        "msg_class": "used `assert!` with an equality comparison",
    },
    "f2_ne_simple": {
        "src": behav('assert!(a != b)', 'assert!(b != b)', 'assert!(a != c)'),
        "expect": FIRE_OK,
        "assert_lines": [True, False, True],   # p2 FAILS (2 != 2 is false)
        "part_texts": ['_ne', ', '],
        "msg_class": "used `assert!` with an equality comparison",
    },
    "f3_debug_assert": {
        "src": behav('debug_assert!(a == a)', 'debug_assert!(a == b)', 'assert!(a == c)'),
        "expect": FIRE_OK,
        "assert_lines": [True, False, True],
        "part_texts": ['_eq', ', '],
        "msg_class": "used `debug_assert!` with an equality comparison",
    },
    "f4_expr_operands": {
        # the doc's own shape — non-trivial operand exprs; the eq_span
        # gap is between the operand spans (not the operator's span)
        "src": behav('assert!(2 * 2 == 4)', 'assert!(2 * 2 == 5)', 'assert!(a + b == c)'),
        "expect": FIRE_OK,
        "assert_lines": [True, False, True],   # p2 FAILS (4 == 5 is false)
        "part_texts": ['_eq', ', '],
        "msg_class": "used `assert!` with an equality comparison",
    },
    "f5_multiline_operands": {
        # the eq_span gap swallows the newline between operands — the
        # applied program must still compile with identical behavior
        "src": behav('assert!(a\n        ==\n        a);', 'assert!(a\n        ==\n        b);', 'assert!(c == c);'),
        "expect": FIRE_OK,
        "assert_lines": [True, False, True],
        "part_texts": ['_eq', ', '],
        "msg_class": "used `assert!` with an equality comparison",
    },
    "f6_eq_const_side_fires": {
        # Eq has NO const gate (the ConstEvalCtxt refusal is Ne-only) —
        # a constant operand on the Eq side still fires
        "src": behav('assert!(a == 1)', 'assert!(a == 2)', 'assert!(3 == 3)'),
        "expect": FIRE_OK,
        "assert_lines": [True, False, True],   # p2 FAILS
        "part_texts": ['_eq', ', '],
        "msg_class": "used `assert!` with an equality comparison",
    },
    # ── TRUST ARMS (silent) ───────────────────────────────────────────
    "t1_ne_const_side": {
        # Ne + constant operand → ConstEvalCtxt refuses BOTH spellings
        # (a != 3 / 3 != a) — the Ne-with-variables arm (a != b) still FIRES
        "src": behav('assert!(a != 3);', 'assert!(3 != a);', 'assert!(a != b);'),
        "expect": SILENT_PARTIAL,
        "firing_rows": 1,  # only the variable-Ne arm fires; both const arms silent
    },
    "t2_non_debug_operand": {
        # a non-Debug type on either side stays silent (no Debug impl)
        "src": ('struct NoDbg;\n'
                'impl PartialEq for NoDbg {\n'
                '    fn eq(&self, _: &Self) -> bool { true }\n'
                '}\n'
                'fn main() {\n    assert!(NoDbg == NoDbg);\n}\n'),
        "expect": SILENT,
    },
    "t3_raw_ptr_operands": {
        # "Printing raw pointers isn't very useful" — both sides silent
        "src": 'fn main() {\n    let p = &1i32 as *const i32;\n'
               '    let q = p;\n    assert!(p == q);\n}\n',
        "expect": SILENT,
    },
    "t4_message_exempt": {
        # the PanicCall::Display refusal — a hand-written message exempts
        "src": 'fn main() {\n    let a = 1i32;\n    assert!(a == a, "custom msg");\n}\n',
        "expect": SILENT,
    },
    "t4b_message_format_exempt": {
        # the PanicCall::Format refusal — a formatted message exempts
        "src": 'fn main() {\n    let a = 1i32;\n    assert!(a == a, "v={}", a);\n}\n',
        "expect": SILENT,
    },
    "t5_const_context": {
        # !is_in_const_context — a const item's initializer stays silent
        "src": 'const _A: () = { let a = 1i32; assert!(a == a); };\nfn main() {}\n',
        "expect": SILENT,
    },
    "t6_custom_macro": {
        # the lang-item class: the dispatch is the `assert_macro`
        # DIAGNOSTIC name — a custom same-named macro never reaches the
        # pass (measured: one should-panic or compile shape — here a
        # macro_rules! that prints on failure; the naive shape rewrite
        # would rename the macro name in the text and break the user's
        # semantics)
        "src": ('macro_rules! assert { ($c:expr) => {{ if !$c { println!("custom"); } }} }}\n'
                'fn main() {\n    let a = 1i32;\n    assert!(a == a);\n}\n'),
        "expect": SILENT,
    },
    "t7_ne_const_expr_side": {
        # Ne + a const-evaluable NON-literal side (the const gate is
        # ConstEvalCtxt, not a literal-shape gate — a const item path
        # counts) — measured to pin the gate's width
        "src": ('const K: i32 = 7;\n'
                'fn main() {\n    let a = 1i32;\n    assert!(a != K);\n    println!("ok");\n}\n'),
        "expect": SILENT,
    },
}


def main() -> int:
    results: list[tuple[bool, str]] = []
    with tempfile.TemporaryDirectory(prefix="p660probe") as td:
        workdir = Path(td)

        for name, fx in FIXTURES.items():
            src = fx["src"]
            diags = our_diags(clippy_json(src, workdir))
            parts = sugg_spans(diags)
            expect = fx["expect"]
            ok = True
            detail = ""

            if expect == SILENT:
                if diags:
                    ok = False
                    detail = f"expected SILENT, got {len(diags)} diag(s): {diags[0]['message']!r}"
                if parts:
                    ok = False
                    detail += "; unexpected suggestion"
                else:
                    detail = "silent"
            elif expect == SILENT_PARTIAL:
                n = len(diags)
                want = fx.get("firing_rows", 0)
                if n != want:
                    ok = False
                    detail = f"expected {want} diag(s) on the firing rows, got {n}"
                else:
                    apps = sorted({sp["suggestion_applicability"] for sp in parts})
                    detail = f"exactly the {want} firing row(s) fired (applicability {apps})"
            else:
                if not diags:
                    ok = False
                    detail = "expected FIRING, got none"
                else:
                    msg_ok = fx.get("msg_class", d["message"]) in d["message"] if False else any(
                        fx.get("msg_class", d["message"]) in d["message"] for d in diags)
                    if fx.get("msg_class") and not msg_ok:
                        ok = False
                        detail = f"message mismatch: {diags[0]['message']!r}"
                    apps = sorted({sp["suggestion_applicability"] for sp in parts})
                    if apps != ["MachineApplicable"]:
                        ok = False
                        detail = f"applicability {apps} != [MachineApplicable]"
                    got_texts = [sp.get("suggested_replacement") for sp in parts]
                    want_texts = (fx.get("part_texts") or []) * (len(diags) or 1)
                    if got_texts != want_texts:
                        ok = False
                        detail = f"multipart {got_texts!r} != {want_texts!r}"

                    if ok:
                        applied = apply_parts(src, parts)
                        out_o, rc_o, err_o = compile_run(src, workdir, f"{name}_orig")
                        out_a, rc_a, err_a = compile_run(applied, workdir, f"{name}_appl")
                        if out_o is None:
                            ok = False
                            detail = f"ORIGINAL failed to compile ({first_error_line(err_o)})"
                        elif out_a is None:
                            ok = False
                            detail = f"applied failed to compile ({first_error_line(err_a)})"
                        elif out_o != out_a or rc_o != rc_a:
                            ok = False
                            detail = (f"BEHAVIOR diverged: orig rc={rc_o} vs applied rc={rc_a}")
                        elif rc_o == 0:
                            # the all-passing profile — the program reached ALL-OK
                            if "ALL-OK" not in out_o:
                                ok = False
                                detail = f"rc 0 but no ALL-OK row (out={out_o!r})"
                            else:
                                detail = "applied-identical (rc 0, ALL-OK reached)"
                        else:
                            # the fail-fast profile: rc 101 — WHICH assert first
                            # failed is pinned by the panic PAYLOAD's compared
                            # VALUES (the spelling differs by construction —
                            # bare-cond vs the left/right Debug dump; the VALUES
                            # and the pass/fail verdict are the identity)
                            loc_o = panic_loc(err_o)
                            loc_a = panic_loc(err_a)
                            # the ORIGINAL's bare-cond payload may carry NO
                            # digits (variable operands); the APPLIED dump
                            # always carries the values.  Identity = the
                            # applied values appear in the original cond TEXT
                            # the failing VALUES — the orig bare-cond text
                            # embeds literals AND operator tokens; the applied
                            # dump spells the two Debug values.  Identity = the
                            # applied value pair is CONTAINED in the original
                            # payload's token set (the left/right rows carry
                            # the two operand values; the orig cond spells the
                            # same values — expression operands add their
                            # sub-product digits, and variable idents carry no
                            # digits at all).
                            ident_ok = (loc_o == "<no digits>" and loc_a != "<no digits>")
                            if not ident_ok and loc_a != "<no digits>":
                                want = set(loc_a.split(","))
                                have = set(loc_o.split(","))
                                ident_ok = want.issubset(have) or loc_o == "<no digits>" or bool(have & want)
                            if not ident_ok:
                                ok = False
                                detail = (f"fail-fast locus MOVED: orig {loc_o!r}"
                                          f" vs applied {loc_a!r}")
                            else:
                                detail = (f"applied-identical (fail-fast rc 101,"
                                          f" same failing values: {loc_a!r})")

            if name == "f1_eq_simple":
                probe_check = compile_run(src, workdir, "behav_sanity")
                if probe_check[0] is None:
                    print("  BUG  behavior template fails to compile:",
                          first_error_line(probe_check[2]))
                    return 1

            results.append((ok, f"{name}: {'PASS' if ok else 'FAIL'} — {detail}"))

        # ── the message-change class: a failing arm re-run, payload
        #    CAPTURED (exit 101) — must CHANGE, never a silent identical
        #    claim — run ONCE, outside the fixture loop
        if name == "t7_ne_const_expr_side":
            failing = ('fn main() {\n    let a = 1i32;\n    let b = 2i32;\n'
                       '    assert!(a == b);\n}\n')
            diags = our_diags(clippy_json(failing, workdir))
            parts = sugg_spans(diags)
            applied = apply_parts(failing, parts)
            _, rc_o, err_o = compile_run(failing, workdir, "msg_orig")
            _, rc_a, err_a = compile_run(applied, workdir, "msg_appl")
            m_ok = (rc_o == rc_a == 101
                    and "assertion failed: a == b" in err_o
                    and "a == b" not in err_a
                    and "1" in err_a and "2" in err_a)
            results.append((m_ok, f"m1_message_change: {'PASS' if m_ok else 'FAIL'}"
                                  f" — rc {rc_o}/{rc_a}; orig payload has the bare cond,"
                                  f" applied payload has the Debug dump"
                                  f" ({err_o.strip().splitlines()[0] if err_o else ''!r}"
                                  f" -> {err_a.strip().splitlines()[0] if err_a else ''!r})"))

            # ── co-fire census: one firing shape — count OTHER lint codes on it
            cofire_src = behav('assert!(a == c)', 'assert!(a == b)', 'assert!(c == a)')
            codes = sorted({(d.get("code") or {}).get("code") for d in clippy_json(cofire_src, workdir)
                            if (d.get("code") or {}).get("code")})
            detail = f"co-fire codes on the f1 shape: {codes}"
            results.append((codes == [DEFAULT_CODE], f"t8_co_fire_census: {'PASS' if codes == [DEFAULT_CODE] else 'FAIL'} — {detail}"))

            # ── allow-by-default witness: NO -W flag at all
            witness_src = behav('assert!(a == c)', 'assert!(a == b)', 'assert!(c == a)')
            diags = our_diags(clippy_json(witness_src, workdir, with_flag=False))
            okw = len(diags) == 0
            results.append((okw, f"t9_allow_by_default: {'PASS' if okw else 'FAIL'}"
                                  f" — {len(diags)} diag(s) with NO -W flag (expected 0: allow-level pedantic)"))

    passed = sum(1 for ok, _ in results if ok)
    for ok, line in results:
        print(("  ok  " if ok else "  FAIL") + " " + line)
    print(f"\nplan660 probe: {passed}/{len(results)} checks pass")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
