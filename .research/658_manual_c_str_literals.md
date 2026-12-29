# Clippy manual_c_str_literals: the screen (Research 658)

**Status:** Review only, 29 December 2026 ICT. The lint's MachineApplicable
surface is applied-identical on every canonical shape it fires (7/7) — but
the honest findings are three classes the corpus's fixer cannot carry
safely: the **`c_str` lang-item callee identity** (a custom same-named
`CStr` inherent is silent upstream; a shape-only matcher fires and the
applied rewrite is E0308), the **interior-NUL applied-break** (upstream's
own MA emission emits a c-literal that refuses to compile), and the
**HasPlaceholders-only half** (bare `from_bytes_with_nul` + both standalone
`.as_ptr()` arms, where upstream itself acknowledges the applied form's
pointee type "can differ and is platform dependent").

[Plan 656](../.plans/656_manual_c_str_literals_screen.md) · claim `9a606fb4` ·
[upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/methods/manual_c_str_literals.rs) —
a `methods` topical submodule (`methods/manual_c_str_literals.rs`,
`#[clippy::version = "1.78.0"]`, **`complexity`** warn-by-default, MSRV
`C_STR_LITERALS` = 1.77, read at `b940084d7e` — the pinned driver's own
commit; NOTE the source lives in rust-lang/rust at `src/tools/clippy/`,
NOT the rust-clippy repo — the first raw fetch 404'd there, research
651's walk intel held on the path).

**Verdict: review-only.** The canonical MA rewrites are applied-identical
(7/7 firing fixtures, stdout byte-identical after a mechanical UTF-8
byte-offset splice) — but the typeck-lang-item class is unpre-gateable by
a shape-only matcher, the interior-NUL class makes upstream's own MA
emission a fire-and-break, and the widest arm is HasPlaceholders-only.
Zero default-eco evidence rows. No corpus change.

## The guard (source read at `b940084d7e`)

`MANUAL_C_STR_LITERALS`, version **1.78.0**, **`complexity`** group,
MSRV-gated `C_STR_LITERALS` (1.77). Wired from `methods/mod.rs`:

1. **The dispatch-level gates** — `check_expr` returns early on
   `expr.span.from_expansion()`, and the `ExprKind::MethodCall` arm routes
   through `method_call(expr)`, which requires the receiver AND every arg
   to be non-expansion — so `check_as_ptr` never sees a macro-generated
   receiver (measured t9: silent; the garbage-suggestion path is
   unreachable).
2. **THREE entry points**:
   - **`check_as_ptr`** — a Cooked ByteStr or Str literal receiver of
     `.as_ptr()` with `.cast()` ancestors peeled (`peel_ptr_cast_ancestors`),
     SKIPPED when the parent call is a `CStr::` fn (the double-lint
     suppression, measured t10: exactly one diag on the from_ptr shape).
     Emission on the RECEIVER span, **HasPlaceholders always**, plus the
     note "an additional cast may be needed, since the type of
     `c\"\".as_ptr()` and `b\"\".as_ptr()` can differ and is platform
     dependent".
   - **`check`** — the callee must resolve to the **`c_str` LANG ITEM**
     (`cx.tcx.lang_items().c_str()`) via `QPath::TypeRelative`; with one
     non-expansion literal arg (ByteStr or Str, Cooked):
     `from_bytes_with_nul`/`_unchecked` → `check_from_bytes`; `from_ptr`
     → `check_from_ptr` (ByteStr only, arg peel-ptr-cast then `.as_ptr()`).
   - **Applicability matrix** — MachineApplicable when the result is
     immediately `.unwrap()`/`.expect()`ed (span = the wrapper call), for
     `_unchecked` (span = the call), and for from_ptr (span = the whole
     call); **HasPlaceholders** on bare `from_bytes_with_nul` (error
     handling must be removed — the emitted `c"..."` changes the bound
     type Result→&CStr, measured h1: forced apply = E0308).
3. **`rewrite_as_cstr`** — semantic NUL-termination required (the LAST
   byte only; **interior NULs are unguarded**), then the NUL stripped
   from the SOURCE-CALLSITE snippet by known suffix classes (raw NUL
   byte, `\x00`, `\0`); `trim_start_matches('b')` on the snippet; the
   `\u{0}` textual form finds no known suffix → None → silent.
   C string literals have **BYTE-escape semantics** (as in byte
   literals), so `\xff` round-trips — the non-ASCII class the source read
   suspected is REFUTED (measured b2: `c"\xff"` valid, applied-identical
   stdout `[255]`).
4. **Edition ≥ 2021** (`cx.tcx.sess.edition()`) — pre-2021 `c"..."` lexes
   as ident + string (measured t1: edition-2018 silent).

## The measured findings (probe 23/23)

| Class | Shape | Measured |
|---|---|---|
| Applied-identical | unwrap, expect, `_unchecked` (unsafe), `from_ptr`+`.cast::<c_char>()`, `\x00` suffix, raw-NUL-byte source, escaped quote (`rfind('"')` lands past the escape) | 7/7 fired MA, emitted `c"..."` text asserted per arm, applied compiles + stdout byte-identical |
| **Interior-NUL applied-break** | `b"a\0b\0"` + `.unwrap()` | fires MA (LAST byte only is checked); the applied `c"a\0b"` fails: `error: null characters in C string literals are not supported` — **upstream's own MachineApplicable emission is a fire-and-break** |
| Non-ASCII (refuted hazard) | `b"\xff\0"` + `.unwrap()` | fires MA `c"\xff"`; applied-identical (byte-escape semantics) |
| **HasPlaceholders** | bare `from_bytes_with_nul` (no unwrap); `b"foo\0".as_ptr()`; `"foo\0".as_ptr()` | fire with HP applicability + the pointee-type note; forced apply = E0308 (Result→&CStr type change; `CStr::as_ptr` → `*const c_char` vs `[u8]::as_ptr` → `*const u8`) — the fixer's replay lane never auto-applies HP |
| **Lang-item trust arm** | custom same-named `CStr` + inherent `from_bytes_with_nul_unchecked` | SILENT upstream (lang-item identity); the shape-only naive rewrite applied = E0308 (`&CustomCStr` expected) — **unpre-gateable by a syn matcher** (the B185 refuse class) |
| **Late-pass type-error silence** | `from_ptr(b"foo\0".as_ptr())` WITHOUT `.cast()`; `from_bytes_with_nul("foo\0")` (Str arg) | both ill-typed on this triple (c_char == i8; &str ≠ &[u8]) → the late pass emits **ZERO lint diagnostics** on a type-errored crate (measured: E0308 + abort only) — structurally unreachable-as-fire, not a guard |
| Trust silences | edition-2018, not-NUL-terminated, `\u{0}` suffix, raw byte string (`br"foo\0"` holds text, not NUL), macro constructor arg, macro as_ptr receiver, `CString::new` (NOT a CStr-fn entry point — the message names `CStr::new` but the guard keys the c_str lang item only) | all silent |
| Double-lint suppression | `CStr::from_ptr(b"foo\0".as_ptr().cast::<c_char>())` | exactly ONE diag (check_as_ptr's parent-call skip) |
| Warn-by-default | 2 canonical shapes, NO `-W` flag | both fire at level `warning` |

## The honest reason review-only

1. **The typeck class**: the callee identity is the `c_str` lang item —
   a shape-only syn matcher keying on the NAME `CStr::from_bytes_with_nul`
   fires on a custom same-named inherent where the applied `c"foo"` is
   E0308. There is no shape-level pre-gate (the B185 refuse class).
2. **The interior-NUL class**: even on the MA surface the corpus could
   replay, `b"a\0b\0"` fires MachineApplicable and the applied program
   does not compile. A shape matcher COULD decode the literal bytes and
   refuse interior NULs — but the fixer would then diverge from upstream
   on a shape upstream flags, and the class the corpus exists to replay
   is upstream's emission, not a safer variant of it.
3. **The HasPlaceholders half**: the widest arm (`check_as_ptr`) is
   never machine-applicable, and its forced apply changes the pointee
   type — upstream's own note is the admission.

Zero default-eco evidence rows (Bench 094 histogram + Bench 061 grepped —
no `manual_c_str_literals` rows). **Queue outcome: no corpus change
(review-only).** The manual-family walk's remaining unscreened
default-firing rows: `manual_dangling_ptr` (+ allow-level
`manual_assert_eq`).

Probe: `scripts/plan656_c_str_literals_probe.py` — PASS 23/23 (7 applied-
identical MA + 3 HP + 1 break + 1 refuted-hazard + 11 trust/note arms)
+ 1 double-lint + 1 warn-by-default witness at the pinned 1.99.0 driver
(`clippy 0.1.99 b940084d7e`), edition 2021, mechanical byte-offset splice
+ compile/run exact-output compare (timeout-guarded 20 s).
