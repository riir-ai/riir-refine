# Clippy manual_main_separator_str: typeck-guarded surface, zero evidence mass

**Status:** Review only, 29 December 2026 ICT. The adjusted-type guard (`&str` expected) is invisible to a syntax-only proposer; zero default-eco evidence rows.

[Plan 647](../.plans/647_main_separator_str_screen.md) · claim `8f7973a2` · [upstream lint source](https://github.com/rust-lang/rust/blob/b940084d7e/src/tools/clippy/clippy_lints/src/manual_main_separator_str.rs) · [MAIN_SEPARATOR_STR](https://doc.rust-lang.org/std/path/constant.MAIN_SEPARATOR_STR.html)

On amo, Clippy 0.1.99 at `b940084d7e` (edition 2021) suggested
`std::path::MAIN_SEPARATOR_STR` (MachineApplicable) for the canonical
shape, and the applied form compiled with identical output:

| Fixture | Fires | Applied result |
|---|---|---|
| `let s: &str = &std::path::MAIN_SEPARATOR.to_string();` | yes | compiles, identical |
| `format!("a{}b", &std::path::MAIN_SEPARATOR.to_string())` | yes | compiles, identical |
| `let s: &String = &std::path::MAIN_SEPARATOR.to_string();` | **no** | — |
| `let s: String = std::path::MAIN_SEPARATOR.to_string();` | no | — |

## The typeck guard (the deciding arm)

Upstream fires only when the WHOLE expression's **adjusted type** is
`&str` (`cx.typeck_results().expr_ty_adjusted(expr)` — source read at
`b940084d7e`). Two consequences for a syntax-only proposer:

1. **The surface extends beyond annotation-visible contexts.** The
   format-arg arm measured above fires in a position where no `: &str`
   annotation exists — the expected type is inferred from the macro's
   format machinery. A syn matcher keyed on annotated lets would miss the
   common spellings; one keyed on the bare `&X.to_string()` SHAPE would
   over-fire.
2. **Over-firing breaks the build.** On a `&String`-annotated binding the
   identical syntactic shape is SILENT upstream — the adjusted type is
   `&String`, not `&str`. A shape-only proposer emits
   `let s: &String = MAIN_SEPARATOR_STR;`, an E0308
   (`&'static str` into a `&String` binding). The measured silence is the
   trust arm: the safe gate is annotation-visible contexts only (`&str` /
   `&'static str` bindings and returns), and the return spelling needs
   `&'static str` (a plain `-> &str` return of a body-local borrow does
   not even compile — E0106/E0515, both fixture-drafted and discarded).

## Verdict

REVIEW-ONLY, three legs:

1. **Typeck territory** — the firing surface includes
   annotation-invisible positions (format args) whose safe gate needs the
   adjusted type; the shape-only alternative emits broken code on
   `&String` contexts (measured silent upstream, E0308 if fired).
2. **Zero evidence mass** — 0 rows in the default-eco histograms (Bench
   094 t03/t04 + Bench 061 grepped 2026-12-29); the lint never entered the
   evidence-ranked head.
3. **Thin value at any gate** — even the safe narrow surface (&str-annotated
   lets/returns) would carry zero measured firing evidence, the bar that
   carried `derivable_impls` (16 rows) is nowhere near met.

## Replay

```bash
RUSTUP_TOOLCHAIN=1.99.0 clippy-driver --edition=2021 \
  -W clippy::manual_main_separator_str --error-format=json probe.rs 2>&1 | head -20
```

```rust
fn main() {
    // fires: adjusted type is &str
    let s: &str = &std::path::MAIN_SEPARATOR.to_string();
    println!("{}", s == "/");
}
```

The full 4-fixture matrix re-runs as:

```bash
py scripts/plan647_main_separator_probe.py
```

No corpus rule was added; no proposer was added. The manual-family walk's
remaining unscreened default-firing rows after this screen:
`manual_filter_map`, `manual_ignore_case_cmp`, `manual_noop_waker`,
`manual_pattern_char_comparison`, `manual_split_once`,
`manual_while_let_some`, `manual_c_str_literals`, `manual_dangling_ptr`
(plus the allow-level `manual_assert_eq`).
