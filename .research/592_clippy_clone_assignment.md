# Clone assignment and slice copies
**Status:** Closed. Plan 586 claimed in b666f5d30. Both candidates remain review-only.

No named rule for either lint appeared under src/domains/clippy_lints.
On m3 with clippy-driver +1.99.0, enable assigning_clones and manual_memcpy
and allow ptr_arg to isolate the two suggestions. Both had Unspecified
applicability. Apply the outer loop edit alone where suggestions overlap.
Replaying both the nested assignment and its enclosing edit at the original
offsets produced invalid Rust.

- For `dst: &mut String` and `src: &String`, replacing `*dst = src.clone()`
  with `dst.clone_from(src)` preserved "x" but changed observed capacity
  from 1 to 64 with an initially empty destination of capacity 64.
  [Clone::clone_from](https://doc.rust-lang.org/std/clone/trait.Clone.html#method.clone_from)
  permits resource reuse. No fixed capacity is guaranteed.
- For mutable and shared String slices, replace
  `for i in 0..src.len() { dst[i] = src[i].clone(); }` with
  `dst[..src.len()].clone_from_slice(&src[..]);`.
  With source ["a", "b"] and two empty destination strings both returned
  ["a", "b"]. With a single empty destination, catch_unwind observed a
  panic in both cases. The original left ["a"], the edit left [""].
  Slicing checks the full bound before the first write.

Require proof of sufficient length and review allocation-sensitive callers.
No corpus, retrieval or default changes. This was a correctness replay.
