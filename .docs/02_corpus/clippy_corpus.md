# ClippyCorpus — BLAKE3-committed lint fix corpus

The foundation (L0) of the clippy-fix pipeline. Each admitted lint is
distilled into a named rule with a bounded fix-space, stored as a
`(lint_name, buggy_code, fixed_code, lint_group)` tuple.

## Resolving names in map_or calls

On 2027-01-02, Clippy 1.99.0 (Rust 2024) marked two edits machine-applicable.
`option_map_or_none` suggested `value.and_then(|x| x.checked_add(1))`.
`result_map_or_into_option` suggested `result.ok()` only for the outer call.
Applying the two JSON suggestion spans and recompiling preserved all seven
output lines, including overflow, absent input and both error cases.

Keep both rewrites tied to compiler diagnostics. The inner call looks
identical, but its local `Some` returns `Some(45)` for `Ok(3)`. Replacing it
with `result.ok()` would silently return `Some(3)`.

```rust
fn main() {
    for value in [Some(4_i32), Some(i32::MAX), None] {
        println!("{:?}", value.map_or(None, |x| x.checked_add(1)));
    }
    for result in [Ok(3), Err("error")] {
        println!("{:?}", result.map_or(None, Some));
        {
            #[allow(non_snake_case)]
            fn Some(value: i32) -> Option<i32> { Option::Some(value + 42) }
            println!("{:?}", result.map_or(None, Some));
        }
    }
}

```

## Previous screens

[Plan 681](../../.research/675_option_fallback_screen.md) replayed six Option fallback edits (`da1f344b`).
Both branches preserved output. Keep `manual_unwrap_or_default` and
`option_if_let_else` review-only given their suggestion applicability.

Issue 317 (`01dad067`) narrowed the [boolean assertion proposer](../../src/domains/clippy_lints/proposers/bool_assert_comparison.rs).
An indexed result can compare equal to a boolean while lacking `Not`. In
serde_json 1.0.154, rewriting `assert_eq!(report["pass"], false)` to
`assert!(!report["pass"])` fails with E0600. The proposer now leaves indexed
operands intact, including through parentheses and in mirrored or debug
assertions. This conservative rule also skips indexing a boolean slice.
A comparison such as `scores[0] > 0` still yields a boolean and remains eligible.
The corpus seed and its expected output are unchanged.

[Plan 633](../../.plans/633_manual_instant_elapsed.md) keeps `manual_instant_elapsed`
advisory. Replacing `Instant::now() - sample()` with `sample().elapsed()` includes
time spent inside the call after sampling. [Research 637](../../.research/637_manual_instant_elapsed.md)
reproduces the difference with both binaries.

[Plan 625](../../.plans/625_manual_strip_mining.md) keeps unrestricted `manual_strip`
review-only. A trait on `String` can intercept the suggested method call even when both
versions compile. [Research 629](../../.research/629_manual_strip.md) includes the reproducer.

[Plan 624](../../.plans/624_manual_float_checks_mining.md) keeps unrestricted
`manual_is_finite` and `manual_is_infinite` edits review-only. The first can reject NaN
where the original accepts it. The second can lose the receiver type and fail with E0689.
[Research 628](../../.research/628_manual_float_checks.md) reproduces both on f32 and f64.

[Plan 623](../../.plans/623_implicit_saturating_sub_mining.md) keeps `implicit_saturating_sub`
review-only. The edit fails to compile when the integer type is inferred later, and drops a
read through a custom `Deref` or `Index`. [Research 627](../../.research/627_implicit_saturating_sub.md)
has the probes.

[Plan 622](../../.plans/622_manual_is_ascii_check_mining.md) keeps `manual_is_ascii_check` review-only. A local trait changed the accepted byte count from ten to zero in [Research 626](../../.research/626_manual_is_ascii_check.md).

[Plan 621](../../.plans/621_manual_abs_diff_mining.md) keeps unrestricted
`manual_abs_diff` edits review-only. [Research 625](../../.research/625_manual_abs_diff.md)
shows how the edit removes checked subtraction panics and skips a custom dereference.

[Plan 620](../../.plans/620_manual_saturating_arithmetic_mining.md) excluded unrestricted
`manual_saturating_arithmetic` edits. A custom `max_value()` changed 42 to 255
after a machine-applicable suggestion. [Research 624](../../.research/624_manual_saturating_arithmetic.md)
includes the reproducer and exhaustive byte controls.

[Plan 619](../../.plans/619_manual_is_power_of_two_mining.md) excluded unrestricted
`manual_is_power_of_two` edits. An unguarded mask changes behavior at zero
and repeated calls can lose side effects. [Research 623](../../.research/623_manual_is_power_of_two.md)
includes the byte sweep and call counter.

[Plan 618](../../.research/622_manual_rem_euclid.md) excluded unrestricted
`manual_rem_euclid`. For signed bytes and positive moduli, the intermediate
addition overflows on 4,032 of 32,512 pairs, changing the outcome.

[Plan 617](../../.research/621_manual_ilog2.md) excluded unrestricted
`manual_ilog2`. For a zero `u8` with overflow checks off, `7 - x.leading_zeros()`
returns `u32::MAX` and the suggested `x.ilog2()` panics.

[Batch 620](../../.research/615_manual_rotate.md) found that the
`manual_rotate` suggestion changes signed shifts. For `x = i8::MIN`,
`(x << 1) | (x >> 7)` gives -1 and `x.rotate_left(1)` gives 1.
Keep this pattern review-only without proof of unsigned operands.

[Batch 618](../../.research/614_clippy_integer_midpoint.md) excluded
`manual_midpoint`. A local type named `i8` captured Clippy's suggested call
and changed 3 to 42. Even with primitive dispatch the edit changes overflow behavior.

A diagnostic alone does not establish a safe edit. [Batch 533](../../.research/529_clippy_splitn.md) (`42596e2c`) excluded `suspicious_splitn` because changing the limit can alter both the fields returned and the number of predicate calls.

[Plan 567](../../.plans/567_clippy_byte_and_char_access.md) (claim `aacf2b89`) excluded bytes_nth and chars_next_cmp. Both replacements compiled and changed results through local traits. See [the dispatch fixture](../../.research/571_clippy_byte_and_char_access.md).

[Plan 584](../../.plans/584_clippy_map_dispatch.md) keeps flat_map_identity and unnecessary_map_on_constructor review-only. [Research 590](../../.research/590_clippy_map_dispatch.md) shows two silent output changes and a borrow error.

[Plan 583](../../.plans/583_clippy_owned_receivers.md) screened implicit_clone and unnecessary_to_owned. Both remain review-only because compiling edits changed method dispatch or clone order. [Research 589](../../.research/589_clippy_owned_receivers.md) includes the executable control and counterexamples.

[Plan 582](../../.plans/582_clippy_filter_extract.md) (claim `85b8a8c9`) closed with both `iter_filter_is_some` and `iter_filter_is_ok` review-only. [Research 588](../../.research/588_clippy_filter_extract.md) shows a compiling dispatch change from 4 to 204 after collection.

[Plan 581](../../.plans/581_clippy_slice_receivers.md) (claim `f238f1a5`) excluded `iter_next_slice` and `iter_cloned_collect`. A competing trait can change either the original iterator or the replacement. See [the executable cases](../../.research/587_clippy_slice_receivers.md).

[Plan 580](../../.plans/580_clippy_iterator_receivers.md) excluded `iter_count` and `iter_nth`. Both compiler edits changed method dispatch in [the receiver fixture](../../.research/586_clippy_iterator_receivers.md).

## ClippyFixEntry

```rust
pub struct ClippyFixEntry {
    pub lint_name: String,    // e.g. "needless_return"
    pub lint_group: String,   // e.g. "style", "complexity", "perf"
    pub buggy_code: String,   // the code that triggers the lint
    pub fixed_code: String,   // the code that resolves the lint
}
```

### Domain classification (sync boundary rule)

- `lint_name` + `lint_group` = physical (categorical, deterministic)
- `buggy_code` + `fixed_code` = physical (raw bytes, bit-identical for
  replay)

These are raw, deterministic, replayable values — NOT latent embeddings.

## ClippyCorpus

```rust
pub struct ClippyCorpus {
    pub entries: Vec<ClippyFixEntry>,
    pub commitment: [u8; 32],  // BLAKE3 hash of serialized entries
}
```

### BLAKE3 commitment

The commitment is computed by hashing all entries in sorted order
(by `lint_name`) with delimiter-separated fields:

```text
lint_name \0 lint_group \0 buggy_code \0 fixed_code \1
```

This is **tamper-evident**, not tamper-proof: `thaw()` returns the corpus
even if the commitment doesn't match, so the caller can decide how to
handle detected tampering. The pruner's syntax check (`is_patch_valid`)
is the load-bearing validation, not the commitment.

### Freeze / thaw

```rust
// Serialize to JSON bytes
let frozen: Vec<u8> = corpus.freeze()?;

// Deserialize from JSON bytes (commitment is advisory)
let thawed: ClippyCorpus = ClippyCorpus::thaw(&frozen)?;
```

The corpus is serialized via `serde_json`. The commitment is computed on
`new()`, verified on `verify()` / `thaw()`.

### Lookup

```rust
// Iterate fix entries for a specific lint
for entry in corpus.lookup("needless_return") {
    // ...
}

// All unique lint names (sorted, deduped)
let names: Vec<&str> = corpus.lint_names();
```

## Pattern source

Mirrors the `quest corpus` pattern from
`riir-games-quest/quest_grammar` but specialized for clippy lint fixes.
Reimplemented locally (~120 LOC) because riir-refine cannot depend on
riir-ai (boundary rule).

## See also

- [`seed_corpus.md`](seed_corpus.md) — the 10 built-in examples
- [`../03_drafter/clippy_ternary_drafter.md`](../03_drafter/clippy_ternary_drafter.md) — L1 consumes corpus entries

## Comparator rewrites

For `unnecessary_sort_by`, preserve stable versus unstable sorting. A
comparator can borrow a field that a key extractor would have to move.
The syntax-only proposer therefore declines ambiguous projections and
reversed arguments. Key caching has its own cost model in rust_perf.
[Research 545](../../.research/545_clippy_sorting.md) maps the guards to upstream Clippy.

## Checking map_flatten fixes

Clippy selects `and_then` on Option and Result, `filter_map` on iterators
producing Option and `flat_map` on other supported iterators. Re-run
`cargo clippy -- -D clippy::map_flatten` after a fix. A compile rollback
can leave diagnostics even when the summary says 100% fixed.
[Research 547](../../.research/547_clippy_flatten.md) includes a four-site replay.

Issue 288 was fixed in `90e9d072`. When Clippy reports map_flatten in a
file, the fixer relies on the compiler suggestions for that lint throughout
the file. This also preserves sites where Clippy declines an automatic
edit. Without a matching diagnostic the existing syntax proposer remains
available.

## Receiver dispatch in suggested edits

Check owned receivers with visible extension traits before admitting method rewrites. [Research 569](../../.research/569_clippy_manual_str_repeat.md) reproduces a compiling change to String repetition, including at count zero.

Keep `string_extend_chars` and `chars_last_cmp` review-only on owned
strings. A trait taking `&self` can intercept either replacement.
[Research 570](../../.research/570_clippy_string_methods.md) shows how
a successful build can lose appended text or change a suffix check.

[Plan 571](../../.plans/571_clippy_method_pairs.md) (claim `2d498f24`) excluded generic find_map and as_deref rewrites. [Research 577](../../.research/577_clippy_method_pairs.md) reproduces the callback count and receiver dispatch differences.

[Plan 585](../../.plans/585_clippy_drain.md) keeps `drain_collect` and
`extend_with_drain` review-only. [Research 591](../../.research/591_clippy_drain.md)
records source capacity changes and the mutable-reference control.

[Plan 586](../../.plans/586_clippy_clone_assignment.md) keeps assigning_clones and manual_memcpy review-only. [Research 592](../../.research/592_clippy_clone_assignment.md) shows capacity and partial-write differences.

[Plan 644](../../.plans/644_batch634_derivable_impls.md) lands `derivable_impls`
as a --fix rule. [Research 647](../../.research/647_derivable_impls.md) measured
the fix as derive-equality over a narrow recognized expression set, with
attributes above the impl refusing (the delete span starts at the `impl`
keyword upstream, so the attribute would orphan onto the next item).

## Copy types with manual Clone implementations

[Plan 667](../../.plans/667_non_canonical_clone_screen.md) replays body and
call-site edits independently. Both preserve copied values in the fixture,
but either edit on the instrumented type skips a counter increment. Keep
`non_canonical_clone_impl` review-only. A MachineApplicable `clone_on_copy`
diagnostic alone does not justify widening the existing receiver checks.

## Constructor and ordering edits

[Research 667](../../.research/667_trait_dispatch_screen.md) keeps
`default_constructed_unit_structs` and `non_canonical_partial_ord_impl`
review-only. A unit constructor can update a counter. An inherent
`cmp` can reverse the order selected by a suggested method call.
Both changes passed compilation. The replay checks the observable
results of each edit separately.

## Comparison and operator operands

[Research 668](../../.research/668_operand_form_screen.md) keeps `cmp_owned`
and `op_ref` review-only. Both are MachineApplicable. Skipping an owned
conversion can change which values are equal, and dropping a reference can
select another operator impl. Edits on `str` and `String` kept their results.

## Conditional attributes and identity conversions

[Research 669](../../.research/669_attribute_transmute_screen.md) keeps
`double_must_use` review-only because removing a function attribute can
silence a warning in another configuration. The driver supplied no edit
for either `useless_transmute` control.

## Rustfmt attributes and numeric bindings

[Research 670](../../.research/670_cfg_binding_screen.md) keeps
`deprecated_cfg_attr` review-only because the replacement can discard
comments. `just_underscores_and_digits` supplied no rename and appeared
only in a failed crate in wave 5.

[Research 671](../../.research/671_wave5_diagnostics.md) found one
two-span `write_literal` candidate among five diagnostics. Both versions
of the doctest passed separately. No rule was promoted.

[Research 673](../../.research/673_guard_question_screen.md) replayed
multipart suggestions in `4f1e3a38`. Both `redundant_guards` and
`needless_question_mark` can discard inline comments. A guard replacement
also failed under `deny(unreachable_patterns)`. Both remain review-only.

[Research 674](../../.research/674_doc_conversion_screen.md) records
probe `7de190c3`. Deleting empty docs broke `-Dmissing_docs`, and a
`from_over_into` rewrite changed macro dispatch from 7 to 9. Neither
lint qualifies for automatic application.

[Plan 682](../../.plans/682_const_pattern_screen.md) replayed the merged
histogram pair in `e23206ab`. The literal `const_is_empty` report offered
no edit. Three simple `redundant_pattern` edits preserved output and
binding mode. Both remain review-only.

[Plan 683](../../.plans/683_observable_effects.md) replayed
`field_reassign_with_default` and `unbuffered_bytes` in `2301bf5b`.
Clippy offered no edits. Manual struct update reversed two calls, and
buffering a partial read advanced the source by four bytes instead of one.
Both remain review-only.
