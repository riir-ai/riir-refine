# Clippy manual_hash_one fires a broken suggestion on inherent build_hasher receivers

**Status:** Review only, 29 December 2026 ICT. The suggestion is typeck-territory (fires-and-breaks measured); zero default-eco evidence mass.

[Plan 646](../.plans/646_manual_hash_one_screen.md) · claim `debbb711` · [upstream Clippy fixtures](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/tests/ui/manual_hash_one.rs) · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/manual_hash_one.rs) · [BuildHasher::hash_one](https://doc.rust-lang.org/std/hash/trait.BuildHasher.html#method.hash_one)

On amo, Clippy 0.1.99 at `b940084d7e` (edition 2021) suggested a
three-part MachineApplicable edit: delete the `let mut hasher` binding,
delete the `hash` statement, and replace the `finish()` call with
`{build_hasher}.hash_one(&{hashed_value})`. All firing fixtures compiled
after the edit, and digests were identical (a fixed-seed `BuildHasher`
over `DefaultHasher::new()` gives deterministic digests, so before/after
equality is a real assertion, not a replay of compile success).

| Fixture | Fires | Applied result |
|---|---|---|
| canonical bool input | yes | compiles, digest identical |
| unsized `str` slice input | yes | compiles, digest identical (`d == hash_one(&slice)` → true) |
| owned `Vec` used after the hash | yes | compiles, identical (the `&` is upstream's own move-safety) |
| **inherent `fn build_hasher` on a plain struct** | **yes** | **emitted code FAILS to compile (E0599, no `hash_one` on the receiver type)** |
| `finish()` twice | no | — |
| two `hash` statements | no | — |
| `finish()` before `hash` | no | — |
| hash via a different hasher | no | — |
| no `hash` statement at all | no | — |

## The trust probe (the deciding arm)

The upstream match on the builder expression is NAME-ONLY — a method call
named `build_hasher` (source read at `b940084d7e`: `seg.ident.name ==
sym::build_hasher`, no `BuildHasher` trait check). A struct with its own
inherent `fn build_hasher` and no `BuildHasher` impl therefore fires, and
the emitted `{w}.hash_one(&true)` does not compile (`Weird` has no
`hash_one`). The probe fixture `f4_inherent_build_hasher` measures exactly
this: fires, emitted code fails (probe row PASS on the `fire_breaks`
expectation).

A syntax-only proposer cannot distinguish an inherent `build_hasher` from
a `BuildHasher` trait method — the receiver's trait provenance is typeck
territory (the B185 `missing_transmute_annotations` refuse precedent). A
safe narrow gate exists on paper (receiver identifier bound `impl
BuildHasher` / `: BuildHasher` in the enclosing signature, or a local
defined by `RandomState::new()`), but the value axis denies the batch
first: see below.

## The residual-warning note

Upstream's own comment concedes the emitted `&` may be needless
("needless_borrows_for_generic_args will take care of removing the & when
it isn't needed") — on a `bool` input the fixed code carries a NEW style
warning our corpus does not consume (that lint is type-blind refused,
B228). A rulewright emission would either keep the `&` (accepting a
created warning) or attempt Copy inference it cannot do.

## Verdict

REVIEW-ONLY, three legs:

1. **Typeck territory** — the firing surface includes shapes whose emitted
   fix does not compile, and syntax cannot separate them (the trust probe).
2. **Zero evidence mass** — `manual_hash_one` carries 0 rows in the
   default-eco histograms (Bench 094 t03/t04 waves + Bench 061 manifest
   grepped 2026-12-29); it never entered the coverage head's evidence rank.
   The authoring bar that carried `derivable_impls` (16 evidence rows) is
   nowhere near met.
3. **Residual warning** — the `&` emission leaves a
   `needless_borrows_for_generic_args`-class warning on Copy-typed inputs.

## Replay

Save as `probe.rs` in an empty directory and execute the Bash block there.

```bash
RUSTUP_TOOLCHAIN=1.99.0 clippy-driver --edition=2021 \
  -W clippy::manual_hash_one --error-format=json probe.rs 2>&1 | head -20
```

```rust
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

struct Weird;

impl Weird {
    // an INHERENT build_hasher: no BuildHasher impl anywhere
    fn build_hasher(&self) -> DefaultHasher {
        DefaultHasher::new()
    }
}

fn digest(w: &Weird, v: bool) -> u64 {
    let mut hasher = w.build_hasher();
    v.hash(&mut hasher);
    hasher.finish() // clippy::manual_hash_one fires HERE
}

fn main() {
    println!("{}", digest(&Weird, true));
}
```

Applying the emitted `w.hash_one(&true)` yields
`error[E0599]: no method named hash_one found for struct Weird`. The full
9-fixture matrix (with the digest-identity controls) re-runs as:

```bash
py scripts/plan646_hash_one_probe.py
```

No corpus rule was added; no proposer was added. The manual-family walk's
remaining unscreened default-firing rows after this screen:
`manual_filter_map`, `manual_ignore_case_cmp`, `manual_main_separator_str`,
`manual_noop_waker`, `manual_pattern_char_comparison`, `manual_split_once`,
`manual_while_let_some`, `manual_c_str_literals`, `manual_dangling_ptr`
(plus the allow-level `manual_assert_eq`).
