# Bench 172 — Plan 429 T1.2a: the custom-kernel cell (CONFIG_BPF_LSM=y live)

**Status:** DONE — the venue's custom kernel is BUILT, INSTALLED, and the BPF LSM is LIVE in the guest; the kernel gap from bench 170 is CLOSED
**Date:** 2026-11-30
**Plan:** [429_llm_asm_ebpf_jev_egress_gate_poc.md](../.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md) T1.2a (kernel half)
**Method:** the venue's own guest builds its own kernel — persistent builder container `kbuild` (debian:trixie, `-c 16 -m 16G`), kernel.org `linux-6.18.56.tar.xz`, config = the stock kata guest's `/proc/config.gz` (3,763 lines) with the one-symbol diff `# CONFIG_BPF_LSM is not set` → `CONFIG_BPF_LSM=y` (`make olddefconfig`; everything else untouched), `make -j16 Image`, artifact `custom_kernel.tar` (sha256 `9e6928e56b0e6ca80f1721c83e5903548ff9302a70ce6f516605f4c4b9e610cf`), installed via `container system kernel set --tar … --binary Image --force`.
**Box:** m3 (macOS 27.2.1, M3 Max, AC, quiet) — build ~15 min on 16 cores.

## Results (probe re-run on the custom kernel, `scripts/ebpf_step0_probe/run_probe.sh --caps`)

| leg | stock kata 6.18.56 (bench 170) | custom 6.18.56 + BPF_LSM (this cell) |
|---|---|---|
| `CONFIG_BPF_LSM` in guest config | absent (`# … is not set`) | **`=y`** |
| caps via `--cap-add` (BPF/SYS_ADMIN/MAC_ADMIN) | all YES | all YES (unchanged) |
| bpffs mount | OK | OK |
| `/sys/kernel/btf/vmlinux` | readable (0xeB9F) | readable (0xeB9F) |
| `bpf(BPF_PROG_LOAD)` socket filter | OK fd=3 | OK fd=3 |
| `BPF_PROG_TYPE_LSM` load, attach_btf_id=0 | EINVAL | EINVAL |
| **`bpf_lsm_*` symbols in `/proc/kallsyms`** | 0 | **269 — `bpf_lsm_file_open`, `bpf_lsm_socket_connect` live text symbols** |

**Adjudication note (fixes bench 170's hedged reading):** the LSM-type load probe (attach_btf_id=0) returns EINVAL in BOTH postures — "prog type not registered" and "registered but attach_btf_id=0 refused" are indistinguishable by errno. The decisive oracle is `/proc/kallsyms`: 269 `bpf_lsm_*` stubs (the full LSM hook set, incl. the four the source's design needs — `task_alloc`, `bprm_check_security`, `file_open`, `socket_connect`) prove the BPF LSM is registered and live. The warden's real LSM programs (with proper BTF attach ids) are T1.3's acceptance, not this probe's.

Side-note: `/sys/kernel/security/lsm` (securityfs) is unavailable — `CONFIG_SECURITYFS` off in the kata base config; kallsyms is the better oracle regardless.

## Lessons paid for (build lane)

1. **kernel.org fetch integrity**: the first download was silently truncated → `tar` reported identical EACCES member failures TWICE (a corrupt xz stream reads as garbage members, not as a clean archive error). The script now verifies size against content-length + `xz -t` before extraction.
2. **`resolve_btfids` needs python3** (`CONFIG_DEBUG_INFO_BTF=y` tooling) — the first make died `env: 'python3': No such file or directory`.
3. **Default containers are CPU-capped** (~4-5 cores, `cpu.max 400000/100000`) — `-c 16` made the build ~15 min.
4. **Build on container-local fs, not the virtiofs bind mount** (extraction on the mount failed intermittently; local fs is also faster).

## Teardown

`kbuild` container removed; `.kbuild/` scratch removed (the installed kernel lives in the runtime's `kernels/` dir; rebuild recipe = this cell's method, ~15 min). df delta in the landing commit.

## Re-pro / reproduce

```sh
# builder (persistent, named) + one-shot script; see .kbuild/build.sh in git history (rev 3)
container run -d --name kbuild -c 16 -m 16G -v <dir>:/k debian:trixie sleep infinity
container exec -d kbuild sh -c 'deps… && sh /k/build.sh > /k/build.log 2>&1'
container system kernel set --tar <dir>/custom_kernel.tar --binary Image --force
scripts/ebpf_step0_probe/run_probe.sh --caps   # + the kallsyms check
```
