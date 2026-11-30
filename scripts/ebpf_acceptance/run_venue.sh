#!/bin/sh
# Plan 429 — the custom-kernel apple/container venue on m3 (bench 172/173): the
# ONE host-side line that carries the venue's two knobs + the privilege leg.
#   knob 1  the custom kernel (CONFIG_BPF_LSM=y) — installed once in the
#           container runtime's kernel store (container system kernel set)
#   knob 2  --kernel-arg lsm=...,bpf — kata's default cmdline omits `bpf` and
#           OVERRIDES CONFIG_LSM (bench 173 finding A)
#   caps    --cap-add CAP_BPF / CAP_SYS_ADMIN / CAP_MAC_ADMIN (bench 170)
# Usage (from anywhere):
#   run_venue.sh <guest-script> [args...]   one-shot: --rm, the script runs as
#                                           `sh /acc/<script>` with cwd /work
#                                           (/work = .raw/llm.asm/05-ebpf-jev rw,
#                                            /acc = this directory ro-to-the-law)
#   run_venue.sh --keep <guest-script> ..   same, inside the persistent `p429`
#                                           guest (deps survive between runs)
#   run_venue.sh --down                     stop + remove `p429`
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$DIR/../.." && pwd)"
SRC="$ROOT/.raw/llm.asm/05-ebpf-jev"
[ -d "$SRC" ] || { echo "missing $SRC — re-clone llm.asm at the plan's pin into .raw" >&2; exit 2; }
MODE="${1:-}"; [ "$MODE" = "--keep" ] || [ "$MODE" = "--down" ] && shift
# shellcheck disable=SC2086
COMMON="--cap-add CAP_BPF --cap-add CAP_SYS_ADMIN --cap-add CAP_MAC_ADMIN
  --kernel-arg lsm=lockdown,capability,landlock,yama,apparmor,bpf
  -v $SRC:/work -v $DIR:/acc"
case "$MODE" in
  --down) container stop p429 >/dev/null 2>&1 || true; exec container rm p429 ;;
  --keep)
    container ls 2>/dev/null | grep -q '^p429 ' || container run -d --name p429 -c 8 $COMMON debian:trixie sleep infinity >/dev/null
    SCRIPT="$1"; shift
    exec container exec p429 sh -c "cd /work && sh /acc/$SCRIPT $*" ;;
  *) SCRIPT="$1"; shift; exec container run --rm $COMMON debian:trixie sh -c "cd /work && sh /acc/$SCRIPT $*" ;;
esac
