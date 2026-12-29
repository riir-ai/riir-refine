# Plan 644 — Batch 634: `derivable_impls` → clippy_lints FIXABLE (the staged pack-lead conversion)

**Status:** LANDED 2026-12-29 — Batch 634; the lease folds at the landing commit (see the snapshot LANDED row + Research 647 §LANDED).
**Lease closed:** glm-flash@amo, 1798550173, was expires 2026-12-31T13:20Z — Batch 634 LANDED same lease (the T9 landing commit).

Convert Research 647's staged pack lead (`clippy::derivable_impls`, AUTHORABLE
FIXABLE tier, probe `scripts/plan643_derivable_impls_probe.py` VERDICT PASS
11/11 at the pinned 1.99.0 driver) into a landed clippy_lints corpus rule +
proposer. The unit is the screening lane's own conversion — the next mining
slot after the pool emptied (plan 635 complete, issue 314 folded).

- [x] T0 — plan + claim row + push BEFORE authoring (this commit).
- [x] T1 — dedup grep at landing HEAD (`derivable_impls`/`default_trait_access`
      zero owners; `new_without_default` + `field_reassign_with_default` the
      different-lint neighbors — re-verified).
- [x] T2 — proposer `src/domains/clippy_lints/proposers/derivable_impls.rs`
      behind the Research-647 §authoring design:
      - [x] recognized-expression gate: int `0` (optional suffix, no
            exponent)/float `0.0`-family (zero mantissa, no exponent)/
            `false`/`None`/`""`/`String::new()`/`Vec::new()`/any ≥2-segment
            path ending `::default` 0-arg (`Default::default()` included,
            probe f11);
      - [x] body forms: brace `Self {..}`/`Type {..}` (no spread rest),
            tuple ctor `Self(..)`/`Type(..)` (callee 1-segment == type ident
            or `Self`), enum unit-variant 2-segment path (`Type::Var` /
            `Self::Var`, variant exists in the same-file enum);
      - [x] impl gates: trait exactly `Default` 1-segment no args, impl
            generics EMPTY + no where clause, exactly ONE item = fn
            `default() -> Self` (no receiver, no generics, no where, tail
            expr only);
      - [x] self type: bare 1-segment ident type (generic args refuse — the
            probe f2 class); the type's struct/enum decl must exist in the
            same file;
      - [x] ATTRIBUTE-ABOVE REFUSAL: `impl.attrs` non-empty refuses (the
            cfg-orphan class, probe f7/f9 — attributes above the impl orphan
            onto the next item upstream; a cfg orphan changes compilation on
            32-bit-pointer targets) + the plain-comment-above scan (the
            source gap between the previous item and the impl span carries
            comment markers → refuse);
      - [x] edit shape: delete impl span (+ one trailing newline, the
            upstream f7-applied shape) as ""; insert `#[derive(Default)]\n`
            + line indent at the type's span start; enums insert
            `#[default]\n` + indent at the returned variant's span start
            (the probe's byte-offset law). Struct fields all recognized
            required (f5 non-default literal / f6 unknown ctor refuse =
            upstream parity, SILENT).
- [x] T3 — wiring: `pub mod derivable_impls` (alphabetical, after
      `deref_addrof`), dispatch arm, FIXABLE_LINTS row + reason comment,
      context_note row (the derive-merge note: existing derives keep their
      line, Default joins as a NEW derive attr), the //! doc-table row,
      `all_lints_fire_and_parse` table row.
- [x] T4 — corpus entry in `corpus.rs` (Batch 634 comment block, the
      multi-part edit precedent note; probe provenance cited).
- [x] T5 — module tests in the proposer file: the probe's 8 firing shapes
      (struct/enum×2/tuple/mixed/…), the silent matrix (generic/non-default/
      unknown-ctor/doc-comment/cfg/rustfmt::skip/plain-comment-above), the
      applied-output byte assertions (derive line inserted, impl gone,
      variant `#[default]` present), re-parse on every output.
- [x] T6 — gates: `all_fixed_code_parses` + `all_buggy_codes_fire_their_lint`
      + `every_lint_retrievable_via_suggest` (Layer 5b2
      `cargo test --lib --features latent_retrieval retrieval_`),
      `corpus_size_is_82` (manifest-derived), `scripts/pins_manifest.py
      --write` in the same commit, clippy `-D` default + no-default,
      rustfmt per touched file, numbering + dual-allocation gates.
- [x] T7 — count web one-landing: AGENTS.md clippy_lints fixable count line,
      the mod.rs "N lints ship today" line, the corpus_size doc comment,
      `.docs/11_domains/clippy_lints.md` row.
- [x] T8 — research note: `.research/647` gets the LANDED row (verdict →
      Batch 634 commit hash); snapshot SCREENED row → LANDED row in the same
      commit.
- [x] T9 — rebuild the maintained binary at the FULL release set BEFORE the
      push (the B248 bin-age law; the amo binary is a STANDALONE COPY — the
      copy step after the release build, issue-312 box-operational fact).
      Commit `feat: batch 634: derivable_impls ...` + push.

## Gates contract (pre-registered)

- G1: every new fixture fires through `propose_fix`, outputs re-parse;
  the silent matrix stays silent (upstream parity or documented refusal).
- G2: applied outputs compile-clean at the pinned driver via the probe
  script rerun (`py scripts/plan643_derivable_impls_probe.py` — unchanged,
  11/11) + the corpus gate.
- G3: no regression — the standing suites above stay green; clippy `-D`
  both postures clean.
- Divergence direction: NARROWER than clippy only (attr-above/cfg refusal,
  generic-args refusal, enum-with-fields refusal, exponent-literal refusal)
  — never the wrong direction.

## Notes

- The freeze-table regen question: `build_seed_corpus()` DOES move (one new
  entry) — the gen2/gen3 freeze tables are stride-window determinations over
  the corpus (plan 137 T7.5). Regen rides T6 via the `#[ignore]`d
  `generation_v2_freeze`/`generation_v3_freeze` e2e + the freeze-status gates;
  if the standing gates name the drift, land the regenerated tables in the
  same batch commit.
