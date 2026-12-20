//! Batch 562, Plan 575, Research 581. Independent teaching examples based on
//! huggingface/tokenizers at a2b598011f64c92e6b9b54193481d477e862cd64
//! (Apache-2.0). See tokenizers/bitcannon/src/lib.rs, tk-encode's BPE
//! model.rs, tables.rs and `merge_multipass.rs`, and `scratch_pool.rs`.

use crate::domains::rust_perf::PerfRule;

// The bench and the displayed examples exercise the same byte grammar.
const SCALAR: &str = r"// Maximal runs of ASCII letters, decimal digits and other bytes.
fn scalar(bytes: &[u8], starts: &mut Vec<usize>) {
    starts.clear();
    let mut previous = None;
    for (i, b) in bytes.iter().enumerate() {
        let class = (b.is_ascii_alphabetic(), b.is_ascii_digit());
        if previous != Some(class) {
            starts.push(i);
        }
        previous = Some(class);
    }
}
";

const BITSTREAM: &str = r"// Each bit position describes one byte. Other bytes have both bits clear.
fn bitstream(bytes: &[u8], starts: &mut Vec<usize>) {
    starts.clear();
    let (mut prev_alpha, mut prev_digit) = (0u64, 0u64);
    for (block, part) in bytes.chunks(64).enumerate() {
        let (mut alpha, mut digit) = (0u64, 0u64);
        for (i, b) in part.iter().enumerate() {
            alpha |= u64::from(b.is_ascii_alphabetic()) << i;
            digit |= u64::from(b.is_ascii_digit()) << i;
        }
        // A change in either plane begins a run. Force the first byte
        // even if it is punctuation. Ignore transitions into padding.
        let valid = u64::MAX >> (64 - part.len());
        let mut edges = ((alpha ^ ((alpha << 1) | prev_alpha))
            | (digit ^ ((digit << 1) | prev_digit))
            | u64::from(block == 0)) & valid;
        prev_alpha = alpha >> 63;
        prev_digit = digit >> 63;
        while edges != 0 {
            starts.push(block * 64 + edges.trailing_zeros() as usize);
            edges &= edges - 1;
        }
    }
}
";

#[must_use]
#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "bitstream-classify-pretokenize-fused-interleaved".into(),
            name: "Fuse pre-tokenizer class masks and boundary detection in each block, carrying the last class across blocks".into(),
            category: "simd".into(),
            buggy_code: SCALAR.into(),
            fixed_code: BITSTREAM.into(),
            context_notes: Some("GRADE: BENCHABLE. Compare against a scalar splitter for the same grammar. The example isolates the bit-parallel boundary calculation and uses scalar classification. Measure classification, carry and output together before adopting it. Dense boundaries can erase the gain. Unlike ascii-run-swar-block-skip and byte-flag-table-masked-run-scan, multiple class planes determine each boundary, and the intermediate planes never need an input-sized buffer. This byte grammar is illustrative. A production Unicode splitter needs its own reference parity, including lookaround across blocks. A specialized grammar can remove regex dependencies only if every caller is covered. Check the dependency graph and binary size separately.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(split_spec()),
        },
        PerfRule {
            rule_id: "fold-table-proves-token-remerges-to-itself".into(),
            name: "Certify whole pre-token BPE shortcuts by replaying the exact encoder once per vocabulary entry".into(),
            category: "caching".into(),
            buggy_code: r"fn encode_word(model: &Model, word: &str, out: &mut Vec<u32>) {
    model.merge_from_atoms(word, out);
}
".into(),
            fixed_code: r"// Build once with the final immutable merge order and affix policy.
fn prove(model: &Model) -> Vec<bool> {
    let mut folds = vec![false; model.id_space()];
    let mut scratch = Vec::new();
    for (id, text) in model.valid_word_entries() {
        scratch.clear();
        model.merge_from_atoms(text, &mut scratch);
        folds[id as usize] = scratch.as_slice() == [id];
    }
    folds
}

fn encode_word(model: &Model, word: &str, out: &mut Vec<u32>) {
    if let Some(id) = model.exact_word_id(word) {
        if model.folds[id as usize] {
            out.push(id);
            return;
        }
    }
    model.merge_from_atoms(word, out);
}
".into(),
            context_notes: Some("NotBenchable in isolation. Measure model initialization and repeated encodes with a real vocabulary. A vocabulary hit proves membership, not the result of ordered merges. Certify equality of the full output sequence on a complete pre-token. Keep holes in sparse ID space false. Bypass the shortcut for dropout, changed normalization, affixes or context that was absent during proof. Rebuild with the model. Unlike certified-fast-path-verified-by-slow-path-beside-it, which checks an approximation at runtime, this exact identity is established at load time. Neither minimal-perfect-hash-static-lookup nor a safe pair sweep establishes it. SparseFold uses bitmap rank indexing to compact a separate character table, an adaptive-sparse-blocked-table-encoding concern. Charge proof time and memory against actual reuse.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "multipass-sweep-exactness-guarded-by-min-rank".into(),
            name: "Batch repeated BPE pair merges only when neither side of the product can create a competing rank".into(),
            category: "complexity".into(),
            buggy_code: r"while let Some(best) = word.lowest_rank_leftmost() {
    word.merge_first(best);
}
".into(),
            fixed_code: r"// Unique pair ranks, smaller wins. Compute both minima from the
// complete merge table. Missing neighbors have infinite rank.
let mut any_unsafe = false;
for pair in &mut table {
    let p = pair.product;
    pair.batch_safe = pair.rank < min_left[p].min(min_right[p]);
    any_unsafe |= !pair.batch_safe;
}
while let Some(best) = word.lowest_rank_leftmost() {
    if !any_unsafe || best.batch_safe {
        word.merge_disjoint_left_to_right(best);
    } else {
        word.merge_first(best);
    }
}
".into(),
            context_notes: Some("NotBenchable in isolation. The cost depends on the distribution of pair ranks and repeats. After merging AB into P, a new XP or PY might outrank the next AB. In that case stop at the first occurrence and select again. Strict comparison also rejects ties. Preserve leftmost order for overlapping occurrences and do not reuse a safety bit after changing ranks. Skip per-pair tests only when the complete table is certified. This proves an ordering property on a changing word, independent of whole-word fold identity. Measure repeated-pair frequency and rescan cost on the target vocabulary.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "sharded-scratch-pool-try-lock-skip-never-blocks".into(),
            name: "Probe scratch shards once with try_lock and fall back to local scratch when all are busy".into(),
            category: "concurrency".into(),
            buggy_code: r"let mut scratch = pool.lock().unwrap().pop().unwrap_or_default();
let result = encode(input, &mut scratch);
scratch.clear();
pool.lock().unwrap().push(scratch);
".into(),
            fixed_code: r"// A fixed, nonempty shard array and a stable per-thread home index.
fn probe(pool: &[Mutex<Vec<Scratch>>], home: usize)
    -> impl Iterator<Item = MutexGuard<'_, Vec<Scratch>>>
{
    pool[home..].iter().chain(&pool[..home])
        .filter_map(|shard| shard.try_lock().ok())
}

let mut scratch = probe(pool, home).find_map(|mut slot| slot.pop())
    .unwrap_or_default();
let result = encode(input, &mut scratch);
scratch.clear();
if let Some(mut slot) = probe(pool, home).next() {
    slot.push(scratch);
}
// If every shard is unavailable, scratch drops here.
".into(),
            context_notes: Some("NotBenchable in isolation. Contention depends on the worker schedule. Use only for disposable scratch with no caller-visible identity. Use a drop guard when early exits should recycle storage. Skip poisoned or busy locks, including a lock whose holder disappeared across fork. This policy bounds lock probes, not allocator latency or total retained memory. It does not make allocation safe in a post-fork child. Unlike bounded-batch-buffer-pool, exhaustion allows a fresh allocation. Unlike thread-local-codec-context-reuse, idle scratch can migrate across workers. Measure contention, fallback allocations and peak memory together.".into()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

#[cfg(feature = "rust_perf_bench")]
fn split_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![63, 64, 65, 4096, 65536],
        harness: [
            SCALAR,
            BITSTREAM,
            r#"
pub struct Input {
    bytes: Vec<u8>,
    out: std::cell::RefCell<Vec<usize>>,
}

pub fn make_input(n: usize) -> Input {
    let bytes: Vec<_> = b"  MixedCase89.0! text 1234 endless-run\n"
        .iter().copied().cycle().take(n).collect();
    let mut expected = Vec::new();
    let mut actual = Vec::with_capacity(n);
    scalar(&bytes, &mut expected);
    bitstream(&bytes, &mut actual);
    assert_eq!(actual, expected);
    Input { bytes, out: std::cell::RefCell::new(actual) }
}

pub fn run_buggy(input: &Input) {
    let mut out = input.out.borrow_mut();
    scalar(&input.bytes, &mut out);
    std::hint::black_box(out.as_slice());
}

pub fn run_fixed(input: &Input) {
    let mut out = input.out.borrow_mut();
    bitstream(&input.bytes, &mut out);
    std::hint::black_box(out.as_slice());
}
"#,
        ]
        .concat(),
    }
}
