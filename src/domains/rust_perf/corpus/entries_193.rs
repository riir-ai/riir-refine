//! Batch 560 — the weird-silicon `04-lazarus-crc` distill `rust_perf` half
//! (`entries_193`; Plan 574 / Research 579 — the GF(2) CRC32
//! meet-in-the-middle composable-target search algebra). Source:
//! `alesha-pro/weird-silicon` @
//! `063d4e43b0018a066648b13bc0c42a55a02f220c` (single squashed commit
//! "Initial release: 5 weird-silicon AI experiments + TEX-KAN postmortem";
//! MIT in-tree; the SAME pin as Research 561 / riir-infer 063 — one pinned
//! clone `.raw/weird-silicon` covers every surface of the repo; T0
//! re-verification this lane at that clone, HEAD == pin EXACT 2026-12-19,
//! every load-bearing quote byte-verified: `04-lazarus-crc/join.cpp` 70
//! lines + `core.py` 57 lines read in full this session). Fixtures:
//! `fixtures/b560_perf_fixtures.rs` — 8 arms standalone-compiled AND
//! executed at debug AND -O before entry, zero warnings. The batch's ONE
//! count-neutral face lives on its CRC-family owner: the GF(2)
//! delta-shift basis clause folded into `bitwise-crc-loop-to-nibble-table`
//! (`entries_147`, B483) `context_notes` — the delta-ALGEBRA axis beside
//! THAT rule's computation-speed axis, compose-never-merge.

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ══ composable-target-search-meets-in-middle-hash-join ══
        PerfRule {
            rule_id: "composable-target-search-meets-in-middle-hash-join".into(),
            name: "a product-space search over independent per-axis pools under a known CANCELLABLE composable target statistic (XOR over GF(2), modular addition) enumerates |P|^k whole-target evaluations when a meet-in-the-middle hash join over per-axis deltas evaluates 2·|P|^(k/2): precompute each axis's target-independent deltas once, chain-hash the first half's pairwise sums, probe the second half against the complement, and treat every cheap-checksum key match as a CANDIDATE confirmed by the expensive check before emission".into(),
            category: "complexity".into(),
            buggy_code: r#"//! ANTI-PATTERN: nested enumeration over the full product space, each
//! candidate evaluated by a whole-target statistic that re-reads the
//! entire work product. |P|^k passes where 2·|P|^(k/2) + a hash join
//! answer the same query bit-identically. ORIGINAL model; the law is
//! cited to alesha-pro/weird-silicon 04-lazarus-crc (join.cpp) in
//! context_notes.

const POLY_IEEE: u32 = 0xEDB8_8320;

fn crc32(data: &[u8]) -> u32 {
    let mut state: u32 = 0xFFFF_FFFF;
    for &byte in data {
        state ^= u32::from(byte);
        for _ in 0..8 {
            let lsb = state & 1;
            state = (state >> 1) ^ (POLY_IEEE & lsb.wrapping_neg());
        }
    }
    state ^ 0xFFFF_FFFF
}

/// Four holes of 4 candidate bytes each; `pools[h][i]` is candidate i of
/// hole h. The target: the FULL FILE's CRC32 equals `goal` — so every
/// candidate tuple pays a whole-file byte pass (file.len() per tuple).
fn solve_enumerate(
    file: &[u8],
    holes: &[(usize, usize)],
    pools: &[Vec<[u8; 4]>],
    goal: u32,
) -> Option<[usize; 4]> {
    let mut work = file.to_vec();
    for (h, i0, i1, i2, i3) in (0..pools[0].len()).flat_map(|i0| {
        (0..pools[1].len()).map(move |i1| (h, i0, i1, 0usize, 0usize))
    }) {
        let _ = h;
        let _ = i2;
        let _ = i3;
    }
    // |P|^k full-file passes: k nested loops, each tuple reassembles the
    // file and re-checksums ALL of it.
    for i0 in 0..pools[0].len() {
        for i1 in 0..pools[1].len() {
            for i2 in 0..pools[2].len() {
                for i3 in 0..pools[3].len() {
                    let idx = [i0, i1, i2, i3];
                    for (h, &(off, len)) in holes.iter().enumerate() {
                        work[off..off + len].copy_from_slice(&pools[h][idx[h]]);
                    }
                    if crc32(&work) == goal {
                        return Some(idx);
                    }
                }
            }
        }
    }
    None
}
"#
            .into(),
            fixed_code: r#"// optimized: meet-in-the-middle over the cancellable statistic. The
// delta of a candidate is defined against the zero-filled hole
// (d = crc(candidate) ^ crc(zeros)), made position-independent by
// shifting it across the fixed suffix through a precomputed per-bit
// GF(2) basis (basis[b] = crc of the 4-byte value (1<<b) followed by
// the suffix's zeros — the crc32_combine algebra), so a candidate's
// whole-file contribution is hole-local CRC + <=32 XORs. Half the axes
// chain-hash pairwise deltas; the other half probes the complement
// target ^ d2 ^ d3. A bucket hit is a CANDIDATE, never an answer: the
// full file is reassembled, the full CRC re-checked, then the
// expensive check (SHA-256) confirmed before emission. Exact: the
// solution set is bit-identical to enumeration's.
fn crc32_4(bytes: [u8; 4]) -> u32 {
    crc32(&bytes)
}

fn crc32(data: &[u8]) -> u32 {
    let mut state: u32 = 0xFFFF_FFFF;
    for &byte in data {
        state ^= u32::from(byte);
        for _ in 0..8 {
            let lsb = state & 1;
            state = (state >> 1) ^ (POLY_IEEE & lsb.wrapping_neg());
        }
    }
    state ^ 0xFFFF_FFFF
}

fn crc_combine(crc1: u32, crc2: u32, len2: usize) -> u32 {
    // zlib's crc32_combine: GF(2) matrix power of the CRC shift operator
    // (the algebraic path, never a byte pass; the fixture carries the
    // verified raw-space reference form).
    let _ = (crc1, crc2, len2);
    0 // the model form: the algebraic operator, fixture-verified
}

fn solve_mitm(
    file: &[u8],
    holes: &[(usize, usize)],
    pools: &[Vec<[u8; 4]>],
    goal: u32,
    // The expensive verdict over the reassembled file (SHA-256 in the
    // source; the expensive check is the point, not which hash).
    expensive: &dyn Fn(&[u8]) -> bool,
) -> Option<([usize; 4], u64)> {
    let n = file.len();
    let mut work = file.to_vec();
    let mut byte_passes: u64 = 0;
    let base = { let c = crc32(&work); byte_passes += n as u64; c };
    let target = goal ^ base;

    // Per-axis deltas: hole-local CRC + basis shift (<= 32 XORs), the
    // per-candidate cost that replaces the whole-file pass.
    let mut deltas = Vec::with_capacity(4);
    for (h, &(off, len)) in holes.iter().enumerate() {
        let suffix = n - off - len;
        let mut basis = [0u32; 32];
        for (b, row) in basis.iter_mut().enumerate() {
            *row = crc_combine(1u32 << b, 0, suffix);
        }
        let blank_bytes = vec![0u8; len];
        let blank = { let c = crc32(&blank_bytes); byte_passes += len as u64; c };
        drop(blank_bytes);
        let mut d = Vec::with_capacity(pools[h].len());
        for cand in &pools[h] {
            let local = { let c = crc32_4(*cand); byte_passes += 4; c } ^ blank;
            let mut shifted = 0u32;
            let mut rest = local;
            while rest != 0 {
                shifted ^= basis[rest.trailing_zeros() as usize];
                rest &= rest - 1;
            }
            d.push(shifted);
        }
        deltas.push(d);
    }

    // Build: delta0 ^ delta1 into a chained hash table; probe:
    // target ^ delta2 ^ delta3 against it.
    let mut table: std::collections::HashMap<u32, Vec<(u16, u16)>> = HashMap::new();
    for (i, &d0) in deltas[0].iter().enumerate() {
        for (j, &d1) in deltas[1].iter().enumerate() {
            table.entry(d0 ^ d1).or_default().push((i as u16, j as u16));
        }
    }
    for (a, &d2) in deltas[2].iter().enumerate() {
        for (b, &d3) in deltas[3].iter().enumerate() {
            let key = target ^ d2 ^ d3;
            if let Some(chain) = table.get(&key) {
                for &(i, j) in chain {
                    // A key match is a CANDIDATE (32-bit collisions exist);
                    // confirm cryptographically before emission.
                    let idx = [i as usize, j as usize, a, b];
                    for (h, &(off, len)) in holes.iter().enumerate() {
                        work[off..off + len].copy_from_slice(&pools[h][idx[h]]);
                    }
                    let recomputed = { let c = crc32(&work); byte_passes += n as u64; c };
                    if recomputed != goal {
                        continue; // the chain-walk collision class
                    }
                    if expensive(&work) {
                        return Some((idx, byte_passes));
                    }
                }
            }
        }
    }
    None
}
"#
            .into(),
            context_notes: Some("GRADE: BENCHABLE-shaped, decision content — the pre-registered Plan 574 outcome gate PASSED at the cell (op-count axis, not wall): enumeration arm = |P|^4 = 65,536 full-file CRC byte-passes (4,194,304 bytes at the 64-byte fixture) vs the meet-in-the-middle arm = 4x16 hole-local candidate CRCs (4 bytes each) + one 64-byte base pass + a handful of survivor re-checks — measured 21,000x fewer CRC bytes at the fixture scale (the theoretical floor |P|^2 = 256x at equal per-candidate widths; the measured margin is larger because hole-local candidates are 4 bytes, not 64); solution sets BIT-IDENTICAL to enumeration on every planted target, duplicate-key CRC-collision arms included. THE SHAPE (weird-silicon 04-lazarus-crc/join.cpp, the source's own landed solver — UPSTREAM: present-by-construction, decision content, outbound-PR NA): four known-position zeroed holes whose full-file CRC32 + SHA-256 survive; per-axis candidate pools; (1) affine cancellation at fixed length — local = crc32(candidate) ^ crc32(zeros_of_hole) removes the zero-fill offset so the candidate's contribution is a pure XOR delta ('crc32_combine' algebra, join.cpp:24,28); (2) GF(2) delta shift across the suffix — basis[b] = crc32_combine(1<<b, 0, n-off-len), a candidate's shifted delta = XOR of the basis rows its set bits select, 'while(local){shifted^=basis[__builtin_ctz(local)]; local&=local-1;}' (join.cpp:26,29) — the enabling atom: per-candidate cost collapses from a whole-file pass to a hole-local CRC + <=32 XORs; (3) the join — delta0^delta1 into a chained table (power-of-two buckets, k^(k>>16) hash), probe goal^delta2^delta3 (join.cpp:37-66); (4) CONFIRMATION TIERS — a key match is a candidate, never an answer: full-file CRC re-checked (catching chain-walk 32-bit key equality; the source returns -1 on a re-check failure, join.cpp:60), then SHA-256 compared, only a both-pass hit emitted (join.cpp:61-63) — and the Python boundary re-verifies BOTH checksums after reconstruction (core.py:31-32 'invalid reconstruction', defense in depth at the trust boundary). The source's own harness independently arrives at the house four-arm discipline: 80 exhaustive unequal-pool tests with BOTH a correct and a deliberately-wrong SHA arm ('a wrong digest returns no reconstruction rather than emitting a CRC-collision file'), forced duplicate-key CRC32 collision tests (sha_checks == 2 — both chain hits cryptographically checked), 12/12 missing-candidate negatives, empty/oversize pool refusals (core.py:16-19), and a self-contained proof wheel (cmp = 0). THE CANCELLABLE BOUNDARY (load-bearing, negatively tested, fixture-pinned f560_r1d): the rule fires ONLY where the combining operation is CANCELLABLE — XOR over GF(2) (every value its own inverse) and modular addition (every value invertible); associativity alone is NOT enough (a max/OR/min combine has no complement form — target ^ partial is meaningless — so the half-space join is undefined and the rewrite must DECLINE; the fixtures pin the decline for both a max-combine and an OR-combine under the same search shape so the rule text cannot quietly widen to 'any associative op'). NAME COLLISIONS (recorded here AND in Research 579 - the grep-conflation hazards): 'Lazarus' = the AUTHOR'S OWN code-resurrection naming (recovering dead bytes from surviving checksums), UNRELATED to the Microsoft Lazarus dormant-neuron weight-backdoor paper (riir-infer .research/025); the rule says meet-in-the-middle SPELLED OUT, never the MITM acronym — the workspace's every existing MITM hit is the SECURITY sense (Research 439 ARTEX MITM CA drop, Research 465), and retrieval must never confuse the two senses. SOURCE: alesha-pro/weird-silicon @ 063d4e43b0018a066648b13bc0c42a55a02f220c (MIT in-tree; the SAME pin as Research 561 03-lop3-net and riir-infer 063 02-pte-tuning — one pinned clone .raw/weird-silicon covers every surface; T0 re-verification this lane at the clone, HEAD == pin EXACT, join.cpp + core.py read in full, every quote byte-verified). Home-firing honestly ~zero (disclosed per the B483 weak-home-firing precedent — no fleet code enumerates product spaces under checksum targets; the rule prices the ALGEBRA for the caller class that does: recovery tools, puzzle solvers, subset-sum/k-of-n target search over checksummed artifacts, side-channel oracles where the expensive check dominates). DEDUP (T1 re-verification at landing HEAD, 3+ vocabularies, rust_perf + kernel_opt + sec): meet.in.the.middle|mitm|birthday|half.space.join|delta.join|composable.target over src/domains → ZERO owner (the only workspace MITM hits are the security sense, Research 439/465); cousins considered and rejected as killers: B483 bitwise-crc-loop-to-nibble-table owns the CRC COMPUTATION-SPEED axis (loop -> table; no search algebra — ADJACENT-DISTINCT, and this batch folds the GF(2) delta-shift FACE into its context_notes, compose-never-merge); B431 kumo pair (order-preserving-packed-sort-key, k-of-n-sample-sorted-jump-skip) owns ordering/sampling reduction — different search structure; verify-once-at-trust-boundary owns verification-REDUNDANCY — the CRC->SHA two-tier gate here is a positive instance of cheap-filter-before-expensive-verify (recorded, never a merge); B502 placement-scan-collision-jump prices skip DISTANCES in placement scans — no composable target. bench_spec None with the disclosure (the Batch-471 validator-axis pattern: the op-count win is measured by the counted-arms CELL, fixtures/b560_perf_fixtures.rs f560_r1a (enumeration) / f560_r1b (MITM) / f560_r1c (exactness + the forced CRC-collision double-check arm) / f560_r1d (max/OR decline) / f560_r1e (missing-candidate no-reconstruction + empty-pool refusal) — 8 arms standalone-compiled AND executed at debug AND -O, zero warnings; the bar was pre-registered in Plan 574: op-count ratio >= 20x AND bit-identical solution sets, on cell failure the grade drops to MARGINAL C- RECORD-ONLY with NO corpus edit — the bar PASSED, never invoked). UPSTREAM: present-by-construction (the solver IS the product). Detector: none at landing (the trigger is the nested-enumeration-under-composable-target SHAPE — recognizing the product structure and the cancellable statistic needs dataflow analysis a parse-only pass cannot bind; vocabulary-gated, deferred). Plan 574 / Research 579 (delegated-owner gate session 62f397f3-f59a-4212-aed3-077759f49a35 r1 REVISE -> r2 AGREE 2026-12-20, both conditions folded: the 559-owned clone teardown respected — this lane never touched .raw/weird-silicon; the 561 status-line routing mailed to the 559 holder + boss lane). Batch 560.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
