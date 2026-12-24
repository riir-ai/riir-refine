//! Batch 607 `rust_perf` fixture preflight — the owner perf-notes batch
//! (Plan 603 — issue 306 routed to the mining queue). NOT a distill: the
//! source is the owner's own 2026-12-24 single-box note, carried as
//! PROVENANCE, never a bar. ORIGINAL MODELS ONLY (the transcription law —
//! every arm below is our own Rust model of the LAW; no project code).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b607_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Pre-registration (written BEFORE the run, 2026-12-24T08:0xZ, amo):
//! - R1 compare-cost cell: the two sorts over the SAME deterministically
//!   shuffled 200k-path feed. The pre-registered bar is a REGRESSION
//!   FLOOR with load margin — bytes-sort wall ≤ 1.5x Path-Ord-sort wall
//!   (the owner's ~15% point is provenance; a 1.5x allowance asserts
//!   "not slower under load", never a tuned-to-point bar). The measured
//!   pair is printed for the record.
//! - R1 divergence arm: ["a.b", "a/b"] — byte order and Path order must
//!   sort EXPLICITLY DIFFERENTLY (the caveat is load-bearing, not prose).
//! - R1 container-identity arm: BTreeSet from shuffled / byte-sorted /
//!   Path-sorted insertion — all three iterate IDENTICALLY (the pre-sort
//!   is dead work for the container; the drop-half's proof).
//!
//! Arms:
//! - f607_r1_compare_cost — the wall pair + the never-slower bar.
//! - f607_r1_divergence — the two orders asserted different.
//! - f607_r1_container_identity — insertion order can't change iteration.
//!
//! MSRV note: `OsStr::as_encoded_bytes` is 1.74+ stable (carried in-rule).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

/// Deterministic LCG (SplitMix-flavored, fixed seed) — no RNG dep, no
/// global state, identical feed on every run and every opt level.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
}

/// Build `n` synthetic paths shaped like a recording corpus: a handful of
/// top dirs × a wide leaf space, so component counts vary (the Path::Ord
/// walk does real work).
fn synth_paths(n: usize) -> Vec<PathBuf> {
    let dirs = ["var", "usr/share", "opt/tools", "tmp/cache", "etc/conf.d"];
    (0..n)
        .map(|i| {
            let d = dirs[i % dirs.len()];
            PathBuf::from(format!(
                "{}/bundle_{:04}/event_{}_{:08}.rec",
                d,
                i % 997,
                (i * 31) % 5,
                i
            ))
        })
        .collect()
}

/// Deterministic Fisher-Yates-ish shuffle from the LCG (same permutation
/// every run — both arms sort the IDENTICAL input).
fn shuffle(v: &mut [PathBuf], seed: u64) {
    let mut rng = Lcg(seed);
    for i in (1..v.len()).rev() {
        let j = (rng.next() % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

fn path_ord_sort(v: &mut [PathBuf]) {
    v.sort_by(|a, b| a.cmp(b));
}

fn encoded_bytes_sort(v: &mut [PathBuf]) {
    v.sort_by(|a, b| {
        a.as_os_str()
            .as_encoded_bytes()
            .cmp(b.as_os_str().as_encoded_bytes())
    });
}

/// The compare-cost cell. The bar is the REGRESSION FLOOR (bytes ≤ 1.5x
/// Path-Ord wall) — the measured pair is the record.
#[test]
fn f607_r1_compare_cost() {
    const N: usize = 200_000;
    let base = synth_paths(N);

    let mut a = base.clone();
    shuffle(&mut a, 0x6077);
    let t0 = Instant::now();
    path_ord_sort(&mut a);
    let path_wall = t0.elapsed();

    let mut b = base.clone();
    shuffle(&mut b, 0x6077);
    let t1 = Instant::now();
    encoded_bytes_sort(&mut b);
    let bytes_wall = t1.elapsed();

    // Same multiset, both orders (identity is the container arm's job).
    let ratio = bytes_wall.as_secs_f64() / path_wall.as_secs_f64().max(1e-9);
    println!(
        "f607_r1 compare cost over {N} paths (same shuffled feed): \
         path_ord = {:?}, encoded_bytes = {:?}, ratio = {:.3}",
        path_wall, bytes_wall, ratio
    );
    assert!(
        bytes_wall <= path_wall.mul_f64(1.5),
        "bytes sort regressed past the 1.5x floor: {bytes_wall:?} vs {path_wall:?} \
         (ratio {ratio:.3}) — re-run alone before believing a regression; \
         if it reproduces alone, the bar re-registers with disclosure"
    );
    // Both arms sorted (each in its own order) — sanity, not identity.
    assert!(is_sorted_by(&a, |x, y| x.cmp(y)));
    assert!(is_sorted_by(&b, |x, y| x
        .as_os_str()
        .as_encoded_bytes()
        .cmp(y.as_os_str().as_encoded_bytes())));
}

fn is_sorted_by(v: &[PathBuf], cmp: impl Fn(&PathBuf, &PathBuf) -> std::cmp::Ordering) -> bool {
    v.windows(2)
        .all(|w| cmp(&w[0], &w[1]) != std::cmp::Ordering::Greater)
}

/// The DIVERGENCE arm — the caveat made mechanical: the two orders sort
/// ["a.b", "a/b"] oppositely, so a consumer reading the sorted SEQUENCE
/// as Path order would observe the swap. Never propose it there.
#[test]
fn f607_r1_divergence() {
    let mut by_bytes = vec![PathBuf::from("a.b"), PathBuf::from("a/b")];
    let mut by_path = by_bytes.clone();
    encoded_bytes_sort(&mut by_bytes);
    path_ord_sort(&mut by_path);
    println!(
        "f607_r1 divergence: byte order = {:?}, Path order = {:?}",
        by_bytes, by_path
    );
    assert_eq!(by_bytes, vec![PathBuf::from("a.b"), PathBuf::from("a/b")]);
    assert_eq!(by_path, vec![PathBuf::from("a/b"), PathBuf::from("a.b")]);
    assert_ne!(
        by_bytes, by_path,
        "the divergence cases vanished — the caveat lost its example"
    );
}

/// The CONTAINER-IDENTITY arm: BTreeSet iteration normalizes by
/// Path::Ord regardless of insertion order — shuffled, byte-sorted and
/// Path-sorted feeds yield IDENTICAL sets. The sorted feed exists only to
/// make insertion cheap, and a sort nobody observes is dead work.
#[test]
fn f607_r1_container_identity() {
    let mut paths = synth_paths(4_000);
    shuffle(&mut paths, 0x6078);

    let from_shuffled: BTreeSet<PathBuf> = paths.iter().cloned().collect();

    let mut byte_sorted = paths.clone();
    encoded_bytes_sort(&mut byte_sorted);
    let from_bytes: BTreeSet<PathBuf> = byte_sorted.into_iter().collect();

    let mut path_sorted = paths.clone();
    path_ord_sort(&mut path_sorted);
    let from_path: BTreeSet<PathBuf> = path_sorted.into_iter().collect();

    let expect: Vec<_> = from_shuffled.iter().cloned().collect();
    assert_eq!(expect, from_bytes.iter().cloned().collect::<Vec<_>>());
    assert_eq!(expect, from_path.iter().cloned().collect::<Vec<_>>());
    // And no sort at all is the same set — the drop-half.
    let from_raw: BTreeSet<PathBuf> = paths.into_iter().collect();
    assert_eq!(expect, from_raw.into_iter().collect::<Vec<_>>());
}

fn main() {
    // Compiled as --test; main exists so the file also parses as a bin.
}
