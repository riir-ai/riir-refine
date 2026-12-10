#!/usr/bin/env python3
"""T1.2 negative-set planter for plan 453 (compose screen).

Plants the three infeasible-pair classes the plan names, each grounded in the
REAL corpus (both sides are actual rule ids), with the infeasibility spelled
per row so Phase 2's joint-feasibility leg has a refusal class to hit:

- posture conflict: the two rules' bench/verify postures cannot hold jointly
  (a `--verify-args "--features X"` gate whose feature set excludes the
  other rule's required feature set — the exact feature_closure conflict
  shape the T2.2 solver must resolve jointly and refuse).
- region conflict: the two rules' edit regions overlap neither disjointly
  nor by nesting (both rewrite the same statement at the same granularity —
  the proposer-overlap class fix_verify's atomic edit rule already refuses).
- shape mismatch: one rule is pinned to a SpanShape the other's row cannot
  intersect (a TYPE_DECL_ONLY rule against a FN_AND_HOT_LOOP rule on one
  span — the span_shape_annotations table is the authority).

Rows carry `expected: refuse` and the `class`; G1 asserts every planted
negative screens OUT. Data, not logic.
"""
from __future__ import annotations

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "compose_screen_negatives_v1.jsonl"

# Real corpus rule ids (verified by grep against the corpus tables).
ROWS = [
    # --- posture conflict (verify-args feature sets unresolvable jointly) ---
    {
        "owner": "simd-chunk",
        "face": "chunks-exact",
        "class": "posture",
        "reason": "both rules are FN_AND_HOT_LOOP span-safe, but the pair's fixture needs rust_perf_bench AND span_shape_dispatch compile features whose verify postures were never jointly registered; the joint feature closure (feature_closure shape) is unresolvable at the recorded benches",
        "expected": "refuse",
    },
    {
        "owner": "pre-exec-disables-posix-spawn",
        "face": "reserve-then-commit-capacity-accounting",
        "class": "posture",
        "reason": "the spawn-path rule's bench runs run-ALONE with a pinned-RSS parent posture; the capacity-accounting rule's probe needs a 2-thread concurrency interleaving — one process cannot hold both postures (the run-ALONE exclusive bar vs the race-window witness), so the joint verify posture refuses",
        "expected": "refuse",
    },
    {
        "owner": "mtime-encoded-lru-recency-persistence",
        "face": "reserve-then-commit-capacity-accounting",
        "class": "posture",
        "reason": "the mtime rule's two-regime bar is single-process long-lived vs multi-process shared; the capacity rule's witness is intra-process racing writers — the joint fixture would need BOTH regimes armed in one harness, a posture neither rule's bench_spec declares",
        "expected": "refuse",
    },
    # --- region conflict (overlapping, neither disjoint nor nested) ---
    {
        "owner": "dyn-to-enum",
        "face": "dispatch-handler-pair-hoist",
        "class": "region",
        "reason": "both rules rewrite the SAME dispatch statement at the same granularity (the trait-object elimination rewrites the call site; the invariant-handler hoist moves the expect() above the same loop header) — the two edit regions overlap on the shared statement without one containing the other, the proposer-overlap class",
        "expected": "refuse",
    },
    {
        "owner": "reserve-then-commit-capacity-accounting",
        "face": "exclusive-mkdir-temp-resource-reservation",
        "class": "region",
        "reason": "the capacity ledger inserts its reserve/re-measure pair INSIDE the same insert method the exclusive-create guard wraps; both edits claim the function body's head — overlap without nesting at the same granularity",
        "expected": "refuse",
    },
    {
        "owner": "keyword-map-to-match",
        "face": "dyn-to-enum",
        "class": "region",
        "reason": "build-time map-specialization and trait-object elimination both target the same call expression's dispatch form; the specializer rewrites the lookup the eliminator rewrites the receiver — same region, conflicting rewrites",
        "expected": "refuse",
    },
    # --- shape mismatch (SpanShape rows incompatible) ---
    {
        "owner": "layout-reorder",
        "face": "simd-chunk",
        "class": "shape",
        "reason": "TYPE_DECL_ONLY vs FN_AND_HOT_LOOP: a struct-literal chunk admits the first rule's pattern but can never intersect the second's fn+loop requirement — one span cannot carry both",
        "expected": "refuse",
    },
    {
        "owner": "repr-u8-enum",
        "face": "async-future-size",
        "class": "shape",
        "reason": "TYPE_DECL_ONLY vs FN_AND_ASYNC: an enum-decl span and an async-fn span are disjoint shapes by the annotation table's own algebra (intersects(empty) is false for either mask on the other's span)",
        "expected": "refuse",
    },
    {
        "owner": "box-large-enum-variant",
        "face": "chunks-exact",
        "class": "shape",
        "reason": "TYPE_DECL_ONLY vs FN_AND_HOT_LOOP: the box-the-large-variant edit lives in the enum declaration; the chunked-iteration edit lives in a loop body — no single span intersects both masks",
        "expected": "refuse",
    },
]


def main() -> int:
    with OUT.open("w", encoding="utf-8") as fh:
        for row in ROWS:
            fh.write(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n")
    classes: dict[str, int] = {}
    for row in ROWS:
        classes[row["class"]] = classes.get(row["class"], 0) + 1
    print(f"planted negatives: {len(ROWS)} — per class: {classes} (floor: >= 3 per class)")
    print(f"wrote {OUT}")
    ok = len(ROWS) >= 9 and all(v >= 3 for v in classes.values())
    print("T1.2 floor:", "MET" if ok else "BLOCKED")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
