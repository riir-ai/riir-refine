#!/usr/bin/env python3
"""Split sec/corpus.rs into a rust_perf-style corpus/ folder (verbatim).

Mirrors the 2026-09-10 rust_perf split (scripts/split_rust_perf_corpus.py,
itself mirroring the kernel_opt split): entries move verbatim into numbered
slice files, the module doc + builder + the concatenating entries() live in
corpus/mod.rs, tests move to corpus/tests.rs. Entry order is preserved
EXACTLY — the corpus is BLAKE3-committed via Corpus::new and order is part
of the commitment.

Why a script: the file interleaves real Rust with multi-line escaped-string
fixtures (buggy_code/fixed_code carry \\n escapes and embedded brace/SecRule
decoys), so naive line/regex splitting is wrong — a `},` or a `SecRule {`
inside a fixture string must not terminate an entry. This scanner is
quote-aware (line/block comments, normal + raw + byte strings, char literals
vs lifetimes) and tracks brace depth the way rustc tokenizes. It is the
rust_perf scanner verbatim; only the classification and the generated
headers are sec-specific.

Byte guarantees (asserted, both modes):
  1. every top-level item classifies (build_sec_seed_corpus wrapper /
     entries() / tests) and the item spans tile the file exactly — nothing
     silently dropped;
  2. entry spans tile the entries fn's vec![...] region exactly (head blank,
     tail comments-only, re-emitted in the last shard);
  3. entry count matches --expect-entries (131 as of Batch 487).

Usage:
  scripts/split_sec_corpus.py --self-test          # fixture round-trip, no repo files
  scripts/split_sec_corpus.py                      # dry run: parse + report
  scripts/split_sec_corpus.py --write              # write corpus/ + rm corpus.rs
  scripts/split_sec_corpus.py --expect-entries 131 # after a landed batch
"""

from __future__ import annotations

import argparse
import bisect
import re
import sys
import tempfile
from pathlib import Path

# Every verdict below prints ✓ / ✗ / ⛔ and em-dashes. On a console whose
# encoding is not UTF-8 print() raises UnicodeEncodeError and this script
# dies with NO output at all (katgpt-rs Issue 804). backslashreplace degrades
# the glyph to a visible escape and keeps every ASCII character exact.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(errors="backslashreplace")
    except (AttributeError, ValueError):
        pass  # not a TextIOWrapper (embedded / detached); keep old behavior

REPO = Path(__file__).resolve().parent.parent
DEFAULT_SRC = REPO / "src/domains/sec/corpus.rs"
DEFAULT_OUT = REPO / "src/domains/sec/corpus"

CHAR_LIT = re.compile(r"'(\\u\{[0-9a-fA-F_]+\}|\\.|[^'\\])'")
RAW_OPEN = re.compile(r"(?:br|r)(#*)\"")
SEC_RULE = re.compile(r"SecRule\s*\{")
SHARD_LINES_HARD_CAP = 3200  # repo file-size rule; packing target stays at --shard-lines


def _skip(src: str, i: int) -> int | None:
    """If src[i] starts a comment/string/char-literal, return its end index; else None."""
    c = src[i]
    if c == "/" and src[i + 1:i + 2] == "/":
        j = src.find("\n", i)
        return len(src) if j < 0 else j + 1
    if c == "/" and src[i + 1:i + 2] == "*":
        j, level = i + 2, 1
        while j < len(src) and level:
            if src.startswith("/*", j):
                level, j = level + 1, j + 2
            elif src.startswith("*/", j):
                level, j = level - 1, j + 2
            else:
                j += 1
        return j
    if c in "rb":
        m = RAW_OPEN.match(src, i)
        if m:
            closer = '"' + m.group(1)
            j = src.find(closer, m.end())
            if j < 0:
                raise SyntaxError(f"unterminated raw string at byte {i}")
            return j + len(closer)
    if c == '"':
        j = i + 1
        while j < len(src):
            if src[j] == "\\":
                j += 2
                continue
            if src[j] == '"':
                break
            j += 1
        if j >= len(src):
            raise SyntaxError(f"unterminated string at byte {i}")
        return j + 1
    if c == "'":
        m = CHAR_LIT.match(src, i)
        return m.end() if m else None
    return None


def scan(src: str) -> list[tuple[int, int]]:
    """Brace events as (pos, delta). Quote/comment/string-aware.

    Skips line/block comments, normal + raw + byte strings, char literals,
    and `::{...}` use-path groups (whose braces are not structural). Treats
    an unmatched `'` as a lifetime tick. Raises on unbalanced braces.
    """
    i, n, depth = 0, len(src), 0
    events: list[tuple[int, int]] = []
    while i < n:
        end = _skip(src, i)
        if end is not None:
            i = end
            continue
        c = src[i]
        if c == "{":
            if i >= 2 and src[i - 1] == ":" and src[i - 2] == ":":
                # use-path group (use a::{B, C};) — consume whole group, no events
                local, i = 1, i + 1
                while i < n and local:
                    end2 = _skip(src, i)
                    if end2 is not None:
                        i = end2
                        continue
                    if src[i] == "{":
                        local += 1
                    elif src[i] == "}":
                        local -= 1
                    i += 1
                if local:
                    raise SyntaxError(f"unterminated use-path group at byte {i}")
                continue
            depth += 1
            events.append((i, 1))
        elif c == "}":
            events.append((i, -1))
            depth -= 1
        i += 1
    if depth != 0:
        raise SyntaxError(f"unbalanced braces: depth {depth} at EOF")
    return events


def top_level_items(src: str, events: list[tuple[int, int]]) -> list[tuple[int, int, int]]:
    """[(head_start, open_brace_pos, end_excl)] for every top-level {..} item.

    head_start = end of the previous item, so headers (comments, attrs,
    `use` lines, doc comments) ride with the item that follows them.
    """
    items: list[tuple[int, int, int]] = []
    prev_end = 0
    depth = 0
    open_pos = None
    for pos, delta in events:
        depth += delta
        if delta == 1:
            if depth == 1:
                open_pos = pos
        else:
            if depth == 0 and open_pos is not None:
                items.append((prev_end, open_pos, pos + 1))
                prev_end = pos + 1
                open_pos = None
    trailing = src[prev_end:]
    if trailing.strip():
        raise SystemExit(
            f"FAIL: unclassified trailing bytes after last item: {trailing[:120]!r}"
        )
    return items


def comment_block_start(src: str, pos: int) -> int:
    """Start of the contiguous blank-line + // comment block ending just before pos."""
    lines = src[:pos].split("\n")
    k = len(lines) - 1
    while k >= 0 and (lines[k].strip() == "" or lines[k].strip().startswith("//")):
        k -= 1
    return sum(len(l) + 1 for l in lines[: k + 1]) if k >= 0 else 0


def split(src_path: Path, out_dir: Path, expect_entries: int, shard_lines: int,
          write: bool, label: str) -> dict:
    """Parse src_path and (optionally) write the corpus/ folder. Returns a report."""
    src = src_path.read_text(encoding="utf-8")
    n = len(src)
    events = scan(src)
    positions = [p for p, _ in events]

    def depth_before(pos: int) -> int:
        k = bisect.bisect_left(positions, pos)
        d = 0
        for _, delta in events[:k]:
            d += delta
        return d

    # ── top-level items ────────────────────────────────────────────────────
    # The monolith carries a historical append bug: some batch test fns were
    # appended AFTER the tests module's closing brace (top-level #[test] fns
    # beside mod tests — legal Rust, ugly structure). They classify as "loose
    # tests" and move INSIDE mod tests (their bodies resolve identically there).
    wrapper = entries_fn = tests = None
    loose: list[tuple[int, int]] = []
    for head_start, brace, end in top_level_items(src, events):
        header = src[head_start:brace]
        if "fn build_sec_seed_corpus" in header:
            wrapper = (head_start, brace, end)
        elif re.search(r"\bfn\s+entries\s*\(\s*\)\s*->\s*Vec\s*<\s*SecRule\s*>", header):
            entries_fn = (head_start, brace, end)
        elif re.search(r"^#\s*\[\s*cfg\s*\(\s*test\s*\)", header, re.M) and "mod tests" in header:
            tests = (head_start, brace, end)
        elif re.search(r"^#\s*\[\s*test\s*\]", header, re.M):
            loose.append((head_start, end))
        else:
            raise SystemExit(
                f"FAIL: unclassified top-level item at byte {head_start}: {header[-200:]!r}"
            )
    if wrapper is None or entries_fn is None or tests is None:
        raise SystemExit("FAIL: wrapper / entries fn / tests module not found")
    w_head, w_brace, w_end = wrapper
    e_head, e_brace, e_end = entries_fn
    t_head, t_brace, t_end = tests
    if loose:
        first = min(a for a, _ in loose)
        if first < t_end:
            raise SystemExit("FAIL: loose test fns precede the tests module — unexpected")
        print(f"note: {len(loose)} top-level #[test] fn(s) after the tests module "
              f"(the historical append bug) — moved inside mod tests")
    # the tests module's body must absorb the loose fns: its closing brace is
    # t_end - 1; the loose spans (verbatim, headers included) append there. The
    # tests span for tiling purposes extends to the last loose end.
    tests_tile_end = max([t_end] + [b for _, b in loose]) if loose else t_end

    # ── entries inside the entries fn's vec![...] ──────────────────────
    vec_open = src.index("vec![", e_brace, e_end) + len("vec![")
    # sec closes the vec with `    ]\n}` (rust_perf used the inline `])` form)
    vec_close = src.rindex("    ]\n}", e_brace, e_end)

    hits = [(m.end() - 1, m.start(), depth_before(m.end() - 1))  # '{' pos, text pos, depth
            for m in SEC_RULE.finditer(src, vec_open, vec_close)]
    if not hits:
        raise SystemExit("FAIL: no SecRule entries found in vec![...]")
    body_depth = hits[0][2]
    entries_at = [(bp, tp) for bp, tp, d in hits if d == body_depth]
    skipped = len(hits) - len(entries_at)
    if skipped:
        print(f"note: {skipped} 'SecRule {{' occurrence(s) at depth != {body_depth} "
              f"ignored (string/field decoys — expected)")

    entries: list[tuple[int, int]] = []
    for bp, tp in entries_at:
        k0 = bisect.bisect_left(positions, bp)
        if k0 >= len(events) or events[k0] != (bp, 1):
            raise SystemExit(f"FAIL: no opening-brace event at SecRule '{{' pos {bp}")
        d, close_pos = body_depth + 1, None  # depth just after the entry's '{'
        k = k0
        while k + 1 < len(events):
            k += 1
            d += events[k][1]
            if d == body_depth:
                close_pos = events[k][0]
                break
        if close_pos is None:
            raise SystemExit(f"FAIL: entry at {bp} never closes")
        eend = close_pos + 1
        if eend < len(src) and src[eend] == ",":
            eend += 1
        cstart = max(comment_block_start(src, tp), entries[-1][1] if entries else vec_open)
        entries.append((cstart, eend))

    if len(entries) != expect_entries:
        print(f"FAIL: found {len(entries)} entries, expected {expect_entries} "
              f"(pass --expect-entries if a batch just landed)")
        raise SystemExit(1)

    head = src[vec_open:entries[0][0]]
    if head.strip():
        raise SystemExit(f"FAIL: unaccounted bytes between vec![ and first entry: {head[:120]!r}")
    tail_in_vec = src[entries[-1][1]:vec_close]
    for line in tail_in_vec.split("\n"):
        s = line.strip()
        if s and not s.startswith("//"):
            raise SystemExit(f"FAIL: non-comment bytes between last entry and ]): {s[:80]!r}")
    if entries[-1][1] > vec_close or entries[0][0] < vec_open:
        raise SystemExit("FAIL: entry spans escape the vec![...] region")

    # ── shard packing (line-balanced, order-preserving) ────────────────────
    def span_lines(a: int, b: int) -> int:
        return src[a:b].count("\n") + 1

    entry_cost = [span_lines(a, b) for a, b in entries]

    shards: list[list[int]] = []
    cur: list[int] = []
    cur_lines = 0
    for k, cost in enumerate(entry_cost):
        if cur and cur_lines + cost > shard_lines:
            shards.append(cur)
            cur, cur_lines = [], 0
        cur.append(k)
        cur_lines += cost
    if cur:
        shards.append(cur)

    # ── report ─────────────────────────────────────────────────────────────
    print(f"[{label}] source: {src_path} ({n} bytes, {src.count(chr(10)) + 1} lines)")
    print(f"[{label}] items: build_sec_seed_corpus wrapper + entries fn "
          f"({span_lines(e_head, e_end)} lines) + tests ({span_lines(t_head, t_end)} lines) "
          f"| entries: {len(entries)}")
    print(f"[{label}] shards: {len(shards)} (target ~{shard_lines} lines, "
          f"hard cap {SHARD_LINES_HARD_CAP})")
    shard_ids = []
    for si, ks in enumerate(shards, 1):
        lines = sum(entry_cost[k] for k in ks)
        first = re.search(r'rule_id:\s*"([^"]+)"', src[entries[ks[0]][0]:entries[ks[0]][1]])
        last = re.search(r'rule_id:\s*"([^"]+)"', src[entries[ks[-1]][0]:entries[ks[-1]][1]])
        print(f"[{label}]   entries_{si:02d}.rs: {len(ks)} rules, ~{lines} lines  "
              f"({first.group(1)} .. {last.group(1)})")
        shard_ids.append((first.group(1), last.group(1)))
        if lines > SHARD_LINES_HARD_CAP:
            raise SystemExit(
                f"FAIL: entries_{si:02d}.rs would be ~{lines} lines > {SHARD_LINES_HARD_CAP} "
                f"cap — lower --shard-lines")

    if not write:
        return {"entries": len(entries), "shards": len(shards),
                "shard_ids": shard_ids, "files": {}}

    # ── coverage: the three items must exactly tile the file ───────────────
    last_end = max([w_end, e_end, t_end])
    accounted = (w_end - w_head) + (e_end - e_head) + (t_end - t_head)
    if accounted != last_end:
        raise SystemExit(
            f"FAIL: group spans ({accounted}) != item tile ({last_end}) — overlap or gap")

    # ── generate ───────────────────────────────────────────────────────────
    files: dict[str, str] = {}

    for si, ks in enumerate(shards):
        parts = [
            f"//! Entries slice {si + 1:02d} of {len(shards):02d} — rules "
            f"{ks[0] + 1}–{ks[-1] + 1} of {len(entries)} — moved VERBATIM from the\n"
            f"//! former corpus.rs monolith (2026-12-11 split, scripted by\n"
            f"//! `scripts/split_sec_corpus.py`). Append new batches to the\n"
            f"//! LAST slice or open a new one past ~{shard_lines} lines.\n"
            "\n"
            "use crate::domains::sec::{SecFamily, SecRule};\n"
            "\n"
            "/// Data table, not logic — grows with distillation batches.\n"
            "#[allow(clippy::too_many_lines)]\n"
            "pub(super) fn entries() -> Vec<SecRule> {\n    vec![\n"
        ]
        for idx, k in enumerate(ks):
            is_global_last = (si == len(shards) - 1 and idx == len(ks) - 1)
            if is_global_last:
                # the tail (the comma-line's newline + any blank lines before
                # the vec close) rides verbatim — do NOT add another newline
                parts.append(src[entries[k][0]:entries[k][1]])
                parts.append(tail_in_vec)
            else:
                parts.append(src[entries[k][0]:entries[k][1]] + "\n")
        parts.append("    ]\n}\n")
        files[f"entries_{si + 1:02d}.rs"] = "".join(parts)

    # mod.rs — w_head carries the module doc + use lines + wrapper doc/attrs/sig
    # verbatim; the wrapper fn body stays (it calls entries()). The entries fn's
    # header carries its attr + doc — kept on the generated concat fn. SecFamily
    # drops from the mod.rs use line (the slices + tests import it themselves;
    # an unused import here is a clippy -D failure).
    whead = src[w_head:w_brace]
    whead = whead.replace(
        "use super::{SecFamily, SecRule};",
        "use super::SecRule;")
    mods_block = ("\n" + "\n".join(f"mod entries_{si + 1:02d};" for si in range(len(shards)))
                  + "\n\n#[cfg(test)]\nmod tests;\n")
    use_iter = list(re.finditer(r"(?m)^use [^\n]*;\n", whead))
    ins = use_iter[-1].end() if use_iter else 0
    body = ["    let mut entries = entries_01::entries();"]
    body += [f"    entries.extend(entries_{si + 1:02d}::entries());"
             for si in range(1, len(shards))]
    body.append("    entries")
    # the entries fn's own header (attr + doc) rides above the concat body
    e_head_text = src[e_head:e_brace]
    # the header span ends right before the fn's "{" — normalize its last line
    # to the sig + brace on one line
    header = e_head_text.rstrip()
    header = re.sub(r"fn entries\s*\(\s*\)\s*->\s*Vec\s*<\s*SecRule\s*>\s*$",
                    "fn entries() -> Vec<SecRule> {", header, flags=re.M)
    concat = header + "\n" + "\n".join(body) + "\n}\n"
    wrapper_text = src[w_brace:w_end]  # "{\n    Corpus::new(entries())\n}"
    files["mod.rs"] = (whead[:ins] + mods_block + whead[ins:]
                       + wrapper_text + "\n\n"
                       + concat)

    # tests.rs — body verbatim after the {, plus the SecFamily import (the
    # monolith's tests saw SecFamily through super::*'s glob of the module's
    # own use line; mod.rs no longer imports SecFamily, so tests carry it
    # explicitly).
    pre = "use crate::domains::sec::SecFamily;\n"
    body_text = src[t_brace + 1:t_end - 1].lstrip("\n").rstrip() + "\n"
    if loose:
        body_text += "\n// ── top-level #[test] fns absorbed from the former corpus-module\n// level (the historical append bug — they sat AFTER the tests mod's\n// closing brace; moved inside by the 2026-12-11 split, verbatim)\n\n"
        body_text += "\n".join(src[a:b].strip("\n") for a, b in loose) + "\n"
    files["tests.rs"] = pre + body_text

    out_dir.mkdir(parents=True, exist_ok=True)
    for name, content in files.items():
        (out_dir / name).write_text(content, encoding="utf-8")
        scan(content)  # every generated file must itself scan clean
    src_path.unlink()
    print(f"[{label}] wrote {out_dir}/ (mod.rs + {len(shards)} slices + tests.rs), "
          f"removed {src_path}")
    return {"entries": len(entries), "shards": len(shards),
            "shard_ids": shard_ids, "files": files}


# ─────────────────────────── self-test fixture ───────────────────────────────
FIXTURE = r'''//! Seed corpus fixture — mentions build_sec_seed_corpus() in prose only.
//! Decoy prose: SecRule { and #[cfg(test)] mod tests all appear in this doc
//! comment and must NOT classify anything.

use super::{SecFamily, SecRule};
use crate::corpus::Corpus;
use crate::domains::sec::SecDomain;

/// Build the sec seed corpus (BLAKE3-committed via `Corpus<D>`).
#[must_use]
pub fn build_sec_seed_corpus() -> Corpus<SecDomain> {
    Corpus::new(entries())
}

#[allow(clippy::too_many_lines)] // the corpus IS the data
fn entries() -> Vec<SecRule> {
    vec![
        // ── rule one (Ffi; decoys in the string below) ──
        SecRule {
            rule_id: "alpha-user".to_string(),
            sec_concept: "decoy SecRule { and }, inside a normal string".to_string(),
            buggy_code: "fn a() {}\n".to_string(),
            fixed_code: "fn b() {}\n".to_string(),
            family: SecFamily::Ffi,
        },
        // ── rule two (DropLeak) ──
        SecRule {
            rule_id: "beta-user".to_string(),
            sec_concept: "plain".to_string(),
            buggy_code: "fn c() {}\n".to_string(),
            fixed_code: "fn d() {}\n".to_string(),
            family: SecFamily::DropLeak,
        },
        // ── rule three (InputValidation; multi-line escaped strings with
        //    embedded braces — the quote-aware scanner must hold) ──
        SecRule {
            rule_id: "gamma-user".to_string(),
            sec_concept: "multi".to_string(),
            buggy_code: "struct T { a: u32 }\n\nfn g() {\n    let _ = T { a: 1 };\n}\n".to_string(),
            fixed_code: "if x { y } else { z }\n".to_string(),
            family: SecFamily::InputValidation,
        },
        // ── rule four (Numerics) ──
        SecRule {
            rule_id: "delta-user".to_string(),
            sec_concept: "last".to_string(),
            buggy_code: "let x = 1;\n".to_string(),
            fixed_code: "let x = 2;\n".to_string(),
            family: SecFamily::Numerics,
        },

    ]
}


#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn smoke() {
        let corpus = build_sec_seed_corpus();
        assert_eq!(corpus.entries.len(), 4);
        assert_eq!(corpus.entries[0].rule_id, "alpha-user");
        assert_eq!(corpus.entries[3].family, SecFamily::Numerics);
    }

    #[test]
    fn decoy_string_content_is_verbatim() {
        let all = entries();
        assert!(
            all[0]
                .sec_concept
                .contains("decoy SecRule { and }, inside a normal string"),
            "the decoy braces must survive verbatim"
        );
    }
}
'''


def self_test() -> int:
    failures: list[str] = []

    def check(cond: bool, what: str) -> None:
        print(f"  {'PASS' if cond else 'FAIL'}: {what}")
        if not cond:
            failures.append(what)

    with tempfile.TemporaryDirectory() as td:
        src = Path(td) / "corpus.rs"
        out = Path(td) / "corpus"
        src.write_text(FIXTURE, encoding="utf-8")
        rep = split(src, out, expect_entries=4, shard_lines=2, write=True, label="self-test")

        check(rep["entries"] == 4, "4 entries found (the string decoys ignored)")
        check(rep["shards"] == 4, "packed into 4 shards at --shard-lines 2 (one entry each)")

        mod = (out / "mod.rs").read_text(encoding="utf-8")
        check("pub fn build_sec_seed_corpus() -> Corpus<SecDomain> {" in mod,
              "wrapper fn verbatim in mod.rs")
        check("mod entries_01;" in mod and "mod entries_02;" in mod,
              "the two slice mod decls present")
        check("#[cfg(test)]\nmod tests;" in mod, "tests mod decl present")
        check("let mut entries = entries_01::entries();" in mod
              and "entries.extend(entries_02::entries());" in mod,
              "concat body present")
        check("use super::SecRule;" in mod and "use super::{SecFamily, SecRule};" not in mod,
              "mod.rs use line narrowed to SecRule (SecFamily would be unused)")
        check("fn entries() -> Vec<SecRule> {" in mod, "concat fn present in mod.rs")

        e1 = (out / "entries_01.rs").read_text(encoding="utf-8")
        e2 = (out / "entries_02.rs").read_text(encoding="utf-8")
        e3 = (out / "entries_03.rs").read_text(encoding="utf-8")
        e4 = (out / "entries_04.rs").read_text(encoding="utf-8")
        check('rule_id: "alpha-user"' in e1 and 'rule_id: "beta-user"' not in e1,
              "slice 01 holds rule 1 only")
        check('rule_id: "delta-user"' in e4 and 'rule_id: "gamma-user"' not in e4,
              "slice 04 holds rule 4 only")
        check('decoy SecRule { and }, inside a normal string' in e1,
              "normal-string decoy content verbatim")
        check("use crate::domains::sec::{SecFamily, SecRule};" in e1
              and "use crate::domains::sec::{SecFamily, SecRule};" in e2,
              "slice files carry the SecFamily + SecRule imports")

        tests = (out / "tests.rs").read_text(encoding="utf-8")
        check("use crate::domains::sec::SecFamily;" in tests,
              "tests.rs carries the explicit SecFamily import")
        check("assert_eq!(corpus.entries.len(), 4);" in tests, "tests body verbatim")

        # every generated file re-scans clean
        ok = True
        for name in ("mod.rs", "entries_01.rs", "entries_02.rs", "tests.rs"):
            try:
                scan((out / name).read_text(encoding="utf-8"))
            except SyntaxError as exc:
                ok = False
                print(f"  FAIL: {name} does not scan clean: {exc}")
        check(ok, "all generated files scan clean (balanced braces)")

        # the concatenation must reproduce the monolith's vec region byte-for-byte
        def vec_region(text: str) -> str:
            a = text.index("    vec![\n") + len("    vec![\n")
            b = text.rindex("    ]\n}")
            return text[a:b]

        monolith_vec = vec_region(FIXTURE)
        joined = (vec_region(e1) + vec_region(e2) + vec_region(e3) + vec_region(e4))
        check(joined == monolith_vec,
              "concatenated slice bodies == the monolith's vec region byte-for-byte")

    if failures:
        print(f"self-test: {len(failures)} FAILURE(S)")
        return 1
    print("self-test: PASS")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--src", type=Path, default=DEFAULT_SRC)
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT)
    ap.add_argument("--expect-entries", type=int, default=131)
    ap.add_argument("--shard-lines", type=int, default=1800)
    ap.add_argument("--write", action="store_true", help="write corpus/ and remove corpus.rs")
    ap.add_argument("--self-test", action="store_true",
                    help="round-trip a synthetic fixture in a tempdir; touches no repo file")
    args = ap.parse_args()

    if args.self_test:
        return self_test()
    rep = split(args.src, args.out, args.expect_entries, args.shard_lines,
                args.write, "dry-run" if not args.write else "write")
    if not args.write:
        print("dry run only — rerun with --write")
    return 0


if __name__ == "__main__":
    sys.exit(main())
