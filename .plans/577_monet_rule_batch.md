# Plan 577 — Batch 563: the ugoa/monet rule batch

**Status:** OPEN — verdict recorded (research note 584, YES B− / coverage YES / lane-intel MODERATE / procedure NO; gate session `0b4ef8f9-2d14-4818-b979-f8319a3c2614`, r1 REVISE folded + r2 AGREE)

**Claimed:** zed-32b06a68@amo, 1798281727, expires 2026-12-25T00:20:00Z

**Lease closed:** zed-m3-monet-distill@m3, 1797750472, expires 2026-12-22T07:07:52Z — folded 2026-12-22T07:1xZ by zed-2d269959@m3 (the 07:12Z wake sweep): expired + holder dead-proofed (thread absent from the live m3 table, zero holder-attributed commits since the 12-20 claim, 0/9 tasks checked — the only landed artifact, T1's R6(a) grep, was recorded by katopz); verdict note 584 STANDS, Batch 563 stays OPEN claimable-fresh — the mining one-head law currently binds to plan 587's live lease (codex-315fca73c257@m3, exp 12-24T00:10Z, in-flight in the local tree), so Batch 563 re-opens at the head only when 587 closes

Source: github.com/ugoa/monet @ `0e2dd7d4678cc07591e4df4b06577a2293e5603b` (MIT; crates.io 0.4.0). Full candidate table + pinned quotes + dedup table: `.research/584_monet_distill.md`. **Batch 563** = "Batch 563" always (never a bare number — the Research-563 thinmatmul note is a different series). This plan opens the batch; no corpus edit before T1/T1b record their verdicts.

- [ ] **T1 — dedup re-verification at authoring HEAD, literal commands + results + adjudications recorded HERE (no summary-only lines).** Founding example of the law: the verdict session's batch grep output was tool-truncated and hid `tcp-nodelay-request-response-accepted-socket` (entries_06.rs:867, B153) — caught by the verdict reviewer r1. Every grep below re-runs as its literal command at authoring HEAD; paste command + hit count + adjudication under this task. Minimum set (from note 584's table): `downcast_mut::<Option|try_downcast`; `coop_taskrun|taskrun|io_uring_enter|buffer_pool`; `ProvideBuffers|buf_group|BUFFER_SELECT|provided-buffer`; `nodelay` (expect entries_06:867 — face, not rule); `available_parallelism|core_affinity` (expect entries_119 owner); `zero-fill|alloc_zeroed|resize(n, 0)` (expect entries_152 owner); `wouldblock|edge.triggered|failed accept|accept.*retry` — **the ~19-hit loose grep adjudicated line-by-line at r2: all unrelated ("acceptance" in spec-decode/funnel senses, accept/retry stream in KV offload, a request-plane quarantine) — zero owners; record the same adjudication here**; `polls in order|race priority`; `reuseaddr|SO_REUSE` (B337); `idle-detector|keepalive clock` (entries_122); `rt::Executor|FutureGroup|non-Send`; `weaken|Vary`; sec: `allow-credentials|Access-Control-Allow-Origin|cors` + websocket origin (B329); `thousandths|q-value`. A single hit is a LEAD — read it before calling duplicate.
  - **T1/R6(a) arm — RECORDED 2026-12-20 at authoring HEAD `b4bf5a1fc`.** Literal command:
    `grep -rn -i "wouldblock\|edge.triggered\|failed accept\|accept.*retry" src/domains/` → **49 hits**
    (HEAD tree = 49 via `git grep` at HEAD; working tree = 49 — the only WT delta is the Batch-562 lane's
    in-flight `rust_perf/corpus/mod.rs` narrative line 1118 vs HEAD 1115, the same sentence moved by its
    edit, no verdict change). The verdict's "~19" was itself truncated output — the founding lesson
    recurring; true census 49, every hit read, **zero owners**. Groups, every file:line named:
    (a) 7 spec-decode acceptance senses — gpu_08:103/:130, gpu_10:117, gpu_118:31, gpu_161:450/:578,
    gpu_216:21 (acceptance-rate/gate/commit-width/tree senses; gpu_161:578's "retry" re-probes a
    speculation gate, not a listener queue).
    (b) 3 kernel census strings — kernel_opt corpus/tests.rs:19046, kernel mod.rs:3381/:3382 (batch
    headers + rule-name census carrying "accept"/"retry" far apart in the list).
    (c) 22 WouldBlock-surface rules + fixtures — entries_06:1030/1033/1036/1037 + rust_perf mod.rs:1115
    (+ WT 1118) = the Batch-172 O_NONBLOCK WouldBlock-as-LOOP-END read-stream law (owns loop-EXIT,
    not a retry-TRIGGER); entries_55:232 = WouldBlock as a read-DEADLINE signal; entries_96:165/:188 +
    b402_perf_fixtures:19/154/177 = try-lock-WouldBlock==held; entries_150:86 = flock-claim arm;
    b372_fixtures:57/82/92/118/139/193/204 = the b372 fixture arms of those rules; sec entries_04:1047 +
    b489_sec_fixtures:18/153 = the scheduler-state-file flock heal arms.
    (d) 3 O_DIRECT read-alignment retry — entries_37:62/65/66 (a READ-object retry, not a listener queue).
    (e) 8 request-plane-quarantine family + census strings carrying its names — entries_109:151 (B424
    pre-accept/post-accept split), entries_03:397 (ambiguous-outcome staging retention), sec
    entries_04:567 (a KINSHIP CITATION of entries_109's split inside cache-hit-verifies), rust_perf
    tests_04:1290 + tests_05:406/447/512/560 (re-pin census strings naming the rule).
    (f) 2 store-cursor partial-acceptance — entries_134:321, entries_135:569 (the KV-offload accept/retry
    stream the r2 adjudication named).
    (g) 4 misc spec-sense notes — entries_10:45 (draft-override context), entries_179:73 (emitted+1),
    entries_189:279 (stratified denominators), entries_54:675 (typed-refusal anti-regime note).
    **Verdict: R6(a) passes dedup — no rule owns the edge-triggered failed-accept retry latch; T2's
    R6(a) (acceptor.rs:237) may author.** Nearest neighbours to cite in the entry: the Batch-172
    WouldBlock-as-end-of-head rule (loop-EXIT vs retry-TRIGGER), entries_109 B424 (accept-plane failure
    TAXONOMY vs readiness LATCH), entries_55 (WouldBlock as a deadline signal).
- [ ] **T1b — R3 adjudication, reason recorded here BEFORE any corpus edit.** `entries_06.rs:536` records io_uring kernel-provided buffer groups as "the third enforcement form … annotation only: the bounded fix-space law stops at the first two." Decide in exactly one of two shapes, with the reason written under this task: (a) the ENOBUFS→private-buffer fallback (`compio.rs` `receive()`: "When the pool is empty, the data stays in the socket, so a retry would fail at once: this read takes a private buffer instead" + "compio reports ENOBUFS, an empty pool, as `ResourceBusy`") is a bounded fix of its own — an AUTHOR decision with a regime (managed-buffer API exposing an empty-pool signal) — that the provided-buffer annotation does not cover → land as a rule with that scoping; (b) otherwise → an annotation row on entries_06 beside the prior note, exactly like it. Pool sizing ("a small pool stays in the CPU cache", 128×8 KiB) rides whichever shape wins as part of the same row.
- [ ] **T2 — rust_perf entries authoring** (`src/domains/rust_perf/corpus/`), quotes byte-verified at the pin before each entry, from note 584's table: R1 `wrap-of-boxed-trait-elided-by-option-downcast` (allocation; body.rs:87/:30/:84; axum lineage note), R2 `io_uring-coop-taskrun-worker-completions-batched-to-enter` (io; compio.rs:20-24/:33; Linux-5.19+ regime gate + fallback in-rule; suggestion-only NotBenchable-by-platform), R4 race-ordering (worker.rs:340), R5 ≤2 rules from the drain ladder (control.rs + worker.rs arms; if the bounded fix-space thins, demote the remainder to notes and record why), R6(a) accept retry latch (acceptor.rs:237), R7 connection-local Executor (http2.rs:5). S1 + S2 in `src/domains/sec/corpus/` (cors.rs:175; compression.rs:74/159 + serve_dir.rs:363/:431 + cors Vary:origin). R3 only if T1b says (a).
- [ ] **T3 — faces F1–F7 on their OWNERS, count-neutral** (same commit as T2): F1 entries_152 ← tokio.rs:100 resize-fill (positive instance + THEIR open-fix-space note, never auto-PR'd); F2 entries_119 ← worker_cores pin-gate (server.rs:363-370/:475); F3 B337 ← unix-socket stale heal (acceptor.rs:60) + the unconditional-reuseaddr instance note; F4 B465 ← dispatch stream recovery (acceptor.rs `dispatch`); F5 B329 ← WS allowed_origins (websocket.rs:215); F6 B374 ← multipart pre-parse (multipart.rs:49, request.rs:196); F7 B153 tcp-nodelay ← acceptor.rs:127, **wording: "applied at the TCP accept site only"** (unix-domain streams have no Nagle and no `set_nodelay`) with the tower-http#352 quote as extra provenance.
- [ ] **T4 — fixtures b563**: original syntheses only (never paste source), standalone-compiled AND executed debug AND -O, zero warnings; the four-arm discipline per rule; the R1 fixture carries the alloc census (buggy arm boxes; fixed arm elides; foreign-type tamper arm still boxes).
- [ ] **T5 — standing gates**: lib tests; clippy -D postures (default/rust_perf/no-default/sec as touched); bare `rustfmt <file>` per touched file; retrieval floors; pins_manifest --write (never run-to-pass) + the count web one-landing (health_views, README, AGENTS ×2, .docs domain heads, mod.rs narrative heads, tests_02/04/05 counts); dual_allocation gate green pre-push.
- [ ] **T6 — R1 GOAT cell (pre-registered)**: G1 = the alloc-census fixture's three arms; G2 = `rust_perf_bench` alloc-count axis + time (release); G3 = standing suites no-regression; G4 = alloc-free by construction. If the magnitude reads marginal (a tie-band verdict), DEMOTE R1 in the landing commit to suggestion-only decision content — the ungoat law, same-commit act, grade struck, queue line updated.
- [ ] **T7 — cross-links + docs**: research note 584 → LANDED with the batch receipt; lane-intel follow-up recorded as a RECOMMENDATION LINE ONLY in the queue line (file the seal-sprints drain-ladder issue as its own act if pursued — never edit sibling issues from here); AGENTS/docs counts land with T5.
- [ ] **T8 — commit+push on develop (`feat:` for corpus, conventional prefixes; Session: line in the body), then teardown: `rm -rf .raw/monet`** (quotes are pinned in note 584; a live `.raw/` after landing = unfinished batch). Staging discipline: named files only; the Batch 562 lane's in-flight modifications (entries_115, entries_195, tests, AGENTS.md, README, docs) are ANOTHER LANE'S WORK — never staged, never reverted.

Proof path pre-registered (the ungoat law): R1's fixture + falsification arms + gate bars above exist BEFORE the first corpus edit; none ⇒ annotation, not a graded rule.
