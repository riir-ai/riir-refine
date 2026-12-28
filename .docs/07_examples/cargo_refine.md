# cargo-refine — the unified fixing CLI (Plan 005 Phase 2 + Phase 6 T6.1/T6.4)

**Source:** [`src/bin/heal.rs`](../../src/bin/heal.rs)
**Feature:** `latent_retrieval` + `rust_perf` + `clippy_lints` (required —
the matcher/indexes live behind the first, the fix proposers behind the
latter two)
**Run (in-repo):**

```sh
cargo run --features latent_retrieval --bin cargo-refine -- suggest src/
cargo run --features latent_retrieval --bin cargo-refine -- src/                 # dry run
cargo run --features latent_retrieval --bin cargo-refine -- fix --quiet src/     # real fix
```

Installed via `cargo install riir-refine` (crates.io) — or `cargo install --path . --features latent_retrieval` from a checkout for the retrieval leg — cargo's
subcommand convention makes it `cargo refine suggest src/`.

## What it does

`suggest` mode (the MVP): walks real `.rs` files (std-only recursive
walker — no new dep; skips hidden/`target`/`vendor`), chunks them at
fn/impl/struct boundaries, retrieves matching corpus rules via the latent
substrate, and prints top-K rules per span with scores + the
fixed/optimized pattern snippet head for manual review.

`fix` mode (Phase 6 T6.1 + T6.4 + Issue 016): runs the compiled-in
proposers' visitors on each file + applies their **span-preserving** edits
— the 5 rust_perf rules PLUS the 33 structural clippy lints (T6.4
migrated the clippy proposers from AST-mutation + whole-file re-emission
to the same edit-splice emitter; the T6.2 G5 real-file run later demoted
`redundant_closure` to the type-blind set after it caught an E0631
fn-path coercion break — see
[Bench 019 §G5 addendum](../../.benchmarks/019_plan005_phase6_fix_span_preserving_goat.md); Issue 016
expanded the set 6→33 + grew the verify tier 1→4 — see
[Bench 021](../../.benchmarks/021_clippy_structural_expansion_goat.md)). Everything outside a matched span stays
byte-identical (no reformat; see
[Bench 019](../../.benchmarks/019_plan005_phase6_fix_span_preserving_goat.md)).
The proposer's visitor is the gate: latent suggestions never auto-apply.
A fix run WRITES in place (the explicit verb is the consent) and
compile-gates on `fix_verify` builds; bare `cargo refine` is the dry run.
`--quiet` skips the suggest pass when fixing.

Fix application iterates to a **fixpoint** (bounded, 4 passes): an outer
edit's replacement keeps the inner nodes' ORIGINAL text, so fixes nested
inside a replaced region (`return Cfg { x: x };` — the field-shorthand
edits live inside the return-strip's span) are dropped by overlap
selection on pass 1 + picked up on pass 2 after re-parse. The
unchanged-output guard stops oscillation. Per-edit review lines reference
the **final written source**: each pass's edits are recorded in input
coordinates, then remapped through every pass's applied splices
(`apply_edits_traced` + `map_through_splices`) before line-counting — so
an edit before a line-count-changing fix (manual_map's collapse,
fxhashmap's inserted `use`) still points at the right line. Only edits
that were actually applied are reported (pass-1 overlap-dropped edits
re-applied on pass 2 are not double-counted).

The 4 type-blind clippy proposers (`needless_borrow`,
`useless_conversion`, `unnecessary_mut_passed`, `redundant_closure`) are
NOT fix-eligible — their detection is only sound with type knowledge
(available in the `self_evolve` loop's cargo-clippy-verified path, not
parse-only validation). They stay suggest-only at the CLI.

```text
cargo refine suggest [--domain <auto|clippy|perf|kernel>] [--top-k <N>] <path>...
cargo refine fix [--quiet] [--verify-args <s>] <path>...

suggest      Suggest mode: print matching rules per code span (no edits).
fix          Fix mode: WRITE the compiled-in proposers' span-preserving edits
             (compile-gated on fix_verify builds; --no-verify opts out)
             (perf: vec-with-capacity, entry-vs-contains-insert, static-str,
             bool-to-bitpack, fxhashmap; clippy: needless_return,
             redundant_field_names, manual_map,
             unnecessary_unwrap, needless_range_loop, needless_lifetimes).
--quiet      With fix: skip the suggest pass.
--verify-args <s>  Extra cargo args for the fix lane's compile gate
             (whitespace-split, e.g. "--features a,b,c" — MUST cover every
             edited module; a default-features check is vacuous when
             `default = []` gates the edited modules, the Bench 019 G5 lesson).
--domain     Filter suggest output to one domain (default: auto — all enabled).
--top-k <N>  Rules per span per domain (default 3).
<path>...    Files or directories to scan (.rs files only).
```

The `fxhashmap` fix requires the fixed crate to have the `rustc-hash`
dependency — parse-only validation cannot check this (documented per-rule
caveat; the dry run is the safety net). In a fix run the dep gate
is automatic: the owning crate's `Cargo.toml` is text-scanned for
`rustc-hash` and the rule hard-skips when absent (no cargo run needed).

## File scope for local fixes

Issue 299 closed on 2026-12-22. Regression `f530e515` exercises rollback across sibling packages. Fix `4c5347c0` checks immediate parent feature gates. Amo job `e9568cb4` verified the failure matrix. All three affected katgpt-pruners files now match HEAD on amo. The original edits are preserved at amo-local `refs/backup/dirty-20261221`.

Starting at `823222824`, the source walker skips symbolic links, including
links supplied as scan roots. Pass the real path to scan a linked tree.
On Unix the write path refuses a collected Rust, WGSL or Dockerfile input
with multiple hard links before applying fixes. Rustfmt checks and formats
each selected Rust file with child traversal disabled. Selecting a module
root alone does not authorize formatting its children.

These checks constrain the scanner and formatter. Cargo can still build
path dependencies and execute build scripts. Use an isolated checkout for
untrusted projects. For example, to review only one crate, pass its real
directory to `cargo refine` and then use the same path with `cargo refine fix`.

## Verify mode (Issue 015)

On builds with `fix_verify`, `fix` enables verification unless explicitly
disabled with `--no-verify`. The verifier groups changed files by owning
package and invokes `cargo check --all-targets` for each. This compiles
unit tests but does not run them or enable every optional feature.

The fix lane's compile gate is verification as tooling — the
`rust_perf_verify`/`clippy_verify` pattern applied to the edit path
instead of the draft path. Algorithm: baseline check on the unmodified
tree (a broken tree cannot host a verification) → write every fixed file
→ check → revert only the edits whose lines carry rustc errors
(line-matched span-level; whole-file fallback when attribution is
impossible) → re-check → repeat until clean (bounded by edit count + 2).
(The `--verify` flag still parses as the explicit opt-in on builds without
the default; `--fix --verify` is its historical spelling.) The
`#[ignore]`d e2e fixture test (`fix_verify_e2e_bad_edits_reverted_good_survive`,
spawns real cargo) is the standing acceptance proof; the real-repo GOAT
(katgpt-pruners, the Bench 019 G5 crate: 14 edits / 12 kept / 2
auto-reverted — the u8-capacity E0308 + the fn-path coercion E0631, the
exact G5 run-1 failure classes — every named skipped site landed
compile-confirmed usize, 1245/1245 tests) is
[Bench 031](../../.benchmarks/031_fix_verify_mode_goat.md) (landed as
katgpt-rs `212ed7942`).

### The cfg-gate escalation (i250, 2026-11-23)

Without `--verify-args`, verification starts from the package’s default
features. If an edited file contains a cfg gate that those features
cannot provably enable, verification uses `--all-features` for that
package’s baseline and subsequent checks. This includes file attributes,
nested items and the immediate parent’s `mod child;` declaration.
For example, `--all-targets` covers `#[cfg(test)]` only if Cargo also
compiles the enclosing module. A parent declaration guarded by
`#[cfg(feature = "coexplain_pruner")]` can trigger escalation even
when the child contains only test code.

Parent discovery checks conventional Rust file layouts one level up.
For deeper gates, redirected modules or incompatible feature combinations,
pass the intended flags explicitly, for example
`--verify-args "--features coexplain_pruner"`. Explicit arguments disable
automatic escalation.

The escalated baseline runs INSTEAD of the default
one, so the clean path costs no extra check; a package whose escalated
baseline does not compile (pre-existing all-features breakage) falls
back to the default posture mid-verify — disclosed on the run, never a
refusal — and the post-verify cfg/required-features audits read the
escalated posture for escalated packages. Demote:
`RIIR_REFINE_VERIFY_ALL_FEATURES=0` (the exact literal). A caller-passed
`--verify-args` owns the posture — no escalation.

## Domain gating (T2.4)

Domains are feature-gated: clippy + perf are default-on; kernel needs
`--features kernel_opt`. Requesting a domain whose feature is off is a
**hard error** listing the enabled set (verified on `--domain kernel`
without `kernel_opt`).

## Smoke + GOAT

- Smoke-verified on this repo's own `src/` — 19 files, ~0.4 s total
  including index build: real spans + scores + suggestions (Plan 005
  Phase 2 exit criterion).
- The retrieval layer behind the CLI passed its GOAT gate — G1 100%
  (12/12), G2 349 µs/chunk, G3 104/104, G4 scratch stable — see
  [Bench 018](../../.benchmarks/018_plan005_latent_suggest_goat.md) and
  [`../03_drafter/latent_suggest.md`](../03_drafter/latent_suggest.md).

## Score bench + the authoring queue (Plan 014; Issue 072 T5/T6 — Plan 091/092)

- `--score-bench` — run the frozen real-code fixing bench (34+ fixtures,
  real `cargo clippy` ground truth), append to
  `.benchmarks/score_history.jsonl`, re-render the SVG. No paths needed.
  Run after every proposer/corpus change so the history accumulates; the
  run is dual-written into the Warm-tier store under `latent_retrieval`
  (Issue 050).
- `--score-bench --generation <1|2|3>` — run a non-v1 bench generation
  behind the non-vacuity admission gate: a generation's first append is
  admitted ONLY if it measures harder than its predecessor (refusals exit
  non-zero, nothing appended — the honest-ratchet contract). Generation 2
  is the M4 construction-built k-ladder (issue 072 T5, Bench 069);
  generation 3 is the persist-stratified ladder (Bench 070 — 4 persist-shape
  atoms stratifying the 38 corpus atoms; its own gate FALSIFIED 2 of 5
  authored atoms on the first freeze run and they were REPLACED, not
  pinned). Pre-092 history rows read as generation 1; each generation
  gets its own SVG.
- `--misses [--limit N]` — print the `.refine/misses/` authoring queue in
  FRONTIER order (Plan 091 T1.2): dispersion-informative error codes first
  (resolving THOSE converts uncertain candidates), then unobserved /
  regenerate / saturated. Standalone + read-only; without
  `latent_retrieval` the order degenerates to code-sorted.
- `--misses --report` — the conversion ledger instead of the queue
  (Plan 091 T1.3): conversion-per-authored-rule split by authoring era
  (the FIFO baseline vs the frontier landings) against the wiring commit.
- Saturation (Plan 092 M5): every bench run prints the per-generation
  saturation verdict (5-run window, strict marginal); a saturated
  generation refuses a same-difficulty append — difficulty for a new
  generation re-enters through the freeze discipline, never a silent
  rewrite. See [Bench 069](../../.benchmarks/069_issue072_t5_t6_generations.md)
  + [Bench 070](../../.benchmarks/070_generation3_persist_stratified_ladder.md).

## KAT subcommands (Proposal 005 / 007 / 008 — `kat_service`, submit legs `kat_transport`)

Beyond fixing, the same binary carries the KAT metered-service client
(`cargo refine login|account|update|sync|claim|stake|unstake` — see `--help`;
the accounting-only meter never mints, the server ledger is the authority).
The newest member is the governance vote (Proposal 008 T2.4, G9-GOV):

```sh
cargo refine --features kat_transport vote --proposal <id> --yes   # or --no
```

Renders the proposal (weight + evidence) from a snapshot view, signs the
vote with the LOGIN key, and submits service-first; when the service plane
is not live the SIGNED intent queues locally and submits at the next sync.
Weight = USDC tranches under the age rule (flash-voting excluded by
construction); a vote decides membership only — it never moves funds.
Record: [Bench 005](../../.benchmarks/) lives in riir-dapps (the G9-GOV
e2e); this repo's half is the CLI + the signed-intent queue.

**Legacy state adoption** (issue 313, `1fe5f4e6`). Run
`cargo refine config adopt-state devnet` or select `mainnet` explicitly.
For a legacy burn acknowledgment the client reads ledger identity at
`GET /` before requesting the account’s `/history` row. Only a matching
first commitment authorizes adoption. A charge book lacks that proof
and stays in place. A partial adoption exits 2. Inspect the refused files
before using `--discard` to quarantine the remaining legacy state.

**Onboarding (kat-011 T0.2, [Plan 059](../../.plans/059_kat011_t02_and_corpus_runtime_counts.md); canonical-identity chain per Issue 081):**
`login` on a fresh machine adopts the default `~/.ssh/id_ed25519` as the
account identity when it parses as an unencrypted Ed25519 OpenSSH key —
the BLAKE3(pubkey) id then matches what the GitHub `.keys` key-match
derives, so zero configuration. The chain is legacy-aware (in order):
existing canonical account → `RIIR_REFINE_KAT_KEY` (DEPRECATED — still
honored with a loud deprecation line so scripted setups keep working;
the canonical override is `RIIR_AUTH_ACCOUNT_KEY`) → a pre-081 legacy
kat account (adopted LOUDLY into the canonical dir, copied not moved —
the KAT-ledger identity survives) → anything else generates with the
fallback reason disclosed + the exact source path printed. `account
--history` renders the LOCAL view (earned = login-grant projection, spent = the
repo-local `kat_charge.json` burn, balance = the projection) + a welcome
line when fresh; the live `/balance` + nodes-healthy gate is 011 T0.2b
(riir-dapps routes, not renderable honestly from here).

**`--corpus-stats` counts at runtime** (Proposal 009 §F2 fix): the
per-domain count comes from the COMPILED corpus builder when the domain
is in the binary, falling back to the source-walk needle only for
non-compiled domains — each row stamped with its provenance
(`runtime-corpus` vs `source-walk`) so a needle-derived number can never
masquerade as a runtime count; the jsonl import yields to BOTH first-hand
provenances (a `runtime-corpus` row survives a stale re-import).

## Caveat

No minimum-score threshold — and none is possible (measured, Bench 018
addendum): clean adversarial code scores as high as buggy code under the
text-similarity scorer. Treat output as a ranked review queue, not a
verdict; `--fix`'s proposers are the instantiation gate.

## See also

- [`../03_drafter/latent_suggest.md`](../03_drafter/latent_suggest.md) — the retrieval layer this CLI wraps
- [Plan 005](../../.plans/005_real_file_span_healing.md) Phase 2 — the CLI tasks
