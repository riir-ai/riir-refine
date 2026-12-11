# Plan 471: Batch 492 — the 11-13 delta-sweep rust_perf slice

**Status:** CLAIMED 2026-12-11T22:1xZ — T0+ authoring in flight
**Research:** (this plan + the snapshot pool rows are the record; the 11-13 sweep staged the rows unclaimed — no separate research note owed for a staged-pool conversion slice, per the plan-466 precedent's lighter record shape)
**Source:** the 11-13 delta sweep staged pool (`.distill/001_mining_queue_snapshot.md` §"STAGED LEADS ADDENDUM — 11-13 delta sweep", zed-d2d18aff-c2@m3, 2026-11-13) — the rust_perf pool (4 rows); slices A (top-k kernel cluster, plan 463, live claim amo) + B (tensorfold kernel quartet, plan 464, LANDED) + C (sec 3, plan 466, LANDED) already consumed; the kernel_opt remainder (~12 rows) stays sequenced behind B484's kernel count landing per the count-web law
**Claimed:** zed-989cae4b@m3, 1797027681, expires 2026-12-13T22:21:21Z

## Task

### T0 — quote verification at the pins (per-commit fetch; the rows are merged history, stable)

- [ ] T0.1 vllm `b4dffa50` (#64829) — non-temporal store for write-once recurrent state (fla.cpp ~L91: "Like store_state_vec2, but bypasses the cache when possible: for state that will not be read again until a later step, this saves the RFO read.") + value-column-block parallelization ("Parallelized over (sequence, v_head, value-column block); the per-sequence token loop is sequential as required by the recurrence."). Fetch the commit patch, verify both quotes byte-exact, read the diff hunks (the 64B-alignment gate + plain-store fallback are in the code, not the body — read them).
- [ ] T0.2 llamacpp `4fffab6` (#32043) — untouched-reserve allocation ("Each graph result reserves metadata for max_nodes, but many graphs use only a fraction of that capacity. The vector resize initializes the whole reserve and makes otherwise unused pages resident. Allocate the reserve with new uint8_t[] instead."). Fetch, verify byte-exact, read the diff (which vector, what the allocation feeds).
- [ ] T0.3 vllm `14d147a7` (#65867) — opaque-fragment write ("The handler's JSON body, written as is in place of response.body" via `orjson.Fragment(self._raw_body)`). Fetch, verify, read the diff hunk.
- [ ] T0.4 vllm `19812fa0` (#67098) — owner-scoped eviction order ("While the inserting request runs, eviction takes its chunks tail first, so store batches never leave a resident tail behind an evicted head." + `_RunningT1Keys` "Ascending (token position, key) of the request's chunks still in T1"). Fetch, verify, read the diff hunks (the eviction loop shape).
- [ ] T0.5 License re-verify at T0: vllm Apache-2.0, llamacpp MIT (both stable; record in the entries header).

### T1 — dedup re-verification at landing HEAD (3+ vocabularies per row, every hit read)

- [ ] T1.1 R1 non-temporal store: `non.?temporal|nontemporal|streaming.?store|write.?combining|RFO|cache.?line.?skip` over rust_perf + kernel_opt corpora — the staged sweep found no owner (its own grep false-positive-poisoned, disclosed); re-grep + adjudicate kinship vs entries_84 (degenerate-output) family and any store-ordering rules (Issue-940 determinism law composes, never conflicts — NT store of SYNCED state would violate it; the rule carries the unsynced/scratch carve-out).
- [ ] T1.2 R2 untouched reserve: `reserve|with_capacity|zero|page|touch|resident|footprint` — expect kin entries_70 (macos-pressure footprint) + entries_58 (reserve-then-commit) on OTHER axes; the untouched-reserve law expected unowned.
- [ ] T1.3 R3 opaque fragment: `parse.?back|round.?trip|raw.?body|Fragment|RawValue|reserial` — expect entries_71 (incremental-prefix-hash) + kernel readback-elimination family on other tiers; the serialize-once law expected unowned in rust_perf.
- [ ] T1.4 R4 owner-scoped eviction: `owner.?scoped|tail.?first|evict|victim|resident.?tail` — entries_35 (B255 SLRU) owns request-scoped victim SKIPPING; adjudicate face-vs-rule in-row (the staged row's own call).

### T2 — authoring `entries_152.rs` (expected shape: 3-4 rules + 0-1 face; re-grade after T1)

- [ ] T2.1 R1 `write-once-state-nontemporal-store-skips-rfo` (io, expected B− suggestion-only NotBenchable-by-platform — the C++ `_mm_stream`/NT intrinsic has no portable stable-Rust spelling; the law is decision content): state written once per step and not read until a later step stores non-temporally (cache-bypass) when the buffer is 64B-aligned, plain store otherwise; the per-sequence recurrence loop stays sequential, the independent dimensions parallelize (sequence, head, value-column block). SYNC carve-out in-rule: never NT-store state that crosses the sync/quorum boundary (Issue-940 composition).
- [ ] T2.2 R2 `over-reserve-allocated-raw-not-zero-touched` (allocation, expected B−/B BENCHABLE-shaped — page-residency cost is measurable as time+allocs at large n): a buffer whose reserve mostly stays unused is allocated uninitialized (Rust: `Vec::with_capacity` + explicit len management / `alloc` family), never zero-filled across the whole reserve (`vec![0u8; reserve]` / `resize` on a zeroed buffer) — untouched pages stay untouched (demand-zero, never resident); zero only the USED prefix when the semantics need zeros. Anti-regime in-rule: buffers the code actually reads in full.
- [ ] T2.3 R3 `serialized-body-carried-opaque-never-parsed-back` (io, expected B− decision-content): a component that serialized a payload carries the exact bytes through the record pipeline as an opaque fragment — never parse-then-reserialize what it just wrote (round-trip cost + fidelity loss at the writer); the Rust spelling: `serde_json::value::RawValue` / raw-str fields / a bytes passthrough. NotBenchable-by-domain expected.
- [ ] T2.4 R4 `owner-scoped-eviction-tail-first` (caching, FACE-or-RULE decided at T1.4): while an inserting request runs, its own cached chunks evict tail-first (newest-first within the owner) so a store batch never leaves a resident tail behind an evicted head; the complement of entries_35's request-scoped victim skipping (kin cited in-rule either way).
- [ ] T2.5 Re-grade every rule at the corpus's grade lattice after T1; faces land count-neutral on their owners with the owner-grep evidence quoted.

### T3 — fixtures `fixtures/b492_perf_fixtures.rs` (ORIGINAL Rust, standalone-compiled AND executed at debug AND -O before entry)

- [ ] T3.1 Four-arm discipline per rule where a mechanism exists (buggy/fixed/all-safe/tamper or control arm); decision-content rules carry the honest-model arms (the law holds / the law absent-diverges / the anti-regime ties).
- [ ] T3.2 The b492 gate test lands in the corpus tests chain (append to the LAST chunk per the chunking law; tests_06 is past the ≤3200 ceiling since B489 — pre-existing debt, a separate lane's; if tests_06 rejects the append cleanly, land the test in tests_02-adjacent chunk per the split script's own rule and disclose).

### T4 — gates

- [ ] T4.1 rust_perf lib + default lib + no-default lib green; clippy -D ×3 postures clean (touched files scoped per the house rule).
- [ ] T4.2 retrieval floors default posture HELD (no re-pin expected — corpus delta is suggestion/decision-content rows).
- [ ] T4.3 pins_manifest --write landed WITH the corpus change (perf 604→608 expected; benchable/notbenchable split re-derived by the tool).
- [ ] T4.4 dual_allocation gate + numbering gate at the allocation and pre-push; fmt gate on touched .rs.
- [ ] T4.5 GOAT cells: adjudicate per-rule at authoring — expected NONE owed (NotBenchable grades asserted; any BENCHABLE-shaped survivor gets its pre-registered cell queued quiet-runner-only per the binaries-only law).

### T5 — count web one-landing + records

- [ ] T5.1 AGENTS rust_perf row (604→608 + the batch's Latest entry), README rust_perf row, `.docs/11_domains/rust_perf.md` B492 row, health_views (total 2138→2142 + perf line), tests_02 annotated pins (560→564 if annotations moved), tests_04/05 counts 604→608 ×5, kernel-side cross-witness untouched (kernel count static), corpus mod.rs header chain.
- [ ] T5.2 Snapshot LANDING row at file end (the B490 shape: LANDED: <sha> + the counts + gates + teardown + session/epoch); plan file all boxes closed + Status LANDED; lease folded to **Lease closed:**.

### T6 — teardown

- [ ] T6.1 `.raw/b492/` patches + any temp fixture binaries removed; df checked at close.
- [ ] T6.2 Summary with the five sections; no wake owed unless work remains (the 06:35Z backstop wake covers the p076 lane — unrelated).
