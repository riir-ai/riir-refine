#!/usr/bin/env python3
"""Plan 653 probe — the manual_noop_waker screen (research 655, 2026-12-29).

The manual-family screening walk's next unscreened default-firing row
(`manual_noop_waker`, complexity, warn-by-default, zero corpus coverage,
ZERO default-eco evidence rows). Source read at `b940084d7e`:
`clippy_lints/src/manual_noop_waker.rs` — a STANDALONE top-level module
(version 1.96.0, MSRV-gated on `msrvs::WAKER_NOOP` = 1.85.0, no other
adjacent lint in the file). The guard: a `ItemKind::Impl` whose
`of_trait` resolves to the `Wake` DIAGNOSTIC ITEM (real resolution — a
custom same-named trait stays silent) where EVERY `Fn` impl item's body
is `is_empty_block` at the HIR level (any non-empty body returns — so
`return;` bodies are silent while a lone `;` and comment-only bodies
FIRE, both measured here), emitting `span_lint_and_help` on the TRAIT
PATH span with the help "use `std::task::Waker::noop()` instead".

THE HEADLINE: the lint is HELP-ONLY — `span_lint_and_help` carries NO
machine suggestion at all, so there is nothing for the corpus's fixer
to replay. The rewrite is also not a single-span edit by construction:
the FINDING is the impl, the FIX is at the construction sites
(`Waker::from(Arc::new(T))` -> `Waker::noop()`) plus a deletion of the
now-orphaned struct+impl that requires a usage census (the struct may
serve non-waker purposes — measured here), which is exactly the
judgment upstream declined to automate. The probe therefore asserts:

  - the canonical firing shapes FIRE with (a) the primary span on the
    `Wake` TRAIT PATH text, (b) ZERO suggestion spans (help-only, the
    eligibility headline), (c) the noop help text present; the
    HAND-applied rewrite (delete impl [+struct] where the usage census
    allows, construct `Waker::noop()`) compiles and is behavior-
    IDENTICAL on every fired shape — including the struct-used-
    elsewhere shape, where the census-adjudicated rewrite keeps the
    struct, deletes only the impl, and swaps the construction;
  - the TRUST ARMS stay SILENT upstream, with the naive-rewrite
    classes measured: the custom same-named `Wake` trait (silent; the
    naive delete-impl rewrite BREAKS E0599 on the custom trait's other
    method), the real-body `wake` (silent; the naive rewrite DIVERGES
    — the wake no longer runs), the real-body `drop` (silent; the
    naive rewrite DIVERGES — the drop never runs), and the manual
    `RawWaker`/`from_raw` shape (silent; upstream's silence is
    principled — the raw path bypasses the `Wake` trait and the
    vtable bodies need unsafe review — a naive raw-shape matcher is
    an FP class);

Run from this repo's root:

    py scripts/plan653_noop_waker_probe.py

Exit 0 = every expectation held. This script is the re-run recipe; the
verdict lives in .research/655_manual_noop_waker.md.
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
DEFAULT_CODE = "clippy::manual_noop_waker"

FIRE_OK = "fire_ok"          # fires, help-only, hand-applied rewrite identical
SILENT = "silent"            # silent upstream (FP-class note recorded)
SILENT_DIVERGE = "silent_diverge"  # silent; the naive rewrite compiles + diverges
SILENT_BREAK = "silent_break"      # silent; the naive rewrite fails to compile (E0599)

HELP_TEXT = "use `std::task::Waker::noop()` instead"


def clippy_json(source: str, workdir: Path, extra_args: list[str] | None = None) -> list[dict]:
    src = workdir / "probe.rs"
    src.write_text(source, encoding="utf-8")
    env = dict(os.environ)
    env["RUSTUP_TOOLCHAIN"] = TOOLCHAIN
    out = subprocess.run(
        ["clippy-driver", "--edition=2021", "--error-format=json", *(extra_args or []), "probe.rs"],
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


def fired_diag(diags: list[dict]) -> dict | None:
    for d in diags:
        if (d.get("code") or {}).get("code") == DEFAULT_CODE:
            return d
    return None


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


HDR = "use std::sync::Arc;\nuse std::task::{Wake, Waker};\n\n"

FIXTURES: dict[str, dict] = {
    # ── FIRING, help-only, hand-applied rewrite compiles + IDENTICAL ──
    # f1: the minimal shape — empty required `wake` only.
    "f1_wake_only": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f2: both the required `wake` and the provided `wake_by_ref` overridden, all empty.
    "f2_wake_by_ref_override": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "    fn wake_by_ref(self: &Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f3: the GENERIC impl shape — `impl<T: Send + Sync + 'static> Wake for
    # Wrapper<T>` with an empty `wake`. The diagnostic-item check resolves
    # through the generic impl too; the census rewrite deletes the wrapper
    # (used only as the waker here) and constructs `Waker::noop()`.
    "f3_generic_impl": {
        "src": (
            "use std::sync::Arc;\n"
            + "use std::task::{Wake, Waker};\n"
            + "\n"
            + "struct Wrapper<T> { inner: T }\n"
            + "\n"
            + "impl<T: Send + Sync + 'static> Wake for Wrapper<T> {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(Wrapper { inner: 1u8 }));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f4: comment-only body — `is_empty_block` reads HIR; comments are invisible
    # to it, so a comment-only body still fires (the byte-level matcher trap).
    "f4_comment_body": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) { /* deliberately nothing here */ }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f5: a lone `;` body — the parser consumes the semicolon into no HIR stmt,
    # so `is_empty_block` still reads the body as empty (fires).
    "f5_semicolon_body": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) { ; }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f6: the full-path trait spelling — the diagnostic-item check keys on the
    # RESOLVED trait, not the path text (`impl std::task::Wake` fires too);
    # the primary span covers the FULL path text here, not just `Wake`.
    "f6_full_path_impl": {
        "src": (
            "use std::sync::Arc;\n"
            + "use std::task::Waker;\n"
            + "\n"
            + "struct T;\n"
            + "impl std::task::Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "span_text": "std::task::Wake",
        "applied": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f7: THE USAGE-CENSUS ROW — the struct serves a non-waker purpose (a
    # Debug use), so the census-adjudicated rewrite keeps the struct, deletes
    # only the now-orphaned impl, and swaps the construction. An automated
    # single-span edit cannot do this (two spans + a judgment) — the honest
    # reason upstream shipped help-only, not a machine suggestion.
    "f7_struct_used_elsewhere": {
        "src": (
            "use std::fmt;\n"
            + "use std::sync::Arc;\n"
            + "use std::task::{Wake, Waker};\n"
            + "\n"
            + "struct Counter(u32);\n"
            + "\n"
            + "impl fmt::Debug for Counter {\n"
            + "    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n"
            + "        write!(f, \"Counter({})\", self.0)\n"
            + "    }\n"
            + "}\n"
            + "\n"
            + "impl Wake for Counter {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let c = Arc::new(Counter(7));\n"
            + "    println!(\"{:?}\", c);\n"
            + "    let w = Waker::from(Arc::new(Counter(3)));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "use std::fmt;\n"
            + "use std::sync::Arc;\n"
            + "use std::task::Waker;\n"
            + "\n"
            + "struct Counter(u32);\n"
            + "\n"
            + "impl fmt::Debug for Counter {\n"
            + "    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\n"
            + "        write!(f, \"Counter({})\", self.0)\n"
            + "    }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let c = Arc::new(Counter(7));\n"
            + "    println!(\"{:?}\", c);\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f8: per-impl adjudication — the real-bodied impl FIRST, the empty one
    # second; exactly ONE fire, and its span lands on the EMPTY impl's trait
    # path (the real-bodied one is silent). Fires regardless of any
    # construction site (the lint is impl-keyed, not construction-keyed).
    "f8_multi_impl_adjudication": {
        "src": (
            HDR
            + "struct A;\n"
            + "struct B;\n"
            + "\n"
            + "impl Wake for A {\n"
            + "    fn wake(self: Arc<Self>) { println!(\"A\"); }\n"
            + "}\n"
            + "\n"
            + "impl Wake for B {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let wb = Waker::from(Arc::new(B));\n"
            + "    wb.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "span_line": 11,  # B's `impl Wake for B {` — the EMPTY impl fires, A's real one is silent
        "applied": (
            "use std::sync::Arc;\n"
            + "use std::task::{Wake, Waker};\n"
            + "\n"
            + "struct A;\n"
            + "struct B;\n"
            + "\n"
            + "impl Wake for A {\n"
            + "    fn wake(self: Arc<Self>) { println!(\"A\"); }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let wb = Waker::noop();\n"
            + "    wb.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # f9: impl WITHOUT any construction site — the finding is the impl itself
    # (a pure code-smell pass), so it fires with no `Waker` in sight; the fix
    # (delete the impl) again needs the usage census.
    "f9_impl_without_use": {
        "src": (
            "use std::sync::Arc;\n"
            + "use std::task::Wake;\n"
            + "\n"
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": FIRE_OK,
        "applied": (
            "fn main() {\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
    },
    # ── SILENT trust arms ─────────────────────────────────────────────
    # s1: the custom same-named `Wake` trait — the diagnostic-item check keys
    # on the RESOLVED trait, so this stays silent. The naive name-keyed
    # matcher fires here, and its delete-impl rewrite BREAKS E0599 on the
    # custom trait's other (default) method.
    "s1_custom_wake_trait": {
        "src": (
            "use std::sync::Arc;\n"
            + "\n"
            + "trait Wake {\n"
            + "    fn wake(self: Arc<Self>);\n"
            + "    fn ping(self: &Arc<Self>) { println!(\"ping\"); }\n"
            + "}\n"
            + "\n"
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let a = Arc::new(T);\n"
            + "    a.ping();\n"
            + "}\n"
        ),
        "expect": SILENT_BREAK,
        "naive": (
            "use std::sync::Arc;\n"
            + "\n"
            + "trait Wake {\n"
            + "    fn wake(self: Arc<Self>);\n"
            + "    fn ping(self: &Arc<Self>) { println!(\"ping\"); }\n"
            + "}\n"
            + "\n"
            + "struct T;\n"
            + "\n"
            + "fn main() {\n"
            + "    let a = Arc::new(T);\n"
            + "    a.ping();\n"
            + "}\n"
        ),
    },
    # s2: a REAL `wake` body — any non-empty impl item returns early, so the
    # impl is silent. The naive per-item matcher (keyed on "an empty wake
    # exists") fires; its rewrite removes the wake, which DIVERGES.
    "s2_wake_real_body": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) { println!(\"woken\"); }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    println!(\"a\");\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"b\");\n"
            + "}\n"
        ),
        "expect": SILENT_DIVERGE,
        "naive": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    println!(\"a\");\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"b\");\n"
            + "}\n"
        ),
    },
    # s3: empty `wake` + a REAL `wake_by_ref` body — the provided method's
    # non-empty body returns early, so the impl is silent. The naive matcher
    # (keyed on the empty `wake` alone) fires; its rewrite drops the real
    # `wake_by_ref`, which DIVERGES (the wake no longer runs).
    "s3_wake_by_ref_real_body": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "    fn wake_by_ref(self: &Arc<Self>) { println!(\"woken-by-ref\"); }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    println!(\"a\");\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"b\");\n"
            + "}\n"
        ),
        "expect": SILENT_DIVERGE,
        "naive": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    println!(\"a\");\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"b\");\n"
            + "}\n"
        ),
    },
    # s4: the manual RawWaker/from_raw shape with empty vtable functions —
    # upstream is SILENT (the guard only reads `Wake` impls; the raw path
    # bypasses the trait and the vtable bodies need unsafe review). A naive
    # raw-shape matcher is an FP class here (recorded, not rewritten).
    "s4_from_raw_manual": {
        "src": (
            "use std::task::{RawWaker, RawWakerVTable, Waker};\n"
            + "\n"
            + "fn manual_raw_waker() -> Waker {\n"
            + "    static VTABLE: RawWakerVTable = RawWakerVTable::new(\n"
            + "        |_| RawWaker::new(std::ptr::null::<()>(), &VTABLE),\n"
            + "        |_| {},\n"
            + "        |_| {},\n"
            + "        |_| {},\n"
            + "    );\n"
            + "    let raw = RawWaker::new(std::ptr::null::<()>(), &VTABLE);\n"
            + "    unsafe { Waker::from_raw(raw) }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = manual_raw_waker();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": SILENT,
    },
    # s5: a `return;` body — `return;` is an HIR stmt, so the body reads
    # NON-EMPTY and the impl is silent (the opposite of the lone-`;` arm).
    "s5_return_body": {
        "src": (
            HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) { return; }\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": SILENT,
    },
    # s6: the MSRV gate — `WAKER_NOOP` = 1.85.0, so a crate declaring
    # `#[clippy::msrv = "1.84.0"]` stays silent (a naive rewrite would
    # violate the declared MSRV: `Waker::noop()` is 1.85+).
    "s6_msrv_1_84": {
        "src": (
            "#![clippy::msrv = \"1.84.0\"]\n"
            + HDR
            + "struct T;\n"
            + "impl Wake for T {\n"
            + "    fn wake(self: Arc<Self>) {}\n"
            + "}\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::from(Arc::new(T));\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": SILENT,
    },
    # s7: `Waker::noop()` used DIRECTLY — the lint is impl-keyed; the good
    # code never fires.
    "s7_waker_noop_direct": {
        "src": (
            "use std::task::Waker;\n"
            + "\n"
            + "fn main() {\n"
            + "    let w = Waker::noop();\n"
            + "    w.wake_by_ref();\n"
            + "    println!(\"ok\");\n"
            + "}\n"
        ),
        "expect": SILENT,
    },
}

# The three warn-by-default witnesses (no -W flag): f1, f2, f7.
WARN_DEFAULT_WITNESSES = ["f1_wake_only", "f2_wake_by_ref_override", "f7_struct_used_elsewhere"]


def main() -> int:
    fails: list[str] = []
    with tempfile.TemporaryDirectory(prefix="plan653-probe-") as td:
        workdir = Path(td)

        # warn-by-default: the three witnesses fire with NO -W flag.
        default_hits = 0
        for name in WARN_DEFAULT_WITNESSES:
            diags = clippy_json(FIXTURES[name]["src"], workdir)
            if fired_diag(diags) is not None:
                default_hits += 1
            else:
                fails.append(f"warn-by-default: {name} did NOT fire with no flag")
        print(f"warn-by-default: {default_hits}/{len(WARN_DEFAULT_WITNESSES)} no-flag firings")
        if default_hits != len(WARN_DEFAULT_WITNESSES):
            fails.append(f"warn-by-default: expected {len(WARN_DEFAULT_WITNESSES)} "
                         f"no-flag firings, measured {default_hits}")

        for name, fx in FIXTURES.items():
            src = fx["src"]
            expect = fx["expect"]
            diags = clippy_json(src, workdir)
            d = fired_diag(diags)
            fired = d is not None

            if expect == SILENT:
                if fired:
                    fails.append(f"{name}: expected silent, measured FIRE")
                    continue
                print(f"{name:34s} SILENT (expected)")
                continue

            if expect in (SILENT_DIVERGE, SILENT_BREAK):
                if fired:
                    fails.append(f"{name}: expected silent, measured FIRE")
                    continue
                orig_out, _ = compile_run(src, workdir, "orig")
                if orig_out is None:
                    fails.append(f"{name}: the ORIGINAL failed to compile")
                    continue
                naive_out, naive_err = compile_run(fx["naive"], workdir, "naive")
                if expect == SILENT_DIVERGE:
                    if naive_out is None:
                        fails.append(f"{name}: naive rewrite failed to compile")
                        continue
                    if orig_out == naive_out:
                        fails.append(f"{name}: naive rewrite did NOT diverge "
                                     f"({orig_out.strip()!r} both)")
                        continue
                    print(f"{name:34s} SILENT; naive rewrite DIVERGES: "
                          f"{orig_out.strip()!r} -> {naive_out.strip()!r}")
                else:  # SILENT_BREAK
                    if naive_out is not None:
                        fails.append(f"{name}: naive rewrite compiled ({naive_out.strip()!r})")
                        continue
                    if "E0599" not in naive_err:
                        fails.append(f"{name}: naive-rewrite failure is not E0599")
                        continue
                    print(f"{name:34s} SILENT; naive rewrite BREAKS (E0599)")
                continue

            # FIRE_OK
            if not fired:
                fails.append(f"{name}: expected fire, measured silent")
                continue

            # (a) help-only: ZERO machine-suggestion spans.
            sug_parts = []
            for child in d.get("children", []):
                for sp in child.get("spans", []):
                    if sp.get("suggestion_applicability") is not None:
                        sug_parts.append(sp)
            if sug_parts:
                fails.append(f"{name}: expected help-only (no suggestions), "
                             f"measured {len(sug_parts)} suggestion span(s)")
                continue

            # (b) the primary span sits on the `Wake` TRAIT PATH text
            # (the full-path spelling covers the whole `std::task::Wake`).
            primary = next((s for s in d.get("spans", []) if s.get("is_primary")), None)
            if primary is None:
                fails.append(f"{name}: no primary span")
                continue
            span_txt = src[primary["byte_start"]:primary["byte_end"]]
            wanted_span = fx.get("span_text", "Wake")
            if span_txt != wanted_span:
                fails.append(f"{name}: primary span text is {span_txt!r}, "
                             f"expected the trait path {wanted_span!r}")
                continue

            # (c) the noop help text is present among the children.
            child_msgs = [c.get("message", "") for c in d.get("children", [])]
            if not any(HELP_TEXT in m for m in child_msgs):
                fails.append(f"{name}: the noop help text missing "
                             f"(children: {child_msgs!r})")
                continue

            # (d) optional span-line pin (f8's per-impl adjudication).
            if "span_line" in fx and primary["line_start"] != fx["span_line"]:
                fails.append(f"{name}: primary span on line {primary['line_start']}, "
                             f"expected {fx['span_line']}")
                continue

            # (e) the HAND-applied census rewrite compiles + is identical.
            orig_out, _ = compile_run(src, workdir, "orig")
            app_out, _ = compile_run(fx["applied"], workdir, "applied")
            if orig_out is None or app_out is None:
                fails.append(f"{name}: compile failed "
                             f"(orig={'ok' if orig_out else 'FAIL'}, "
                             f"applied={'ok' if app_out else 'FAIL'})")
                continue
            if orig_out != app_out:
                fails.append(f"{name}: applied rewrite DIVERGED "
                             f"({orig_out.strip()!r} vs {app_out.strip()!r})")
                continue
            print(f"{name:34s} fire, help-only (no suggestion), span={wanted_span!r}, "
                  f"applied-rewrite IDENTICAL ({orig_out.strip()!r})")

    if fails:
        print(f"\nFAIL {len(fails)} row(s):")
        for f in fails:
            print(f"  - {f}")
        return 1
    print(f"\nVERDICT PASS — the manual_noop_waker screen held at "
          f"{TOOLCHAIN} ({len(FIXTURES)} fixtures + {len(WARN_DEFAULT_WITNESSES)} "
          f"warn-by-default witnesses)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
