#!/bin/bash
# Plan 429 bench 175 — the quiet-window latency re-cell on bmo. The ONE job the
# rig queue runs (`agent-mail rig run bmo --exclusive --est 20m --timeout 40m --
#   bash run_bmo_cell.sh`); everything happens inside it, on an EMPTY quiet rig:
#   0 transport integrity (sha256) + an independent BLAKE3 re-verify of every
#     shipped artifact against MANIFEST.blake3 (computed on m3)
#   1 the runtime, PINNED to 1.7.1 (the version m3's venue ran)
#   2 the custom kernel (CONFIG_BPF_LSM=y), from the shipped tar
#   3 a settle wait, then a HOST IDLE-NOISE SAMPLE (the runtime is a background
#     service — its own startup is noise) and bench_preflight's PROVENANCE line
#   4 the cell: the acceptance suite in the guest, source-free tree
#   5 teardown, same job: runtime stopped, images + VM state removed, the
#     formula uninstalled, the tree removed — bmo back to quiet (the shipped
#     directory + results stay until collected; `run_bmo_cell.sh --purge` removes
#     them from m3's side once `out/` is copied)
# Rows are PROVENANCE ONLY (never a bar), as bench 173 framed them.
set -eu
export PATH=/opt/homebrew/bin:$HOME/.local/bin:$PATH
WORK="$HOME/p429-bench175"
if [ "${1:-}" = "--purge" ]; then rm -rf "$WORK"; echo "purged $WORK"; exit 0; fi
OUT="$WORK/out"
mkdir -p "$OUT"
cd "$WORK"
echo "=== 0. integrity"
shasum -a 256 -c SHA256SUMS
uv run --quiet --with blake3 python - <<'PY'
import blake3, pathlib, sys
bad = 0
for line in open("MANIFEST.blake3", encoding="utf-8"):
    want, size, name = line.split()
    p = pathlib.Path(name)
    got = blake3.blake3(p.read_bytes()).hexdigest()
    ok = got == want and p.stat().st_size == int(size)
    bad += not ok
    print(("ok  " if ok else "BAD ") + name, got[:16])
sys.exit(1 if bad else 0)
PY
echo "=== 1. runtime, pinned"
PREINSTALLED="$(brew list --versions container || true)"
[ -z "$PREINSTALLED" ] || { echo "REFUSE: container was already installed here ($PREINSTALLED) — not this job's to replace or remove"; exit 3; }
brew install --quiet container
V="$(container --version | awk '{print $4}')"
echo "container version: $V"
[ "$V" = "1.7.1" ] || { echo "REFUSE: container $V != 1.7.1 (the pin)"; exit 3; }
brew list --versions container
echo "=== 2. kernel"
container system start >/dev/null 2>&1 || true
container system kernel set --tar "$WORK/custom_kernel.tar" --binary Image --force
container system status | grep -E 'status|server.version'
echo "=== 3. settle + idle-noise sample + provenance"
sleep 30
{ echo "idle-noise sample (30 x 1 s), after the runtime settled:";
  echo "top cpu consumers:"; ps -Ao pcpu,comm -r | head -6;
  i=0; while [ $i -lt 30 ]; do uptime | sed 's/.*load averages*: //'; sleep 1; i=$((i+1)); done; } \
  | tee "$OUT/idle_noise.txt"
pmset -g batt | tail -1 | tee "$OUT/power.txt"
pmset -g powermode 2>/dev/null | tee -a "$OUT/power.txt" || true
git -C "$HOME/git/riir-reflex" --no-pager log -n 1 --format='bench_preflight @ %h' | tee "$OUT/preflight.txt"
sh "$HOME/git/riir-reflex/scripts/bench_preflight.sh" 2>&1 | tee -a "$OUT/preflight.txt"
echo "=== 4. the cell"
SRC="$WORK/tree"
mkdir -p "$SRC/src" "$SRC/bin" "$SRC/ml/out" "$SRC/testbed"
cp bin/warden bin/parity_check "$SRC/src/"
cp bin/jev-latency "$SRC/bin/"
cp bin/ebpf_jev.bpf.o "$SRC/bin/"
cp data/* "$SRC/ml/out/"
cp verify_container.py "$SRC/testbed/"
cp "$HOME/git/riir-refine/scripts/ebpf_acceptance/run_shipped.sh" "$WORK/run_shipped.sh"
START="$(date +%s)"
set +e
container run --rm \
  --cap-add CAP_BPF --cap-add CAP_SYS_ADMIN --cap-add CAP_MAC_ADMIN \
  --kernel-arg 'lsm=lockdown,capability,landlock,yama,apparmor,bpf' \
  -v "$SRC:/work" -v "$WORK:/acc" \
  debian:trixie sh -c 'cd /work && sh /acc/run_shipped.sh' 2>&1 | tee "$OUT/guest.log"
RC=${PIPESTATUS[0]}
set -e
echo "cell rc=$RC wall=$(( $(date +%s) - START ))s" | tee "$OUT/cell.txt"
for f in latency_smoke.json enforcement_smoke.json verifier_report.txt verify_stdout.log; do
  cp "$SRC/runs/$f" "$OUT/" 2>/dev/null || true
done
ls -la "$OUT"
echo "=== 5. teardown (same job)"
container rm -f p429 >/dev/null 2>&1 || true
container image rm debian:trixie >/dev/null 2>&1 || true
container system stop >/dev/null 2>&1 || true
brew uninstall --quiet container
rm -rf "$HOME/Library/Application Support/com.apple.container" "$WORK/tree"
echo "teardown: runtime stopped, image removed, formula uninstalled, tree removed"
brew list --versions container || echo "container formula: gone"
uptime
exit $RC
