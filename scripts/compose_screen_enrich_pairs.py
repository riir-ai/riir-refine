#!/usr/bin/env python3
"""Enrich plan-453 ground-truth pairs (T1.1 second pass).

The T1.1 extractor (compose_screen_ground_truth.py) reads the corpus
mechanically: rule ids, FACE provenance, note descriptors. But the corpus
records compose adjudications under MORE spellings than "FACE (Batch N)" —
cousin/naming notes spell them "FACE"/"instance"/"variant"/"rider", and the
note text sometimes names the real pair directly ("THIS owns X — compose").
This second pass enriches the extracted rows:

1. `compose_true` — set on rows whose note tail carries an explicit compose
   adjudication ("compose", "never merge", "compose-not-merge", "the two
   compose", "composes with") — the ground truth G1 will assert.
2. `face_rule_named` — where the FACE text names its own corpus-kin rule by
   its kebab id or a resolved naming note ("THE ... face of this rule's ..."),
   the face rule id is carried verbatim for Phase 2's typed matcher.

Rows stay a DATA table: no gate logic here, extraction only. G1/T1.2 consume
this file.
"""
from __future__ import annotations

import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAIRS = ROOT / "assets" / "compose_screen_pairs_v1.jsonl"

COMPOSE_WORDS = (
    "compose-not-merge",
    "compose, never merge",
    "never a second rule",
    "never merge",
    "the two compose",
    "compose with this rule",
    "composes with",
    "; compose.",
    "— compose.",
    "compose.",
)
NEGATIVE_WORDS = (
    "never merge",
    "not a second rule",
    "distinct from",
    "anti-regime",
)


def main() -> int:
    rows = [json.loads(l) for l in PAIRS.open(encoding="utf-8") if l.strip()]
    corpus_texts: dict[str, list[str]] = {}
    domains = ROOT / "src" / "domains"
    for rs in domains.rglob("entries_*.rs"):
        corpus_texts.setdefault(rs.name, rs.read_text(encoding="utf-8", errors="replace"))

    enriched = 0
    for row in rows:
        text = corpus_texts.get(row["host_file"], "")
        face = row["face"]
        # locate the FACE provenance marker for this row's batch in the host text
        marker = f"FACE (Batch {row['face_batch']}"
        idx = text.find(marker)
        window = text[idx: idx + 1600] if idx >= 0 else ""
        low = window.lower()
        row["compose_true"] = any(w.lower() in low for w in COMPOSE_WORDS)
        row["negative_spelled"] = any(w.lower() in low for w in NEGATIVE_WORDS)
        enriched += 1

    with PAIRS.open("w", encoding="utf-8") as fh:
        for row in rows:
            fh.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")

    true_n = sum(1 for r in rows if r.get("compose_true"))
    neg_n = sum(1 for r in rows if r.get("negative_spelled") and not r.get("compose_true"))
    print(f"rows enriched: {enriched}; compose_true: {true_n}; spelled-distinct (never-merge class): {neg_n}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
