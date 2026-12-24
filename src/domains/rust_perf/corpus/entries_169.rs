//! Batch 521 — the 12-14b delta-sweep staged remainder pool `rust_perf`
//! half (`entries_169`; Plan 497): the tuner-catalog admission law (S2
//! — a default-off switch enrolled in a tuner/benchmark catalog arrives
//! WITH its exactness evidence: the reviewed class identity + the
//! forced-path equality row with its `saw_on` witness, and the catalog
//! carries the class invariants that keep the whole enrollment set
//! honest) and the u64 bit-view address law (S4 — an address above 2^63
//! crossing into a signed-typed table slot crosses as BITS, a
//! same-width reinterpretation, never as a value cast whose
//! sign-magnitude reading indexes garbage).
//!
//! Sources: `ashhart/tensorfold` @ `52fd096b…` (Apache-2.0, S2 — the tune
//! enroll exactness evidence) and `vllm-project/vllm` @ `84987bf…`
//! (#73558, Apache-2.0, S4 — the unsigned KV checksum layer
//! addresses). T0 clones `.raw/b521-tensorfold` (HEAD `cbb2e25b`, pin
//! `fb7791df`) + `.raw/b521-vllm` (HEAD `bded28aa`, pin `edc3932`)
//! 2026-12-14; every quote below byte-verified at its pin via
//! `git show`. NOTHING INVENTED: the fixture arms ARE the fixture
//! surface — every rule here is suggestion-only decision content
//! (NotBenchable-by-domain/-by-model: the wins live in a Zig
//! tuner-catalog admission test and a Python KV-checksum worker's
//! typed table — no axis the Rust validator hosts; the Batch-136
//! annotation class). Fixture: `fixtures/b521_perf_fixtures.rs`
//! (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub fn b521_rules() -> Vec<PerfRule> {
    vec![
        // ── S2: a default-off switch enrolled in a tuner catalog
        // arrives WITH its exactness evidence — class identity +
        // forced-path equality + the saw_on witness ──
        // Source: tensorfold @ 52fd096b, Apache-2.0 (root LICENSE at the pin fb7791df, read first-hand this batch).
        PerfRule {
            rule_id: "tune-knob-enrollment-carries-exactness-evidence".to_string(),
            name: "Enroll a default-off tuner knob only with its exactness evidence".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// buggy_code: the tuner catalog admits ANY default-off switch
// flagged for measurement — no exactness evidence is required at
// enrollment, so a knob whose forced-on output DIFFERS from the
// default sits in the catalog reading as inert while every
// benchmark arm that sets it silently measures a different program.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exactness {
    /// the switch changes the output (affects the result order).
    OrderAffecting,
    /// the switch preserves the output (safe to A/B by bits).
    OrderPreserving,
}

#[derive(Clone, Debug)]
pub struct Knob {
    pub name: &'static str,
    pub default: &'static str,
    pub exactness: Exactness,
}

#[derive(Default)]
pub struct TuneCatalog {
    pub knobs: Vec<Knob>,
}

impl TuneCatalog {
    // THE DEFECT: enrollment is a push with NO evidence gate — a
    // switch whose forced path changes the result is cataloged
    // order-preserving on the author's word alone, and the tuner
    // benches it as an A/B over identical programs.
    pub fn enroll(&mut self, knob: Knob) {
        self.knobs.push(knob);
    }
}

// the measured pass the knob gates — forced ON it takes the
// experimental path and the result differs.
pub fn measured_pass(x: u64, knob_on: bool) -> u64 {
    if knob_on {
        x.rotate_left(1) ^ 0x9e37
    } else {
        x.rotate_left(1)
    }
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: enrollment REFUSES typed unless the knob carries
// BOTH pieces of evidence — (a) the reviewed class identity (every
// reviewed row classes the switch identical to default) and (b) a
// forced-path row proving forced-on output EQUALS default, with a
// `saw_on` witness that the on-path actually executed. The one
// experimental exception must be NAMED and registry-excluded, and
// the catalog invariants keep the whole set honest.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exactness {
    OrderAffecting,
    OrderPreserving,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evidence {
    /// (a) reviewed class identity: every reviewed row classes the
    /// switch IDENTICAL to default (rows > 0 required).
    ClassIdentity { reviewed_rows: usize },
    /// (b) forced-path equality: forced-on output EQUALS default.
    /// `saw_on` is the witness that the on-path actually executed —
    /// a row that never fired proves nothing.
    ForcedPathEquality { equal: bool, saw_on: bool },
}

#[derive(Clone, Debug)]
pub struct Knob {
    pub name: &'static str,
    pub default: &'static str,
    pub exactness: Exactness,
    pub evidence: Vec<Evidence>,
    /// the NAMED experimental exception (registry-excluded by name).
    pub experimental: bool,
}

#[derive(Debug, PartialEq)]
pub enum EnrollError {
    /// no reviewed class identity — the class claim is unproven.
    MissingClassIdentity,
    /// no forced-path equality row — the switched path is unproven.
    MissingForcedPath,
    /// the forced-path row exists but the on-path never executed.
    SawOnWitnessMissing,
    /// the forced path ran and the outputs differ.
    ForcedPathDiffers,
    /// an experimental knob not named in the registry exclusion.
    UnnamedExperimental,
}

pub struct TuneCatalog {
    pub knobs: Vec<Knob>,
    /// the registry's named exclusions (the experimental set).
    registry_excluded: Vec<&'static str>,
}

impl TuneCatalog {
    pub fn new(registry_excluded: &[&'static str]) -> Self {
        Self { knobs: Vec::new(), registry_excluded: registry_excluded.to_vec() }
    }

    // the admission gate: BOTH pieces of evidence, the witness
    // load-bearing, the exception named.
    pub fn enroll(&mut self, knob: Knob) -> Result<(), EnrollError> {
        if knob.experimental && !self.registry_excluded.contains(&knob.name) {
            return Err(EnrollError::UnnamedExperimental);
        }
        let class = knob.evidence.iter().any(|e| {
            matches!(e, Evidence::ClassIdentity { reviewed_rows } if *reviewed_rows > 0)
        });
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
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the source is a Zig tuner-catalog admission test (the win is an ADMISSION discipline over measurement honesty, no latency axis the Rust validator prices; the dial9/Batch-136 annotation class). SOURCE: ashhart/tensorfold @ 52fd096b \"tune: enroll four reviewed-identical default-off switches in the exact catalog\", Apache-2.0 (root LICENSE at the pin, read first-hand) — the commit body, verbatim at the pin: \"An audit of the default-off switches across the CUDA, Metal, HIP and serve paths found four with two independent pieces of exactness evidence that the tune catalog did not offer\" + \"They are cataloged order-preserving with candidates 0 and 1, so a tuner can measure them; nothing changes unless one is set.\" THE ATOMS (verified at the pin, zig/src/core/tune_enroll_test.zig — the new 91-line host-test file): (a) THE CLASS-IDENTITY TEST (:33 \"tune enrollments: each is an order-preserving 0/1 knob whose every reviewed row is class identical\") — every enrollment's reviewed profile rows carry `profile.Class.identical`, rows > 0 required, and the knob is an order-preserving 0/1 (`expectEqual(tune_catalog.ExactnessClass.order_preserving, k.exactness)` + candidates {\"0\",\"1\"}); (b) THE FORCED-PATH TEST (:50 \"tune enrollments: the forced-path rows default them off and expect the switched path to equal it\") — the forced-path family row defaults the switch to \"0\" and EVERY alternative expects `forced.Expect.equal`, with `var saw_on = false; ... if (std.mem.eql(u8, alt.value orelse \"\", \"1\")) saw_on = true; ... try std.testing.expect(saw_on);` (:56/:61) — THE ON-PATH WITNESS IS LOAD-BEARING: a forced-path table that never actually exercised the switched value proves nothing; (c) THE CATALOG INVARIANTS (:65 \"tune catalog: no order-preserving candidate is a forced path expected to differ\" with `expect(checked >= 10)` — the invariant is scanned over the WHOLE catalog, not spot-checked; :80 \"an order-preserving knob with a reviewed row is reviewed identical, but for the named exception\") — the ONE experimental exception is NAMED in the test source (`const reviewed_otherwise = [_][]const u8{\"TF_CACHE_EVICT\"};` :20) and the exact registry must keep it out; (d) THE ROWS (zig/src/platform/tune_catalog.zig:86-90) — four knobs cataloged `order_preserving` with the marker comment \"default-off, reviewed identical, with forced-path or host byte-equality evidence (core/tune_enroll_test.zig)\" pointing AT the evidence file (the row and its evidence are one unit). THE LAW: a default-off switch enrolled in a tuner/benchmark catalog must arrive WITH its exactness evidence — the reviewed class identity (class-identical to default in every reviewed configuration) PLUS a forced-path row proving forced-on output EQUALS default with a `saw_on` witness that the on-path actually executed — and the catalog carries the class invariants that keep the whole enrollment set honest (no order-preserving candidate is a forced path expected to differ; the experimental exception is named and registry-excluded). Without the evidence pair an enrolled knob can bias the benchmark while reading as inert: the tuner benches it as an A/B over identical programs when the switched path measures a different one. REGIME: autotuner/tuning catalogs, benchmark feature-flag matrices, A/B harnesses whose arms are selected by default-off switches, any measurement surface that admits knobs by registration. ANTI-REGIMES: knobs already classed order-affecting (the catalog expects the difference — the evidence law is for the order-preserving claim); forced-path families whose alternatives cannot run in CI (the saw_on witness is what keeps a never-executed row from lying); one-off manual benches (the invariant scan is a catalog property, not a single-run property). ADJACENT (compose, cite never merge): the env-law family (kernel_opt gpu_192 wide-load/env-clause rules) owns the DEMOTE/refuse SPELLINGS of a switch at runtime — THIS owns the tuner-CATALOG ADMISSION discipline (evidence-at-enrollment), compose both directions; `calibration-probe-swept-band-single-point-outlier` (entries_94) owns the probe-BAND axis of measurement honesty (compose); `score-is-lower-median-pair-never-mean` (entries_96) owns the score-SELECTION axis (compose); `acceptance-band-derived-from-own-axis-measured-cv` (entries_99) owns the band-derivation axis (compose). UPSTREAM: the source's own landed fix at the pin — decision content, never a PR. Fixture: fixtures/b521_perf_fixtures.rs f521_s2a (the admit arm: a knob carrying BOTH evidences with saw_on=true enrolls; the refuse arms: class-only, unevidenced, saw_on=false, forced-path-differs each refuse TYPED; the exception arm: an experimental knob refuses unless registry-excluded BY NAME; the hazard arm: the ungated catalog admits a knob whose forced-on output differs — the bias the law prevents). Plan 497 / Batch 521 (the 12-14b delta-sweep staged remainder pool).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── S4: an address above 2^63 crosses into a signed-typed
        // table slot as BITS (same-width reinterpretation), never as
        // a value cast ──
        // Source: vllm @ 84987bf #73558, Apache-2.0.
        PerfRule {
            rule_id: "u64-bit-view-address-table".to_string(),
            name: "Cross an above-2^63 address into a signed table slot as bits, never a value cast".to_string(),
            category: "layout".to_string(),
            buggy_code: r#"// buggy_code: layer addresses are collected into the table the
// kernel reads as signed — the address crosses as a VALUE (`as i64`).
// The same-width cast round trip is bit-preserving, so the hazard
// HIDES there — it bites at every SIGNED-DOMAIN consumer: a widening
// lift sign-extends the negative slot into a different magnitude, and
// a division for the element index rounds the wrong way.
#![allow(dead_code)]

pub struct LayerTable {
    /// the signed-typed table the kernel expects (i64 slots).
    pub signed: [i64; 8],
}

impl LayerTable {
    // THE DEFECT: the address crosses as a VALUE — the slot now
    // holds a NEGATIVE number for any address above 2^63.
    pub fn store_address(&mut self, slot: usize, addr: u64) {
        self.signed[slot] = addr as i64;
    }

    pub fn slot_value(&self, slot: usize) -> i64 {
        self.signed[slot]
    }
}

// consumer A: lifts the slot into the wider signed domain — the
// sign bit becomes magnitude bits, a DIFFERENT number.
pub fn widen(table: &LayerTable, slot: usize) -> u128 {
    (table.slot_value(slot) as i128) as u128
}

// consumer B: divides the slot for the element index — a negative
// value rounds toward zero, the index is wrong.
pub fn element_index(table: &LayerTable, slot: usize, element: u64) -> u64 {
    ((table.slot_value(slot) as i128) / (element as i128)) as u64
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the address crosses as BITS — stored in an unsigned
// cell and reinterpreted SAME-WIDTH for the signed view the kernel
// expects (`i64::from_ne_bytes(addr.to_ne_bytes())` in,
// `u64::from_ne_bytes(slot.to_ne_bytes())` out); the value stays
// canonical in the unsigned cell, and every consumer reads the
// ADDRESS back and does UNSIGNED arithmetic. The widening
// `usize as u64` stays value-safe (usize fits u64); the law bites
// only at the SIGNED crossing.
#![allow(dead_code)]

pub struct LayerTable {
    /// the canonical UNSIGNED storage — addresses keep their bits.
    pub stored: [u64; 8],
}

impl LayerTable {
    pub fn store_address(&mut self, slot: usize, addr: u64) {
        self.stored[slot] = addr;
    }

    /// the signed VIEW the kernel expects — a same-width bit
    /// reinterpretation, never a value cast.
    pub fn signed_view(&self, slot: usize) -> i64 {
        i64::from_ne_bytes(self.stored[slot].to_ne_bytes())
    }

    pub fn address_at(&self, slot: usize) -> u64 {
        u64::from_ne_bytes(self.signed_view(slot).to_ne_bytes())
    }
}

// the consumer reads the ADDRESS back (bits) and divides UNSIGNED.
pub fn element_index(table: &LayerTable, slot: usize, element: u64) -> u64 {
    table.address_at(slot) / element
}
"#
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-model — the source is a PYTHON KV-checksum worker (the validator prices Rust deltas; the B424 Python-source precedent), the law portable to Rust as the from_ne_bytes bit-reinterpretation at the typed boundary, the win metric the misindex class it removes (a correctness class, not a latency axis). SOURCE: vllm-project/vllm @ 84987bf \"[CI][Bugfix] Preserve unsigned KV checksum layer addresses (#73558)\", Apache-2.0 — the in-code comment, verbatim at the pin (vllm/distributed/kv_transfer/kv_checksum/worker.py:91-92): \"XPU addresses may exceed INT64_MAX. Preserve their bits while exposing the signed table expected by the kernel.\" THE ATOMS (verified at the pin): (a) THE BITS CROSSING — the layer-address table stores `view.pieces.data_ptr()` (:95) in `dtype=torch.uint64` (:98) then `.view(torch.int64)` (:100) — a SAME-WIDTH bit reinterpretation (torch's .view(dtype) of equal itemsize reinterprets bits, it does not convert values), so the kernel's signed table reads the exact address bits and the u64 cell keeps the value canonical; (b) THE CONSUMER — the Triton `_layers_checksum_kernel` (kv_checksum/kernels.py:16) launched at worker.py:121-123 reads the signed view; (c) THE FAILURE CLASS THE FIX REMOVES — the prior `dtype=torch.int64` tensor was a VALUE conversion: a data_ptr above INT64_MAX (2^63) does not fit a signed cell (the CI caught the class), and any consumer doing SIGNED-domain work on such a slot (a widening lift sign-extends it into a different magnitude, a division rounds toward zero) reads a different number. THE LAW: an address or pointer value that may exceed 2^63 crossing INTO a table/ABI slot typed signed must cross as BITS — a same-width bit reinterpretation (Rust: `i64::from_ne_bytes(u64.to_ne_bytes())` forward, `u64::from_ne_bytes(i64.to_ne_bytes())` back; the canonical value stays in an unsigned cell) — never as a VALUE conversion that hands the signed cell to consumers reading it as a magnitude (`as i64` on a value above i64::MAX reinterprets the sign bit; the same-width cast round trip is bit-preserving so the hazard hides there, and bites at the signed-domain consumer); the widening `usize as u64` direction stays value-safe (usize fits u64 on the target), the law bites only at the SIGNED crossing. REGIME: device-pointer/address tables, FFI/ABI slots typed signed over pointer-width values, checksum/verify kernels fed addresses through typed tables, cross-language boundaries where one side's integer is unsigned and the other's signed. ANTI-REGIMES: addresses guaranteed below 2^63 by the allocator (the cast is exact — the law is for the may-exceed case); same-width unsigned-to-unsigned moves (no reinterpretation needed); consumers that never reconstruct the address (a signed accumulator digest may hold wrapped bits legitimately — the law is about INDEX/pointer reconstruction). ADJUDICATIONS (dedup verified at THIS batch's HEAD, 3+ vocabularies — 'from_ne_bytes|reinterpret|bit.view', 'uint64|INT64_MAX|address.*slot', 'as i64|pointer.*cast|bit pattern' over rust_perf + kernel_opt + sec): `i64-index-promote-before-stride-multiply` (gpu_149) owns the promote-BEFORE-multiply ARITHMETIC ladder (32-bit index math wrapping inside a kernel — THIS owns the BITS-vs-VALUE crossing at a TYPED TABLE boundary, compose both directions: the promote fixes the arithmetic, the bit-view fixes the crossing); `packed-field-silent-overflow-wrong-key` the silent-bit-loss cousin (compose); the sec signed/unsigned family cited (the signed-decode trust axis, distinct); entries_139/entries_04's from_ne_bytes sites are folded-load hashing (incidental — not a crossing owner). UPSTREAM: the source's own landed fix at the pin (#73558) — decision content, never a PR. Fixture: fixtures/b521_perf_fixtures.rs f521_s4a (the bit-view arm: a high address (> 2^63) round-trips EXACTLY through the signed view and the unsigned index is correct; the corruption arm: the value-cast slot is NEGATIVE, the same-width cast round trip is bit-preserving (the hazard hides there), the widening lift reads a different magnitude and the signed division's index is wrong while the bit-view consumer's unsigned division is correct; the low-address control: below 2^63 the cast is exact; the widening arm: `usize as u64` stays value-preserving). Plan 497 / Batch 521 (the 12-14b delta-sweep staged remainder pool).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
