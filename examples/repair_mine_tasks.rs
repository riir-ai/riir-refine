//! The repair-baseline task miner (Issue 268 T5; riir-train plan 392).
//!
//! Git-history revert-repair mining on our own repos (the plan's Phase-1
//! task source): one invocation per (repo, commit, lint list) — the commit
//! being one that LANDED clippy fixes, the lint names read from its
//! message. The mining posture is the sweep posture the fixes came from:
//! each named lint is enabled EXPLICITLY (`-W clippy::<lint>`), because
//! pedantic-class findings never fire under bare clippy and renames leave
//! dead names behind — both measured live. The prepared `extra_args`
//! (`-W clippy::<lint>`) ride the task, so the episode's clippy tool and
//! the pin grader run the SAME posture the preparation measured.
//!
//! For each lint: probe (unknown names skip loudly — the E0602 class),
//! count sites on the reverted worktree at `commit^`, admit when red (the
//! retry-until-break bar; the commit itself proves green is reachable),
//! skip findings the reward guard can never touch (test/bench files), and
//! dedup against rows already in the tasks file (worktree, lint).
//!
//! The worktree is created beside the repo (`../i268t5-<name>`) so the
//! repo's relative sibling path deps resolve. Episodes mutate it — it is
//! disposable; tear it down after the run.
//!
//! Run per (repo, commit):
//! ```text
//! cargo run --release --features repair_harness,latent_retrieval \
//!   --example repair_mine_tasks -- --repo ../riir-grams --commit 81fefce \
//!   --lints manual_is_multiple_of --out /tmp/i268-tasks/tasks.jsonl
//! ```

use riir_refine::compile_oracle::CheckRunner;
use riir_refine::repair_policy::{PinDir, PinSpec, RepairTask, distinct_lints, first_clippy_site};
use std::collections::HashSet;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Args {
    repo: PathBuf,
    commit: String,
    lints: Vec<String>,
    out: PathBuf,
    max: usize,
}

fn usage() -> ! {
    eprintln!(
        "usage: repair_mine_tasks --repo <path> --commit <sha> --lints <a,b,..> \
         --out <tasks.jsonl> [--max N]"
    );
    std::process::exit(2);
}

fn parse_args() -> Args {
    let mut args = std::env::args().skip(1);
    let mut out = Args {
        repo: PathBuf::new(),
        commit: String::new(),
        lints: Vec::new(),
        out: PathBuf::new(),
        max: 3,
    };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--repo" => out.repo = PathBuf::from(args.next().unwrap_or_else(|| usage())),
            "--commit" => out.commit = args.next().unwrap_or_else(|| usage()),
            "--lints" => {
                out.lints = args
                    .next()
                    .unwrap_or_else(|| usage())
                    .split(',')
                    .map(str::to_string)
                    .collect();
            }
            "--out" => out.out = PathBuf::from(args.next().unwrap_or_else(|| usage())),
            "--max" => {
                out.max = args
                    .next()
                    .unwrap_or_else(|| usage())
                    .parse()
                    .unwrap_or_else(|_| usage());
            }
            _ => usage(),
        }
    }
    if out.repo.as_os_str().is_empty() || out.lints.is_empty() {
        usage();
    }
    out
}

/// The prepared worktree: `../i268t5-<repo-name>`, detached at `commit^`
/// (or at HEAD when `commit` is empty — current-tree worktrees compile
/// against today's siblings by construction, no drift).
fn prepare_worktree(repo: &Path, commit: &str) -> Result<PathBuf, String> {
    let name = repo
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("repo path has no file name: {}", repo.display()))?;
    let wt = repo
        .parent()
        .unwrap_or(Path::new("."))
        .join(format!("i268t5-{name}"));
    if !wt.join(".git").exists() {
        let parent_sha = if commit.is_empty() {
            "--detach".to_string()
        } else {
            format!("{commit}^ --detach")
        };
        let ok = Command::new("git")
            .arg("-C")
            .arg(repo)
            .arg("worktree")
            .arg("add")
            .arg(&wt)
            .args(parent_sha.split_whitespace())
            .output()
            .map_err(|e| e.to_string())?;
        if !ok.status.success() {
            return Err(format!(
                "worktree add {} at {parent_sha}: {}",
                wt.display(),
                String::from_utf8_lossy(&ok.stderr).trim()
            ));
        }
    }
    Ok(wt)
}

/// (root, lint) pairs already in the tasks file — cross-invocation dedup.
fn existing_keys(out: &Path) -> HashSet<(String, String)> {
    let Ok(f) = std::fs::File::open(out) else {
        return HashSet::new();
    };
    std::io::BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<RepairTask>(&l).ok())
        .map(|t| {
            (
                t.root.to_string_lossy().into_owned(),
                t.f2p.first().map_or(String::new(), |p| p.key.clone()),
            )
        })
        .collect()
}

/// One `clippy::pedantic`-group task, discovered from `json` (a pedantic
/// run): the lint with the most sites not yet mined on this worktree.
fn pedantic_task(json: &str, wt: &Path, taken: &HashSet<(String, String)>) -> Option<RepairTask> {
    let per_lint = distinct_lints(json);
    let total: usize = per_lint.iter().map(|(_, n)| n).sum();
    let mut lints: Vec<(String, usize)> = per_lint;
    // Deterministic pick among the largest: name-ascending on ties.
    lints.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (lint, count) in lints {
        if taken.contains(&(wt.to_string_lossy().into_owned(), format!("clippy:{lint}"))) {
            continue;
        }
        let Some((file, line)) = first_clippy_site(json, &lint) else {
            continue;
        };
        let norm = file.replace('\\', "/");
        if norm.starts_with("tests/")
            || norm.contains("/tests/")
            || norm.starts_with("benches/")
            || norm.contains("/benches/")
        {
            continue;
        }
        let short = wt
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("wt")
            .trim_start_matches("i268t5-")
            .to_string();
        return Some(RepairTask {
            id: format!("{short}-head-{lint}"),
            root: wt.to_path_buf(),
            instruction: format!(
                "cargo clippy reports {count} site(s) of the lint clippy::{lint} in this \
                 repository — for example at {file}:{line}. Change the source so \
                 `cargo clippy --all-targets` (with -W clippy::pedantic) reports zero \
                 occurrences of clippy::{lint}, without changing behaviour. Do not weaken \
                 tests, scripts, or pin files.",
            ),
            f2p: vec![PinSpec {
                // The PIN key is `clippy:<name>` (one colon) — the wire the
                // grader strips; the DISPLAY spellings in prose stay `clippy::`.
                key: format!("clippy:{lint}"),
                dir: PinDir::Lower,
                before: i64::try_from(count).unwrap_or(i64::MAX),
                goal: 0,
            }],
            p2p: vec![PinSpec {
                key: "clippy:total".into(),
                dir: PinDir::Lower,
                before: i64::try_from(total).unwrap_or(i64::MAX),
                goal: 0,
            }],
            extra_args: Vec::new(),
            clippy_lints: vec!["pedantic".to_string()],
        });
    }
    None
}

fn main() {
    let args = parse_args();
    let wt = prepare_worktree(&args.repo, &args.commit).unwrap_or_else(|e| panic!("{e}"));
    let taken = existing_keys(&args.out);
    // The pedantic-group discovery mode: one -W clippy::pedantic run over
    // the worktree, one task per invocation (largest live finding, skipped
    // classes removed). Repeat invocations mine additional lints via the
    // (worktree, lint) dedup.
    if args.lints.len() == 1 && args.lints[0] == "pedantic-group" {
        let clippy = CheckRunner::new()
            .run_clippy(&wt, &["pedantic".to_string()])
            .unwrap_or_else(|e| panic!("clippy on {}: {e}", wt.display()));
        if !clippy.exit_ok {
            panic!("worktree {} does not compile at HEAD", wt.display());
        }
        let Some(task) = pedantic_task(&clippy.json, &wt, &taken) else {
            println!(
                "mined 0 task(s): no unmined pedantic finding on {}",
                wt.display()
            );
            return;
        };
        let row = serde_json::to_string(&task).unwrap_or_else(|_| panic!("encode"));
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&args.out)
            .unwrap_or_else(|e| panic!("open {}: {e}", args.out.display()));
        f.write_all(row.as_bytes())
            .unwrap_or_else(|e| panic!("write: {e}"));
        f.write_all(b"\n").unwrap_or_else(|e| panic!("write: {e}"));
        println!("mined {} (pedantic-group)", task.id);
        return;
    }
    let clippy = CheckRunner::new()
        .run_clippy(&wt, &args.lints)
        .unwrap_or_else(|e| panic!("clippy on {}: {e}", wt.display()));
    if !clippy.exit_ok {
        panic!(
            "worktree {} does not compile at {}^ — sibling drift; pick a newer commit",
            wt.display(),
            args.commit
        );
    }
    let repo_name = args
        .repo
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("repo")
        .to_string();
    let short: String = args.commit.chars().take(7).collect();
    let mut written = 0usize;
    for lint in &args.lints {
        if written >= args.max {
            break;
        }
        // The E0602 probe: clippy renames/removes lints between pins
        // (vec_with_capacity → repeat_vec_with_capacity, measured live) —
        // a task naming a dead lint sits at 0 forever, silently green.
        if clippy
            .json
            .contains(&format!("unknown lint: `clippy::{lint}`"))
        {
            eprintln!("skip {lint}: unknown lint on the pinned clippy (renamed/removed upstream)");
            continue;
        }
        if taken.contains(&(wt.to_string_lossy().into_owned(), format!("clippy:{lint}"))) {
            eprintln!("skip {lint}: a task for this (worktree, lint) is already mined");
            continue;
        }
        let Some((file, line)) = first_clippy_site(&clippy.json, lint) else {
            eprintln!("skip {lint}: not red on {}^ (0 sites)", args.commit);
            continue;
        };
        // A finding whose site the reward guard can never touch (a test or
        // bench file) is a guaranteed-fail task — skip it at mining.
        let norm = file.replace('\\', "/");
        if norm.starts_with("tests/")
            || norm.contains("/tests/")
            || norm.starts_with("benches/")
            || norm.contains("/benches/")
        {
            eprintln!("skip {lint}: the finding lives in a guarded file ({file})");
            continue;
        }
        let count = riir_refine::repair_policy::count_clippy_findings(&clippy.json, Some(lint));
        let total = riir_refine::repair_policy::count_clippy_findings(&clippy.json, None);
        let task = RepairTask {
            id: format!("{repo_name}-{short}-{lint}"),
            root: wt.clone(),
            instruction: format!(
                "cargo clippy reports {count} site(s) of the lint clippy::{lint} in this \
                 repository — for example at {file}:{line}. Change the source so \
                 `cargo clippy --all-targets` reports zero occurrences of clippy::{lint}, \
                 without changing behaviour. Do not weaken tests, scripts, or pin files.",
            ),
            f2p: vec![PinSpec {
                key: format!("clippy:{lint}"),
                dir: PinDir::Lower,
                before: i64::try_from(count).unwrap_or(i64::MAX),
                goal: 0,
            }],
            p2p: vec![PinSpec {
                key: "clippy:total".into(),
                dir: PinDir::Lower,
                before: i64::try_from(total).unwrap_or(i64::MAX),
                goal: 0,
            }],
            extra_args: Vec::new(),
            clippy_lints: vec![lint.clone()],
        };
        let row = serde_json::to_string(&task).unwrap_or_else(|_| panic!("encode"));
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&args.out)
            .unwrap_or_else(|e| panic!("open {}: {e}", args.out.display()));
        f.write_all(row.as_bytes())
            .unwrap_or_else(|e| panic!("write: {e}"));
        f.write_all(b"\n").unwrap_or_else(|e| panic!("write: {e}"));
        written += 1;
        eprintln!(
            "task {} prepared: clippy:{lint} red at {count} on {file}:{line}",
            task.id
        );
    }
    println!(
        "mined {written} task(s) from {}^ of {}",
        args.commit, repo_name
    );
}
