# Bench 170 — Plan 429 T1.2a Step-0: the `apple/container` privilege-leg probe

**Status:** DONE — venue (a) SURVIVES the probe; the drop-to-(b) condition did not fire
**Date:** 2026-11-30
**Plan:** [429_llm_asm_ebpf_jev_egress_gate_poc.md](../.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md) T1.2a Step 0
**Probe:** [scripts/ebpf_step0_probe/](../scripts/ebpf_step0_probe/) (re-runnable; re-run inside the custom-kernel guest at T1.3)
**Host:** m3 (macOS 27.2.1, M3 Max 16-core, AC, battery 100%, load 1.8–2.7/16, RAM 27–35 GiB free) — quiet-window gate per T1.2 logged PASS (sibling gates ran on amo/bmo, none on m3)

---

## What was installed

- `container` **1.7.1** via the homebrew-core **bottled formula** (no admin password needed — the brew service runs user-side; `container system start` launched `container-apiserver` with no auth prompt). This supersedes the plan's install note (signed .pkg + admin): the formula lane is the no-credential install on m3.
- Default kernel installed via `container system kernel set --recommended` → **kata-containers 4.3.1** kernel (`kata-static-4.3.1-arm64`), guest reports **Linux 6.18.56 aarch64**.
- Custom-kernel seams verified in the 1.7.1 CLI: `container system kernel set --tar <url> --digest sha256:<hex>` (host-level default) and per-container `-k, --kernel <path>` + `--kernel-arg <arg>` — the T1.2a arm64 port lands through these, no pkg reinstall, no KVM testbed.

## The probe (two runs, same C program, stock kernel)

`scripts/ebpf_step0_probe/ebpf_probe.c` — one process probes every leg: CapEff/CapBnd decode for `CAP_BPF`(39)/`CAP_SYS_ADMIN`(21)/`CAP_MAC_ADMIN`(33), `mount -t bpf`, `/sys/kernel/btf/vmlinux` read + magic, `bpf(BPF_PROG_LOAD)` of a 2-insn socket filter (verifier log captured), `bpf(BPF_MAP_CREATE)` array map, and a `BPF_PROG_TYPE_LSM` registration probe (attach_btf_id=0 load attempt; the errno adjudicates registration).

### Run 1 — stock caps (docker-default set, no `--cap-add`)

| Leg | Result |
|---|---|
| CapEff | `0xa80425fb` — the classic docker-default 14-cap set; **CAP_BPF/SYS_ADMIN/MAC_ADMIN all absent** |
| bpffs mount | **FAIL EPERM** (needs CAP_SYS_ADMIN) |
| `/sys/kernel/btf/vmlinux` | **readable**, magic `0x9feb` = 0xeB9F ✓ |
| `bpf(BPF_PROG_LOAD)` socket filter | **OK fd=3** — unprivileged-BPF path (socket filters load without caps on this kernel) |
| `bpf(BPF_MAP_CREATE)` | **OK fd=3** |
| `BPF_PROG_TYPE_LSM` load | (not in run 1; see run 2) |

### Run 2 — `--cap-add CAP_BPF --cap-add CAP_SYS_ADMIN --cap-add CAP_MAC_ADMIN`

| Leg | Result |
|---|---|
| CapEff | `0x82a82425fb` — **all three caps YES (eff and bnd)** |
| bpffs mount | **OK** (mounted + unmounted cleanly) |
| `/sys/kernel/btf/vmlinux` | **readable**, magic ✓ |
| `bpf(BPF_PROG_LOAD)` socket filter | **OK fd=3** — no privilege refusal, verifier ran |
| `bpf(BPF_MAP_CREATE)` | **OK fd=3** |
| `BPF_PROG_TYPE_LSM` load | **FAIL errno=22 (EINVAL)** — consistent with the prog type **NOT registered**: `CONFIG_BPF_LSM=n` on the stock kernel |

### Stock-kernel config (read from `/proc/config.gz` in the guest)

`CONFIG_BPF=y` · `CONFIG_BPF_SYSCALL=y` · `CONFIG_BPF_JIT=y` (+default-on) · `CONFIG_DEBUG_INFO_BTF=y` · `CONFIG_BPF_EVENTS=y` · `CONFIG_LSM="landlock,lockdown,yama,loadpin,safesetid,selinux,smack,tomoyo,apparmor,ipe,bpf"` · `CONFIG_SECURITY=y` (+SELinux) · **no `CONFIG_BPF_LSM` row** (grep for the exact symbol returns nothing; the EINVAL probe confirms empirically).

⚠ Note so nobody is misled: the `bpf` entry in stock `CONFIG_LSM` is **inert** — without `CONFIG_BPF_LSM=y` the kernel silently skips it. The LSM is NOT live on the stock kernel despite the list spelling.

## Verdict (the plan's own adjudication language, applied)

- **Privilege leg: PROVEN.** `container run --cap-add` grants exactly the three caps the probe tests; bpffs mounts; programs load and the verifier runs. This is the knob the CF venue never offered — the plan's "(a) FAILS THE SAME WAY CF DID" condition **did not fire**. Venue (a) stays prime.
- **Kernel-control leg: satisfied on the stock kernel except one symbol.** BPF syscall, JIT, BTF, and the LSM list are all present; `CONFIG_BPF_LSM=y` is the single missing piece — exactly what T1.2a's arm64 kernel port provides. The custom-kernel item STANDS (it is now the only kernel gap, and it installs through a first-class seam — no testbed, no pkg).
- **Side-finding (guard-design relevant):** unprivileged BPF is enabled on the stock kata kernel (socket-filter + map loads succeed with NO caps). The warden must hold its caps, but guests can mint unprivileged BPF programs — a load-path hygiene consideration for T1.4/T1.5 cells.

## Re-run

```sh
scripts/ebpf_step0_probe/run_probe.sh [--caps]   # m3 + container 1.7.1; --caps = the passing posture
```

Re-run unchanged at T1.3 inside the custom-kernel guest: the `BPF_PROG_TYPE_LSM` row is the acceptance line (registered ⇒ verifier-shaped refusal, not EINVAL).
