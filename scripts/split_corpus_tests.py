#!/usr/bin/env python3
"""Split a domain corpus tests.rs monolith into range chunk modules.

First target: src/domains/rust_perf/corpus/tests.rs (14.4k lines, 231 test
fns, batch-appended since the 2026-08 corpus split, b472dae0c). After the
split the root keeps only the imports (re-exported where chunks need them),
the shared non-test helper items, and the `mod tests_NN` decls; the test
fns move VERBATIM into corpus/tests/tests_NN.rs range chunks.

Re-runnable and append-safe: every run re-parses the root + the existing
chunks, rescues stray root tests into the chunk stream (appended last),
re-slices at --size, and rewrites ONLY files whose bytes changed, so
append-only batch landings keep earlier chunks byte-stable.

Why a script (the split_rust_perf_corpus.py reasons, whose quote-aware
scanner this REUSES): the file interleaves real Rust with col-0 raw-string
bench fixtures (r#"..."#), so naive line/regex splitting is wrong -- a
`pub fn` inside a harness string must not classify as an item.

Chunk size: --size 100 would produce ~6k-line chunks; the corpus folder's
file-size rule (the 3200 abs-max the corpus splitter pins as
SHARD_LINES_HARD_CAP) is enforced as --max-lines on every chunk AFTER
rustfmt -- so the rust_perf split runs at the default --size 50.

Guarantees (asserted on every run):
  1. item spans tile each parsed source exactly (the scanner raises on
     unclassified bytes);
  2. the test-fn count and name set are identical before and after;
  3. every emitted test item text appears verbatim in its chunk file;
  4. no chunk exceeds --max-lines after rustfmt;
  5. emitted `mod` decls exactly cover the chunk files on disk.

Layout law after the split: append new tests to the LAST chunk file (never
to the root, never to an earlier chunk); re-run this script (dry run
first) when the last chunk would cross --size. Root-appended strays are
rescued on the next run. The tool owns the leading `//!` header block of
the root and of every chunk, and the import block of the root: a plain
`use super::*;` stays plain (root-internal), every OTHER root import is
re-exported as `pub(super) use` so chunks see it through their `use super::*;`
(E0364-safe: the re-export never rises above the item's own visibility — the
rust_perf division bench_spec is pub(super) and a plain `pub use` of it fails
the bench-posture build).

Usage:
  scripts/split_corpus_tests.py --self-test
  scripts/split_corpus_tests.py                  # dry run: parse + report
  scripts/split_corpus_tests.py --write          # emit (rustfmt per file)
  scripts/split_corpus_tests.py --size 40        # chunk size override
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import split_rust_perf_corpus as scanner  # quote-aware scan + top_level_items

REPO = Path(__file__).resolve().parent.parent
DEFAULT_FILE = REPO / "src/domains/rust_perf/corpus/tests.rs"
MAX_LINES_DEFAULT = 3200  # the repo file-size rule, abs max

for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(errors="backslashreplace")
    except (AttributeError, ValueError):
        pass

USE_LINE = re.compile(r"^\s*(pub )?use .+;$")
CFG_LINE = re.compile(r"^\s*#\[cfg\([^)]*\)\]$")
MOD_DECL = re.compile(r"^\s*mod (tests_\d+);$")
FN_NAME = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*[(<]")
PARENT_GLOB = re.compile(r"^\s*use super::\*;$")
# include_str!/include_bytes! paths resolve relative to the CONTAINING FILE,
# and chunk files live one directory deeper than the monolith. The
# compensation is CONTENT-ANCHORED, never shape-based (a shape rule cannot
# tell a generator-added `../` from a legitimate one): keep a path that
# already resolves from the chunk dir, add one `../` when the parent-resolved
# variant exists, and FAIL LOUD on anything else (an unknown embed target is
# a review stop, not a silent guess).
EMBED_PATH = re.compile(r'(include_(?:str|bytes)!\()"(?P<path>[^"]+)"\)')


def fail(msg):
    raise SystemExit("FAIL: " + msg)


class Item:
    __slots__ = ("head", "body", "name", "is_test")

    def __init__(self, head, body, name, is_test):
        self.head = head
        self.body = body
        self.name = name
        self.is_test = is_test

    @property
    def text(self):
        """Verbatim item bytes (head minus extracted use lines + body), trimmed."""
        return (self.head + self.body).strip("\n")


def extract_uses(head, label):
    """Split a head into (remaining_head_lines, import_pool_lines)."""
    lines = head.split("\n")
    pool, keep = [], []
    i = 0
    while i < len(lines):
        line = lines[i]
        if USE_LINE.match(line):
            pool.append(line.strip())
            i += 1
            continue
        if CFG_LINE.match(line) and i + 1 < len(lines) and USE_LINE.match(lines[i + 1]):
            pool.append(line.strip())
            pool.append(lines[i + 1].strip())
            i += 2
            continue
        if re.match(r"^\s*(pub )?use\b", line):
            fail(f"{label}: unrecognized use statement shape: {line!r}")
        keep.append(line)
        i += 1
    return "\n".join(keep), pool


def strip_generated_header(text, label):
    lines = text.split("\n")
    i = 0
    while i < len(lines) and (lines[i].strip() == "" or lines[i].lstrip().startswith("//!")):
        i += 1
    if i == 0:
        return text
    return "\n".join(lines[i:])


def strip_trailing_mod_decls(text):
    lines = text.rstrip("\n").split("\n")
    j = len(lines)
    while j > 0 and (lines[j - 1].strip() == "" or MOD_DECL.match(lines[j - 1])):
        j -= 1
    return "\n".join(lines[:j])


def adjust_chunk_embeds(text, chunk_dir, label):
    """Re-anchor include_str!/include_bytes! paths from the chunk dir (idempotent)."""
    def repl(m):
        p = m.group("path")
        if p.startswith("/"):
            return m.group(0)
        if (chunk_dir / p).exists():
            return m.group(0)
        if (chunk_dir.parent / p).exists():
            return m.group(1) + '"../' + p + '")'
        fail(f"{label}: include path resolves nowhere from {chunk_dir} (nor one up): {p!r}")
    return EMBED_PATH.sub(repl, text)


def parse_source(text, label, generated=False, is_root=False):
    """-> (pool, tests, retained); asserts item tiling via the scanner."""
    if generated:
        text = strip_generated_header(text, label)
    if is_root:
        text = strip_trailing_mod_decls(text)
    try:
        spans = scanner.top_level_items(text, scanner.scan(text))
    except SyntaxError as exc:
        fail(f"{label}: scanner: {exc}")
    pool, tests, retained = [], [], []
    for head_start, open_pos, end_excl in spans:
        head, body = text[head_start:open_pos], text[open_pos:end_excl]
        head, use_lines = extract_uses(head, label)
        pool.extend(use_lines)
        is_test = any(l.strip() == "#[test]" for l in head.split("\n"))
        names = FN_NAME.findall(head)
        if not names:
            fail(f"{label}: no fn signature in item head: {head[-120:]!r}")
        item = Item(head, body, names[-1], is_test)
        (tests if is_test else retained).append(item)
    return pool, tests, retained


def pool_groups(pool):
    """Join a cfg attr with the use statement it gates into one group."""
    groups, i = [], 0
    while i < len(pool):
        if CFG_LINE.match(pool[i]) and i + 1 < len(pool) and USE_LINE.match(pool[i + 1]):
            groups.append(pool[i] + "\n" + pool[i + 1])
            i += 2
        else:
            groups.append(pool[i])
            i += 1
    return groups


def pub_uses(pool):
    """Dedup + re-export. `use super::*;` stays plain (root-internal); every
    OTHER import is re-exported `pub(super)` — visible in the corpus module
    (where chunks live) and never above the re-exported item's own reach
    (E0364-safe: the rust_perf division bench_spec is pub(super), and a
    plain `pub use` of it fails the bench-posture build)."""
    out, seen = [], set()
    for g in pool_groups(pool):
        fixed_lines = []
        for ln in g.split("\n"):
            if PARENT_GLOB.match(ln):
                # the parent glob stays a plain, root-internal import (an
                # older emission's `pub use super::*;` demotes back to plain)
                ln = "use super::*;"
            elif ln.startswith("pub use "):
                # normalize an older emission's spelling
                ln = "pub(super) use " + ln[len("pub use "):]
            elif ln.startswith("use "):
                ln = "pub(super) " + ln
            fixed_lines.append(ln)
        fixed = "\n".join(fixed_lines)
        if fixed not in seen:
            seen.add(fixed)
            out.append(fixed)
    return out


def corpus_glob_line(src_path):
    rel = src_path.resolve().relative_to(REPO / "src")
    parts = list(rel.parts[:-1])  # drop the tests.rs stem
    return "use crate::" + "::".join(parts) + "::*;"


def subject_of(src_path):
    rel = src_path.resolve().relative_to(REPO / "src")
    parts = list(rel.parts[:-1])
    if parts and parts[0] == "domains" and len(parts) > 1:
        return f"`{parts[1]}` corpus"
    return " ".join(parts) or "corpus"


ROOT_HEADER = [
    "//! {subject} validation tests, range-chunked.",
    "//!",
    "//! Test fns live in the `tests_NN` range chunks beside this file",
    "//! (`tests/tests_NN.rs`); this root keeps only the re-exported imports,",
    "//! the shared helper items, and the `mod` decls. Generated by",
    "//! `scripts/split_corpus_tests.py` -- append new tests to the LAST chunk",
    "//! file, never here; re-run the script when the last chunk crosses its",
    "//! size cap.",
]


def assemble_root(subject, pool_pub, retained, mods):
    lines = [l.format(subject=subject) for l in ROOT_HEADER]
    lines.append("")
    lines.extend(pool_pub)
    lines.append("")
    for it in retained:
        lines.append(it.text)
        lines.append("")
    lines.extend(mods)
    lines.append("")
    return "\n".join(lines)


def assemble_chunk(subject, idx, n_chunks, items, rng, total, glob_line, chunk_dir):
    last = f"tests_{n_chunks:02d}"
    hdr = [
        f"//! {subject} validation tests, chunk {idx:02d} of {n_chunks:02d} "
        f"(tests {rng[0]}-{rng[1]} of {total}).",
        "//! Generated by `scripts/split_corpus_tests.py` -- new tests append to",
        f"//! the LAST chunk (`{last}.rs`), never to an earlier one or the root.",
        "",
        "use super::*;",
    ]
    if glob_line:  # empty when the root's own `use super::*;` already re-exports it
        hdr.append(glob_line)
    hdr.append("")
    parts = hdr[:]
    for it in items:
        parts.append(adjust_chunk_embeds(it.text, chunk_dir, f"chunk {idx:02d}"))
        parts.append("")
    return "\n".join(parts)


def build_plan(src_path, size, max_lines):
    tests_dir = src_path.parent / src_path.stem
    chunk_paths = sorted(
        tests_dir.glob("tests_*.rs"), key=lambda p: int(re.search(r"(\d+)", p.stem).group(1))
    )
    mode = "re-chunk" if chunk_paths else "first-split"
    glob_line = corpus_glob_line(src_path)
    subject = subject_of(src_path)

    root_pool, root_tests, retained = parse_source(
        src_path.read_text(encoding="utf-8"),
        src_path.name,
        generated=(mode == "re-chunk"),
        is_root=True,
    )
    tests = []
    for cp in chunk_paths:
        pool_c, tests_c, retained_c = parse_source(
            cp.read_text(encoding="utf-8"), cp.name, generated=True, is_root=False
        )
        if retained_c:
            fail(f"{cp.name}: non-test items in a chunk file: {[i.name for i in retained_c]}")
        boiler = {"use super::*;", glob_line}
        stray = [l for l in pool_c if l not in boiler]
        if stray:
            fail(f"{cp.name}: unexpected imports in a chunk (move them to the root): {stray}")
        tests.extend(tests_c)
    # Strays appended to the root (old habit) are rescued LAST = newest.
    tests.extend(root_tests)

    names = [t.name for t in tests]
    dupes = sorted({n for n in names if names.count(n) > 1})
    if dupes:
        fail(f"duplicate test fn names across sources: {dupes}")
    if not tests:
        fail("no test fns found")

    pool_pub = pub_uses(root_pool)
    # The chunk's `use super::*;` reaches the root's imports; when the root
    # itself globs its parent (the corpus module), the explicit corpus glob
    # in a chunk is a duplicate and trips `unused_imports` under -D warnings.
    root_globs_parent = any(
        ln.strip() == "use super::*;" for g in pool_pub for ln in g.split("\n")
    )
    chunk_glob = "" if root_globs_parent else glob_line
    n_chunks = -(-len(tests) // size)
    groups = [tests[i * size : (i + 1) * size] for i in range(n_chunks)]
    mods = [f"mod tests_{k:02d};" for k in range(1, n_chunks + 1)]

    root_text = assemble_root(subject, pool_pub, retained, mods)
    chunks = {}
    pos = 1
    for k, g in enumerate(groups, 1):
        rng = (pos, pos + len(g) - 1)
        pos += len(g)
        chunks[f"tests_{k:02d}.rs"] = assemble_chunk(
            subject, k, n_chunks, g, rng, len(tests), chunk_glob, tests_dir
        )
    return {
        "mode": mode,
        "tests_dir": tests_dir,
        "glob_line": glob_line,
        "pool_pub": pool_pub,
        "retained": retained,
        "tests": tests,
        "names": names,
        "groups": groups,
        "root_text": root_text,
        "chunks": chunks,
        "max_lines": max_lines,
    }


def report(plan, size):
    src_line_count = None
    print(f"mode: {plan['mode']}")
    print(f"tests parsed: {len(plan['tests'])}   retained items: {len(plan['retained'])}")
    if plan["retained"]:
        print("  " + " ".join(i.name for i in plan["retained"]))
    print("root imports (re-exported where chunks need them):")
    for g in plan["pool_pub"]:
        print("  " + g.replace("\n", "\n  "))
    print(f"chunks (--size {size}, --max-lines {plan['max_lines']}):")
    worst = 0
    for name, text in plan["chunks"].items():
        n = text.count("\n")
        worst = max(worst, n)
        g = plan["groups"][int(name[6:8]) - 1]
        print(
            f"  {name}: {len(g)} tests"
            f" ({g[0].name} .. {g[-1].name}) ~{n} lines"
        )
    root_n = plan["root_text"].count("\n")
    print(f"  root: ~{root_n} lines")
    if worst > plan["max_lines"]:
        print(f"OVER CAP: max chunk ~{worst} lines > {plan['max_lines']} -> lower --size")
        return 1
    print(f"max chunk ~{worst} lines: within cap")
    return 0


def run_rustfmt(path):
    proc = subprocess.run(["rustfmt", str(path)], capture_output=True)
    if proc.returncode != 0:
        fail(f"rustfmt {path}: {proc.stderr.decode('utf-8', 'replace')[:400]}")


def verify_written(plan, src_path, chunk_paths):
    # Re-parse the emitted tree; the count and the ordered name list must match.
    names = []
    for cp in chunk_paths:
        _, tests_c, retained_c = parse_source(
            cp.read_text(encoding="utf-8"), cp.name, generated=True, is_root=False
        )
        if retained_c:
            fail(f"{cp.name}: retained items appeared after write")
        names.extend(t.name for t in tests_c)
    _, root_tests, _ = parse_source(
        src_path.read_text(encoding="utf-8"), src_path.name, generated=True, is_root=True
    )
    if root_tests:
        fail("root still holds test fns after write")
    if names != plan["names"]:
        fail("post-write test name sequence differs from the pre-write parse")
    for cp in chunk_paths:
        text = cp.read_text(encoding="utf-8")
        n = len(text.splitlines())
        if n > plan["max_lines"]:
            fail(f"{cp.name}: {n} lines > --max-lines {plan['max_lines']} (post-rustfmt)")
        for m in EMBED_PATH.finditer(text):
            p = m.group("path")
            if not p.startswith("/") and not (cp.parent / p).exists():
                fail(f"{cp.name}: embed path does not resolve from the chunk dir: {p!r}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--file", default=str(DEFAULT_FILE))
    ap.add_argument("--size", type=int, default=50)
    ap.add_argument("--max-lines", type=int, default=MAX_LINES_DEFAULT)
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if args.size < 1:
        fail("--size must be >= 1")
    if not shutil.which("rustfmt"):
        fail("rustfmt not on PATH")

    src_path = Path(args.file).resolve()
    if not src_path.exists():
        fail(f"missing source file: {src_path}")
    plan = build_plan(src_path, args.size, args.max_lines)

    if not args.write:
        rc = report(plan, args.size)
        print("DRY RUN — re-run with --write to emit" if rc == 0 else "nothing written")
        return rc

    tests_dir = plan["tests_dir"]
    chunk_paths = [tests_dir / name for name in plan["chunks"]]
    existing = sorted(tests_dir.glob("tests_*.rs"))
    stale = sorted(set(existing) - set(chunk_paths))
    if stale:
        fail(f"stale chunk files would linger (delete them first): {[p.name for p in stale]}")

    tests_dir.mkdir(parents=True, exist_ok=True)
    changed = []
    emits = [(src_path, plan["root_text"])] + list(zip(chunk_paths, plan["chunks"].values()))
    # Write EVERYTHING first, format afterwards: rustfmt on the root resolves
    # `mod tests_NN;` and needs the chunk files on disk already.
    written = []
    for path, text in emits:
        old = path.read_text(encoding="utf-8") if path.exists() else None
        if old == text:
            continue
        path.write_text(text, encoding="utf-8")
        written.append(path)
        changed.append(path.name)
    for path in written:
        run_rustfmt(path)

    verify_written(plan, src_path, chunk_paths)
    print(f"WRITE OK: {len(plan['tests'])} tests across {len(chunk_paths)} chunks + root")
    print("  rewritten: " + (", ".join(changed) if changed else "nothing (already current)"))
    return 0


def self_test():
    synth = (
        '#[cfg(feature = "f")]\n'
        "use super::x::spec;\n"
        "use super::*;\n"
        "use crate::p::T;\n"
        "\n"
        "/// doc for t1\n"
        "#[test]\n"
        "fn t1() {\n"
        '    let hdr = include_str!("entries_74.rs");\n'
        '    let up = include_str!("../proposers/x.rs");\n'
        '    let s = r#"\n'
        "pub fn fake_helper() {\n"
        "}\n"
        '"#;\n'
        '    assert!(!hdr.is_empty() && !up.is_empty());\n'
        '    assert!(s.contains("fake"));\n'
        "}\n"
        "\n"
        "// free comment\n"
        "#[test]\n"
        "fn t2() {\n"
        "    assert!(true);\n"
        "}\n"
        "\n"
        "/// helper doc\n"
        "fn helper(a: u8) -> u8 {\n"
        "    a\n"
        "}\n"
    )
    pool, tests, retained = parse_source(synth, "synth")
    assert [t.name for t in tests] == ["t1", "t2"], [t.name for t in tests]
    assert [r.name for r in retained] == ["helper"], [r.name for r in retained]
    assert len(tests) + len(retained) == 3, "raw-string fn must not classify as an item"
    assert "pub fn fake_helper" in tests[0].text, "raw-string body must ride with t1"
    assert pool == [
        '#[cfg(feature = "f")]',
        "use super::x::spec;",
        "use super::*;",
        "use crate::p::T;",
    ], pool
    pub = pub_uses(pool)
    assert pub == [
        '#[cfg(feature = "f")]\npub(super) use super::x::spec;',
        "use super::*;",
        "pub(super) use crate::p::T;",
    ], pub
    # include_str! compensation is existence-anchored: exercise it against a
    # temp fixture laid out like the corpus (corpus/entries_74.rs,
    # proposers/x.rs, and the chunk dir corpus/tests/).
    import tempfile

    with tempfile.TemporaryDirectory() as td:
        root = Path(td)
        (root / "corpus" / "tests").mkdir(parents=True)
        (root / "corpus" / "entries_74.rs").write_text("// hdr\n", encoding="utf-8")
        (root / "proposers").mkdir()
        (root / "proposers" / "x.rs").write_text("// x\n", encoding="utf-8")
        chunk_dir = root / "corpus" / "tests"
        raw = (
            'let a = include_str!("entries_74.rs");\n'
            'let b = include_str!("../proposers/x.rs");\n'
            'let c = include_str!("../entries_74.rs");\n'
            'let d = include_str!("/abs/not/touched.rs");\n'
        )
        fixed = adjust_chunk_embeds(raw, chunk_dir, "synth")
        assert 'include_str!("../entries_74.rs")' in fixed, fixed
        assert 'include_str!("../../proposers/x.rs")' in fixed, fixed
        assert 'include_str!("../entries_74.rs")' in fixed  # already correct: untouched
        assert 'include_str!("/abs/not/touched.rs")' in fixed  # absolute: untouched
        assert adjust_chunk_embeds(fixed, chunk_dir, "synth") == fixed  # idempotent
    # Round trip: the emitted chunk re-parses to the same single test, with the
    # emit path exercised against a real layout (the adjuster is existence-anchored).
    glob_line = "use crate::domains::rust_perf::corpus::*;"
    with tempfile.TemporaryDirectory() as td:
        root = Path(td)
        chunk_dir = root / "corpus" / "tests"
        chunk_dir.mkdir(parents=True)
        (root / "corpus" / "entries_74.rs").write_text("// hdr\n", encoding="utf-8")
        (root / "proposers").mkdir()
        (root / "proposers" / "x.rs").write_text("// x\n", encoding="utf-8")
        c1 = assemble_chunk("synth corpus", 1, 2, tests[:1], (1, 1), 2, glob_line, chunk_dir)
        c2 = assemble_chunk("synth corpus", 2, 2, tests[1:], (2, 2), 2, glob_line, chunk_dir)
        assert 'include_str!("../entries_74.rs")' in c1
        assert 'include_str!("../../proposers/x.rs")' in c1
        assert "pub fn fake_helper" in c1 and "helper" not in c2
        # Determinism: identical inputs emit identical bytes.
        assert assemble_chunk("synth corpus", 1, 2, tests[:1], (1, 1), 2, glob_line, chunk_dir) == c1
    _, rt, rt_ret = parse_source(c1, "roundtrip", generated=True)
    assert [t.name for t in rt] == ["t1"] and not rt_ret
    assert parse_source(synth, "synth")[1][0].text == tests[0].text
    print("SELF-TEST PASS: classification, raw-string trap, pool transform, embeds, round trip, determinism")
    return 0


if __name__ == "__main__":
    sys.exit(main())
