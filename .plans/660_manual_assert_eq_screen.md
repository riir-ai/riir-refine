# Plan 660 — `manual_assert_eq` screen

**Status:** CLAIMED 2026-12-30 (glm-flash@amo, the manual-family screening lane — the walk's last row, unblocked by the fresh `cargo refine --coverage-report` re-rank confirming no default-firing evidence-ranked head outranks it; every top head carries a standing pack-19/batch-228 verdict)
**Lease expires:** 2027-01-01 18:20Z (48 h; the push is the arbiter)

- [ ] T1 Read the upstream guard at `b940084d7e` — the pinned driver's own commit — `src/tools/clippy/clippy_lints/src/manual_assert_eq.rs`
- [ ] T2 Probe `scripts/plan660_assert_eq_probe.py` — MA applied-identity arms + the value axis (panic-message change) + the trust arms + allow-by-default witness
- [ ] T3 Research 661 verdict + screen landing (docs(screen) commit) + snapshot row

## Findings (T1)

The guard (`manual_assert_eq.rs`, version 1.97.0, **pedantic allow** — the only
unscreened row of the default-firing manual-family walk, allow-level):

- Fires on `assert!` / `debug_assert!` whose ENTIRE condition is a
  `BinOpKind::Eq` / `BinOpKind::Ne` binary (`a == b` → `assert_eq!(a, b)`,
  `a != b` → `assert_ne!(a, b)`); the diagnostic-item dispatch is the
  `assert_macro` / `debug_assert_macro` diagnostic names — a custom same-named
  `assert` macro does NOT reach the pass (the lang-item class, same shape as
  656's `CStr` lang-item refusal).
- `!is_in_const_context(cx)` — const contexts silent.
- `find_assert_args` + the `PanicCall::Display(_)` / `PanicCall::Format(_)`
  refusal — a hand-written assertion message (`assert!(a == b, "msg")`,
  `assert!(a == b, "{}", x)`) is EXEMPT ("Don't lint if the user has a
  painstakingly written assertion message").
- `implements_trait(Debug)` on BOTH sides + `!is_raw_ptr()` on BOTH —
  non-`Debug` operands and raw pointers stay silent (the emission cannot print
  them).
- `assert_ne!`-facing side ONLY: `ConstEvalCtxt` rejects a constant either side
  ("the output of `debug_assert_ne` isn't very useful when one of the sides is a
  constant value") — `assert!(a != 3)` and `assert!(3 != a)` stay silent.
  `assert_eq!` has no such const gate.
- Emission: a TWO-PART `MachineApplicable` multipart suggestion —
  `(macro_name_span.shrink_to_hi(), "_eq"/"_ne")` + `(eq_span, ", ")` where
  `eq_span` is the gap BETWEEN the two operand spans (NOT the operator's own
  span: `cond.span.with_lo(lhs.hi()).with_hi(rhs.lo())` — it swallows the
  surrounding whitespace incl. newlines/multi-line spans); spans are snapped
  back to the caller context via `walk_span_to_context`; the fallback when
  either operand's span is foreign is a `span_help` (no suggestion).

## Value axis (the honest note)

The rewrite changes the PANIC MESSAGE: `assert!(a == b)` panics with
`assertion failed: a == b`; `assert_eq!(a, b)` panics with
`assertion failed: `(left == right)`` + the two Debug values. That change is
the lint's STATED PURPOSE ("provides some additional debug information") —
it is an intended, disclosed behavior change (the same class as any
assertion-message rewrite), not a semantic divergence: the pass/fail verdict of
the assertion is identical (PartialEq::eq on both sides), the evaluation order
is left-then-right on both sides, and each side is evaluated exactly once on
both sides.

## Probe questions (T2)

1. MA applied-identity: `assert!(a == b)`/`assert!(a != b)`/
   `debug_assert!` arms — does the applied program compile and produce the
   same assertion PASS/FAIL behavior (fail-fast: the same first-failing
   assert)?
2. The message-change class: capture the panic payload of a failing applied
   arm and assert it CHANGED (the intended change), never a silent identical
   claim.
3. The const-operand trust arm (`assert!(a != 3)` — Ne + const side, silent)
   and the naive rewrite that a shape-matcher would apply there.
4. The non-Debug trust arm (silent; naive rewrite E0277 via the Debug bound).
5. The raw-pointer trust arm (silent).
6. The message-exempt trust arm (`assert!(a == b, "msg")` — silent).
7. The custom same-named macro trust arm (silent upstream, naive shape
   rewrite applied-and-breaks or applied-and-message-differs — the lang-item
   class).
8. Multi-line operand spans (the eq_span gap swallows a newline — applied?
   compile?).
9. allow-by-default witness: no `-W` flag at all → zero diagnostics.

## Files

- This plan (claim; highwater 657→660 at claim — 658/659 were consumed by the
  batch-646-era allocations between the walk's screens)
- `../.research/661_manual_assert_eq.md` (highwater 659→661)
- `scripts/plan660_assert_eq_probe.py`
