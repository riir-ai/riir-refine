//! Batch 564. Original examples after huggingface/tokenizers a2b59801.
//! Plan 578 and Research 581 cover the pin and the admission checks.
use crate::domains::rust_perf::PerfRule;

pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "bpe-pair-grid-remap-by-producer-rank".into(),
            name: "Remap immutable BPE symbols by producer rank before packing the hot pair grid".into(),
            category: "layout".into(),
            buggy_code: r"fn lookup(table: &Table, a: Id, b: Id) -> Option<Merge> {
    table.pairs.get(&(a,b)).copied()
}".into(),
            fixed_code: r"// Sort atoms by external ID, then products by (minimum producer rank, external ID).
// Construct both directions once. Preserve each pair's own rank and flags.
fn lookup(table: &Table, a: Id, b: Id) -> Option<Merge> {
    let i = table.internal(a)?;
    let j = table.internal(b)?;
    let entry = if i < 512 && j < 512 {
        let slot = table.grid[512 * i + j];
        if slot == u16::MAX { return None; }
        table.values[usize::from(slot)]
    } else {
        *table.cold.get(&(i, j))?
    };
    Some(entry.with_product(table.external(entry.product)))
}".into(),
            context_notes: Some("NotBenchable in isolation. Source tk-encode/src/models/bpe/tables.rs lines 90–208 and 263–273. Reorder the two axes together when external IDs scatter early merges. Preserve external IDs at the API and keep exact ordered keys outside the square. A missing in-grid pair is final. Count live pairs before narrowing and require fewer than 65535 or keep a wide index. A 512-square u16 grid costs 524288 bytes plus eight per live payload. Count both maps, transient build storage and the dependent load. Measure real pair hit rates. Static perfect hashing addresses cold lookup only.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "added-token-post-prefix-length-buckets".into(),
            name: "Group added tokens by the byte after a shared prefix and try longest lengths first".into(),
            category: "complexity".into(),
            buggy_code: r"fn find(input: &[u8], rules: &Rules) -> Option<Hit> {
    (0..input.len()).find_map(|at| rules.try_every_token(input, at))
}".into(),
            fixed_code: r"// Nonempty keys. Shorten a shared prefix to leave one byte in every key.
fn find(input: &[u8], rules: &Rules) -> Option<Hit> {
    let prefix = rules.shared_prefix();
    for at in rules.candidate_starts_in_order(input) {
        let tail = &input[at..];
        let Some(rest) = tail.strip_prefix(prefix) else { continue };
        let Some(&byte) = rest.first() else { continue };
        for &len in rules.descending_lengths(byte) {
            let Some(key) = tail.get(..len) else { continue };
            if let Some(hit) = rules.exact_match(key) {
                if rules.boundary_ok(input, at, len) {
                    return Some(rules.apply_strip(hit, input, at));
                }
                break;
            }
        }
    }
    None
}".into(),
            context_notes: Some("NotBenchable in isolation. Source tk-encode/src/vocab/buckets.rs lines 131–225 and 293–454. Visit possible starts in ascending order including overlaps, even after rejection. Group by the first byte after the prefix, with distinct total lengths descending. Keep the normalized tie rule, test word boundaries before stripping whitespace, and restart one byte later on rejection. Fall back to scalar scanning for unsupported masks. Require full byte equality even for long keys as a local safeguard against hash collisions. Unlike a single-literal scanner, this index selects lengths per discriminator. Measure prefix frequency, false starts, and bucket sizes before adopting.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
