# BytePatch — fuzzy rule recovery for `cargo refine` (research)

**Status:** PUBLISHED 2026-12-17 — research note, NOT serving. Rendered from
the ` ```gfflow ` block below by reflex-site `scripts/render_flows.py` into
riir-dapps `cloudflare/kat-service/src/assets/refine_bytepatch_flow.svg` +
`refine_bytepatch_flow_m.svg` (inlined on refine.riir.ai `#bytepatch`), same
bytes beside this doc. Live work: [Issue 289](../../.issues/289_bytepatch_fuzzy_rule_recovery.md).

The public chart reads the selected-file counts from the pinned replay JSON.
The flow diagram shows the research status separately.

## Hexadecimal grouping

Teaching note for [the public BytePatch section](https://refine.riir.ai/#bytepatch).

**Finding the rule and writing the edit are separate steps.** The matcher
can suggest `unreadable_literal` and still leave a warning in place if the
rewrite only handles decimal digits. In Rust, `0x100000001b3` and
`0x100_0000_01b3` express the same integer. Starting at the right and
grouping four hexadecimal digits at a time leaves the first group shorter.
No leading zero is needed. Keeping the exact digits also gives us a simple
check on the edit. Removing the inserted separators must restore the input.

There is a limit to that argument. `stringify!(0x100000001b3)` observes
the spelling itself. The expression visitor leaves macro token streams
alone. The rewrite in `fdf8aab37` targets ungrouped hexadecimal integers
with at least six digits, preserving case, leading zeros and suffixes.

### What changed on disk

The public chart (riir-dapps `babfcf6f6`, `src/data/bytepatch_replay.json`)
uses the selected-file experiment recorded in `54fba3bb`. The aggregate
history in `.refine/blueprint_history.jsonl` lacked diagnostic locations,
so we regenerated Clippy diagnostics from the pinned source. Selection
required a matching top-five addition. These are six-rule counts across
the same 90 files from one project.

| Step | Warnings remaining | Additional warnings cleared |
|---|---:|---:|
| Before fixes | 1,138 | — |
| Existing opt-in healer | 39 | 1,099 |
| Fuzzy reranking | 39 | 0 |
| Hexadecimal grouping trial | 21 | 18 |

No new diagnostic appeared in the grouping trial. The two chart scales
show the full population and the last 39 warnings separately.

### Installing the fix

[riir-refine 0.6.1](https://crates.io/crates/riir-refine/0.6.1) ships the
hexadecimal rewrite. The pedantic lint group is opt-in. Preview with
`cargo refine --groups pedantic --domain clippy path/to/file.rs`.

```sh
cargo install --locked riir-refine --version 0.6.1
```

Registry tag `cratesio-riir-refine-0.6.1` points to `25d3a48887bc`, a
cherry-pick of `fdf8aab37` onto the published 0.6.0 tree `9913bcc52cb1`.
The isolated publish script reused the previous registry lock with only
the root version changed. The standalone build and locked dry run passed.
The registry build emitted warnings including feature names removed by
packaging. The published archive comparison covered all 746 files. Only
the proposer, root version fields and build stamp differed. The release
CLI grouped a suffixed hex integer and preserved the spelling inside
`stringify!`. Both versions of the sample compiled and printed identical
output. The 90-file experiment predates publication and used a separate
trial, not an end-to-end test of this release.

**Evidence and scope.** In the selected-file experiment below, reranking
found no additional confirmed fixes after the opt-in healer ran. Grouping
hexadecimal digits separately cleared 18 of the 39 remaining warnings.
We then tested the compiled proposer on an unedited archive of the same
project (riir-ai `f34343026`). On lines flagged by Clippy, we accepted only
proposals matching an independent separator-only transformation. Of 304
lines with hexadecimal warnings in 98 files, 274 changed in 91 files. The second
locked, offline workspace all-target Clippy 1.99 run (all, pedantic, nursery)
cleared 274 warnings and left 30 hexadecimal lines flagged. Examples left
untouched include `assert_eq!` and `vec!` arguments and the already
separated `0xDEADBEEF_CAFEBABE`. One existing
`cast_precision_loss` moved three columns because three separators preceded
the cast. No new warning remained after matching the source. These counts
overlap the selected-file trial and must not be summed. This tests rewrite
coverage with known locations, not automatic discovery or runtime behavior.

**Fact check, 2026-12-19.** Claude returned PASS on the educational draft
for grouping arithmetic, sample scope and attribution using the supplied
selected-file evidence. The later workspace counts above come from the
local replay. Pixel and PixelOmni inspired the proposed byte reader.
We did not train BytePatch. Public section source in riir-dapps `d9b24a5`.

## The question

The latent matcher (`src/draft/latent_matcher.rs`) retrieves candidate rules
for a code span, then the structural check, the compile gate and your review
decide. Some applicable rules never enter the pool, or rank too low. Can a
small model that reads the span's **raw bytes** (no tokenizer — the BytePatch
engine, katgpt-rs Research 710) name the missing rule family, or say "clean",
and recover verified hits the matcher missed — at a fixed review budget,
without losing a hit the matcher already finds?

The bar is NOT the matcher alone. A cheap deterministic recovery control
(no learning) is measured first; BytePatch must beat that control. A tie
favours the simpler method.

## The flow

Single-product flow: every lane wears the Refine accent; labels tell them
apart. Steps 3b.x are the offline research lane — none of them runs inside
the shipped `cargo refine`.

```gfflow
file  = "refine_bytepatch_flow.svg"
title = "Fuzzy rule recovery with BytePatch (research, not serving)"
accent = "refine"

[[lane]]
id = "me";  label = "Your machine · cargo refine"; note = "the shipped path"; color = "refine"
[[lane]]
id = "lab"; label = "Research lane"; note = "offline replay · not serving"; color = "refine"

[[step]]
id = "span"; n = "1"; lane = "me"; col = 0
title = "A code span"; body = "a piece of your Rust the dry run reads"
status = "live"
[[step]]
id = "match"; n = "2"; lane = "me"; col = 1
title = "Retrieve rules"; body = "the matcher ranks candidate rules for the span"
status = "live"
[[step]]
id = "hit"; n = "3a"; lane = "me"; col = 2
title = "Rule in the pool"; body = "the usual path, unchanged"
status = "live"
[[step]]
id = "ctl"; n = "3b.1"; lane = "lab"; col = 2
title = "Simple control"; body = "Rules widened the pool but displaced a correct hit."
status = "tested"; note = "offline"
[[step]]
id = "bytes"; n = "3b.2"; lane = "lab"; col = 3
title = "Byte scores"; body = "Too few independent misses to train the model."
status = "deferred"; note = "no training"
[[step]]
id = "win"; n = "3b.3"; lane = "lab"; col = 4
title = "Does it win?"; body = "More verified fixes, no lost hits, within budget."
status = "unproven"
[[step]]
id = "gates"; n = "4"; lane = "me"; col = 5
title = "Same gates"; body = "structural check, compile gate, your review"
status = "live"

[[edge]]
from = "span"; to = "match"
[[edge]]
from = "match"; to = "hit"; label = "found"
[[edge]]
from = "match"; to = "ctl"; label = "missed"
[[edge]]
from = "ctl"; to = "bytes"
[[edge]]
from = "bytes"; to = "win"
[[edge]]
from = "hit"; to = "gates"
[[edge]]
from = "win"; to = "gates"; label = "only if it wins"
```

## Where it stands (2026-12-19, Issue 289)

- **T1 coverage census** at `d2322b767`: of 2,128 historical spans, 1,066
  carry at least one lint the clippy seed corpus knows (six repositories);
  vocabulary coverage only — not proposability or ranking.
- **Deterministic control** (five-source regression set): top-one misses
  261 → 227, top-five misses 199 → 157. On three fresh sources both guards
  rescued the same single miss; the lower bound on improvement was zero.
- **Applicability** (`fa91fe4d2`). The clean vector ranked first but
  produced no edit. Both boolean byte conversions also ranked first and
  produced no edits. The counting example triggered the packing rule.
  Its packed sibling stayed untouched. Callers must supply zero-padded
  words for the transformed signature.
- **Documentation recovery** (`ef546626e`). The proposer now leaves
  single-line Markdown reference definitions alone. On a paired replay
  this removed the only unsupported typed-path addition and preserved all
  12 symphonia-core additions. Only one of three sources gained.
- **Trait methods remain excluded.** The offline use_self probe found
  many Clippy matches inside trait methods. A local type can shadow the
  implementing type. Replacing its name with Self changed the observed
  result even though both versions compiled. Require name resolution
  before considering that extension.
- **Two-rule scan passed the 10% ceiling.** In the same 12 balanced
  release rounds on amo (e03df757), median overhead was 11.70% with
  deferred policy parsing and 3.37% with shared syntax trees. Both
  produced identical rankings across 3,548 spans including duplicates.
- **The original five-rule scan exceeded the ceiling.** With both package version
  checks included, median overhead on amo (55d7c07c) was 67.17% with
  reparsing and 59.10% with shared syntax trees. Both variants made
  seven additions and agreed on every ranking. All 12 rounds exceeded
  budget. Keep the expanded control offline.
- **Ordered batching still exceeded budget** (amo 391bee22). One process
  per scan reduced median paired runtime by 25.59% against unbatched
  resolution. Overhead against the incumbent was 18.78% across 12 rounds.
  All 3,548 rankings and seven additions matched. Neither version floor
  admitted a file, so this run covers rejection cost only.
- **Overlapping policy checks passed both cost tests** (amo
  b6b4c895). A temporary Clippy MSRV of 1.58.0 admitted 315 files per
  rule. Both five-rule scans agreed on all 3,548 rankings and 47 additions.
  Median overhead was 7.13% against the incumbent, with 12 of 12 rounds
  below 10%. The process-checked repeat with no eligible
  files (amo b9cb6b20) measured 4.87% median overhead, with all 12 rounds
  below 10% and identical rankings and seven additions. These comparisons test runtime and parity.
  The six-source transfer check below measures misses separately.
- **Transfer remains inconclusive** (amo 81a8b4d8, freeze 20d165e3).
  On 55 Clippy-positive spans across six crates, top-one misses were
  34 / 32 / 30 and top-five misses 25 / 23 / 22 for incumbent / two
  rules / five rules. No verified hits were lost. Only roxmltree improved
  over two rules. The paired lower bound was zero at both depths against
  both comparators. Attribution replay 469f880d found all five rescued
  rules absent from their respective retained pools. Three spans gained
  `use_self`. Only `uninlined_format_args` in the roxmltree ast and stats
  examples improved on two rules. Keep the five-rule control offline.
- **Edit replay passed on the tested inputs** (amo 284ba059). All 332
  tests passed before and after the five edits. The 57 changed lines
  cleared 51 use_self and six formatting warning sites with no new sites.
  Both XML examples preserved output and exit status on three inputs each.
  One version-compare span accounted for 49 sites. Two constructor
  warnings remained in the recovered rand_core span.
- **Ten fresh sources failed the transfer gate** (amo 48739ba1 and
  c33334a2). Two builds failed. The eight completed scans left 380
  top-five misses. With the correct labels, two spans had an eligible
  edit and an available slot at both depths. They cleared three string
  literal warnings in ec4rs and one numeric literal warning in libbz2-rs-sys.
  Two additional use_self suggestions in utf8_iter cleared no warnings.
  All 40 tests in these three crates passed before and after. Keep training
  stopped and recovery offline.
- **Constructor regression passed offline** (amo 53e93516). Suppressing
  struct literal evidence in lifetime-parameterized impls restored both
  unmatched utf8_iter rankings to the incumbent. All other 2,161 rows were
  identical. No verified hit was lost. This preserves the observed gains
  while leaving gaps in source coverage.
- **Guarded recovery passed the 10% cost ceiling** (amo 739bf7cf).
  Median overhead versus the incumbent was 4.64% by default and 7.20%
  with MSRV 1.58. The worst rounds reached 5.16% and 7.83%. Guarded
  and unguarded recovery agreed on all 3,548 rankings in each scenario
  with 7 and 47 additions respectively. See the [paired measurements
  and host conditions](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#guarded-release-result).
- **Six-rule recovery remains experimental.** Require every literal edit to
  have at least six leading decimal digits in an integer or fractional part.
  Skip semicolon recovery when any edited expression ends in a closing brace.
  These checks removed five unmatched suggestions while keeping 13 top-one
  and 14 top-five rescues over guarded five on 14 projects (amo c92ef027).
  Three missing builds failed the 17-project gate. See the [frozen follow-up](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#independent-six-rule-transfer-freeze--2026-12-18-gmt7).
- **Training stopped at the support check.** On twelve reused crates,
  three extra rule families recovered nine previously missed spans over
  the two-rule control. Ten proposed edits cleared eleven distinct lint
  sites. The remaining top-five misses had no policy-eligible edit from
  the tested proposers even with the correct labels supplied. This is
  an exploratory ceiling on these spans. BytePatch was never trained. Results write back to katgpt-rs Research 710
  (Issue 289 T5), negative or not.

## Scope and logging checks

In `9de205f40`, the ordinary `use_self` proposer skips a block if
a local item or import could bind the impl name. The binding applies
even before its declaration. For example, an inner enum named
`Fields` can have tuple constructors while the enclosing `Fields`
uses named fields. Rewriting the inner constructors to `Self` targets
the enclosing type. Independent sibling blocks remain eligible.

For offline recovery under `latent_retrieval`, apply
`uninlined_format_args::recovery_match(file, logging_active)` only
when inserting an absent rule, reusing the parsed span. Pass `false`
unless the caller has established argument expansion for **every**
affected logging call. A Cargo feature name alone cannot establish
this for an arbitrary macro. A mixed span with an unverified logging
edit must abstain because insertion authorizes the whole rule.
Diagnostic-backed format edits retain their existing behavior.

On the [next independent cohort](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#guarded-transfer-results),
five and six rules produced identical rankings on 529 spans across
11 projects. Both recovered four top-one and ten top-five misses over
baseline. Five more projects failed to build, leaving the full test
incomplete. The sixth rule remains experimental.

A [second sample](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#paired-transfer-on-the-15-eligible-archives)
screened 18 archives for build compatibility before scoring. All 15
eligible projects built, but three had no positive spans. The only two
gains over five rules came from duplicate allocation code in one project.
Even among the 12 projects with positives, the paired support test failed
at both rank one and rank five. Keep the five-rule control for comparison.

The allocation replay (amo `19d5f0b1`) verified that the proposer only
inserted digit separators. Six Clippy findings cleared with no new sites,
the same nine tests passed and all 375 bytes of example output matched.
The duplicated code still contributes just one independent project.

In the earlier cohort, both iri-string 0.7.10 examples used the same
million-iteration loop bound. Adding digit separators cleared both
`unreadable_literal` findings without adding a Clippy site. The same 93
tests passed before and after (amo `c22a7456`). Both examples ran silently.
This replay verifies the edits without adding independent ranking evidence.

The [32-archive replay](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#frozen-32-results-and-legacy-panic-guard)
found two unsupported format suggestions in rust-ini. Its minimum Rust
version permits captured format arguments, but its 2018 edition treats
a single panic string literally. Offline recovery now abstains when an
edit would change a `panic!`, `assert!` or `debug_assert!` message without
edition evidence. Replaying the guard from `1dce2314b` cleared both
unmatched sites and preserved all 25 projects’ comparison counts.
The coverage check still failed because security-framework-sys had
no positive spans. This guard applies only to offline recovery. The timing
below predates it. Six rules still lack independent support over five.

In the same sample, the four extra numeric recoveries cleared 90
`unreadable_literal` sites without introducing a new Clippy site (amo
`4ec05792`). The same 11 library tests passed before and after. Of those
90 sites, 88 came from coreaudio-rs and two from guillotiere. Only
coreaudio-rs improved at rank one. Both improved at rank five.

## Frozen six-rule timing

The [paired release run and host record](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#frozen-six-rule-cost-verdict)
showed 5.29% median overhead at default settings and 7.56% at MSRV 1.58
against the incumbent. The worst of 24 rounds reached 8.28%, below the
10% ceiling. All 3,548 rankings matched the independently parsed six-rule
reference in each scenario. Independent project support still failed.
Keep five as the comparison control and leave recovery offline.

## Cargo dependency files and recovery eligibility

The [offline policy reader](../../scripts/recovery_msrv.py) uses Cargo
target roots and rustc dependency files to identify each file's owning
package. It merges evidence across layouts before checking the minimum
Rust version. A file with multiple owners stays ineligible.

Cargo 1.100.1 placed dependency files under
`debug/build/<package>/<hash>/out/` in two projects. Reading only the
earlier locations missed 177 of 315 eligible paths per rule at MSRV 1.58.
The [five-project comparison](../../.issues/289_bytepatch_fuzzy_rule_recovery.md#cargo-layout-parity)
verified exact path equality after `38604dfb0`, including empty results
under default settings. The frozen timing binary embeds the earlier reader.

## Replaying the lifetime guard

Apply [the diagnostic patch](use_self_recovery.patch) to a disposable
riir-refine checkout at `72cd8318f`. In the offline candidate loop, after
structural instantiation and reachability, require
`use_self::recovery_match(code, file)` only for an absent `use_self`
candidate. Reuse the parsed span. Continue to apply the existing version,
item, lint and slot checks. The normal proposer keeps its original behavior.

Clippy 1.99 flagged the concrete return type in all ten fixtures. Only
the four without a lifetime argument on the impl type also triggered on
the constructor. The guard skips literal paths with a direct lifetime
argument on the impl type, while visiting their children and retaining
type-position evidence. It filters the evidence used for insertion.
It does not filter individual edits within an admitted span. Verify the
actual edit against Clippy before counting a fix.

## Credits — the original work (Python) and the reference ports (Rust)

All credit for the idea, the model and the reference numbers belongs to the
Pixel authors.

| Repo | Language | Role |
|---|---|---|
| [Summer110622/Pixel](https://github.com/Summer110622/Pixel) | Python (PyTorch) | the original "text as RGB pixels" model + the chain-rule RGB head (MIT) |
| [Summer110622/PixelOmni](https://github.com/Summer110622/PixelOmni) | Python (PyTorch) | the original multimodal extension — no tokenizer (MIT) |
| [katopz/pixel-rs](https://github.com/katopz/pixel-rs) | Rust | zero-dependency port of Pixel (upstream `9c9b829`); frozen reference |
| [katopz/pixel-omni-rs](https://github.com/katopz/pixel-omni-rs) | Rust | zero-dependency port of PixelOmni (upstream `1225dbc`); frozen reference |

## Siblings

- riir-rethink `.docs/10_bytepatch/bytepatch_escalation_check.md` — the
  escalation-check lane (closed: no safe threshold, Bench 121).
- riir-ai `.docs/04_supergoat_candidates/pixel_rgb_bytepatch.md` — the
  cross-repo candidate page.

### Ranked hits versus additional fixes

In the Issue 289 riir-ai replay (`f34343026`), six-rule retrieval recovered
99 top-five misses against the incumbent ranker. The installed opt-in
healer already cleared 1,099 of 1,138 six-rule diagnostics across the 90
selected files. Reranking produced zero additional confirmed top-five
fixes. A separate hexadecimal separator trial cleared 18 of the remaining
39 without adding diagnostics. Count that gain under proposer coverage.
The ranking gate still failed on unmatched and displaced rules.
