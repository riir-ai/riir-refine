#!/bin/sh
# Plan 429 T1.3 — llm.asm acceptance suite inside the custom-kernel apple/container guest.
# Runs testbed/verify.py (7 modes: bare_noop, noop, rule_fsm, oblivious_gbdt,
# stateless_mlp, recurrent_jev + the unattached reference) — parity_check +
# per-mode hook/syscall latency + mode-4 tcpdump enforcement smoke + hot-swap.
# Disclosed deviations from their KVM testbed (venue: apple/container guest):
#   D1  /sys/fs/cgroup/jev pre-created here (their flow creates it in the
#       jev_job=load init pass; no init system in the container venue).
#   D2  ml/out/gbdt_aux_leaves.npy is a gitignored TRAINING artifact their
#       flow regenerates locally; synthesized as zeros. No verify.py assertion
#       reads the three auxiliary banks (they feed only mode-2's aux scores;
#       enforcement + hot-swap assertions ride mode-4's neural path, whose
#       weights are the committed bin). The deployed risk bank rides the
#       committed ebpf_jev_gbdt.bin unchanged.
#   D4  testbed/verify_container.py = their verify.py + a pid-namespace venue
#       adapter (delegated verdict session 546b9e88, REVISE->AGREE): the
#       container workload runs in a PID namespace (getpid ns-relative, ring
#       events carry the init-ns tgid, global pid unreadable from inside), so
#       the three pid-identity correlation sites key on prctl(PR_SET_NAME)
#       comm tags instead; verdicts are asserted, never used to select;
#       fork lineage is checked in the ring's own pids. 6 original lines
#       changed + additive tag helper; bpf/ and src/ untouched.
#   D3  /tmp/ebpf-jev-test/dummy_secret.env pre-created here (their verify.sh
#       guest-entry step; the protected object must exist before warden's
#       register_policy stats it).
# Artifacts under test are the author's committed bins @ pin 677cd6c8 + the
# arm64 warden built in this venue (T1.2a).
set -eux
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends \
  gcc libc6-dev python3 tcpdump libjson-c-dev libbpf-dev libelf-dev zlib1g-dev >/dev/null
cd /work
mkdir -p runs bin /sys/fs/cgroup/jev /tmp/ebpf-jev-test
cp /acc/verify_container.py testbed/verify_container.py   # D4 (the adapter lives in the runner dir)
touch /tmp/ebpf-jev-test/dummy_secret.env
python3 - <<'PY'
import struct, pathlib
s = "{'descr': '<i2', 'fortran_order': False, 'shape': (32, 16, 3), }"
pad = (64 - (10 + len(s) + 1)) % 64
hdr = s + " " * pad + "\n"
data = b"\x93NUMPY\x01\x00" + struct.pack("<H", len(hdr)) + hdr.encode() + bytes(32 * 16 * 3 * 2)
pathlib.Path("ml/out/gbdt_aux_leaves.npy").write_bytes(data)
print("aux-leaves synthesized (zeros, disclosed):", len(data), "bytes")
PY
set +e
python3 testbed/verify_container.py 2>&1 | tee runs/verify_stdout.log
set -e
cp /tmp/jev-events.csv runs/last_events.csv 2>/dev/null || true
cp /tmp/jev-loader.log runs/last_loader.log 2>/dev/null || true
echo "=== post-mortem: last warden csv ==="
wc -l runs/last_events.csv 2>/dev/null || true
head -3 runs/last_events.csv 2>/dev/null || true
cat runs/last_loader.log 2>/dev/null || true
echo "=== verifier_report.txt (mode-4) ==="
cat runs/verifier_report.txt 2>/dev/null || true
echo "=== enforcement_smoke.json ==="
cat runs/enforcement_smoke.json
