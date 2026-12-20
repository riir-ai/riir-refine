# Research 474 — dial9 allocator-contention blog + cetra3/thresher jemalloc example

**Status:** LANDED — Batch 457 2026-12-06 (zed-9f01a3a2@amo; plan 441 all boxes closed; T0b thresher src/ read at the T0 re-clone pin `79a87f07`, the R3 implementation laws quoted from src/shared.rs/local.rs at the pin)

## Sources & pins

| Source | Where | Pin | License |
|---|---|---|---|
| Blog: "If you use Tokio, you should override the default allocator" (Matthew Pope, guest post, 2026-12-03) | https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/ | POST-ONLY — the URL is the pin (the B353/B363/B413 live-fetch precedent); read live 2026-12-06 | no license stated on the page — decision-content transcription, short attributed quotes only |
| Repo: cetra3/thresher — `examples/jemalloc.rs` + `README.md` | https://github.com/cetra3/thresher | wire reads at the raw `main` tip 2026-12-06 — sha UNPINNED (README + one example only, no clone); T0 re-clone + re-pin at the batch lane binds | dual MIT / Apache-2.0 (stated in README) |

Companion lane intel: the SAME org's first blog ("Principles for fast Tokio applications") is already mined — Batch 152 / Plan 142 / Research 179. This is the second dial9 distill; the memory-backpressure blog (totodore) that seeded the allocator-observability family is Batch 412/413 / Research 446 / entries_100.

## Verdict

**YES B corpus** (rust_perf transcription batch — 3 rules + 1 face-or-rule + 1 corroboration) / lane-intel NONE (league rows are GPU inference cells; a CPU-service allocator story maps to no open lane) / product-coverage YES — deepens TWO famous-surface families at once: the allocator/memory-observability family (B413 owns the interposition-COVERAGE + narenas-SIZING + THP axes; this owns the CONTENTION/CHOICE axis, 0 owners) and the tokio family (the work-stealing cross-thread-drop posture — the corpus's tokio rules own wake/batch/backpressure, none owns where values die).

## Why this is decision content (the blog's spine, condensed)

A multi-threaded Tokio service saw serde (ion-rs) ~9× slower in production than the parser's own 2.3× single-threaded deficit could explain; local benchmarks were FASTER than production. The exonerating read: normalize by work (payload bytes ÷ deserialize time) — serde was 12 MB/s on the identity operation in production, 28 MB/s on real traffic on the SAME box, 38 MB/s single-threaded elsewhere. The operation got cheaper in absolute terms when requests carried more real work — the fixed cost was contention, not computation. dial9 flame graphs: ~63% of samples under the serde frames carried a clone-or-drop frame, ~60% carried malloc/free/realloc, only ~22% were in the reader. The fix was two lines:

```rust
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
```

— production serde latency fell by more than half at the median and ~40% at p99. Mechanism: modern allocators keep thread-local caches so same-thread alloc/free touches nothing shared; when a value is FREED on a different thread (Tokio's work-stealing scheduler moves tasks, and worker pools hand values across), the allocator must return memory to the owning arena — locks or atomics on shared lists, plus cross-core cache-line migration (coherence misses, tens of ns per line) and false sharing. glibc is the worst case: its `tcache` holds ~7 entries per size class, so steady cross-thread frees overflow it on the freeing side and drain it on the allocating side, both fall through to the arena lock, and `malloc_consolidate` (~8% of CPU in their profile) consolidates fastbin chunks on the way. jemalloc/mimalloc serve small allocations from fixed-size slab slots — nothing to coalesce. Their synthetic cross-thread harness (deserialize in one thread, drop in another):

| topology | glibc | jemalloc | mimalloc |
|---|---|---|---|
| same thread (16 thr) | 80 req/s | 95 | 98 |
| 8 prod / 8 cons | 32 | 85 | 81 |
| 16 prod / 16 cons | 66 | 163 | 145 |

Same-thread the three are roughly comparable (15–20%); cross-thread glibc is ~2.5× slower than either. Named-but-untried alternative: `GLIBC_TUNABLES=glibc.malloc.tcache_count=...`. Named co-fixes (annotations, not this rule): eliminate the intermediate tree (ion_rs::Element allocates per node, 128 B), request-scoped arenas, move serde onto the worker threads, upstream parser work.

thresher adds the measured counterpart datum for the ACCOUNTING side: a single shared allocation counter makes every thread write one cache line per alloc/free — ~9 ns at one thread, ~380 ns at sixteen; per-thread `Cell` counts folded into the shared total only when drifted 64 KiB either direction keep ~5 ns. Its `examples/jemalloc.rs` is the watchpoint wiring: `malloc_conf = "prof:true,prof_active:true,lg_prof_sample:19"`, a threshold callback that `notify_one()`s a tokio watcher (permit-preserving — the notification is not lost if the callback fires before the watcher awaits), and the watcher dumps a pprof heap profile via `jemalloc_pprof::PROF_CTL`. README motivation, verbatim: "Other crates limit the memory in use. They do not tell you what occurred before the process stops. A diagnostic must allocate more memory. Thus you must keep some memory free to run it."

## Ranked candidates

| # | Candidate | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `cross-thread-free-allocator-contention-override-global-allocator` — a concurrent service whose values die on a different thread than they were born (tokio work-stealing, producer/consumer pools) pays allocator contention no single-threaded bench shows; flame graphs with prominent malloc/free/drop_in_place frames are the red flag; the fix is the two-line global-allocator override (tikv-jemallocator / mimalloc — slab-served smalls, nothing to coalesce), with `GLIBC_TUNABLES=glibc.malloc.tcache_count` the named fallback experiment | blog | **B+ LEAD** | suggestion-only, NotBenchable-by-model — the validator's counting global allocator IS the harness's allocator; a per-arm allocator swap + cross-thread topology is a different harness posture (Batch-136/182 annotation class, never a demotion). Production >50% median / ~40% p99 + the 2.5× synthetic table are the measured basis. UPSTREAM: n/a (blog decision content). In-rule adjudications owed: docker `musl-allocator` (image-SIZE choice axis — compose), `allocator-census-blind-to-unprefixed-c-deps` (interposition COVERAGE once swapped — compose: the swap without `unprefixed_malloc_on_supported_platforms` re-opens exactly that blindness), B413 `jemalloc-narenas-scales-with-host-not-cgroup-quota` (arena COUNT under the swapped allocator — compose) |
| R2 | `cpu-flamegraph-allocator-frames-understate-parked-contention` — time parked on a contended allocator lock is DE-SCHEDULED; a CPU flame graph never shows it, so the inclusive CPU share of `^(malloc|free|realloc|calloc)$` is a FLOOR on the wall-clock cost, never the whole story; the red-flag reading is clone/drop frames dominating a library's samples; measure with inferno `--minwidth 0` (frames narrower than minwidth are omitted and under-count) and check platform symbol aliases (`cfree@GLIBC_2.17` is a version suffix, not the installed glibc — wrong names silently under-count); the work-normalization feed (MB/s across workloads) catches contention that elapsed-time comparisons miss | blog | **B** | measurement-honesty, suggestion-only NotBenchable-by-domain. Adjudications owed: `wall-clock-ungated-shared-ci-noise-floor` (CI wall-clock floor axis — distinct), `instruction-count-cache-blindness` (icount axis — distinct), `sampled-gauge-extremum…` (export window — distinct). 0 owners on the parked-time-blindness axis |
| R3 | `per-op-shared-counter-local-fold-drift-threshold` — a hot per-op shared counter (allocation accounting, metrics, rate limits) queues every thread behind one cache line; measured 9 ns → ~380 ns at 16 threads; per-thread local counts folded into the shared total only at a drift threshold (64 KiB) keep ~5 ns, at the price of a bounded-lag total (flush() before exact reads; hard-limit checks read shared+local) | thresher README | **B− face-or-rule** | decision-content; benchable-with-fragility IF a rendezvoused thread harness is authored (the optimize-rust rendezvous law binds; the counting allocator itself is the shared-counter shape). Adjudications owed: `align-64-false-sharing` (padding keeps the line per-thread — this eliminates per-op shared-line writes entirely, distinct axis), `steal-batch-not-per-item` (deque-header contention amortization — same genus, different primitive), the graphicle "chunked-counter parallel map" face on entries_06 (read + adjudicate at authoring — possible fold) |
| R4 | `memory-accounting-allocator-watchpoint-pre-oom-heap-profile` — threshold callback + hard limit at the ALLOCATOR level; capture the cause (heap profile) BEFORE the kill; "keep some memory free to run the diagnostic"; the uses trio (pre-OOM profile at ~90%, back pressure, release large buffers — hyper#1790); the jemalloc_pprof wiring | thresher README + example | **C+/B− face-or-rule, lean FACE** | FACE on entries_100 `reactive-memory-gate-needs-hard-backstop` (that rule owns the service-budget gate shape — sampled gauge + hard backstop; this adds the allocator-level instrument + the capture-before-kill clause). Rule only if the batch lane finds the instrument axis too far from the gate axis |
| R5 | notify_one permit-preservation in a threshold callback (`notify_one` stores a permit if nobody is waiting — the notification is not lost) | thresher example | **CORROBORATION — never a rule** | the anti-regime clause of entries_121 `notify-enable-before-poll-race` (B452) verbatim ("the permit model already covers one-shot"); record beside that rule, never land |

## Dedup evidence (greps at 490-rule HEAD, 2026-12-06)

- `jemalloc|tikv|allocator|narenas|malloc_conf|background_thread` over rust_perf corpus: hits are the bench harness's counting allocator, the B413 six (entries_100 — census-blind / thp / narenas / sampled-gauge / reactive-gate / body-limit), entries_05/06 allocation-store/pool rules, entries_53's mimalloc-as-bench-provenance note. **No rule owns allocator CHOICE, cross-thread free, or the contention axis.**
- `tcache|GLIBC_TUNABLES|global.allocator.*Jemalloc|coherence miss`: zero owners (tcache/GLIBC_TUNABLES appear nowhere).
- `notify_one|Notify|permit`: entries_121's notify-enable-before-poll-race (B452) + bounded-fanout-semaphore's permits (a different permit) — the thresher callback is B452's own anti-regime clause, record never land.
- `drop on another thread|cross-thread free|work-stealing`: entries_06/121 own steal-batching and pool structure, entries_100 nothing on this axis — clean.

## GOAT axis

EMPTY — criterion 1 fails by MODEL, not by domain: every win metric (production latency percentiles, cross-thread topology throughput, parked-time visibility) lives outside the Pareto validator's counting-allocator/single-thread template. The Batch-136 annotation class — suggestion-only decision-content entries, never a demotion. The magnitude story is the strongest in the corpus's allocation family this quarter (a two-line change, >50% median production win), which is exactly why it lands first-class.

## Lane-intel (mandatory output)

NONE for the league — the failing league rows are GPU inference cells; no inference lane moves. Honest fires-at-home note: the fleet's tokio services (mmorpg-remake authority/relay fan-out, the serve edges, game-edge-worker) cross threads constantly (AVTD frames, mirror rows); NO workspace issue names allocator contention today, and no measured incident exists at home — per the finding-severity law this is a hardening note, not a filing. The rule gives those services their named check; nothing filed.

## Product-coverage (mandatory output)

YES — the deepening double: (a) the allocator/memory family (B412/413 lineage) gains the CONTENTION/CHOICE axis its six rules lack; (b) the tokio family gains the "where do values die" posture beside its wake/batch/backpressure rules. Follow-up pool (accumulation clause applies — pool sources read before the batch window fold into the same batch): tikv/jemalloc tuning docs (`background_thread`, `dirty_decay_ms` — the B413 narenas rule's natural siblings), mimalloc docs (the `MIMALLOC_` env surface), the jemalloc `malloc_conf` reference, Matthew Pope's ion-rs follow-ups (v1.1.0+), and the already-mined pool (Alice Ryhl B152, memory-backpressure B412/413, 1.1.1.1 B86).

## Caveats

- Blog numbers are the author's own production/synthetic cells — provenance, never bars (our fixtures measure from first principles or carry bench_spec None).
- Blog page carries no license — decision-content transcription, quotes short and attributed; NEVER paste fixtures.
- thresher read at UNPINNED main tip (README + one example; no clone) — T0 re-clone + re-pin + quote re-verify at the batch lane binds. The README's `lg_prof_sample:19` / 64 KiB / 380 ns numbers are theirs, single-box.
- The blog's grading posture is self-described as favoring "speed and directional accuracy over scientific rigor" (their own footnote) — carry that honesty in the rules' context_notes.
- glibc version/topology sensitivity: their profile box ran glibc 2.26 on Graviton4; the tcache-7 default and symbol aliases drift by glibc version — the rules carry the check-don't-assume clause.
- UNREAD: thresher src/ beyond README (the accounting internals), the blog's referenced hyper#1790 and ion-rs upstream work — re-read rows in Plan 441 T0b.

## Queue slot

Plan 441 (`441_dial9_allocator_contention_thresher_batch.md`) filed same commit; nominal Batch 457 window; research note 474. `.research/.highwater` repaired 472→474 (473 existed below the counter — the Issue-1240 stale-counter class, noted in the landing commit).

NOTHING INVENTED — every quote read at the live blog page / the raw thresher files this session; every corpus claim a live grep at 490-rule HEAD this session.
Session: zed-m3-dial9-alloc-distill@m3, epoch 1796553600.

- **Round 2 AGREE — FINAL** (same session `80019dd2-2fab-416f-9afb-bd2856141cd5`, 2026-12-06): both fixes verified on origin (`1cc550f9b` +2/−2 only those lines; the stalled-load clause accepted as a qualification, not a contradiction; the 12/28/38 figures kept with the >9×-vs-~2.3× form), the verdict record verified (`07db5dbf1`), and the lease-honoring mail (`01a24bdc-365e`) adjudicated the right call over self-editing the holder's file. Delegated-owner verdict: **AGREE** — the distill (YES B corpus), the landing, and the optimize-rust lane stand as recorded. Sole residue: Plan 441's file fold, holder-owned to 2026-12-07T14:00Z, any-lane foldable after expiry + `claim_lease_check --lint`.

## Verdict record

- **Round 1 REVISE** (delegated-owner Claude, session `80019dd2-2fab-416f-9afb-bd2856141cd5`, 2026-12-06): grades (YES B; R1 B+ lead / R2 B / R3 B− / R4 lean FACE / R5 corroboration), dedup (reviewer re-grepped `off-cpu|parked|false-shar|cache-line ping|sharded counter|per-thread counter` — no owner beyond align-64-false-sharing, already R3's named adjudication), counter repairs, and disclosures all held. Two optimize-rust sentences misstated the source, both FIXED in katgpt-rs `1cc550f9b`: (a) the Profiling bullet said contention "reads as inflated on-CPU share" — contradicted the parked-time law; now the minimum-share form + the blog's footnote-7 stalled-load nuance; (b) the Don't row's "looked 3× worse" mixed the 12→38 MB/s ratio into the claim — now the >9× production p50 vs the ~2.3× single-threaded parser deficit.
- **Landing note (post-verdict state):** the batch landed as Batch 457 (`b4a367f98`, zed-9f01a3a2@amo) while this verdict was in flight — rust_perf 492→495 (R1+R2+R3 rules in entries_125, R4 FACE held count-neutral, R5 recorded count-neutral), thresher re-cloned at pin `79a87f07` (the UNPINNED caveat above discharged). Hygiene routed to the holder (lease live to 2026-12-07T14:00Z): Plan 441's nine original `- [ ]` task lines remain below the landing's combined `- [x]` line, and the `**Claimed:**` line is unfolded despite the landing message's "lease folded" claim (STALE-CLAIM class, `claim_lease_check --lint`).
