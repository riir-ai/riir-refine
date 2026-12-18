# Empty slice identity after manual_option_as_slice
**Status:** Closed. Review only when callers can observe the address.

Clippy 0.1.99 (b940084d7e 2026-09-28), edition 2024, emitted three
MachineApplicable suggestions. Each replaced the whole expression producing
a slice with the corresponding local's `as_slice()` call. The idiom also
appears in the [upstream UI fixture](https://github.com/rust-lang/rust/blob/master/src/tools/clippy/tests/ui/manual_option_as_slice.rs).

## Reproduction

```rust
#![warn(clippy::manual_option_as_slice)]
fn main() {
    let a: Option<u32> = std::hint::black_box(None);
    let b: Option<u32> = std::hint::black_box(None);
    let c = std::hint::black_box(Some(42u32));
    let x = a.as_ref().map_or(&[][..], std::slice::from_ref);
    let y = b.as_ref().map_or(&[][..], std::slice::from_ref);
    let z = c.as_ref().map_or(&[][..], std::slice::from_ref);
    println!("{x:?} {y:?} {z:?}");
    println!("{}", std::ptr::eq(x, y));
    println!("{}", std::ptr::eq(z.as_ptr(), c.as_ref().unwrap()));
}
```

Run `clippy-driver --edition=2024 --error-format=json -Copt-level=0 probe.rs`.
Apply the three suggested byte ranges in descending order. Compile and run
both versions at optimization levels 0 and 3.

| Observation | Original, both levels | Edited, both levels |
|---|---|---|
| Slices | `[] [] [42]` | `[] [] [42]` |
| Empty slices compare equal by pointer | true | false |
| Populated slice points to the payload | true | true |

The original used empty literals. The rewrite borrowed the two distinct
options. The identity result is an observation on this compiler and target,
not a portable promise about empty slices. In a separate borrow control,
making `a` mutable and assigning `a = Some(7)` after creating x but before
printing x produced E0506 in both forms.

Do not auto-apply across unknown consumers. A value-only comparison would
miss the changed branch. No production lint rule was added.
