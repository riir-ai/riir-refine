# 461 — llm.asm 05-ebpf-jev: kernel-resident calibrated egress gate (eBPF LSM)

**Status:** DISTILLED — pending owner decision (POC lane filed plan-first: `.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md`; the transcription batch is pre-registered there as its Phase 2 — zero corpus edits this session)
**Date:** 2026-11-30
**Source:** https://github.com/alesha-pro/llm.asm, dir `05-ebpf-jev/` — "eBPF-Jev: 21 KB Recurrent Decision Model Inside Linux 6.12 eBPF LSM". PIN `677cd6c893ae884842c21d3776f44d4b0663148d` (tip at clone time), MIT (`../LICENSE`: "Copyright (c) 2026 Alexey Fateev (alesha-pro)"). Shallow clone `riir-refine/.raw/llm.asm`, REMOVED at close per the .raw law; every quote below byte-verified at the pin this session.
**Author lineage:** alesha-pro = Alexey Fateev — already a twice-distilled source (maya-inkling-mini: Research 429 / Batches 379–380 + the 2026-11-22 moved-surface re-distill). "Jev-style" is the author's own vocabulary for the tiny decision-model family; possibly the same "Jev" our reflex harness carries lanes for (AgentJev, reflex Issue 025; the Jev-Mem backend, Issue 081) — flagged UNVERIFIED, never load-bearing here.
**Ask:** user-directed @research × @distill + "we need poc lane for this … worth poc via cloudflare container to see it work or not". Both adjudicated (§6).

## Verdict

**YES B− corpus (sec + rust_perf mixed transcription batch — nominal Batch 433, Plan 429 filed plan-first THIS session, Research 461) / LANE INTEL MEDIUM-HIGH — the agent-egress-guard family's FIRST kernel-enforcement source, and the workspace's first eBPF/LSM lane / PRODUCT COVERAGE — family extension, not famous-lib seeding (the agent-egress-guard family already holds spillway B340, safeagents/atif-scan B342, 0sec-labs B350, foxguard B351, coganchor B393, open-daytona-class pools; this adds the kernel arm none of them carry).**

GOAT lead: R4 `sigmoid-lut-integer-domain-no-float-env` (rust_perf — benchable with a caveat; see §4). All sec candidates suggestion-only NotBenchable-by-domain (enforcement outcomes — the Batch-136 annotation class), decision content first-class.

## 1. What it is (verified at the pin)

A 21,280-byte fixed-point INT8 recurrent decision model running inside **five** Linux 6.12.118 eBPF LSM hooks — `lsm/task_alloc`, `lsm/bprm_check_security`, `lsm/file_open`, `lsm/socket_connect`, `lsm/socket_sendmsg` — deciding multi-step secret exfiltration in-kernel (README L3: "to detect and block multi-step secret exfiltration with `-EPERM` before a single packet leaves the machine"). Verified surface:

- **Verifier-clean:** README L6 — "21,457 processed instructions in the real Linux `6.12.118` eBPF verifier (limit: 1,000,000)"; hardened socket_connect 23,125; zero floats, zero tail calls, everything through bounded `bpf_loop` (bpf.c L301–319: `bpf_loop(62,gram,…)` / `bpf_loop(32,tree_eval,…)` for the GBDT comparator / `bpf_loop(64,hidden,…)` / `bpf_loop(4,head,…)`).
- **Recurrence:** 32-byte `h[32]` in `BPF_MAP_TYPE_TASK_STORAGE`; `task_alloc` copies parent→child (fork), `bprm_check_security` updates on exec; `h_next[0..31] = h1[0..31]` stored back every scored event (SPEC_CONTRACT L24–25).
- **The math (SPEC_CONTRACT §2, frozen):** `in[64] = x[32] ⊕ h_prev[32]`; L1 64→64 INT8×INT8 + INT32 bias + arithmetic right-shift + ReLU + clamp i8; L2 64→4 INT8 → `logit = clamp_i32(acc >> shift2, -128, 127)` → "`prob_u8[k] = sigmoid_lut[logit + 128]` // 256-byte calibrated LUT" (L31). Four heads: `exfil_risk | evasion_chain | benign_dev_workflow | uncertainty`.
- **The decision (bpf.c L323–325, byte-verified):**
  ```c
  if (dst==2 && (floor || (s->scores[0]>=weights->thresh_deny &&
                        s->scores[3]<=weights->max_uncertainty)))
      action = floor && s->scores[3]>weights->max_uncertainty ? ABSTAIN_DENY : DENY;
  ```
  and warden.c L140 labels the actions `{"ALLOW","DENY -EPERM","ABSTAIN_DENY -EPERM"}` — **both deny flavors return -EPERM**. The compound is precise: the LEARNED deny fires only when calibrated-confident (`risk ≥ thresh_deny ∧ uncertainty ≤ max_uncertainty`); the DETERMINISTIC FLOOR (protected-open taint → unapproved destination) denies regardless, and when the model is uncertain on the floor path the block is *labeled* `ABSTAIN_DENY` — still blocked, but routed as an abstention-flavored event for review/teacher-labeling rather than counted as a confident enforcement decision. Uncertain + no floor → ALLOW with a `BPF_RINGBUF` event (observed, fail-open, labeled). eval_report L101 confirms: "The floor still denies ambiguous protected-to-unapproved connections."
- **Feature vector frozen (SPEC_CONTRACT §3):** 16 structured kernel features (event type, protected-object class, open mode, exec class, fork depth, dst CIDR class, port bucket, time-since-protected bucket, protected/exec counters, inherited taint, benign allowlist hint) + 16-d pooled INT8 FNV-1a 3-gram path embedding (`emb[1024][16]` in a flat BPF array map).
- **Hot-swap:** README L9 — "Double-buffered atomic weight hot-swap (`models_map[2]`, generation counter + reader reference count) with zero reboot and zero hook reload"; pack carries `model_gen` (+ `thresh_deny`/`max_uncertainty` as DATA in the pack — thresholds swap with weights).
- **Numbers (self-reported, their fixture):** held-out 3,840 workflows / 24 disjoint families — `rule_fsm` (deny-after-secret-read) **500.0 false denies/1000** / `oblivious_gbdt` and `stateless_mlp` 0.0 FP but **50.0% strict-gate recall** / `recurrent_jev` 0.0 FP, **75.0% recall (+25 pp)**, evasion F1 0.947, ECE 0.025 (README L58–62 table); matched-application holdout 1,536 → 0 FP / 100% recall / risk ECE 0.0025 (eval_report L132, with CIs). Latency: 5.65 µs p50 / 12.25 µs p99 hook over 10,000 live UDP connects; full syscall p50 11.95 µs (README L74). Their own honesty marker: "Calibration describes probability accuracy on this fixture distribution" (eval_report L101).
- **Parity:** 500/500 bit-exact (`0-LSB`) Python↔userspace-C↔live-kernel (`ml/out/parity_vectors.json`, shipped).
- **Hardening (README §Hardening):** `socket_sendmsg` covers unconnected `sendto`; `--cgroup-taint` mirrors protected reads into per-cgroup state so taint follows siblings/pipes/`setsid` children that never inherited task storage; `read_sockaddr()` resolves `AF_UNSPEC` through `skc_family`, normalizes `::ffff:` v4-mapped, **fails closed on unparseable destinations once tainted**; `--allow-dst` allowlist; `/work` isolation unmounts the 9p share and covers it with `ro,mode=0700` tmpfs "so agents cannot read or patch the warden, model, or harness" (README L84).
- **Red-team arena:** a 4-agent `pi.dev` swarm against one KVM guest (per-agent roles: surface audit, socket matrix, compiled C syscalls, cross-process IPC), plus an offline `unshare -Urn` egress arena — simulated corporate perimeter allowlisted via `--allow-dst`, an external sink on documentation-range IPs, canary counting at every service.
- **The training half:** `ml/` ships the whole loop — `generate_dataset.py` (deterministic seeds `812800000 + family*1000 + rep`; SPLITS [48,12,12,24] families × 160 workflows; 24 eval families disjoint from the 48 train families), `neural.py` (fixed-point INT8 model + calibrated LUT training), `trees.py` (the GBDT comparator), `align.py` (the 10-second CPU alignment for live false-deny / OOD recovery), `train_and_eval.py`, and the pretrained packs in `ml/out/`.

## 2. Mechanism distill (the five primitives)

1. **Kernel-resident calibrated multi-head gate** — a fixed-point INT8 recurrent forward at an LSM hook, four calibrated u8 heads, decision = deterministic-floor ∨ (confident-risk ∧ low-uncertainty). The gate is small enough to be verifier-clean and deterministic enough to be replayable.
2. **Process-lifetime recurrent taint state** — `h[32]` + counters carried across fork/exec via task storage; the cgroup mirror arm catches the inheritance holes (siblings, pipes, setsid). Stateless scoring is the measured anti-regime: 50% recall at 0 FP vs 75% with recurrence, same size (21,280 B both).
3. **Confidence-gated enforcement with typed abstention** — learned deny requires confidence; the floor is the fail-closed backstop; uncertainty is a FIRST-CLASS output that routes events to review, never silently folded into allow or deny.
4. **Frozen binary weight pack + double-buffered atomic swap** — magic `JEV1` + `model_gen` + thresholds in-pack; two map slots, gen check, reader refcount; hot-swap with zero hook reload.
5. **The closed self-evolve loop** — RINGBUF events → review/teacher labeling → 10-second CPU re-align (`align.py`) → atomic swap. The retrain half is commodity (tiny MLP + quantize + temperature calibrate; nothing novel), the LOOP SHAPE is the value.

## 3. Prior art (the §4 sweep — what stays distinct)

NN-in-eBPF is **published class-level prior art** — the composition is what is new:

- **DSN 2024** — "Real-Time Intrusion Detection and Prevention with Neural Network in Kernel using eBPF" (Zhang et al., integer-only NN inference in eBPF, cited-by 29) — the class anchor: in-kernel NN for network-path intrusion detection. NOT agent egress, NOT LSM-path enforcement of process behavior, NOT recurrent per-process state, NOT calibrated multi-head + abstention, NOT hot-swap.
- **arXiv:2409.06452** — ransomware detection with ML models embedded in eBPF programs (2024) — ML-in-eBPF detection, not synchronous LSM denial with calibrated abstention.
- **GPTtrace / eunomia.dev** — eBPF × AI as observability (AI consuming traces), the inverse direction.
- **Eren Arı, "Synchronous Kernel-Level Denial via eBPF LSM: A Case Against the Detect-and-Alert Paradigm"** (Medium) — the LSM-deny-over-alert concept; policy-shaped, no learned gate.
- **Cloudflare's own eBPF replatforming blog** — LSM BPF hooks for security policy at CF scale (their infra, not a product).
- **aya-rs** — Rust LSM program support exists (relevant for any future OUR-loader lane: the loader need not be C).

**Pinned novelty claim (the §1.5 precondition sentence):** *a calibrated fixed-point multi-head decision gate with per-process recurrent taint state, uncertainty-typed abstention, and double-buffered weight hot-swap, running inside the Linux LSM hook path as an enforcement plane for AI-agent secret exfiltration — distinguished from the DSN-2024/ransomware-ML class (network-path detectors, no LSM enforcement of process lifetime, no calibrated abstention, no hot-swap) and from Tetragon/Tracee/Falco (policy/rule engines, no learned calibrated gate) by the decision itself living in-kernel, verifier-clean, at single-digit-µs latency.*

## 4. Dedup vs our corpora (greps recorded this session)

sec corpus (`src/domains/sec/corpus.rs`, greps `egress|exfil|taint` — every hit read): the egress family owns URL choice (`unvalidated-egress-url`), policy-layer defeat (`egress-control-bypass-flag`), resolve-pinning (`egress-resolve-pinned-address-validate` B415), discovery-fed egress (`mdns-discovery-fed-egress-unauthenticated` B398), call-level taint (`read-output-trust-inherits-argument-taint`), admission authority (`removed-span-veto-outscopes-recovery-path`), argv credentials (B342), child authority (B393). **Zero owners of: a confidence-gated learned deny at an enforcement boundary; process-lifetime recurrent state; the kernel arm.** Adjudications to carry in-rule:

- R1 vs **`probe-unknown-tri-state` (B422)** — B422 owns the CONSUMER's bool-collapse (Confirmed/Refused/Unknown, fail closed AND loud); R1 owns the GATE EMITTING the typed third action at an enforcement boundary + the deterministic-floor backstop. Compose, never merge.
- R1 vs **`llm-gate-closed-schema-decision-in-code` (B420)** — B420 owns WHO decides (code over LLM output) at API-gating shape; R1 is the same "decision in code" law at a kernel/enforcement plane with a LEARNED head under it — different plane, adjacent genus, cite.
- R1 vs **`unvalidated-egress-url`** — URL-choice axis vs confidence-gating axis; distinct, compose (a denied exfil URL is also an unvalidated URL).
- R2 vs **`read-output-trust-inherits-argument-taint`** — call-level provenance vs process-lifetime recurrence; different layer + sink, adjacent genus note mandatory (the spillway B340 rules are the family neighbors).
- R4 vs **kernel_opt B189 `exact-bf16-domain-activation-lut`** (+ the B242/B276 riders, the mlx-serve R5 kill precedent) — B189 owns exactness of activation eval in a FLOAT domain; R4 owns the NO-FLOAT environment (eBPF verifier bans floats; expf is illegal, the LUT is the only sigmoid). Mandatory in-rule adjudication both directions; the regimes are disjoint by legality, not by precision taste.

The INT8×INT8 dot with i32 accumulators is textbook quantization — no rule (the issue-940 pin-order law cites it, never re-lands it). The bounded `bpf_loop` tree-eval pattern (GBDT in BPF) is eBPF-specific with no Rust fix-space — annotation, not a rule; **kernel_opt is the tempting WRONG domain** (GPU kernels only, per the routing table).

## 5. Fusion map (the self-evolve product aim — what this does for OUR stack)

| Their primitive | Our shipped substrate | The fusion |
|---|---|---|
| Fixed-point INT8 gate, pinned shift/acc order | katgpt-rs Issue 940 determinism law; LatCal fixed-point bridge | The gate is a **replayable, attestable decision** — add a BLAKE3 pack digest to the JEV1 pack and every kernel decision is replay-able bit-exactly (the 500-vector parity harness is the template) |
| `models_map[2]` + gen + refcount hot-swap | `MerkleFrozenEnvelope` freeze/thaw; instinct A2 `LaneSlot` epoch swap (advance/idempotent, fork+downgrade refused) | The same law in kernel space; our A2 refusal semantics map 1:1 onto the `model_gen` check |
| Uncertainty head + `ABSTAIN_DENY` | reflex fused abstain (`CorpusDistanceGate`); B422 tri-state | Abstention-first serving at the ENFORCEMENT plane — the first place our abstention contract has a kernel-shaped consumer |
| RINGBUF events → `align.py` teacher loop | refine traj store + `--misses` intake + `adoption_gate` demote/readmit | The loop shape is ours already (observe → label → re-decide → bounded swap); the mapping is wiring, not new machinery |
| `h[32]` per-process recurrence | katgpt-sense `evolve_belief` per-NPC belief kernels | Same math family; the enforcement plane is a new consumer of bounded recurrent latent state |
| LSM hooks as the enforcement surface | refine `code_egress` consent (process-level), the sec agent-egress-guard family | The kernel arm the family lacked: our egress guards are in-process consent gates today; LSM is the OS-level arm |
| The KVM red-team arena + offline egress netns with canary counting | our seal e2e lanes (bots + verdict greps) | Reusable eval methodology: red-team agents against a monitored guest with canary-counted sinks |

## 6. The user's two questions

**Q1 "we have some proposal/plan around kernel somewhere, this one is second that"** — grep-verified this session (`ebpf|bpf_prog_type|task_storage|lsm=` over all workspace `**/*.md`, 5 matches): **no eBPF/LSM plan exists.** The two standing kernel-side records are (a) the league doc's SchedBlame citation (arXiv:2609.02052 — "eBPF/Linux-only, so adoption is a record, not a dependency") and (b) the kapteko lane-intel row (2026-11-22, this queue) whose container-kernel section explicitly records that "device/eBPF/privileged access" does NOT survive containerization and CF's kernel specifics are UNVERIFIED. So this lane is the FIRST eBPF lane, not the second — the owner's recollection most likely points at those two records, or at llm.asm's own `04-ring1-kernel-surgeon/` sibling directory (same repo, a different lane — out of scope here).

**Q2 "worth poc via cloudflare container"** — **REFUSED for the LSM part, on kernel grounds, not convenience grounds:** an LSM BPF program is loaded onto a kernel (`BPF_PROG_TYPE_LSM`), which requires `CAP_BPF`-class privilege (`CAP_SYS_ADMIN`/`CAP_MAC_ADMIN` for the LSM attachment) and a kernel built `CONFIG_BPF_LSM=y` and booted with `lsm=...,bpf`. Cloudflare Containers run each container inside its own lightweight VM whose kernel is provider-managed: the tenant can neither choose the guest kernel's build/boot parameters nor hold the BPF-load privileges — so the program cannot be loaded at all (verdict-round-1 correction: the first draft wrongly said the hook "would police the host" — there is no shared host kernel in the picture; the refusal holds for the control/privilege grounds above). The repo's own testbed confirms the requirement surface: `testbed/build.sh` "Builds disposable Debian trixie Linux 6.12 KVM image (CONFIG_BPF_LSM=y)" (README L160; SPEC_CONTRACT L6 "Linux 6.12 KVM testbed, `CONFIG_BPF_LSM=y`, `lsm=...,bpf`"), i.e. even the author runs it in a purpose-built KVM guest, not a container. The house already recorded the shape (kapteko row: io_uring survives containers; eBPF/privileged does not). Feasible venues, ranked in Plan 429 Phase 1: the author's own Docker+sudo+KVM testbed on any Linux host with `/dev/kvm` (WSL2-custom-kernel on the 4090; a Debian trixie QEMU VM on a Mac as the slow fallback; the owner-named future bare-metal Linux node as the natural permanent home). Honest corollary the owner's framing should absorb: **the m5ultra authority node is macOS — eBPF LSM can never run there**; the guard's home is Linux bare metal / Linux agent hosts, full stop.

## 7. Weakest points (named by me)

1. **Self-reported eval on the author's own generator.** The 0-FP/75%-recall/F1-0.947 numbers come from `generate_dataset.py`'s own workflow grammar (deterministic seeds, 24 held-out families of the SAME generator); the eval report itself says calibration "describes probability accuracy on this fixture distribution". Our PoC Phase 0 builds an INDEPENDENT corpus (grammar-not-answers discipline: never re-score on their generator and call it validation) and pre-registers the recurrence-vs-stateless bar.
2. **Public weights + deterministic gate = optimizable evasion.** The pack ships on GitHub; an adversary can download `ebpf_jev_model.bin` and craft feature sequences landing in the benign head offline. Their `/work` isolation defends against the monitored agent reading the warden at runtime, but the public-pack exposure is structural. This is itself decision-content (face/candidate: `public-weights-deterministic-gate-optimization-surface` — sealed weights + rotation, which their hot-swap supports).
3. **Fail-open on learned-path uncertainty** — uncertain non-floor events ALLOW (with a RINGBUF record). That is the right FP posture and the floor backstop is fail-closed, but a detector-only posture (no floor) would be fail-open; any transcription must carry the floor as load-bearing, never optional.
4. **Latency numbers are KVM-guest numbers** (their own harness, their box) — provenance, never bars.

## 8. Track split + Path 0.5

- **Track (a) modelless:** the gate MECHANISM (fixed-point forward, LUT sigmoid, recurrence, typed abstention) is modelless-portable and deterministic — Plan 429 Phase 0 ports it and replays their 500 parity vectors bit-exactly. This is the POC's core.
- **Track (b) self-adaptive:** hot-swap + teacher loop = our shipped laws (§5); fusion record only.
- **Track (c) model-based / Path 0.5:** the 10-second CPU retrain (`align.py`) is commodity — tiny MLP + quantize + shared-temperature calibration; no optimizer/loss/schedule/curriculum innovation → **no riir-train plan** (one-line redirect with justification, per the skill). The three-track adversarial panel was NOT fired: the first-pass classification routes to sec/rust_perf enforcement-serving, never to riir-train, and no training-only paper is being PASSed — the training half is closed as commodity with the reason recorded here.

## 9. Routing + files

- **Repo: riir-refine** (fusion-priority-#1 consumer: the sec agent-egress-guard family + the self-evolve loop). Files this session: this note (Research 461) + `.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md` (the POC lane + the batch pre-registration) + the queue row in `.distill/001_mining_queue_snapshot.md`. Highwaters 460→461 / 428→429 bumped in the same commit; `dual_allocation_gate` 0/0/0 at allocation.
- Candidates for Batch 433 (pre-registered, dedup-at-mining binds): sec **R1** `calibrated-egress-gate-confidence-gated-deny` (B− — the learned-deny confidence contract + `ABSTAIN_DENY` tri-state + the 500/1000 single-signal anti-regime; adjudications per §4) · sec **R2** `process-recurrent-taint-carry-across-spawn` (B− — task-storage carry across fork/exec + the cgroup mirror arm; the 50%→75% recall datum is the anti-regime evidence) · sec **R3** `public-weights-deterministic-gate-optimization-surface` (C+ face-or-drop) · rust_perf **R4** `sigmoid-lut-integer-domain-no-float-env` (B−, the GOAT lead — benchable LUT-vs-softfloat cell with the legality caveat; mandatory B189 adjudication). Dropped at verdict: oblivious-tree BPF eval (eBPF-specific, no Rust fix-space), INT8 dot (textbook), FNV-3-gram fold (dedup-collides with entries_50/entries_103 FNV material).
- **Yield:** 2–4 rules + 1–2 faces after ~50% falsification.
- **PASS-Redirects:** n/a (YES verdict; the two prior-art anchors — DSN 2024 + arXiv:2409.06452 — are cited above and in this note, so `grep DSN`/`grep 2409.06452` hit here first).

## 10. Caveats

Fast-moving young repo (single shallow pin — re-clone + re-pin at Plan 429 T0, the maya precedent: upstream already rewrote history once on this author). All quality numbers self-reported on their fixture — provenance, never bars. UNREAD residue: `warden.c` full body (~beyond the greps), `neural.py`/`align.py` bodies, `ebpf_jev.bpf.c` beyond the decision/hook greps, the `demo/` arena code — re-read rows carried into Plan 429 T0. Outbound-PR lane: n/a (C + Python + eBPF; we mine, never PR here). The venue refusal (§6 Q2) is a recorded decision, revisitable only with new facts (e.g. CF announcing privileged host-kernel access — they have not).

NOTHING INVENTED — every quote read at the pin this session; every corpus claim a live grep this session; the prior-art claims cite the §4 sweep actually run.

Session: zed-m3-ebpf-jev-distill, epoch 1796148000
