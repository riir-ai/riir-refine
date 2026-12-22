//! Batch 489 sec fixture preflight — the forge v0.2.0 corpus batch
//! (Plan 468 / Research 501). Source: 0xtlt/forge @
//! `dd88c427c389355f21372f0a737e8c94f149fd22` (MIT OR Apache-2.0).
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the MECHANISM, zero source pasted.
//!
//! Compiled AND executed BEFORE entry (unix — both rules are unix-shaped):
//! `rustc --edition 2021 --test b489_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R3 `shared-scheduler-state-files-private-heal-existing` — the
//! fold-to-face gate: all three arms must stand or the rule folds):
//! - `f489_r3a`  mode-at-creation: a coordination file opened through the
//!   private opener is 0600 from birth (the mode rides the create call; a
//!   umask can only clear bits), and its directory 0700.
//! - `f489_r3b`  the foreign-flock starvation: a READ-ONLY handle — all a
//!   0644 file grants another account — takes the exclusive advisory lock,
//!   and the owner's own try-lock then reports `WouldBlock`: readable ==
//!   lockable. The fixed mode denies the open itself (the access predicate
//!   over the mode bits; a second account cannot be created in-process —
//!   disclosed).
//! - `f489_r3c`  heal-existing: the tool's OWN state directory left 0755 by
//!   an older version is tightened to 0700 in place; a directory owned by
//!   another uid is never touched (decision fn), the user's home above it
//!   keeps its mode, and a symlink planted at the state path is never
//!   followed (the link's target keeps its mode).
//!
//! Arms (R4 `userns-gid0-identity-map-trust`):
//! - `f489_r4a`  the identity map `0 0 4294967295` (any whitespace) trusts
//!   gid 0 for group writes.
//! - `f489_r4b`  non-identity maps refuse: `unshare -Ur` (`0 1000 1`),
//!   Podman keep-id (`1001 0 1`), a multi-range map.
//! - `f489_r4c`  the nested-namespace conflation: `0 0 1` maps gid 0 to the
//!   PARENT's gid 0 — a "does 0 map to 0" half-check trusts it; the full
//!   identity check refuses.
//! - `f489_r4d`  absent / unreadable / garbled `gid_map` fails CLOSED; the
//!   file-backed arm reads a written fake map.
//! - `f489_r4e`  the consumer: a group-writable (0775, gid 0) path component
//!   is trusted by the naive `gid == 0` predicate inside a user namespace,
//!   refused by the identity-gated predicate.

#![allow(dead_code)]
#![cfg(unix)]

use std::fs::{self, File, OpenOptions};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("b489_sec_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn mode(p: &Path) -> u32 {
    fs::symlink_metadata(p).unwrap().permissions().mode() & 0o7777
}

// ── R3 models ───────────────────────────────────────────────────────────
mod r3 {
    use super::*;

    /// THE DEFECT shape: a plain create — the umask decides (0644 typical).
    pub fn open_legacy(path: &Path) -> std::io::Result<File> {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)
    }

    /// THE FIX: the mode rides the create call.
    pub fn open_private(path: &Path) -> std::io::Result<File> {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .mode(0o600)
            .open(path)
    }

    pub fn create_private_dir(path: &Path) -> std::io::Result<()> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)
    }

    /// May a non-owner open the file at all? (read permission is all a
    /// lock needs.)
    pub fn other_can_open(mode: u32) -> bool {
        mode & 0o044 != 0
    }

    /// The heal decision: only the tool's own directory, only when it is
    /// this user's, only when others can enter it.
    pub fn heal_decision(owner: u32, euid: u32, mode: u32, is_symlink: bool) -> Option<u32> {
        if is_symlink || owner != euid || mode & 0o077 == 0 {
            None
        } else {
            Some(0o700)
        }
    }

    /// Heal the tool's state directory in place. Never follows a link.
    /// `euid` is a parameter (std has no geteuid; the fixture reads it as
    /// the owner of a directory it just created).
    pub fn heal_state_dir(path: &Path, euid: u32) -> std::io::Result<bool> {
        let md = fs::symlink_metadata(path)?;
        match heal_decision(md.uid(), euid, md.mode(), md.file_type().is_symlink()) {
            Some(m) => {
                fs::set_permissions(path, fs::Permissions::from_mode(m))?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}

#[test]
fn f489_r3a_mode_at_creation() {
    let d = scratch("r3a");
    let state = d.join("scheduler");
    r3::create_private_dir(&state).unwrap();
    assert_eq!(mode(&state), 0o700);
    let slot = state.join("slot-0.lock");
    drop(r3::open_private(&slot).unwrap());
    assert_eq!(mode(&slot), 0o600, "private from birth");
    assert!(!r3::other_can_open(mode(&slot)));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn f489_r3b_foreign_flock_starvation() {
    let d = scratch("r3b");
    let slot = d.join("slot-0.lock");
    let owner = r3::open_legacy(&slot).unwrap();
    // The legacy state an older version left behind: readable by all.
    fs::set_permissions(&slot, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        r3::other_can_open(mode(&slot)),
        "0644 lets another account open it"
    );
    // A READ-ONLY handle — exactly what 0644 grants a stranger.
    let stranger = File::open(&slot).unwrap();
    stranger
        .try_lock()
        .expect("a read-only fd takes the exclusive lock");
    match owner.try_lock() {
        Err(fs::TryLockError::WouldBlock) => {} // the build waits for a slot no process of the user holds
        other => panic!("owner should be locked out, got {other:?}"),
    }
    drop(stranger);
    owner
        .try_lock()
        .expect("released with the stranger's handle");
    owner.unlock().unwrap();
    // The fix closes the open itself: 0600 denies the stranger read.
    fs::set_permissions(&slot, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(!r3::other_can_open(mode(&slot)));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn f489_r3c_heal_existing() {
    let d = scratch("r3c");
    let euid = fs::metadata(&d).unwrap().uid(); // a dir we just created is ours
    let home = d.join("home");
    fs::create_dir(&home).unwrap();
    fs::set_permissions(&home, fs::Permissions::from_mode(0o755)).unwrap();
    let state = home.join("scheduler");
    fs::create_dir(&state).unwrap();
    fs::set_permissions(&state, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        r3::heal_state_dir(&state, euid).unwrap(),
        "own permissive dir is healed"
    );
    assert_eq!(mode(&state), 0o700);
    assert_eq!(mode(&home), 0o755, "the user's home keeps its mode");
    assert!(
        !r3::heal_state_dir(&state, euid).unwrap(),
        "already private: no-op"
    );
    // Another uid's directory is never touched.
    assert_eq!(r3::heal_decision(1001, 501, 0o755, false), None);
    assert_eq!(r3::heal_decision(501, 501, 0o755, false), Some(0o700));
    // A planted link at the state path is never followed.
    let target = d.join("elsewhere");
    fs::create_dir(&target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
    let link = home.join("scheduler2");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(!r3::heal_state_dir(&link, euid).unwrap());
    assert_eq!(mode(&target), 0o755, "the link's target is untouched");
    fs::remove_dir_all(&d).unwrap();
}

// ── R4 models ───────────────────────────────────────────────────────────
mod r4 {
    /// Parse `inside outside count` triples; None on any malformed line.
    fn ranges(map: &str) -> Option<Vec<[u64; 3]>> {
        map.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let v: Vec<u64> = l
                    .split_whitespace()
                    .map(|f| f.parse().ok())
                    .collect::<Option<_>>()?;
                <[u64; 3]>::try_from(v).ok()
            })
            .collect()
    }

    /// THE FIX: the initial namespace's map is the full identity — ONE
    /// range, every id itself. Unreadable or malformed = not identity.
    pub fn identity(map: Option<&str>) -> bool {
        map.and_then(ranges)
            .is_some_and(|r| r == [[0, 0, u64::from(u32::MAX)]])
    }

    /// THE HALF-FIX (the conflation): "does inside-0 map to outside-0?"
    pub fn zero_maps_to_zero(map: Option<&str>) -> bool {
        map.and_then(ranges)
            .is_some_and(|r| r.iter().any(|&[i, o, c]| i == 0 && o == 0 && c >= 1))
    }

    /// THE DEFECT: gid 0 is root's group, always.
    pub fn naive_trusted_group(gid: u32) -> bool {
        gid == 0
    }

    pub fn trusted_group(gid: u32, gid_map: Option<&str>) -> bool {
        gid == 0 && identity(gid_map)
    }

    /// A path component's write check (the trust-walk consumer).
    pub fn component_ok(mode: u32, gid: u32, group_ok: &dyn Fn(u32) -> bool) -> bool {
        let sticky = mode & 0o1000 != 0;
        if mode & 0o002 != 0 && !sticky {
            return false;
        }
        !(mode & 0o020 != 0 && !sticky && !group_ok(gid))
    }
}

#[test]
fn f489_r4a_identity_map_trusts() {
    let proc_style = "         0          0 4294967295\n";
    assert!(r4::identity(Some(proc_style)));
    assert!(r4::identity(Some("0 0 4294967295")));
    assert!(r4::trusted_group(0, Some(proc_style)));
    assert!(
        !r4::trusted_group(1000, Some(proc_style)),
        "only gid 0 is root's group"
    );
}

#[test]
fn f489_r4b_non_identity_maps_refuse() {
    for map in [
        "0 1000 1",                  // unshare -Ur: gid 0 is the user's own group
        "1001 0 1",                  // keep-id: the parent's 0 sits at 1001
        "0 0 1000\n1000 2000 64536", // multi-range: not the single identity
        "0 100000 65536",            // a rootless-container subordinate range
    ] {
        assert!(!r4::identity(Some(map)), "{map:?}");
        assert!(!r4::trusted_group(0, Some(map)), "{map:?}");
    }
}

#[test]
fn f489_r4c_nested_namespace_conflation() {
    // A namespace nested inside `unshare -Ur`: gid 0 maps to the PARENT's
    // gid 0 — which is itself this user's group, not root's.
    let nested = "0 0 1";
    assert!(
        r4::zero_maps_to_zero(Some(nested)),
        "the half-check trusts it"
    );
    assert!(
        !r4::identity(Some(nested)),
        "the full identity check refuses"
    );
}

#[test]
fn f489_r4d_absent_or_garbled_fails_closed() {
    assert!(!r4::identity(None), "non-Linux / unreadable");
    assert!(!r4::identity(Some("")), "empty");
    assert!(!r4::identity(Some("0 0")), "short line");
    assert!(!r4::identity(Some("0 0 4294967295 7")), "long line");
    assert!(!r4::identity(Some("zero 0 4294967295")), "non-numeric");
    // The file-backed arm: a fake map written and read back.
    let d = scratch("r4d");
    let f = d.join("gid_map");
    fs::write(&f, "         0       1000          1\n").unwrap();
    let read = fs::read_to_string(&f).ok();
    assert!(!r4::trusted_group(0, read.as_deref()));
    fs::write(&f, "         0          0 4294967295\n").unwrap();
    let read = fs::read_to_string(&f).ok();
    assert!(r4::trusted_group(0, read.as_deref()));
    let missing = fs::read_to_string(d.join("absent")).ok();
    assert!(!r4::trusted_group(0, missing.as_deref()));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn f489_r4e_trust_walk_consumer() {
    let in_userns = Some("0 1000 1");
    let host = Some("0 0 4294967295");
    // A plugin directory 0775 owned by group 0.
    let (m, gid) = (0o775, 0);
    assert!(
        r4::component_ok(m, gid, &r4::naive_trusted_group),
        "the naive walk trusts it"
    );
    assert!(
        !r4::component_ok(m, gid, &|g| r4::trusted_group(g, in_userns)),
        "refused in a userns"
    );
    assert!(
        r4::component_ok(m, gid, &|g| r4::trusted_group(g, host)),
        "trusted on the host"
    );
    // World-writable never passes, whatever the map.
    assert!(!r4::component_ok(0o777, 0, &|g| r4::trusted_group(g, host)));
}
