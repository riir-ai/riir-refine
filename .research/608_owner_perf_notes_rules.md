# Research 608 — the owner perf-notes rules (sha2 asm arm, fast-release profile, path-byte sort)

**Status:** RECORD — landed as Batch 607 (Plan 603; the landing commit is the `feat: Batch 607` commit on riir-refine develop). Source: the owner's 2026-12-24 ask via `riir-refine/.issues/306_owner_perf_notes_rule_candidates_fast_release_sha2_asm_path_byte_sort.md` (routed to the mining queue same day; the issue file was REMOVED at the landing per the noise-reduction rule — this note is the provenance carrier). NOT a distill: no external repo pin; the source is the owner's own single-box notes, carried as provenance, never bars. Skill notes landed same-day on the katgpt-rs canonical homes (`optimize-rust` items 14–15 + the Sorted-Indexes bullet; `rust-developer` §2/§4/§6).

## What landed (3 suggestion-tier rules)

| Domain | Rule | Trigger | Declines |
|---|---|---|---|
| dist | `sha2-without-asm-arm-apple-silicon` | sha2 in a plain `[dependencies]` row, no sha2 row in any `[target.*.dependencies]` arm | optional/workspace value rows (the `.workspace` short spelling too), target-armed manifests anywhere (the wasm32-only shape covered), dev/build-only rows, indirect consumers (out of trigger scope) |
| dist | `release-incremental-off-suggests-fast-release-local-profile` | `[profile.release]` present + no profile anywhere with `incremental = true` | no release row; any `incremental = true` row (the noise bar, the scanner's 4th value-shaped key) |
| rust_perf | `path-ord-sort-by-encoded-bytes` (complexity, `entries_205`) | Path sorts feeding ordered containers / unobserved sorts | NEVER where the sorted sequence's Path-order semantics are read — the caveat is the decision content; bsearch consumers named UNSAFE |

## The three notes (owner-provided, 2026-12-24 — provenance, never bars)

1. **Fast-release local profile** — cargo turns `incremental` OFF for release
   profiles, so small edits recompile the whole crate (~28 s class). A separate
   `[profile.fast-release]` (`inherits = "release"`, `opt-level = 2`,
   `codegen-units = 256`, `lto = false`, `incremental = true`) rebuilds in
   <5 s; `[profile.release]` stays the shipping profile. The landing carries
   the shipping-stays-on-release warning in-rule (the build-hygiene box-state
   law).
2. **sha2 `asm` on Apple Silicon** — sha2 0.10's ARMv8 SHA-extension path
   sits behind the `asm` feature; a `[target.aarch64-apple-darwin.dependencies]`
   arm with `features = ["asm"]` measured ~3.4× faster on a big-folder hash
   (3.1 s → 0.9 s), digests identical; other targets unaffected (the feature
   is inert there).
3. **Path sorts** — `Path`'s `Ord` compares component-by-component; sorting
   raw bytes first (`as_os_str().as_encoded_bytes()`) and building the
   `BTreeSet` from the nearly-ordered list made a 1M-event read ~15% faster;
   sorts nobody reads were dropped outright; answers verified unchanged over
   3,000 random recordings.

## T0 verification rows (owed per the issue, executed this batch)

- (a) **sha2 asm compiles** — temp crate (`sha2 = { version = "0.10", features = ["asm"] }`) builds clean at the pinned stable 1.99.0 for `aarch64-apple-darwin`, hash output correct. PASS.
- (b) **MSRV** — `OsStr::as_encoded_bytes` stabilized 1.74; the pinned toolchain is 1.99.0; the MSRV note is carried in-rule (consumers below 1.74 keep the incumbent). PASS (note landed).
- (c) **Fixed-form manifests parse** — the triple-form target arm and the fast-release profile are ordinary cargo manifest shapes; validated by the corpus fixtures + the live census reads below. PASS.

## Dedup (re-run at authoring HEAD `db46c6c1`, 3+ vocabularies)

- `sha2` over dist corpus → ZERO owners (docker digest + sec sha256 mentions are different vocabulary). Clean.
- `incremental` over dist → ZERO owners (the fast-release rule is the first profile-incremental advice). Clean.
- `encoded_bytes|as_os_str|path.*sort` over rust_perf rule_id/name lines → zero owners of the key-domain law; compose cites recorded in-rule: `sort-key-lazy-when-comparisons-per-item-low` (entries_103, key-MATERIALIZATION axis), `btreemap-sorted-iteration` (entries_02, container-choice axis), `bsearch-sorted-slice` (entries_01, the named UNSAFE consumer class).

## Fixture + census evidence

- `corpus/fixtures/b607_perf_fixtures.rs` — 3/3 standalone debug AND -O, zero warnings: the compare-cost cell (measured **ratio 0.156 at -O** — bytes sort 6.4× faster over 200k paths; debug 0.581; the pre-registered never-slower floor 1.5x held with margin), the divergence arm (`"a.b"` vs `"a/b"` sorts oppositely under byte vs Path order — the caveat made mechanical), the container-identity arm (BTreeSet from shuffled/byte-sorted/Path-sorted/no-sort feeds all iterate identically — the drop-half's proof).
- dist fixtures ride the corpus buggy/fixed pairs + scanner unit tests (27 dist tests green incl. the quoted-cfg target-header recording + the decline classes).
- **Post-mine census (issue 306 task 4, the dev binary at the batch tree)**:
  - riir-auth `Cargo.toml:201` → `sha2-without-asm-arm-apple-silicon` FIRES (the unconditional row) ✓
  - seal-game-editor `crates/editor-auth/Cargo.toml:28` → FIRES ✓
  - riir-deployer `Cargo.toml:11` → `release-incremental-off-suggests-fast-release-local-profile` FIRES ✓ (+ kat-winhello `tools/kat-winhello/Cargo.toml:29` FIRES)
  - `path-ord-sort-by-encoded-bytes` cited on real `.rs` scans (riir-deployer ×2, riir-auth src ×1)
  - the optional-row consumers (riir-infer/refine optional sha2 rows) stay silent per the value-read decline — the intended split.

## Gates (the landing's own record)

lib 4274/0 default · clippy −D clean ×3 postures (default + rust_perf + all-features; **6 pre-existing doc-backtick mechanicals in the B605/B606 test docs healed en route**, the B605 precedent) · retrieval floors 31/0 HELD both lanes (281.7s default + 291.9s kernel-lane, no re-pin) · fmt bare-per-file PASSED · pins_manifest --write (dist_rules 8→10, rust_perf 753→754, notbenchable 571→572) · count web one-landing (AGENTS + README + .docs/11_domains ×2 + health_views perf/dist/total 2447→2450 + the tests_02/04/05 + kernel-tests-chain literals) · score-bench NOT owed (zero clippy_lints delta) · freeze tables NOT owed (all three rules outside FIXABLE_RULES — dist is suggest-only by contract, the rust_perf rule is suggestion-tier; `FIXABLE_RULES` untouched, verified) · numbering + dual_allocation green (pre-push).

Standing disclosure: the release-set maintained binary (`~/.cargo/bin/cargo-refine`) rebuild stays owed at the next maintained-binary lane (the B368 disclosure repeated through B603–B606); the census ran on the dev binary at the batch tree, which serves the new rules.

Session: zed-13577419@amo, epoch 1798096800.
