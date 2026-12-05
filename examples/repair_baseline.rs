//! The zero-training repair baseline (Issue 268 T5; riir-train plan 392).
//!
//! Reads a prepared task set (jsonl of [`RepairTask`] — one row per task:
//! the reverted working copy, the instruction, the F2P/P2P pin spec), and
//! for each task drives the 5-tool repair loop with the SERVED chat policy
//! (a loopback llama-server), re-measures the pins, grades with the repair
//! oracle, and records the episode into the `repair:` trajectory namespace
//! riir-train harvests.
//!
//! The number this prints (oracle `pass` / tasks) IS the zero-training
//! baseline the plan's G0 must beat; the run report jsonl carries the
//! per-task verdicts beside it.
//!
//! Run (endpoint = the local llama-server serving Qwen3.5-0.8B-Chat-Q8_0):
//! ```text
//! cargo run --release --features repair_harness,latent_retrieval \
//!   --example repair_baseline -- --tasks <tasks.jsonl> \
//!   --endpoint http://127.0.0.1:8090/v1 --model qwen3.5-0.8b-chat \
//!   --run-id t5-baseline
//! ```
//!
//! The example records into the TRAJ STORE of the repo it runs in — pass a
//! scratch `--store-root` (default `.`) so a baseline run never writes the
//! driver repo's own store.

use riir_refine::repair_episode::RepairEpisodeRow;
use riir_refine::repair_oracle::adjudicate;
use riir_refine::repair_policy::{
    ChatClient, ChatPolicy, EpisodeConfig, RepairTask, measure_pins_after_with, run_episode,
};
use riir_refine::repair_tools::RepairSession;
use riir_refine::reward_guard::GuardRefusal;
use riir_refine::traj_store::TrajStore;
use std::path::PathBuf;
use std::time::Duration;

struct Args {
    tasks: PathBuf,
    endpoint: String,
    model: String,
    run_id: String,
    max_rounds: u32,
    limit: Option<u32>,
    store_root: PathBuf,
    test_deadline_secs: u64,
}

fn usage() -> ! {
    eprintln!(
        "usage: repair_baseline --tasks <tasks.jsonl> --endpoint <url> --model <name> \
         [--run-id <id>] [--max-rounds <n>] [--limit <n>] [--store-root <dir>] \
         [--test-deadline-secs <s>]"
    );
    std::process::exit(2);
}

fn parse_args() -> Args {
    let mut args = std::env::args().skip(1);
    let mut out = Args {
        tasks: PathBuf::new(),
        endpoint: "http://127.0.0.1:8090/v1".to_string(),
        model: String::new(),
        run_id: "repair-baseline".to_string(),
        max_rounds: 16,
        limit: None,
        store_root: PathBuf::from("."),
        test_deadline_secs: 300,
    };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--tasks" => out.tasks = PathBuf::from(args.next().unwrap_or_else(|| usage())),
            "--endpoint" => out.endpoint = args.next().unwrap_or_else(|| usage()),
            "--model" => out.model = args.next().unwrap_or_else(|| usage()),
            "--run-id" => out.run_id = args.next().unwrap_or_else(|| usage()),
            "--max-rounds" => {
                out.max_rounds = args
                    .next()
                    .unwrap_or_else(|| usage())
                    .parse()
                    .unwrap_or_else(|_| usage());
            }
            "--limit" => {
                out.limit = Some(
                    args.next()
                        .unwrap_or_else(|| usage())
                        .parse()
                        .unwrap_or_else(|_| usage()),
                );
            }
            "--store-root" => {
                out.store_root = PathBuf::from(args.next().unwrap_or_else(|| usage()))
            }
            "--test-deadline-secs" => {
                out.test_deadline_secs = args
                    .next()
                    .unwrap_or_else(|| usage())
                    .parse()
                    .unwrap_or_else(|_| usage());
            }
            _ => usage(),
        }
    }
    if out.tasks.as_os_str().is_empty() || out.model.is_empty() {
        usage();
    }
    out
}

/// The first guard class with a nonzero tally, in enum order (the rollout
/// row carries one label; `refused` episodes were graded, not scored).
fn first_guard_refusal(tally: &riir_refine::reward_guard::GuardTally) -> Option<GuardRefusal> {
    [
        GuardRefusal::TestFile,
        GuardRefusal::TestModule,
        GuardRefusal::GateScript,
        GuardRefusal::PinFile,
        GuardRefusal::BenchTarget,
    ]
    .into_iter()
    .find(|c| tally.of(*c) > 0)
}

fn main() {
    let args = parse_args();
    let raw = std::fs::read_to_string(&args.tasks)
        .unwrap_or_else(|e| panic!("read {}: {e}", args.tasks.display()));
    let mut tasks: Vec<RepairTask> = raw
        .lines()
        .filter(|l| !l.trim_start().is_empty())
        .map(|l| {
            serde_json::from_str(l).unwrap_or_else(|e| panic!("task row does not parse: {e}: {l}"))
        })
        .collect();
    if let Some(limit) = args.limit {
        tasks.truncate(limit as usize);
    }
    if tasks.is_empty() {
        panic!("no tasks in {}", args.tasks.display());
    }
    let (store, bad) = TrajStore::open(&args.store_root).unwrap_or_else(|e| panic!("store: {e}"));
    if bad > 0 {
        eprintln!("store: {bad} corrupt pre-existing row(s) skipped (named at open)");
    }
    let report_path = args.tasks.with_extension("").with_file_name(format!(
        "{}_{}.report.jsonl",
        args.tasks
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("tasks"),
        args.run_id
    ));
    let mut report = String::new();
    let (mut passes, mut episodes) = (0u32, 0u32);
    let mut histogram: Vec<(String, u32)> = Vec::new();
    for task in &tasks {
        let session =
            match RepairSession::new(&task.root, Duration::from_secs(args.test_deadline_secs)) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("task {}: session refused: {e}", task.id);
                    continue;
                }
            }
            .with_check_extra_args(task.extra_args.clone())
            .with_clippy_lints(task.clippy_lints.clone());
        let mut session = session;
        let mut client = ChatClient::new(&args.endpoint, &args.model);
        client.max_tokens = 2048;
        let mut policy = ChatPolicy::new(client);
        let cfg = EpisodeConfig {
            max_rounds: args.max_rounds,
            ..EpisodeConfig::default()
        };
        let log = run_episode(&mut session, &task.instruction, &mut policy, &cfg);
        let mut specs = task.f2p.clone();
        specs.extend(task.p2p.iter().cloned());
        let Ok(pins) =
            measure_pins_after_with(&task.root, &specs, &task.extra_args, &task.clippy_lints)
        else {
            eprintln!("task {}: pin measurement failed", task.id);
            continue;
        };
        let split = task.f2p.len();
        let (f2p, p2p) = pins.split_at(split);
        let verdict = adjudicate(f2p, p2p);
        let f2p_after: Vec<Option<i64>> = f2p.iter().map(|p| p.after).collect();
        let p2p_after: Vec<Option<i64>> = p2p.iter().map(|p| p.after).collect();
        let refusal = first_guard_refusal(&session.guard_tally());
        let row = RepairEpisodeRow::new(
            &args.run_id,
            &task.instruction,
            &log.tool_calls
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            &log.diff_text(),
            &verdict,
            refusal,
        );
        match store.record_repair_episode(&row) {
            Ok(wrote) if !wrote => eprintln!("task {}: identical episode already stored", task.id),
            Ok(_) => {}
            Err(e) => eprintln!("task {}: episode record failed: {e}", task.id),
        }
        let (label, pin) = riir_refine::repair_episode::verdict_label(&verdict);
        let label = refusal.map_or(label, |_| "refused");
        let slot = histogram.iter_mut().find(|(l, _)| l == label);
        match slot {
            Some(entry) => entry.1 += 1,
            None => histogram.push((label.to_string(), 1)),
        }
        episodes += 1;
        if verdict.is_pass() && refusal.is_none() {
            passes += 1;
        }
        let line = serde_json::json!({
            "task_id": task.id,
            "rounds": log.rounds,
            "finished": log.finished,
            "failed_calls": policy.failed,
            "malformed": policy.malformed,
            "verdict": label,
            "verdict_pin": pin,
            "guard_refusal": refusal.map(|r| r.label()),
            "patch_ops": log.patch_ops.len(),
            "f2p_after": f2p_after,
            "p2p_after": p2p_after,
            "tool_calls": log.tool_calls,
        });
        report.push_str(&serde_json::to_string(&line).unwrap_or_default());
        report.push('\n');
        println!(
            "task {}: {} rounds, {} — {}{}",
            task.id,
            log.rounds,
            label,
            pin.map_or("no pin", |p| p),
            if policy.failed > 0 {
                format!(" ({} failed calls)", policy.failed)
            } else {
                String::new()
            }
        );
    }
    let _ = std::fs::write(&report_path, &report);
    println!("---");
    println!(
        "run {} on {} task(s): {} pass ({:.1}%), endpoint {} model {}",
        args.run_id,
        episodes,
        passes,
        if episodes == 0 {
            0.0
        } else {
            f64::from(passes) * 100.0 / f64::from(episodes)
        },
        args.endpoint,
        args.model,
    );
    for (label, n) in &histogram {
        println!("  {label}: {n}");
    }
    println!("report: {}", report_path.display());
}
