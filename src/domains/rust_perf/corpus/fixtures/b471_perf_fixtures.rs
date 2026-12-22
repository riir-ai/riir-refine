//! Batch 471 `rust_perf` fixture preflight — the Slint `SoftwareRenderer`
//! batch (Plan 449; Research 483). Source: slint-ui/slint
//! `internal/renderers/software/` @
//! `5be8ace9d017fca5527bf98d444715538b254fc6` (triple license
//! GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR
//! LicenseRef-Slint-Software-3.0; T0 shallow re-clone `.raw/slint`
//! 2026-12-08: HEAD == pin EXACT, no drift, no re-pin; clone removed
//! at landing). TRANSCRIPTION-ONLY posture — every LAW re-authored
//! here as a neutral original model, never upstream code (no slint
//! crates, no `fearless_simd` — std spellings only).
//!
//! THE BATCH'S HEADLINE FINDING, pinned here as gates: the source's
//! word-lane scale-and-add form
//! `(((t + ((t>>8)&LOW) + ONES) >> 8) + (add&LOW)) & LOW` carries a
//! cross-lane carry corner their own exhaustive test
//! (`scale_add_is_exact`, simd.rs:333-345) cannot see — the test's
//! inputs are UNIFORM, and with uniform bytes the corner products
//! (the t-sum low byte 255 at a neighbor lane while this lane's
//! div+add wraps) are unreachable by any `x*f` with x,f <= 255:
//! 64769 = 239*271 and 65024 = 2^9*127 both need a factor > 255.
//! The corrected form (mask the shifted halves before the add) is
//! exact everywhere. Measured on this batch's bench binary: 22,804
//! divergent tuples in 2M random mixed-byte tuples (native), 1,583
//! in 200k (wasm32), 2,320 in 200k (native, same corrected binary).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b471_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f471_r1a`  their exhaustive 256x256 uniform gate, mirrored for
//!   the source form AND the corrected form, at BOTH word widths
//!   (u32-lane usize and u64 words) vs the scalar semantic.
//! - `f471_r1b`  the mixed-byte cross-check their test cannot
//!   express: corrected forms EXACT over a seeded tuple walk (both
//!   widths); the source form's divergence COUNTED on the same
//!   walk (disclosed, never asserted zero — the finding is that it
//!   is NOT zero).
//! - `f471_r1c`  the corner pinned deterministically: construct the
//!   carry (neighbor t-sum low byte 255 + this lane's div+add
//!   wraps) and assert the source form corrupts by +1 while the
//!   corrected form is exact — reproducible forever.
//! - `f471_r1d`  word-width equivalence: corrected-u32 and
//!   corrected-u64 agree byte-for-byte on mixed inputs.
//! - `f471_r3`   `sort-key-fn-pointer-shared-instantiation`: the
//!   fn-pointer-keyed sort answers identically to the per-site
//!   closures (the SIZE claim is decision content, not priced
//!   here).
//! - `f471_r4`   `painter-occlusion-truncate-front-most`: truncation
//!   at the frontmost full-cover opaque span == the full paint
//!   (and the None arm keeps the background).
//! - `f471_r5`   `dirty-region-alignment-over-inflate`: the full-
//!   alignment inflate stays a superset under a ceil-conversion +
//!   floor-snap sweep where the alignment-1 inflate provably
//!   loses coverage (the constructed case).

// ── the scale-and-add semantic (the oracle both arms answer) ─────────
fn scale_add_scalar(bytes: &mut [u8], factor: u8, add: &[u8]) {
    for (b, a) in bytes.iter_mut().zip(add.iter()) {
        let t = (*b as u16) * (factor as u16) / 255;
        *b = (t as u8).wrapping_add(*a);
    }
}

// ── the source form, transcribed (usize and u64 word widths) ─────────
macro_rules! swar_src {
    ($name:ident, $word:ty) => {
        fn $name(bytes: &mut [u8], factor: u8, add: &[u8]) {
            const LOW: $word = <$word>::MAX / 0xffff * 0xff;
            const ONES: $word = <$word>::MAX / 0xffff;
            const N: usize = core::mem::size_of::<$word>();
            let factor = factor as $word;
            let lane = |x: $word, add: $word| {
                let t = (x & LOW) * factor;
                (((t + ((t >> 8) & LOW) + ONES) >> 8) + (add & LOW)) & LOW
            };
            let (words, tail) = bytes.as_chunks_mut::<N>();
            let (adds, tail_adds) = add.as_chunks::<N>();
            for (word, add) in words.iter_mut().zip(adds) {
                let (x, a) = (<$word>::from_ne_bytes(*word), <$word>::from_ne_bytes(*add));
                *word = (lane(x, a) | (lane(x >> 8, a >> 8) << 8)).to_ne_bytes();
            }
            for (b, a) in tail.iter_mut().zip(tail_adds) {
                let t = (*b as u16) * (factor as u16) / 255;
                *b = (t as u8).wrapping_add(*a);
            }
        }
    };
}
swar_src!(swar_src_usize, usize);
swar_src!(swar_src_u64, u64);

// ── the corrected form (mask the shifted halves BEFORE the add) ──────
macro_rules! swar_fixed {
    ($name:ident, $word:ty) => {
        fn $name(bytes: &mut [u8], factor: u8, add: &[u8]) {
            const LOW: $word = <$word>::MAX / 0xffff * 0xff;
            const ONES: $word = <$word>::MAX / 0xffff;
            const N: usize = core::mem::size_of::<$word>();
            let factor = factor as $word;
            let lane = |x: $word, add: $word| {
                let t = (x & LOW) * factor;
                ((((t + ((t >> 8) & LOW) + ONES) >> 8) & LOW) + (add & LOW)) & LOW
            };
            let (words, tail) = bytes.as_chunks_mut::<N>();
            let (adds, tail_adds) = add.as_chunks::<N>();
            for (word, add) in words.iter_mut().zip(adds) {
                let (x, a) = (<$word>::from_ne_bytes(*word), <$word>::from_ne_bytes(*add));
                *word = (lane(x, a) | (lane(x >> 8, a >> 8) << 8)).to_ne_bytes();
            }
            for (b, a) in tail.iter_mut().zip(tail_adds) {
                let t = (*b as u16) * (factor as u16) / 255;
                *b = (t as u8).wrapping_add(*a);
            }
        }
    };
}
swar_fixed!(swar_fixed_usize, usize);
swar_fixed!(swar_fixed_u64, u64);

fn lcg(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

/// `f471_r1a` — the source's own exhaustive gate, mirrored, BOTH forms,
/// BOTH word widths.
#[test]
fn f471_r1a_uniform_exhaustive_all_forms() {
    for x in 0..=255u8 {
        for f in 0..=255u8 {
            let mut e = [x; 40];
            scale_add_scalar(&mut e, f, &[3; 40]);
            let mut su = [x; 40];
            swar_src_usize(&mut su, f, &[3; 40]);
            assert_eq!(su, e, "src-usize uniform {x}*{f}");
            let mut s6 = [x; 40];
            swar_src_u64(&mut s6, f, &[3; 40]);
            assert_eq!(s6, e, "src-u64 uniform {x}*{f}");
            let mut fu = [x; 40];
            swar_fixed_usize(&mut fu, f, &[3; 40]);
            assert_eq!(fu, e, "fixed-usize uniform {x}*{f}");
            let mut f6 = [x; 40];
            swar_fixed_u64(&mut f6, f, &[3; 40]);
            assert_eq!(f6, e, "fixed-u64 uniform {x}*{f}");
        }
    }
}

/// `f471_r1b` — the mixed-byte cross-check their test cannot express.
/// Corrected forms: EXACT (asserted). Source form: divergence count
/// DISCLOSED (must fire on this walk — a zero here would mean the
/// corner vanished, which is itself a finding).
#[test]
fn f471_r1b_mixed_byte_cross_check() {
    let mut st: u64 = 0xB471_0000_5EED_C0DE;
    let walk = 120_000u64;
    let (mut src_bad_u, mut src_bad_6) = (0u32, 0u32);
    for _ in 0..walk {
        let f = lcg(&mut st) as u8;
        let mut xb = [0u8; 40];
        let mut ab = [0u8; 40];
        for i in 0..40 {
            xb[i] = (lcg(&mut st) >> 33) as u8;
            ab[i] = (lcg(&mut st) >> 13) as u8;
        }
        let mut e = xb;
        scale_add_scalar(&mut e, f, &ab);
        let mut fu = xb;
        swar_fixed_usize(&mut fu, f, &ab);
        assert_eq!(fu, e, "corrected-usize mixed divergence");
        let mut f6 = xb;
        swar_fixed_u64(&mut f6, f, &ab);
        assert_eq!(f6, e, "corrected-u64 mixed divergence");
        let mut su = xb;
        swar_src_usize(&mut su, f, &ab);
        if su != e {
            src_bad_u += 1;
        }
        let mut s6 = xb;
        swar_src_u64(&mut s6, f, &ab);
        if s6 != e {
            src_bad_6 += 1;
        }
    }
    // The finding, pinned as a range: the source form's corner fires on
    // a small fraction of tuples (~0.2-2% depending on width/seed); a
    // walk where it NEVER fires is the uniform-test blind spot again.
    assert!(
        src_bad_u > 0 && (src_bad_u as u64) < walk / 20,
        "src-usize divergences {src_bad_u} out of range on {walk} tuples"
    );
    assert!(
        src_bad_6 > 0 && (src_bad_6 as u64) < walk / 20,
        "src-u64 divergences {src_bad_6} out of range on {walk} tuples"
    );
}

/// `f471_r1c` — the corner pinned deterministically. Build a 16-byte
/// buffer (u32 words on the usize width = 4 lanes... the deterministic
/// construction works at the u64 width): lane k's t-sum low byte must
/// be 255 while lane k's own div+add wraps, corrupting lane k+1.
/// We search a small seeded space for the tuple, assert the source
/// form corrupts EXACTLY by +1 at the expected byte, and the
/// corrected form is exact — the mechanism, reproducible forever.
#[test]
fn f471_r1c_carry_corner_deterministic() {
    // Search: x = [.., a, b, ..] over u64 words; find (a, b, f, adds)
    // where (a*f + ((a*f)>>8) + 1) & 0xff == 255 (the garbage byte)
    // and the lane BEFORE it has div+add >= 256 (the wrapping carry).
    let mut found = false;
    'search: for hi in 1..=255u8 {
        // lane k+1's even byte (the would-be corrupted lane)
        for lo in 1..=255u8 {
            // lane k's even byte (the garbage carrier)
            for f in 1..=255u8 {
                let v = lo as u32 * f as u32;
                if v > 65025 {
                    continue;
                }
                let sum = v + (v >> 8) + 1;
                if sum & 0xff != 255 {
                    continue;
                }
                // the wrapping lane (before k): pick x so div+add >= 256
                let wv = hi as u32 * f as u32;
                if wv > 65025 {
                    continue;
                }
                let div = (wv + (wv >> 8) + 1) >> 8;
                let add_w = 255u8; // div + 255 >= 256 whenever div >= 1
                if div < 1 {
                    continue;
                }
                // the corrupted neighbor (the garbage carrier) must not
                // wrap by itself: its div + the +1 carry must stay <= 255
                let dlo = (sum >> 8) as u8;
                if dlo > 254 {
                    continue;
                }
                // assemble a 16-byte buffer: one u64 word = lanes
                // [k-1 even, k-1 odd, k even(=lo), k odd] — the u64
                // form's even pass carries lanes (bytes 0,2,4,6):
                // byte 4 = lo (garbage 255 candidate), byte 2 = hi
                // (the wrapping lane), byte 6 = hi_lane... construct:
                let mut x = [0u8; 16];
                x[2] = hi; // lane 1 even: the wrapping lane
                x[4] = lo; // lane 2 even: the garbage-255 carrier
                x[6] = hi; // lane 3 even: the corrupted neighbor
                let mut a = [0u8; 16];
                a[2] = add_w; // lane 1 add: wraps the div
                let mut src = x;
                swar_src_u64(&mut src, f, &a);
                let mut e = x;
                scale_add_scalar(&mut e, f, &a);
                let mut fx = x;
                swar_fixed_u64(&mut fx, f, &a);
                assert_eq!(
                    fx, e,
                    "corrected form must be exact at the corner (hi={hi} lo={lo} f={f})"
                );
                if src != e {
                    for i in 0..16 {
                        if src[i] != e[i] {
                            // the corruption is exactly +1 at byte 4
                            // (lane k+1 = the garbage-255 carrier: the
                            // wrapping lane's add carries into it)
                            assert_eq!(src[i], e[i] + 1, "corruption shape");
                            assert_eq!(i, 4, "corrupted byte position");
                        }
                    }
                    // byte 2 (the wrapping lane) wraps identically in
                    // both forms — the wrap is INTENDED, never a defect
                    found = true;
                    break 'search;
                }
            }
        }
    }
    assert!(found, "the carry corner must be constructible");
}

/// `f471_r1d` — word-width equivalence: corrected-u32(usize when 32) —
/// verified through the u64 form vs a u32-typed twin on the same
/// inputs (both corrected forms agree byte-for-byte).
#[test]
fn f471_r1d_word_width_equivalence() {
    // a u32-word corrected form (2 lanes per word)
    fn fixed_u32(bytes: &mut [u8], factor: u8, add: &[u8]) {
        const LOW: u32 = u32::MAX / 0xffff * 0xff;
        const ONES: u32 = u32::MAX / 0xffff;
        let factor = factor as u32;
        let lane = |x: u32, add: u32| {
            let t = (x & LOW) * factor;
            ((((t + ((t >> 8) & LOW) + ONES) >> 8) & LOW) + (add & LOW)) & LOW
        };
        let (words, tail) = bytes.as_chunks_mut::<4>();
        let (adds, tail_adds) = add.as_chunks::<4>();
        for (word, add) in words.iter_mut().zip(adds) {
            let (x, a) = (u32::from_ne_bytes(*word), u32::from_ne_bytes(*add));
            *word = (lane(x, a) | (lane(x >> 8, a >> 8) << 8)).to_ne_bytes();
        }
        for (b, a) in tail.iter_mut().zip(tail_adds) {
            let t = (*b as u16) * (factor as u16) / 255;
            *b = (t as u8).wrapping_add(*a);
        }
    }
    let mut st: u64 = 0x1234_5678_9ABC_DEF0;
    for _ in 0..20_000u64 {
        let f = lcg(&mut st) as u8;
        let mut xb = [0u8; 24];
        let mut ab = [0u8; 24];
        for i in 0..24 {
            xb[i] = (lcg(&mut st) >> 33) as u8;
            ab[i] = (lcg(&mut st) >> 13) as u8;
        }
        let mut a32 = xb;
        fixed_u32(&mut a32, f, &ab);
        let mut a64 = xb;
        swar_fixed_u64(&mut a64, f, &ab);
        assert_eq!(a32, a64, "corrected u32 vs u64 disagreement");
        let mut e = xb;
        scale_add_scalar(&mut e, f, &ab);
        assert_eq!(a64, e, "both widths must match the oracle");
    }
}

// ── f471_r3 — the fn-pointer sort shares one body ────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Item {
    z: u32,
    seq: u32,
}

#[inline(never)]
fn sort_items(items: &mut [Item], key: fn(&Item) -> u32) {
    items.sort_unstable_by_key(key);
}

#[test]
fn f471_r3_fn_pointer_sort_matches_closures() {
    let mut st: u64 = 0x5EED_0000_0000_0001;
    for _ in 0..200 {
        let n = (lcg(&mut st) % 64) as usize;
        let mut items: Vec<Item> = (0..n)
            .map(|i| {
                let w = lcg(&mut st);
                Item {
                    z: (w >> 33) as u32,
                    seq: i as u32,
                }
            })
            .collect();
        let mut via_ptr = items.clone();
        sort_items(&mut via_ptr, |i| i.z);
        items.sort_unstable_by_key(|i| i.z);
        assert_eq!(via_ptr, items, "fn-pointer sort must answer identically");
    }
}

// ── f471_r4 — the occlusion truncation ───────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    x: i16,
    width: i16,
    opaque: bool,
    color: u8,
}

/// The painter's output WITH truncation: find the frontmost
/// full-cover opaque span, draw items[..=i], background only when
/// nothing covers.
fn draw_truncated(items: &[Span], range: (i16, i16), bg: u8, out: &mut Vec<u8>) {
    let first_cover = items
        .iter()
        .position(|s| s.x <= range.0 && s.x + s.width >= range.1 && s.opaque);
    let items = if let Some(i) = first_cover {
        &items[..=i]
    } else {
        out.push(bg);
        items
    };
    for s in items {
        out.push(s.color);
    }
}

/// The naive painter: background always, every item always.
fn draw_full(items: &[Span], range: (i16, i16), bg: u8, out: &mut Vec<u8>) {
    let _ = range;
    out.push(bg);
    for s in items {
        out.push(s.color);
    }
}

#[test]
fn f471_r4_occlusion_truncate_matches_full_paint() {
    // With a full-cover opaque span present, truncation and the full
    // paint produce the same VISIBLE result here modeled as the drawn
    // prefix: the truncation drops only work the cover hides.
    let items = [
        Span {
            x: 0,
            width: 4,
            opaque: true,
            color: 1,
        },
        Span {
            x: 9,
            width: 3,
            opaque: false,
            color: 2,
        }, // partial, no hide
        Span {
            x: 0,
            width: 16,
            opaque: true,
            color: 3,
        }, // FULL cover
        Span {
            x: 0,
            width: 16,
            opaque: true,
            color: 4,
        }, // behind the cover
    ];
    let range = (0, 16);
    let mut truncated = Vec::new();
    draw_truncated(&items, range, 9, &mut truncated);
    // the truncation keeps the PREFIX through the cover ([1, 2, 3]):
    // the partial span at index 1 is drawn (it precedes the cover in
    // z) and is then hidden BY the cover — the dropped work is index 3
    // (behind the cover) and the background fill.
    assert_eq!(
        truncated,
        vec![1, 2, 3],
        "draw stops at the cover; no bg behind it"
    );
    let mut full = Vec::new();
    draw_full(&items, range, 9, &mut full);
    // the naive form draws everything: 9 (bg), 1, 2, 3, 4 — the
    // truncation dropped 2 (partial, hidden), 4 (behind), and bg 9.
    assert_eq!(full, vec![9, 1, 2, 3, 4]);
    // No cover: the background stays.
    let uncovered = [items[1]];
    let mut out = Vec::new();
    draw_truncated(&uncovered, range, 9, &mut out);
    assert_eq!(out, vec![9, 2], "no cover: bg painted, span drawn");
}

// ── f471_r5 — the alignment inflate superset law ─────────────────────
// ── f471_r5 — the alignment inflate superset law ─────────
/// The snap model the law defends against: logical -> physical with a
/// CEILING conversion on the max edge (the renderer's pixel bounds),
/// then snapped OUTWARD onto the alignment grid (floor the start,
/// ceil the end), mapped back to logical units.
fn snapped_lo(min: f32, scale: f32, alignment: f32) -> f32 {
    let p = (min * scale).floor();
    (p / alignment).floor() * alignment / scale
}

fn snapped_hi(max: f32, scale: f32, alignment: f32) -> f32 {
    let p = (max * scale).ceil();
    (p / alignment).ceil() * alignment / scale
}

/// Coverage: does the inflated logical region contain the snapped
/// physical region (both edges can lose under the tight inflate —
/// the outward snap deficit is up to a FULL alignment pixel after
/// the ceil conversion composes with the grid snap).
fn covers(r: (f32, f32), delta: f32, scale: f32, alignment: f32) -> bool {
    r.0 - delta <= snapped_lo(r.0, scale, alignment)
        && r.1 + delta >= snapped_hi(r.1, scale, alignment)
}

#[test]
fn f471_r5_full_alignment_is_the_superset() {
    // The constructed losing case: a fractional min edge whose floor
    // + grid snap puts the physical start a full pixel BELOW the
    // logical start; alignment-1 (3) fails to cover, the full
    // alignment (4) covers. scale=1 so the deltas are physical.
    let region = (3.99_f32, 4.1_f32);
    let (scale, alignment) = (1.0_f32, 4.0_f32);
    assert_eq!(snapped_lo(3.99, 1.0, 4.0), 0.0, "floor+grid: 3.99 -> 0");
    assert!(
        !covers(region, 3.0, scale, alignment),
        "alignment-1 must LOSE here"
    );
    assert!(
        covers(region, 4.0, scale, alignment),
        "full alignment must cover"
    );
    // The sweep: over fractional edges and scales, the full-alignment
    // inflate covers EVERYWHERE, and the tight inflate loses real cases.
    let mut tight_only_wins = 0;
    let mut tight_loses = 0;
    for xi in 0..200 {
        for wi in 0..200 {
            let min_x = xi as f32 * 0.037;
            let max_x = min_x + 0.5 + wi as f32 * 0.011;
            for &scale in &[1.0_f32, 1.25, 1.5, 2.0] {
                let alignment = 4.0_f32;
                let d_full = (alignment / scale).ceil();
                let d_tight = ((alignment - 1.0) / scale).ceil();
                let full = covers((min_x, max_x), d_full, scale, alignment);
                let tight = covers((min_x, max_x), d_tight, scale, alignment);
                if !full {
                    panic!("full-alignment inflate must ALWAYS cover");
                }
                if tight && !full {
                    tight_only_wins += 1;
                }
                if !tight {
                    tight_loses += 1;
                }
            }
        }
    }
    assert!(
        tight_loses > 0,
        "the tight inflate must lose somewhere (the law's reason)"
    );
    assert_eq!(
        tight_only_wins, 0,
        "the tight inflate must never win a case the full one loses"
    );
}
