# 289 — Can BytePatch recover missed Rust rule matches?
**Status:** TRIGGER-GATED (status synced 2026-12-21 to the holder's 2026-12-20 record) — T1 reopens only on independent projects with actionable misses beyond the updated proposer at ranks 1 and 5; T2–T4 gated on that evidence; T5 interim write-back done (katgpt-rs `743aadc04`) · deterministic hex fix shipped in 0.6.1 · research results recorded in katgpt-rs `743aadc04` · insufficient independent support for training · no ranking promotion
**Lease closed:** codex-byte289@m3, 1797670342, was expires 2026-12-21T08:52:22+00:00 — folded 2026-12-21 ~12:5xZ by the riir-ai housekeeping sweep (claude@amo): lease expired with no 289 activity since `f541291e` (34 h); the holder's own 2026-12-20 row discharged T5's interim write-back (katgpt-rs `743aadc04`) and gated T1 reopening on independent-project evidence, so nothing under the lease was pending.

Adapt the conditional classifier idea from [riir-rethink Issue 073](../../riir-rethink/.issues/073_bytepatch_esc_veto.md) to [Research 710](../../katgpt-rs/.research/710_Pixel_RGB_Chained_Head_Fusion.md). Can raw bytes identify applicable clippy_lints and rust_perf rules beyond the existing matcher at a fixed review budget? The verb checkpoint and RGB kernel timings provide no evidence of code recall or speed.

- [ ] T1 Freeze the [matcher](../src/draft/latent_matcher.rs) and independently label real spans. Separate rules absent from retrieval, rules ranked too low and structural rejections. Count verified opportunities in each group before training. Stop if support is inadequate.
- [ ] T2 Hold out repositories and template families before augmentation. Keep clones, renamed variants and fixed counterparts together. Include already optimized near matches and unrelated code. Pin splits, candidate budget, minimum support, false-positive and latency limits before fitting.
- [ ] T3 Compare incumbent, character n-grams, identifier-normalized AST fingerprints, bytes alone and conditional recovery. Train separately on GPU in riir-train and score offline with riir-infer-bytepatch. Use only observable misses or validation-calibrated ambiguity at dispatch. Predict rule family or clean, abstain on ties, weak evidence or artifact mismatch. Bind BLAKE3 pins to corpus, matcher, encoding and checkpoint. Preserve incumbent hits and all structural, proposer and compile checks.
- [ ] T4 Apply the mandatory miss-reduction gate below. Report paired outcomes by family on held-out code. Count new verified sites per million lines separately from rank improvements, lost hits, recall@5, top-1 precision, clean false positives, compile and semantic test results, full scan latency and peak memory. Require incremental verified discoveries over the best qualifying simple control within budget and no lost verified hits. A tie favors the simpler method. No automatic edits or serving dependency here.
- [ ] T5 Before removing this issue, commit and push the result to Research 710 in katgpt-rs, including negative or inconclusive outcomes. Replace the live issue link with durable benchmark and commit references, measured deltas, limitations and verdict. Verify the write-back on origin/develop and cite its hash in the riir-refine closure commit. Also refresh the public surfaces in the same pass: `.docs/13_bytepatch/bytepatch_rule_recovery.md` (the dated standing section) and, on a verdict, the refine.riir.ai `#bytepatch` copy (riir-dapps `src/bytepatch_flow.rs` "Where it stands" — words only, no typed numbers).

## T1 coverage census at d2322b767 (2026-12-17)

The historical 20 labels in `.benchmarks/data/049_t01/spans.jsonl` are stale
for this matcher. Intersect each row’s recorded `lints` set with the 122
distinct literal `lint_name` fields inside `build_seed_corpus` in
`src/domains/clippy_lints/corpus.rs`. Keep a row once per nonempty intersection.
Of 2,128 rows, 1,066 qualify across six repositories (1,063 distinct
`code_blake3` values). Of those, 1,046 have a null historical label and 187
have multiple eligible lints. Retain all eligible labels for replay and group
duplicate hashes before splitting. Report doc_markdown separately (518 rows).

This measures vocabulary coverage only. It does not establish proposability,
ranking, structural acceptance or rust_perf support.

## T1 Clippy pool replay · 2026-12-17

Amo job `01a28330-5fa0-7d80-a319-7cade73e66e1` passed one temporary
integration test at `01266e791` (same code and data as `23580d871`).
Default features plus `latent_retrieval`, debug profile. Use the eligible
rows above. Call `LatentMatcher::from_enabled_domains()` once per run and
`pool_and_ranked(DomainId::Clippy, code)` once per span. Match any eligible
lint by exact rule ID. Count the first matching rank in the structural rerank
of the retained pool (depth 37). Mixed rows containing doc_markdown join its group.

| Label set | Spans | Absent | First | 2–5 | Below 5 | Present without structural confirmation |
|---|---:|---:|---:|---:|---:|---:|
| Excludes doc_markdown | 548 | 198 | 75 | 79 | 196 | 308 |
| Includes doc_markdown | 518 | 101 | 200 | 96 | 121 | 210 |
| Total | 1066 | 299 | 275 | 175 | 317 | 518 |

The last column overlaps the rank buckets. Recall@5 was 450/1066 (42.2%).
Of 616 top-five misses, 317 already had a candidate and 299 had none in the
retained pool. Only the latter group tests additional retrieval coverage.
The pool follows active exclusions. Absence alone does not locate the cause.

## T1 direct structural audit · 2026-12-17

Amo job `01a2833e-f046-7be0-9b38-9d9dd791a3ff` at the same pin reproduced
both rank rows exactly. For each eligible row, parse the original span with
`syn::parse_file` and probe every gold rule with `mark_instantiation_with_file`
in Structural mode. Check equality with each overlapping ranked flag (591
rule comparisons passed). For silent spans, test All mode diagnostically.
Classify once per span in this order after a successful parse.

| Missing from pool | Structural | All only | Eligible but silent | No eligible rule, silent | Parse failed | Total |
|---|---:|---:|---:|---:|---:|---:|
| Excludes doc_markdown | 51 | 2 | 35 | 52 | 58 | 198 |
| Includes doc_markdown | 68 | 0 | 0 | 0 | 33 | 101 |
| Total | 119 | 2 | 35 | 52 | 91 | 299 |

The 119 spans have 119 distinct code hashes. Their 123 firing rule/span
pairs include 68 doc_markdown, 38 use_self, 7 unreadable_literal, 4
items_after_statements, 2 match_same_arms, 2 uninlined_format_args,
1 map_unwrap_or and 1 match_bool. The first two account for 106/123 pairs.
Run targeted deterministic probes as a simple control before any training.

Of the 767 rows with a gold candidate, 249 had a confirmed gold rule in
the pool. Probing every label confirmed 294 rows, exposing 45 additional
multi-label rows where the pool held a different, unconfirmed gold rule.
Keep these separate from the 119 complete misses.

Correction to the preliminary source census (862). Splitting at the first
`];` stopped inside a comment. Reading through the declaration terminator
on its own line yields 100 FIXABLE_LINTS names and 874/1066 spans with an
eligible label before parsing. Eligibility alone is insufficient.

**Decision.** 119/299 (39.8%) are candidates for recovery by the existing
structural path. Probing with gold labels is an oracle diagnostic. It does
not demonstrate retrieval gain, compile success or semantic correctness.
Keep the 91 parse failures separate for source-context replay. Do not widen
admission to All. Independent verification, rust_perf labels and held-out
comparisons remain open. No training or promotion on these counts alone.

## Two-rule control · exploratory replay · 2026-12-17

Amo job `01a28342-1147-7e42-8fde-cda3dea0a884` reproduced T1 at
`01266e791`. With an empty exclusion set, probe only missing doc_markdown
and use_self, in that order, using Structural mode on the span. Insert
each firing rule after the existing structurally confirmed prefix if
space remains within the ranked list, dropping the final entry. Never
grow the list. No gold labels enter the decision.

| Depth | Original misses | Rescued without doc label | Rescued with doc label | Lost hits | Remaining misses | Relative reduction |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 791 | 34 | 94 | 0 | 663 | 16.2% |
| 3 | 705 | 36 | 100 | 0 | 569 | 19.3% |
| 5 | 616 | 36 | 96 | 0 | 484 | 21.4% |
| Pool | 299 | 34 | 68 | 0 | 197 | 34.1% |

Top-five hits rose from 450 to 582 of 1,066. The 154 insertions (39 and
115 by group) are not a verified recovery count. Results at different
depths overlap. A hit means any labeled rule was present, so zero lost
span hits cannot certify preservation of every rule or absence of false
positives. These rows informed rule selection. They cannot pass T4.

### Independent pilot

Freeze the same ordering and budget on riir-builder `7207d513` and
riir-ledger `f13958fd` (amo job `01a28392-3154-7f21-9f36-17bc3054a29c`).
Use Plan 049's in-context Clippy scanner and AST chunk bounds. Exclude
exact BLAKE3 duplicates of T1 and between pilot spans. Include spans
with no Clippy events. Report every inserted rule without matching
in-context evidence separately. A silent Clippy run on a span does
not establish semantic cleanliness. Two repositories alone do not
establish the independent source-group confidence bound.

**Independent pilot result, 2026-12-17.** The pinned amo test passed.
Of 158 deduplicated spans, 27 had an in-vocabulary Clippy finding, 122
had no attributed Clippy event and nine had only out-of-vocabulary events.
Compute the miss rates on the 27 positives. Each cell shows misses before
and after the control. Lost span hits were zero at every depth on both repos.

| Depth | riir-builder (22) | riir-ledger (5) | Combined (27) | Relative miss reduction |
|---|---:|---:|---:|---:|
| 1 | 15 → 6 | 4 → 4 | 19 → 10 | 47.4% |
| 3 | 13 → 5 | 2 → 2 | 15 → 7 | 53.3% |
| 5 | 13 → 5 | 2 → 2 | 15 → 7 | 53.3% |
| Pool | 7 → 3 | 2 → 2 | 9 → 5 | 44.4% |

All 12 insertions came from riir-builder and matched a Clippy label in
the same span. No insertion occurred on the 77 builder or 45 ledger spans
without attributed findings. This checks rule identity at span granularity.
It does not establish edit location, compilation or semantic safety.

**GOAT inconclusive.** All rescues came from one source. Resampling two
repositories with replacement gives four equally likely ordered pairs.
The ledger-only pair has zero gain at both depths, so the one-sided 95%
percentile lower bound is zero. The strict positive bound fails. Keep
the two rules frozen as a comparator. Require fresh independent source
groups, clean paired controls and cost measurements before promotion.
This pilot evaluated no BytePatch weights.

### Frozen expansion · amo job 01a28394-f9d5-7552-beee-c5cf48c20f1a

Replay the two pilot repos first for parity and BLAKE3 deduplication.
Score the fresh cohort separately, in order, at riir-refine `01266e791`.
The new sources are riir-reflexer `c6baf05c`, riir-grams `d1344162`,
riir-shader `57adc899`, riir-kat `39889775` and riir-auth `adbae9c3`.
Keep the two rules, order, structural checks and candidate depth fixed.
Report lost individual gold rules at each depth as well as lost span hits.
Flag unmatched insertions for review. An incomplete scan or empty positive
or no-event group cannot count as success. Preserve each failed row.

For the five fresh sources, enumerate all 5^5 ordered repository bootstrap
samples with replacement. Recompute paired net rescues divided by sampled
positive spans. Require the lower fifth percentile above zero at both
depths. This diagnostic cannot certify edits, latency or BytePatch.

### Five fresh repositories · fixed-depth control result

The frozen expansion passed its execution checks. Exclude the pilot from
the following totals. The 1,884 spans include 153 positives, 1,534 without
attributed findings and 197 with only out-of-vocabulary findings.

| Repo | Positive | Top-one misses | Top-five misses | Insertions | Unconfirmed | Displaced gold rules |
|---|---:|---:|---:|---:|---:|---|
| riir-reflexer | 19 | 14 → 12 | 9 → 8 | 2 | 0 | 1 at depth 3 |
| riir-grams | 4 | 3 → 2 | 3 → 2 | 1 | 0 | 0 |
| riir-shader | 92 | 60 → 51 | 46 → 38 | 13 | 0 | 1 at depth 1 |
| riir-kat | 37 | 24 → 17 | 21 → 14 | 7 | 0 | 0 |
| riir-auth | 1 | 1 → 1 | 0 → 0 | 5 | 5 | 1 at depth 3 |

| Depth | Before | Rescued | Lost span hits | After | Relative miss reduction | 95% lower bound on hit-rate gain |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 102 | 19 | 0 | 83 | 18.6% | 9.87 pp |
| 3 | 87 | 17 | 1 | 71 | 18.4% | 5.26 pp |
| 5 | 79 | 17 | 0 | 62 | 21.5% | 7.69 pp |
| Pool | 41 | 13 | 0 | 28 | 31.7% | 4.55 pp |

The lower bound is ordered value 157 of 3,125 (one-based). Each draw
weights by positive spans. These are percentage points of recall, distinct
from the relative change in misses. Only five source groups were observed.

**Decision.** The two-rule control clears the numeric miss-reduction test
against the incumbent. Refuse promotion. A valid top-one label in riir-shader
was displaced by another valid label. An any-label hit hid this loss.
In riir-auth the sole positive lost its top-three hit. Retain these cases
as regressions. No BytePatch arm ran.

All five unconfirmed insertions were doc_markdown in riir-auth at
`adbae9c3`, spanning src/ban.rs lines 513 and 636, src/bridge.rs line 771,
src/se_account.rs line 308 and src/session.rs line 76 (chunk starts).
Three were on spans without findings. src/lib.rs line 31 allows this lint
crate-wide. The default build also excludes bridge and se_account. The
scanner cannot adjudicate those insertions as semantic false positives or
certify them clean. Keep the original counts. A follow-up must distinguish
enabled lint coverage from suppressed or unbuilt code and report individual
label displacement alongside span hits. These sources are now diagnostic.

### Policy and rank preservation diagnostic · amo 01a2839a-4c67-7313-8838-5e44248fc587

Replay all seven repositories at the expansion pins with the same label
and deduplication protocol. Keep the previous result as the baseline.
Use `LevelResolver::levels_for` on the entire file, prepending the scan’s
pedantic and nursery warning defaults before the resolved directives.
Skip on file parse failure or a disabled lint. For each missing structural
match in the frozen order, replace only the first unconfirmed rule that
`probeable` admits. Abstain if none exists. Never shift the remaining list.
Assert unchanged depth and unchanged rank and identity for every confirmed
or structurally unsupported incumbent. Gold labels participate only in scoring.

Count skipped candidates by parse failure, policy and no replaceable slot.
Report individual lost rules and span hits at depths 1, 3, 5 and pool.
An unconfirmed probe can still be correct. Any displaced gold rule needs
review. The resolver does not prove build reachability or item-level policy.
These are reused regression sources, so even a clean result requires a fresh
holdout and semantic and cost checks before promotion.

**Result — reject fixed-slot replacement as tested.** All seven sources
replayed. The resolver blocked the five riir-auth insertions. All 35
remaining additions had an in-span label. No span lost its last matching
rule, but two individual gold rules were lost at every measured depth.

| Cohort | Positive | Top-one misses | Top-three | Top-five | Pool |
|---|---:|---:|---:|---:|---:|
| Original pilot | 27 | 19 → 11 | 15 → 7 | 15 → 7 | 9 → 5 |
| Five expansion repos | 153 | 102 → 85 | 87 → 70 | 79 → 62 | 41 → 28 |
| Combined regression | 180 | 121 → 96 | 102 → 77 | 94 → 69 | 50 → 33 |

The earlier expansion's shader, reflexer and auth displacements disappeared.
Top-one rescues on riir-kat fell from seven to five. The full log exposed
two replacements on riir-builder `7207d513`, crates/planner-lib/src/manifest.rs
chunks starting at 109 and 145. Both public load methods return Result.
At rank one use_self replaced missing_errors_doc. Both labels were valid.
The doc_sections proposer walks top-level Item::Fn only. It skips these
impl methods, so its silence cannot justify eviction.

**Follow-up regression** — amo `01a2839e-0a7d-7f81-9b7f-a4e3ea6e6e55`.
Preserve both missing_errors_doc and missing_panics_doc in place because
they share that restricted visitor. Require the two rank-one witnesses to
execute and retain their original rule. Fail on any displaced gold rule
at any measured depth or any unmatched addition. No serving change.

**Protected regression passed.** Both builder witnesses retained
missing_errors_doc at rank one. Across the seven reused sources, 35
insertions matched labels, five were suppressed by policy, and no
individual gold rule or span hit was lost at any measured depth.
No insertion occurred on a span without attributed Clippy findings.

| Depth | Incumbent misses | Fixed slot | Protected | Protected reduction |
|---|---:|---:|---:|---:|
| 1 | 121 | 96 | 97 | 19.8% |
| 3 | 102 | 77 | 77 | 24.5% |
| 5 | 94 | 69 | 69 | 26.6% |
| Pool | 50 | 33 | 33 | 34.0% |

One fewer top-one rescue in riir-kat is the only aggregate recovery cost.
These 180 positive spans were reused during development. The earlier
expansion confidence bounds do not transfer to this variant.

### Frozen protected holdout

Keep the protected decision unchanged. Replay the builder witnesses
for parity, exclude all seven prior sources and T1 by exact span hash,
then measure riir-reflex `fb27ead9`, riir-instinct `b68b6d27`, riir-rethink
`54281803`, riir-refab `6fc1a18f` and riir-reframe `5a8efdf0` in this order.
Use the same five-source bootstrap and support checks. Fail on any
individual rule loss or unconfirmed insertion. Report the first three
repos as related sources in a sensitivity check, collapsing them to one
group. Do not use this diagnostic to claim semantic or cost parity.

**Frozen holdout failed** (amo `01a283a1-e55d-79d2-b76c-2e0dac58839e`,
exit 101). All five scans completed. The final assertion rejected 11
unconfirmed additions on ten distinct chunks, each with no attributed
findings. The generic failure text included these under incomplete repos.
No individual gold rule or span hit was lost at any measured depth.

| Source | Spans | Positive | Added | Unconfirmed |
|---|---:|---:|---:|---:|
| riir-reflex | 893 | 102 | 19 | 0 |
| riir-instinct | 448 | 48 | 7 | 2 |
| riir-rethink | 529 | 21 | 8 | 7 |
| riir-refab | 452 | 80 | 10 | 0 |
| riir-reframe | 1466 | 147 | 17 | 2 |
| Total | 3788 | 398 | 61 | 11 |

| Depth | Misses before | After | Reduction | 5-source LB95 | 3-group LB95 |
|---|---:|---:|---:|---:|---:|
| 1 | 280 | 245 | 12.5% | 6.42 pp | 8.02 pp |
| 3 | 241 | 204 | 15.4% | 7.93 pp | 8.56 pp |
| 5 | 220 | 184 | 16.4% | 7.93 pp | 8.56 pp |
| Pool | 101 | 76 | 24.8% | 4.20 pp | 5.08 pp |

Bounds use the empirical fifth percentile of paired recall gains across
3,125 and 27 ordered resamples respectively. The sensitivity check pools
the first three sources. Neither positive bound overrides the failed guard.

All unmatched paths have feature gates at the source pins. In riir-instinct,
tetris_blend.rs and tetris_lane.rs require tetris. In riir-rethink,
decstat_verify.rs requires decstat. The judge example esc_sthiti_judge_cell,
esc_audit.rs, esc_utility.rs and escalating_backend.rs require serve-encoder.
The esc_utility.rs chunk at line 113 accounted for both rules. In riir-reframe,
scene.rs and scene_nn.rs require scene_gs. Feature declarations alone cannot
prove what Cargo compiled. Do not report these as confirmed false positives.

**Coverage regression** (amo `01a283a6-6405-7aa0-a956-5d412147b294`).
Keep all spans and existing labels. Use a fresh target per repo and check
rustc dep-info for source membership before accepting an insertion. Fail on
empty coverage or a labeled span outside coverage. File membership does
not prove item reachability. The five sources are now diagnostic only.

**Coverage regression failed** (exit 101). The debug/deps-only scan
missed 60 spans with Clippy events, including the builder parity row.
It blocked 12 insertions across the fresh cohort, including a confirmed
doc_markdown rescue in riir-rethink at examples/instinct_teacher_ft.rs
(chunk start 344). Zero unmatched insertions is therefore inconclusive.
These are coverage errors in the temporary audit. No product change.

**Paired replay** (amo `01a283aa-fdcb-73e3-8177-2e34f4d296b8`).
Compare debug/deps alone with its union with debug/examples from the
same clean per-repository Clippy build. Require the original blind
counts to reproduce and every labeled span to have coverage. Preserve
the existing two builder witnesses, zero-loss and zero-unconfirmed
checks. The expected counts below are assertions, not measured results.

| Repo | Original blind | Eligible positives | Expected blocked | Expected added |
|---|---:|---:|---:|---:|
| riir-builder (parity) | 1 | 22 | 0 | 12 |
| riir-reflex | 9 | 102 | 0 | 19 |
| riir-instinct | 21 | 48 | 2 | 5 |
| riir-rethink | 29 | 21 | 7 | 1 |
| riir-refab | 0 | 80 | 0 | 10 |
| riir-reframe | 0 | 147 | 2 | 15 |

**Paired replay passed** (2026-12-17, exit 0, one test). All six rows
matched the preregistered counts. Adding debug/examples to debug/deps
restored coverage for 59 labeled spans across the five sources and one
builder parity span. Zero labeled spans remained outside the file set.
The confirmed doc_markdown suggestion in instinct_teacher_ft.rs at chunk
344 returned. Both builder documentation witnesses passed.

On the five sources alone, 1,171 of 3,788 spans lacked file coverage.
Keep them in the scan denominator and abstain on additions there.
The 11 blocked additions exactly matched the original unconfirmed set
on ten chunks. All 50 retained additions had a matching in-span Clippy
label. No individual labeled rule or span hit was lost at depths 1, 3,
5 or pool. On 398 positives, misses remained 280 → 245, 241 → 204,
220 → 184 and 101 → 76 respectively. Exclude builder from these totals.

**Decision.** Keep coverage-aware recovery as an offline comparator.
The paired test verifies the audit repair on reused sources. File-level
dep-info cannot establish item-level reachability, label alignment to a
specific edit, or semantic safety. The frozen holdout failure stands.
Fresh validation, the rust_perf arm, clean controls, costs and the
BytePatch comparison remain open.

### Frozen coverage-aware validation · 2026-12-17

At riir-refine `01266e791`, retain the protected in-place control,
LevelResolver, structural probes, and fresh per-repository Clippy
debug/deps plus debug/examples file membership. Abstain on additions
outside coverage. No target labels enter the decision. Keep builder
as a parity check only. Deduplicate against Plan 049 and all 12 prior
repositories by exact span BLAKE3, then deduplicate within the new
cohort in the listed order.

- [x] Score riir-deployer `8438e959`, riir-dao `da7a4b75`, riir-react
  `c5c40e0b`, riir-music `16d26054` and seal-std `40e06818` separately.
  No replacement sources. Require successful scans, positive and no-event
  support per repo, zero blind labeled spans, zero unmatched additions,
  and zero individual gold losses at 1, 3, 5 and pool.
- [x] Require fewer misses at 1 and 5 with positive one-sided 95% lower
  bounds on paired hit-rate gains over all 3,125 ordered repository
  resamples. Count rescues and losses separately. A failed coverage or
  support check leaves the cohort inconclusive. Preserve adverse evidence.
  This test covers suggestion quality only.

**Failed** (amo `01a283b2-65dd-7283-b784-09b8fd55c684`, exit 101).
The five scans completed with zero blind labels. Among 3,434 spans, 399
had eligible findings. Of 49 additions, 48 had matching labels. All
depths retained at least one gold label on every previously successful
span, hiding one individual rule loss at all four depths.

| Depth | Misses before | After | Reduction | Recall gain LB95 |
|---|---:|---:|---:|---:|
| 1 | 261 | 224 | 14.2% | +1.99 pp |
| 3 | 217 | 172 | 20.7% | +3.98 pp |
| 5 | 199 | 154 | 22.6% | +3.98 pp |
| Pool | 84 | 45 | 46.4% | +1.99 pp |

Reproduce the fifth percentiles with positive counts [79,14,54,15,237]
and rescues [2,0,5,0,30], [4,0,6,0,35], [4,0,6,0,35], [2,0,5,0,32]
in frozen repo order. Divide sampled total rescues by sampled positives
and take the 157th ordered value. seal-std contributed 35/45 top-five
rescues. Positive recall bounds do not override either safety failure.

- riir-dao crates/riir-dao/src/advisory.rs chunk 1351 received an
  unconfirmed doc_markdown addition. The file compiled but the inline
  live module requires advisory_transport, disabled by default.
- seal-std crates/seal-combat/src/slot.rs chunk 24 lost rank-one
  match_same_arms to use_self. Pair::players returns (true, false) in
  nonadjacent arms. The proposer only merges adjacent matching arms.
  Proposer silence again failed as evidence that eviction was safe.

**Diagnostic replay** (amo `01a283b5-fd93-7ae1-805c-bdb860152048`).
Abstain on spans overlapping items containing cfg or cfg_attr, including
enclosing items. Preserve match-family candidates when the span contains
the text match. Require both new witnesses and both builder witnesses,
and report lost recovery from conservative abstention. The builder
insertion count can now vary. Keep the blind-label and individual loss
checks unchanged. These sources are now regression cases only.

**Item and match regression passed** (2026-12-17, amo
`01a283b5-fd93-7ae1-805c-bdb860152048`, exit 0). The DAO item and
seal-std rule witnesses executed, as did both builder witnesses. The five
reused repositories had 399 positives. Builder is excluded from all
counts below. All 45 additions matched in-span Clippy labels. No individual
gold rule or span hit was lost at any measured depth. No labeled span
fell outside compiler coverage.

| Depth | Original misses | Failed variant misses | Stricter misses | Reduction vs original | Rescue count vs failed variant |
|---|---:|---:|---:|---:|---:|
| 1 | 261 | 224 | 241 | 7.7% | 20/37 |
| 3 | 217 | 172 | 176 | 18.9% | 41/45 |
| 5 | 199 | 154 | 157 | 21.1% | 42/45 |
| Pool | 84 | 45 | 47 | 44.0% | 37/39 |

Top-one rescues fell by 17, including 13 in seal-std. Top-five rescues
fell by three. Ratios compare aggregate rescue counts. The run did not
track cross-variant rescue identities. The item guard skipped four
additions, two in riir-deployer and one each in riir-dao and seal-std.
The two guards changed together, so this comparison cannot isolate their
individual effects. The match guard uses a substring and can overprotect.

**Decision.** Keep the stricter version as a diagnostic comparator.
The failed frozen validation remains on record. This regression used
those failures to design its guards and cannot establish generalization.
No automatic edits, production promotion or BytePatch gain follow from it.

### Paired guard attribution · amo 01a283ba-0f23-7722-9d20-ba21f67a2113

Hold the five-source matcher, coverage, policy, candidate order and
documentation protections fixed. Compare neither new guard, item only,
match only and both on each span before advancing. Exclude builder from
attribution. Keep its parity checks. Require both endpoint rescue vectors
(37/45/45/39 and 20/41/42/37), displaced-label counts and unmatched
additions to reproduce. Record the four-arm rescue membership of each
span at each depth (bits 1, 2, 4 and 8 in arm order). For top-one
rescues removed by the joint guard, group by repo, incumbent rule and
membership. Separate shared losses from losses unique to one guard.
Report safety failures for each arm alongside recovery. This is a
diagnostic on reused examples. Do not tune on these rows and call them
independent validation.

**Attribution passed** (2026-12-17). Both endpoint vectors and safety
failures reproduced. The same 399 positive spans were scored in each arm.

| Guards | Rescues at 1 / 3 / 5 / pool | Gold rules lost at each depth | Unconfirmed additions |
|---|---|---:|---:|
| Neither | 37 / 45 / 45 / 39 | 1 | 1 |
| Conditional items | 35 / 42 / 42 / 37 | 1 | 0 |
| Match family | 22 / 44 / 45 / 39 | 0 | 1 |
| Both | 20 / 41 / 42 / 37 | 0 | 0 |

The match guard alone removed 15 of 17 top-one rescues (88.2%, mask 3).
All 15 protected match_same_arms, 12 in seal-std and three in riir-react.
The item guard alone removed two (mask 5), byte_char_slices in riir-deployer
and assign_op_pattern in seal-std. Twenty survived all arms (mask 15).
No shared or interaction-only losses occurred. At depth three, match cost
one rescue and item cost three. At five and pool, only item cost rescues
(three and two). Each guard prevented a different observed failure.

**Paired AST diagnostic** (amo `01a283bd-244e-76c0-a17a-d8982cd979ff`).
Keep item protection and all other rule guards fixed. For match_same_arms,
test a syntax-tree guard over all arm pairs within each match, including
nonadjacent pairs. Protect equal bodies, opaque macros and parse failures.
Require the broad guard to reproduce all four rescue counts and retain
the original safety witnesses. Count gains and losses by span against
the broad arm. Structural inequality cannot prove typed inequality.
This is a regression diagnostic only.

**Paired result — pass, 2026-12-17.** On the same 399 positives the
narrow guard kept every broad-arm rescue at each measured depth.
Builder was a separate witness check. The table counts paired outcomes
only among incumbent misses. Relative reductions use the incumbent.

| Depth | Original misses | Broad misses | AST misses | AST only rescues | Broad only rescues | Both rescued | AST reduction |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 261 | 241 | 227 | 14 | 0 | 20 | 13.0% |
| 3 | 217 | 176 | 175 | 1 | 0 | 41 | 19.4% |
| 5 | 199 | 157 | 157 | 0 | 0 | 42 | 21.1% |
| Pool | 84 | 47 | 47 | 0 | 0 | 37 | 44.0% |

The AST check raised top-one rescues from 20 to 34, gaining 12 in
seal-std and two in riir-react. That closes 14 of the 15 count gap
to the item-only arm (35). It also gained one top-three rescue.
All 45 additions had matching labels. No individual gold rule was lost
at any measured depth. Both builder cases, the conditional DAO module
and the nonadjacent seal-std arms passed. The diagnostic also checked
equal nonadjacent bodies, distinct literals, parse failure and a macro.

Prefer the AST variant for further offline comparisons. This cohort
informed the guard design. Neither independent generalization nor
semantic safety follows from this replay. No cost claim or promotion.

### Frozen AST transfer and cost protocol · 2026-12-17

Freeze the paired AST diagnostic from `2e318d1ae` at matcher `01266e791`.
Keep the two rules, policy order, conditional-item abstention, structural
checks, file coverage and all protected positions unchanged. The previous
five-source replay is parity only. Exclude prior hashes before scoring
riir-viewbridge `439a07f3`, riir-repack `4bca5fd8` and riir-llm `67c7c6d0`
in that order. Repack depends on earlier builder and deployer sources.
Report it separately. No replacement or pooling with development rows.

- [ ] Require positive and no-event spans per source, zero blind labels,
  unmatched additions or lost gold rules at every depth. Enumerate 27
  ordered repository draws with replacement. Require strictly positive
  fifth-percentile paired hit-rate gains at one and five. Report the
  comparison with the broad guard too. Three sources give limited evidence.
- [ ] Measure release scan overhead on the five prior regression sources
  in an exclusive quiet lane. Alternate order over ten paired full passes
  after warming each arm. Use the same files and chunk limits, including
  source reads, chunking and ranking. Include policy and syntax work only
  on the candidate. Keep matcher construction and the shared prior Clippy
  scan and dep-info index outside the clock. Report absolute times, paired
  median ratio and pass counts. Reject above 1.10× as a provisional
  offline budget. This cannot certify cold end-to-end time or peak memory.

### Frozen transfer result · amo d5c50b60 · protocol 7205b45d3

**Withhold promotion.** The run exited 101. All three sources had positive
and no-event spans. Three labeled spans lacked compilation evidence.

| Source | Positive / no event | Blind | Top-one misses | Top-five misses |
|---|---:|---:|---:|---:|
| riir-viewbridge | 4 / 106 | 2 | 4 → 4 | 3 → 3 |
| riir-repack | 6 / 42 | 1 | 3 → 2 | 3 → 2 |
| riir-llm | 1 / 5 | 0 | 1 → 1 | 0 → 0 |

Both guards recovered the same repack span at every depth with zero
unmatched additions and zero observed displaced gold rules. Descriptively,
top-one misses fell 8 → 7, top-three and top-five 6 → 5, pool 3 → 2.
Eight of 27 ordered draws omit repack, so both fifth percentiles are zero.
Excluding repack leaves zero rescues on five positives. No AST advantage
or BytePatch result follows.

- [x] Replay as regression only. Include immediate Cargo debug/build
  subdirectories in the dep-info walk alongside deps and examples. Require
  coverage of crates/riir-viewbridge-core/build.rs lines 38 and 101 and
  crates/repack/build.rs line 9. Retain the original failure and all gates.

**Regression be26ac22 passed.** Build-script dep-info restored the two
remaining viewbridge labels and one repack label. Blind labels fell from
three to zero. The 21 excluded viewbridge spans remain unverified. Neither
the five-source parity counts nor the three-source paired counts changed.
Both guards still rescue only the same repack span. The gain gate remains
unmet. The fix applies to the offline probe only.

The first release attempt (2b9fb986) failed preflight at load 7.85
against the 6.0 ceiling. Exclude it from the timing comparison.

### Cost experiment · Claude verdict b3fa3010-98af-43b2-8bf6-0f7cc9ddd458 · 2026-12-17

**DO test lazy guard evaluation first.** Claude reviewed a generic design
question without source or timings. The actual eager comparator calls
needs_guard once per chunk containing match_same_arms. Delay that call
until an eligible insertion reaches a replaceable match_same_arms slot.
Cache the answer only within that chunk. Preserve every protection,
candidate order and policy check. Keep file parsing and probe work fixed.

- [x] Release replay ff690ad6 matched every eligible insertion slot,
  including abstentions, across 3,548 spans and 45 additions. Guard calls
  fell from 2,189 to 20 (2,169 avoided, 99.09%). The earlier debug run
  0c7316f3 stopped before comparison. This measures calls only.
- [x] Amo 214d05a9 reported output parity across 3,548 spans. Eager and
  lazy produced identical ordered rule IDs, score bits and instantiation
  flags with 45 additions each. Zed triggered a contamination alert.
  Exclude timing from the cost gate. Repeat on amo b15e1294.
- [ ] If calls fall, compare eager and lazy release scans against the same
  incumbent under isolation. Require improvement over eager and retain
  the 1.10× ceiling against incumbent. Fewer calls alone cannot pass.
  Keep the original frozen benchmark separate.

**Diagnostic only.** Amo b9e20ab3 completed ten pairs on 3,548 spans
with 45 additions. Zed triggered the runner contamination alert. Exclude
all pairs from the frozen cost verdict even though preflight passed.
The timing pass includes duplicate spans, unlike the 3,434-span audit.

- [ ] Separate three-arm experiment (build 1ef3084f). Require all 3,548
  spans and 45 additions per candidate. Compare ordered rule IDs, score
  bits and instantiation flags outside timing. Run all six permutations
  twice to balance positions. Report median paired eager/incumbent,
  lazy/incumbent and lazy/eager ratios. Require lazy/incumbent ≤ 1.10
  and lazy/eager < 1.00. Preserve the original ten-pair test separately.

### Deferred file policy experiment · build 783623c1

The flagged three-arm run suggested that delaying the match guard alone
leaves substantial overhead. Keep b15e1294 as the independent repeat.
The resolver caches crate directives, but the probe still parses each
file for conditional items and local policy before finding a candidate.

- [x] Compare incumbent, lazy guard with eager file policy, and the same
  guard with policy resolved on the first structurally matching candidate
  in a reached file. Cache success or failure for this file and pass only.
  Keep parsing in the timed region. Preserve abstention on parse failure,
  conditional spans and disabled lints. Count policy parses in audit only.
- [x] Require exact ordered IDs, score bits and instantiation flags across
  3,548 spans with 45 additions per recovery arm. Run all six permutations
  twice in isolation. Require paired median deferred/incumbent ≤ 1.10 and
  deferred/lazy guard < 1.00. Keep transfer and semantic gates separate.

**Cost gate missed** (amo a3eb663e, release, isolated, no runner alert).
File policy parses fell 337 → 27. Both recovery arms matched on all
3,548 ordered outputs with 45 additions apiece. Across 12 balanced rounds,
median full scans took 1.1092 s incumbent, 1.4822 s lazy guard and 1.2368 s
deferred. Median paired ratios were 1.33687 lazy/incumbent, 1.11647
deferred/incumbent and 0.83499 deferred/lazy. The 16.50% saving still
leaves overhead 1.65 percentage points above budget.

Free RAM 67.6 GiB at timing start. Largest other RSS users were Zed,
mds_stores and RustDesk. Commit limits unavailable. Timing start and end
after initial load refusal and successful settling follow.

```text
PROVENANCE: power=AC Power load=4.97 swap=3592.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=4.18 swap=3584.81M canary=skipped powermode=0(auto) ane=ok
```

- [x] Share the parsed span between ranking and structural probes via
  mark_instantiation_with_file (temporary build 14ee4dd6). Release replay
  f111c6e3 matched deferred policy on all 3,548 ranked outputs, including
  order, score bits and instantiation flags. Both arms made 45 additions
  and parsed 27 files for policy. Parse failure still causes abstention.
- [x] Verify cost in e03df757. Exclude 2e030b1a after the Zed alert. An external cargo check overlapped the end
  of f111c6e3. Exclude all 12 rounds, including the earlier rounds.
  Require median paired shared/deferred below 1.00 and shared/incumbent
  at most 1.10 across 12 balanced rounds without contamination.

**PASS for the two-rule scan only.** Amo e03df757, exclusive release,
no runner alert. Both arms parsed 27 files for policy and matched ranked
outputs over 3,548 spans with 45 additions. Recomputing medians from all
12 balanced triples gives deferred/incumbent 1.117039, shared/incumbent
1.033716 and shared/deferred 0.927192. Shared overhead ranged from 1.64%
to 5.39%. Every pair met both thresholds. This excludes package lookup,
extra rules, BytePatch and cold setup. Cancelled 2d65a79f contributes no data.

At measurement start vm_stat reported 48.95 GiB free. Largest resident
processes in KiB were Zed 11005056 (28.8% CPU), node 1245872, mds_stores
806896, RustDesk 530976, control289 287856 and Docker 267920. No commit
limit or peak memory reported. Preflight before setup, before timing and
after timing respectively:

```text
PROVENANCE: power=AC Power load=1.81 swap=3552.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=3.15 swap=3552.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.26 swap=3552.81M canary=skipped powermode=0(auto) ane=ok
```

## T4 gain and GOAT gate — fewer misses at fixed review depth

[Bench 027](../.benchmarks/027_t35_g1_recovery.md) found 9 of 14 top-one
misses at ranks 2–3 before structural reranking. The 48 fixtures share their
label oracle with the proposers. Keep them for regression only. On 25
independently Clippy-labeled composites, structural reranking reduced top-one
misses from 4 to 1 while pool misses stayed at zero. The current incumbent
already includes this improvement.

- [ ] Freeze held-out sources, independent applicable-rule sets, review depth,
  cost ceilings and support before fitting. Select the strongest qualifying
  simple control on validation. Compare with both it and the structural incumbent.
- [ ] Count a miss at k when no independently valid rule appears in the first k
  distinct suggestions, including empty output or abstention on a positive span.
  For k = 1, 3, 5 and the retained pool, report paired rescues, lost hits and
  net misses by family. Split rescues by prior rank 2–3, 4–5, deeper and absent.
  Match pool depth across arms. Report doc_markdown separately.
- [ ] Require strictly fewer top-one AND top-five misses than both comparators,
  zero lost verified hits at either depth and no family regression. Require a
  positive one-sided 95% lower bound on paired miss reduction at both depths
  against each comparator, resampling independent source groups together.
  Insufficient support is inconclusive. Preserve T4 discovery and cost gates.
**Paired support check (2026-12-18).** Feed one JSON array per frozen
cohort to `python3 scripts/recovery_support.py` on stdin. The [input
schema](../scripts/recovery_support.py) uses paired span counts. Check
individual rule displacement and family regressions separately. With zero
lost hits and positive support in every independent group, a draw has zero
gain exactly when all sampled groups tie. For n groups including t ties,
the nearest-rank fifth percentile is positive iff `20 * t^n < n^n`.
Apply this separately at both depths against both comparators. Exit 2
means insufficient support. Exit 1 rejects losses or invalid input.

Exhaustive enumeration for n = 1 through 6 agreed in all 27 cases.
Replaying be26ac22 with the broad guard as a diagnostic control gave
1/3 improving groups against incumbent and 0/3 against broad at both
depths. With three groups at least two must improve in each comparison.
Keep these reused sources out of the final evaluation.

- [x] Include [Bench 018](../.benchmarks/018_plan005_latent_suggest_goat.md)
  paired controls. The clean preallocated vector scored 34.16 against 33.57
  for the buggy loop. Require the applicable rule in the buggy top five and
  no corresponding actionable recommendation on the clean sibling. Also test
  the bool-to-bitpack tie (23.14 each). Reject any new clean false positive.
  Structural replay at `01266e791` gave ranks 1/1 and edit counts 1/0
  for the vector pair. Both byte conversions ranked first with zero edits.
  The proposer targets counting true values. That pair ranked 1/2 with
  2/0 edits. Regression `fa91fe4d2` checks top-five applicability and
  proposer output on all six inputs. A separate debug and optimized replay
  compiled the emitted edits and matched 258 vector lengths (0 through 257)
  and 4,128 packed counts (16 patterns per length, zero padding) per build.
  Packing changes the caller contract to &[u64]. Keep automatic edits off.


For the frozen T1 diagnostic only, 791 top-one and 616 top-five misses imply
ceilings of 790 and 615 for any strict improvement. Recompute on held-out
data. These counts alone cannot pass GOAT.

## External crate diagnostic · 2026-12-18

Replayed the be26ac22 structural probe at `01266e791` locally in debug
with Clippy 0.1.99 (b940084d7e), offline registry copies, local sibling
dependencies and separate target directories. Used the Bench 049 exclusion
list and exact span deduplication within each batch. Prior repository and
template overlap remains unchecked. These are exploratory sources only.

Both all-target batches failed coverage. In the dependency-light batch,
cesu8 1.1.0 lacked positives, peeking_take_while 0.1.2 lacked no-event
spans and unicode_categories 0.1.1 had two of each with no rescues.
num-cmp 0.1.0 and void 1.0.2 failed lint builds. In the second batch,
regex-syntax 0.8.12 and unicode-normalization 0.1.25 required nightly
for benches. unicode-width 0.2.2 lacked rustc-std-workspace-core offline.

Library-only diagnostic (unicode-width still unscored, overall failure):

| Source | Positive / no event | Top-one misses | Top-five misses | Pool misses | Unmatched additions |
|---|---:|---:|---:|---:|---:|
| regex-syntax | 263 / 83 | 35 → 25 | 32 → 20 | 16 → 8 | 0 |
| unicode-normalization | 5 / 71 | 1 → 1 | 1 → 1 | 0 → 0 | 2 |

No observed rule losses. Broad and narrow guards rescued the same spans.
Only one source improved. Clippy labels alone cannot establish edit safety.

Both unconfirmed additions were `use_self` in unicode-normalization
(src/decompose.rs:39 and src/replace.rs:25). One hit a no-event span.
Changing only the scratch manifest's rust-version from 1.36 to 1.37 made
explicit `-W clippy::use_self` report six sites in those blocks instead of
zero. 1.99 reproduced the six. Keep the original 1.36 labels authoritative.
A diagnostic exclusion generated from cargo metadata for the single-package
roots below 1.37 removed both additions and preserved all regex-syntax
rescues (declared 1.65). This post-hoc check cannot pass the frozen gate.

- [x] Resolve effective minimum Rust version per owning package before
  admitting new use_self candidates. Cover inherited workspace settings,
  Clippy overrides and ambiguous ownership. Abstain on unresolved policy.
- [x] Recheck on fresh all-target sources and retain failed sources.
- [x] Include policy resolution in the full scan timing and peak memory.
  e03df757 measures the prior shared AST path only.

### Package policy replay · 2026-12-18

`b94ffea40` adds [the offline helper](../scripts/recovery_msrv.py).
After Clippy, run `python3 scripts/recovery_msrv.py ROOT TARGET` once per
workspace with the same environment and a fresh debug target. Require a
successful exit and load stdout as a set of canonical paths. In the
be26ac22 probe, before slot selection, skip a new use_self candidate
whose file is absent. Preserve the existing reachability and lint guards.
The helper assumes native debug dep-info with compilation root first.
No production hook. [Clippy config lookup](https://doc.rust-lang.org/clippy/configuration.html)
starts at CLIPPY_CONF_DIR or the package directory. Cargo metadata
resolves inherited rust-version. The workspace test covers unknown
versions, shared files, config overrides and conflicting files.

Library-only regression at 01266e791 passed with this filter. The two
unconfirmed unicode-normalization additions fell to zero. All 23 regex-syntax
additions remained, including 10 top-one and 12 top-five rescues.

**New all-target cohort failed.** Same debug matcher and Clippy as above.
After fetching missing locked dependencies, repeated all three in fresh
target directories. No replacement or pooling. Exact hash exclusions as
above, no template independence claim.

| Source | Spans | Positive / no event | Misses at 1 / 5 / pool before → after | Unmatched |
|---|---:|---:|---|---:|
| typed-path 0.12.3 | 447 | 72 / 326 | 60 / 56 / 44 unchanged | 1 |
| lexical-util 1.0.7 | 215 | 0 / 205 | unsupported | 0 |
| symphonia-core 0.5.5 | 212 | 113 / 53 | 99 / 88 / 58 → 86 / 76 / 49 | 0 |

Zero blind labels or lost rules. Broad and narrow guards tied. Only
symphonia-core improved. lexical-util lacked positives. Reject the
unconfirmed doc_markdown addition at typed-path
`src/windows/non_utf8/components/component.rs:24`. No training or promotion.

### Reference definition regression · 2026-12-18 · ef546626e

The proposer split the backticked label from its reference destination
and suggested wrapping WindowsPrefixComponent::kind. Rustdoc resolved
both forms to the same method. This was an unnecessary edit. Skip
single-line reference definitions before tokenization, retaining the
inline span state. The adjacent prose control still wraps some_value.

On 2ca225fa before and after this guard, all three external crates ran
with all targets and package filtering. The sole unmatched addition
(typed-path) disappeared. lexical-util now had five positives, all hit
already. symphonia-core retained all 12 additions, recovering 11 top-one,
10 top-five and seven pool misses. No observed lost rules. Both guards
tied. Matcher revision differs from 01266e791, so compare within revision.
These reused sources cannot qualify the transfer gate.

Focused tests went from 35 passed and one failure to 36 passed. Clippy
completed. Both isolated debug score-bench v1 runs matched except for
timestamp across 35 fixtures (96.4% healed, one created lint, three
fixture drift warnings). Archive runs had no Git SHA and stayed out of
history. The consumer residue script's textual screen on tracked Rust
sources across 16 available repos found zero exact backticked destinations.
A broader grep found 17 possible reference or prose lines in three repos.
Neither screen proves historical edits or full workspace Clippy coverage.

### Nine external sources · pre-score freeze · 2026-12-18

Matcher 85208619b, be26ac22 all-target probe plus b94ffea40 package
policy, offline debug. BLAKE3 manifest e7277875cd9d56da335a4baa248d7048ed52cf952964e046a7ef55f52fc3ba34
covers the following registry archives in order and the scratch runner.

bevy_ptr-0.19.1, data-encoding-2.11.1, find-msvc-tools-0.1.18, imgref-1.12.3, objc2-encode-4.1.0, pastey-0.2.3, pkg-config-0.3.34, utf_types-1.0.0, xml-rs-0.8.29.

Selected by manifest and Rust source size (45–450 kB), latest cached
version per package, excluding Windows-only schannel. No replacement.
Require successful Clippy, positive and no-event spans in every source,
zero blind labels, unmatched additions and losses. Compare narrow against
incumbent and broad at one and five with recovery_support.py. Keep failures
in the denominator. Exact dedup against Bench 049 and within cohort.
Unverified template overlap precludes a final promotion claim.

**Result for freeze 049bd168 · insufficient support.** All nine Clippy
scans completed. The replay exited 101 because imgref had zero positives.
Across 535 spans, 40 positive and 395 no-event, misses at 1/3/5/pool
fell 34/31/26/15 → 31/28/23/12. No blind labels, unmatched additions,
lost hits or displaced gold rules. The three rescues were all absent
use_self candidates, zero doc_markdown. Broad and narrow tied at every
depth. An instrumented replay reproduced every source row.

| Source | Positive | Top-one misses | Top-five misses |
|---|---:|---:|---:|
| bevy_ptr | 6 | 5 | 4 |
| data-encoding | 4 | 4 → 3 | 4 → 3 |
| find-msvc-tools | 2 | 2 | 2 |
| imgref | 0 | unsupported | unsupported |
| objc2-encode | 4 | 4 → 3 | 4 → 3 |
| pastey | 1 | 1 → 0 | 1 → 0 |
| pkg-config | 6 | 4 | 4 |
| utf_types | 8 | 8 | 2 |
| xml-rs | 9 | 6 | 5 |

recovery_support.py rejected the complete input. Sensitivity only on
the eight supported sources gave positive fifth percentiles against the
incumbent (3/8 improved) and zero against broad (0/8) at both depths.
Keep the full cohort failure. No evidence here for the extra AST guard.

Applied the proposer's three actual span replacements in scratch copies.
Each removed exactly one distinct Clippy use_self site (two target
reports per site) with no additions by code, file and primary line.
Locked offline all-target tests and doctests matched before and after.

| Site | Replacement | All-target passed | Doctests passed |
|---|---|---:|---:|
| data-encoding src/lib.rs:872 | Character::Symbol → Self::Symbol | 0 | 42 (1 ignored) |
| objc2-encode src/encoding_box.rs:130 | EncodingBox::None → Self::None | 45 | 3 |
| pastey src/error.rs:18 | Error → Self | 1 | 109 |

These are test-backed examples. No automatic application, general
semantic guarantee, BytePatch training or cost promotion follows.

### T1 incremental opportunity audit · 2026-12-18

**Stop before training on these data.** At 85208619b replay the nine
archives in freeze order, then typed-path, lexical-util and symphonia-core
at the paired regression versions. Keep exact dedup across both sets.
Use Clippy labels only for the oracle and adjudication. For every broad
control top-one miss, intersect all labels with vocabulary, require
probeability, structural instantiation, actual propose_fix output, file
reach, lint policy, item guards and applicable MSRV. Check whether a
replaceable slot exists at the review depth. This is a ceiling for
existing edits on the same chunks. Silent proposers cannot be helped by
better ranking alone.

The nine-source group had 31 residual top-one misses. Of these 25 had
silent proposers, two failed policy, one was unsupported and three had
eligible edits absent from retrieval. Only two had a free first slot.
The other three sources contributed six eligible absent hits plus four
rank-two use_self cases protected at rank one. Add the three absent
families in the order below, probing every span without labels after
the broad control, inserting only at its first unprotected slot.

| Additional rule | Confirmed insertions | New top-one / top-five hits |
|---|---:|---:|
| uninlined_format_args | 2 | 2 / 2 |
| items_after_statements | 1 | 0 / 1 |
| semicolon_if_nothing_returned | 7 | 6 / 6 |

One typed-path span already had a valid top-one suggestion. Against the
two-rule control the nine sources changed from 31 to 29 top-one misses
and 23 to 20 top-five. The three regression sources changed from 146 to
140 and 131 to 125. No observed lost hits. After expansion the five
eligible residual top-one cases were all at rank two with protected
first slots. **Zero of 145 remaining top-five misses had an eligible
edit** under this oracle. The extra rules were selected on these data.
The full replay still failed on imgref support. Never pool these as a
held-out gain or a measured BytePatch result.

The first expansion also emitted three unconfirmed formatting candidates.
In data-encoding (Rust 1.48) and symphonia-core (1.53), changing only
Clippy's msrv from 1.57 to 1.58 enabled the corresponding diagnostics.
With 71c2cdd36 pass uninlined_format_args as the helper's third argument
for that family. Its 1.58 floor removed all three and kept the ten
confirmed files byte-identical. The original use_self floor remains 1.37.
The Cargo workspace regression passed.

Scratch copies using actual proposer output passed locked offline
all-target tests before and after (pkg-config 31, xml-rs 36, typed-path
162, symphonia-core 52). Clippy removed 3 formatting, 1 item-order and
7 semicolon sites. No new findings by code/file/line, accounting for
xml-rs line moves by primary source text. No automatic edits.

- [-] T2–T3 fitting on this cohort. Reopen on independent data with
  sufficient additional policy-eligible misses at both depths beyond
  this expanded baseline. Any new proposer changes the ceiling.
- [x] Include both version checks and extra probes in a new cost cell
  before considering the expanded control. Earlier queued timing covers
  only the original AST comparison.

### Trait method counterexample · 2026-12-18

**Reject syntax-only trait recovery.** At 72cd8318f on the same twelve
sources, 120 of 145 residual top-five misses carried use_self. The first
impl in 118 was a trait impl (seven also failed policy). Two were inherent.
The current proposer deliberately skips traits. A scratch copy of the
collector selected only trait impls and visited method blocks only,
preserving the path checks, policy and reachability filters.

Thirty spans had proposed edits. All matched labeled lines. Twelve were
absent, eleven ranked below five and seven already had a top-five hit.
Thus 23 had a potential top-five slot, before safety checks. The visitor
can emit duplicate edits. Count diagnostics after applying the edits,
not visitor calls. Across six scratch crates the net reduction was 86
distinct use_self sites over 84 source lines, with no new diagnostic
by code/file/line. Locked all-target tests (281) and doctests (422)
passed before and after. find-msvc-tools ran zero tests. The imgref
support failure remains. The counterexample below overrides this signal.

```rust
struct Item;
impl Item { fn value() -> u8 { 1 } }
trait Read { fn read() -> u8; }
impl Read for Item {
    fn read() -> u8 {
        struct Item;
        impl Item { fn value() -> u8 { 2 } }
        Item::value()
    }
}
fn main() { println!("{}", Item::read()) }
```

The scratch collector plus apply_edits changed only Item::value() to
Self::value(). Rust 2021 debug and optimized executables both went from
2 to 1. Skipping nested item traversal does not preserve name binding at
the call. Keep the existing exclusion. Reopen only with evidence that
each edited path resolves to the implementing type. No production change.

**Timing scope.** e03df757 remains the earlier two-rule job. Expanded
build 01a286b5-505a-7753-8707-bb2cc93bded3 on amo uses 72cd8318f,
five rules, broad protection, both version checks inside each enabled pass
and the same five-source scan budget. Build passed. Isolated timing job 55d7c07c is separate.
Require output parity before timing, then 12 balanced quiet release rounds
and median shared/incumbent at most 1.10. Exclude trait recovery.

### Five-rule cost decision · amo 55d7c07c · 2026-12-18

**FAIL.** Exclusive isolated release, no runner alert. Build c93bded3
at 72cd8318f, BLAKE3
`6f2fb3f41bae6f8d58c09234fa67d318f8f24300c038bb48cd68db58494a3d74`.
Both expanded variants parsed ten files for policy, made seven additions
and agreed on order, score bits and instantiation across 3,548 spans.
Exit zero certifies the replay and parity. The cost decision uses the
median of 12 balanced paired ratios, recomputed from nanoseconds.

| Numerator / denominator | Median | Range |
|---|---:|---:|
| Expanded reparse / incumbent | 1.671667 | 1.661405–1.677367 |
| Expanded shared / incumbent | 1.591044 | 1.578347–1.596744 |
| Expanded shared / expanded reparse | 0.952126 | 0.942034–0.957483 |

All shared rounds exceed 1.10. Both version checks run inside each
enabled pass. Five workspaces times two rules launch ten Python helpers,
each resolving Cargo metadata and walking dep-info. The contribution
of this repetition is unmeasured. A follow-up should measure a single
batched policy pass against this pinned result with identical ranked
output and all policy work charged. The two-rule pass used a different
matcher revision and policy. Its 45 additions are not a paired baseline
for these seven. No promotion or BytePatch speed claim.

At timing start 50.27 GiB free. Top RSS in KiB: Zed 11005392 (18.6%
CPU), node 1245872, mds_stores 806976, RustDesk 531024, control289
295504 and Docker 267920. No commit limit reported. Whole harness
maximum RSS 1,073,250,304 bytes and peak footprint 1,022,395,544 bytes.
These cover setup and all arms together. Preflight before setup,
before timing and after timing:

```text
PROVENANCE: power=AC Power load=1.02 swap=3552.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=1.73 swap=3552.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=1.43 swap=3552.81M canary=skipped powermode=0(auto) ane=ok
```

### Batched policy comparison · 2026-12-18

- [x] Resolve both floors in one workspace traversal (6330d4b0c).
  `python3 scripts/recovery_msrv.py --batch ROOT TARGET [ROOT TARGET ...]`
  returns ordered JSON rows. One Python process per scan, one offline
  metadata call per workspace with up to four concurrent subprocesses,
  and a workspace-local canonical path cache. No state crosses scans.
  Reject incomplete pairs and failed metadata before emitting any rows.
- [x] Restore path-component ordering (5c9448b31). The initial build
  8447-ac1fe9438545 targets the superseded string sort. Exclude it from
  timing. Compare both lists against the original 72cd8318f helper on
  locked offline all-target Clippy outputs. Ordered use_self and
  uninlined_format_args lists matched exactly for data-encoding (1/0),
  pkg-config (2/2), xml-rs (29/29), symphonia-core (27/0) and typed-path
  (61/61), versions as above. The last and xml-rs exposed the original
  order mismatch. The generated workspace regression also checks nested
  paths, config overrides, ambiguous ownership and all-or-nothing output.
- [x] Release build 01a286f7-2010-7610-b252-48b27a014706 on amo uses the
  72cd8318f matcher and previous sibling pins, embedding the ordered helper
  (BLAKE3 7b64654d313e6c9e6bdf6b0d1f36aba92d92fa553fd19edb72e4703c4d14b516).
  Require ordered batch paths, identical eligibility sets, seven additions
  and identical rankings over 3,548 spans. Both expanded arms share the
  span AST. Charge all policy work each pass. Require 12 balanced quiet
  release rounds, median batch/original below 1 and batch/incumbent at
  most 1.10. The third arm is the unmodified scan. No training.


**Ordered batch result** (amo 391bee22, exclusive, 2026-12-18). Both
expanded arms agreed on all 3,548 rankings, seven additions and ten file
policy parses. Both version lists were empty. This tests the cost of
rejecting candidates. Positive eligibility is covered separately above.
The 12 paired ratios gave medians of 1.601139 original/incumbent,
1.187806 batch/incumbent and 0.744078 batch/original. Even the best
batch/incumbent round was 1.176263. **Cost failed** in all 12 rounds.
Free memory before timing was 4,189,324 pages of 16 KiB. Peak RSS was
1,002,487,808 bytes with zero swaps. The rig reported no contamination.

```text
PROVENANCE: power=AC Power load=4.56 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.98 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
```

- [x] Rematch the same arms and thresholds with the batch helper from
  `4a3e0838e` and overlapped policy resolution (amo build c90c225f).
  Start the helper inside each timed pass, wait before the first version
  check or at scan end, and charge completion even with no candidates.
  Skip dependency traversal only when no member reaches either floor.
  Keep ambiguous ownership checks across all members in mixed workspaces.
  Require a separate positive-eligibility timing before generalizing.

### Overlap result · 2026-12-18

- [x] Verify release parity (amo 5e85fe76, build c90c225f). Both
  expanded arms parsed policy for ten files, agreed on both empty
  eligibility sets and preserved all 3,548 rankings and seven additions.
  Median paired ratios over 12 rounds were 1.589353 original/incumbent,
  1.048863 overlap/incumbent and 0.660587 overlap/original. Overlap
  overhead ranged from 3.36% to 6.92%. All 12 rounds cleared 10%.
  This measures the combined shortcut and overlap on rejection only.
- [x] Confirm timing with process checks (amo b9cb6b20). No scheduler
  alert on 5e85fe76, but the pre-timing snapshot showed Zed at 94.5%
  CPU. Free memory was 4,242,210 pages of 16 KiB, peak RSS 1,003,929,600
  bytes and zero swaps. Exclude flagged 219382b8 from the cost verdict.

```text
PROVENANCE: power=AC Power load=2.49 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.13 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
```

- [x] Positive control passed (amo b6b4c895, release build c15f9652).
  With Clippy MSRV set to 1.58.0 for this run, both rules admitted the
  same 315 files. Original and overlapped scans each parsed policy 30
  times and agreed on 47 additions and all 3,548 ranked outputs.
  Across 12 balanced rounds the median ratios were 1.607795 original
  to incumbent, 1.071262 overlap to incumbent and 0.666806 overlap to
  original. All 12 overheads fell between 6.17% and 8.71%, below 10%.
  The override measures cost with eligible files. The 47 additions
  do not establish 47 correct fixes or a reduction in held-out misses.
  No scheduler alert. Before timing, Zed used 44.6% CPU and RustDesk
  7.3%, with 4,223,291 free 16 KiB pages. Peak RSS 1,032,208,384 bytes,
  zero swaps.

```text
PROVENANCE: power=AC Power load=2.87 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.10 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
```

**Five-rule cost gate passed on both measured scenarios.** Amo b9cb6b20
passed the before and after process checks and preflight with no scheduler
alert. Both expanded scans agreed on the two empty eligibility sets, ten
policy parses, seven additions and every ranked output across 3,548 spans.
The paired medians over 12 balanced rounds were 1.595628 original to
incumbent, 1.048709 overlap to incumbent and 0.657514 overlap to original.
Overhead ranged from 3.23% to 7.71%. Use this run for empty eligibility.
Keep b6b4c895 separate for positive eligibility. Both met the 10% ceiling
in every round. Before timing, 4,201,145 pages of 16 KiB were free, Zed
used 28.9% CPU and RustDesk 12.1%. Peak RSS was 1,004,453,888 bytes with
zero swaps. These snapshots cannot exclude activity between checks.

```text
PROVENANCE: power=AC Power load=3.61 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.62 swap=3536.81M canary=skipped powermode=0(auto) ane=ok
```

T4 still requires independent top-one and top-five miss reductions.
Parity compares two implementations of the same deterministic control.
It cannot establish the incremental value of a trained classifier.

### Six-source transfer freeze · 2026-12-18

- [x] Run matcher 72cd8318f and helper 4a3e0838e on the following cached
  registry archives (BLAKE3). Select previously unused latest cached
  versions with declared Rust version, lockfile, 30–600 kB of Rust in
  src and no listed dependencies including target and dev sections.
  No replacement. Keep build failures and unsupported sources visible.

```text
40dc874d90b2eec1b86fe595fbe8c5c842c2b3a69a80335d8cfc35801ed504cf  autocfg-1.5.2.crate
35dbe814ee6b3e1546014494f89ec59bb880f3491e0030f871d476b10c04e28f  daachorse-3.0.3.crate
379939c42c2063fae7c07b070635ccb28b293e40659819b90b917c941ee0b4ab  rand_core-0.10.1.crate
95cc545c551da163c88532fb489426d11904b0b4032e9766f6365db226338ad1  roxmltree-0.20.0.crate
75851da03c92c8f759abdf586801005c74552abb616d18f6a64abe087d0d8adc  shlex-2.0.1.crate
78193d64dbefaa0b78c2c7609763a13efd05d78ae2a9fdc76d58ecd3e01a4575  version-compare-0.2.0.crate
```

- [x] Compare incumbent, two-rule and five-rule scans at 1/3/5/pool.
  Use offline locked all-target Clippy, original package settings,
  exact span deduplication against Bench 049 and within the cohort.
  Require positive and no-event support per crate, zero blind positives,
  unmatched additions, displaced labels and lost hits. Apply the paired
  support check at one and five. Keep findings diagnostic pending
  template independence and semantic checks. No training.

### Six-source result · amo 81a8b4d8 · freeze 20d165e3

**Fewer observed misses, insufficient support for promotion.** All six
sources completed. Each cell lists misses for incumbent / two rules /
five rules. Positive spans have a Clippy label in the rule vocabulary.
No-event spans have no warning in the scan. Neither count includes
spans with only out-of-vocabulary warnings.

| Source | Positive | No event | Top 1 | Top 3 | Top 5 | Pool |
|---|---:|---:|---:|---:|---:|---:|
| autocfg-1.5.2 | 1 | 40 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 |
| daachorse-3.0.3 | 6 | 60 | 3/3/3 | 3/3/3 | 3/3/3 | 1/1/1 |
| rand_core-0.10.1 | 4 | 30 | 3/3/3 | 3/2/2 | 3/2/2 | 2/1/1 |
| roxmltree-0.20.0 | 34 | 100 | 19/18/16 | 18/17/16 | 16/15/14 | 6/5/4 |
| shlex-2.0.1 | 6 | 13 | 5/5/5 | 3/3/3 | 1/1/1 | 1/1/1 |
| version-compare-0.2.0 | 4 | 7 | 4/3/3 | 4/3/3 | 2/2/2 | 1/1/1 |
| Total | 55 | 250 | 34/32/30 | 31/28/27 | 25/23/22 | 11/9/8 |

No blind positives, unmatched additions, displaced labels or lost hits
at any measured depth. The release replay passed those assertions.
The separate recovery_support.py check exited 2. At each required depth
two of six sources improved over incumbent and one over two rules.
Only roxmltree improved over two rules. With six groups the probability
of drawing only ties is 8.78% and 33.49% respectively, so all four
one-sided fifth percentiles are zero. Three improving groups would be
needed per comparison on this fixed cohort. Do not select or append
sources after seeing outcomes to clear the bound.

- [x] Attribute rescues by prior rank, rule and Clippy site (amo 469f880d).
  Check semantic applicability separately. Template independence remains
  unverified. Keep the control offline and T2–T3 stopped.

**Attribution** (amo 469f880d). Each rescued rule was absent from the
incumbent retained pool. The depths below count a rescue only when the
incumbent had no valid hit there. A deeper cutoff can already contain a
different valid rule. Count each span once per depth, even when multiple
targets repeat a diagnostic.

| Source and inclusive lines | Added rule | Rescued depths vs incumbent | Beyond two rules |
|---|---|---|---|
| rand_core src/block.rs 138–165 | use_self | 3, 5, pool | none |
| roxmltree examples/ast.rs 1–19 | uninlined_format_args | 1, 3, 5, pool | all four |
| roxmltree examples/stats.rs 3–61 | uninlined_format_args | 1 | 1 |
| roxmltree src/lib.rs 1494–1508 | use_self | 1, 3, 5, pool | none |
| version-compare src/cmp.rs 39–315 | use_self | 1, 3 | none |

Neither doc_markdown nor either other added family rescued a miss here.
The only incremental gain came from two examples in one crate, with
formatting diagnostics on lines 16–17 and 19, 30, 33, 48 respectively.
All six formatting sites cleared in the edit replay.

- [x] Compare all five span-local propose_fix outputs on disposable
  copies with locked offline all-target tests and Clippy before and after.
  Compare stdout, stderr and exit status of both XML examples on three
  inputs each (amo 284ba059).

**Semantic replay passed on the tested inputs** (amo 284ba059).
The release proposer edited only the five attributed spans. The changed
lines matched the cleared (file, primary line, lint) keys exactly. Repeated
warnings from multiple targets or columns on one line count once. The
locked offline all-target tests ran in the default test profile.

| Crate | Passed before and after | Warning keys before → after | Cleared |
|---|---:|---:|---|
| rand_core | 11 | 36 → 35 | 1 use_self |
| roxmltree | 291 | 353 → 346 | 1 use_self and 6 uninlined_format_args |
| version-compare | 30 | 111 → 62 | 49 use_self |
| Total | 332 | 500 → 443 | 57, zero new |

Both XML examples preserved stdout, stderr and exit status for an empty
root, a namespaced document with attributes and a comment, and malformed
XML. In rand_core the return type changed on line 142. Constructor
expressions on lines 145 and 160 still triggered use_self. A recovered
span can therefore contain unresolved diagnostics. The 49 lines in one
version-compare span are a single retrieval outcome. This evidence does
not change the six-group support verdict or authorize automatic edits.

### Ten-source opportunity freeze · 2026-12-18

- [x] Run a separate cohort with the same matcher (72cd8318f), helper
  (4a3e0838e), deduplication, three arms and support checks as 20d165e3.
  Never pool the cohorts. From the local registry select new names absent
  from the issue, declared Rust version, 50–650 kB Rust under src, no
  build script, build dependencies or target sections, two lockfile
  packages, lexically last qualifying cached archive per name. Exclude
  the previously sampled lexical family and keep one cranelift source.
  Pin BLAKE3 below. No replacements. Keep failed scans and zero support
  visible. Fetch locked dependencies before offline all-target Clippy.
- [x] For each remaining top-one and top-five miss after the five-rule
  control, use labels only after ranking. Require a structural hit,
  actual changed output, file and version policy, item guards and an
  unprotected slot within depth. Report candidate opportunities separately
  from verified fixes. Check source support before fitting. Template
  overlap is unverified, so this remains a diagnostic.

```text
aead3217d87edc5e76509aeb1fb9e83f295de8f81be43439cd41d59562ee64ac  cranelift-assembler-x64-meta-0.135.7.crate
d5de0375fdfe23907c1789fed12bf74ef5a411ddaae55718f5a3363d0e01057c  crc-3.4.0.crate
f058f29a79cc6a928a26139f41d90bb244c02cb916cb55e0a00a5cdef0f3e9c6  ec4rs-1.2.0.crate
d8489aba2dbd4fbc11279f8c2bd962fcc662a1aa9a68ffd74acd4c96dae25aac  ktx2-0.5.0.crate
83e5c30d606e0109ba10318dbd32631511bd7426f4d2112c201de0b5073e0137  libbz2-rs-sys-0.2.2.crate
2468298cef023775de1992b8d25190fbf3a42ab8f4de62f0ecb09e2de044551c  no_std_io2-0.9.4.crate
e3f98ccadeade663cc7ade9e3a490cce04e2b63af368862c43dcc7953f2fb0f3  parlance-0.1.2.crate
32528ef0dafb4e1a993c9dcc946168483be6b9f16b2c5a44298752c3b54765e8  r-efi-7.2.0.crate
877a33a9ab2cb937c3595969af36e714f5addd8e7088be8b1ca47181e5480bfb  utf8_iter-1.1.0.crate
99e60ab91ed1bf53e58116c37ae0e11524c3fe072e8ac7855fb8106c9517fead  wasmi_core-2.0.6.crate
```

### Ten-source result · amo 48739ba1 · freeze 4c9172404

**Failed the frozen gate.** crc 3.4.0 and ktx2 0.5.0 could not complete
all-target Clippy. Keep both unscored. The crc bench declares the unstable
test feature and the ktx2 example references an absent test_tex.ktx2.
utf8_iter had zero in-vocabulary positives and two unmatched use_self
additions (src/handler.rs and src/str.rs). Do not treat unmatched proposals
as valid edits based on compilation alone. No observed blind positives,
lost hits or displaced labels among the scored rows.

Misses are incumbent / two rules / five rules. Totals describe only the
eight completed scans. No support verdict can pass on this cohort.

| Source | Positive | No event | Top 1 | Top 3 | Top 5 | Pool |
|---|---:|---:|---:|---:|---:|---:|
| cranelift-assembler-x64-meta-0.135.7 | 34 | 56 | 30/30/30 | 27/26/26 | 27/26/26 | 13/12/12 |
| ec4rs-1.2.0 | 24 | 87 | 23/15/15 | 21/13/13 | 20/12/12 | 17/9/9 |
| libbz2-rs-sys-0.2.2 | 16 | 78 | 13/13/13 | 13/13/11 | 13/13/11 | 13/13/11 |
| no_std_io2-0.9.4 | 13 | 58 | 10/6/4 | 10/5/2 | 9/4/1 | 6/2/0 |
| parlance-0.1.2 | 11 | 39 | 9/9/9 | 6/6/6 | 6/6/6 | 2/2/2 |
| r-efi-7.2.0 | 323 | 624 | 320/320/319 | 320/319/318 | 320/319/318 | 45/44/43 |
| utf8_iter-1.1.0 | 0 | 17 | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 |
| wasmi_core-2.0.6 | 13 | 84 | 10/8/6 | 10/8/6 | 10/8/6 | 5/3/1 |
| Scored subtotal | 434 | 1043 | 415/401/396 | 407/390/382 | 405/388/380 | 101/85/78 |

Nine of the 396 remaining top-one misses had a policy-eligible changed
proposal given the correct rule. Only two had a replaceable slot. Both
rules were absent from the pool and both could enter at one and five.

| Source | Span | Rule |
|---|---|---|
| ec4rs | src/glob/splitter.rs 40–151 | string_lit_as_bytes |
| libbz2-rs-sys | src/bzlib.rs 1346–1574 | unreadable_literal |

Even a perfect selector limited to these edits could rescue at most
two of 380 top-five misses. Only two source groups could improve. Even
among seven positive groups, drawing only ties has probability at least
(5/7)^7 ≈ 9.49%. Keep training stopped. The oracle used labels after
ranking and cannot serve as a classifier.

- [x] Verify both residual proposals, investigate the two unmatched
  constructor edits and reproduce the build failures (amo c33334a2).

### Residual edit verification · amo c33334a2 · 2026-12-18

The release proposer changed disposable copies. Locked offline all-target
tests passed before and after (40 in each run). No new Clippy warning
keys appeared. Count keys by file, primary line and lint.

| Source | Tests | Warning keys | Observed effect |
|---|---:|---:|---|
| ec4rs | 36 | 63 → 60 | string_lit_as_bytes cleared at src/glob/splitter.rs 44, 65, 66 |
| libbz2-rs-sys | 2 | 574 → 573 | unreadable_literal cleared at src/bzlib.rs 1443 |
| utf8_iter | 2 | 69 → 69 | use_self changed src/handler.rs 124 and src/str.rs 60 without clearing a warning |

Only the first two spans count as verified opportunities. Correct labels
selected both rules after ranking. No learned model selected them.
The utf8_iter suggestions still fail the independent label check.
This run compared tests and diagnostics only, with no separate output
fixtures. The two excluded builds reproduced on stable. The crc bench
failed E0554 on feature(test). The ktx2 load example failed to include
../data/test_tex.ktx2. Neither is a zero-miss source.

- [x] Isolate constructor syntax on utf8_iter using Clippy 1.99.0 and a
  return-type positive control (amo a608a0d4). Keep the frozen result.

**Explicit syntax ruled out** (amo a608a0d4, Clippy 0.1.99 b940084d7e).
Both constructors compiled without use_self diagnostics with explicit
named or inferred lifetime arguments, type arguments alone, no arguments
or Self. Naming the concrete return type produced exactly two diagnostics
at handler.rs 123 and str.rs 59. Neither was on a constructor. Lint
suppression across the crate cannot explain the silence.

The [upstream use_self implementation](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/use_self.rs)
checks expression type equality against the impl type in check_expr.
Its check_ty handles regions separately. This motivates a lifetime test.
The upstream branch is not the pinned compiler source.

- [x] Compare plain, generic, borrowed, static and nested fields with
  a concrete return-type control on Clippy 1.99 (amo de7b9d4a). Keep
  the distinction between a valid Rust edit and a matched lint.

**Lifetime matrix** (amo de7b9d4a). All ten Clippy 1.99 fixtures
compiled and triggered use_self on the concrete return type. The four
fixtures with plain, type-only generic or static-reference fields and
no lifetime argument on the impl type also triggered on the constructor.
The six fixtures with a lifetime argument on the impl type did not,
including nested Option references and the mixed lifetime/type cases.
Explicit and inferred constructor arguments agreed in every paired case.

- [x] Compare all ranked outputs with and without suppressing struct
  literal evidence for lifetime-parameterized impl types in the offline
  recovery probe only (amo 53e93516). Retain type-position evidence and
  the original matcher. Require only the two unmatched utf8_iter spans
  to change and both to revert to the incumbent. Keep deduplication
  separate by frozen cohort. Expected build failures and zero support
  still block promotion even if the regression passes.

**Guard regression passed** (amo 53e93516, 2026-12-18). The only two
changes among 2,163 paired rows were utf8_iter src/handler.rs starting
at line 117 and src/str.rs starting at 53. Both returned exactly to the
incumbent ranking. The other 2,161 rows retained rule IDs, score bits and
instantiation flags. All 14 scored sources had zero unmatched additions,
blind positives, displaced labels and lost hits at the measured depths.
Top-one / top-five misses stayed 30 / 22 and 396 / 380 respectively.
Keep the cohorts separate. The two failed builds and zero-positive source
remain. This regression does not override the failed frozen transfer gate.
The [offline replay patch](../.docs/13_bytepatch/use_self_recovery.patch)
is outside the compiled matcher. Its runtime cost was not measured.

### Guard cost rematch · 2026-12-18

Amo release build e247fb3e, BLAKE3
`ae1464e5bf9f2bc9985e723b44728ce4103647881ab8a3d2d0434ff79430659b`.
Use the same 12 balanced rounds and median guarded/incumbent ceiling
of 1.10. Also report guarded/overlap and every excursion above budget.
Require identical ranked outputs between the two recovery arms.

- [x] Positive parity c15a9c2b. Both arms admitted 315 files per rule,
  parsed policy 30 times, added 47 candidates and agreed on 3,548
  rankings. The median guarded/incumbent ratio was 1.076853 and
  guarded/overlap was 1.003308. Eleven rounds cleared the ceiling.
  Round one reached 1.178275. Treat timing as provisional because
  Zed used 57.1% CPU in the internal snapshot, above the 50% process
  check. Free memory was 3,659,893 pages of 16 KiB. Peak RSS was
  1,026,506,752 bytes with zero swaps.
- [x] Both recovery arms agreed on all 3,548 rankings in each replay.
  Default (46f69fbf) admitted zero files per rule, parsed policy 10 times
  per arm and added 7 candidates. Positive (1da4c179) admitted 315 files
  per rule, parsed policy 30 times per arm and added 47 candidates.
  Exclude both timings because the scheduler flagged Zed interference.
  The process check stopped b8c33244 before timing due to signpost_reporter.
- [x] Default replay 405ff072 reproduced ranking parity, 7 additions,
  zero eligible files per rule and 10 policy parses per arm. Exclude
  timing because Zed triggered the scheduler alert at 05:48:58 UTC.
- [x] Confirmed cancellation of 4b9b39ed after an unrelated riir-ai
  Cargo test (PID 77937) overlapped the run. Exclude timing. Cargo
  itself used only 1% CPU while host load reached 8.6.
- [x] Measured default eligibility first in amo job 739bf7cf. Check for Cargo,
  rustc and clippy-driver even below 50% CPU at all three idle samples
  and after timing.
- [x] Positive replay a382e66b matched rankings with 315 eligible files
  per rule, 30 policy parses per arm and 47 additions. Exclude timing
  because Zed reached 68.2% CPU at the final process check (limit 50%).
- [x] Positive run cfccc960 stopped before the benchmark. Zed exceeded
  the 50% CPU limit on all five attempts (60.8%, 55.6%, 88.3%, 102.2%,
  53.0%). No parity or timing sample was produced.
- [x] Measured positive eligibility second in 739bf7cf with the same
  CPU and compiler checks. Use a fresh target directory for each run.
- [x] Consolidated both scenarios into one isolated booking so amo drains
  once. Cancelled 7821e228 and 13fbc449 before launch. Keep the same
  binary, pinned sources, per-scenario preflight and 1.10 median ceiling.
- [x] Default 0ef313ec stopped before timing because macOS awk rejected
  the slash in `[/]`. Cancelled positive 9ee27f63 before launch. Both
  replacement wrappers split command paths on "/" and reserve exit 42
  for contention so syntax failures stop immediately. Each passed Bash
  syntax checks and seven macOS fixtures covering compiler names, spaces,
  lookalikes and the 50% CPU boundary. The benchmark binary is unchanged.

```text
PROVENANCE: power=AC Power load=3.55 swap=3528.81M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.82 swap=3528.81M canary=skipped powermode=0(auto) ane=ok
```

### Guarded release result

2026-12-18 19:16 GMT+7

**Cost PASS** on amo 739bf7cf, isolated release, binary e247fb3e above.
The two recovery arms agreed on all 3,548 rankings per scenario.
Each ratio below uses paired wall times across 12 balanced rounds.
All 24 guarded/incumbent ratios were below 1.10.

| MSRV | Eligible per rule | Parses per arm | Additions | Median guarded/incumbent | Worst guarded/incumbent | Median guarded/unguarded overlap |
|---|---:|---:|---:|---:|---:|---:|
| Default | 0 | 10 | 7 | 1.046436 | 1.051564 | 1.001231 |
| 1.58 | 315 | 30 | 47 | 1.071999 | 1.078288 | 0.999844 |

Process checks passed and the scheduler reported no interference.
Free 16 KiB pages were 3,766,955 and 3,675,329 respectively.
Peak RSS was 1,010,614,272 and 1,013,547,008 bytes with zero process
swaps. The largest resident processes were spindump, Zed and mds_stores.
Only Zed used measurable CPU among the six largest (17.0% and 6.5%).
macOS reported no commit limit in the capture. The lines below show
outer preflight, before timing and after timing for each scenario in order.

```text
PROVENANCE: power=AC Power load=1.46 swap=4237.75M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.55 swap=4237.75M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.95 swap=4237.75M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.80 swap=4237.75M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=3.29 swap=4237.75M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.78 swap=4237.75M canary=skipped powermode=0(auto) ane=ok
```

This measures the deterministic five-rule control with the lifetime guard.
The timing corpus does not establish transfer quality. Independent support
remains insufficient for promotion or BytePatch training.

### Independent guarded transfer · 2026-12-18 GMT+7

- [x] Run the frozen lifetime guard from 53e93516 on the following
  17 archive pins (BLAKE3), one source group per upstream repository.
  Selected from local registry metadata before replay, with distinct
  owners, a library target, packaged lockfile and at most 15 locked
  packages. This convenience sample favors small dependency graphs.
- [ ] Report all-target coverage, clean and positive support, unmatched
  additions, displacement and paired k=1/3/5/pool counts against incumbent
  and two-rule control. Keep every source in the denominator. Incomplete
  builds, blind labels, unsupported groups or regressions block approval.
  Run the existing paired support check at k=1 and 5 on complete evidence.
  Inspect remaining actionable opportunities separately. No training or
  threshold changes during this test.

```text
e27a739487a604f64414ebe81f86e9b8f47f8b931f694a8ec74c57a39c405fa1  arbitrary-1.4.2.crate
a50209acfc88232d4c683c209b603cce6dda96074b97154bc949ab38f150b758  arrayvec-0.7.7.crate
3f61071c2af5cd7aabd4a201e064dc50f9356c9ca86faaba20f18d48999e1f19  bincode-1.3.3.crate
1049f36963a9d549e6b592c6111ac9cfd9629c9cead259d35a4a5b95f06ed374  bitstream-io-4.10.0.crate
9a429bba296be2708d0cc310468688f051f0fde55f4d21c0a51270084cc15f8f  bytemuck-1.23.2.crate
933afa6e063532b08cf9225b81044ab25e7287006ca8fe01b586443e3301ea92  color-0.3.3.crate
33a2624937a57446e15ee425496c8d409e264539961d40853f2b25102415ffee  csv-core-0.1.13.crate
5c15107be3e531423edc6512c2357b534c99c5bbd2a92535adfcf0d0edcdfa75  deunicode-1.6.2.crate
222a6d647331d5f47439074b6c435eeb96e0986b44bf26696c32700eba6186e0  emath-0.33.3.crate
e66e67909f4de83ec78d64879869e0bf13e364bf4877953a1fe29437829ad9a6  fixedbitset-0.5.9.crate
17e767bf695483ff16311c51e56c9b0631587fcc51791bc95180e90e870016e3  fontdb-0.23.0.crate
603bef9dcbf5b8f875fe77d6605200f876e698ed9fec1c06ce3a83950d16d241  hound-3.5.1.crate
7656ddc1c93dc0679398335fd141b9967d9413fff371315df354995683b5928d  imara-diff-0.2.0.crate
cb8630266d7636cd87096b448696ac19f344dd44c91e65db8b1fb0ff962c3d66  litrs-1.0.0.crate
7f820493768f3e56e38dddb5c494b288a2e2b5b927ba76d591b6b56d51609192  miniz_oxide-0.8.9.crate
098dd7c08746f4519e7257f4e3023e7b92bc97be2cba014ede9a83d5948b5283  rustc-demangle-0.1.26.crate
175533a032e76b769305405467530e1450279308008222a6587c83d6a52ee99e  semver-1.0.27.crate
```

### Frozen transfer outcome · amo befed3b4 · 2026-12-18 GMT+7

**Full cohort failed.** Of 17 pinned projects, 14 supplied 310 positive
and 1,039 clean spans. csv-core, hound and semver failed all-target
coverage and remain unscored. No blind labels were reported on scored
projects. One unmatched `semicolon_if_nothing_returned` addition in
imara-diff, src/slider_heuristic.rs starting at line 146, blocks approval.
The lifetime guard changed zero of 1,797 replay rows.

Miss counts below follow incumbent / two-rule / guarded five-rule order.
There were zero lost hits and zero displaced verified rules at each depth
against either comparator on the scored subset.

| Project | Positive | Clean | Top 1 | Top 3 | Top 5 | Pool |
|---|---:|---:|---:|---:|---:|---:|
| arbitrary-1.4.2 | 18 | 97 | 17/17/17 | 17/17/17 | 17/17/17 | 15/15/15 |
| arrayvec-0.7.7 | 19 | 98 | 16/15/12 | 15/14/9 | 13/12/7 | 9/8/3 |
| bincode-1.3.3 | 59 | 68 | 33/32/31 | 32/31/30 | 31/30/29 | 11/10/9 |
| bitstream-io-4.10.0 | 60 | 123 | 38/38/38 | 36/36/35 | 34/34/33 | 25/25/24 |
| bytemuck-1.23.2 | 13 | 120 | 13/13/13 | 13/13/13 | 13/13/13 | 5/5/5 |
| color-0.3.3 | 7 | 107 | 7/7/6 | 7/7/6 | 7/7/6 | 7/7/6 |
| deunicode-1.6.2 | 1 | 7 | 1/1/1 | 1/1/1 | 1/1/1 | 0/0/0 |
| emath-0.33.3 | 13 | 65 | 13/13/12 | 11/11/10 | 9/9/8 | 6/6/5 |
| fixedbitset-0.5.9 | 17 | 87 | 12/11/9 | 12/11/9 | 10/9/7 | 4/3/1 |
| fontdb-0.23.0 | 9 | 15 | 4/4/4 | 3/3/3 | 3/3/3 | 3/3/3 |
| imara-diff-0.2.0 | 25 | 69 | 16/11/6 | 15/9/4 | 15/9/4 | 10/5/0 |
| litrs-1.0.0 | 30 | 96 | 17/17/17 | 13/12/12 | 11/10/10 | 9/8/8 |
| miniz_oxide-0.8.9 | 30 | 78 | 19/18/15 | 17/16/14 | 16/15/13 | 10/9/8 |
| rustc-demangle-0.1.26 | 9 | 9 | 2/2/2 | 2/2/2 | 1/1/1 | 0/0/0 |
| Scored subset | 310 | 1039 | 208/199/183 | 194/183/165 | 181/170/152 | 114/104/87 |

The existing recovery_support.py returned positive fifth percentiles
on the 14 scored groups only. Top-one and top-five improved in 7 and 9
groups versus incumbent, 7 and 8 versus two-rule. Two doc_markdown
rescues appeared at each depth against incumbent, zero against two-rule.
Count unique rescued spans for totals, since more than one rule can match.
The oracle found slots on 13 top-one and 15 top-five misses after recovery.
All 13 top-one opportunities were unreadable_literal, nine in bitstream-io.
These are candidates for edit verification. No learned gain is established.

- [x] Diagnose the three all-target failures and inspect the unmatched
  imara-diff span (amo 7635cef5). Keep any
  library-only replay separate from the frozen result.

### Residual edit audit · amo 7635cef5 and b95f863b · 2026-12-18 GMT+7

On Rust 1.99, csv-core lacked benchmark CSVs and both csv-core and
semver benchmarks required unstable test features (E0554). Their
libraries, tests and examples passed Clippy separately. hound pinned
Rust 1.40 without an Apple Silicon target. Forcing 1.99 exposed a missing
coreaudio crate in cpal 0.2.12 (E0463). All three stay unscored.

- [x] Apply the existing unreadable_literal proposer to the 14 oracle
  spans in disposable copies. The same 272 tests passed before and after.
  All 14 spans cleared a target diagnostic, with no new Clippy sites.
  These are oracle-selected edits. Ranking gains require a separate replay.

| Project | Spans | Distinct sites cleared | Tests |
|---|---:|---:|---:|
| bitstream-io | 9 | 45 | 88 |
| color | 3 | 3 | 42 |
| fixedbitset | 1 | 1 | 65 |
| litrs | 1 | 5 | 77 |

- [x] Reconcile the two remaining comparisons (amo a6f0050d).
  In fontdb the same doc_markdown warning moved from line 1346 to
  1334. Matching the path, rule and source text found one predecessor.
  The edit cleared four single_match_else sites and one too_many_lines
  site. The existing test passed both ways. All 9,207 font choices
  matched across 31 candidate subsets, three styles, three stretches
  and 33 weights.
- [x] Reproduce both missing-file failures in packaged imara-diff.
  Restoring only six fixture files from the recorded upstream revision
  `c0b655a86b5b4fc05324e08b9c684368e7413e1f` let the same six tests
  pass before and after. Semicolons added at lines 230, 237 and 244
  cleared zero diagnostics and added zero. Keep the suggestion unmatched.
- [x] Compare the guarded five-rule control with unreadable_literal
  appended sixth (amo 06e59f24). Keep policy checks and slot protection
  identical, with labels used only for evaluation. This reuses the
  discovery cohort, so report incremental results as diagnostic. Retain
  the full gate including incomplete projects and unmatched additions.

### Numeric insertion replay · 2026-12-18 GMT+7

**Gate failed** (amo 06e59f24). On the same 14 scored projects the
sixth rule changed 18 of 1,797 rows. All 13 top-one and 14 top-five
rescues matched the previously verified edit spans by project, file,
line range and rule. No lost hit or displaced verified rule at any depth.

| Depth | Five misses | Six misses | Rescues |
|---|---:|---:|---:|
| 1 | 183 | 170 | 13 |
| 3 | 165 | 151 | 14 |
| 5 | 152 | 138 | 14 |
| Pool | 87 | 75 | 12 |

Top-one/top-five rescues by project were bitstream-io 9/9, color 2/3,
fixedbitset 1/1 and litrs 1/1. Four new unmatched literal suggestions
appeared in bincode tests/test.rs:187 and color src/chromaticity.rs:25,
src/color.rs:197 and src/colorspace.rs:374. The imara-diff semicolon
mismatch and three coverage exclusions persist. This cohort informed
rule selection. The five-rule cost result cannot certify the sixth rule.

- [x] Check 12 literal and four assignment cases with Clippy 0.1.99
  (b940084d7e). Six-digit fractions triggered unreadable_literal,
  four and five digits alone did not. Plain assignments triggered
  semicolon_if_nothing_returned while both conditional RHS cases
  ending in a brace stayed silent.
- [x] Test recovery-only evidence checks on every proposed edit
  (amo c92ef027). Require at least six digits in the integer or
  fractional part and reject semicolon insertions after a closing
  brace. Preserve the original coverage and displacement checks.

**Full gate failed** (amo c92ef027). The checks removed all four unmatched
numeric additions and the imara-diff semicolon addition. Of 1,797 paired
rows across 14 projects, 15 changed. The 310 positive spans and 1,039
clean spans yielded zero blind labels, unmatched additions, losses or
displacements. The miss counts in the table above held at every depth.
csv-core, hound and semver remain incomplete. The separate library-only
replay (amo 96c0d191 cancelled, completed on m3 below) cannot satisfy the all-target gate.

### Independent six-rule transfer freeze · 2026-12-18 GMT+7

- [x] Replay the same checks against the incumbent and guarded five on
  all 24 archives below (BLAKE3, Rust 1.99.0, all targets, default features).
  Preserve the full denominator and report each incomplete build. Fail on
  any missing project, blind label, unmatched admission, hit loss or verified
  rule displacement. Report paired misses and rescues at 1, 3, 5 and pool,
  project support at 1 and 5, and residual eligible edits separately.
  No label-informed selection or replacement. Any subset is diagnostic.
- [ ] Validate recovered edits by family before promotion. The frozen
  six-rule cost result is recorded below.

```text
cea15a70abc7ffc04a59920a33ae57e028a72ca1b12f3fa9490ef9362eba9315  accesskit_consumer-0.35.0.crate
2d89e5dab14a76531d3da6c5ac8e4f55c88fd2ea2603476a5845094435dd0dd6  allocator-api2-0.2.22.crate
c94f11f6d23bc27866be28920e77b0c683019de82081df9ce704f9cc7a6ca492  atoi_simd-0.18.1.crate
8ecb07f14ad757cfadbe19e44bc5eb74a4b5a87e7af62854eef007fd44583427  const_format-0.2.35.crate
c907f7883bdf81c0c0d3d214226aa9c57cac9eeb824f64425ebce6850ce34322  darling_core-0.20.11.crate
fa326f741a559bd0d40f2e62292a5842826e383526bcc0f6177ffd54395e78df  derive_more-impl-2.1.1.crate
c90af820a4974b0b554a9637ca882388264a4725cd61a74e6da07d4e70c1c3bc  fluent-uri-0.4.1.crate
e42bce1ddc185cda26ddcf658ad7c4d9cc7cfac3a1a458e97bf3616f496964c1  futures-lite-2.6.1.crate
eb644cb256ca94900a56f912832cbc6c975007c9b852c4edd66f63cdc1846d39  hexasphere-18.0.0.crate
31b2773009ffdb08ea76bc0f7f5fa6f2086334ee509d4ea0d8979bc9bb579a2b  httlib-huffman-0.3.4.crate
010c671fb1d44d87a6441ba43089aca54f247c9955f5df10cf7aadb5883894b0  iri-string-0.7.10.crate
a78471ed3ea296ed120b5c753d59edf9d9e51695ccb43926d36cf5be057c33cc  libloading-0.8.9.crate
d2d9cb4f868ece9d4e5ecb727a95f5ed870e7c974f0067fb9a5e1252014f635c  lock_api-0.4.14.crate
6f0e237f7819f578f90eba9d9c3093794e595d01c6de1a41e30c2593a0c5ab26  pin-project-lite-0.2.17.crate
94b972d7f49e19ba04a4d6c04ede2e94c1c68309899732222986e45a67594ea1  pretty_assertions-1.4.1.crate
2b2dfda669742ef0272ac62b7c4e057b9a67051fe93e9ebb708aa1f0324b9bf2  simdutf8-0.1.5.crate
c21d0a8eb120de88ff0200670e67db8c8f27f7464ff681bf261afcef6fe7214c  sval-2.15.0.crate
c2cd862b3699d8b2d1cc80cdb539020de2780f7c537c40584f1bd3db59d33a84  tracing-core-0.1.36.crate
c4c37037f7368b7104646c715cb3054017c6f8c5a35c1432685dcd4c71feaf46  triomphe-0.1.15.crate
6e19006c8a5b7b50b8e76e1068b2bfe41296f76958dff4572a704ad41735941d  unicode-script-0.5.8.crate
98eec88f0a47e1749b2c3f832f42cc00b39e37027227245d9e861a17a74fb4bd  ureq-proto-0.6.0.crate
306dba4247a9dd2c564a448febb1596b8504290a1fa0b0355552345759d43810  vte-0.14.1.crate
5533bb816822b71edde438cac37f434204a6733a327985bb5bc70d1ff0300a0d  zune-jpeg-0.5.15.crate
59ccfec72c3ab2de2cd183aa240699564ee4c3a7be98e3a1adbd1a67ac236b61  zvariant_utils-4.2.0.crate
```

### Library-only diagnostic · 2026-12-19 GMT+7

- [x] Replay the cancelled 7d22ad8e payload on m3 using its pinned Git
  archives and Rust 1.99.0. All 17 libraries scored. The gate failed
  on two unmatched suggestions across 2,013 rows. Four rankings changed
  versus five. There were no blind labels, lost hits or displacements.

| Misses | First | Top 3 | Top 5 | Pool |
|---|---:|---:|---:|---:|
| Incumbent | 156 | 141 | 129 | 70 |
| Guarded five | 134 | 115 | 103 | 46 |
| Guarded six | 132 | 112 | 100 | 43 |

All incremental top-five gains came from color. Library scope drops
integration tests but includes sources from the three previously
incomplete builds. Keep this denominator separate from all-target results.

- [x] Check item coverage for emath 0.33.3 smart_aim.rs. The suggestion
  for items_after_statements starts at 143 in a test marked at 144.
  Library file coverage alone cannot certify this item.
- [x] Check diverging tails for csv-core 0.1.13 reader.rs. The unmatched
  semicolon_if_nothing_returned suggestion covers the impl at 1226 with
  a panic! tail at 1233. In a standalone Rust 1.99.0 Clippy probe using
  multiline if blocks, the unit-returning call triggered the lint. Both
  panic! and a function returning ! stayed silent. Keep the unmatched
  result counted and verify any change against the frozen control.

### Frozen independent result · amo 53094e89 · 2026-12-19 GMT+7

**Failed.** Of the 24 archives pinned in 87d22d35a, 20 scored.
const_format, pin-project-lite, simdutf8 and sval were incomplete.
The scored subset also failed. Across 3,057 rows (480 positives,
1,837 clean) there were zero blind labels, lost hits or displacements,
but two unmatched suggestions. These were uninlined_format_args in
zune-jpeg src/components.rs at 82 and use_self in zvariant_utils
src/signature/fields.rs at 14. Neither row changed between five and six.

| Misses on scored projects | First | Top 3 | Top 5 | Pool |
|---|---:|---:|---:|---:|
| Incumbent | 376 | 364 | 337 | 227 |
| Guarded five | 320 | 288 | 263 | 154 |
| Guarded six | 319 | 286 | 261 | 152 |

Both changed rankings were unreadable_literal in iri-string examples
flamegraph-parse and flamegraph-resolve. Only one project supplied
incremental support at either rank one or five. Keep six offline.
- [x] Diagnose the four incomplete builds and two unmatched suggestions
  without replacing archives or using diagnostic labels at ranking time.

### Independent failure isolation · m3 · 2026-12-19 GMT+7

Rust 1.99.0, original six BLAKE3-checked archives, default features,
workspace all targets and the same three warning groups reproduced all
four build failures. The following variations are diagnostic only.
The frozen result remains failed with 20/24 scored.

| Archive | Default failure | Separate diagnostic |
|---|---|---|
| const_format | src/lib.rs:509 explicitly rejects tests without __test | Enabling __test passed |
| pin-project-lite | compiletest.rs and expandtest.rs require trybuild and macrotest | Neither appears in the packaged dev dependencies |
| simdutf8 | Crate denies Clippy groups including pedantic and nursery | Capping lints at warn passed, ineligible for scoring |
| sval | tags and value_derive examples cannot find sval_derive_macros | Enabling derive passed |

Both unmatched suggestions were shared by five and six. In zune-jpeg
src/components.rs:144 the trace! call produced the expected warning
when log was enabled. A separate default-feature control replacing trace!
with a direct format! also triggered the warning.

In zvariant_utils src/signature/fields.rs, iter declares its own enum
Fields at line 19. Replacing Fields::Static and Fields::Dynamic at 36–37
with Self::Static and Self::Dynamic in a scratch copy produced E0533
at both sites. The outer variants use named fields while the local
variants are tuple constructors. This controlled substitution shows the
risk. The complete proposer output still needs a regression test.

- [x] Exercise the actual use_self proposer on the nested type and a
  non-shadowed control. Verify emitted edits compile and preserve binding.
- [x] Test logging macro eligibility against both feature sets without
  consuming Clippy labels during ranking.

### Scope and logging regression · 2026-12-19 GMT+7

`9de205f40` protects the ordinary use_self proposer and adds an offline
logging check for absent uninlined_format_args candidates. The two scope
tests failed before the fix. Afterward all 95 focused tests passed under
both default features and latent_retrieval. Clippy reported four unrelated
corpus warnings. No recovery path was promoted.

On m3 the actual proposer abstained on the outer impl in the pinned
zvariant_utils archive. A compiled alias-shadowing control retained the
local call and rewrote the sibling call, returning (7, 1). For the pinned
zune-jpeg components file the offline check rejected unknown activation
and accepted confirmed activation. After applying the ordinary format
proposer, all-target Clippy passed with and without log and the line 144
diagnostic was absent in both runs.

The archived checkout for amo `9752026c` omitted the ignored Cargo.lock.
Cargo stopped before scoring. Replacement `bb980c2d` uses a worktree at
`9de205f40` with the same sibling pins, resolves dependencies once, logs
the lockfile digest and builds with `--locked`. The resolution is fresh.
Neither the score nor the residue sweep measures six-rule overhead.

- [x] Recorded the [consumer screen](#consumer-screen) from amo `fd4e7367`.
- [x] Verified and appended the Gen 1 score from amo `bb980c2d` at
  `9de205f4`. Only the timestamp and revision differ from `d21fb12e`.
  Across 35 fixtures the run resolved 54 of 56 diagnostics and created
  one. Parse safety and correct declines both stayed at 100%. The reader
  skipped older rows missing `n_hacked`, so this comparison uses the two
  raw JSON entries. The per-rule breakdown omits `use_self`. The focused
  tests above cover shadowing directly. No latency claim.

**Frozen regression, m3.** Replayed the 53094e89 inputs with the three
relevant proposer files (helpers, use_self and uninlined_format_args)
from `9de205f40` over `72cd8318f`. Applied the lifetime patch and passed
false to the logging check on absent format insertions in both guarded
arms. The 20 per-project score rows matched amo after removing only the
unmatched field. Both unmatched counts fell from one to zero. Across
3,057 rows, 480 positives and 1,837 clean spans, no blind labels, lost
hits or displaced rules appeared. Both changed rankings still came from
iri-string. The scored subset passed. The full assertion correctly failed
with the same four incomplete archives. This is a regression on observed
data and cannot establish independent generalization.

- [x] Score a new cohort with complete default-feature all-target builds
  and measure project-level support before reconsidering promotion.

### Independent all-target cohort · 2026-12-19 GMT+7

Amo `a5ba1d54` reuses the `53094e89` harness and sibling pins. Apply
the three proposer files and lifetime check as in the frozen regression.
Treat logging activation as unknown for both recovery arms. Compare six
against five and baseline. Count each project once per depth, retaining
ties and reporting losses separately. Any incomplete archive fails the
full gate. This shared job supplies no timing evidence.

The sample favors smaller libraries with a lockfile, no declared top-level
development dependencies and at most two direct normal dependencies.
Names were screened against the issue, Research 710 and the last replay.
This sample cannot estimate workspace-wide prevalence.

<details>
<summary>Frozen crate archives and BLAKE3 digests</summary>

- `cmake-0.1.58` `22cd0fb68128e6565ababf51d94cdab14d58167456bea7e199447f5b08186d8a`
- `dissimilar-1.0.10` `ed9c6292d091a91f86d3ed9e8e47a36cddef984460bbaa26394aee71e4d48caf`
- `dpi-0.1.2` `85583aca10cb7ea0572695a74cfe52a1a32bc7064c4cbf55144049eff4c1a5d7`
- `dtoa-1.0.10` `2333061bffc5c9a16531dec54639dbd642b7c683fbd75c6ab6537374c15f3f6f`
- `enumflags2-0.7.12` `ad9a68440ebcb1298be232971270edd1f9fda745f1f8a0704b088bbe0ecb20f9`
- `float4-0.2.0` `8f6565f152979387faf1762d9e2fc7f0c56d5f22fb1e16787a40dc9f6e09e87e`
- `mime-0.3.18` `847fb4fa939da5719060eb8c22bff2cb1d9e9c76d7e51117f30ce66f6117371a`
- `num-integer-0.1.47` `1b627421ca8b6fa3e24624b87e64d8ef020fa5f198cb0635b23fd273e2eecde0`
- `octets-0.3.7` `9a20fbb8a1337ede8799c61e9c30648ef421747afd0debc15652ffb9b9bfa2dc`
- `powerfmt-0.2.1` `2bee782de78cded173697bc9f7d523d3174da30247d60b15abdbf61cd551fdbc`
- `quick-error-2.0.1` `9a89da5cf7bbc19a99f6bdc597845d44717d4f0faa819c15cb403aae667d3f36`
- `scroll-0.12.0` `22267ebfb53e6e5abf7766288d5e51b67f0e9ff47ae19a180e0e1c3d0bebf847`
- `siphasher-1.0.5` `8566ac3fe8975f710460555f47b1fc3133308f42ab3ca83e0fe80963b3ec7739`
- `svgtypes-0.16.2` `9c9674446bf8dcd0192df5cd6259423b418cb7f174416f7b3c63885eb4242143`
- `unicase-2.9.0` `6db1f0821590939fc74e8038d2e26aa2f63f52c54c7984f46ace0b981203544f`
- `xmlparser-0.13.6` `3e08189b3ee729282731e5735b0f4d0cdd35fd275390afb584b34db9152fc302`

</details>

### Consumer screen

Amo `fd4e7367` ran `cargo clippy --workspace --all-features --all-targets --keep-going`.
The script counted emitted diagnostics by file and byte offset. It did
not force `clippy::use_self` on. Ten repositories emitted no warnings
of any kind. Three listed paths were absent (riir-armageddon, riir-burner,
seal-remake-unity). Zero reported sites does not prove absence of old
shadowing edits. The binding tests above exercise the guard directly.

| repo | class | live sites |
|---|---|---|
| katgpt-rs | `use_self` | 0 |
| katgpt-web | `use_self` | 0 |
| riir-ai | `use_self` | 0 |
| riir-auth | `use_self` | 0 |
| riir-chain | `use_self` | 0 |
| riir-refine | `use_self` | 0 |
| riir-dao | `use_self` | 0 |
| riir-dapps | `use_self` | 0 |
| riir-deployer | `use_self` | 0 |
| riir-game-sdk | `use_self` | 0 |
| riir-mmorpg-examples | `use_self` | 0 |
| riir-neuron-db | `use_self` | 0 |
| riir-train | `use_self` | 0 |
| riir-viewbridge | `use_self` | 0 |
| seal-game-editor | `use_self` | 0 |
| seal-remake | `use_self` | 0 |

### Guarded transfer results

Amo `a5ba1d54` failed the full gate. Eleven projects produced 529 paired
rankings, including 145 positive and 298 clean spans. Five and six agreed
on all 529. Neither lost a hit or displaced a correct rule. No unmatched
insertions or blind labels appeared on the scored projects.

| Depth | Baseline misses | Rescued by either control | Extra rescues by six |
|---|---:|---:|---:|
| 1 | 118 | 4 | 0 |
| 3 | 114 | 10 | 0 |
| 5 | 104 | 10 | 0 |
| Pool | 58 | 10 | 0 |

At rank one dpi, enumflags2 and powerfmt gained over baseline. At five,
siphasher also gained. All eleven projects tied on six versus five at
both depths. The residual probe found no remaining eligible top-one or
top-five gains. Keep training stopped. No timing inference from this run.

- [x] Diagnose the incomplete dissimilar, dtoa, mime, num-integer and
  unicase archives with the pinned all-target flags (amo `6ddaaad4`).
  Stable Rust rejected the nightly-only benchmark features in dissimilar,
  dtoa and num-integer (E0554). Clippy reported redundant field names as
  errors in mime and redundant `x @ _` patterns as errors in unicase.
  No flags were relaxed and these archives remain in the denominator.

- [x] For the next sample, include every buildable archive from amo
  `8c7793db` and disclose the rejected count separately. The eligibility
  check discards diagnostic output and uses only all-target exit status.
  Keep zero-positive projects visible and the original assertions intact.

<details>
<summary>Compatibility sample before filtering, BLAKE3</summary>

- `aligned-0.4.3` `b5c47aac6f51756aa67e52a36b2f70f39d095c2845a7eb5b3b042f5d52435676`
- `alloc-no-stdlib-2.0.4` `2a84ca3f346b8596e6a602eb9ffbe6a4f06e53c09f38ea7b189ee226bacf3593`
- `bit_field-0.10.3` `7cc92a36be690fdb7bde08c33f13bfa443dbc86ff940bc2935cb227c401237e6`
- `cranelift-bforest-0.135.7` `c6d4bf252ae4951423f5de12c3c5bdedb7de456484b9d8da461490109d7222aa`
- `dirs-6.0.0` `0553e7e9826d7dd9f48bb4822b560c3cc5382b9eba33cc6493b6e061ff58a71f`
- `downcast-rs-2.0.2` `1f62afec1f0e9a5b1b67e635c2db678f74ef10c378ac958cae0160cf641f3fad`
- `embassy-futures-0.1.2` `aef55a9b448af88ea8bbc19997427871e66526590b5253628c80de57a35dd319`
- `id-arena-2.3.0` `73c09dcbf3455aa87b8b36a413109ca180488d329c8096c4c42ac0edfde1ec44`
- `lexical-parse-integer-1.0.6` `e4efefd309f91bf9e38aeab9678044a423beb4a6acd6b2d229e9f0b706575111`
- `number_prefix-0.4.0` `87a7e46227796ceb40736daa857d15fabcde7607507a651d551179c0c7d5123d`
- `numtoa-0.3.1` `ca19e5b9f481dd3c8a310ff679eae610fe243805bd14210006c638bcb12ea32b`
- `parse_int-0.9.0` `1632161d8064ba8c1f4e1467ef4d0ba27afcf7f723c1f6f8d417a886a1350585`
- `percent-encoding-2.3.2` `0186fadac50a37978cd1a885bd70a4f7a485de5d36c497aac3497b553b2b3ee4`
- `pico-args-0.5.0` `bd084c3b8bcca76bb51297bb157a5b404dcf1a694403c8ac412af2015f672fb0`
- `range-alloc-0.1.5` `1a74e6526137eb429fbec79ef4f3feb484ec450017998b2fa952938a965753de`
- `rustc-hash-2.1.5` `55553643d83418c5dc6f5ed2277d558fb92fc36715fc8151b988953eca1d7006`
- `thread_local-1.1.10` `325d6e328f2fe0a1409cc5c531d059a4b68ead100f27ed5cfc257f2b14bee677`
- `xcursor-0.3.11` `b2e91e9a236ad1f9d33736da3d8cd473804ca6b2048cb76d1f432e46790cab21`

</details>

### Compatibility decision · 2026-12-19 GMT+7

- [x] Matched all 18 build decisions from `8c7793db` to the frozen list
  in order. The separate diagnostic `d00650af` reproduced all three
  exclusions. Stable Rust rejected a nightly feature in bit_field's bench.
  Clippy treated findings as errors in aligned (including a manual
  divisibility check) and parse_int (including mixed-case hex digits).
  No feature overrides, relaxed lint levels or replacement archives.
- [x] Score all 15 eligible archives in `6a05f0cf`. Compare project-level
  gains over five separately from gains over the incumbent.
- [x] Built the matched release harness in `3fde9784`. Verified BLAKE3
  `4b09f57b15d8219ec557dccbab9d4f7fdd520890a06f0bf6616626dd90c0cd7e`.
- [x] Evaluate both scenarios in one isolated run using the
  sibling pins and idle checks from `739bf7cf`. Before timing,
  compare all 3,548 six-rule rankings with separately parsed instantiation
  and check policy equality. Keep the original 12 interleaved triples
  and include policy setup. Evaluate default and positive eligibility on
  a quiet rig. A build alone provides no evidence for the 10% ceiling.

### Paired transfer on the 15 eligible archives

Amo `6a05f0cf` failed the positive-support check. All 15 built. The 612
paired rows included 98 positive and 353 clean spans. No blind labels,
unmatched insertions, lost hits or displacements occurred. Keep dirs,
downcast-rs and range-alloc in the record with zero positives and 21,
6 and 2 clean spans respectively. The full `recovery_support.py` input
exited 1 on missing positive support. As a sensitivity check, the 12
positive projects alone exited 2. All four fifth percentiles were zero.

| Depth | Incumbent misses | Five misses | Six misses |
|---|---:|---:|---:|
| 1 | 67 | 66 | 64 |
| 3 | 60 | 59 | 57 |
| 5 | 56 | 55 | 53 |
| Pool | 42 | 41 | 39 |

At both one and five, six improved on incumbent in two projects and on
five in one. The two changed rankings both recovered `unreadable_literal`
in alloc-no-stdlib 2.0.4. The pinned archive contains byte-identical
allocation statements in src/bin/example.rs lines 106–111 and
src/bin/tests.rs lines 14–19. Count two spans but only one supporting
project. The third incumbent rescue came from lexical-parse-integer.
All three residual spans with available slots at one and five also came
from alloc-no-stdlib. No independent basis for training or promotion.

- [x] Replay both allocation spans with the real proposer. On amo
  `19d5f0b1` (Rust 1.99.0, riir-refine `72cd8318f`), the only changes
  grouped the digits in 100000, 110000 and 120000 in both files.
  Clippy cleared six distinct `unreadable_literal` sites and added none.
  The same nine all-target tests passed and the 375-byte example output
  matched exactly. Existing unrelated warnings remained.
- [x] Verify the two earlier iri-string 0.7.10 example edits separately.
  On amo `c22a7456` (Rust 1.99.0, riir-refine `72cd8318f`), the proposer
  changed only `0..1000000` to `0..1_000_000` in each example. Clippy
  cleared `unreadable_literal` at examples/flamegraph-parse.rs line 4
  and examples/flamegraph-resolve.rs line 13 with no new Clippy sites.
  The same 93 all-target tests passed before and after. Both release
  examples exited successfully with empty stdout, so the output comparison
  provides no additional behavioral evidence. The two edits count as one
  project in the earlier cohort and leave the paired support result unchanged.

### Six-rule timing setup

- [x] Reject `149ab9bf` for timing. The default scenario stopped with
  ENOENT at the dependency directory read before the parity check.
  No latency or overhead verdict is available from this run.
- [x] Standalone `324d4c65` found both metadata and dep-info under
  `reach-riir-deployer/debug/deps` with the same mirror pins. This only
  verifies the first project when invoking Cargo directly.
- [x] Trace the verified binary in shared job `b52b0446`. Inspect Cargo
  arguments and the directories reached before exit. Stop before the
  first timing preflight. Require all five dependency sets before timing.
  The first three projects produced debug/deps. The fourth, riir-music,
  received the correct explicit target directory and Clippy finished,
  but the expected debug/deps directory was absent. The harness stopped
  there. It never invoked seal-std, so that project remains untested.
- [x] Compare the emitted artifact paths with explicit build directory
  placement on riir-music in `f7405473`. Keep all five coverage checks.
  Cargo 1.100.1 emitted dependency files in
  `debug/build/<package>/<hash>/out/*.d`. Setting the build directory
  explicitly still left debug/deps absent. The old layout assertion
  failed after Clippy completed. Changing the root alone cannot fix it.
- [x] Extend the offline policy reader to merge both layouts before the
  unique-owner check. The mixed-layout test failed before the change.
  All three tests passed on 1.98.1, 1.99.0 and 1.100.1.
- [x] Verify the frozen binary separately in `5faf835d`. Its embedded
  reader and Rust scan still need the earlier layout. Pin only riir-music
  and seal-std to 1.99.0 inside disposable worktrees, keeping all other
  project pins. Do not extrapolate frozen timings to the revised reader.
  All five dependency directories were present. Default eligibility
  passed reparse parity on 3,548 rankings before the intentional preflight
  stop. Five and six made seven additions each and differed on two rows.
  This is parity of six against its reparse, not equality with five.
- [x] Check isolated `79869584` against 10% for both scenarios. This
  measures the frozen binary. The standalone reader fix is `38604dfb0`.

### Cargo layout parity

- [x] Amo `60bd2b47` verified `38604dfb0` on five projects. Switch only
  riir-music and seal-std from Cargo 1.99.0 to 1.100.1 for the mixed build.
  For each scenario the revised reader returned exactly the same ordered
  paths per project and rule on both builds as the original reader on the
  pinned build. The default scenario returned empty lists throughout.

At Clippy MSRV 1.58.0, the following counts apply separately to
`use_self` and `uninlined_format_args`.

| Project | Pinned baseline | Mixed before | Mixed after |
|---|---:|---:|---:|
| riir-deployer | 61 | 61 | 61 |
| riir-dao | 27 | 27 | 27 |
| riir-react | 50 | 50 | 50 |
| riir-music | 19 | 0 | 19 |
| seal-std | 158 | 0 | 158 |
| Total | 315 | 138 | 315 |

The 177 restored paths measure eligibility only. They do not establish
additional correct edits or the cost of reading the new layout.

### Frozen six-rule cost verdict

**PASS for cost only.** Amo isolated release `79869584`, binary `3fde9784`,
verified both scenarios on 3,548 rankings. The separately parsed reference
matched six exactly. Five versus six differed on two rankings per scenario.
The temporary 1.99.0 pins for riir-music and seal-std retained the old
layout. This timing includes policy setup but excludes the newer standalone
reader change `38604dfb0`. No production switch or training follows.

| MSRV | Additions each | Policy parses each | Five vs incumbent median | Six vs incumbent median | Six vs incumbent max | Six vs five median |
|---|---:|---:|---:|---:|---:|---:|
| Default | 7 | 10 | +5.21% | +5.29% | +6.56% | +0.17% |
| 1.58 | 47 | 30 | +7.21% | +7.56% | +8.28% | +0.35% |

Recomputed the median of the 12 paired ratios separately in each scenario.
All 24 six-rule ratios cleared 1.10. The positive scenario waited for
PerfPowerServices to settle before measurement. No scheduler interference
was reported. Free 16 KiB pages were 4,506,642 and 4,448,549. Zed led RSS
at 1,806,576 and 1,828,832 KiB. Preflight ran before and after each timed set,
default first, then positive.

```text
PROVENANCE: power=AC Power load=3.64 swap=3990.19M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.61 swap=3990.19M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=2.33 swap=3990.19M canary=skipped powermode=0(auto) ane=ok
PROVENANCE: power=AC Power load=1.85 swap=3990.19M canary=skipped powermode=0(auto) ane=ok
```

<details>
<summary>Interleaved release times in nanoseconds</summary>

| Round | Default incumbent | Five | Six | 1.58 incumbent | Five | Six |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 1089348416 | 1133955000 | 1137733416 | 1069945625 | 1141981208 | 1147094792 |
| 2 | 1085328041 | 1132595542 | 1139368417 | 1063852458 | 1136555125 | 1146692791 |
| 3 | 1076965709 | 1142082042 | 1143064125 | 1064431583 | 1144193709 | 1140868125 |
| 4 | 1063198917 | 1120799125 | 1119290541 | 1068767916 | 1143668167 | 1150702875 |
| 5 | 1063285792 | 1124674500 | 1120883709 | 1064410667 | 1141430041 | 1143640167 |
| 6 | 1066029292 | 1128811291 | 1124130792 | 1065224416 | 1141021500 | 1145736625 |
| 7 | 1066184917 | 1114519750 | 1122682250 | 1064447459 | 1153756625 | 1141751584 |
| 8 | 1064425750 | 1114950541 | 1117349250 | 1065645291 | 1142103959 | 1142565375 |
| 9 | 1065944375 | 1116484916 | 1121120084 | 1061503084 | 1143392750 | 1149345417 |
| 10 | 1064445416 | 1123359500 | 1134321500 | 1067441792 | 1142956416 | 1148075541 |
| 11 | 1067937375 | 1121456917 | 1122357792 | 1065036833 | 1144148375 | 1147471292 |
| 12 | 1063678125 | 1121157000 | 1122504250 | 1066554709 | 1150762500 | 1150705416 |

</details>

### Library-only mismatch checks

On m3, verified the two archive digests above and ran Rust 1.99.0 Clippy
offline and locked with all, pedantic and nursery warnings. The emath
library scan emitted no items_after_statements in smart_aim.rs. The tests
scan reported lines 172, 173, 174, 189 and 197 inside test_aim. The
library scan therefore cannot certify that test item.

In csv-core the original reader.rs library scan emitted no
semicolon_if_nothing_returned. In a disposable copy, replacing the panic
at 1233 with `core::hint::black_box(())` produced that diagnostic at 1233.
This unit-returning control only tests lint applicability. It changes
behavior and is never a proposed edit. Retain both original unmatched
counts and abstain when target coverage or a tail's return type is unknown.

## Independent sample of 32 archives

- [x] Screen all 32 pins using Rust 1.99.0, locked default features and
  all workspace targets. Report fetch failures separately. Retain only exit
  status before scoring and include every eligible project, even with no hits.
- [x] Compare guarded six against five and incumbent at the frozen depths
  and report unmatched, lost and displaced sites. Apply the existing paired
  support test at ranks one and five separately from the earlier cohorts.

The local Cargo cache supplied this convenience sample. Order by ascending
BLAKE2s of `289-dec19-` plus archive stem. Select the first 32 distinct crate
names and repository URLs with a library, lockfile of at most 45 packages,
at most three direct dependencies in the main dependencies table, no explicit
build script, and 60,000–450,000 bytes of Rust under src. Exclude names
appearing in this issue at `0bfab26c9`. URL uniqueness alone cannot rule out
shared source. Group related wins before drawing conclusions. No timing rerun.

<details>
<summary>Frozen archive stems and BLAKE3 digests</summary>

- `polling-3.11.0` `c27a1b7663112ea65dd7b923724d0a63f1f4b733319ea2e469b84be480a3c6b6`
- `font-types-0.10.0` `c50e2819ca16e5c8be62dbfa98fa3522760b9d0f45f26342e46d0f57f3a088ec`
- `objc2-core-audio-types-0.3.2` `1e6889184f905526e83f53aa3474129766ceb0b63736cf44700dbd2ab061a3c0`
- `futures-channel-0.3.34` `4ebbd96215e13f95d5cf6022a11cb30d65ff9ea7b420dbe075e6022cfb9c1e95`
- `sha2-0.11.1` `a0fd068608e9b633c3f99d96d571bf898a3637f9f5e5a0f422b4f0e78c2a4153`
- `twox-hash-2.1.4` `62114362cfd613f4a1889fbc6541e1a43c01b76d4e0852997fe5a6a8bfde945a`
- `zerocopy-derive-0.8.27` `9a9fa3db61d288675f7762981c9cf2318073bc001598eabdcd6079ee1f61b137`
- `lru-0.18.5` `739b9334a45dc405c66fe8a79d1bc6e6bd9fdba22e44610acbb1825ac0135e49`
- `clipboard-win-5.4.1` `721b6608530d7d1e5c9d5b60c4fd9e1bb4d259edd05c80407ba9f4e13911b01c`
- `coreaudio-rs-0.12.1` `0c83f7d5845ca4fc7c2f62707a75044269e36a5ee5b9553610a49d5f2db47c65`
- `redox_syscall-0.7.5` `63992b4361ebed28b1c5d41000eddf1bfaf58a115655a41ed028c2afc740f77d`
- `rustls-pki-types-1.12.0` `b42431b5e9e45c218422fb04e25d15c320147854139a05d82974012e6bdaf97b`
- `aws-smithy-schema-0.1.0` `43fb1a8e74b570dfdbfd56607bb7d4f7d8244be09a9be1d582d4e018eb0fdf98`
- `wayland-scanner-0.31.7` `d079308f96a7b9be34df1b76e2ccd5b1991924fc3cbd1444db19b42d86379928`
- `toml_parser-1.1.3+spec-1.1.0` `175adb207301c6f8c3a0399bb10b9f27a1797d15594435c56f09222a84b6eff9`
- `lyon_algorithms-1.0.16` `812c9b5b611666b1018ab2f95ca439605874fca7c6eb6e38cfa855a01f90754c`
- `mio-1.2.1` `b48e64cf8f7ef3528efd44e32477c8bb453c56ed250a98c58521c01c54670938`
- `parley_data-0.9.0` `afb768669cfa6430b948c99d034bfbcc61c5cf5377b3211142348707bc2f4281`
- `bitflags-2.13.1` `2f430a2aaec6481f9f42b174a83f70b8b20398e0de512e16244d1d90007a95b8`
- `memmap2-0.9.12` `c60d0678ffe71bd4827eea1bc9e9e4b3cc3d834b37fd9fbc93f8c0ddc285c1eb`
- `yoke-0.8.1` `f576159eb6ec769a7f806d456a437699f8b04f9a2d944ee54891f1fd124814bd`
- `guillotiere-0.7.0` `96f2bc9875dc242bcb47039b4c2cafbff74b3d96b21987980d0f230c2d3643a6`
- `ctutils-0.4.6` `60c886bc49a5d3187ca4ea3afdb64ea3f047c9df842f5d69fe7e9cecda50f922`
- `console-0.16.3` `da27e2009fcc33c3c005dfa6ad5eb584e153863c2bf7c95d335916c405b429f3`
- `rust-ini-0.21.3` `9ca46f93ede294c15834ae82674b9c9012031a548b0cc1cb49994c29cc52c499`
- `enumset-1.1.15` `a646046cd862d9a7d36a6b296e2fab0e69751f898981157669c581cac9dbc5f7`
- `security-framework-sys-2.15.0` `020c9957e826ad67be77c789f2699a5533978a60830d30f787dffea7e15602ff`
- `const-oid-0.10.2` `477e0c0a0bf6393b2c72d1124cd466f4302f2e3230ccb87aeae473db10601647`
- `windows-collections-0.2.0` `fcb8d8258336ec9002669508f41f9c89c51b1ad898989a8b2f21e00f05340ef1`
- `xxhash-rust-0.8.19` `ad1fe71e46f4ed54c21a7ea509c5da67af73db0ca72b78f9102eb58df25f4c76`
- `pin-project-internal-1.1.13` `17d587b1051a5da3f5215f81f88847ae2086b6c0a0564aa2073b9a4144265c56`
- `bit-vec-0.10.2` `b32266da2a954b77fcdef51492c9fce5784000e14cb2852cb3cc8ad56557ab5b`

</details>

### Frozen 32 results and legacy panic guard

Amo `b755e2b8` failed the original gate. All 32 fetched. Seven failed
the all-target screen (futures-channel, sha2, zerocopy-derive, clipboard-win,
mio, bitflags, bit-vec). The 25 eligible projects yielded 3,412 rows,
346 positive, 2,127 clean and zero blind. security-framework-sys had
zero positives. Two unmatched insertions occurred in rust-ini 0.21.3
at src/lib.rs spans starting on lines 512 and 907.

| Comparator | Misses at 1 / 3 / 5 / pool | Rescues at 1 / 3 / 5 / pool | Lost / displaced |
|---|---|---|---|
| Incumbent | 264 / 248 / 234 / 104 | 45 / 56 / 53 / 40 | 0 / 0 |
| Five rules | 222 / 196 / 185 / 65 | 3 / 4 / 4 / 1 | 0 / 0 |

Diagnostic only. On the 24 projects with positives, `recovery_support.py`
found positive fifth percentiles against incumbent at ranks one and five
(15 and 16 projects improved). Against five, coreaudio-rs improved at
both depths and guillotiere only at five. Both lower bounds failed.
The seven changed rankings do not establish independent generalization.

Rust 1.99 reproduced the reason for both unmatched insertions. rust-ini
declares Rust 1.64 and edition 2018. With a single captured string
argument, the edited panic prints literal braces on 2018 and interpolates
on 2021. Clippy flagged panic, assert and debug_assert only on 2021
in the paired probe. It flagged assert_eq on both.

Claude verdict (CLI, 2026-12-19) was SKIP for the host project and
require edition confirmation for foreign sources. The latter applies.
With no edition proof in offline recovery, reject the whole rule when
it would directly edit those three macros. Preserve diagnostic-backed
proposals and the separate logging check.

- [x] Replay the same 32 pins with the guard. Keep the zero-positive
  failure visible and compare per-project scores and unmatched counts.

Amo `b2e0da57` replayed the frozen harness with the format guard from
`1dce2314b`. The same seven archives failed screening. Across the other
25 projects, all 3,412 rows were scored and all per-project comparison
counts above stayed unchanged at every depth. Both rust-ini unmatched
sites disappeared (2 → 0). No blind spans, lost hits or displacements.
The gate still failed (exit 101) solely because security-framework-sys
had 428 clean spans and no positives. This is regression evidence only.
The earlier paired support verdict stands.

- [x] Verify the four incremental numeric spans (amo `4ec05792`, Rust
  1.99.0, proposer at `72cd8318f`). Line comparisons against the pinned
  archives confirmed only decimal digit separators changed in the four
  spans. All-target Clippy cleared exactly 88 `unreadable_literal` sites
  in coreaudio-rs 0.12.1 and two in guillotiere 0.7.0. No new Clippy
  sites appeared. The same two and nine library tests passed respectively
  before and after. Unrelated compiler warnings remained in coreaudio-rs.
  These are two supporting projects at rank five and one at rank one.
- [x] Recorded Gen 1 on m3 at `1dce2314b` with Rust 1.99.0, release
  `score_bench`, locked offline build and four build jobs. Cargo.lock BLAKE3
  `2fc16455c53004a42ab70090244aac3172200bfaac812804a3a3e7a7d92a2141`.
  The queued amo duplicate `15657e20` was cancelled before starting.
  Compared raw rows because older entries lack `n_hacked`. Only timestamp
  and revision differ from `9de205f4`. All 35 fixtures ran, 54 of 56
  diagnostics resolved, one created, 100% parse safety and correct declines.
  This checks general correctness. The guarded replay above exercises
  offline recovery directly. No latency measurement.

### 2026-12-19 · Real workspace replay on m3

- [x] Replay the frozen six rules against riir-ai `f34343026` in a disposable checkout.
- [x] Compare confirmed additions with the installed opt-in healer and rerank residuals.
- [x] Validate hexadecimal grouping separately. `fdf8aab37` preserves spelling except separators and leaves macro token streams alone. See the [teaching example](../.docs/13_bytepatch/bytepatch_rule_recovery.md#hexadecimal-grouping) and riir-dapps `d9b24a5`.

The local blueprint history had aggregate decline counts without source
locations. Fresh locked offline workspace all-target Clippy 1.99.0 gave
zero default diagnostics. Adding all, pedantic and nursery produced 32,871
distinct primary sites, including 8,817 for the six rules. Across 21,860
ranked rows and 1,338 positive spans, recovery rescued 76/102/99/78 misses
at ranks 1/3/5/pool against incumbent, 31/42/42/34 against five. The gate
failed with 59 unmatched insertions and one displaced correct rule in
polytope_router.rs despite zero lost spans.

112 new top-five entries matching a rule in the same span selected 90 files.
Filtering proposed backtick and separator changes against the original
diagnostics cleared 218 warnings on their own. For the paired comparison
we applied only the installed 0.6.0 healer's changes to those same files
using a six-rule diagnostic feed and `--groups pedantic,nursery`, then ran
workspace all-target Clippy again. Six-rule sites fell from 1,138 to 39
without a per-file lint count increase. Reranking with labels restricted to
these files yielded no additional confirmed top-five edits. The filtered
run failed its aggregate assertion and cannot certify unlabelled files.

A separate scratch trial grouped hexadecimal digits from the right in
fours. Fifteen suggestions preserved digits exactly. Three padded suggestions
were regrouped without padding. All-target Clippy cleared 18 unreadable_literal
sites with zero new diagnostics, leaving 13 items_after_statements, seven
doc_markdown and one unreadable_literal. These 18 are outside the frozen
proposer. Neither selection on known matches nor a Clippy pass establishes
generalization or behavioral equivalence. No live edits or latency claim.

Hexadecimal follow-up on m3, 2026-12-19. Clippy-domain tests passed
1,724 with four ignored. Gen 1 release correctness at `fdf8aab37` matched
the preceding 35-fixture JSON row except for revision and timestamp.
Only the row is appended because the SVG reader skipped legacy records
missing `n_hacked`. This run provides no timing evidence. The 274 cleared
sites in the full diagnostic replay were proposer edits at known locations.
They do not change the failed ranking verdict or establish a BytePatch gain.

### Release and research record · 2026-12-20 Bangkok

- [x] T5 interim write-back verified on katgpt-rs origin/develop at
  `743aadc04`. The [durable record](../.docs/13_bytepatch/bytepatch_rule_recovery.md#hexadecimal-grouping)
  covers the selected-file chart, failed ranking gate and the independent
  package audit. The live chart is riir-dapps `babfcf6f6`, deployment
  `7c79804`. The registry patch is `25d3a48887bc`.
- [-] T1 reopening requires independent projects with actionable misses
  beyond the updated proposer at ranks one and five. Discard neither
  unmatched insertions nor displaced rules. The historical timings apply
  only to the earlier frozen binary. T2–T4 remain gated on that evidence.
