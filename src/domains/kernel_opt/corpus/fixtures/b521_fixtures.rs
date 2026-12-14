//! Batch 521 kernel_opt fixture preflight — the 12-14 delta-sweep staged
//! pool's kernel half (Plan 497). Source: ashhart/tensorfold, Apache-2.0
//! — S1 commit `64cbf11a…` (mlx_tf prefill kernels + the K-partition
//! ladder + the 512-expert bucket guard + routed-slot scratch) + S3
//! commit `43c8ef2f…` (vulkan_tf, the DISPATCH half: batched zero +
//! per-buffer fill admission). T0 clone `.raw/b521-tensorfold`
//! 2026-12-14 — HEAD `cbb2e25b`, both pin commits ancestors verified,
//! every quote in the entries byte-verified at its pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention; the anchors are Zig/Metal/Vulkan, never quoted
//! here as code). Both rules are NotBenchable-by-platform (the wins
//! live in Metal tensor-op dispatch shapes and Vulkan command-buffer
//! submission costs the validator cannot host — the Batch-136 taxonomy
//! posture); these arms ARE the fixture surface, never a GPU timing
//! claim. Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b521_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (the two rules; the four-arm discipline carries a tamper per
//! law):
//! - f521_s1a  `simd-group-ownership-k-partition-roots`: the K-root
//!   ladder transcribed EXACT — is_sk1 = tiles >= 1024 or (tiles >= 256
//!   and g_cnt >= 32), is_sk8 = tiles <= 64 and g_cnt >= 32, else SK=4;
//!   each class carries its own thread count (32/256/128).
//! - f521_s1b  the sparse tail is its own row-count-keyed class: <= 16
//!   rows forces SK=4 across all slices regardless of the decode
//!   ladder; the per-slice g-range partitions G exactly (closed cover).
//! - f521_s1c  the class decision carries the scratch with it:
//!   (SK - 1) * VALUES * 32 floats (2x for the dual-value variant);
//!   the tamper arm — a ladder missing the g_cnt conjunct mis-sizes a
//!   G=16 narrow projection into SK=8 (the wrong class).
//! - f521_s1d  the MoE bucket path is guarded to the threadgroup
//!   expert table's capacity (512) by an admission conjunct; the
//!   scratch bound is the ROUTED slots (rows * top_k, sums stride
//!   16-aligned) — never the full expert count (48x at the probe
//!   shape); the tamper arm — the unguarded admission and the
//!   full-expert scratch are the defect shapes.
//! - f521_s1e  the compile-isolation arm: the optional prefill kernels
//!   compile in a separate unit (Metal-free aarch64-macOS object
//!   emission) — a host without the prefill toolchain still builds the
//!   decode path; the same-unit defect shape refuses.
//! - f521_s3a  `batched-device-zero-single-command-buffer`: N
//!   device-local clears submit as ONE command buffer (one commit, one
//!   wait); coherent host-mapped buffers memset on the host; zero-length
//!   skips; the singular wrapper rides the same batched machinery.
//! - f521_s3b  the per-buffer fill admission ladder: availability +
//!   4-byte offset/size alignment (the whole-buffer sentinel exempt),
//!   typed refusals; a mixed batch records fills for the eligible
//!   members and routes the odd-length one to the named chunked staged
//!   upload — the batch still commits, nothing silent.
//! - f521_s3c  the tamper arm: a fill WITHOUT the alignment guards
//!   admits the misaligned geometry (the transfer-contract violation
//!   class); the guarded ladder refuses it by name.

// ════════════════════════════════════════════════════════════════════
// S1 vocabulary — the row-owns-simdgroup K-partition law.
// ════════════════════════════════════════════════════════════════════

/// The transcribed-exact decode ladder: returns (SK roots, threads).
/// SK=1 wide (zero-barrier), SK=8 narrow, SK=4 everything else.
fn k_roots(tiles: usize, g_cnt: usize) -> (usize, usize) {
    let is_sk1 = tiles >= 1024 || (tiles >= 256 && g_cnt >= 32);
    let is_sk8 = tiles <= 64 && g_cnt >= 32;
    if is_sk1 {
        (1, 32)
    } else if is_sk8 {
        (8, 256)
    } else {
        (4, 128)
    }
}

#[test]
fn f521_s1a_k_root_ladder_exact() {
    // SK=1: the wide arm — either the tile count alone, or tiles >= 256
    // WITH the group count.
    assert_eq!(
        k_roots(1024, 1),
        (1, 32),
        "tiles >= 1024 is SK=1 even at g_cnt=1"
    );
    assert_eq!(k_roots(2048, 8), (1, 32));
    assert_eq!(
        k_roots(256, 32),
        (1, 32),
        "tiles >= 256 AND g_cnt >= 32 is SK=1"
    );
    assert_eq!(k_roots(300, 64), (1, 32));
    // the SK=1 arm must NOT fire without both conjuncts of the second
    // disjunct: tiles >= 256 alone (g_cnt < 32) is NOT SK=1.
    assert_eq!(
        k_roots(256, 16),
        (4, 128),
        "tiles >= 256 with g_cnt < 32 falls to SK=4"
    );
    // SK=8: the narrow arm — few tiles WITH enough groups.
    assert_eq!(
        k_roots(64, 32),
        (8, 256),
        "tiles <= 64 and g_cnt >= 32 is SK=8"
    );
    assert_eq!(k_roots(16, 64), (8, 256));
    assert_eq!(k_roots(1, 32), (8, 256));
    // the SK=8 arm must NOT fire without the group conjunct, and must
    // not fire past the tile bound.
    assert_eq!(k_roots(64, 16), (4, 128), "g_cnt < 32 blocks SK=8");
    assert_eq!(k_roots(65, 32), (4, 128), "tiles > 64 blocks SK=8");
    // SK=4: everything else — the middle classes the comment names
    // (0.8B in_proj_all G=16, 1.5B qkv/o, 7B/27B).
    assert_eq!(k_roots(128, 16), (4, 128));
    assert_eq!(k_roots(255, 64), (4, 128));
    assert_eq!(
        k_roots(257, 8),
        (4, 128),
        "past the SK=1 second arm, wide tiles still SK=4"
    );
}

/// The batched-MoE sparse tail: per-expert row count keys its own class.
fn k_roots_batched(count: usize, tiles: usize, g_cnt: usize) -> (usize, usize) {
    if count <= 16 {
        return (4, 128); // the sparse tail: SK=4 across all 4 slices
    }
    k_roots(tiles, g_cnt)
}

#[test]
fn f521_s1b_sparse_tail_own_class_and_exact_g_cover() {
    // the tail forces SK=4 regardless of the decode ladder's answer.
    assert_eq!(
        k_roots_batched(16, 1024, 64),
        (4, 128),
        "16 rows is the sparse tail even for wide projections"
    );
    assert_eq!(k_roots_batched(1, 2048, 8), (4, 128));
    assert_eq!(
        k_roots_batched(17, 64, 32),
        (8, 256),
        "17 rows leaves the tail — the ladder answers"
    );
    // the per-slice g-range partitions G exactly: a closed cover with
    // no overlap (g_first = G*slice/SK .. g_last = G*(slice+1)/SK).
    for g in [16usize, 64, 128, 96] {
        for sk in [1usize, 4, 8] {
            let mut covered = vec![false; g];
            for slice in 0..sk {
                let lo = g * slice / sk;
                let hi = g * (slice + 1) / sk;
                for v in covered[lo..hi].iter_mut() {
                    assert!(
                        !*v,
                        "slice {slice} overlaps a group another slice owns (G={g}, SK={sk})"
                    );
                    *v = true;
                }
            }
            assert!(
                covered.iter().all(|&c| c),
                "G={g} SK={sk}: the slices must cover every group exactly once"
            );
        }
    }
}

/// Scratch follows the class: (SK - 1) * VALUES * 32 floats; the
/// dual-value variant doubles it.
const VALUES: usize = 16;

fn scratch_floats(sk: usize, dual_value: bool) -> usize {
    let base = (sk - 1) * VALUES * 32;
    if dual_value { 2 * base } else { base }
}

#[test]
fn f521_s1c_class_carries_scratch_and_thread_count() {
    // the scratch is a function of the class's SK — one decision, not
    // independent knobs.
    assert_eq!(
        scratch_floats(1, false),
        0,
        "SK=1 zero-barrier: no cross-slice partials"
    );
    assert_eq!(scratch_floats(4, false), 3 * VALUES * 32);
    assert_eq!(scratch_floats(8, false), 7 * VALUES * 32);
    assert_eq!(
        scratch_floats(4, true),
        2 * (3 * VALUES * 32),
        "the dual-value variant doubles the scratch"
    );
    // the thread count rides the class (32/256/128 — asserted in s1a;
    // here: the class tuple is atomic, SK and threads never drift).
    for (tiles, g_cnt) in [(1024usize, 1usize), (256, 32), (64, 32), (128, 16)] {
        let (sk, threads) = k_roots(tiles, g_cnt);
        let expected_threads = match sk {
            1 => 32,
            8 => 256,
            _ => 128,
        };
        assert_eq!(
            threads, expected_threads,
            "SK={sk} must carry threads={expected_threads}"
        );
    }
}

/// The TAMPER: a ladder missing the g_cnt conjunct mis-classes a
/// narrow G=16 projection into SK=8 — the wrong root count.
fn k_roots_tampered(tiles: usize, g_cnt: usize) -> (usize, usize) {
    let _ = g_cnt; // the tamper: the conjunct dropped
    let is_sk1 = tiles >= 1024 || tiles >= 256;
    let is_sk8 = tiles <= 64;
    if is_sk1 {
        (1, 32)
    } else if is_sk8 {
        (8, 256)
    } else {
        (4, 128)
    }
}

#[test]
fn f521_s1d_ladder_tamper_is_visible() {
    // the tampered ladder admits SK=1 for a G=16 wide-tile projection
    // the exact ladder sends to SK=4, and SK=8 for a G=16 narrow one
    // the exact ladder also sends to SK=4 — the class decision drifts
    // exactly where the conjunct guarded it.
    assert_eq!(
        k_roots_tampered(300, 16),
        (1, 32),
        "the tamper fires (defect visible)"
    );
    assert_eq!(
        k_roots(300, 16),
        (4, 128),
        "the exact ladder refuses the mis-class"
    );
    assert_eq!(
        k_roots_tampered(64, 16),
        (8, 256),
        "the tamper fires on the narrow side too"
    );
    assert_eq!(k_roots(64, 16), (4, 128));
}

// ════════════════════════════════════════════════════════════════════
// S1 vocabulary — the bucket-path capacity guard + routed-slot scratch
// + the compile isolation.
// ════════════════════════════════════════════════════════════════════

/// The threadgroup expert table's capacity bounds the batched path.
const MAX_BUCKET_EXPERTS: usize = 512;

fn bucket_path_admitted(n_routed_experts: usize) -> bool {
    n_routed_experts <= MAX_BUCKET_EXPERTS
}

/// The scratch bound is the ROUTED slots: rows * top_k, sums stride
/// 16-aligned. The tampered shape sizes from the full expert count.
fn moe_scratch_slots(rows: usize, top_k: usize) -> (usize, usize) {
    let max_slots = rows * top_k;
    let sums_stride = (max_slots + 15) / 16 * 16;
    (max_slots, sums_stride)
}

#[test]
fn f521_s1e_bucket_guard_and_routed_slot_scratch() {
    // the capacity guard is an admission conjunct: 512 admits, 513
    // refuses (the fallback path runs instead of an overflow).
    assert!(bucket_path_admitted(512), "the table's capacity row admits");
    assert!(!bucket_path_admitted(513), "one past the capacity refuses");
    assert!(!bucket_path_admitted(1024));
    // the scratch bound is the routed slots — a 128-row top_k=8 config
    // against a 384-expert model sizes for 1024 slots, not 49152.
    let (slots, stride) = moe_scratch_slots(128, 8);
    assert_eq!(slots, 1024);
    assert_eq!(stride, 1024, "1024 is already 16-aligned");
    let (slots_odd, stride_odd) = moe_scratch_slots(129, 8);
    assert_eq!(slots_odd, 1032);
    assert_eq!(
        stride_odd, 1040,
        "the sums stride rounds UP to the 16 boundary"
    );
    // the tamper: the full-expert-count bound is 48x oversized at this
    // shape — the defect the routed-slot law replaces.
    let full_expert_bound = 128 * 384;
    assert_eq!(full_expert_bound, 49152);
    assert_eq!(
        full_expert_bound / slots,
        48,
        "the defect shape over-sizes 48x at top_k=8"
    );
}

/// The compile-isolation model: the decode unit never needs the
/// prefill toolchain; the prefill kernels are their own unit whose
/// object emission is Metal-free.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Unit {
    Decode,
    PrefillObject,
}

struct BuildPlan {
    units: Vec<(Unit, bool)>, // (unit, toolchain_available)
}

impl BuildPlan {
    /// returns the units that build; a unit without its toolchain is
    /// skipped, never blocking the others.
    fn buildable(&self) -> Vec<Unit> {
        self.units
            .iter()
            .filter(|(_, toolchain)| *toolchain)
            .map(|(unit, _)| *unit)
            .collect()
    }
}

#[test]
fn f521_s1f_compile_isolation_separate_unit() {
    // a host WITHOUT the prefill toolchain still builds the decode path.
    let no_prefill = BuildPlan {
        units: vec![(Unit::Decode, true), (Unit::PrefillObject, false)],
    };
    assert_eq!(
        no_prefill.buildable(),
        vec![Unit::Decode],
        "the decode unit builds; the unavailable prefill unit skips, never blocks"
    );
    // with the toolchain, both units build.
    let full = BuildPlan {
        units: vec![(Unit::Decode, true), (Unit::PrefillObject, true)],
    };
    assert_eq!(full.buildable(), vec![Unit::Decode, Unit::PrefillObject]);
}

// ════════════════════════════════════════════════════════════════════
// S3 vocabulary — the batched device-zero law.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq)]
enum BufKind {
    DeviceLocal,
    CoherentHost,
    ZeroLen,
}

#[derive(Clone, Copy)]
struct Buf {
    kind: BufKind,
    len: usize,
    offset: usize,
}

/// The fill's own refusal ladder — typed, per buffer. The whole-buffer
/// sentinel is exempt from the size alignment.
fn fill_admitted(fill_available: bool, b: &Buf, whole_size_sentinel: bool) -> bool {
    if b.kind == BufKind::ZeroLen || b.len == 0 {
        return false; // skip, never a fill for nothing
    }
    if !fill_available {
        return false;
    }
    if b.offset % 4 != 0 {
        return false;
    }
    if whole_size_sentinel {
        return true;
    }
    b.len % 4 == 0
}

/// ONE command buffer for every admitted buffer; the fallback set is
/// per-buffer and typed; the batch commits its eligible members.
struct SubmitCensus {
    submissions: usize,
    fills_recorded: usize,
    host_memsets: usize,
    staged_uploads: usize,
}

fn batched_reset(bufs: &[Buf], fill_available: bool, census: &mut SubmitCensus) {
    let mut recorded = 0usize;
    for b in bufs {
        match b.kind {
            BufKind::ZeroLen => {}
            BufKind::CoherentHost => census.host_memsets += 1, // no GPU round trip
            BufKind::DeviceLocal => {
                if b.len == 0 {
                    // the source skips zero-length BEFORE the admission
                    // scan (model_util.zig:68) — never a fill command
                    // for nothing, never a fallback either.
                    continue;
                }
                if fill_admitted(fill_available, b, false) {
                    recorded += 1;
                } else {
                    census.staged_uploads += 1; // the named fallback
                }
            }
        }
    }
    if recorded > 0 {
        census.submissions += 1; // ONE begin + ONE commit + ONE wait
        census.fills_recorded += recorded;
    }
}

/// the singular wrapper routes through the SAME batched machinery.
fn reset_one(b: Buf, fill_available: bool, census: &mut SubmitCensus) {
    batched_reset(&[b], fill_available, census);
}

#[test]
fn f521_s3a_batched_zero_one_submission() {
    // five device-local buffers (Model.reset's recurrent-state shape):
    // ONE submission, five fills.
    let bufs: Vec<Buf> = (0..5)
        .map(|i| Buf {
            kind: BufKind::DeviceLocal,
            len: 4096,
            offset: i * 4096,
        })
        .collect();
    let mut census = SubmitCensus {
        submissions: 0,
        fills_recorded: 0,
        host_memsets: 0,
        staged_uploads: 0,
    };
    batched_reset(&bufs, true, &mut census);
    assert_eq!(census.submissions, 1, "N clears ride ONE command buffer");
    assert_eq!(census.fills_recorded, 5);
    assert_eq!(census.host_memsets, 0);
    assert_eq!(census.staged_uploads, 0);
    // the per-buffer submitter (the defect): five round trips.
    let mut round_trips = 0;
    for _ in &bufs {
        round_trips += 1;
    }
    assert_eq!(round_trips, 5, "the defect shape is N submissions");
    // coherent host-mapped memory memsets on the host — no submission.
    let coherent = vec![Buf {
        kind: BufKind::CoherentHost,
        len: 128,
        offset: 0,
    }];
    let mut c2 = SubmitCensus {
        submissions: 0,
        fills_recorded: 0,
        host_memsets: 0,
        staged_uploads: 0,
    };
    batched_reset(&coherent, true, &mut c2);
    assert_eq!(
        c2.submissions, 0,
        "coherent memory never takes a GPU round trip"
    );
    assert_eq!(c2.host_memsets, 1);
    // zero-length skips entirely.
    let empty = vec![Buf {
        kind: BufKind::DeviceLocal,
        len: 0,
        offset: 0,
    }];
    let mut c3 = SubmitCensus {
        submissions: 0,
        fills_recorded: 0,
        host_memsets: 0,
        staged_uploads: 0,
    };
    batched_reset(&empty, true, &mut c3);
    assert_eq!(
        (c3.submissions, c3.fills_recorded, c3.staged_uploads),
        (0, 0, 0),
        "a zero-length buffer is skipped, never a fill command for nothing"
    );
    // the singular wrapper rides the SAME batched machinery: one
    // buffer in, the same submission shape out.
    let mut c4 = SubmitCensus {
        submissions: 0,
        fills_recorded: 0,
        host_memsets: 0,
        staged_uploads: 0,
    };
    reset_one(bufs[0], true, &mut c4);
    assert_eq!(
        c4.submissions, 1,
        "the singular wrapper is the batched path with one member"
    );
    assert_eq!(c4.fills_recorded, 1);
}

#[test]
fn f521_s3b_per_buffer_admission_mixed_batch() {
    // a mixed batch: aligned device buffers + one odd-length + one
    // misaligned-offset + one zero-length + one coherent. The aligned
    // members fill inside ONE submission; the ineligible ones route to
    // the named fallbacks — the batch is never poisoned.
    let bufs = vec![
        Buf {
            kind: BufKind::DeviceLocal,
            len: 4096,
            offset: 0,
        },
        Buf {
            kind: BufKind::DeviceLocal,
            len: 1024,
            offset: 4096,
        },
        Buf {
            kind: BufKind::DeviceLocal,
            len: 6,
            offset: 8192,
        }, // odd length
        Buf {
            kind: BufKind::DeviceLocal,
            len: 512,
            offset: 8194,
        }, // misaligned offset
        Buf {
            kind: BufKind::DeviceLocal,
            len: 0,
            offset: 0,
        },
        Buf {
            kind: BufKind::CoherentHost,
            len: 64,
            offset: 0,
        },
    ];
    let mut census = SubmitCensus {
        submissions: 0,
        fills_recorded: 0,
        host_memsets: 0,
        staged_uploads: 0,
    };
    batched_reset(&bufs, true, &mut census);
    assert_eq!(
        census.submissions, 1,
        "the batch commits its eligible members"
    );
    assert_eq!(
        census.fills_recorded, 2,
        "only the aligned device buffers fill"
    );
    assert_eq!(
        census.host_memsets, 1,
        "the coherent buffer memsets on the host"
    );
    assert_eq!(
        census.staged_uploads, 2,
        "odd length + misaligned offset route to the named fallback"
    );
    // the fill unavailable (no entry point): every device buffer falls
    // back, nothing is recorded, no submission happens.
    let mut c2 = SubmitCensus {
        submissions: 0,
        fills_recorded: 0,
        host_memsets: 0,
        staged_uploads: 0,
    };
    batched_reset(&bufs, false, &mut c2);
    assert_eq!(c2.submissions, 0, "no fill entry point — no submission");
    assert_eq!(c2.fills_recorded, 0);
    assert_eq!(
        c2.staged_uploads, 4,
        "all four non-empty device buffers fall back, typed"
    );
}

#[test]
fn f521_s3c_fill_refusal_ladder_typed() {
    // the ladder's individual refusals, each typed:
    let ok = Buf {
        kind: BufKind::DeviceLocal,
        len: 64,
        offset: 32,
    };
    assert!(fill_admitted(true, &ok, false), "aligned geometry admits");
    // offset misaligned
    let bad_off = Buf {
        kind: BufKind::DeviceLocal,
        len: 64,
        offset: 33,
    };
    assert!(
        !fill_admitted(true, &bad_off, false),
        "offset % 4 != 0 refuses"
    );
    // size misaligned
    let bad_len = Buf {
        kind: BufKind::DeviceLocal,
        len: 66,
        offset: 32,
    };
    assert!(
        !fill_admitted(true, &bad_len, false),
        "size % 4 != 0 refuses"
    );
    // the whole-buffer sentinel is exempt from the SIZE alignment
    // (the offset alignment still binds).
    assert!(
        fill_admitted(true, &bad_len, true),
        "the sentinel waives the size check"
    );
    let bad_off_sentinel = Buf {
        kind: BufKind::DeviceLocal,
        len: 66,
        offset: 33,
    };
    assert!(
        !fill_admitted(true, &bad_off_sentinel, true),
        "the sentinel never waives the offset check"
    );
    // no entry point refuses regardless of geometry.
    assert!(!fill_admitted(false, &ok, false));
    // zero length refuses (nothing to fill).
    let empty = Buf {
        kind: BufKind::DeviceLocal,
        len: 0,
        offset: 0,
    };
    assert!(!fill_admitted(true, &empty, false));
}

/// The TAMPER: a fill WITHOUT the alignment guards admits the
/// misaligned geometry — the transfer-contract violation class.
fn fill_admitted_unguarded(_fill_available: bool, b: &Buf) -> bool {
    b.len > 0 // the tamper: no offset/size/availability checks
}

#[test]
fn f521_s3d_unguarded_fill_tamper_visible() {
    let bad = Buf {
        kind: BufKind::DeviceLocal,
        len: 6,
        offset: 33,
    };
    assert!(
        fill_admitted_unguarded(true, &bad),
        "the unguarded fill accepts the misaligned geometry (the defect visible)"
    );
    assert!(
        !fill_admitted(true, &bad, false),
        "the guarded ladder refuses it by the alignment conjuncts"
    );
}
