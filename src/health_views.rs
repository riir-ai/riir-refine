//! The fixer/trainer lane health views (the `fixer` / `trainer` verbs).
//!
//! Two READ-ONLY local views over state the product already writes — no new
//! writes, no new network surface (the one network line reuses the points
//! aggregate read the `info` verb already makes). The verbs answer "is my
//! fixer/trainer working, and what has it done?" without opening `--info`
//! (the `kat_service` posture) or digging through `.refine/`.
//!
//! Sources, one line each:
//! - fixer: the blueprint campaign history (`blueprint_history.jsonl`, the
//!   always-on append lane — posture + findings + outcomes per `--fix` run)
//! - trainer: the self-evolve store (`.refine/trajectories.kv`, the memory
//!   half) + the corpus-lease cache (`.refine/corpus-lease`, the trained
//!   corpus epoch) + the learning posture (the build's oracle feature)
//! - both: build stamp, compiled corpus counts (the pins manifest — the ONE
//!   source of truth, never hand-typed), the settings/offline posture.
//!
//! Gating: every build renders the local halves (they read files the default
//! build writes); the network aggregate is `points`-gated (the release set
//! carries it; a slim build prints the pointer instead). Offline (`cargo
//! refine offline`) degrades the network line loudly, never blocks the
//! local halves.

use std::path::Path;

/// The compiled corpus counts, from the committed pins manifest (the ONE
/// source of truth — the same file `scripts/pins_manifest.py` derives).
/// Domains absent from the manifest are compiled-out at this manifest's
/// generation and print as `-`.
#[must_use]
pub fn corpus_counts_line() -> String {
    #[derive(serde::Deserialize)]
    struct Manifest {
        #[serde(default)]
        clippy_lints: Option<DomainCount>,
        #[serde(default)]
        rust_perf: Option<PerfCount>,
        #[serde(default)]
        kernel_opt: Option<DomainCount>,
        #[serde(default)]
        sec: Option<DomainCount>,
        #[serde(default)]
        docker_rules: Option<u64>,
        #[serde(default)]
        dist_rules: Option<u64>,
        #[serde(default)]
        shader_perf_rules: Option<u64>,
        #[serde(default)]
        ane_rules: Option<u64>,
    }
    #[derive(serde::Deserialize)]
    struct DomainCount {
        rules: u64,
    }
    #[derive(serde::Deserialize)]
    struct PerfCount {
        rules: u64,
        #[serde(default)]
        benchable: Option<u64>,
    }
    let Some(text) = pins_manifest_text() else {
        return "corpus: (manifest not embedded in this build)".to_string();
    };
    let Ok(m) = serde_json::from_str::<Manifest>(text) else {
        return "corpus: (manifest unreadable — report a bug)".to_string();
    };
    let fmt = |v: Option<u64>| v.map_or_else(|| "-".to_string(), |n| n.to_string());
    format!(
        "corpus: clippy {} · perf {} ({} benchable) · kernel {} · sec {} · docker {} · dist {} · shader {} · ane {}",
        fmt(m.clippy_lints.map(|d| d.rules)),
        fmt(m.rust_perf.as_ref().map(|d| d.rules)),
        fmt(m.rust_perf.as_ref().and_then(|d| d.benchable)),
        fmt(m.kernel_opt.map(|d| d.rules)),
        fmt(m.sec.map(|d| d.rules)),
        fmt(m.docker_rules),
        fmt(m.dist_rules),
        fmt(m.shader_perf_rules),
        fmt(m.ane_rules),
    )
}

/// The manifest rides the binary when the embed feature set includes it;
/// the include is unconditional in source — a slim build still carries the
/// bytes (it is a few KiB and the corpus line is then still honest).
#[must_use]
fn pins_manifest_text() -> Option<&'static str> {
    const MANIFEST: &str = include_str!("../.benchmarks/pins_manifest.json");
    if MANIFEST.trim().is_empty() {
        None
    } else {
        Some(MANIFEST)
    }
}

/// One fix campaign's roll-up for the history lines.
pub struct CampaignSummary {
    pub ts_unix: u64,
    pub findings_total: usize,
    pub kept_edits: usize,
    pub reverted: usize,
    pub verify_ran: bool,
    /// Citations in the compiled clippy fix set (the fix-rate denominator).
    pub fixable_clippy: usize,
}

/// Load the blueprint campaign history (newest last) and summarize the
/// fleet: total campaigns, lifetime outcomes, and the last campaign's row.
/// Missing file = an empty history (an honest zero, never an error).
/// Returns the lifetime sums INCLUDING the per-campaign fixable-citation
/// denominator (the compiled clippy fix set — the honest fix-rate axis;
/// suggest-only domains are citations, not fixable failures).
#[must_use]
pub fn fixer_history(root: &Path) -> (usize, usize, usize, usize, Option<CampaignSummary>) {
    let path = root.join(".refine").join("blueprint_history.jsonl");
    let (rows, bad) = crate::blueprint::load_rows(&path);
    let campaigns = rows.len() + bad;
    let mut kept = 0usize;
    let mut reverted = 0usize;
    let mut findings = 0usize;
    let mut last = None;
    for r in &rows {
        kept += r.outcomes.kept_edits;
        reverted += r.outcomes.reverted;
        findings += r.findings.total;
        last = Some(r);
    }
    let summary = last.map(|r| CampaignSummary {
        ts_unix: r.ts,
        findings_total: r.findings.total,
        kept_edits: r.outcomes.kept_edits,
        reverted: r.outcomes.reverted,
        verify_ran: r.outcomes.verify_ran,
        fixable_clippy: r.findings.fixable_clippy,
    });
    (campaigns, findings, kept, reverted, summary)
}

/// The lifetime fix-rate arithmetic over the history file: kept edits vs
/// the compiled clippy fix-set citations (the run's own "~N% fixable"
/// denominator). `None` when the denominator is zero (no campaigns or an
/// all-suggest-only history) — never a fake 0%.
#[must_use]
pub fn fixer_rate(root: &Path) -> Option<(usize, usize, u64, u64)> {
    let path = root.join(".refine").join("blueprint_history.jsonl");
    let (rows, _bad) = crate::blueprint::load_rows(&path);
    let kept: usize = rows.iter().map(|r| r.outcomes.kept_edits).sum();
    let fixable: usize = rows.iter().map(|r| r.findings.fixable_clippy).sum();
    if fixable == 0 {
        return None;
    }
    let rate = (kept as u64) * 100 / fixable as u64;
    let unfixed = 100u64.saturating_sub(rate);
    Some((kept, fixable, rate, unfixed))
}

/// The trainer's memory-half facts, read WITHOUT opening the encrypted
/// store (an opened WAL can contend with a concurrent refine run; the
/// sizes answer the health question). Missing store = the honest zero.
pub struct TrainerMemory {
    pub store_exists: bool,
    pub wal_bytes: u64,
    pub segment_count: usize,
    pub oldest_seg: Option<String>,
    pub newest_seg: Option<String>,
}

#[must_use]
pub fn trainer_memory(root: &Path) -> TrainerMemory {
    let dir = root.join(".refine").join("trajectories.kv");
    if !dir.is_dir() {
        return TrainerMemory {
            store_exists: false,
            wal_bytes: 0,
            segment_count: 0,
            oldest_seg: None,
            newest_seg: None,
        };
    }
    let mut wal_bytes = 0u64;
    let mut segs: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            match e.file_type() {
                Ok(t) if t.is_dir() => {
                    // seg/ + wal/ subdirs: count segments inside `seg`.
                    if name == "seg" {
                        if let Ok(srd) = std::fs::read_dir(e.path()) {
                            for s in srd.flatten() {
                                segs.push(s.file_name().to_string_lossy().to_string());
                            }
                        }
                    } else if name == "wal.log" {
                        wal_bytes = e.metadata().map_or(0, |m| m.len());
                    }
                }
                Ok(t) if t.is_file() && name == "wal.log" => {
                    wal_bytes = e.metadata().map_or(0, |m| m.len());
                }
                _ => {}
            }
        }
    }
    segs.sort();
    let segment_count = segs.len();
    let oldest_seg = segs.first().cloned();
    let newest_seg = segs.last().cloned();
    TrainerMemory {
        store_exists: true,
        wal_bytes,
        segment_count,
        oldest_seg,
        newest_seg,
    }
}

/// The corpus-lease store this machine has cached (the trainer's OUTPUT —
/// the trained rules the network ships each epoch). Offline-safe, read-only.
/// Gated to the feature sets that carry the lease client; the slim posture
/// prints the honest zero.
/// The trainer's OUTPUT — the leased corpus this machine has installed.
/// `epochs_installed` counts the manifests on disk (how many training
/// upgrades this machine took); `shape_line` is the current epoch's rule
/// census (the same line `update` prints). Both read-only, offline-safe.
pub struct TrainerCorpus {
    pub epoch: Option<u64>,
    pub shape_line: Option<String>,
    pub epochs_installed: usize,
    pub oldest_epoch: Option<u64>,
    pub newest_epoch: Option<u64>,
}

/// The lease-host URL at this build's posture — the ONE resolver for the
/// health views (both call sites). `points` owns the points-plane env
/// override + the tuna default; a kat_service-only build has no points
/// module, so it rides the kat lease plane's own resolver (the same
/// `RIIR_REFINE_KAT_SERVICE_URL` > config > mainnet ladder every other kat
/// lane uses). The two defaults point at the same fleet; the env override
/// stays plane-specific by design.
#[cfg(any(feature = "kat_service", feature = "points"))]
#[must_use]
fn lease_url_at_posture() -> String {
    #[cfg(feature = "points")]
    {
        crate::points_lease::resolved_lease_url()
    }
    #[cfg(not(feature = "points"))]
    {
        crate::kat_lease_client::service_url_for_command()
    }
}

#[cfg(any(feature = "kat_service", feature = "points"))]
#[must_use]
pub fn trainer_corpus(root: &Path) -> TrainerCorpus {
    let url = lease_url_at_posture();
    let store = crate::kat_lease_client::LeaseStore::open_net(root, &url);
    let mut epochs: Vec<u64> = Vec::new();
    let man = store.dir().join("man");
    if let Ok(rd) = std::fs::read_dir(&man) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(stem) = name.strip_suffix(".bin") {
                if let Ok(n) = stem.parse::<u64>() {
                    epochs.push(n);
                }
            }
        }
    }
    epochs.sort_unstable();
    let epoch = store.current_epoch();
    let shape = store
        .current()
        .and_then(|_| crate::kat_lease_client::overlay_from_epoch(&store, None))
        .and_then(|(_, overlay)| crate::kat_lease_client::corpus_shape_line(&overlay));
    TrainerCorpus {
        epoch,
        shape_line: shape,
        epochs_installed: epochs.len(),
        oldest_epoch: epochs.first().copied(),
        newest_epoch: epochs.last().copied(),
    }
}

/// The slim posture: no lease surface.
#[cfg(not(any(feature = "kat_service", feature = "points")))]
#[must_use]
pub fn trainer_corpus(_root: &Path) -> TrainerCorpus {
    TrainerCorpus {
        epoch: None,
        shape_line: None,
        epochs_installed: 0,
        oldest_epoch: None,
        newest_epoch: None,
    }
}

/// The learning half's posture: TRUE when the binary carries the
/// `clippy_verify` oracle (the EMA learning half can certify), FALSE when it
/// is the designed memory-only posture.
#[must_use]
pub fn learning_enabled() -> bool {
    crate::build_stamp::has("clippy_verify")
}

/// The fixer view's inputs (a struct, not a 9-arg renderer — the renderer
/// stays a pure formatter).
pub struct FixerView<'a> {
    pub version_lines: &'a [String],
    pub corpus_line: &'a str,
    pub campaigns: usize,
    pub findings: usize,
    pub kept: usize,
    pub reverted: usize,
    pub last: Option<&'a CampaignSummary>,
    pub misses: usize,
    pub network_line: Option<&'a str>,
    /// Lifetime (kept, fixable, rate%, unfixed%) over the clippy fix-set
    /// axis; `None` = no measurable denominator yet.
    pub rate: Option<(usize, usize, u64, u64)>,
}

/// Render the fixer view. `network_line` is the points aggregate (or the
/// offline/pointer line) — the caller owns the network I/O.
#[must_use]
pub fn render_fixer(view: &FixerView<'_>) -> String {
    use std::fmt::Write as _;
    let FixerView {
        version_lines,
        corpus_line,
        campaigns,
        findings,
        kept,
        reverted,
        last,
        misses,
        network_line,
        rate,
    } = view;
    let mut out = String::new();
    let _ = writeln!(out, "fixer lane — the local heal surface");
    for l in *version_lines {
        let _ = writeln!(out, "  {l}");
    }
    let _ = writeln!(out, "  {corpus_line}");
    let _ = writeln!(
        out,
        "  posture: fix_verify {} · self_evolve {} · offline {}",
        crate::build_stamp::has("fix_verify"),
        crate::build_stamp::has("self_evolve"),
        crate::offline::offline(),
    );
    let _ = writeln!(
        out,
        "  history: {campaigns} fix campaign(s) · {findings} finding(s) cited · {kept} edit(s) kept · {reverted} reverted"
    );
    match rate {
        Some((k, f, pct, unfixed)) => {
            let _ = writeln!(
                out,
                "  fix rate: {} landed ({}/{}) · {}",
                crate::kat_footer::colorize(&["32;1"], &format!("{pct}%")),
                crate::kat_footer::colorize(&["36"], &k.to_string()),
                crate::kat_footer::colorize(&["36"], &f.to_string()),
                crate::kat_footer::colorize(&["2"], &format!("~{unfixed}% unfixed")),
            );
        }
        None => {
            let _ = writeln!(
                out,
                "  fix rate: (no fix-set citations recorded yet — the denominator is the compiled clippy fix set)"
            );
        }
    }
    if let Some(l) = last {
        let verify = if l.verify_ran {
            "verify ran"
        } else {
            "no verify (not a fix_verify build or --no-verify)"
        };
        let rate_note = if l.fixable_clippy > 0 {
            format!(
                ", {p}% of its fix-set citations",
                p = (l.kept_edits as u64) * 100 / l.fixable_clippy as u64
            )
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "  last: {} findings, kept {}, reverted {}{rate_note} ({verify})",
            l.findings_total, l.kept_edits, l.reverted
        );
    } else {
        let _ = writeln!(
            out,
            "  last: (no campaign yet — run `cargo refine fix` on a repo)"
        );
    }
    let _ = writeln!(
        out,
        "  misses: {misses} queued authoring row(s) in .refine/misses/ (the corpus-gap evidence)"
    );
    match network_line {
        Some(line) => {
            let _ = writeln!(out, "network: {line}");
        }
        None => {
            let _ = writeln!(
                out,
                "network: (this build has no points surface — rank/info live in the shipped set)"
            );
        }
    }
    out
}

/// Human bytes (the largest unit that keeps one decimal point honest).
#[must_use]
pub fn hum_bytes(b: u64) -> String {
    const UNITS: [(u64, &str); 4] = [
        (1, "B"),
        (1 << 10, "KiB"),
        (1 << 20, "MiB"),
        (1 << 30, "GiB"),
    ];
    let mut idx = 0usize;
    while idx + 1 < UNITS.len() && b >= UNITS[idx + 1].0 {
        idx += 1;
    }
    let (div, unit) = UNITS[idx];
    if div == 1 {
        format!("{b} {unit}")
    } else {
        // Display only — sizes far below 2^52; the lint's precision loss is
        // unobservable at KiB+ one-decimal rendering.
        #[allow(clippy::cast_precision_loss)]
        let b_f = b as f64;
        #[allow(clippy::cast_precision_loss)]
        let div_f = div as f64;
        format!("{:.1} {unit}", b_f / div_f)
    }
}

/// Render the trainer view. The opt-out is the env law only
/// (`RIIR_REFINE_SELF_EVOLVE=0`) — the settings.toml family owns the
/// auto-check flags, not this lane. `corpus` is the trainer's OUTPUT — the
/// leased corpus this machine installs each epoch (the network trainer's
/// training landing as new rules the fixer cites).
#[must_use]
pub fn render_trainer(
    learning: bool,
    memory: &TrainerMemory,
    corpus: &TrainerCorpus,
    env_optout: bool,
) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let _ = writeln!(out, "trainer lane — self-evolve health");
    let _ = writeln!(
        out,
        "  learning half: {}",
        if learning {
            "ENABLED (clippy_verify oracle compiled — fixes certify and the EMA learns)"
        } else {
            "memory-only (learning disabled: built without the clippy_verify oracle) — the DESIGNED shipped posture"
        }
    );
    let _ = writeln!(
        out,
        "  memory half: {}",
        if memory.store_exists {
            format!(
                "live — wal {}, {} segment(s){}{}",
                hum_bytes(memory.wal_bytes),
                memory.segment_count,
                memory
                    .oldest_seg
                    .as_ref()
                    .map_or(String::new(), |s| format!(", oldest {s}")),
                memory
                    .newest_seg
                    .as_ref()
                    .map_or(String::new(), |s| format!(", newest {s}")),
            )
        } else {
            "empty — no store yet; the first `cargo refine fix` creates it".to_string()
        }
    );
    let optout = env_optout;
    let _ = writeln!(
        out,
        "  opt-out: {}",
        if optout {
            "SELF-EVOLVE OFF (env or settings) — fixes still apply, nothing records"
        } else {
            "recording on (RIIR_REFINE_SELF_EVOLVE unset/on, settings off not set)"
        }
    );
    // The trainer's output: the leased corpus. THIS is how the trainer gets
    // measurably smarter — every epoch, the network's distilled rules land here.
    match corpus.epoch {
        Some(e) => {
            let _ = writeln!(out, "  corpus (the trainer's output): epoch {e}");
            if let Some(shape) = &corpus.shape_line {
                let _ = writeln!(out, "    {shape}");
            }
            let range = match (corpus.oldest_epoch, corpus.newest_epoch) {
                (Some(o), Some(n)) if n > o => format!(
                    "    upgrades {o}→{n} ({} installed) — each epoch is a training round\n",
                    corpus.epochs_installed
                ),
                _ => format!("    {} epoch(s) installed\n", corpus.epochs_installed),
            };
            let _ = write!(out, "{range}");
        }
        None => {
            let _ = writeln!(
                out,
                "  corpus: no lease cache yet — run `cargo refine update` to install the leased corpus"
            );
        }
    }
    let _ = writeln!(
        out,
        "  loop: unfixed → .refine/misses/ → distilled rules → the next epoch → the fixer cites them"
    );
    out
}

/// The corpus growth the lease store can answer locally: current epoch's
/// rule total + the delta vs the PREVIOUS installed epoch (by epoch
/// number, not list order). `previous_cached = false` renders the honest
/// "previous epoch not cached" line (never a fake +0) — the verdict's law.
pub struct CorpusGrowth {
    pub epoch: Option<u64>,
    pub rules: Option<usize>,
    pub shape_line: Option<String>,
    pub delta: Option<isize>,
    pub previous_cached: bool,
    pub epochs_installed: usize,
}

#[cfg(any(feature = "kat_service", feature = "points"))]
#[must_use]
pub fn corpus_growth(root: &Path) -> CorpusGrowth {
    let url = lease_url_at_posture();
    let store = crate::kat_lease_client::LeaseStore::open_net(root, &url);
    let epoch = store.current_epoch();
    let (rules, shape, delta, prev_cached) = match epoch {
        Some(e) => {
            let overlay = crate::kat_lease_client::overlay_from_epoch(&store, None);
            let shape = overlay
                .as_ref()
                .and_then(|(_, o)| crate::kat_lease_client::corpus_shape_line(o));
            let total = overlay.map_or(0, |(_, o)| o.iter().map(|(_, v)| v.len()).sum::<usize>());
            let prev = e
                .checked_sub(1)
                .and_then(|p| crate::kat_lease_client::overlay_from_epoch(&store, Some(p)));
            match prev {
                Some((_, po)) => {
                    let ptotal = po.iter().map(|(_, v)| v.len()).sum::<usize>();
                    (
                        Some(total),
                        shape,
                        Some(total.cast_signed() - ptotal.cast_signed()),
                        true,
                    )
                }
                None => (Some(total), shape, None, false),
            }
        }
        None => (None, None, None, false),
    };
    let mut epochs = 0usize;
    let man = store.dir().join("man");
    if let Ok(rd) = std::fs::read_dir(&man) {
        epochs = rd.flatten().count();
    }
    CorpusGrowth {
        epoch,
        rules,
        shape_line: shape,
        delta,
        previous_cached: prev_cached,
        epochs_installed: epochs,
    }
}

#[cfg(not(any(feature = "kat_service", feature = "points")))]
#[must_use]
pub fn corpus_growth(_root: &Path) -> CorpusGrowth {
    CorpusGrowth {
        epoch: None,
        rules: None,
        shape_line: None,
        delta: None,
        previous_cached: false,
        epochs_installed: 0,
    }
}

/// The `stats` trainer block's tail: the fleet's trained share (dapps
/// `/points/coverage`, counts only — `None` = no points surface or
/// offline: named, never a fake number) and the accuracy precondition
/// (the trainer-quorum resolve tally exists only once gen-2 settlement
/// pays — dapps issue 151 T4).
fn render_trained_tail(out: &mut String, coverage_line: Option<&str>) {
    use std::fmt::Write as _;
    let coverage = coverage_line
        .unwrap_or("trained share: coverage feed unreachable (offline or no points surface)");
    let _ = writeln!(out, "  {}", crate::kat_footer::colorize(&["2"], coverage));
    let _ = writeln!(
        out,
        "  {}",
        crate::kat_footer::colorize(&["2"], "accuracy: pending the trainer quorum (dapps #151)")
    );
}

/// Render the `stats` panel — the standing aggregate the owner asked for
/// (2026-11-06): the fixer's success rate (this machine's campaign ledger,
/// scope + sample size named), the trainer's output, the corpus growth,
/// and the network aggregate. Every line states its precondition when its
/// data is absent — no fake numbers, ever (the verdict's law).
#[must_use]
pub fn render_stats(
    root: &Path,
    network_line: Option<&str>,
    coverage_line: Option<&str>,
) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let _ = writeln!(out, "self-evolve loop — fixer · trainer · corpus · network");

    // 🛠️ the fixer's success rate (kept / fixable-citations, THIS machine,
    // scope + sample named per the verdict).
    let (campaigns, _findings, _kept, _reverted, _last) = fixer_history(root);
    match fixer_rate(root) {
        Some((k, f, pct, _unfixed)) => {
            let _ = writeln!(
                out,
                "🛠️  {} fixer success ({}/{}) — {}",
                crate::kat_footer::colorize(&["32;1"], &format!("{pct}%")),
                crate::kat_footer::colorize(&["36"], &k.to_string()),
                crate::kat_footer::colorize(&["36"], &f.to_string()),
                crate::kat_footer::colorize(
                    &["2"],
                    &format!("this machine, {campaigns} campaign(s)")
                ),
            );
        }
        None if campaigns > 0 => {
            let _ = writeln!(
                out,
                "\u{1f6e0}\u{fe0f} fixer success rate: (no fix-set citations recorded in {campaigns} campaign(s) — the denominator is the compiled clippy fix set)"
            );
        }
        None => {
            let _ = writeln!(
                out,
                "\u{1f6e0}\u{fe0f} fixer success rate: (no campaigns yet — run `cargo refine fix` on a repo)"
            );
        }
    }

    // 🔬 the trainer: the leased corpus = its output so far. SHORT lines
    // (the owner's 2026-11-06 UX call: the one-liner was too long).
    let growth = corpus_growth(root);
    match growth.epoch {
        Some(e) => {
            let _ = writeln!(
                out,
                "🔬 {} · {} epoch{} · {}",
                crate::kat_footer::colorize(
                    &["36"],
                    &format!("{} rules", growth.rules.unwrap_or(0))
                ),
                crate::kat_footer::colorize(&["36"], &growth.epochs_installed.to_string()),
                if growth.epochs_installed == 1 {
                    ""
                } else {
                    "s"
                },
                crate::kat_footer::colorize(&["2"], &format!("epoch {e}")),
            );
            if let Some(d) = growth.delta {
                let (word, code) = if d > 0 { ("+", "32") } else { ("", "33") };
                let _ = writeln!(
                    out,
                    "  {} {}",
                    crate::kat_footer::colorize(&[code], &format!("{word}{d}")),
                    crate::kat_footer::colorize(&["2"], "vs prev epoch"),
                );
            } else if !growth.previous_cached {
                let _ = writeln!(
                    out,
                    "  {}",
                    crate::kat_footer::colorize(&["2"], "prev epoch not cached — no delta")
                );
            }
            render_trained_tail(&mut out, coverage_line);
        }
        None => {
            let _ = writeln!(
                out,
                "🔬 (no lease cache yet — run `cargo refine update` to install the trained corpus)"
            );
        }
    }

    render_corpus_growth(&growth, &mut out);

    // 📡 network aggregate (points) or its honest pointer.
    match network_line {
        Some(line) => {
            let _ = writeln!(out, "📡 {line}");
        }
        None => {
            let _ = writeln!(
                out,
                "📡 (no points surface — rank/info live in the shipped set)"
            );
        }
    }
    out
}

/// The 📚 corpus block — a cargo-tree-style subtree: one `├──` child per
/// manifest-numbered domain (emoji + colored count + a braille bar of its
/// share of the compiled corpus), the unnumbered tail as `└──`, and the
/// leased-growth delta under the tree.
fn render_corpus_growth(growth: &CorpusGrowth, out: &mut String) {
    use std::fmt::Write as _;
    writeln!(out, "📚 corpus").ok();
    let bar_w = 10usize;
    let rows = corpus_rows();
    let branch = |last: bool| crate::kat_footer::colorize(&["2"], if last { "└──" } else { "├──" });
    let last = rows.len();
    for (idx, row) in rows.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let share = if row.total > 0 {
            row.rules as f64 / row.total as f64
        } else {
            0.0
        };
        writeln!(
            out,
            "  {} {} {} {}",
            branch(idx + 1 == last),
            row.emoji,
            crate::kat_footer::colorize(&["36"], &format!("{:>4} {}", row.rules, row.label)),
            crate::kat_footer::braille_bar(share, bar_w, crate::kat_footer::color_enabled()),
        )
        .ok();
    }
    writeln!(
        out,
        "  {}",
        crate::kat_footer::colorize(
            &["2"],
            "also compiled: rustc_errors (oracle-driven, uncounted)"
        )
    )
    .ok();
    if let Some(d) = growth.delta {
        let (word, code) = if d > 0 { ("+", "32") } else { ("", "33") };
        writeln!(
            out,
            "  {} {}",
            crate::kat_footer::colorize(&[code], &format!("leased {word}{d}")),
            crate::kat_footer::colorize(&["2"], "vs prev epoch (the trainer's growth)")
        )
        .ok();
    }
}

/// One corpus row for the 🧬 block: emoji + count + label + the share
/// denominator. Counts from the pins manifest (the ONE source of truth);
/// the nested domains are the prose-gated four, the also-compiled quartet
/// (docker/dist/shader/ane) rides flat `*_rules` keys.
struct CorpusRow {
    emoji: &'static str,
    label: &'static str,
    rules: usize,
    total: usize,
}

#[must_use]
#[allow(clippy::too_many_lines)] // repetitive row pushes — the data-table shape
fn corpus_rows() -> Vec<CorpusRow> {
    // Same embedded manifest corpus_counts_line reads.
    #[derive(serde::Deserialize)]
    struct Manifest {
        #[serde(default)]
        clippy_lints: Option<Count>,
        #[serde(default)]
        rust_perf: Option<Count>,
        #[serde(default)]
        kernel_opt: Option<Count>,
        #[serde(default)]
        sec: Option<Count>,
        #[serde(default)]
        docker_rules: Option<u64>,
        #[serde(default)]
        dist_rules: Option<u64>,
        #[serde(default)]
        shader_perf_rules: Option<u64>,
        #[serde(default)]
        ane_rules: Option<u64>,
    }
    #[derive(serde::Deserialize)]
    struct Count {
        rules: u64,
    }
    let (clippy, perf, kernel, sec, docker, dist, shader, ane) =
        match serde_json::from_str::<Manifest>(include_str!("../.benchmarks/pins_manifest.json")) {
            Ok(m) => (
                m.clippy_lints
                    .map(|c| usize::try_from(c.rules).unwrap_or(0)),
                m.rust_perf.map(|c| usize::try_from(c.rules).unwrap_or(0)),
                m.kernel_opt.map(|c| usize::try_from(c.rules).unwrap_or(0)),
                m.sec.map(|c| usize::try_from(c.rules).unwrap_or(0)),
                m.docker_rules.map(|n| usize::try_from(n).unwrap_or(0)),
                m.dist_rules.map(|n| usize::try_from(n).unwrap_or(0)),
                m.shader_perf_rules.map(|n| usize::try_from(n).unwrap_or(0)),
                m.ane_rules.map(|n| usize::try_from(n).unwrap_or(0)),
            ),
            Err(_) => (None, None, None, None, None, None, None, None),
        };
    let sum = [clippy, perf, kernel, sec, docker, dist, shader, ane]
        .into_iter()
        .flatten()
        .sum::<usize>();
    let mut rows = Vec::new();
    if let Some(n) = clippy {
        rows.push(CorpusRow {
            emoji: "📎",
            label: "clippy",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = perf {
        rows.push(CorpusRow {
            emoji: "⚡",
            label: "perf",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = kernel {
        rows.push(CorpusRow {
            emoji: "🧬",
            label: "kernel",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = sec {
        rows.push(CorpusRow {
            emoji: "🛡️",
            label: "sec",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = docker {
        rows.push(CorpusRow {
            emoji: "🐳",
            label: "docker",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = dist {
        rows.push(CorpusRow {
            emoji: "📦",
            label: "dist",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = shader {
        rows.push(CorpusRow {
            emoji: "🎨",
            label: "shader",
            rules: n,
            total: sum,
        });
    }
    if let Some(n) = ane {
        rows.push(CorpusRow {
            emoji: "🧠",
            label: "ane",
            rules: n,
            total: sum,
        });
    }
    // Biggest first (the roll-up's convention) — the owner's sort call.
    rows.sort_by_key(|r| std::cmp::Reverse(r.rules));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trained_tail_shows_the_fed_share_or_names_the_unreachable_feed() {
        let mut fed = String::new();
        render_trained_tail(&mut fed, Some("trained 100% (17/17 findings)"));
        assert!(fed.contains("trained 100% (17/17 findings)"), "{fed}");
        assert!(
            fed.contains("accuracy: pending the trainer quorum (dapps #151)"),
            "{fed}"
        );
        assert!(!fed.contains("#162"), "{fed}");
        let mut dark = String::new();
        render_trained_tail(&mut dark, None);
        assert!(dark.contains("coverage feed unreachable"), "{dark}");
        assert!(!dark.contains('%'), "{dark}");
    }

    #[test]
    fn corpus_line_carries_the_pinned_counts() {
        let line = corpus_counts_line();
        assert!(line.contains("clippy 122"), "{line}"); // solo lane II 2026-12-12: +1 (needless_raw_string_hashes — the post-mining-intake head, the sec entries_04 measured gap, FIXABLE, pedantic; the solo lane 2026-12-05: needless_option_as_deref — the post-mining-intake head, the riir-deployer measured gap, FIXABLE, pedantic)
        assert!(line.contains("perf 638"), "{line}"); // Batch 510: +6 (entries_162 — the subrosa distill rust_perf half, Plan 488 / Research 516; prior Batch 509: +5 (entries_161 — the ttsort ct-SIMD distill, Plan 489 / Research 517) // prior Batch 508: +3 (entries_160 — the mlx-serve v26.12.3 delta rust_perf half, Plan 487 / Research 515: measured-resident-clamped-at-static-bill [measurement-honesty, the A− lead] + bulk-owner-page-backed-scoped-allocator [allocation] + compat-fallback-observable-once [measurement-honesty], ALL suggestion-only NotBenchable-by-domain decision-content; ddalcu/mlx-serve @ 00687aa MIT; fixtures b508_perf 18/18 standalone debug AND -O) ← Batch 506: +1 (entries_159 — the ryhl.io blocking-in-async RE-DISTILL, Plan 484 / Research 512): multithreaded-runtime-absorbs-blocking-tasks-in-tests [measurement-honesty, decision content, suggestion-only NotBenchable-by-domain — the tokio family's TEST-INSTRUMENT-BLINDNESS axis, zero owner at dedup; ryhl.io POST-ONLY, verdict 567a60b6 AGREE, fixtures b506_perf 11/11 standalone debug AND -O]; the re-distill corrects the stale R180/R511 pool rows) // prior Batch 505: +1 (entries_158 — the pdiffley tokio mutex-choice lock-CHOICE rule, Plan 483 / Research 511: std-mutex-default-in-async-compile-enforced-guard-scope [concurrency, decision content, suggestion-only NotBenchable-by-domain] + 2 count-neutral faces on entries_02 tokio-guard-across-await [the F1 deadlock mechanism] + entries_83 singleflight [the F2 refresh-id revalidation]; pdiffley.dev POST-ONLY, verdict 1e46263c AGREE, fixtures b505_perf 17/17 standalone debug AND -O); prior Batch 502: +6 (entries_157 — the foil bitmap-morphology distill, Plan 480 / Research 508: bitwise-chebyshev-dilation-word-carry [arithmetic, BENCHABLE, the GOAT lead] + placement-scan-collision-jump [complexity, BENCHABLE] + solver-budget-cut-jitters-downstream-decisions [measurement-honesty, the measured-negative anchor] + scale-normalize-before-absolute-geometry-constants [measurement-honesty] + bit-equal-weld-before-topology [layout, MAIN kin entries_126] + contiguous-leaf-precomputed-edge-bvh-record [layout, kin entries_gpu_157]; +2 count-neutral faces on entries_101 + entries_06; codepawl/foil @ 0ab1d816 MIT, fixtures b502_perf 9 arms/10 checks standalone debug AND -O); prior Batch 501 slice 2: +5 (entries_156 — the webgpu-virtual-mesh rust_perf half, Plan 479 / Research 507: static-codebook-interleaved-rans4 [io] + hilbert-page-order-self-contained-slices [io] + exact-capacity-admission-planner [caching] + camera-epoch-anti-ping-pong-pinning [caching] + coalesced-readback-feedback-ring [io]; ALL suggestion-only NotBenchable-by-domain, no GOAT cells; fixtures b501s2_perf 11/11 standalone debug AND -O; +6 count-neutral faces on their owners) // Batch 500: +1 (entries_155 — kv-growth-demand-doubling, the demand-driven geometric KV growth + unmapped-once checkpoint law [allocation, B−, suggestion-only NotBenchable-by-domain — capacity-exceeded grows the tables in place keeping assignments + compute buffers, the reuse predicate keys on POLICY (parallel, op_offload) never size; llama.cpp @ 2ce91a9 #34398, MIT, merged; entries_14 the recreate-mandatory captured-graph pole cited both directions]; fixtures b499_perf 8/8 checks standalone debug AND -O; +2 count-neutral faces count in the kernel half) // prior Batch 495: +3 (entries_153 — the egui/epaint UI-render transcription, Plan 450 / Research 484: hypot-normalize-to-sqrt-on-bounded-domain [arithmetic, BENCHABLE — bench 185, bounded-sqrt 1.51–2.02x hypot, zero losses, the BIMODAL 1.95x/1.53x spread disclosed] + prerasterized-disc-substitution [caching, suggestion-only NotBenchable-by-domain] + subpixel-bin-quantized-cache-keys [caching, suggestion-only]; 5 count-neutral faces on entries_02/138/06/01/124) // prior Batch 492: +2 (entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471: write-once-state-nontemporal-store-skips-rfo [io, vllm @ b4dffa50 #64829] + zero-fill-resize-touches-unused-reserve-pages [allocation, llama.cpp @ 4fffab6 #32043]; 2 count-neutral faces on entries_07 [the write-side validate-back face, vllm @ 14d147a7] + entries_129 [the per-position registry face, vllm @ 19812fa0]) // ← Batch 490: +3 (entries_151 — the Tsuki RLVR trio RENUMBERED 150→151, Plan 469 / Research 502) ← Batch 491: +2 // Batch 491: +2 (hardlink-share-claim-serialized-and-ctime-tolerant + gc-evicts-reconstructable-first-by-reconstruction-availability — the forge window-pool batch, entries_150, Plan 470 / Research 501's window rows; 3 count-neutral faces on entries_83-R2/entries_70-B345/entries_79); prior Batch 489: +2 (scheduler-memory-gate-smooth-falloff-above-critical-floor + power-source-build-budget-machine-shared — the forge v0.2.0 corpus batch, entries_149, Plan 468 / Research 501); prior Batch 486: +1 (apple-matrix-unit-via-platform-blas-over-hand-neon-gemm — the Pixel-port measured-GOAT distill, entries_148, Plan 465 / Research 497); prior Batch 483: +1 (bitwise-crc-loop-to-nibble-table — the flint distill, Plan 451); prior Batch 482: +1 (exemplar-slot-vector-over-hashmap, entries_146 — the prometheus/client_rust metrics-client distill, Plan 461 / Research 495: decision-content NotBenchable-by-model, the lock-split C1 + bucket-count-bound C1 folded, fixtures b482_perf 5/5 standalone debug AND -O; 5 count-neutral faces on entries_144-R1/entries_02/entries_85/entries_01 ×2) // Batch 481 +4 (entries_145 — the magnitude tiered-MoE streamed-serving distill, Plan 460 / Research 494: regime-epoch-invalidates-learned-prices [caching, the strongest lead — the two-regime PAIR with kwemu B438, compose-never-merge] + token-clock-integer-whole-normalized-frac [arithmetic, UPGRADED at the body read from the pre-registered fold — the in-source 0.9999999999998863 reproducer + the load-bearing fractional half] + unmeasured-prior-reads-bound-once-never-returns [caching, C6's successor absorbing C1's kernel — the one-shot optimistic prior, test-pinned never-unjudged] + silent-measurement-expiry-reprobe-backoff [measurement-honesty, the strongest census lead promoted — the staleness-window expiry + x2-clamped backoff, distinct from gpu_97 decline-latch + gpu_168 route-bound + entries_130 decay]; magnitudedev/magnitude @ 328b2962 Apache-2.0; 4 count-neutral faces on entries_132 [the take-of-pieces window] + entries_gpu_160 [the rate-unit combination-key rider] + entries_06 [the one-bound-two-duties batching rider] + entries_83 [the ladder-of-postures analytic pricing rider]; fixtures b481 13/13 standalone debug AND -O — the gate caught 4 authoring defects en route) // Batch 478 +3 (entries_144 — the vllm Rust metrics write-path transcription, Plan 457 / Research 491, gate 04b7dde9 AGREE-r1 [C1/C2/C3 folded]: histogram-observe-atomic-cells-cas-sum [concurrency, THE LEAD, BENCHABLE — the entries_01 mutex-to-atomic EXTENSION with the consistency law + the C1 torn-average limit in-rule; the ≥16-thread C2 arm pre-registered; the cell queues on bmo per C3] + untagged-variant-order-narrow-first-tolerant-sibling-preservation [io, B−] + family-series-co-created-at-first-sample [io, B−]; R4 the label-set-sorted-join FACE on entries_101 hasher-choice; F1 the observe-side sampled-event-admission face on entries_100; fixtures b478 7/7 standalone debug AND -O) // Batch 477 +4 (entries_143 — the rxi/lite UI-render transcription, the family's SIXTH source + its FIRST COMMAND-CACHE/dirty-rect ORCHESTRATION tier, Plan 456 / Research 490, gate 330a281a REVISE-r1 folded: fixed-cell-grid-unclamped-against-dynamic-surface [arithmetic, B THE LEAD — ANY W ≥ 7680 phantom column + ANY H ≥ 4800 OOB write, portrait 5K/6K ordinary hardware, P113 at both pins] + frame-command-arena-overflow-typed-grow-not-silent-drop [allocation, B− decision content] + replay-command-cull-vs-dirty-rect [dispatch, B− BENCHABLE-shaped, the fold clause pre-registered] + frame-content-hash-grid-diff [caching, B− STAGED AT DEMOTE RISK]; ALL suggestion-only bench_spec None; 3 count-neutral faces on entries_138/hasher-choice/entries_61; fixtures b477 11/11 standalone debug AND -O) // Batch 476 +1 (entries_142 — the approx_powf follow-up, Plan 455: powf-log2-exp2-mantissa-bit-hack-band-gated [arithmetic, suggestion-only NotBenchable-by-model fidelity-pinned, bench_spec None] — the machinedlearnings log2/exp2 mantissa bit-hack powf, the Skia cite in-source math.rs:31, consumed by the sRGB gamma conversions color.rs:484-515; shipped TWICE by the source — the vectorized f32x8::powf wide/f32x8_t.rs:251-282 serves the per-pixel gamma stages highp.rs:1163-1222, and lowp's gamma slots null_fn + is_lowp_compatible force the highp tier so gamma fills ALWAYS run f32x8; the ports' re-derived corners measured by the fixture, never assumed; the band pinned one-way per consumer sub-domain + the u8-grid ≤1-code tolerance leg; fixtures b476_perf 5/5 standalone debug AND -O; verdict gate r1 AGREE session 85f18d91) // Batch 475 +5 (entries_142 — the tiny-skia UI-render transcription, Plan 454 / Research 489, RazrFalcon/tiny-skia @ 5d475477 BSD-3-Clause, tip == pin VERIFIED, the org now linebender: tile-loop-path-round-trip-bounds-cull [complexity, the BENCHABLE lead] + scalar-u16-lanes-autovec-over-explicit-simd-by-target [simd, NotBenchable-by-platform, BOTH regimes] + blend-fast-reject-construction-ladder + sweep-gradient-atan-fpminimax-polynomial + cubic-flattening-tolerance-quadruple-ladder [all decision content]; fixtures b475_perf 10/10 standalone debug AND -O; 5 count-neutral faces on entries_03/138×3/01; the T0b staged finding approx_powf recorded-not-forced → CONVERTED by this batch) // Batch 474 T2 +4 (entries_141 — the perence serving-engine tranche 2 rust_perf half: chunked-prefill-stall-isolation-cadence (the serving-scheduler family seed, corpus-ZERO) + budgeted-queue-drain-min-one-floor (the demote clause NOT-fired) + auto-prefix-pin-tenant-scoped-claims + admission-completion-headroom-checked-not-reserved (the f12 face-or-rule call → RULE); ALL suggestion-only NotBenchable bench_spec None; Plan 452 / Research 486) // Batch 474 +7 (entries_140 — the perence serving-engine tranche 1, Plan 452 / Research 486) // Batch 470 +3 (entries_138 — the vello batch: simd-u16-div255-shift-add [arithmetic, BENCHABLE] + premultiplied-reciprocal-lut [arithmetic, BENCHABLE] + conservative-opacity-flag-skips-lossy-pass [caching, CONDITIONAL — the all-in cell decides]; Plan 448 / Research 482; +3 count-neutral FACES on entries_06 ×2 + entries_29) // Batch 469 +1 (entries_137 — the blit batch, Plan 446 / Research 479; the falsifier win-or-tie held; the streaming-sum face on entries_01 count-neutral) // Batch 468 +3 (entries_136 — the MFlashKV mini-batch, Plan 447 / Research 481; 1 benchable + 2 suggestion-only; 5 faces in-notes) // Batch 467 +8 (entries_135 — the vLLM KV-offload distill pool Batch 7, Plan 445 / Research 478) ← Batch 466 +9 (entries_134 — the vLLM KV-offload distill pool Batch 6, Plan 445 / Research 478) ← Batch 465 +8 (entries_133 — the vLLM KV-offload distill pool Batch 5, Plan 445 / Research 478, vllm @ a43016526: stalled-transfer + send-failure-marks-dead + close-fail-and-report + poll-completions-before-decide [all concurrency] + gauge-multiprocess-mostrecent + size-normalized-latency-watermarks [both measurement-honesty] + admission-tracker-cap-self-protection + two-class-eviction [both caching]; ALL suggestion-only NotBenchable; fixtures b465_perf 32/32 standalone debug AND -O) // Batch 464 +8 (entries_132 — the vLLM KV-offload distill pool Batch 4, Plan 445 / Research 478, vllm @ a43016526: creator-election-failure-cleanup-joiner-fail-fast [io, suggestion-only NotBenchable-by-domain] + barrier-join-on-failure-peers-released-error-preserved + shutdown-stops-driver-thread-before-tearing-driven-resources + tier-poll-thread-bounded-lock-yield-never-exit + background-registration-paced-by-own-duration + reaped-id-retention-exceeds-peer-timeout + withdrawn-supply-revoked-from-offer + cancel-before-materialize-window [all concurrency, ALL suggestion-only NotBenchable]; no GOAT cell owed by grade; fixtures b464_perf 30/30 standalone debug AND -O) // Batch 463 +6 (entries_131 — the vLLM KV-offload distill pool Batch 3, Plan 445 / Research 478, vllm @ a43016526: replicated-identical-page-writer-rotation [caching, BENCHABLE — the counted-submission axis, ParetoDominant 3/0/0 two-run stable: 4.62x/4.13x/3.89x + 4.64x/4.21x/3.88x, allocs 0→0] + staleness-scan-bounded-by-store-horizon [complexity, BENCHABLE — the read-count axis, ParetoDominant 3/0/0: 2.86x/9.30x/33.97x, the quadratic→linear sweep] + copy-plan-coalesces-contiguous-regions [io, BENCHABLE — the op-count axis, ParetoDominant 3/0/0: 1.98x/1.72x/1.59x] + prefault-fallback-noop-write-preserves-peer-bytes [caching, suggestion-only NotBenchable-by-domain] + background-store-deferred-to-step-boundary [concurrency, BENCHABLE — the tick-latency axis under the async-lane overlap proxy, ParetoDominant 3/0/0: 1.26x/1.29x/1.30x, allocs 0→4 the deterministic scoped-thread spawn, disclosed] + segmented-backing-files-parallel-prefault-min-segment-floor [io, suggestion-only NotBenchable-by-platform — the plan's T5 Linux rule]; fixtures b463_perf 21/21 standalone debug AND -O) // Batch 462 +7 (entries_130 — the vLLM KV-offload distill pool Batch 2, Plan 445 / Research 478, vllm @ a43016526: failure-pressure-ema-injection-probe-store-recovery + proportional-drop-accumulator-fractional-carry + idle-decay-half-life-lazy-on-read [all caching, the backpressure trio] + store-supersedes-pending-probe-failed-load-marks-resolved-only + generation-token-invalidates-stale-async-results [composes entries_109] + lookup-pending-deadline-force-miss-fall-forward + ack-only-after-writes-cannot-land [composes entries_129 R1] [all concurrency, the async-generation family]; ALL suggestion-only NotBenchable; fixtures b462_perf 21/21 standalone debug AND -O) // Batch 461 +6 (entries_129 — the vLLM KV-offload distill pool Batch 1, Plan 445 / Research 478 the LIVE tip == the verdict pin: never-release-inflight-write-handle [concurrency] + failed-transfer-release-deferred-behind-quiescence-event [concurrency] + reset-holds-promotions-until-workers-flushed-miss-not-retry [concurrency] + evict-running-request-tail-first-protect-prefix [caching, BENCHABLE — the plan's fixture-replay hit-rate axis, ParetoDominant 3/0/0 two-run stable: 6.41x/5.69x/4.41x + 5.66x/5.51x/4.41x, allocs 0→0] + atomic-batch-eviction-virtual-simulation [caching] + eviction-excludes-keys-of-the-same-offer [caching]; the quiescence trio composes the device-side retention family gpu_63/70/111/118 per the verdict's compose-not-merge gate; fixtures b461_perf 19/19 standalone debug AND -O) // Batch 460 +2 (entries_128 — the 12-02 delta-sweep pool slice B rust_perf half, Plan 444: store-fence-keys-on-write-candidate-superset [concurrency, vllm @ bf60474 #68860 — the fence-predicate completeness law] + streaming-first-chunk-emits-before-the-batch-threshold [io, llama.cpp @ eaa71ea #33512 — the stream-head-vs-steady-batch split]; fixtures b460_perf 8/8 standalone debug AND -O) // Batch 459 +1 (entries_127 — the 12-02 delta-sweep pool slice A: global-config-read-through-thread-local-shadow [caching, suggestion-only NotBenchable-by-domain — the three-tier read path + the read-through promotion + wholesale invalidation; mlx @ b16ae445 #5024, the lead commit IS the pin]; Plan 443; fixtures b459 5/5 standalone debug AND -O) // Batch 458 +5 (entries_126 — the meshoptimizer mesh-processing family seed, Plan 442 / Research 475, zeux/meshoptimizer @ a225a577 MIT tip==pin: pipeline-order-cache-before-fetch-reorder [layout, the lead — the pre-registered two-metric modeled axis, the validator fallback fired, the reversed-order arm the falsifier] + spatial-morton-presort-before-vertex-optimization [layout — the popcorn device-tile note adjudicated compose-never-merge] + simplify-locks-seam-border-vertices [complexity — the vertex-kind lattice + LockBorder] + sloppy-simplify-fast-path-exact-for-final-tiers [measurement-honesty — the 2.0 amplification budget] + overdraw-reorder-optional-two-regime [measurement-honesty — the posture gate, the gltf/ grep EMPTY witness]; ALL suggestion-grade NotBenchable bench_spec None; fixtures b458 7/7 standalone debug AND -O incl. the reversed falsifier) // Batch 457 +3 (entries_125, the dial9 allocator-contention + thresher transcription — Plan 441 / Research 474: cross-thread-free-allocator-contention-override-global-allocator [allocation, NotBenchable-by-model] + cpu-flamegraph-allocator-frames-understate-parked-contention [measurement-honesty] + per-op-shared-counter-local-fold-drift-threshold [concurrency]; dial9 blog POST-ONLY + thresher @ 79a87f07 dual MIT/Apache-2.0, ALL suggestion-grade) // Batch 456 +2 (entries_124, the stateright transcription — Plan 440 / Research 473, stateright @ ab8c8be MIT: bounded-overshoot-shared-liveness-check + no-op-transition-refusal-under-invariant-contract, ALL NotBenchable-by-domain; the identity-hasher face rides R2's notes on the entries_101 owner) // Batch 454 +2 (entries_123, the leviathan rusqlite + sec transcription — Plan 306 / Research 343) // Batch 453 +2 (entries_122, the workerd/DO transcription — await-boundary-breaks-write-coalescing-window + idle-detector-renewed-by-outbound-traffic-never-expires, Plan 438 / Research 471; RESUME: authored by amo-idle-438-t0, landed by zed-3054d07a@amo after the claimed-but-stopped fold; slice renumbered 121→122 vs the landed B452) ← Batch 452 +4 (entries_121, the Rivet Actors transcription — Plan 439 / Research 472)) ← Batch 448 +8 (entries_120, the fast-decomp R1-R8 — Plan 426 / Research 458) ← Batch 447 +1 (entries_119, the codegraph remainder R3 — Plan 385 / Research 418) ← Batch 446 +3 (entries_118, the turso distill — Plan 435 / Research 468) ← Batch 441 +5 (entries_117, the open-daytona sandbox-pool control-plane transcription — Plan 428 / Research 460, andylizf/open-daytona @ 6c4dfd13 Apache-2.0: queued-timeout-parks-place-for-idempotent-retry + deadline-enforcer-runs-out-of-process + enforcement-effect-latch-blocks-retrigger-until-release + idempotency-pin-released-on-route-failure + polled-counter-reconciles-only-post-write-rounds, ALL suggestion-only NotBenchable; +4 count-neutral faces on entries_58/99/45+64/cache-key-completeness); prior Batch 440 +9 (entries_116, the git-coworktree CoW-worktree transcription)
        assert!(line.contains("kernel 1220"), "{line}"); // Batch 511: +4 (entries_gpu_197 — the maya-inkling third-delta ik2 transcription, Plan 478 / Research 429 §Delta: iq-superblock-per-warp-subblock-split-cache-line-share + load-time-quant-format-unification + coalesced-128-bit-store-f16-dequant-prefill + mapped-host-ring-peer-handoff, ALL NotBenchable-by-platform; fixtures b511 9/9 standalone debug AND -O) // Batch 507: +2 (entries_gpu_196 — the 12-13c delta-sweep staged rows, Plan 485: output-channel-split-recurrence-bit-exact [G, tensorfold @ 3a4422ec — the parallel-V bit-exact GDN channel-axis decomposition law, NotBenchable-by-platform] + fail-closed-page-pool-tlb-flush-before-remap [A, tensorfold @ a34917a6+729eaf33+af82774f — the HIP VMM flush-gate + ownership-whole cluster, NotBenchable-by-platform]; +2 count-neutral faces on gpu_01 gqa [the tensorfold qwen35_head_pair THIRD engine instance] + rust_perf entries_135 [the vllm fbf80a6 zero-hit release]; fixtures b507 6/6 standalone debug AND -O)
        assert!(line.contains("sec 146"), "{line}"); // Batch 512: +6 (entries_07 — the subrosa distill sec half, the publish-side trust plane: portability-gate-content-scan-machine-private-paths + same-action-different-tree-publish-refused + key-derived-sampled-verification-of-shared-cache + ci-log-workflow-command-stop-token + shard-record-binds-plan-digest-exactly-one + http-proxy-uppercase-ignored-httpoxy, all InputValidation suggest-only, rebasedinc/subrosa @ 02146cb9 Apache-2.0, Plan 488 / Research 516) // prior Batch 509: +2 (entries_06 — the ttsort CT pair, Plan 489 / Research 517) // prior Batch 508: +1 (sec entries_05 — hangup-kills-process-group-not-only-shell [ProcessState suggest-only — the negated-pid group kill + the double-sided setpgid race-window arm + the grandchild test-blindness lesson], vz_agent.zig @ 00687aa, Plan 487 / Research 515; fixtures b508_sec 5/5 standalone debug AND -O) ← Batch 501 slice 2: +1 (pool-tail-guard-deliberate-overread, UnsafeHygiene suggest-only — the +16B tail-guard deliberate-overread allocator-contract law, the Rust-porting UB hazard named at BOTH sites, webgpu-virtual-mesh @ 563e2b04, Plan 479 / Research 507; fixtures b501s2_sec 4/4 standalone debug AND -O) // Batch 500: +1 (failed-gather-disposes-every-acquired-seal, DropLeak suggest-only — the failed-partial-acquisition disposal law, tensorfold c73c056a+5215db89, Plan 477); prior Batch 489: +2 (shared-scheduler-state-files-private-heal-existing + userns-gid0-identity-map-trust, both InputValidation suggest-only — the forge v0.2.0 corpus batch, Plan 468 / Research 501); prior Batch 488: +2 (R1 upstream-path-value-validate-encode-before-request + R2 middleware-shared-state-constructed-once, both InputValidation suggest-only — the cratesio-mcp distill, joshrotenberg/cratesio-mcp @ 025b7bdf dual MIT OR Apache-2.0, Plan 467 / Research 500, verdict b1b350e1 AGREE; the two detectors upstream_path::detect + middleware_state::detect land with the corpus; the B342 authority-position partition is executable both directions; +5 count-neutral faces: client-ip bucketing refinements + the B342 partition face + the keyed-state cardinality pair + the rust_perf typed-truncation face + the epoch-guarded cached-envelope annotation; fixtures b488_sec standalone debug AND -O) // Batch 487: +3 (R1 excluded-sumexp-complement-cancellation Numerics + R2 unix-socket-owner-only-three-layer + R3 warned-decode-second-fill-sentinel-agreement InputValidation, all suggest-only — the 11-13 delta-sweep pool sec slice, vllm @ 61968a50 + tensorfold @ 4be8a265/a0da83b4 Apache-2.0, Plan 466; fixtures b487_sec 12/12 debug AND -O — the gate caught SIX defects incl. two that had infected the corpus strings themselves) // Batch 483: +2 (the flint R2+R5, Plan 451); prior Batch 482: +1 (histogram-bucket-bounds-monotonic-unvalidated, InputValidation suggest-only — the constructor order-contract law, the caller-supplied-bounds scope C2 folded, fixtures b482_sec 4/4 standalone debug AND -O; prometheus/client_rust @ d363408a) // Batch 474 +1 (deletion-fence-cache-commit-gate — the perence run_fence three-site delete law, Plan 452 / Research 486) // Batch 460 +1 (R1 marker-compensation-gated-on-verified-strip-pipeline, InputValidation suggest-only — the compensation-for-declared-marker gate, the decoder-verified strip whitelist + the missing-id guard; vllm @ 429733c #70583, Plan 444) + the F2 softplus-log1p face count-neutral on kl-penalty-exp-minus-d-cancellation (llama.cpp @ 7d58ebd) // Batch 454 +1 (R1 fts-query-dsl-term-requote, Plan 306 / Research 343) // Batch 452 +1 (R4 egress-clients-built-at-one-construction-site, Plan 439 / Research 472) ← Batch 447 +1 (R4 unbounded-depth-walker-needs-stack-guard-typed-defer, Plan 385 / Research 418, the codegraph remainder) ← Batch 436: +2 (the llm.asm eBPF-LSM egress-gate pair — calibrated-egress-gate-confidence-gated-deny + process-recurrent-taint-carry-across-spawn, Plan 429 / Research 461) ← Plan-421 tranche: +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type-narrow-once-at-store + two-sided-encoded-magnitude-matching + magic-anchor-bits-encode-via-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT, all suggest-only Numerics, Detector-none-at-landing); Batch 424 (Plan 417 / Research 451, the security-tools sweep — SkillSpector @ 02894ec5 Apache-2.0 + trufflehog @ 23255461 AGPL-3.0 transcription-only + strix @ 9ed84f99 Apache-2.0 LICENSE-verified at T0 + nuclei @ 12d12a40 MIT): +5 (unicode-deception-trojan-source-identifiers + nested-archive-unbounded-depth + consent-digest-bound-approval + static-handler-serves-dotfiles + probe-unknown-tri-state, all suggest-only InputValidation; T-A3 dropped at the pre-registered scope ruling — sec is .rs-only, the CI-YAML surface routes to a scan-lane check; tranche B (9 contestables) + faces NOT landed, drop paths named in the plan; fixtures b422_sec 5×4 arms standalone-executed pre-entry, the gate caught the F4 final-component-only check serving .git/config); prior Batch 420 (Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only, RE-PINNED at T0 from the verdict pin 38c7477c — upstream revived, quotes re-verified at the tip): +5 (safety-prompt-hardening-code-owned-tail + approval-rule-parsed-argv-prefix-not-string + llm-gate-closed-schema-decision-in-code + first-run-admin-claim-one-time-token + credential-rebind-partial-update-explicit-position, all suggest-only InputValidation; the R3 bounded-reparse fold + the alwaysallow_denylist face ride R2, the R5/R8 faces ride their owners, R7 intake thin; fixtures b420_sec 20 arms standalone-executed pre-entry; T0b: PinnedDialer = the batch-415 egress-resolve rule's positive instance, count-neutral); prior Batch 415 (Plan 396 / Research 430): +2 (the graphicle sec half — egress-resolve-pinned-address-validate + sqlite-store-path-nofollow-parent-resolve, both suggest-only InputValidation, Graphicle-AI/graphicle @ b0bb4140 Apache-2.0; fixtures b415_sec 7/7 standalone-executed pre-entry, the gate caught the shared-temp race + the double-resolve model); prior Batch 412: +2: +2 (the mlxfast staged pool, Plan 411 / Research 445 — retired-mode-named-refusal-not-deletion + entity-keyed-envelope-widen-tripwire, both suggest-only InputValidation, 0c7c3923); prior Batch 402: +1 (deny-list-completeness-gated-emitted-last, the confinement-profile assembly law, Plan 402 / Research 437, InputValidation suggest-only, mlxfast-bonsai2-27b-engine @ 0c7c3923 — the arena reorg's submission-security lane); prior: Batch 398: +1 (mdns-discovery-fed-egress-unauthenticated, the zero-config-discovery-fed-egress family SEED — the new SecFamily::DiscoveryEgress APPEND-ONLY, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT, InputValidation-class sibling suggest-only; prior: Batch 378: +1 (agent-child-unsandboxed-account-authority, the coganchor fence-construction posture, Plan 393 / Research 427, InputValidation suggest-only, humanize @ 565e1205 + qda @ dc39a02b both Apache-2.0; prior: Batch 373: +2 (the cargo-atlas pair, Plan 389 / Research 423: external-helper-config-pinned-invocation + subprocess-argument-injection-pinned-flags, both InputValidation suggest-only, CWE-88/CWE-426-adjacent; the F1 helper-output-membership face on B342 count-neutral; prior: Batch 375: +1 (per-item-bound-not-batch-max, Plan 391 / Research 425 round 2; prior: Batch 374: +2 (the laya serving-boundary pair, Plan 390 / Research 425: request-amplification-guard-before-expensive-path + callable-naming-wire-fields-refused-not-dropped, both InputValidation suggest-only; the 2 faces count-neutral); prior: Batch 370: +1 (clamp-emits-tail-error-term, the mlx-learn clamp-accounting transcription, Plan 383 / Research 415, suggest-only Numerics); prior: Batch 367: +2 (the opal harness sec half, Plan 381 / Research 413: agent-code-static-boundary-diagnostics-never-gate + stale-proposal-merges-against-shown-base, both InputValidation suggest-only); prior: Batch 366: +5 (the rounding-bugs numerics transcription, Plan 380 / Research 412: gelu-tanh, kl-penalty, variance, decay-gate, logit-clamp) + the R6 accumulation FACE (count-neutral, riding wide-reduction-precision-split); prior: Batch 353: +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397: the lead rides PanicSafety, TrustedImpl x2, ProcessState x1); prior: Batch 352: +4 (the LoNE ANE-numerics four, the sec Numerics family, Plan 362 / Research 395); prior: Batch 351: +5 (the foxguard distill, Plan 361 / Research 394) ← Batch 439: sec 118 (115 + 3: the nvdriver distill, Plan 433 / Research 466 — slot-token-serial-epoch-stale-foreign-refusal [InputValidation] + device-live-resource-no-freeing-drop-quiescence-close [DropLeak family member #4] + wire-decode-bounded-fieldwise-never-caller-pointer [InputValidation, the wire family STRUCTURE axis lead]; QuixiAI/nvdriver @ faf69d52 MIT, fixtures b439_sec standalone debug AND -O)
        assert!(line.contains("docker 31"), "{line}");
        assert!(line.contains("dist 8"), "{line}");
        assert!(line.contains("shader 23"), "{line}"); // Batch 503 slice 1: +4 (march-coverage-once-per-crossing [SampleBudget] + march-slab-clamp-step-range [Raymarch] + march-handover-shared-random-channel [BranchCoherence] + march-stochastic-view-pick-not-blend [SampleBudget] — the SmartImposter impostor family, Plan 481 / Research 509; +1 count-neutral FACE on loop-carried-sample-to-explicit-lod [the pinned-march-mip twin]; the SP3 standalone-rule promotion REFUSED at verdict r1 session 8e237a23 — the write-down law held, the fifth rule removed in the follow-up commit; SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, ALL suggestion-only NotBenchable-by-domain) // prior Batch 501 slice 2: +4 (tile-list-deferred-resolve [StageTraffic] + analytic-homogeneous-barycentric-resolve [Numerics] + exact-pot-hiz-single-dispatch-lds-cascade [StageTraffic] + uniform-scale-similarity-distance-fast-path [Numerics] — the webgpu-virtual-mesh shader half, Plan 479 / Research 507; +1 count-neutral FACE on invariant-recompute-to-varying [the march-loop pre-bake pole]; +1 recorded-not-graded annotation [the workgroup-uniform SGPR scalarization — backend-verification-gated]) // Batch 450 remainder +6: the glsl-studies R2-R8 (fragment-local-array-spill-top-k-recompute + exact-lower-bound-prune-includes-blend-radius + squared-distance-compare-sign-guard + volume-march-analytical-span-bound + distance-only-query-split-from-attribute-path + sdf-numeric-step-and-normal-scaling, Plan 437 / Research 470) + the Raymarch family ← prior slice +1: pow-square-undefined-negative-base (R1)
        assert!(line.contains("ane 34"), "{line}"); // Batch 513: +2 (the omarchy-ane M6 dual-ANE wave, Plan 486 / Research 514 — R1 cap-wall-window-aliasing-two-part-witness [Lifecycle] + R2 dual-engine-ktile-stack-host-half-join [GraphShape], 2 count-neutral faces on owners); Batch 449: +3 (the ANE M2 numerics wave, Plan 436 / Research 469 — R1 parity-reference + R3 activation-tables + R4 epilogue-contract, 2 faces on owners); Batch 445: +7 (the computer-graphics-tools/ane direct-framework wave, Plan 434 — EN-ROUTE REPAIR at Batch 446: B445's one-landing missed this line pin); prior: Plan 377 seed (6) + Batch 376 (+7) + Batch 399 (+8) + Batch 401: +1 (the procedure-bank wrong-API-twin, Plan 401 / Research 434's staged candidate #1, ddalcu/mlx-serve @ 96311b26 MIT); prior: Batch 376: +7 (the anemll wave, Plan 387 / Research 421) + Batch 399: +8 (the mlx-serve ANE seed wave M1–M8, Plan 399 / Research 432 §Queue slice 2)
    }

    #[test]
    fn corpus_tree_carries_the_also_compiled_trio() {
        let rows = corpus_rows();
        let by_label = |label: &str| {
            rows.iter()
                .find(|r| r.label == label)
                .unwrap_or_else(|| panic!("corpus tree missing {label}"))
                .rules
        };
        assert_eq!(by_label("docker"), 31);
        assert_eq!(by_label("dist"), 8);
        assert_eq!(by_label("shader"), 23); // Batch 503 slice 1: +4 (the SmartImposter impostor family, Plan 481 / Research 509 — 4 rules + the SP3 face after the verdict refused the standalone-rule promotion) // prior Batch 501 slice 2: +4 (the webgpu-virtual-mesh shader half, Plan 479 / Research 507; +1 count-neutral FACE on invariant-recompute-to-varying; 1 recorded-not-graded annotation) // Batch 450 remainder +6 (the glsl-studies R2-R8, Plan 437 / Research 470) — above dist now (15 > 8), still below docker (15 < 31): the relative order is unchanged
        assert_eq!(by_label("ane"), 34); // Batch 513: +2 (the omarchy-ane M6 dual-ANE wave, Plan 486 / Research 514) — stays ABOVE docker (34 > 31); Batch 449: +3 (the ANE M2 numerics wave, Plan 436 / Research 469) — was the pair-swap row (32 > 31); Batch 445: +7 (computer-graphics-tools/ane direct-framework wave, Plan 434) — EN-ROUTE REPAIR at Batch 446: B445's count-web one-landing missed this tree pin (the B416 landed-by-later-batch class); prior: Plan 377 seed (6) + Batch 376: +7 (the anemll wave) + Batch 399: +8 (the mlx-serve wave) + Batch 401: +1 (the procedure-bank wrong-API-twin)
        // Biggest first, ties stable (dist before shader): the eight
        // compiled domains, no unnumbered survivors in the bars.
        let labels: Vec<&str> = rows.iter().map(|r| r.label).collect();
        assert_eq!(
            labels,
            vec![
                "kernel", "perf", "sec", "clippy", "ane", "docker", "shader", "dist"
            ]
        ); // Batch 459: sec 121->123 PASSES clippy 121 (the biggest-first sort resumes) ← solo lane 2026-12-05: clippy 120->121 TIES sec 121 — the stable tie keeps the first-seen (clippy, the source order) ← Batch 454: sec 121 passed clippy 120 (the biggest-first sort) ← Batch 450 slice: shader 8->9 ties dist (9 == 9) and the stable tie keeps the FIRST-seen before the later — the sort order follows the measured rows
        assert_eq!(rows[0].total, 2222); // Batch 513 (+2: ane 32->34 — the omarchy-ane M6 dual-ANE wave, Plan 486 / Research 514: ane-cap-wall-window-aliasing-two-part-witness [Lifecycle] + dual-engine-ktile-stack-host-half-join [GraphShape], 2 count-neutral faces on owners) // prior Batch 512 prior Batch 510 (+6: perf 632->638 entries_162 ×6 — the rebasedinc/subrosa distill rust_perf half, Plan 488 / Research 516: stat-settled-re-verification [the GOAT-cell lead, bench 187] + verify-reuse-flaky-vs-unobserved-typing + cross-process-admission-two-regime + generation-adjacent-page-delta + turn-budget-amortized-clock + deferred-value-digest; 2 drops → sec batch 512 + the entries_93 face; the R1 cell bench 187, verdict gate at the landing) // prior Batch 509 (+7: perf 627->632 entries_161 ×5 — the ttsort ct-SIMD sorting-network distill, Plan 489 / Research 517; sec 138->140 entries_06 ×2 — the CT pair) // prior Batch 508 (+4: perf 624->627 entries_160 x3 — the mlx-serve v26.12.3 delta rust_perf half, Plan 487 / Research 515; sec 137->138 entries_05 hangup-kills-process-group-not-only-shell) ← Batch 507 (+2: kernel 1214->1216 entries_gpu_196 x2 — the 12-13c delta-sweep staged rows, Plan 485: output-channel-split-recurrence-bit-exact [G, tensorfold @ 3a4422ec — the parallel-V bit-exact GDN channel-axis decomposition law] + fail-closed-page-pool-tlb-flush-before-remap [A, tensorfold @ a34917a6+729eaf33+af82774f — the HIP VMM flush-gate + ownership-whole cluster]; +2 count-neutral faces on gpu_01 gqa + rust_perf entries_135; fixtures b507 6/6 standalone debug AND -O) // prior Batch 506 (+1: rust_perf 623->624 entries_159 — the ryhl re-distill testing-visibility rule multithreaded-runtime-absorbs-blocking-tasks-in-tests [measurement-honesty], Plan 484 / Research 512, verdict 567a60b6 AGREE) // prior Batch 505 (+1: rust_perf 622->623 entries_158 — the pdiffley tokio mutex-choice lock-CHOICE rule std-mutex-default-in-async-compile-enforced-guard-scope [concurrency, decision content, suggestion-only NotBenchable-by-domain], Plan 483 / Research 511, verdict 1e46263c AGREE; the 2 faces count-neutral) // prior Batch 504 (+3: kernel 1211->1214 entries_gpu_195 x3 — the 12-13 staged-leads kernel slice, Plan 482: likely-uniform-branch-loop-hint-skips-speculative-pre [D, cubecl @ 6ef45d13 #2454] + routed-slot-index-width-covers-global-slot-domain [O, llamacpp @ b7eeced2 #34505] + narrow-consumer-chain-fuses-into-on-chip-producer-epilogue [C, llamacpp @ 8612d68 #34506]; the 4 faces count-neutral) // prior solo lane II 2026-12-12 (+1: clippy 121->122 needless_raw_string_hashes — the post-mining-intake head, the sec entries_04 measured gap) ← Batch 503 slice 1 (+4: shader 19->23 — the SmartImposter impostor family, Plan 481 / Research 509; the SP3 face count-neutral, the standalone-rule promotion refused at verdict r1) ← Batch 502 (+6: rust_perf 616->622 entries_157 ×6 — the foil bitmap-morphology distill, Plan 480 / Research 508) ← Batch 501 slice 2 (+10: rust_perf 611->616 entries_156 ×5 — the webgpu-virtual-mesh rust_perf half; sec 136->137 pool-tail-guard-deliberate-overread; shader 15->19 the webgpu-virtual-mesh shader half ×4; all Plan 479 / Research 507) ← Batch 501 (+6: kernel 1205->1211 entries_gpu_194 ×6 — the webgpu-virtual-mesh WGSL culling slice, Plan 479) ← Batch 500 (+3: kernel 1204->1205 entries_gpu_193 ×1 + rust_perf 610->611 entries_155 ×1 + sec 135->136 ×1 — the 12-12b delta-sweep pool slice, Plan 477) // prior Batch 499 (+4: kernel 1201->1204 entries_gpu_192 ×3 + rust_perf 609->610 entries_154 ×1 — the B497/B498 remainder pool slice, Plan 476) // prior Batch 498 (+1: kernel 1200->1201 entries_gpu_191 — in-graph-moe-cache-lookup-and-fill, the in-graph expert-cache lookup+fill law, Plan 475) // prior Batch 497 (+1: kernel 1199->1200 entries_gpu_190 — the fusion reuse-admission law, Plan 474) // prior Batch 496 (+1: kernel 1198->1199 entries_gpu_189 (+1: kernel 1198->1199 entries_gpu_189 — the group-limited route admission, Plan 473 / Research 505) // prior Batch 495 (+3: rust_perf 606->609 entries_153 — the egui/epaint UI-render transcription, Plan 450 / Research 484) // prior Batch 494 (+4: kernel 1194->1198 entries_gpu_188 — the 11-13 kernel remainder slice, Plan 472) // prior Batch 492 (+2: rust_perf 604->606 entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471; kernel static 1192) (+2: rust_perf 604->606 entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471; kernel static 1192) ← Batch 490 (+4: rust_perf 601->604 entries_151 + kernel 1191->1192 entries_gpu_186 — the Tsuki batch, Plan 469 / Research 502) ← Batch 491 (+2 rust_perf 599->601) // Batch 491 (+2: rust_perf 599->601 entries_150 — the forge window-pool batch, Plan 470 / Research 501's window rows, faces count-neutral) ← Batch 489 (+4: rust_perf 597->599 entries_149 + sec 133->135 — the forge v0.2.0 corpus batch, Plan 468 / Research 501) ← Batch 488 (+2 sec 131->133, R1 upstream-path-value-validate-encode-before-request + R2 middleware-shared-state-constructed-once — the cratesio-mcp distill, Plan 467 / Research 500) ← the B486 landing already counted (rust_perf 596->597, entries_148 — the Pixel-port measured-GOAT distill, Plan 465 / Research 497; this pin read 2126 = the pre-B488 total) ← Batch 487: +3 (sec 128->131, R1 excluded-sumexp-complement-cancellation + R2 unix-socket-owner-only-three-layer + R3 warned-decode-second-fill-sentinel-agreement — the 11-13 delta-sweep pool sec slice, vllm @ 61968a50 + tensorfold @ 4be8a265/a0da83b4 Apache-2.0, Plan 466) ← Batch 485: +4 (kernel 1187->1191, entries_gpu_185, the tensorfold quartet, Plan 464 / Research 498) ← Batch 483: +3 (perf 595->596 entries_147 + sec 126->128, the flint distill); prior Batch 482: +2 (perf 594->595 entries_146 + sec 125->126 the constructor-validation rule — the prometheus/client_rust metrics-client distill, Plan 461 / Research 495) // Batch 481: +4 (rust_perf 590->594, entries_145 — the magnitude distill, Plan 460 / Research 494) // Batch 480: +5 (kernel 1182->1187 entries_gpu_184 — the merlin distill, Plan 459 / Research 493) ← Batch 479: +6 (kernel 1176->1182 entries_gpu_183 — the nefon serving-engine distill, Plan 458 / Research 492) ← Batch 478: +3 (perf 587->590 entries_144 — the vllm Rust metrics write-path transcription, Plan 457 / Research 491) ← Batch 476: +1 (perf 582->583 entries_142 — the approx_powf follow-up, Plan 455) ← Batch 475: +5 (perf 577->582 entries_142 — the tiny-skia UI-render transcription, Plan 454 / Research 489, faces count-neutral) ← Batch 474 T2: +11 (kernel 1169->1176 entries_gpu_182 + perf 573->577 entries_141, faces count-neutral) ← Batch 474: +8 (perf 566->573 entries_140 + sec 124->125 deletion-fence — the perence tranche 1, Plan 452 / Research 486) // Batch 471: +4 (perf 562->566 entries_139 — the Slint SoftwareRenderer batch, Plan 449 / Research 483) // Batch 470: +3 (perf 559->562 entries_138 — the vello batch, Plan 448 / Research 482) // Batch 469: +1 (perf 558->559 entries_137 — the blit batch, Plan 446 / Research 479) // Batch 468: +3 (perf 555->558 entries_136 — the MFlashKV mini-batch, Plan 447 / Research 481) // Batch 467: +8 (perf 547->555 entries_135 x8 — the vLLM KV-offload distill pool Batch 7, Plan 445 / Research 478) ← Batch 466: +9 (perf 538->547 entries_134 x9 — the vLLM KV-offload distill pool Batch 6, Plan 445 / Research 478) ← Batch 465: +8 (perf 530->538 entries_133 x8 — the vLLM KV-offload distill pool Batch 5, Plan 445 / Research 478: the B-tier remainders, ALL suggestion-only NotBenchable, fixtures b465_perf 32/32 standalone debug AND -O) // Batch 464: +8 (perf 522->530 entries_132 x8 — the vLLM KV-offload distill pool Batch 4, Plan 445 / Research 478: the B+ tier remainders, ALL suggestion-only NotBenchable, fixtures b464_perf 30/30 standalone debug AND -O) Batch 463: +6 (perf 516->522 entries_131 x6 — the vLLM KV-offload distill pool Batch 3, Plan 445 / Research 478: FOUR benchable GOAT cells two-run ParetoDominant + the count-neutral rider face on entries_128) // Batch 462: +7 (perf 509->516 entries_130 x7 — the vLLM KV-offload distill pool Batch 2, Plan 445 / Research 478) // Batch 461: +6 (perf 503->509 entries_129 x6 — the vLLM KV-offload distill pool Batch 1, Plan 445 / Research 478) // Batch 460: +5 (perf 501->503 entries_128 x2 + kernel 1167->1169 entries_gpu_181 x2 + sec 123->124 the marker-compensation rule — the 12-02 delta-sweep pool slice B, Plan 444) // Batch 459: +6 (perf 500→501 entries_127 + kernel 1165→1167 entries_gpu_180 ×2 + sec 121→123 the tensorfold pair ×2 — the 12-02 delta-sweep pool slice A, Plan 443) // Batch 458: +5 (perf 495→500, entries_126 — the meshoptimizer mesh-processing family seed, Plan 442 / Research 475, ALL suggestion-only NotBenchable) // Batch 457: +3 (perf 492→495, entries_125 — the dial9 allocator-contention + thresher transcription, Plan 441 / Research 474) // Batch 456: +2 (perf 490→492, entries_124 — the stateright transcription, Plan 440 / Research 473) // solo lane 2026-12-05: +1 (clippy needless_option_as_deref) // Batch 455: +1 (kernel 1164->1165, entries_gpu_179 — the InferenceForge tranche, Plan 375 / Research 408) ← Batch 454: +3 (perf 488→490 entries_123 + sec 120→121 R1 fts-query-dsl-term-requote, the leviathan transcription — Plan 306 / Research 343) ← Batch 453: +2 (perf 486->488 entries_122, the workerd/DO transcription, RESUMED — Plan 438 / Research 471) <- Batch 452: +5 (perf 482->486 entries_121, the Rivet Actors transcription — Plan 439 / Research 472 + sec 119->120 R4 egress-clients-built-at-one-construction-site) ← Batch 450 remainder: +6 (shader 9->15, the glsl-studies R2-R8 — Plan 437 / Research 470) ← prior slice: +1 (pow-square-undefined-negative-base, R1) ← Batch 447: +2 (perf 473->474 entries_119 + sec 118->119 the R4 guard rule — Plan 385 / Research 418, the codegraph remainder) ← Batch 446: +3 (perf 470->473, entries_118, the turso distill — Plan 435 / Research 468) + the B445 en-route repair +7 (ane 22->29, the direct-framework wave, Plan 434 — B445's one-landing missed this pin); prior Batch 444: +4 (kernel 1160->1164, entries_gpu_178 — the mlx PR #5017 block-FP8 tranche, Plan 427 / Research 459; prior Batch 443: +1 (kernel 1159->1160, entries_gpu_177 — the uzu `exp/ane` tranche, Plan 423 / Research 455); prior Batch 442: +2 (kernel 1157->1159, entries_gpu_176 — the RES dLLM-serving transcription, Plan 431 / Research 464); prior Batch 441 (Plan 428 / Research 460): +5 (perf 465->470, entries_117 — the open-daytona sandbox-pool transcription); prior Batch 440 (Plan 430 / Research 462): +9 (perf 456->465, entries_116 — the git-coworktree CoW-worktree transcription); prior Batch 431 (Plan 424 / Research 456): +4 (perf 452->456, entries_115 — the kumo-engine diskgraph transcription: R1 packed-temporal-range-search-key BENCHABLE + R2/R3/R4 io suggestion-only; 6 count-neutral faces) // Batch 439 ← Batch 439 (Plan 433 / Research 466): +6 (perf 449->452, entries_114 — the nvdriver kernel-init/hygiene distill, QuixiAI/nvdriver @ faf69d52: R1 zero-repr-valid-in-place-init-state-design + R2 static-template-byte-copy-preserves-padding-no-fcns + R3 no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill, all layout suggestion-only NotBenchable-by-domain; sec 115->118: slot-token-serial-epoch-stale-foreign-refusal + device-live-resource-no-freeing-drop-quiescence-close [DropLeak #4] + wire-decode-bounded-fieldwise-never-caller-pointer; fixtures b439 + b439_sec standalone debug AND -O) || prior Batch 438 (Plan 432 / Research 465): +6 (perf 443->449, entries_113 — the unkernel kwemu distill, pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12: rne-host-op-fast-path-with-exact-flag-derivation [arithmetic BENCHABLE, bench_spec pre-registered] + 5 suggestion-only NotBenchable-by-domain) ← Batch 437 (Plan 421 / Research 463): +3 (kernel 1154->1157, entries_gpu_175) ← Batch 436 (Plan 429 / Research 461): +3 (sec 113->115, perf 442->449) ← Batch 432: +3 (rust_perf entries_111, the everystate distill, Plan 425 / Research 457 — mattzcarey/everystate @ 68d7036b405b: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, ALL suggestion-only NotBenchable-by-domain); prior Plan-421 sec tranche (e07965c9, zed-5426a3b4@amo): +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type + two-sided-encoded-magnitude + magic-anchor-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT transcription-only; the lane's corpus string landed with mangled escape sequences that broke the lib build — repaired 2026-11-28 zed-r1262@amo, escapes joined + the pin moved to the measured truth here; the lane's kernel + rust_perf tranches + gates remain LIVE-LEASED, zed-5426a3b4@amo exp 2026-12-01T01:00Z); prior Batch 430: +1 (kernel_opt entries_gpu_174, the omarchy-mlx Vulkan barrier-scope distill, Research 433 — joshuaswarren/omarchy-mlx @ 52ac565 PR 604 MIT fork-local: the narrow compute-to-compute dispatch barrier, NotBenchable-by-domain; the census face count-neutral); prior Batch 429: +3 (rust_perf entries_110, the hunch eg2cpu distill, Plan 311 / Research 350 — undrgrnd-labs/hunch @ 22cf73010b0d: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, ALL suggestion-only NotBenchable-by-domain); prior Batch 426: +7 (rust_perf entries_109, the resin serving-engine conversion, Plan 294 / Research 328); Batch 427: +16 (kernel_opt entries_gpu_173 ×9 + rust_perf entries_108 ×7 — the pico-dgx-ds4 engine distill, Plan 420 / Research 454, Picom-code/pico-dgx-ds4 @ 922dddb1, ALL suggestion-only NotBenchable-by-domain; fixtures b427 43/43 + b427_perf 11/11 standalone pre-entry; the faces F1/F3/F5/F7/F9/F10/F11/F12 count-neutral on their OWNERS); prior Batch 425: +5 (kernel_opt entries_gpu_172 ×4 + rust_perf entries_106 ×1 — the ThunderKittens 2.0 distill, Plan 419 / Research 453, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT, ALL suggestion-only NotBenchable-by-platform; faces F1-F3 count-neutral on the B417/B323/B137 owners; fixtures b425 15/15 standalone pre-entry); prior Batch 424: +5 (sec — the on-chain ledger state-machine family, Plan 418 / Research 452, lean-svm @ dd409de0 + percolator @ afdadeca; fixtures b424_sec 5×4 arms standalone pre-entry); prior Batch 423: +5 (sec — tranche B, Plan 417 / Research 451, trufflehog + semgrep-rules + strix + SkillSpector + nuclei); prior Batch 422: +5 (sec — the security-tools sweep tranche A, Plan 417 / Research 451); prior Batch 421: +7 (kernel_opt entries_gpu_171, the cuda-async non-reactor residue — the B419 T0b staged lane, Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; ALL suggestion-only NotBenchable; the leak.rs funnel folded into the memoized handoff; 5 faces DROPPED unverifiable; the T6 emit-status rule rode per Issue 260); prior Batch 420: +5 (sec entries — the ARTEX transcription, Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only; fixtures b420_sec 20 arms standalone pre-entry); prior Batch 419: +4 (kernel_opt entries_gpu_170, the cuda-async completion-reactor transcription, Plan 415 / Research 450, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; +2 count-neutral faces on gpu_148 + gpu_111); prior Batch 417: +4 (kernel_opt +3 entries_gpu_169 + rust_perf +1 entries_105, Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e); prior Batch 418: +1 rust_perf (entries_104, exact-accumulation-via-operand-mantissa-bound, Plan 414 / Research 449); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 rust_perf (entries_103 — 3 BENCHABLE: sort-key-lazy-when-comparisons-per-item-low + in-loop-interior-remove-single-pass-fold + opaque-call-out-of-line-protects-caller-hot-state; 3 NotBenchable: chain-follow-depth-cap + explicit-stack-dfs-ancestor-set-exit-marker + stat-once-per-path; the R1 demote face + 7 faces count-neutral + T2b sort-by-key correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +3 (rust_perf +1 entries_102 the wal-bulk-write valve + sec +2 the graphicle pair; the 2 rust_perf faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (rust_perf entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (rust_perf entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — six measurement-honesty rules; the bounded-channel face count-neutral); prior Batch 412: +7 (kernel +1 entries_gpu_168 the route-bound rule + rust_perf +4 entries_99 the mlxfast staged pool + sec +2 the retired-mode refusal + the envelope tripwire, Plan 411 / Research 445, 0c7c3923 — the per-step candidate dropped at dedup); prior Batch 411: +4 (kernel entries_gpu_167, the four mlx residual slices — B410's staged leads, Plan 410 / Research 444; prior Batch 410: +6 (kernel entries_gpu_166, the vendored-mlx conv/reduce slice, Plan 409 / Research 449 — winograd mma-chain + admission-floor + atomic-elision + tile-hoist + nan-preflight + logical-bitcast; the 5 faces count-neutral); prior Batch 409: +2 (kernel entries_gpu_165, the Prism fork ternary-quant family residue, Plan 408 / Research 442 — min-max-range-scale-asymmetric-block-codec + offset-block-dot-block-sum-dp4a-correction; the 3 faces count-neutral); prior: Batch 408: +3 (rust_perf entries_98, the TKCC road-blog transcription, Plan 407 — 3 measurement-honesty rules; the 5 kernel faces count-neutral); prior: Batch 407: +1 (rust_perf entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441; the 8 faces count-neutral); prior: Batch 404: +4 (kernel entries_gpu_164, the mlx #4927 cuda-window-sdpa pack, Plan 403 / Research 438: windowed-parameter-nyi-gate-forces-full-work-fallback + slice-operand-to-window-before-kernel + dependency-version-known-wrong-window-refusal + fused-vjp-ungeneric-direction-falls-back-not-throw; the 2 faces count-neutral); prior: Batch 402: +5 (kernel +2 entries_gpu_163 the mlxfast-27b delta residue + rust_perf +2 entries_96 + sec +1 the deny-list rule, Plan 402 / Research 437); prior: Batch 401: +2 (ane +1 the procedure-bank wrong-API-twin + rust_perf +1 entries_95 the lane-split bar law, Plan 401 / Research 434's two staged candidates); prior: Batch 400: +2 (kernel entries_gpu_162 the mvm distill, Plan 400 / Research 435 — version-snapshot-reader-before-next-publisher + parked-waiters-release-off-worker, Bobliuuu/mvm @ 60c42deb; the entries_74 face count-neutral); prior: Batch 399: +10 (ane +8 the mlx-serve ANE seed wave M1–M8, rust_perf +2 entries_94, Plan 399 / Research 432 §Queue slice 2; the 2 count-neutral faces on first-layer-ahead-submission + ane-prediction-gap); prior: Batch 398: +10 (kernel +8 entries_gpu_161 the mlx-serve return-visit delta, rust_perf +1 entries_93, sec +1 the mdns DiscoveryEgress seed, Plan 398 / Research 432); prior: Batch 380: +1 kernel (entries_gpu_160, the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta — the 8-GB tier's expert-miss lane dispatcher; the 3 faces count-neutral); prior: Batch 379: +3 kernel (entries_gpu_159, the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429; the 3 faces count-neutral); prior: Batch 378: +2 perf (entries_92, the humanfia pair distill) +1 sec (agent-child-unsandboxed-account-authority); prior: Batch 377: +2 perf (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428); prior: Batch 373: +2 perf (entries_90, the cargo-atlas pair) +2 sec (the cargo-atlas pair); prior: Batch 376: +2 perf (entries_89) +7 ane (the anemll wave); prior: Batch 375: +5 perf (entries_88) +1 sec (per-item-bound; the in-notes face count-neutral); prior: Batch 374: +4 perf (entries_87, the laya re-distill, Plan 390 / Research 425) +2 sec (the laya serving-boundary pair; the 2 faces count-neutral); prior: Batch 372: +4 perf (entries_86, the infinity tokio-family distill, Plan 310 / Research 349; the 2 faces count-neutral; STALE-PIN REPAIR: this total read 1707 through B371-R1's +1 — the batch moved the corpus without re-pinning here, repaired to the measured truth 1708, +4 = 1712); prior: Batch 370: +4 kernel (entries_gpu_158, the mlx-learn distill, Plan 383 / Research 415; the 2 faces count-neutral) +1 sec (clamp-emits-tail-error-term, suggest-only Numerics); prior: Batch 369: +6 perf (the sybil inference-optimisation-skill distill, entries_84, Plan 384 / Research 417; the 3 faces count-neutral); prior: Batch 368: +2 perf (the kache build-cache distill, Plan 382 / Research 414; the 3 faces count-neutral); prior: Batch 367: +3 perf +2 sec (the opal harness transcription, Plan 381 / Research 413); prior: Batch 366: +5 sec (the rounding-bugs numerics transcription, Plan 380 / Research 412; the R6 face count-neutral); prior: Batch 365: +6 perf (entries_81, the hydradb SECOND storage tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 perf (entries_80, the hydradb distill first tranche, Plan 379 / Research 411); prior: Batch 363: +4 perf (entries_79, the hotpath.rs CI-benchmarking blog quartet, Plan 374 / Research 407); prior: Plan 377: +6 (ane seed, Research 409 R1–R6) + Batch 362: +8 kernel (entries_gpu_157) +1 perf (entries_78) over 1654 — Batch 361: rust_perf +3 (entries_77, the polars staged-leads conversion, Plan 372 / Research 405 residue); prior: Batch 360: rust_perf +2 (entries_76, the polars revisit #2 delta, Plan 371 / Research 405); prior: Batch 359: rust_perf +5 (the ajika persistent-incrementality family, entries_75, Plan 370 / Research 403); prior: Batch 353: sec +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397); prior: Batch 352: sec +4 (the LoNE ANE-numerics four, Plan 362 / Research 395); prior: Batch 358: rust_perf +5 (the splash lane-B ANE/host five, entries_74, Plan 369 / Research 345 lane B); prior: Batch 355: rust_perf +4 (the sglang unified-memory distill, entries_73, Plan 365 / Research 399); prior: Batch 354: kernel +3 (the sgl-muse-mega code-cache + cross-step-routing distill, Plan 364 / Research 398); prior: Batch 356: rust_perf +4 (entries_72, the r/rust AI-appeasement quartet, Plan 366 / Research 400); prior: Batch 357: kernel +2 (the moeshift distill, Plan 367 / Research 401); prior: Batch 351: sec +5 (the foxguard distill, Plan 361 / Research 394); prior: Batch 350: sec +5 (the 0sec distill, Plan 356 / Research 388); prior: Batch 349: rust_perf +2 (entries_71, Plan 360 / Research 393); prior: Batch 348: clippy +2 (approx_constant + useless_vec — the P111 + P112 corpus gaps, plan 359); prior: Batch 347: clippy +1 (let_unit_value — the P120 rulewright-miss trio, plan 358); prior: plan 354: clippy +2 (the doc-section pair, the Bench-141 dual-evidence heads); prior: Batch 345: perf +5 (entries_70, the LocalSR distill, Plan 357 / Research 389) + sec +1 (the execution-artifact trust ladder) + kernel +1 (entries_gpu_154, the backend acceptance gate); prior: Batch 343: perf +2 (entries_69, the sccache cache-layer pair, Plan 355 / Research 387); prior: Batch 342: sec +2 (the harness-adapters pair, Plan 352 / Research 385); prior: Batch 341: kernel +2 (entries_gpu_153) + perf +1 (entries_68, the metal-graph pair + the measurement-honesty rule, Plan 350 / Research 383); prior: Batch 340: perf +2 (entries_67) + sec +2 (the SPILLWAY pair, Plan 349 / Research 381); P118: clippy +3 (plan 353) // // prior Batch 510 (+6: perf 632->638 entries_162 ×6 — the rebasedinc/subrosa distill rust_perf half, Plan 488 / Research 516: stat-settled-re-verification [the GOAT-cell lead, bench 187] + verify-reuse-flaky-vs-unobserved-typing + cross-process-admission-two-regime + generation-adjacent-page-delta + turn-budget-amortized-clock + deferred-value-digest; 2 drops → sec batch 512 + the entries_93 face; the R1 cell bench 187, verdict gate at the landing) // prior Batch 509 (+7: perf 627->632 entries_161 ×5 — the ttsort ct-SIMD sorting-network distill, Plan 489 / Research 517; sec 138->140 entries_06 ×2 — the CT pair) // prior Batch 508 (+4: perf 624->627 entries_160 x3 — the mlx-serve v26.12.3 delta rust_perf half, Plan 487 / Research 515; sec 137->138 entries_05 hangup-kills-process-group-not-only-shell) ← Batch 507 (+2: kernel 1214->1216 entries_gpu_196 x2 — the 12-13c delta-sweep staged rows, Plan 485: output-channel-split-recurrence-bit-exact [G, tensorfold @ 3a4422ec — the parallel-V bit-exact GDN channel-axis decomposition law] + fail-closed-page-pool-tlb-flush-before-remap [A, tensorfold @ a34917a6+729eaf33+af82774f — the HIP VMM flush-gate + ownership-whole cluster]; +2 count-neutral faces on gpu_01 gqa + rust_perf entries_135; fixtures b507 6/6 standalone debug AND -O) // prior Batch 506 (+1: rust_perf 623->624 entries_159 — the ryhl re-distill testing-visibility rule multithreaded-runtime-absorbs-blocking-tasks-in-tests [measurement-honesty], Plan 484 / Research 512, verdict 567a60b6 AGREE) // prior Batch 505 (+1: rust_perf 622->623 entries_158 — the pdiffley tokio mutex-choice lock-CHOICE rule std-mutex-default-in-async-compile-enforced-guard-scope [concurrency, decision content, suggestion-only NotBenchable-by-domain], Plan 483 / Research 511, verdict 1e46263c AGREE; the 2 faces count-neutral) // prior Batch 504 (+3: kernel 1211->1214 entries_gpu_195 x3 — the 12-13 staged-leads kernel slice, Plan 482: likely-uniform-branch-loop-hint-skips-speculative-pre [D, cubecl @ 6ef45d13 #2454] + routed-slot-index-width-covers-global-slot-domain [O, llamacpp @ b7eeced2 #34505] + narrow-consumer-chain-fuses-into-on-chip-producer-epilogue [C, llamacpp @ 8612d68 #34506]; the 4 faces count-neutral) // prior solo lane II 2026-12-12 (+1: clippy 121->122 needless_raw_string_hashes — the post-mining-intake head, the sec entries_04 measured gap) ← Batch 503 slice 1 (+4: shader 19->23 — the SmartImposter impostor family, Plan 481 / Research 509; the SP3 face count-neutral, the standalone-rule promotion refused at verdict r1) ← Batch 502 (+6: rust_perf 616->622 entries_157 ×6 — the foil bitmap-morphology distill, Plan 480 / Research 508) ← Batch 501 slice 2 (+10: rust_perf 611->616 entries_156 ×5 — the webgpu-virtual-mesh rust_perf half; sec 136->137 pool-tail-guard-deliberate-overread; shader 15->19 the webgpu-virtual-mesh shader half ×4; all Plan 479 / Research 507) ← Batch 501 (+6: kernel 1205->1211 entries_gpu_194 ×6 — the webgpu-virtual-mesh WGSL culling slice, Plan 479) ← Batch 500 (+3: kernel 1204->1205 entries_gpu_193 ×1 + rust_perf 610->611 entries_155 ×1 + sec 135->136 ×1 — the 12-12b delta-sweep pool slice, Plan 477) // prior Batch 499 (+4: kernel 1201->1204 entries_gpu_192 ×3 + rust_perf 609->610 entries_154 ×1 — the B497/B498 remainder pool slice, Plan 476) // prior Batch 498 (+1: kernel 1200->1201 entries_gpu_191 — in-graph-moe-cache-lookup-and-fill, the in-graph expert-cache lookup+fill law, Plan 475) // prior Batch 497 (+1: kernel 1199->1200 entries_gpu_190 — the fusion reuse-admission law, Plan 474) // prior Batch 496 (+1: kernel 1198->1199 entries_gpu_189 (+1: kernel 1198->1199 entries_gpu_189 — the group-limited route admission, Plan 473 / Research 505) // prior Batch 495 (+3: rust_perf 606->609 entries_153 — the egui/epaint UI-render transcription, Plan 450 / Research 484) // prior Batch 494 (+4: kernel 1194->1198 entries_gpu_188 — the 11-13 kernel remainder slice, Plan 472) // prior Batch 492 (+2: rust_perf 604->606 entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471; kernel static 1192) (+2: rust_perf 604->606 entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471; kernel static 1192) ← Batch 490 (+4: rust_perf 601->604 entries_151 + kernel 1191->1192 entries_gpu_186 — the Tsuki batch, Plan 469 / Research 502) ← Batch 491 (+2 rust_perf 599->601) // Batch 491 (+2: rust_perf 599->601 entries_150 — the forge window-pool batch, Plan 470 / Research 501's window rows, faces count-neutral) ← Batch 489 (+4: rust_perf 597->599 entries_149 + sec 133->135 — the forge v0.2.0 corpus batch, Plan 468 / Research 501) ← Batch 488 (+2 sec 131->133, R1 upstream-path-value-validate-encode-before-request + R2 middleware-shared-state-constructed-once — the cratesio-mcp distill, Plan 467 / Research 500) ← the B486 landing already counted (rust_perf 596->597, entries_148 — the Pixel-port measured-GOAT distill, Plan 465 / Research 497; this pin read 2126 = the pre-B488 total) ← Batch 487: +3 (sec 128->131, R1 excluded-sumexp-complement-cancellation + R2 unix-socket-owner-only-three-layer + R3 warned-decode-second-fill-sentinel-agreement — the 11-13 delta-sweep pool sec slice, vllm @ 61968a50 + tensorfold @ 4be8a265/a0da83b4 Apache-2.0, Plan 466) ← Batch 485: +4 (kernel 1187->1191, entries_gpu_185, the tensorfold quartet, Plan 464 / Research 498) ← Batch 483: +3 (perf 595->596 entries_147 + sec 126->128, the flint distill); prior Batch 482: +2 (perf 594->595 entries_146 + sec 125->126 the constructor-validation rule — the prometheus/client_rust metrics-client distill, Plan 461 / Research 495) // Batch 481: +4 (rust_perf 590->594, entries_145 — the magnitude distill, Plan 460 / Research 494) // Batch 480: +5 (kernel 1182->1187 entries_gpu_184 — the merlin distill, Plan 459 / Research 493) ← Batch 479: +6 (kernel 1176->1182 entries_gpu_183 — the nefon serving-engine distill, Plan 458 / Research 492) ← Batch 478: +3 (perf 587->590 entries_144 — the vllm Rust metrics write-path transcription, Plan 457 / Research 491) ← Batch 476: +1 (perf 582->583 entries_142 — the approx_powf follow-up, Plan 455) ← Batch 475: +5 (perf 577->582 entries_142 — the tiny-skia UI-render transcription, Plan 454 / Research 489, faces count-neutral) ← Batch 474 T2: +11 (kernel 1169->1176 entries_gpu_182 + perf 573->577 entries_141, faces count-neutral) ← Batch 474: +8 (perf 566->573 entries_140 + sec 124->125 deletion-fence — the perence tranche 1, Plan 452 / Research 486) // Batch 471: +4 (perf 562->566 entries_139 — the Slint SoftwareRenderer batch, Plan 449 / Research 483) // Batch 470: +3 (perf 559->562 entries_138 — the vello batch, Plan 448 / Research 482) // Batch 469: +1 (perf 558->559 entries_137 — the blit batch, Plan 446 / Research 479) // Batch 468: +3 (perf 555->558 entries_136 — the MFlashKV mini-batch, Plan 447 / Research 481) // Batch 467: +8 (perf 547->555 entries_135 x8 — the vLLM KV-offload distill pool Batch 7, Plan 445 / Research 478) ← Batch 466: +9 (perf 538->547 entries_134 x9 — the vLLM KV-offload distill pool Batch 6, Plan 445 / Research 478) ← Batch 465: +8 (perf 530->538 entries_133 x8 — the vLLM KV-offload distill pool Batch 5, Plan 445 / Research 478: the B-tier remainders, ALL suggestion-only NotBenchable, fixtures b465_perf 32/32 standalone debug AND -O) // Batch 464: +8 (perf 522->530 entries_132 x8 — the vLLM KV-offload distill pool Batch 4, Plan 445 / Research 478: the B+ tier remainders, ALL suggestion-only NotBenchable, fixtures b464_perf 30/30 standalone debug AND -O) Batch 463: +6 (perf 516->522 entries_131 x6 — the vLLM KV-offload distill pool Batch 3, Plan 445 / Research 478: FOUR benchable GOAT cells two-run ParetoDominant + the count-neutral rider face on entries_128) // Batch 462: +7 (perf 509->516 entries_130 x7 — the vLLM KV-offload distill pool Batch 2, Plan 445 / Research 478) // Batch 461: +6 (perf 503->509 entries_129 x6 — the vLLM KV-offload distill pool Batch 1, Plan 445 / Research 478) // Batch 460: +5 (perf 501->503 entries_128 x2 + kernel 1167->1169 entries_gpu_181 x2 + sec 123->124 the marker-compensation rule — the 12-02 delta-sweep pool slice B, Plan 444) // Batch 459: +6 (perf 500→501 entries_127 + kernel 1165→1167 entries_gpu_180 ×2 + sec 121→123 the tensorfold pair ×2 — the 12-02 delta-sweep pool slice A, Plan 443) // Batch 458: +5 (perf 495→500, entries_126 — the meshoptimizer mesh-processing family seed, Plan 442 / Research 475, ALL suggestion-only NotBenchable) // Batch 457: +3 (perf 492→495, entries_125 — the dial9 allocator-contention + thresher transcription, Plan 441 / Research 474) // Batch 456: +2 (perf 490→492, entries_124 — the stateright transcription, Plan 440 / Research 473) // solo lane 2026-12-05: +1 (clippy needless_option_as_deref) // Batch 455: +1 (kernel 1164->1165, entries_gpu_179 — the InferenceForge tranche, Plan 375 / Research 408) ← Batch 454: +3 (perf 488→490 entries_123 + sec 120→121 R1 fts-query-dsl-term-requote, the leviathan transcription — Plan 306 / Research 343) ← Batch 453: +2 (perf 486->488 entries_122, the workerd/DO transcription, RESUMED — Plan 438 / Research 471) <- Batch 452: +5 (perf 482->486 entries_121, the Rivet Actors transcription — Plan 439 / Research 472 + sec 119->120 R4 egress-clients-built-at-one-construction-site) ← Batch 450 remainder: +6 (shader 9->15, the glsl-studies R2-R8 — Plan 437 / Research 470) ← prior slice: +1 (pow-square-undefined-negative-base, R1) ← Batch 447: +2 (perf 473->474 entries_119 + sec 118->119 the R4 guard rule — Plan 385 / Research 418, the codegraph remainder) ← Batch 446: +3 (perf 470->473, entries_118, the turso distill — Plan 435 / Research 468) + the B445 en-route repair +7 (ane 22->29, the direct-framework wave, Plan 434 — B445's one-landing missed this pin); prior Batch 444: +4 (kernel 1160->1164, entries_gpu_178 — the mlx PR #5017 block-FP8 tranche, Plan 427 / Research 459; prior Batch 443: +1 (kernel 1159->1160, entries_gpu_177 — the uzu `exp/ane` tranche, Plan 423 / Research 455); prior Batch 442: +2 (kernel 1157->1159, entries_gpu_176 — the RES dLLM-serving transcription, Plan 431 / Research 464); prior Batch 441 (Plan 428 / Research 460): +5 (perf 465->470, entries_117 — the open-daytona sandbox-pool transcription); prior Batch 440 (Plan 430 / Research 462): +9 (perf 456->465, entries_116 — the git-coworktree CoW-worktree transcription); prior Batch 431 (Plan 424 / Research 456): +4 (perf 452->456, entries_115 — the kumo-engine diskgraph transcription: R1 packed-temporal-range-search-key BENCHABLE + R2/R3/R4 io suggestion-only; 6 count-neutral faces) // Batch 439 ← Batch 439 (Plan 433 / Research 466): +6 (perf 449->452, entries_114 — the nvdriver kernel-init/hygiene distill, QuixiAI/nvdriver @ faf69d52: R1 zero-repr-valid-in-place-init-state-design + R2 static-template-byte-copy-preserves-padding-no-fcns + R3 no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill, all layout suggestion-only NotBenchable-by-domain; sec 115->118: slot-token-serial-epoch-stale-foreign-refusal + device-live-resource-no-freeing-drop-quiescence-close [DropLeak #4] + wire-decode-bounded-fieldwise-never-caller-pointer; fixtures b439 + b439_sec standalone debug AND -O) || prior Batch 438 (Plan 432 / Research 465): +6 (perf 443->449, entries_113 — the unkernel kwemu distill, pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12: rne-host-op-fast-path-with-exact-flag-derivation [arithmetic BENCHABLE, bench_spec pre-registered] + 5 suggestion-only NotBenchable-by-domain) ← Batch 437 (Plan 421 / Research 463): +3 (kernel 1154->1157, entries_gpu_175) ← Batch 436 (Plan 429 / Research 461): +3 (sec 113->115, perf 442->449) ← Batch 432: +3 (rust_perf entries_111, the everystate distill, Plan 425 / Research 457 — mattzcarey/everystate @ 68d7036b405b: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, ALL suggestion-only NotBenchable-by-domain); prior Plan-421 sec tranche (e07965c9, zed-5426a3b4@amo): +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type + two-sided-encoded-magnitude + magic-anchor-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT transcription-only; the lane's corpus string landed with mangled escape sequences that broke the lib build — repaired 2026-11-28 zed-r1262@amo, escapes joined + the pin moved to the measured truth here; the lane's kernel + rust_perf tranches + gates remain LIVE-LEASED, zed-5426a3b4@amo exp 2026-12-01T01:00Z); prior Batch 430: +1 (kernel_opt entries_gpu_174, the omarchy-mlx Vulkan barrier-scope distill, Research 433 — joshuaswarren/omarchy-mlx @ 52ac565 PR 604 MIT fork-local: the narrow compute-to-compute dispatch barrier, NotBenchable-by-domain; the census face count-neutral); prior Batch 429: +3 (rust_perf entries_110, the hunch eg2cpu distill, Plan 311 / Research 350 — undrgrnd-labs/hunch @ 22cf73010b0d: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, ALL suggestion-only NotBenchable-by-domain); prior Batch 426: +7 (rust_perf entries_109, the resin serving-engine conversion, Plan 294 / Research 328); Batch 427: +16 (kernel_opt entries_gpu_173 ×9 + rust_perf entries_108 ×7 — the pico-dgx-ds4 engine distill, Plan 420 / Research 454, Picom-code/pico-dgx-ds4 @ 922dddb1, ALL suggestion-only NotBenchable-by-domain; fixtures b427 43/43 + b427_perf 11/11 standalone pre-entry; the faces F1/F3/F5/F7/F9/F10/F11/F12 count-neutral on their OWNERS); prior Batch 425: +5 (kernel_opt entries_gpu_172 ×4 + rust_perf entries_106 ×1 — the ThunderKittens 2.0 distill, Plan 419 / Research 453, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT, ALL suggestion-only NotBenchable-by-platform; faces F1-F3 count-neutral on the B417/B323/B137 owners; fixtures b425 15/15 standalone pre-entry); prior Batch 424: +5 (sec — the on-chain ledger state-machine family, Plan 418 / Research 452, lean-svm @ dd409de0 + percolator @ afdadeca; fixtures b424_sec 5×4 arms standalone pre-entry); prior Batch 423: +5 (sec — tranche B, Plan 417 / Research 451, trufflehog + semgrep-rules + strix + SkillSpector + nuclei); prior Batch 422: +5 (sec — the security-tools sweep tranche A, Plan 417 / Research 451); prior Batch 421: +7 (kernel_opt entries_gpu_171, the cuda-async non-reactor residue — the B419 T0b staged lane, Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; ALL suggestion-only NotBenchable; the leak.rs funnel folded into the memoized handoff; 5 faces DROPPED unverifiable; the T6 emit-status rule rode per Issue 260); prior Batch 420: +5 (sec entries — the ARTEX transcription, Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only; fixtures b420_sec 20 arms standalone pre-entry); prior Batch 419: +4 (kernel_opt entries_gpu_170, the cuda-async completion-reactor transcription, Plan 415 / Research 450, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; +2 count-neutral faces on gpu_148 + gpu_111); prior Batch 417: +4 (kernel_opt +3 entries_gpu_169 + rust_perf +1 entries_105, Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e); prior Batch 418: +1 rust_perf (entries_104, exact-accumulation-via-operand-mantissa-bound, Plan 414 / Research 449); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 rust_perf (entries_103 — 3 BENCHABLE: sort-key-lazy-when-comparisons-per-item-low + in-loop-interior-remove-single-pass-fold + opaque-call-out-of-line-protects-caller-hot-state; 3 NotBenchable: chain-follow-depth-cap + explicit-stack-dfs-ancestor-set-exit-marker + stat-once-per-path; the R1 demote face + 7 faces count-neutral + T2b sort-by-key correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +3 (rust_perf +1 entries_102 the wal-bulk-write valve + sec +2 the graphicle pair; the 2 rust_perf faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (rust_perf entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (rust_perf entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — six measurement-honesty rules; the bounded-channel face count-neutral); prior Batch 412: +7 (kernel +1 entries_gpu_168 the route-bound rule + rust_perf +4 entries_99 the mlxfast staged pool + sec +2 the retired-mode refusal + the envelope tripwire, Plan 411 / Research 445, 0c7c3923 — the per-step candidate dropped at dedup); prior Batch 411: +4 (kernel entries_gpu_167, the four mlx residual slices — B410's staged leads, Plan 410 / Research 444; prior Batch 410: +6 (kernel entries_gpu_166, the vendored-mlx conv/reduce slice, Plan 409 / Research 449 — winograd mma-chain + admission-floor + atomic-elision + tile-hoist + nan-preflight + logical-bitcast; the 5 faces count-neutral); prior Batch 409: +2 (kernel entries_gpu_165, the Prism fork ternary-quant family residue, Plan 408 / Research 442 — min-max-range-scale-asymmetric-block-codec + offset-block-dot-block-sum-dp4a-correction; the 3 faces count-neutral); prior: Batch 408: +3 (rust_perf entries_98, the TKCC road-blog transcription, Plan 407 — 3 measurement-honesty rules; the 5 kernel faces count-neutral); prior: Batch 407: +1 (rust_perf entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441; the 8 faces count-neutral); prior: Batch 404: +4 (kernel entries_gpu_164, the mlx #4927 cuda-window-sdpa pack, Plan 403 / Research 438: windowed-parameter-nyi-gate-forces-full-work-fallback + slice-operand-to-window-before-kernel + dependency-version-known-wrong-window-refusal + fused-vjp-ungeneric-direction-falls-back-not-throw; the 2 faces count-neutral); prior: Batch 402: +5 (kernel +2 entries_gpu_163 the mlxfast-27b delta residue + rust_perf +2 entries_96 + sec +1 the deny-list rule, Plan 402 / Research 437); prior: Batch 401: +2 (ane +1 the procedure-bank wrong-API-twin + rust_perf +1 entries_95 the lane-split bar law, Plan 401 / Research 434's two staged candidates); prior: Batch 400: +2 (kernel entries_gpu_162 the mvm distill, Plan 400 / Research 435 — version-snapshot-reader-before-next-publisher + parked-waiters-release-off-worker, Bobliuuu/mvm @ 60c42deb; the entries_74 face count-neutral); prior: Batch 399: +10 (ane +8 the mlx-serve ANE seed wave M1–M8, rust_perf +2 entries_94, Plan 399 / Research 432 §Queue slice 2; the 2 count-neutral faces on first-layer-ahead-submission + ane-prediction-gap); prior: Batch 398: +10 (kernel +8 entries_gpu_161 the mlx-serve return-visit delta, rust_perf +1 entries_93, sec +1 the mdns DiscoveryEgress seed, Plan 398 / Research 432); prior: Batch 380: +1 kernel (entries_gpu_160, the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta — the 8-GB tier's expert-miss lane dispatcher; the 3 faces count-neutral); prior: Batch 379: +3 kernel (entries_gpu_159, the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429; the 3 faces count-neutral); prior: Batch 378: +2 perf (entries_92, the humanfia pair distill) +1 sec (agent-child-unsandboxed-account-authority); prior: Batch 377: +2 perf (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428); prior: Batch 373: +2 perf (entries_90, the cargo-atlas pair) +2 sec (the cargo-atlas pair); prior: Batch 376: +2 perf (entries_89) +7 ane (the anemll wave); prior: Batch 375: +5 perf (entries_88) +1 sec (per-item-bound; the in-notes face count-neutral); prior: Batch 374: +4 perf (entries_87, the laya re-distill, Plan 390 / Research 425) +2 sec (the laya serving-boundary pair; the 2 faces count-neutral); prior: Batch 372: +4 perf (entries_86, the infinity tokio-family distill, Plan 310 / Research 349; the 2 faces count-neutral; STALE-PIN REPAIR: this total read 1707 through B371-R1's +1 — the batch moved the corpus without re-pinning here, repaired to the measured truth 1708, +4 = 1712); prior: Batch 370: +4 kernel (entries_gpu_158, the mlx-learn distill, Plan 383 / Research 415; the 2 faces count-neutral) +1 sec (clamp-emits-tail-error-term, suggest-only Numerics); prior: Batch 369: +6 perf (the sybil inference-optimisation-skill distill, entries_84, Plan 384 / Research 417; the 3 faces count-neutral); prior: Batch 368: +2 perf (the kache build-cache distill, Plan 382 / Research 414; the 3 faces count-neutral); prior: Batch 367: +3 perf +2 sec (the opal harness transcription, Plan 381 / Research 413); prior: Batch 366: +5 sec (the rounding-bugs numerics transcription, Plan 380 / Research 412; the R6 face count-neutral); prior: Batch 365: +6 perf (entries_81, the hydradb SECOND storage tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 perf (entries_80, the hydradb distill first tranche, Plan 379 / Research 411); prior: Batch 363: +4 perf (entries_79, the hotpath.rs CI-benchmarking blog quartet, Plan 374 / Research 407); prior: Plan 377: +6 (ane seed, Research 409 R1–R6) + Batch 362: +8 kernel (entries_gpu_157) +1 perf (entries_78) over 1654 — Batch 361: rust_perf +3 (entries_77, the polars staged-leads conversion, Plan 372 / Research 405 residue); prior: Batch 360: rust_perf +2 (entries_76, the polars revisit #2 delta, Plan 371 / Research 405); prior: Batch 359: rust_perf +5 (the ajika persistent-incrementality family, entries_75, Plan 370 / Research 403); prior: Batch 353: sec +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397); prior: Batch 352: sec +4 (the LoNE ANE-numerics four, Plan 362 / Research 395); prior: Batch 358: rust_perf +5 (the splash lane-B ANE/host five, entries_74, Plan 369 / Research 345 lane B); prior: Batch 355: rust_perf +4 (the sglang unified-memory distill, entries_73, Plan 365 / Research 399); prior: Batch 354: kernel +3 (the sgl-muse-mega code-cache + cross-step-routing distill, Plan 364 / Research 398); prior: Batch 356: rust_perf +4 (entries_72, the r/rust AI-appeasement quartet, Plan 366 / Research 400); prior: Batch 357: kernel +2 (the moeshift distill, Plan 367 / Research 401); prior: Batch 351: sec +5 (the foxguard distill, Plan 361 / Research 394); prior: Batch 350: sec +5 (the 0sec distill, Plan 356 / Research 388); prior: Batch 349: rust_perf +2 (entries_71, Plan 360 / Research 393); prior: Batch 348: clippy +2 (approx_constant + useless_vec — the P111 + P112 corpus gaps, plan 359); prior: Batch 347: clippy +1 (let_unit_value — the P120 rulewright-miss trio, plan 358); prior: plan 354: clippy +2 (the doc-section pair, the Bench-141 dual-evidence heads); prior: Batch 345: perf +5 (entries_70, the LocalSR distill, Plan 357 / Research 389) + sec +1 (the execution-artifact trust ladder) + kernel +1 (entries_gpu_154, the backend acceptance gate); prior: Batch 343: perf +2 (entries_69, the sccache cache-layer pair, Plan 355 / Research 387); prior: Batch 342: sec +2 (the harness-adapters pair, Plan 352 / Research 385); prior: Batch 341: kernel +2 (entries_gpu_153) + perf +1 (entries_68, the metal-graph pair + the measurement-honesty rule, Plan 350 / Research 383); prior: Batch 340: perf +2 (entries_67) + sec +2 (the SPILLWAY pair, Plan 349 / Research 381); P118: clippy +3 (plan 353)
    }

    #[test]
    fn empty_history_is_an_honest_zero() {
        let dir = std::env::temp_dir().join(format!("refine_health_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("tmpdir");
        let (c, f, k, r, last) = fixer_history(&dir);
        assert_eq!((c, f, k, r, last.is_none()), (0, 0, 0, 0, true));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_trainer_store_is_the_honest_zero() {
        let dir = std::env::temp_dir().join(format!("refine_health_test2_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("tmpdir");
        let m = trainer_memory(&dir);
        assert!(!m.store_exists);
        assert_eq!(m.wal_bytes, 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn renderers_name_the_lane_and_the_pointers() {
        let mem = TrainerMemory {
            store_exists: false,
            wal_bytes: 0,
            segment_count: 0,
            oldest_seg: None,
            newest_seg: None,
        };
        let corpus = TrainerCorpus {
            epoch: Some(2971),
            shape_line: Some("corpus: 74 rules — clippy 74".into()),
            epochs_installed: 15,
            oldest_epoch: Some(2957),
            newest_epoch: Some(2971),
        };
        let t = render_trainer(false, &mem, &corpus, false);
        assert!(t.contains("trainer lane"), "{t}");
        assert!(t.contains("memory-only"), "{t}");
        assert!(t.contains("epoch 2971"), "{t}");
        assert!(t.contains("2957→2971"), "{t}");
        assert!(t.contains("loop:"), "{t}");
        let empty = TrainerCorpus {
            epoch: None,
            shape_line: None,
            epochs_installed: 0,
            oldest_epoch: None,
            newest_epoch: None,
        };
        let t2 = render_trainer(false, &mem, &empty, false);
        assert!(t2.contains("no lease cache yet"), "{t2}");
        let f = render_fixer(&FixerView {
            version_lines: &["cargo-refine 0.0.0".into()],
            corpus_line: &corpus_counts_line(),
            campaigns: 0,
            findings: 0,
            kept: 0,
            reverted: 0,
            last: None,
            misses: 0,
            network_line: None,
            rate: Some((7, 10, 70, 30)),
        });
        assert!(f.contains("fixer lane"), "{f}");
        assert!(f.contains("70%"), "{f}");
        assert!(f.contains("~30% unfixed"), "{f}");
    }

    #[test]
    fn fixer_rate_denominator_law() {
        // A history with zero fix-set citations yields None (never a fake 0%).
        let dir = std::env::temp_dir().join(format!("refine_health_rate_{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".refine")).expect("tmpdir");
        assert_eq!(fixer_rate(&dir), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
