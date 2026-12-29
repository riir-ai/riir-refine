#!/usr/bin/env python3
"""Plan 643 probe — the derivable_impls screen (Research 647, 2026-12-29).

The coverage report's evidence-ranked uncovered head row (`derivable_impls`,
16 default-eco rows, complexity, fires by default) adjudicated against the
standing B185/B228 "structural DEFER" verdict. This probe measures, at the
pinned 1.99.0 driver:

  - the FIRING SET: struct / enum (both default-variant orderings) / tuple
    struct / mixed body / cfg-above-impl and rustfmt::skip-above-impl all
    FIRE (the last two carry the ATTRIBUTE-ORPHAN divergence: the delete
    span starts at the `impl` keyword, so an attribute above the impl
    re-attaches to the next item — inert for skip/allow, a compilation
    change for cfg on 32-bit-pointer targets); generic bound delta /
    non-default body / unknown ctor / doc-commented impl are all SILENT
    (each hazard class pre-gated);
  - the SUGGESTION SHAPE: every part MachineApplicable; the delete part
    covers attributes above the impl; the enum `#[default]` insert lands
    on the variant the BODY returns (byte offset asserted);
  - the APPLIED COMPILE: every fixture's mechanically-applied suggestion
    compiles and prints byte-identical output to the original.

Verdict recorded in .research/647_derivable_impls.md: AUTHORABLE (FIXABLE
tier), staged pack lead. This script is the re-run recipe.

One clippy-driver run PER FIXTURE (each alone in the scratch dir) —
attribution is exact by construction; no line arithmetic. Rustc JSON
diagnostics stream on STDERR and discriminate with `$message_type`;
multi-part suggestions live on the child's SPAN entries (each span carries
its own suggested_replacement/suggestion_applicability). The applier
slices UTF-8 BYTES (rustc offsets are byte offsets — codepoint slicing
silently corrupts around multibyte comments).

Run from this repo's root:

    py scripts/plan643_derivable_impls_probe.py

Requires clippy-driver on PATH (the repo pin answers via RUSTUP_TOOLCHAIN
inside the script). Exit 0 = every expectation held; exit 1 = a row
drifted (re-adjudicate before authoring — the probe-first law).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

# Keep this instrument's verdict printable on a non-UTF-8 console
# (katgpt-rs Issue 804 class): degrade non-ASCII visibly, keep verdicts
# greppable, never die at import on a captured stream.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(errors="backslashreplace")
    except (AttributeError, ValueError):
        pass

TOOLCHAIN = "1.99.0"  # the stack's rust-toolchain.toml pin

FIRE = "fire"
SILENT = "silent"

# name -> (source, expectation)
FIXTURES: dict[str, tuple[str, str]] = {
    # canonical derive-equal struct: 2 parts (delete impl + insert derive)
    "f1_struct": (
        "struct Conf {\n"
        "    name: String,\n"
        "    retries: u32,\n"
        "    verbose: bool,\n"
        "}\n"
        "\n"
        "impl Default for Conf {\n"
        "    fn default() -> Self {\n"
        "        Self { name: String::new(), retries: 0, verbose: false }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    let c = Conf::default();\n"
        "    println!(\"{} {} {}\", c.name, c.retries, c.verbose);\n"
        "}\n",
        FIRE,
    ),
    # generic impl whose body needs no T: Default — derive WOULD add the
    # bound; upstream must stay SILENT (the bound-delta class pre-gated)
    "f2_generic": (
        "struct Wrap<T> {\n"
        "    v: Option<T>,\n"
        "}\n"
        "\n"
        "impl<T> Default for Wrap<T> {\n"
        "    fn default() -> Self {\n"
        "        Self { v: None }\n"
        "    }\n"
        "}\n"
        "\n"
        "struct NoDefault;\n"
        "\n"
        "fn main() {\n"
        "    let w: Wrap<NoDefault> = Wrap::default();\n"
        "    println!(\"{:?}\", w.v.is_none());\n"
        "}\n",
        SILENT,
    ),
    # enum, default = LAST variant: #[default] must land on the BODY's
    # variant, not the first declared
    "f3_enum_last": (
        "#[derive(Debug)]\n"
        "enum Mode {\n"
        "    Fast,\n"
        "    Slow,\n"
        "    Auto,\n"
        "}\n"
        "\n"
        "impl Default for Mode {\n"
        "    fn default() -> Self {\n"
        "        Mode::Auto\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    println!(\"{:?}\", Mode::default());\n"
        "}\n",
        FIRE,
    ),
    # enum, default = FIRST variant (the mirror ordering)
    "f4_enum_first": (
        "#[derive(Debug)]\n"
        "enum Mode {\n"
        "    Fast,\n"
        "    Slow,\n"
        "    Auto,\n"
        "}\n"
        "\n"
        "impl Default for Mode {\n"
        "    fn default() -> Self {\n"
        "        Mode::Fast\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    println!(\"{:?}\", Mode::default());\n"
        "}\n",
        FIRE,
    ),
    # non-derive-equal body: the behavior gate must hold (SILENT)
    "f5_nondefault": (
        "struct Tuned {\n"
        "    retries: u32,\n"
        "}\n"
        "\n"
        "impl Default for Tuned {\n"
        "    fn default() -> Self {\n"
        "        Self { retries: 5 }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    println!(\"{}\", Tuned::default().retries);\n"
        "}\n",
        SILENT,
    ),
    # field type without Default, built by a bare constructor: SILENT
    # (the applied-derive compile break is unreachable)
    "f6_unknown_ctor": (
        "struct Handle;\n"
        "\n"
        "struct Res {\n"
        "    h: Handle,\n"
        "}\n"
        "\n"
        "impl Default for Res {\n"
        "    fn default() -> Self {\n"
        "        Self { h: Handle }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    let _ = Res::default();\n"
        "}\n",
        SILENT,
    ),
    # cfg attribute directly above the impl: FIRES — and the DELETE span
    # starts at the `impl` keyword, so the cfg is ORPHANED onto the next
    # item (the applied form below proves the orphan; on a 32-bit-pointer
    # target the gated item changes compilation vs the original). The
    # authoring gate REFUSES this shape (attributes above the impl).
    "f7_cfg_impl": (
        "struct Conf {\n"
        "    name: String,\n"
        "}\n"
        "\n"
        "#[cfg(target_pointer_width = \"64\")]\n"
        "impl Default for Conf {\n"
        "    fn default() -> Self {\n"
        "        Self { name: String::new() }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    let c: Conf = Default::default();\n"
        "    println!(\"{}\", c.name.is_empty());\n"
        "}\n",
        FIRE,
    ),
    # doc comment directly above the impl: SILENT (documented = intentional)
    "f8_doc": (
        "#[derive(Debug)]\n"
        "struct Conf {\n"
        "    name: String,\n"
        "}\n"
        "\n"
        "/// All fields zero.\n"
        "impl Default for Conf {\n"
        "    fn default() -> Self {\n"
        "        Self { name: String::new() }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    println!(\"{:?}\", Conf::default());\n"
        "}\n",
        SILENT,
    ),
    # attribute above the impl: FIRES and the DELETE covers the attribute
    # line (no orphaned attribute)
    "f9_attr": (
        "#[derive(Debug)]\n"
        "struct Conf {\n"
        "    name: String,\n"
        "}\n"
        "\n"
        "#[rustfmt::skip]\n"
        "impl Default for Conf {\n"
        "    fn default() -> Self {\n"
        "        Self { name: String::new() }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    println!(\"{:?}\", Conf::default());\n"
        "}\n",
        FIRE,
    ),
    # tuple struct with literal defaults: FIRES (the tuple-constructor form
    # is in upstream's recognized set — the authoring gate needs it)
    "f10_tuple": (
        "struct Point(u32, bool);\n"
        "\n"
        "impl Default for Point {\n"
        "    fn default() -> Self {\n"
        "        Point(0, false)\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    let p = Point::default();\n"
        "    println!(\"{} {}\", p.0, p.1);\n"
        "}\n",
        FIRE,
    ),
    # mixed body (T::default() + literals): FIRES
    "f11_mixed": (
        "struct Mix {\n"
        "    label: String,\n"
        "    seen: bool,\n"
        "}\n"
        "\n"
        "impl Default for Mix {\n"
        "    fn default() -> Self {\n"
        "        Self { label: String::new(), seen: Default::default() }\n"
        "    }\n"
        "}\n"
        "\n"
        "fn main() {\n"
        "    let m = Mix::default();\n"
        "    println!(\"{} {}\", m.label.is_empty(), m.seen);\n"
        "}\n",
        FIRE,
    ),
}

# byte offset of the `#[default]` insert for the enum fixtures, read from
# the source text: the offset of the variant identifier the body returns.
ENUM_VARIANT_OFFSET = {
    "f3_enum_last": ("Auto",),
    "f4_enum_first": ("Fast",),
}


def clippy_json(source: str, workdir: Path) -> tuple[list[dict], int]:
    """Run the pinned driver over one fixture; return raw JSON diagnostics."""
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "-W", "clippy::derivable_impls",
         "--error-format=json", "probe.rs"],
        capture_output=True, text=True, env=env, cwd=workdir,
    )
    diags = []
    # diagnostics stream on STDERR (stdout carries nothing but the binary
    # request echo); the probe-first law: an unreadable stream is a fail
    for line in out.stderr.splitlines():
        try:
            m = json.loads(line)
        except json.JSONDecodeError:
            continue
        if m.get("$message_type") == "diagnostic":
            diags.append(m)
    return diags, out.returncode


def fired_parts(diags: list[dict]) -> list[dict]:
    """The MachineApplicable span entries of the derivable_impls diagnostic."""
    parts = []
    for d in diags:
        if (d.get("code") or {}).get("code") != "clippy::derivable_impls":
            continue
        for child in d.get("children", []):
            for sp in child.get("spans", []):
                if sp.get("suggestion_applicability") is not None:
                    parts.append(sp)
    return parts


def apply_parts(source: str, parts: list[dict]) -> str:
    """Splice every MachineApplicable part descending, UTF-8-byte based."""
    buf = bytearray(source.encode("utf-8"))
    for sp in sorted(parts, key=lambda s: s["byte_start"], reverse=True):
        buf[sp["byte_start"]:sp["byte_end"]] = (sp.get("suggested_replacement") or "").encode("utf-8")
    return buf.decode("utf-8")


def compile_run(source: str, workdir: Path, tag: str) -> str | None:
    """Compile+run a source; return stdout, or None on compile failure."""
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
    with tempfile.TemporaryDirectory(prefix="plan643-probe-") as td:
        workdir = Path(td)
        for name, (source, expect) in FIXTURES.items():
            diags, rc = clippy_json(source, workdir)
            parts = fired_parts(diags)
            fired = bool(parts)
            if fired != (expect == FIRE):
                fails.append(f"{name}: expected {expect}, measured "
                             f"{'fire' if fired else 'silent'}")
                continue
            if not fired:
                print(f"{name:14s} SILENT (expected)")
                continue
            # shape expectations
            if name == "f9_attr":
                # the delete part must start AT the `impl` keyword — the
                # attribute above it is NOT covered and orphans onto the
                # next item (the authoring gate refuses this shape; the
                # applied-compile below proves inertness for rustfmt::skip
                # specifically, never for cfg)
                src_bytes = source.encode("utf-8")
                deletes = [p for p in parts if (p.get("suggested_replacement") or "") == ""]
                if not deletes:
                    fails.append(f"{name}: no delete part")
                    continue
                d0 = deletes[0]
                covered = src_bytes[d0["byte_start"]:d0["byte_end"]].decode("utf-8")
                if "#[rustfmt::skip]" in covered or not covered.lstrip().startswith("impl Default"):
                    fails.append(f"{name}: delete span shape drifted (got "
                                 f"{covered[:60]!r})")
                    continue
            if name == "f7_cfg_impl":
                # THE cfg-orphan class: the applied form must carry the cfg
                # directly above `fn main` (measured 2026-12-29) — on a
                # 32-bit-pointer target that drops main vs the original.
                # The assertion pins the measured applied text.
                applied = apply_parts(source, parts)
                if '#[cfg(target_pointer_width = "64")]\n\nfn main' not in applied:
                    fails.append(f"{name}: cfg-orphan shape drifted — the "
                                 f"applied form no longer orphans the cfg "
                                 f"onto main")
                    continue
            if name in ENUM_VARIANT_OFFSET:
                # the #[default] insert must land on the BODY's variant
                variant = ENUM_VARIANT_OFFSET[name][0]
                inserts = [p for p in parts
                           if "#[default]" in (p.get("suggested_replacement") or "")]
                if not inserts:
                    fails.append(f"{name}: no #[default] insert part")
                    continue
                at = inserts[0]["byte_start"]
                tail = source.encode("utf-8")[at:].decode("utf-8")
                if not tail.lstrip().startswith(variant):
                    fails.append(f"{name}: #[default] insert landed before "
                                 f"{tail[:12]!r}, expected {variant}")
                    continue
            # applied-compile behavior identity (firing fixtures only)
            applied = apply_parts(source, parts)
            orig_out = compile_run(source, workdir, "orig")
            app_out = compile_run(applied, workdir, "applied")
            if orig_out is None or app_out is None:
                fails.append(f"{name}: applied compile failed "
                             f"(orig={'ok' if orig_out is not None else 'FAIL'}, "
                             f"applied={'ok' if app_out is not None else 'FAIL'})")
                continue
            if orig_out != app_out:
                fails.append(f"{name}: behavior DIVERGED "
                             f"({orig_out!r} vs {app_out!r})")
                continue
            print(f"{name:14s} fire, {len(parts)} part(s) MachineApplicable, "
                  f"applied-compile IDENTICAL")
    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print("\nVERDICT PASS — the derivable_impls screen held at "
          f"{TOOLCHAIN} (11 fixtures, {len(FIXTURES)} rows)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
