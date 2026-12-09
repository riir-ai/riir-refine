# Research 491 — vllm's Rust metrics tree (`rust/src/metrics/**`), the metrics write-path source

**Status:** RECORD — Batch 478 LANDED 2026-12-09 (this lane; see the landing addendum below)

## Landing addendum 2026-12-09 (the batch unit, same lane)

Batch 478 LANDED: rust_perf 587 → **590** (benchable 167 → **168** [R1's pre-registered cell spec present], notbenchable 420 → **422**; `pins_manifest --write` landed WITH the corpus change). T0 re-pin EMPTY two-pin diff. T3 fixtures **7/7 standalone debug AND -O** (the gate caught THREE authoring defects: the missing `Payload::` prefixes; the mis-modeled +Inf arm — two lessons deep [raw-cell vs fold, then SINGLE-SCRAPE-PASS semantics: the law is one snapshot, both values from it, the separate-counter control tears within one pass]; the unbounded-loop closed-form mismatch). T4 gates: rust_perf lib 448/0 · default lib 4113/0 · no-default 1099/0 · rust_perf_bench 4150 passed with ONLY the pre-existing batch470 div255 GOAT cell red (stash-verified PASSES at HEAD without the diff — the B475/B476/B477-disclosed load-sensitive class, their lane's; m3 load 40-51 all window) · clippy `-D` default + no-default clean (9 doc-backtick lints fixed en route) · fmt (touched files). T4b: the R1 GOAT cell QUEUED on bmo job `01a25987-bc56-7034-b5ef-330c1e1360c4` (exclusive lane behind the foreign i1272 exclusive; C3 posture; the cell checks out origin/develop at execution time; the pre-registered ladder binds at its result). T5 count web one-landing (AGENTS + README + `.docs/11_domains` + health_views perf 590/total 2098 + tests_02 ×3 542→545 + tests_04/05 ×5 587→590 + the kernel witness + the corpus mod.rs header). EN-ROUTE: the R1 context_notes' missing `Some(` closer (the lexer error that looked like a string defect — the paren, not the quotes) + the house-shape fix (`Some("…".to_string())`); 9 doc-backtick lints; the tests_02 annotation-needle (NotBenchable spelled in R1's fold clause). Teardown: `.raw/vllm` + /tmp fixture binaries removed. Session: zed-continuation@m3, epoch 1796881000.

## Identification

- **Source:** `vllm-project/vllm`, scope `rust/src/metrics/**` — the Rust frontend's Prometheus metrics crate (a 17-crate Rust workspace landed inside the vLLM monorepo; the metrics crate is `rust/src/metrics`).
- **Pin:** `2ef14f90f01ff9db39141c957f6935e6480ea898` (main tip at clone 2026-12-09; blobless sparse clone `.raw/vllm`, `rust/` subtree only). **Re-clone + re-pin at plan T0** — the tip moves hourly.
- **License:** Apache-2.0 (workspace `license = "Apache-2.0"` + per-file SPDX headers).
- **Inspection date:** 2026-12-09 (zed-continuation@m3, the overflow-continuation mining lane).
- **Staging provenance:** the FUTURE-DISTILL row in `.distill/001_mining_queue_snapshot.md` left by the 12-07 vLLM KV-offload verdict — the Rust-native metrics crate was deliberately NOT folded into the Python-surface Batches 461–466; this verdict is that row's own activation.
- **Verdict gate:** delegated-owner session `04b7dde9-422c-4088-b786-dc493011eecd`, round 1 **AGREE** with 3 binding conditions (all folded into this note + Plan 457): (C1) the consistency law's limit stated in-rule; (C2) a ≥16-thread high-contention arm in R1's GOAT cell; (C3) the contention cell queues on bmo via `agent-mail rig run --exclusive`, never m3 — a busy rig is not the fold, only validator-hostility is.

## The verdict

**YES B− corpus · lane-intel NONE · product-coverage YES (deepens the metrics/observability family from 3 landed members to ~5–6) · procedure NO. Route rust_perf — NEVER kernel_opt** (no GPU surface in scope; every candidate is host-side instrumentation).

Rust-native surface (no transcription): ~5.2k LOC / 21 files, ALL read this session. Provenance chain: the crate is vllm's own port of its Python metrics — every stats type carries an `Original Python definition: <pinned-url>` comment (the `bc2c0c86` pins); the Python KV-offload metrics surface was already mined (entries_128–135, Batches 461–466) — disjoint tree, same repo, and the two-pin discipline applies.

## Why this source is mineable

The Python-surface batches (461–466) mined the **merge/scrape/population/window** axes of vllm's metrics. The Rust tree carries the axis none of them own: **the write path** — what one `observe()` costs on a hot metric under a multi-worker tokio runtime — plus three decision-content wire/instrumentation laws the corpus lacks entirely.

## Ranked candidates (CANDIDATES — yield after ~50% falsification: ~3 rules + 3–4 faces)

| # | Pattern | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `histogram-observe-atomic-cells-cas-sum` | `histogram.rs:12–64` | **B+ LEAD, benchable-shaped** | See below. |
| R2 | `untagged-variant-order-narrow-first-tolerant-sibling-preservation` | `scheduler/kv_connector/mod.rs:70–92` | B− decision content | Serde untagged ordering + tolerant decode preserving sibling delivery. |
| R3 | `family-series-co-created-at-first-sample` | `scheduler/kv_connector/hisparse.rs:145–161` | B− decision content | Absent vs zero is semantic. |
| R4 | `label-set-deterministic-sorted-join` | `scheduler/engine_state.rs:27–35` + `LoraInfoExporter` | **FACE at verdict (gate condition)** | Starts as a face on the exporter/determinism family; earns rule status ONLY if the authored text carries the second half — the exporter's stale-series removal duty when the set changes (`update()` removes the previous series at `engine_state.rs:164–168`). If that half carries, it may promote at authoring; else it stays a face. |
| F1 | Observe-side sampled-event admission (ring buffer, `--kv-cache-metrics-sample`) | `kv_cache_residency.rs` | FACE on entries_100 | The window axis's other half (observe-side admission vs export-window extremum); small. |
| F2 | Silent-drop-at-wire-boundary (Rust drops unknown family/label-count/wrong-shape; Python asserts all three) | `kv_connector/offloading.rs:553–556` | FACE on the sec B422/B330 family | Telemetry tolerance documented-by-design; NOT counted in the metrics-family coverage figure (sec/correctness family). |
| F3 | Clock-fallback-renders-1970 (`now_unix_secs().unwrap_or(0.0)`) | `engine_state.rs:179–184` | FACE, measurement-honesty | Tiny; NOT counted in the metrics-family figure. |
| F4 | Set-once config late-call silently ignored (`let _ = self.custom.set(custom)`, "only the first call takes effect") | `buckets.rs:106–113` + `lib.rs:87–90` | FACE or annotation | Startup-ordering family; decide at authoring. |
| D1–D3 | DROPS: deprecated `transfer_type` fan-in adapter (`offloading.rs:596–623`, ambient); bucket-scan `position()` linear walk (subsumed into R1's notes — ≤22 bounds, never a rule); the hash-order test-sort comment (`hisparse.rs:128`, test-local). | | | |

### R1 — the lead, in full

The source's own motivation, verbatim (`histogram.rs:12–17`):

> `prometheus_client::metrics::histogram::Histogram` takes an exclusive lock for every observation, which serializes all Tokio workers on hot histograms such as inter-token latency. This histogram updates atomic cells instead, so observers never block each other or a concurrent scrape.

The mechanism: one `AtomicU64` per bucket (`fetch_add(1, Relaxed)`), the f64 sum stored **as bits** in a single `AtomicU64` updated by `fetch_update` CAS (floats cannot `fetch_add`), linear `position()` walk over ≤22 ascending bounds with `unwrap_or(len-1)` as the non-finite arm (the +Inf bucket receives `inf`/`NaN` — the Go-client convention, pinned by the test `non_finite_observations_count_in_inf_bucket`).

**The consistency law (the second half of the rule):** the doc verbatim (`histogram.rs:19–20`):

> A scrape may see an observation's bucket count before its sum. `_count` is derived from the bucket counts, so it always equals the `+Inf` bucket.

Deriving `_count` as the fold of the bucket cells makes count ≡ +Inf bucket under ANY interleaving. ⚠ **GATE CONDITION C1 (in-rule):** this guarantees count ↔ +Inf bucket ONLY — it does **NOT** make `_sum` consistent with `_count`. Under Relaxed ordering a scrape can observe the bucket increment before the sum CAS lands, so `sum/count` (average latency) can briefly read LOW. The rule claims torn-count-freedom, never torn-average-freedom.

**Adjudications (dedup, 3+ vocabularies, rust_perf + kernel_opt + sec):**
- `entries_01 mutex-to-atomic` owns the **single-cell degenerate** (Mutex<u32> → AtomicU32 fetch_add) — R1 is authored as its **EXTENSION** with the in-rule cite (multi-cell aggregate + float-sum CAS + scrape consistency), never a second owner.
- The other axes of the same vllm Python surface are owned by prior members, cited never re-owned: `entries_133 gauge-multiprocess-mostrecent-not-sum` (the MERGE-operator axis across processes), `entries_100 sampled-gauge-extremum-between-sparse-exports` (the export-WINDOW axis), `entries_80 latency-histogram-split-on-structural-populations` (the POPULATION axis). The write-path axis is zero-owner (greps: `fetch_update`, CAS float sum, scrape consistency — all zero).
- `papaya-lockfree` (entries_01) cited as the substrate preference (the AGENTS.md lock-free law).

**GOAT test (all four pass at the verdict):**
1. **Benchable:** contention cell — Mutex-guarded histogram vs atomic-cells histogram across thread counts, wall-time Pareto + alloc axis (the B356 thread-contention precedent measured 4.51x/1.96x/10.81x).
2. **Exact semantics:** dyadic observation values (the source's OWN trick — its test uses 0.0625/0.5/4.0/64.0, "Dyadic values keep the sum exact in any addition order", `histogram.rs:131–132`) make the f64 sum order-invariant → the exact-sum arm pins bit-equality across any interleaving.
3. **Magnitude:** Mutex lock/unlock per observe (~15–20 ns uncontended; futex + cross-worker serialization under contention) vs per-cell fetch_adds (~5 ns). Single-thread tie-or-win; multi-worker multi-x serialization removal.
4. **Deterministic:** counts exact; verdict-stable ×3 posture (min-of-N).

**Pre-registered bars:** win-or-tie vs the Mutex baseline at ≥4 threads (verdict-stable); single-thread no-regression. ⚠ **GATE CONDITION C2:** the cell MUST carry a **≥16-thread (or box-top-core-count) high-contention arm** — at high thread counts every observe CAS-loops on the single sum cell, so the sum cell becomes the NEW contention point; if CAS retries erase the win there, R1 lands **two-regime** (win at moderate counts; sharded or per-thread sums beyond that) rather than an unconditional replacement. The dyadic exact-sum arm stays pre-registered (the strongest part of the design). ⚠ **GATE CONDITION C3:** the cell queues on **bmo** via `agent-mail rig run bmo --exclusive --est … --timeout …`; record the `bench_preflight` PROVENANCE line; m3 never runs it (`accepts_jobs: false`, load 60 this window). The pre-agreed fold (NotBenchable-by-model, the Batch-136 annotation class) fires only if the VALIDATOR cannot host contention — a busy rig is not the fold.

### R2 — untagged ordering + sibling preservation

`KvConnectorStats` is a `#[serde(untagged)]` enum carrying one typed payload per connector plus catch-all variants. The ordering law, verbatim (`mod.rs:72–73`): "Variants are tried in order. `Multi` accepts any map, so every connector payload with its own variant must come before it." The blast radius, verbatim (`mod.rs:75–78`): "The typed payloads ignore unknown fields: Python adds counters to them over time, and a strict decode would drop every metric of that connector, and of its `MultiConnector` siblings, until Rust caught up." — tolerant decode is not laxness; through the untagged enum it is what keeps a newer Python payload from silently zeroing EVERY connector's dashboard (the pinned test `kv_connector_stats_ignore_unknown_fields` names a `num_future_counter` field landing in each payload and asserts the typed variants still match). Adjacent, cited never merged: entries_88's STAGED bool-impostor Rust face (untagged-serde COERCION typing — a different axis, dedup-at-mining binds); sec B374 `callable-naming-wire-fields-refused-not-dropped` (the security refuse-vs-benign-pass axis).

### R3 — family series co-created at first sample

Verbatim (`hisparse.rs:145–147`): "One lifetime sample per eviction. Create the three residency series together, so reuse gaps show up (at zero) even when no evicted block was reused." — followed by the early-return when the lifetime list is empty. The law: when one series of a semantic family fires, co-create its siblings so absence renders as ZERO, never as a missing series — `rate()` over an absent series breaks dashboards (broken graphs / Prometheus "vector cannot contain metrics with the same labelset" class confusion), while rate over zero is defined. The companion test asserts the reuse-gap series renders `_count 0` after an eviction with no reuse gaps. Zero owner (greps `absent series|co-creat|siblings render`).

### R4 — deterministic set-label join (face at verdict)

`LoraAdapterNames(pub BTreeSet<String>)` with an `EncodeLabelValue` impl that comma-joins the SORTED set (`engine_state.rs:31–35`) — an unordered set folded into a label value would mint N! distinct series for one logical state (cardinality explosion), and the exporter would then owe stale-series removal forever. `LoraInfoExporter::update` carries that duty (`engine_state.rs:164–168` — the previous series is `remove`d when the set changes, and the empty state removes the series entirely). Per the gate: **starts as a face**; earns rule status only if the authored text carries BOTH halves (sorted join + the exporter's stale-series removal duty).

## Lane-intel: NONE (honest zero)

No workspace lane maps: the serve lanes (riir-reflex std-only edge, riir-instinct PerfMonitor sampling, riir-infer serving bins) carry no Prometheus plane and no hot metrics-observation path; the league rows are inference-kernel rows. The prior KV-offload verdicts' lane mapping covered the offload mechanics, not instrumentation. Named for the future: any `/metrics` plane on the serving repos inherits R1's law (and its C2 two-regime caveat).

## Product-coverage: YES

Deepens the corpus's metrics/observability family — **3 landed members** (entries_133, entries_100, entries_80, all vllm-Python-mined) → **~5–6 landed rules** (R1–R3 + R4-if-promoted + F1; F2/F3 belong to the sec/measurement families, NOT counted — the gate's precision condition). This batch adds the write-path axis no prior member carries. Follow-up pool (accumulation clause — pool sources read before the batch window fold into the same batch):
- `prometheus/client_rust`'s own histogram — the REPLACED baseline; the in-rule cite for R1 (the Mutex-per-observe posture is ITS landed decision).
- OpenTelemetry Rust SDK metrics (the OTel aggregator's lock/shard posture vs R1's cells).
- `metrics.rs` (the facade crate's exporter locking).
- vector.dev's Rust metric sinks (the scrape-side mirror of R1).
- tokio-rs/console internals (the tokio-worker serialization context R1's motivation names).

## Procedure axis: NO

A metrics crate carries no agent-executable procedure. No skill authored or amended; no standing skill's trigger overlaps.

## P113 / upstream state

Every row is upstream's OWN landed decision (the Rust frontend's code, read at the pin) — **decision content only, transcribe-never-PR; no outbound-PR lane exists for this source.** No fix-shaped lead was graded, so no ungraded-row risk. The Python-side counterparts are the port lineage, cited per-row.

## Honest caveats

1. **Unread residue:** `offloading.rs` L136–443 (the static DEFINITIONS table — name/help/labels/kind rows for ~44 families; mechanism-light) + `offloading.rs` tests L655–859. Re-read at T0 (the rows in Plan 457). Nothing else in `rust/src/metrics/**` is unread.
2. **Out of scope, named as the continuation pool (never counted in this yield):** the sibling `rust/` crates — `mm-cache`, `shm-object-storage`, `engine-core-client`, `bench`, `server`, `tokenizer`, `llm`, `cmd`, `proto`, `managed-engine`, `remote-llm`, `parser`, `text`, `tracing` — a future verdict's pool; `mm-cache` + `shm-object-storage` are the plausibly mechanism-bearing first reads.
3. **Fast tip:** the monorepo moves hourly; re-clone + re-pin at T0 mandatory; every quote re-verified at the T0 pin (the standing guard).
4. **Falsification risk:** R3/R4 are small, narrow rules — they can degrade to faces at authoring (the pre-agreed face-fallback bound, the B477 R4 shape). R1's cell is environment-sensitive — C2/C3 above are the guards.
5. **The metrics family is young** (3 members, all one upstream) — the famous-lib claim rests on prometheus-client's ubiquity, and the follow-up pool above is how it broadens.

## Yield estimate

4 rules + 4 faces → post-falsification **~3 rules + 3–4 faces**; rust_perf 587 → ~590. Nominal **Batch 478**, Plan 457 staged (plan-first, created in the same commit as this note), gate session `04b7dde9-422c-4088-b786-dc493011eecd` recorded.

## Queue slot

`riir-refine/.distill/001_mining_queue_snapshot.md` — the verdict row lands in the same commit as this note. NOTHING INVENTED — every quote read at the clone at the pin `2ef14f90f01ff9db39141c957f6935e6480ea898` this session; both OOB thresholds re-derived by arithmetic this session (n/a — no arithmetic claims this verdict); every corpus claim a live grep this session. Session: zed-continuation@m3, epoch 1796879700.
