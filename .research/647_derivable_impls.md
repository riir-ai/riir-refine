# Manual `impl Default` derive-rewrite safety (clippy::derivable_impls)

**Status:** Closed. Verdict amended 29 December 2026 ICT. [Plan 643](../.plans/643_derivable_impls.md),
claim `9929d75f`. The standing B185/B228 "structural DEFER, no new evidence"
verdict is OVERTURNED on its premise and replaced with a measured record:
the lint's suggestion is a fully MachineApplicable multi-part edit (2–3
parts), applied-compiles are behavior-identical on every firing shape
probed on this box (struct, enum with correct `#[default]` variant
marking, tuple struct, rustfmt::skip-covered impl, mixed body) — with
ONE real divergence class measured inside that set (the cfg-orphan:
attributes above the impl re-attach to the next item; §attributes); the
generic-bound, non-default-body, unknown-ctor and doc-commented hazard
classes are pre-gated SILENT by the lint's own firing set; and the fixer
regime expresses multi-part edits natively (`Vec<SourceEdit>`, landed
precedents `ptr_offset_with_cast` + `format_collect`). AUTHORABLE —
staged for a pack lead behind a known-default-expression gate PLUS the
attribute-above refusal; the B89 marginal-value law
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
- **Attribute above the impl** (`#[rustfmt::skip]`, `#[allow(dead_code)]`,
  `#[cfg(...)]`): FIRES, and the deletion span STARTS AT THE `impl`
  KEYWORD — the attribute above it is NOT covered by the delete and
  RE-ATTACHES to the next item. Measured directly on the applied form:
  a `#[rustfmt::skip]`/`#[allow]` orphan is inert (applied-compiles
  identical), but a `#[cfg(target_pointer_width = "64")]` orphan lands
  on `fn main` — on a 32-bit-pointer target (wasm32 among them) the
  gated item changes compilation vs the original (the measured applied
  text carries `#[cfg(...)]\n\nfn main`). This is the screen's ONE REAL
  DIVERGENCE CLASS, and it kills the naive edit: **the authoring gate
  must refuse when any attribute sits directly above the impl** (the
  narrower-than-clippy direction — upstream fires there, we refuse,
  never the wrong way). The probe's committed f9/f7 rows pin both
  halves of this finding.
- An earlier scratch read claimed the cfg-gated impl was SILENT — that
  fixture was CONFOUNDED (its body `wide: true` is non-default, so it
  measured the body gate, not the cfg gate). The committed probe caught
  the drift when its f9 shape assertion disagreed with the scratch
  conclusion; f7 was re-designed to the corrected class (cfg-above-
  derive-equal-impl FIRES). Recorded because a wrong SILENT row would
  have green-lit an unsafe rule shape.

Firing was byte-identical on the box default toolchain (stable 1.100.1 /
clippy 0.1.100, 2026-11-25) — the toolchain moved since the B228
derivation (0.1.98) and the lint's behavior did not.

## The hazard classes are all pre-gated SILENT — except one

- **Generic bound delta** (`impl<T> Default for Wrap<T>` whose body needs
  no `T: Default` — derive would generate the bound): SILENT. The lint
  never fires on generic impls, so the bound-widening compile-break class
  is unreachable through its firing set.
- **Behavior gate** (manual body returning NON-derive-equal values,
  e.g. `retries: 5`): SILENT — the lint's own equivalence premise holds.
- **Unknown field constructor** (a field whose type has no `Default`,
  built by a bare constructor): SILENT — only recognized default
  expressions fire; the applied-derive compile break is unreachable.
- **cfg-gated impl**: fires (see the attribute class above — the earlier
  cfg SILENT row was a confounded fixture).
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

Edit shape per site: two or three `SourceEdit`s (delete the impl block
from the `impl` keyword to the closing brace as ""; insert
`#[derive(Default)]\n` at the type's attribute position; enums add the
`#[default]` insert at the variant). The emitter splices non-overlapping
edits descending — measured directly in this screen's applier (see the
re-run recipe). **Admission gate: refuse when ANY attribute (or doc
comment — those are silent upstream anyway) sits directly above the
impl** — the cfg-orphan class above is the reason.

## Probe incident (the honest record)

Three measurement bugs were caught by the fixture set disagreeing with
the evidence data or with itself, not by reading output once: (1) rustc's
`--error-format=json` diagnostics stream on STDERR (the parse read stdout
and reported SILENT for a firing fixture — `2>&1` in the first raw dump
masked the stream); (2) rustc JSON discriminates with `$message_type`,
and multi-part suggestions live on the CHILD's span entries (each span
carries its own `suggested_replacement`/`suggestion_applicability`), not
on the child. (3) The applier initially sliced by codepoint — rustc byte
offsets require UTF-8-byte slicing (multibyte em-dashes shifted the
insert into `struct`). (4) Two scratch fixtures were CONFOUNDED (their
bodies carried a non-default value, so their SILENT rows measured the
body gate, not the cfg gate they were designed for) — the committed
probe's shape assertions caught the drift and the cfg class was
re-designed. Any re-run uses the committed probe, not the scratch
drafts.

## Verdict

Verdict: AUTHORABLE (FIXABLE tier, compile-gated) behind the gate above.
Staged as a pack lead. The known-default-expression gate plus the
attribute-above refusal are the admission design; upstream parity is
measured (firing set byte-identical across two toolchains; the one
divergence class is the deliberate refusal above); zero corpus
duplication (`derivable_impls`/`default_trait_access` absent;
`new_without_default` + `field_reassign_with_default` are different
lints).

Re-run: `py scripts/plan643_derivable_impls_probe.py` from the repo root
(the committed probe — fixtures inline, expectations pinned, exit 0/1;
run it ALONE, the box default toolchain answers a `/tmp` cwd and is a
DIFFERENT driver). See also
[`Default` derive reference](https://doc.rust-lang.org/std/default/trait.Default.html#deriving)
and the `#[default]` enum-variant attribute (stabilized 1.62).

## LANDED (Batch 634, 2026-12-29)

The staged pack lead converted in the same session family: corpus row +
proposer + FIXABLE row landed (plan 644). Deltas against this note's design,
all landed honestly:

- The emitter walks the file's item scopes AND top-level `mod` bodies with
  SAME-SCOPE type lookup — the score-bench ladder's `mod gen_N` wrap is the
  load-bearing posture, and the v1 top-level-only scope made the wrapped
  fixture unhealable (the freeze e2e's M4 measurement read 0/1 resolved on
  the k=1 atom, the UNDER-RESOLVED print's finding). Fn-body impls still
  refuse v1.
- The recognized-set literal check splits the token into a leading
  zero-digit number part and a letter-headed suffix (`u32`, `f64`);
  `Default::default()` arrives as an EXPR CALL (not a path) and joins
  `String::new()`/`Vec::new()` in the zero-arg ctor-call arm.
- Freeze tables v2+gen3 regenerated in the same batch (the atom's sorted
  insert reshuffled every stride window); both lanes re-verified 0-drift /
  0-newly-excluded after the splice; v2 M4 PASS 100.0% at every k
  (83/83, 24/24, 24/24, 16/16). The two composites joining
  `deref_addrof+derivable_impls` landed EXCLUDED (the pre-existing
  `let_and_return` co-fire on the deref_addrof fixture — the i273 bad-atom
  family, not this rule's interference).
