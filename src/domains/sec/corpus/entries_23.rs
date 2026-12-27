//! Entries slice 23 — Batch 623 (Plan 616 / Research 620): one
//! suggest-only `InputValidation` rule from 0xbyt4/permalloy @
//! `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT). The
//! `kernel_opt` half is `entries_gpu_228`, the `rust_perf` half is
//! `entries_216`. Fixtures: `fixtures/b623_sec_fixtures.rs`.

use crate::domains::sec::{SecFamily, SecRule};

pub(super) fn entries() -> Vec<SecRule> {
    vec![private_folder_triad()]
}

fn private_folder_triad() -> SecRule {
    SecRule {
        rule_id: "private-folder-triad-check".to_string(),
        sec_concept: "a process stores private state (conversations, saves, keys) in a per-user folder → check the triad ONCE at open: the file's OWNER UID is this user, the MODE masks every other-writer bit (mode & 0o022 == 0), and the ACCESS-CONTROL LIST allows nobody anything — any allow entry opens the folder, deny-only lists pass. The three legs close three DIFFERENT holes, and each alone loses: uid alone misses a group/world-WRITABLE file owned by you; 0o022 alone misses a macOS ACL that grants a specific user write despite a clean mode ('a file made in a folder can take over its list'); the ACL scan alone misses plain unix bits. THE SCOPE LAW (load-bearing): the 0o022 mask blocks other WRITERS, not readers — this is a WRITE-TAMPER guard, never a confidentiality check; the stored files stay plaintext by design and must not be described as secret. The ACL scan must accept deny-only lists: 'An entry that denies, as macOS puts on a home's own folders, takes no right away from this check' — an allow-entry scan that treats a deny entry as open would refuse the OS's own default home ACLs. A peer lock (flock LOCK_EX|NB) rides the same open: a second process holding the folder refuses with a typed InUse, not a corrupt. GATE ONCE AT OPEN, not per write: the check is the folder's admission, and a file created later in an admitted folder inherits the audit. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), src/disk.zig:243-251 verbatim ('The file or folder open as `fd`, which must be this user's, with no right for others to write to it and no access control list that allows anybody anything: a file made in a folder can take over its list. An entry that denies, as macOS puts on a home's own folders, takes no right away from this check.' + `if (st.uid != c.getuid() or st.mode & 0o022 != 0 or try allows(fd)) return error.NotPrivate;`), disk.zig:253-279 (the ACL walk: acl_get_fd_np, any tag != deny → open; NOENT/OPNOTSUPP → no ACL, pass), disk.zig:60 (flock LOCK_EX|NB → error.InUse). macOS + unix; on systems without ACLs the scan degrades to the uid+mode pair (the getfd failure modes NOENT/OPNOTSUPP are the no-ACL answer, never an error). COMPOSE, NEVER MERGE: `shared-scheduler-state-files-private-heal-existing` (B489) owns the 0600/0700 CREATION posture and the heal of pre-existing permissive state — this rule owns the ADMISSION check with the ACL leg that one lacks; `load-path-per-component-trust-walk` (B483) owns the EXECUTABLE search-path walk (per-component, symlink caps, fail-closed fallback) — a different boundary, never merged. Suggest-only: the refusal path is the caller's choice. Batch 623 / Plan 616 / Research 620.".to_string(),
        buggy_code: r#"// BUGGY: the folder check reads only the unix mode. On macOS the user's
// own folders carry default ACLs; a file made inside can INHERIT an
// ACL that grants another account write — the mode says 0600 and the
// grant is still there. Group/world-write bits owned-by-you pass too.
#![allow(dead_code)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn folder_is_private(path: &Path) -> std::io::Result<bool> {
    let md = std::fs::metadata(path)?;
    let mode = md.permissions().mode();
    // uid never checked; ACLs never checked
    Ok(mode & 0o022 == 0)
}

#[test]
fn a_clean_mode_alone_passes_an_acl_writable_file() {
    // the model: mode says private, but an ACL grant exists — the
    // mode-only check cannot see it, so it answers true.
    let dir = std::env::temp_dir().join(format!("b623e_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut perm = std::fs::metadata(&dir).unwrap().permissions();
    perm.set_mode(0o700);
    std::fs::set_permissions(&dir, perm).unwrap();
    assert!(folder_is_private(&dir).unwrap()); // the blind spot
    let _ = std::fs::remove_dir_all(&dir);
}
"#.to_string(),
        fixed_code: r#"// FIXED: the triad at open — uid, other-writer mode bits, and an ACL
// scan that reads ANY allow entry as open and passes deny-only lists.
// No ACL on the filesystem (ENOENT/EOPNOTSUPP) is the no-ACL answer,
// not an error. The scope is WRITE-tamper: readers are not the threat
// model, and the check says so.
#![allow(dead_code)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

#[derive(Debug, PartialEq)]
enum Privacy {
    Private,
    Open(&'static str),
}

/// ACL stand-in: a real scan walks acl_get_fd_np entries; ANY non-deny
/// (allow) entry opens the folder; a filesystem without ACLs answers
/// "none" and passes on the uid+mode legs alone.
fn acl_allows_somebody(_path: &Path, acl_grant_present: bool) -> bool {
    acl_grant_present
}

fn folder_privacy(path: &Path, acl_grant_present: bool, uid: u32, my_uid: u32) -> std::io::Result<Privacy> {
    let md = std::fs::metadata(path)?;
    let mode = md.permissions().mode();
    if uid != my_uid {
        return Ok(Privacy::Open("owned by another user"));
    }
    if mode & 0o022 != 0 {
        return Ok(Privacy::Open("group or world may write"));
    }
    if acl_allows_somebody(path, acl_grant_present) {
        return Ok(Privacy::Open("an ACL entry allows somebody"));
    }
    Ok(Privacy::Private)
}

#[test]
fn the_triad_catches_every_leg_alone() {
    let dir = std::env::temp_dir().join(format!("b623f_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut perm = std::fs::metadata(&dir).unwrap().permissions();
    perm.set_mode(0o700);
    std::fs::set_permissions(&dir, perm).unwrap();
    let my = 1000_u32;
    // clean mode, no ACL, my uid: private
    assert_eq!(folder_privacy(&dir, false, my, my).unwrap(), Privacy::Private);
    // clean mode, my uid, but an ACL grant: OPEN — the mode-only check missed this
    assert_eq!(
        folder_privacy(&dir, true, my, my).unwrap(),
        Privacy::Open("an ACL entry allows somebody")
    );
    // my uid, no ACL, but group-writable mode: OPEN
    let mut perm = std::fs::metadata(&dir).unwrap().permissions();
    perm.set_mode(0o770);
    std::fs::set_permissions(&dir, perm).unwrap();
    assert_eq!(
        folder_privacy(&dir, false, my, my).unwrap(),
        Privacy::Open("group or world may write")
    );
    // another user's file, everything else clean: OPEN
    perm.set_mode(0o700);
    std::fs::set_permissions(&dir, perm).unwrap();
    assert_eq!(
        folder_privacy(&dir, false, 2000, my).unwrap(),
        Privacy::Open("owned by another user")
    );
    let _ = std::fs::remove_dir_all(&dir);
}
"#.to_string(),
        family: SecFamily::InputValidation,
    }
}
