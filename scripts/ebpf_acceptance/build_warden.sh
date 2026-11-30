#!/bin/sh
# Plan 429 T1.2a remainder — warden + BPF objects arm64 in-guest build.
# Runs INSIDE a debian:trixie apple/container guest on the custom kernel.
set -eux
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends \
  clang llvm bpftool libbpf-dev gcc libc6-dev make pkg-config \
  libelf-dev zlib1g-dev libjson-c-dev python3 >/dev/null
cd /work
# vmlinux.h from OUR arm64 kernel's BTF (the CO-RE contract of record)
mkdir -p kernel
bpftool btf dump file /sys/kernel/btf/vmlinux format c > kernel/vmlinux.h
wc -l kernel/vmlinux.h
# BPF object — the ONE Makefile arch edit: x86 -> arm64
clang -O2 -g -mcpu=v3 -target bpf -D__TARGET_ARCH_arm64 -I kernel \
  -c bpf/ebpf_jev.bpf.c -o bpf/ebpf_jev.bpf.o
bpftool gen skeleton bpf/ebpf_jev.bpf.o name jev > src/jev.skel.h
cc -O2 -Wall src/latency.c -o /tmp/latency_check && make src/warden src/parity_check
file src/warden bpf/ebpf_jev.bpf.o | sed 's/^/ARTIFACT /'
