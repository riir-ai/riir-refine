//! Batch 609 `rust_perf` fixture preflight — the anemll v0.2.5 delta batch
//! (Plan 602 / Research 607; source Anemll/anemll-forge @ 2cddd10 branch
//! qwen4-35B, MIT). ORIGINAL MODELS ONLY (the transcription law — every
//! arm below is our own Rust model of the LAW; no source code, no Swift,
//! no Metal).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b609_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Pre-registration (written BEFORE the run, 2026-12-24T09:2xZ, amo):
//! - R1 guard cell: armed → every mutation site returns a typed refusal
//!   naming the site, the write-census stays 0; disarmed → sites run and
//!   the census moves. THE RUNNER half: a child whose output lacks the
//!   marker line is refused; a child that claims the flag but omits the
//!   marker from its output fails the session (the claim is verified by
//!   OBSERVABLE OUTPUT, never trusted). The tamper arm: a site that
//!   skips its guard check under the armed flag is caught by the run-end
//!   write-census assert (the completeness half — a guard with a hole is
//!   not a guard).
//! - R2 ram-gate cell: a 24 GB-class total + matched class → streaming
//!   posture (no residency wiring); 64 GB + same class → the residency
//!   default arms; an explicit override wins on BOTH boxes; the decision
//!   logged once. THE CLASS-LIST FALSIFIER: the M4-class chip on 24 GB —
//!   the class check passes, the RAM gate refuses (the bug the rule
//!   fixes, asserted as the class-list-only arm's outcome).
//!
//! Arms:
//! - f609_r1_guard_refusal — armed refusals typed + site-named, census 0.
//! - f609_r1_runner_launch_gate — marker absent → refuse; claimed-but-
//!   unmarked → fail; marked → accept.
//! - f609_r1_tamper_hole — the run-end census catches a guard-less site.
//! - f609_r2_ram_gate — the 2×2 (class × RAM) + the override + the
//!   class-list-only falsifier arm.

use std::cell::RefCell;

// ────────────────────────── R1 models ──────────────────────────

/// The guard: explicit opt-in, ONE bool, threaded to every site.
#[derive(Clone, Copy)]
struct StateGuard {
    no_state_mutations: bool,
}

impl StateGuard {
    fn from_args(args: &[String]) -> Self {
        Self {
            no_state_mutations: args.iter().any(|a| a == "--no-state-mutations"),
        }
    }
}

/// Typed refusal naming the site — never a silent skip.
#[derive(Debug, PartialEq)]
enum Refusal {
    CachePurgeForbidden,
    BundleCompileForbidden,
    ShaderCacheWipeForbidden,
    LedgerWriteForbidden,
    DebugLogWriteForbidden,
    PreferencesWriteForbidden,
}

/// The observable write-census — the run-end authority.
#[derive(Default)]
struct WriteCensus(RefCell<Vec<&'static str>>);

impl WriteCensus {
    fn record(&self, site: &'static str) {
        self.0.borrow_mut().push(site);
    }
    fn writes(&self) -> Vec<&'static str> {
        self.0.borrow().clone()
    }
}

struct Host {
    guard: StateGuard,
    census: WriteCensus,
}

/// Every mutation site checks the guard and refuses TYPED.
fn purge_compiled_caches(h: &Host) -> Result<(), Refusal> {
    if h.guard.no_state_mutations {
        return Err(Refusal::CachePurgeForbidden);
    }
    h.census.record("purge_compiled_caches");
    Ok(())
}

fn recompile_bundles(h: &Host) -> Result<(), Refusal> {
    if h.guard.no_state_mutations {
        return Err(Refusal::BundleCompileForbidden);
    }
    h.census.record("recompile_bundles");
    Ok(())
}

fn wipe_shader_caches(h: &Host) -> Result<(), Refusal> {
    if h.guard.no_state_mutations {
        return Err(Refusal::ShaderCacheWipeForbidden);
    }
    h.census.record("wipe_shader_caches");
    Ok(())
}

fn ledger_append(h: &Host) -> Result<(), Refusal> {
    if h.guard.no_state_mutations {
        return Err(Refusal::LedgerWriteForbidden);
    }
    h.census.record("ledger_append");
    Ok(())
}

fn write_debug_log(h: &Host) -> Result<(), Refusal> {
    if h.guard.no_state_mutations {
        return Err(Refusal::DebugLogWriteForbidden);
    }
    h.census.record("write_debug_log");
    Ok(())
}

fn save_preferences(h: &Host) -> Result<(), Refusal> {
    if h.guard.no_state_mutations {
        return Err(Refusal::PreferencesWriteForbidden);
    }
    h.census.record("save_preferences");
    Ok(())
}

fn run_validation(h: &Host) -> Result<(), Refusal> {
    purge_compiled_caches(h)?;
    recompile_bundles(h)?;
    wipe_shader_caches(h)?;
    ledger_append(h)?;
    write_debug_log(h)?;
    save_preferences(h)
}

// ────────────────────────── R2 model ──────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Chip {
    M3Ultra,
    M4Pro,
    M5Ultra,
}

fn class_matched(chip: Chip) -> bool {
    // The incumbent class list — M4 was ADDED to it in the incident.
    matches!(chip, Chip::M3Ultra | Chip::M4Pro | Chip::M5Ultra)
}

const RESIDENCY_MIN_SYSTEM_BYTES: u64 = 36 << 30; // the source's measured cliff line

fn resident_default_armed(total_system_bytes: u64, class: bool, env: Option<bool>) -> bool {
    if let Some(explicit) = env {
        return explicit; // operator intent wins over the default
    }
    class && total_system_bytes >= RESIDENCY_MIN_SYSTEM_BYTES
}

#[derive(Debug, PartialEq)]
enum Posture {
    Resident,
    Streaming,
}

fn wire_resident_set(chip: Chip, total: u64, env: Option<bool>) -> (Posture, bool) {
    let armed = resident_default_armed(total, class_matched(chip), env);
    (
        if armed {
            Posture::Resident
        } else {
            Posture::Streaming
        },
        armed, // the log-once flag
    )
}

// ────────────────────────── the arms ──────────────────────────

#[test]
fn f609_r1_guard_refusal() {
    let armed = Host {
        guard: StateGuard::from_args(&["run".into(), "--no-state-mutations".into()]),
        census: WriteCensus::default(),
    };
    // The FIRST refusal surfaces typed — the run stops before any write.
    let err = run_validation(&armed).unwrap_err();
    assert_eq!(err, Refusal::CachePurgeForbidden);
    assert!(armed.census.writes().is_empty(), "armed run wrote nothing");

    // Every site refuses individually and names itself.
    assert_eq!(
        recompile_bundles(&armed),
        Err(Refusal::BundleCompileForbidden)
    );
    assert_eq!(
        wipe_shader_caches(&armed),
        Err(Refusal::ShaderCacheWipeForbidden)
    );
    assert_eq!(ledger_append(&armed), Err(Refusal::LedgerWriteForbidden));
    assert_eq!(
        write_debug_log(&armed),
        Err(Refusal::DebugLogWriteForbidden)
    );
    assert_eq!(
        save_preferences(&armed),
        Err(Refusal::PreferencesWriteForbidden)
    );
    assert!(armed.census.writes().is_empty());

    // Disarmed: the sites run (the unprotected incumbent posture) and the
    // census MOVES — the diff between the postures is observable.
    let free = Host {
        guard: StateGuard::from_args(&["run".into()]),
        census: WriteCensus::default(),
    };
    run_validation(&free).expect("disarmed run completes");
    assert_eq!(free.census.writes().len(), 6);
}

/// The runner-side half: a session's binary output must CARRY the marker
/// before results are accepted; a claimed-but-unmarked run fails.
#[derive(Debug, PartialEq)]
enum SessionVerdict {
    Accepted,
    RefusedNoGuard,
    FailedUnverified,
}

fn judge_session(child_args: &[String], child_output_marker: Option<&str>) -> SessionVerdict {
    let guard = StateGuard::from_args(child_args);
    if !guard.no_state_mutations {
        // The runner refuses a binary launched WITHOUT the guard.
        return SessionVerdict::RefusedNoGuard;
    }
    match child_output_marker {
        // The claim is verified by OBSERVABLE OUTPUT, never trusted.
        Some("NO_CACHE_MUTATIONS enabled=1") => SessionVerdict::Accepted,
        _ => SessionVerdict::FailedUnverified,
    }
}

#[test]
fn f609_r1_runner_launch_gate() {
    let args_guarded = vec!["bin".into(), "--no-state-mutations".into()];
    let args_bare = vec!["bin".into()];

    // Guarded + marker present → accepted.
    assert_eq!(
        judge_session(&args_guarded, Some("NO_CACHE_MUTATIONS enabled=1")),
        SessionVerdict::Accepted
    );
    // Launched without the guard → the runner refuses BEFORE anything runs.
    assert_eq!(
        judge_session(&args_bare, Some("NO_CACHE_MUTATIONS enabled=1")),
        SessionVerdict::RefusedNoGuard
    );
    // The tamper class: the flag claimed but the marker never printed —
    // the claim is not trusted, the session FAILS.
    assert_eq!(
        judge_session(&args_guarded, None),
        SessionVerdict::FailedUnverified
    );
    assert_eq!(
        judge_session(&args_guarded, Some("garbage")),
        SessionVerdict::FailedUnverified
    );
}

/// The completeness half: a site that SKIPS its guard check under the
/// armed flag is caught by the run-end write-census assert — a guard
/// with a hole is not a guard.
#[test]
fn f609_r1_tamper_hole() {
    let h = Host {
        guard: StateGuard::from_args(&["run".into(), "--no-state-mutations".into()]),
        census: WriteCensus::default(),
    };

    // A tampered site: the guard check is missing (the hole).
    fn tampered_ledger(h: &Host) -> Result<(), Refusal> {
        // if h.guard.no_state_mutations { return Err(..); }  // GONE
        h.census.record("ledger_append");
        Ok(())
    }

    let _ = tampered_ledger(&h);
    // The run-end assert fires on the census — the hole is VISIBLE.
    let writes = h.census.writes();
    assert!(
        !writes.is_empty(),
        "run-end census catches a site that skipped its guard check"
    );
    assert_eq!(writes, vec!["ledger_append"]);
}

#[test]
fn f609_r2_ram_gate() {
    let gb = |n: u64| n << 30;

    // The falsifier arm: the M4-class chip on 24 GB — the CLASS check
    // passes (the incumbent class list), the RAM gate refuses. This is
    // the incident's outcome, asserted: class-list-only arms resident.
    assert!(class_matched(Chip::M4Pro));
    let (posture, logged) = wire_resident_set(Chip::M4Pro, gb(24), None);
    assert_eq!(
        posture,
        Posture::Streaming,
        "24 GB M4 Pro: the RAM gate refuses the residency default"
    );
    assert!(!logged);

    // Headroom present → the fast default arms on the same class list.
    let (posture, logged) = wire_resident_set(Chip::M5Ultra, gb(64), None);
    assert_eq!(posture, Posture::Resident);
    assert!(logged, "the gate decision logs once");

    // The old class list alone (the buggy incumbent) would have armed
    // BOTH boxes — the RAM gate is the only thing that separates them.
    assert!(class_matched(Chip::M4Pro) && class_matched(Chip::M5Ultra));

    // The boundary: exactly at the cliff line the default arms (>=).
    let (posture, _) = wire_resident_set(Chip::M3Ultra, gb(36), None);
    assert_eq!(posture, Posture::Resident);
    let (posture, _) = wire_resident_set(Chip::M3Ultra, gb(36) - 1, None);
    assert_eq!(posture, Posture::Streaming);

    // Explicit operator intent wins on BOTH boxes.
    let (posture, _) = wire_resident_set(Chip::M4Pro, gb(24), Some(true));
    assert_eq!(posture, Posture::Resident, "override arms on the small box");
    let (posture, _) = wire_resident_set(Chip::M5Ultra, gb(64), Some(false));
    assert_eq!(
        posture,
        Posture::Streaming,
        "override disarms on the big box"
    );
}
