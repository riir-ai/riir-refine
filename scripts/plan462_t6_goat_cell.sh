#!/bin/sh
# plan 462 T6.1 — the pinned real fix_verify GOAT cell (behav_verify).
#
# Pre-registration: .plans/462_differential_fix_verify_crash_parity.md
# §"T6.1 pre-run pins" — target tree, G2.5 floor (0.25), G6 replay N, posture,
# G2(b) comparator reading. This script EXECUTES the pins; it does not
# re-derive them. Artifacts land in the lane worktree's
# .benchmarks/plan462_t6_goat_cell/ and are collected by the landing session.
#
# Posture: EXCLUSIVE quiet rig only (bmo/amo). Never on m3.
#
# Env overrides are DEVIATIONS from the pins and must be recorded:
#   PIN462_REFINE_SHA  PIN462_BASE_SHA  PIN462_TARGET_URL  PIN462_TARGET_SHA
#   PIN462_TARGET_URL defaults to the amo pin mirror (octocrab-pin.git, branch
#   pin == the sha, pushed from m3's verified obsolete/ copy): a fresh github
#   clone CAN read the pin on m3, so the sha is intact upstream — bmo's github
#   route served a partial object set for it (v4's exit 5), so the cell clones
#   from the verified mirror instead.

set -u
# d536c34cd = the T6.1 pins commit; src/ is byte-identical to the T5 landing
# f8dd1e2d5 (everything after is docs/plan/script only) — and the tree must
# carry this script + the pins to run.
PIN462_REFINE_SHA=${PIN462_REFINE_SHA:-d536c34cd}
PIN462_BASE_SHA=${PIN462_BASE_SHA:-739835f57ead13a4bee58618eabd22ea346cae83}
PIN462_TARGET_URL=${PIN462_TARGET_URL:-ssh://katopz@100.111.186.76/Users/katopz/git/octocrab-pin.git}
PIN462_TARGET_SHA=${PIN462_TARGET_SHA:-34346515cc7bff30f102a72f2664569a4fc6a7a7}

# ---------- discover the refine clone (standard layouts only) ----------
MAIN=""; PARENT=""
for d in /git "$HOME/git"; do
  if [ -d "$d/riir-refine/.git" ]; then MAIN="$d/riir-refine"; PARENT="$d"; break; fi
done
if [ -z "$MAIN" ]; then
  echo "FATAL: no riir-refine clone under /git or ~/git" >&2
  exit 2
fi
echo "[cell] refine clone: $MAIN"

LANE="$PARENT/.plan462-t6-lane"
rm -rf "$LANE"
mkdir -p "$LANE"

# The lane worktrees resolve their ../<sibling> path deps INSIDE the lane dir
# (../katgpt-rs from .plan462-t6-lane/riir-refine is .plan462-t6-lane/katgpt-rs,
# NOT beside the clone) — the landing engine lane pattern: lay the sibling clones
# into the lane as SYMLINKS (cargo resolves path deps through links; cleanup's
# rm -rf removes the links, never the live clones). cargo reads every path
# dep's manifest at workspace load even when optional = true, so the FULL
# declared set must resolve.
for sib in katgpt-rs riir-ai riir-auth riir-infer riir-kat riir-ledger riir-llm riir-neuron-db riir-reflexer; do
  if [ -d "$PARENT/$sib" ]; then
    ln -s "$PARENT/$sib" "$LANE/$sib"
  else
    echo "FATAL: sibling $sib missing beside the clone ($PARENT/$sib)" >&2
    exit 2
  fi
done

# completion sentinel (the macOS-bash-3.2 exit-launder law): an EXIT trap
# whose last command succeeds launders an abort to 0 — the handler forces
# exit 1 unless DONE was set on the script's own last line.
DONE=""
cleanup() {
  RC=$?
  git -C "$MAIN" worktree remove --force "$LANE/riir-refine" 2>/dev/null
  git -C "$MAIN" worktree remove --force "$LANE/base" 2>/dev/null
  git -C "$MAIN" worktree prune
  rm -rf "$LANE"
  if [ -z "$DONE" ]; then
    echo "cell INCOMPLETE (exit $RC)" >&2
    exit 1
  fi
}
trap cleanup EXIT INT TERM

git -C "$MAIN" fetch origin develop >/dev/null 2>&1 || true
git -C "$MAIN" worktree add --detach "$LANE/riir-refine" "$PIN462_REFINE_SHA" || exit 2
git -C "$MAIN" worktree add --detach "$LANE/base" "$PIN462_BASE_SHA" || exit 2
WT="$LANE/riir-refine"

ART="$PARENT/.plan462-t6-artifacts"
mkdir -p "$ART"
# NOTE: the artifacts dir lives OUTSIDE the lane deliberately — the completion
# trap rm -rf's the whole lane (v6's run lost its runA/runB logs to it), and
# this dir survives cleanup for the landing session to collect.

# ---------- bench preflight (the PROVENANCE line the record quotes) ----------
if [ -x "$WT/scripts/bench_preflight.sh" ]; then
  "$WT/scripts/bench_preflight.sh" > "$ART/provenance.txt" 2>&1
  RC=$?
  echo "preflight exit $RC" >> "$ART/provenance.txt"
  cat "$ART/provenance.txt"
else
  echo "bench_preflight MISSING" > "$ART/provenance.txt"
fi

# ---------- build the two binaries (isolated target dirs) ----------
echo "[cell] building landed binary ($PIN462_REFINE_SHA + behav_verify)..."
( cd "$WT" && CARGO_TARGET_DIR="$LANE/target-landed" \
    cargo build --release --features fix_verify,behav_verify --bin cargo-refine ) \
  > "$ART/build_landed.log" 2>&1 || { tail -30 "$ART/build_landed.log"; exit 3; }
LANDED_BIN="$LANE/target-landed/release/cargo-refine"
"$LANDED_BIN" --version > "$ART/version_landed.txt" 2>&1
cat "$ART/version_landed.txt"

echo "[cell] building comparator binary ($PIN462_BASE_SHA, fix_verify only)..."
( cd "$LANE/base" && CARGO_TARGET_DIR="$LANE/target-base-bin" \
    cargo build --release --features fix_verify --bin cargo-refine ) \
  > "$ART/build_base.log" 2>&1 || { tail -30 "$ART/build_base.log"; exit 3; }
BASE_BIN="$LANE/target-base-bin/release/cargo-refine"
"$BASE_BIN" --version > "$ART/version_base.txt" 2>&1
cat "$ART/version_base.txt"

# ---------- the committed fixture battery at the cell's build (G1 legs) ------
echo "[cell] G1: the committed behav matrix (arms 1-10 incl. replay + falsifier)..."
( cd "$WT" && CARGO_TARGET_DIR="$LANE/target-landed" \
    cargo test --features behav_verify --test fix_verify_behav_matrix ) \
  > "$ART/g1_behav_matrix.log" 2>&1 || { tail -30 "$ART/g1_behav_matrix.log"; exit 4; }
grep -E 'test result' "$ART/g1_behav_matrix.log" | tee "$ART/g1_result.txt"
echo "[cell] G1b: the fix_verify failure matrix (incl. the G3 feature-off identity arms)..."
( cd "$WT" && CARGO_TARGET_DIR="$LANE/target-landed" \
    cargo test --features fix_verify --test fix_verify_failure_matrix ) \
  > "$ART/g1_failure_matrix.log" 2>&1 || { tail -30 "$ART/g1_failure_matrix.log"; exit 4; }
grep -E 'test result' "$ART/g1_failure_matrix.log" | tee "$ART/g1b_result.txt"

# ---------- the two scratch target trees (identical start state) -------------
for run in landed base; do
  git clone -q --branch pin "$PIN462_TARGET_URL" "$LANE/tree-$run" || exit 5
  git -C "$LANE/tree-$run" rev-parse HEAD | grep -q "$PIN462_TARGET_SHA" || { echo "FATAL: tree-$run HEAD != the pinned sha" >&2; exit 5; }
done

# cell hygiene: no wallet gate, no auto-corpus lease refresh, no update check
export RIIR_REFINE_KAT_GATE=0
export RIIR_REFINE_AUTO_CORPUS=0
export RIIR_REFINE_UPDATE_CHECK=0
export RIIR_REFINE_YES=1

# ---------- run A: the landed binary, behav armed (the VALUE run) ------------
echo "[cell] run A: landed fix_verify+behav_verify over the pinned tree..."
( cd "$LANE/tree-landed" && \
  RIIR_REFINE_BEHAV_VERIFY=1 \
  RIIR_REFINE_BEHAV_SUBPROCESS=1 \
  "$LANDED_BIN" fix . ) > "$ART/runA_fix.log" 2>&1
echo "run A exit $?" >> "$ART/runA_fix.log"
( cd "$LANE/tree-landed" && RIIR_REFINE_BEHAV_VERIFY=1 RIIR_REFINE_BEHAV_SUBPROCESS=1 \
  "$LANDED_BIN" --misses ) > "$ART/runA_misses.log" 2>&1 || true
if [ -d "$LANE/tree-landed/.refine" ]; then
  cp -R "$LANE/tree-landed/.refine" "$ART/runA_refine_dir"
fi
git -C "$LANE/tree-landed" diff > "$ART/runA_diff.patch" 2>/dev/null || true
git -C "$LANE/tree-landed" --no-pager diff --stat > "$ART/runA_diffstat.txt" 2>/dev/null || true

# ---------- run B: the comparator (G2(b) baseline) ----------------------------
echo "[cell] run B: comparator fix_verify-only over the identical tree..."
( cd "$LANE/tree-base" && "$BASE_BIN" fix . ) > "$ART/runB_fix.log" 2>&1
echo "run B exit $?" >> "$ART/runB_fix.log"
if [ -d "$LANE/tree-base/.refine" ]; then
  cp -R "$LANE/tree-base/.refine" "$ART/runB_refine_dir"
fi
git -C "$LANE/tree-base" diff > "$ART/runB_diff.patch" 2>/dev/null || true
git -C "$LANE/tree-base" --no-pager diff --stat > "$ART/runB_diffstat.txt" 2>/dev/null || true

# ---- the G6 real-run record -------------------------------------------
# The replay MACHINERY is the committed test-form (arms 7-8 above: byte-identity
# + corrupted-digest falsifier + the UNSEEN arm 9). Real-run rows (if any)
# persist their counterexample trios in the intake rows; the pair texts live
# only in-process, so a real-row replay is adjudicated from this record —
# zero behavioral reverts reads G6 UNSEEN per the plan's own arm.
grep -cF '**outcome:** reverted' "$ART"/runA_refine_dir/misses/behav/*.md \
  > "$ART/g6_real_rows.txt" 2>/dev/null || echo "0" > "$ART/g6_real_rows.txt"

echo "[cell] DONE — artifacts in $ART"
ls -la "$ART"
DONE=1
exit 0
