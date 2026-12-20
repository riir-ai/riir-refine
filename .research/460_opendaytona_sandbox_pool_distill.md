# Research 460 — open-daytona distill verdict (sandbox-pool control plane)

**Status:** LANDED — Batch 441, 2026-12-02 (Plan 428, entries_117, zed-batch441@amo; 5 rust_perf rules + F-R6 the face on entries_55 + R7 recorded DROP + F1-F4 count-neutral on their OWNERS; the two-pin T0 record: the verdict pin `6c4dfd13` verified ANCESTOR at the T0 re-clone — the tip moved 40 commits in one day to `1cccac41371c3d37f80f111ba10eb005dfc44bc6`; the mined surfaces RE-QUOTED at the tip with these changes: R2's module-doc anchor HOLDS VERBATIM (memenforce.py:2-4); R3's latch release conditions EVOLVED richer (281d8bb: the released-memory guard fires under HALF THE LIMIT, not under the limit — a choice at the limit rereads idle processes; 37625d2: the all-accounted-for HELD arm — the charge is then a finished allocator's unreleased memory; 591ed67+d9d6538: the victim chosen from the HOST via runsc control calls, chosen AHEAD via snapshots while the charge climbs); R1's park/resume module doc HOLDS (admission.py:14-17); R4's "Pinned retries once kept one bad node's creates failing on it for an hour" HOLDS verbatim (gateway.py:402-403); R5's reconcile guard HOLDS verbatim (admission.py:88-95); the rules cite the NEW tip). Pre-landing gates: fixtures b441 14/14 standalone debug AND -O; lib 4039/0 default + 4070/0 rust_perf_bench; clippy -D x3 postures; retrieval floors HELD (retrieval_precision_regression_gate green, no re-pin); pins_manifest --write (rust_perf 465->470, all NotBenchable — benchable/notbenchable unchanged split? recorded: notbenchable +5); count web one-landing; score-bench NOT owed (zero clippy_lints surface — asserted per T5); release-set rebuild NOT owed (suggestion-only delta, the B429 class). GOAT: NONE benchable (the metric class — fairness/liveness/correctness; asserted, never a demotion). amo load disclosed (~9-16 with the s283 guard + the sheriff exclusive queued) — no timing cells owed.
2026-11-30, session zed-m3-opendaytona-distill (user-directed @distill). Delegated-owner verdict round 1 AGREE (claude_code session b098c078-7361-49e3-9cb2-19171c869f99), four riders adopted (below). Dual-allocation gate 0/0/0 run clean BEFORE allocation.

## Source

github.com/andylizf/open-daytona @ **PIN 6c4dfd1337e89aa8f81cecd982dc847e91f3446a** (tip commit-dated 2026-11-29T20:05:37-05:00, "Install a runsc with the devpts C-c fix by default"), Apache-2.0. Shallow clone `.raw/open-daytona`, REMOVED at the verdict commit — re-clone + re-pin at mine time (young fast-moving repo).

Self-hosted sandbox pool for agent RL on Slurm clusters: rootless gVisor sandboxes (no Docker, no root, no cgroups), a Python-stdlib-only gateway + daemon + client, image builder, per-sandbox memory enforcement by polling, CPU admission with a FIFO queue, idle-TTL reaping, checkpoint/restore stop/start, record/replay parity tools. A Daytona-SDK compatibility layer proves the API surface.

The design doc (`docs/design.md`) is the gold: **every design decision carries its measured incident** — the thread-starved enforcer (16–84 GB overruns), the pinned-retry hour-long failure loop, the 533-of-1,536 burst pile-up, the 610-episode grace-window loss, the 0.19-core reward drift. All SELF-REPORTED — provenance, never bars.

## Verdict

**YES B− corpus** (rust_perf transcription batch — nominal Batch 432, **Plan 428**, this note) / **lane-intel NONE** (grep `sandbox-pool|agent-rl-rollout|slurm` over `riir-ai/.issues` + the `.issues` directory in mmorpg-sprints = 0; the league's failing rows are GPU LLM inference cells and this is CPU sandbox-orchestration control plane) / **product-coverage NONE-major** (deepens the concurrency/dispatch/io families; no famous-lib family seeded).

Live counts re-derived at verdict (pins_manifest): rust_perf 439, kernel_opt 1154, sec 113, ane 22.

Domain routing: **rust_perf** (concurrency + dispatch categories). NOT kernel_opt (zero GPU surface). NOT sec (the surface is honest — bearer token, 0600 token file, disclosed plain-HTTP gap; the extraction symlink containment is a positive instance of B328's owned rule; SEC POOL EMPTY for staging).

## GOAT

NONE benchable — every candidate fails criterion 1 by METRIC CLASS (fairness/liveness/correctness outcomes; no latency-alloc axis a perf validator hosts). This is the domain-annotation class, not the pattern-weak class: exact binary semantics, deterministic original Rust fixtures, bounded fix-spaces all present — all rules land suggestion-only first-class (Batch-136 precedent).

## Ranked candidates

| # | rule_id (proposed) | grade | notes |
|---|---|---|---|
| R1 | `queued-timeout-parks-place-for-idempotent-retry` | **B LEAD** | `gateway/admission.py`: on queue timeout the entry PARKS for `--queue-retry-grace` (120 s default), skipped by admission so it holds up nobody; a retry with the same `request_id` resumes AT ITS ORIGINAL POSITION (fresh Event for the new waiters); un-retried entries drop. Two-regime IS the source's own design: `/v1` creates park (client retries), Daytona-SDK creates do NOT (their contract deletes on timeout). Measured: "Without this, every client that retried after a timeout waited at the back a second time, which broke FIFO order and stretched the wait tail in a 1,536-sandbox validation run." Companion atom in-rule: one-slot-per-job counting keeps the queue free of head-of-line blocking by large requests. DEDUP CLEAN (place-resume axis, zero owners); in-rule adjudications owed vs bounded-channel-backpressure (backpressure suspends the producer; parking never blocks, drops stale) + arrival-order-turnstile-lane (B316/entries_55 — arrival-order SERIALIZATION vs admission-queue FAIRNESS — compose) + the dial9 bounded-fanout drop precedent. **Verdict riders: the fixture pre-registers BOTH falsifier directions — (a) retry within grace resumes the original position; (b) an entry nobody retries drops AND never holds up admission — plus the SDK-regime counter-fixture (not parked); without (b) the rule collapses into ordinary backpressure.** |
| R2 | `deadline-enforcer-runs-out-of-process` | **B** | `sbxd/memenforce.py` is a PROCESS of its own, module docstring verbatim: "a daemon serving ~300 sandboxes starved a thread, and a few sandboxes ran to 16-84 GB against 2-3 GB limits before a kill landed, taking their nodes down with them." Parent-pid liveness exit so a restarted daemon's fresh enforcer takes over. The law: a deadline-critical enforcement monitor must not share the supervised runtime's thread pool/scheduler — the supervised system CAN starve it exactly when enforcement matters. DEDUP: watchdog-deadline-moves-on-command-progress (B270/entries_41) owns the deadline-moves-on-PROGRESS axis — THIS owns WHERE the monitor RUNS; entries_78 spawn-blocking wait-split owns measurement attribution — different axis. **Rider: stays a separate rule from R3 (each fails without the other).** |
| R3 | `enforcement-effect-latch-blocks-retrigger-until-release` | **B** | `memenforce.py Sb.wait`: after a soft OOM kill the sandbox is NOT judged again until the victim's memory is released — three release conditions (back under the limit / down by HALF the victim's RSS / 2 s deadline) + the per-sandbox `busy` flag barring concurrent kills. Without the latch the 50 ms poller cascades kills through the whole process tree while the dead process's pages drain "over the next second or two". The latch threshold is DERIVED from the action's expected effect (half the victim's RSS) — the distinctive atom. **Rider: stays a separate rule from R2; its fixture = the 50 ms poller with the latch removed kills more than one process per breach.** |
| R4 | `idempotency-pin-released-on-route-failure` | B− | `gateway.py _create` sticky[rid]: the pin exists "so an in-flight or finished create is never made twice"; ANY failed attempt unpins — comment verbatim: "Pinned retries once kept one bad node's creates failing on it for an hour." The pin guards the CONCURRENT-retry window, never the retry-after-failure window. Adjudication owed in-rule vs B308/entries_54 (vllm request_id-keyed pending maps with terminal drains — recency coherence vs routing affinity; release trigger: completion/drain vs failure). |
| R5 | `polled-counter-reconciles-only-post-write-rounds` | B− | `gateway.reconcile`: the local running-count is corrected from the nodes' health sum only when the probe ROUND STARTED after the last local change (`round_started > self.changed_at`) — a snapshot that began before a local write never clobbers it; `max(used, locally-creating)` guards in-flight creates. Zero owners; adjudication vs entries_89 snapshot-prefix-consistency (B376: INVALID-snapshot-DROP vs STALE-ordering-DEFER — consistency vs ordering axis). |
| R6 | `pooled-connection-stale-retry-once-idempotent` | C+ | `gateway.py Pool.request`: a pooled connection the far end closed while idle → ONE blind retry on a fresh connection, safe because callers guarantee idempotency (creates carry request_id, execs exec_id). **Rider: expected to land as a FACE on entries_55's connection-hygiene family** (per-read-timeout-vs-request-deadline, connect-timeout-walk, kill-without-wait-zombie) unless the retry-exactly-once-on-stale-pooled limit proves unowned at authoring. |
| R7 | floor-of-float-division-capacity-epsilon | C+ | `admission.capacity()` comment verbatim: "the epsilon keeps floor(4 / 0.8) at 5: in binary floating point 4 / 0.8 is 4.999...". One-line arithmetic correctness. **Rider: lean DROP-or-FACE at authoring; grep with vocabulary translation before giving it a rule.** |

## Faces (count-neutral, on their OWNERS)

- **F1** entries_58 `reserve-then-commit-capacity-accounting` += the charge-BEFORE-forward instance: gateway `_create` accounts the create against the node's health snapshot BEFORE forwarding, undo on failure; measured incident: counting only FINISHED creates sent **533 of 1,536** to one 64-core node whose ~2,000 concurrent execs lost outputs. The optimistic-reservation-against-polled-health variant.
- **F2** entries_99 `reactive-memory-gate-needs-hard-backstop` += the instance: hard backstop 1.5× limit + 1 GiB, victim = BUSIEST-BY-CPU from OUTSIDE (`runsc ps` + `runsc kill --pid`) — deliberately departs from the OOM-killer's victim choice "only for a sandbox already far past its limit, to keep the node alive" (a runaway allocator is the busy process).
- **F3** entries_45/64 classify-by-cause += the peer-eviction-window instance: refused connections → 90 s eviction; silence → 600 s (a slow node still gets forwards, retryable 503); measured negative closing a flat 120 s threshold: "three overloaded daemons took about 610 episodes of a 1,536-sandbox replay with them."
- **F4** the cache-key-completeness family (gpu_163 key-completeness class) += the image-key-covers-mode-bits instance: sbxd.py CONTEXT_UMASK — build-context COPY modes (0664/0775, matching hosted-sandbox semantics) are PART OF THE IMAGE KEY "so images built with other modes are rebuilt" — every semantic axis of the output joins the cache key.

## Positive instances (record, never land)

- builder.py layer application: "every path resolved inside the rootfs so an image symlink never writes outside it" + every blob digest-checked = **B328 untrusted-archive-extract-paths** positive instance.
- Shared-cache O_EXCL claim file `<key>.building` with stale reclaim (Slurm job gone or 2 h) = **B365 pending-claim-registry** positive instance.
- Idle-TTL reaping (900 s) + stopped-TTL = lease/expiry families.
- Head+tail 8 MiB output truncation = bounded-output practice.
- SIGSTOP/SIGCONT CPU quota MEASURED NEGATIVE in-source ("crashed 3 of 15 fresh sandboxes: a stop during systrap's ptrace attach panics the sentry") — annotation, domain-specific.
- Admission entries cap 100k with "never forget a live one" eviction skip = eviction-family practice.

## Dedup evidence (both vocabularies, live corpus at verdict)

- place-resume/parked/fifo-fairness/head-of-line: zero owners (parked hits = thread park/unpark entries_02; FIFO hit = filesystem object type entries_103).
- out-of-process/watchdog: B270 is deadline-on-progress (different axis); entries_78 is measurement attribution.
- effect-latch/re-trigger: zero owners.
- sticky/affinity/request-id: entries_54 (B308) is recency-coherence drains — adjacent, adjudication in-rule.
- reconcile/changed_at: zero owners (the reconcile grep hits are unrelated rule ids); entries_89 consistency-drop adjacent, adjudication in-rule.
- keepalive/pooled: hits are metal-keepalive GPU residency (entries_21) + measurement-honesty (entries_108) — clean.
- floor/epsilon: entries_62's f64::EPSILON is a variance guard — clean, but R7 likely a face per the rider.

## Yield

3–4 rules + 4–5 faces staged → **2–4 rules + 3–5 faces after ~50% falsification** (R1/R2/R3 near-certain; R4/R5 strong; R6 face-expected; R7 drop-lean).

## Caveats

- Python source; per the transcription law the language is not a gate and all fixtures are ORIGINAL Rust (never source code pasted).
- Young fast-moving repo — re-clone + re-pin at Plan 428 T0 (the pin above is the verdict record).
- Every measured incident is SELF-REPORTED (README/design.md) — provenance, never bars; the 1,536-episode replay numbers are their own run.
- UNREAD residue (re-read rows in Plan 428 T0b): sbxd.py body (~2,300 lines — the reaper + Capture read only at grep anchors; **a T0 pass over the reaper/Capture bodies before authoring finishes** per the verdict rider), builder.py body, daytona_compat.py + daytona_v2.py (the SDK layers), replay/ bodies.
- Outbound-PR lane EMPTY by construction: every fix-shaped lead is the source's own landed decision (measured incident + fix in-tree).

## Recording

Queue snapshot line + this note + **Plan 428** (plan-first, staged) same commit; highwaters .research 459→460 + .plans 427→428 bumped same commit; dual_allocation 0/0/0 cited; `.raw/open-daytona` removed at the commit. The cargo half (authoring + fixtures + gates) awaits a free window — the claim rides the allocation commit per the house law.
