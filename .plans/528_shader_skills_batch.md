# Plan 528 — shader-skills batch (Batch 550)
**Status:** LANDED 2026-12-17 in `fb07cb24` (verdict gate AGREE session `d13676fe-d47d-4c6e-b4f6-0f455398cf24` r2). Research: riir-refine `.research/528_shader_skills_distill.md`. Sources: gokayfem/shader-skills @ `6b5b79a6` + gokayfem/glsl-studies @ `fbd8580b`, both MIT.
**Lease closed:** codex-722c6732aedf@m3, 1797488467, expires 2026-12-19T06:21:07Z
**Lease closed:** codex-528-t1@m3, 1797330731, expires 2026-12-17T10:32:11Z
T1.1–T1.3 corpus comparison only, claimed in `4f8c73f1`. No batch allocated.
**Lease closed:** codex-528-t0@m3, 1797328878, was expires 2026-12-17T10:01:18Z. T0 only, claimed in `49ac1c2b`. No batch reserved.
**Lease closed:** codex-map@m3, 1797319526, was expires 2026-12-17T07:25:26Z. T4.1 and T4.2 only. Routed remaining mining to boss@amo (01a27898-3e97).

## Phase 0 — T0 re-verification

- [x] T0.1 Re-clone both repos at the pinned shas into `.raw/`; record any drift vs this verdict (shader-skills is release-tagged and fast-moving — the pin is load-bearing)
- [x] T0.2 Re-verify every quoted line at the pins: glsl-studies prompt.md learnings + host table + pass-sharing + temporal gates + GPU-timer discipline; shader-skills performance-audit CPU table + vegetation-performance + streaming + checker SHADER_RULES + depth_pyramid.rs doc; mark per-row verified/not
- [x] T0.3 Coverage gate BEFORE any authoring: read the unread residue (worlds/dive source main.js + shaders.js, the checker's bundler half, evals/, streaming.md fully) — any new candidate found joins the ranked table with its own grade; nothing lands unread

## Phase 1 — dedup closure (gates the authoring)

- [x] T1.1 S2 narrow re-grep: readback/fence/frames-in-flight vs gpu_23 (wait-before-first-read), gpu_60 (deadline-poll), gpu_146 (boot upload) — record commands + reads; S2 lands ONLY if the readback-ring axis is unowned, else face-or-drop
- [x] T1.2 S6 narrow re-grep: extraction/heapify/tie-order vs entries_120 + the extraction kin — record commands + reads; same gate
- [x] T1.3 S1 non-coverage documented below. T2.2 must cite both `reverse-scan-via-double-flip` (kernel_opt cumsum idiom) and entries_gpu_02 `identical-uniforms-share-single-slot` (uniform write-order exemption) as named non-coverage neighbors

## Phase 2 — authoring

- [x] T2.1 S1 fixture gate FIRST: the Rust fixture reproduces ALL THREE behaviors (backward search per read; last-update-wins replace-in-place; previous-frame preserved) and the rule lands only on OUR validator's ns/iter + alloc numbers — a fixture that only shows HashMap-beats-linear-scan DEMOTES S1 to a face in the same landing
- [x] T2.2 Author S1 (rust_perf, B+ lead, include both T1.3 cross-references) + S3 (shader_perf, B−) + S8 (shader_perf numerics annotations, 1–2 max, sine-hash lead) + S9 adjudication (face-or-rule vs entries_06)
- [x] T2.3 S2 example only in `coalesced-readback-feedback-ring` if the saturation case adds coverage. Author S4/S5 (kernel_opt GPU-host + measurement) + S6/S7 (rust_perf io/layout) — each gated on its Phase-1 dedup closure; S5 face-or-rule vs `exact-pot-hiz-single-dispatch-lds-cascade` decided with both-direction cites
- [x] T2.4 Every fix-shaped row carries its upstream-state line (all rows `UPSTREAM: present-by-construction` — their own landed decisions; outbound-PR lane empty)

## Phase 3 — fixtures + gates

- [x] T3.1 Fixtures `src/domains/rust_perf/fixtures/p528_{motion,refill,pages}.rs` standalone-compiled AND executed at debug AND -O (the gate catches authoring defects pre-entry)
- [x] T3.2 Gates: corpus lib, clippy -D ×3 postures, fmt (bare rustfmt per touched file), pins_manifest --write (counts move), retrieval floors HELD check; score-bench/freeze NOT owed (zero clippy_lints delta — the standing convention)
- [x] T3.3 Count web ONE-LANDING: shader_perf 23→26, kernel_opt 1257→1259, rust_perf 698→701 across AGENTS head, README, .docs/11_domains/{shader_perf,kernel_opt,rust_perf}.md, health_views, router witness, category tables, the G1 census re-emit

## Phase 4 — skill + pointer artifacts (ride the batch landing or land at the verdict commit if Phase 2 slips)

- [x] T4.1 katgpt-rs `2b2229774` (7,219 bytes, YAML and skill size gate passed). Fleet skill `shader-art` (katgpt-rs/.agents/skills/shader-art/SKILL.md): transcribed procedure + checker gate + proof workflow; trigger limited to GLSL/SkSL fragment authoring + checking; WGSL conceptual carry-over only; description one line colon-free; YAML safe_load verified; fleet skill gates (80 KB ceiling) pass
- [x] T4.2 riir-ai `8d7bf4571` fframes-video §Shaders pointer line — separate commit in riir-ai, hash recorded in the queue row
- [x] T4.3 Research note 528 status updated (DISTILLED → MINED at landing); queue row updated with the landing line

## Phase 5 — close

- [x] T5.1 Commit+push by name (never -A); dual_allocation re-run after final rebase before push
- [x] T5.2 Removed isolated build and test directory `/tmp/p528corpus.kv9jHf`. No Plan 528 worktree remains. Free space was 269 GiB.

## T0 source evidence, 2026-12-15

Both upstream HEADs matched Research 528's full Git pins at fetch time. References below use one-based source lines. This review checked source and reported measurements only. It made no local performance measurements and allocated no batch number.

- **glsl-studies** at `fbd8580b87b6b29578f3a4a0f9249128a7de64c9`, `prompt.md` L51–56 and L68 confirm the compact blend bound, runner-up error 219, conservative Voronoi bound, deferred shading, invariant lifetime, signed-domain guards and weave reversal. Research 528's “verbatim” claim is too strong. The source spells out maximum channel error instead of using the label `maxDiff`. L84–88 cover compile polling, separate culling, resolution tiers, bounded frames and staged capture. L90–96 confirm invalidation-based sharing and 1/16 ray count. L100–101 cover history reset and rejection. L108 requires late timer polling, disjoint-sample rejection and separate wall timing.
- **S2 verified with a correction.** `tools/gallery.js` L171–180 gates animation draws on a signaled fence. It does not establish a rotating capture implementation. At shader-skills `6b5b79a60355a65126fede68501b22306bfc43be`, `worlds/dive/source/src/main.js` L373–388, L449–452 and L496–499 use six first-free readback slots. A saturated pool skips timestamps and keeps rendering. “Ring” is descriptive only. L535–551 confirm the 9.8–13.6 ms band, 11.7/ms factor, 0.5–1.7 clamp and staged pixel/distance adjustment.
- **S3 and S4 verified** in the prompt passages above. `skills/shader-art-coding/references/frame-budgets.md` L17–21 independently distinguishes timing domains and invalid queries.
- **S5 verified** in `worlds/landscape-engine/crates/solstice-render/src/gi/depth_pyramid.rs` L1–6. A screen-aligned nearest-depth hierarchy serves traces. Culling uses farthest depth on a power-of-two grid.
- **S8 verified with scope limit.** `skills/shader-art-coding/scripts/glsl_tools.py` L350–354 rejects the listed sine-hash forms and warns on rounding. L365–367 checks literal smoothstep edges separately. It does not prove the order of computed edges.
- **S9 verified** in `worlds/landscape-engine/docs/vegetation-performance.md` L26–28 and L70–72. The two forest comparisons use different scene sizes. The 27.58 MiB at capacity 262,144 excludes pipelines and screen-sized targets. First use pays the allocation cost.
- **S1 verified.** In the landscape engine, `docs/performance-audit.md` L50–55, L62–75 reports six-round median read/move times of 17.1014 → 0.0394 ms for 8,192 objects and 308.5094 → 0.1608 ms for 32,768, with matching checksums. The historical reverse scan is documented there. At the pin, `crates/solstice-render/src/motion.rs` L110–122, L214–215 and L252–269 implement direct lookup, overwrite and previous-transform preservation. A jump intentionally settles the new transform immediately. Include that exception in T2.1.
- **S6 and S7 verified.** The same audit L57–60 and L75–80 reports matching order and header savings of about 32 bytes/page on 64-bit and 16 on wasm32. The larger heap entry precludes a total-memory claim. In `crates/solstice-render/src/streaming/residency.rs` L14–47 both graph directions use flat storage. L172–174 and L469–495 build a heap with smaller page IDs winning equal priorities and bound extraction by remaining fetch capacity.
- **D1 verified as context.** In the landscape engine, `apps/viewer/web/auto-quality.js` L1–21 and L37–44 cover downward-only scaling, high-DPI fallback and skipping loading reports. `docs/streaming.md` L40–43 and L85–89 cover parent-first installation and bounded installs. `docs/vegetation-performance.md` L92 and L99 require isolated timing and alternating order. `frame-budgets.md` L13–24 specifies ABBA. Dive's `shaders.js` L435–437 fades vegetation by distance.

### Coverage and ranking additions

Git blob comparisons passed for 90 shader-skills files and three glsl-studies files, including both MIT licenses. The 76 evaluation files contain 34 distinct blobs. The nine positive and three negative tasks test skill activation, checker traces and output rather than runtime speed (`evals/README.md` L3–12 and the case graders). No paid evaluation was run. Dive's `main.js` L395–447 merges cell runs in near-row order. Its `shaders.js` L685–755 implements reduced-resolution shafts with depth-aware blur and upsampling, a concrete S3 example. The bundler in `glsl_tools.py` L223–329 computes a name closure, retains library order, excludes user definitions and preserves directive and comment boundaries. This is a tooling example with no measured performance claim.

| Candidate | Grade | Evidence and disposition |
|---|---|---|
| S10 — pack pages for locality under bounded lookahead | B−, pending dedup | `streaming.md` L211–241 and L284–291 restrict filling to 12 subsequent sets of the same mesh and round. An alternative searching 256 sets across meshes reached 99% occupancy yet the gate view lacked 1,058 pages instead of 643. Measure missing pages per view alongside occupancy. L243–281 change several variables together, so their total gain cannot be attributed to lookahead. |
| S11 — age cached-view demand by redraws | C+, possible existing eviction-policy example | `streaming.md` L90–105 describes eviction churn when shadows and GI skip redraws. Count redraw opportunities and retain an inactivity escape. Compare against the existing camera-epoch policy before considering a rule. |
| S12 — reuse lower texture mips when promoting a tier | C+, example only | `streaming.md` L108–130 describes GPU copies plus fetching missing levels and rebinding on demotion. L179–209 measures an entire rollout and excludes real networks. No isolated timing supports a separate rule. |

## T1 corpus comparison, 2026-12-15

At `4f8c73f1`, the tracked scope covered 393 entry files. The searches below matched 107, 17 and 17 files respectively. These are discovery counts, not counts of equivalent rules. The evidence below compares the decision and the implementation.

```sh
git grep -ilE 'readback|fence|frames.in.flight|pixel.pack|map_async' 4f8c73f1 -- 'src/domains/*/corpus/entries*.rs'
git grep -ilE 'heapify|binaryheap|bounded extraction|select_nth|partial_sort|priority.queue|tie.order' 4f8c73f1 -- 'src/domains/*/corpus/entries*.rs'
git grep -ilE 'last.write.wins|last.update.wins|pending.index|reverse.scan|previous.frame|overwrite.in.place' 4f8c73f1 -- 'src/domains/*/corpus/entries*.rs'
```

Paths below are relative to `src/domains/<domain>/corpus/`.

### S2 — reuse the existing Rust rule

`rust_perf/entries_156.rs` L564–565, L685–712 and L715–725 already owns the asynchronous readback pool through `coalesced-readback-feedback-ring`. It selects an idle slot and handles completion against a captured epoch. Its example assumes a slot is free. Dive L449–452 and L496–499 adds one useful case for optional telemetry. With all slots busy, keep drawing and omit that sample. A future example must show no overwrite, no wait and no invented measurement. Required capture needs a separate backpressure policy. **Drop the standalone S2 rule.**

The original `kernel_opt` leads cover different decisions. `entries_gpu_23.rs` L26 scopes a kernel dependency wait. `entries_gpu_60.rs` L56 and L74 bound polling and separate cold copies. `entries_gpu_146.rs` L28 bounds boot uploads. For readback, `entries_gpu_02.rs` L401 orders submission, `entries_gpu_03.rs` L352 reuses a growable stage, and `entries_gpu_07.rs` L108 rotates forward outputs until one final sync. None supersedes the Rust pool example.

### S6 — retain for fixture verification

The distinguishing requirement in T0’s `streaming/residency.rs` L469–495 is **successive bounded refills from one pending queue**. Build once from the current demand, prefer higher priority then lower page ID and keep the unissued tail for later refills. `rust_perf/entries_120.rs` L304 covers exact-key lookup and L538 schedules the longest tail tasks first. `entries_141.rs` L205 enforces a minimum drain of one, incorrect for a zero fetch allowance. `entries_161.rs` L409–431 keeps only a fixed sorted prefix. `kernel_opt/entries_gpu_05.rs` L885 partitions once and sorts the retained prefix. None of these preserves a refillable remainder under changing capacity. No matching owner was found in the searched entries.

Before authoring, compare the complete emitted page-ID trace with a full-sort reference across zero capacity, ties crossing the budget, repeated refills, exhausted capacity and a fresh plan replacing old demand. Reject a fixture that tests just one top-k prefix. Measure build and all refills together, including the near-full-drain case.

### S1 — carry two exclusions into T2.2

`kernel_opt/entries_popcorn.rs` L1009–1012, `reverse-scan-via-double-flip`, reverses cumulative arithmetic with flips. The historical motion path searched for the most recent update to one instance. `kernel_opt/entries_gpu_02.rs` L457–458, `identical-uniforms-share-single-slot`, permits sharing because writes are byte-identical. In `motion.rs` L115–122 the replacement can differ in both transform and jump flag. T2.1 must preserve ordinary previous-frame motion and the jump exception before T2.2 can cite these exclusions in an authored entry. No corpus code changed here.

## S1 fixture checkpoint, 2026-12-17

- [x] Lease `efa7c7ed`. The original scalar translation fixture compares every measured read and committed pose at 64, 256 and 1024 instances, plus empty and singleton inputs. Both jump orders, an idle frame and stale slot reuse passed in debug and optimized builds. Clippy passed with defaults and `rust_perf_bench`. Reduced feature tests fixed in `2f803c7f`. Batch 481 passed with rust_perf_bench alone, and batches 409, 443 and 481 passed with kernel_opt both with and without ane.
- [x] Run `p528_pending_motion_admission` exclusively. The cost includes constructing a frame table, two read/write passes and commit. The dense index uses extra scratch space. Require a majority of faster sizes and deterministic allocation rows over three repeats before authoring S1. No corpus count change.

The initial exclusive run failed load preflight. Retry c9398e45 omitted default features and failed compilation before timing. Neither run contributes measurements. Job `01a282d9-3273-76d1-bda6-05c90dccf69b` passed using the original fixture revision with default features, rust_perf_bench and a 90-second cooldown before the unchanged preflight.

## S1 admission and rule draft, 2026-12-17

Exclusive amo job `01a282d9-3273-76d1-bda6-05c90dccf69b` at `f13a91630` passed the release validator with defaults plus `rust_perf_bench`. The validator returns the first timing row for each size and checks allocation counts and bytes across three runs. All three sizes were faster and the allocation comparison passed.

`PROVENANCE: power=AC Power load=1.12 swap=3712.81M canary=skipped powermode=0(auto) ane=ok`

| Instances | Scan → index ns/iteration | Speedup | Allocations | Allocated bytes |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 2888 → 741 | 3.90× | 3 → 4 | 3072 → 2560 |
| 256 | 26051 → 1423 | 18.31× | 4 → 4 | 20480 → 10240 |
| 1024 | 239618 → 3344 | 71.66× | 4 → 4 | 81920 → 40960 |

**T2.2 S1 draft** — `per-instance-pending-index-replaces-reverse-scan`, rust_perf complexity, benchable. UPSTREAM: present-by-construction.

When each read scans a frame's pending writes backwards for the latest update to a dense instance ID, keep a slot index per instance. On the first write append a pending row and store its slot. On later writes replace the whole row, including the jump bit. Read the indexed update or fall back to the committed pose. At commit settle last frame's moving IDs, clear each touched slot and apply its final write. Ordinary motion retains the prior committed position for interpolation. A final jump sets both positions immediately.

Use only for bounded dense IDs when intermediate writes and cross-instance commit order are unobservable. Sparse IDs can make the scratch table excessive. The fixture includes construction, two read/write passes and commit. The baseline also sorts pending writes stably to select the last per ID, so these ratios describe the entire fixture. At 64 instances the index costs one extra allocation even though total bytes fall. This does not establish renderer frame times.

`reverse-scan-via-double-flip` concerns cumulative arithmetic and `identical-uniforms-share-single-slot` concerns equivalent uniform values. Neither preserves last-write motion history. Registered in `entries_183` with the refill and page layout rules.

## Batch 550 validation, 2026-12-17

Commit `fb07cb24` adds eight rules. S2 expands the existing readback ring
example with saturation handling. S9 expands the pool example with lazy
allocation. Neither example adds a rule. S10–S12 remain research candidates.

Exclusive amo job `01a282e0-2ae6-7323-9f57-5f4cfeba4d36` ran the S6 fixture
from `7d3541a8` with rustc -O. Each trial included construction and four
refills over 4,096 pages. Values are medians of 12 trial means over 64
iterations with alternating order.

`PROVENANCE: power=AC Power load=4.53 swap=3712.81M canary=skipped powermode=0(auto) ane=ok`

| Requests | Sort ns | Heap ns |
| --- | ---: | ---: |
| 8, 0, 8, 16 | 30121 | 7466 |
| 1024, 1024, 1024, 1023 | 34876 | 84281 |

Prefer the heap for small partial drains. Sorting won near full drain.
These endpoints do not establish a crossover.

The combined domain, health and retrieval run passed 3,567 tests with
24 ignored. All eight modified self-examples ranked first in domain.
Separately, the 238 labeled cases had zero skips and top-1/3/5 recall
of 89.5%, 94.1% and 95.8% with unchanged floors. Kernel G1 reported
362 green, 897 parse-only (including both additions) and zero failures.
Clippy passed with warnings denied in default, reduced and expanded
configurations. Formatting and the compiled manifest readback passed.

The earlier expanded suite passed 4,922 tests with 32 ignored and two
failures. Both passed on targeted rerun after adding the S1 benchmark
grade and allowing the temporary Git fixture to access signing. The full
suite was not repeated after those corrections.
