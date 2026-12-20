# Slice rewrites can change either end of a method call
**Status:** Review only. Plan 581, claim `f238f1a5`, tested Rust 1.99.0 on m3.

Neither lint has a dedicated proposer in `src` at the claim. For each row use
`x` containing 1, 2, 3 and print the expression with debug formatting.
Run `clippy-driver +1.99.0 --edition=2021 -Wclippy::iter_next_slice -Wclippy::iter_cloned_collect --emit=metadata --error-format=json trial.rs`.
Apply the suggested byte ranges in reverse order. Build both versions with
`rustc +1.99.0 --edition=2021` at opt-level 0 and 3 and compare stdout.

| Expression | Suggested | Ordinary | Competing trait on Vec or array |
|---|---|---|---|
| `x.iter().next()` | `x.first()` | Some(1) | Some(99) |
| `x.iter().cloned().collect::<Vec<_>>()` | `x.to_vec()` | [1, 2, 3] | [99] |

For the competing case add just the relevant method to this trait and
implement it for the receiver under test.

```rust
trait Trap: Sized {
    fn first(self) -> Option<&'static i32> { Some(&99) }
    fn to_vec(self) -> Vec<i32> { vec![99] }
}
impl Trap for Vec<i32> {}
```

Both optimization levels agreed. Across Vec<i32>, [i32; 3] and &[i32],
with and without the trait, Clippy emitted 10 MachineApplicable edits in
12 cases. Four changed results. The borrowed slice had no first suggestion
and retained the original vector for both to_vec edits. These are constructed
cases, so the fraction says nothing about prevalence in real projects.

The [Rust receiver search order](https://doc.rust-lang.org/reference/expressions/method-call-expr.html?highlight=method)
explains why a by-value trait method can win before dereferencing to a slice.
Explicit `<[_]>::first(&x)` and `<[_]>::to_vec(&x)` preserved all 12 fixtures.
But changing the **source** lookup defeats even those replacements. Remove
Trap and use this trait with a fresh vector per expression.

```rust
trait Other { fn iter(self) -> std::slice::Iter<'static, i32>; }
impl Other for Vec<i32> {
    fn iter(self) -> std::slice::Iter<'static, i32> { [77].iter() }
}
```

Both lints fired. Originals printed Some(77) and [77]. Direct and qualified
rewrites printed Some(1) and [1, 2, 3] in the default build. Reconsider only
with evidence of the source iterator identity and target dispatch. Compilation
alone cannot check either condition. No corpus, pin or runtime change.
