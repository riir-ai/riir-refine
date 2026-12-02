# Research 468 — turso distill verdict (tursodatabase/turso @ 453b59dc)

**Status:** LANDED — Batch 446 (2026-12-02, zed-f4bab4bb@amo, the plan-435 claim lane): R1+R2+R4 as rules (entries_118) + R3/R5/R6 decided FACE at authoring + SIX count-neutral faces on their OWNERS (entries_06 ×2, entries_08, gpu_170, gpu_162, entries_01 ok-or-else first notes); the batch T0 re-clone found tip == pin `453b59dc` (rev-list 0, NO two-pin diff owed, every quote re-verified at the same sha); fixtures b446 12/12 standalone-compiled AND executed debug AND -O (the gate caught six arm defects en route: two black_box unit-type mismatches, an unused_mut, the R4 commit-vs-sync conflation, a double-submit arm, an ok-only-enum dead-code warning); count web re-pinned one-landing (473 total / 427 annotated / 46 unannotated; the EN-ROUTE REPAIR rides: B445's one-landing missed health_views ane 22→29 — repaired at this landing, the B416 landed-by-later-batch class); kernel G1 census PASS (306 green / 0 FAIL / 858 parse-only / 1164 rows, store re-emitted); R1's G2 Pareto cell queued exclusive quiet-window per plan T4 (the receipt names the ABI; the ungoat law governs the landing).

**Source:** tursodatabase/turso — the SQLite-compatible SQL database in Rust ("the LLVM of databases": one VDBE bytecode core, SQLite + Postgres frontends). MIT verified in-tree. 25.4k stars, 25k+ commits, extremely fast-moving (tip == the staged pin at this T0 — `rev-list --count pin..HEAD` = 0, merge-base ancestor PASS; T0 re-pin + two-pin diff mandatory at batch time). Inspected 2026-12-01T23:15–23:45Z by zed-fa87ae8d@amo (the Plan-434 closeout continuation's mining pass, taking the staged LEAD row to verdict per its own route). Blobless clone `.raw/turso`, every quote below read at the pin; clone removed at the verdict commit.

## Verdict

**YES B− corpus / lane-intel NONE / product-coverage YES.**

**Domain routing:** `rust_perf` (io + concurrency + allocation/layout/dispatch). NOT `kernel_opt` — zero GPU content (grep cuda|wgsl|cubecl|metal over core/ = 0 hits; the routing trap check named and run). NOT `sec` — SQL-parser-level injection is the engine's own domain with no bounded Rust fix-space for us; the CONSUMER-side rusqlite sec lane is plan 306's staged scope (disjoint: sec consumer-side vs turso perf engine-side; coordinate-not-collide at authoring). NOT clippy_lints.

## Dedup gate (both vocabularies, live corpus/ at HEAD — not the retired corpus.rs)

| Candidate surface | Greps | Verdict |
|---|---|---|
| VDBE / bytecode | `vdbe\|bytecode` over src/domains | ZERO hits — novel |
| MVCC | `mvcc` over src/domains | ZERO hits — novel |
| io_uring | `io_uring\|IoUring` over src/ | 2 hits, BOTH NON-OWNERS: entries_06's io_uring mention = the kernel-side provided-buffer-groups TWIN annotation (ideas-only, no license, "the bounded fix-space law stops at the first two forms"); entries_116's = an incidental regime example (platform-conditional surfaces list). No owner of io_uring submission mechanics. |
| WAL/checkpoint durability | entries_81 (wal-watermark-pinned-before-snapshot) · entries_83 (torn-tail-trim) · entries_102 (wal-valve growth-keyed) · entries_101 (group-flush-barrier-latch-skip-synced-segment-barrier) · entries_08 (deferred-command-flush-hoist) · entries_06 (bounded-batch-buffer-pool) | RICH ownership — the controlling yield constraint: turso's durability surface lands mostly as FACES; only genuinely new axes grade as rules |
| enum repr | entries_01 owns "field-less enum → #[repr(u8)]" (the SIZE axis, 1-byte compactness) | R1 composes (size vs call-path axis); both directions named |
| drop glue | sec proposers only (drop_no_panic panic-safety, zeroize_secret zeroization) | distinct axes |
| group commit | entries_101's barrier-latch quotes relate's ADR-0019 ("Group commit syncs right after every append") | the latch owns barrier ELIMINATION; turso's R4 owns cross-THREAD committer BATCHING — adjacent, compose at authoring |

## Ranked candidates (quotes read at the pin 453b59dc)

1. **R1 `hot-per-call-return-stays-register-class`** (allocation/layout) — the GOAT LEAD, grade A−/B.
   Anchors (core/vdbe/execute.rs:229-233 + 269-279):
   - "Errors are boxed so an op's whole return value stays small: a LimboError is 40 bytes and would otherwise be copied through memory on every executed instruction. `?` boxes automatically via `From`; explicit `Err` sites box at the point the error is created."
   - "with a pointer payload in this variant and a byte in the others, `InsnResult` went through memory on every call of an opcode function. Fieldless with a word-sized discriminant, the `Result` is returned in two registers."
   - The enum IS `#[repr(u64)]` at the pin (execute.rs:279) — word-sized discriminant confirmed, cited.
   Two sub-laws, one rule: (a) box the error arm so the hot return stays register-class; (b) fieldless variants avoid the pointer payload.
   **AUTHORING CONDITION 1 (verdict round 1): state the ABI scope — "≤ 2 words on SysV x86_64 / AAPCS64", never universal "register-class"; the G2 cell NAMES the measured ABI (the fleet validator is aarch64-darwin, where usize == u64).**
   **AUTHORING CONDITION 2: name clippy's `result_large_err` + `large_enum_variant` in the dedup as the nearest outside neighbours — `result_large_err` defaults to a 128-byte threshold so a 40-byte LimboError never trips it; the rule's axis (per-call cost against the 16-byte two-register return limit) is distinct — both directions, composing entries_01's repr rule.**
   GOAT: benchable on the rust_perf Pareto validator (per-call enum-return fixture — hot loop over insn-function-shaped calls, payload-vs-fieldless+boxed-error arms; alloc axis + timing; exact semantics; deterministic; magnitude = a memory round-trip per executed instruction). Honest caveat: the fixture must reproduce the hot-per-call shape; the standard ~50% coordinator falsification applies — R1 may demote at G2 like any lead (the ungoat law governs).

2. **R2 `sq-overflow-lane-drains-before-next-submit`** (io, grade B) — UringIO::submit_entry (io_uring.rs:119-137): SQ push failure parks the entry app-side (`self.overflow.push_back(entry.clone())`), `flush_overflow` drains before the next push, `pending_ops` counts only pushed entries. NotBenchable-by-platform (io_uring is Linux; fleet validators run macOS — the B425 annotation class).

3. **R3 `registered-arena-single-index-fallback-pool`** (io, grade B−) — io_uring.rs:192-210: the RL_MEMLOCK arena `register_buffers_sparse` at startup, zero-index fast path ("we can simply use the zero index, falling back to similar logic as the existing buffer pool for cases where it is over capacity"), plus the opcode `register_probe` → POSIX fallback arm (ftruncate unsupported → non-uring path). Composes entries_06's bounded-pool (app-side half) + the capability-probe families (B105/gpu_16/entries_116) — face-or-rule at authoring.

4. **R4 `mvcc-group-commit-coordinator-batches-concurrent-committers`** (concurrency, grade B−) — mvcc/database/mod.rs:70-71, 2213, 3591-3630: CommitCoordinator/GroupBatch/GroupWork + `step_await_group_commit` + `set_group_commit_enabled`. The cross-THREAD committer-batching axis (entries_08 owns single-writer loop-hoisting, entries_101 owns redundant-barrier elimination — neither owns multi-writer coordination; both directions named). Likely NotBenchable-by-domain (contention metric).

5. **R5 `passive-checkpoint-defers-blocking-lock-until-publish`** (concurrency, grade C+/B−) — mvcc/database/checkpoint.rs: "Passive mode defers step 1 until publish and runs collection/write concurrently; the durable outcome (WAL backfill, log truncate, metadata) is the same" + "Root-map mutation staged during collection; applied in the publish window" (Alloc/Retire/Remove STAGED → published). Adjacent: entries_81's watermark-pinned-before-snapshot (read-order axis) + the gpu staged-publish family — face-or-rule at authoring.

6. **R6 `overflow-branch-skips-drop-glue-for-payloadless-error`** (allocation, grade B−) — execute.rs:237-251 the `OrOverflow` trait: "With `ok_or`, the compiler generates [LimboError] drop glue even though [LimboError::Overflow] owns nothing. But with [OkOverflow], it's able to skip the drop glue." Face-or-rule vs entries_01 at authoring.

## Faces (count-neutral on their OWNERS, expected 4-6)

- buffer_pool.rs → entries_06 bounded-batch-buffer-pool (positive instance or face).
- The `io_check` outer/inner loop split (core/vdbe/mod.rs:2806-2821: "the outer loop runs once per step call and is re-entered only when an instruction completed its IO inline; the inner loop dispatches instructions without re-inspecting the completion slot every time") → the loop-hoisting/cold-path family (29 corpus files carry hoist-shaped rules; the exact host named at authoring).
- `suspend_on_io` single-slot park + set_waker-once (core/vdbe/mod.rs:1743-1754, 2945-2955: "Parks the completion an instruction waits for... The dispatch loop takes the completion back with take_suspended_io before it decides whether the statement yields to the caller"; finish_pending_io: `io.set_waker(waker)` then `return Some(ProgramStep::IO)`) → entries_53/79 waker family.
- The staged-publish window (checkpoint.rs RootMapOp Alloc/Retire/Remove) → entries_81/gpu staged-publish family.

## Drops

translate/optimizer internals (planner cost models — no bounded fix-space); btree/pager/storage beyond the io slice (named unread residue); bindings/sdk-kit/postgres frontend (product surfaces); perf/ harness dirs (Mobibench/ClickBench/TPC-* — PERF.md is a 64-line pointer doc, NOT the decision-ledger evidence class; the evidence is code-anchored quotes); sync/serverless (product features); the SQL parser (sqlite/ — the engine's own domain).

## Yield (verdict-corrected)

**Expected 2–3 rules + 4–6 faces after ~50% falsification; 3–5 rules recorded as the CEILING, never the forecast** (round-1 correction: only R1 and maybe R6 are benchable on our platform; R2/R3 are Linux-locked, R4 contention-gated, R3/R5/R6 may fold to faces).

## Caveats

(a) fast-moving — tip == pin today; T0 re-pin + two-pin diff mandatory at batch time. (b) huge repo (25k commits; core/vdbe/execute.rs alone is 21k lines) — the batch reads the named vdbe/mvcc/io slices; translate/optimizer + storage/btree + sync/ + postgres/ = named unread residue. (c) PERF.md pointer-doc caveat. (d) the AI-commit-noise caveat stands — the verdict reads CODE, never commit prose. (e) plan 306 (leviathan rusqlite sec+rust_perf consumer-side batch) is staged-parallel — disjoint class, coordinate-not-collide at authoring.

## Product coverage

YES — the SQLite-in-Rust engine family (turso/libsql/rusqlite consumers ecosystem-wide); our own stack consumes turso/libsql for token storage (house law) — the rules fire at home. Follow-up pool with accumulation clause: sqlite (the C reference, the transcription law applies), duckdb, sled/redb/fjall, rocksdb, plan 306 as the consumer-side sibling.

## Lane intel

NONE — the perf league's opponent set is llama.cpp/vLLM/MLX LLM decode; the league record names no storage-engine row; nothing to map. Check named.

## Verdict record

Round 1 AGREE (session `eb2022d2`, 2026-12-02): routing correct; R1 real + benchable with the two authoring conditions (ABI scope; clippy `result_large_err`/`large_enum_variant` named); dedup sound (live corpus/ greps); R2–R6 graded honestly; yield corrected (2-3 expected, 3-5 ceiling); process holds (pin unmoved at T0, quotes at the pin, unread residue named, artifacts same-commit). Closing round AGREE with one wording check (`#[repr(u64)]` — confirmed at the pin, execute.rs:279, kept with the cite). Conditions folded into plan 435's T2 tasks.

Artifacts this commit: this note + `.plans/435_turso_rust_perf_batch.md` (STAGED UNCLAIMED) + the snapshot VERDICT row; highwaters .research 467→468, .plans 434→435; dual_allocation + numbering gates before push; NO corpus edit this session; `.raw/turso` removed at the commit. NOTHING INVENTED — every quote read at the pin this session. Session: zed-fa87ae8d@amo, epoch 1796168554.
