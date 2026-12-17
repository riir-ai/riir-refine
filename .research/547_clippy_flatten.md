# Clippy map_flatten receiver and output types
**Status:** Closed. Issue 288 fixed in `90e9d072` under [Plan 547](../.plans/547_clippy_flatten.md).

[Upstream at 56931712](https://github.com/rust-lang/rust-clippy/blob/56931712712139c28551fa8737ee38ffc35f4557/clippy_lints/src/methods/map_flatten.rs#L14-L76)
checks the receiver and iterator output. A comment can lower the
applicability of a suggestion. Batch 155 already owns the corpus entry.
The missing distinction belongs in edit selection.

## Reproduction

On amo, Clippy 0.1.99 (b940084d7e) emitted four MachineApplicable edits
for this edition 2021 main file.

```rust
fn main() {
    let o = Some(3i32);
    let r: Result<i32, ()> = Ok(3);
    let a = o.map(|x| x.checked_add(1)).flatten();
    let b = r.map(|x| Ok(x + 1)).flatten();
    let c: Vec<_> = (0i32..3).map(|x| x.checked_add(1)).flatten().collect();
    let d: Vec<_> = (0..3).map(|x| [x, x]).flatten().collect();
    assert_eq!((a,b,c,d), (Some(4), Ok(4), vec![1,2,3], vec![0,0,1,1,2,2]));
}
```

| Site | Clippy | cargo-refine 0.6.0 build 5c8f4bfbe288 |
|---|---|---|
| Option | and_then | flat_map reverted |
| Result | and_then | flat_map reverted |
| Iterator returning Option | filter_map | flat_map kept |
| Iterator returning array | flat_map | flat_map kept |

The original and the compiler-suggested programs passed the same assertion.
Replacing all four sites with flat_map produced E0599 on lines 4 and 5.
Both automatic discovery and a fresh explicit Clippy JSON feed left
diagnostics on those lines after `cargo refine fix`. The explicit run
reported two reverts and 100% fixed. Always count the remaining Clippy
diagnostics separately from the fix summary.

The regression check compares automatic and explicit results against the
typed program and re-runs Clippy and the assertion. A separate CLI fixture
includes an Unspecified suggestion to test preservation of a comment.

## Verification

Amo job `7cc0508a` passed all seven repo_posture_cli tests and Clippy
with warnings denied for the CLI and that test target, using default
features plus latent_retrieval, kat_service and fix_verify. Concurrent
builds preclude timing claims. The job then stopped at the offline service
gate. A local replay using the same debug binary and the CLI fixture's
service settings completed both modes. Automatic and explicit feeds each
applied four typed edits, matched the expected source byte for byte, passed
the runtime assertion and cleared all map_flatten diagnostics. The Result
example exposes a separate bind_instead_of_map warning on the new and_then.
The installed binary was left unchanged.
