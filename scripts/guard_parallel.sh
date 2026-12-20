#!/usr/bin/env bash
# The parallel guard driver (issue 264 — the port of plan 663's shape; the
# mmorpg-remake twin measured 3429 s wall vs a ~3 h serial sum on the same
# quiet-box posture, and riir-ai's twin confirmed the port).
#
#   scripts/guard_parallel.sh                  # default groups + exclusive lane
#   scripts/guard_parallel.sh --dry-run        # print the plan, run nothing
#   scripts/guard_parallel.sh --groups "1,2|3,4" [--groups "..."]
#   scripts/guard_parallel.sh --keep           # keep lane logs under target/gate-parallel-logs
#   scripts/guard_parallel.sh --layers "1 8"   # only these ids, still lane-parallel
#
# Exit codes: 0 all green · 1 red lanes · 2 refusals (usage, coverage, disk,
# racing guard) · 3 ENVIRONMENT-RETRY (the workspace graph did not resolve —
# a torn sibling copy or a concurrent sync racing the spawn; no code verdict
# exists; settle the siblings and re-run).
# The shape: N lanes, each `CARGO_TARGET_DIR=<own dir> ./scripts/ci_feature_guard.sh
# --layers <group>`, run concurrently and waited; the wall-clock-free
# exclusive lane (empty here — see below) would run alone after.
#
# Lane dirs: `<target>/gate-lane<N>` hold each lane's CARGO_TARGET_DIR. The
# warm base (this repo's guard builds the dev profile — target/debug) is
# cloned with `cp -c` (APFS clonefile — CoW, seconds, zero extra space until
# the dirs diverge) when a warm base exists; else empty (the lane pays the
# cold dep-tree compile once). The default `target` keeps serving the serial
# gate unchanged.
#
# Keep-going: the guard itself is FAIL-FAST by law (a red aborts its lane and
# the lane log names the layer via the GUARD REDS line) — a lane that died
# without finishing reports ABORTED with its ✗ lines; every red lane's log
# tail is surfaced by the final summary.
# Timing: after the run the driver prints a per-layer ⏱ table (slowest
# first, with its lane) and writes it to <logdir>/layer_timings.tsv — the
# data DEFAULT_GROUPS is rebalanced from (critical path = the slowest lane;
# v1 groups are a FIRST BALANCE — rebalance after the first full-gate run
# on a quiet box).
#
# Verdict: the driver exits 0 only when EVERY lane exited 0 and every lane log
# reached its own completion line. The aggregate `ALL LAYERS GREEN (parallel
# driver)` is printed ONLY in that case — it is the whole-gate verdict when the
# groups cover every layer id disjointly (the driver asserts coverage before
# spawning). A premature death of the driver itself forces exit 1 via the
# completion sentinel (the trap-launder law: an EXIT trap whose last command
# succeeds must never launder an abort into a pass).
#
# Layer ids are READ from the guard's own VALID_LAYERS line — never retyped
# here (the retyped copy went stale in mmorpg-remake at a new layer: the guard
# grew a layer, this file's coverage loop walked its own shorter list, and the
# whole-gate verdict printed over a layer no lane ran). A guard layer no group
# names is NOT a refusal: it rides the EXCLUSIVE lane (alone is always sound,
# it only costs wall time) and the plan says so — place it in a group once it
# is measured.
#
# GROUPING LAW: layer 5d parses layer 5c's RUNLOG tee — the two always share
# a lane (they do: lane 1 of DEFAULT_GROUPS). Splitting them reds 5d's
# instrument check against an empty log.
#
# `--layers <ids>` narrows every lane to the named ids (the lane a layer rides
# never changes, so warm lane dirs stay warm). A lane left empty is not
# spawned. A narrowed run ends with SELECTED PARALLEL PASS COMPLETE — it is
# never a whole-gate verdict.
#
# Wall-clock census: EMPTY exclusive lane. Layer 5c's 3600 s is a wedge
# budget (a timeout that names the hung target), not a bar; no layer carries
# a latency assertion, so no row needs the box alone. The lanes DO share the
# repo checkout (only the target dirs are per-lane) — that is sound because
# every layer's tests are hermetic about in-tree state by this repo's
# standing convention (env-redirected scratch: RIIR_REFINE_INDEX_CACHE_DIR,
# the planted-record gates' temp stores); the serial gate relies on the same
# convention whenever a dev runs a second cargo lane beside it. If a layer
# ever grows real wall-clock bars OR an in-tree writer, it moves to the
# exclusive lane (alone is always sound) — do not widen the lanes instead.
#
# Disk: the campaign's PROJECTED write footprint must fit — warm-base size ×
# every cloning/building lane (parallel + exclusive) ×
# GUARD_PARALLEL_BUILD_FACTOR (tenths, default 25 = clone 1× + cold-build
# headroom 1.5×), floored at GUARD_PARALLEL_MIN_FREE_GB (20). The i723 ENOSPC
# incident (2026-12-02): clones + concurrent cold dev compiles consumed the
# disk mid-campaign and every lane died — the static pre-clone floor could
# not see the projection. Refuses BEFORE the clones, naming the arithmetic. The peak is transient: at gate close the lane target trees are torn
# down (the next campaign re-clones them from the warm base in seconds, APFS
# CoW), so a campaign no longer leaves dead gate-lane trees behind.
# GUARD_PARALLEL_KEEP_TARGETS=1 (the exact literal) keeps the trees for
# inspection; a mid-run abort keeps them too (children may still hold the
# trees' cargo locks, and the trees are the abort's evidence).
#
# Count floors are per-layer and each layer runs in exactly one lane, so the
# grouping moves no floor and no verdict text.
set -euo pipefail
cd "$(dirname "$0")/.."

PARALLEL_COMPLETED=0
VALIDATION_DONE=0
KEEP_LOGS=0
DRY_RUN=0
GROUP_ARGS=""
SUBSET=""
parallel_cleanup() {
    pc_st=$?
    if [ "$PARALLEL_COMPLETED" != "1" ]; then
        # Kill every child lane (and their cargo trees) before reporting.
        if [ -n "${PARALLEL_PIDS:-}" ]; then
            # shellcheck disable=SC2086  # deliberate split: pids, no spaces
            kill ${PARALLEL_PIDS//-/} 2>/dev/null || true
            sleep 1
            # shellcheck disable=SC2086
            kill -9 ${PARALLEL_PIDS//-/} 2>/dev/null || true
        fi
        if [ "$pc_st" = "0" ]; then
            echo "✗ guard_parallel ABORTED mid-run while reporting success — forcing exit 1 (the completion-sentinel law)." >&2
            exit 1
        fi
        if [ "$VALIDATION_DONE" = "1" ]; then
            # a genuine mid-run death (a set -e trip, a signal) — never launder it
            echo "✗ guard_parallel ABORTED mid-run (exit $pc_st) — see the output above." >&2
            exit 1
        fi
        # before validation completed: a deliberate refusal (usage, --groups
        # validation, the racing-guard check) — pass its own status through
    fi
    exit "$pc_st"
}
trap parallel_cleanup EXIT
PARALLEL_PIDS=""
LANE_DIRS=""   # newline-separated lane target dirs — the gate-close teardown list
RED_SUMMARY=""   # "lane<i>: <ids>" rows, one per red lane

# lane_reds <log> <lane-name>: append the lane's red layer ids (from the
# guard's own `GUARD REDS:` line) to RED_SUMMARY; a lane that died without
# that line is reported ABORTED — never folded into a layer list.
lane_reds() {
  local reds
  reds="$(sed -n 's/^GUARD REDS: //p' "$1" 2>/dev/null | tail -1)"
  if [ -n "$reds" ]; then
    RED_SUMMARY="$RED_SUMMARY
  $2: $reds"
  else
    RED_SUMMARY="$RED_SUMMARY
  $2: ABORTED with no GUARD REDS line (see its log tail above)"
  fi
}

# ── gate-close teardown: the lane target trees are rm'd at verdict close —
# the next campaign re-clones them from the warm base in seconds (APFS CoW),
# so keeping them only re-accumulates profile trees per lane on the box. The
# list is explicit (recorded by ensure_lane_dir), never a gate-* glob: that
# would eat gate-parallel-logs. Sized before removal so the reclaimed figure
# is measured, not asserted.
teardown_lane_targets() {
  if [ "$DRY_RUN" -eq 1 ] || [ "${GUARD_PARALLEL_KEEP_TARGETS:-0}" = "1" ]; then
    return 0
  fi
  [ -n "$LANE_DIRS" ] || return 0
  local d dk n=0 total_k=0
  while IFS= read -r d; do
    [ -n "$d" ] || continue
    dk="$(du -sk "$d" 2>/dev/null | awk '{print $1}')"
    total_k=$((total_k + ${dk:-0}))
    rm -rf "$d"
    n=$((n + 1))
  done <<EOF
$LANE_DIRS
EOF
  echo "── teardown: removed $n lane target tree(s) (≈$((total_k / 1048576)) GiB) — the next campaign re-clones them from the warm base in seconds; GUARD_PARALLEL_KEEP_TARGETS=1 keeps them"
}

usage() { echo "usage: guard_parallel.sh [--groups 'a|b|...'] [--layers 'ids'] [--keep] [--dry-run]" >&2; }

while [ $# -gt 0 ]; do
  case "$1" in
    --keep) KEEP_LOGS=1 ;;
    --dry-run) DRY_RUN=1 ;;
    --groups)
      [ $# -ge 2 ] || { echo "✗ --groups needs 'g1|g2|...'" >&2; exit 2; }
      GROUP_ARGS="$2"; shift ;;
    --groups=*) GROUP_ARGS="${1#--groups=}" ;;
    --layers)
      [ $# -ge 2 ] || { echo "✗ --layers needs an id list" >&2; exit 2; }
      SUBSET="${SUBSET:+$SUBSET,}$2"; shift ;;
    --layers=*) SUBSET="${SUBSET:+$SUBSET,}${1#--layers=}" ;;
    *) usage; exit 2 ;;
  esac
  shift
done

# ── the exclusive lane (the wall-clock census) ──────────────────────────
# EMPTY: no layer in this repo carries a wall-clock bar (layer 5c's 3600 s
# is a wedge budget — a timeout that names the hung target — never a bar).
# A layer that grows a latency assertion or an in-tree writer joins HERE,
# alone; never a parallel group (see the census note in the header).
EXCLUSIVE_LAYERS=""

# ── default groups (v1, KEPT by measurement — issue 264 attempt 4,
# 2026-12-01, amo: lane1 5c+5d ≥ 2985 s and still inside 5c when it aborted,
# vs lane2 346 s · lane3 329 s · lane4 104 s · lane5 64 s (+9). 5c alone was
# the critical path; issue 267 cut 5c's own cost — the probe cache, the
# sweep #[ignore], and 5c at opt-level 1 — and the re-read (amo, 2026-12-01)
# is BALANCED: 5c 389 s · lane2 330 s · lane3 317 s · lane4 89 s · lane5
# 100 s, wall 389 s, all green; the groups stay). Balance law: the compile
# megas never share a lane — 5c (the all-features-minus-pins test sweep,
# the guard's dominant cost) owns lane 1 and carries 5d on the GROUPING LAW
# (5d parses 5c's RUNLOG); 3 (cargo-hack's ~30 per-feature configs) owns a
# lane; 4+5a (all-features check + clippy at both extremes) share the
# all-features profile family; the tests-medium lane carries 5b+5b2+5t; the
# light lane carries the two cheap checks, the two text gates, pins and the
# bin-combo matrix.
DEFAULT_GROUPS="5c,5d|5b,5b2,5t|3|4,5a|1,2,6,7,8,9"

if [ -n "$GROUP_ARGS" ]; then
  PARALLEL_GROUPS="$GROUP_ARGS"
else
  PARALLEL_GROUPS="$DEFAULT_GROUPS"
fi

# ── the id set: READ from the guard, never retyped ──────────────────────
GUARD="scripts/ci_feature_guard.sh"
VALID_LAYERS="$(sed -n 's/^VALID_LAYERS="\(.*\)"$/\1/p' "$GUARD")"
[ -n "$VALID_LAYERS" ] \
  || { echo "✗ could not read the VALID_LAYERS line from $GUARD — the driver would validate against nothing. Refusing." >&2; exit 2; }
# The same stale-list hazard one hop down: a layer block whose id never
# reached VALID_LAYERS runs in the unselected serial gate and in NO lane here.
# The two id sets must agree before any lane is trusted.
BLOCK_IDS="$(grep -o '^if want_layer "[^"]*"' "$GUARD" | sed 's/.*"\(.*\)"/\1/' | sort | tr '\n' ' ')"
LIST_IDS="$(printf '%s\n' $VALID_LAYERS | sort | tr '\n' ' ')"
[ "$BLOCK_IDS" = "$LIST_IDS" ] \
  || { echo "✗ $GUARD: VALID_LAYERS and its want_layer blocks name different ids — a layer would run serially and in no lane. Fix the guard first." >&2
       echo "  VALID_LAYERS: $LIST_IDS" >&2; echo "  want_layer:   $BLOCK_IDS" >&2; exit 2; }
valid_id() {
  case " $VALID_LAYERS " in
    *" $1 "*) return 0 ;;
  esac
  return 1
}

# ── validate: valid ids, disjoint groups, full coverage with exclusive ──
# every id seen across groups + exclusive, each ONCE (disjointness)
SEEN=" "
for grp in $(printf '%s' "$PARALLEL_GROUPS" | tr '|' ' '); do
  [ -n "$grp" ] || { echo "✗ --groups: an empty group (a stray '|')" >&2; exit 2; }
  for id in $(printf '%s' "$grp" | tr ',' ' '); do
    valid_id "$id" || { echo "✗ group '$grp': unknown layer id '$id'" >&2; exit 2; }
    case "$SEEN" in
      *" $id "*) echo "✗ layer $id appears in MORE THAN ONE group — groups must be disjoint (two lanes racing one layer is the hazard this driver exists to prevent)" >&2; exit 2 ;;
    esac
    SEEN="$SEEN$id "
  done
done
for id in $(printf '%s' "$EXCLUSIVE_LAYERS" | tr ',' ' '); do
  valid_id "$id" || { echo "✗ exclusive: unknown layer id '$id'" >&2; exit 2; }
  case "$SEEN" in
    *" $id "*) echo "✗ layer $id is in a parallel group AND the exclusive lane" >&2; exit 2 ;;
  esac
  SEEN="$SEEN$id "
done
# coverage: a guard layer no group names rides the exclusive lane (alone is
# always sound) — the verdict never prints over a layer no lane ran.
UNPLACED=""
for id in $VALID_LAYERS; do
  case "$SEEN" in
    *" $id "*) ;;
    *) UNPLACED="$UNPLACED $id"; EXCLUSIVE_LAYERS="$EXCLUSIVE_LAYERS,$id"; SEEN="$SEEN$id " ;;
  esac
done

# ── --layers: narrow every lane to the named ids ────────────────────────
if [ -n "$SUBSET" ]; then
  for id in $(printf '%s' "$SUBSET" | tr ',' ' '); do
    valid_id "$id" || { echo "✗ --layers: unknown layer id '$id' (valid: $VALID_LAYERS)" >&2; exit 2; }
  done
fi
narrow() {
  # $1 = a comma list; prints the members --layers kept (all of them when no
  # --layers was passed), comma-joined; "-" when none survive.
  local out="" id
  for id in $(printf '%s' "$1" | tr ',' ' '); do
    if [ -n "$SUBSET" ]; then
      case " $(printf '%s' "$SUBSET" | tr ',' ' ') " in
        *" $id "*) ;;
        *) continue ;;
      esac
    fi
    out="${out:+$out,}$id"
  done
  printf '%s' "${out:--}"
}
LANE_GROUPS=""   # one word per lane, "-" = nothing to run in that lane
for grp in $(printf '%s' "$PARALLEL_GROUPS" | tr '|' ' '); do
  LANE_GROUPS="$LANE_GROUPS $(narrow "$grp")"
done
EXCLUSIVE_RUN="$(narrow "$EXCLUSIVE_LAYERS")"

VALIDATION_DONE=1

N_LANES=0
N_LIVE=0
PLAN=""
for grp in $LANE_GROUPS; do
  N_LANES=$((N_LANES + 1))
  if [ "$grp" = "-" ]; then
    PLAN="$PLAN
  lane $N_LANES: nothing selected — not spawned"
  else
    N_LIVE=$((N_LIVE + 1))
    PLAN="$PLAN
  lane $N_LANES (target/gate-lane$N_LANES): $grp"
  fi
done
if [ "$EXCLUSIVE_RUN" = "-" ]; then
  PLAN="$PLAN
  exclusive lane: nothing selected — not spawned"
else
  PLAN="$PLAN
  exclusive lane (target/gate-exclusive — runs after, alone): $EXCLUSIVE_RUN"
fi

echo "── guard_parallel: $N_LIVE parallel lane(s) + the exclusive lane"
printf '%s\n' "$PLAN"
if [ -n "$UNPLACED" ]; then
  echo "⚠ layer(s)$UNPLACED: in the guard, named by NO group — riding the exclusive lane (sound, slower). Add them to a group once measured."
fi
if [ "$N_LIVE" -eq 0 ] && [ "$EXCLUSIVE_RUN" = "-" ]; then
  echo "✗ --layers selected nothing to run" >&2
  VALIDATION_DONE=0
  exit 2
fi
# Free space is read on the filesystem the lanes WRITE to (CARGO_TARGET_DIR
# may sit on another volume): the nearest existing ancestor of the target dir.
TARGET="${CARGO_TARGET_DIR:-$PWD/target}"
DF_AT="$TARGET"
while [ ! -d "$DF_AT" ]; do DF_AT="$(dirname "$DF_AT")"; done
FREE_GB=$(( $(df -Pk "$DF_AT" | tail -1 | awk '{print $4}') / 1048576 ))
# load read: `uptime` is absent on Windows git-bash — degrade to n/a, never abort
LOAD_STR=$(uptime 2>/dev/null | sed 's/.*load averages*: //' || true)
echo "── box: $(sysctl -n hw.ncpu 2>/dev/null || nproc) cores, load ${LOAD_STR:-n/a}, ${FREE_GB} GiB free"

# ── write-footprint projection (the i723 ENOSPC incident, 2026-12-02) ────
# The old floor (a static free-space minimum) cannot see a campaign's
# PROJECTED footprint: the i723 incident burned 6 h to die at ENOSPC
# mid-compile. The floor a campaign needs is the projection: warm-base size
# × every lane that will clone and build (parallel lanes + the exclusive
# lane) × a build factor. Refuse when free < projection — naming the
# arithmetic, so the operator drops lane groups or frees disk instead of
# burning hours to an ENOSPC wall.
PROJ_LANES="$N_LIVE"
[ "$EXCLUSIVE_RUN" != "-" ] && PROJ_LANES=$((PROJ_LANES + 1))
BASE_PROFILES=""
BASE_TARGET="$TARGET"
for p in debug release; do
  [ -d "$BASE_TARGET/$p" ] && BASE_PROFILES="$BASE_PROFILES $p"
done
BASE_MB=0
for p in $BASE_PROFILES; do
  BG=$(du -sm "$BASE_TARGET/$p" 2>/dev/null | awk '{print $1}')
  BASE_MB=$((BASE_MB + ${BG:-0}))
done
BASE_GB=$(( BASE_MB / 1024 ))
[ "$BASE_GB" -lt 1 ] && BASE_GB=1   # a sub-GiB base still projects; never a zero-projection pass
MIN_FREE_GB="${GUARD_PARALLEL_MIN_FREE_GB:-20}"
case "$MIN_FREE_GB" in
  ''|*[!0-9]*)
    echo "✗ GUARD_PARALLEL_MIN_FREE_GB='$MIN_FREE_GB' is not a whole number of GiB — a floor that cannot be compared must not read as passed." >&2
    VALIDATION_DONE=0
    exit 2 ;;
esac
BUILD_FACTOR="${GUARD_PARALLEL_BUILD_FACTOR:-25}"   # tenths (2.5× = clone 1× + cold-build headroom 1.5×)
case "$BUILD_FACTOR" in
  ''|*[!0-9]*)
    echo "✗ GUARD_PARALLEL_BUILD_FACTOR='$BUILD_FACTOR' is not a whole number of tenths — a factor that cannot be compared must not read as passed." >&2
    VALIDATION_DONE=0
    exit 2 ;;
esac
NEED_GB=$(( BASE_GB * PROJ_LANES * BUILD_FACTOR / 10 ))
[ "$NEED_GB" -lt "$MIN_FREE_GB" ] && NEED_GB="$MIN_FREE_GB"   # the static floor stays the minimum
PROJ_NOTE=""
[ "$EXCLUSIVE_RUN" != "-" ] && [ "$N_LIVE" -gt 0 ] && PROJ_NOTE=" (incl. exclusive)"
if [ "$PROJ_LANES" -gt 0 ]; then
  echo "── disk projection: warm base ${BASE_GB} GiB × ${PROJ_LANES} lane(s)${PROJ_NOTE} × $(( BUILD_FACTOR / 10 )).$(( BUILD_FACTOR % 10 )) (clone+build) ≈ ${NEED_GB} GiB needed, ${FREE_GB} GiB free"
fi
if [ "$PROJ_LANES" -gt 0 ] && [ "$FREE_GB" -lt "$NEED_GB" ]; then
  echo "✗ ${FREE_GB} GiB free on $DF_AT, the campaign's projected footprint is ≈${NEED_GB} GiB (base ${BASE_GB} GiB × ${PROJ_LANES} lane(s) × $(( BUILD_FACTOR / 10 )).$(( BUILD_FACTOR % 10 ))); cut GUARD_PARALLEL_GROUPS to fewer lane groups or free disk. Refusing BEFORE the clones — the i723 incident burned 6 h to die at ENOSPC mid-compile (2026-12-02)." >&2
  VALIDATION_DONE=0
  exit 2
fi

if [ "$DRY_RUN" -eq 1 ]; then
  PARALLEL_COMPLETED=1
  echo "── dry run: nothing executed"
  exit 0
fi

# The static GUARD_PARALLEL_MIN_FREE_GB floor is folded into the projection
# above (it is the projection's minimum), superseding the standalone check.

# ── refuse to race a running guard/cargo in this repo ────────────────────
# (CPU contention skews the exclusive lane's wall-clock rows; two drivers
# would also fight over the lane dirs' cargo locks.)
RACING=$(pgrep -fl "$GUARD" 2>/dev/null | grep -v guard_parallel || true)
if [ -n "$RACING" ]; then
  echo "✗ a guard process is already running here:" >&2
  echo "$RACING" | sed 's/^/    /' >&2
  echo "  Run this driver alone — two drivers would fight over the lane dirs' cargo locks." >&2
  VALIDATION_DONE=0
  exit 2
fi

BASE_TARGET="$TARGET"
LOGDIR="$TARGET/gate-parallel-logs"

# ── sibling barrier (the mmorpg-remake sprint!142 shape): the lanes' first ──
# cargo read must not be the box's discovery that a sibling checkout is torn
# — a copy mid-assembly or a concurrent sync/pull racing the spawn reds every
# cargo layer and a landing receipt reads FALSIFIED for what the environment
# heals minutes later. One metadata preflight proves every path-dep sibling
# manifest readable BEFORE a lane spawns; on failure settle and re-probe; on
# exhaust refuse typed — ENVIRONMENT-RETRY, not a code red.
rm -f .gate/environment-retry
BARRIER_SETTLE="${GUARD_BARRIER_SETTLE_SECS:-20}"
case "$BARRIER_SETTLE" in
  ''|*[!0-9]*)
    echo "✗ GUARD_BARRIER_SETTLE_SECS='$BARRIER_SETTLE' is not a whole number of seconds — a settle that cannot be compared must not read as passed." >&2
    VALIDATION_DONE=0
    exit 2 ;;
esac
barrier_ok=0
for attempt in 1 2 3; do
  if cargo metadata --no-deps --format-version=1 >/dev/null 2>&1; then
    [ "$attempt" -gt 1 ] && echo "── sibling barrier: workspace resolves (attempt $attempt — a transient sibling mutation settled)"
    barrier_ok=1
    break
  fi
  echo "── sibling barrier: attempt $attempt failed — a sibling manifest is unreadable (torn copy or a concurrent sync); settling ${BARRIER_SETTLE}s" >&2
  [ "$attempt" -lt 3 ] && sleep "$BARRIER_SETTLE"
done
if [ "$barrier_ok" -ne 1 ]; then
  mkdir -p .gate
  date -u '+%Y-%m-%dT%H:%M:%SZ driver: workspace graph unresolvable at spawn (3 attempts)' > .gate/environment-retry
  echo "✗ ENVIRONMENT-RETRY: the workspace graph did not resolve after 3 attempts — no lane spawned, nothing ran, nothing is red. Settle the sibling state and re-run." >&2
  PARALLEL_COMPLETED=1
  exit 3
fi

if [ "$KEEP_LOGS" -eq 1 ]; then
  mkdir -p "$LOGDIR"
else
  LOGDIR="$(mktemp -d)"
fi
echo "── lane logs: $LOGDIR"

# ── lane dirs: clone the warm base profiles (APFS CoW), else cold ────────
# This repo's guard builds the DEV profile (no dedicated gate profile), so
# the warm base is target/debug (+ target/release when it exists).
# BASE_PROFILES/BASE_TARGET are computed early, in the write-footprint
# projection above — the pre-clone gate needs them before anything runs.
lane_dir() {
  # $1 = lane name (lane1|lane2|...|exclusive); prints the dir
  printf '%s' "$TARGET/gate-$1"
}
ensure_lane_dir() {
  # $1 = lane name
  local d p
  d="$(lane_dir "$1")"
  LANE_DIRS="$LANE_DIRS$d
"
  # The lane dir is a CARGO_TARGET_DIR, so the clones must land at
  # `$d/<profile>` — cargo never reads them off `$d` itself.
  if [ -d "$d/debug" ] || [ -d "$d/release" ]; then
    echo "── lane $1: $d exists — reusing"
    return 0
  fi
  mkdir -p "$d"
  if [ -n "$BASE_PROFILES" ]; then
    for p in $BASE_PROFILES; do
      echo "── lane $1: cloning warm $BASE_TARGET/$p (cp -c, APFS CoW) → $d/$p"
      cp -cR "$BASE_TARGET/$p" "$d/$p" || { echo "✗ clone failed for $1 ($p)" >&2; return 1; }
    done
  else
    echo "── lane $1: no warm base profile — COLD dir (the lane pays the dep-tree compile once)"
    mkdir -p "$d"
  fi
}
[ "$EXCLUSIVE_RUN" = "-" ] || ensure_lane_dir exclusive
i=0
for grp in $LANE_GROUPS; do
  i=$((i + 1))
  [ "$grp" = "-" ] || ensure_lane_dir "lane$i"
done

# (`|| lrc=$?` below: a lane subshell inherits set -e, so a red guard used
# to kill it before writing .rc — every red lane read back as rc=255.)
# ── spawn the parallel lanes ─────────────────────────────────────────────
GATE_T0=$SECONDS
i=0
FAILED_LANES=""
for grp in $LANE_GROUPS; do
  i=$((i + 1))
  if [ "$grp" = "-" ]; then
    PARALLEL_PIDS="$PARALLEL_PIDS -"
    continue
  fi
  d="$(lane_dir "lane$i")"
  log="$LOGDIR/lane$i.log"
  echo "── spawning lane $i: --layers $grp → $d (log $log)"
  ( lrc=0; CARGO_TARGET_DIR="$d" CARGO_INCREMENTAL=0 "$GUARD" --layers "$grp" > "$log" 2>&1 || lrc=$?; echo "$lrc" > "$log.rc" ) &
  PARALLEL_PIDS="$PARALLEL_PIDS $!"
done

echo "── $N_LIVE lane(s) running; waiting"
WAIT_ALL_OK=1
i=0
for grp in $LANE_GROUPS; do
  i=$((i + 1))
  [ "$grp" = "-" ] && continue
  wpid=$(printf '%s' "$PARALLEL_PIDS" | awk '{print $'"$i"'}')
  # wait per pid to collect each exit status; a lane that died signals via .rc
  wait "$wpid" || true
  rc="$(cat "$LOGDIR/lane$i.log.rc" 2>/dev/null || echo 255)"
  done_t=$(( SECONDS - GATE_T0 ))
  if [ "$rc" = "0" ] && grep -q "SELECTED PASS COMPLETE" "$LOGDIR/lane$i.log" 2>/dev/null; then
    echo "✓ lane $i PASSED (parallel phase, t+${done_t}s)"
  else
    echo "✗ lane $i FAILED (rc=$rc, t+${done_t}s) — tail of $LOGDIR/lane$i.log:" >&2
    grep '^✗' "$LOGDIR/lane$i.log" >&2 || tail -20 "$LOGDIR/lane$i.log" >&2 || true
    WAIT_ALL_OK=0
    FAILED_LANES="$FAILED_LANES $i"
    lane_reds "$LOGDIR/lane$i.log" "lane $i"
  fi
done
PARALLEL_T1=$SECONDS
echo "── parallel phase wall: $((PARALLEL_T1 - GATE_T0))s"

# ── the exclusive lane: alone, after everything else finished ───────────
if [ "$EXCLUSIVE_RUN" = "-" ]; then
  echo "·· exclusive lane not spawned — nothing selected for it"
else
  # Runs even after a red parallel lane: skipping it masks the timing rows.
  # It still runs ALONE — every parallel lane has exited by now.
  [ "$WAIT_ALL_OK" = "1" ] || echo "·· a parallel lane is red — running the exclusive lane anyway (one red must not mask the timing rows)"
  d="$(lane_dir exclusive)"
  xlog="$LOGDIR/exclusive.log"
  echo "── spawning EXCLUSIVE lane: --layers $EXCLUSIVE_RUN → $d (nothing else is running)"
  ( lrc=0; CARGO_TARGET_DIR="$d" CARGO_INCREMENTAL=0 "$GUARD" --layers "$EXCLUSIVE_RUN" > "$xlog" 2>&1 || lrc=$?; echo "$lrc" > "$xlog.rc" ) &
  XPID=$!
  wait "$XPID" || true
  xrc="$(cat "$xlog.rc" 2>/dev/null || echo 255)"
  if [ "$xrc" = "0" ] && grep -q "SELECTED PASS COMPLETE" "$xlog" 2>/dev/null; then
    echo "✓ exclusive lane PASSED (t+$((SECONDS - GATE_T0))s)"
  else
    echo "✗ exclusive lane FAILED (rc=$xrc) — its ✗ lines (or tail) from $xlog:" >&2
    grep '^✗' "$xlog" >&2 || tail -20 "$xlog" >&2 || true
    WAIT_ALL_OK=0
    FAILED_LANES="$FAILED_LANES exclusive"
    lane_reds "$xlog" "exclusive"
  fi
fi

# ── the per-layer timing table (rebalance data for DEFAULT_GROUPS) ───────
TIMINGS="$LOGDIR/layer_timings.tsv"
for lg in "$LOGDIR"/lane*.log "$LOGDIR"/exclusive.log; do
  [ -f "$lg" ] || continue
  ln="$(basename "$lg" .log)"
  # awk, not sed: BSD sed writes a literal 't' for \t in a replacement
  awk -v ln="$ln" '/^⏱ layer [^:]+: [0-9]+s$/ { id = $3; sub(/:$/, "", id); sec = $4; sub(/s$/, "", sec); printf "%s\t%s\t%s\n", sec, id, ln }' "$lg"
done | sort -rn > "$TIMINGS" || true
if [ -s "$TIMINGS" ]; then
  echo "── per-layer seconds, slowest first (layer · lane) — $TIMINGS:"
  head -12 "$TIMINGS" | awk -F'\t' '{printf "   %5ss  layer %-4s %s\n", $1, $2, $3}'
  awk -F'\t' '{t[$3]+=$1} END {for (l in t) printf "   lane sum %-10s %5ss\n", l, t[l]}' "$TIMINGS" | sort
fi

WALL=$(( SECONDS - GATE_T0 ))
# a lane that found the graph unresolvable wrote the marker (the driver
# removed any stale one before spawning) — the run carries no code verdict
# either way, so classify instead of reding.
if [ -f .gate/environment-retry ]; then
  echo "── ENVIRONMENT-RETRY: a lane classified the run environment (torn-sibling/concurrent-sync class) — the workspace graph did not resolve; no code verdict exists. Settle the siblings and re-run." >&2
  PARALLEL_COMPLETED=1
  teardown_lane_targets
  exit 3
fi
if [ "$WAIT_ALL_OK" = "1" ]; then
  echo "── guard_parallel wall: ${WALL}s ($N_LIVE parallel lane(s) + the exclusive lane)"
  PARALLEL_COMPLETED=1
  if [ -n "$SUBSET" ]; then
    echo "SELECTED PARALLEL PASS COMPLETE (layers: $SUBSET; every spawned lane passed its own SELECTED PASS COMPLETE) — a whole-gate verdict needs a run without --layers"
  else
    echo "ALL LAYERS GREEN (parallel driver — every lane passed its own SELECTED PASS COMPLETE; the lanes cover every guard layer exactly once)"
  fi
  teardown_lane_targets
  exit 0
fi
echo "── guard_parallel wall: ${WALL}s — FAILED LANES:$FAILED_LANES"
echo "── every red layer, per lane:$RED_SUMMARY"
PARALLEL_COMPLETED=1
teardown_lane_targets
exit 1
