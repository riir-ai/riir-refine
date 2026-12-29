# Clippy manual_ignore_case_cmp: the screen (Research 654)

**Status:** Review only, 29 December 2026 ICT. A typeck/dispatch-guarded surface with ZERO applied-suggestion divergence classes (the suspected scalar-u8 break class was refuted by the probe — upstream is fully sound on every fired shape measured); zero corpus rules; zero default-eco evidence rows. The honest findings are the conservative macro downgrade + four naive-rewrite corruption/break classes on the SILENT shapes.

[Plan 651](../.plans/651_manual_ignore_case_cmp_screen.md) · claim `5d52e0ce` · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/manual_ignore_case_cmp.rs) — a **standalone top-level module** (`clippy_lints/src/manual_ignore_case_cmp.rs`, version 1.84.0, `perf` warn-by-default, no `conf`/MSRV wiring, no adjacent lint in the file — unlike plan 649's shared `methods/filter_map.rs`). Upstream's own UI test (`tests/ui/manual_ignore_case_cmp.rs`, same pin) read for provenance — it annotates the u8 scalar-pair + byte-literal shapes and the macro shapes as FIRING, and the `char::to_ascii_lowercase(&b)` associated-fn shapes as deliberate TODO silence.

On amo, Clippy 0.1.99 at `b940084d7e` (edition 2021), probe
`scripts/plan651_ignore_case_probe.py` **PASS 23/23** (warn-by-default
proven with NO flag on three shapes at once — `clippy-driver -W help`
does not list clippy lints at this driver):

| Fixture | Fires | Applied result |
|---|---|---|
| str pair (`a.to_ascii_lowercase() == b.to_ascii_lowercase()`) | yes, MA | compiles, identical — emitted `a.eq_ignore_ascii_case(b)` asserted |
| str-literal right (`== "abc"`) | yes, MA | compiles, identical — NO deref prefix for str literals |
| char-literal right (`== 'a'`) | yes, MA | compiles, identical — **`&` prefix for Char literals**: `c.eq_ignore_ascii_case(&'a')` |
| String pair | yes, MA | compiles, identical — **`&` prefix for String**: `a.eq_ignore_ascii_case(&b)` (`&String` → `&str` deref coercion) |
| `!=` negation | yes, MA | compiles, identical — **`!` prefix**: `!a.eq_ignore_ascii_case(b)` |
| `&[u8]` slice pair | yes, MA | compiles, identical — no prefix (the `[u8]` SLICE method takes `&[u8]`) |
| byte-str literal right (`== b"abc"`) | yes, MA | compiles, identical — ByteStr literals get no prefix (unsized coercion) |
| char pair | yes, MA | compiles, identical — `a.eq_ignore_ascii_case(&b)` (`char::eq_ignore_ascii_case(&self, other: &char)`) |
| `Vec<u8>` pair | yes, MA | compiles, identical — `&` prefix; `&Vec<u8>` deref-coerces to `&[u8]` |
| uppercase pair (both `to_ascii_uppercase`) | yes, MA | compiles, identical — the direction requirement accepts all-upper too |
| OsStr pair | yes, MA | compiles, identical — `OsStr::eq_ignore_ascii_case<S: AsRef<OsStr>>`; no prefix |
| **chained shape** (`a.to_uppercase().to_ascii_lowercase() == b.to_ascii_lowercase()`, the UI-test row) | yes, MA | compiles, identical (inputs incl. `ß`/`SS`) — the emission **DROPS the outer `to_ascii_lowercase` on BOTH sides** (the receiver snippets): `a.to_uppercase().eq_ignore_ascii_case(b)` |
| **receiver inside a local macro** (the UI-test `wrongly_unmangled_macros` shape) | yes, MA | compiles, identical — the receiver snippet keeps the call-site ctxt so the suggestion stays MachineApplicable with REAL text |
| **u8 scalar pair** (`x.to_ascii_lowercase() == y.to_ascii_lowercase()`) | yes, MA | compiles, identical — `x.eq_ignore_ascii_case(&y)`: the **suspected fire-and-breaks class REFUTED** (see below) |
| u8 + byte literal right (`== b'a'`) | yes, MA | compiles, identical — `x.eq_ignore_ascii_case(&b'a')` |
| byte literal left (`b'a' == y.to_ascii_lowercase()`) | yes, MA | compiles, identical — the deref prefix follows the RIGHT side, not the literal side |
| **macro-wrapped** (the whole comparison inside `cmp!("a", "A")`) | yes, **MaybeIncorrect (conservative)** | **the replacement carries REAL call-site snippets** (`"a".eq_ignore_ascii_case("A")`) — no `..` placeholders: `snippet_with_context` falls back to the source callsite text while downgrading the applicability; applied it compiles + is behavior-identical, so the downgrade is pure conservatism (disclosed, r1) |
| Unicode `to_lowercase` pair (Greek Σ/σ) | **no** | the guard names only `to_ascii_lowercase`/`to_ascii_uppercase`; the naive chain-dropped rewrite **DIVERGES** (`true true false` → `false true false` — the Greek-sigma class; research 634's É/é accent pair the prior premise) |
| mixed case direction (`a.to_ascii_lowercase() == b.to_ascii_uppercase()`) | **no** | the `l_lower == r_lower` requirement; the naive rewrite **DIVERGES** (`false false` → `true true`) |
| Deref receiver (`w: &Word`, `Deref<Target = str>`, inherent `eq_ignore_ascii_case` lookalike) | **no** | the receiver-type check reads `expr_ty(receiver).peel_refs()` = `Word` (never the autoderef target); the naive autoderef-aware rewrite **compiles and CORRUPTS** (`true` → `false` — the inherent method wins dispatch; research 634's `shadow` arm measured the same) |
| custom receiver type with an inherent `to_ascii_lowercase` lookalike | **no** | the receiver-type check; the naive rewrite has no `eq_ignore_ascii_case` to call — **E0599** (fire-and-breaks class) |
| two literals (`"abc" == "ABC"`) | **no** | the guard needs at least one `ToAscii` side (constant-folding territory) |
| associated-fn call (`char::to_ascii_lowercase(&b)`) | **no** | `get_ascii_type` matches `ExprKind::MethodCall` only — upstream's own TODO silence (a shape-only matcher keyed on the method name in calls generally would fire where upstream doesn't) |

## The guard (the deciding arms, source read at `b940084d7e`)

1. **The comparison shape** — `Binary(Eq|Ne)`; `get_ascii_type` on BOTH
   sides; each side is either a `to_ascii_lowercase`/`to_ascii_uppercase`
   **method call** (name-keyed, NO method resolution — but see 2) or a
   **literal**; two literals are silent.
2. **The receiver-type check IS the resolution guard** —
   `cx.typeck_results().expr_ty(receiver).peel_refs()` must be
   char / u8 / Vec / String (`needs_ref_to_cmp`) / str / slice /
   OsStr / OsString. On these types the inherent `to_ascii_*` methods
   always win method resolution, so a custom lookalike on a custom type
   stays silent (measured), and a Deref-into-str receiver (`&Word` with
   `Deref<Target = str>`) stays silent because the check reads the
   EXPRESSION's type, never the autoderef chain (measured corrupt via
   the naive rewrite — the research 634 `shadow` arm).
3. **The same-direction requirement** — `(ToAscii(l), ToAscii(r))` fires
   only when `l == r`; mixed directions are silent (and the naive
   rewrite measurably corrupts: `lower(a) == upper(b)` is not an ASCII
   case-insensitive compare).
4. **The deref prefix follows the RIGHT side only** — `&` for
   `needs_ref_to_cmp` types (u8/char/Vec/String) and Char/Byte
   literals; nothing for str/slice/ByteStr literals. The left side
   needs no prefix (the method is `&self` — autoref).
5. **The emission drops the outer `to_ascii_*` calls on both sides**
   (the snippets are the method-call RECEIVERS). Soundness rests on
   the identity `eq_ignore_ascii_case(x, y) ⟺ x.to_ascii_lowercase() ==
   y.to_ascii_lowercase()` (true for str/char/OsStr/u8) — which is
   exactly why Unicode `to_lowercase` must stay OUTSIDE (the identity
   fails for Unicode lowercasing, and the naive rewrite of that shape
   measurably corrupts).
6. **The `!` negation** for `Ne`; the whole-`expr.span` verbose
   suggestion; Applicability starts MachineApplicable and downgrades
   through `snippet_with_context` — which for cross-ctxt snippets
   falls back to the **source callsite text** (real snippets) while
   downgrading to MaybeIncorrect (the conservative macro downgrade,
   measured r1 — NO `..` placeholders, applied identical).

## The refuted suspicion (the honest negative of record)

The screen's pre-registered headline suspicion — that the guard's `&`
prefix emits `&y` (`&u8`) where `u8::eq_ignore_ascii_case` wants
`&[u8]`, making upstream's own MachineApplicable suggestion fail to
compile on the u8 shapes upstream's own UI test annotates as FIRING —
was **REFUTED by the probe**: the scalar
`impl u8 { pub const fn eq_ignore_ascii_case(&self, other: &u8) -> bool }`
(`library/core/src/num/mod.rs` at the pin) takes `&u8`; the `&[u8]`
signature belongs to the `[u8]` SLICE method, which `&Vec<u8>` reaches
by deref coercion and `&[u8]` passes directly. All three u8 arms
applied compile + behavior-identical. The manual-family walk's first
unit with ZERO applied-suggestion divergence classes.

## Verdict

**REVIEW-ONLY** — no corpus change, no proposer:

- zero corpus rules; zero default-eco evidence rows (Bench 094
  histogram + Bench 061 grepped — the value axis pre-reads thin);
- the guard is typeck territory (`expr_ty` + peel_refs + diag names +
  the LangItem::String check) — three of the four corruption classes
  measured are invisible to a shape-only matcher and fire corrupt
  through exactly the rewrites a naive proposer would emit
  (to_lowercase chain-drop, mixed direction, Deref receiver);
  the fourth is an E0599 break (custom receiver);
- upstream's own suggestion is sound on every fired shape measured —
  no divergence class to bank, nothing to fix upstream.

Prior intel: [Research 634](634_bits_and_ascii.md) (plan 630's
compiler-edit lane) already measured four shapes on m3 — str/upper/
bytes MA-identical, Unicode silent with the divergence premise, and
the `shadow` Deref arm applied-by-hand divergent; this screen adds the
u8 signature fact, the chained-shape chain-dropping emission, the
macro downgrade mechanics, and the associated-fn silence.
