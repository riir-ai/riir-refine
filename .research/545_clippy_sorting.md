# Clippy comparator mining
**Status:** Closed with no additions. [Plan 545](../.plans/545_clippy_sorting.md) was claimed in `8a70f3a1`.

[Clippy at 56931712](https://github.com/rust-lang/rust-clippy/blob/56931712712139c28551fa8737ee38ffc35f4557/clippy_lints/src/methods/unnecessary_sort_by.rs#L242-L410)
resolves slice ownership and the Ord method before rewriting. Its compiler
context also supplies key lifetimes and Copy evidence. The local proposer
works from syntax. Two reviews compared these decisions with existing owners.

| Candidate | Decision and local owner |
|---|---|
| Natural comparison, stable or unstable | Already in `clippy_lints/corpus.rs` and `proposers/unnecessary_sort_by.rs`. Preserve the stability choice. |
| Symmetric key projection | Existing proposer and `rust_perf/corpus/entries_02.rs` cover key extraction. A key expression can still run repeatedly. |
| Reversed arguments | Upstream marks this suggestion MaybeIncorrect. Keep the local `reversed_order_unchanged` refusal. |
| Borrowing and non-Copy fields | A comparator may borrow a String field while returning that field by value would move from a shared reference. Keep the guard even when an identically shaped numeric projection could compile. |
| Cache expensive keys | `rust_perf/corpus/entries_103.rs` already treats caching as a separate decision requiring amortization. See Research 440. |

Source review only. No fixture, proposal, frozen table or corpus count changed.
Revisit if compiler evidence becomes available to the proposer.
