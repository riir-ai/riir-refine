# Clippy method pairs and observable behavior
**Status:** Closed. Review only for generic rewrites. No corpus changes.

[Plan 571](../.plans/571_clippy_method_pairs.md) was claimed at `2d498f24`.
The lint names were absent from src, plans, research and the mining snapshot
at `577be97f3`. The upstream [find and map examples](https://github.com/rust-lang/rust-clippy/blob/master/tests/ui/manual_find_map.rs)
and [Option examples](https://github.com/rust-lang/rust-clippy/blob/master/tests/ui/option_as_ref_deref.rs)
guided the cases. The results below come from Clippy 0.1.99 (`b940084d7e`).

| Expression | Compiler result | Observed at optimization levels 0 and 3 |
| --- | --- | --- |
| find then map | MaybeIncorrect | Both return Some(1). The callback runs three times before and twice after because the winning input is evaluated again by map. |
| Direct Option fields, mutable Option and None | Three MachineApplicable edits | The results stay original, abc and None. |
| Wrapped receiver | No diagnostic | Forcing the same spelling change separately selects the inherent method and returns shadow. |

Keep the callback edit under review unless repeat evaluation is known to be
unobservable. Require the compiler's diagnostic and exact span for Option
receivers. A syntax-only match cannot distinguish these dispatch paths.
The wrapped edit is a negative control, outside the compiler suggestions.

## Reproduction

Save the Rust block as before.rs in an empty directory. Run the Python block
there with `RUSTUP_TOOLCHAIN=1.99.0`. It applies compiler byte ranges in
descending order and prints both results at each optimization level.

```rust
use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
static CALLS: AtomicUsize = AtomicUsize::new(0);
fn probe(x: usize) -> Option<usize> {
    CALLS.fetch_add(1, Ordering::Relaxed);
    (x == 1).then_some(x)
}
struct Wrapped(Option<String>);
impl Deref for Wrapped {
    type Target = Option<String>;
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl Wrapped {
    fn as_deref(&self) -> Option<&str> { Some("shadow") }
}
fn main() {
    let found = (0..3).find(|&x| probe(x).is_some()).map(|x| probe(x).unwrap());
    println!("{found:?} {}", CALLS.load(Ordering::Relaxed));
    let w = Wrapped(Some(String::from("original")));
    println!("{:?}", w.as_ref().map(Deref::deref));
    println!("{:?}", w.0.as_ref().map(Deref::deref));
    let mut v = Some(String::from("abc"));
    println!("{:?}", v.as_mut().map(std::ops::DerefMut::deref_mut));
    let empty: Option<String> = None;
    println!("{:?}", empty.as_ref().map(Deref::deref));
}
```

```python
import json,subprocess as sp,pathlib
cmd=['clippy-driver','--edition=2024','-Wclippy::manual_find_map','-Wclippy::option_as_ref_deref']
r=sp.run(cmd+['before.rs','--error-format=json'],capture_output=True,check=True)
edits=[]
for line in r.stderr.splitlines():
 d=json.loads(line)
 for c in d.get('children',[]):
  for a in c['spans']:
   if a['suggested_replacement'] is not None:
    print(d['code']['code'],a['line_start'],a['suggestion_applicability'],a['suggested_replacement'])
    edits.append((a['byte_start'],a['byte_end'],a['suggested_replacement'].encode()))
s=pathlib.Path('before.rs').read_bytes()
for i,j,t in sorted(edits,reverse=True):s=s[:i]+t+s[j:]
pathlib.Path('after.rs').write_bytes(s)
for level in ('0','3'):
 for name in ('before','after'):
  sp.run(cmd+[name+'.rs','-Copt-level='+level],check=True,stderr=sp.DEVNULL)
  print(level,name,sp.check_output(['./'+name]).decode().strip())
```

For the separate control replace only `w.as_ref().map(Deref::deref)` in
after.rs with `w.as_deref()`. Compile and execute with the same two settings.
