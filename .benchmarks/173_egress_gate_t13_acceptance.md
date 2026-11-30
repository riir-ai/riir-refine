# Bench 173 — Plan 429 T1.2a (remainder) + T1.3 + T1.5: the arm64 warden and the acceptance suite in venue (a)

**Status:** DONE — the arm64 port is built in-venue, and their acceptance suite (`testbed/verify.py`) runs END-TO-END GREEN in the custom-kernel guest: 500/500 parity, 5 modes × 10,000 hook-latency samples, tcpdump enforcement proof, fork lineage, and the gen1→gen2 hot-swap cell. Two venue findings on the way: the **boot-cmdline LSM gate** (bench 172's kallsyms oracle was necessary but NOT sufficient) and the **PID-namespace correlation gap** (adapted by delegated verdict).
**Date:** 2026-11-30
**Plan:** [429_llm_asm_ebpf_jev_egress_gate_poc.md](../.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md) T1.1, T1.2a (remainder), T1.3, T1.5
**Source:** alesha-pro/llm.asm `05-ebpf-jev/` @ pin `677cd6c893ae884842c21d3776f44d4b0663148d` — **HEAD UNMOVED at re-clone** (T1.1 re-verify trivially passes; the fast-moving-repo law did not fire).
**Verdicts:** pid-ns adapter — delegated session `546b9e88` (REVISE → AGREE): site-2 selection-by-outcome corrected to comm tags + ring-pid lineage.
**Box:** m3 (macOS 27.2.1, Apple M3 Max) — apple `container` 1.7.1, custom kernel 6.18.56 arm64 (bench 172).

## 1. T1.2a remainder — the arm64 port (CO-RE arch-agnostic: VERIFIED)

Built **inside the venue's own guest** (debian:trixie, booted on the custom kernel), tree bind-mounted rw:

| step | result |
|---|---|
| `vmlinux.h` from OUR kernel's BTF | `bpftool btf dump file /sys/kernel/btf/vmlinux format c` → 140,677 lines |
| BPF object | `clang -O2 -g -mcpu=v3 -target bpf -D__TARGET_ARCH_arm64 -I kernel -c bpf/ebpf_jev.bpf.c` — **clean** |
| skeleton | `bpftool gen skeleton … name jev` |
| `warden` / `parity_check` / `latency.c` | `make` + `cc` — clean under `-Wall -Wextra` |

**The ONE arch edit is the Makefile's `-D__TARGET_ARCH_x86` → `-D__TARGET_ARCH_arm64`.** The BPF C itself needed nothing: every hook is an LSM `BPF_PROG` over the hook's C prototype (no `pt_regs` register fields — the classic port hazard is absent by design), and every kernel read is `BPF_CORE_READ`. `-mcpu=v3` is the BPF ISA level, host-ISA-independent. Runner: `scripts/ebpf_acceptance/build_warden.sh`.

## 2. Finding A — the boot-cmdline LSM gate (closes a false-green in bench 172)

Bench 172 declared the BPF LSM "live" on the strength of 269 `bpf_lsm_*` kallsyms symbols. **That oracle is necessary but not sufficient.** With the warden actually attached, every hook was silent: 10,000 connects, zero events.

Discriminating chain (each step one container run):
1. cgroup registration MATCHES — a `tp/sched_process_exec` probe printed `cgid=255` for the joined process; `stat %i /sys/fs/cgroup/jev` = 255; `monitored_cgroups_map` key = 255. Not a cgroup-id mismatch.
2. all 5 LSM progs load + attach (`bpftool link show`: `prog_type lsm attach_type lsm_mac`) — and never run.
3. **`fentry/bpf_lsm_file_open` fires 103× on plain opens** → the security hook list DOES call the bpf wrapper.
4. dmesg on the stock boot: `LSM: initializing lsm=capability,landlock` — **`bpf` absent from the ENABLED set** despite `CONFIG_LSM="…,bpf"`. `/proc/cmdline`: `lsm=lockdown,capability,landlock,yama,apparmor` — kata's default cmdline **overrides CONFIG_LSM and omits `bpf`**. Attach succeeds regardless (it resolves through BTF), so a disabled LSM is invisible to the loader.
5. **Fix:** `container run --kernel-arg 'lsm=lockdown,capability,landlock,yama,apparmor,bpf'` (appended; the kernel's early-param handler takes the LAST `lsm=`). dmesg: `LSM: initializing lsm=capability,landlock,bpf` + `LSM support for eBPF active`; the standalone `lsm/file_open` prog fires 49×; warden emits the events.

**Standing law for this lane:** the acceptance oracle for "BPF LSM is live" is **a hook body executing**, never kallsyms, never a successful attach. The venue's real cost is TWO knobs, not one: a custom kernel (`CONFIG_BPF_LSM=y`) **AND** a boot arg (`lsm=…,bpf`). The plan's "prefer baking `bpf` into `CONFIG_LSM` at build time" preference is **refuted for this venue** — the runtime owns the cmdline and overrides the build. Bench 172's verdict line is amended accordingly (plan updated).

Effective-stack disclosure: the initialized set is `capability,landlock,bpf` — lockdown, yama and apparmor are not built into the custom kernel (absent from the kata base config), so the guest's effective LSM stack differs from stock kata. Harmless for the POC; recorded.

## 3. Finding B — the PID namespace (venue artifact, not a guard defect)

With hooks live, the CSV held **exactly 10,000 type-127 connect events** — and their filter `int(r[0])==pid` matched **zero**. The workload's `getpid()` = 866; the ring event carries `bpf_get_current_pid_tgid()>>32` = 997. `apple/container` runs the container's processes in a **PID namespace**; their KVM testbed does not (`init=/jev-init` in the root namespace), so pid-equality correlation holds there and cannot here. The global pid is unreadable from inside: `/proc/self/status` shows `NSpid:\t866` (one identity entry). `container run --help` exposes no pid-namespace control.

**Adapter (delegated verdict `546b9e88`):** `scripts/ebpf_acceptance/verify_container.py` = their `verify.py` + a correlation-key change at the three pid-identity sites; verdicts are **asserted, never used to select**; `bpf/` and `src/` untouched (exact change set: `verify_adapter.diff` — 6 original lines changed, additive `tag()` helper).

| site | original key | adapter key | still asserts |
|---|---|---|---|
| 1 latency child | `r[0]==pid` | `r[2]=="jev-latency"` (the binary's own comm) | `len(hooks)==10000` — self-guarding (wrong comm → 0; a second process with the comm → >10000) |
| 2 smoke children | `r[0]==proof[key]` | `r[2]=="jev-clean"` / `"jev-child"` (`prctl(PR_SET_NAME)` tags) | clean→ALLOW, child→DENY/ABSTAIN, `inherited_taint==127`, **lineage `child.ppid == clean.pid` — both from the ring, the pidns cancels exactly** |
| 3 reload probe | `r[0]==probe[0]` | `r[2]=="jev-probe"` + `gen==2` | the probe saw the new generation (not merely "something connected after reload") |

The reviewer's REVISE caught a real flaw in my first draft: selecting clean = "first ALLOW" / child = "first DENY" chose the rows by the outcome under test — an assertion that could not fail. Rejected with it: an ns→global offset heuristic (B), dropping the latency legs (C), and hunting a pidns-free boot (D — no knob in 1.7.1). A kernel-native alternative exists (`bpf_get_ns_current_pid_tgid` would let events carry the ns pid) and is recorded as **not the route** — it edits their BPF objects.

## 4. Results — all rows are OURS, measured in this venue

**Parity:** `parity_check` — **500 vectors, maximum embedding/state/score difference 0 LSB** (arm64 integer forward, their committed `parity_vectors.json`).

**Verifier instruction counts** (provenance comparison, never a bar — ours arm64 vs their x86_64):

| program | verified insns (ours) | their claim |
|---|---|---|
| `jev_connect` | 23,204 | 21,457 / 23,125 (the two they publish) |
| `jev_sendmsg` | 22,634 | — |
| `jev_open` | 6,315 | — |
| `jev_exec` | 6,215 | — |
| `jev_fork` | 91 | — |

Same order of magnitude; the delta is target-arch instruction selection. Full report with stack depths + verification times: `verifier_report.txt`.

**Enforcement smoke (mode 4, tcpdump on lo):** clean connect → **ALLOW**, 4 packets reached 19998; the forked tainted child → **DENY -EPERM**, **0 packets** reached 19999, `denied_packets=0`, `inherited_taint=127`; lineage exact: child.ppid 1004 == clean.pid 1004.

**Hot-swap (T1.5):** `warden --reload-weights` gen 1 → 2 through the live loader; the probe's connect carried `gen=2`; `dropped=0` throughout; warden lifecycle clean (exit 0 on SIGTERM).

**Hook latency** — 10,000 UDP `connect()` per mode, ns:

| mode | hook p50 | hook p95 | hook p99 | syscall p50 | denied |
|---|---|---|---|---|---|
| unattached (reference) | — | — | — | 167 | — |
| noop | 125 | 167 | 208 | 417 | 0 |
| rule_fsm | 125 | 167 | 209 | 416 | 0 |
| oblivious_gbdt | 292 | 375 | 458 | 667 | 0 |
| stateless_mlp | 2,000 | 2,500 | 2,667 | 4,000 | 0 |
| recurrent_jev | 2,250 | 10,292 | 13,625 | 4,000 | 0 |

**These latency rows are LOAD-INVALID — provenance only, never a bar.** `bench_preflight` at record time: `PROVENANCE: power=AC Power load=9.85 swap=836.06M canary=skipped powermode=2(high) ane=ok` — **REFUSE (MAX_LOAD=6.0 exceeded; a sibling session on the box)**. m3 is the no-jobs orchestrator box; the run was never a quiet-window cell. Read beside their x86_64 figures (5.65 µs p50 / 12.25 µs p99 for the recurrent hook) as **context, not a regression or a win**: the virtualized arm64 guest shows ~125 ns timer quantization and fatter recurrent tails (p95 10.3 µs), which says hypervisor timer + scheduling, not the guard. A quiet-window re-cell on bmo is the honest path to a comparable number (open item).

## 5. Disclosed deviations from their KVM testbed (D1–D4; all in the runners, none in their code)

- **D1** `/sys/fs/cgroup/jev` pre-created (their `jev_job=load` init pass creates it; the container venue has no init system).
- **D2** `ml/out/gbdt_aux_leaves.npy` synthesized as zeros — a gitignored TRAINING artifact their flow regenerates locally. No assertion reads the three auxiliary banks (they feed only mode-2's aux scores; enforcement + hot-swap ride mode-4's neural path, whose weights are the committed bin). The deployed risk bank rides the committed `ebpf_jev_gbdt.bin` unchanged.
- **D3** `/tmp/ebpf-jev-test/dummy_secret.env` pre-created (their `verify.sh` guest entry).
- **D4** the pid-namespace adapter (§3).

## 6. NOT RUN in this venue (unproven here — not passing, not folded into any pass count)

- **`testbed/verify_demo.py`** — drives a tmux session + curses HUD over the serial-console demo VM (`start_demo_vm.sh`). Assumes the KVM serial-console guest.
- **`testbed/verify_hardening.py`** (12 checks) — drives a guest shell over their init's unix socket (`GuestShell`). Assumes `guest-init`.

Both are repairable the same way (comm tags + ring pids) if a venue makes them runnable — the re-open path. Their hardening and demo claims remain **unproven in venue (a)**.

## Lessons paid for

1. **A successful attach proves nothing about execution.** Bench 172's kallsyms oracle and the loader's own success were both true while zero hooks ran. The only oracle is a hook body executing.
2. **The runtime owns the kernel cmdline.** A build-time `CONFIG_LSM` entry is overridden by any `lsm=` boot arg; for a managed runtime, check `/proc/cmdline` before trusting the config.
3. **Namespace boundaries are invisible to the code that sits inside them.** Their suite is correct in its venue; ours changed under it. Diagnose with the ring's own data (the events were all there — 10,000 of them — before a single adapter line was written).
4. **A second pair of eyes on the test design, not just the code.** The REVISE found an unfalsifiable assertion my solo loop had already shipped into a runner.

## Artifacts

`scripts/ebpf_acceptance/` — `build_warden.sh` (T1.2a in-guest build), `run_acceptance.sh` (the suite in the custom-kernel guest; kernel-arg + caps + D1–D4 in its header), `verify_container.py` (the adapter). This directory: `latency_smoke.json`, `enforcement_smoke.json`, `verifier_report.txt`, `verify_stdout.log`, `verify_adapter.diff`.
