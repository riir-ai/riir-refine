# Iterator rewrites can change dispatch or stop early
**Status:** Closed. Plan 589 (`48940953`) keeps both candidates review-only.

A search of src, .plans and .research found no named proposer or prior screen for either lint. Two standalone Rust 2021 probes ran on m3 with clippy-driver 1.99.0 (`b940084d7e`). Compile each block with `clippy-driver +1.99.0 --edition=2021 -Wclippy::manual_flatten -Wclippy::lines_filter_map_ok probe.rs` and run the result. The comparisons use the original and edited loops in the same process.

## manual_flatten

Clippy marked the suggestion to use `rows().flatten()` MachineApplicable. The original produced [1, 2] and the edit produced [9]. [Method lookup](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) selects the inherent method. Require proof of Iterator dispatch or an explicitly qualified call before considering an automatic edit.

```rust
struct Rows(std::vec::IntoIter<Option<u8>>);
impl Iterator for Rows {
    type Item = Option<u8>;
    fn next(&mut self) -> Option<Self::Item> { self.0.next() }
}
impl Rows {
    fn flatten(self) -> std::array::IntoIter<u8, 1> { [9].into_iter() }
}
fn rows() -> Rows { Rows(vec![Some(1), None, Some(2)].into_iter()) }
fn main() {
    let mut keep = Vec::new();
    for value in rows() {
        if let Some(n) = value {
            keep.push(n);
        }
    }
    let mut edited = Vec::new();
    for n in rows().flatten() { edited.push(n); }
    println!("{keep:?} {edited:?}");
    assert_eq!(keep,[1,2]);
    assert_eq!(edited,[9]);
}
```

## lines_filter_map_ok

Clippy marked both suggested replacements with `map_while(Result::ok)` MaybeIncorrect. For two valid lines all four outputs were ab. With an invalid UTF-8 line between them only the replacement yielded a. [Iterator::map_while](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map_while) stops collection at the first None. The application must choose whether an error is terminal. A finite probe cannot establish termination for a reader that repeatedly returns an error.

```rust
use std::io::{BufRead,Cursor};
fn main() {
    for data in [b"a\nb\n".as_slice(),b"a\n\xff\nb\n"] {
        let read = || Cursor::new(data).lines();
        let mut keep = String::new();
        for line in read() {
            if let Ok(s) = line {
                keep.push_str(&s);
            }
        }
        let flat = read().flatten().collect::<String>();
        let filter = read().filter_map(Result::ok).collect::<String>();
        let stop = read().map_while(Result::ok).collect::<String>();
        println!("{keep} {flat} {filter} {stop}");
        assert_eq!(keep,flat);
        assert_eq!(keep,filter);
        assert_eq!(stop,if data.contains(&255) {"a"} else {"ab"});
    }
}
```

Neither candidate passed semantic equivalence. No automatic proposer, count change, retrieval entry or performance measurement follows.
