#!/usr/bin/env python3
"""Plan 654 probe — the manual_pattern_char_comparison screen (research 656, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_pattern_char_comparison`, style, warn-by-default, zero corpus
coverage, ZERO default-eco evidence rows). Source read at `b940084d7e`:
`clippy_lints/src/string_patterns.rs` — a STANDALONE top-level module
(version 1.81.0) shared with pedantic `single_char_pattern`. The guard:

  - the method call is in the PATTERN_METHODS table (22 str methods,
    the pattern arg found at its table position — splitn/rsplitn at 1),
  - the ADJUSTED receiver type is `&str` (`ty::Ref(_, ty, _)` with
    `ty.is_str()`) — a `String` receiver and ANY `Deref<Target=str>`
    receiver both reach it through auto-deref,
  - the pattern arg is a CLOSURE whose body is traversed:
      * `Eq` binary with one side the FIRST param binding and the other
        a char-typed (adjusted ty, non-macro-expansion, eager-eval) expr
        — its span collected;
      * `Or` descends;
      * a guard-free `matches!` root macro over the binding collects
        char-literal or-pattern spans;
      * ANY other shape BREAKS the traversal (silent).

The emission replaces the WHOLE closure span — a single char snippet
("consider using a `char`") or `[c1, c2, …]` ("consider using an array
of `char`") — MachineApplicable; more than one collected char span is
gated on MSRV `PATTERN_TRAIT_CHAR_ARRAY` = 1.58.0.

THE HEADLINE (research 574, re-measured at this pass): the rewrite
changes the concrete `Split` pattern parameter type from `{closure}` to
`[char; N]`, so DOWNSTREAM dispatch on that type can flip — an exact
impl for `Split<'_, [char; 2]>` wins over the blanket `impl<T> Trait
for &T` once the parameter becomes the array. The split OUTPUT is
identical; only the dispatch-visible identity moves. No receiver-shape
matcher can pre-gate this — it depends on impls the matcher cannot see.

The probe asserts:

  - the canonical firing shapes FIRE with a MachineApplicable
    whole-closure suggestion; the suggestion is applied MECHANICALLY
    (the diagnostic's suggested-replacement span spliced in) and the
    applied program compiles and is stdout-IDENTICAL to the original
    (split/contains/trim_end_matches 2-4 chars, the `matches!` arm,
    mixed Eq+`matches!`, single char, String receiver, the runtime-char
    right side — the char VAR passes `is_char` so the emitted snippet is
    the variable itself, and `split(x)` with x: char is valid+identical,
    splitn's positional pattern arg);
  - the research-574 dispatch flip REPRODUCES: fires + applied compiles
    + the split outputs identical + the `.class()` dispatch flips
    generic→array (the divergence class, named not repaired);
  - the TRUST ARMS stay SILENT upstream, with the naive-rewrite classes
    measured: `!=` and `&&` closures (naive array rewrite compiles and
    INVERTS), the inherent same-named `split` on a custom type (the
    typeck guard silent; the naive rewrite FAILS E0277 — the array does
    not implement the Fn bound), a guard-carrying `matches!` (naive
    rewrite drops the guard condition and diverges), a plain (non-macro)
    match (naive rewrite compiles and happens to be IDENTICAL — the
    lucky class, recorded as an FP-not-corruption note), a cast on the
    compared side (Break — the literal side must be char-typed), and a
    macro-wrapped call site (the from_expansion guard silent).

Run from this repo's root:

    py scripts/plan654_pattern_char_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/656_manual_pattern_char_comparison.md.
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
DEFAULT_CODE = "clippy::manual_pattern_char_comparison"

FIRE_OK = "fire_ok"              # fires MA; applied mechanically; stdout identical
FIRE_DIVERGE = "fire_diverge"    # fires MA; applied compiles; stdout FLIPS (dispatch)
SILENT = "silent"                # silent upstream
SILENT_DIVERGE = "silent_diverge"  # silent; naive rewrite compiles + output flips
SILENT_BREAK = "silent_break"    # silent; naive rewrite fails to compile
SILENT_LUCKY = "silent_lucky"    # silent; naive rewrite compiles + happens identical


def clippy_json(source: str, workdir: Path) -> list[dict]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "--error-format=json", "probe.rs"],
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


def fired(diags: list[dict]) -> dict | None:
    for d in diags:
        if (d.get("code") or {}).get("code") == DEFAULT_CODE:
            return d
    return None


def apply_suggestion(diags: list[dict], source: str) -> str | None:
    """Splice EVERY diagnostic's suggested replacement (descending BYTE
    offsets across diagnostics).

    The JSON offsets are UTF-8 byte offsets; the buffer must be spliced in
    bytes or any multi-byte char before the span misaligns the cut (the
    é fixture caught the char-indexed first draft).
    """
    edits = []
    for diag in diags:
        for child in diag.get("children", []):
            for sp in child.get("spans", []):
                repl = sp.get("suggested_replacement")
                if repl is not None and sp.get("byte_start") is not None:
                    edits.append((sp["byte_start"], sp["byte_end"], repl))
    if not edits:
        return None
    data = bytearray(source.encode("utf-8"))
    for start, end, repl in sorted(edits, key=lambda e: e[0], reverse=True):
        data[start:end] = repl.encode("utf-8")
    return data.decode("utf-8")


def applicability(diag: dict) -> str | None:
    for child in diag.get("children", []):
        for sp in child.get("spans", []):
            if sp.get("suggested_replacement") is not None:
                return sp.get("suggestion_applicability")
    return None


def compile_run(source: str, workdir: Path, tag: str) -> tuple[str | None, str]:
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


SPLIT_DEFS = (
    "fn split_out(s: &str) -> Vec<String> {\n"
    "    s.split(|c| c == ',' || c == ';').map(|p| p.to_string()).collect()\n"
    "}\n"
)

FIXTURES: dict[str, dict] = {
    # ── FIRING: MA whole-closure suggestion; applied identical ──
    # f1: the canonical two-char split closure -> [',', ';'].
    "f1_split_two_char": {
        "src": (
            SPLIT_DEFS
            + "fn main() { println!(\"{:?}\", split_out(\"a,b;c\")); }\n"
        ),
        "expect": FIRE_OK,
    },
    # f2: contains with a two-char closure -> ['a', 'e'].
    "f2_contains_two_char": {
        "src": (
            "fn main() {\n"
            "    let s = \"hello area\";\n"
            "    let hit = s.contains(|c| c == 'a' || c == 'e');\n"
            "    println!(\"{}\", hit);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f3: the `matches!` arm inside the closure (guard-free root macro,
    # char-lit or-patterns) -> ['a', 'b'].
    "f3_matches_arm": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"aXb\".split(|c| matches!(c, 'a' | 'b')).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f4: the single-char closure -> ONE collected span -> the plain char
    # emission (\"consider using a `char`\"), MSRV-independent.
    "f4_single_char": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b\".split(|c| c == ',').collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f5: the upstream doc example — trim_end_matches with FOUR collected
    # spans -> ['.', ',', '!', '?'].
    "f5_trim_end_four": {
        "src": (
            "fn main() {\n"
            "    let t = \"Hello World!\".trim_end_matches(|c| c == '.' || c == ',' || c == '!' || c == '?');\n"
            "    println!(\"{}\", t);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f6: the MIXED traversal — an Eq arm and a `matches!` arm joined by
    # `Or` both collect -> ['a', 'b'].
    "f6_mixed_eq_matches": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"aXb\".split(|c| c == 'a' || matches!(c, 'b')).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f7: the STRING receiver — auto-deref lands the adjusted type on
    # `&str`, so the guard fires on String too. Single char.
    "f7_string_receiver": {
        "src": (
            "fn main() {\n"
            "    let s = String::from(\"a,b\");\n"
            "    let v: Vec<&str> = s.split(|c| c == ',').collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f8: the runtime-char right side — `is_char` is a TYPECK check, so a
    # char VARIABLE passes; the emitted snippet is the variable itself and
    # `split(x)` with x: char compiles identical.
    "f8_runtime_char_side": {
        "src": (
            "fn main() {\n"
            "    let x = ',';\n"
            "    let v: Vec<&str> = \"a,b\".split(|c| c == x).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # f9: splitn's pattern arg sits at TABLE POSITION 1 (`args.get(pos)`);
    # the same closure there fires the same way.
    "f9_splitn_pos_arg": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b;c\".splitn(2, |c| c == ',' || c == ';').collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": FIRE_OK,
    },
    # ── THE HEADLINE DIVERGENCE (research 574, re-measured) ──
    # d1: a Deref<Target=str> receiver + DOWNSTREAM dispatch on the
    # concrete Split parameter. The closure param makes `Split<'_,
    # {closure}>`; the array param makes `Split<'_, [char; 2]>` — the
    # exact impl now wins over the borrowed blanket impl. Split output
    # identical; `.class()` flips generic -> array.
    "d1_split_dispatch_flip": {
        "src": (
            "struct Custom(String);\n"
            "impl std::ops::Deref for Custom {\n"
            "    type Target = str;\n"
            "    fn deref(&self) -> &str { &self.0 }\n"
            "}\n"
            "trait Class { fn class(self) -> &'static str; }\n"
            "impl<T> Class for &T { fn class(self) -> &'static str { \"generic\" } }\n"
            "impl Class for std::str::Split<'_, [char; 2]> {\n"
            "    fn class(self) -> &'static str { \"array\" }\n"
            "}\n"
            "fn main() {\n"
            "    let text = String::from(\"é,a;b\");\n"
            "    let custom = Custom(text.clone());\n"
            "    println!(\"{:?}\", text.split(|c| c == ',' || c == ';').collect::<Vec<_>>());\n"
            "    println!(\"{:?}\", custom.split(|c| c == ',' || c == ';').collect::<Vec<_>>());\n"
            "    println!(\"{}\", text.split(|c| c == ',' || c == ';').class());\n"
            "    println!(\"{}\", custom.split(|c| c == ',' || c == ';').class());\n"
            "}\n"
        ),
        "expect": FIRE_DIVERGE,
        "before": ["[\"é\", \"a\", \"b\"]", "[\"é\", \"a\", \"b\"]", "generic", "generic"],
        "after": ["[\"é\", \"a\", \"b\"]", "[\"é\", \"a\", \"b\"]", "array", "array"],
    },
    # ── SILENT TRUST ARMS (the traversal Breaks / the guard refuses) ──
    # t1: `!=` — Ne falls through the Eq arm and the Or arm to `_ =>
    # Break`. A naive char-array rewrite compiles and INVERTS the set.
    "t1_ne_closure": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b\".split(|c| c != ',').collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": SILENT,
        "naive": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b\".split([',']).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "naive_expect": SILENT_DIVERGE,
    },
    # t2: `&&` — not an Or chain; Breaks. The naive rewrite compiles and
    # diverges (never-true closure -> no split at all).
    "t2_and_chain": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b\".split(|c| c == ',' && c == ';').collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": SILENT,
        "naive": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b\".split([',', ';']).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "naive_expect": SILENT_DIVERGE,
    },
    # t3: an INHERENT same-named `split` on a custom type — the method is
    # the type's own, so the adjusted receiver is `&Custom`, not `&str`:
    # the typeck guard refuses. The naive rewrite FAILS the Fn bound.
    "t3_inherent_split": {
        "src": (
            "struct Custom(Vec<String>);\n"
            "impl Custom {\n"
            "    fn split<F: Fn(char) -> bool>(&self, f: F) -> Vec<String> {\n"
            "        self.0.iter().filter(|p| p.chars().any(&f)).cloned().collect()\n"
            "    }\n"
            "}\n"
            "fn main() {\n"
            "    let c = Custom(vec![\"a\".into(), \"b\".into()]);\n"
            "    println!(\"{:?}\", c.split(|ch| ch == ',' || ch == ';'));\n"
            "}\n"
        ),
        "expect": SILENT,
        "naive": (
            "struct Custom(Vec<String>);\n"
            "impl Custom {\n"
            "    fn split<F: Fn(char) -> bool>(&self, f: F) -> Vec<String> {\n"
            "        self.0.iter().filter(|p| p.chars().any(&f)).cloned().collect()\n"
            "    }\n"
            "}\n"
            "fn main() {\n"
            "    let c = Custom(vec![\"a\".into(), \"b\".into()]);\n"
            "    println!(\"{:?}\", c.split([',', ';']));\n"
            "}\n"
        ),
        "naive_expect": SILENT_BREAK,
    },
    # t4: a `matches!` arm WITH a guard — `arm.guard.is_some()` Breaks.
    # The naive array rewrite drops the guard condition and diverges.
    "t4_matches_guard": {
        "src": (
            "fn main() {\n"
            "    let flag = false;\n"
            "    let v: Vec<&str> = \"a,b\".split(|c| matches!(c, 'a' if flag)).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": SILENT,
        "naive": (
            "fn main() {\n"
            "    let flag = false;\n"
            "    let v: Vec<&str> = \"a,b\".split(['a']).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "naive_expect": SILENT_DIVERGE,
    },
    # t5: a plain (non-macro) match — `matching_root_macro_call` returns
    # None, Break. The naive rewrite happens to be behavior-IDENTICAL:
    # the lucky class — an FP whose rewrite is correct, recorded as such.
    "t5_plain_match": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"aXb\".split(|c| match c { 'a' | 'b' => true, _ => false }).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": SILENT,
        "naive": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"aXb\".split(['a', 'b']).collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "naive_expect": SILENT_LUCKY,
    },
    # t6: a cast on the compared side — the side's adjusted type is u8,
    # `is_char` refuses, Break. (Also: neither side is the binding at the
    # res level for the cast expr.)
    "t6_cast_side": {
        "src": (
            "fn main() {\n"
            "    let v: Vec<&str> = \"a,b\".split(|c| c as u8 == b',').collect();\n"
            "    println!(\"{:?}\", v);\n"
            "}\n"
        ),
        "expect": SILENT,
    },
    # t7: the call site wrapped in a macro expansion —
    # `!expr.span.from_expansion()` refuses the whole method call.
    "t7_macro_wrapped": {
        "src": (
            "macro_rules! m {\n"
            "    ($c:expr) => { \"a,b\".split($c).count() }\n"
            "}\n"
            "fn main() {\n"
            "    println!(\"{}\", m!(|c| c == ',' || c == ';'));\n"
            "}\n"
        ),
        "expect": SILENT,
    },
}


def main() -> int:
    workdir = Path(tempfile.mkdtemp(prefix="p654_probe_"))
    fails: list[str] = []
    ok = 0
    for name, fx in FIXTURES.items():
        expect = fx["expect"]
        diags = clippy_json(fx["src"], workdir)
        d = fired(diags)
        if expect == SILENT:
            if d is None:
                ok += 1
                print(f"PASS {name}: silent upstream (as expected)")
            else:
                fails.append(f"{name}: expected SILENT, fired: {d.get('message', '')[:90]}")
            # measure the naive-rewrite class where the fixture carries one
            if fx.get("naive"):
                nc = fx["naive_expect"]
                if nc in (SILENT_DIVERGE, SILENT_LUCKY):
                    o_out, _ = compile_run(fx["src"], workdir, f"{name}_orig")
                    n_out, _ = compile_run(fx["naive"], workdir, f"{name}_naive")
                    if o_out is None or n_out is None:
                        fails.append(f"{name}: naive measurement could not run both programs")
                        continue
                    if nc == SILENT_DIVERGE and o_out != n_out:
                        ok += 1
                        print(f"PASS {name}: naive rewrite compiles + DIVERGES (as expected)")
                    elif nc == SILENT_LUCKY and o_out == n_out:
                        ok += 1
                        print(f"PASS {name}: naive rewrite compiles + happens IDENTICAL (lucky class)")
                    else:
                        fails.append(f"{name}: naive output mismatch vs expected {nc}")
                elif nc == SILENT_BREAK:
                    n_out, n_err = compile_run(fx["naive"], workdir, f"{name}_naive")
                    if n_out is None:
                        ok += 1
                        first = n_err.splitlines()
                        code = next((ln for ln in first if ln.startswith("error")), "error")
                        print(f"PASS {name}: naive rewrite FAILS to compile ({code[:60]})")
                    else:
                        fails.append(f"{name}: naive rewrite expected to break, compiled")
            continue

        # firing expectations — ALL fired diagnostics applied (a fixture may
        # hold several closures; research 574 applied every suggestion)
        fired_all = [x for x in diags
                     if (x.get("code") or {}).get("code") == DEFAULT_CODE]
        if not fired_all:
            fails.append(f"{name}: expected a fire, none")
            continue
        apps = {applicability(x) for x in fired_all}
        if apps != {"MachineApplicable"}:
            fails.append(f"{name}: applicabilities {apps!r}, expected all MachineApplicable")
            continue
        applied = apply_suggestion(fired_all, fx["src"])
        if applied is None:
            fails.append(f"{name}: no suggested replacement found to apply")
            continue
        o_out, _ = compile_run(fx["src"], workdir, f"{name}_orig")
        a_out, a_err = compile_run(applied, workdir, f"{name}_applied")
        if o_out is None or a_out is None:
            fails.append(f"{name}: compile failure (orig {o_out is None} / applied {a_out is None})"
                         + (a_err.splitlines()[0][:80] if a_err else ""))
            continue
        if expect == FIRE_OK:
            if o_out == a_out:
                ok += 1
                print(f"PASS {name}: fired MA, applied, stdout identical")
            else:
                fails.append(f"{name}: applied output diverged: {o_out!r} -> {a_out!r}")
        elif expect == FIRE_DIVERGE:
            b, a = fx["before"], fx["after"]
            if o_out.splitlines() == b and a_out.splitlines() == a:
                ok += 1
                print(f"PASS {name}: fired MA, applied compiles, dispatch FLIPS "
                      f"generic->array (split outputs identical — research 574 reproduced)")
            else:
                fails.append(f"{name}: dispatch flip shape off: before {o_out!r} after {a_out!r}")

    print(f"\n{ok}/{len(FIXTURES)} expectations held; {len(fails)} failed")
    for f in fails:
        print(f"FAIL {f}")
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.exit(main())
