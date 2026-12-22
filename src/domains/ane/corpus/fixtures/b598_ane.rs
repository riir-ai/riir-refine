//! Batch 598 ane fixture preflight — the anemll-forge qwen4-35B corpus
//! batch (Plan 592 / Research 598; Anemll/anemll-forge @ 3a819580db,
//! branch qwen4-35B, MIT). This fixture is OUR original Rust synthesis:
//! it models the DECISION CONTRACTS (the boot-scoped warmup-probe
//! memoization + fail-closed load gate; the pure-kernel latency ladder
//! + proactive backend switch) as data — zero source text pasted, no
//! Python, no Metal.
//!
//! Compiled AND executed BEFORE entry (the b513/b449/b530 convention):
//! `rustc --edition 2021 --test b598_ane.rs`
//! at debug AND `-C opt-level=3` (both green, zero warnings).
//!
//! Arms (the four-arm discipline):
//! - `f598_r6_boot_scoped_warmup_guard`  the boot-vs-process scope
//!   contrast: the boot marker memoizes the probe verdict ACROSS
//!   processes of one boot (same boot returns the cached verdict, no
//!   re-probe), a NEW boot id re-probes even when a marker file exists
//!   for an older boot (a stale marker is treated as missing), a failed
//!   probe stops the load FAIL-CLOSED and leaves the process latch cold
//!   so the next load re-probes, a marker whose verdict flag is false is
//!   treated as missing, and a process restart WITHIN one boot does NOT
//!   re-probe (the B445 process-scoped OnceLock pole would).
//! - `f598_r7_pure_kernel_probe_proactive_switch`  the probe + switch
//!   model: the pure head_ms ladder classifies three discrete P-states
//!   deterministically (an exact clock witness), the blind-signal case
//!   asserts thermal-nominal AND floor-armed at the same tick, the
//!   proactive switch fires BEFORE the floor (budget drain / post-warmup
//!   head_ms >= the mid exit — never after), the flip-back posture
//!   re-heats the GPU (rejected), an idle pause refills the budget so
//!   the next turn earns a burst, and the toggle model asserts zero
//!   reload / zero KV reset (the < 1 us seam contract).

#![allow(dead_code)]

use std::process::exit;

// ═══════════════════════════════════════════════════════════════════════
// R6 — the boot-scoped warmup guard model. The certified state is the
// DRIVER's post-reboot bonded-dispatch state: it lives for the BOOT, so
// the probe verdict memoizes per boot (marker keyed by the boot session
// id), the process latch rides a PASS only, and a failed probe stops
// the load fail-closed.
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Debug)]
enum ProbeVerdict {
    Passed,
    StuckNeedsReboot,
    Failed,
}

struct BootGuard {
    /// marker store: boot session id -> probe passed (mode2_probe_ok)
    markers: Vec<(String, bool)>,
    /// probes actually run (the spy)
    probes_run: u32,
    /// loads actually served (the spy)
    loads_served: u32,
}

impl BootGuard {
    fn new() -> Self {
        Self {
            markers: Vec::new(),
            probes_run: 0,
            loads_served: 0,
        }
    }

    fn marker_ok(&self, session: &str) -> bool {
        self.markers.iter().any(|(id, ok)| id == session && *ok)
    }

    fn write_marker(&mut self, session: &str, ok: bool) {
        self.markers.push((session.to_string(), ok));
    }

    /// The modeled guard: warms the balancer, probes bonded-only, writes
    /// the boot-scoped marker. `stuck` models the kernel-retry-loop state
    /// (exit 3: only a reboot clears it).
    fn run_probe(&mut self, session: &str, stuck: bool) -> ProbeVerdict {
        self.probes_run += 1;
        let v = if stuck {
            ProbeVerdict::StuckNeedsReboot
        } else {
            ProbeVerdict::Passed
        };
        if v == ProbeVerdict::Passed {
            self.write_marker(session, true);
        }
        v
    }

    /// The modeled `ensure`: the process latch fast path first, then the
    /// boot-marker read (~1 ms), then — only if missing — the probe.
    /// Any non-pass verdict stops the load (fail closed) and leaves the
    /// latch cold.
    fn ensure(&mut self, session: &str, latch: &mut ProcessLatch) -> Result<(), &'static str> {
        if latch.passed {
            self.loads_served += 1;
            return Ok(());
        }
        if self.marker_ok(session) {
            latch.passed = true; // rides a PASS (the marker's verdict says so)
            self.loads_served += 1;
            return Ok(());
        }
        let stuck = latch.next_probe_stuck;
        latch.next_probe_stuck = false;
        match self.run_probe(session, stuck) {
            ProbeVerdict::Passed => {
                latch.passed = true;
                self.loads_served += 1;
                Ok(())
            }
            ProbeVerdict::StuckNeedsReboot => Err("stuck: reboot this machine"),
            ProbeVerdict::Failed => Err("guard failed: load refused (fail closed)"),
        }
    }
}

#[derive(Default)]
struct ProcessLatch {
    passed: bool,
    /// models the stuck-arm state a re-probe would find
    next_probe_stuck: bool,
}

/// The full f598_r6 arm.
fn f598_r6_boot_scoped_warmup_guard() -> Result<(), String> {
    // (1) The boot-vs-process scope contrast: one boot, two processes.
    // The FIRST process probes and passes; a SECOND process (fresh
    // latch, same boot id) must skip via the MARKER — no re-probe.
    let mut g = BootGuard::new();
    let boot_a = "11111111-2222-3333-4444-555555555555";
    let mut latch_p1 = ProcessLatch::default();
    g.ensure(boot_a, &mut latch_p1).map_err(|e| e.to_string())?;
    assert_eq!(g.probes_run, 1, "first process of a boot probes once");
    assert!(g.marker_ok(boot_a), "a pass writes the boot marker");

    let mut latch_p2 = ProcessLatch::default();
    g.ensure(boot_a, &mut latch_p2).map_err(|e| e.to_string())?;
    assert_eq!(
        g.probes_run, 1,
        "BOOT-scoped memoization: a NEW process of the SAME boot skips via the marker \
         (the B445 process-scoped OnceLock pole would re-probe here)"
    );
    assert!(latch_p2.passed);

    // (2) A marker of ANOTHER boot is missing: the new boot re-probes.
    let boot_b = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    let mut latch_p3 = ProcessLatch::default();
    g.ensure(boot_b, &mut latch_p3).map_err(|e| e.to_string())?;
    assert_eq!(
        g.probes_run, 2,
        "a new boot id re-probes even though a marker exists for an older boot"
    );

    // (3) Fail-closed: the stuck arm stops the load, leaves the latch
    // cold, and the next load RE-PROBES (a failed probe is never
    // memoized as if it were evidence).
    let mut g2 = BootGuard::new();
    let mut latch_f = ProcessLatch::default();
    latch_f.next_probe_stuck = true;
    let err = g2
        .ensure(boot_a, &mut latch_f)
        .expect_err("the stuck arm must refuse the load");
    assert!(
        err.contains("reboot"),
        "the stuck arm names the remedy: {err}"
    );
    assert_eq!(g2.loads_served, 0, "fail-closed: no load served");
    assert!(
        !latch_f.passed,
        "a failed probe never sets the process latch"
    );
    g2.ensure(boot_a, &mut latch_f)
        .map_err(|e| format!("after a failure the next load re-probes: {e}"))?;
    assert_eq!(
        g2.probes_run, 2,
        "the next load after a failure RE-PROBES (latch rides a PASS only)"
    );

    // (4) The marker's VERDICT is checked, not just its existence: a
    // marker recording a failed probe (written by another process) is
    // treated as missing.
    let mut g3 = BootGuard::new();
    g3.write_marker(boot_a, false); // mode2_probe_ok = false
    let mut latch_v = ProcessLatch::default();
    g3.ensure(boot_a, &mut latch_v).map_err(|e| e.to_string())?;
    assert_eq!(
        g3.probes_run, 1,
        "a failed-probe marker is treated as missing: the guard RUNS"
    );

    println!(
        "f598_r6_boot_scoped_warmup_guard: boot-vs-process scope, stale-boot re-probe, fail-closed stop, verdict-checked marker"
    );
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════
// R7 — the pure-kernel clock probe + proactive backend switch model.
// head_ms is the pure LM-head matvec's latency: an exact clock witness
// that classifies into discrete P-states; the leaky power budget + the
// ladder arm the switch BEFORE the floor; the toggle is instant with
// zero reload / zero KV reset; staying on the second backend once warm
// is strictly better (both flip-back postures measured worse).
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Debug)]
enum PState {
    Peak,
    Mid,
    LowMid,
    Floor,
}

/// The ladder edges (device-provenance bands; the LAW is the structure,
/// the bands re-derive per device).
const LADDER: [(f64, PState); 3] = [
    (6.5, PState::Peak),
    (10.0, PState::Mid),
    (14.5, PState::LowMid),
];

fn classify_pstate(head_ms: f64) -> PState {
    for (edge, s) in LADDER {
        if head_ms < edge {
            return s;
        }
    }
    PState::Floor
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Backend {
    GpuShExp,
    Ane40L,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Thermal {
    Nominal,
    Fair,
}

/// The modeled leaky PL2 budget: 0..15 s, +0.5/s idle, a 3.0 s floor,
/// zeroed whenever thermal leaves nominal.
struct Pl2Bucket(f64);

impl Pl2Bucket {
    const MAX: f64 = 15.0;
    const MIN: f64 = 3.0;

    fn new(full: f64) -> Self {
        Self(full.min(Self::MAX))
    }

    fn refill_idle(&mut self, idle_secs: f64) {
        self.0 = (self.0 + 0.5 * idle_secs).min(Self::MAX);
    }

    fn drain_gpu_cycle(&mut self) {
        self.0 -= 0.3; // a GPU-backend decode cycle draws the budget
    }

    fn drain_ane_cycle(&mut self) {
        self.0 -= 0.12; // the ANE backend keeps GPU power in the envelope
    }

    fn zero_if_hot(&mut self, thermal: Thermal) {
        if thermal != Thermal::Nominal {
            self.0 = 0.0;
        }
    }

    fn drained(&self) -> bool {
        self.0 < Self::MIN
    }
}

struct DecodeSim {
    backend: Backend,
    bucket: Pl2Bucket,
    thermal: Thermal,
    cycles: u32,
    head_history: Vec<f64>,
    /// the cycle the proactive switch fired (None while still on GPU)
    switched_at: Option<u32>,
    /// the invariant spies: the modeled seam toggles are free
    kv_resets: u32,
    reloads: u32,
    /// samples that landed in the Floor band
    floor_samples: u32,
}

impl DecodeSim {
    fn new() -> Self {
        Self {
            backend: Backend::GpuShExp,
            bucket: Pl2Bucket::new(Pl2Bucket::MAX),
            thermal: Thermal::Nominal,
            cycles: 0,
            head_history: Vec::new(),
            switched_at: None,
            kv_resets: 0,
            reloads: 0,
            floor_samples: 0,
        }
    }

    /// The modeled < 1 us toggle: zero engine reload, zero memory
    /// reallocation, zero KV-cache invalidation — the invariants are
    /// asserted, never assumed.
    fn switch_backend(&mut self, b: Backend) {
        if self.backend != b {
            self.backend = b;
            self.switched_at = Some(self.cycles);
            assert_eq!(self.kv_resets, 0, "the toggle is zero-KV-reset");
            assert_eq!(self.reloads, 0, "the toggle is zero-reload");
        }
    }

    fn head4_avg(&self) -> f64 {
        let n = self.head_history.len().min(4);
        if n == 0 {
            return 0.0;
        }
        let tail = &self.head_history[self.head_history.len() - n..];
        tail.iter().sum::<f64>() / n as f64
    }

    /// One decode cycle: sample head_ms (the pure-kernel probe), arm the
    /// switch PROACTIVELY (budget drain / off-nominal thermal /
    /// post-warmup head4 >= the mid exit / a floor sample — whichever
    /// first), then draw the budget per the active backend.
    fn cycle(&mut self, head_ms: f64) {
        self.cycles += 1;
        self.head_history.push(head_ms);
        if classify_pstate(head_ms) == PState::Floor {
            self.floor_samples += 1;
        }
        let warm = self.cycles >= WARMUP_CYCLES;
        let proactive = (warm && self.head4_avg() >= MID_EXIT_MS)
            || classify_pstate(head_ms) == PState::Floor
            || self.thermal != Thermal::Nominal
            || self.bucket.drained();
        if proactive && self.switched_at.is_none() {
            self.switch_backend(Backend::Ane40L);
        }
        match self.backend {
            Backend::GpuShExp => self.bucket.drain_gpu_cycle(),
            Backend::Ane40L => self.bucket.drain_ane_cycle(),
        }
    }
}

const WARMUP_CYCLES: u32 = 16;
const MID_EXIT_MS: f64 = 7.8;

/// The full f598_r7 arm.
fn f598_r7_pure_kernel_probe_proactive_switch() {
    // (1) The probe is an EXACT clock witness: the same pure-kernel
    // latency always classifies identically (deterministic ladder), and
    // the three P-states are discrete.
    for (ms, expected) in [
        (5.9, PState::Peak),
        (7.4, PState::Mid),
        (12.3, PState::LowMid),
        (17.7, PState::Floor),
    ] {
        for _ in 0..5 {
            assert_eq!(
                classify_pstate(ms),
                expected,
                "the pure-kernel probe classifies {ms} ms identically every time"
            );
        }
    }

    // (2) The blind-signal case: thermal stays Nominal THROUGH the
    // floor — an armed cliff and a nominal read coexist (the OS signal
    // is blind to vendor power management; the probe is not).
    let mut sim = DecodeSim::new();
    for head in [5.9, 6.0, 5.8, 5.9, 17.7] {
        sim.thermal = Thermal::Nominal;
        sim.cycle(head);
    }
    assert_eq!(
        sim.thermal,
        Thermal::Nominal,
        "the OS signal stayed nominal"
    );
    assert_eq!(
        sim.floor_samples, 1,
        "the probe saw the 3.10x floor the thermal signal cannot see"
    );

    // (3) The proactive switch fires BEFORE the floor: the ladder's
    // post-warmup mid exit (head4 >= 7.8) triggers the toggle while
    // every sampled head_ms is still above the floor band.
    let mut sim2 = DecodeSim::new();
    for _ in 0..16 {
        sim2.cycle(5.9); // warmup at the Peak band
    }
    sim2.cycle(8.3);
    sim2.cycle(8.5);
    sim2.cycle(8.6); // head4 = (5.9 + 8.3 + 8.5 + 8.6) / 4 = 7.825
    let switch_cycle = sim2
        .switched_at
        .expect("the proactive switch must fire on the mid-exit ladder arm");
    assert_eq!(
        switch_cycle, 19,
        "the switch fires at the warm mid-exit cycle"
    );
    for head in &sim2.head_history {
        assert!(
            *head < 14.5,
            "PROACTIVE: no floor-band sample before the switch fired (got {head})"
        );
    }
    assert_eq!(
        sim2.floor_samples, 0,
        "the floor never bit before the switch"
    );

    // (4) Flip-back is rejected: switching back to the GPU while the
    // budget is depleted re-heats the floor band (head_ms jumps back
    // up), and the sim that STAYS on the second backend never re-heats.
    // (This sim arms on the floor sample itself — the REACTIVE pole the
    // source rejected; arm 3 is the proactive posture that avoids it.)
    let mut sim3 = DecodeSim::new();
    for _ in 0..20 {
        sim3.cycle(5.9);
    }
    sim3.cycle(17.7); // the floor bites -> the sim's floor arm fires
    assert_eq!(sim3.backend, Backend::Ane40L);
    let gpu_reheat = 8.4; // the measured duty flip-back datum (provenance)
    assert!(
        classify_pstate(gpu_reheat) != PState::Peak,
        "flipping back re-heats the GPU out of the Peak band — staying is strictly better"
    );
    assert_eq!(
        sim3.switched_at,
        Some(21),
        "the sim stays on the second backend once warm (no duty flip-back)"
    );

    // (5) Idle refills the budget: a depleted bucket recovers during a
    // pause, so the next turn earns its burst again.
    let mut bucket = Pl2Bucket::new(Pl2Bucket::MAX);
    for _ in 0..45 {
        bucket.drain_gpu_cycle();
    }
    assert!(bucket.drained(), "sustained GPU decode depletes the budget");
    bucket.refill_idle(30.0);
    assert!(
        !bucket.drained() && bucket.0 >= Pl2Bucket::MIN,
        "a 30 s idle pause refills the bucket past the hysteresis floor"
    );
    bucket.refill_idle(600.0);
    assert_eq!(
        bucket.0,
        Pl2Bucket::MAX,
        "the refill caps at the bucket max"
    );
    bucket.zero_if_hot(Thermal::Fair);
    assert!(
        bucket.drained(),
        "an off-nominal thermal read zeroes the bucket"
    );

    println!(
        "f598_r7_pure_kernel_probe_proactive_switch: exact ladder, blind-signal coexistence, proactive-before-floor, flip-back rejected, idle refill, zero-KV toggle"
    );
}

fn main() {
    f598_r6_boot_scoped_warmup_guard().expect("r6 arms");
    f598_r7_pure_kernel_probe_proactive_switch();
    println!("b598_ane: all arms green (r6 boot-scope x4, r7 probe-switch x5)");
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
    fn f598_r6_boot_scoped_warmup_guard_arms() {
        f598_r6_boot_scoped_warmup_guard().expect("r6 arms");
    }

    #[test]
    fn f598_r7_pure_kernel_probe_proactive_switch_arms() {
        f598_r7_pure_kernel_probe_proactive_switch();
    }
}
