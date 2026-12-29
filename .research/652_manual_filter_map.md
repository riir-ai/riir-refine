# Clippy manual_filter_map: the screen (Research 652)

**Status:** Review only, 29 December 2026 ICT. Typeck/resolution-guarded surface with two measured applied-suggestion divergence classes (one under MachineApplicable); zero corpus rules; zero default-eco evidence rows.

[Plan 649](../.plans/649_manual_filter_map_screen.md) · claim `0f76b1ab` · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/methods/filter_map.rs) — the lint lives in the **filter_map topical file** (`methods/filter_map.rs`, shared with `manual_find_map` and the two flatten lints `option_filter_map`/`result_filter_map`), exactly as plan 648's walk intel banked. Located + read at pin `b940084d7e`; upstream's own UI test (`tests/ui/manual_filter_map.rs`, same pin) read for provenance — its fire/no-fire matrix pinned several guard facts before the probe ran.

On amo, Clippy 0.1.99 at `b940084d7e` (edition 2021), probe
`scripts/plan649_filter_map_probe.py` **PASS 19/19** (both lints verified
warn-by-default with NO `-W` flag — `clippy-driver -W help` does not list
clippy lints at this driver):

| Fixture | Fires | Applied result |
|---|---|---|
| field receiver + `clone()` chain + `expect` (the issue_8920 class) | yes, MA | compiles, identical (`4`) — emitted `filter_map(\|x\| x.f.clone())` asserted |
| `iter_mut()` deref arm — `.filter(\|o\| o.is_some()).map(\|o\| o.unwrap_or(0))` | yes, MA | compiles, identical — emitted **`filter_map(\|o| *o)`** asserted (the typeck-derived deref prefix: `"*".repeat(expr_adjustments Deref count)`) |
| `matches!(x, E::A(_))` + if-let + `unreachable!()` map body | yes, MA | compiles, identical — emitted **`match` form** asserted: `filter_map(\|x\| match x { E::A(v) => Some(v), _ => None })` (the IfLetOrMatch parse emits a match even from an if-let original) |
| `matches!(x, E::A(v))` + map body already a match | yes, MA | compiles, identical — same match-form emission |
| distinct closure-param names + filter-side deref (`filter(\|n\| to_opt(*n).is_some()).map(\|a\| to_opt(a).expect(..))`) | yes, MA | compiles, identical — the SpanlessEq closure-param correspondence + local-id resolution (NOT text equality); the map param's own name carries into the emission (`filter_map(\|a\| to_opt(a))`) |
| Result arm + ref pattern + `unwrap_or` | yes, MA | compiles, identical — emitted **`.ok()` insertion** asserted: `filter_map(\|a\| to_res(a).ok())` |
| param-direct filter + `clone().expect` chain | yes, MA | compiles, identical — escapes the flatten intercept (the body segment is `expect`, not `unwrap`) — emitted `filter_map(\|x\| x.clone())` |
| **side-effect filter arm** (`filter(\|n\| to_opt(*n).is_some()).map(\|a\| to_opt(a).expect(..))` with counting `to_opt`) | yes, **MaybeIncorrect** | applied compiles + **DIVERGES** (`6 7` → `6 4`): the rewrite evaluates the shared call once instead of twice — upstream's own disclosure note, measured |
| **eager `unwrap_or(default)` drop** (`filter(\|x\| x.is_some()).map(\|x\| x.unwrap_or(fresh()))`, counting `fresh`) | yes, **MachineApplicable** | applied compiles + **DIVERGES** (`4 2` → `4 0`): the emitted snippet covers only the receiver (`snippet(map_arg.span)`), so the EAGERLY-EVALUATED default argument vanishes from the rewrite — **upstream's own MA suggestion drops eagerly-evaluated calls**; the side-effect guard reads only the FILTER receiver, never the map-side default |
| `find` adjacency (`find(\|n\| to_opt(*n).is_some()).map(..)`) | yes — code **`clippy::manual_find_map`** | compiles, identical — same machinery, `find_map(\|a\| to_opt(a))` emission (recorded, the adjacent lint in the same file) |
| custom inherent `is_some`/`expect` on a non-Option ADT | **no** | the ADT diagnostic check (`expr_ty(receiver).peel_refs().ty_adt_def()` + `get_diagnostic_name`); a shape-only matcher emits `filter_map(\|x\| x)` whose item type is the custom struct — fire-and-breaks (E0308 at the consumer) |
| non-Iterator receiver with inherent `filter`/`map` | **no** | the real-Iterator resolution check (`ty_based_def(map_recv).opt_parent`); shape-only fires `k.filter_map(...)` — fire-and-breaks (E0599) |
| `Option::filter().map()` (the std non-Iterator shape) | **no** | same resolution check; shape-only emits `opt.filter_map(...)` — Option has no `filter_map` — fire-and-breaks (E0599) |
| `unwrap_or_else` ending | **no** | only `{unwrap, expect, unwrap_or}` accepted |
| non-panic else arm on the matches! map body | **no** | the else must be `panic!`/`unreachable!` (`root_macro_call` + `is_panic`/`unreachable` name) |
| unit variant in `matches!` (`matches!(x, E::B)`) | **no** | the filter side needs a single-subpat TupleStruct pattern |
| map-side match body with a wildcard arm (`E::A(_) => 1`) | **no** | `expr_uses_local` needs a binding on the map side |
| "filter provides a reference" (`filter(\|n\| to_opt(n)...) .map(\|a\| to_opt(a)...)`, generic helper) | **no** | the upstream no_lint row — the deref-aware correspondence refuses the &T-vs-T mismatch (the `is_filter_param_ref` deref strip works only in the filter-side-deref direction) |
| **custom same-named `matches!` macro** | **no** | `matching_root_macro_call` resolves the macro DEF; a local `macro_rules! matches` stays silent — and the NAIVE shape rewrite measurably **corrupts** (custom even-only semantics `6` → rewrite keeps odd-A items `7`) |

## The guard (the deciding arms, source read at `b940084d7e`)

1. **The flatten lints intercept first and RETURN** — `option_filter_map`
   (`filter(|x| x.is_some()).map(|x| x.unwrap())` → suggest `.flatten()`)
   and `result_filter_map` (the `is_ok` twin). Their `is_method` on a
   closure requires the body's receiver to BE the closure param, so they
   only catch the param-direct shapes; MANUAL_FILTER_MAP owns field
   receivers, acceptable-method chains (`clone`/`as_ref`/`copied`/
   `cloned`/`as_deref`/`as_mut`/`as_deref_mut`/`to_owned`), `expect`/
   `unwrap_or` endings, and the `matches!` arm.
2. **Real-`Iterator` resolution** — `ty_based_def(map_recv).opt_parent()`
   must be the `Iterator` diag item. Inherent `filter`/`map` chains and
   the std `Option::filter` are silent (two measured fire-and-breaks
   classes).
3. **The Option/Result ADT diagnostic check** on the filter receiver —
   `expr_ty(receiver).peel_refs().ty_adt_def()` + `get_diagnostic_name`;
   custom inherent `is_some`/`expect` lookalikes are silent (measured).
4. **`matches!` root-macro resolution** — `matching_root_macro_call`:
   a same-named local macro stays silent, and the naive rewrite of its
   shape CORRUPTS (measured `6` → `7`).
5. **The map-side structural facts** — closure-param correspondence
   through `SpanlessEq` (+ the filter-side `*` deref strip; the
   distinct-name shape FIRES, the &T-vs-T shape stays silent — both
   measured), the accepted unwrap set `{unwrap, expect, unwrap_or}`,
   the panic/`unreachable!` else-arm requirement, and `expr_uses_local`
   (a binding required on the map side).
6. **Typeck-derived emission** — the deref prefix is
   `"*".repeat(count of Adjust::Deref in expr_adjustments(map_arg))`
   and the Result arm inserts `.ok()`. A shape-only matcher cannot
   recover either (the `*o` prefix and the `.ok()` insertion are both
   correctness-bearing).
7. **Applicability valve, and its GAP** — the side-effect check reads
   only the FILTER receiver (`can_have_side_effects`) → MaybeIncorrect
   + the once-vs-twice note. The MAP-side eager `unwrap_or(default)`
   argument is UNGUARDED: the emitted snippet is
   `snippet(map_arg.span)` — the receiver only — so the default
   argument vanishes from a **MachineApplicable** suggestion even when
   it carries calls with side effects (measured `4 2` → `4 0`).

## Verdict

**REVIEW-ONLY**, three independent grounds:

1. **Value axis thin** — zero corpus rules (the only repo mention is the
   adjacent `filter_map_bool_then` proposer's territory comment — a
   DIFFERENT surface: if/then-Some-None inside filter_map closures, no
   overlap with this filter+map chain screen), and zero rows in the
   default-eco evidence histogram (Bench 094 + Bench 061 have no
   `manual_filter_map` rows).
2. **The guard is typeck/resolution territory** — the ADT diagnostic
   check, the Iterator and root-macro resolutions, the deref-aware
   closure correspondence, and the typeck-derived emission (deref
   prefix + `.ok()` insertion) are all invisible to a syntax-only
   proposer; three fire-and-breaks classes and one fire-and-corrupt
   class measured silent-upstream (the B185 refuse class).
3. **Even upstream's MachineApplicable floor is not behavior-safe
   here** — the eager-default-drop divergence (r2) means an auto-apply
   lane keying on upstream MA would ship behavior changes upstream
   itself does not guard. No automatic rewrite eligibility.

No corpus change. The manual_find_map adjacency is recorded — same
file, same machinery, same verdict by construction. The walk's
remaining unscreened default-firing manual-family rows:
manual_ignore_case_cmp, manual_noop_waker, manual_pattern_char_comparison,
manual_while_let_some, manual_c_str_literals, manual_dangling_ptr
(+ allow-level manual_assert_eq).
