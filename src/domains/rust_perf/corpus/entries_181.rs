//! Batch 548, Plan 542 T5. Source: `zach0028/oxil` at
//! 6d55885b5cc81beb4a5ec89e7634f7aef266ea13 (Apache-2.0).
//! See `crates/oxil-engine/src/hot_pool.rs` 322–346, `hot_prefill.rs` 156–162,
//! and `media_cache.rs` 366–374. The spare-byte condition below is a local
//! refinement. The pinned media path only checks slot count at first and
//! can still evict by memory pressure (`hot_pool.rs` 109–111, 145–156).
//! Original executable model in `fixtures/b548_perf_fixtures.rs`.

use crate::domains::rust_perf::PerfRule;

pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "ephemeral-side-request-must-not-evict-hot-session".to_string(),
        name: "Bypass hot-session cache replacement on a short unrelated miss. Admit reusable media only within both spare slot and byte budgets.".to_string(),
        category: "caching".to_string(),
        buggy_code: r#"// Every miss enters replacement. A short title request can
// discard a long interactive prefix. A free slot alone cannot
// protect the prefix when admission also enforces a byte limit.
fn serve(pool: &mut Pool, request: Request) -> Response {
    if let Some(path) = pool.reusable_path(&request) {
        return pool.resume(path, request);
    }
    pool.make_room(request.bytes());
    pool.run_resident(request)
}
"#.to_string(),
        fixed_code: r#"// Under the pool's existing exclusive owner, route direct hits,
// checkpoint rewinds and forks before deciding how to handle a miss.
fn serve(pool: &mut Pool, request: Request) -> Response {
    if let Some(path) = pool.reusable_path(&request) {
        return pool.resume(path, request);
    }
    let incoming = request.tokens();
    let longest = pool.longest_live_prefix();
    let short_miss = incoming <= pool.short_limit()
        && longest >= pool.protected_min()
        && incoming <= longest / 2;
    if short_miss {
        if request.reusable_media() {
            if let Some(slot) = pool.reserve_without_eviction(request.bytes()) {
                return slot.run(request);
            }
        }
        return run_temporary(request);
    }
    pool.make_room(request.bytes());
    pool.run_resident(request)
}
"#.to_string(),
        context_notes: Some("Grade B, suggestion only. NotBenchable-by-domain. Measure the next long turn's prefix reuse and first-token latency in a mixed workload. A side request must still run with separately bounded scratch. Use the longest live prefix already collected by lookup. Tune both absolute cutoffs to the workload. The relative comparison avoids overflow. Under one owner reserve a free slot and sufficient uncommitted bytes together. Reservation failure must leave all residents intact. A media session can benefit from immediate reuse, but the pinned source's free-slot check alone can still enter byte-driven eviction. This admission decision precedes victim selection (entries_20 and entries_129). It complements the protected tracker in entries_133 and the restoring-consumer test in entries_27. Avoid bypass when short requests carry substantial future reuse.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}
