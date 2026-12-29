# Clippy manual_dangling_ptr: the screen (Research 659)

**Status:** Review only, 29 December 2026 ICT. The rewrite is applied-identical
on every canonical shape where the literal's value equals the pointee
alignment (6/6) — but the lint's own MachineApplicable suggestion is **NOT
value-preserving in general**: `dangling::<T>()` is address
`align_of::<T>()`, so any `val < align` literal fires and the applied
program's pointer VALUE diverges (measured `2 as *const u64` → 8). Plus
two matcher-invisible axes (the `layout_of` alignment comparison; the
align_of arm's typeck `==` firing through a resolved alias) and one
silence divergence in the reverse direction (a const-item path is NOT
chased where the identical-shaped local-let chase fires).

[Plan 657](../.plans/657_manual_dangling_ptr_screen.md) · claim `3e737e73` ·
[upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/casts/manual_dangling_ptr.rs) —
a `casts` topical submodule (`casts/manual_dangling_ptr.rs`,
`#[clippy::version = "1.88.0"]`, **`style`** warn-by-default, MSRV
`MANUAL_DANGLING_PTR` = 1.84, read at `b940084d7e` — the pinned driver's
own commit), wired in the `Casts` pass's `check_expr` after
`unnecessary_cast`, gated `msrv.meets`.

**Verdict: review-only.** The canonical rewrites are applied-identical
(6/6 firing fixtures, stdout incl. `addr()` byte-identical after a
mechanical UTF-8 byte-offset splice) — but the value-change class makes
upstream's own MA emission an observable-behavior change on a shape it
fires by design, the layout/typeck axes are shape-invisible, and the
const-item asymmetry means a shape matcher diverges in BOTH directions.
Zero default-eco evidence rows. No corpus change.

## The guard (source read at `b940084d7e`)

`MANUAL_DANGLING_PTR`, version **1.88.0**, **`style`** group, MSRV
`MANUAL_DANGLING_PTR` (1.84 — the `ptr::dangling` stabilization). Wired
from `casts/mod.rs`'s `check_expr`:

1. **The dispatch** — `ExprKind::Cast(cast_from_expr, cast_to_hir)` only;
   `expr.span.in_external_macro` refuses EXTERNAL-macro spans,
   `is_hir_ty_cfg_dependant` refuses cfg-gated target types;
   `unnecessary_cast` is consulted first (with its own `from_expansion`
   gate) but does not intercept this shape. LOCAL macro_rules sources
   are NOT refused (measured t7: fires, the rewrite lands inside the
   macro definition body, applied-identical on the expansion's runtime
   addr).
2. **The admission** — `TyKind::Ptr` target (mutability picks
   `dangling` vs `dangling_mut`); the from side is `expr_or_init(cx,
   from)` — the cast expr itself OR, when it is a path to a LOCAL, its
   initializer (a let chase; a const ITEM path is not a local — measured
   f5: SILENT where a naive "path to const" shape key fires);
   `is_expr_const_aligned` then admits exactly two from shapes:
   - a `mem::align_of::<T>()` call whose single generic type EQUALS the
     target pointee (typeck `==` — a resolved alias fires, measured t4;
     a mismatched pointee stays silent, measured t5), or
   - a POSITIVE int literal whose value ≤ the pointee's `layout_of`
     ALIGNMENT (the `val == 0` early-out hands the shape to `zero_ptr` —
     measured t1: our code silent, the sibling fires; `val > align`
     silent, measured t2/t3).
3. **The pointee must be `is_sized`** (`*const [u8]` silent, t6); the
   pointee type must be resolvable through typeck.
4. **The emission** — MachineApplicable on the WHOLE cast span:
   `{std|core}::ptr::dangling[_mut]::<T>()` where the path root comes
   from `std_or_core(cx)` (no_std crates emit `core::`), the turbofish
   is the target Ty's `get_text` snippet, and `TyKind::Infer`
   (`as *const _`) emits NO turbofish (measured f3). A `get_text`-else-
   return gate on the target Ty span.

## The measured findings (probe 17/17)

| Class | Shape | Measured |
|---|---|---|
| Applied-identical | `4 as *const u32` (val == align), `align_of::<u64>() as *const u64`, `8 as *const _` (no turbofish), `8 as *mut u64`, the local-let chase (`let x = 4usize; x as *const u32`), a local macro_rules source | 6/6 fired MA, emitted `std::ptr::dangling...` text asserted per arm, applied compiles + stdout (incl. addr) byte-identical |
| **VALUE-CHANGE (headline)** | `2 as *const u64` (2 ≤ align 8 → fires MA) | applied `std::ptr::dangling::<u64>()` = address **8**; original addr **2** — the applied program's observable diverges; the same through a resolved alias (`2 as *const Big` → `dangling::<Big>()` addr 8 ≠ 2), where the layout read `align_of::<Big>()` is exactly what a shape matcher cannot compute |
| **Layout axis (silent)** | `9 as *const u8` (9 > 1), `5 as *const u16` (5 > 2) | SILENT via `layout_of` — a shape matcher cannot compute the alignment of an arbitrary pointee |
| **Typeck `==` axis** | `type U32 = u32; align_of::<U32>() as *const u32` fires; `align_of::<u32>() as *const u64` silent | the alias-vs-pointee equality is typeck territory |
| **Reverse silence divergence** | `const A: usize = 4; A as *const u32` | SILENT (`expr_or_init` resolves local bindings only) — a naive shape matcher keying "path as cast from" fires where upstream does not |
| Zero partition | `0 as *const u32` | our code silent; `zero_ptr` fires (the sibling's diagnostic asserted) — the emission differs (`null` vs `dangling`), never merge |
| Unsized pointee | `4 as *const [u8]` | SILENT (`is_sized`) |
| Local macro source | `mk!()` → `4 as *const u32` | FIRES (the rewrite lands inside the macro definition; applied-identical on the expansion's addr) — a shape matcher sees the macro body's tokens anyway, so no divergence here, recorded for completeness |
| Co-fire census | `4 as *const u32` | exactly one code: `clippy::manual_dangling_ptr` |
| Warn-by-default | 2 canonical shapes, NO `-W` flag | both fire at level `warning` |

## The honest reason review-only

1. **The value-change class**: `dangling::<T>()`'s contract is "a
   dangling but ALIGNED pointer" — the concrete address is `align_of::<T>()`,
   not the literal. Upstream fires on every `0 < val ≤ align` literal and
   its MA rewrite moves the address whenever `val != align`. A corpus
   fixer replaying the emission ships an observable behavior change on a
   shape upstream flags by design — the walk's strictest divergence class
   (worse than the c_str screen's compile-break: this one compiles and
   RUNS, silently different).
2. **The layout/typeck axes**: `val ≤ align_of(T)` needs `layout_of`;
   the align_of arm's generic-vs-pointee equality resolves aliases. Both
   are matcher-invisible (the B185 refuse class) — in both the firing and
   the silent direction.
3. **The reverse asymmetry**: the const-item path is not chased while the
   identical-shaped local-let path is — a shape matcher cannot reproduce
   the silence boundary.

Zero default-eco evidence rows (Bench 094 histogram + Bench 061 grepped —
no `manual_dangling_ptr` rows; the corpus "dangling" greps are sec's
dangling-global class, the interner's dangling-ID axis and a
dangling-doc-links note, different concepts). **Queue outcome: no corpus
change (review-only).** The manual-family walk's remaining unscreened
default-firing rows: none — the DEFAULT-firing walk is COMPLETE; the one
remaining row is allow-level `manual_assert_eq` (Plan 639's row list).

Probe: `scripts/plan657_dangling_ptr_probe.py` — PASS 17/17 (6 applied-
identical MA + 2 value-change measurements + 9 trust/census/witness arms)
at the pinned 1.99.0 driver (`clippy 0.1.99 b940084d7e`), edition 2021,
mechanical byte-offset splice + compile/run exact-output compare
(timeout-guarded 20 s).
