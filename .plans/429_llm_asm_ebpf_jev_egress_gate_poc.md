# Plan 429 — llm.asm eBPF-Jev egress-gate POC lane (+ the Batch-433 pre-registration)

**Status:** Active — Phase 0 unstarted (2026-11-30)
**Date:** 2026-11-30
**Research:** [riir-refine/.research/461_llm_asm_ebpf_jev_kernel_egress_gate.md](../.research/461_llm_asm_ebpf_jev_kernel_egress_gate.md)
**Source:** alesha-pro/llm.asm dir `05-ebpf-jev/` @ PIN `677cd6c893ae884842c21d3776f44d4b0663148d` (MIT; re-clone + re-pin at every T0 — the author's repos move fast, the maya precedent)
**Target:** `examples/egress_gate_poc.rs` + a `poc_egress_gate`-shaped example module in riir-refine (Phase 0, host-side, runs on macOS today); Phase 1 is kernel-side in the source's own KVM testbed (Linux only); Phase 2 is the sec ×3 + rust_perf ×1 transcription batch.

---

## Goal

Stand up the POC lane the owner asked for: (0) a host-side Rust mechanism PoC that proves the gate's mechanism claims (recurrence > stateless on multi-step chains, bit-exact fixed-point replay, LUT-sigmoid legality/perf) WITHOUT the kernel; (1) the kernel venue POC on a real Linux 6.12 `CONFIG_BPF_LSM=y` guest using the author's own testbed — with the Cloudflare-container venue REFUSED on recorded kernel grounds; (2) the pre-registered transcription batch (sec R1/R2/R3 + rust_perf R4, Research 461 §9). No default-on anything: the PoC is research-grade; any promotion goes through the GOAT gates + a verdict.

## Recorded decisions (owner-visible, made under the delegated-verdict law — revisit only with new facts)

- **CF-container venue: REFUSED** for the LSM part. An LSM BPF program loads onto a kernel (`BPF_PROG_TYPE_LSM` + `CAP_BPF`-class privilege + kernel `CONFIG_BPF_LSM=y` + `lsm=...,bpf`). Cloudflare Containers run each container inside its own lightweight VM whose kernel is provider-managed: the tenant controls neither the guest kernel's build/boot parameters nor the BPF-load privileges — so the program cannot be loaded at all (the source's own testbed builds a dedicated Debian trixie 6.12 KVM guest for exactly this reason). The house already recorded the shape (kapteko lane row 2026-11-22: "device/eBPF/privileged access" does not survive containerization; CF kernel specifics UNVERIFIED). The userspace half (warden + ring consumer) could run in a container but without the hooks it is a shell — not the PoC's point.
- **Venue ranking for Phase 1:** (a) the author's testbed (Docker + sudo + KVM) on any Linux host with `/dev/kvm` — WSL2 with a custom 6.12 kernel on the 4090 is the in-fleet candidate; (b) Debian trixie QEMU/HVF VM on a Mac (TCG slow, functional); (c) the owner-named future bare-metal Linux node (the natural permanent home — and the ONLY one that fits the authority-node story, since the m5ultra authority is macOS and can never run eBPF). Pick at T1.2 via `agent-mail rig status` on a quiet window; the choice is logged in the landing record, never silent.

## Phase 0 — host-side mechanism PoC (macOS, no kernel, no new deps)

### Tasks

- [ ] **T0.1** Port the frozen contract (`05-ebpf-jev/SPEC_CONTRACT.md` v1) into a Rust example module: `in[64]` layout (16 structured features + 16-d FNV-1a 3-gram emb), L1 64→64 INT8×INT8 + i32 bias + arithmetic-shift + ReLU + clamp_i8, `h_next = h1[0..31]` carry, L2 64→4 + clamp_i32 + `sigmoid_lut[logit + 128]`, and the `JEV1` pack struct (magic, gen, shifts, `thresh_deny`, `max_uncertainty`, emb[1024][16], W1[64][64], b1[64], W2[4][64], b2[4], lut[256]). Pinned fold order (the Issue-940 law) — the spec fixes it, do not improve it.
- [ ] **T0.2** Load their pretrained pack `ml/out/ebpf_jev_model.bin` + `parity_vectors.json` (500 vectors, MIT) and assert **500/500 bit-exact parity** of our Rust forward against them (G1 given to us by their harness; the strongest mechanism check available).
- [ ] **T0.3** Build OUR OWN synthetic multi-step workflow corpus (grammar-not-answers: never validate on their generator — it defines the workflow grammar their numbers live in). Benign dev workflows + exfil chains over seal-flavored fixtures (dot-env read → connect patterns, fork/exec chains); deterministic seeds; three arms over identical features: `rule_fsm` baseline, `stateless`, `recurrent`.
- [ ] **T0.4** Pre-registered bars + falsifier: primary = (recurrent − stateless) strict-gate recall ≥ +10 pp at ≤ 0.5 false denies/1000 on OUR corpus → mechanism CONFIRMED; falsifier = gap ≤ 3 pp → NEGATIVE recorded honestly (their +25 pp claim class is corpus-dependent and our corpus may not reproduce it — either outcome is a valid record). Secondary: LUT-sigmoid vs software-float-sigmoid bench cell (the rust_perf R4 evidence) + determinism ×3 bit-identical + G4 alloc-free on the gate path.
- [ ] **T0.5** Record the cell under `.benchmarks/NNN_egress_gate_poc_phase0.md` (box-state provenance per bench_preflight), verdict line, and the R4 rule's measured base if the bench cell fires.
- [ ] **T0.6** Teardown: example scratch target dir removed; PoC example stays as the regression check (the defend-wrong precedent).

## Phase 1 — kernel venue POC (Linux 6.12, the source's own testbed)

### Tasks

- [ ] **T1.1** Re-clone llm.asm at a fresh pin; re-verify every Plan-429 quote (the fast-moving-repo law). Read the UNREAD residue from Research 461 §10 (warden.c body, neural.py/align.py bodies, bpf.c beyond the greps).
- [ ] **T1.2** Venue pick per the recorded ranking: `agent-mail rig status` on a quiet window; provision the Linux 6.12 `CONFIG_BPF_LSM=y` + `lsm=...,bpf` guest via their `testbed/build.sh` (Docker + sudo + KVM) — WSL2-custom-kernel on the 4090 or a Mac QEMU VM per availability; log the choice. The 4090 option is CONCRETE, not speculative: WSL2's `.wslconfig` accepts `kernel=<path>` and `kernelCommandLine=<args>` (build a 6.12 kernel with `CONFIG_BPF_LSM=y`, boot it with `lsm=...,bpf` appended), and WSL2 grants the VM's root the BPF-load privileges a managed sandbox withholds.
- [ ] **T1.3** Run their acceptance suite: `testbed/run_vm.sh verify` + `testbed/verify_demo.py` (the 7-check suite) + `verify_hardening.py` (12 checks); record OUR verifier instruction counts, parity results and latency rows beside their claimed numbers (21,457/23,125 instructions; 5.65 µs p50 / 12.25 µs p99) — provenance comparison, never a bar.
- [ ] **T1.4** One seal-flavored scenario in the guest: a `seal-bot-host`-shaped child (env read → unapproved-endpoint connect) — capture the `-EPERM` + the `BPF_RINGBUF` event + the `ABSTAIN_DENY` labeling path.
- [ ] **T1.5** Hot-swap cell: `warden --reload-weights` gen1→gen2; decision continuity + zero downtime recorded.
- [ ] **T1.6** Record under `.benchmarks/NNN_egress_gate_poc_phase1.md`; teardown the VM image (the cleanup-at-completion law — the testbed image is GB-class).

## Phase 2 — Batch 433 transcription (sec ×2 + 1 face/candidate + rust_perf ×1)

### Tasks

- [ ] **T2.1** Claim lease via `claim_lease_check.py` discipline; dedup re-verification against the LIVE corpora at batch time (dedup-at-mining binds); re-read every R-quote at the fresh pin.
- [ ] **T2.2** Author sec **R1** `calibrated-egress-gate-confidence-gated-deny` (learned deny only on `risk ≥ thresh ∧ uncertainty ≤ max`; the deterministic floor as the fail-closed backstop; the `ABSTAIN_DENY` tri-state; the 500/1000 single-signal anti-regime carried in-rule; adjudications: B422 compose, B420 adjacent genus, `unvalidated-egress-url` compose) · sec **R2** `process-recurrent-taint-carry-across-spawn` (task-storage carry across fork/exec + the cgroup-mirror arm for siblings/pipes/setsid; the 50%→75% recall datum as the stateless anti-regime; adjudication vs B340's call-level taint rules — different layer, adjacent genus note mandatory) · sec **R3** `public-weights-deterministic-gate-optimization-surface` (C+ face-or-drop at authoring) · rust_perf **R4** `sigmoid-lut-integer-domain-no-float-env` (mandatory in-rule adjudication vs kernel_opt B189 `exact-bf16-domain-activation-lut` — float-domain exactness axis vs no-float-environment legality axis).
- [ ] **T2.3** Fixtures `b433_*` — original Rust reproductions, four-arm discipline, standalone-compiled AND executed (debug AND -O); the R4 bench cell rides Phase 0's T0.4 measurement if it fired.
- [ ] **T2.4** Gates: clippy `-D` postures, lib tests, retrieval floors (re-pin only on real movement), fmt gate, `pins_manifest --write`, count web one-landing; score-bench + gen2/gen3 freeze tables NOT owed (zero clippy_lints delta expected — sec/rust_perf only — assert it in the landing record).
- [ ] **T2.5** Landing + queue-row sync + teardown (`.raw` removed; `/tmp` scratch removed).

## Phase 3 — integration sketch (post-PoC, promotion owner-gated)

### Tasks

- [ ] **T3.1** Sketch the enforcement posture for agent hosts / the Linux bare-metal authority node (macOS authority nodes can never carry it — recorded honestly in Research 461 §6); no code lands without its own plan + GOAT gates.
- [ ] **T3.2** Map the closed loop onto our substrate in the sketch: RINGBUF events → refine misses intake; `align.py` teacher loop ↔ traj-store / `adoption_gate` demote-readmit; pack digest (BLAKE3) + gen monotonicity ↔ `MerkleFrozenEnvelope` / A2 `LaneSlot` refusal semantics.
- [-] **T3.3** Chain-attestable decisions (fixed-point replay → decision artifacts on chain) — DEFERRED: interesting fusion (LatCal-adjacent) but zero consumer today; revisit only if the authority node ever needs auditable kernel decisions.

---

**Cleanup (rides every phase's completion):** `.raw/llm.asm` removed at the verdict commit (already applied to Phase 0's lane); per-phase `CARGO_TARGET_DIR` dirs removed same-session; Phase 1 VM images torn down at close; every landing carries its df-delta line per the teardown law.
