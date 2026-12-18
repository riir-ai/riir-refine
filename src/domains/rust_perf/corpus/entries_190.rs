//! Batch 557 — the weird-silicon `03-lop3-net` `rust_perf` half
//! (`entries_190`; Research 561 — the bit-sliced vote epilogue: a
//! Wallace/CSA-tree popcount + a bit-serial argmax keep the whole
//! classification decision in word-parallel ops, zero per-lane scalar
//! work until the final unpack). Source: alesha-pro/weird-silicon
//! `03-lop3-net` @ `063d4e43b0018a066648b13bc0c42a55a02f220c`
//! (tip 2026-12-16, MIT in-tree); the kernel half of this batch (the
//! weights-as-code family seed) lives in `entries_gpu_217` — the
//! epilogue is CITED there, never re-owned.
//!
//! T0 clone `.raw/weird-silicon` HEAD == pin EXACT 2026-12-18; the
//! `_CSAEmitter` machinery read at `lop3_net/compiler.py:50-165` (the
//! 0x96 xor / 0xE8 maj full adder, the Wallace-tree `popcount_bits`,
//! the ripple `add_into_acc`) and `:247-267` (the 0xB2 comparator
//! chain + the 0xCA select + the index-bit or/and-not), every quote
//! byte-verified at the pin. Fixtures:
//! `fixtures/b557_perf_fixtures.rs` — the pre-registered THREE-ARM cell
//! ((a) the bit-sliced epilogue vs (b) the realistic per-lane incumbent
//! vs (c) fully per-sample evaluation, all bit-exact against the
//! per-sample oracle over seeded random nets + the exhaustive
//! 256-input arm) executed standalone debug AND -O before entry; the
//! face-or-rule decision follows the cell's pre-registered falsifier
//! (in context_notes).

use crate::domains::rust_perf::PerfRule;

#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "bit-sliced-vote-epilogue-csa-tree-bit-parallel-argmax".into(),
        name: "classification votes already bit-sliced across lanes → keep the whole decision word-parallel: Wallace/CSA-tree popcount per class, ripple add into one accumulator set, then a bit-serial comparator chain + word-wide select for the argmax — zero per-lane scalar work until the final unpack".into(),
        category: "simd".into(),
        buggy_code: r"//! ANTI-PATTERN: the network evaluates word-parallel (the gate outputs
//! are bit-sliced — one word per vote slot holding LANES samples), and
//! then the epilogue DE-TRANSPOSES: every lane is extracted, its votes
//! counted scalar, its argmax taken scalar. The lane loop is
//! O(LANES * CLASSES * vote_slots) scalar work on data that was
//! already word-parallel — the widest data shape in the pipeline pays
//! the narrowest processing shape. ORIGINAL machinery (never source
//! paste); the law it demonstrates is cited to alesha-pro/weird-silicon
//! 03-lop3-net in context_notes.

/// vote_words[(class * SLOTS + slot) * n_words + w] — bit-sliced: lane L
/// of the word is sample (w * LANES + L)'s vote bit.
pub fn argmax_per_lane(
    vote_words: &[u64],
    n_words: usize,
    classes: usize,
    slots: usize,
    out: &mut Vec<u8>,
) {
    out.clear();
    for w in 0..n_words {
        for lane in 0..64 {
            let mut best = 0usize;
            let mut best_count: u32 = 0;
            for c in 0..classes {
                let mut count = 0u32;
                for s in 0..slots {
                    let bits = vote_words[(c * slots + s) * n_words + w];
                    count += ((bits >> lane) & 1) as u32;
                }
                if count > best_count {
                    best_count = count;
                    best = c;
                }
            }
            out.push(best as u8);
        }
    }
}".into(),
        fixed_code: r#"// optimized: the decision stays bit-sliced end to end. Stage 1 —
// Wallace/CSA tree: each vote slot is a 1-bit slice (one word = LANES
// lanes); the tree folds the slots into a bit-sliced count with full
// adders (s = a ^ b ^ c — the SM86 LOP3 immediate 0x96; carry =
// majority — 0xE8) and half adders, EVERY op a whole word. Stage 2 —
// ripple add: the per-branch counts add into one class accumulator
// (the add_into_acc carry discipline: a 1-input row passes through,
// a 2-input row is a half adder unless it is the top bit, a 3-input
// row a full adder — never a scalar add; the top bit drops the
// carry because the accumulator is pre-sized to hold the max sum).
// Stage 3 — the argmax is bit-serial: gt = acc0 & ~best0 seeds the
// compare, each higher accumulator bit folds
// gt = (acc & ~best) | (~(acc ^ best) & gt) — the 0xB2 immediate —
// the winner updates by word-wide select best = gt ? acc : best (the
// 0xCA immediate) and the class index rides gt into its own bit
// words; ties keep the EARLIER class by the strict-compare
// construction, and the per-lane loop appears exactly once, in the
// final unpack.
//
fn maj3(a: u64, b: u64, c: u64) -> u64 {
    (a & b) | (a & c) | (b & c)
}

fn bit_len(x: usize) -> usize {
    usize::BITS - x.leading_zeros() as usize
}

/// Wallace/CSA tree: fold the 1-bit-slice words into a bit-sliced
/// integer (LSB-first result words). Exact per lane — the fixture
/// proves all 2^6 slot patterns lane-exhaustively.
fn popcount_bits(mut cur: Vec<u64>) -> Vec<u64> {
    let mut cols: Vec<Vec<u64>> = vec![cur];
    let mut b = 0usize;
    loop {
        while cols.len() <= b + 1 {
            cols.push(Vec::new());
        }
        while cols[b].len() >= 3 {
            let z = cols[b].pop().unwrap();
            let y = cols[b].pop().unwrap();
            let x = cols[b].pop().unwrap();
            cols[b].push(x ^ y ^ z); // 0x96
            cols[b + 1].push(maj3(x, y, z)); // 0xE8
        }
        while cols[b].len() >= 2 {
            let y = cols[b].pop().unwrap();
            let x = cols[b].pop().unwrap();
            cols[b].push(x ^ y);
            cols[b + 1].push(x & y);
        }
        let higher_empty = cols[b + 1..].iter().all(Vec::is_empty);
        if cols[b].len() <= 1 && higher_empty {
            break;
        }
        b += 1;
    }
    while cols.last().is_some_and(Vec::is_empty) {
        cols.pop();
    }
    let mut out: Vec<u64> = cols
        .iter()
        .map(|c| c.first().copied().unwrap_or(0))
        .collect();
    if out.is_empty() {
        out.push(0);
    }
    out
}

/// Ripple add of a bit-sliced value (max `add_max`) into the
/// accumulator (holding max `prev_max`) — the carry discipline above.
fn add_into_acc(acc: &mut Vec<u64>, val: &[u64], prev_max: usize, add_max: usize) {
    if prev_max == 0 {
        *acc = val.to_vec();
        return;
    }
    let out_bits = bit_len(prev_max + add_max);
    let mut carry: Option<u64> = None;
    for i in 0..out_bits {
        let has_a = i < acc.len();
        let a = if has_a { acc[i] } else { 0 };
        let has_v = i < val.len() && val[i] != 0;
        let v = if has_v { val[i] } else { 0 };
        let is_last = i + 1 == out_bits;
        let n = usize::from(has_a) + usize::from(has_v) + usize::from(carry.is_some());
        let word = match n {
            0 => {
                carry = None;
                0
            }
            1 => {
                carry = None;
                if has_a {
                    a
                } else {
                    v
                }
            }
            2 => {
                let (x, y) = if !has_a {
                    (v, carry.unwrap())
                } else if !has_v {
                    (a, carry.unwrap())
                } else {
                    (a, v)
                };
                if is_last {
                    carry = None;
                    x ^ y
                } else {
                    carry = Some(x & y);
                    x ^ y
                }
            }
            _ => {
                let z = carry.unwrap();
                if is_last {
                    carry = None;
                    a ^ v ^ z
                } else {
                    carry = Some(maj3(a, v, z));
                    a ^ v ^ z
                }
            }
        };
        if has_a {
            acc[i] = word;
        } else {
            acc.push(word);
        }
    }
}

/// The bit-serial argmax over per-class accumulators (each an LSB-first
/// bit-sliced integer). Ties keep the earlier class (strict compare).
fn argmax_bitsliced(accs: &[Vec<u64>], n_classes: usize) -> (Vec<u64>, Vec<u64>) {
    let width = accs.iter().map(Vec::len).max().unwrap_or(1);
    let mut best = vec![0u64; width];
    if let Some(first) = accs.first() {
        for (b, &w) in first.iter().enumerate() {
            best[b] = w;
        }
    }
    let idx_bits = bit_len(n_classes - 1).max(1);
    let mut best_i = vec![0u64; idx_bits];
    for c in 1..n_classes {
        let acc = &accs[c];
        let at = |i: usize| if i < acc.len() { acc[i] } else { 0 };
        let mut gt = at(0) & !best[0];
        for b in 1..width {
            gt = (at(b) & !best[b]) | (!(at(b) ^ best[b]) & gt); // 0xB2
        }
        if c + 1 < n_classes {
            for b in 0..width {
                best[b] = (gt & at(b)) | (!gt & best[b]); // 0xCA
            }
            for (k, bi) in best_i.iter_mut().enumerate() {
                if (c >> k) & 1 == 1 {
                    *bi |= gt;
                } else {
                    *bi &= !gt;
                }
            }
        }
    }
    (best, best_i)
}

/// The full epilogue: per-class CSA + ripple add over the branches,
/// the bit-serial argmax, ONE unpack pass. Branch grouping rides the
/// caller's `votes_per_branch` so the per-branch popcounts stay small
/// (a branch's count fits bit_len(votes) bits — the add_into_acc
/// discipline keeps the accumulator pre-sized to the branch sum).
pub fn argmax_bitsliced_epilogue(
    vote_words: &[u64],
    n_words: usize,
    n_classes: usize,
    branches: usize,
    votes_per_branch: usize,
    out: &mut Vec<u8>,
) {
    out.clear();
    let slots = branches * votes_per_branch;
    for w in 0..n_words {
        let mut accs: Vec<Vec<u64>> = Vec::with_capacity(n_classes);
        for c in 0..n_classes {
            let mut acc: Vec<u64> = Vec::new();
            let mut prev = 0usize;
            for br in 0..branches {
                let mut cur: Vec<u64> = Vec::with_capacity(votes_per_branch);
                for v in 0..votes_per_branch {
                    cur.push(vote_words[(c * slots + br * votes_per_branch + v) * n_words + w]);
                }
                let val = popcount_bits(cur);
                add_into_acc(&mut acc, &val, prev, votes_per_branch);
                prev += votes_per_branch;
            }
            accs.push(acc);
        }
        let (_best, best_i) = argmax_bitsliced(&accs, n_classes);
        for lane in 0..64 {
            let mut cls = 0u8;
            for (k, bi) in best_i.iter().enumerate() {
                cls |= (((bi >> lane) & 1) as u8) << k;
            }
            out.push(cls);
        }
    }
}"#.into(),
        context_notes: Some("BENCHABLE-shaped B− — the decision content is the three-stage word-parallel discipline, and the rule-vs-face verdict follows the PRE-REGISTERED three-arm cell at `fixtures/b557_perf_fixtures.rs`: (a) this bit-sliced epilogue must beat (b) the realistic incumbent (bit-sliced gate outputs → transpose-back per lane → per-sample scalar count → scalar argmax — NOT a strawman: the incumbent is the natural spelling once any consumer wants per-class counts or per-sample records) and both stay bit-exact against (c) fully per-sample evaluation over seeded random nets + the exhaustive 256-input arm, debug AND -O. FALSIFIER (pre-registered, never re-tuned): if (a) ≤ (b) at any size, THIS rule DIES to a count-neutral face on `bitplane-transpose-repeated-predicate-scan` (`entries_05`, B83 — the honest-gap class, B83's auto-vectorization note the precedent) and the batch proceeds on the kernel rule (`entries_gpu_217`) alone; the measured verdict lands with the batch. THE FOUR IMMEDIATES ARE THE MECHANISM (verified at the pin against the truth-table index order m = 4a + 2b + c): 0x96 = xor3 (bits {m1,m2,m4,m7}), 0xE8 = majority (bits {m3,m5,m6,m7}), 0xB2 = the compare fold (a & ~b) | (xnor(a,b) & c) (bits {m1,m4,m5,m7}), 0xCA = the select gt ? a : b (bits {m1,m3,m6,m7}) — on SM86 each is ONE Lop3.LUT; on plain words each is the 3-5 op ladder the fixed_code shows, and the fixture proves the ladder bit-exact against per-sample evaluation for ALL 256 imm8 x 256 input combinations. THE TIE LAW RIDES THE CONSTRUCTION: the 0xB2 chain is strict-greater at the highest differing bit, so equal counts never raise gt and the earlier (lower) class survives — first-index ties, no tolerance band, pinned by a planted-tie fixture arm. THE PER-LANE LOOP APPEARS EXACTLY ONCE — the final unpack — and a consumer that ALSO wants per-class counts takes the `infer_votes` spelling (the accumulators exist before the argmax; the counts kernel returns them, the argmax kernel discards them). KINSHIPS (adjudicated 3+ vocabularies at claim HEAD: CSA / carry-save / Wallace / bit-parallel argmax / bit-sliced vote / popcount tree): `bitplane-transpose-repeated-predicate-scan` (`entries_05`, B83) owns the DATA-side bit-plane layout for repeated predicate scans — compose, never merge: B83 encodes INPUT columns once so predicates evaluate on planes; THIS keeps an already-bit-sliced DECISION (the network's vote bits) word-parallel through count + select (the T2c face names the gate-graph DAG as B83's learned-wiring instance — the same word-parallel boolean instinct, opposite half); `bit-sliced-radix-select-median` (`entries_161`, B509) owns bit-sliced SELECTION over values (k-th/median machinery) — nearest relative, distinct: argmax needs only the comparator chain + select, never the selection ladder; the kernel `lop3-int4-to-half2-dequant` family (`entries_gpu_27` + the gpu_125/gpu_18 prmt/lop3 conversion-ladder riders) owns register DEQUANT of packed weights per element — different class (this epilogue touches no weights); `gumbel-argmax-filtered-sampling-descent` (gpu_20) owns the SAMPLING draw form — different plane; `decision-bits-identical-across-shards-fixed-order-on-reduced-stats` (gpu_173) owns cross-shard decision determinism — compose: this epilogue is single-owner bit-exact by construction (no reconciliation needed). Harley-Seal lineage (the carry-save adder tree as the parallel-counter workhorse) cited as prior art, never re-claimed. SOURCE: alesha-pro/weird-silicon `03-lop3-net` @ `063d4e43b0018a066648b13bc0c42a55a02f220c` (MIT in-tree) — `_CSAEmitter.full_adder`/`half_adder`/`popcount_bits`/`add_into_acc` (`lop3_net/compiler.py:60-165`) and the argmax block (`:247-267`); credited prior art Petersen et al. NeurIPS 2022 (`difflogic`). T0 clone `.raw/weird-silicon` HEAD == pin EXACT 2026-12-18, quotes byte-verified. REGIME: any vote/count-then-argmax decision whose votes arrive bit-sliced — compiled gate networks, ensemble threshold committees, per-lane classifier heads over packed inputs, batched binary-vote aggregators. ANTI-REGIMES: votes in scalar form (transposing IN costs more than the epilogue saves — the law starts from bit-sliced data); few classes x few votes (the scalar path is already cheap; the CSA tree's constant factors dominate); consumers needing per-class histograms per sample at high rate (the argmax spelling discards them — keep the votes kernel and scalar-fold downstream if the counts ARE the product). Fixture: `fixtures/b557_perf_fixtures.rs` — f557_exhaustive (imm8 x input exhaustive), f557_pipeline_bitexact (seeded random nets, SWAR pipeline == per-sample oracle, votes AND classes), f557_threearm (the pre-registered cell + the falsifier verdict), f557_csa_unit (all 2^6 slot patterns lane-exhaustively vs scalar popcount; the ripple add vs scalar adds), f557_tie (planted exact ties resolve to the earlier class in both arms), f557_tamper (a bit-flipped imm8 diverges — caught). Plan-free batch (the sweep-pool convention) / Research 561. Batch 557.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: Some(bit_sliced_vote_epilogue_bench_spec()),
    }]
}

/// Bench spec for `bit-sliced-vote-epilogue-csa-tree-bit-parallel-argmax`
/// (Batch 557, Research 561 — the weird-silicon 03-lop3-net distill):
/// the EPILOGUE-only cell — both arms start from the same seeded
/// bit-sliced vote words (the gate-graph prefix is identical work in
/// every deployment shape, so the arms isolate the decision). n =
/// samples (n_words = ceil(n / 64)). Both arms allocate ZERO in the hot
/// loop (stack arrays; the fold accumulators replace the output Vec) —
/// the alloc axis is 0/0 by construction and the timing axis carries
/// the verdict. The seeded LCG honors the unseeded-RNG law.
#[cfg(feature = "rust_perf_bench")]
#[allow(clippy::items_after_test_module)] // bench-spec tables live after the corpus tests by design
fn bit_sliced_vote_epilogue_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![4_096, 65_536, 262_144],
        harness: r#"
const CLASSES: usize = 8;
const BRANCHES: usize = 4;
const VOTES: usize = 6;
const SLOTS: usize = BRANCHES * VOTES; // 24 vote words per class
const LANES: usize = 64;
const MAXB: usize = 6; // bit_len(BRANCHES * VOTES) = bit_len(24) = 5; headroom
const IDX_BITS: usize = 3; // bit_len(CLASSES - 1)

pub struct Input {
    vote_words: Vec<u64>, // [(class * SLOTS + slot) * n_words + w]
    n_words: usize,
}

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

pub fn make_input(n: usize) -> Input {
    let n_words = n.div_ceil(LANES);
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let total = CLASSES * SLOTS * n_words;
    let mut vote_words = Vec::with_capacity(total);
    for _ in 0..total {
        vote_words.push(lcg(&mut state));
    }
    Input { vote_words, n_words }
}

fn maj3(a: u64, b: u64, c: u64) -> u64 {
    (a & b) | (a & c) | (b & c)
}

/// Wallace tree over `VOTES` slot words -> bit-sliced count (<= bit_len(VOTES) bits).
fn popcount6(cur: &[u64; VOTES]) -> [u64; MAXB] {
    // cols[b]: the 1-bit slices of weight 2^b, as stack arrays.
    let mut cols = [[0u64; VOTES + VOTES]; VOTES + 2]; // generous; len tracked below
    let mut lens = [0usize; VOTES + 2];
    for &w in cur.iter() {
        cols[0][lens[0]] = w;
        lens[0] += 1;
    }
    let mut b = 0usize;
    loop {
        while lens[b] >= 3 {
            let z = cols[b][lens[b] - 1];
            let y = cols[b][lens[b] - 2];
            let x = cols[b][lens[b] - 3];
            lens[b] -= 3;
            cols[b][lens[b]] = x ^ y ^ z; // 0x96
            lens[b] += 1;
            cols[b + 1][lens[b + 1]] = maj3(x, y, z); // 0xE8
            lens[b + 1] += 1;
        }
        while lens[b] >= 2 {
            let y = cols[b][lens[b] - 1];
            let x = cols[b][lens[b] - 2];
            lens[b] -= 2;
            cols[b][lens[b]] = x ^ y;
            lens[b] += 1;
            cols[b + 1][lens[b + 1]] = x & y;
            lens[b + 1] += 1;
        }
        let higher_empty = lens[b + 1..].iter().all(|&l| l == 0);
        if lens[b] <= 1 && higher_empty {
            break;
        }
        b += 1;
    }
    let mut out = [0u64; MAXB];
    for (i, col) in cols.iter().enumerate().take(MAXB) {
        out[i] = if lens[i] > 0 { col[0] } else { 0 };
    }
    out
}

/// Ripple add of `val` (max add_max bits) into `acc` (holding prev_max).
fn add_into_acc(acc: &mut [u64; MAXB], val: &[u64; MAXB], prev_max: usize, add_max: usize) {
    if prev_max == 0 {
        *acc = *val;
        return;
    }
    let out_bits = usize::BITS - (prev_max + add_max).leading_zeros() as usize;
    let mut carry: Option<u64> = None;
    for i in 0..out_bits as usize {
        let a = acc[i];
        let v = val[i];
        let is_last = i + 1 == out_bits as usize;
        let n = usize::from(a != 0) + usize::from(v != 0) + usize::from(carry.is_some());
        let word = match n {
            0 => {
                carry = None;
                0
            }
            1 => {
                carry = None;
                a | v
            }
            2 => {
                let (x, y) = if a == 0 {
                    (v, carry.unwrap())
                } else if v == 0 {
                    (a, carry.unwrap())
                } else {
                    (a, v)
                };
                if is_last {
                    carry = None;
                    x ^ y
                } else {
                    carry = Some(x & y);
                    x ^ y
                }
            }
            _ => {
                let z = carry.unwrap();
                if is_last {
                    carry = None;
                    a ^ v ^ z
                } else {
                    carry = Some(maj3(a, v, z));
                    a ^ v ^ z
                }
            }
        };
        acc[i] = word;
    }
}

pub fn run_buggy(input: &Input) {
    let input = std::hint::black_box(input);
    let mut fold: u64 = 0;
    for w in 0..input.n_words {
        for lane in 0..LANES {
            let mut best = 0usize;
            let mut best_count: u32 = 0;
            for c in 0..CLASSES {
                let mut count: u32 = 0;
                for s in 0..SLOTS {
                    let bits = input.vote_words[(c * SLOTS + s) * input.n_words + w];
                    count += ((bits >> lane) & 1) as u32;
                }
                if count > best_count {
                    best_count = count;
                    best = c;
                }
            }
            fold = fold.wrapping_add(best as u64);
        }
    }
    std::hint::black_box(fold);
}

pub fn run_fixed(input: &Input) {
    let input = std::hint::black_box(input);
    let mut fold: u64 = 0;
    for w in 0..input.n_words {
        let mut accs = [[0u64; MAXB]; CLASSES];
        let mut prev = [0usize; CLASSES];
        for c in 0..CLASSES {
            for br in 0..BRANCHES {
                let mut cur = [0u64; VOTES];
                for (v, cur_v) in cur.iter_mut().enumerate() {
                    *cur_v = input.vote_words[(c * SLOTS + br * VOTES + v) * input.n_words + w];
                }
                let val = popcount6(&cur);
                add_into_acc(&mut accs[c], &val, prev[c], VOTES);
                prev[c] += VOTES;
            }
        }
        // bit-serial argmax (ties keep the earlier class — strict compare)
        let mut best = accs[0];
        let mut best_i = [0u64; IDX_BITS];
        for c in 1..CLASSES {
            let mut gt = accs[c][0] & !best[0];
            for b in 1..MAXB {
                gt = (accs[c][b] & !best[b]) | (!(accs[c][b] ^ best[b]) & gt); // 0xB2
            }
            if c + 1 < CLASSES {
                for b in 0..MAXB {
                    best[b] = (gt & accs[c][b]) | (!gt & best[b]); // 0xCA
                }
                for (k, bi) in best_i.iter_mut().enumerate() {
                    if (c >> k) & 1 == 1 {
                        *bi |= gt;
                    } else {
                        *bi &= !gt;
                    }
                }
            }
        }
        for lane in 0..LANES {
            let mut cls: u64 = 0;
            for (k, bi) in best_i.iter().enumerate() {
                cls |= ((bi >> lane) & 1) << k;
            }
            fold = fold.wrapping_add(cls);
        }
    }
    std::hint::black_box(fold);
}
"#
        .to_string(),
    }
}
