# Clippy manual_split_once: typeck+dataflow-guarded surface, zero evidence mass

**Status:** Review only, 29 December 2026 ICT. The guard is a HIR/typeck+dataflow conjunction invisible to a syntax-only proposer; every hazard class measured silent-upstream; zero default-eco evidence rows.

[Plan 648](../.plans/648_manual_split_once_screen.md) · claim `a7e2eafa` · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/methods/str_splitn.rs) — the lint lives in the **splitn topical file** (`methods/str_splitn.rs`, shared with `needless_splitn`), not a top-level `manual_split_once.rs`; located via `declared_lints.rs` (`MANUAL_SPLIT_ONCE_INFO → crate::methods`) + the methods tree listing. Walk intel banked the same way: `manual_while_let_some` → `loops`, `manual_pattern_char_comparison` → `string_patterns.rs` (top-level file), `manual_filter_map` → `methods/filter_map.rs` (the multi-lint filter_map topical file), `manual_c_str_literals` → `methods/manual_c_str_literals.rs`, `manual_dangling_ptr` → `casts`.

On amo, Clippy 0.1.99 at `b940084d7e` (edition 2021), probe
`scripts/plan648_split_once_probe.py` **PASS 14/14**:

| Fixture | Fires | Applied result |
|---|---|---|
| `"a=b=c".splitn(2, '=').nth(1).unwrap()` | yes | compiles, identical (`b=c`) |
| `"a=b=c".splitn(2, '=').nth(1)` (bare) | yes | compiles, identical — the `.map(\|x\| x.1)` arm |
| `....skip(1).next().unwrap()` | yes | compiles, identical |
| `s.splitn(2, '.').nth(1)?` (fn → Option) | yes | compiles, identical |
| `"a=b=c".rsplitn(2, '=').nth(1).unwrap()` | yes | compiles, identical (`a=b`) — emitted field **`.0`** asserted (the component swap) |
| indirect two-`next().unwrap()` pair | yes | 3-part multipart applies, compiles, identical (`a\|b.c`) |
| rsplitn indirect (r-then-l) | yes | multipart with **swapped names** `(r, l)`, compiles, identical (`a.b\|c`) |
| `let n = 1; ...nth(n)` | **no** | const-eval declined a non-const local at this driver — a literal-keyed matcher misses this shape too (record, not a gate) |
| inherent `splitn`/`nth` on a custom type | **no** | the fire-and-breaks class: a shape-only matcher emits `.split_once()` on a type that has none (E0599) |
| `[0,1,2].splitn(2, ..).nth(1).unwrap()` (slice) | **no** | slices have `splitn`, no `split_once` — fire-and-breaks (E0599) |
| local inherent `next_tuple()` lookalike | **no** | the itertools PATH check (`ITERTOOLS_NEXT_TUPLE.matches`) |
| indirect pair + third `next()?` | **no** | the `!local_used_after_expr` dataflow check |
| indirect same-name bindings | **no** | the DISTINCT-name structural check |
| indirect + shadowing second stmt | **no** | second stmt is not an iter usage |

(The itertools-firing `next_tuple()` arm is not probed standalone — it
needs the dep; the direct arms cover the transform surface and the
lookalike arm covers the path-resolution hazard.)

## The guard (the deciding arms)

Upstream fires only through a conjunction of facts a syntax-only proposer
cannot recover (`check` + `parse_iter_usage` + `check_manual_split_once_indirect`,
source read at `b940084d7e`):

1. **Adjusted-type `str` receiver** —
   `expr_ty_adjusted(self_arg).peel_refs().is_str()`. Non-str receivers
   with their own inherent `splitn`/`nth` (custom types, slices) are the
   silent-upstream/E0599-if-fired class — two measured rows.
2. **Real-`Iterator` resolution on every hop** — `next`/`nth`/`skip`
   must resolve through `trait_of_assoc(did) == Some(Iterator)`; the
   `unwrap` must be `Option::unwrap` (diag item); `?` is matched via the
   `TryTraitBranch` lang-item desugar. An inherent method intercepting
   the name stays lint-free (the B185 class).
3. **Itertools path resolution for `next_tuple`** — a same-named local
   inherent method is silent (measured).
4. **Const-evaluated `nth` index** — `ConstEvalCtxt::eval_local`;
   `nth(n)` with a local `n` measured SILENT at this driver.
5. **MSRV 1.52** (`msrvs::STR_SPLIT_ONCE`).
6. **The indirect arm's five structural facts** — the splitn expr
   initialises a `mut`-bound local; two FOLLOWING same-scope statements
   each bind an immutable (`BindingMode::NONE`), DISTINCT-named local
   through `next()`; the unwrap kinds agree; and
   `!local_used_after_expr` (a dataflow query over the enclosing block).
   Third-usage and same-name shapes measured silent; firing either would
   delete a live use or emit a double-binding `let (x, x) = ..`
   (E0430-class).
7. **The rsplitn component swap is correctness-bearing** — `rsplitn`
   yields right-first, so upstream emits field `.0` (direct), the
   `(y, x)` map (NextTuple), and SWAPPED multipart names `(r, l)`. A
   matcher that forgets the swap is silently wrong-part, not a compile
   error.

## Consequences for a syntax-only proposer

- The firing surface is span-WIDE (`usage.span` covers the whole
  `next/nth/skip → unwrap/?` chain, or the whole indirect `let` block
  with a 3-part multipart edit) and dataflow-dependent — none of it is
  expressible in syn without re-deriving typeck and HIR-parent facts.
- Over-firing is the measured failure direction: custom-inherent and
  slice receivers are both fire-and-breaks (E0599), the third-usage and
  same-name shapes are fire-and-corrupt (deleted live use / double
  binding), and a swap-less rsplitn emission is silently wrong-part.
- Zero default-eco evidence rows (grep over `.benchmarks/` histograms at
  authoring) — the value axis pre-reads thin on top of the guard cost.

**Verdict: REVIEW-ONLY** — the manual-family walk's screen holds; no
corpus rule is authored, the walk continues.
