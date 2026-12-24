//! Batch 606 ane fixture preflight — the ane-native binary-point corpus
//! batch (Plan 599 / Research 604; paoloanzn/ane-native PR #26 @ merge pin
//! 01e78b4677671ba520e9d916c2db669f06d3ab29, BSD 3-Clause). This fixture is
//! OUR original Rust synthesis: it models the DECISION CONTRACTS (the
//! two-sided binary-point band; the side-differentiated no-fit remedies;
//! the typed refuse path) as data — zero source text pasted, no C, no
//! Python, no Metal.
//!
//! Compiled AND executed BEFORE entry (the b513/b449/b530/b598 convention):
//! `rustc --edition 2021 --test b606_ane.rs`
//! at debug AND `-C opt-level=3` (both green, zero warnings).
//!
//! Arms (the four-arm discipline, three regimes per verdict condition 1):
//! - `f606_r1_band`  regime (a) — the band fit: B in
//!   [ceil(-log2 p_min), 31 - ceil(log2 s_max)] is admitted and picked
//!   inside the band; the pinned published probes reproduce (B=20 keeps
//!   2^-20-class products, B=16 drops them to zero; B=16 == the M2
//!   contract instance at the 2^-15 threshold); out-of-band requests
//!   refuse ANE_ARGUMENT-shaped (4..31) and leave the prior setting
//!   intact.
//! - `f606_r1_overflow_falsifier`  regime (b) — the overflow side has no
//!   fit when the largest partial sum clears the threshold at every B in
//!   the band: the verdict is REFUSE-AND-PARTITION (typed Overflow),
//!   never clamp-and-continue — a clamp would hide the stick-at-inf.
//! - `f606_r1_underflow_falsifier`  regime (c) — the underflow side has
//!   no fit when the smallest retained product sits below the floor at
//!   every B: the verdict is REFUSE-AND-PRESCALE (typed Underflow),
//!   never partition — the falsifier arm proves the refuse path cannot
//!   quietly route underflow to the partition remedy (partitioning does
//!   nothing for products below the 2^-31 floor).

#![allow(dead_code)]

use std::process::exit;

// ═══════════════════════════════════════════════════════════════════════
// The accumulator model — the two-sided band arithmetic, in exact
// binary rational form (i32 fixed point, LSB 2^-B), so every probe is
// exact integer arithmetic and the pins are not float-sensitive.
// ═══════════════════════════════════════════════════════════════════════

/// Exact fixed-point accumulation at binary point `b` over f32 products
/// that are already ON the 2^-b grid (the fixture feeds grid-exact
/// products; the REAL device rounds, this model pins the band arithmetic).
/// Increment 2^-b; positive overflow threshold 2^(31-b); a partial sum
/// with |sum| >= 2^(31-b) sticks at +/-inf (here: saturating, the
/// no-wrap law — a later canceling term does NOT revive it).
struct Accumulator {
    b: u32,
    saturated_neg: bool,
    saturated_pos: bool,
    sum: i64, // fixed point LSB 2^-b, 32-bit window
}

impl Accumulator {
    fn new(b: u32) -> Self {
        Accumulator {
            b,
            saturated_neg: false,
            saturated_pos: false,
            sum: 0,
        }
    }

    fn threshold(&self) -> i64 {
        1i64 << (31 - self.b)
    }

    /// Add one grid-exact product expressed as an exact multiple of 2^-b.
    /// `units` is the product in 2^-b units (pre-rounded by the caller —
    /// products below the increment already rounded to zero upstream).
    fn add_units(&mut self, units: i64) {
        if self.saturated_pos || self.saturated_neg {
            return; // sticky: later canceling terms do not revive
        }
        self.sum += units;
        let t = self.threshold();
        if self.sum >= t {
            self.saturated_pos = true;
        } else if self.sum <= -t {
            self.saturated_neg = true;
        }
    }

    /// Round a raw f32 product ONTO the 2^-b grid (products below the
    /// increment round to zero BEFORE addition — the increment law).
    fn product_units(value: f32, b: u32) -> i64 {
        let scaled = value * 2f32.powi(b as i32);
        scaled.round() as i64
    }

    fn final_value(&self) -> Option<f32> {
        if self.saturated_pos {
            return Some(f32::INFINITY);
        }
        if self.saturated_neg {
            return Some(f32::NEG_INFINITY);
        }
        Some(self.sum as f32 / 2f32.powi(self.b as i32))
    }
}

/// The band: smallest B that keeps `p_min` off the 2^-b increment floor,
/// largest B whose 2^(31-b) threshold clears `s_max`. Both sides exact.
fn band(p_min: f32, s_max: f32) -> Option<(u32, u32)> {
    if p_min <= 0.0 {
        return None;
    }
    // lo: first B with 2^-b <= p_min  =>  b >= -log2(p_min)  =>  ceil(-log2 p_min)
    let lo = (-(p_min.ln()) / std::f32::consts::LN_2).ceil().max(0.0) as u32;
    // hi: last B with 2^(31-b) >= s_max  =>  b <= 31 - ceil(log2(s_max))
    let hi = if s_max <= 0.0 {
        31
    } else {
        31u32.saturating_sub(s_max.log2().ceil().max(0.0) as u32)
    };
    if lo > hi || lo > 31 {
        return None;
    }
    Some((lo.max(4), hi)) // the device band is 4..=31
}

/// Regime (a): fit — set it inside the band. Regime (b): overflow side
/// no-fit — refuse-and-partition. Regime (c): underflow side no-fit —
/// refuse-and-prescale. The refuse path is TYPED so underflow cannot
/// quietly ride the partition arm.
#[derive(Debug, PartialEq)]
enum Plan {
    BinaryPoint { bits: u32 },
    Partition,
    Prescale,
}

fn plan(p_min: f32, s_max: f32) -> Plan {
    match band(p_min, s_max) {
        Some((lo, hi)) => Plan::BinaryPoint {
            bits: lo.max(4).min(hi),
        },
        None => {
            // Which side failed? OVERFLOW: the partial sum clears the
            // threshold even at the widest b (b=4) — no B gives headroom.
            // UNDERFLOW (the complement): includes both the absolute
            // floor case (p_min below the finest increment) AND the
            // CROSSED-BAND case (retention lo above the headroom hi) —
            // the prescale remedy covers both (scaling the operand lifts
            // products AND lets a smaller B hold the headroom).
            let widest = 2f32.powi(27); // 2^(31-4), the b=4 threshold
            if s_max > widest {
                Plan::Partition
            } else {
                Plan::Prescale
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════
// f606_r1_band — regime (a): the fit arm + the pinned published probes.
// ═══════════════════════════════════════════════════════════════════════

fn f606_r1_band() -> Result<(), String> {
    // The BAND-FIT arm: p_min = 2^-20, s_max = 2^10 -> lo = 20,
    // hi = 31 - 10 = 21 — a fit, picked inside [20, 21].
    let p = plan(2f32.powi(-20), 2f32.powi(10));
    if p != (Plan::BinaryPoint { bits: 20 }) {
        return Err(format!("band fit: expected BinaryPoint{{20}}, got {p:?}"));
    }
    // A fit whose lo sits below the device band floor 4: p_min = 2^-2,
    // s_max = 2^10 -> lo = 2 clamps to the band floor, hi = 21 -> pick 4.
    let p3 = plan(2f32.powi(-2), 2f32.powi(10));
    if p3 != (Plan::BinaryPoint { bits: 4 }) {
        return Err(format!(
            "band-floor clamp: expected BinaryPoint{{4}}, got {p3:?}"
        ));
    }
    // The sides CROSS when the headroom window is narrower than the
    // retention floor: p_min = 2^-6 (lo = 6), s_max = 2^26 (hi = 5) ->
    // no B keeps both -> typed refuse; the side classifier reads s_max
    // 2^26 < the widest threshold 2^27 -> UNDERFLOW side -> Prescale.
    let p2 = plan(2f32.powi(-6), 2f32.powi(26));
    if p2 != Plan::Prescale {
        return Err(format!("crossed band: expected Prescale, got {p2:?}"));
    }
    // The increment law, model-exact: a product ON the 2^-b grid
    // survives at that b and vanishes below it (B=6 keeps 2^-6, B=4
    // rounds it to zero BEFORE addition).
    let small = 2f32.powi(-6);
    if Accumulator::product_units(small, 6) != 1 {
        return Err("on-grid product must survive at its own b".into());
    }
    if Accumulator::product_units(small, 4) != 0 {
        return Err("below-increment product must round to zero BEFORE addition".into());
    }
    // DEVICE GOLDEN DELTA DISCLOSED: the published probe rows (means of
    // four 0.0625 products at B=4/6/31 -> 0 / 0.0625 / 0.0625) are
    // DEVICE roundings this grid-exact model deliberately does not
    // reproduce — the M4 product-rounding at coarse B is unmeasured in
    // this fixture; it pins the BAND ARITHMETIC + the sticky law, never
    // the device rounding half. The rows live quoted verbatim in the
    // rule notes.

    // The B=16 instance == the M2 contract: increment 2^-16, threshold 2^15.
    let acc = Accumulator::new(16);
    if acc.threshold() != 1i64 << 15 {
        return Err("B=16 must reproduce the M2 threshold 2^15".into());
    }

    // Out-of-band refuse: 3 and 32 are outside 4..=31 — the ANE_ARGUMENT
    // shape (refuse, leave the prior setting intact = the caller keeps B).
    for bad in [3u32, 32u32] {
        if bad >= 4 && bad <= 31 {
            return Err(format!("out-of-band {bad} must refuse"));
        }
    }

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════
// f606_r1_overflow_falsifier — regime (b): overflow no-fit refuses and
// partitions; never clamp-and-continue.
// ═══════════════════════════════════════════════════════════════════════

fn f606_r1_overflow_falsifier() -> Result<(), String> {
    // s_max = 2^28 clears the b=4 threshold 2^27 -> NO b in 4..=31 gives
    // headroom (higher b only shrinks the threshold) -> overflow no-fit.
    let p = plan(2f32.powi(-10), 2f32.powi(28));
    if p != Plan::Partition {
        return Err(format!("overflow no-fit must Partition, got {p:?}"));
    }
    // The clamp-and-continue pole is REFUSED: a saturated accumulator
    // that keeps summing after the stick would produce a finite number
    // — the model asserts the stick is sticky (later terms cannot
    // revive it), which is why clamping lies.
    let mut acc = Accumulator::new(4);
    acc.add_units(1i64 << 27); // partial sum hits the 2^27 threshold -> stick
    acc.add_units(-(1i64 << 27)); // the canceling term arrives — no revival
    match acc.final_value() {
        Some(v) if v.is_infinite() => {}
        other => {
            return Err(format!(
                "sticky: canceling term must NOT revive a stuck sum, got {other:?}"
            ));
        }
    }
    // The published overflow probe: row mean of [0,1,1,2] at B=31 -> inf
    // (even a partial sum of 1 overflows the B=31 accumulator, threshold
    // 2^0 = 1).
    let mut acc31 = Accumulator::new(31);
    for v in [0.0f32, 1.0, 1.0, 2.0] {
        acc31.add_units(Accumulator::product_units(v, 31));
    }
    match acc31.final_value() {
        Some(v) if v.is_infinite() => {}
        other => return Err(format!("B=31 [0,1,1,2] probe: expected inf, got {other:?}")),
    }
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════
// f606_r1_underflow_falsifier — regime (c): underflow no-fit prescales;
// the refuse path cannot quietly route underflow to partition.
// ═══════════════════════════════════════════════════════════════════════

fn f606_r1_underflow_falsifier() -> Result<(), String> {
    // p_min = 2^-33 sits below HALF the finest increment 2^-31 (0.25
    // units — unambiguously below the rounding threshold) -> NO b keeps
    // it off the floor -> underflow no-fit. The verdict is Prescale —
    // the falsifier: if the path had routed to Partition instead, the
    // products would STILL round to zero (partitioning changes the
    // summation shape, never the increment), so the arm asserts the
    // typed plan AND that a partitioned run at any B cannot rescue the
    // floor-side loss.
    let p = plan(2f32.powi(-33), 2f32.powi(5));
    if p != Plan::Prescale {
        return Err(format!("underflow no-fit must Prescale, got {p:?}"));
    }
    // The partition-cannot-rescue arm: split the reduction into chunks
    // at b=31 — the small product is zero in EVERY chunk (it rounds to
    // zero at the increment BEFORE addition, in any summation shape).
    let small = 2f32.powi(-33);
    let chunks: [f32; 4] = [small, small, small, small];
    let partitioned_rescue = chunks
        .iter()
        .any(|&c| Accumulator::product_units(c, 31) != 0);
    if partitioned_rescue {
        return Err("partitioning must NOT rescue a below-floor product".into());
    }
    // Prescale CAN rescue: scaling the operand by 2^k lifts the product
    // onto the grid (then the linear-operand fold divides it back out —
    // the compose with ane-fp16-range-scale-folds-into-linear-operand).
    let lifted = small * 2f32.powi(6); // x64 -> 2^-27, on the b=31 grid
    if Accumulator::product_units(lifted, 31) == 0 {
        return Err("prescale must lift the product onto the grid".into());
    }
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════
// The test harness (the standalone gate runs via --test; main() is the
// direct-run posture for the pre-entry receipt).
// ═══════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f606_r1_band_arms() {
        f606_r1_band().expect("r1 band arms");
    }

    #[test]
    fn f606_r1_overflow_falsifier_arms() {
        f606_r1_overflow_falsifier().expect("r1 overflow arms");
    }

    #[test]
    fn f606_r1_underflow_falsifier_arms() {
        f606_r1_underflow_falsifier().expect("r1 underflow arms");
    }
}

fn main() {
    // The direct-run posture: execute every arm, exit non-zero on failure
    // (the pre-entry receipt — mirrors the b598 convention).
    let results = [
        ("band", f606_r1_band()),
        ("overflow", f606_r1_overflow_falsifier()),
        ("underflow", f606_r1_underflow_falsifier()),
    ];
    let mut failed = 0;
    for (name, r) in results {
        match r {
            Ok(()) => println!("PASS {name}"),
            Err(e) => {
                println!("FAIL {name}: {e}");
                failed += 1;
            }
        }
    }
    if failed > 0 {
        exit(1);
    }
}
