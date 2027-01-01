# 670 — konyok mining batch (oy-ai/konyok @ 1fcd55f0)
**Status:** CLOSED 2027-01-02. Batch 651 landed with 5 rules (3 kernel_opt, 1 rust_perf, 1 sec) and 7 faces. The S1 cell (T3) FAILED its bar B3, so S1 did not land. S1 to S24 stay staged in Research 665.
**Lease closed:** katgpt-rs-e2@amo, 1798812844, expires 2027-01-03T14:00:44Z; closed at 1798833133 with every task done.
**Lease closed:** codex-391d28241eb0@m3, 1798812538 — handed to the amo mining lane by its holder (agent-mail 01a2d199-4138-7793-9b10-5da8f891c18c).

- [x] T0 re-clone `.raw/konyok` at the pin `1fcd55f0a305d980c18c2d1d02b3e025c8b6a696` (two-pin diff vs this verdict's read) + byte-verify EVERY Research 665 quote at the clone
- [x] T0b body reads for the Batch-1 rules (the unread residue in Research 665 §Unread residue): vendor/cubecl-server stream/capture.rs hunk + arena.rs, konyok-ops/graph.rs context, konyok-quant/cube/{mod,int8_gemm,kq_gemv_cube}.rs context, konyok-server/lib.rs public_message context; konyok-kernel/tune.rs body (S24's gate)
- [x] T0c fix-5 upstream check: tracel-ai/cubecl HEAD vs the vendor patches — record present/absent/unknown PER ROW for capture-page-pinning-addonly, pool-cleanup-flushes-queued-frees, outdated-pool-drain-period (outbound-PR-eligible rows only if ABSENT upstream)
- [x] T0d fix-6 fork check: our riir-infer vendored cubecl-runtime 0.11.0-pre.2 — confirm no arena.rs + DynamicPool::cleanup flush; record as upgrade-time checks in the lane intel, never port-now fixes
- [x] T1 dedup re-verification BY MECHANISM for every Batch-1 row (fix 1's lesson: konyok's own wording missed entries_14) — 3+ operator-vocabulary variants per candidate, every hit read and classified; entries_169 adjudication on rule 5; gpu_171 cite on rule 1; entries_14 face fold
- [x] T2 authoring entries files: kernel_opt (capture-page-pinning-addonly B+, capture-window-process-lock B, has-no-code-three-gates-int8 B) · rust_perf (pool-cleanup-flushes-queued-frees B; order-changing-knobs-pinned-under-exact-profile B IF the T1 adjudication vs entries_169 passes — else face) · sec (internal-error-redaction-log-correlation B) — all suggestion-only, bench_spec None except S1's candidate cell
- [x] T3 the S1 candidate cell (rust_perf bench, NOT a GOAT lead until it passes per verdict fix 4): time a REAL page walk inside a reserve loop; sweep retained-page count; INCLUDE the small-pool arm where the gain must vanish; report the COST side (empty memory held × duration). Pre-registered outcomes: cell passes with the cost side disclosed → the rule may claim B+; cell fails or small-pool arm does not vanish → decision content NotBenchable, never a demotion claim
  - Pre-registered 2027-01-01, before any run: `.plans/p670_drain_cell.rs`, bars B1 to B4 in its header. A `change` arm (walk only after a handle of an outdated page was dropped) is reported beside the two and has no bar.
- [x] T4 fixtures (b670) standalone-compiled AND executed debug AND -O, original Rust, four-arm discipline where the law has a buggy/fixed contrast (rule 2's two-thread capture invalidation, rule 3's code-3 fold identity, rule 4's sawtooth flush, rule 6's correlation-number shape)
- [x] T5 gates: corpus tests, clippy -D ×3 postures, retrieval floors both lanes, fmt, pins_manifest --write, kernel_goat_g1 --full --emit-status (kernel_opt delta), numbering gate + dual_allocation pre-push
- [x] T6 count web one-landing (AGENTS §Role heads, README domain table, .docs/11_domains, health_views, pins chains) + Research 665 Status → LANDED + the queue snapshot LANDING row
- [x] T7 teardown: .raw/konyok removed at close; /tmp scratch removed; workspace-hack/vendor clones not persisted
- [-] Deferred (staged pool — each its own window, gated on its own body reads + by-mechanism dedup; NEVER batched silently into T2): S1 (T3 failed: NotBenchable, see the T3 result) · S2 gpu-fairness · S3 prefill-isolation (with the invariance LIMIT quoted; gpu_152 adjudication) · S4 idle-ramp · S5 device-qualified selection · S6 metal4-n16 zero-pad · S7 lut-registry · S8 staged-copy tri-state · S9 scale-tie pin · S10 stride-1 contract · S11 failed-buffer next-read · S12 dp4a lowering (gpu_01 + intrinsic-bound adjudication) · S13-S23 serving/sec pool · S24 autotune-contamination (tune.rs body gate)

Notes for the claiming lane:
- Batch 1 = the six rules above ONLY. The staged pool is 5-8 rules TOTAL across windows (verdict cap); raising it needs new body-read evidence, never enthusiasm.
- The plan/bricks/ir planner is being REMOVED upstream (limits.md) — do not mine that surface into rules; cite code anchors, not the internal docs (docs/security.md, docs/memory-guard.md, docs/rfc/sleep-tune.md are NOT in the public repo).
- Every rule stays suggestion-only (the Batch-136 annotation class) — the win metrics live in GPU serving; the ONLY benchable axis is S1's redesigned cell (T3).
- The reviewer's verdict session: `f2cd5bc2-be5a-424e-be56-f4cc770360d3` (r1 REVISE, seven fixes folded; recording authorized without a second round). Research 665 is the controlling record.

Gate results, 2027-01-02 on amo: fixtures kernel 19/19, rust_perf 3/3 and sec 4/4, each in debug and -O3. Removal test: 25 of 25 protections caught. 24 source quotes matched at the pin. Kernel G1 410 green, 0 failed. Lib 4979 passed, 0 failed. Retrieval 31/31 in both lanes. Clippy clean in the three postures and fmt passed. Rule 5 landed as a face on `entries_gpu_138`, so the batch has 5 rules, not 6.

## T3 result: CELL FAIL (2027-01-02)

Run on bmo (M5 Ultra), `--exclusive --isolated`, three passes of one binary, job `01a2d1ce`. Binary sha256 starts `fed66d43`; source `.plans/p670_drain_cell.rs`, unchanged since it was registered in `433d223b`. The load average was still 8.13 when the cell started, left over from the job before it, and pass 1 is visibly noisy.

`every / period`, the median of paired ratios:

| retained pages | pass 1 | pass 2 | pass 3 |
|---|---|---|---|
| 0 | 1.24 | 1.07 | 1.11 |
| 1 | 1.60 | 1.45 | 1.43 |
| 4 | 2.66 | 2.50 | 2.48 |
| 16 | 8.70 | 7.31 | 7.30 |
| 64 | 23.01 | 22.23 | 23.16 |
| 256 | 75.64 | 69.46 | 69.27 |
| 1024 | 162.27 | 161.47 | 152.69 |

- B1 identical: pass. B2 gain: pass. B4 cost: pass, the longest wait was 256 reservations.
- B3 vanish: FAIL in all three passes. The bar was 0.95 to 1.05 with no retained page. In passes 2 and 3 the gap is 0.5 to 0.6 ns on about 7 ns. The likely cause is the call that walks an empty list, but the cell does not isolate it.
- Cost: with 64 pages emptied at once, both arms peak at 512 MiB of empty pages. `period` holds them for 256 reservations, `every` for 1. When reservations stop, `period` keeps all 512 MiB until an explicit cleanup.
- The `change` arm (no bar) took 6.3 to 7.0 ns in passes 2 and 3 at every page count, waited 1 reservation, and held nothing after the stop. It was within 1 ns of the period up to 64 pages and faster above that. The timed part never drops a handle of an outdated page, so a workload that drops them often would walk more than this shows.

Verdict, as registered: S1 is decision content, NotBenchable, with no measured claim. This is not a demotion: the walk does cost what the source says it costs in kind. S1 was not authored now because its advice, a fixed period, was no faster than `change` here and held more memory. A later window that takes S1 should register `change` with its own bar first. The bar was not moved and the cell was not rerun.
