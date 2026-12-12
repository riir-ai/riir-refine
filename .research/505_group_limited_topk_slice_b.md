# Research 505 — Batch 496: the group-limited top-k slice B (tensorfold b9adcc3b + the Research-503 named face clusters)

**Status:** RECORD — LANDED (Batch 496, Plan 473, claim zed-5259a06f@amo epoch 1797049090 discharged by the landing commit).

## Scope (from Research 503's pool-state accounting)

The 11-13 delta-sweep pool's strongest remaining staged row, deliberately left by both sibling lanes, plus the two face clusters Research 503 named as the follow-up slice's material:

- **R1 — tensorfold `b9adcc3b7` #850 step 2** ('cuda moe glue: group-limited selection in the sigmoid score form', MIT, commit-dated 2026-11-06): two-stage group-limited top-k — score each group by the SUM OF ITS TWO BEST values, keep the `keep` best groups (lower group on ties), the rest go to −inf, then in-group picks; a typed pre-launch refusal list; SASS identity for ungrouped kernels.
- **F1 — the deterministic tie-selection pair**: uzu f271cdf lowest-column / tensorfold 71db94b9 lane-highest / b9adcc3b group-lowest — each site pins its own, the Issue-940 doctrine. Count-neutral face on `deterministic-scan-tie-rank-replaces-atomic-compaction` (entries_gpu_187).
- **F2 — the NaN-at-selection keep-vs-sanitize cluster**: llamacpp 10d4846 / tensorfold 80e0fd72 / vllm 0f0b352d / wgpu 4fe54b0 / CONTRAST cubecl 02fb15a deliberate-keep. Count-neutral face on the sec Numerics host (`excluded-sumexp-complement-cancellation`, entries_04).

## T0 receipts

- Clone `.raw/b496-tf` (blobless) 2026-12-12; **tip `903c7d8b4`** — drift past the pool pin `952b54b2` disclosed; all three pins are ancestors of main and resolved in-clone (the one explicit-ref fetch error was benign — the clone carried the objects).
- `b9adcc3b7bf40a40badf62572809797b88f70e6d`: full body + three diffs read (moe_glue.cu keep_groups/score_warp/tf_moe_topk_sigmoid_score_groups; moe_glue.zig Route.groups/keep + checkGroups + the refusal host test; contract_moe.zig keepGroups + the near-tie band `low - high > 0x1p-18 * (|low| + 1)` + the planted control + the f64 oracle). Both staged quotes byte-exact in the body.
- `71db94b9f91e87ea380bd2a128b436e34d085185`: title byte-exact ('a planted control for the tie rule (the highest lane among equal groups), red on the tie rows') — the whole body IS the tie rule, single-source lane-level-highest.
- `80e0fd72c`: title byte-exact + diff read (pickBest non-finite typed refusal + the failure-only dual-download diagnostic `badRow`).
- API title reads byte-exact: llamacpp `10d4846a572a` 'sanitize post-bias NaNs in MoE selection (#31005)', vllm `0f0b352dd61b` '[Bugfix][Spec Decode][XPU] greedy_argmax: treat NaN as -inf on the torch fallback (#64897)', wgpu `4fe54b0207a2` '[spv-out] Replace NaN cube sample coordinates with zero (#10905)', cubecl `02fb15a31071` 'fix(tile): monoid Max and Min keep NaN; strided fragment loads (#2035)'.

## T1 dedup table

| Vocabulary | Hits | Read verdict |
|---|---|---|
| group-limited | 0 owners | — |
| two best / best-2 | 0 owners | — |
| grouped top-k | 0 owners | — |
| keep_groups / keep best groups | 0 owners | — |
| group selection | 3 files | entries_gpu_135 (sampler rule-class specialization), entries_gpu_13 (bitonic selection), entries_gpu_104 (**grouped-expert routing — the owner**) |

**THE T1 FINDING (the batch's decisive adjudication):** the 11-13 sweep's grep sample missed **entries_gpu_104** (B250, llama.cpp `f2f667b0` #29181) — it owns the GROUP-SCORING MECHANISM (top-2-sum per group, keep best groups, mask −inf) as a GRAPH-FUSION with pattern-match admission. The staged row's dedup note anticipated re-adjudication ("the batch lane's T1 re-adjudicates"); the T1d grep the sweep stood was sampling-narrow, the exact miss class the discipline warns about. THE LANDING: the mechanism is CITED, never re-owned. The rule lands on the three atoms gpu_104 does not carry: (a) the typed PRE-LAUNCH route-contract battery at the host dispatch seam (route shape validated before launch, vs gpu_104's runtime matcher-side refusals); (b) the template-default SASS-identity clause (a new instantiation beside the ungrouped kernels, bytes pinned — gpu_104's fusion changes the kernel by construction); (c) the near-tie group-cut oracle skip (determinism guarded at the contract, not the kernel). Rule: `group-limited-selection-typed-route-refusals-sass-identity` (D), full in-rule adjudication both directions with gpu_104 (compose: a fused graph whose route was admitted by the typed seam can coexist).

## Fixture verdict

`corpus/fixtures/b496_fixtures.rs` — 6 tests, standalone `rustc --edition 2021 --test` debug AND −O green, zero warnings. **The gate caught FOUR authoring defects en route** (all instructive, recorded):
1. `sel.len` field-vs-method (Rust fix-space).
2. The hex-float literal `0x1p-18` — Rust refuses the suffix; `2_f64.powi(-18)`.
3. **The expert-vs-group mask indexing** — the returned kept-mask is EXPERT-indexed; two arms asserted it GROUP-indexed (`kept[0] && !kept[1]` on a 4-expert mask) and inverted. The source's own oracle is expert-indexed too (`kept >> (e / gs)`); the assertions rewritten to whole-mask equality.
4. **Two misfit-table arms where the source's single typed error collapses axes the fixture separates** — the source's `RouteOutOfRange` covers range/divisibility/floor/capacity in ONE error, so its misfit table `.{128, 1}` fires the range ceiling first; the fixture's per-misfit messages are its own refinement, and the arms were rebuilt to isolate each axis (32 experts/32 groups for the floor, 8 groups keep 2 top-k 65 for the capacity).

## Gates

kernel_opt corpus 548/0 (the +1 embedded-test count); kernel lib 596/0; full default lib 4171/0; health_views 7/0 (kernel 1199 + total 2150 pins); sec 80/0; clippy −D default + no-default clean (4 doc-backtick mechanicals healed en-route — and the F2 host corrected entries_03→entries_04 in the doc, the note-vs-file mismatch the backtick lint surfaced); pins_manifest --write (kernel 1199, the ONLY delta); retrieval floor gate PASSED (latent lane, 39.3 s); rustfmt on every touched file.

## Count web one-landing

pins_manifest.json (1198→1199) · AGENTS §Role (1198→1199) · README domain table · .docs/11_domains/kernel_opt.md (the B496 row + the missing B494 row backfilled, facts cited to its landing commit `2725d784`) · health_views (kernel 1199 + total 2150) · router total (1198→1199) · tests.rs count chains ×5 + the Dispatch row 308→309 · mod.rs D-category membership + the A/D header consolidation (the D header was DOUBLE — a stale 304 + a stale 303 from sibling landings — consolidated to one 309 header, the A header 222→225 matching tests.rs) · the sec count chain untouched (135, the face count-neutral).

## Session

zed-5259a06f@amo, epoch 1797049090 (claim 2026-12-12T04:18Z `137fdd14`; T0–T6 same lane). NOTHING INVENTED — every quote read at the pinned clone or the live API this session.
