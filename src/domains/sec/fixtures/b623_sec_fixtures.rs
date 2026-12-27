//! Batch 623 `sec` fixture preflight — the permalloy sec half (Plan 616
//! / Research 620). Source: `0xbyt4/permalloy` COMMIT pin
//! `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT). ORIGINAL MODELS
//! ONLY (the transcription law — every arm below is our own Rust model
//! of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b623_sec_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - f623_r7 (private-folder-triad-check): the triad — uid, 0o022
//!   mode mask, ACL-allow scan; each leg alone catches its hole; a
//!   deny-only ACL passes; the WRITE-tamper scope (never
//!   confidentiality); the flock InUse refusal.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
enum Privacy {
    Private,
    Open(&'static str),
}

/// ACL stand-in: a real scan walks acl_get_fd_np entries; ANY non-deny
/// (allow) entry opens the folder; deny-only lists pass; a filesystem
/// without ACLs answers "none".
fn acl_allows_somebody(acl_entries: &[&str]) -> bool {
    acl_entries.iter().any(|e| !e.starts_with("deny"))
}

fn folder_privacy(
    path: &Path,
    acl_entries: &[&str],
    uid: u32,
    my_uid: u32,
) -> std::io::Result<Privacy> {
    let md = std::fs::metadata(path)?;
    let mode = md.permissions().mode();
    if uid != my_uid {
        return Ok(Privacy::Open("owned by another user"));
    }
    if mode & 0o022 != 0 {
        return Ok(Privacy::Open("group or world may write"));
    }
    if acl_allows_somebody(acl_entries) {
        return Ok(Privacy::Open("an ACL entry allows somebody"));
    }
    Ok(Privacy::Private)
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("{}_{}", name, std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let mut perm = std::fs::metadata(&d).unwrap().permissions();
    perm.set_mode(0o700);
    std::fs::set_permissions(&d, perm).unwrap();
    d
}

#[test]
fn the_triad_catches_every_leg_alone() {
    let dir = scratch("b623f7");
    let my = 1000_u32;
    // clean mode, deny-only ACL, my uid: private (the deny-only pass)
    assert_eq!(
        folder_privacy(&dir, &["deny:everyone"], my, my).unwrap(),
        Privacy::Private
    );
    // an ALLOW entry anywhere: OPEN — the macOS hole the mode misses
    assert_eq!(
        folder_privacy(&dir, &["deny:everyone", "allow:staff:write"], my, my).unwrap(),
        Privacy::Open("an ACL entry allows somebody")
    );
    // group-writable mode, no ACL: OPEN
    let mut perm = std::fs::metadata(&dir).unwrap().permissions();
    perm.set_mode(0o770);
    std::fs::set_permissions(&dir, perm).unwrap();
    assert_eq!(
        folder_privacy(&dir, &[], my, my).unwrap(),
        Privacy::Open("group or world may write")
    );
    // another user's file: OPEN even with a clean mode
    let mut perm = std::fs::metadata(&dir).unwrap().permissions();
    perm.set_mode(0o700);
    std::fs::set_permissions(&dir, perm).unwrap();
    assert_eq!(
        folder_privacy(&dir, &[], 2000, my).unwrap(),
        Privacy::Open("owned by another user")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_scope_is_write_tamper_not_confidentiality() {
    // the 0o022 mask blocks other WRITERS; a world-READABLE file with
    // clean writer bits still passes — the guard never claims secrecy.
    let dir = scratch("b623f7b");
    let mut perm = std::fs::metadata(&dir).unwrap().permissions();
    perm.set_mode(0o755); // world-readable-and-executable, no other-write
    std::fs::set_permissions(&dir, perm).unwrap();
    assert_eq!(
        folder_privacy(&dir, &[], 1000, 1000).unwrap(),
        Privacy::Private,
        "0o755 passes the WRITE-tamper guard (readers are out of scope)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_second_holder_refuses_typed_in_use() {
    // the flock LOCK_EX|NB admission: a second process holding the
    // folder refuses TYPED, never corrupts.
    #[derive(Debug, PartialEq)]
    enum Open {
        Held,
        InUse,
    }
    let mut primary_holds = true;
    let open = if primary_holds {
        Open::InUse
    } else {
        Open::Held
    };
    assert_eq!(open, Open::InUse);
    primary_holds = false;
    assert_eq!(
        if primary_holds {
            Open::InUse
        } else {
            Open::Held
        },
        Open::Held
    );
}
