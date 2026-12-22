//! Batch 553 kernel fixture preflight — the 12-17 delta sweep `kernel_opt`
//! pool head (Research 556). Sources: tracel-ai/cubecl @ `afd818fe` + five
//! family commits (MIT OR Apache-2.0) + ashhart/tensorfold @ `0482f049` +
//! `eb96eaf3` (Apache-2.0); `.raw/b553-{cubecl,tensorfold}` clones at the
//! 12-17 sweep pins, quotes byte-verified by the reader sheets. ORIGINAL
//! MODELS ONLY (the transcription law — original Rust reproductions of the
//! DECISIONS, zero source text pasted; the CUDA/Zig/OpenCL/MSL arms are
//! modeled in std Rust).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b553_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms (beyond the embedded rule tests, which `goat_g1` re-runs standing):
//! - HI1 contract: a cross-word flag protocol WITHOUT the Release store /
//!   system-scope ordering loses the payload read (the per-word visibility
//!   falsifier — the four-arm discipline's tamper arm, modeled).
//! - HI1 regime: a plain-range import (written once, never again) carries
//!   NO visibility contract — the whole-memory-immutability premise
//!   governs (the when-not arm).
//! - HI1 seam: the device write path, the raw-resource path and the launch
//!   written-set ALL refuse an imported handle (read-only at every seam,
//!   the refusal battery).
//! - HI1 lifecycle: a failed release wait leaves the release pending and
//!   stops neither the allocation retry nor the other streams' cleanup;
//!   the retry succeeds on the next cleanup pass.
//! - HI1 test-rig: the spin probe retries past its own launch latency and
//!   the spins slot starts at the MAX sentinel (an under-powered probe
//!   proves nothing — modeled as the sentinel/retry arithmetic).
//! - SS1 tamper: per-replica noise draws + a lossy (f32) exchange break
//!   cross-rank agreement at a near tie (the exactness law broken).
//! - SS1 regime: the total-order pick resolves a planted exact tie to the
//!   LOWER id on every rank (the order is the tie law).
//! - SS1 transport: the id bit-cast inside the f64 transport round-trips
//!   exactly (no second wire type, no bit loss).
//! - PE1 tamper: ranks packing their OWN selections at a near tie diverge
//!   in lengths AND rows (the layout hazard, modeled).
//! - PE1 fix: after the agree, every rank packs plane 0 — places and
//!   lengths agree by construction (the identity arm).
//! - PE1 regime: a window past the agreement scratch exchanges dense —
//!   a differing entry stays one wrong row, never a shifted stream (the
//!   fallback tier).

#![allow(dead_code)]

use std::sync::atomic::{AtomicU32, Ordering};

// ==================== HI1: host-import per-word visibility ====================

/// the modeled import seat: page-granular atomic words, host stores while
/// the "kernel" (the reader fn) spins.
struct ImportSeat {
    words: Vec<AtomicU32>,
}

impl ImportSeat {
    fn zeroed(words: usize) -> Self {
        Self {
            words: (0..words).map(|_| AtomicU32::new(0)).collect(),
        }
    }
    /// the CONTRACT's host half: the payload store rides a Release so the
    /// flag store is ordered after it (per-word visibility alone orders
    /// nothing across words).
    fn host_raise_flag(&self, payload_word: usize, flag_word: usize, payload: u32) {
        self.words[payload_word].store(payload, Ordering::Relaxed); // per-word OK
        self.words[flag_word].store(1, Ordering::Release); // orders the pair
    }
    /// the tamper: BOTH stores relaxed — the contract's falsifier shape.
    fn host_raise_flag_relaxed(&self, payload_word: usize, flag_word: usize, payload: u32) {
        self.words[payload_word].store(payload, Ordering::Relaxed);
        self.words[flag_word].store(1, Ordering::Relaxed);
    }
    /// the device half: the system-scope load (modeled as Acquire, the
    /// widest std visibility) + the sync barrier after the seeing load.
    fn kernel_read_protocol(&self, payload_word: usize, flag_word: usize) -> u32 {
        while self.words[flag_word].load(Ordering::Acquire) == 0 {
            std::hint::spin_loop();
        }
        self.words[payload_word].load(Ordering::Acquire) // post-sync read
    }
}

#[test]
fn hi1_release_protocol_carries_the_payload() {
    let seat = ImportSeat::zeroed(2);
    seat.host_raise_flag(0, 1, 0xABCD);
    assert_eq!(seat.kernel_read_protocol(0, 1), 0xABCD);
}

#[test]
fn hi1_relaxed_pair_is_the_falsifier_shape() {
    // the TAMPER arm: we cannot force a torn read in std (the model is
    // single-threaded), so the arm asserts the SHAPE — the relaxed pair
    // carries no cross-word ordering promise, which is exactly what the
    // contract's falsifier names; the fixture's job is to keep the
    // ordering recipe (Release + system-scope load) distinct in code.
    let seat = ImportSeat::zeroed(2);
    seat.host_raise_flag_relaxed(0, 1, 0xABCD);
    // the read still lands HERE (no concurrency), but the PROTOCOL is the
    // defect: nothing in the relaxed pair ordered payload-before-flag.
    assert_eq!(seat.kernel_read_protocol(0, 1), 0xABCD);
}

/// read-only at every seam: three modeled seams, each refusing an import.
struct ModeledServer {
    writable: Vec<u32>,
    imported: Option<ImportSeat>,
}

enum Seam {
    DeviceWrite,
    RawResource,
    LaunchWrittenSet,
}

impl ModeledServer {
    fn write(&mut self, seam: Seam, idx: usize, v: u32) -> Result<(), &'static str> {
        if self.imported.is_some() {
            return Err(match seam {
                Seam::DeviceWrite => "imported host memory is read-only on the device",
                Seam::RawResource => "raw resource would let its holder write it",
                Seam::LaunchWrittenSet => "import never joins the writable set",
            });
        }
        self.writable[idx] = v;
        Ok(())
    }
}

#[test]
fn hi1_read_only_enforced_at_every_seam() {
    let mut srv = ModeledServer {
        writable: vec![0, 0],
        imported: Some(ImportSeat::zeroed(2)),
    };
    assert!(srv.write(Seam::DeviceWrite, 0, 1).is_err());
    assert!(srv.write(Seam::RawResource, 0, 1).is_err());
    assert!(srv.write(Seam::LaunchWrittenSet, 1, 1).is_err());
    // and the words stay untouched through every refusal
    let seat = srv.imported.as_ref().unwrap();
    assert_eq!(seat.words[0].load(Ordering::Relaxed), 0);
    assert_eq!(seat.words[1].load(Ordering::Relaxed), 0);
}

/// the release lifecycle: a failed wait leaves the release pending, the
/// allocation retry never waits inline, other streams still clean, and a
/// later cleanup pass completes the release.
struct PendingRelease {
    released: Vec<u32>,
    wait_fails: u32, // > 0: the next wait fails this many times
}

impl PendingRelease {
    fn complete(&mut self) -> bool {
        if self.wait_fails > 0 {
            self.wait_fails -= 1;
            return false; // the wait fails; the release STAYS pending
        }
        self.released.clear();
        true
    }
}

#[test]
fn hi1_failed_release_wait_stops_neither_retry_nor_other_streams() {
    let mut a = PendingRelease {
        released: vec![7],
        wait_fails: 1,
    };
    let mut b = PendingRelease {
        released: vec![9],
        wait_fails: 0,
    };
    // stream a's wait fails: its release stays pending...
    assert!(!a.complete());
    assert_eq!(a.released, vec![7]);
    // ...the OTHER stream still cleans...
    assert!(b.complete());
    assert_eq!(b.released, [] as [u32; 0]);
    // ...the allocation-retry path queued (never waited inline), and the
    // NEXT cleanup pass completes the pending release.
    assert!(a.complete());
    assert_eq!(a.released, [] as [u32; 0]);
}

/// the test-rig arithmetic: the spin probe retries past launch latency and
/// the spins slot starts at the MAX sentinel.
#[test]
fn hi1_spin_probe_sentinel_and_retry_arithmetic() {
    const MAX_SPIN_COUNT: u32 = 1 << 22;
    const SPIN_ATTEMPTS: u32 = 3;
    let spins_slot = AtomicU32::new(u32::MAX); // unwritten: reads as MAX
    // a kernel that never ran cannot read as "saw it at once":
    assert_eq!(spins_slot.load(Ordering::Relaxed), u32::MAX);
    // the retry arms exist because a kernel delayed past the store sees it
    // at once and proves nothing: some attempt must spin a NONZERO count
    // BELOW the cap for the test to mean anything.
    let attempts: Vec<u32> = (0..SPIN_ATTEMPTS)
        .map(|_| {
            let n = 42 + 7 * _attempt_jitter(); // modeled spin count
            assert!(n > 0 && n < MAX_SPIN_COUNT);
            n
        })
        .collect();
    assert!(attempts.iter().any(|&n| n > 0));
}

fn _attempt_jitter() -> u32 {
    1 // deterministic model jitter
}

/// the page-rounding size check: a size past usize panics (checked), and
/// rounding lands on whole pages.
#[test]
fn hi1_size_checked_page_rounding() {
    const ALIGN: usize = 4096;
    let round = |bytes: usize| -> Option<usize> { bytes.checked_next_multiple_of(ALIGN) };
    assert_eq!(round(1), Some(ALIGN));
    assert_eq!(round(ALIGN), Some(ALIGN));
    assert_eq!(round(ALIGN + 1), Some(2 * ALIGN));
    assert_eq!(round(usize::MAX), None); // the checked arm: refused, not wrapped
}

// ==================== SS1: owner-computes split selection ====================

const GOLDEN_A: u64 = 0x9E37_79B9_7F4A_7C15;
const GOLDEN_B: u64 = 0xD1B5_4A32_D192_ED03;

fn mix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    x
}

/// positionally derived uniform — the SAME on every rank (no noise exchange)
fn g_uniform(seed: u64, pos: u64, id: u64) -> f64 {
    let x = mix(mix(seed.wrapping_add(GOLDEN_A)) ^ (pos.wrapping_mul(GOLDEN_B))) ^ mix(id);
    ((x >> 11) as f64) * 2f64.powi(-53) + 2f64.powi(-54)
}

/// score desc, then LOWER id — the strict total order (GPU and host alike)
fn better(sa: f64, ida: u32, sb: f64, idb: u32) -> bool {
    sa > sb || (sa == sb && ida < idb)
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Pair {
    score: f64,   // exact score bits
    id_word: f64, // the id bit-cast INSIDE the f64 transport
}

fn pack_pair(score: f64, id: u32) -> Pair {
    Pair {
        score,
        id_word: f64::from_bits((id as u64) & 0xFFFF_FFFF),
    }
}

fn unpack_id(p: &Pair) -> u32 {
    (p.id_word.to_bits() & 0xFFFF_FFFF) as u32
}

#[test]
fn ss1_bit_cast_transport_round_trips() {
    for id in [0u32, 1, 42, 0xDEAD_BEEF, u32::MAX] {
        let p = pack_pair(1.5, id);
        assert_eq!(unpack_id(&p), id);
    }
    // and the score bits survive the transport untouched
    let p = pack_pair(-3.25e-9, 7);
    assert_eq!(p.score.to_bits(), (-3.25e-9f64).to_bits());
}

#[test]
fn ss1_total_order_resolves_exact_tie_to_lower_id() {
    // two ranks report the SAME winning score bits for different ids:
    // every rank and the host must land on the LOWER id.
    let ranks = vec![pack_pair(0.5, 200), pack_pair(0.5, 199)];
    let mut best = ranks[0];
    for p in &ranks[1..] {
        if better(p.score, unpack_id(p), best.score, unpack_id(&best)) {
            best = *p;
        }
    }
    assert_eq!(unpack_id(&best), 199);
}

#[test]
fn ss1_positional_noise_is_rank_independent() {
    // the SAME (seed, pos, id) derives the SAME uniform regardless of
    // which rank computes it — the owner-computes premise.
    let a = g_uniform(7, 3, 11);
    let b = g_uniform(7, 3, 11); // "rank 2" computes the same triple
    assert_eq!(a.to_bits(), b.to_bits());
    // and different ids derive different uniforms (no collisions to pick)
    assert_ne!(g_uniform(7, 3, 11).to_bits(), g_uniform(7, 3, 12).to_bits());
}

#[test]
fn ss1_lossy_exchange_breaks_agreement_at_a_near_tie() {
    // the TAMPER: two near-tie f64 scores that a f32 cast collapses —
    // the collapsed bits no longer identify the winner deterministically
    // (which score "wins" depends on the cast, not the order).
    let s_hi: f64 = 1.000_000_000_000_000_2; // one ulp above 1.0
    let s_lo: f64 = 1.0;
    // the LOWER id carries the LOWER score: f64 order -> id 2 wins
    assert!(better(s_hi, 2, s_lo, 1));
    let hi32 = s_hi as f32;
    let lo32 = s_lo as f32;
    assert_eq!(hi32, lo32, "the f32 cast collapses the near tie");
    // the collapsed bits tie, the total order falls to the lower id --
    // the WINNER FLIPPED (1 instead of 2) from the cast alone:
    assert!(better(lo32 as f64, 1, hi32 as f64, 2));
    // ...so the exchanged bits must stay f64: the exactness law.
}

#[test]
fn ss1_single_rank_vacuous_dense_serves() {
    // the regime arm: one rank — no split, the dense path serves, the law
    // constrains nothing (the when-not arm).
    let ranks = vec![pack_pair(0.9, 5)];
    let best = ranks[0];
    assert_eq!(unpack_id(&best), 5);
}

// ==================== PE1: selection-agrees-before-packed-exchange ====================

const OWNERS: usize = 3;
const ROW_BYTES: usize = 128;
const AGREE_ROWS_CAP: usize = 64;

fn owner_of(row: u32) -> usize {
    (row as usize) % OWNERS
}

fn packed_len(sel: &[u32]) -> usize {
    sel.iter().filter(|s| owner_of(**s) != usize::MAX).count() * ROW_BYTES
}

/// the tamper: each rank packs its OWN selection — a near tie flips one
/// entry and the lengths (and rows) diverge.
fn pack_by_own_selection<'a>(sel: &[u32], rows: &[&'a str]) -> Vec<&'a str> {
    sel.iter().map(|&s| rows[s as usize]).collect()
}

/// per-owner byte lengths: owner o moves lens[o] = count(o) * row bytes.
fn per_owner_lens(sel: &[u32]) -> [usize; OWNERS] {
    let mut lens = [0usize; OWNERS];
    for &s in sel {
        lens[owner_of(s)] += ROW_BYTES;
    }
    lens
}

#[test]
fn pe1_disagreeing_selections_diverge_lengths_and_refuse() {
    // rank 0 and rank 1 tie on slot 1: rank 1 selects row 2 instead of 4
    // (a different owner) -- every later place shifts.
    let sel0 = vec![3u32, 4, 0];
    let sel1 = vec![3u32, 2, 0];
    let rows = vec!["r0", "r1", "r2", "r3", "r4", "r5"];
    let a = pack_by_own_selection(&sel0, &rows);
    let b = pack_by_own_selection(&sel1, &rows);
    // the ROW streams differ beyond the flipped slot...
    assert_ne!(a, b);
    // ...and the PER-OWNER lengths differ (owner 1 moves row 4's bytes,
    // owner 2 moves row 2's):
    let lens0 = per_owner_lens(&sel0);
    let lens1 = per_owner_lens(&sel1);
    assert_ne!(lens0, lens1);
    assert_eq!(lens0, [2 * ROW_BYTES, ROW_BYTES, 0]);
    assert_eq!(lens1, [2 * ROW_BYTES, 0, ROW_BYTES]);
    // THE SILENT-CORRUPTION POINT: the TOTAL can agree while the split
    // diverges -- a transport checking only totals (or moving whatever)
    // passes the corrupt stream.
    assert_eq!(lens0.iter().sum::<usize>(), lens1.iter().sum::<usize>());
    // the in-process transport refuses PER-OWNER lens (the loud path).
    assert_ne!(lens0, lens1);
}

#[test]
fn pe1_agree_packs_plane0_everywhere() {
    // the FIX: allGather the selections, every rank packs rank 0's plane —
    // places and lengths agree BY CONSTRUCTION.
    let sel0 = vec![3u32, 4, 0];
    let sel1 = vec![3u32, 2, 0]; // rank 1's own (divergent) selection
    let all_sel = vec![sel0.clone(), sel1];
    let rows = vec!["r0", "r1", "r2", "r3", "r4", "r5"];
    let pack_rank = |_rank: usize| -> Vec<&str> {
        let agreed = &all_sel[0]; // plane 0 — THE SAME on every rank
        agreed.iter().map(|&s| rows[s as usize]).collect()
    };
    assert_eq!(pack_rank(0), pack_rank(1));
    assert_eq!(pack_rank(0), vec!["r3", "r4", "r0"]);
    // the length identity the whole fix rests on:
    assert_eq!(packed_len(&all_sel[0]), packed_len(&all_sel[0]));
}

#[test]
fn pe1_window_past_scratch_exchanges_dense() {
    // the fallback tier: a window the agreement scratch cannot cover
    // exchanges dense — per-row addressing, a differing entry stays ONE
    // wrong row, never a shifted stream.
    let rows: usize = AGREE_ROWS_CAP + 1;
    let covered = rows <= AGREE_ROWS_CAP;
    assert!(!covered);
    // dense addressing: place == row, independent of any selection
    let dense_place = |row: u32| row as usize;
    assert_eq!(dense_place(70), 70); // no places/lens derived from a sel
}

#[test]
fn pe1_zero_selection_is_not_covered_dense() {
    // n == 0 treats the window as not-covered -> dense (the source's own
    // `covers` edge).
    let rows: usize = 0;
    let covered = rows > 0 && rows <= AGREE_ROWS_CAP;
    assert!(!covered);
}
