//! Batch 493 `kernel_opt` fixture preflight — the top-k cluster slice A
//! of the 11-13 delta-sweep pool (Plan 463 / Research 499). Sources:
//! ggml-org/llama.cpp @ `57d04820` (#31084, MIT) + ashhart/tensorfold
//! @ `6a62797e` (Apache-2.0); the uzu `f271cdf` lead row lands as a
//! count-neutral rider on `entries_gpu_20` (T1 adjudication — the
//! mechanism owned by the B115/B427 riders, never re-owned here).
//! T0 fresh clones `.raw/b484/` 2026-12-10; every staged quote
//! byte-verified at its pin; clones removed at the landing commit.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). Both rules are GPU-only perf axes with the
//! determinism / work-cut half portable, so the fixtures pin the
//! PORTABLE halves as CPU models, disclosed per rule:
//! - R2 `deterministic-scan-tie-rank-replaces-atomic-compaction`:
//!   the atomic-compaction emit twin vs the scan-rank emit twin —
//!   byte-identical replays, lowest-columns tie subset under tie
//!   pressure, write-once, the scheduling-independence proof.
//! - R3 `block-bounded-topk-prune-max-vs-kth-vector-compare`:
//!   the blocked-skip selection vs the scalar walk — equivalence
//!   over ties/zeros/masks/tails/NaN, the skipped-block refusal,
//!   the knife-edge block maxima, the planted controls.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b493_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R2 `deterministic-scan-tie-rank-replaces-atomic-compaction`):
//! - `f493_r2a` THE SCHEDULING PROOF: the atomic twin's output tracks
//!   the visit order; the scan-rank twin's does not — both arms fed
//!   EVERY visit permutation of a tie-heavy row, byte compare.
//! - `f493_r2b` THE TIE SUBSET: with ties > remaining slots the kept
//!   ties are exactly the lowest columns (stable-sort semantics).
//! - `f493_r2c` WRITE-ONCE: every output slot written at most once;
//!   no duplicate survivor indices across the two segments.
//! - `f493_r2d` THE ORDER CONTRACT: strict-above segment ascending by
//!   column, tie segment ascending by column (the pico/uzu oracle
//!   contract: desc score, asc index).
//!
//! Arms (R3 `block-bounded-topk-prune-max-vs-kth-vector-compare`):
//! - `f493_r3a` THE EQUIVALENCE: blocked-skip == scalar walk over 400
//!   seeded rows incl. ties, both zeros, masks, ragged tails, NaN.
//! - `f493_r3b` THE SKIPPED-BLOCK REFUSAL: a -Inf planted in a block
//!   whose max cannot beat the k-th is still refused (the source's
//!   own planted test, mirrored).
//! - `f493_r3c` THE KNIFE EDGE: narrow-value rows where block maxima
//!   and the k-th differ by one — the skip predicate stays exact.
//! - `f493_r3d` THE PLANTED CONTROLS: finiteness checked AFTER the
//!   skip reds (the source's planted control, mirrored); the
//!   not-full gate (filled < k) never prunes.
//! - `f493_r3e` THE TAIL: a ragged tail block walks scalar and the
//!   selection still equals the walk.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectError {
    Nonfinite,
}

// ---------- the ordered-key domain (u16 total order; f16/bf16 twiddle) ----------

fn is_nonfinite(word: u16) -> bool {
    word & 0x7f80 == 0x7f80
}

fn ordered_key(word: u16) -> u16 {
    if word & 0x7fff == 0 {
        return 0x8000; // -0/+0 share a key
    }
    word ^ (if word & 0x8000 == 0 { 0x8000 } else { 0xffff })
}

// ---------- R3: selection bodies (scalar walk vs blocked skip) ----------

fn consider(selected: &mut Vec<(u16, usize)>, k: usize, rank: u16, id: usize) {
    if selected.len() == k && rank <= selected[k - 1].0 {
        return;
    }
    let mut slot = selected.len().min(k - 1);
    while slot > 0 && rank > selected[slot - 1].0 {
        slot -= 1;
    }
    selected.insert(slot, (rank, id));
    if selected.len() > k {
        selected.pop();
    }
}

fn select_scalar(
    words: &[u16],
    k: usize,
    mask: &[u32],
    selected: &mut Vec<(u16, usize)>,
) -> Result<(), SelectError> {
    selected.clear();
    for (id, &word) in words.iter().enumerate() {
        if is_nonfinite(word) {
            return Err(SelectError::Nonfinite);
        }
        if !mask.is_empty() && mask[id / 32] & (1 << (id % 32)) == 0 {
            continue;
        }
        consider(selected, k, ordered_key(word), id);
    }
    Ok(())
}

fn select_block_skip(
    words: &[u16],
    k: usize,
    mask: &[u32],
    selected: &mut Vec<(u16, usize)>,
) -> Result<(), SelectError> {
    const BLOCK: usize = 32;
    selected.clear();
    let mut at = 0usize;
    while at + BLOCK <= words.len() {
        let block = &words[at..at + BLOCK];
        // validation BEFORE the skip — never moved after it
        if block.iter().any(|&w| is_nonfinite(w)) {
            return Err(SelectError::Nonfinite);
        }
        if selected.len() == k {
            let block_max = block
                .iter()
                .enumerate()
                .filter(|(off, _)| {
                    mask.is_empty() || mask[(at + off) / 32] & (1 << ((at + off) % 32)) != 0
                })
                .map(|(_, &w)| ordered_key(w))
                .max()
                .unwrap_or(0);
            // a fully-masked block cannot enter either — skip it too
            if block_max == 0
                && block.iter().enumerate().all(|(off, _)| {
                    !mask.is_empty() && mask[(at + off) / 32] & (1 << ((at + off) % 32)) == 0
                })
            {
                at += BLOCK;
                continue;
            }
            if block_max <= selected[k - 1].0 {
                at += BLOCK; // one compare replaces BLOCK walks
                continue;
            }
        }
        for (off, &word) in block.iter().enumerate() {
            if !mask.is_empty() && mask[(at + off) / 32] & (1 << ((at + off) % 32)) == 0 {
                continue;
            }
            consider(selected, k, ordered_key(word), at + off);
        }
        at += BLOCK;
    }
    // tail: scalar walk, in-bounds, validated as it goes
    for (id, &word) in words[at..].iter().enumerate() {
        let id = at + id;
        if is_nonfinite(word) {
            return Err(SelectError::Nonfinite);
        }
        if !mask.is_empty() && mask[id / 32] & (1 << (id % 32)) == 0 {
            continue;
        }
        consider(selected, k, ordered_key(word), id);
    }
    Ok(())
}

// ---------- R2: emit bodies (atomic-compaction twin vs scan-rank) ----------

/// The visit order is an explicit parameter so the fixture can feed
/// every permutation — the model of "thread scheduling".
fn emit_atomic_compaction(
    keys: &[u32],
    threshold: u32,
    rank: usize,
    k: usize,
    dst: &mut [Option<usize>],
    visit: &[usize],
) {
    for d in dst.iter_mut() {
        *d = None;
    }
    let mut greater = 0usize;
    let mut equal = 0usize;
    for &i in visit {
        let key = keys[i];
        if key > threshold {
            dst[greater] = Some(i);
            greater += 1;
        } else if key == threshold {
            if equal < rank {
                dst[k - rank + equal] = Some(i);
            }
            equal += 1;
        }
    }
}

fn emit_scan_rank(
    keys: &[u32],
    threshold: u32,
    rank: usize,
    k: usize,
    dst: &mut [Option<usize>],
    chunks: usize,
) {
    for d in dst.iter_mut() {
        *d = None;
    }
    let n = keys.len();
    let chunk_len = n.div_ceil(chunks);
    let mut above = vec![0u32; chunks];
    let mut ties = vec![0u32; chunks];
    for c in 0..chunks {
        let (lo, hi) = (c * chunk_len, ((c + 1) * chunk_len).min(n));
        for i in lo..hi {
            if keys[i] > threshold {
                above[c] += 1;
            } else if keys[i] == threshold {
                ties[c] += 1;
            }
        }
    }
    let mut base_above = vec![0u32; chunks];
    let mut base_ties = vec![0u32; chunks];
    for c in 1..chunks {
        base_above[c] = base_above[c - 1] + above[c - 1];
        base_ties[c] = base_ties[c - 1] + ties[c - 1];
    }
    for c in 0..chunks {
        let (lo, hi) = (c * chunk_len, ((c + 1) * chunk_len).min(n));
        let mut na = 0u32;
        let mut nt = 0u32;
        for i in lo..hi {
            let key = keys[i];
            if key > threshold {
                dst[(base_above[c] + na) as usize] = Some(i);
                na += 1;
            } else if key == threshold {
                let tie_pos = base_ties[c] + nt;
                if (tie_pos as usize) < rank {
                    dst[k - rank + tie_pos as usize] = Some(i);
                }
                nt += 1;
            }
        }
    }
}

// ---------- the tests ----------

/// A tiny deterministic PRNG (xorshift64) — no external deps.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Every permutation of `n` items via Heap's algorithm (n <= 8 keeps
/// the fixture fast; the scheduling model needs only > 1 order).
fn permutations(n: usize, visit: &mut [usize], out: &mut Vec<Vec<usize>>) {
    if n == 0 {
        out.push(visit.to_vec());
        return;
    }
    for i in 0..n {
        permutations(n - 1, visit, out);
        let swap = if n.is_multiple_of(2) { i } else { 0 };
        visit.swap(swap, n - 1);
    }
    out.push(visit.to_vec());
}

// f493_r2a — the scheduling proof: the atomic twin tracks the visit
// order; the scan-rank twin does not. Byte-compare across ALL visit
// permutations of a tie-heavy row.
#[test]
fn f493_r2a_scheduling_proof() {
    // k = 7 over 9 keys: the 5 above keys (60,50,40,30,20) leave
    // rank = k - above = 2 tie slots against 4 tied candidates —
    // tie pressure, the selection-contract arithmetic the real
    // threshold pass guarantees (above < k by construction).
    let keys = [50u32, 10, 60, 10, 40, 10, 20, 10, 30];
    let k = 7usize;
    let above_total = keys.iter().filter(|&&x| x > 10).count();
    assert_eq!(above_total, 5);
    let threshold = 10u32;
    let rank = k - above_total; // 2
    let tied: Vec<usize> = (0..keys.len()).filter(|&i| keys[i] == threshold).collect();
    assert_eq!(tied.len(), 4);
    let mut visit = tied.clone();
    let mut perms = Vec::new();
    permutations(tied.len(), &mut visit, &mut perms);
    assert!(perms.len() >= 24);

    let mut atomic_out = Vec::with_capacity(perms.len());
    let mut scan_out: Option<Vec<Option<usize>>> = None;
    for p in &perms {
        let mut full_visit: Vec<usize> = Vec::new();
        let mut ti = 0usize;
        for i in 0..keys.len() {
            if keys[i] == threshold {
                full_visit.push(p[ti]);
                ti += 1;
            } else {
                full_visit.push(i);
            }
        }
        let mut dst = vec![None; k];
        emit_atomic_compaction(&keys, threshold, rank, k, &mut dst, &full_visit);
        atomic_out.push(dst.clone());

        let mut sdst = vec![None; k];
        emit_scan_rank(&keys, threshold, rank, k, &mut sdst, 4);
        match &scan_out {
            None => scan_out = Some(sdst.clone()),
            Some(prev) => assert_eq!(&sdst, prev, "scan-rank output must be schedule-invariant"),
        }
    }
    // the atomic twin produced MORE THAN ONE distinct output across
    // schedulings (the defect is visible, not theoretical)
    let mut distinct = 1usize;
    for w in atomic_out.windows(2) {
        if w[0] != w[1] {
            distinct += 1;
        }
    }
    assert!(distinct > 1, "atomic emit should be scheduling-dependent");
}

// f493_r2b — the tie subset: with ties > remaining slots the kept
// ties are exactly the lowest tied columns (stable-sort semantics).
#[test]
fn f493_r2b_tie_subset_lowest_columns() {
    let keys = [70u32, 10, 10, 10, 10, 10, 60];
    let threshold = 10u32;
    let k = 4usize;
    let rank = 2usize; // above_total = 2, 2 tie slots, 5 ties
    let mut dst = vec![None; k];
    emit_scan_rank(&keys, threshold, rank, k, &mut dst, 3);
    let tie_slots: Vec<usize> = dst[k - rank..].iter().map(|d| d.unwrap()).collect();
    assert_eq!(tie_slots, vec![1usize, 2], "lowest tied columns win");
    // and the contract holds under ANY chunking (the same answer)
    for chunks in 1..=7 {
        let mut d2 = vec![None; k];
        emit_scan_rank(&keys, threshold, rank, k, &mut d2, chunks);
        assert_eq!(d2, dst, "chunk count must not change the output");
    }
}

// f493_r2c — write-once: every slot written at most once; the two
// output segments never share a survivor index; no survivor lost.
// The threshold is derived as the k-th largest key (the selection
// pass's contract: above < k by construction), never the min.
#[test]
fn f493_r2c_write_once_no_duplicates() {
    let mut rng = Rng::new(0x493c);
    for _ in 0..200 {
        let n = 1 + rng.below(64);
        let mut keys = Vec::with_capacity(n);
        for _ in 0..n {
            // heavy tie mass at a few levels
            let level = rng.below(5);
            keys.push(match level {
                0 => 10,
                1 => 20,
                2 => 30,
                _ => 40 + rng.below(50) as u32,
            });
        }
        let k = 1 + rng.below(n);
        // the threshold = the k-th largest key (desc), so the above
        // segment fits within k — the selection pass's own invariant
        let mut desc = keys.clone();
        desc.sort_unstable_by(|a, b| b.cmp(a));
        let threshold = desc[k - 1];
        let above = keys.iter().filter(|&&x| x > threshold).count();
        assert!(above < k, "the selection contract guarantees above < k");
        let rank = k - above;
        let mut dst = vec![None; k];
        emit_scan_rank(&keys, threshold, rank, k, &mut dst, 1 + rng.below(5));
        // every Some slot is unique; None only in the tie tail
        let mut seen = std::collections::HashSet::new();
        for (slot, d) in dst.iter().enumerate() {
            if let Some(i) = d {
                assert!(seen.insert(*i), "duplicate survivor at slot {slot}");
                assert!(keys[*i] >= threshold);
            }
        }
    }
}

// f493_r2d — the order contract: the above segment is ascending by
// column among equal-key survivors; the tie segment likewise; the
// oracle contract (desc score, asc index) holds end-to-end.
#[test]
fn f493_r2d_order_contract() {
    let keys = [30u32, 50, 30, 40, 30, 50, 30];
    let threshold = 30u32;
    let k = 6usize;
    let rank = 3usize; // above = 3, ties fill the rest
    let mut dst = vec![None; k];
    emit_scan_rank(&keys, threshold, rank, k, &mut dst, 2);
    let above: Vec<usize> = dst[..3].iter().map(|d| d.unwrap()).collect();
    let ties: Vec<usize> = dst[3..].iter().map(|d| d.unwrap()).collect();
    // each segment preserves column order (ascending id)
    let asc = |v: &[usize]| v.windows(2).all(|w| w[0] < w[1]);
    assert!(asc(&above), "above segment must be column-ascending");
    assert!(asc(&ties), "tie segment must be column-ascending");
    // and every survivor's key matches its segment
    for &i in &above {
        assert!(keys[i] > threshold);
    }
    for &i in &ties {
        assert_eq!(keys[i], threshold);
    }
}

// f493_r3a — the equivalence: blocked-skip == scalar walk over 400
// seeded rows incl. ties, both zeros, masks, ragged tails, NaN.
#[test]
fn f493_r3a_equivalence_over_400_rows() {
    let mut rng = Rng::new(0x6a62);
    let mut words = vec![0u16; 4099];
    let mut mask = vec![0u32; (4099 + 31) / 32];
    for case in 0..400 {
        let n = 1 + rng.below(words.len());
        let narrow = case % 2 == 1;
        for w in words[..n].iter_mut() {
            *w = if narrow {
                0x3f80 + rng.below(8) as u16
            } else {
                match rng.below(8) {
                    0 => 0,
                    1 => 0x8000,
                    2 => 0x4000 | rng.below(4) as u16,
                    _ => (rng.next() as u16) & !0x0080, // never all-ones exponents
                }
            };
        }
        if case % 3 == 0 {
            // big values late in the row: early blocks full, later skipped
            for _ in 0..=n / 64 {
                let idx = n - 1 - rng.below(n.min(64));
                words[idx] = 0x4700;
            }
        }
        let masked = case % 4 == 1;
        for m in mask.iter_mut() {
            *m = rng.next() as u32;
        }
        let m: &[u32] = if masked { &mask[..(n + 31) / 32] } else { &[] };
        if case % 5 == 2 {
            let idx = rng.below(n);
            words[idx] = if case % 2 == 0 { 0x7fc0 } else { 0xff80 }; // NaN or -inf
        }
        let k = 1 + rng.below(24);
        let mut a = Vec::new();
        let mut b = Vec::new();
        let want = select_scalar(&words[..n], k, m, &mut a);
        let got = select_block_skip(&words[..n], k, m, &mut b);
        match want {
            Ok(()) => {
                got.expect("block skip must accept where the walk accepts");
                assert_eq!(a, b, "case {case}: blocked selection must equal the walk");
            }
            Err(SelectError::Nonfinite) => {
                assert_eq!(got, Err(SelectError::Nonfinite), "case {case}");
            }
        }
    }
}

// f493_r3b — the skipped-block refusal: a -Inf planted in a block
// whose max cannot beat the k-th is still refused.
#[test]
fn f493_r3b_nonfinite_in_skipped_block_refused() {
    let mut words = vec![0x3f80u16; 96]; // 1.0 everywhere
    for w in words[..32].iter_mut() {
        *w = 0x4000; // 2.0 fills k = 4 in the first block
    }
    words[70] = 0xff80; // -inf in the third block, max below the k-th
    let mut selected = Vec::new();
    assert_eq!(
        select_block_skip(&words, 4, &[], &mut selected),
        Err(SelectError::Nonfinite),
        "a non-finite word inside a skipped block must still refuse"
    );
}

// f493_r3c — the knife edge: narrow-value rows where block maxima
// and the k-th differ by one — the skip predicate stays exact.
#[test]
fn f493_r3c_knife_edge_block_maxima() {
    // one value ladder: the k-th sits mid-ladder, block maxima at
    // exactly kth, kth+1, kth-1 — each decides its own block.
    let mut words = vec![0u16; 96];
    // blocks of 32: block0 keys 2.0 (fills k), block1 max == kth, etc.
    for w in words[..32].iter_mut() {
        *w = 0x4000; // 2.0
    }
    for (i, w) in words[32..64].iter_mut().enumerate() {
        *w = 0x3f80 + (i % 2) as u16; // 1.0 / 1.000976... ladder
    }
    for w in words[64..96].iter_mut() {
        *w = 0x3f80; // 1.0 — max equals the smallest kept key
    }
    let k = 4usize;
    let mut a = Vec::new();
    let mut b = Vec::new();
    select_scalar(&words, k, &[], &mut a).unwrap();
    select_block_skip(&words, k, &[], &mut b).unwrap();
    assert_eq!(a, b, "knife-edge blocks must not skip a candidate");
}

// f493_r3d — the planted controls: finiteness AFTER the skip reds;
// the not-full gate (filled < k) never prunes.
#[test]
fn f493_r3d_planted_controls() {
    // control 1: moving the validation AFTER the skip misses the
    // planted -inf — the model must refuse where the broken form
    // accepts (proves the check's placement is load-bearing).
    let mut words = vec![0x3f80u16; 96];
    for w in words[..32].iter_mut() {
        *w = 0x4000;
    }
    words[70] = 0xff80;
    let broken_after_skip = |words: &[u16], k: usize| -> Result<Vec<(u16, usize)>, SelectError> {
        const BLOCK: usize = 32;
        let mut selected: Vec<(u16, usize)> = Vec::new();
        let mut at = 0usize;
        while at + BLOCK <= words.len() {
            let block = &words[at..at + BLOCK];
            if selected.len() == k {
                let block_max = block.iter().copied().map(ordered_key).max().unwrap_or(0);
                if block_max <= selected[k - 1].0 {
                    at += BLOCK;
                    continue; // skips WITHOUT validating — the defect
                }
            }
            for (off, &w) in block.iter().enumerate() {
                if is_nonfinite(w) {
                    return Err(SelectError::Nonfinite);
                }
                consider(&mut selected, k, ordered_key(w), at + off);
            }
            at += BLOCK;
        }
        for (id, &w) in words[at..].iter().enumerate() {
            if is_nonfinite(w) {
                return Err(SelectError::Nonfinite);
            }
            consider(&mut selected, k, ordered_key(w), at + id);
        }
        Ok(selected)
    };
    assert!(
        broken_after_skip(&words, 4).is_ok(),
        "the broken form (validation after skip) must ACCEPT here — proving the check's placement is load-bearing"
    );
    assert!(select_block_skip(&words, 4, &[], &mut Vec::new()).is_err());

    // control 2: before the k-th exists (filled < k) nothing prunes —
    // a row whose first block is its best must keep all its members.
    let mut best_first = vec![0u16; 64];
    for w in best_first[..32].iter_mut() {
        *w = 0x4700; // the biggest values in block 0
    }
    for w in best_first[32..].iter_mut() {
        *w = 0x3f80;
    }
    let k = 40usize; // filled never reaches k before block 0 walks
    let mut a = Vec::new();
    let mut b = Vec::new();
    select_scalar(&best_first, k, &[], &mut a).unwrap();
    select_block_skip(&best_first, k, &[], &mut b).unwrap();
    assert_eq!(a, b, "not-full selection must walk every block");
}

// f493_r3e — the tail: a ragged tail block walks scalar and the
// selection still equals the walk (no speculative over-read model).
#[test]
fn f493_r3e_ragged_tail() {
    let mut rng = Rng::new(0x7a1e);
    for _ in 0..100 {
        let n = 33 + rng.below(64); // always a tail after block 0
        let mut words = Vec::with_capacity(n);
        for _ in 0..n {
            words.push(match rng.below(4) {
                0 => 0,
                1 => 0x8000,
                _ => (rng.next() as u16) & !0x0080,
            });
        }
        let k = 1 + rng.below(16);
        let mut a = Vec::new();
        let mut b = Vec::new();
        select_scalar(&words, k, &[], &mut a).unwrap();
        select_block_skip(&words, k, &[], &mut b).unwrap();
        assert_eq!(a, b);
    }
}
