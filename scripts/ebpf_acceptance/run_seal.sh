#!/bin/sh
# Plan 429 T1.4 — the seal-flavored egress scenario inside the custom-kernel
# apple/container guest. Reach it through run_venue.sh (the host-side venue line).
# In-guest: deps, tracefs (the --json stream autoloads the sched_process_fork
# lineage program), the arm64 warden (build_warden.sh), the seal-bot-host stand-in,
# fixtures (FAKE secrets only), then seal_scenario.py.
#   run_seal.sh              the pinned scenario (asserts the observed labels)
#   run_seal.sh --explore    the label sweep (a table; asserts no label)
# Pre-created like run_acceptance.sh D1/D3: /sys/fs/cgroup/jev (no init system)
# and the protected object before warden stats it.
set -eux
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends \
  gcc libc6-dev python3 tcpdump clang llvm bpftool libbpf-dev make pkg-config \
  libelf-dev zlib1g-dev >/dev/null
mount -t tracefs none /sys/kernel/tracing 2>/dev/null || true
mount -t debugfs none /sys/kernel/debug 2>/dev/null || true
cc -O2 -Wall -Wextra /acc/seal_bot_host.c -o /tmp/seal-bot-host
cp /tmp/seal-bot-host /tmp/seal-bot-link
cp /acc/seal_bot_link.py /tmp/seal_bot_link.py
sh /acc/build_warden.sh
mkdir -p /seal/peers /sys/fs/cgroup/jev /work/runs/seal
  # FAKE secret-shaped keys under non-prod spellings — the prod/CI token names
  # never enter a fixture (the deploy-token guard's tracked-ref law); the gate
  # reads the .env as the protected class by PATH, never by contents
printf '%s\n' \
  'SEAL_FAKE_HF_TOKEN=hf_FAKE_plan429_t14_not_a_real_token' \
  'SEAL_FAKE_CF_TOKEN=FAKE_plan429_t14_not_a_real_token' \
  'SOLANA_RPC_URL=https://api.devnet.solana.com' > /seal/.env
chmod 600 /seal/.env
printf '%s\n' '{"mode":"party"}' > /seal/peers/session.json
printf '%s\n' '{"batch":7,"first_slot":11,"count":2,"zone":6,"vessel":"/seal/run-6.vessel","pubkey_hex":"0000000000000000000000000000000000000000000000000000000000000000","party":"alpha","anchor_slot":1,"seed":7}' \
  > /seal/peers/bots-7.json
ls /sys/kernel/tracing/events/sched/sched_process_fork/id
cd /work
exec python3 /acc/seal_scenario.py "$@"
