# Manual `impl Default` derive-rewrite safety (clippy::derivable_impls)

**Status:** Closed. Verdict amended 29 December 2026 ICT. [Plan 643](../.plans/643_derivable_impls.md),
claim `9929d75f`. The standing B185/B228 "structural DEFER, no new evidence"
verdict is OVERTURNED on its premise and replaced with a measured record:
the lint's suggestion is a fully MachineApplicable multi-part edit (2–3
parts), applied-compiles are behavior-identical on every firing shape
probed (struct, enum with correct `#[default]` variant marking, tuple
struct, attribute-covered impl, mixed body), every hazard class probed is
pre-gated SILENT by the lint's own firing set, and the fixer regime
expresses multi-part edits natively (`Vec<SourceEdit>`, landed precedents
`ptr_offset_with_cast` + `format_collect`). AUTHORABLE — staged for a pack
lead behind a known-default-expression gate; the B89 marginal-value law
(clippy `--fix` applies MachineApplicable suggestions) is answered by the
same practice that landed `mem_replace_with_default` (B191, also
MachineApplicable-measured): the rulewright's edge is the compile-gated,
corpus-known application, not the discovery.

## The measured suggestion shape (pinned clippy 0.1.99, `b940084d7e`)

Eleven standalone fixtures, one `clippy-driver --edition=2021 -W
clippy::derivable_impls --error-format=json` run each; every firing
diagnostic carries 2–3 suggestion parts, all `MachineApplicable`:

- **Struct** (canonical, derive-equal fields): part 1 deletes the whole
  impl block (empty replacement over the impl's byte range); part 2
  inserts `#[derive(Default)]\n` immediately before the type declaration.
- **Enum** (all-unit variants, manual body returning a chosen variant):
  three parts — the same delete + derive insert, plus `#[default]\n    `
  inserted at the variant the body returns. Both orderings probed
  (first variant and last variant): the marking follows the BODY, not the
  declaration order. Applied-compiles keep the default value identical.
- **Tuple struct** (`Point(0, false)` in the body): fires — upstream
  recognizes tuple-constructor literal defaults. An authoring gate must
  cover the tuple form, not just the brace form.
- **Mixed body** (`String::new()` + bare `Default::default()` + literal):
  fires. The known-default expression set includes `T::default()` — equal
  to derive by definition (derive emits `Default::default()` per field).
- **Attribute above the impl** (`#[rustfmt::skip]`, `#[allow(dead_code)]`):
  fires, and the deletion span COVERS the attribute lines — the edit does
  not orphan them (the orphan-attribute divergence class is disproved; the
  span starts at the first attribute, not the `impl` keyword).

Firing was byte-identical on the box default toolchain (stable 1.100.1 /
clippy 0.1.100, 2026-11-25) — the toolchain moved since the B228
derivation (0.1.98) and the lint's behavior did not.

## The hazard classes are all pre-gated SILENT

- **Generic bound delta** (`impl<T> Default for Wrap<T>` whose body needs
  no `T: Default` — derive would generate the bound): SILENT. The lint
  never fires on generic impls, so the bound-widening compile-break class
  is unreachable through its firing set.
- **Behavior gate** (manual body returning NON-derive-equal values,
  e.g. `retries: 5`): SILENT — the lint's own equivalence premise holds.
- **Unknown field constructor** (a field whose type has no `Default`,
  built by a bare constructor): SILENT — only recognized default
  expressions fire; the applied-derive compile break is unreachable.
- **cfg-gated impl**: SILENT — no cfg-divergence class.
- **Doc-commented impl** (`///` directly above): SILENT — documented
  impls are treated as intentional. An authoring gate inherits this for
  free (the attr/doc row gates nothing).

## The authoring design (if staged as a pack lead)

The syntactic gate mirrors upstream's recognized-expression set; every
member is provably equal to what derive emits:

- integer literal `0` → integer primitive (Default 0; an integer literal
  cannot infer to a float, so bare `0` cannot name a float field);
  float literal `0.0` → float primitive; `false` → bool.
- `None` → `Option<_>`; `String::new()` / `Vec::new()` / `""` → their
  types' zero Default; `T::default()` → equal by definition.
- tuple-constructor form `P(0, false)` / brace form `Self { a: 0 }` —
  field-position literal defaults only; any other expression shape
  (arbitrary constructors, fn calls, `if` arms) refuses. The gate is
  NARROWER than clippy where syn cannot see types — the documented
  divergence direction, never the wrong one.

Edit shape per site: two or three `SourceEdit`s (delete the attribute-to-
closing-brace range as ""; insert `#[derive(Default)]\n` at the type's
attribute position; enums add the `#[default]` insert at the variant).
The emitter splices non-overlapping edits descending — measured directly
in this screen's applier (see the re-run recipe).

## Probe incident (the honest record)

Two measurement bugs were caught by the fixture set disagreeing with the
evidence data, not by reading output once: (1) rustc's
`--error-format=json` diagnostics stream on STDERR (the parse read stdout
and reported SILENT for a firing fixture — `2>&1` in the first raw dump
masked the stream); (2) rustc JSON discriminates with `$message_type`,
and multi-part suggestions live on the CHILD's span entries (each span
carries its own `suggested_replacement`/`suggestion_applicability`), not
on the child. (3) The applier initially sliced by codepoint — rustc byte
offsets require UTF-8-byte slicing (multibyte em-dashes shifted the
insert into `struct`). Any re-run should reuse the scratch scripts'
final forms, not the first drafts.

## Verdict

AUTHORABLE (FIXABLE tier, compile-gated). Staged as a pack lead. The
known-default-expression gate above is the admission design; upstream
parity is measured (firing set byte-identical across two toolchains);
zero corpus duplication (`derivable_impls`/`default_trait_access` absent;
`new_without_default` + `field_reassign_with_default` are different lints).

Re-run: scratch dir per plan 643 (`probe.py` + `apply_and_check.py` —
fixtures f1..f11), `RUSTUP_TOOLCHAIN=1.99.0 clippy-driver ...` from the
scratch dir (the repo pin does not follow a `/tmp` cwd — the box default
toolchain answers there and is a DIFFERENT driver). See also
[`Default` derive reference](https://doc.rust-lang.org/std/default/trait.Default.html#deriving)
and the `#[default]` enum-variant attribute (stabilized 1.62).
