//! Batch 650 `rust_perf` fixtures, the lumen transcription (Plan 669 /
//! Research 664). Source: lumiscia/lumen @
//! `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (Apache-2.0). Original Rust
//! models, no source code copied.
//!
//! Four faces on existing rules: R4 on `fsync-before-rename-atomic-save`,
//! F3 on `driver-pipeline-cache-sealed-adapter-keyed`, F4 on
//! `batch-retry-ladder-classifies-failure-before-permanent-state`, F5 on
//! the tiered-drop face in `entries_02`.
//!
//! Compiled and run before entry, debug and `-C opt-level=3`, no
//! dependencies, no warnings: `rustc --edition 2021 --test b669_perf_fixtures.rs`

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// A scratch directory of this test's own, removed when it is dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("b669_perf_{}_{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
mod replace {
    use super::{Path, PathBuf, Scratch, fs, io};
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink};

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    /// The host rule's private default: every save lands as 0o600.
    fn save_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let part = path.with_extension("part");
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);
        io::Write::write_all(&mut options.open(&part)?, bytes)?;
        fs::rename(&part, path)
    }

    /// The file a save replaces: a link resolves to its target, and a
    /// dangling link or anything but a regular file is refused.
    fn destination(path: &Path) -> io::Result<PathBuf> {
        if fs::symlink_metadata(path).is_err() {
            return Ok(path.to_path_buf());
        }
        let target = path.canonicalize()?;
        if fs::metadata(&target)?.is_file() {
            Ok(target)
        } else {
            Err(io::Error::other("not a regular file"))
        }
    }

    fn save_keeping_mode(path: &Path, bytes: &[u8]) -> io::Result<()> {
        let path = destination(path)?;
        let existing = fs::metadata(&path).ok().map(|m| m.permissions());
        let part = path.with_extension("part");
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        options.mode(existing.as_ref().map_or(0o666, |p| p.mode() & 0o777));
        io::Write::write_all(&mut options.open(&part)?, bytes)?;
        if let Some(existing) = existing {
            // The umask may have narrowed the mode given at creation.
            fs::set_permissions(&part, existing)?;
        }
        fs::rename(&part, &path)
    }

    /// f669_r4: a private default silently narrows a file others read.
    #[test]
    fn f669_r4_replacing_a_file_keeps_its_mode() {
        let scratch = Scratch::new("mode");
        let path = scratch.0.join("out.bin");
        for shared in [0o664, 0o640] {
            fs::write(&path, b"old").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(shared)).unwrap();
            save_keeping_mode(&path, b"new").unwrap();
            assert_eq!(mode(&path), shared);
            assert_eq!(fs::read(&path).unwrap(), b"new");
            save_private(&path, b"new").unwrap();
            assert_eq!(mode(&path), 0o600);
        }
    }

    /// f669_r4: renaming onto a link replaces the link, not its target.
    #[test]
    fn f669_r4_a_link_survives_and_its_target_is_replaced() {
        let scratch = Scratch::new("link");
        let (target, link) = (scratch.0.join("real.bin"), scratch.0.join("link.bin"));
        fs::write(&target, b"old").unwrap();
        symlink(&target, &link).unwrap();
        save_keeping_mode(&link, b"new").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read(&target).unwrap(), b"new");

        save_private(&link, b"newer").unwrap();
        assert!(!fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read(&target).unwrap(), b"new");
    }

    /// f669_r4: a dangling link and a directory are refused.
    #[test]
    fn f669_r4_other_destinations_are_refused() {
        let scratch = Scratch::new("refuse");
        let dangling = scratch.0.join("dangling.bin");
        symlink(scratch.0.join("missing"), &dangling).unwrap();
        assert!(save_keeping_mode(&dangling, b"x").is_err());
        assert!(save_keeping_mode(&scratch.0, b"x").is_err());
    }
}

/// What the device said about a seed it was handed.
#[derive(Clone, Copy)]
enum DeviceAnswer {
    Accepted,
    Incompatible,
    OutOfMemory,
}

/// `Ok(None)` compiles fresh. The digest is pinned by the deployment.
fn open_seed(
    seed: &[u8],
    pinned: u64,
    device: impl Fn() -> DeviceAnswer,
) -> Result<Option<usize>, &'static str> {
    const LIMIT: usize = 32;
    if seed.is_empty() || seed.len() > LIMIT || checksum(seed) != pinned {
        return Ok(None);
    }
    match device() {
        DeviceAnswer::Accepted => Ok(Some(seed.len())),
        DeviceAnswer::Incompatible => Ok(None),
        DeviceAnswer::OutOfMemory => Err("out of memory"),
    }
}

/// Stands in for SHA-256.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// f669_f3: an unpinned seed never reaches the device, an incompatible one
/// falls back to a fresh compile, and a device failure is not hidden.
#[test]
fn f669_f3_only_a_pinned_seed_reaches_the_device() {
    let seed = b"pipelines";
    let pinned = checksum(seed);
    let unreachable = || -> DeviceAnswer { panic!("the device saw an unpinned seed") };
    assert_eq!(open_seed(b"pipelinez", pinned, unreachable), Ok(None));
    assert_eq!(
        open_seed(&[0; 33], checksum(&[0; 33]), unreachable),
        Ok(None)
    );
    let open = |answer| open_seed(seed, pinned, move || answer);
    assert_eq!(open(DeviceAnswer::Accepted), Ok(Some(9)));
    assert_eq!(open(DeviceAnswer::Incompatible), Ok(None));
    assert_eq!(open(DeviceAnswer::OutOfMemory), Err("out of memory"));
}

fn is_shortage_by_kind(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::OutOfMemory
            | ErrorKind::WouldBlock
            | ErrorKind::Interrupted
            | ErrorKind::ResourceBusy
    )
}

/// f669_f4: the portable kinds miss a full descriptor table, which has no
/// kind of its own. Only the unix errno list catches it.
#[cfg(unix)]
#[test]
fn f669_f4_a_full_descriptor_table_needs_the_errno_list() {
    const ENFILE: i32 = 23;
    const EMFILE: i32 = 24;
    for errno in [ENFILE, EMFILE] {
        let error = io::Error::from_raw_os_error(errno);
        assert!(!is_shortage_by_kind(&error), "{error}");
        assert!([ENFILE, EMFILE].contains(&error.raw_os_error().unwrap()));
    }
    assert!(is_shortage_by_kind(&ErrorKind::WouldBlock.into()));
    assert!(!is_shortage_by_kind(&ErrorKind::NotFound.into()));
}

/// f669_f5: readers wake on a stage change or a large enough step. The
/// stored frame is current after every call either way.
#[test]
fn f669_f5_a_quiet_step_still_updates_the_status() {
    let (mut status, mut woken_at) = (None, 0.0_f32);
    let mut set_frame = |frame: u32| {
        let progress = frame as f32 / 100.0;
        let wake = status.is_none() || progress - woken_at >= 0.1;
        status = Some(frame);
        if wake {
            woken_at = progress;
        }
        (wake, status)
    };
    assert_eq!(set_frame(1), (true, Some(1)));
    assert_eq!(set_frame(2), (false, Some(2)));
    assert_eq!(set_frame(20), (true, Some(20)));
    // The step is measured from the last wake, so slow progress adds up.
    assert_eq!(set_frame(25), (false, Some(25)));
    assert_eq!(set_frame(31), (true, Some(31)));
}
