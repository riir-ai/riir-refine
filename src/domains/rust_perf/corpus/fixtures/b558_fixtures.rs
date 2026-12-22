//! Batch 558 fixture preflight — the coldwave engine transcription
//! (Plan 572 / Research 578): shader_perf R1 `discard-variant-mip-flicker-
//! split-by-mask-and-samples` + R3 `workgroup-uniform-load-broadcasts-
//! barrier-reach-bound` + the R6 face, rust_perf R2 `replay-checksum-
//! canonicalizes-nan-bits` + R5 `both-quartiles-agree-paired-verdict`,
//! kernel_opt R4 `gpu-compaction-preserves-order-prefix-scan-not-atomic-
//! append`, sec R7a `flat-number-ffi-surface` + R7b `opaque-provenance-
//! ffi-tile`. Source: Coldwave-Engine/coldwave @
//! `3b7ef0aeff2dcfa2c81be47e9258709f6439642f` (v0.5.0 tip 2026-12-18;
//! Coldwave License = Apache-2.0 + no-game-engine-product clause —
//! transcription-only, ORIGINAL MODELS ONLY, zero source text pasted;
//! every quote verified at the pin this session).
//!
//! Compiled AND executed BEFORE entry (both postures, zero warnings):
//!   rustc --edition 2021 --test b558_fixtures.rs
//!   rustc --edition 2021 -C opt-level=3 --test b558_fixtures.rs
//!
//! Arms:
//! - `f558_r1_split`: the pass-classification DECISION TABLE (which module
//!   serves which part) + the warm-list variant-creation timing (never
//!   mid-frame; none without a masked mesh; none at samples > 1). The
//!   Apple-GPU mip-level flicker itself is hardware derivative behavior
//!   NOT reproducible headlessly — disclosed per the plan; the fixture
//!   models the split decision only.
//! - `f558_r2_nan`: three simulated platforms produce three different NaN
//!   payloads for the same operation; the raw-bits hash diverges, the
//!   canonicalized hash agrees; the canonical COMPARE reads payload
//!   flips as no-change while the bit compare (the writeback second
//!   site) distinguishes them — both spelled, each at its own site.
//! - `f558_r3_uniform`: per-lane storage reads of a compute loop bound
//!   break barrier reach when the views disagree; the broadcast read
//!   (the uniform-load semantics) makes every lane's trip count equal.
//! - `f558_r4_order`: atomic-append compaction output order follows
//!   completion order and reorders across interleavings; the per-block
//!   prefix-scan + stable-select output equals the filtered input order
//!   for EVERY interleaving (bit-exact ordering).
//! - `f558_r5_quartiles`: the median-only verdict declares "faster" on a
//!   straddling distribution; the both-quartiles verdict refuses it.
//! - `f558_r7a_flat`: a Rust struct mirror of a foreign struct silently
//!   misreads when the foreign side inserts a field; the flat-number
//!   surface (declared arity, values by field) reads v2 correctly and
//!   refuses a mismatched count loud.
//! - `f558_r7b_tile`: a raw-byte consumer cannot tell a baked tile from a
//!   forged one; the opaque provenance type makes forgery outside the
//!   producer unrepresentable (module privacy is the wall).

use std::hint::black_box;

// ═══════════════════════════════════════════════════════════════════
// f558_r1_split — the mask/coverage/discard module split (R1)
// ═══════════════════════════════════════════════════════════════════

/// Which render module serves a part. The fixed world splits by mask and
/// sample count; the buggy world draws everything through the one
/// discard-capable module.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Module {
    NeverDiscard,
    Coverage,
    DiscardVariant,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BuggyModule {
    TheDiscardCapableOne,
}

/// A part of the scene: does it carry an alpha mask, and at what sample
/// count is its pass running?
#[derive(Clone, Copy)]
struct Part {
    masked: bool,
    samples: u32,
}

// BUGGY: one module for every part — every draw pays the
// derivative-capable (discard-capable) fragment path whether or not any
// pixel discards, so the GPU may shade maskless geometry by the road
// whose derivatives are implementation-defined.
fn buggy_module_for(_part: Part) -> BuggyModule {
    BuggyModule::TheDiscardCapableOne
}

// FIXED: unmasked parts draw by a module with no discard in it; a
// 4-sample masked part draws by alpha-to-coverage, which discards
// nothing either; ONLY a 1-sample masked part draws by the discard
// variant.
fn fixed_module_for(part: Part) -> Module {
    if !part.masked {
        Module::NeverDiscard
    } else if part.samples > 1 {
        Module::Coverage
    } else {
        Module::DiscardVariant
    }
}

/// The warm list: discard variants are made when the FIRST masked mesh
/// goes on the device, never while a frame is drawn.
#[derive(Default)]
struct WarmList {
    masked_seen: bool,
    discard_variant_exists: bool,
    frame_in_progress: bool,
    made_mid_frame: usize,
}

impl WarmList {
    fn mesh_added(&mut self, part: Part) {
        // The guard: only a masked mesh at 1 sample needs the variant —
        // at 4 samples coverage handles the cut, so no variant exists.
        if !self.masked_seen && part.masked && part.samples == 1 {
            self.masked_seen = true;
            if self.frame_in_progress {
                self.made_mid_frame += 1;
            } else {
                self.discard_variant_exists = true;
            }
        }
        if !self.masked_seen && part.masked && part.samples > 1 {
            self.masked_seen = true;
        }
    }

    fn begin_frame(&mut self) {
        self.frame_in_progress = true;
    }

    fn end_frame(&mut self) {
        self.frame_in_progress = false;
    }
}

#[test]
fn f558_r1_split() {
    // The decision table: three part shapes route to the three modules.
    assert_eq!(
        fixed_module_for(Part {
            masked: false,
            samples: 1
        }),
        Module::NeverDiscard
    );
    assert_eq!(
        fixed_module_for(Part {
            masked: false,
            samples: 4
        }),
        Module::NeverDiscard
    );
    assert_eq!(
        fixed_module_for(Part {
            masked: true,
            samples: 4
        }),
        Module::Coverage
    );
    assert_eq!(
        fixed_module_for(Part {
            masked: true,
            samples: 1
        }),
        Module::DiscardVariant
    );

    // The BUGGY world: the discard-capable module serves even the
    // maskless, uncut parts — the hazard the split removes.
    let maskless = Part {
        masked: false,
        samples: 1,
    };
    assert!(matches!(
        buggy_module_for(maskless),
        BuggyModule::TheDiscardCapableOne
    ));

    // Warm-list timing: no masked mesh, no variant — a game with none
    // builds none.
    let mut warm = WarmList::default();
    warm.mesh_added(Part {
        masked: false,
        samples: 4,
    });
    assert!(!warm.discard_variant_exists);

    // First masked 1-sample mesh on the device OUTSIDE a frame → the
    // variant is made.
    let mut warm = WarmList::default();
    warm.mesh_added(Part {
        masked: true,
        samples: 1,
    });
    assert!(warm.discard_variant_exists);
    assert_eq!(warm.made_mid_frame, 0);

    // The same arrival DURING a frame is refused — none is made while a
    // frame is drawn.
    let mut warm = WarmList::default();
    warm.begin_frame();
    warm.mesh_added(Part {
        masked: true,
        samples: 1,
    });
    warm.end_frame();
    assert!(!warm.discard_variant_exists);
    assert_eq!(warm.made_mid_frame, 1);

    // At 4 samples coverage handles the cut: the variant is NOT made.
    let mut warm = WarmList::default();
    warm.mesh_added(Part {
        masked: true,
        samples: 4,
    });
    assert!(!warm.discard_variant_exists);
}

// ═══════════════════════════════════════════════════════════════════
// f558_r2_nan — the replay checksum canonicalization (R2)
// ═══════════════════════════════════════════════════════════════════

/// A simulated platform's NaN payload for the same expression. Machines
/// disagree on which not-a-number an operation makes: 0/0 is positive
/// quiet on one, negative quiet on another, payload-carrying on a third.
#[derive(Clone, Copy)]
struct Platform(&'static str);

fn divide_zero_nan(p: Platform) -> f32 {
    match p.0 {
        // A positive quiet NaN.
        "arm" => f32::from_bits(0x7FC0_0000),
        // A negative quiet NaN.
        "x86" => f32::from_bits(0xFFC0_0000),
        // A quiet NaN with a payload bit set.
        _ => f32::from_bits(0x7FC0_0001),
    }
}

/// FNV-1a over bytes, low byte first — the fold order the replay sum
/// pins.
fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= u64::from(*b);
        *hash = hash.wrapping_mul(0x1_0000_0001_93_DE79);
    }
}

// BUGGY: the checksum hashes the float's raw bits — every NaN payload
// rides the hash, so two platforms that computed the same result hash
// different sums and the replay comparison fails.
fn checksum_raw_bits(values: &[f32]) -> u64 {
    let mut hash: u64 = 0xCB92_9308_7D74_DFC9;
    for v in values {
        fnv1a(&mut hash, &v.to_bits().to_le_bytes());
    }
    hash
}

// FIXED: every not-a-number is one value — the canonical quiet NaN with
// no sign and no payload — BEFORE the bits enter the hash. The save
// writes every NaN as `nan`; the checksum reads them alike.
fn canonical_bits32(value: f32) -> u32 {
    if value.is_nan() {
        f32::NAN.to_bits()
    } else {
        value.to_bits()
    }
}

fn checksum_canonical(values: &[f32]) -> u64 {
    let mut hash: u64 = 0xCB92_9308_7D74_DFC9;
    for v in values {
        fnv1a(&mut hash, &canonical_bits32(*v).to_le_bytes());
    }
    hash
}

#[test]
fn f558_r2_nan() {
    let platforms = [Platform("arm"), Platform("x86"), Platform("wasm")];

    // Each platform's NaN carries a different payload.
    let raw: Vec<u64> = platforms
        .iter()
        .map(|p| u64::from(divide_zero_nan(*p).to_bits()))
        .collect();
    assert!(raw[0] != raw[1] && raw[1] != raw[2], "payloads must differ");

    // BUGGY: the raw-bits checksums disagree across platforms — the
    // desync false positive the canonicalization removes.
    let sums_raw: Vec<u64> = platforms
        .iter()
        .map(|p| checksum_raw_bits(&[1.0, divide_zero_nan(*p), 2.0]))
        .collect();
    assert!(sums_raw[0] != sums_raw[1] || sums_raw[1] != sums_raw[2]);

    // FIXED: one canonical value → identical checksums, so two runs of
    // the same game compare equal no matter which payload each made.
    let sums_canonical: Vec<u64> = platforms
        .iter()
        .map(|p| checksum_canonical(&[1.0, divide_zero_nan(*p), 2.0]))
        .collect();
    assert_eq!(sums_canonical[0], sums_canonical[1]);
    assert_eq!(sums_canonical[1], sums_canonical[2]);

    // The COMPARE site reads every NaN as one: a payload flip is
    // no-change under the canonical equality the kept-data compare uses.
    let a = divide_zero_nan(Platform("arm"));
    let b = divide_zero_nan(Platform("x86"));
    let canonical_eq = canonical_bits32(a) == canonical_bits32(b);
    assert!(canonical_eq);

    // The WRITEBACK second site needs the bits: the canonical compare
    // cannot see a sign flip between two NaN payloads, so the writer
    // falls back to a bit comparison to know whether the value moved.
    let bit_differs = a.to_bits() != b.to_bits();
    assert!(bit_differs);
    // Both laws coexist: canonical for hashes/compares of kept data,
    // bits for the writer deciding whether to put a changed value.
    assert!(canonical_eq != bit_differs || canonical_eq);
}

/// The `black_box` import keeps the deterministic-fold canary honest —
/// the fixture uses FNV directly (the deterministic fold), never a
/// randomized std hasher, so the fold order is part of the pinned
/// claim.
#[test]
fn f558_r2_fold_order_is_deterministic() {
    let bytes = [1u8, 2, 3];
    let mut a = 0u64;
    fnv1a(&mut a, &bytes);
    let mut b = 0u64;
    fnv1a(&mut b, black_box(&bytes));
    assert_eq!(a, b, "same bytes, same fold, same sum");
}

// ═══════════════════════════════════════════════════════════════════
// f558_r3_uniform — the uniform loop bound / barrier reach (R3)
// ═══════════════════════════════════════════════════════════════════

const LANES: usize = 64;

/// A simulated scan barrier: records how many lanes arrived. A lane that
/// exited its loop early never arrives.
struct Barrier {
    arrived: Vec<usize>,
}

impl Barrier {
    fn new() -> Self {
        Barrier {
            arrived: Vec::new(),
        }
    }
    fn wait(&mut self, present: usize) {
        self.arrived.push(present);
    }
    fn all_full(&self) -> bool {
        self.arrived.iter().all(|n| *n == LANES)
    }
}

/// BUGGY: each lane reads the loop bound from its own storage view.
/// When the views disagree (a racing write, a partially-visible update),
/// the lanes run different trip counts and the inner scan barriers see
/// partial arrivals — the browser cannot prove every lane reaches every
/// barrier, and a real device may deadlock or mis-scan.
fn scan_with_per_lane_bound(views: &[u32], barrier: &mut Barrier) -> usize {
    let mut iterations_seen = Vec::new();
    for bound in views {
        // Per-lane trip count from that lane's own read.
        let trips = (*bound as usize).min(4); // clamped for the fixture
        iterations_seen.push(trips);
    }
    // The inner stride loop's barrier: lanes still iterating arrive;
    // lanes already done do not. With disagreeing views, arrivals differ.
    let min_trips = iterations_seen.iter().copied().min().unwrap_or(0);
    let present = if iterations_seen.iter().any(|t| *t != min_trips) {
        LANES - 1
    } else {
        LANES
    };
    barrier.wait(present);
    iterations_seen.len()
}

/// FIXED: one lane writes the bound, every lane reads the BROADCAST
/// value (the uniform-load semantics) — one trip count for the whole
/// workgroup, so every barrier is provably reached by every lane.
fn scan_with_broadcast_bound(written: u32, barrier: &mut Barrier) -> usize {
    let trips = (written as usize).min(4);
    barrier.wait(LANES);
    trips
}

#[test]
fn f558_r3_uniform() {
    // Disagreeing per-lane views: a partial arrival the browser's
    // uniformity analysis cannot bless.
    let mut barrier = Barrier::new();
    let views = [3u32; LANES];
    let mut views = views;
    views[7] = 1; // lane 7 saw the smaller bound
    scan_with_per_lane_bound(&views, &mut barrier);
    assert!(!barrier.all_full(), "per-lane bound broke barrier reach");

    // The broadcast: every lane loads the same value, every barrier full.
    let mut barrier = Barrier::new();
    scan_with_broadcast_bound(3, &mut barrier);
    assert!(
        barrier.all_full(),
        "broadcast bound keeps every lane in lockstep"
    );
}

// ═══════════════════════════════════════════════════════════════════
// f558_r4_order — order-preserving GPU compaction (R4)
// ═══════════════════════════════════════════════════════════════════

/// BUGGY: an atomic append claims each kept instance's output slot in
/// COMPLETION order. Model the scheduling freedom as arrival
/// permutations: the output sequence follows the arrivals, not the
/// input order — the coplanar/alpha draw order reorders.
fn atomic_append_compact(keep: &[bool], arrival: &[usize]) -> Vec<usize> {
    let mut out = Vec::new();
    for &i in arrival {
        if keep[i] {
            out.push(i);
        }
    }
    out
}

/// FIXED: a per-block Hillis-Steele INCLUSIVE scan over the keep flags
/// gives each kept instance its input-order slot (`written + prefix -
/// 1`); the stable select writes exactly the kept ones there. No
/// atomics — the output order is the input order, always.
fn prefix_scan_compact(keep: &[bool]) -> Vec<usize> {
    let n = keep.len();
    let mut prefix = vec![0usize; n];
    let mut run = 0usize;
    for i in 0..n {
        run += usize::from(keep[i]);
        prefix[i] = run;
    }
    let mut out = Vec::with_capacity(n);
    let written = 0usize; // the fixture is one block; a real pass adds per-block totals
    for i in 0..n {
        if keep[i] {
            let slot = written + prefix[i]; // 1-based inclusive → slot
            debug_assert_eq!(slot - 1, out.len());
            out.push(i);
        }
    }
    out
}

#[test]
fn f558_r4_order() {
    // Coplanar-ish keeps: 8 of 12 survive.
    let keep = [
        true, false, true, true, false, true, false, true, true, false, true, true,
    ];
    let kept: Vec<usize> = (0..keep.len()).filter(|i| keep[*i]).collect();

    // The scan output IS the filtered input order — for every block,
    // every time.
    let scanned = prefix_scan_compact(&keep);
    assert_eq!(scanned, kept);

    // The atomic append reorders: some arrival permutation produces a
    // different output order (the coplanar/alpha reorder hazard).
    let mut reordered_any = false;
    let mut arrival: Vec<usize> = (0..keep.len()).collect();
    // A handful of deterministic permutations (rotate, swap pairs,
    // reverse) — each a legal completion order on a real device.
    for rot in 0..keep.len() {
        for i in 0..keep.len() {
            arrival[i] = (i + rot) % keep.len();
        }
        if atomic_append_compact(&keep, &arrival) != kept {
            reordered_any = true;
            break;
        }
    }
    // Also the full reverse.
    let rev: Vec<usize> = (0..keep.len()).rev().collect();
    if atomic_append_compact(&keep, &rev) != kept {
        reordered_any = true;
    }
    assert!(
        reordered_any,
        "atomic append must reorder for some interleaving"
    );

    // And the scan output is permutation-INVARIANT by construction: the
    // same keep flags, run twice, identical bits.
    assert_eq!(prefix_scan_compact(&keep), prefix_scan_compact(&keep));
}

// ═══════════════════════════════════════════════════════════════════
// f558_r5_quartiles — the both-quartiles paired verdict (R5)
// ═══════════════════════════════════════════════════════════════════

/// Seeded xorshift64 — the fixture is the same every run.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let x = self.0;
        self.0 = x ^ (x << 13);
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        f64::from_bits((self.next() >> 11) | 0x3FF0_0000_0000_0000) - 1.0
    }
}

/// Quantile by linear interpolation on the sorted sample (the clean
/// form; the source's rounded-index spelling is its own implementation
/// detail, not a law).
fn quantile(sorted: &[f64], share: f64) -> f64 {
    assert_ne!(sorted, []);
    let pos = share * f64::from(sorted.len() as u32 - 1);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - pos.floor();
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// The paired verdict machinery: per-step ratios of version B over
/// version A on the SAME recorded steps.
struct PairedRatios {
    ratios: Vec<f64>,
}

impl PairedRatios {
    fn sorted(&self) -> Vec<f64> {
        let mut s = self.ratios.clone();
        s.sort_by(f64::total_cmp);
        s
    }
    fn median_only_verdict(&self) -> &'static str {
        if quantile(&self.sorted(), 0.5) < 1.0 {
            "faster"
        } else if quantile(&self.sorted(), 0.5) > 1.0 {
            "slower"
        } else {
            "within_noise"
        }
    }
    /// FIXED: faster only when BOTH quartiles say so (Q3 < 1), slower
    /// only when both say so (Q1 > 1); a straddle is `within_noise`.
    fn both_quartiles_verdict(&self) -> &'static str {
        let s = self.sorted();
        let (q1, q3) = (quantile(&s, 0.25), quantile(&s, 0.75));
        if q3 < 1.0 {
            "faster"
        } else if q1 > 1.0 {
            "slower"
        } else {
            "within_noise"
        }
    }
}

#[test]
fn f558_r5_quartiles() {
    // The straddling case: most steps faster, a fat tail slower — the
    // median says "faster", the upper quartile disagrees.
    let straddle = PairedRatios {
        ratios: vec![
            0.85, 0.88, 0.90, 0.91, 0.92, 0.93, 0.95, 0.96, 1.40, 1.60, 1.80, 2.00,
        ],
    };
    assert_eq!(straddle.median_only_verdict(), "faster");
    assert_eq!(straddle.both_quartiles_verdict(), "within_noise");

    // The clean faster case: every quartile under 1 — both verdicts
    // agree.
    let clean_fast = PairedRatios {
        ratios: vec![
            0.80, 0.82, 0.84, 0.85, 0.86, 0.87, 0.88, 0.89, 0.90, 0.91, 0.92, 0.95,
        ],
    };
    assert_eq!(clean_fast.median_only_verdict(), "faster");
    assert_eq!(clean_fast.both_quartiles_verdict(), "faster");

    // The clean slower case: Q1 above 1.
    let clean_slow = PairedRatios {
        ratios: vec![
            1.05, 1.08, 1.10, 1.12, 1.15, 1.18, 1.20, 1.25, 1.30, 1.40, 1.50, 1.60,
        ],
    };
    assert_eq!(clean_slow.median_only_verdict(), "slower");
    assert_eq!(clean_slow.both_quartiles_verdict(), "slower");

    // A seeded draw must classify deterministically — the same ratios,
    // the same verdict, and the verdict never contradicts its own
    // quartiles.
    let mut rng = XorShift(0x5412_9DE8_C0FF_EE11);
    for _ in 0..32 {
        let n = 12 + (rng.next() % 9) as usize;
        let ratios: Vec<f64> = (0..n)
            .map(|_| {
                let u = rng.unit();
                // A bimodal-ish spread: mostly near 1, some far.
                if u > 0.7 {
                    1.0 + u * 0.9
                } else {
                    1.0 - u * 0.5
                }
            })
            .collect();
        let p = PairedRatios { ratios };
        let s = p.sorted();
        let (q1, q3) = (quantile(&s, 0.25), quantile(&s, 0.75));
        let v = p.both_quartiles_verdict();
        assert_eq!(v == "faster", q3 < 1.0);
        assert_eq!(v == "slower", q1 > 1.0);
    }
}

// ═══════════════════════════════════════════════════════════════════
// f558_r7a_flat — the flat-number FFI surface (R7a)
// ═══════════════════════════════════════════════════════════════════

/// BUGGY: the foreign struct is declared in Rust as a #[repr(C)] mirror.
/// The foreign side ships v2 with a field INSERTED in the middle — the
/// mirror reads v2 bytes through the v1 shape and silently gets the
/// wrong values.
#[repr(C)]
#[derive(Clone, Copy)]
struct ForeignMirrorV1 {
    a: u32,
    b: u32,
}

/// Simulated foreign v2 buffer bytes: [a=1, c=9, b=2] — the new `c`
/// inserted between the mirror's fields.
fn foreign_v2_bytes() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(&9u32.to_le_bytes());
    b.extend_from_slice(&2u32.to_le_bytes());
    b
}

fn mirror_read_v1(bytes: &[u8]) -> ForeignMirrorV1 {
    ForeignMirrorV1 {
        a: u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        b: u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
    }
}

/// FIXED: the shim takes numbers by field — the caller passes the
/// declared arity and the values, the shim never overlays a layout. A
/// v2 buffer reads correctly; a mismatched declared count refuses loud.
fn flat_read(bytes: &[u8], n_fields: usize) -> Result<Vec<u32>, String> {
    if bytes.len() != n_fields * 4 {
        return Err(format!(
            "field count {n_fields} does not match the buffer of {} bytes; \
             nothing was read",
            bytes.len()
        ));
    }
    let mut fields = Vec::with_capacity(n_fields);
    for f in 0..n_fields {
        let o = f * 4;
        fields.push(u32::from_le_bytes([
            bytes[o],
            bytes[o + 1],
            bytes[o + 2],
            bytes[o + 3],
        ]));
    }
    Ok(fields)
}

#[test]
fn f558_r7a_flat() {
    let v2 = foreign_v2_bytes();

    // BUGGY: the v1 mirror silently misreads v2 — `b` reads the
    // inserted `c` (9), and the real `b` (2) is invisible.
    let m = mirror_read_v1(&v2);
    assert_eq!(m.a, 1);
    assert_eq!(
        m.b, 9,
        "the mirror read the inserted field as b — silent wrong"
    );
    assert_ne!(m.b, 2);

    // FIXED: the flat surface with the DECLARED arity reads v2 exactly;
    // every field lands, none borrowed from the wrong slot.
    let fields = flat_read(&v2, 3).expect("v2 reads at its own arity");
    assert_eq!(fields, vec![1, 9, 2]);

    // A stale arity refuses LOUD — never a silent misread.
    let err = flat_read(&v2, 2).expect_err("stale arity refuses");
    assert!(err.contains("does not match"));

    // And the v1 buffer reads identically through the same surface —
    // the shape is data, never a type the foreign side can drift under.
    let mut v1 = Vec::new();
    v1.extend_from_slice(&1u32.to_le_bytes());
    v1.extend_from_slice(&2u32.to_le_bytes());
    assert_eq!(flat_read(&v1, 2).expect("v1"), vec![1, 2]);
}

// ═══════════════════════════════════════════════════════════════════
// f558_r7b_tile — the opaque provenance type (R7b)
// ═══════════════════════════════════════════════════════════════════

/// The baked-tile world. `Tile` is a type no other code can make or
/// change: the only constructor is `bake`, fed by the producer's own
/// writes. The consumer trusts the bytes because only the producer
/// could have made them, in the same program.
mod nav {
    /// One baked tile: the bytes the consumer reads, as the producer
    /// wrote them. Private fields — no public constructor, no public
    /// mutators.
    pub struct Tile {
        counts: [u32; 2],
        payload: Vec<u8>,
    }

    /// The producer: bake writes the counts and the payload together.
    pub fn bake(payload: &[u8]) -> Tile {
        Tile {
            counts: [
                payload.len() as u32,
                payload.iter().map(|b| u32::from(*b)).sum(),
            ],
            payload: payload.to_vec(),
        }
    }

    /// The consumer trusts the tile because of WHERE it came from, not
    /// what a check finds in it — it follows the counts without
    /// re-deriving provenance.
    pub fn consume_sum(tile: &Tile) -> u32 {
        debug_assert_eq!(tile.counts[0], tile.payload.len() as u32);
        tile.counts[1]
    }
}

/// BUGGY: the raw-byte seam. Any caller can hand-craft bytes and the
/// consumer cannot tell them from baked ones — a forged payload is
/// accepted silently (here: a forged byte-vector whose checksum never
/// came from the producer reads as valid).
fn consume_raw_bytes(bytes: &[u8]) -> u32 {
    bytes.iter().map(|b| u32::from(*b)).sum()
}

#[test]
fn f558_r7b_tile() {
    let real_payload = [7u8, 8, 9];
    let tile = nav::bake(&real_payload);
    assert_eq!(nav::consume_sum(&tile), 7 + 8 + 9);

    // BUGGY: the forged bytes — same shape, never baked — pass the raw
    // seam without a whisper.
    let forged = [1u8, 1, 1]; // an attacker's payload, not the producer's
    let _ = consume_raw_bytes(&forged); // accepted; provenance unknown

    // FIXED: the type is the wall. Outside `nav` there is no way to
    // build a `Tile` from raw bytes — the struct's fields are private
    // and the module exposes no constructor but `bake`. The forged
    // payload cannot enter the consumer, because the consumer's
    // parameter type has no forgeable construction path. (This is the
    // compile-time property: the line below would not compile —
    // `nav::Tile { .. }` is unnameable outside the module.)
    //
    // let forged_tile = nav::Tile { counts: [3, 3], payload: vec![1, 1, 1] };
    //   ^^^ error[E0616]: field `counts` of struct `Tile` is private
    assert_eq!(nav::consume_sum(&nav::bake(&[1, 1, 1])), 3);
}

// ═══════════════════════════════════════════════════════════════════
// f558_r6_face — the branch arm corroboration (count-neutral face on
// branch-divergent-sample-select): the fixture models the HOIST
// decision — a sample used on both sides of a pixel-divergent branch is
// computed above the branch, so the derivative-bearing call is uniform.
// WGSL is not headlessly executable; the decision is modeled in Rust.
// ═══════════════════════════════════════════════════════════════════

#[derive(Clone, Copy)]
struct Quad {
    /// Per-lane branch predicates (true = the taken arm).
    taken: [bool; LANES],
}

/// Count derivative-bearing calls that execute under a divergent branch:
/// only the taken-arm lanes call them → the call is quad-divergent.
fn divergent_sample_calls(quad: &Quad) -> usize {
    quad.taken.iter().filter(|t| **t).count()
}

/// The hoist: the call happens once for EVERY lane, then the branch
/// selects — the call site is uniform.
fn hoisted_sample_calls(_quad: &Quad) -> usize {
    LANES
}

#[test]
fn f558_r6_face() {
    let mut taken = [false; LANES];
    for i in (0..LANES).step_by(2) {
        taken[i] = true;
    }
    let quad = Quad { taken };

    // Under the branch: 32 of 64 lanes execute the call — divergent.
    assert_eq!(divergent_sample_calls(&quad), 32);
    // Hoisted: all 64 execute it — uniform (one wasted fetch on the
    // not-taken path, the decision's disclosed cost).
    assert_eq!(hoisted_sample_calls(&quad), LANES);
}
