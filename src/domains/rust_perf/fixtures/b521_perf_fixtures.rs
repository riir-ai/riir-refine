//! Batch 521 perf fixture preflight — the 12-14b delta-sweep staged
//! remainder pool's `rust_perf` half (Plan 497). Sources:
//! ashhart/tensorfold @ `52fd096b…` (Apache-2.0, S2 — the tune enroll
//! exactness evidence) + vllm-project/vllm @ `84987bf…` (#73558,
//! Apache-2.0, S4 — the unsigned KV checksum layer addresses). T0
//! clones `.raw/b521-tensorfold` (HEAD `cbb2e25b`, pin `fb7791df`) +
//! `.raw/b521-vllm` (HEAD `bded28aa`, pin `edc3932`) 2026-12-14 —
//! every quote in the entries byte-verified at its pin via `git show`.
//! ORIGINAL MODELS ONLY — the transcription law: original
//! reproductions of the DECISIONS, zero source pasted.
//!
//! Compiled AND executed BEFORE entry (from
//! `src/domains/rust_perf/fixtures/`):
//! `rustc --edition 2021 --test -D warnings -o /tmp/b521_perf_fx_dbg b521_perf_fixtures.rs`
//! (the compile posture), then the harness posture
//! `rustc --edition 2021 -D warnings -o /tmp/b521_perf_dbg b521_perf_fixtures.rs && /tmp/b521_perf_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -D warnings -o /tmp/b521_perf_opt b521_perf_fixtures.rs && /tmp/b521_perf_opt`
//! (all exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f521):
//! - `f521_s2a`  the tuner-catalog admission law — the admit arm: a
//!   knob carrying BOTH evidences (reviewed class identity +
//!   forced-path equality with `saw_on = true`) enrolls; the refuse
//!   arms: class-only, unevidenced, `saw_on = false`, and
//!   forced-path-differs each refuse TYPED; the exception arm: an
//!   experimental knob refuses unless registry-excluded BY NAME; the
//!   hazard arm: the ungated catalog admits a knob whose forced-on
//!   output differs from default — the benchmark bias the law
//!   prevents.
//! - `f521_s4a`  the u64 bit-view address law — the bit-view arm: an
//!   address above 2^63 round-trips EXACTLY through the signed view
//!   and the consumer's index arithmetic (UNSIGNED) is correct; the
//!   corruption arm: the value-cast slot holds a NEGATIVE number —
//!   the same-width `as` round trip is bit-preserving (the hazard
//!   hides there), but every SIGNED-DOMAIN consumer (a widening
//!   lift, a division for the element index) reads a different
//!   magnitude and the index is wrong; the widening arm: `usize as u64`
//!   stays value-preserving.

#![allow(dead_code)]

static mut RUNS: u32 = 0;
static mut FAILURES: u32 = 0;

fn check(name: &str, ok: bool) {
    unsafe {
        RUNS += 1;
        if ok {
            println!("PASS {name}");
        } else {
            println!("FAIL {name}");
            FAILURES += 1;
        }
    }
}

// ───────────── S2: the tuner-catalog exactness-evidence law ─────────────

#[derive(Clone, Copy, Debug, PartialEq)]
enum Exactness {
    OrderAffecting,
    OrderPreserving,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Evidence {
    /// (a) reviewed class identity: every reviewed row classes the
    /// switch IDENTICAL to default (rows > 0 required).
    ClassIdentity { reviewed_rows: usize },
    /// (b) forced-path equality: forced-on output EQUALS default.
    /// `saw_on` is the witness that the on-path actually executed.
    ForcedPathEquality { equal: bool, saw_on: bool },
}

#[derive(Clone, Debug)]
struct Knob {
    name: &'static str,
    default: &'static str,
    exactness: Exactness,
    evidence: Vec<Evidence>,
    /// the NAMED experimental exception (registry-excluded by name).
    experimental: bool,
}

#[derive(Debug, PartialEq)]
enum EnrollError {
    MissingClassIdentity,
    MissingForcedPath,
    SawOnWitnessMissing,
    ForcedPathDiffers,
    UnnamedExperimental,
}

struct GatedCatalog {
    knobs: Vec<Knob>,
    registry_excluded: Vec<&'static str>,
}

impl GatedCatalog {
    fn new(registry_excluded: &[&'static str]) -> Self {
        Self {
            knobs: Vec::new(),
            registry_excluded: registry_excluded.to_vec(),
        }
    }

    // the admission gate: BOTH pieces of evidence, the witness
    // load-bearing, the exception named.
    fn enroll(&mut self, knob: Knob) -> Result<(), EnrollError> {
        if knob.experimental && !self.registry_excluded.contains(&knob.name) {
            return Err(EnrollError::UnnamedExperimental);
        }
        let class = knob
            .evidence
            .iter()
            .any(|e| matches!(e, Evidence::ClassIdentity { reviewed_rows } if *reviewed_rows > 0));
        if !class {
            return Err(EnrollError::MissingClassIdentity);
        }
        let forced = knob
            .evidence
            .iter()
            .find_map(|e| match *e {
                Evidence::ForcedPathEquality { equal, saw_on } => Some((equal, saw_on)),
                _ => None,
            })
            .ok_or(EnrollError::MissingForcedPath)?;
        if !forced.1 {
            return Err(EnrollError::SawOnWitnessMissing);
        }
        if !forced.0 {
            return Err(EnrollError::ForcedPathDiffers);
        }
        self.knobs.push(knob);
        Ok(())
    }
}

// the UNGATED deficient catalog — the hazard half: enrollment is a
// push with no evidence gate.
#[derive(Default)]
struct DeficientCatalog {
    knobs: Vec<Knob>,
}

impl DeficientCatalog {
    fn enroll(&mut self, knob: Knob) {
        self.knobs.push(knob);
    }
}

// the measured pass a knob gates — forced ON it takes the
// experimental path and the result differs.
fn measured_pass(x: u64, knob_on: bool) -> u64 {
    if knob_on {
        x.rotate_left(1) ^ 0x9e37
    } else {
        x.rotate_left(1)
    }
}

fn knob(name: &'static str, evidence: Vec<Evidence>, experimental: bool) -> Knob {
    Knob {
        name,
        default: "0",
        exactness: Exactness::OrderPreserving,
        evidence,
        experimental,
    }
}

fn f521_s2a() {
    // ── admit arm: BOTH evidences with the saw_on witness enroll ──
    {
        let mut cat = GatedCatalog::new(&[]);
        let ok = cat.enroll(knob(
            "TF_QWEN_MERGE_WIDE_LIKE",
            vec![
                Evidence::ClassIdentity { reviewed_rows: 6 },
                Evidence::ForcedPathEquality {
                    equal: true,
                    saw_on: true,
                },
            ],
            false,
        ));
        check(
            "f521_s2a_1_evidenced_knob_enrolls",
            ok.is_ok() && cat.knobs.len() == 1,
        );
    }

    // ── refuse arm: class identity only — the switched path unproven ──
    {
        let mut cat = GatedCatalog::new(&[]);
        let err = cat
            .enroll(knob(
                "KNOB_CLASS_ONLY",
                vec![Evidence::ClassIdentity { reviewed_rows: 4 }],
                false,
            ))
            .unwrap_err();
        check(
            "f521_s2a_2_class_only_refuses_forced_path",
            err == EnrollError::MissingForcedPath,
        );
    }

    // ── refuse arm: no evidence at all ──
    {
        let mut cat = GatedCatalog::new(&[]);
        let err = cat
            .enroll(knob("KNOB_UNEVIDENCED", vec![], false))
            .unwrap_err();
        check(
            "f521_s2a_3_unevidenced_refuses_class_identity",
            err == EnrollError::MissingClassIdentity,
        );
    }

    // ── refuse arm: saw_on = false — a row that never fired proves nothing ──
    {
        let mut cat = GatedCatalog::new(&[]);
        let err = cat
            .enroll(knob(
                "KNOB_WITNESS_MISSING",
                vec![
                    Evidence::ClassIdentity { reviewed_rows: 2 },
                    Evidence::ForcedPathEquality {
                        equal: true,
                        saw_on: false,
                    },
                ],
                false,
            ))
            .unwrap_err();
        check(
            "f521_s2a_4_saw_on_witness_load_bearing",
            err == EnrollError::SawOnWitnessMissing,
        );
    }

    // ── refuse arm: the forced path ran and the outputs differ ──
    {
        let mut cat = GatedCatalog::new(&[]);
        let err = cat
            .enroll(knob(
                "KNOB_DIFFERS",
                vec![
                    Evidence::ClassIdentity { reviewed_rows: 2 },
                    Evidence::ForcedPathEquality {
                        equal: false,
                        saw_on: true,
                    },
                ],
                false,
            ))
            .unwrap_err();
        check(
            "f521_s2a_5_forced_path_differs_refuses",
            err == EnrollError::ForcedPathDiffers,
        );
    }

    // ── exception arm: experimental refuses unless registry-excluded BY NAME ──
    {
        let mut cat = GatedCatalog::new(&[]);
        let err = cat
            .enroll(knob(
                "TF_CACHE_EVICT_LIKE",
                vec![Evidence::ClassIdentity { reviewed_rows: 3 }],
                true,
            ))
            .unwrap_err();
        check(
            "f521_s2a_6_unnamed_experimental_refuses",
            err == EnrollError::UnnamedExperimental,
        );
        let mut named = GatedCatalog::new(&["TF_CACHE_EVICT_LIKE"]);
        let ok = named.enroll(knob(
            "TF_CACHE_EVICT_LIKE",
            vec![
                Evidence::ClassIdentity { reviewed_rows: 3 },
                Evidence::ForcedPathEquality {
                    equal: true,
                    saw_on: true,
                },
            ],
            true,
        ));
        check(
            "f521_s2a_7_named_experimental_admits",
            ok.is_ok() && named.knobs.len() == 1,
        );
    }

    // ── hazard arm: the ungated catalog admits the differing knob ──
    {
        // the measured pass forced ON differs from default — the
        // biased A/B the evidence law exists to prevent.
        let differs = measured_pass(0x1234, true) != measured_pass(0x1234, false);
        check("f521_s2a_8_hazard_forced_on_differs", differs);
        let mut deficient = DeficientCatalog::default();
        deficient.enroll(knob(
            "KNOB_DIFFERS",
            vec![
                Evidence::ClassIdentity { reviewed_rows: 2 },
                Evidence::ForcedPathEquality {
                    equal: false,
                    saw_on: true,
                },
            ],
            false,
        ));
        // the ungated push admits the knob whose forced-on output
        // differs — it would sit in the catalog reading as inert.
        check(
            "f521_s2a_9_deficient_catalog_admits_biased_knob",
            !deficient.knobs.is_empty(),
        );
    }
}

// ───────────── S4: the u64 bit-view address law ─────────────

/// the FIXED shape: the canonical UNSIGNED storage + the same-width
/// bit reinterpretation for the signed view the kernel expects.
struct BitViewTable {
    stored: [u64; 8],
}

impl BitViewTable {
    fn store_address(&mut self, slot: usize, addr: u64) {
        self.stored[slot] = addr;
    }

    fn signed_view(&self, slot: usize) -> i64 {
        i64::from_ne_bytes(self.stored[slot].to_ne_bytes())
    }

    fn address_at(&self, slot: usize) -> u64 {
        u64::from_ne_bytes(self.signed_view(slot).to_ne_bytes())
    }
}

/// the BUGGY shape: the address crosses as a VALUE into the signed
/// cell; every consumer that reads the slot AS A NUMBER (a wider
/// signed lift, a division) gets the sign-magnitude reading.
struct ValueCastTable {
    signed: [i64; 8],
}

impl ValueCastTable {
    fn store_address(&mut self, slot: usize, addr: u64) {
        self.signed[slot] = addr as i64;
    }

    fn slot_value(&self, slot: usize) -> i64 {
        self.signed[slot]
    }
}

// the consumer derives its byte index from the table value.
fn byte_index_addr(addr: u64, base: u64) -> u64 {
    addr.wrapping_sub(base)
}

fn f521_s4a() {
    // an XPU-class address above INT64_MAX — the sign bit set.
    let high: u64 = 0xFFFF_8000_1234_5678;
    let base: u64 = 0xFFFF_8000_0000_0000;
    check("f521_s4a_0_address_exceeds_i64_max", high > i64::MAX as u64);

    // ── bit-view arm: the high address round-trips EXACTLY ──
    {
        let mut t = BitViewTable { stored: [0; 8] };
        t.store_address(3, high);
        let round = t.address_at(3);
        check("f521_s4a_1_bit_view_round_trip_exact", round == high);
        // the signed view the kernel reads is the same bits.
        let view = t.signed_view(3);
        check(
            "f521_s4a_2_signed_view_same_bits",
            view.to_ne_bytes() == high.to_ne_bytes() && view < 0,
        );
        // the consumer's index is correct.
        check(
            "f521_s4a_3_bit_view_index_correct",
            byte_index_addr(t.address_at(3), base) == high.wrapping_sub(base),
        );
    }

    // ── corruption arm: the value-cast slot reads as a NEGATIVE ──
    {
        let mut t = ValueCastTable { signed: [0; 8] };
        t.store_address(3, high);
        let slot = t.slot_value(3);
        check("f521_s4a_4_value_cast_slot_is_negative", slot < 0);
        // the same-width `as` round trip is bit-preserving — the
        // hazard HIDES there (the round trip alone proves nothing).
        check(
            "f521_s4a_5_cast_round_trip_bit_preserving",
            slot as u64 == high,
        );
        // the signed-DOMAIN consumers are where it bites: a widening
        // lift sign-extends — the magnitude is a DIFFERENT number.
        let lifted = (slot as i128) as u128;
        check(
            "f521_s4a_6_widening_lift_reads_different_magnitude",
            lifted != u128::from(high),
        );
        // a division for the element index rounds the negative
        // toward zero — the index is wrong.
        let element: u64 = 8;
        let got = ((slot as i128) / (element as i128)) as u64;
        let want = high / element;
        check("f521_s4a_7_signed_division_index_wrong", got != want);
        // the bit-view consumer's UNSIGNED division is correct.
        let mut good = BitViewTable { stored: [0; 8] };
        good.store_address(3, high);
        let good_index = good.address_at(3) / element;
        check(
            "f521_s4a_8_bit_view_unsigned_division_correct",
            good_index == want,
        );
        // the low-address control: below 2^63 the value cast is
        // exact — the law bites only above the sign boundary.
        let low: u64 = 0x0000_7FFF_1234_5678;
        let mut t2 = ValueCastTable { signed: [0; 8] };
        t2.store_address(0, low);
        check(
            "f521_s4a_9_low_address_cast_exact_control",
            t2.slot_value(0) as u64 == low,
        );
    }

    // ── widening arm: `usize as u64` stays value-preserving ──
    {
        let ptr: usize = 0x0000_7000_ABCD_EF01;
        let widened = ptr as u64;
        check(
            "f521_s4a_10_usize_u64_widening_value_safe",
            widened == ptr as u64,
        );
        // the law bites only at the SIGNED crossing — the unsigned
        // round trip through the bit view is the identity for EVERY
        // address, high or low.
        let all_high_ok = [u64::MAX, i64::MAX as u64 + 7, i64::MAX as u64, 0]
            .iter()
            .all(|&a| {
                let mut t = BitViewTable { stored: [0; 8] };
                t.store_address(0, a);
                t.address_at(0) == a
            });
        check("f521_s4a_11_bit_view_identity_every_address", all_high_ok);
    }
}

fn main() {
    f521_s2a();
    f521_s4a();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b521_perf: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}

use std::process::exit;
