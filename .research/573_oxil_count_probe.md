# Request-local counts and worker dispatch
**Status:** Review complete. Skip corpus admission for Plan 542 T6.

[Plan 542](../.plans/542_oxil_t2_residue_staging.md) T6 was claimed in
`05cafd7b`. At [Oxil 6d55885](https://github.com/zach0028/oxil/blob/6d55885b5cc81beb4a5ec89e7634f7aef266ea13/crates/oxil-server/src/anthropic.rs#L83-L112)
the count endpoint converts messages, accounts for media and serializes tools.
It derives a positive estimate from byte length without submitting a generation.
The JSON extractor delegates to Axum in compat.rs lines 160–172. The router
sets a 64 MiB body limit in routes.rs lines 229–230. Conversion and allocation
still scale with input. The first version at `4ae4c1f` already estimated
locally. The source provides no worker-dispatch baseline.

Two independent readers limited the candidate to an existing advisory
estimate with identical validation. The neighboring entries in
`entries_134`, `entries_165` and `entries_178` separate priority streams,
reorder work and defer recovery. All retain the work on their original path.

## #OwnerGate — replace an exact count with an estimate

Claude CLI, 18 December 2026, SKIP. Exact budgets and billing require
the original tokenizer contract. Do not infer tolerance from an endpoint name.

## #OwnerGate — relocate an existing advisory estimate

Claude CLI, 18 December 2026, SKIP corpus admission. The following
synthetic control demonstrates queue isolation even for a stateless
estimator. It cannot establish contention in a real service. Reconsider
if a measured workload shows probes delaying generation, while preserving
request limits, errors and estimate values. No rule or count change.

## Control

Ran with rustc, edition 2024 on m3. All five rows passed idle and full
queue checks. The 64-byte limit below is a test boundary only.

```rust
use std::sync::mpsc::{TrySendError, sync_channel};
fn estimate(input: &str) -> Result<usize, &'static str> {
    if input.is_empty() {
        return Err("empty");
    }
    if input.len() > 64 {
        return Err("too long");
    }
    Ok((input.len().saturating_add(16) / 4).max(1))
}
fn main() {
    let over = "a".repeat(65);
    let (tx, rx) = sync_channel::<&str>(1);
    let rows = ["", "1234", "東京", "plain text", &over];
    for value in rows {
        tx.send(value).unwrap();
        let queued = estimate(rx.recv().unwrap());
        assert_eq!(queued, estimate(value));
        tx.send("generation").unwrap();
        assert!(matches!(tx.try_send(value), Err(TrySendError::Full(_))));
        assert_eq!(queued, estimate(value));
        assert_eq!(rx.recv().unwrap(), "generation");
        assert!(rx.try_recv().is_err());
    }
    println!("5 rows, idle and full queue checks passed");
}
```
