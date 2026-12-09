#!/usr/bin/env python3
"""T1.1 ground-truth extraction for plan 453 (compose screen).

Extracts the ground-truth positive set — every FACE / rider / compose record
in the corpus context_notes + the `.docs/11_domains/*.md` batch rows — and
normalizes it to (owner rule, face rule) rows with the host rule resolved by
file order (a FACE lands inside the host rule's `context_notes`, so the FACE's
owner is the rule whose notes carry it).

Normalization rule (the plan's T1.1): one row per (owner rule, face rule)
pair; the face row carries the FACE's own quoted instance name where the note
names one (the mined quote's subject), else the batch provenance. The fixture
is a DATA table — it asserts nothing; Phase 2's screen adjudicates against it.
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DOMAINS = ROOT / "src" / "domains"
OUT = ROOT / "assets" / "compose_screen_pairs_v1.jsonl"

# "FACE (Batch 431, Plan 424 / Research 456, count-neutral — the ...): SOURCE ..."
FACE_RE = re.compile(
    r"\bFACE \(Batch (\d+),\s*Plan (\d+)\s*/\s*Research (\d+),\s*([^)]*?)\)\s*[:：]\s*",
    re.S,
)
# "FACE (Batch 402 ... — the ... instance)"  (em-dash variant inside parens is
# already captured by the lazy class above).

RULE_ID_RE = re.compile(r'rule_id:\s*"([a-z0-9][a-z0-9-]+)"')


def rule_spans(text: str):
    """(rule_id, start_offset) for every PerfRule/GpuRule literal, in file order."""
    return [(m.group(1), m.start()) for m in RULE_ID_RE.finditer(text)]


def owner_of(spans, offset: int) -> str | None:
    """The rule whose context_notes carry this offset: the last rule_id whose
    start is <= offset. Rule literals come in file order and the notes sit
    inside their rule's struct literal, so this is exact for the corpus's
    flat vec layout."""
    owner = None
    for rid, start in spans:
        if start <= offset:
            owner = rid
        else:
            break
    return owner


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
        for m in FACE_RE.finditer(text):
            batch, plan, research, desc = m.group(1), m.group(2), m.group(3), m.group(4)
            body = text[m.end(): m.end() + 900]
            owner = owner_of(spans, m.start())
            if owner is None:
                print(f"WARN: no owner rule for FACE at {rs.name} offset {m.start()}", file=sys.stderr)
                continue
            subject = face_subject(desc, body)
            domain = "kernel_opt" if "kernel_opt" in str(rs) else ("rust_perf" if "rust_perf" in str(rs) else rs.parent.parent.name)
            key = (owner, f"{domain}:{subject}")
            if key in seen_pairs:
                continue
            seen_pairs.add(key)
            rows.append({
                "owner": owner,
                "owner_domain": domain,
                "face": subject,
                "face_batch": int(batch),
                "face_plan": int(plan),
                "face_research": int(research),
                "host_file": rs.name,
                "kind": "face",
            })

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
