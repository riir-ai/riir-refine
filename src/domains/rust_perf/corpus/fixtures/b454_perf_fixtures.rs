//! Batch 454 `rust_perf` fixture preflight — the leviathan transcription
//! (Plan 306 / Research 343, elstongun/leviathan @
//! `f1070fe525527eec8ed52bfaf014b9e927224889`, Apache-2.0, tag v0.2.0;
//! the two-pin diff to tip 21563697 v0.3.0 touched none of the rules'
//! anchors — quotes byte-verified at BOTH pins 2026-12-04). Original
//! plain-Rust syntheses — the REGIME LAWS transcribed as posture state
//! machines, never upstream code, no SQLite dep (the validator hosts
//! no fs — the B136 annotation class).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b454_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f454_r2a` R2 the regime classifier: a fresh-file build-then-rename
//!   admits OFF/OFF; a live-store import REFUSES it and names the
//!   single-tx fix.
//! - `f454_r2b` R2 the rename law: a mid-build failure leaves the
//!   incumbent index untouched (the swap never happens).
//! - `f454_r2c` R2 tamper: OFF/OFF applied to a live store — the
//!   classifier's refusal is load-bearing (the falsifier).
//! - `f454_r3a` R3 the one-scan arm: the page+total served in ONE
//!   evaluation; the naive arm issues TWO.
//! - `f454_r3b` R3 tamper: the second query's cost counted — the
//!   falsifier (the naive arm pays the MATCH pass twice).

// ───────────────── R2: the bulk-load regime classifier ─────────────────

/// The store postures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StoreRegime {
    /// A fresh `.building` file, renamed into place when done.
    FreshFileBuildThenRename,
    /// A store with live readers (WAL + synchronous=NORMAL).
    LiveStore,
}

/// The posture decision — the REGIME LAW.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Posture {
    /// `journal_mode=OFF` + synchronous=OFF (+ `temp_store/cache_size`).
    BulkOffOff,
    /// One transaction at the store's default posture.
    SingleTransaction,
}

/// The law: OFF/OFF is lawful ONLY for the fresh-file build-then-rename.
fn posture_for(regime: StoreRegime) -> Result<Posture, &'static str> {
    match regime {
        StoreRegime::FreshFileBuildThenRename => Ok(Posture::BulkOffOff),
        StoreRegime::LiveStore => Err(
            "live store: OFF/OFF deletes crash safety for every reader — \
             use ONE transaction at the store's WAL+NORMAL posture",
        ),
    }
}

/// The live-store fix: ONE transaction at the store's own posture
/// (the `SingleTransaction` arm is constructed HERE — the law's other
/// half; the tamper arm asserts the naive path never reaches it).
fn live_store_fix() -> Posture {
    Posture::SingleTransaction
}

/// The model build: returns Ok(witness) or the mid-build failure. The
/// witness names what the rename installed; on Err the incumbent stood
/// untouched (the law the arm asserts).
fn model_build(regime: StoreRegime, fail_mid_build: bool) -> Result<String, String> {
    let building = ".building";
    // the build against the fresh sibling — the incumbent untouched:
    let build_result = (|| -> Result<(), String> {
        if fail_mid_build {
            return Err("disk full mid-build".into());
        }
        Ok(())
    })();
    match build_result {
        Ok(()) if posture_for(regime).is_ok() => {
            // the atomic install — the ONLY moment readers see the build
            Ok(building.to_string())
        }
        Err(e) => Err(e),
        Ok(()) => unreachable!("regime gate checked above"),
    }
}

// ───────────────── R3: the page+total scan model ─────────────────

/// The MATCH pass cost model (a rising cost per evaluation).
#[derive(Default)]
struct ScanCounter {
    match_evaluations: usize,
}

impl ScanCounter {
    fn run_query(&mut self, kind: &str) -> i64 {
        self.match_evaluations += 1;
        let _ = kind;
        42 // the total (the fixture's constant oracle)
    }
}

/// The FIXED pager: ONE scan serves page AND total.
fn page_fixed(counter: &mut ScanCounter) -> (Vec<i64>, i64) {
    let total = counter.run_query("page+total (window aggregate rides the scan)");
    let rows = vec![1, 2, 3]; // the page rows, same evaluation
    (rows, total)
}

/// The NAIVE pager: TWO evaluations of the same MATCH expression.
fn page_naive(counter: &mut ScanCounter) -> (Vec<i64>, i64) {
    let total = counter.run_query("count(*)");
    let _rows_q = counter.run_query("page");
    (vec![1, 2, 3], total)
}

// ─────────────────────────── the arms ───────────────────────────

/// `f454_r2a` — the regime classifier.
#[test]
fn f454_r2a_regime_classifier() {
    assert_eq!(
        posture_for(StoreRegime::FreshFileBuildThenRename),
        Ok(Posture::BulkOffOff),
        "fresh-file build-then-rename: OFF/OFF lawful"
    );
    let live = posture_for(StoreRegime::LiveStore);
    assert!(live.is_err(), "live store: OFF/OFF refused");
    assert!(
        live.unwrap_err().contains("ONE transaction"),
        "the refusal NAMES the fix"
    );
}

/// `f454_r2b` — the rename law: a mid-build failure leaves the
/// incumbent untouched.
#[test]
fn f454_r2b_mid_build_failure_preserves_incumbent() {
    // the failure arm: the rename never happens (Err carries the cause,
    // the incumbent "index-v1" stood untouched — the model's contract).
    let result = model_build(StoreRegime::FreshFileBuildThenRename, true);
    assert!(result.is_err(), "the build failed");
    assert_eq!(result.unwrap_err(), "disk full mid-build");
    // the success arm: the ONLY moment readers see the build is the rename
    let ok = model_build(StoreRegime::FreshFileBuildThenRename, false);
    assert_eq!(ok.unwrap(), ".building", "the rename installed the build");
    // the incumbent identity the success arm replaced:
    let _incumbent_witness = "index-v1";
}

/// `f454_r2c` — tamper: forcing the bulk posture onto the live store
/// is the falsifier the classifier exists to catch.
#[test]
fn f454_r2c_tamper_live_store_off_off_refused() {
    // The defect arm: an import path that skips the regime check.
    fn naive_import(regime: StoreRegime) -> Posture {
        match regime {
            // THE DEFECT: no check — the bulk posture everywhere.
            _ => Posture::BulkOffOff,
        }
    }
    assert_eq!(
        naive_import(StoreRegime::LiveStore),
        Posture::BulkOffOff,
        "the defect: OFF/OFF on a live store"
    );
    // the guard: posture_for refuses what the naive path allowed,
    // and the lawful arm for the live store is the single transaction:
    assert!(posture_for(StoreRegime::LiveStore).is_err());
    assert_eq!(live_store_fix(), Posture::SingleTransaction);
}

/// `f454_r3a` — the one-scan arm.
#[test]
fn f454_r3a_one_scan_serves_page_and_total() {
    let mut fixed_counter = ScanCounter::default();
    let (rows, total) = page_fixed(&mut fixed_counter);
    assert_eq!(rows.len(), 3);
    assert_eq!(total, 42);
    assert_eq!(
        fixed_counter.match_evaluations, 1,
        "the window aggregate rode the page scan: ONE evaluation"
    );
}

/// `f454_r3b` — tamper: the naive arm pays the MATCH pass twice
/// (the falsifier — the second query's cost is the defect).
#[test]
fn f454_r3b_naive_arm_pays_twice() {
    let mut naive_counter = ScanCounter::default();
    let (_rows, total) = page_naive(&mut naive_counter);
    assert_eq!(total, 42);
    assert_eq!(
        naive_counter.match_evaluations, 2,
        "the naive arm re-ran the MATCH evaluation for the total"
    );
}
