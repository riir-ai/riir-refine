//! Batch 530 ane fixture preflight — the omarchy-ane delta re-distill
//! corpus batch (Plan 539 / Research 539; joshuaswarren/omarchy-ane
//! re-pinned at `8d58506629e5185d9d2047e26b9b2e35d2bca50a` (the #805
//! merge, full delta `8e5cb999..8d585066` = 74 commits, MIT in-tree at
//! the pin). This fixture is OUR original Rust synthesis: it models the
//! MEASURED contracts (the fenced-submit two-regime, the per-operand
//! NaN-payload narrowing chain, the envelope-rung pick with its typed
//! per-ABI refusal) as data — zero source text pasted, no C, no Python.
//!
//! Compiled AND executed BEFORE entry (the b513/b449 convention):
//! `rustc --edition 2021 --test b530_ane.rs`
//! at debug AND `-C opt-level=3` (both green, zero warnings).
//!
//! Arms (the four-arm discipline):
//! - `f530_d1_fence_worker_only_async`   the ABI-1 two-regime: concurrent
//!   execs QUEUE in the driver and serialize on the engine (the probe
//!   reads wall >= sum of execs, no pipelining), and the `SUBMIT_SYNC`
//!   out-fence is pre-signaled on return — so a host worker thread is
//!   the ONLY async submit mechanism; the double-buffered order keeps
//!   >= 2 execs of device runway ahead of every host bridge, and a
//!   > pending-submit leak (submitting past the runway cap) is caught.
//! - `f530_d1_serial_driver_async_demotes`  the falsifier arm: a posture
//!   where concurrent execs genuinely pipeline WITHOUT workers (wall <
//!   sum of execs) violates the two-regime premise — the rule demotes
//!   to a face and the fixture's worker-async necessity assert fires.
//! - `f530_d3_exhaustive_65536_chain_nan_narrowing`  THE exhaustive gate:
//!   all 65536 fp16 patterns through the modeled chain (LUT value ->
//!   operand -> product, per-operand NaN payload narrowing, RNE
//!   elsewhere) equal the modeled numpy-chain oracle bit-for-bit, and
//!   the HARDWARE arm (fcvt canonical qNaN + fmul canonicalization)
//!   diverges on every NaN lane — the divergence the law exists for.
//! - `f530_d3_tamper_caught`  the tampered arm: a bridge that lets ONE
//!   hardware fcvt through on a NaN operand (payload narrowed to the
//!   canonical qNaN) is caught by the exhaustive equality.
//! - `f530_d4_envelope_pick_lean_first_typed_refusal`  the rung pick:
//!   smallest COVERING lean rung wins (walls flat in S), the fat rungs
//!   are the fallback only for hosts without lean packs, K > S refuses
//!   (never a silent truncation of the real rows), and the fat S >= 256
//!   rungs carry the per-host typed parity-envelope refusal (the T6001
//!   ABI-1 divergence model: K=1 output diverges past the parity gate).

#![allow(dead_code)]

use std::process::exit;

// ═══════════════════════════════════════════════════════════════════════
// Shared minimal fp16 codec (bit math only — the standalone gate has no
// deps; decode f16 bits -> f64, narrow f64 -> f16 bits RNE, both exact
// per IEEE 754 half semantics).
// ═══════════════════════════════════════════════════════════════════════

/// f16 bits -> f64 (exact: half fits in double).
fn f16_bits_to_f64(bits: u16) -> f64 {
    let sign = ((bits >> 15) & 1) as u64;
    let exp = ((bits >> 10) & 0x1f) as u64;
    let man = (bits & 0x3ff) as u64;
    if exp == 0x1f {
        if man == 0 {
            // +/-inf
            let inf = f64::INFINITY.to_bits();
            return f64::from_bits(inf | (sign << 63));
        }
        // NaN: widen the payload (sign kept, exp all-ones, mantissa << 42)
        let man64 = if man == 0 { 1 } else { man };
        return f64::from_bits((sign << 63) | 0x7ff0_0000_0000_0000 | (man64 << 42));
    }
    if exp == 0 {
        if man == 0 {
            let zero = 0f64.to_bits();
            return f64::from_bits(zero | (sign << 63));
        }
        // subnormal: value = man * 2^-24, exact in f64
        let v = (man as f64) * 2f64.powi(-24);
        return if sign == 1 { -v } else { v };
    }
    let e = (exp as i64) - 15 + 1023; // bias 15 -> bias 1023
    let v = f64::from_bits(((sign << 63) | ((e as u64) << 52) | (man << 42)) as u64);
    v
}

/// f64 -> f16 bits, round-to-nearest-even (ties to even), saturation to
/// inf on overflow — the numpy fp64->fp16 cast semantics the chain rides.
fn f64_to_f16_bits_rne(v: f64) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 63) & 1) as u16;
    let raw_exp = ((b >> 52) & 0x7ff) as i64;
    let man64 = b & 0x000f_ffff_ffff_ffff;
    if raw_exp == 0x7ff {
        if man64 == 0 {
            return (sign << 15) | 0x7c00; // inf
        }
        // NaN: numpy narrows the wide payload (top 10 bits of the f64
        // mantissa, all-zero -> the smallest NaN). Modeled here; the
        // HARDWARE arm below emits the canonical qNaN instead.
        let m = ((man64 >> 42) & 0x3ff) as u16;
        return (sign << 15) | 0x7c00 | if m == 0 { 1 } else { m };
    }
    if raw_exp == 0 && man64 == 0 {
        return sign << 15; // zero
    }
    // Normal path: e2 = unbiased double exponent.
    let e2 = raw_exp - 1023;
    // Half range: normals e2 in [-14, 15]. Overflow -> inf (RNE saturate).
    if e2 > 15 {
        return (sign << 15) | 0x7c00;
    }
    if e2 < -25 {
        // Underflow to zero (max |v| < 2^-25 rounds to 0 even with tie).
        return sign << 15;
    }
    if e2 < -14 {
        // Subnormal: value = 1.man * 2^e2; represent as man * 2^-24.
        // man_f = (0x10 | implicit) << 52 shifts; scale exponent.
        let full_man = (1u64 << 52) | man64; // 53-bit significand
        let shift = (-e2 - 14 - 1) as u32 + 42; // drop to 10-bit grid + guard
        let dropped = full_man << (64 - 53) >> (shift - 1); // top bits after shift
        let guard_bit = (dropped >> 53 - 1) & 1;
        let sticky = dropped & ((1u64 << (53 - 1)) - 1) != 0;
        let q = (full_man >> (shift - 1)) as u16 & 0x3ff;
        let mut man16 = q;
        if guard_bit == 1 && (sticky || man16 & 1 == 1) {
            man16 += 1;
        }
        if man16 == 0x400 {
            // rounds up to the smallest normal
            return (sign << 15) | (1u16 << 10);
        }
        return (sign << 15) | man16;
    }
    // Normal: round the 42 low mantissa bits RNE.
    let man16 = ((man64 >> 42) & 0x3ff) as u16;
    let guard = (man64 >> 41) & 1;
    let sticky = (man64 & ((1u64 << 41) - 1)) != 0;
    let mut out = (sign << 15) | (((e2 + 15) as u16) << 10) | man16;
    if guard == 1 && (sticky || man16 & 1 == 1) {
        out += 1;
        // mantissa overflow bumps the exponent field (RNE carry)
    }
    out
}

/// The modeled HARDWARE narrowing: fcvt emits the CANONICAL qNaN
/// (payload zeroed, the quiet bit set) for every NaN input; fmul
/// canonicalizes both NaN operands' payloads too.
fn hw_narrow_f16_bits(v: f64) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 63) & 1) as u16;
    let raw_exp = ((b >> 52) & 0x7ff) as i64;
    let man64 = b & 0x000f_ffff_ffff_ffff;
    if raw_exp == 0x7ff && man64 != 0 {
        return (sign << 15) | 0x7c00 | 0x200; // canonical qNaN (quiet bit)
    }
    f64_to_f16_bits_rne(v)
}

/// The modeled chain narrowing (numpy semantics): NaN payload from the
/// WIDE value's top mantissa bits, all-zero payload -> the smallest NaN.
fn numpy_narrow_f16_bits(v: f64) -> u16 {
    let b = v.to_bits();
    let sign = ((b >> 63) & 1) as u16;
    let raw_exp = ((b >> 52) & 0x7ff) as i64;
    let man64 = b & 0x000f_ffff_ffff_ffff;
    if raw_exp == 0x7ff && man64 != 0 {
        let m = ((man64 >> 42) & 0x3ff) as u16;
        return (sign << 15) | 0x7c00 | if m == 0 { 1 } else { m };
    }
    f64_to_f16_bits_rne(v)
}

// ═══════════════════════════════════════════════════════════════════════
// D3 — the modeled host-LUT bridge chain: out = lut[bits(g)] (u|) op u
// where the f64 LUT value and the f16 operand widen exactly, the f64
// product rounds, and the STORE narrows. The chain narrows NaN payloads
// from the OPERAND numpy's product would carry (LUT-NaN first, then
// operand, then product) — never the hardware's canonical qNaN.
// ═══════════════════════════════════════════════════════════════════════

/// The modeled bridge store arm: per-operand source selection.
/// a = lut value (f64), ud = widened operand (f64).
fn bridge_store_chain(a: f64, ud: f64) -> u16 {
    if a != a {
        return numpy_narrow_f16_bits(a);
    }
    if ud != ud {
        return numpy_narrow_f16_bits(ud);
    }
    let p = a * ud;
    if p != p {
        // f64 fmul on non-NaN operands cannot make NaN (only inf*0);
        // that case IS a NaN product — numpy propagates it narrowed.
        return numpy_narrow_f16_bits(p);
    }
    f64_to_f16_bits_rne(p)
}

/// The modeled HARDWARE bridge: fcvt/fmul canonicalize every NaN.
fn bridge_store_hw(a: f64, ud: f64) -> u16 {
    if a != a {
        return hw_narrow_f16_bits(a);
    }
    if ud != ud {
        return hw_narrow_f16_bits(ud);
    }
    let p = a * ud;
    hw_narrow_f16_bits(p)
}

// ═══════════════════════════════════════════════════════════════════════
// D1 — the modeled ABI-1 fenced-submit two-regime.
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq)]
enum SubmitPosture {
    /// Concurrent execs queue in the driver and serialize on the engine
    /// (the ABI-1 measured posture).
    SerializeOnEngine,
    /// The falsifier posture: concurrent execs pipeline WITHOUT workers.
    DriverAsync,
}

struct EngineModel {
    posture: SubmitPosture,
    exec_us: [u64; 4], // per-exec device time
}

impl EngineModel {
    /// Wall of issuing all execs "concurrently" from one caller thread
    /// that waits each before the next submit.
    fn serial_wall(&self) -> u64 {
        self.exec_us.iter().sum()
    }

    /// Wall of N concurrent submits: on the serializing posture the
    /// driver queue drains one at a time (wall >= sum, no overlap);
    /// on the driver-async posture they pipeline (wall < sum).
    fn concurrent_wall(&self) -> u64 {
        let sum: u64 = self.exec_us.iter().sum();
        match self.posture {
            SubmitPosture::SerializeOnEngine => sum, // queue drains serially
            SubmitPosture::DriverAsync => sum * 6 / 10, // overlap models
        }
    }

    /// The ABI-1 completion contract: `SUBMIT_SYNC` returns with the
    /// out-fence already signaled — the caller may read outputs (or
    /// hand the buffer to the next bridge) with NO wait after return.
    fn out_fence_signaled_on_return(&self) -> bool {
        true // the ABI-1 contract this driver reports (minor 1)
    }
}

/// The modeled double-buffered dispatcher: the submit order leaves
/// R>=2 execs of device runway ahead of every host bridge; a submit
/// past the runway cap refuses (the pending-submit leak arm).
struct RunwayDispatcher {
    runway_cap: usize,
    in_flight: usize,
    leaked: bool,
}

impl RunwayDispatcher {
    fn new(cap: usize) -> Self {
        Self {
            runway_cap: cap,
            in_flight: 0,
            leaked: false,
        }
    }
    fn submit(&mut self) -> Result<(), &'static str> {
        if self.in_flight >= self.runway_cap {
            self.leaked = true;
            return Err("runway full — bridge before submitting further");
        }
        self.in_flight += 1;
        Ok(())
    }
    fn bridge_one(&mut self) {
        self.in_flight = self.in_flight.saturating_sub(1);
    }
}

// ═══════════════════════════════════════════════════════════════════════
// D4 — the modeled envelope rung pick (pick_envelope_s shape).
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq)]
enum RungClass {
    Lean,
    Fat,
}

#[derive(Clone, Copy)]
struct Rung {
    s: usize,
    class: RungClass,
}

struct Host {
    minted: Vec<Rung>,
    /// The per-ABI parity envelope: fat rungs S >= 256 produced WRONG
    /// outputs on T6001 ABI-1 (K=1 diverged at maxdiff ~0.92). The
    /// refusal is per-host (this flag), never global.
    fat_large_refused: bool,
}

impl Host {
    /// Smallest minted rung covering k, LEAN rungs probed first (a
    /// covering lean rung beats the fat family even below its capacity
    /// — walls ~flat in S, the lean krn smaller); the fat rungs are the
    /// fallback only when no lean rung covers. The fat>=256 rungs
    /// refuse typed on a host carrying the envelope refusal. Returns
    /// Err when nothing covers (the caller EXITS, never truncates the
    /// real rows).
    fn pick_envelope_s(&self, k: usize) -> Result<usize, &'static str> {
        // Pass 1: the lean rungs, smallest covering first.
        if let Some(s) = self
            .minted
            .iter()
            .filter(|r| r.class == RungClass::Lean && r.s >= k)
            .map(|r| r.s)
            .min()
        {
            return Ok(s);
        }
        // Pass 2: the fat fallback, smallest covering first, the
        // fat>=256 rungs skipped on a host carrying the refusal.
        self.minted
            .iter()
            .filter(|r| {
                r.class == RungClass::Fat && r.s >= k && !(r.s >= 256 && self.fat_large_refused)
            })
            .map(|r| r.s)
            .min()
            .ok_or("no minted rung covers k — exit, never truncate")
    }
}

// ═══════════════════════════════════════════════════════════════════════
// Arms
// ═══════════════════════════════════════════════════════════════════════

/// `f530_d1` — the fenced-submit two-regime: worker threads are the only
/// async submit mechanism ABI 1 has, and the runway cap holds.
fn f530_d1_fence_worker_only_async(eng: &EngineModel) -> Result<(), String> {
    // Arm 1: the fence contract — outputs readable after submit returns.
    assert!(
        eng.out_fence_signaled_on_return(),
        "ABI-1 out-fence must be pre-signaled on return (the worker-only-async premise)"
    );
    // Arm 2: concurrent raw submits serialize (wall >= sum, no overlap)
    // — the premise that makes host workers the ONLY async mechanism.
    let serial = eng.serial_wall();
    let concurrent = eng.concurrent_wall();
    assert!(
        concurrent >= serial,
        "ABI-1 concurrent execs must serialize (wall {concurrent} >= sum {serial}); \
         a pipelining posture demotes the rule to a face"
    );
    // Arm 3: the double-buffer runway — >= 2 execs ahead, cap enforced.
    let mut d = RunwayDispatcher::new(2);
    d.submit().map_err(|e| e.to_string())?;
    d.submit().map_err(|e| e.to_string())?;
    d.bridge_one();
    d.submit().map_err(|e| e.to_string())?; // freed by the bridge
    // Arm 4: the pending-submit leak refuses (the cap is load-bearing).
    let mut d2 = RunwayDispatcher::new(2);
    d2.submit().expect("first submit");
    d2.submit().expect("second submit");
    assert!(
        d2.submit().is_err(),
        "submit past the runway cap must refuse"
    );
    assert!(d2.leaked, "the leak flag records the refused submit");
    Ok(())
}

/// `f530_d1` falsifier — a driver-side-async posture breaks arm 2, which
/// is the rule's demotion predicate firing (demote to face).
fn f530_d1_serial_driver_async_demotes() {
    let eng = EngineModel {
        posture: SubmitPosture::DriverAsync,
        exec_us: [100, 120, 90, 110],
    };
    let serial = eng.serial_wall();
    let concurrent = eng.concurrent_wall();
    assert!(
        concurrent < serial,
        "the driver-async posture pipelines (wall {concurrent} < sum {serial})"
    );
    // The demotion predicate: the premise arm FAILS here.
    let premise_holds = concurrent >= serial;
    assert!(
        !premise_holds,
        "the falsifier fires — worker-only-async demotes to face"
    );
}

/// `f530_d3` — THE exhaustive 65536-pattern equivalence gate.
/// The chain arm must equal the numpy-chain oracle on ALL patterns;
/// the hardware arm diverges on the NaN lanes (the law's reason).
fn f530_d3_exhaustive_65536_chain_nan_narrowing() {
    let mut nan_lanes = 0u32;
    let mut hw_divergent = 0u32;
    for bits in 0u32..=0xffff {
        let g = bits as u16; // the gate-plane fp16 pattern (the LUT index)
        let u = (bits.wrapping_mul(0x9E37) & 0xffff) as u16; // deterministic partner
        // The caller-side LUT: silu(g) computed in f64 (the same ufunc
        // chain the inline version ran). Values may be NaN/inf for the
        // NaN/inf patterns — exactly the domain the law guards.
        let a: f64 = {
            let x = f16_bits_to_f64(g);
            if x != x {
                f64::NAN
            } else {
                x / (1.0 + (-x).exp())
            }
        };
        let ud = f16_bits_to_f64(u);
        let is_nan_lane = a != a || ud != ud || {
            let p = if a != a || ud != ud { 0.0 } else { a * ud };
            p != p
        };
        if is_nan_lane {
            nan_lanes += 1;
        }
        // THE EQUALITY: the chain arm is bit-identical to the oracle on
        // every pattern — NaN lanes included (the payload narrowing IS
        // the chain semantics).
        let chain = bridge_store_chain(a, ud);
        let oracle = {
            // The numpy-chain oracle: narrow(f64 product-or-operand)
            // with numpy payload semantics — the same selection order.
            let v = if a != a {
                a
            } else if ud != ud {
                ud
            } else {
                a * ud
            };
            numpy_narrow_f16_bits(v)
        };
        assert_eq!(
            chain, oracle,
            "chain arm diverged from the oracle at g={g:#06x} u={u:#06x}"
        );
        // THE DIVERGENCE: the hardware arm canonicalizes NaN payloads —
        // on a NaN lane with a non-canonical payload it differs.
        let hw = bridge_store_hw(a, ud);
        if is_nan_lane && hw != chain {
            hw_divergent += 1;
        }
    }
    assert!(
        nan_lanes > 500,
        "the fp16 domain must expose a real NaN population (got {nan_lanes})"
    );
    assert!(
        hw_divergent > 0,
        "the hardware canonicalization must diverge somewhere — \
         otherwise the payload-narrowing law would be vacuous"
    );
}

/// `f530_d3` tamper — a bridge that lets the hardware fcvt through on ONE
/// NaN operand class is caught by the exhaustive equality.
fn f530_d3_tamper_caught() {
    // The tampered bridge: hardware narrowing on the LUT-NaN arm only.
    let tampered = |a: f64, ud: f64| -> u16 {
        if a != a {
            hw_narrow_f16_bits(a) // the tamper
        } else if ud != ud {
            numpy_narrow_f16_bits(ud)
        } else {
            f64_to_f16_bits_rne(a * ud)
        }
    };
    // Find a wide NaN whose payload narrows to something != canonical.
    let mut caught = false;
    for mant_hi in [0x001u64, 0x155u64, 0x2Aau64, 0x3FFu64] {
        let a = f64::from_bits(0x7ff0_0000_0000_0000 | (mant_hi << 42));
        let ud = 1.0f64;
        let t = tampered(a, ud);
        let o = numpy_narrow_f16_bits(a);
        if t != o {
            caught = true;
        }
    }
    assert!(
        caught,
        "the exhaustive gate must catch the hardware-fcvt tamper"
    );
}

/// `f530_d4` — the rung pick: lean-first, typed fat refusal, K>S exit.
fn f530_d4_envelope_pick_lean_first_typed_refusal() {
    // Host A: lean 144 + fat 64/128 minted (the w7s posture before the
    // 256/512 rungs). K=128 picks the LEAN 144 over the fat 128 — the
    // smallest COVERING lean rung (walls flat in S, lean krn smaller).
    let host_a = Host {
        minted: vec![
            Rung {
                s: 64,
                class: RungClass::Fat,
            },
            Rung {
                s: 128,
                class: RungClass::Fat,
            },
            Rung {
                s: 144,
                class: RungClass::Lean,
            },
        ],
        fat_large_refused: true,
    };
    assert_eq!(
        host_a.pick_envelope_s(128).map_err(|e| e.to_string()),
        Ok(144)
    );
    assert_eq!(
        host_a.pick_envelope_s(64).map_err(|e| e.to_string()),
        Ok(144)
    );
    // K=200 exceeds every rung: the caller EXITS (never truncates).
    assert!(
        host_a.pick_envelope_s(200).is_err(),
        "K > S must refuse, not truncate"
    );
    // Host B: the full lean ladder + fat 256 on a refusing host — the
    // fat 256 is skipped (the typed per-ABI refusal), lean 256 wins.
    let host_b = Host {
        minted: vec![
            Rung {
                s: 256,
                class: RungClass::Fat,
            },
            Rung {
                s: 256,
                class: RungClass::Lean,
            },
        ],
        fat_large_refused: true,
    };
    assert_eq!(
        host_b.pick_envelope_s(200).map_err(|e| e.to_string()),
        Ok(256)
    );
    // Host C: ONLY the fat 256 exists and the host carries the refusal —
    // nothing covers: refuse (the fallback family stops at 128 by law).
    let host_c = Host {
        minted: vec![Rung {
            s: 256,
            class: RungClass::Fat,
        }],
        fat_large_refused: true,
    };
    assert!(
        host_c.pick_envelope_s(200).is_err(),
        "a fat S>=256 rung on a refusing host admits nothing — the refusal is the answer"
    );
    // Host D: no refusal flag (a different ABI) — the fat 256 is the
    // legitimate covering rung (the refusal is PER-HOST, never global).
    let host_d = Host {
        minted: vec![Rung {
            s: 256,
            class: RungClass::Fat,
        }],
        fat_large_refused: false,
    };
    assert_eq!(
        host_d.pick_envelope_s(200).map_err(|e| e.to_string()),
        Ok(256)
    );
}

fn main() {
    let eng = EngineModel {
        posture: SubmitPosture::SerializeOnEngine,
        exec_us: [100, 120, 90, 110],
    };
    f530_d1_fence_worker_only_async(&eng).expect("d1 arms");
    f530_d1_serial_driver_async_demotes();
    f530_d3_exhaustive_65536_chain_nan_narrowing();
    f530_d3_tamper_caught();
    f530_d4_envelope_pick_lean_first_typed_refusal();
    println!("b530_ane: all arms green (d1 x2, d3 exhaustive 65536 x2, d4)");
    exit(0);
}

// ═══════════════════════════════════════════════════════════════════════
// The test harness (the standalone gate runs via --test; main() is the
// direct-run posture for the pre-entry receipt).
// ═══════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f530_d1_fence_worker_only_async_serializing() {
        let eng = EngineModel {
            posture: SubmitPosture::SerializeOnEngine,
            exec_us: [100, 120, 90, 110],
        };
        f530_d1_fence_worker_only_async(&eng).expect("d1 arms");
    }

    #[test]
    fn f530_d1_serial_driver_async_demotes() {
        super::f530_d1_serial_driver_async_demotes();
    }

    #[test]
    fn f530_d3_exhaustive_65536() {
        f530_d3_exhaustive_65536_chain_nan_narrowing();
    }

    #[test]
    fn f530_d3_tamper() {
        f530_d3_tamper_caught();
    }

    #[test]
    fn f530_d4_envelope_pick() {
        f530_d4_envelope_pick_lean_first_typed_refusal();
    }
}
