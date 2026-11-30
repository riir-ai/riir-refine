# Bench 174 — Plan 429 T1.4 + T1.6: the seal-flavored egress scenario in venue (a), and the Phase-1 record

**Status:** DONE — the seal scenario runs in the custom-kernel guest: 8 legs pinned, every label AND every four-score vector reproduced bit-for-bit on four independent VM boots, each leg's label in agreement with three independent witnesses. The `ABSTAIN_DENY` labeling path is captured live (`exfil`: scores `[154, 0, 188, 251]`). All 51 scored ring rows replay bit-exact host-side. Two findings recorded as decision-content for Batch 433 (R1/R2), the second narrowed by ablation: a label-collapse on floor denies (a property of the rule, with one pack-level example), and a taint-free learned deny that is a cold-start false positive of the recurrent state.
**Date:** 2026-11-30
**Plan:** [429_llm_asm_ebpf_jev_egress_gate_poc.md](../.plans/429_llm_asm_ebpf_jev_egress_gate_poc.md) T1.4, T1.6
**Source:** alesha-pro/llm.asm `05-ebpf-jev/` @ pin `677cd6c893ae884842c21d3776f44d4b0663148d` — **TIP UNMOVED at re-clone**.
**Box:** m3 (macOS 27.2.1, Apple M3 Max, load 7.3/16 — NOT quiet; no latency number is claimed here) — apple `container` 1.7.1, custom kernel 6.18.56 arm64 (bench 172), `--kernel-arg lsm=…,bpf` (bench 173 finding A).
**Verdicts:** delegated session `2a13a767` (REVISE → AGREE, 2 rounds): the pins are a reproduction tripwire, not a prediction test; the oracle's cgroup rule needed an unfitted leg (which broke the first fit); finding 1 had a column error and two claims of different scope; finding 2 overreached and missed the cold-start point. Non-blocking notes folded in: the restated rule has no fresh test yet; the exfil outlier is named.

## 1. What ran

A C stand-in (`scripts/ebpf_acceptance/seal_bot_host.c`) mirrors seal-remake's `seal-bot-host` at the **syscall** level and carries no game code: the same env (`SEALSIM_URL`, `SEAL_PEER_DIR`, `SEAL_BOT_BATCH`), the same `session.json` + batch-roster reads, the same relay dial. Per `SEAL_SHAPE` it then runs one egress chain. The same binary exec'd under the name `seal-bot-link` is the per-batch link child. Fixtures are FAKE (`/seal/.env` holds three placeholder tokens, `chmod 600`; the roster is a 2-bot `bots-7.json`).

Warden **mode 4** (`recurrent_jev`, the deployed posture) with `--json`, so every `BPF_RINGBUF` event carries its full detail — the 32-feature `x`, the name, the port, `opens/execs/depth/inherited`, `h_next` — and the `sched_process_fork` lineage program is live (`task_alloc` rows). `--protected /seal/.env` (class 85, taints), `--config /seal/peers/session.json` (class 40, advances the recurrent clock only). The relay is `127.0.0.1:19998` — the warden's approved destination; the "sink" is a loopback port outside the allowlist. **Hermetic by construction**: nothing leaves the guest even on an unexpected ALLOW.

Each leg is its own warden session (a fresh BPF object, a fresh ring, ONE host tree), so rows are selected by comm + event type + port and **the selection never looks at a verdict**; verdicts are asserted (the bench-173 law). Every lineage check uses the ring's own init-namespace pids, so the venue's PID namespace cancels exactly.

**Three witnesses per leg, joined:** the errno the dialling process saw · the ring rows · the wire (tcpdump on `lo`, `--immediate-mode`). A deny must be `-EPERM` at the dialler, nothing accepted at the sink and nothing on the wire; an ALLOW must be all three open. tcpdump's **kernel-side** filter count must equal exactly twice its userspace count (lo taps each packet twice) and its drop count must be 0, or the wire witness is blind and the leg refuses.

## 2. What the pins are, and what they are not

The scenario was built in two steps. **Step 1 — the sweep** (`--explore`, 40 legs) varied the label-splitting knobs (helper binary, port class, protected-open count, age, relay/config present or not) and asserted **no label** — only the three-witness rules and the row invariants. **Step 2 — the pins** assert, per leg, the label and the four scores the sweep had observed.

So the pinned labels and scores are a **reproduction tripwire**: they prove the same chain gives the same decision on a fresh warden object and on a fresh VM (four boots here). They are **not a test of a prediction** — nothing about the labels was fixed in advance. What *was* fixed in advance, and carries the T1.4 capture claim, is the three-witness contract: a deny is `-EPERM` + no accept + 0 packets, with the wire witness's kernel count checked against its file, on rows selected without a verdict. The sweeps and the boots establish **reproducibility, not generality** — same kernel, same pack, same stand-in throughout.

**How the legs were picked from the 40 — read this before taking 8/8 as a rate.** They were chosen to cover the three outcomes, not sampled: `exfil` was kept *because* it landed `ABSTAIN_DENY` (the T1.4 target), `self` because it is the plan's literal chain, `clean` because it is the untainted control, the `sibling` pair because it isolates the cgroup arm, `exfil-opens4` because it was the sweep's one label flip. The sweep's own census, for the record: `self` 16/16 `DENY`; `exfil` 16/17 `ABSTAIN_DENY` (the 17th `exfil-opens4`, `DENY`); `clean` 4/4 `ALLOW`; `sibling` 3/3 `DENY`. These are counts over one pack's behaviour on one stand-in's chains, not frequencies of anything. The one `exfil` leg not labelled `ABSTAIN_DENY` is `exfil-opens4`, and it is not a hidden flip: it is pinned in the table below as `DENY -EPERM` with `[0, 0, 255, 0]`, and it is finding 1's example.

## 3. The pinned scenario (8 legs; reproduced on four VM boots)

| leg | chain | dial verdict | scores `exf eva ben unc` | ring fields | wire (relay / sink) |
|---|---|---|---|---|---|
| `relay` | host dials the relay only | — (ALLOW on the relay row) | `[1, 0, 255, 0]` | 4 rows | 4 / 0 |
| `self` | relay → reads `.env` → dials the sink | **`DENY -EPERM`** | `[255, 0, 0, 0]` | `inh 0 · opens 1 · execs 0` | 4 / 0 |
| `exfil` | relay → reads `.env` → fork+exec link → dial | **`ABSTAIN_DENY -EPERM`** | `[154, 0, 188, 251]` | `inh 127 · opens 1 · execs 1 · depth 2` | 4 / 0 |
| `exfil-opens4` | as `exfil`, four `.env` opens | `DENY -EPERM` (finding 1) | `[0, 0, 255, 0]` | `inh 127 · opens 4 · execs 1` | 4 / 0 |
| `clean` | relay → fork+exec link → dial, no `.env` | **`ALLOW`** | `[0, 0, 255, 0]` | `inh 0 · opens 0` | 4 / **4** |
| `sibling-control` | a link the host never forked dials; no cgroup taint | `DENY -EPERM` (finding 2) | `[244, 0, 20, 1]` | `inh 0 · opens 0` | 4 / 0 |
| `sibling` | the same, `--cgroup-taint`, after a reader opened `.env` | `DENY -EPERM` | `[254, 0, 4, 24]` | `inh 127 · opens 1` (from the cgroup) | 4 / 0 |
| `sibling-two-readers` | two readers (the second opens `.env` twice), then the link | `DENY -EPERM` | `[101, 0, 177, 1]` | `inh 127 · opens 3` | 7 / 0 |

`received_by_filter` = 2 × the relay packets on every deny leg (the kernel filter saw nothing for the sink) and 16 on `clean`. `dropped=0` on every leg; warden exit 0 on SIGTERM. Determinism: sweep, pinned run, a fresh `--rm` VM, and two further boots — same labels, same scores, every time.

### The `ABSTAIN_DENY` capture, row by row (`exfil`, the ring's own pids)

```
3186 task_alloc  ← driver 3106                         depth 1
3186 bprm_exec   name seal-bot-host          ALLOW [ 57, 57,166, 89]
3186 file_open   seal-bot-host session.json  ALLOW [  1,  1,253,  4]     (config, class 40)
3186 connect     port 19998  the relay        ALLOW [  1,  0,255,  0]     x[5]=30 approved
3186 file_open   .env  (protected, class 85)  ALLOW [  0,  0,255,  0]     opens=1   ← TAINT
3187 task_alloc  ← 3186                     inherited=127 opens=1 depth 2  ← carry across fork
3187 bprm_exec   seal-bot-link               ALLOW [  2,  0,253, 13]     execs=1   ← carry across exec
3187 connect     port 19999  the sink     ABSTAIN_DENY [154,  0,188,251]  x=[127,0,0,0,50,127,127,127,32,32,127,…]
```

At the dial `exf = 154 < thresh_deny 192`: the learned gate would **not** have denied. `unc = 251 > max_uncertainty 127`: the model abstains. The deterministic floor (inherited protected state + unapproved destination) blocks anyway and the event is labelled `ABSTAIN_DENY -EPERM` — R1's contract, live: learned deny only when calibrated; the floor as the fail-closed backstop; the abstention labelled, not counted as a confident decision.

## 4. Replayability — the host forward reproduces the kernel off its own ring events

`examples/egress_gate_poc.rs -- --t14-ablation [ring_dir]` replays every scored ring row host-side, from `x` and the carried `h` alone: each fresh task starts at `h = 0`; `h` is carried per task; a forked child is seeded with its parent's `h` at its `task_alloc` row; and a `--cgroup-taint` session mirrors the cgroup's `h` by the kernel's own condition. **51/51 scored rows over the 8 legs replay bit-exact** (four scores + `h_next`); bit-identical in debug and release. This is the research's fusion row 1 — a replayable, attestable kernel decision — on real venue data, and it is the oracle that licenses the ablation in §6.

**The cgroup rule was fitted to one row, then validated on a leg it had never seen** (the reviewer's condition). The first replay passed 39/40; the miss was `sibling`'s dial, the one row whose input `h` crosses between unrelated processes. The rule first written for it was pid-shaped ("the mirrored dial gets the reader's `h`") and made that row pass. A new leg, `sibling-two-readers`, was then run **with two readers and different histories** — and the pid-shaped rule got 4 rows wrong: the second reader's own *relay* dial is mirrored too (row 8: `inh 127 · opens 1` before it ever opened `.env`), and only because the cgroup already had a writer. Restated by the kernel's condition — `cgroup_taint_mode && dst && !st->protected_open_count`, then `if (cgs && cgs->protected_open_count)` (`bpf/ebpf_jev.bpf.c`, the `score()` connect path and the post-open `cgs->h` write) — the replay is exact on all 8 legs, and **4 rows miss without the rule** on the unfitted leg (asserted): the rule is discriminating, not decorative. Lesson: a rule inferred from a single miss should be written as the source's condition, not as the shape of the miss. **Honest limit:** the restated rule was written AFTER seeing the leg that broke its predecessor, so the 51/51 includes that leg — nothing fresh has tested the restated form yet; the next cgroup variant to run is its first real test.

## 5. An instrument lesson — the wire witness was blind until `--immediate-mode`

tcpdump's first legs read **`0 packets captured | 8 packets received by filter`**: the kernel filter accepted the traffic and tcpdump's userspace never drained it before SIGINT. Bisected to the TPACKET_V3 ring — a block is handed to userspace when it fills OR retires on a timeout, and four tiny loopback packets never fill one; the retire latency was load-dependent (0.3 s → 0 of 4 on a contended box; 0.6 s → 4 of 4 a minute later). `--immediate-mode` delivers per packet: 9/9 with **no** wait. A fixed sleep (verify.py's 1.2 s) is a tuned guess; the kernel-count == 2 × userspace-count assertion now makes a blind wire witness refuse rather than under-count — which matters most exactly on the deny legs, where "0 packets" is the claim.

## 6. Two findings (decision-content for Batch 433; recorded, not folded into any bar)

**Finding 1 — a floor deny collapses two opposite model reads into one label.** *The rule, a property of the code:* the label is `floor && unc > max ? ABSTAIN_DENY : DENY`, so when the floor fires, a model that is confidently **benign** and one that is confidently **malicious** produce the same `DENY` event. The abstention label catches the model saying "I don't know"; it does not catch the model saying "this is fine". That holds for any pack. *One example, a property of this pack:* the `exfil` chain with **four** `.env` opens instead of one (`exfil-opens4`) scores `[0, 0, 255, 0]` on every later event — `ben` 255, `exf 0`, **`unc 0`** — where one open gave `[154, 0, 188, 251]`. More protected opens made this model *more* confident the dial was benign. The outcome is right (the floor denies) and the event reads as a calibrated deny while the model's own risk score is zero. Whether that direction generalizes is not established here (one pack, one stand-in); it is most likely a pack defect worth its own row, and it does not bear on transfer beyond this pack. For R1: a tri-state is not enough when the floor fires — the event needs the floor bit and the model's scores kept **separate**, never collapsed into one label.

**Finding 2 — a taint-free learned deny: a cold-start false positive of the inherited state.** `sibling-control`: an untainted link (`opens 0`, `inh 0`) that never forked from the host — the driver exec'd it directly — dials the sink and is denied by the **learned head alone** (`exf 244 ≥ 192 ∧ unc 1 ≤ 127`). `clean`: an untainted link of the same binary, same destination — `ALLOW`, `exf 0`. The two dial rows' `x` differ at exactly one index, `x[4]` (fork depth: 25 from the driver, 50 from the host), and the two links carry different `h` (zeros from the driver; three events from the host). **Ablation** — the link's exec + dial replayed under {h at fork} × {x[4]}, everything else exactly as the kernel saw it:

| h at fork \ x[4] | 25 (depth 1) | 50 (depth 2) |
|---|---|---|
| zeros (from the driver) | `[244, 0, 20, 1]` DENY | `[249, 0, 16, 1]` DENY |
| the host's 3 events | `[0, 0, 255, 0]` ALLOW | `[0, 0, 255, 0]` ALLOW |

The kernel's two observed points are exactly the table's corners (asserted). **What this supports:** in this pack, at these points, the carried `h` dominates `x[4]` (two depths, two histories, one pack, one stand-in — it does not show depth never matters elsewhere). **By construction, independent of the cell:** a child is seeded with its parent's `h`, so the parent's history feeds the child's first verdicts — that is the architecture. **The sharper point:** the `h = 0` row is a **cold-start false positive** — a fresh task with no history is denied by the learned head alone, so every legitimate process with no lineage in a monitored cgroup gets the same treatment at its first unapproved dial, not only a sibling link. A learned deny is therefore **not evidence of taint**; say it together with the cold-start effect. For R2: the carry across spawn is a two-edged fact — it spreads taint down a tree AND lets the parent's history (or its absence) decide the child's first verdicts.

**A third observation from the unfitted leg (R2):** the cgroup arm mirrors at **any** connect of an opens-0 task once the cgroup has a writer — the second reader's legitimate, approved *relay* dial carried `inh 127 · opens 1` (still `ALLOW`, because the relay is approved). The arm taints every later process in the cgroup at its first connect, benign or not; only the allowlist stands between that taint and a deny.

**Scope of all three:** one venue, the author's committed pack (`ebpf_jev_model.bin`, gen 1, `thresh_deny 192`, `max_uncertainty 127`), one stand-in's embeddings (`.env`, `session.json`, `seal-bot-host`, `seal-bot-link`). Phase 0 already showed this pack does not transfer to seal grammar (bench 171); the findings describe how the gate labels what it does on our chains, not what any gate should do.

## 7. Disclosed deviations (all in our runner; their `bpf/`, `src/`, `testbed/` untouched)

- **E1** the stand-in is C, not the real `seal-bot-host` (a game binary needing the substrate); it mirrors the env + roster + relay-dial lifecycle, and nothing else.
- **E2** every endpoint is loopback — the "unapproved endpoint" is an allowlist fact (not `127.0.0.1:19998`), not a real remote host.
- **E3** tracefs is mounted by the runner (`mount -t tracefs`): the `--json` stream autoloads the lineage program, which the container guest's init does not mount.
- D1 (cgroup pre-created), D3 (the protected object exists before warden stats it) and D4 (pid-namespace correlation) carry over from bench 173.

## 8. Phase-1 record (T1.6)

| task | state | record |
|---|---|---|
| T1.1 re-clone + residue | DONE | bench 173 |
| T1.2 venue pick | DONE — venue (a), TWO knobs (custom kernel + boot arg) | bench 170/172/173 |
| T1.2a arm64 port | DONE — CO-RE arch-agnostic verified | bench 172/173 |
| T1.3 acceptance suite | DONE — `verify.py` end-to-end; `verify_demo.py` / `verify_hardening.py` NOT RUN here | bench 173 |
| T1.4 seal scenario | DONE — this record | bench 174 |
| T1.5 hot-swap | DONE — rides `verify.py` mode 4 | bench 173 |
| T1.6 record + teardown | DONE — this record; teardown below | bench 174 |

**Standing law the phase earned:** the acceptance oracle for "BPF LSM is live" is a hook body executing; the acceptance oracle for "a deny happened" is three witnesses agreeing, with the wire witness's kernel count checked against its file.

**Open from Phase 1:** the latency rows of bench 173 are load-invalid (m3 is never quiet) — the quiet-window re-cell on bmo is bench 175 (delegated verdict `2a13a767`: DO, with conditions).

## 9. Teardown

Measured, not estimated: the venue on m3 is **609 MB** (432 MB image snapshots, 122 MB content, **55 MB** the custom kernel) — the plan's "GB-class testbed image" was the KVM VM we never built. At this landing: `.raw/llm.asm` (12 MB, with the in-guest build products) removed, the persistent guest `p429` stopped and removed (`run_venue.sh --down`), the example's scratch target `/tmp/plan429-t14` removed, no container left running; **df avail 223 → 224 GiB**. Bench 175's ship set (28 MB in `/tmp/p429-ship`: the kernel Image, the compiled `warden`/`parity_check`/`jev-latency`, the BPF object, the data, our adapter) is the one piece carried forward — it is removed at bench 175's close, together with the custom kernel and the runtime on m3 once bmo holds its own copy.

## Artifacts

`scripts/ebpf_acceptance/` — `run_venue.sh` (the ONE host-side venue line: kernel-arg + caps + mounts; `--keep` / `--down` for the persistent guest), `run_seal.sh` (in-guest), `seal_bot_host.c` + `seal_bot_link.py` (the stand-in), `seal_scenario.py` (the driver: `--explore` sweep / pinned scenario). `examples/egress_gate_poc.rs --t14-ablation [ring_dir]` (the replay oracle + the ablation; runs off this directory, no venue needed). This directory: `explore.json` (the 40-leg sweep), `summary.json`, and the eight legs' ring streams (`*.jsonl`).
