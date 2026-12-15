#!/bin/bash
# Isolated M5 correctness control. The external source is fetched into a private directory.
set -euo pipefail
export PATH="/opt/homebrew/bin:$HOME/.cargo/bin:$PATH"
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/b534-nax.XXXXXX")
trap 'rm -rf "$work"' EXIT
pin=d3229b7fd64c3769e53cc522c8f2124f96a31712
digest=fa779731cb56168fc7cd7e4393cc34bb917195abf4c4f1f8310577696bafc6af
url="https://raw.githubusercontent.com/ashhart/TensorFold/$pin/zig/kernels/metal/deepseek_v41/fp8_mma.metal"
if [[ -n "${B534_SHADER:-}" ]]; then
    cp "$B534_SHADER" "$work/source.metal"
else
    curl --proto '=https' --max-time 60 -fsS "$url" -o "$work/source.metal"
fi
printf '%s  %s\n' "$digest" "$work/source.metal" | b3sum --check -
swiftc -warnings-as-errors -module-cache-path "$work/swift-cache" "$here/b534_metal.swift" -o "$work/control"
"$work/control" "$work/source.metal" "$@"
