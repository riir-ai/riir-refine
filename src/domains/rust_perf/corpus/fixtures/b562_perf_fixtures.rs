//! Batch 562, Plan 575 / Research 581. Original std-only models of the
//! tokenizers laws at a2b5980. Run with rustc --edition 2021, with and
//! without -O. Pass --bench only on an idle rig with -O.

use std::sync::{Arc, Mutex};

// R1. Return the start byte of each maximal letter, digit or other run.
// The independent scalar oracle never constructs a mask.
fn scalar(bytes: &[u8]) -> Vec<usize> {
    let class = |b: u8| (b.is_ascii_alphabetic(), b.is_ascii_digit());
    (0..bytes.len())
        .filter(|&i| i == 0 || class(bytes[i]) != class(bytes[i - 1]))
        .collect()
}

// In each byte, zero the high bit so adding a bias cannot carry to
// another lane. Two high-bit comparisons bracket an ASCII range.
// Pack the eight decisions into adjacent bits in byte order.
fn between(word: u64, lo: u8, hi: u8) -> u64 {
    const ONES: u64 = 0x0101_0101_0101_0101;
    let x = word & (127 * ONES);
    let ge = x + u64::from(128 - lo) * ONES;
    let gt = x + u64::from(127 - hi) * ONES;
    let flags = (ge & !gt & !word & (128 * ONES)) >> 7;
    flags.wrapping_mul(0x0102_0408_1020_4080) >> 56
}

// Scalar build_block and SWAR feed exactly the same cut and carry law.
// Caller-owned storage bounds writes and excludes setup from both arms.
fn classify<const SWAR: bool>(bytes: &[u8], starts: &mut [usize]) -> usize {
    let mut n = 0;
    let mut carry = [0u64; 3];
    for (block, chunk) in bytes.chunks(64).enumerate() {
        let mut letters = 0;
        let mut digits = 0;
        let mut offset = 0;
        if SWAR {
            for &lane in chunk.as_chunks::<8>().0 {
                let word = u64::from_le_bytes(lane);
                letters |= between(word | 0x2020_2020_2020_2020, b'a', b'z') << offset;
                digits |= between(word, b'0', b'9') << offset;
                offset += 8;
            }
        }
        for (i, &b) in chunk.iter().enumerate().skip(offset) {
            letters |= u64::from(b.is_ascii_alphabetic()) << i;
            digits |= u64::from(b.wrapping_sub(b'0') < 10) << i;
        }
        let valid = u64::MAX >> (64 - chunk.len());
        let mut cuts = 0;
        for (last, mask) in carry
            .iter_mut()
            .zip([letters, digits, valid & !(letters | digits)])
        {
            cuts |= mask & !((mask << 1) | *last);
            *last = mask >> 63;
        }
        while cuts != 0 {
            starts[n] = 64 * block + cuts.trailing_zeros() as usize;
            n += 1;
            cuts &= cuts - 1;
        }
    }
    n
}

fn bitstream(bytes: &[u8]) -> Vec<usize> {
    let mut out = vec![0; bytes.len()];
    let mut reference = vec![0; bytes.len()];
    let m = classify::<false>(bytes, &mut reference);
    let n = classify::<true>(bytes, &mut out);
    out.truncate(n);
    assert_eq!(out, reference[..m]);
    out
}

fn f562_r1() {
    let all: Vec<_> = (0..=255).collect();
    for end in 0..=all.len() {
        assert_eq!(bitstream(&all[..end]), scalar(&all[..end]));
    }
    for split in [63, 64, 65, 127, 128, 129] {
        for left in b"A7!" {
            for right in b"b0?" {
                let mut input = [*right; 193];
                input[..split].fill(*left);
                assert_eq!(bitstream(&input), scalar(&input));
            }
        }
    }
    let run = [b'z'; 65];
    let mut tampered = scalar(&run);
    tampered.push(64);
    assert_ne!(bitstream(&run), tampered, "spurious block cut survived");
}

// R2. Unique ranks are array indices. Uppercase IDs stand for products.
// The reference greedily merges exactly one leftmost best pair per round.
type Rule = ([u8; 2], u8);
fn greedy(mut word: Vec<u8>, rules: &[Rule]) -> Vec<u8> {
    while let Some((i, product)) = rules.iter().find_map(|(pair, product)| {
        word.windows(2)
            .position(|w| w == pair)
            .map(|i| (i, *product))
    }) {
        word[i] = product;
        word.remove(i + 1);
    }
    word
}

fn f562_r2a() {
    let rules = [(*b"bc", b'B'), (*b"ab", b'A'), (*b"Ac", b'C')];
    let foldable = |bytes: &[u8], id| greedy(bytes.to_vec(), &rules) == [id];
    assert!(foldable(b"ab", b'A'));
    assert!(!foldable(b"ab", b'B'));
    // Even though A+c is in the vocabulary, b+c wins before A exists.
    assert_eq!(greedy(b"abc".to_vec(), &rules), b"aB");
    assert!(!foldable(b"abc", b'C'));
}

fn sweep(word: &[u8], rule: Rule, batch: bool) -> Vec<u8> {
    let (pair, product) = rule;
    let mut result = Vec::new();
    let mut tail = word;
    while let Some((&first, rest)) = tail.split_first() {
        if tail.starts_with(&pair) {
            result.push(product);
            tail = &tail[2..];
            if !batch {
                result.extend_from_slice(tail);
                break;
            }
        } else {
            result.push(first);
            tail = rest;
        }
    }
    result.shrink_to_fit();
    result
}

fn f562_r2b() {
    let ab = (*b"ab", b'X');
    let cheaper = (*b"Xa", b'Y');
    let safe = |rules: &[Rule]| -> Vec<bool> {
        rules
            .iter()
            .enumerate()
            .map(|(rank, (_, product))| {
                !rules[..rank].iter().any(|(pair, _)| pair.contains(product))
            })
            .collect()
    };
    for rules in [&[ab, cheaper][..], &[cheaper, ab][..]] {
        let flags = safe(rules);
        let any_unsafe = flags.contains(&false);
        let rank = rules.iter().position(|r| *r == ab).unwrap();
        let mut probes = 0;
        let batch = !any_unsafe || {
            probes += 1;
            flags[rank]
        };
        assert_eq!(probes, rank);
        let after = sweep(b"abab", ab, batch);
        assert_eq!(after, if rank == 0 { &b"XX"[..] } else { b"Xab" });
        assert_eq!(greedy(after, rules), greedy(b"abab".to_vec(), rules));
    }
    assert_ne!(
        sweep(b"abab", ab, true),
        greedy(b"abab".to_vec(), &[cheaper, ab])
    );
    assert_eq!(sweep(b"aaaaa", (*b"aa", b'P'), true), b"PPa");
}

// R5. Hold actual locks through each probe so contention is deterministic.
// A weak handle observes disposal without keeping the scratch alive.
type Shard = Mutex<Vec<Arc<u8>>>;
fn available(
    pool: &[Shard],
    home: usize,
) -> impl Iterator<Item = std::sync::MutexGuard<'_, Vec<Arc<u8>>>> {
    pool[home..]
        .iter()
        .chain(&pool[..home])
        .filter_map(|s| s.try_lock().ok())
}
fn take(pool: &[Shard], home: usize) -> Option<Arc<u8>> {
    available(pool, home).find_map(|mut stack| stack.pop())
}
fn put(pool: &[Shard], home: usize, item: Arc<u8>) {
    if let Some(mut stack) = available(pool, home).next() {
        stack.push(item);
    }
}
fn f562_r5() {
    let pool = [Mutex::new(vec![Arc::new(1)]), Mutex::new(vec![Arc::new(2)])];
    let home = pool[1].lock().unwrap();
    let item = take(&pool, 1).unwrap();
    assert_eq!(*item, 1);
    put(&pool, 1, item);
    let other = pool[0].lock().unwrap();
    assert_eq!(**other.last().unwrap(), 1);
    assert!(take(&pool, 1).is_none());
    let spare = Arc::new(3);
    let weak = Arc::downgrade(&spare);
    put(&pool, 1, spare);
    assert!(weak.upgrade().is_none());
    drop((home, other));
    assert_eq!(*take(&pool, 1).unwrap(), 2);
    assert_eq!(*take(&pool, 1).unwrap(), 1);
    assert!(take(&pool, 0).is_none());
}

// No heap operations in either kernel. Count allocation calls separately
// from timing so the counter is outside the benchmark's measured work.
struct Count;
static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::Ordering::Relaxed;
#[global_allocator]
static ALLOC: Count = Count;
// SAFETY: every request and its original layout are forwarded unchanged to System.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
}

fn bench() {
    use std::{hint::black_box, time::Instant};
    const REPS: usize = 128;

    if cfg!(debug_assertions) {
        panic!("use -O for --bench");
    }
    let input = "A12 quick FOX jumps 123 times. café 東京_98765\n"
        .as_bytes()
        .repeat(2048);
    let expected = scalar(&input);
    let mut output = vec![0; input.len()];
    let arms = [classify::<false>, classify::<true>];
    for (id, run) in arms.iter().enumerate() {
        output.fill(usize::MAX);
        let before = CALLS.load(Relaxed);
        let n = run(black_box(&input), black_box(&mut output));
        let calls = CALLS.load(Relaxed) - before;
        assert_eq!(&output[..n], expected);
        assert_eq!(calls, 0);
        println!(
            "arm {id} bytes={} starts={n} allocations={calls}",
            input.len()
        );
    }
    let mut ratios = [0.0f64; 15];
    for (pair, ratio) in ratios.iter_mut().enumerate() {
        let mut ns = [0.0; 2];
        for id in [pair % 2, 1 - pair % 2] {
            let run = arms[id];
            let start = Instant::now();
            for _ in 0..REPS {
                let n = run(black_box(&input), black_box(&mut output));
                black_box(&output[..n]);
            }
            ns[id] = start.elapsed().as_nanos() as f64 / REPS as f64;
            assert!(ns[id] > 0.);
        }
        *ratio = ns[1] / ns[0];
        println!("pair {pair} scalar/swar ns/iter {ns:?} ratio={ratio}");
    }
    ratios.sort_by(f64::total_cmp);
    println!("median paired swar/scalar={}", ratios[ratios.len() / 2]);
}

fn main() {
    f562_r1();
    f562_r2a();
    f562_r2b();
    f562_r5();
    if std::env::args().nth(1).as_deref() == Some("--bench") {
        bench();
    }
    println!("Batch 562 passed R1, R2a, R2b and R5");
}
