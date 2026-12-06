#!/usr/bin/env python3
"""Post the five in-thread replies to sylvestre's 2026-12-06 review
(review 6210166068) on mozilla/sccache#3025 (issue 218, round 3).

Run ONLY under the PR author's identity (G-PR4). Either the owner is logged
into gh themselves (`gh auth status` -> katopz), or a sealed item supplies the
token. Never substitute a token that belongs to another identity.

    python3 .benchmarks/128_mozilla_rustperf_day2/send_replies_round3.py

Idempotent: a thread this account already answered is PATCHED in place, never
double-posted. Every reply goes in_reply_to the reviewer's own comment.

Refuses before posting anything unless every head commit named below is the
fork's pushed tip, so the shas in the replies can never name an unpushed commit.
"""

import json
import os
import subprocess
import sys

REPO = "mozilla/sccache"
PR = 3025
ME = "katopz"

# The commit each reply names. Checked against the fork's tip before posting.
HEAD_SHA = "ec299fd0"

# (in_reply_to id, body) - one per inline thread, sha once per reply.
REPLIES = [
    (
        4816392258,  # cache.rs - the gate wrapped the whole chain
        "You're right. The two levels had no gate of their own, so a stalled GCS "
        "was cut at its share on every lookup, and the outer gate saw the chain's "
        "`Err(LevelTimedOut)` as an answer and reset. 9bc85399 wraps each level "
        "with `chain_level` like `from_config` and adds a test that a stalled "
        "level trips its own gate while the other keeps serving.",
    ),
    (
        4816392260,  # multilevel.rs - comment contradicted the code under it
        "Dropped in 9bc85399, the code under it already said the opposite.",
    ),
    (
        4816392261,  # cache.rs - duplicate comment
        "Kept one in 9bc85399.",
    ),
    (
        4816392265,  # compiler.rs - two identical arms
        "Merged in accfe9db, with `||` like in server.rs. The log line keeps the "
        "error so the two cases stay distinct in the log.",
    ),
    (
        4816392269,  # multilevel_test.rs - name overclaims, 5 real seconds
        "Renamed to `every_level_of_a_chain_is_read_once_per_lookup` and dropped "
        "the delay to 30 ms in c9364b9b. The other tests that cut a read at its "
        "50 ms share used the same 5 s literal, so they now use a shorter stall "
        "too.",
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
    # The fork's pushed tip must be the sha the replies name.
    pr = gh(f"repos/{REPO}/pulls/{PR}")
    if not pr["head"]["sha"].startswith(HEAD_SHA):
        sys.exit(
            f"refusing: PR head is {pr['head']['sha'][:12]}, replies name "
            f"{HEAD_SHA}. Push first, or update HEAD_SHA."
        )
    # The author's account, never a token for another identity.
    me = gh("user")["login"]
    if me != ME:
        sys.exit(f"refusing: gh is authenticated as {me}, the PR author is {ME}")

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
                "-X",
                "PATCH",
                f"repos/{REPO}/pulls/comments/{comment_id}",
                "--input",
                "-",
                stdin=json.dumps({"body": body}),
            )["html_url"]
            print(f"patched  {parent_id} -> {url}")
        else:
            url = gh(
                "-X",
                "POST",
                f"repos/{REPO}/pulls/{PR}/comments",
                "--input",
                "-",
                stdin=json.dumps({"body": body, "in_reply_to": parent_id}),
            )["html_url"]
            print(f"posted   {parent_id} -> {url}")


if __name__ == "__main__":
    main()
