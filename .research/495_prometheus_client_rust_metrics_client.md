# Prometheus client_rust — the metrics family's reference CLIENT (Research 495 distill)

**Status:** RECORD — Batch 482 landed 2026-12-10 (commit `f564fd1f`, zed-cdf01790@m3; the landing addendum below records the fold outcome; the ranked table above is the VERDICT-stage snapshot). Verdict gate session `8a075fb0-a02b-4206-ad46-caf3e7dae354`, round 1 AGREE, 3 conditions folded; session zed-cdf01790@m3, epoch 1796885019; claim pushed pre-inspection, the push is the arbiter)

## Landing addendum (2026-12-10, Batch 482 — plan 461 executed, commit f564fd1f)

**Yield: 2 rules + 5 faces** (rust_perf 594→595 + sec 125→126) — exactly the verdict estimate, both rules + all five faces landed. The T0 re-clone found the tip UNMOVED (`d363408a` exact, no drift re-pin owed); every load-bearing quote re-verified 10/10, with ONE line-cite correction folded (the encode_histogram cumulative loop is prometheus_text.rs:262-287, not the verdict-stage :529-545 which was the test section — the B474-style cite-correction disclosure). En-route catches (the fixture gate working):

- R1's `bench_spec: None` needed the `#[cfg(feature = "rust_perf_bench")]` gate (the E0560 compile caught the ungated field — the PerfRule field is feature-gated); fixed pre-landing.
- R2's buggy/fixed code models used top-level statements — the `every_fixture_parses` syn gate rejected them; both wrapped in `fn demo()` pre-landing.
- The sec buggy raw string carried a needless `#` (clippy needless_raw_string_hashes at the -D sec posture); de-hashed.
- The entries_01 bsearch-sorted-slice FACE converted `context_notes: None → Some` (its FIRST notes) — the annotated pin moved 549→551 and the unannotated pin 45→44 (the B446-F6 class, both pins updated with the disclosure).
- The B481-lane's missing corpus mod.rs header row (the header still read "590/Batch 478" through B481's +4) repaired in-passing — the chain now reads 482(+1) → 481(+4) → 478(+3).
- The verdict-gate C3 face-owner re-greps: all five owners confirmed LIVE (entries_144-R1 / entries_02 bufwriter-batched / entries_85 hex-encode-lut / entries_01 bsearch-sorted-slice + precompute-table); no face demoted.

Gates: lib 4127/0 · sec-posture 4634/0 · latent_retrieval 4291/0 · clippy -D ×3 postures clean · fixtures b482_perf 5/5 + b482_sec 4/4 standalone debug AND -O · retrieval floors HELD no re-pin · pins_manifest --write · count web one-landing (the kernel-side witness 594→595 ridden). Score-bench/freeze/release-binary NOT owed (zero clippy_lints delta, corpus-only — the B368 disclosure). `.raw/client_rust` removed; df unchanged 323 GiB. NOTHING INVENTED — every quote at the pin.

## Source

`github.com/prometheus/client_rust` @ `d363408a0bb780765e9e9f32a75bba0c3e51500a` (tip 2026-12-08 11:58 UTC, "Synchronize common files from prometheus/prometheus (#399)"; v0.26.0; LICENSE-APACHE + LICENSE-MIT dual; shallow clone `.raw/client_rust` 2026-12-10, HEAD == pin, REMOVED at this recording). The canonical Rust Prometheus/OpenMetrics client — the follow-up pool HEAD named by the B478 landing row ("prometheus/client_rust's own histogram — the REPLACED baseline, the in-rule cite" of entries_144-R1). ~13.9k LOC across `src/` (client crate: metrics/encoding/registry/http/negotiate + the protobuf lane behind `prometheus_protobuf`/`openmetrics_protobuf` features) + `derive-encode/` (the EncodeLabelSet proc macro) + `benches/` (histogram/exemplars/family/encoding) + property tests via quickcheck.

**Verdict line:** YES B− corpus · route rust_perf PRIMARY / sec SECONDARY (NEVER kernel_opt — every candidate is host-side client instrumentation) · lane-intel NONE (honest zero, re-derived 2026-12-10: no workspace lane carries a Prometheus plane or hot metrics-observation path — B478's row stands; any future /metrics plane on the serving repos inherits BOTH entries_144-R1 and this batch's rules) · product-coverage YES (the metrics family's reference-CLIENT pole — the family today is entries_133/100/80 vllm-Python-mined + entries_144 vllm-Rust-write-path; this source is the client every Rust exporter builds on) · procedure NO.

## The founding-dedup read (why this source yields rules at all)

B478-R1 cited client_rust's Histogram Mutex as the replaced baseline. The inspection found the histogram's concurrency axis COVERED (entries_144-R1 owns the lock→atomic-cells rewrite; its notes already disclose the classic path's "linear walk is ≤22 bounds — never a rule") — but TWO other axes are unowned:

1. The **exemplar hot path** (`HistogramWithExemplars::observe`) — a write-lock + nested-Mutex + HashMap-insert-per-observe store where only ONE exemplar per bucket survives.
2. The **constructor's missing bucket validation** — a correctness gap, not a perf gap, with an ecosystem norm (client_golang) on the other side.

## Ranked candidates (every quote verified in-source at the pin `d363408a`)

| # | Pattern | Source | Grade | Notes |
|---|---|---|---|---|
| R1 | `exemplar-slot-vector-over-hashmap` | `src/metrics/exemplar.rs:218-274` | B− decision-content, bench_spec None | `HistogramWithExemplars::observe` takes the outer std `RwLock` **write** guard, calls through to the histogram's inner `parking_lot::Mutex` (the nested double lock — TODO :219 verbatim: "TODO: Not ideal, as Histogram as well."), then `inner.exemplars.insert(bucket, …)` per observation into `HashMap<usize, Exemplar<S, f64>>`. The encode side reads ≤1 exemplar per bucket (insert replaces ⇒ last-writer-wins), so the map is **bounded by the bucket count** (verdict-r1 condition: recorded in-rule — rules out any sec/unbounded-growth angle). A pre-sized `Vec<Option<Exemplar>>` of exactly `buckets.len()` slots serves the same contract with zero hashing/probing, swap-on-observe, encode walks the slots. ⚠ **THE DOMINANT COST IS THE LOCK, NOT THE HASH** (verdict-r1 condition, folded): the outer write lock is taken on EVERY observe even when `label_set` is `None` and nothing is stored — the rule text records the lock split as the bigger fix (outer read lock, or per-slot cells, the histogram's own Mutex staying the only writer-wait point) and the map→Vec swap as the SECONDARY half, never oversold. bench_spec None: the deciding axis is the already-locked hot path — contention, NotBenchable-by-model (the Batch-136 class); alloc/op axis noted (hash metadata + probe vs flat index). UPSTREAM: present-as-TODO (open fix space, PR-eligible per their own admission). UPSTREAM-CHECK `git log -S` not owed (a TODO, not a landed decision). |
| R2 | `histogram-bucket-bounds-monotonic-unvalidated` | `src/metrics/histogram.rs:326-343` + `:551-560` + `prometheus_text.rs:529-545` | B− suggest-only, sec InputValidation | `Histogram::new` filters non-finite bounds + appends `f64::INFINITY` and NEVER validates monotonicity or duplicates (verified in-source: no sort, no assert, no debug_assert; the docstring cites client_golang for the +Inf convention and says nothing about ordering). `observe_classic` picks `find(… upper_bound >= &v)` **in vec order** — unsorted input silently mis-classifies observations into the first bound ≥ v in storage order; `encode_histogram` accumulates cumulative counts **in vec order**, emitting a non-ascending `le` ladder — the Prometheus/OpenMetrics text format requires ascending `le`, so the exposition is silently wrong. ⚠ Harm-scope NARROWED per verdict-r1: the built-in helpers (`exponential_buckets`, `linear_buckets`) produce sorted output — **the failure scenario is caller-supplied bounds only** (hand-built arrays/iterators); the rule text names that scope. Fix space bounded: validate/sort-or-refuse at construction (client_golang documents and panics on non-increasing buckets — the ecosystem contrast, UNVERIFIED here, never the load-bearing citation; the spec's ascending-`le` requirement is). UPSTREAM: ABSENT at pin — a clean open fix space, outbound-PR eligible. |
| F1 | `Atomic<f64> for AtomicU64` — the f64-bits compare_exchange CAS loop | `src/metrics/counter.rs:190-211` | FACE on entries_144-R1 | The single-cell positive instance of the exact shape entries_144-R1 (`histogram-observe-atomic-cells-cas-sum`) transcribed from vllm — client_rust carried the counter-side CAS-as-bits first. Count-neutral face, owner re-grep at batch T1. |
| F2 | `TextBuf` FLUSH_THRESHOLD buffered sink + `write_large` bypass + `new_buffer` capacity guarantee | `src/encoding/text.rs:159-250` | FACE on the bufwriter-batched family | Their own landed optimization (the `text_buf_never_reallocates` test pins it): a ≥4 KiB flush threshold, large writes bypass the buffer, capacity pre-reserved so `write_str` never reallocates. Positive instance of the flush-batching family. |
| F3 | `GoFloat` stack-buffer float formatting (zmij + itoa + the 64-byte `SciBuffer`) | `prometheus_text.rs:419-492` | FACE on the format-machinery family (B415 hex-encode-lut) | Formatting entirely on the stack with fast paths (whole numbers < 1e6 via itoa; Display inside [1e-4, 1e6); Go-`%g`-compatible exponent form otherwise) — the positive instance of the format-machinery-per-byte family's stack-buffer pole. |
| F4 | NATIVE path `partition_point`/`binary_search_by_key` + const `NATIVE_HISTOGRAM_BOUNDS` tables | `histogram.rs:614, 1160-1180` | FACE on bsearch-sorted-slice + entries_01 precompute-table | The native histogram path is already binary (their own landed decision, PRESENT) over const-generated bounds tables — the positive-instance note; the classic path's linear walk is **already disclosed never-a-rule by entries_144-R1's own notes** — cite, never re-open. |
| F5 | Hand-rolled `frexp` bit-manipulation + `exponential_buckets` const generation | `histogram.rs:1185-1209` | FACE (numerics/precompute) | Bit-manipulation frexp over `to_bits` with subnormal handling — the numerics face beside F4's tables. |
| D1 | classic-scan→partition_point as a RULE | `histogram.rs:551-560` | DROP (two-sided kill) | The small-B regime is already disclosed in-corpus (entries_144-R1: "the linear walk is ≤22 bounds — never a rule"); the large-B regime is owned by entries_01 `bsearch-sorted-slice` (bench sizes ≥ 100). The gate working — recorded, never a finding against this source. |
| D2 | negotiate/scrape-handler/registry allocation-consciousness | `negotiate.rs:365-370`, `registry.rs:64-67` | DROP (their own landed decisions) | "avoids allocating a Vec for them"; registry = insertion-order `Vec` (deterministic — the label-sorted-join family N/A); `negotiate` tracks `best` without a sort. Ambient. |
| D3 | protobuf intermediate `Vec<MetricFamily>` materialization | `prometheus_protobuf.rs:61-87` | DROP (per-scrape cold) | Encode-all-then-serialize with `buf.clear()` reuse per family — a 15 s-cadence path. |
| D4 | snapshot `buckets.clone()` per encode | `histogram.rs:440-458` | DROP (cold scrape path) | Per-scrape Vec clone under the lock — amortized fine. |
| D5 | the Histogram Mutex itself | `histogram.rs:55-57` | DROP (covered) | The entries_144-R1 replaced baseline — annotate only, never a rule. |

## Dedup evidence (live greps 2026-12-10, 3+ vocabularies per candidate)

- R1: `exemplar` → only entries_gpu_131's unrelated fusion-exemplar sense; `slot vector` → entries_12's beam-search lexicographic sense; `per-observe map|map-per-observe` → zero. Zero OpenMetrics-exemplar owner. CLEAN.
- R2: `monotonic|ascending` → counter-epoch senses (nvdriver slot-token epoch, deletion-floor); sec constructor-validation families own OTHER sinks (`length-prefix-validate-before-alloc` io, `unvalidated-egress-url` egress, `untrusted-keyed-state-unbounded` state) — zero bounds-monotonicity owner. CLEAN.

## The lane-intel axis

NONE (honest zero). Re-derived 2026-12-10: no workspace lane carries a Prometheus exposition plane (B478's verdict row recorded the same zero; grep of the workspace issue ledger re-affirmed by that row's live-state check). Any future /metrics plane on the serving repos inherits entries_144-R1 (the write path) + R1/R2 here (the client). No league mapping (LLM-inference league, no client-side metric surface).

## The product-coverage axis

YES — moderate-to-strong: `prometheus-client` is the canonical Rust Prometheus client (the prometheus org's own; consumers across the Rust metrics ecosystem). The corpus's metrics/observability family gains its reference CLIENT pole: family today = entries_133/100/80 (vllm-Python-mined) + entries_144 (vllm-Rust write-path) → +2 rules + 5 faces from the client side. Follow-up pool (accumulation clause, named by B478's landing row, next heads): OTel Rust SDK metrics · metrics.rs · vector.dev Rust sinks · tokio-rs/console internals.

## The procedure axis

NO — a library, not an agent procedure.

## Yield estimate

2 rules + 5 faces → post-falsification ~1-2 rules + 4-5 faces; rust_perf 594 → +1, sec 125 → +1 expected. NO GOAT cells owed (both rules suggestion/decision-content grade; bench_spec None on R1 asserted at authoring).

## Honest caveats

1. THIN yield vs the recent 3-6-rule batches — the YES leans on product-coverage + the two open upstream fix spaces, not volume. The verdict gate weighed exactly this and held AGREE.
2. R1's win magnitude is modest (hash+probe vs index swap under a lock that dominates) — decision content, not a GOAT lead; the lock-split note is the bigger fix and must not be oversold as landed evidence.
3. The client_golang panic contrast is unverified-here — never the load-bearing citation (the ascending-`le` spec requirement is).
4. Face owners (bufwriter-batched, hex-encode-lut, precompute-table, papaya-lockfree substrate) named from memory — every owner grep RE-RUNS at batch T1 before a face lands (the verdict-r1 condition).
5. Outbound-PR eligibility recorded, no PR act from this lane (the `pr`/`outbound-pr` skills own that lane; R2 is the clean candidate if one is ever filed — spec-mandated validation, absent at pin).

## Queue slot

Nominal **Batch 482**, staged as **Plan 461** (this recording's same-commit plan; no corpus edit before it). Lease: zed-cdf01790@m3 epoch 1796885019, expires 2026-12-12T07:00Z; a foreign pushed claim naming client_rust / Batch 482 supersedes on fetch. `.raw/client_rust` REMOVED at this recording commit. NOTHING INVENTED — every quote read at the pin this session.
