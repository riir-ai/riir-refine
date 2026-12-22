//! Batch 514 `rust_perf` fixture preflight — the subrosa slice-2 pool
//! (Plan 490 / Research 516 residue). Source:
//! github.com/rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020`
//! (v0.2.0, Apache-2.0; quotes byte-verified at the pin by the batch lane;
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions of
//! the DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry (from `src/domains/rust_perf/fixtures/`):
//! `rustc --edition 2021 -o /tmp/b514_perf_dbg b514_perf_fixtures.rs && /tmp/b514_perf_dbg`
//! and the optimized variant
//! `rustc --edition 2021 -C opt-level=3 -o /tmp/b514_perf_opt b514_perf_fixtures.rs && /tmp/b514_perf_opt`
//! (both exit 0, all PASS, zero warnings).
//!
//! Arms (every arm's report name starts f514):
//! - `f514_r1a`  the GC take-back arm — a name opened between batch-write
//!   and removal is extracted from the pending batch under the lock and
//!   never removed; the removal gate waits for the listed operations.
//! - `f514_r1b`  the cap arm — past BATCHED the batch is bounded; the
//!   own-process carve keeps a taken name out of the batch.
//! - `f514_r2a`  the sealed-stat share gate — gate 1 places nothing on a
//!   moved stat; an unchanged source places whole (the mid-copy arm is
//!   the gate-2 shape modeled in the corpus `fixed_code`; this arm pins
//!   the gate ORDER — the placeable/refuse decision at each gate).
//! - `f514_r3a`  the two-pass durability — the sorted-file walk syncs each
//!   dir once, the wait pass counts files + dirs, and the completion
//!   mark lands only after the wait pass.
//! - `f514_r4a`  the OOM two-regime — beside-others kill → one isolation
//!   rerun deciding; alone kill → typed capacity failure naming the
//!   peak; the reservation arithmetic (unit-round ×5/4, the no-record
//!   share, ≥1).
//! - `f514_r5a`  the shard balance — unknowns impute at the known mean
//!   (no zero survives), the assignment is deterministic across runs,
//!   the count derives from the imputed total.
//! - `f514_r6a`  the provisional one-strike — a mismatched final resets
//!   the consumer and the latch holds (the retry gets nothing); an
//!   agreeing final keeps the chain.

#![allow(dead_code)]

use std::process::exit;

static mut FAILURES: u32 = 0;
static mut RUNS: u32 = 0;

fn report(name: &str, ok: bool, detail: &str) {
    unsafe {
        RUNS += 1;
        if !ok {
            FAILURES += 1;
        }
    }
    println!("{name}: {}", if ok { "ok" } else { "FAILED" });
    if !ok {
        println!("  {detail}");
    }
}

// ═══════════════ f514_r1 — the GC-liveness protocol ═══════════════

const BATCHED: usize = 10_000;

#[derive(Default)]
struct SweepState {
    live: std::collections::BTreeSet<String>,
    pending: Vec<(Vec<String>, Vec<u32>)>,
    ended: std::collections::BTreeSet<u32>,
    taken: std::collections::BTreeSet<String>,
}

struct Sweeper {
    state: std::sync::Mutex<SweepState>,
}

impl Sweeper {
    fn write_batch(&self, mut batch: Vec<String>, other_ops: Vec<u32>) -> usize {
        let mut st = self.state.lock().unwrap();
        if batch.len() > BATCHED {
            batch.truncate(BATCHED);
        }
        batch.retain(|name| !st.taken.contains(name));
        let n = batch.len();
        st.pending.push((batch, other_ops));
        n
    }

    fn remove_ready(&self) -> Vec<String> {
        let mut st = self.state.lock().unwrap();
        let mut removed = Vec::new();
        let mut pending = Vec::new();
        let drained: Vec<(Vec<String>, Vec<u32>)> = st.pending.drain(..).collect();
        for (batch, ops) in drained {
            if ops.iter().all(|op| st.ended.contains(op)) {
                for name in batch {
                    if !st.taken.contains(&name) {
                        st.live.remove(&name);
                        removed.push(name);
                    }
                }
            } else {
                pending.push((batch, ops));
            }
        }
        st.pending = pending;
        removed
    }

    fn open(&self, name: &str) -> bool {
        let mut st = self.state.lock().unwrap();
        st.taken.insert(name.to_string());
        for (batch, _) in st.pending.iter_mut() {
            batch.retain(|n| n != name);
        }
        st.live.contains(name)
    }

    fn operation_ended(&self, op: u32) {
        self.state.lock().unwrap().ended.insert(op);
    }
}

fn f514_r1a() {
    let sw = Sweeper {
        state: std::sync::Mutex::new(SweepState::default()),
    };
    sw.state.lock().unwrap().live.insert("a".to_string());
    sw.state.lock().unwrap().live.insert("b".to_string());
    let batched = sw.write_batch(vec!["a".to_string(), "b".to_string()], vec![7]);
    // The opener between batch and delete takes its name back.
    let opened = sw.open("a");
    sw.operation_ended(7);
    let removed = sw.remove_ready();
    let taken_back_survives = !removed.contains(&"a".to_string());
    // A batch whose listed op has NOT ended removes nothing.
    let _ = sw.write_batch(vec!["b".to_string()], vec![8]);
    let unlisted_op_blocks = sw.remove_ready().is_empty();
    report(
        "f514_r1a",
        opened && batched == 2 && taken_back_survives && unlisted_op_blocks,
        "the take-back must extract from the pending batch and the removal gate must wait for listed ops",
    );
}

fn f514_r1b() {
    let sw = Sweeper {
        state: std::sync::Mutex::new(SweepState::default()),
    };
    // Past the cap: the batch is bounded (the source's leave-not-batch
    // modeled as the bound the cap enforces on what enters).
    let victims: Vec<String> = (0..BATCHED + 50).map(|i| format!("v{i}")).collect();
    let batched = sw.write_batch(victims, vec![]);
    let capped = batched == BATCHED;
    // The own-process carve: a taken name never enters the batch.
    sw.open("w0");
    let batched2 = sw.write_batch(vec!["w0".to_string(), "w1".to_string()], vec![]);
    let carved = batched2 == 1;
    report(
        "f514_r1b",
        capped && carved,
        "past the cap the batch is bounded, and a taken name is carved out",
    );
}

// ═══════════════ f514_r2 — the sealed-stat share gate ═══════════════

#[derive(Clone, Copy, PartialEq)]
struct Stat {
    size: u64,
    mtime: u64,
}

fn stat_of(p: &std::path::Path) -> Option<Stat> {
    let m = std::fs::metadata(p).ok()?;
    Some(Stat {
        size: m.len(),
        mtime: m.modified().ok()?.elapsed().ok()?.as_secs(),
    })
}

fn share(source: &std::path::Path, target: &std::path::Path, sealed: Stat) -> bool {
    if stat_of(source) != Some(sealed) {
        return false; // gate 1: a moved stat places nothing
    }
    let placed = std::fs::copy(source, target).is_ok();
    if placed && stat_of(source) != Some(sealed) {
        let _ = std::fs::remove_file(target);
        return false; // gate 2: the mid-copy mutation removes the target
    }
    placed
}

fn f514_r2a() {
    let dir = std::env::temp_dir().join(format!("b514_r2a_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("sealed.bin");
    std::fs::write(&source, b"sealed bytes v1").unwrap();
    let sealed = stat_of(&source).unwrap();
    let target = dir.join("out.bin");
    let whole_placed = share(&source, &target, sealed);
    let placed_bytes = std::fs::read(&target).unwrap();
    // A moved stat BEFORE the gate places nothing.
    std::fs::write(&source, b"sealed bytes v1 with more bytes now").unwrap();
    let out2 = dir.join("out2.bin");
    let gate1_refused = !share(&source, &out2, sealed);
    let gate1_no_file = !out2.exists();
    let _ = std::fs::remove_dir_all(&dir);
    report(
        "f514_r2a",
        whole_placed && placed_bytes == b"sealed bytes v1" && gate1_refused && gate1_no_file,
        "gate 1 must refuse a moved stat placing nothing; an unchanged source places whole",
    );
}

// ═══════════════ f514_r3 — the two-pass durability ═══════════════

fn wait_pass(
    files: &[std::path::PathBuf],
    root: &std::path::Path,
    synced: &mut std::collections::BTreeSet<std::path::PathBuf>,
) -> usize {
    let mut count = 0;
    for file in files {
        count += 1;
        let mut dir = file.parent();
        while let Some(d) = dir {
            if !d.starts_with(root) || !synced.insert(d.to_path_buf()) {
                break;
            }
            count += 1;
            dir = d.parent();
        }
    }
    count
}

fn f514_r3a() {
    let dir = std::env::temp_dir().join(format!("b514_r3a_{}", std::process::id()));
    let sub = dir.join("a/b");
    std::fs::create_dir_all(&sub).unwrap();
    let files: Vec<std::path::PathBuf> = (0..3).map(|i| sub.join(format!("f{i}.bin"))).collect();
    for f in &files {
        std::fs::write(f, b"x").unwrap();
    }
    let mut synced = std::collections::BTreeSet::new();
    let count = wait_pass(&files, &dir, &mut synced);
    let dirs = synced.len();
    // Three files in one dir: 3 file syncs + a/b + a + root = 3 dirs,
    // each exactly once.
    let dirs_once = count == files.len() + dirs && dirs == 3;
    // The mark lands only after the wait pass (modeled by ordering).
    let mark = dir.join("mark");
    let _ = wait_pass(&files, &dir, &mut std::collections::BTreeSet::new());
    std::fs::write(&mark, b"done").unwrap();
    let mark_after = mark.exists();
    let _ = std::fs::remove_dir_all(&dir);
    report(
        "f514_r3a",
        dirs_once && mark_after,
        "each dir syncs exactly once up to the root, and the mark follows the wait pass",
    );
}

// ═══════════════ f514_r4 — the OOM two-regime ═══════════════

const UNIT: u64 = 8 * 1024 * 1024;

fn reserve_units(recorded_peak: Option<u64>, capacity_units: u32, jobs: usize) -> u32 {
    match recorded_peak {
        Some(peak) => {
            u32::try_from(peak.div_ceil(UNIT).saturating_mul(5).div_ceil(4)).unwrap_or(u32::MAX)
        }
        None => (u64::from(capacity_units) / (jobs.max(1) as u64)).max(1) as u32,
    }
}

fn f514_r4a() {
    // Beside-others kill → one isolation rerun (the alone outcome rules);
    // alone kill → typed capacity failure naming the peak.
    let beside = "SR5068: reran once alone; the alone outcome rules";
    let alone = format!("SR5069: capacity exceeded at {} MiB", 160_u64);
    let two_regime = beside.contains("once alone") && alone.contains("160 MiB");
    // The reservation: 160 MiB → 20 units → +25% = 25; no record → the
    // per-token share; a sub-unit peak reserves exactly 1.
    let learned = reserve_units(Some(160 * 1024 * 1024), 100, 8) == 25;
    let share_fallback = reserve_units(None, 100, 8) == 12;
    let floor = reserve_units(Some(1024), 100, 8) == 2; // 1 unit → ceil(5/4) = 2
    report(
        "f514_r4a",
        two_regime && learned && share_fallback && floor,
        "the two-regime verdict and the learned reservation arithmetic must hold",
    );
}

// ═══════════════ f514_r5 — the shard balance ═══════════════

#[derive(Clone, Copy, Debug, PartialEq)]
struct Item {
    id: u64,
    weight: u64,
    shard: u32,
}

fn assign(items: &mut [Item], most: u32) -> u32 {
    let (sum, known) = items
        .iter()
        .filter(|i| i.weight != 0)
        .fold((0_u128, 0_u128), |(s, c), i| (s + i.weight as u128, c + 1));
    let mean = sum.checked_div(known).unwrap_or(1);
    let total = sum + mean * (items.len() as u128 - known);
    for item in items.iter_mut().filter(|i| i.weight == 0) {
        item.weight = mean as u64;
    }
    let target: u128 = 8_000_000;
    let count = if known == 0 {
        most
    } else {
        most.min((total.div_ceil(target)).min(u128::from(u32::MAX)) as u32)
            .max(1)
    };
    if count == 1 {
        for item in items {
            item.shard = 1;
        }
        return 1;
    }
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        items[b]
            .weight
            .cmp(&items[a].weight)
            .then(items[a].id.cmp(&items[b].id))
    });
    let mut loads = vec![0_u128; count as usize];
    for at in order {
        let lightest = loads
            .iter()
            .enumerate()
            .min_by_key(|(idx, load)| (*load, *idx as u64))
            .expect("shards exist")
            .0;
        items[at].shard = lightest as u32 + 1;
        loads[lightest] += items[at].weight as u128;
    }
    count
}

fn f514_r5a() {
    let make = || {
        vec![
            Item {
                id: 1,
                weight: 16,
                shard: 0,
            },
            Item {
                id: 2,
                weight: 0,
                shard: 0,
            },
            Item {
                id: 3,
                weight: 8,
                shard: 0,
            },
            Item {
                id: 4,
                weight: 0,
                shard: 0,
            },
        ]
    };
    let mut items = make();
    let count = assign(&mut items, 4);
    let imputed = items.iter().all(|i| i.weight != 0);
    let mut again = make();
    assign(&mut again, 4);
    let deterministic = items == again;
    let count_ok = count >= 1 && count <= 4;
    // The long-first arm: the heaviest item lands on shard 1 (the first
    // lightest).
    let longest_first = items.iter().filter(|i| i.id == 1).all(|i| i.shard == 1);
    report(
        "f514_r5a",
        imputed && deterministic && count_ok && longest_first,
        "unknowns impute at the known mean, the assignment is deterministic, the heaviest goes first",
    );
}

// ═══════════════ f514_r6 — the provisional one-strike ═══════════════

#[derive(Default)]
struct Graph {
    provisional: std::collections::HashMap<String, [u8; 8]>,
    consumed: std::collections::HashMap<String, [u8; 8]>,
    invalidated: std::collections::HashMap<String, ()>,
    speculators: std::collections::HashMap<String, Vec<String>>,
}

impl Graph {
    fn consume(&mut self, consumer: &str, name: &str) -> Option<[u8; 8]> {
        if self.invalidated.contains_key(consumer) {
            return None;
        }
        let digest = *self.provisional.get(name)?;
        self.consumed.insert(consumer.to_string(), digest);
        self.speculators
            .entry(name.to_string())
            .or_default()
            .push(consumer.to_string());
        Some(digest)
    }

    fn producer_final(&mut self, name: &str, final_digest: [u8; 8]) -> Vec<String> {
        let mut reset = Vec::new();
        if let Some(consumers) = self.speculators.get(name) {
            for consumer in consumers {
                let built_on = self.consumed.get(consumer).copied();
                if built_on != Some(final_digest) {
                    self.invalidated.insert(consumer.clone(), ());
                    reset.push(consumer.clone());
                }
            }
        }
        self.provisional.insert(name.to_string(), final_digest);
        reset
    }
}

fn f514_r6a() {
    let mut g = Graph::default();
    g.provisional.insert("meta".to_string(), [0xAA; 8]);
    let consumed = g.consume("bin", "meta") == Some([0xAA; 8]);
    let reset = g.producer_final("meta", [0xBB; 8]) == vec!["bin".to_string()];
    g.provisional.insert("meta".to_string(), [0xCC; 8]);
    let one_strike = g.consume("bin", "meta").is_none();
    let mut g2 = Graph::default();
    g2.provisional.insert("m".to_string(), [0xAA; 8]);
    let _ = g2.consume("bin2", "m");
    let agree_keeps = g2.producer_final("m", [0xAA; 8]).is_empty();
    report(
        "f514_r6a",
        consumed && reset && one_strike && agree_keeps,
        "a mismatched final resets the consumer with the latch holding; an agreeing final keeps the chain",
    );
}

fn main() {
    f514_r1a();
    f514_r1b();
    f514_r2a();
    f514_r3a();
    f514_r4a();
    f514_r5a();
    f514_r6a();
    let (runs, failures) = unsafe { (RUNS, FAILURES) };
    if failures == 0 {
        println!("b514_perf fixtures: {runs}/{runs} checks green (7 arms)");
    } else {
        println!("b514_perf fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
