# ASCII range rewrites can select a trait method
**Status:** Closed. [Plan 622](../.plans/622_manual_is_ascii_check_mining.md), claim `0d74ad8f`. Review only.

[Upstream Clippy](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/manual_is_ascii_check.rs) recognizes ASCII ranges. On m3 with Rust 1.99.0 and Clippy 0.1.99 (b940084d7), the following probe accepted ten bytes before the MachineApplicable edit and zero afterward. The by-value trait receiver matches before the inherent method's borrowed receiver. Both programs compile.

### shadow.rs

```rust
trait Digit { fn is_ascii_digit(self)->bool; }
impl Digit for u8 { fn is_ascii_digit(self)->bool { false } }
fn main(){
 let count=(0..=255u8).filter(|&x| matches!(x,b'0'..=b'9')).count();
 println!("{count}");
}
```

Changed lines after applying the exact suggestions

```rust
 let count=(0..=255u8).filter(|&x| x.is_ascii_digit()).count();
```

The control passed all 256 inputs before and after four edits (digit, lowercase, uppercase and hexadecimal). Both runs counted 512 reads. The partial range stayed unchanged.

### probe.rs

```rust
use std::cell::Cell;
fn read(n:&Cell<u32>, x:u8)->u8 {n.set(n.get()+1);x}
fn main(){
 let n=Cell::new(0);
 for x in u8::MIN..=u8::MAX {
  let digit=(b'0'..=b'9').contains(&read(&n,x));
  let lower=matches!(read(&n,x), b'a'..=b'z');
  let upper=matches!(x,b'A'..=b'Z');
  let hex=matches!(x,b'0'..=b'9'|b'a'..=b'f'|b'A'..=b'F');
  let partial=matches!(x,b'a'..=b'y');
  assert_eq!([digit,lower,upper,hex,partial],[x.is_ascii_digit(),x.is_ascii_lowercase(),x.is_ascii_uppercase(),x.is_ascii_hexdigit(),x.is_ascii_lowercase() && x!=b'z']);
  assert_eq!(n.get(),2*(u32::from(x)+1));
 }
 println!("{}",n.get());
}
```

Changed lines after applying the exact suggestions

```rust
  let digit=read(&n,x).is_ascii_digit();
  let lower=read(&n,x).is_ascii_lowercase();
  let upper=x.is_ascii_uppercase();
  let hex=x.is_ascii_hexdigit();
```

Run each example with `clippy-driver --edition=2021 -Wclippy::manual_is_ascii_check --error-format=json FILE.rs`, execute the binary, then substitute the indicated lines and run again.

Claude verdict DO (`943457a4-0546-4c4b-ba71-d1fc7a9e4b5a`). Exclude unrestricted edits from automatic admission. Reconsider only with verified inherent dispatch and preserved receiver evaluation. No corpus or performance change.
