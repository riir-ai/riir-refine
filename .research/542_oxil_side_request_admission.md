# Research 542 — Hot-session protection on short misses
**Status:** Batch 548 local evidence verified. Fleet validation pending.

[Oxil](https://github.com/zach0028/oxil/tree/6d55885b5cc81beb4a5ec89e7634f7aef266ea13/crates/oxil-engine/src) is Apache-2.0 at the reviewed revision. Plan 542 T5 records pre-registration and prior-rule checks.

## Source finding

A short miss can displace a long prefix used on the next interactive turn.
After live hits, rewind and fork checks, `hot_pool.rs` lines 322–346 compare
incoming length with an absolute ceiling, a resident minimum and half the
longest live length. Both absolute thresholds are 2048 tokens at this pin.
The text path (`hot_prefill.rs` 156–162) skips replacement in this case.

Media differs. At `media_cache.rs` 366–374 a spare slot lets the request
enter normal admission. The predicate in `hot_pool.rs` 109–111 checks only
the slot count. The subsequent loop at 145–156 also evicts on memory
pressure. A pool with one spare slot and 16 units of spare memory can
therefore evict when a request needs 17 units. This corrects the original
T5 reading.

## Recommendation and limits

Keep temporary work within an independent scratch budget. Admit short
media work into spare capacity only if a single reservation can cover both
the slot and its estimated bytes without eviction. This stronger condition
is a local recommendation. Verify the cost of bypass on traces with frequent
short-request reuse before adopting any threshold.

The original Rust model in `src/domains/rust_perf/corpus/fixtures/b548_perf_fixtures.rs`
passed four tests each in debug and optimized builds, including byte pressure
with a free slot, exact fit, text bypass and hit precedence. This is a policy
model. No timing or production inference gain is claimed.
