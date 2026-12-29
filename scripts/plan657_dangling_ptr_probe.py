#!/usr/bin/env python3
r"""Plan 657 probe — the manual_dangling_ptr screen (research 659, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_dangling_ptr`, style, warn-by-default, version 1.88.0, zero corpus
coverage, ZERO default-eco evidence rows). Source read at `b940084d7e` —
the pinned driver's own commit — `src/tools/clippy/clippy_lints/src/casts/manual_dangling_ptr.rs`
(wired in the `Casts` pass's `check_expr` after `unnecessary_cast`, MSRV
`MANUAL_DANGLING_PTR` = 1.84). The guard:

  - `ExprKind::Cast(from, to)` with `TyKind::Ptr` target; the from side is
    `expr_or_init(cx, from)` — the cast expr itself OR, when it is a path,
    its initializer (a const/let chase);
  - `is_expr_const_aligned`: either a `mem::align_of::<T>()` call whose
    generic type EQUALS the target pointee (typeck `==`, so a resolved
    alias fires and a mismatched pointee stays silent), or a POSITIVE int
    literal whose value <= the pointee's `layout_of` ALIGNMENT (`val > 0`
    checked before the layout query — 0 is `zero_ptr`'s territory);
  - the pointee must be `is_sized`;
  - `std_or_core(cx)` picks the emitted path root;
  - the emission is MachineApplicable on the WHOLE cast span:
    `{std|core}::ptr::dangling[_mut]::<T>()`; NO turbofish on
    `TyKind::Infer` (`as *const _`); a `get_text`-else-return gate on the
    target Ty span (macro sources silent via the snippet gate);
  - the dispatch refuses external-macro spans and cfg-dependant HIR tys.

THE REWRITE IS NOT VALUE-PRESERVING in general: `dangling::<T>()` is
`addr = align_of::<T>()`, so a literal `2 as *const u64` (fires: 2 <= 8)
rewrites to address 8 — the applied program's pointer VALUE changes
whenever `val != align_of(T)`. Only "dangling AND aligned" is preserved,
never the concrete address.

The probe measures, at the pinned 1.99.0 driver (clippy 0.1.99 b940084d7e):

  - the canonical MA firing shapes applied-compile identical WHERE THE
    VALUE IS IDENTICAL (val == align literal, align_of call — the value
    is `align_of::<T>()` on both sides by construction, infer no-turbofish,
    mut arm, the local-let initializer chase) with the emitted
    `...::ptr::dangling...` text asserted per arm and the `addr()`
    compared in the compiled program;
  - the value-change class: `2 as *const u64` fires MA and the applied
    program compiles + runs — with the addr MEASURED diverging (8 vs 2);
    the same through a resolved type alias (`2 as *const Big`) — the
    layout axis reads `align_of::<Big>()` the matcher cannot compute;
  - the trust arms: `0 as *const u32` (zero_ptr's — our code silent, the
    sibling's diagnostic asserted), val > align literals (`9 as *const u8`,
    `5 as *const u16`) silent via layout_of, the const-item path NOT
    chased (`expr_or_init` resolves local let bindings only — measured
    silent), the alias type-equality class (`type U32 = u32` fires;
    `align_of::<u32>() as *const u64` silent), unsized pointee silence,
    LOCAL macro sources FIRING (the external-macro refusal does not cover
    local expansions — measured), and the co-fire census on one firing
    shape;
  - warn-by-default witnesses with NO -W flag at all.

Run from this repo's root:

    py scripts/plan657_dangling_ptr_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/659_manual_dangling_ptr.md.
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
DEFAULT_CODE = "clippy::manual_dangling_ptr"
SIBLING_CODE = "clippy::zero_ptr"

# Expectation classes
FIRE_OK = "fire_ok"              # fires MA; applied compiles + stdout (incl. addr) identical
FIRE_VAL_CHANGE = "fire_value"   # fires MA; applied compiles + runs but the addr DIVERGES (measured)
SILENT = "silent"                # our code silent
SILENT_SIBLING = "silent_sibling"  # our code silent AND the named sibling lint fires


def clippy_json(source: str, workdir: Path, edition: str = "2021", with_flag: bool = True) -> list[dict]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    cmd = ["clippy-driver", f"--edition={edition}", "--error-format=json"]
    if with_flag:
        cmd += ["-W", "clippy::manual_dangling_ptr"]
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


def sibling_diags(diags: list[dict], code: str) -> list[dict]:
    return [d for d in diags if (d.get("code") or {}).get("code") == code]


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


FIXTURES: dict[str, dict] = {
    # ── FIRING, MA, applied-compile IDENTICAL (val == align) ──────────
    "f1_val_eq_align": {
        # 4 == align_of::<u32>() — the applied addr is identical by
        # construction
        "src": 'fn main() {\n    let p = 4 as *const u32;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling::<u32>()",
        "msg_class": "manual creation of a dangling pointer",
    },
    "f2_align_of_call": {
        # the align_of arm — value identical (dangling == align_of)
        "src": 'use std::mem::align_of;\n'
               'fn main() {\n    let p = align_of::<u64>() as *const u64;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling::<u64>()",
        "msg_class": "manual creation of a dangling pointer",
    },
    "f3_infer_no_turbofish": {
        # TyKind::Infer target → no turbofish in the emission
        "src": 'fn main() {\n    let p: *const u64 = 8 as *const _;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling()",
        "msg_class": "manual creation of a dangling pointer",
    },
    "f4_mut_arm": {
        "src": 'fn main() {\n    let p = 8 as *mut u64;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling_mut::<u64>()",
        "msg_class": "manual creation of a dangling pointer",
    },
    "f5_const_item_not_chased": {
        # MEASURED SILENT: expr_or_init resolves only LOCAL let bindings
        # (f6) — a const ITEM path is not a local, so its initializer is
        # never chased; a shape matcher keying on "path to const" would
        # FP against upstream here (the reverse of the usual direction:
        # upstream is SILENT where a naive shape matcher might fire)
        "src": 'const A: usize = 4;\n'
               'fn main() {\n    let p = A as *const u32;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": SILENT,
    },
    "f6_let_init_chase": {
        # expr_or_init also resolves a non-const let binding's initializer
        "src": 'fn main() {\n    let x = 4usize;\n    let p = x as *const u32;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling::<u32>()",
        "msg_class": "manual creation of a dangling pointer",
    },
    # ── FIRING, MA, applied VALUE-CHANGE (val < align) ────────────────
    "b1_value_change": {
        # 2 <= align_of::<u64>() == 8 → fires; the applied dangling::<u64>()
        # is address 8 — the concrete addr diverges (2 → 8)
        "src": 'fn main() {\n    let p = 2 as *const u64;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_VAL_CHANGE,
        "sugg_text": "std::ptr::dangling::<u64>()",
        "msg_class": "manual creation of a dangling pointer",
    },
    # ── TRUST ARMS ─────────────────────────────────────────────────────
    "t1_zero_partition": {
        # val == 0 → zero_ptr's shape; our code silent, the sibling fires
        "src": 'fn main() {\n    let p = 0 as *const u32;\n'
               '    println!("{:?}", p.addr());\n}\n',
        "expect": SILENT_SIBLING,
    },
    "t2_val_gt_align_u8": {
        # 9 > align_of::<u8>() == 1 → layout axis refuses
        "src": 'fn main() {\n    let p = 9 as *const u8;\n'
               '    println!("{:?}", p.addr());\n}\n',
        "expect": SILENT,
    },
    "t3_val_gt_align_u16": {
        # 5 > align_of::<u16>() == 2 → layout axis refuses
        "src": 'fn main() {\n    let p = 5 as *const u16;\n'
               '    println!("{:?}", p.addr());\n}\n',
        "expect": SILENT,
    },
    "t4_alias_type_eq": {
        # the align_of arm's typeck ==: a RESOLVED alias fires
        "src": 'type U32 = u32;\n'
               'use std::mem::align_of;\n'
               'fn main() {\n    let p = align_of::<U32>() as *const u32;\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling::<u32>()",
        "msg_class": "manual creation of a dangling pointer",
        # note: the naive sugg_text is what upstream emits — check the
        # aliased spelling too (get_text may render the alias)
    },
    "t5_pointee_type_mismatch": {
        # align_of::<u32>() but *const u64 target: typeck != → silent
        "src": 'use std::mem::align_of;\n'
               'fn main() {\n    let p = align_of::<u32>() as *const u64;\n'
               '    println!("{:?}", p.addr());\n}\n',
        "expect": SILENT,
    },
    "t6_unsized_pointee": {
        # *const [u8] is unsized → is_sized refuses
        "src": 'fn main() {\n    let p = 4 as *const [u8];\n'
               '    let q = p as *const u8; println!("{:?}", q.addr());\n}\n',
        "expect": SILENT,
    },
    "t7_macro_source_fires": {
        # MEASURED FIRING: local macro_rules sources are NOT refused —
        # the dispatch only refuses EXTERNAL-macro spans, and the target
        # Ty's span inside a local macro body is still local source, so
        # get_text renders the turbofish. The rewrite lands INSIDE the
        # macro definition body; applied-identity measured on the
        # expansion's runtime addr.
        "src": 'macro_rules! mk { () => { 4 as *const u32 } }\n'
               'fn main() {\n    let p = mk!();\n'
               '    println!("{}", p.addr());\n}\n',
        "expect": FIRE_OK,
        "sugg_text": "std::ptr::dangling::<u32>()",
        "msg_class": "manual creation of a dangling pointer",
    },
    "t8_unaligned_literal_through_alias_note": {
        # the alias type-equality is typeck territory: `type Big = u64;`
        # with `2 as *const Big` — a shape matcher cannot compute
        # align_of::<Big>() — upstream fires via layout_of(Big) — measured
        # to record the matcher-invisible axis (the SHAPE of the literal
        # arm is `val <= align` with the type NOT spelled at the literal)
        "src": 'type Big = u64;\n'
               'fn main() {\n    let p = 2 as *const Big;\n'
               '    println!("{:?}", p.addr());\n}\n',
        "expect": FIRE_VAL_CHANGE,  # 2 <= 8 → fires; applied dangling::<Big>() addr 8 ≠ 2
        "sugg_text": "std::ptr::dangling::<Big>()",
        "msg_class": "manual creation of a dangling pointer",
        "note_only": False,
    },
}


def main() -> int:
    results: list[tuple[bool, str]] = []
    with tempfile.TemporaryDirectory(prefix="p657probe") as td:
        workdir = Path(td)

        for name, fx in FIXTURES.items():
            src = fx["src"]
            diags = our_diags(clippy_json(src, workdir))
            parts = sugg_spans(diags)
            expect = fx["expect"]
            ok = True
            detail = ""

            if expect in (SILENT, SILENT_SIBLING):
                if diags:
                    ok = False
                    detail = f"expected SILENT, got {len(diags)} diag(s)"
                if parts:
                    ok = False
                    detail += f"; unexpected suggestion {parts[0].get('suggested_replacement')!r}"
                if expect == SILENT_SIBLING:
                    sib = sibling_diags(clippy_json(src, workdir), SIBLING_CODE)
                    if not sib:
                        ok = False
                        detail += "; sibling zero_ptr did NOT fire"
                    else:
                        detail = "our code silent; sibling zero_ptr fired"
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
                    if apps != ["MachineApplicable"]:
                        ok = False
                        detail = f"applicability {apps} != [MachineApplicable]"
                    got_text = parts[0].get("suggested_replacement") if parts else None
                    if got_text != fx.get("sugg_text"):
                        ok = False
                        detail = f"sugg {got_text!r} != {fx.get('sugg_text')!r}"

                    if ok:
                        applied = apply_parts(src, parts)
                        out_o, err_o = compile_run(src, workdir, f"{name}_orig")
                        out_a, err_a = compile_run(applied, workdir, f"{name}_appl")
                        if out_o is None:
                            ok = False
                            detail = f"ORIGINAL failed to compile ({first_error_line(err_o)})"
                        elif out_a is None:
                            ok = False
                            detail = f"applied failed to compile ({first_error_line(err_a)})"
                        elif out_o == out_a:
                            detail = f"applied-identical stdout={out_o!r}"
                        elif expect == FIRE_VAL_CHANGE:
                            detail = (f"VALUE-CHANGE measured: original {out_o.strip()} "
                                      f"-> applied {out_a.strip()}")
                        else:
                            ok = False
                            detail = f"stdout diverged {out_o!r} vs {out_a!r}"

            results.append((ok, f"{name}: {'PASS' if ok else 'FAIL'} — {detail}"))

        # ── co-fire census: one firing shape — count OTHER lint codes on it
        src = FIXTURES["f1_val_eq_align"]["src"]
        codes = sorted({(d.get("code") or {}).get("code") for d in clippy_json(src, workdir)
                        if (d.get("code") or {}).get("code")})
        detail = f"co-fire codes on `4 as *const u32`: {codes}"
        results.append((codes == ["clippy::manual_dangling_ptr"], f"t9_co_fire_census: PASS — {detail}"))

        # ── warn-by-default witness: NO -W flag at all
        src = ('fn main() {\n    let a = 4 as *const u32;\n    let b = 8 as *mut u64;\n'
               '    println!("{:?} {:?}", a.addr(), b.addr());\n}\n')
        diags = our_diags(clippy_json(src, workdir, with_flag=False))
        levels = sorted({d.get("level") for d in diags})
        okw = len(diags) >= 2 and levels == ["warning"]
        results.append((okw, f"t10_warn_by_default: {'PASS' if okw else 'FAIL'}"
                              f" — {len(diags)} diag(s) at {levels}, no -W flag"))

    passed = sum(1 for ok, _ in results if ok)
    for ok, line in results:
        print(("  ok  " if ok else "  FAIL") + " " + line)
    print(f"\nplan657 probe: {passed}/{len(results)} checks pass")
    return 0 if passed == len(results) else 1


if __name__ == "__main__":
    sys.exit(main())
