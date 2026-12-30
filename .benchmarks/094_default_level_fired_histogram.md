# Bench 094 — the default-level fired histogram (Issue 119's T4 successor)

**Status:** RECORD — landed 2026-09-17 (data + corpus_coverage join + 3 new tests; lib 1694/0); **wave-2 extension same-day** (§Extend executed — 342 clean crates, 145 distinct lints, flip 74/448 → 94/442); **wave-3 extension same-day** (§Extend executed — 501 clean crates, 164 distinct lints, flip 94/442 → 110/442, resume prefix-collision fixed); **wave-4 extension same-day** (§Extend executed — 663 clean crates, 186 distinct lints, flip 110/442 → 129/442, the dead cross-wave base-dedup found + fixed pre-launch)

## The question

Issue 119's first `--coverage-report` run found its real gap in the evidence
axis, not the candidate list: **0 of the 449 default-firing uncovered lints
carried ANY frequency evidence**. The local histogram (Bench 061) was
captured with pedantic+nursery ENABLED over already-clippy-swept sibling
repos, so it ranks the opt-in tail and is structurally blind to the debt a
plain `cargo clippy` shows an ordinary user. The report printed the DISJOINT
cross-tab and said so; the filed successor lead was "a default-level fired
histogram".

## The design — and the two populations refuted before the one measured

**Sibling-repo git history (the "pre-heal" idea) — REFUTED.** Pre-heal ≠
pre-clippy-clean: every workspace repo has enforced `cargo clippy -D
warnings` in its CI/guard since long before the healer existed (2026-08-24
adoption; the guards predate it by months), so default-level warnings were
being fixed at write time all along. No commit of ours carries unhealed
default-level debt in quantity; the git history is blind in exactly the same
direction as current HEAD. The healer's own intake rows (a handful of live
findings per sweep) are the residue — and they are already harvested by the
post-mining intake, not by a histogram.

**Li et al. ICSE 2024 transcription — REFUTED, measured.** The obvious
cheap source (`arXiv:2310.11738`, 8,095,259 warnings over 94,715 crates.io
latest releases) carries its per-lint distribution ONLY as Figure 2, a bar
chart with **no printed value labels** (verified by extracting the embedded
2728×1932 image and reading it — both a vision-model pass and a direct
read; only the top-1's 4,887,114 is printed, in body text). The "detailed
data in the supplementary" is not on arXiv (no ancillary files) and no
public dataset was found. Bar-height reading is estimation, and
"inventing per-lint counts from a shape claim is the thing this axis exists
to refuse" (the standing refusal in `corpus_coverage.rs`, now upgraded from
assumed to measured). The figure's NAMES are legible, and they carry their
own finding — see "the ecosystem head is opt-in" below.

**So: measure it ourselves.** Population = crates.io real code NOT curated
by this stack. The crates.io list API supports only `sort=downloads`
descending, and API-blocks pages > 100 ("unavailable for performance
reasons"), so the accessible window is the **top-10,000 crates by total
downloads**. Sample: five strata (rank bands 1001-1100, 3001-3100,
5001-5100, 7501-7600, 9501-9600), 40 rows each, interleaved round-robin —
200 candidates, filters `not yanked ∧ max_stable_version present ∧
downloads ≥ 1000` (mechanical rule only; the exact pages are recorded in
the manifest's `selection_rule`).

Measurement: plain `cargo clippy --quiet --message-format=json` — **default
lint level, no `-W`/`-A` flags**, lib+bins, host target — over each
extracted `.crate` latest stable release. Only `clippy::*` codes tallied
(the namespace law; rustc rows excluded). A crate with any hard error is
excluded from the histogram with its reason recorded. Dependency warnings
are cap-lints-suppressed as usual, so counts are the crate's OWN code —
same population semantics as Li et al.

Captured 2026-09-16T19:52Z, clippy 0.1.98 (48a229ceae 2026-09-01) — the
SAME toolchain as the coverage report's derivation, so this source needs no
cross-toolchain warning. Data:
`.benchmarks/data/094_t01/manifest.json` (rows `[lint, count, crate_spread]`,
per-crate verdicts, `dataset_blake3 079cfddf78ee0d55b8eafd56343a2519068a3b1b9cbdbea624923f09c890a5e7`).

## Results

200 sampled → **184 compiled clean** (16 compile_error, 0 timeouts) →
**761 warnings, 105 distinct default-firing clippy lints**.

The join (`FreqEvidence::FiredDefault`, tier 1 — same-level evidence ranks
above the opt-in-biased local capture, below dual-evidence):

> **of the 448 uncovered lints that FIRE by default, 74 now carry evidence**
> (was 0). Ranked head: `needless_borrow` 40/12-crates, `missing_safety_doc`
> 37/3, `legacy_numeric_constants` 23/5, `needless_borrowed_reference`
> 15/5, `too_many_arguments` 13/3, `manual_range_contains` 12/3,
> `doc_overindented_list_items` 11/5, `doc_lazy_continuation` 8/4,
> `partialeq_to_none` 9/3, `clone_on_copy` 9/3 …

### The concentration law — counts without spread mislead

**The nominal top-1 is a single-crate anecdote**: `write_with_newline` 248
firings came from exactly ONE crate (`nano-gemm-codegen-0.2.1`, which alone
carries 294 of the sample's 761 warnings — 39%). **Median warnings/crate is
0**: 132 of 184 crates are default-level clean; 52 carry warnings; the
distribution is a spike plus a thin tail (top-1 crate 32.6% of all
warnings; top-5 lints 51.6% — Li's long-tail shape survives, but the head
is thin). That is why the manifest's row schema is
`[lint, count, crate_spread]` and the spread column is part of the dataset
identity: a count concentrated in one crate ranks as an anecdote, not a
population. `needless_borrow` (40 over 12 crates) is the robust head row;
`write_with_newline` (248 over 1) is a mining lead DESPITE its rank, not
because of it.

### The ecosystem head is opt-in — the disjoint finding, confirmed at source

Li et al.'s Figure 2 top-20 names are almost entirely
pedantic/restriction-group (`default_numeric_fallback`, `as_conversions`,
`arithmetic_side_effects`, `unwrap_used`, `cast_*` …) because their run used
each project's OWN `[lints]` configuration — and it is TEAMS THAT CONFIGURE
CLIPPY whose warnings dominate a configured run. At default level (this
bench), pedantic/restriction names appear only where a sampled crate opted
in (`expect_used` 4, `cast_possible_truncation` 6, `nonminimal_bool` 7 —
via published `[lints]` tables). The two histograms measure different
questions and are both needed; neither substitutes for the other.

### Distribution facts for the mining discipline

- top-1 lint 32.6% / top-5 51.6% of default-level warnings — flatter than
  Li's project-configured >50%/>80%, because opt-in lints dominate
  configured runs.
- `doc_lazy_continuation`: **8 firings over 4 crates** — the open intake
  item's "evidence-gated, unmet" gate is now MET by this histogram (plus
  sibling `doc_overindented_list_items` 11/5).
- The top NEW gap candidate: `write_with_newline` (parse-only-provable
  println→write-line shape; uncovered in the corpus despite being
  clippy-MachineApplicable — the P21 oracle lane cannot consume it without
  a corpus rule). Spread caveat above applies.
- `legacy_numeric_constants` 23/5, `manual_range_contains` 12/3,
  `partialeq_to_none` 9/3, `clone_on_copy` 9/3 — all uncovered, all with
  multi-crate spread.

## Limitations (each one a boundary of the claim)

1. **Band bias**: the sample is the top-10k-downloads window (API page
   block). Better-maintained than the median crate; the hyper-head
   (serde-class, mostly warning-clean AND clippy-curated) is excluded by
   the strata start at rank 1001. Li et al. sampled ALL latest releases —
   the two populations differ and their counts must never be summed.
2. **Platform axis**: 16/200 compile failures are mostly cross-platform
   (`core-graphics`, `kqueue-sys`, `wayland-sys`, `x11-clipboard`,
   `esp-idf-sys` — macOS/BSD/Linux/embedded-only on a Windows box). A
   Linux rerun compiles more crates and shifts counts; the manifest records
   each exclusion with its stderr tail.
3. **One configuration**: default features, host target, lib+bins. Warnings
   behind non-default features are unobserved (true of every single-config
   run, including Bench 061's).
4. **Build scripts run** during clippy — arbitrary code execution from
   third-party packages is inherent to measuring compiled warnings; the
   sample is bounded, named in the manifest, and was fetched once.
5. **Toolchain-pinned sample of a moving target**: clippy 0.1.98; the
   surface moves as clippy ships lints — same caveat class as the coverage
   report's derivation floor.

## The join (code)

- `corpus_coverage.rs`: `FreqEvidence::FiredDefault(u32)` (tier 1),
  `join_evidence` gains the third source with documented precedence
  (fired+study → `Both` regardless; any `fired_default` → `FiredDefault`,
  shadowing a lone local/study count — the shadowed count remains in its
  manifest, never summed), `CoverageInputs::default_histogram{,_provenance}`,
  `firing_with_default_evidence()`, render arms for the second provenance
  line + stale rows + the cross-tab breakdown.
- `bin/heal.rs`: `load_default_fired_histogram` — same OPTIONAL contract as
  the Bench 061 loader; absent manifest renders "default-eco: NONE joined",
  never a silent zero.
- 3 new tests (gap-closure + render, disjoint-still-live-when-absent,
  stale-row counting); `lib 1694/0` at default features; clippy clean on
  the write set. Score-bench not run: no proposer or corpus entry changed —
  the fixture corpus and drafting are untouched, so flatness is by
  construction.

## Extend executed — wave 2 (2026-09-17, same day)

The Extend protocol ran its first extension the day it was written. The
driver is now TRACKED (`scripts/sample_default_fired_histogram.py` — sample /
retally / merge subcommands; wave 1's `.tmp_run_clippy.py` throwaway is
retired). Wave 2 sampled the ADJACENT rank bands (pages 12/32/52/77/97 →
ranks 1101-1200, 3101-3200, 5101-5200, 7601-7700, 9601-9700), same filters,
same pinned toolchain (clippy 0.1.98).

**Dataset: `.benchmarks/data/094_t02/manifest.json` = waves 1+2 merged**
(population 380 sampled / **342 compiled-clean** / 37 compile_error / 1
timeout / **1334 warnings / 145 distinct lints**; `dataset_blake3
9eaab0cd57f7313613a5c4c5ba06613434ca72bf26ae942d75815536b4983591`; the
blake3 is over the manifest's canonical JSON minus the field itself,
definition pinned in the generator string). Wave-1 verdicts carried
byte-identical; `094_t01` stays as the dated wave-1 record. Merge math is
exact because the crate sets are disjoint after dedup (count/spread add per
lint). Loader repointed (`load_default_fired_histogram` REL → `094_t02`).

**Coverage-report flip: 74 of 448 → 94 of 442** default-firing uncovered
lints now carry evidence. Post-merge head (count/spread):
`missing_safety_doc` 130/4, `manual_range_contains` 121/5, **`needless_borrow`
53/20 (the widest-spread row — the robust head)**, `useless_conversion` 53/10,
`legacy_numeric_constants` 48/11, `doc_overindented_list_items` 42/10,
`doc_lazy_continuation` 27/9 — the Batch-151 pair now carries 10- and 9-crate
spread respectively, the strongest multi-crate validation that port has.
New mining-grade rows wave 2 surfaced: `needless_lifetimes` 25/9,
`unnecessary_map_or` 24/6 (now corpus-covered — Batch 150),
`useless_borrows_in_formatting` 12+23=35/17 combined, `len_zero` 18/8,
`tabs_in_doc_comments` 12/4.

### Two measurement incidents, both caught before any number was used

1. **The parser bug**: cargo's JSON carries the diagnostic under
   `message`, not `msg` — the first parse tallied ZERO lints across all ok
   crates. Caught by the known-dirty control (`akin-0.4.0`, 3 warnings in
   wave 1, 0 in wave 2 — impossible). Recovery was cheap because cargo
   REPLAYS cached diagnostics on a warm target dir (verified on the
   control): a `retally` subcommand re-ran all rows against the warm
   per-worker target dirs in ~10 min, no rebuilds. **A sampler without a
   known-dirty control is a sampler that can silently report a clean
   ecosystem.**
2. **The resume-key bug**: the resume skip compared the BARE crate name
   against versioned row keys (`name` vs `name-version`) — never matched,
   so the second invocation re-measured 122 already-measured crates. Caught
   by the concentration table printing each crate TWICE. The merge now
   dedups keep-first (duplicate measurements never double-count); the 122
   replay pairs agreed 119/122 — the 3 disagreements are heavy-crate
   boundary flapping (`chromiumoxide` timeout↔ok, `solana-runtime` and
   `sc-network-gossip` compile_error↔timeout; keep-first kept the
   conservative verdict each time). Rank drift also moved the interleave
   cut between the two fetches — the population is the 180-crates union,
   recorded in the manifest's `selection_rule` + meta note.

Wave-2 standalone facts (180 unique crates, 158 ok): 573 warnings, 85
distinct lints, 50/158 dirty — the wave-1 shape (median 0 warnings/crate,
thin head) replicates at +80% population. The extend floor held: 342 ≫ 150.

## Extend executed — wave 3 (2026-09-17, same day)

The second extension, hours after the first — the rank-band ladder moved
one page deeper per stratum (pages 13/33/53/78/98 → ranks 1201-1300,
3201-3300, 5201-5300, 7701-7800, 9701-9800), same filters, same pinned
toolchain (clippy 0.1.98, verified byte-identical before launch). The
pre-flight known-dirty control re-ran first: akin-0.4.0 → exactly its 3
recorded warnings, end-to-end through the tracked driver's own functions.

**Dataset: `.benchmarks/data/094_t03/manifest.json` = waves 1+2+3 merged**
(population 580 sampled / **501 compiled-clean** / 78 compile_error / 1
timeout / **1801 warnings / 164 distinct lints**; `dataset_blake3
dd1bebee542d787eca4c60649e309534f9de340d22604ed590559be730b14d77`).
Wave-3 standalone: 200 unique crates (159 ok / 41 compile_error), 467
warnings, 75 distinct lints. Loader repointed (`REL` → `094_t03`).

**Coverage-report flip: 94 of 442 → 110 of 442** default-firing uncovered
lints now carry evidence (+16). Post-merge head: `needless_borrow` **92/30**
(was 53/20 — the widest-spread row strengthened +73%), `missing_safety_doc`
140/5, `manual_range_contains` 121/5, `doc_overindented_list_items` 68/13,
`useless_conversion` 62/13, **`redundant_field_names` 58/9 (wave 3's fresh
mining-grade row — 37 of its count arrived with this wave)**,
`legacy_numeric_constants` 55/15, `needless_return` 38/15,
`doc_lazy_continuation` 38/13, `needless_lifetimes` 36/12.

### The wave-3 measurement incident — the resume prefix-collision

The run was killed once (background nohup did not survive its launching
shell on Windows/MSYS — the sampler's resume path got its first real
cross-invocation test). It resumed and completed 199 rows... and the
reconstruction diff (re-fetch the same pages, replay the cut, diff against
the file) found the 200th missing: **`gsk4` was silently skipped** because
done key `gsk4-sys-0.11.4` satisfies `startswith("gsk4-")`. The wave-2
resume fix (bare-name → prefix-match) over-corrected: the candidate carries
BOTH name and version, so the skip now matches the exact constructed key
`f"{name}-{ver}"` (also O(1)) — closing both the wave-2 bug (bare name
never matching) and the wave-3 bug (prefix over-matching). The lost crate
was measured through the same driver functions and appended; every number
above is post-repair. The incident ledger now reads: wave 2 — parser key
bug + resume-key bug; wave 3 — resume prefix-collision. All caught before
any number was used, each by a different control (known-dirty crate,
duplicate rows in the table, reconstruction diff).

## Extend executed — wave 4 (2026-09-17, same day)

The third extension (Plan 140). The rank-band ladder moved one page deeper
per stratum again (pages 14/34/54/79/99 → ranks 1301-1400, 3301-3400,
5301-5400, 7801-7900, 9801-9900), same filters, same pinned toolchain
(clippy 0.1.98, verified byte-identical before launch). Pre-flight
controls: the known-dirty control re-ran first (akin-0.4.0 → exactly its 3
recorded warnings, end-to-end through the tracked driver's own functions),
and the wave-3 lesson was applied by running the reconstruction diff
BEFORE the merge, not after.

**Dataset: `.benchmarks/data/094_t04/manifest.json` = waves 1+2+3+4
merged** (population 780 sampled / **663 compiled-clean** / 116
compile_error / 1 timeout / **2402 warnings / 186 distinct lints**;
`dataset_blake3
296cf4d747f85ba94c23221ad74e0fc458cc7f63f483e8fa04f5734bc4d2f6bd`).
Wave-4 standalone: 200 unique crates (162 ok / 38 compile_error), 601
warnings, 90 distinct lints — the strongest wave yet by head-row yield.
Loader repointed (`REL` → `094_t04`). Reconstruction control: 499 fetched,
base_skip=0 (no cross-wave overlap this fetch), expected 200 = file 200,
no missing, no extra.

**Coverage-report flip: 110 of 442 → 129 of 442** default-firing
uncovered lints now carry evidence (+19 — MORE than wave 3's +16; the
diminishing-returns estimate was beaten). Post-merge mining-grade head
(count/spread): `needless_borrow` **150/39** (was 92/30 — but now
**Coverage-report flip: 129 of 442 → 104 of 395** (the denominator moved — the 0.1.99 driver's own default-firing uncovered population shrank as the corpus and the driver evolved; the comparable axis is the EVIDENCE count: 92 → 104 evidence-carrying uncovered default-firing lints, +12) — the wave-5 numbers live in the §Extend wave-5 block below; this line stays the wave-4 record.

## Extend executed — wave 5 (2026-12-30, plan 661 — the stale-flag refresh at the pinned 0.1.99 driver)

The [RE-RANK row](../.distill/001_mining_queue_snapshot.md) (2026-12-30) stale-flagged BOTH evidence
histograms ("counts RANK, they do not measure today") and named this refresh:
Bench 061 was captured at cargo 1.97 (2026-08-30), Bench 094 at clippy 0.1.98
(2026-09-17), while the pinned driver is 0.1.99 (`b940084d7e`). Wave 5 is the
0.1.99 re-capture — same Extend protocol, one page deeper per stratum (pages
15/35/55/80/100 — page 100 the API's last), same filters, `--base-manifest
094_t04`, the tracked driver at `RUSTUP_TOOLCHAIN=1.99.0`.

**Pre-flight:** the known-dirty control re-ran first (akin-0.4.0, cold target,
the tracked driver's own tally form → **5 warnings at 0.1.99 vs the 3
recorded at 0.1.98** — `empty_line_after_doc_comments`, `question_mark`,
`let_and_return` carried + **`manual_inspect` and `some_filter` are NEW-FOR-
THIS-CRATE at 0.1.99**; the +2 delta is the drift this wave measures, disclosed
not patched). The wave-4 lesson applied: the reconstruction diff ran BEFORE
the merge (498 candidates fetched, 40 dedup-skipped vs t04, **200 sampled =
200 file rows, 200 unique, cross-wave overlap 0**, meta pages [15,35,55,80,100]).

**Wave-5 standalone: 200 unique crates (174 ok / 26 compile_error / 0
timeout), 1,397 warnings, 85 distinct lints.** Sample wall 7.4 min at 6
workers (m3, AC, load ~4/16).

**Dataset: `.benchmarks/data/094_t05/manifest.json` = waves 1+2+3+4+5
merged** (population 2,492 candidates / **980 sampled / 837 compiled-clean** /
142 compile_error / 1 timeout / **3,799 warnings / 202 distinct lints**;
`dataset_blake3 eb3595c33cd1842dd9646d26396da38b6f48d1792cc37e4e32607a7f5a71e2db`).
Wave-1 verdicts carried byte-identical; merge math exact (crate sets disjoint
— overlap 0 verified from the file side). Loader repointed (`heal.rs` REL →
`094_t05`; the corpus_coverage doc block same commit).

**The 0.1.98→0.1.99 drift rows (the reason this wave exists):**
- `enum_variant_names` **196/4** and `question_mark` **202/9** are the new
  top heads — both were minor rows at 0.1.98 (the t04 histogram carried them
  at 22/2 and 42/6); the 0.1.99 gate re-armed both across the sample
  (enum_variant_names' spread 2→4, question_mark 6→9).
- `needless_borrow` **201/46** (was 150/39) — still the widest-spread row;
  `needless_borrows_for_generic_args` **183/9** (was 20/6) — the pair's TWO
  DISTINCT keys both live at 0.1.99 (the re-rank's key-drift claim REFUTED:
  the corpus's `needless_borrow` rule keys the live emission — probe receipt
  in plan 661).
- `result_large_err` **75/2** and `empty_docs` **70/3** join the head (both
  near-zero at 0.1.98); `manual_slice_size_calculation` 18 (corpus-covered —
  the plan 620-family rule now carries default-eco evidence), `map_flatten`,
  `ptr_eq`, `nonstandard_macro_braces`, `new_ret_no_self`,
  `redundant_slicing`, `indexing_slicing`, `iter_overeager_cloned`,
  `deprecated_cfg_attr`, `double_must_use`, `needless_doctest_main` are the
  fresh 0.1.99 rows (16 lints fresh vs t04, ZERO dropped — monotone).
- `missing_safety_doc` 349/9 (was 186/6) — still the absolute top, still
  doc-authoring (the standing skip).

**Coverage-report flip: 92 → 104 of 395** default-firing uncovered lints now
carry evidence (+12; the fresh 0.1.99 rows land in the join immediately —
`manual_slice_size_calculation` 18, `map_flatten`, `ptr_eq`,
`nonstandard_macro_braces`, `new_ret_no_self`, `redundant_slicing` now
evidence-carrying). Post-merge head (count/spread): `missing_safety_doc`
349/9 (skip standing), `enum_variant_names` 196/4, `question_mark` 202/9,
`needless_borrows_for_generic_args` 183/9 (type-blind standing),
`result_large_err` 75/2, `empty_docs` 70/3, `result_unit_err` 36
(architectural standing), `useless_borrows_in_formatting` 33 (review-only, [Plan 663](../.plans/663_format_borrow_rescreen.md) reproduced a MachineApplicable edit that fails E0277 on 0.1.99),
`len_zero` 23/13 (DUPLICATE standing). **ZERO dual-evidence rows still** (the
Bench-061 half is the local histogram over this stack's own repos — its
refresh is a separate lane; the 0.1.99 refresh here covers the default-eco
half only). The pack-19 standing verdicts survive the refresh unchanged in
direction (the heads' identities moved, their adjudications did not).

### The wave-4 pre-launch incident — the cross-wave base-dedup was dead code

Auditing the sampler for wave 4 found the cross-wave base-dedup in
`cmd_sample` compared the candidate's BARE name against the base
manifest's VERSIOND per-crate keys (`"akin-0.4.0"`) — never a match, so
the dedup had never fired in any wave. Wave 3's "0 base collisions" was a
fetch with no boundary overlap, not the dedup working. Wave 4 samples
pages ADJACENT to wave 3's across three prior fetches taken at different
times — rank drift makes a boundary overlap realistic, and an undeduped
re-measure would have been DOUBLE-COUNTED by `cmd_merge` (whose exactness
premise is "crate sets are disjoint"), silently corrupting every per-lint
count/spread the overlap touched. Same defect class as the wave-2/wave-3
resume-key incidents — the third place names meet. Fixed with the same
exact constructed-key law (`f"{name}-{ver}"` vs the base's versioned
keys), PLUS a merge-time guard: `cmd_merge` now HARD-REFUSES (exit 1,
naming rows) on any partial row already in the base — the disjoint-set
premise enforced, not assumed (the merged manifest's own selection_rule
text already claimed it). Both arms probe-tested against t03 as base
before launch (base crate at its recorded version → skipped; fresh name →
passes; refusal fires and names the row). Residual, accepted and
documented in-code: a same-crate-NEW-version re-entry (rank drift + a
release bump inside the window) creates a distinct-version row — a
genuinely distinct published artifact — not a duplicate count. The
incident ledger now reads: wave 2 — parser key bug + resume-key bug; wave
3 — resume prefix-collision; wave 4 — the dead cross-wave base-dedup,
found by audit BEFORE it could bite, each incident caught by a different
control (known-dirty crate, duplicate rows, reconstruction diff, and this
one by reading the code against the manifest's claimed provenance).

## Extend protocol

Re-run the sampler against fresh crates.io pages (or wider strata via the
data-access dumps when the API block is bypassed) and regenerate the
manifest with the same schema; re-pin the blake3 in this doc; re-run
`cargo heal --coverage-report`. The population floor that matters is
`compiled_clean` — a rerun that lands far below ~150 crates is a sampling
regression, not a quieter ecosystem.
