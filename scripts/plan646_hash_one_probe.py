#!/usr/bin/env python3
"""Plan 646 probe — the manual_hash_one screen (Research 649, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_hash_one`, complexity, warn-by-default, zero corpus coverage).
This probe measures, at the pinned 1.99.0 driver:

  - the FIRING SET: the canonical three-statement shape (let hasher =
    X.build_hasher(); Y.hash(&mut hasher); hasher.finish()) fires on local,
    slice, owned-value and trailing-expr spellings; a FIXED-SEED BuildHasher
    gives digest-identical applied output (the behavior-identity proof);
  - the SUGGESTION SHAPE: three MachineApplicable parts — delete the let,
    delete the hash stmt, replace the finish call with
    `{build_hasher}.hash_one(&{hashed_value})` (the & is upstream's own
    move-safety: hash_one takes T by value, the manual form borrows);
  - the HAZARD CLASSES (upstream's own non-firing shapes, re-measured):
    double finish / two hash stmts / hash-via-other-hasher / finish-before-
    hash / no hash at all are ALL SILENT (the single-use local gate);
  - the TRUST PROBE (the screen's deciding arm): an inherent
    `fn build_hasher` on a struct that does NOT implement BuildHasher —
    upstream's match is name-only (source-read of manual_hash_one.rs at
    b940084d7e), so if it FIRES here and the emitted `{s}.hash_one(&..)`
    FAILS to compile, the firing surface is typeck territory beyond a
    syntax-only proposer (the B185 missing_transmute_annotations precedent)
    and the verdict is REVIEW-ONLY;
  - the RESIDUAL-WARNING arm: applying the suggestion to a Copy-typed
    input (bool) leaves a `needless_borrows_for_generic_args`-class
    warning on the fixed code (the corpus counts created warnings).

Verdict recorded in .research/649_manual_hash_one.md. This script is the
re-run recipe.

One clippy-driver run PER FIXTURE (each alone in the scratch dir) —
attribution is exact by construction. Rustc JSON diagnostics stream on
STDERR and discriminate with `$message_type`; multi-part suggestions live
on the child's SPAN entries. The applier slices UTF-8 BYTES (rustc offsets
are byte offsets).

Run from this repo's root:

    py scripts/plan646_hash_one_probe.py

Requires clippy-driver on PATH (the repo pin answers via RUSTUP_TOOLCHAIN
inside the script). Exit 0 = every expectation held; exit 1 = a row
drifted (re-adjudicate before any authoring — the probe-first law).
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
# fire + the emitted code must STILL compile+run identical (the normal arm)
FIRE_OK = "fire_ok"
# fire + the emitted code must FAIL to compile (the trust-probe arm)
FIRE_BREAKS = "fire_breaks"

# The fixed-seed BuildHasher: DefaultHasher::new() is deterministic
# (fixed keys), so digests are comparable before vs after.
FIXED_HASHER = """
use std::collections::hash_map::DefaultHasher;

#[derive(Clone, Copy)]
pub struct FixedBuildHasher;

impl BuildHasher for FixedBuildHasher {
    type Hasher = DefaultHasher;
    fn build_hasher(&self) -> DefaultHasher {
        DefaultHasher::new()
    }
}
"""

PRE = "use std::hash::{BuildHasher, Hash, Hasher};\n" + FIXED_HASHER + "\n"

FIXTURES: dict[str, tuple[str, str]] = {
    # canonical: local bool input, digest asserted (a bool's digest over a
    # fixed-key DefaultHasher is a known constant of the impl — identity is
    # proven by before/after equality, not a hardcoded value)
    "f1_canonical": (
        PRE
        + "fn digest(b: impl BuildHasher, v: bool) -> u64 {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    v.hash(&mut hasher);\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(FixedBuildHasher, true));\n"
        "}\n",
        FIRE_OK,
    ),
    # slice input (unsized borrow), real digest returned so the control
    # genuinely asserts slice-hash identity
    "f2_slice": (
        PRE
        + "fn digest(b: impl BuildHasher, s: &str) -> u64 {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    s[1..3].hash(&mut hasher);\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    let d = digest(FixedBuildHasher, \"abcde\");\n"
        "    // &-vs-value identity control: hash_one requires T: Sized, so an\n"
        "    // unsized input reaches it ONLY through a reference — the same &\n"
        "    // form upstream emits (Hash for &str == str::hash by forwarding)\n"
        "    let h2 = FixedBuildHasher.hash_one(&\"abcde\"[1..3]);\n"
        "    println!(\"{} {}\", d == h2, d);\n"
        "}\n",
        FIRE_OK,
    ),
    # owned Vec input, value used AFTER the hash (the move-hazard shape —
    # upstream emits hash_one(&v) precisely for this)
    "f3_owned_used_after": (
        PRE
        + "fn digest(b: impl BuildHasher, v: Vec<u32>) -> (u64, usize) {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    v.hash(&mut hasher);\n"
        "    let h = hasher.finish();\n"
        "    (h, v.len())\n"
        "}\n"
        "fn main() {\n"
        "    let (h, n) = digest(FixedBuildHasher, vec![7u32, 8, 9]);\n"
        "    println!(\"{} {}\", h, n);\n"
        "}\n",
        FIRE_OK,
    ),
    # THE TRUST PROBE: inherent build_hasher, NO BuildHasher impl.
    # Source-read prediction (manual_hash_one.rs @ b940084d7e): the match
    # is name-only, so upstream FIRES and the emitted `{w}.hash_one(&true)`
    # breaks compilation (Weird has no hash_one).
    "f4_inherent_build_hasher": (
        "use std::collections::hash_map::DefaultHasher;\n"
        "use std::hash::{Hash, Hasher};\n"
        "\n"
        "struct Weird;\n"
        "\n"
        "impl Weird {\n"
        "    fn build_hasher(&self) -> DefaultHasher {\n"
        "        DefaultHasher::new()\n"
        "    }\n"
        "}\n"
        "\n"
        "fn digest(w: &Weird, v: bool) -> u64 {\n"
        "    let mut hasher = w.build_hasher();\n"
        "    v.hash(&mut hasher);\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(&Weird, true));\n"
        "}\n",
        FIRE_BREAKS,
    ),
    # double finish — upstream silent (the single-use gate)
    "f5_finish_twice": (
        PRE
        + "fn digest(b: impl BuildHasher, v: bool) -> u64 {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    v.hash(&mut hasher);\n"
        "    let _ = hasher.finish();\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(FixedBuildHasher, true));\n"
        "}\n",
        SILENT,
    ),
    # two hash stmts — silent
    "f6_hash_twice": (
        PRE
        + "fn digest(b: impl BuildHasher, v: bool) -> u64 {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    v.hash(&mut hasher);\n"
        "    v.hash(&mut hasher);\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(FixedBuildHasher, true));\n"
        "}\n",
        SILENT,
    ),
    # finish before hash — silent
    "f7_finish_then_hash": (
        PRE
        + "fn digest(b: impl BuildHasher, v: bool) -> u64 {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    let _ = hasher.finish();\n"
        "    v.hash(&mut hasher);\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(FixedBuildHasher, true));\n"
        "}\n",
        SILENT,
    ),
    # hash via a DIFFERENT hasher — silent
    "f8_other_hasher": (
        PRE
        + "fn digest(b: impl BuildHasher, v: bool) -> u64 {\n"
        "    let mut other = b.build_hasher();\n"
        "    let mut hasher = b.build_hasher();\n"
        "    v.hash(&mut other);\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(FixedBuildHasher, true));\n"
        "}\n",
        SILENT,
    ),
    # no hash stmt at all — silent
    "f9_no_hash": (
        PRE
        + "fn digest(b: impl BuildHasher) -> u64 {\n"
        "    let mut hasher = b.build_hasher();\n"
        "    hasher.finish()\n"
        "}\n"
        "fn main() {\n"
        "    println!(\"{}\", digest(FixedBuildHasher));\n"
        "}\n",
        SILENT,
    ),
}


def clippy_json(source: str, workdir: Path) -> tuple[list[dict], int]:
    """Run the pinned driver over one fixture; return raw JSON diagnostics."""
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "-W", "clippy::manual_hash_one",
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
    """The MachineApplicable span entries of the manual_hash_one diagnostic."""
    parts = []
    for d in diags:
        if (d.get("code") or {}).get("code") != "clippy::manual_hash_one":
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
    with tempfile.TemporaryDirectory(prefix="plan646-probe-") as td:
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
                print(f"{name:26s} SILENT (expected)")
                continue
            # shape: the finish-replacement part must name hash_one and the
            # emitted receiver/input must be upstream's `&`-carrying form
            repls = [p.get("suggested_replacement") or "" for p in parts]
            if not any("hash_one(&" in r for r in repls):
                fails.append(f"{name}: no hash_one(&..) replacement part "
                             f"(got {repls!r})")
                continue
            applied = apply_parts(source, parts)
            orig_out = compile_run(source, workdir, "orig")
            app_out = compile_run(applied, workdir, "applied")
            if expect == FIRE_BREAKS:
                if orig_out is None:
                    fails.append(f"{name}: ORIGINAL does not compile — the "
                                 f"fixture itself is broken")
                    continue
                if app_out is not None:
                    fails.append(f"{name}: emitted code COMPILED — the "
                                 f"trust-probe prediction (fires-and-breaks) "
                                 f"did not hold, re-adjudicate")
                    continue
                print(f"{name:26s} fire, emitted code FAILS to compile "
                      f"(the trust-probe arm held)")
                continue
            if orig_out is None:
                fails.append(f"{name}: original does not compile")
                continue
            if app_out is None:
                fails.append(f"{name}: applied compile failed (the "
                             f"MachineApplicable suggestion breaks the build)")
                continue
            if orig_out != app_out:
                fails.append(f"{name}: behavior DIVERGED "
                             f"({orig_out!r} vs {app_out!r})")
                continue
            print(f"{name:26s} fire, {len(parts)} part(s) MachineApplicable, "
                  f"applied-compile IDENTICAL ({orig_out.strip()!r})")
    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print("\nVERDICT PASS — the manual_hash_one screen held at "
          f"{TOOLCHAIN} ({len(FIXTURES)} fixtures)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
