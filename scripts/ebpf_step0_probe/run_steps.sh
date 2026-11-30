#!/bin/sh
# Guest-side driver for the Step-0 probe (invoked inside the container).
echo "== id / uname =="
id
uname -a
echo "== /proc/self/status caps =="
grep -i '^Cap' /proc/self/status
echo "== /sys/fs/bpf =="
ls -la /sys/fs/bpf 2>&1 | head -6
echo "== /sys/kernel/btf dir =="
ls /sys/kernel/btf 2>&1 | head -6
echo "== kernel config (if exported) =="
if [ -f /proc/config.gz ]; then
    zcat /proc/config.gz | grep -E '^CONFIG_(BPF|BPF_LSM|BPF_SYSCALL|LSM|DEBUG_INFO_BTF)' | head -40
else
    echo "NO /proc/config.gz (CONFIG_IKCONFIG off)"
fi
echo "== C probe =="
/tmp/probe
rc=$?
echo "== probe done rc=$rc =="
