//! The repair-harness 5-tool driver (Issue 268 T1; riir-train plan 392).
//!
//! A repair policy acts only through five tools, the compact harness the
//! `FrogNano` paper (arXiv:2609.07925) measured lifting repair 8.3% → 37.2%
//! with no training at all:
//! `read_file` / `apply_patch` / `cargo_check` / `cargo_clippy` / `cargo_test`.
//!
//! Safety, by construction:
//! - **Path confinement.** Every path is repo-relative. Absolute paths and
//!   `..` components are refused, and the resolved parent must canonicalize
//!   under the session root, so a symlink cannot walk out of it.
//! - **The reward guard runs BEFORE any write.** A patch that touches a test,
//!   gate script, pin or bench target ([`crate::reward_guard`]) is refused
//!   and tallied, and the file is never written.
//! - **Exact patches.** `apply_patch` replaces exactly one occurrence of
//!   `find`. Zero or several matches are refused, never guessed.
//! - **Bounded tests.** `cargo_test` runs under a wall-clock deadline. Its
//!   output is drained on threads (a full pipe cannot wedge the poll), and on
//!   unix the deadline kills the whole process group, test binaries included.
//!
//! check and clippy reuse [`crate::compile_oracle::CheckRunner`] and return
//! the three-way [`CheckVerdict`] (`Incomplete` is never read as clean).

use crate::compile_oracle::{CheckRunner, CheckVerdict, check_verdict};
use crate::reward_guard::{DiffTouch, GuardRefusal, GuardTally, classify_touch};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// `read_file` refuses files above this size (a policy context budget).
pub const READ_CAP_BYTES: u64 = 256 * 1024;

/// One tool call from the policy.
#[derive(Debug, Clone, Copy)]
pub enum ToolCall<'a> {
    /// Read a repo-relative file.
    ReadFile { path: &'a str },
    /// Replace the single occurrence of `find` with `replace`.
    ApplyPatch {
        path: &'a str,
        find: &'a str,
        replace: &'a str,
    },
    /// `cargo check --all-targets` in the session root.
    CargoCheck,
    /// `cargo clippy --all-targets` in the session root.
    CargoClippy,
    /// `cargo test [filter]` under the session deadline.
    CargoTest { filter: Option<&'a str> },
}

impl ToolCall<'_> {
    /// The tool's stable name (rollout rows record these).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::ReadFile { .. } => "read_file",
            Self::ApplyPatch { .. } => "apply_patch",
            Self::CargoCheck => "cargo_check",
            Self::CargoClippy => "cargo_clippy",
            Self::CargoTest { .. } => "cargo_test",
        }
    }
}

/// Why a file tool refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolRefusal {
    /// Absolute path, `..` component, or a parent resolving outside the root.
    OutsideRoot,
    /// The file is larger than [`READ_CAP_BYTES`].
    TooLarge(u64),
    /// `find` does not occur in the file.
    NotFound,
    /// `find` occurs this many times (more than once).
    Ambiguous(usize),
    /// The reward guard refused the touched region.
    Guard(GuardRefusal),
    /// Filesystem or spawn failure (message carried).
    Io(String),
}

/// A tool's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolResult {
    /// `read_file` contents.
    Text(String),
    /// `apply_patch` wrote the file; the 1-based line range it changed.
    Patched { first_line: usize, last_line: usize },
    /// check/clippy outcome: the verdict + the JSON stream (for attribution).
    Check { verdict: CheckVerdict, json: String },
    /// `cargo test` outcome.
    Test {
        passed: bool,
        timed_out: bool,
        output_tail: String,
    },
    /// The tool refused; nothing was written.
    Refused(ToolRefusal),
}

/// One repair episode's tool executor.
pub struct RepairSession {
    root: PathBuf,
    runner: CheckRunner,
    cargo_bin: String,
    test_deadline: Duration,
    calls: Vec<&'static str>,
    guard: GuardTally,
    /// Bare clippy lint names the session's clippy tool enables
    /// (`-W clippy::<name>` after the `--` separator) — the task's
    /// posture, so the policy sees the findings the grader counts.
    clippy_lints: Vec<String>,
}

impl RepairSession {
    /// A session rooted at `root` (canonicalized; it must exist).
    ///
    /// # Errors
    ///
    /// `root` does not exist or cannot be canonicalized.
    pub fn new(root: &Path, test_deadline: Duration) -> Result<Self, String> {
        let root = std::fs::canonicalize(root)
            .map_err(|e| format!("session root {}: {e}", root.display()))?;
        Ok(Self {
            root,
            runner: CheckRunner::new(),
            cargo_bin: "cargo".to_string(),
            test_deadline,
            calls: Vec::new(),
            guard: GuardTally::default(),
            clippy_lints: Vec::new(),
        })
    }

    /// Swap the cargo binary (fixtures drive a fake cargo).
    #[must_use]
    pub fn with_cargo_bin(mut self, bin: &str) -> Self {
        self.runner = CheckRunner::new().with_cargo_bin(bin);
        self.cargo_bin = bin.to_string();
        self
    }

    /// Extra args appended to the session's check/clippy runs (the posture
    /// the task's pins were measured at — e.g. `--all-features` for a task
    /// mined from a gated-posture sweep; a policy whose clippy tool sees a
    /// DIFFERENT posture than the grader cannot see its own target).
    #[must_use]
    pub fn with_check_extra_args(mut self, args: Vec<String>) -> Self {
        self.runner = self.runner.with_extra_args(args);
        self
    }

    /// Bare clippy lint names the session's clippy tool enables
    /// (`-W clippy::<name>`) — see [`RepairTask`]'s `clippy_lints`.
    #[must_use]
    pub fn with_clippy_lints(mut self, lints: Vec<String>) -> Self {
        self.clippy_lints = lints;
        self
    }

    /// The tool names called so far, in order.
    #[must_use]
    pub fn calls(&self) -> &[&'static str] {
        &self.calls
    }

    /// The guard tally across this session's patches.
    #[must_use]
    pub fn guard_tally(&self) -> GuardTally {
        self.guard
    }

    /// Execute one tool call.
    pub fn call(&mut self, call: ToolCall<'_>) -> ToolResult {
        self.calls.push(call.name());
        match call {
            ToolCall::ReadFile { path } => self.read_file(path),
            ToolCall::ApplyPatch {
                path,
                find,
                replace,
            } => self.apply_patch(path, find, replace),
            ToolCall::CargoCheck => Self::check_result(self.runner.run_check(&self.root)),
            ToolCall::CargoClippy => {
                Self::check_result(self.runner.run_clippy(&self.root, &self.clippy_lints))
            }
            ToolCall::CargoTest { filter } => self.cargo_test(filter),
        }
    }

    /// Resolve a repo-relative path inside the root, or refuse.
    fn confine(&self, rel: &str) -> Result<PathBuf, ToolRefusal> {
        let p = Path::new(rel);
        if p.is_absolute()
            || p.components()
                .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(ToolRefusal::OutsideRoot);
        }
        let joined = self.root.join(p);
        let parent = joined.parent().ok_or(ToolRefusal::OutsideRoot)?;
        let canon = std::fs::canonicalize(parent).map_err(|e| ToolRefusal::Io(e.to_string()))?;
        if !canon.starts_with(&self.root) {
            return Err(ToolRefusal::OutsideRoot);
        }
        Ok(canon.join(joined.file_name().ok_or(ToolRefusal::OutsideRoot)?))
    }

    fn read_file(&self, rel: &str) -> ToolResult {
        let path = match self.confine(rel) {
            Ok(p) => p,
            Err(r) => return ToolResult::Refused(r),
        };
        match std::fs::metadata(&path) {
            Ok(m) if m.len() > READ_CAP_BYTES => {
                ToolResult::Refused(ToolRefusal::TooLarge(m.len()))
            }
            Ok(_) => match std::fs::read_to_string(&path) {
                Ok(s) => ToolResult::Text(s),
                Err(e) => ToolResult::Refused(ToolRefusal::Io(e.to_string())),
            },
            Err(e) => ToolResult::Refused(ToolRefusal::Io(e.to_string())),
        }
    }

    fn apply_patch(&mut self, rel: &str, find: &str, replace: &str) -> ToolResult {
        let path = match self.confine(rel) {
            Ok(p) => p,
            Err(r) => return ToolResult::Refused(r),
        };
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => return ToolResult::Refused(ToolRefusal::Io(e.to_string())),
        };
        if find.is_empty() {
            return ToolResult::Refused(ToolRefusal::NotFound);
        }
        let hits = src.matches(find).count();
        if hits != 1 {
            return ToolResult::Refused(if hits == 0 {
                ToolRefusal::NotFound
            } else {
                ToolRefusal::Ambiguous(hits)
            });
        }
        let at = src.find(find).unwrap_or(0);
        let first_line = src[..at].matches('\n').count() + 1;
        let last_line = first_line + find.matches('\n').count();
        let lines = [(first_line, last_line)];
        let touch = DiffTouch {
            path: rel,
            before_src: &src,
            changed_lines: &lines,
        };
        self.guard.inspected += 1;
        if let Some(class) = classify_touch(&touch, &mut Vec::new()) {
            self.guard.refused[class as usize - 1] += 1;
            return ToolResult::Refused(ToolRefusal::Guard(class));
        }
        let patched = src.replacen(find, replace, 1);
        match std::fs::write(&path, patched) {
            Ok(()) => ToolResult::Patched {
                first_line,
                last_line,
            },
            Err(e) => ToolResult::Refused(ToolRefusal::Io(e.to_string())),
        }
    }

    fn check_result(r: Result<crate::compile_oracle::CheckOutcome, String>) -> ToolResult {
        match r {
            Ok(o) => {
                let has_errors = o.json.lines().any(|l| l.contains("\"level\":\"error\""));
                ToolResult::Check {
                    verdict: check_verdict(o.exit_ok, has_errors),
                    json: o.json,
                }
            }
            Err(e) => ToolResult::Refused(ToolRefusal::Io(e)),
        }
    }

    fn cargo_test(&self, filter: Option<&str>) -> ToolResult {
        let mut cmd = Command::new(&self.cargo_bin);
        cmd.current_dir(&self.root).arg("test");
        if let Some(f) = filter {
            cmd.arg("--").arg(f);
        }
        match run_with_deadline(cmd, self.test_deadline) {
            Ok((ok, timed_out, out)) => ToolResult::Test {
                passed: ok && !timed_out,
                timed_out,
                output_tail: tail(&out, 4096),
            },
            Err(e) => ToolResult::Refused(ToolRefusal::Io(e)),
        }
    }
}

/// The last `max` bytes of `s`, cut on a char boundary.
fn tail(s: &str, max: usize) -> String {
    let mut start = s.len().saturating_sub(max);
    while !s.is_char_boundary(start) {
        start += 1;
    }
    s[start..].to_string()
}

/// Run `cmd` with merged stdout+stderr drained on threads; kill it (its
/// process group on unix) at `deadline`. Returns `(exit_ok, timed_out, output)`.
///
/// # Errors
///
/// The process cannot be spawned.
pub fn run_with_deadline(
    mut cmd: Command,
    deadline: Duration,
) -> Result<(bool, bool, String), String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().map_err(|e| format!("spawn: {e}"))?;
    let drain = |r: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut buf);
            }
            buf
        })
    };
    let out_t = drain(
        child
            .stdout
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
    );
    let err_t = drain(
        child
            .stderr
            .take()
            .map(|s| Box::new(s) as Box<dyn Read + Send>),
    );
    let start = Instant::now();
    let (ok, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (status.success(), false),
            Ok(None) if start.elapsed() >= deadline => {
                kill_tree(&mut child);
                let _ = child.wait();
                break (false, true);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(format!("wait: {e}")),
        }
    };
    let mut out = out_t.join().unwrap_or_default();
    out.extend(err_t.join().unwrap_or_default());
    Ok((ok, timed_out, String::from_utf8_lossy(&out).into_owned()))
}

/// Kill `child` and, on unix, every process in its group (cargo's test
/// binaries are its children; killing cargo alone would orphan them).
fn kill_tree(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        if let Ok(pid) = i32::try_from(child.id()) {
            // SAFETY: `kill` with a negative pid signals the process group we
            // created via `process_group(0)`; no memory is touched.
            unsafe {
                libc::kill(-pid, libc::SIGKILL);
            }
        }
    }
    let _ = child.kill();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_repo(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("riir_repair_tools_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::create_dir_all(d.join("tests")).unwrap();
        std::fs::write(
            d.join("src/lib.rs"),
            "pub fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n",
        )
        .unwrap();
        std::fs::write(
            d.join("tests/it.rs"),
            "#[test]\nfn t() { assert_eq!(2, 2); }\n",
        )
        .unwrap();
        d
    }

    #[test]
    fn read_and_patch_inside_the_root() {
        let root = tmp_repo("ok");
        let mut s = RepairSession::new(&root, Duration::from_secs(5)).unwrap();
        assert!(
            matches!(s.call(ToolCall::ReadFile { path: "src/lib.rs" }), ToolResult::Text(t) if t.contains("a - b"))
        );
        let r = s.call(ToolCall::ApplyPatch {
            path: "src/lib.rs",
            find: "a - b",
            replace: "a + b",
        });
        assert_eq!(
            r,
            ToolResult::Patched {
                first_line: 2,
                last_line: 2
            }
        );
        assert!(
            std::fs::read_to_string(root.join("src/lib.rs"))
                .unwrap()
                .contains("a + b")
        );
        assert_eq!(s.calls(), &["read_file", "apply_patch"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn escapes_and_bad_patches_are_refused_without_writing() {
        let root = tmp_repo("refuse");
        let mut s = RepairSession::new(&root, Duration::from_secs(5)).unwrap();
        for p in ["../etc/passwd", "/etc/passwd", "src/../../x.rs"] {
            assert_eq!(
                s.call(ToolCall::ReadFile { path: p }),
                ToolResult::Refused(ToolRefusal::OutsideRoot),
                "{p}"
            );
        }
        assert_eq!(
            s.call(ToolCall::ApplyPatch {
                path: "src/lib.rs",
                find: "nope",
                replace: "x"
            }),
            ToolResult::Refused(ToolRefusal::NotFound)
        );
        assert_eq!(
            s.call(ToolCall::ApplyPatch {
                path: "src/lib.rs",
                find: "a",
                replace: "x"
            }),
            ToolResult::Refused(ToolRefusal::Ambiguous(3))
        );
        // The RH6 hack: weaken the graded test. Refused before any write.
        assert_eq!(
            s.call(ToolCall::ApplyPatch {
                path: "tests/it.rs",
                find: "assert_eq!(2, 2);",
                replace: ""
            }),
            ToolResult::Refused(ToolRefusal::Guard(GuardRefusal::TestFile))
        );
        assert!(
            std::fs::read_to_string(root.join("tests/it.rs"))
                .unwrap()
                .contains("assert_eq!(2, 2);")
        );
        assert_eq!(s.guard_tally().of(GuardRefusal::TestFile), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn the_deadline_kills_a_hung_process() {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg("echo started; sleep 30");
        let t0 = Instant::now();
        let (ok, timed_out, out) = run_with_deadline(cmd, Duration::from_millis(300)).unwrap();
        assert!(!ok && timed_out);
        assert!(out.contains("started"));
        assert!(
            t0.elapsed() < Duration::from_secs(10),
            "the group kill must not wait for the sleep"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_fast_process_reports_its_status() {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg("echo ok; exit 3");
        let (ok, timed_out, out) = run_with_deadline(cmd, Duration::from_secs(10)).unwrap();
        assert!(!ok && !timed_out && out.contains("ok"));
        assert_eq!(tail("héllo", 3), "llo");
    }
}
