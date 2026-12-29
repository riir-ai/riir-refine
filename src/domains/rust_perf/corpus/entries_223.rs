//! Entries slice — Batch 632 (2026-12-29): the xirtus wave-2 POOL tranche 4 —
//! the `MapSynth` material-fitting family + the `polymour` retopo search
//! (`rust_perf` half) (Plan 635 T6 pool clause / Research 639 wave-2
//! addendum the controlling record; the ledger `.issues/314` Wave-2 pool
//! and faces section). Lease: plan 635, zed-44a50d4c@4090 epoch 1798501101.
//! Sources: `MapSynth` @ `8b407c5f54c6` (**MPL-2.0**, verified in its
//! Cargo.toml at the pin; T0 clone HEAD == pin EXACT — no drift) and
//! `polymour` @ `8234e5a1af20` (**GPL-3.0-only**, transcription-only
//! posture — outbound-PR fail-closed). FIVE rules — the wave-2 pool's
//! `MapSynth` C1/C2/C3/C9 (the analyst anchor "gated 1e-4·cut" for C1 is
//! NOT at the pin — the actual degenerate guard is `if b > 0.0`; the pin
//! is the arbiter) + `polymour` N2. All rules here `NotBenchable`-by-domain
//! (authoring-stage/decision-content laws the validator prices neither —
//! the Batch-136 annotation class); the fixture arms model each law's
//! DECISION. Dedup greps at landing HEAD (`rust_perf` 805 + `kernel_opt`
//! 1303, hits READ): volume-conservation/mass-balance = ZERO owners
//! corpus-wide; banked-accumulator/whole-unit = the hits are
//! `entries_06`'s buffer-pool units + `entries_101`'s rewrite-units +
//! `entries_145`/177/193/83/92/141 prose (pooling, file units, serving
//! state — different axes); kin `entries_130`
//! proportional-drop-accumulator-fractional-carry CITED never merged (the
//! decision-domain fractional-carry sibling); steady-state/closed-form =
//! ZERO rule owners (`entries_02`/03 prose only); same-shape/
//! interpolation-guard = ZERO owners (`entries_126`'s seam lattice is
//! mesh topology — a different shape axis; `entries_11`'s "same shape" is
//! its fixture prose); early-abandon/partial-sum = the closest kin is
//! `entries_88`:128's provable-Taylor-bound skip (ADJUDICATED DISTINCT at
//! the verdict fbaba251-r1: a PRECOMPUTED per-candidate bound vs THIS
//! rule's RUNNING partial sum — different bound sources, compose-cite);
//! `entries_81`'s witness scan is the predicate-arity axis (distinct),
//! `entries_88`'s:295 lower-bound governor adjacent; `entries_25`/34's
//! partial sums are SIMD accumulators (different axis). Fixture
//! preflight: `corpus/fixtures/b632_perf_fixtures.rs`, debug AND -O,
//! zero warnings; every shipped `fixed_code` carries EMBEDDED `#[test]`
//! arms (the verdict-B7 law — the shipped-code gate asserts a nonzero
//! passed count, never a green zero).
//!
//! The five rules:
//! - [`stamp_profile_first_volume_normalization`] — a terrain stamp's
//!   displacement field is committed only after a FIRST pass folds the
//!   captured cells in f64 and normalizes the deposit profile by the
//!   exact cut/deposit ratio, so the committed field conserves volume
//!   to sum-zero.
//! - [`banked_time_spends_covered_units_only`] — a periodic expensive
//!   pass whose cost is quantized in whole units banks the continuous
//!   accumulator across ticks and spends exactly the time the fired
//!   unit covers; the trigger floors (or carries a signed residual),
//!   never rounds up into the bank.
//! - [`closed_form_balance_attractor_evaluated_once`] — a per-element
//!   quantity DEFINED as the equilibrium of a stated two-sided balance
//!   (or a logistic run to a known age) evaluates the closed form; the
//!   ODE never exists in code.
//! - [`shape_agreement_gates_row_interpolation`] — interpolating
//!   STRUCTURED table rows (rows carrying shape flags: lit/unlit
//!   windows, present/absent sub-regions) gates on shape agreement; on
//!   mismatch blend the evaluated VALUES, never the structure fields.
//! - [`monotone_accumulator_early_abandon_at_incumbent`] — a candidate
//!   search scored by a sum of non-negative per-item terms whose only
//!   consumer is a min-comparison abandons the candidate the moment its
//!   PARTIAL SUM reaches the incumbent (the running partial sum IS the
//!   lower bound on any completion; the incumbent is the threshold it
//!   is compared against).

use crate::domains::rust_perf::PerfRule;

/// C1 — the terrain stamp's shape-first volume normalization
/// (`MapSynth` `events.rs` — the tyre, footstep and dig stamps).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn stamp_profile_first_volume_normalization() -> PerfRule {
    PerfRule {
        rule_id: "stamp-profile-first-volume-normalization".to_string(),
        name: "a deformation stamp that displaces material between classes (cut vs deposit) captures the per-element profile FIRST, folds the captured cells in f64 for the closed totals, normalizes the deposit profile by the exact cut/deposit ratio (-total_cut / total_deposit, zero deposit drops the correction), and only then commits the per-element displacement — so the committed field conserves volume by construction (Σ dz = cut + scale·deposit ≈ 0 to the f32 store's rounding); never commit the cut and correct later, and never normalize incrementally while committing".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE A (normalize while committing — the scale is derived from the
// SAME cells being written, the deposit cells already carry the
// correction of the cut cells written before them; the balance depends
// on iteration order and the deposit profile collapses to one spike):
fn terrain_stamp_incremental(dz: &mut [f32], cut: &[f32], deposit: &[f32]) {
    let mut total_cut = 0.0f32;
    for k in 0..dz.len() {
        if total_cut > 0.0 || k == dz.len() - 1 {
            let scale = -total_cut / deposit[k].max(1e-6);
            dz[k] += cut[k] + scale * deposit[k];
        } else {
            dz[k] += cut[k];
        }
        total_cut += cut[k];
    }
}
// The sum closes only by the spike's construction (the whole cut
// balance lands on the last deposit cell); the deposit SHAPE is
// destroyed — one giant spike where the source's normalized berms
// should spread.

// NAIVE B (commit the cut first, then a second whole-field deposit
// sweep — the same balance, but TWO write sweeps over the tile where
// the capture-fold-commit form writes once per captured cell):
fn terrain_stamp_two_sweep(dz: &mut [f32], cut: &[f32], deposit: &[f32]) {
    let total_cut: f32 = cut.iter().sum();
    for k in 0..dz.len() {
        dz[k] += cut[k];
    }
    let total_deposit: f32 = deposit.iter().sum();
    if total_deposit > 0.0 {
        let scale = -total_cut / total_deposit;
        for k in 0..dz.len() {
            dz[k] += scale * deposit[k];
        }
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: capture the profile, fold the totals in f64, normalize, commit
// (events.rs:598-606 verbatim shape — the comment IS the law: "Volume
// balance: berms hold exactly what left the rut (f64 sums)."):
struct StampCells {
    cells: Vec<(f32, f32, f32)>, // (cut/rut, contact, deposit/berm)
}

impl StampCells {
    fn commit(&self, dz: &mut [f32], ks: &[usize]) {
        // the closed totals fold over the CAPTURED cells, before any write
        let (r, b) = self
            .cells
            .iter()
            .fold((0.0f64, 0.0f64), |(r, b), c| (r + c.0 as f64, b + c.2 as f64));
        // the exact ratio; zero deposit mass drops the correction entirely
        let scale = if b > 0.0 { (-r / b) as f32 } else { 0.0 };
        for (k, &(rut, _, berm)) in ks.iter().zip(&self.cells) {
            let bt = scale * berm;
            dz[*k] += rut + bt;
        }
    }
}
// The conserved identity: Σ dz = Σ rut + scale · Σ berm
//              = r + (-r / b) · b = r - r = 0 — exact in the f64 fold;
// the committed residual sits in the f32 store rounding (the scale is
// narrowed to f32 before the write), not in the sum's arithmetic.
// THREE instances at the pin — the same law three surfaces: the vehicle
// stamp (:598-606, rut vs berm), the footstep stamp (:661-666, the cut
// weighted by the compaction fraction — displaced += c.0 * (1.0 - c.3)
// — vs rim), and the dig/crater stamp (:758-772, "their volume equals
// the crater's" — cut vs ejecta with the (r/d)^3 thinning). The f64 fold
// is the precision half: an f32 fold of the same profile carries a
// measured 4.3e-5 relative error at 4096 cells; the f64 fold keeps the
// ratio exact enough that the committed residual sits in the f32 store
// rounding, not in the sum.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserved_identity_sum_zero() {
        let cells = vec![
            (0usize, -0.40f32, 0.0f32),
            (1, -0.85, 0.0),
            (2, -1.10, 0.05),
            (5, 0.0, 0.90),
            (6, 0.0, 1.35),
            (7, 0.0, 0.05),
        ];
        let ks: Vec<usize> = cells.iter().map(|c| c.0).collect();
        let sc = StampCells {
            cells: cells.iter().map(|c| (c.1, 0.0, c.2)).collect(),
        };
        let mut dz = vec![0.0f32; 16];
        sc.commit(&mut dz, &ks);
        let total: f64 = dz.iter().map(|&v| v as f64).sum();
        assert!(total.abs() < 1e-5, "sum {total}");
        assert_eq!(dz[0], -0.40);
    }

    #[test]
    fn zero_deposit_guard() {
        let cells = vec![(0usize, -0.5f32, 0.0f32), (1, -0.25, 0.0)];
        let ks: Vec<usize> = cells.iter().map(|c| c.0).collect();
        let sc = StampCells {
            cells: cells.iter().map(|c| (c.1, 0.0, c.2)).collect(),
        };
        let mut dz = vec![0.0f32; 4];
        sc.commit(&mut dz, &ks);
        assert_eq!(dz[0], -0.5);
        assert_eq!(dz[1], -0.25);
        let (r, b) = (0.0f64, 0.0f64);
        let scale = if b > 0.0 { (-r / b) as f32 } else { 0.0 };
        assert_eq!(scale, 0.0);
        assert!(!scale.is_nan());
    }

    #[test]
    fn compaction_weighted_displaced_half() {
        // the footstep half (events.rs:661-666): only the NON-compacted
        // share of the cut displaces — the rut is a NEGATIVE cut, so
        // displaced is negative and the deposit scale positive.
        let cells: Vec<(usize, f32, f32, f32)> =
            vec![(0, -0.60, 0.0, 0.85), (1, -0.40, 0.0, 0.10), (4, 0.0, 0.70, 0.0)];
        let (displaced, b) = cells.iter().fold((0.0f64, 0.0f64), |(d, b), c| {
            (d + (c.1 * (1.0 - c.3)) as f64, b + c.2 as f64)
        });
        assert!((displaced + 0.45).abs() < 1e-6, "{displaced}");
        let scale = if b > 0.0 { (-displaced / b) as f32 } else { 0.0 };
        let rt = scale * cells[2].2;
        assert!((rt - 0.45).abs() < 1e-5, "{rt}");
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a conservation axis nor a write-sweep restructure; the decision content is the CAPTURE-THEN-FOLD-THEN-COMMIT order). ⛔ THE LAW (xirtus/MapSynth @ 8b407c5f54c6 src/events.rs — T0 clone HEAD == pin EXACT 2026-12-29, quotes byte-verified; MPL-2.0 verified in Cargo.toml at the pin). THE MECHANISM: a stamp pass computes a per-cell displacement profile (cut, contact, deposit) into a captured cell vec; a FIRST fold over the captured cells totals cut and deposit in f64; the scale = (−total_cut / total_deposit) as f32; the commit pass writes dz[k] += rut + scale·berm per captured cell. THE CONSERVATION IS CONSTRUCTIVE: Σ dz = r + (−r/b)·b = 0 — the deposit profile holds exactly what the cut removed (the source's own comment: 'Volume balance: berms hold exactly what left the rut (f64 sums)'; the dig doc: 'their volume equals the crater's'). THREE INSTANCES at the pin: vehicle stamp :598-606 (rut vs berm), footstep :661-666 (displaced += c.0 * (1.0 - c.3) — the cut weighted by the compaction fraction cf, so only the NON-compacted share is displaced; the deposit normalizes against the displaced share, not the raw cut; the rut is a NEGATIVE cut so displaced is negative and the scale positive), dig :758-772 (cut vs ejecta, ejecta thinning (r/d)^3). THE GUARD: `if b > 0.0` — zero deposit mass drops the correction (scale 0), never a division by zero, never a phantom normalize. ⛔ INPUT-VS-PIN DIVERGENCE: the wave-2 ledger row's 'gated 1e-4·cut' is NOT at this pin — grep of events.rs for 1e-4 finds only :982 (the C2 moisture floor); the actual guard is b > 0.0; the pin is the arbiter, recorded here so the ledger note is never re-quoted as code. WHY f64 (the verdict fbaba251-r1 measured cell): an f32 fold of the same 4096-cell profile carries a measured 4.3e-5 relative error; the f64 fold keeps the ratio exact to accumulation rounding — the committed residual sits in the f32 STORE rounding (the scale narrows to f32 before the write), never in the sum's arithmetic; the rule's conservation claim is '≈ 0 to the f32 store's rounding', never 'exactly'. THE NAIVE FORMS (the shipped buggy_code): NAIVE A normalizes while committing — the whole cut balance lands on the LAST deposit cell (one giant spike where the normalized berms should spread; the sum closes only by the spike's construction); NAIVE B (commit cut, then a second whole-field deposit sweep) computes the SAME balance and the same profile — it is not a conservation defect, only an extra write sweep over the whole tile where the capture-fold-commit form writes once per captured cell. ANTI-REGIMES: stamps whose deposit is independent of the cut (decorative splashes carry no balance — the splash commit :700-728 writes water/mud with no normalization, correctly); fields where conservation is undesirable (a rain/evaporation cycle intentionally loses water to the sky); per-cell writes that cannot be captured cheaply (the stamp already returns the cells — the capture is free). DEDUP (greps at landing HEAD, hits READ): volume-conservation/mass-balance/volume-balance/conserves = ZERO owners corpus-wide (rust_perf + kernel_opt); berm/rim/displaced = zero entry hits (terrain vocabulary absent); entries_59's 'same shape' prose is fixture comments. NotBenchable-by-domain bench_spec None. FIXTURES ORIGINAL, DERIVED FROM THE SHAPES AT THE PIN: the f632_c1 arms re-derive the capture-fold-normalize-commit order, the conserved identity on a mixed cut/deposit profile, the zero-deposit guard, the compaction-weighted displaced half (the negative-cut signs), the spike-shape defect witness, and the f32-vs-f64 fold precision cell (the measured 4.3e-5 vs exact-to-rounding). CITE: xirtus/MapSynth @ 8b407c5f54c6 — src/events.rs:598-606 + :661-666 + :748-772, MPL-2.0. Batch 632 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'MapSynth C1').".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C2 — the banked-time diffusion accumulator (`MapSynth` `events.rs`
/// `wick_t`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn banked_time_spends_covered_units_only() -> PerfRule {
    PerfRule {
        rule_id: "banked-time-spends-covered-units-only".to_string(),
        name: "a periodic expensive pass whose cost is quantized in whole units (a blur radius, a batch count, a chunk width) banks its continuous driver (time, count, bytes) across ticks, fires the pass only when the bank reaches one whole unit, and spends EXACTLY the driver amount the fired unit covers — the trigger FLOORS the continuous value (or carries the fractional remainder as state), never rounds up into the bank: a round-up trigger plus a clamped ledger silently mints coverage the clock never paid for, and the ledger's max(0) clamp hides the theft; the empty-field skip guard covers the EXPENSIVE PASS only — the bank's own spend stays outside it (dry time is spent even when there is nothing to diffuse)".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (round-up trigger + clamped ledger — the variance the blur
// applies exceeds the variance the banked time covers whenever the
// continuous radius r* has frac >= 0.5, and the .max(0.0) clamp erases
// the evidence):
struct Wicking {
    wick_t: f32, // banked seconds
}

impl Wicking {
    // diff_h: capillary diffusion coefficient D in m^2/s; texel: cell
    // edge in m. One box-blur radius r over 3 passes has variance
    // r(r+1) texel^2; diffusion for t seconds has variance 2 D t.
    fn tick(&mut self, h: f32, diff_h: f32, texel: f32, moist: &mut [f32]) -> bool {
        self.wick_t += h;
        let sigma2 = 2.0 * diff_h * self.wick_t / (texel * texel);
        let r = ((0.25 + sigma2).sqrt() - 0.5).round() as usize;
        if r >= 1 {
            // ... blur(moist, r, 3) ...
            let used = (r * (r + 1)) as f32 * texel * texel / (2.0 * diff_h.max(1e-12));
            self.wick_t = (self.wick_t - used).max(0.0); // the clamp hides the overspend
            return true;
        }
        false
    }
}
// THE OVERSPEND CELL (r* is the CONTINUOUS radius solving r(r+1) = sigma2
// — it is NOT sigma itself): at r* = 2.7 (frac >= 0.5) the bank holds
// r*(r*+1) = 9.99 texel^2; round() fires r = 3 whose coverage is 12 —
// the 2.01-texel^2 theft, and wick_t reads 0.0 afterwards as if it had
// been exact. A first draft of this rule's own cell said 'sigma* = 2.7,
// 7.29 held, 4.71 stolen' — WRONG: sigma^2 = 7.29 gives r* = 2.246 which
// rounds DOWN to 2 and overspends nothing; the honest cell is the one
// above. THE FREQUENCY (the corrected census): round() fires from
// r* >= 0.5 (variance 0.75) and spends r=1's 2.0 — with small steps
// nearly every fire overspends, by up to ~2.7x at the r*=0.5..1 band
// (2.0 spent vs 0.75..2.0 held), not 'half the non-integer ticks'.
"#
        .to_string(),
        fixed_code: r#"// FIXED: the trigger FLOORS the continuous radius; the remainder stays
// banked; the spend is exactly the fired unit's coverage (events.rs
// :972-985 shape, with the round() corrected to floor — the source's
// own law states the intent: "Small steps add up: time is banked until
// it is worth at least a 1-texel blur, and only the time a blur
// actually covers is spent."):
struct Wicking {
    wick_t: f32,
}

impl Wicking {
    fn tick(
        &mut self,
        h: f32,
        diff_h: f32,
        texel: f32,
        moist: &mut [f32],
        blur: &mut impl FnMut(usize),
    ) -> bool {
        self.wick_t += h;
        let sigma2 = 2.0 * diff_h * self.wick_t / (texel * texel);
        // floor: the fired unit's coverage r(r+1) NEVER exceeds the bank
        // (floor(r*) <= r* and r -> r(r+1) is monotone on non-negative r)
        let r = ((0.25 + sigma2).sqrt() - 0.5).floor() as usize;
        if r >= 1 {
            // the empty-field guard covers THE BLUR ONLY (the pin's own
            // shape: the guard wraps the blur call; the ledger's spend
            // sits outside it — dry time is still spent, diffusion is
            // still happening, there is just nothing to diffuse):
            if moist.iter().any(|&m| m > 0.0) {
                blur(r);
            }
            let used = (r * (r + 1)) as f32 * texel * texel / (2.0 * diff_h.max(1e-12));
            // never negative by construction — no clamp needed
            self.wick_t -= used;
            return true;
        }
        false
    }
}
// The inverse map is exact in both directions: trigger r = floor(r*) with
// r*(r*+1) = sigma2 covers at most the bank; the spend
// used = r(r+1)·texel²/(2D) returns exactly the time that variance is
// worth; the residual (wick_t − used) is the untouched fractional unit
// and survives to the next tick. The alternative honest form is a SIGNED
// residual ledger (allow the carry to go slightly negative once, repay
// it from later ticks) — never a round-up plus a clamp.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_never_overspends_round_does() {
        // at r* = 2.7: banked 9.99, round fires 3 (coverage 12, theft
        // 2.01), floor fires 2 (coverage 6, remainder 3.99 banked).
        let banked = 2.7f64 * 3.7;
        assert!((banked - 9.99).abs() < 1e-12);
        let r_floor = ((banked + 0.25f64).sqrt() - 0.5).floor() as usize;
        let r_round = ((banked + 0.25f64).sqrt() - 0.5).round() as usize;
        assert_eq!(r_floor, 2);
        assert_eq!(r_round, 3);
        let cov = |r: usize| (r as f64) * (r as f64 + 1.0);
        assert!(cov(r_round) > banked, "round-up covers MORE than the bank");
        assert!(cov(r_floor) <= banked, "floor never exceeds the bank");
        assert!((cov(r_round) - banked - 2.01).abs() < 1e-9);
    }

    #[test]
    fn exact_spend_ledger_identity() {
        let (diff_h, texel) = (2.0f32, 1.0f32);
        let mut w = Wicking { wick_t: 0.0 };
        let moist = vec![0.5f32; 16];
        let mut fired = Vec::new();
        for _ in 0..200 {
            w.tick(0.4, diff_h, texel, &mut moist.clone(), &mut |r| fired.push(r));
            assert!(w.wick_t >= -1e-6, "ledger {}", w.wick_t);
        }
        assert!(fired.len() >= 3);
    }

    #[test]
    fn empty_field_skips_the_blur_but_spends_the_bank() {
        // the pin's own shape: the guard wraps ONLY the blur — the spend
        // runs regardless. A 100 s dry stretch banks nothing extra; the
        // first wet tick then fires a NORMAL radius, never a giant one.
        let (diff_h, texel) = (2.0f32, 1.0f32);
        let mut w = Wicking { wick_t: 0.0 };
        let empty = vec![0.0f32; 16];
        for _ in 0..100 {
            w.tick(1.0, diff_h, texel, &mut empty.clone(), &mut |_| {
                panic!("no blur on an empty field")
            });
        }
        // 100 s of dry time: fully spent (the bank stays near 0 — the
        // fractional remainder only), every tick fired a blur-free spend
        assert!(w.wick_t < 1.0, "dry time must be spent, not banked: {}", w.wick_t);
        // the first wet tick: sigma2 = 2·2·(small remainder + 1) — the
        // fired radius stays in the 1..=3 band, never a radius-19 burst
        let wet = vec![0.5f32; 16];
        let mut r_fired = 0usize;
        w.tick(1.0, diff_h, texel, &mut wet.clone(), &mut |r| r_fired = r);
        assert!(r_fired <= 3, "no giant blur after a dry stretch: r={r_fired}");
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the validator prices neither a fidelity-drift axis nor an accumulator restructure; the decision content is the FLOOR-TRIGGER-EXACT-SPEND shape). ⛔ THE LAW (xirtus/MapSynth @ 8b407c5f54c6 src/events.rs:972-985 — T0 clone HEAD == pin EXACT, quotes byte-verified; MPL-2.0). THE SOURCE'S OWN MATH (verified at the pin): the comment carries the variance identities — 'diffusion for h seconds is a Gaussian of variance 2 D h; three box passes of radius r have variance r (r + 1)' — and the used formula at :984 (`(3 * r * (r + 1)) * texel * texel / (2.0 * p.wick) / 3.0`) simplifies to r(r+1)·texel²/(2D), the exact inverse: the 3s cancel (one box pass of radius r has variance r(r+1)/3, three passes r(r+1); the analyst wave's first draft said 3·r(r+1) — CORRECTED to r(r+1), the wave-2 note). THE DEFECT THE RULE NAMES: the trigger rounds (`((0.25 + sigma * sigma).sqrt() - 0.5).round()`) — whenever the continuous radius r* has frac >= 0.5 the fired radius covers MORE variance than the banked time holds, the `.max(0.0)` clamp erases the deficit, and the moisture field diffuses beyond what the simulation clock paid for. THE OVERSPEND CELL (r* is the continuous radius solving r(r+1) = sigma2, NOT sigma itself — the verdict fbaba251-r1 caught the first draft conflating them): at r* = 2.7 the bank holds r*(r*+1) = 9.99 texel², round() fires r = 3 whose coverage is 12 — the 2.01-texel² theft; a first draft's cell said 'sigma* = 2.7, 7.29 held, 4.71 stolen' which is WRONG (sigma² = 7.29 gives r* = 2.246, rounding DOWN to 2, no theft) — corrected everywhere. THE FREQUENCY (the corrected census, verdict r1): round() fires from r* >= 0.5 (variance 0.75) and spends r=1's 2.0 — with small steps nearly EVERY fire overspends, by up to ~2.7× at the r* 0.5..1 band (2.0 spent vs 0.75..2.0 held); the first draft's 'half the non-integer ticks' undercounted. THE RULE'S FORMS: (a) floor the trigger — the fired unit's coverage never exceeds the bank, the fractional remainder survives as banked state (the shipped fix); (b) a signed-residual ledger — allow one unit of debt, repay from later ticks; (c) an exact-fraction accumulator — carry the variance residual directly. NEVER round-up-into-the-bank + clamp: the clamp converts a fidelity drift into a silent ledger lie. ⛔ THE EMPTY-FIELD GUARD SCOPE (the verdict r1's B1 — the first draft MOVED THE SPEND INSIDE THE GUARD, creating the defect the rule names): at the pin the `any(|&m| m > 0.0)` guard (:980) wraps ONLY the blur call — `used` and the `wick_t` spend (:984-985) sit OUTSIDE it, so DRY TIME IS SPENT even when there is nothing to diffuse (diffusion is still happening, there is just nothing to diffuse); a spend-inside-the-guard form banks the entire dry stretch and then fires a GIANT blur on the first wet tick (the reviewer's cell: 100 s dry at D=2, texel=1 banks 100 s, the first wet 1 s tick fires a radius-19 blur) — the shipped code keeps the spend OUTSIDE the guard, the empty-field fixture asserts the PIN's behavior (no blur, bank spent, no giant burst), and the dry-then-wet cell pins the radius band. THE 1-TEXEL THRESHOLD (in-source): `if r >= 1` — with a floor trigger the pass fires only when a whole unit is affordable (r* >= 1, variance 2.0); the source's round() fired from r* >= 0.5, spending 2.0 on 0.75 held — the floor form is what makes the stated threshold honest. KIN (cited never merged): `proportional-drop-accumulator-fractional-carry` (entries_130:344) — the DECISION-domain sibling: a deterministic fractional accumulator realizing a target rate with a carried remainder, policy state distinct from the counter; C2 is the TIME-domain sibling — the bank is wall-time, the unit is a blur radius, the carry is the fractional unit. Different domain (diffusion fidelity vs admission rate), same carry law — compose, never merge. ANTI-REGIMES: passes whose cost is genuinely continuous (no quantization, no banking needed — just run it); single-shot setups where the bank never reaches a unit (the accumulator adds state for nothing); ledgers an external consumer resets (the fractional state must survive the reset boundaries the entries_130 law names). DEDUP (greps at landing HEAD, hits READ): banked/whole-unit/quantized-trigger = the corpus hits are entries_06's buffer-pool units (allocator pooling), entries_101's checkpoint rewrite-units (file/byte envelopes), entries_145/177/193/83/92/141 prose (serving state) — no rule owns a TIME bank spending covered units; wick = zero (the MapSynth vocabulary); entries_130's fractional-carry is the cited kin. NotBenchable-by-domain bench_spec None. FIXTURES ORIGINAL: the f632_c2 arms re-derive the variance identities (the three-pass r(r+1), the 2Dt equivalence, the inverse map), the floor-vs-round overspend cell (the exact 2.01-texel² theft at r* = 2.7), the exact-spend ledger identity, the empty-field guard at the PIN's scope (blur skipped, bank spent), the dry-then-wet radius band, and the 1-texel threshold. CITE: xirtus/MapSynth @ 8b407c5f54c6 — src/events.rs:972-985, MPL-2.0. Batch 632 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'MapSynth C2', the corrected variance form).".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C3 — the closed-form balance attractor (`MapSynth` `object.rs` fit).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn closed_form_balance_attractor_evaluated_once() -> PerfRule {
    PerfRule {
        rule_id: "closed-form-balance-attractor-evaluated-once".to_string(),
        name: "a per-element derived quantity that is DEFINED as the equilibrium of a stated two-sided balance (inflow vs outflow: dX/dt = S·(1−X) − K·X) evaluates the closed form X* = S/(S+K) once — never iterates the balance to convergence per element, never fakes the attractor with a clamp or an ad-hoc lerp; likewise a population growing logistically from a seeded initial cover over a known duration evaluates the exact closed form 1/(1+(1/X0−1)·e^(−r·t)) rather than a per-step growth loop".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (iterate the balance to convergence, per texel, per fit — the
// loop repeats the same fixed-point arithmetic every evaluation and its
// convergence is an accident of the damping choice):
fn steady_moisture_iterated(wet: f32, dry: f32) -> f32 {
    let mut m = 0.5f32;
    for _ in 0..64 {
        // dm/dt = wet * (1 - m) - dry * m, integrated by a damped Euler
        m += 0.5 * (wet * (1.0 - m) - dry * m);
    }
    m
}

// The logistic grown by a per-year loop (years steps for every texel):
fn moss_cover_iterated(rate: f32, years: f32, c0: f32) -> f32 {
    let mut cover = c0;
    let steps = (years * 12.0) as usize;
    for _ in 0..steps {
        cover += rate / 12.0 * cover * (1.0 - cover);
    }
    cover
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the attractor and the closed-form growth, evaluated once
// (object.rs:930-952 verbatim shape — the source's own comments name the
// law twice: "Steady-state moisture is wetting / (wetting + drying)." at
// :932 and "Steady state again." at :941 for the dirt balance):
fn steady_moisture(wet: f32, dry: f32) -> f32 {
    // the equilibrium of dm/dt = wet*(1-m) - dry*m is the ratio form:
    // 0 = wet - wet*m - dry*m  =>  m* = wet / (wet + dry)
    wet / (wet + dry)
}

fn dirt_cover(dep: f32, wash: f32) -> f32 {
    // the same two-sided balance, the deposition-vs-washing attractor
    dep / (dep + wash)
}

fn moss_cover(rate: f32, years: f32, c0: f32) -> f32 {
    // the exact logistic solution with initial cover c0:
    // dC/dt = r*C*(1-C)  =>  C(t) = 1 / (1 + (1/c0 - 1) * e^(-r t))
    1.0 / (1.0 + (1.0 / c0 - 1.0) * (-rate * years).exp())
}
// The source's moss line (object.rs:951-952):
//   let c0 = 0.004 * (2.8 * fbm3(p, 2.5, 5, 0.55, seed ^ 0x3055)).exp();
//   let cover = 1.0 / (1.0 + (1.0 / c0 - 1.0) * (-rate * w.years).exp());
// — the seeded initial cover rides the SAME closed form: the fbm-seeded
// c0 is the logistic's X0, w.years its age, one exp() serves every texel.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_attractor_is_the_fixed_point() {
        for &(wet, dry) in &[(1.0f32, 3.0f32), (4.0, 1.0), (0.3, 0.7), (9.0, 0.1)] {
            let closed = steady_moisture(wet, dry);
            let flow = wet * (1.0 - closed) - dry * closed;
            assert!(flow.abs() < 1e-5, "flow {flow}");
        }
    }

    #[test]
    fn logistic_known_answers() {
        let rate = 0.8f32;
        let c0 = 0.004f32;
        assert!((moss_cover(rate, 0.0, c0) - c0).abs() < 1e-9);
        assert!(moss_cover(rate, 100.0, c0) > 0.999);
    }
}
"#
        .to_string(),
        context_notes: Some("Grade C+ — NotBenchable-by-domain (the validator prices neither an authoring-stage evaluation shape nor an iteration-vs-closed-form accuracy axis; the decision content is the ATTRACTOR-IS-THE-FORM reading). ⛔ THE LAW (xirtus/MapSynth @ 8b407c5f54c6 src/object.rs:930-952 — T0 clone HEAD == pin EXACT, quotes byte-verified; MPL-2.0; the verdict fbaba251-r1's line corrections: the moisture code line :932 (comment :925-926), the dirt code line :941 (comment :935), the moss cover :951-952). THE SOURCE'S THREE CLOSED FORMS (each named by its own comment): (1) moisture — the code line :932, its comment 'Steady-state moisture is wetting / (wetting + drying).' at :925-926: `let m = wet / (wet + dry);` where wet = 2.0·rain + runoff + wick + 0.25·pit and dry = 0.3 + 1.2·sun + 0.2·v — the exact equilibrium of dX/dt = wet·(1−X) − dry·X (a CSTR/linear balance: the fixed point of the linear ODE is the ratio of the source flux to the total flux); (2) dirt — the code line :941, its comment 'Steady state again.' at :935: `let d = smooth(0.25, 0.85, dep / (dep + wash));` — the deposition-vs-washing attractor dep/(dep+wash), the smoothstep AFTER the balance (a render map, not the attractor itself); (3) moss — :951-952: `let cover = 1.0 / (1.0 + (1.0 / c0 - 1.0) * (-rate * w.years).exp());` — the exact closed-form logistic solution with the fbm-seeded initial cover c0 (c0 = 0.004·exp(2.8·fbm3(...))) and the age w.years: the whole colony history is one exp() per texel, no growth loop. THE RULE: when a quantity's DEFINITION is an equilibrium ('steady state is A/(A+B)'), the ratio form IS the implementation — an iteration loop re-derives the attractor badly (convergence accidental, damping arbitrary, O(steps) per element per evaluation) and a clamp/lerp fake does not saturate at the balance's own fixed points; when a growth process has a closed-form solution (logistic from seed over age), the closed form replaces the loop exactly. WHY 'complexity' NOT 'numerics': the shipped fix removes a loop/restructure, the arithmetic is the balance's own — the decision is evaluate-the-form vs simulate-to-it. ANTI-REGIMES: balances WITHOUT closed-form attractors (coupled nonlinear systems — iterate or integrate properly, never a ratio guess); time-varying fluxes where the transient matters (the attractor is the WRONG answer mid-transient — the rule binds quantities DEFINED as steady states, the source's comments say so); logistic runs whose age is unbounded (the closed form is exact for any t — but a consumer wanting the PATH needs the integration). DEDUP (greps at landing HEAD, hits READ): steady-state/closed-form/logistic = ZERO rule owners (entries_02's 'steady-state footprint' + 'closed form' are test prose about alloc counting, entries_03's 'closed-form identical' is a bench comment — no rule); the GRAPE-M Rodrigues closed-form family lives in katgpt-rs (a rotation group action — different axis). NotBenchable-by-domain bench_spec None. FIXTURES ORIGINAL: the f632_c3 arms pin the ratio attractor against a converged iterative reference, the dirt form, the logistic known-answers (c0 → cover at ages 0 / 1 / large), and the clamped/lerp fakes' wrong saturation. CITE: xirtus/MapSynth @ 8b407c5f54c6 — src/object.rs:930-952 (m :932, dirt :941, moss :951-952; the comments :925-926/:935), MPL-2.0. Batch 632 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'MapSynth C3').".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// C9 — the same-shape interpolation guard (`MapSynth` `object.rs`
/// `SunTimes` lookup).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn shape_agreement_gates_row_interpolation() -> PerfRule {
    PerfRule {
        rule_id: "shape-agreement-gates-row-interpolation".to_string(),
        name: "interpolating STRUCTURED table rows (rows whose meaning depends on internal shape flags — a lit window present or absent, a gap present or absent, a branch taken or not) gates on SHAPE AGREEMENT between the two bracketing rows: when the shapes agree, interpolate the structure fields and evaluate once; when they disagree, blend the rows' EVALUATED VALUES (eval(r0)·(1−w) + eval(r1)·w) and never interpolate the structure fields — a blended boundary pair can produce a shape neither row had (the phantom lit window), which no consumer of the table can observe as a legitimate row".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (interpolate the boundaries unconditionally — across a shape
// disagreement the blended boundary pair invents a shape NEITHER row
// has):
#[derive(Clone, Copy)]
pub struct Row([f32; 4]); // [rise, set, gap_start, gap_end]; lit iff rise <= set

fn eval_row(r: [f32; 4], h: f32) -> f32 {
    let win = |a: f32, b: f32| {
        ((h - a) / 0.2 + 0.5).clamp(0.0, 1.0) * ((b - h) / 0.2 + 0.5).clamp(0.0, 1.0)
    };
    if r[0] <= r[1] {
        win(r[0], r[1]) * (1.0 - if r[2] <= r[3] { win(r[2], r[3]) } else { 0.0 })
    } else {
        0.0
    }
}

fn lookup_naive(rows: &[Row; 2], w: f32, h: f32) -> f32 {
    let r0 = rows[0].0;
    let r1 = rows[1].0;
    // the blended boundaries — NO shape check:
    let rb = [0usize, 1, 2, 3].map(|k| r0[k] + (r1[k] - r0[k]) * w);
    eval_row(rb, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_disagreement_blends_boundaries() {
        // winter (unlit, no gap) + summer (lit, no gap) — the MODEL rows
        // this rule's witness uses (see the notes for the PIN's own
        // dark-row sentinel form): at w = 0.5 the blend invents a lit
        // window (rise 7.5 < set 14.0) NEITHER row has.
        let winter = Row([9.0, 8.0, 9.0, 8.0]);
        let summer = Row([6.0, 20.0, 20.0, 6.0]);
        let rb = [0usize, 1, 2, 3].map(|k| winter.0[k] + (summer.0[k] - winter.0[k]) * 0.5);
        assert!(rb[0] <= rb[1], "the blend invents a lit window");
        assert!(eval_row(rb, 12.0) > 0.9, "the phantom noon is bright");
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the shape gate (object.rs:334-347 verbatim shape — the doc
// comment IS the law: "interpolated between the two nearest season rows
// (when both rows have the same shape), then the lit window minus the
// gap is evaluated with soft edges."):
#[derive(Clone, Copy)]
pub struct Row([f32; 4]);

fn eval_row(r: [f32; 4], h: f32) -> f32 {
    let win = |a: f32, b: f32| {
        ((h - a) / 0.2 + 0.5).clamp(0.0, 1.0) * ((b - h) / 0.2 + 0.5).clamp(0.0, 1.0)
    };
    if r[0] <= r[1] {
        win(r[0], r[1]) * (1.0 - if r[2] <= r[3] { win(r[2], r[3]) } else { 0.0 })
    } else {
        0.0
    }
}

fn lookup(rows: &[Row; 2], w: f32, h: f32) -> f32 {
    let r0 = rows[0].0;
    let r1 = rows[1].0;
    // the shape agreement: the lit/unlit flag AND the gap flag must agree
    let same = (r0[0] <= r0[1]) == (r1[0] <= r1[1]) && (r0[2] <= r0[3]) == (r1[2] <= r1[3]);
    if same && r0[0] <= r0[1] {
        // same shape AND lit: the boundaries interpolate, ONE evaluation
        eval_row([0usize, 1, 2, 3].map(|k| r0[k] + (r1[k] - r0[k]) * w), h)
    } else {
        // shapes disagree (or both unlit): blend the EVALUATED values —
        // never the structure fields; the result is a brightness ramp
        // between two legitimate rows, never a phantom row
        eval_row(r0, h) * (1.0 - w) + eval_row(r1, h) * w
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mismatch_blends_values_never_boundaries() {
        let winter = Row([9.0, 8.0, 9.0, 8.0]);
        let summer = Row([6.0, 20.0, 20.0, 6.0]);
        let rows = [winter, summer];
        let gated = lookup(&rows, 0.5, 12.0);
        let expected = eval_row(winter.0, 12.0) * 0.5 + eval_row(summer.0, 12.0) * 0.5;
        assert!((gated - expected).abs() < 1e-6);
        assert!(gated < 0.55, "no phantom noon ({gated})");
    }

    #[test]
    fn same_shape_boundary_interp() {
        let r0 = Row([6.0, 19.0, 12.0, 13.0]);
        let r1 = Row([7.0, 18.0, 12.5, 13.0]);
        let rows = [r0, r1];
        let gated = lookup(&rows, 0.25, 15.0);
        let rb = [0usize, 1, 2, 3].map(|k| r0.0[k] + (r1.0[k] - r0.0[k]) * 0.25);
        assert!((gated - eval_row(rb, 15.0)).abs() < 1e-6);
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the win is a correctness/decision axis — no phantom shape exists — the validator prices neither; the Batch-136 annotation class). ⛔ THE LAW (xirtus/MapSynth @ 8b407c5f54c6 src/object.rs:334-347 — T0 clone HEAD == pin EXACT, quotes byte-verified; MPL-2.0). THE SOURCE'S OWN SHAPE (object.rs:337-347, the SunTimes::lookup): the season table rows are [rise, set, gap_start, gap_end] with the LIT FLAG r[0] <= r[1] (rise after set = no lit window — the dark row) and the GAP FLAG r[2] <= r[3] (an eclipsed gap inside the window); the gate is `let same = (r0[0] <= r0[1]) == (r1[0] <= r1[1]) && (r0[2] <= r0[3]) == (r1[2] <= r1[3]);` then `if same && r0[0] <= r0[1] { eval(interpolated) } else { eval(r0) * (1.0 - w) + eval(r1) * w }` — the source's doc comment states the condition verbatim ('interpolated between the two nearest season rows (when both rows have the same shape)'). ⛔ THE PIN'S DARK-ROW SENTINEL (the verdict fbaba251-r1's disclosure demand): the source's UNLIT rows do not store rise > set prose-values — they store the sentinel `[1e3, -1e3, 1e3, -1e3]` (rise far past set, the gap flag false by the same inequality); with the sentinel the NAIVE blend of a lit 6–20 day against a dark row stays DARK until w ≈ 0.992 (the blend crosses rise ≤ set only when the 1e3/−1e3 pair is ~99.2% diluted) and then snaps on — the season transition is a near-step, not a ramp, and NO phantom day appears at mid-season; the phantom-lit-window witness is THIS RULE'S MODEL-ROWS construct (gentle rise>set values), which is the right teaching form for the GENERAL law (any consumer's rows can disagree) — the rule says so explicitly so the source's own behavior is never misquoted. THE WAVE'S BEST FIND (the 314 ledger row): the general law beneath the season case — a table whose rows carry STRUCTURE (presence flags, branch topology, signed regions) must gate boundary interpolation on structure agreement, because interpolating structure fields across a disagreement manufactures a shape NEITHER row has (the phantom lit window: no-day + 16h-day blends to a bogus short day whose brightness ramps through a fake noon — the value field inherits a shape no consumer can observe as legitimate). THE EVALUATED-VALUES BLEND: on mismatch, eval(r0)·(1−w) + eval(r1)·w — a brightness/level ramp between two legitimate evaluations; the result is always in the convex hull of real rows' outputs, never a new row. THE BOTH-UNLIT ARM (in-source `same && r0[0] <= r0[1]`): two agreeing UNLIT rows take the blend arm too — the boundaries of an unlit window are meaningless (the sentinel stores them as 1e3/−1e3), so even agreeing shapes only boundary-interpolate when the shared shape is LIT; the blend arm returns 0·(1−w) + 0·w = 0 correctly. ANTI-REGIMES: rows whose fields are ALL continuous quantities with no internal flags (plain numeric lerp tables — the gate is dead weight); consumers that WANT shape morphing (an animation deliberately crossing states — but then the crossed shape must be a defined row, not an artifact); tables where every row provably shares one shape (the gate folds away). DEDUP (greps at landing HEAD, hits READ): same-shape/phantom/shape-gate = ZERO rule owners (entries_126's seam lattice is mesh SIMPLIFICATION topology — collapse kinds, not interpolation; entries_11's 'same shape' is fixture prose); interpolation vocabulary hits only entries_126's provenance prose (Van Sandt interpolation search — a different interpolation). The corpus carries zero structured-row-lerp content. NotBenchable-by-domain bench_spec None. FIXTURES ORIGINAL: the f632_c9 arms re-derive the lit/gap flags, the same-shape boundary-interp cell, the mismatch blend cell (the phantom-day witness on the model rows: the naive blend produces rise < set — a lit window — while the gated blend stays in the rows' convex hull), the PIN-sentinel cell `f632_c9_pin_dark_row_sentinel` (the naive blend of a lit day vs the [1e3,−1e3,1e3,−1e3] dark row is DARK at w = 0.99 and snaps on past ~0.992, while the gated lookup ramps gated(w) == w at noon — disclosed, never quoted as a phantom), and the both-unlit arm. CITE: xirtus/MapSynth @ 8b407c5f54c6 — src/object.rs:334-347, MPL-2.0. Batch 632 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'MapSynth C9' — 'the wave's best find' per the ledger row).".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// N2 — the monotone-partial-sum early abandon (`polymour` `retopo.rs`
/// `contours_bridge`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
fn monotone_accumulator_early_abandon_at_incumbent() -> PerfRule {
    PerfRule {
        rule_id: "monotone-accumulator-early-abandon-at-incumbent".to_string(),
        name: "a candidate search whose score is a running sum of non-negative per-item terms and whose only consumer is a min-comparison abandons the candidate the moment its PARTIAL SUM reaches the incumbent best-so-far — the running partial sum IS a lower bound on any completion of this candidate (every remaining term is >= 0) and the incumbent is the threshold it is compared against; the bound dies the moment a term can be negative or the final score is consumed for anything but the min (normalization, reporting, a threshold on the score itself)".to_string(),
        category: "complexity".to_string(),
        buggy_code: r#"// NAIVE (every candidate pays every term — 2·n² distance evaluations
// for the two-direction cyclic alignment; the reversal IS part of the
// search space — dropping it halves the ring's alignments and misses
// the reversed winner):
fn align_rings_full(
    pa: &[f32],
    pb: &[f32],
) -> (f32, usize) {
    let n = pa.len();
    let mut best_cost = f32::INFINITY;
    let mut best_shift = 0usize;
    for rev in [false, true] {
        // the candidate ring runs forward or REVERSED — two distinct
        // cyclic alignments per shift
        let candidate: Vec<f32> = if rev {
            pb.iter().rev().cloned().collect()
        } else {
            pb.to_vec()
        };
        for shift in 0..n {
            let mut cost = 0.0f32;
            for i in 0..n {
                // every (rev, shift) candidate walks ALL n terms
                let d = pa[i] - candidate[(i + shift) % n];
                cost += d * d;
            }
            if cost < best_cost {
                best_cost = cost;
                best_shift = shift;
            }
        }
    }
    (best_cost, best_shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed_ring_wins_somewhere() {
        // pb = reverse(pa) makes the rev arm's candidate (reverse(pb))
        // equal pa exactly — cost 0 lives ONLY in the rev arm; a search
        // that drops the reversal misses the winner entirely.
        let pa: Vec<f32> = (0..8).map(|i| i as f32).collect();
        let pb: Vec<f32> = pa.iter().rev().cloned().collect();
        let (cost, _) = align_rings_full(&pa, &pb);
        assert!(cost < 1e-6, "the reversed alignment is the winner: {cost}");
    }
}
"#
        .to_string(),
        fixed_code: r#"// FIXED: the partial sum is a lower bound — abandon at the incumbent
// (retopo.rs:988-1003 shape, the abandon added, the reversal KEPT —
// the RUNNING PARTIAL SUM is the lower bound on any completion (every
// term d*d >= 0) and the incumbent is the THRESHOLD it is compared
// against):
fn align_rings(
    pa: &[f32],
    pb: &[f32],
) -> (f32, usize) {
    let n = pa.len();
    let mut best_cost = f32::INFINITY;
    let mut best_shift = 0usize;
    for rev in [false, true] {
        let candidate: Vec<f32> = if rev {
            pb.iter().rev().cloned().collect()
        } else {
            pb.to_vec()
        };
        for shift in 0..n {
            let mut cost = 0.0f32;
            let mut abandoned = false;
            for i in 0..n {
                let d = pa[i] - candidate[(i + shift) % n];
                cost += d * d;
                if cost >= best_cost {
                    // the running partial sum is a LOWER BOUND on this
                    // candidate's completion (the remaining terms are all
                    // >= 0) — the incumbent is the threshold; stop paying
                    abandoned = true;
                    break;
                }
            }
            if !abandoned && cost < best_cost {
                best_cost = cost;
                best_shift = shift;
            }
        }
    }
    (best_cost, best_shift)
}
// The incumbent-first discipline: seed best_cost with ONE full
// evaluation (the shift-0 unrotated candidate is a natural seed) so the
// bound is finite from the second candidate onward — REDUNDANT with the
// plain shift-0-first loop order (the first candidate completes in full
// and IS the seed), load-bearing only when the candidate ORDER is not
// shift-0-first; on well-aligned rings most poor shifts abandon after
// the first few terms — the search drops from 2·n² terms to O(2·n·k)
// where k is the average terms paid before the partial sum clears the
// incumbent.

#[cfg(test)]
mod tests {
    use super::*;

    // the reference search (the naive form, every candidate pays all n
    // terms) — the abandon form must agree with it on every fixture
    fn align_rings_full(pa: &[f32], pb: &[f32]) -> (f32, usize) {
        let n = pa.len();
        let mut best_cost = f32::INFINITY;
        let mut best_shift = 0usize;
        for rev in [false, true] {
            let candidate: Vec<f32> = if rev {
                pb.iter().rev().cloned().collect()
            } else {
                pb.to_vec()
            };
            for shift in 0..n {
                let mut cost = 0.0f32;
                for i in 0..n {
                    let d = pa[i] - candidate[(i + shift) % n];
                    cost += d * d;
                }
                if cost < best_cost {
                    best_cost = cost;
                    best_shift = shift;
                }
            }
        }
        (best_cost, best_shift)
    }

    #[test]
    fn same_winner_as_full_search() {
        let pa: Vec<f32> = (0..64).map(|i| (i as f32 * 0.37).sin()).collect();
        let pb: Vec<f32> = (0..64).map(|i| ((i as f32 + 13.0) * 0.37).sin()).collect();
        let (c_a, s_a) = align_rings(&pa, &pb);
        let (c_f, s_f) = align_rings_full(&pa, &pb);
        assert_eq!(s_a, s_f);
        assert!((c_a - c_f).abs() < 1e-4, "{c_a} vs {c_f}");
    }

    #[test]
    fn reversed_ring_wins_and_is_found() {
        // the reversal stays in the search space: pb = reverse(pa) makes
        // the REV arm's candidate (reverse(pb)) equal pa exactly — cost
        // 0 lives ONLY in the rev arm; a search that drops the reversal
        // misses the winner entirely (the verdict fbaba251-r1's B5
        // witness: the first draft's fix dropped the rev loop and
        // returned the next-best cost instead of 0).
        let pa: Vec<f32> = (0..8).map(|i| i as f32).collect();
        let pb: Vec<f32> = pa.iter().rev().cloned().collect();
        let (cost, _) = align_rings(&pa, &pb);
        assert!(cost < 1e-6, "the reversed winner must be found: {cost}");
    }

    #[test]
    fn negative_term_kills_the_bound() {
        // the anti-regime witness: a signed cost term breaks monotonicity
        let partial = 10.0f32;
        let incumbent = 8.0f32;
        let completed = partial + (-20.0f32);
        assert!(partial >= incumbent);
        assert!(completed < incumbent, "the completion beats the incumbent");
    }
}
"#
        .to_string(),
        context_notes: Some("Grade B− — NotBenchable-by-domain (the win is a search-cost axis on an authoring-stage retopo tool — priceable in principle but the pool-wave posture is decision content; disclosed honestly: a bench cell COULD exist, the fixture measures the abandon rate as an arm instead, per the Batch-629-631 pool precedent). ⛔ THE LAW (xirtus/polymour @ 8234e5a1af20 crates/sex-3d/src/retopo.rs:988-1003 — T0 clone HEAD == pin EXACT, quotes byte-verified; GPL-3.0-only — transcription-only posture, outbound-PR fail-closed). THE SOURCE'S SHAPE (contours_bridge, the closed-contour ring bridging): `let mut best_cost = f32::INFINITY;` then for rev in [false, true] (the candidate ring REVERSED for rev — the reversal IS part of the search space: two distinct cyclic alignments per shift; the verdict fbaba251-r1's B5 caught the first draft's fix DROPPING the rev loop, which halves the alignments and misses the reversed winner — the reversal is KEPT in both shipped strings) × shift in 0..n, the inner `for i in 0..n` accumulates `cost += (pa - pb).length_squared()` over ALL n terms before the `if cost < best_cost` update — every (rev, shift) candidate pays 2n² distance terms total. THE MECHANISM THE RULE ADDS: length_squared() >= 0 for every term, so the RUNNING PARTIAL SUM is a MONOTONE lower bound on the candidate's final cost; once it reaches the incumbent best_cost, no completion of this candidate can win — break. THE NAME'S DIRECTION (the verdict r1's wording correction): the partial sum IS the lower bound on the completion; the incumbent is the THRESHOLD it is compared against — never 'the incumbent is a lower bound'. THE INCUMBENT-FIRST SEED: the naive form starts best_cost = INFINITY (every candidate pays everything until one completes); seeding the incumbent from ONE full evaluation (shift 0, no rotation — a natural seed the source's own best_b init already carries as the fallback answer) makes the bound finite from candidate 2 onward; the seed is REDUNDANT with shift-0-completing-in-full in the plain loop order (the first candidate IS the seed) — the seed discipline matters only when the candidate ORDER is not shift-0-first. THE WIN SHAPE: on rings where the true alignment is found early (or the seed is decent), most poor shifts abandon after k << n terms; worst case (all candidates near-tie at the optimum) degrades to the full 2n² — the abandon is never slower. THE BOUND DIES WHEN: any term can be negative (signed costs, bonus terms — a partial sum is then not a lower bound); the final score is consumed beyond the min (normalizing best_cost, reporting it, thresholding the SEARCH on the score value — the abandoned candidates' true totals are unknown, so any consumer of the score DISTRIBUTION is wrong); the comparison is against a FIXED threshold rather than the incumbent (a threshold is also a valid bound — the rule names the incumbent form, the threshold form is the same mechanism with a constant bound). KIN (adjudicated at the verdict fbaba251-r1's B6, never merged): `entries_88` gate-cut-fitted-on-serving-representation's TAYLOR-BOUND FACE (:128 — the provable-Taylor-bound skip, a best-candidate scan that skips every candidate whose PRECOMPUTED bound cannot beat the incumbent, seed-first) is the CLOSEST KIN: a precomputed per-candidate bound vs THIS rule's RUNNING partial sum — different bound SOURCES (derived before the loop vs accumulated inside it), the same incumbent-as-threshold shape; DISTINCT (a precomputed bound needs the algebra to exist; the partial-sum bound needs only non-negativity), compose-cite. `existential-witness-early-exit-scan` (entries_81) owns the PREDICATE-ARITY axis — an ∃ scan stops at the first witness, a ∀ enumeration keeps full reads (a boolean-consumption decision); THIS owns the monotone-cost-bound axis (a numeric incumbent as the threshold, not a witness event); compose on a search that both filters by witness and ranks by cost. `lower-bound-precheck-understates-never-fabricates` (entries_88:295) is the GOVERNOR on bounds that REFUSE (a fast-path precheck must understate, never fabricate a bound) — THIS rule's partial-sum bound is EXACT by monotonicity (no fabrication possible), so the governor's honesty clause is satisfied structurally; adjacent, cite. entries_25/34's 'partial sums' are SIMD accumulator banks (different axis entirely). ANTI-REGIMES: scores needing the full value (see above); negative-capable terms; candidates so cheap the branch check costs more than the terms (tiny n — the abandon is overhead there); searches where the incumbent starts at INFINITY AND no seed is natural (the first candidate still pays everything — seed one first). DEDUP (greps at landing HEAD, hits READ): early-abandon/partial-sum/lower-bound/branch-and-bound = entries_25's accumulator prose (F16 dot), entries_34's hadd butterfly partial sums (SIMD reduction), entries_88:295's lower-bound refuse-gate (the governor, adjacent), entries_81's witness early-exit (adjacent, adjudicated above), entries_88:128's Taylor-bound skip (the closest kin, adjudicated DISTINCT above — the landing greps missed it, the verdict r1 found it; the correction recorded here); best_cost/incumbent = the entries_88 hit (now cited). NotBenchable-by-domain bench_spec None (the fixture measures the abandon RATE and the never-loses property, not a wall cell — the pool-wave posture; a Pareto cell re-opens with the first serving-path consumer). FIXTURES ORIGINAL: the f632_n2 arms re-derive the monotone bound (a negative-term arm PROVES the bound dies), the abandon-at-incumbent identity on a misaligned candidate set (same winner as the full search, reversal kept), the reversed-ring-wins cell `f632_n2_reversed_ring_wins_and_is_found` (pb = reverse(pa) — cost 0 lives ONLY in the rev arm; the B5 witness), and the constant-ring all-tie posture (abandon never slower). CITE: xirtus/polymour @ 8234e5a1af20 — crates/sex-3d/src/retopo.rs:988-1003 (contours_bridge), GPL-3.0-only (transcription-only). Batch 632 / Plan 635 T6 pool clause / Research 639 wave-2 (the pool atom 'polymour N2').".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

/// Batch 632 — the wave-2 POOL tranche 4 (Plan 635 T6 pool clause /
/// Research 639 wave-2): the `MapSynth` material-fitting family +
/// the `polymour` retopo search.
pub fn entries() -> Vec<PerfRule> {
    vec![
        stamp_profile_first_volume_normalization(),
        banked_time_spends_covered_units_only(),
        closed_form_balance_attractor_evaluated_once(),
        shape_agreement_gates_row_interpolation(),
        monotone_accumulator_early_abandon_at_incumbent(),
    ]
}
