#!/usr/bin/env python3
"""T1.1 ground-truth extraction for plan 453 (compose screen).

Extracts the ground-truth positive set — every FACE / rider / compose record
in the corpus note surfaces — and normalizes it to (owner rule, face) rows.

Owner resolution v2 (surface-based; 2026-12-10): a FACE marker belongs to the
rule whose RESOLVED note surface carries it — the rule's own `context_notes`
value, whether written inline (`Some("...")`) or through a local variable
(`let notes = "..."; ... context_notes: Some(notes)`). The v1 extractor
attributed by raw file-order rule_id spans, which MIS-ATTRIBUTES the
local-var-notes rules (the marker's byte offset precedes the consuming
literal, so the previous literal was named). The v1 fixture carried 4 such
rows; this surface-based pass is the correction (disclosed in plan 453).

Normalization rule (the plan's T1.1): one row per (owner rule, face) pair;
the face row carries the FACE's own quoted instance name where the note
names one (the mined quote's subject), else the batch provenance. The
fixture is a DATA table — it asserts nothing; Phase 2's screen adjudicates
against it.
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DOMAINS = ROOT / "src" / "domains"
OUT = ROOT / "assets" / "compose_screen_pairs_v1.jsonl"

# "FACE (Batch N, Plan P / Research R, <desc>)" — the canonical comma
# spelling the corpus's FACE records carry (the census's tolerant family is
# broader; the fixture pins the strict triple so the window search in the
# Rust screen resolves deterministically).
FACE_RE = re.compile(
    r"\bFACE \(Batch (\d+),\s*Plan (\d+)\s*/\s*Research (\d+),\s*([^)]*?)\)\s*[:：]\s*",
    re.S,
)

RULE_ID_RE = re.compile(r'rule_id:\s*"([a-z0-9][a-z0-9-]+)"')

# A local note variable: `let notes = "...".to_string();` /
# `let notes = r#"..."#.to_string();` (the `.to_string()` is optional in
# the match — the corpus carries both shapes).
LET_NOTES_RE = re.compile(
    r'let\s+(\w+)\s*=\s*(r#*")((?:.(?!"#))*.)?"#\s*(?:\.\s*to_string\(\))?\s*;', re.S
)
LET_NOTES_PLAIN_RE = re.compile(
    r'let\s+(\w+)\s*=\s*"((?:[^"\\]|\\.)*)"\s*(?:\.\s*to_string\(\))?\s*;', re.S
)


def rule_spans(text: str):
    """(rule_id, start_offset, end_offset) per PerfRule/GpuRule literal."""
    return [(m.group(1), m.start(), m.end()) for m in RULE_ID_RE.finditer(text)]


def rule_body(text: str, spans, j: int) -> str:
    """The literal's body: from this rule_id to the next."""
    _, s, e = spans[j]
    nxt = spans[j + 1][1] if j + 1 < len(spans) else len(text)
    return text[e:nxt]


def inline_note(body: str) -> str | None:
    """The literal's inline `Some("...")` note value (the `.to_string()`
    and a trailing comma inside the Some are tolerated; raw-string hash
    counts are honored via the backreference — an `r##"…"##` note may
    legally contain `"#`)."""
    m = re.search(
        r'context_notes:\s*Some\(\s*r(#*)"(.*?)"\1\s*(?:\.\s*to_string\(\))?\s*,?\s*\)',
        body,
        re.S,
    )
    if m:
        return m.group(0)
    m = re.search(
        r'context_notes:\s*Some\(\s*"((?:[^"\\]|\\.)*)"\s*(?:\.\s*to_string\(\))?\s*,?\s*\)',
        body,
        re.S,
    )
    if m:
        return m.group(0)
    return None


def gpu_concept_note(body: str) -> str | None:
    """The literal's inline `gpu_concept: "..."` value (the kernel corpus's
    face-carrying surface)."""
    m = re.search(r'gpu_concept:\s*"((?:[^"\\]|\\.)*)"', body, re.S)
    if m:
        return m.group(0)
    m = re.search(r'gpu_concept:\s*(\w+)\s*(?:,|\))', body)
    if m:
        return f"__var__{m.group(1)}"
    return None


def var_note(body: str, text: str, literal_start: int) -> str | None:
    """The literal's `Some(notes)` value: resolve the variable through the
    nearest preceding `let <name> = "...";`."""
    m = re.search(r"context_notes:\s*Some\(\s*(\w+)\s*\)", body)
    if not m:
        return None
    name = m.group(1)
    # Nearest `let <name> =` BEFORE the literal's rule_id offset.
    best = None
    for lm in LET_NOTES_RE.finditer(text[:literal_start]):
        if lm.group(1) == name:
            best = lm
    for lm in LET_NOTES_PLAIN_RE.finditer(text[:literal_start]):
        if lm.group(1) == name:
            best = lm  # later match wins (nearest)
    return best.group(0) if best else None


def strip_string_literal(raw: str) -> str:
    """The string VALUE of a `let x = "...";` / `r#"..."#;` snippet."""
    m = re.search(r'r#*(")(?:.(?!"#))*."#', raw, re.S)
    if m:
        return m.group(0)
    m = re.search(r'"((?:[^"\\]|\\.)*)"', raw, re.S)
    return m.group(1) if m else ""


def face_subject(desc: str, body: str) -> str:
    """The face row's own name: the parenthetical's trailing descriptor (the
    batch's named variant, e.g. 'the concurrent-admission variant'), else the
    first quoted in-source instance name."""
    desc = desc.strip()
    tail = desc.rsplit("—", 1)[-1].strip() if "—" in desc else desc
    tail = tail.strip(",; ")
    if tail:
        return tail[:120]
    q = re.search(r"[\"'`]([^\"'`]{8,80})[\"'`]", body[:400])
    return (q.group(1) if q else "unnamed instance")[:120]


def main() -> int:
    rows: list[dict] = []
    seen_pairs: set[tuple[str, str]] = set()
    files_scanned = 0

    for rs in sorted(DOMAINS.rglob("entries_*.rs")):
        text = rs.read_text(encoding="utf-8", errors="replace")
        spans = rule_spans(text)
        if not spans:
            continue
        files_scanned += 1
        # Per-rule RESOLVED note surfaces (the attribution authority): the
        # perf/sec/docker/dist `context_notes` + the kernel `gpu_concept`
        # (both face-carrying surfaces).
        surfaces: list[tuple[str, str]] = []
        for j, (rid, s, _e) in enumerate(spans):
            body = rule_body(text, spans, j)
            note = inline_note(body)
            if note is None:
                note = var_note(body, text, s)
            if note is None:
                note = gpu_concept_note(body)
            surfaces.append((rid, note or ""))
        domain = (
            "kernel_opt"
            if "kernel_opt" in str(rs)
            else ("rust_perf" if "rust_perf" in str(rs) else rs.parent.parent.name)
        )
        for m in FACE_RE.finditer(text):
            batch, plan, research, desc = m.group(1), m.group(2), m.group(3), m.group(4)
            body = text[m.end(): m.end() + 900]
            owner = next(
                (rid for rid, surface in surfaces if surface and m.group(0) in surface),
                None,
            )
            if owner is None:
                print(
                    f"WARN: no owner surface for FACE at {rs.name} offset {m.start()}",
                    file=sys.stderr,
                )
                continue
            subject = face_subject(desc, body)
            key = (owner, f"{domain}:{subject}")
            if key in seen_pairs:
                continue
            seen_pairs.add(key)
            rows.append(
                {
                    "owner": owner,
                    "owner_domain": domain,
                    "face": subject,
                    "face_batch": int(batch),
                    "face_plan": int(plan),
                    "face_research": int(research),
                    "host_file": rs.name,
                    "kind": "face",
                }
            )

    # The `.docs/11_domains/*.md` batch rows: the compose-adjudication lines.
    docs = ROOT / ".docs" / "11_domains"
    doc_rows = 0
    if docs.is_dir():
        for md in sorted(docs.glob("*.md")):
            text = md.read_text(encoding="utf-8", errors="replace")
            for line in text.splitlines():
                if "compose" in line.lower() and ("FACE" in line or "face" in line):
                    # Batch-row provenance only — the .md rows restate the
                    # corpus records; the pair set is already covered by the
                    # corpus scan (the notes ARE the record). Count, don't duplicate.
                    doc_rows += 1

    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", encoding="utf-8") as fh:
        for row in rows:
            fh.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")

    print(f"files scanned: {files_scanned}")
    print(f"face pairs extracted: {len(rows)} (distinct owner×face)")
    print(f"doc-row compose mentions (restatements, not duplicated): {doc_rows}")
    print(f"wrote {OUT}")
    distinct_owners = len({r["owner"] for r in rows})
    print(f"distinct owner rules: {distinct_owners} (T1.1 floor: >= 10 distinct pairs)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
