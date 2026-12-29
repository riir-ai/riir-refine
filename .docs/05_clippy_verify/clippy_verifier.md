# ClippyVerifier — truthful lint resolution via cargo clippy

The Phase 3 verification layer. Shells out to `cargo clippy` in a temp
crate to check whether a drafted fix actually resolves the target lint.

## How it works

```text
1. prepare_crate(fixed_code)
   → creates a temp dir (BLAKE3-hashed for determinism)
   → writes a minimal Cargo.toml + src/lib.rs containing the fixed code
   → dir path: work_root / blake3(fixed_code)[:16]

2. run_clippy(dir)
   → cargo clippy --message-format=json
   → parses JSON output for clippy lint messages
   → returns the set of lints that fired

3. verify(fixed_code, lint_name)
   → returns ClippyVerifyResult {
       lint_resolved: !present_lints.contains(lint_name),
       ran: true/false,
       error: Option<String>,
     }
```

## ClippyVerifyResult

```rust
pub struct ClippyVerifyResult {
    pub lint_resolved: bool,    // true = lint did NOT fire on fixed code
    pub ran: bool,              // false = cargo clippy couldn't run
    pub error: Option<String>,  // error message if ran=false
    pub present_lints: Vec<String>, // lints that fired on fixed code
}
```

## Temp-crate determinism

The temp dir path is `work_root / blake3(fixed_code)[:16]`. Same code →
same dir → cached `target/` dir → faster re-runs. Different code →
different dir → fresh crate. This is the `prepare_crate_stable_dir_for_same_code`
+ `prepare_crate_different_code_different_dir` invariants tested in
the test suite.

## API

```rust
pub struct ClippyVerifier {
    cargo_bin: String,
    work_root: PathBuf,
}

impl ClippyVerifier {
    pub fn new() -> Self;  // cargo from PATH, work_root = system temp
    pub fn with_cargo_bin(cargo: impl Into<String>) -> Self;
    pub fn with_work_root(root: impl Into<PathBuf>) -> Self;
    pub fn verify(&self, fixed_code: &str, lint_name: &str) -> ClippyVerifyResult;
    pub fn is_cargo_available(&self) -> bool;
}
```

## When to use this

- **Final verification** before applying a fix (the slow path after the
  fast L2 check passes)
- **Test fixtures** that need truthful lint resolution
- **CI gates** that verify the corpus's `fixed_code` entries actually
  resolve their target lints

## When NOT to use this

- **Inner loop** (draft → check → refine) — use the fast L2 `syn` check
  instead (~5.5µs vs ~130ms)
- **Headless / no-cargo environments** — `is_cargo_available()` returns
  false; the verifier gracefully reports `ran = false`

## GOAT gate results

| Gate | Target | Measured | Status |
|---|---|---|---|
| G1 (correctness) | JSON parsing identifies target lint | correctly parses | ✅ PASS |
| G2 (latency) | documented, not hot-path | **~130ms/verify** | ✅ PASS (documented) |
| G3 (no-regression) | default features still pass | green | ✅ PASS |
| G4 (alloc-free) | N/A — runs once per verify | N/A | ✅ PASS (documented N/A) |

## Checking method changes

A clean compile can hide a change in which method runs. In the
[manual_inspect probe](../../.research/558_clippy_manual_inspect.md)
(`d2e626e65`), an inherent method added a side effect while preserving
the collected values. Compare observable effects as well as return values
when testing a proposed rewrite.

When a consumer compares pointers, include empty inputs in the check.
The [Option slice probe](../../.research/559_clippy_manual_option_as_slice.md)
(`145f02809`) preserved the elements but changed pointer equality for two
empty slices at both tested optimization levels.

The [skip_while_next probe](../../.research/564_clippy_skip_while_next.md)
(`61b802360`) received advice without a replacement span. A manual
rewrite to `find` compiled but selected an inherent method on the custom
iterator. Both debug and optimized runs changed from `Some(3)` to
`Some(99)`. Keep this lint under review unless the target method and
receiver ownership are verified.

The [optional iterator map probe](../../.research/565_clippy_optional_iterator_maps.md)
shows why checking only returned values misses a regression. Both
versions returned `Some(7)`, but changing a borrowed `find_map` into
an owning `map` dropped the unconsumed element early. Test destructor
timing as well as dispatch when changing iterator ownership.

The [integer ceil-division probe](../../.research/645_manual_div_ceil.md)
adds a method-existence check to this list: the suggested method may be
unstable for part of the lint's firing set (`i64::div_ceil` at the 1.99
toolchain), so the MachineApplicable edit does not even compile there.
Ceiling-division rewrites also change answers for negative dividends
(truncation vs ceil) and wrap the manual intermediate where the suggested
method succeeds — the overflow identity only holds below the type's
maximum.

## See also

- [`../04_pruner/honesty_contract.md`](../04_pruner/honesty_contract.md) —
  the fast vs slow path distinction

## Observable cloning

Issue 291, fixed in `22bb90f8` for Plan 230. A clean Clippy run can miss
a change in behavior. For counts 0, 1 and 3, a custom Clone counter read
0, 1 and 3 with `repeat(x).take(n)` and 0, 0 and 2 with `repeat_n(x, n)`.
[RepeatN can yield the original](https://doc.rust-lang.org/std/iter/fn.repeat_n.html).
For an empty Vec with capacity 8, the three observed capacities changed
from [0, 0, 0] to [0, 0, 8].

The proposer accepts built-in literals and skips bindings and calls whose
Clone behavior it cannot establish. The regression
`observable_clones_are_not_replaced` failed before the guard and passed
afterward. All 1,699 Clippy-domain tests passed with only `clippy_lints`
enabled, and Clippy passed for the library and tests with warnings denied.

### Const contexts in manual_range_contains (2026-12-19)

Issue 295 fixed in `d3c501106`. A partial diagnostic feed with verification
disabled let the proposer replace an inclusive comparison in the const
function `is_thermal_lod` (riir-ai `f34343026`, thermal_lod/mod.rs line 367).
The replacement called a non-const method and failed compilation. The guard
preserves comparisons in const contexts. Replaying the same feed with the
rebuilt CLI scanned five spans and left the file byte-identical. All 19
targeted tests passed. The m3 Gen 1 correctness replay matched the previous
35-fixture row in every field except timestamp and revision. This reproducer
does not exercise the default compile gate.

### Hidden enum variants and downstream clients

Keep `manual_non_exhaustive` review-only. A client can name a public variant
hidden from rustdoc. Adding the attribute breaks an exhaustive client match
even before the variant is removed. Compile downstream consumers when
reviewing this migration. [Research 642](../../.research/642_manual_non_exhaustive.md)
reproduces both failures and the wildcard control.
