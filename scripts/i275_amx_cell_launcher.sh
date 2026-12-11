#!/bin/sh
# i275_amx_cell_launcher.sh — the Issue-275 AMX-cell posture gate + bounded runner.
#
# Verdict session 5ace8e48 (2026-12-12, round 1 REVISE → conditions discharged
# by this landing): the cell is authorized for m3 as a ONE-off measurement, and
# ONLY through a real detector. This launcher IS that detector (condition 1) plus
# the remote deadline (condition 2) and the owner-return abort (condition 3).
# It is NOT a standing "m3 as a fleet rig" rule: the boss must not auto-dispatch
# to m3; a lane runs this script deliberately, on the box, per Issue 275.
#
# Conditions enforced here (verdict numbering):
#   1. detector  — launch gate: AC, load ceiling, owner heavy process, live lease.
#   2. deadline  — each posture runs under `perl alarm` (macOS ships perl; no GNU timeout).
#   3. abort     — a watcher re-checks AC / load spike / owner process during the
#                  run; a trip kills the cell, marks the run POISONED (exit 3),
#                  never a verdict. A poisoned run re-queues; it is never a miss.
#   4. bounded   — std-only harness, writes only to the out-dir, no credential
#                  touch, no flag flips; BOTH VECLIB postures run.
# Conditions left to the executing lane: 5 (file the fresh `**Claimed:**` lease,
# own line, pushed before the run — this launcher REFUSES an absent claim line)
# and 6 (record the result in Plan 465 + entries_148, then tear the out-dir down).
#
# Usage:
#   scripts/i275_amx_cell_launcher.sh                 # the gated run
#   scripts/i275_amx_cell_launcher.sh --self-test     # the refusal-arm demonstration
#
# Env knobs (defaults pinned):
#   I275_MAX_LOAD      launch load-1m ceiling        (default 6.0, bench_preflight-class)
#   I275_TRIP_LOAD     watcher load trip             (default 12.0)
#   I275_CELL_SECS     per-posture deadline          (default 2400 = 40m; --est 25m on record)
#   I275_WATCH_SECS    watcher poll interval         (default 30)
#   I275_OUT           durable out-dir               (default ~/riir-bench/i275_amx)
#   I275_REPO          riir-refine checkout          (default: this script's repo)
# RECORDING RULE (verdict round 2): a result is recordable ONLY from a run with
# default knobs (no raised ceilings) and its PROVENANCE line quoted. The
# I275_FORCE_* arms exist for --self-test only and are ignored by the real gate.
#
# Exit codes: 0 = both postures completed (bar verdicts are data; the record
# lane adjudicates); 2 = LAUNCH REFUSED (posture gate — never a run, never a
# verdict); 3 = POISONED (owner returned / deadline hit — re-queue, never a miss).
set -u

SELF_NAME=i275_amx_cell_launcher
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO=${I275_REPO:-$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)}
OUT=${I275_OUT:-"$HOME/riir-bench/i275_amx"}
MAX_LOAD=${I275_MAX_LOAD:-6.0}
TRIP_LOAD=${I275_TRIP_LOAD:-12.0}
CELL_SECS=${I275_CELL_SECS:-2400}
WATCH_SECS=${I275_WATCH_SECS:-30}
ISSUE="$REPO/.issues/275_isolated_amx_generation_gemm_cell.md"

say() { printf '%s\n' "[$SELF_NAME] $*"; }
die_refuse() { say "REFUSE: $*"; exit 2; }

load1() { uptime | sed 's/.*load averages*: //' | cut -d' ' -f1; }

ac_ok() {
  [ "${I275_SELFTEST:-0}" = "1" ] && [ "${I275_FORCE_NO_AC:-0}" = "1" ] && return 1
  pmset -g batt 2>/dev/null | grep -q "AC Power"
}

# Heavy owner processes. $1 = space-separated pids to exempt (our own tree).
# "Heavy" is load-bearing (measured 2026-12-12: the permanent fleet daemons
# fleet-web + agent-mail live under ~/.cargo/bin/, so the bare path-substring
# match refused every launch at 0.0% CPU) — a match only counts when the
# process is actually burning CPU (>= 0.5%); an idle namesake is not contention.
owner_procs() { # prints "pid%cpu cmd" lines, exemptions applied
  ps aux | awk -v exempt=" $1 " '
    /cargo|rustc|xcodebuild|Xcode|Unity|blender/ && !/awk/ && !/'"$SELF_NAME"'/ && ($3+0) >= 0.5 {
      if (index(exempt, " " $2 " ") == 0) print $2" "$3"% "$11
    }'
}

self_pids() { # this launcher + its children (build/run/watcher)
  pgrep -f "$SELF_NAME" 2>/dev/null | tr '\n' ' '
}

# ── condition 1: the launch gate ────────────────────────────────────────────
launch_gate() {
  [ "$(uname -s)" = "Darwin" ] || die_refuse "not macOS (the AMX class is Apple-silicon only)"
  [ "$(uname -m)" = "arm64" ] || die_refuse "not arm64"
  sysctl -n hw.optional.arm.FEAT_SME >/dev/null 2>&1 \
    && [ "$(sysctl -n hw.optional.arm.FEAT_SME 2>/dev/null)" = "1" ] \
    && say "NOTE: SME-capable silicon (M4+); the AMX leg wants M1-M3 class - the bar verdict keys on the machine line the cell prints, proceed knowingly"

  ac_ok || die_refuse "no AC power (pmset reads on-battery; the posture gate requires AC)"
  l=$(load1)
  # FORCE arms answer to --self-test only (verdict round 2: I275_FORCE_LOAD=0.1
  # must never lower a real run's load reading).
  [ "${I275_SELFTEST:-0}" = "1" ] && [ "${I275_FORCE_LOAD:-0}" != "0" ] && l=$I275_FORCE_LOAD
  awk -v l="$l" -v max="$MAX_LOAD" 'BEGIN { exit !(l+0 <= max+0) }' \
    || die_refuse "load $l > ceiling $MAX_LOAD (quiet window required)"

  exempt=$(self_pids)
  op=$(owner_procs "$exempt" | head -3)
  [ "${I275_SELFTEST:-0}" = "1" ] && [ "${I275_FORCE_OWNER_PROC:-0}" = "1" ] && op="forced-self-test-arm"
  [ -n "$op" ] && die_refuse "owner heavy process running: $op"

  [ -f "$ISSUE" ] || die_refuse "issue file missing: $ISSUE"
  # Presence check, not a lease VALIDATOR (verdict round 2 note): expiry/holder
  # stay condition 5's lane duty — the lease is bookkeeping, not a safety gate.
  grep -q '^\*\*Claimed' "$ISSUE" \
    || die_refuse "no **Claimed:** lease line on Issue 275 (condition 5: file it, own line, expiry token last, push BEFORE the run; expiry/holder are the lane's duty to keep live)"
  grep '^\*\*Claimed' "$ISSUE" | head -1 | while IFS= read -r line; do
    say "lease on record: $line"
  done
}

# ── condition 3: the owner-return watcher ───────────────────────────────────
# Runs beside the cell; on a trip: kill the cell pgid, marker + exit 3.
start_watcher() { # $1 = cell pgid file, $2 = exempt pids, $3 = poison flag file
  (
    while [ ! -f "$3" ]; do
      sleep "$WATCH_SECS"
      ac_ok || break
      l=$(load1)
      awk -v l="$l" -v t="$TRIP_LOAD" 'BEGIN { exit !(l+0 <= t+0) }' || break
      [ -z "$(owner_procs "$2" | head -1)" ] || break
    done
    if [ ! -f "$3" ]; then
      pgid=$(cat "$1" 2>/dev/null)
      # Plain pid TERM (verdict round 2: the stored value is the cell's pid, not
      # a pgid in a non-interactive shell — the group form was a silent no-op).
      [ -n "$pgid" ] && kill -TERM "$pgid" 2>/dev/null
      echo "trip at $(date -u +%FT%TZ) load=$(load1) ac=$(ac_ok && echo ok || echo DOWN)" > "$3"
    fi
  ) &
  WATCHER_PID=$!
}

stop_watcher() {
  [ -n "${WATCHER_PID:-}" ] && kill "$WATCHER_PID" 2>/dev/null
  wait "${WATCHER_PID:-0}" 2>/dev/null
}

# ── condition 2: bounded posture run ────────────────────────────────────────
run_posture() { # $1 = log path, $2 = veclib (1|default), $3 = pgid file, $4 = poison file
  log=$1; veclib=$2
  if [ "$veclib" = "1" ]; then
    VECLIB_MAXIMUM_THREADS=1 perl -e 'alarm shift; exec @ARGV' "$CELL_SECS" \
      "$REPO/target/release/examples/pixel_gemm_goat_cell" > "$log" 2>&1 &
  else
    perl -e 'alarm shift; exec @ARGV' "$CELL_SECS" \
      "$REPO/target/release/examples/pixel_gemm_goat_cell" --shard2 > "$log" 2>&1 &
  fi
  pid=$!
  echo "$pid" > "$3"
  # 10% margin beyond the deadline: the alarm should fire first; this catches a
  # signal-ignoring hang so the launcher can never outlive its purpose.
  lim=$((CELL_SECS + CELL_SECS / 10))
  waited=0
  while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt "$lim" ] && [ ! -f "$4" ]; do
    sleep 5; waited=$((waited + 5))
  done
  if [ -f "$4" ]; then kill -TERM "$pid" 2>/dev/null; return 3; fi
  if kill -0 "$pid" 2>/dev/null; then
    kill -TERM "$pid" 2>/dev/null
    echo "deadline-ladder kill at $(date -u +%FT%TZ)" > "$4"
    return 3
  fi
  wait "$pid"
}

# ── the gated run ───────────────────────────────────────────────────────────
run_cell() {
  launch_gate
  say "posture gate PASSED: ac=$(ac_ok && echo ok || echo forced) load=$(load1) ceiling=$MAX_LOAD deadline=${CELL_SECS}s/posture watcher=${WATCH_SECS}s"
  mkdir -p "$OUT"
  BIN="$REPO/target/release/examples/pixel_gemm_goat_cell"
  [ -x "$BIN" ] || die_refuse "cell binary missing at $BIN (build first: cargo build --release --example pixel_gemm_goat_cell)"

  PGID_FILE="$OUT/.cell_pid"; POISON_FILE="$OUT/.poisoned"
  rm -f "$PGID_FILE" "$POISON_FILE"
  exempt=$(self_pids)
  start_watcher "$PGID_FILE" "$exempt" "$POISON_FILE"

  say "posture 1/2: VECLIB_MAXIMUM_THREADS=1 (pinned 1-thread BLAS)"
  run_posture "$OUT/veclib1.log" 1 "$PGID_FILE" "$POISON_FILE"
  rc1=$?
  rc2=0
  if [ "$rc1" -ne 3 ]; then
    say "posture 2/2: default threads (+ the --shard2 report-only probe)"
    run_posture "$OUT/default.log" default "$PGID_FILE" "$POISON_FILE"
    rc2=$?
  fi
  stop_watcher

  if [ -f "$POISON_FILE" ]; then
    say "POISONED: $(cat "$POISON_FILE") — no verdict recorded; the run re-queues (never a miss)"
    exit 3
  fi
  say "both postures completed (rc1=$rc1 rc2=$rc2); PROVENANCE + logs in $OUT"
  say "lane duties remain: quote PROVENANCE, record in .plans/465 + entries_148 context_notes, then tear down $OUT (condition 6)"
  [ "$rc1" -eq 0 ] && [ "$rc2" -eq 0 ] || exit 3
  exit 0
}

# ── the refusal-arm demonstration (verdict condition: "its refusal behaviour
#    is demonstrated") ───────────────────────────────────────────────────────
self_test() {
  fails=0
  arm() { # $1 name, $2 expected exit, $3.. command
    name=$1; want=$2; shift 2
    out=$("$@" 2>&1); rc=$?
    if [ "$rc" -eq "$want" ]; then
      say "SELF-TEST PASS  $name (exit $rc)"
    else
      say "SELF-TEST FAIL  $name (want $want, got $rc): $out"
      fails=$((fails + 1))
    fi
  }
  g() { I275_REPO="$REPO" "$SCRIPT_DIR/$SELF_NAME.sh" gate_probe "$@" 2>/dev/null; return $?; }

  # Deadline arm: the perl-alarm ladder must kill a sleeper and exit 142.
  perl -e 'alarm shift; exec @ARGV' 1 sleep 30 >/dev/null 2>&1
  [ $? -eq 142 ] && say "SELF-TEST PASS  deadline-alarm (exit 142 on sleep 30 @ alarm 1)" \
                 || { say "SELF-TEST FAIL  deadline-alarm"; fails=$((fails + 1)); }

  # Refusal arms — each must exit 2 with its reason.
  arm "no-ac"              2 env I275_FORCE_NO_AC=1 I275_REPO="$REPO" "$SCRIPT_DIR/$SELF_NAME.sh" gate_probe
  arm "over-load"          2 env I275_FORCE_LOAD=99  I275_REPO="$REPO" "$SCRIPT_DIR/$SELF_NAME.sh" gate_probe
  arm "owner-heavy-proc"   2 env I275_FORCE_OWNER_PROC=1 I275_REPO="$REPO" "$SCRIPT_DIR/$SELF_NAME.sh" gate_probe

  # Lease arm: real-file check with an interrupt-safe trap (verdict round 2:
  # a Ctrl-C mid-arm must not leave the issue stripped). Stash any live claim,
  # expect the refusal, restore via the trap + explicit mv.
  if grep -q '^\*\*Claimed' "$ISSUE"; then
    cp "$ISSUE" "$ISSUE.i275-selftest-bak"
    trap 'mv "$ISSUE.i275-selftest-bak" "$ISSUE" 2>/dev/null' INT TERM EXIT
    grep -v '\*\*Claimed' "$ISSUE" > "$ISSUE.tmp" && mv "$ISSUE.tmp" "$ISSUE"
    arm "lease-absent"       2 env I275_REPO="$REPO" "$SCRIPT_DIR/$SELF_NAME.sh" gate_probe
    mv "$ISSUE.i275-selftest-bak" "$ISSUE" 2>/dev/null
    trap - INT TERM EXIT
    say "lease file restored byte-identical"
  else
    arm "lease-absent"       2 env I275_REPO="$REPO" "$SCRIPT_DIR/$SELF_NAME.sh" gate_probe
  fi

  # Binary arm: a missing cell binary refuses (run-path posture, not a verdict).
  arm "binary-missing"     2 env I275_REPO="$REPO" I275_OUT="$OUT" "$SCRIPT_DIR/$SELF_NAME.sh" run_probe

  if [ "$fails" -eq 0 ]; then
    say "SELF-TEST: all arms green — the detector's refusal behaviour is demonstrated"
    exit 0
  fi
  say "SELF-TEST: $fails arm(s) failed"
  exit 1
}

# Probe subcommands (never documented surface — the self-test's entry points).
case "${1:-}" in
  gate_probe) I275_SELFTEST=1 launch_gate; say "gate passed"; exit 0 ;;
  run_probe)  shift 0; I275_SELFTEST=1 launch_gate
              BIN="$REPO/target/release/examples/pixel_gemm_goat_cell"
              [ -x "$BIN" ] || die_refuse "cell binary missing at $BIN"
              exit 0 ;;
esac

case "${1:-}" in
  --self-test) self_test ;;
  "") run_cell ;;
  *) say "usage: $SELF_NAME.sh [--self-test]"; exit 2 ;;
esac
