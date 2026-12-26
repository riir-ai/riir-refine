# Build-cache decisions from Cargo and Forge
**Status:** MINED — four candidate rules and one extension, Plan 608. No latency or rollout claim.

## Provenance and decision boundaries

GitHub commit responses and root manifests were read at all four pins on 2026-12-26. Each manifest declares MIT OR Apache-2.0. These are already-implemented upstream decisions. The examples and models are independent Rust.

- [Cargo 36](https://github.com/huacnlee/cargo/commit/50f80389b0479e134d39be6d42eb1a939731124b), compiler module. Planning a rebuild does not confer ownership of diagnostics. Move destructive cleanup into the exclusive execution path after the freshness recheck, including documentation builds. If another writer wins while queued, reuse its messages. This differs from entries_99's atomic adoption of the entire result. Exclude private, generation-specific files.
- [Cargo 30](https://github.com/huacnlee/cargo/commit/cbe13b26d388c540981c3eeabb3de551bb9d64ab), fingerprint calculation. An override with no expected script outputs owes no run record. A missing record for an active producer still triggers a rebuild. Override inputs still participate in freshness. The obligation follows from the graph. The independently changed lookup set in entries_202 cannot decide it.
- [Cargo 34](https://github.com/huacnlee/cargo/commit/6eab21b93cc00c0af90f06ff08295733d17aa066), shared units. Builders holding resources in opposite orders can break the cycle with a nonblocking claim and private variant. Recheck lock identity and inputs after acquisition. Retain the guard while publishing. Our example propagates unexpected errors, a conservative departure from the source's permissive lock-error branch. Applies only to safely duplicable work. Entries_150 serializes hardlink claims and governs GC, while entries_149 governs scheduling and power. Linker-sensitive directory selection belongs to the existing transform-settings-in-content-cache-key rule in entries_171.
- [Forge 1775](https://github.com/0xtlt/forge/commit/f1f01fa1be793941d5d5b0ef464257a4d76b0422), toolchain_id and wrapper. Elide installation paths only for a verified closed set of inputs and a path-independent output. Retain the local key for opaque wrappers, path-bearing debug outputs, foreign inputs and incomplete scans. Refuse shared publication after installation drift. Entries_210's settled-stamp test alone does not prove two installations equivalent.

## Evidence

Claude CLI review on 2026-12-26, tools disabled, agreed on 36, 30 and 1775 and split 34 into one concurrency decision and one count-neutral note. Its concluding count of three contradicts the four individual rulings. We use the individual rulings. An independent corpus review reached the same four distinctions.

The four deterministic models in [p608_cache_decisions.rs](../.plans/p608_cache_decisions.rs) passed 4/4 at opt-level 0 and 4/4 at opt-level 3 on m3 with warnings denied. They model the replay race, all eight override/record/config cases, opposed reservations and content identity drift. They do not run Cargo, Forge, actual cross-process file locks or the retrieval model. These are suggestion-only decisions. No numeric benchmark spec applies to the correctness outcome.

The [candidate patch](../.plans/p608_candidate.patch) contains the four entries, the existing rule extension, count updates and the parse gate. Apply only on a disposable gate checkout. The current corpus stays at 777 until full gates and binary refresh.
