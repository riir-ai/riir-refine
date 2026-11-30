#!/bin/sh
# Plan 429 T1.2a Step-0 privilege-leg probe runner (m3 + apple/container 1.7.1).
# Runs scripts/ebpf_step0_probe/{ebpf_probe.c,run_steps.sh} inside an alpine guest.
#   run_probe.sh           stock-caps posture (baseline)
#   run_probe.sh --caps    --cap-add CAP_BPF,CAP_SYS_ADMIN,CAP_MAC_ADMIN (the passing posture)
# Record: .benchmarks/170_egress_gate_step0_privilege_probe.md
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
CAPS=""
[ "${1:-}" = "--caps" ] && CAPS="--cap-add CAP_BPF --cap-add CAP_SYS_ADMIN --cap-add CAP_MAC_ADMIN"
exec container run --rm $CAPS \
    -v "$DIR:/probe" \
    alpine:latest sh -c '
      apk add -q --no-cache gcc musl-dev linux-headers >/dev/null 2>&1
      gcc -O2 -o /tmp/probe /probe/ebpf_probe.c
      sh /probe/run_steps.sh
    '
