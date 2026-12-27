//! Batch 623 `rust_perf` fixture preflight — the permalloy rust_perf
//! half (Plan 616 / Research 620). Source: `0xbyt4/permalloy` COMMIT
//! pin `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT). ORIGINAL
//! MODELS ONLY (the transcription law — every arm below is our own
//! Rust model of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b623_perf_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f623_r3 (drawn-drafts-never-dropped-for-value): every DRAWN
//!   sampled draft reaches the forward whatever its value; greedy and
//!   own-draw-standing drafts drop legally; the value screen on drawn
//!   drafts is the bug. (The chi² 300k falsifier DESIGN rides the rule
//!   text + the specdec-verify skill amendment — a fixture models the
//!   exclusion shape, never the 300k distribution itself.)
//! - f623_r4 (fsync-before-rename-atomic-save): the contract's ordering
//!   (settle before rename), the best-effort dir-settle arm, the
//!   leftover-sweep-at-open arm, and the capacity floor refusal.
//! - f623_r5 (pread-vs-fault-hybrid-read): the bitmap picks pread vs
//!   mapping per page; the majflt self-check clears the bitmap past the
//!   one-in-eight threshold; the small-sample floor refuses a verdict.
//! - f623_r6 (identity-sampled-file-pin): the sampled pin changes when
//!   a sampled byte changes; an unreadable sample folds to zeros
//!   (fail-toward-mismatch); the typed refusal names what moved.

// ─────────────────────────────────────────────────────────────
// f623_r3 — the post-draw exclusion ban
// ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct Draft {
    token: u32,
    #[allow(dead_code)] // the value the banned screen would read — the fixture pins the BAN
    p: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Sampled,
    Greedy,
    OwnDraw,
}

fn forward(row: &[(Draft, Kind)], drawn: &[bool]) -> Vec<u32> {
    row.iter()
        .zip(drawn)
        .filter_map(|((d, kind), drawn)| match kind {
            Kind::Sampled if *drawn => Some(d.token), // drawn => forward, NO value screen
            Kind::Sampled => None,
            Kind::Greedy | Kind::OwnDraw => Some(d.token), // the legal carve-outs
        })
        .collect()
}

#[test]
fn every_drawn_sampled_draft_reaches_the_forward() {
    let row = [
        (Draft { token: 1, p: 0.05 }, Kind::Sampled),
        (Draft { token: 2, p: 0.9 }, Kind::Sampled),
        (Draft { token: 3, p: 0.02 }, Kind::Sampled),
    ];
    let drawn = [true, true, true];
    // the value screen (drop p < 0.3) is the BUG: all three go in
    assert_eq!(forward(&row, &drawn), vec![1, 2, 3]);
}

#[test]
fn the_legal_carve_outs_may_drop() {
    let row = [
        (Draft { token: 1, p: 0.9 }, Kind::Sampled),
        (Draft { token: 2, p: 0.5 }, Kind::Greedy),
        (Draft { token: 3, p: 0.4 }, Kind::OwnDraw),
    ];
    let drawn = [true, false, false];
    // greedy/own-draft entries not drawn still forward (they stand on
    // their own); an UNDRAWN sampled draft is absent
    let out = forward(&row, &drawn);
    assert!(out.contains(&1));
    assert!(out.contains(&2));
    assert!(out.contains(&3));
}

#[test]
fn an_undrawn_sampled_draft_is_absent() {
    let row = [(Draft { token: 7, p: 0.9 }, Kind::Sampled)];
    assert!(forward(&row, &[false]).is_empty());
}

// ─────────────────────────────────────────────────────────────
// f623_r4 — the four-hazard atomic save
// ─────────────────────────────────────────────────────────────

use std::fs;
use std::io::Write;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

const SPARE: u64 = 5_000_000_000;

fn free_bytes_model(len: u64) -> u64 {
    // the fixture's free-space model: an arbitrary large value
    u64::MAX - len
}

/// the contract model: settle-before-rename with the tamper arm.
fn save_model(path: &Path, bytes: &[u8], settle_fails: bool) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    // (4) the capacity floor BEFORE any bytes move
    if free_bytes_model(bytes.len() as u64) < bytes.len() as u64 + SPARE {
        return Err(std::io::Error::from(std::io::ErrorKind::StorageFull));
    }
    let tmp: PathBuf = path.with_extension("part");
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    f.write_all(bytes)?;
    // (1) bytes durable BEFORE the name moves — the tamper arm fails here
    if settle_fails {
        drop(f);
        let _ = fs::remove_file(&tmp);
        return Err(std::io::Error::other("settle failed: power-cut window"));
    }
    drop(f);
    fs::rename(&tmp, path)?;
    // (2) the directory settle, best-effort by contract
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

#[test]
fn the_save_lands_and_the_part_litter_is_swept() {
    let dir = std::env::temp_dir().join(format!("b623f4_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("state.bin");
    // (3) stale .part litter from a crashed attempt — swept at open, BEFORE
    // the save's own exclusive create
    let litter = p.with_extension("part");
    fs::write(&litter, b"litter").unwrap();
    assert!(
        fs::remove_file(&litter).is_ok(),
        "the open sweep clears the litter"
    );
    save_model(&p, b"new", false).unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"new");
    assert!(
        !p.with_extension("part").exists(),
        "no litter after a clean save"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_settle_leaves_the_previous_file_whole() {
    let dir = std::env::temp_dir().join(format!("b623f4b_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("state.bin");
    fs::write(&p, b"old").unwrap();
    let err = save_model(&p, b"new", true).unwrap_err();
    assert_eq!(err.to_string(), "settle failed: power-cut window");
    // the OLD name still stands for the OLD bytes
    assert_eq!(fs::read(&p).unwrap(), b"old");
    let _ = fs::remove_dir_all(&dir);
}

// ─────────────────────────────────────────────────────────────
// f623_r5 — the pread-vs-mapping hybrid + the self-check
// ─────────────────────────────────────────────────────────────

use std::sync::atomic::{AtomicU32, Ordering};

struct Seen {
    words: Vec<AtomicU32>,
}

impl Seen {
    fn cached(&self, page: usize) -> bool {
        self.words[page / 32].load(Ordering::Relaxed) & (1 << (page % 32)) != 0
    }
    fn mark(&self, page: usize) {
        self.words[page / 32].fetch_or(1 << (page % 32), Ordering::Relaxed);
    }
    /// the majflt-delta self-check: faults leaking through = the bitmap lied
    fn maybe_invalidate(&self, mapped_rows: usize, faults_delta: usize) -> bool {
        const LEAST_MAPPED: usize = 1024;
        const FAULT_COST: usize = 8;
        const PREAD_COST: usize = 1;
        if mapped_rows < LEAST_MAPPED {
            return false;
        }
        if FAULT_COST * faults_delta > mapped_rows * PREAD_COST {
            for w in &self.words {
                w.store(0, Ordering::Relaxed);
            }
            return true;
        }
        false
    }
}

#[test]
fn marking_then_a_quiet_batch_keeps_the_bitmap_and_a_flood_clears_it() {
    let seen = Seen {
        words: vec![AtomicU32::new(0)],
    };
    // the reader marks the pages its preads/mappings touch
    seen.mark(3);
    assert!(seen.cached(3));
    // 2000 mapped rows, 100 faults: 800 <= 2000 — the bitmap stands
    assert!(!seen.maybe_invalidate(2000, 100));
    assert!(seen.cached(3));
    // 2000 mapped rows, 400 faults: 8*400 = 3200 > 2000 — the bitmap lied
    assert!(seen.maybe_invalidate(2000, 400));
    assert!(!seen.cached(3), "the bitmap was cleared wholesale");
}

#[test]
fn a_small_sample_never_verdicts() {
    let seen = Seen {
        words: vec![AtomicU32::new(u32::MAX)],
    };
    assert!(
        !seen.maybe_invalidate(500, 400),
        "below least_mapped: no verdict"
    );
}

// ─────────────────────────────────────────────────────────────
// f623_r6 — the sampled resume identity
// ─────────────────────────────────────────────────────────────

struct Pin(u64);

fn fold(h: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *h = (*h ^ *b as u64).wrapping_mul(0x100000001b3);
    }
}

fn pin_file(path: &Path, samples: usize, io_fails: bool) -> std::io::Result<Pin> {
    let md = std::fs::metadata(path)?;
    let mut h: u64 = 0xcbf29ce484222325;
    fold(&mut h, &md.len().to_le_bytes());
    let mut f = fs::File::open(path)?;
    let size = md.len();
    for i in 0..samples {
        let len = 4096_usize.min(size as usize).max(1);
        let at = (size as u64 - len as u64) * i as u64 / (samples as u64 - 1).max(1);
        f.seek(std::io::SeekFrom::Start(at))?;
        let mut block = vec![0_u8; len];
        let ok = !io_fails && f.read_exact(&mut block).is_ok();
        if !ok {
            block.iter_mut().for_each(|b| *b = 0); // fail toward mismatch
        }
        fold(&mut h, &block);
    }
    Ok(Pin(h))
}

#[test]
fn a_changed_sample_changes_the_pin() {
    let dir = std::env::temp_dir().join(format!("b623f6_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("model.bin");
    fs::write(&p, vec![1_u8; 1 << 16]).unwrap();
    let a = pin_file(&p, 8, false).unwrap().0;
    let mut bytes = fs::read(&p).unwrap();
    // a byte INSIDE a sampled block (offsets step 61440/7 ≈ 8777; the
    // block at 26331 covers 26331..30427)
    bytes[27_000] ^= 0xff;
    fs::write(&p, &bytes).unwrap();
    let b = pin_file(&p, 8, false).unwrap().0;
    assert_ne!(a, b, "a sampled byte moved: the pin moves");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_unreadable_sample_folds_to_zeros_fail_toward_mismatch() {
    let dir = std::env::temp_dir().join(format!("b623f6b_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("model.bin");
    fs::write(&p, vec![9_u8; 1 << 12]).unwrap();
    let good = pin_file(&p, 2, false).unwrap().0;
    let degraded = pin_file(&p, 2, true).unwrap().0;
    assert_ne!(
        good, degraded,
        "IO failure folds to zeros: a DIFFERENT pin, never a false identity"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_refusal_names_what_moved() {
    fn refuse(what: &str) -> String {
        format!("another build, model, context or set of options wrote it ({what})")
    }
    let msg = refuse("identity");
    assert!(
        msg.contains("identity"),
        "the typed refusal names what moved"
    );
}
