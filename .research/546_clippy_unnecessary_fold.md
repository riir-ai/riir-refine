# Clippy unnecessary_fold and iterator dispatch
**Status:** Closed. Review arithmetic fold edits when the iterator implementation is unknown.

[Plan 546](../.plans/546_clippy_unnecessary_fold.md) was claimed in `3e5e7e34`.
[Clippy's implementation](https://github.com/rust-lang/rust-clippy/blob/master/clippy_lints/src/methods/unnecessary_fold.rs)
distinguishes short-circuiting boolean reductions from arithmetic suggestions.
The arithmetic case has a separate observable effect. Replacing a fold with
`sum` or `product` can enter a custom implementation of the replacement method.
The iterator below preserves the arithmetic and records each method call.

On amo, job `19d44594` ran Clippy 0.1.99 (`b940084d7e`). All four suggestions
were single-part and machine-applicable. Both debug and optimized builds
returned 10 and 24 for the traced iterator and the range control.
The trace changed from 0 to 11 in both builds. One unit records entry into
`sum` and ten units record entry into `product`. This experiment tests dispatch
only. It makes no timing claim.

No existing `unnecessary_fold` entry or proposer was found. The membership
check in [oracle_edits](../src/draft/clippy_feed.rs#L537) skips lints outside
the selected fix set. Keep this lint outside automatic fixes. A future
candidate should establish that the receiver's reduction methods preserve
observable behavior and include the custom iterator as a negative control.

## Replay

Run in an empty scratch directory using the pinned toolchain. Inspect the
applicability labels and require four edits to reproduce this finding.

```sh
set -eu
cat >before.rs <<'RS'
use std::cell::Cell;
use std::iter::{Sum,Product};
struct Trace<'a>(std::ops::RangeInclusive<u32>, &'a Cell<u32>);
impl Iterator for Trace<'_> {
    type Item=u32;
    fn next(&mut self)->Option<u32>{self.0.next()}
    fn sum<S: Sum<u32>>(self)->S{
        self.1.set(self.1.get()+1);
        S::sum(self.0)
    }
    fn product<P: Product<u32>>(self)->P{
        self.1.set(self.1.get()+10);
        P::product(self.0)
    }
}
fn main(){
    let c=Cell::new(0);
    let a: u32=Trace(1..=4,&c).fold(0, |x,y| x+y);
    let b: u32=Trace(1..=4,&c).fold(1, |x,y| x*y);
    let u: u32=(1..=4u32).fold(0, |x,y| x+y);
    let v: u32=(1..=4u32).fold(1, |x,y| x*y);
    assert_eq!((a,b,u,v),(10,24,10,24));
    println!("{a} {b} {u} {v} calls={}",c.get());
}
RS
clippy-driver --edition=2021 -Wclippy::unnecessary_fold --emit=metadata --error-format=json before.rs 2>diag
python3 - <<'PY'
import json,pathlib
s=pathlib.Path("before.rs").read_bytes()
edits=[]
for l in open("diag"):
 d=json.loads(l)
 if (d.get("code") or {}).get("code")!="clippy::unnecessary_fold":continue
 for child in d["children"]:
  for span in child["spans"]:
   if span["suggested_replacement"] is not None:
    print(span["line_start"],span["suggestion_applicability"],span["suggested_replacement"])
    if span["suggestion_applicability"]=="MachineApplicable":edits.append((span["byte_start"],span["byte_end"],span["suggested_replacement"]))
for a,b,r in sorted(edits,reverse=True):s=s[:a]+r.encode()+s[b:]
pathlib.Path("after.rs").write_bytes(s)
print(len(edits),"edits")
PY
for opt in 0 3;do for f in before after; do rustc --edition=2021 -Copt-level=$opt "$f.rs"; echo "$f opt=$opt"; ./"$f"; done;done
```
