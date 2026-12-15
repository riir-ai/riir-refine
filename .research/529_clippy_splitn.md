# Batch 533 — Clippy split limits
**Status:** Closed. Keep the diagnostic and leave the edit to the caller.

[Plan 529](../.plans/529_clippy_splitn.md) reserved this review in `b207fa40`. No tracked Rust or TOML matches surfaced for `suspicious_splitn`, `manual_split_once` or `splitn_mut`. Two independent reviews agreed on the effect and type constraints.

The [pinned lint](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/clippy_lints/src/methods/suspicious_splitn.rs#L9-L39) checks inherent string and slice implementations with limits zero or one. It exempts literal empty strings and arrays. Running Clippy 0.1.99 (58cf8f9c35) on the [upstream fixture](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/tests/ui/suspicious_splitn.rs) with `clippy-driver --edition 2024 --emit metadata --error-format=json ui.rs` produced warnings at lines 9, 12, 15, 18, 21, 24, 27, 31 and 34. Lines 4–7 stayed silent. No primary or child span supplied a replacement.

A Rust control collected `"a,b".splitn(n, { constructed += 1; ',' })` and `[0,1,2].splitn(n, |&x| { calls += 1; x == 1 })` with fresh counters per row.

| Limit | String fields | Pattern evaluations | Slice chunks | Predicate calls |
|---|---|---:|---|---:|
| 0 | `[]` | 1 | `[]` | 0 |
| 1 | `["a,b"]` | 1 | `[[0,1,2]]` | 0 |
| 2 | `["a","b"]` | 1 | `[[0],[2]]` | 2 |

Raising the bound can introduce predicate effects and change cardinality. Substituting an empty or single-item iterator can skip pattern evaluation and change the concrete type. Without caller intent neither transformation qualifies. No corpus, freeze, retrieval or runtime inputs changed.
