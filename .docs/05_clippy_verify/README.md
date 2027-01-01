# 05 — clippy_verify (Phase 3 lint resolution)

Issue 322 closed on 2027-01-02. Refine `04437d5c` checks the parsed literal suffix before rewriting a cast. Changing float precision can discard a rounding step. A hexadecimal digit sequence ending in `f32` or `f64` stays intact. All 22 focused tests and library Clippy passed with the `clippy_lints` feature in a clean copy. The local ignored lock selected an older serde_json than the current auth dependency permits.

A December 20–24 scan of 42 local origin/develop histories found five removed cross-precision float casts on three lines in the December sweep. The two original tests failed in isolated Rust replays. Both passed with the same assertions after restoring the intermediate f32 values in riir-train `7e669f7c` and katgpt-rs `8b9aebdb1`. The 072 sweep received both revisions. seal-online-site had no origin/develop ref.

On 2027-01-02 ICT, amo job `01a2d2b6-3173-7552-8df4-679e88299de2` ran in a clean katgpt-rs worktree at `8b9aebdb1`. All 16 tests passed, including `test_build_topology_small_tree`. The job checked for the named pass and a nonzero test count. This run covered the GDN module only.

```sh
cargo test --locked -p katgpt-core --lib --no-default-features --features gdn_tree_verify gdn_tree_verify::tests::
```

[Plan 672](../../.plans/672_some_filter_screen.md) keeps `some_filter` review-only. The [compiled replay](../../.research/666_some_filter.md) changes a shared cell read from `Some(false)` to `None`.

[Plan 665](../../.plans/665_ref_arg_expect_screen.md) keeps `toplevel_ref_arg` and `expect_fun_call` review-only. The [replay](../../scripts/plan665_ref_expect_probe.py) shows how lazy message construction skips an observable call on success.

[Plan 663](../../.plans/663_format_borrow_rescreen.md) keeps `useless_borrows_in_formatting` review-only. Removing a borrow can invalidate a repeated pointer argument. The [probe](../../scripts/plan663_format_borrow_probe.py) compiles the actual suggestions.

[Research 643](../../.research/643_manual_assert.md) keeps `manual_assert` review-only. A scoped macro silently suppressed the panic in a compiled replacement.

[Research 641](../../.research/641_manual_swap.md) keeps `manual_swap` review-only. A local `std::mem::swap` compiled and changed the pair. Clippy skipped the custom indexer.

[Research 640](../../.research/640_manual_take.md) shows that a relative `std::mem::take` path can change both the result and the flag. Keep unrestricted `manual_take` review-only.

[Research 634](../../.research/634_bits_and_ascii.md) (`1578a80b`) verified compiler edits for integer widths and ASCII comparisons. Keep syntax-only rewrites out of the automatic corpus because local functions and inherent methods can change the result.

[Research 633](../../.research/633_clippy_option_pairs.md) (`fc3e4a33`) shows that an Option filter can change destructor timing. Zip also requires a pure right operand and verified receiver dispatch.

[Research 576](../../.research/576_join.md) resolved issue 294 in `e488bccc`. Keep unnecessary_join review-only when an iterator can observe the collection type.

[Research 572](../../.research/572_clippy_split_and_utf8.md) shows how replacing splitn or UTF-8 conversion on a wrapper can select a different method or range index. Both rewrites stay review-only.

[Research 552](../../.research/552_clippy_manual_find.md) records a manual_find dispatch change on both hits and misses. Keep generic iterators review-only.

[Research 551](../../.research/551_clippy_map_all_any_identity.md) shows how removing Map exposes observable all and any overrides even with identical predicate traces.

[Research 550](../../.research/550_clippy_search_is_some.md) shows how search_is_some can silently dispatch to an inherent any.

[Research 549](../../.research/549_clippy_filter_map_next.md) shows why filter_map_next needs a value check even when the suggested edit compiles.

> **Purpose:** truthful lint resolution verification via real
> `cargo clippy` re-run. Opt-in because it's slow (~130ms/verify) and
> requires cargo+clippy on PATH. The fast L2 `syn` check stays always-on.

## Scope of a clean re-run

A cleared diagnostic alone cannot establish equivalent behavior. In [Batch 535](../../.research/531_clippy_suspicious_map.md) removing a mapped closure preserved the count while losing side effects.

## Files

| File | Scope |
|---|---|
| [`clippy_verifier.md`](clippy_verifier.md) | `ClippyVerifier` + `ClippyVerifyResult` + temp-crate scaffolding |

## Source

- [`src/clippy_verifier.rs`](../../src/clippy_verifier.rs)

## Feature gate

`clippy_verify` (opt-in). Default-off because:

1. **Slow**: ~130ms/verify (temp dir creation + `cargo clippy` subprocess)
2. **External dependency**: requires `cargo` + `clippy` on PATH
3. **Temp I/O**: creates a temp crate dir per verification

The fast path (L2 `syn` check, ~5.5µs) is always-on and is the
load-bearing validation for the inner loop.

## See also

- [`../04_pruner/honesty_contract.md`](../04_pruner/honesty_contract.md) —
  why the fast path's `lint_resolved` is always `true`

## Result error extraction

[Batch 537](../../.research/533_clippy_or_fun_call.md) shows why fallback edits need a success case. Both versions returned 7, but the lazy version skipped two updates and a panic.

[Batch 536](../../.research/532_clippy_err_expect.md) reproduced a change in destructor order and panic formatting from Clippy’s machine-applicable `expect_err` edit. Keep this choice with the caller.

[Batch 538](../../.research/534_clippy_iter_overeager_cloned.md) counts calls to Clone. Moving cloning after filtering preserved values but skipped one call. The take control preserved both.

## Arithmetic reductions

[Plan 546](../../.research/546_clippy_unnecessary_fold.md) shows why equal numeric
results alone cannot validate replacing a fold. The compiler edits invoked
custom `sum` and `product` implementations that the original code bypassed.
Keep `unnecessary_fold` out of automatic fixes for unknown iterators.

[Research 548](../../.research/548_clippy_filter_map.md) shows why a compiling MachineApplicable edit still needs a method resolution check. An inherent `flatten` changed the returned value.

## When compilation misses a behavior change

[Small-array iterator rewrites](../../.research/567_clippy_small_array_iterators.md)
compile in both profiles while changing the selected trait implementation.
Keep these suggestions under manual review.

[Research 568](../../.research/568_clippy_btree_projections.md) shows that both machine-applicable iter_kv_map projections preserved items but changed trait dispatch. Keep both review-only.

[Slice byte counts](../../.research/630_manual_slice_size_calculation.md)
need a method resolution check. On a double reference, Clippy’s edit
changed 28 to 12 by skipping a trait implementation of `len`.

[Research 631](../../.research/631_manual_ok_or.md) shows how an inherent
`ok_or` on a wrapper can turn a missing value into a success. Keep
`manual_ok_or` under review until both method targets are known.

[Plan 664](../../.plans/664_sliced_string_as_bytes.md) replayed the
`sliced_string_as_bytes` edit. Slicing bytes first accepts offsets inside
a UTF-8 character where slicing the string panics. Keep this edit under
review unless the caller establishes character boundaries.
