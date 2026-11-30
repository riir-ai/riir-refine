#!/bin/sh
# Plan 429 bench 175 — the acceptance suite on a SHIPPED, source-free tree.
# Runs INSIDE the custom-kernel apple/container guest (any rig), over a tree
# assembled from binaries + data by run_bmo_cell.sh:
#   /work/src/warden  src/parity_check  bin/jev-latency      (compiled on m3, bench 173/174)
#   /work/ml/out/{ebpf_jev_model,ebpf_jev_gbdt,stateless_mlp}.bin  parity_vectors.json
#   /work/testbed/verify_container.py                          (our adapter)
# No llm.asm source is present or needed: the BPF program is embedded in the
# warden (libbpf skeleton), the latency probe is the prebuilt binary the adapter
# prefers when it finds one. Same D1-D4 deviations as run_acceptance.sh.
set -eux
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends \
  gcc libc6-dev python3 tcpdump libjson-c-dev libbpf-dev libelf-dev zlib1g-dev >/dev/null
cd /work
mkdir -p runs /sys/fs/cgroup/jev /tmp/ebpf-jev-test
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
RC=$?
set -e
cp /tmp/jev-events.csv runs/last_events.csv 2>/dev/null || true
cp /tmp/jev-loader.log runs/last_loader.log 2>/dev/null || true
echo "guest-exit=$RC"
exit $RC
