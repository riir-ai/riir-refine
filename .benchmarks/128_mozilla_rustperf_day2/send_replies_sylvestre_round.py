#!/usr/bin/env python3
"""Post the seven in-thread replies to sylvestre's 2026-12-01 review on
mozilla/sccache#3025 (issue 218, the sylvestre round).

Run ONLY under the sealed send identity (G-PR4):

    kat-secret exec gh-outbound-pr --env GH_TOKEN \
      --why "send sccache PR review replies" -- \
      python3 .benchmarks/128_mozilla_rustperf_day2/send_replies_sylvestre_round.py

Idempotent: a thread this account already answered is PATCHED in place, never
double-posted. Every reply goes in_reply_to the reviewer's own comment.
"""

import json
import os
import subprocess
import sys

REPO = "mozilla/sccache"
PR = 3025
ME = "katopz"

# (in_reply_to id, body) - one per inline thread, sha once per reply.
REPLIES = [
    (
        4750580418,  # multilevel.rs:673 - the stats double count
        "Fixed - the two paths had drifted. `get` pushed the level onto `probed` "
        "before its timeout check, so a level cut by its budget was counted as a "
        "timeout and again as a miss; `get_raw`'s timeout arm continues before the "
        "push, and it counted a wrapper-reported timeout as a miss too. Both loops "
        "now share one per-level helper that marks a level probed only when it "
        "answered, so a timeout counts once (under `timeouts`) and a skip counts "
        "neither. The stats test covers both `get` and `get_raw`: a timed-out level "
        "counts timeouts 1 / misses 0, a probed miss misses 1 / timeouts 0, a "
        "skipped level neither. f63a2472",
    ),
    (
        4750580436,  # backend_backoff.rs:428 - three gated_get copies
        "Done - one generic helper now owns admit, guard, budget and outcome; the "
        "three are one-liners. c21efda8",
    ),
    (
        4750580441,  # multilevel.rs:778 - get/get_raw duplication
        "Done - shared budget + per-level helpers; `get`/`get_raw` keep only their "
        "hit handling. f63a2472",
    ),
    (
        4750580451,  # backend_backoff.rs:994 - the vacuous test
        "Removed - it called `storage.inner.get` directly and proved nothing about "
        "the wrapper. The wrapper's timeout mapping is covered by "
        "`a_full_mode_timeout_moves_the_gate_and_does_not_reset_it` through "
        "`storage.get`. c21efda8",
    ),
    (
        4750580463,  # backend_backoff.rs:970 - leftover-notes comments
        "Rewrote both to describe what the test does. c21efda8",
    ),
    (
        4750580478,  # backend_backoff.rs:432 - long comments
        "Trimmed throughout - the guard contract now lives only on `ReadGuard`; "
        "module, `GateState`, `try_admit` and test comments are cut down (the "
        "`try_admit` state table stays). c21efda8",
    ),
    (
        4750580489,  # multilevel_test.rs:2178 - duplicated test levels
        "Shared - the chain tests now use `CountingLevel`/`SlowMissingLevel` from a "
        "`test_levels` module in backend_backoff.rs (with `put_entry`, and a "
        "stalling `get_raw` the raw-path stats test needs); the `Chain*` copies "
        "are gone. c21efda8",
    ),
]


def gh(*args, stdin=None):
    result = subprocess.run(
        ["gh", "api", *args],
        input=stdin,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        sys.exit(f"gh api failed: {result.stderr.strip()}")
    return json.loads(result.stdout) if result.stdout.strip() else {}


def main():
    if not os.environ.get("GH_TOKEN"):
        sys.exit("refusing: GH_TOKEN unset (run under kat-secret exec gh-outbound-pr)")
    existing = gh(f"repos/{REPO}/pulls/{PR}/comments", "--paginate")
    mine = {
        c["in_reply_to_id"]: c["id"]
        for c in existing
        if c["user"]["login"] == ME and c.get("in_reply_to_id")
    }
    for parent_id, body in REPLIES:
        if parent_id in mine:
            comment_id = mine[parent_id]
            url = gh(
                "-X", "PATCH",
                f"repos/{REPO}/pulls/comments/{comment_id}",
                "--input", "-",
                stdin=json.dumps({"body": body}),
            )["html_url"]
            print(f"patched  {parent_id} -> {url}")
        else:
            url = gh(
                "-X", "POST",
                f"repos/{REPO}/pulls/{PR}/comments",
                "--input", "-",
                stdin=json.dumps({"body": body, "in_reply_to": parent_id}),
            )["html_url"]
            print(f"posted   {parent_id} -> {url}")


if __name__ == "__main__":
    main()
