# Research 661 — `manual_assert_eq` screen

**Status:** SCREENED 2026-12-30 — review-only; the manual-family walk's last
row. No corpus change.

## The lint

`clippy::manual_assert_eq` — **pedantic, ALLOW-by-default**, version 1.97.0,
source `src/tools/clippy/clippy_lints/src/manual_assert_eq.rs` (read at
`b940084d7e` — the pinned driver's own commit). Guard:

- `assert!` / `debug_assert!` whose ENTIRE condition is a `BinOp::Eq/Ne`;
  the dispatch is the `assert_macro` / `debug_assert_macro` DIAGNOSTIC names
  (the lang-item class: a custom same-named `assert` macro never reaches the
  pass — the t6 trust arm).
- `!is_in_const_context(cx)` — const-item initializers silent (t5).
- The `PanicCall::Display/Format` refusal — any hand-written assertion
  message exempts (`assert!(a == b, "msg")` and `assert!(a == b, "{}", a)`
  both silent — t4/t4b).
- `implements_trait(Debug)` on BOTH sides + `!is_raw_ptr()` on BOTH —
  non-Debug operands (t2) and raw pointers (t3) stay silent.
- The `assert_ne!`-facing side ONLY: `ConstEvalCtxt` rejects a constant
  either side — `assert!(a != 3)` AND `assert!(3 != a)` silent (t1's two
  arms; measured, both spellings), and a const item path counts too
  (`assert!(a != K)` silent — t7; the gate is const-EVAL, not literal
  shape). `assert_eq!` has NO const gate (f6: `assert!(a == 2)` fires).
- Emission: a TWO-PART `MachineApplicable` multipart suggestion —
  `(macro_name_span.shrink_to_hi(), "_eq"/"_ne")` + `(eq_span, ", ")` where
  `eq_span` is the WHOLE GAP between the two operand spans
  (`cond.span.with_lo(lhs.hi()).with_hi(rhs.lo())` — it swallows the
  surrounding whitespace incl. the newline in the multi-line arm, applied
  clean); spans are snapped back to the caller context via
  `walk_span_to_context`; the fallback when either operand's span is
  foreign is a `span_help` (no suggestion). Multi-assert files emit one
  diagnostic PER assertion with one multipart each (3 asserts → 3 diags,
  6 parts).

## Probe (17/17 PASS)

`scripts/plan660_assert_eq_probe.py`, at the pinned 1.99.0 driver
(clippy 0.1.99 b940084d7e):

- **6/6 MA firing arms applied-identical** — the applied program compiles
  and the assertion BEHAVIOR is identical: rc 0 profiles still reach
  ALL-OK; rc 101 (fail-fast) profiles fail on the SAME assertion with the
  SAME compared values (the payload spelling differs by construction —
  bare-cond text vs the `left/right` Debug dump — the VALUES are the
  identity; asserted per arm: `assert!(a == b)` → `assert_eq!(a, b)`,
  `!=` → `_ne`, `debug_assert!` arm, expression operands `2 * 2 == 5`
  (values 4 vs 5 both spellings), multi-line operand spans (the gap-part
  swallows the newline, applied compiles clean), and the Eq-with-constant
  arm `assert!(a == 2)`).
- **m1 the message-change class measured, not assumed**: a failing
  `assert!(a == b)` panics `assertion failed: a == b` (bare cond, NO
  values); the applied `assert_eq!(a, b)` panics
  ``assertion `left == right` failed`` + `left: 1` / `right: 2` — the
  payload CHANGED. That change is the lint's stated PURPOSE ("provides
  some additional debug information") — an intended, disclosed behavior
  change (the same class as any assertion-message rewrite), not a semantic
  divergence: pass/fail verdict (PartialEq on both sides), evaluation
  order (left-then-right) and once-per-side evaluation count are identical.
- **t1 the Ne const-operand partition measured precisely**: the mixed
  fixture (const-Ne arms + variable-Ne arm) fires EXACTLY the variable arm
  (1 diag, MachineApplicable) — both const spellings silent.
- **t8 co-fire census**: one firing shape → `['clippy::manual_assert_eq']`
  only (zero sibling co-fires on the plain shape).
- **t9 allow-by-default witness**: NO `-W` flag → ZERO diagnostics
  (allow-level pedantic — structurally absent from every default-fired
  eco histogram).

## Why the fixer stays out (verdict)

The applied-identity half is CLEAN — the strongest of the walk (every
firing arm compiles and behaves identically, and the one observable change
is the lint's own point). Three facts still keep the fixer out:

1. **Zero evidence.** Allow-by-default ⇒ zero default-fired AND
   default-eco histogram rows (the Bench 061 / Bench 094 sources only
   capture default-firing lints) — the dual-evidence discipline has
   nothing to stage against. An opt-in rule for an opt-in lint heals a
   surface the corpus has never seen a diagnostic for.
2. **The diagnostic-name dispatch is unpre-gateable** (the t6 class): the
   guard keys `cx.tcx.get_diagnostic_name` — a user's own
   `macro_rules! assert` with an equality condition is INVISIBLE to a
   shape matcher, and a naive `assert!(a == b)`-shaped rewrite applied to
   it renames the user's macro invocation to a nonexistent
   `assert_eq!` (E0425) or silently changes the user's macro's failure
   handling. The same fire-and-breaks class the walk measured on 656
   (`CStr` lang-item) and 657 (resolved-alias layout).
3. **The value axis is the lint's point, not a divergence** — but the
   corpus's mechanical-fix discipline fixes BEHAVIOR-identical code; a
   fix whose whole value is a changed panic payload belongs to the
   review-only tier even where the identity holds (the 656 HP-half
   reasoning: the rewrite is correct, the surface is advisory).

**Verdict: REVIEW-ONLY.** The remaining unscreened default-firing
manual-family surface: NONE — the walk is complete including the
allow-level tail. Zero corpus change; the probe script is the re-run
recipe.

## Provenance

- Guard: rust-lang/rust @ `b940084d7e`
  `src/tools/clippy/clippy_lints/src/manual_assert_eq.rs` (fetched raw,
  the full file read — the two-part multipart emission, the Debug/raw-ptr
  gates and the Ne-only const gate all verified in-source before probing).
- Driver: pinned 1.99.0 (`clippy-driver --version` = clippy 0.1.99
  b940084d7e 2026-09-28) — the pin IS the guard commit.
- Probe: `scripts/plan660_assert_eq_probe.py`, 17/17, run twice green
  (exit 0 both), tempdirs torn down.
