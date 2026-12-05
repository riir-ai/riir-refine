//! The repair-baseline task miner (Issue 268 T5; riir-train plan 392).
//!
//! Git-history revert-repair mining on our own repos (the plan's Phase-1
//! task source): one invocation per (repo, commit, lint list) — the commit
//! being one that LANDED clippy fixes. For each lint the commit is known to
//! have resolved, this prepares a detached worktree at the commit's parent
//! (the reverted, red state), measures the lint with the SAME grader the
//! baseline run uses (`repair_policy::measure_pins_after` — so a prepared
//! `before` and the post-episode read can never disagree), and appends the
//! task row when the lint is red (the retry-until-break admission bar).
//!
//! The worktree is created beside the repo (`../i268t5-<name>`) so the
//! repo's relative sibling path deps resolve. Episodes mutate it — it is
//! disposable; tear it down after the run.
//!
//! Run per (repo, commit):
//! ```text
//! cargo run --release --features repair_harness,latent_retrieval \
//!   --example repair_mine_tasks -- --repo ../riir-dao --commit bad6ab7 \
//!   --lints vec_with_capacity,doc_lazy_continuation \
//!   --out /tmp/i268-tasks/tasks.jsonl
//! ```

use riir_refine::compile_oracle::CheckRunner;
use riir_refine::repair_policy::{
    PinDir, PinSpec, RepairTask, count_clippy_findings, first_clippy_site,
};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Args {
    repo: PathBuf,
    commit: String,
    lints: Vec<String>,
    out: PathBuf,
}

fn usage() -> ! {
    eprintln!(
        "usage: repair_mine_tasks --repo <path> --commit <sha> --lints <a,b,..> --out <tasks.jsonl>"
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
            _ => usage(),
        }
    }
    if out.repo.as_os_str().is_empty() || out.commit.is_empty() || out.lints.is_empty() {
        usage();
    }
    out
}

/// The prepared worktree: `../i268t5-<repo-name>`, detached at `commit^`.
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
        let parent_sha = format!("{commit}^");
        let ok = Command::new("git")
            .arg("-C")
            .arg(repo)
            .arg("worktree")
            .arg("add")
            .arg(&wt)
            .arg(&parent_sha)
            .arg("--detach")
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

fn main() {
    let args = parse_args();
    let wt = prepare_worktree(&args.repo, &args.commit).unwrap_or_else(|e| panic!("{e}"));
    let clippy = CheckRunner::new()
        .run_clippy(&wt, &[])
        .unwrap_or_else(|e| panic!("clippy on {}: {e}", wt.display()));
    let repo_name = args
        .repo
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("repo")
        .to_string();
    let short: String = args.commit.chars().take(7).collect();
    let mut written = 0usize;
    for lint in &args.lints {
        let count = count_clippy_findings(&clippy.json, Some(lint));
        if count == 0 {
            eprintln!("skip {lint}: not red on {}^ (0 sites)", args.commit);
            continue;
        }
        let total = count_clippy_findings(&clippy.json, None);
        let Some((file, line)) = first_clippy_site(&clippy.json, lint) else {
            eprintln!("skip {lint}: red but no primary site found");
            continue;
        };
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
            "task {} prepared: clippy:{lint} red at {count} on {}",
            task.id, file
        );
    }
    println!(
        "mined {written} task(s) from {}^ of {}",
        args.commit, repo_name
    );
}
