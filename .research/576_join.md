# Clippy unnecessary_join
**Status:** Review only for arbitrary iterators. The collection type is observable.

[Plan 570](../.plans/570_join.md) started in `207f3f3a`. Clippy 0.1.100
(20ddd01716) suggested `collect::<String>()` twice with MachineApplicable.
I applied both diagnostic byte ranges in reverse order and compiled both files
with clippy-driver using edition 2024 and opt-level 0 and 3. Both calls
printed héllo in every build. The log between them changed from
`alloc::vec::Vec<alloc::string::String>` to `alloc::string::String` at both levels.
The exact spelling is compiler-specific. The observable difference comes
from the overridden [Iterator::collect](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect)
receiving a different type parameter. A successful build alone cannot certify
a generic rewrite. No automatic rule or corpus entry was added.

Run `clippy-driver --edition=2024 -Wclippy::unnecessary_join case.rs`.

```rust
struct Logged<I>(I);
impl<I: Iterator<Item = String>> Iterator for Logged<I> {
    type Item = String;
    fn next(&mut self) -> Option<String> { self.0.next() }
    fn collect<B: FromIterator<String>>(self) -> B {
        println!("{}", std::any::type_name::<B>());
        self.0.collect()
    }
}
fn main() {
    let words = ["hé", "llo"];
    let plain = words.into_iter().map(String::from);
    let logged = Logged(words.into_iter().map(String::from));
    println!("{}", plain.collect::<Vec<_>>().join(""));
    println!("{}", logged.collect::<Vec<_>>().join(""));
}
```
