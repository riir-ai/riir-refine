# Clippy manual_pattern_char_comparison: the screen (Research 656)

[Plan 654](../.plans/654_manual_pattern_char_comparison_screen.md) · claim
`7624872f4` · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/string_patterns.rs) —
a **standalone top-level module** (`string_patterns.rs`, walk intel confirmed),
shared with pedantic `single_char_pattern` in one `StringPatterns`
`impl_lint_pass` (`declared_lints` → `crate::string_patterns`); located via the
walk's banked intel + read at the pin.

**Verdict: review-only.** The suggestion is MachineApplicable and applied-
identical on every canonical shape (9/9 firing fixtures, stdout byte-identical
after a mechanical byte-offset splice) — but the whole-closure replacement
changes the concrete `Split` pattern parameter type, and downstream dispatch on
that type FLIPS (research 574's class, re-measured at this pin). No local
refusal can pre-gate it: the flip depends on impls the matcher cannot see.

## The guard (source-read at `b940084d7e`)

`MANUAL_PATTERN_CHAR_COMPARISON`, `#[clippy::version = "1.81.0"]`, **`style`**
group (warn-by-default). The pass fires per method call:

1. **The method name is in `PATTERN_METHODS`** — a static table of 22 `str`
   pattern-consuming methods (`contains`, `starts_with`, `ends_with`, `find`,
   `rfind`, `split`, `split_inclusive`, `rsplit`, `split_terminator`,
   `rsplit_terminator`, `splitn`, `rsplitn`, `split_once`, `rsplit_once`,
   `matches`, `rmatches`, `match_indices`, `rmatch_indices`,
   `trim_start_matches`, `trim_end_matches`, `replace`, `replacen`) each with
   the pattern argument's table POSITION (`splitn`/`rsplitn` at 1, everything
   else at 0); the arg is `args.get(pos)`. The table is name-keyed only — but
   the next check is what carries the resolution weight.
2. **The adjusted receiver type is `&str`**: `ty::Ref(_, ty, _)` with
   `ty.is_str()` on `expr_ty_adjusted(receiver)`. A `String` receiver and ANY
   `Deref<Target=str>` receiver reach it through the auto-deref adjustment
   (probe f7, and the Custom fixture below) — an INHERENT same-named method on
   a custom type does NOT (the adjusted receiver is `&Custom`; probe t3 stays
   silent).
3. **The pattern arg is a closure** whose first param is a `PatKind::Binding`;
   the body is walked with `for_each_expr`:
   - `Eq` binary with one side resolving to that binding (`res_local_id`) and
     the other side **char-typed** (`expr_ty_adjusted(..).is_char()`, not
     from_expansion, `switch_to_eager_eval`) — its span collected;
   - `Or` descends;
   - a `Match` with NO guard whose scrutinee is the binding and whose root is
     the real `matches!` macro (`matching_root_macro_call`) collects char-
     literal or-pattern spans (`PatExprKind::Lit`, non-negated) via
     `walk_short`;
   - **any other shape Breaks the traversal** → silent. Measured silences:
     `!=` (Ne), `&&`, a cast on the compared side (`c as u8` — u8 is not
     is_char), a guard-carrying `matches!`, a plain non-macro `match`, a
     macro-wrapped call site (`from_expansion`), the inherent-split custom
     type.
4. **MSRV**: more than one collected char span requires
   `msrvs::PATTERN_TRAIT_CHAR_ARRAY` = **1.58.0** (the `[char; N]` Pattern
   impl); a single span fires ungated (probe f4).
5. **The emission replaces the WHOLE closure span** (the primary span is the
   closure text, byte-verified): one collected span → the bare snippet
   ("consider using a `char`"), several → `[c1, c2, …]` ("consider using an
   array of `char`") — `Applicability::MachineApplicable` on every probed
   shape. Subtle: the char side passes on a **char-typed variable** (is_char is
   typeck, probe f8) so the emitted snippet can be a bare identifier —
   `split(x)` with `x: char`, which is valid and identical.

## The headline divergence class (re-measured; research 574 stands)

The suggestion textually replaces only the closure argument, but the
replacement changes the closure's TYPE from a unique `{closure}` to
`[char; N]` — so the concrete parameter of the returned
`Split<'_, Pattern>` moves with it. Any downstream code that dispatches on
that parameter type changes behavior. Measured (probe `d1_split_dispatch_flip`):

- a `Deref<Target=str>` receiver with a blanket `impl<T> Class for &T` and an
  exact `impl Class for std::str::Split<'_, [char; 2]>` prints `generic`
  before the rewrite and `array` after — while the SPLIT OUTPUTS
  (`["é", "a", "b"]`) are byte-identical on every line;
- the flip is fired by the exact-impl-vs-blanket-autoref resolution order
  (by-value receiver probe finds the exact impl only once the parameter is
  the array);
- research 574's conclusion holds verbatim: even proving the receiver is a
  `String` leaves the dispatch flip exposed — it depends on impls written
  ELSEWHERE that no local shape can enumerate. There is no attribute-above-
  style local refusal (the derivable_impls precedent) because the hazard is
  not syntactic.

Silent-arm naive-rewrite classes, all measured: `!=` and `&&` closures compile
into an INVERTED set (SILENT_DIVERGE ×2); a guard-carrying `matches!` loses its
guard condition (SILENT_DIVERGE); an inherent same-named `split` breaks E0277
under the naive array (SILENT_BREAK); a plain non-macro `match` — a genuine
upstream FP by the macro-resolution guard — happens to rewrite IDENTICALLY
(SILENT_LUCKY, recorded as an FP-not-corruption note).

## Replay (probe `scripts/plan654_pattern_char_probe.py`, PASS 22 assertions / 17 fixtures)

Ran on m3, rustc 1.99.0, clippy-driver 0.1.99 (`b940084d7e`, the pinned
driver). Firing shapes: split 2-char, contains 2-char, `matches!` arm, single
char, the upstream doc's 4-char `trim_end_matches`, mixed Eq+`matches!`
traversal, String receiver, runtime-char side, `splitn` positional arg — each
fired MachineApplicable with the whole-closure primary span; every suggestion
spliced mechanically (UTF-8 **byte** offsets — the é fixture caught a
char-indexed first draft, the probe's own authoring defect) and the applied
program compiled and ran byte-identical to the original. Trust shapes: the
seven silences above, plus the dispatch-flip divergence reproduced exactly.

## Coverage + evidence census

- Zero corpus hits at HEAD (`grep -rn manual_pattern_char_comparison corpus/ src/` →
  empty); no proposer.
- Zero default-eco evidence rows: `.benchmarks/094_default_level_fired_histogram.md`
  and `.benchmarks/061_trained_drafter_phase0_stop.md` have no
  `manual_pattern_char_comparison` rows.
- Prior intel: [Research 574](574_clippy_byte_length_and_char_patterns.md)
  (plan 569) already withheld the automatic fix on the same dispatch class —
  this screen formalizes the guard shape at the current pin and re-measures
  the class (its earlier "generic → array" row).

## Verdict

**Queue outcome: no corpus change (review-only).** The lint is real and its
canonical rewrites are applied-identical, but the auto-fix admission bar fails
on one measured, un-pre-gateable divergence class (the Split-parameter
dispatch flip) plus three measured silent-arm corruptions a shape-only
matcher would ship. Upstream's own MA stamp is the P113 upstream fix-space —
a user act, never a corpus auto-fix.

The manual-family walk's remaining unscreened default-firing rows:
`manual_while_let_some`, `manual_c_str_literals`, `manual_dangling_ptr`
(plus the allow-level `manual_assert_eq`).
