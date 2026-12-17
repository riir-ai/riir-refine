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
        assert!(line.contains("perf 694"), "{line}"); // Batch 547: +1 (entries_180 — side-output-capture-gated-on-consumer-retention-window [dispatch, B−] — Plan 542 T3, the oxil T2 residue R-B row; the capture gate on the consumer retention window, usize::MAX default = never capture; kin gpu_04 compose) prior // Batch 546: +2 (entries_179 — the oxil T2 residue R-A + R-C rows, Plan 542 T2: commit-width-keyed-on-consumer-emission [concurrency] + position-carrying-windowed-cache-skip-span-invalidates-never-bridges [concurrency, correctness-bearing]; both suggestion-only NotBenchable-by-domain; face-or-rule adjudication vs entries_177 discharged in-rule per the kinship note) prior // Batch 545: +1 (entries_178 — busy-actor-defers-synchronous-recovery-to-job-boundary, Plan 542 T1 — the oxil T2 residue head row) prior // Batch 544: +2 (entries_177 — the oxil distill rust_perf half, Plan 520 / Research 520: deferred-drafter-state-sync [concurrency] + content-zone-bandwidth-invariant-drafter-selection [dispatch]; ALL suggestion-only NotBenchable-by-domain; faces count-neutral on gpu_01/gpu_111/gpu_158/sec entries_02/entries_145) prior Batch 541: +1 (entries_176 — fence-effect-attributed-by-equal-delay-control, Plan 540 / Research 540) prior Batch 503 slice 2: +2 (entries_175 — the SmartImposter impostor-family rust_perf half, Plan 481 / Research 509: lod-state-hysteresis-rebuild-on-change [caching] + field-split-bc-blocks-over-container-formats [io]; the RP2 outcome is the count-neutral FACE on entries_98) prior Batch 529: +5 (entries_174 — the mlx-serve PR-1692 delta batch rust_perf half, Plan 526: tombstone-o1-drop-next-bind-coalescing-compaction [concurrency] + shared-prefix-freeze-read-only-private-tail-hardware-threshold [caching] + same-tick-commit-selection-newest-to-oldest-individually-sized [caching] + memory-hold-liveness-gated-refuse-when-nothing-live [concurrency, the T1 re-promotion] + provisional-append-scratch-commit-on-outcome [caching]; faces x3 count-neutral on gpu_148/gpu_126/gpu_97) prior: Batch 527: +3 (entries_173 — the qwen-native distill rust_perf half, Plan 523: maddubs-dot-127-headroom [simd] + batch-keyed-gemv-reduction-unroll-vs-weight-tile [simd, the GOAT lead] + matched-output-paired-ab-truncation-control [measurement-honesty]; faces ×8 count-neutral) prior: Batch 525: +4 (entries_172 — the 12-14c staged pool REMAINDER, Plan 501: occupancy-derived-splitk-with-smem-fit-loop + streaming-tool-name-emits-before-arguments-validation + stage-memory-fit-binds-whole-model-plan + test-operands-backed-like-production) prior: Batch 524: +2 (entries_171 — the 12-14c staged pool HEAD slice, Plan 500: request-pins-on-shared-cache-entries-release-on-drop + transform-settings-in-content-cache-key) prior: Batch ~522: +1 (entries_170
        assert!(line.contains("kernel 1257"), "{line}"); // Batch 543: +1 (entries_gpu_212 — the omlx PR #6203 sampled-batch verify delta, Plan 521 / Research 521: sampler-kind-homogeneous-batched-verify-masked-fallback joins Dispatch [B−]; faces F1/F2 count-neutral on gpu_183/gpu_123) prior: Batch 541: +3 (entries_gpu_211 — the Lachesis PTX-semantics batch, Plan 540 / Research 540) prior: Batch 538: +4 (entries_gpu_210 — the SoloSpec LoRA-self-speculation batch, Plan 538 / Research 538: prediction-carry-verifier-topk-seeds-next-draft joins Dispatch [B] + block-shared-moe-draft-routing-depth-decay-reserve joins MoeDispatchBackward [B−] + draft-pass-sparse-tiles-from-verify-toplogits joins MemoryAccess [B−] + depth-marginal-tree-parent-conditioned-rescore joins Dispatch [B−]; faces ×2 count-neutral on gpu_173 + sec entries_09; NVlabs/SoloSpec @ aa145d6d MIT+Apache-2.0, T0 clone HEAD == pin EXACT) prior Batch 503 slice 2: +2 (entries_gpu_209 — the SmartImposter impostor-family kernel half, Plan 481 / Research 509: two-pass-atomic-depth-id-point-raster joins Compute [B] + tile-relative-quantised-instance-records joins MemoryAccess [A]) prior Batch 528: +1 (entries_gpu_208 — the TurboNAX DET_I32 batch, Plan 525 — the deterministic MoE accumulate lead + 12 count-neutral faces incl. the cross-domain rust_perf entries_88 YAQA face; renumbered 207→208 at the rebase, Batch 529 took the 207 slot) prior: Batch 529: +1 (entries_gpu_207 — the mlx-serve PR-1692 delta batch kernel half, Plan 526: kv-address-range-partition-slab-resident-grid [MemoryAccess]; faces x3 count-neutral on gpu_148/gpu_126/gpu_97) prior: Batch 526: +3 (entries_gpu_206 — the refract batch, Plan 522) prior: Batch 525: +9 (entries_gpu_204 x5 + entries_gpu_205 x4 — the 12-14c staged pool REMAINDER, Plan 501) prior: Batch 524: +2 (entries_gpu_203 — the 12-14c staged pool HEAD slice, Plan 500: producer-writes-consumer-layout-convert-scratch + constant-pages-never-rewrite-live-bytes) prior: Batch 523: +2 (entries_gpu_202
        assert!(line.contains("sec 164"), "{line}"); // Batch 542: +5 (entries_13 — the ReFlex findings-transcription, Plan 541 / Research 541: retry-after-ambiguous-create-reverifies-outcome-ownership [delta-rs D1] + config-bound-checked-at-intake-not-at-use [libp2p KAD-11/12/13 + smoltcp TCP-02/03] + credit-check-arithmetic-matches-its-saturating-counter [quinn Q5, Numerics] + response-binds-to-request-instance-not-reused-slot [raftrs Finding 9] + replayed-op-revalidation-must-not-reject-own-recorded-decision [qdrant E1b/E1c]; reflex-prover/reflex @ e244672c MIT, fixtures b542_sec standalone debug AND -O; the KAD-03 face count-neutral on the entries_12 quorum rule) // prior Batch 539: +3 (entries_12 — the InVeil protocol-verification transcription, Plan 536 / Research 536: quorum-counts-distinct-senders-not-message-multiplicity + authority-transition-adopts-latest-committed-state + effect-write-scoped-to-canonical-handling-path; verse-lab/InVeil @ 42ff1c9e Apache-2.0 + arXiv:2612.22330v1; fixtures b539_sec 22/22 standalone debug AND -O) // prior Batch 520: +2 (entries_11 — the 12-14b pool sec half, Plan 496: submission-outcome-unknown-retains-operands-until-confirmed [DropLeak #6] + recv-retries-after-readiness-consumed-by-correlator [ProcessState]) prior Batch 518: +2 (entries_10 — the 12-13d pool sec half, Plan 494: expm1-polyfill-band-covers-loss-region [Numerics] + unproved-completion-poisons-and-retains [DropLeak]) // prior Batch 515: +4 (entries_09 — the mlx-serve v26.12.3 T9 staged pool sec half: gumbel-uniform-kept-below-one [Numerics] + loopback-is-not-an-auth-boundary + timing-oracle-record-loopback-by-default + noop-config-option-refused-by-name [all InputValidation suggest-only], 3 count-neutral faces on entries_02/02/03; ddalcu/mlx-serve @ 00687aa MIT, Plan 491 / Research 515; RENUMBERED entries_08→entries_09 — B516 took 08 mid-task) // prior Batch 516: +2 (entries_08 — the subrosa residue, plan 488 T3b's two deferred rows: step-summary-bounded-rows-counted-never-silent + panic-across-channel-caught-then-resumed, Plan 492 / Research 516 residue) // prior Batch 512: +6 (entries_07 — the subrosa distill sec half, the publish-side trust plane: portability-gate-content-scan-machine-private-paths + same-action-different-tree-publish-refused + key-derived-sampled-verification-of-shared-cache + ci-log-workflow-command-stop-token + shard-record-binds-plan-digest-exactly-one + http-proxy-uppercase-ignored-httpoxy, all InputValidation suggest-only, rebasedinc/subrosa @ 02146cb9 Apache-2.0, Plan 488 / Research 516) // prior Batch 509: +2 (entries_06 — the ttsort CT pair, Plan 489 / Research 517) // prior Batch 508: +1 (sec entries_05 — hangup-kills-process-group-not-only-shell [ProcessState suggest-only — the negated-pid group kill + the double-sided setpgid race-window arm + the grandchild test-blindness lesson], vz_agent.zig @ 00687aa, Plan 487 / Research 515; fixtures b508_sec 5/5 standalone debug AND -O) ← Batch 501 slice 2: +1 (pool-tail-guard-deliberate-overread, UnsafeHygiene suggest-only — the +16B tail-guard deliberate-overread allocator-contract law, the Rust-porting UB hazard named at BOTH sites, webgpu-virtual-mesh @ 563e2b04, Plan 479 / Research 507; fixtures b501s2_sec 4/4 standalone debug AND -O) // Batch 500: +1 (failed-gather-disposes-every-acquired-seal, DropLeak suggest-only — the failed-partial-acquisition disposal law, tensorfold c73c056a+5215db89, Plan 477); prior Batch 489: +2 (shared-scheduler-state-files-private-heal-existing + userns-gid0-identity-map-trust, both InputValidation suggest-only — the forge v0.2.0 corpus batch, Plan 468 / Research 501); prior Batch 488: +2 (R1 upstream-path-value-validate-encode-before-request + R2 middleware-shared-state-constructed-once, both InputValidation suggest-only — the cratesio-mcp distill, joshrotenberg/cratesio-mcp @ 025b7bdf dual MIT OR Apache-2.0, Plan 467 / Research 500, verdict b1b350e1 AGREE; the two detectors upstream_path::detect + middleware_state::detect land with the corpus; the B342 authority-position partition is executable both directions; +5 count-neutral faces: client-ip bucketing refinements + the B342 partition face + the keyed-state cardinality pair + the rust_perf typed-truncation face + the epoch-guarded cached-envelope annotation; fixtures b488_sec standalone debug AND -O) // Batch 487: +3 (R1 excluded-sumexp-complement-cancellation Numerics + R2 unix-socket-owner-only-three-layer + R3 warned-decode-second-fill-sentinel-agreement InputValidation, all suggest-only — the 11-13 delta-sweep pool sec slice, vllm @ 61968a50 + tensorfold @ 4be8a265/a0da83b4 Apache-2.0, Plan 466; fixtures b487_sec 12/12 debug AND -O — the gate caught SIX defects incl. two that had infected the corpus strings themselves) // Batch 483: +2 (the flint R2+R5, Plan 451); prior Batch 482: +1 (histogram-bucket-bounds-monotonic-unvalidated, InputValidation suggest-only — the constructor order-contract law, the caller-supplied-bounds scope C2 folded, fixtures b482_sec 4/4 standalone debug AND -O; prometheus/client_rust @ d363408a) // Batch 474 +1 (deletion-fence-cache-commit-gate — the perence run_fence three-site delete law, Plan 452 / Research 486) // Batch 460 +1 (R1 marker-compensation-gated-on-verified-strip-pipeline, InputValidation suggest-only — the compensation-for-declared-marker gate, the decoder-verified strip whitelist + the missing-id guard; vllm @ 429733c #70583, Plan 444) + the F2 softplus-log1p face count-neutral on kl-penalty-exp-minus-d-cancellation (llama.cpp @ 7d58ebd) // Batch 454 +1 (R1 fts-query-dsl-term-requote, Plan 306 / Research 343) // Batch 452 +1 (R4 egress-clients-built-at-one-construction-site, Plan 439 / Research 472) ← Batch 447 +1 (R4 unbounded-depth-walker-needs-stack-guard-typed-defer, Plan 385 / Research 418, the codegraph remainder) ← Batch 436: +2 (the llm.asm eBPF-LSM egress-gate pair — calibrated-egress-gate-confidence-gated-deny + process-recurrent-taint-carry-across-spawn, Plan 429 / Research 461) ← Plan-421 tranche: +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type-narrow-once-at-store + two-sided-encoded-magnitude-matching + magic-anchor-bits-encode-via-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT, all suggest-only Numerics, Detector-none-at-landing); Batch 424 (Plan 417 / Research 451, the security-tools sweep — SkillSpector @ 02894ec5 Apache-2.0 + trufflehog @ 23255461 AGPL-3.0 transcription-only + strix @ 9ed84f99 Apache-2.0 LICENSE-verified at T0 + nuclei @ 12d12a40 MIT): +5 (unicode-deception-trojan-source-identifiers + nested-archive-unbounded-depth + consent-digest-bound-approval + static-handler-serves-dotfiles + probe-unknown-tri-state, all suggest-only InputValidation; T-A3 dropped at the pre-registered scope ruling — sec is .rs-only, the CI-YAML surface routes to a scan-lane check; tranche B (9 contestables) + faces NOT landed, drop paths named in the plan; fixtures b422_sec 5×4 arms standalone-executed pre-entry, the gate caught the F4 final-component-only check serving .git/config); prior Batch 420 (Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only, RE-PINNED at T0 from the verdict pin 38c7477c — upstream revived, quotes re-verified at the tip): +5 (safety-prompt-hardening-code-owned-tail + approval-rule-parsed-argv-prefix-not-string + llm-gate-closed-schema-decision-in-code + first-run-admin-claim-one-time-token + credential-rebind-partial-update-explicit-position, all suggest-only InputValidation; the R3 bounded-reparse fold + the alwaysallow_denylist face ride R2, the R5/R8 faces ride their owners, R7 intake thin; fixtures b420_sec 20 arms standalone-executed pre-entry; T0b: PinnedDialer = the batch-415 egress-resolve rule's positive instance, count-neutral); prior Batch 415 (Plan 396 / Research 430): +2 (the graphicle sec half — egress-resolve-pinned-address-validate + sqlite-store-path-nofollow-parent-resolve, both suggest-only InputValidation, Graphicle-AI/graphicle @ b0bb4140 Apache-2.0; fixtures b415_sec 7/7 standalone-executed pre-entry, the gate caught the shared-temp race + the double-resolve model); prior Batch 412: +2: +2 (the mlxfast staged pool, Plan 411 / Research 445 — retired-mode-named-refusal-not-deletion + entity-keyed-envelope-widen-tripwire, both suggest-only InputValidation, 0c7c3923); prior Batch 402: +1 (deny-list-completeness-gated-emitted-last, the confinement-profile assembly law, Plan 402 / Research 437, InputValidation suggest-only, mlxfast-bonsai2-27b-engine @ 0c7c3923 — the arena reorg's submission-security lane); prior: Batch 398: +1 (mdns-discovery-fed-egress-unauthenticated, the zero-config-discovery-fed-egress family SEED — the new SecFamily::DiscoveryEgress APPEND-ONLY, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT, InputValidation-class sibling suggest-only; prior: Batch 378: +1 (agent-child-unsandboxed-account-authority, the coganchor fence-construction posture, Plan 393 / Research 427, InputValidation suggest-only, humanize @ 565e1205 + qda @ dc39a02b both Apache-2.0; prior: Batch 373: +2 (the cargo-atlas pair, Plan 389 / Research 423: external-helper-config-pinned-invocation + subprocess-argument-injection-pinned-flags, both InputValidation suggest-only, CWE-88/CWE-426-adjacent; the F1 helper-output-membership face on B342 count-neutral; prior: Batch 375: +1 (per-item-bound-not-batch-max, Plan 391 / Research 425 round 2; prior: Batch 374: +2 (the laya serving-boundary pair, Plan 390 / Research 425: request-amplification-guard-before-expensive-path + callable-naming-wire-fields-refused-not-dropped, both InputValidation suggest-only; the 2 faces count-neutral); prior: Batch 370: +1 (clamp-emits-tail-error-term, the mlx-learn clamp-accounting transcription, Plan 383 / Research 415, suggest-only Numerics); prior: Batch 367: +2 (the opal harness sec half, Plan 381 / Research 413: agent-code-static-boundary-diagnostics-never-gate + stale-proposal-merges-against-shown-base, both InputValidation suggest-only); prior: Batch 366: +5 (the rounding-bugs numerics transcription, Plan 380 / Research 412: gelu-tanh, kl-penalty, variance, decay-gate, logit-clamp) + the R6 accumulation FACE (count-neutral, riding wide-reduction-precision-split); prior: Batch 353: +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397: the lead rides PanicSafety, TrustedImpl x2, ProcessState x1); prior: Batch 352: +4 (the LoNE ANE-numerics four, the sec Numerics family, Plan 362 / Research 395); prior: Batch 351: +5 (the foxguard distill, Plan 361 / Research 394) ← Batch 439: sec 118 (115 + 3: the nvdriver distill, Plan 433 / Research 466 — slot-token-serial-epoch-stale-foreign-refusal [InputValidation] + device-live-resource-no-freeing-drop-quiescence-close [DropLeak family member #4] + wire-decode-bounded-fieldwise-never-caller-pointer [InputValidation, the wire family STRUCTURE axis lead]; QuixiAI/nvdriver @ faf69d52 MIT, fixtures b439_sec standalone debug AND -O)
        assert!(line.contains("docker 31"), "{line}");
        assert!(line.contains("dist 8"), "{line}");
        assert!(line.contains("shader 23"), "{line}"); // Batch 503 slice 1: +4 (march-coverage-once-per-crossing [SampleBudget] + march-slab-clamp-step-range [Raymarch] + march-handover-shared-random-channel [BranchCoherence] + march-stochastic-view-pick-not-blend [SampleBudget] — the SmartImposter impostor family, Plan 481 / Research 509; +1 count-neutral FACE on loop-carried-sample-to-explicit-lod [the pinned-march-mip twin]; the SP3 standalone-rule promotion REFUSED at verdict r1 session 8e237a23 — the write-down law held, the fifth rule removed in the follow-up commit; SamG-Coder/SmartImposter-WebGPU @ a7097fd79 MIT, ALL suggestion-only NotBenchable-by-domain) // prior Batch 501 slice 2: +4 (tile-list-deferred-resolve [StageTraffic] + analytic-homogeneous-barycentric-resolve [Numerics] + exact-pot-hiz-single-dispatch-lds-cascade [StageTraffic] + uniform-scale-similarity-distance-fast-path [Numerics] — the webgpu-virtual-mesh shader half, Plan 479 / Research 507; +1 count-neutral FACE on invariant-recompute-to-varying [the march-loop pre-bake pole]; +1 recorded-not-graded annotation [the workgroup-uniform SGPR scalarization — backend-verification-gated]) // Batch 450 remainder +6: the glsl-studies R2-R8 (fragment-local-array-spill-top-k-recompute + exact-lower-bound-prune-includes-blend-radius + squared-distance-compare-sign-guard + volume-march-analytical-span-bound + distance-only-query-split-from-attribute-path + sdf-numeric-step-and-normal-scaling, Plan 437 / Research 470) + the Raymarch family ← prior slice +1: pow-square-undefined-negative-base (R1)
        assert!(line.contains("ane 38"), "{line}"); // Batch 530: +3 (the omarchy-ane delta re-distill, Plan 539 / Research 539 — ane-submit-fence-presignaled-worker-only-async [Serving] + ane-host-lut-bridge-replays-chain-nan-narrowing [Numerics] + ane-envelope-srun-batch-verify-lean-first-typed-refusal [Serving], 4 count-neutral faces on owners incl. the cross-domain rust_perf entries_05 attribution face); Batch 517: +1 (the mlx-serve v26.12.3 staged residue R6 quant-reads-copied-from-reference-engine [PaletteQuant] — the plan-491 T5a routing, Plan 493); Batch 513: +2 (the omarchy-ane M6 dual-ANE wave, Plan 486 / Research 514 — R1 cap-wall-window-aliasing-two-part-witness [Lifecycle] + R2 dual-engine-ktile-stack-host-half-join [GraphShape], 2 count-neutral faces on owners); Batch 449: +3 (the ANE M2 numerics wave, Plan 436 / Research 469 — R1 parity-reference + R3 activation-tables + R4 epilogue-contract, 2 faces on owners); Batch 445: +7 (the computer-graphics-tools/ane direct-framework wave, Plan 434 — EN-ROUTE REPAIR at Batch 446: B445's one-landing missed this line pin); prior: Plan 377 seed (6) + Batch 376 (+7) + Batch 399 (+8) + Batch 401: +1 (the procedure-bank wrong-API-twin, Plan 401 / Research 434's staged candidate #1, ddalcu/mlx-serve @ 96311b26 MIT); prior: Batch 376: +7 (the anemll wave, Plan 387 / Research 421) + Batch 399: +8 (the mlx-serve ANE seed wave M1–M8, Plan 399 / Research 432 §Queue slice 2)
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
        assert_eq!(by_label("ane"), 38); // Batch 530: +3 (the omarchy-ane delta re-distill, Plan 539 / Research 539) — stays ABOVE docker (38 > 31); Batch 517: +1 (the staged-residue R6, Plan 493); Batch 513: +2 (the omarchy-ane M6 dual-ANE wave, Plan 486 / Research 514); Batch 449: +3 (the ANE M2 numerics wave, Plan 436 / Research 469) — was the pair-swap row (32 > 31); Batch 445: +7 (computer-graphics-tools/ane direct-framework wave, Plan 434) — EN-ROUTE REPAIR at Batch 446: B445's count-web one-landing missed this tree pin (the B416 landed-by-later-batch class); prior: Plan 377 seed (6) + Batch 376: +7 (the anemll wave) + Batch 399: +8 (the mlx-serve wave) + Batch 401: +1 (the procedure-bank wrong-API-twin)
        // Biggest first, ties stable (dist before shader): the eight
        // compiled domains, no unnumbered survivors in the bars.
        let labels: Vec<&str> = rows.iter().map(|r| r.label).collect();
        assert_eq!(
            labels,
            vec![
                "kernel", "perf", "sec", "clippy", "ane", "docker", "shader", "dist"
            ]
        ); // Batch 459: sec 121->123 PASSES clippy 121 (the biggest-first sort resumes) ← solo lane 2026-12-05: clippy 120->121 TIES sec 121 — the stable tie keeps the first-seen (clippy, the source order) ← Batch 454: sec 121 passed clippy 120 (the biggest-first sort) ← Batch 450 slice: shader 8->9 ties dist (9 == 9) and the stable tie keeps the FIRST-seen before the later — the sort order follows the measured rows
        assert_eq!(rows[0].total, 2337); // Batch 547 (+1: rust_perf entries_180 — the oxil T2 residue R-B row, Plan 542 T2 — commit-width-keyed-on-consumer-emission + position-carrying-windowed-cache-skip-span-invalidates-never-bridges) prior // Batch 545 (+1: rust_perf entries_178, Plan 542 T1 — the oxil T2 residue head row) prior // Batch 544 (+2: rust_perf entries_177, Plan 520 / Research 520 — the oxil distill rust_perf half) prior Batch 543 (+1: kernel entries_gpu_212, Plan 521 / Research 521 — the omlx PR #6203 sampled-batch verify delta) prior Batch 542 (+5: sec entries_13 x5, Plan 541 / Research 541 — the ReFlex findings-transcription; the KAD-03 face count-neutral); prior Batch 541 (+4: entries_gpu_211 x3 + entries_176 x1, Plan 540 / Research 540 — the Lachesis PTX-semantics batch); prior Batch 538 (+4: entries_gpu_210, the SoloSpec batch, Plan 538 / Research 538 — the four rules split Dispatch +2 / MoeDispatchBackward +1 / MemoryAccess +1, faces ×2 count-neutral on gpu_173 + sec entries_09) prior Batch 503 slice 2 (+4: perf 685->687 entries_175 x2 + kernel 1247->1249 entries_gpu_209 x2, the SmartImposter impostor-family slice 2, Plan 481 / Research 509) prior: Batch 530 (+3: ane 35->38, the omarchy-ane delta re-distill wave, Plan 539 / Research 539 — 3 rules + 4 count-neutral faces incl. the cross-domain rust_perf entries_05 attribution face) prior: Batch 528 (+1: kernel 1246->1247 entries_gpu_208, the TurboNAX DET_I32 batch, Plan 525 — renumbered 207→208 at the rebase, Batch 529 took the 207 slot) prior: Batch 529 (+6: perf 680->685 entries_174 + kernel 1245->1246 entries_gpu_207, the mlx-serve PR-1692 delta batch, Plan 526) prior: Batch 527 (+3: perf 677->680 entries_173, the qwen-native distill, Plan 523) prior: Batch 526 (+3: kernel 1242->1245) prior: Batch 525 (+13: kernel 1233->1242 entries_gpu_204 x5 + entries_gpu_205 x4 + perf 673->677 entries_172 x4 — the 12-14c staged pool REMAINDER, Plan 501) prior: Batch 524 (+4: perf 671->673 entries_171 x2 + kernel 1231->1233 entries_gpu_203 x2 — the 12-14c staged pool HEAD slice, Plan 500) prior: Batch 523 (+2: kernel 1229->1231 entries_gpu_202 x2 — the dunno-engine follow-up slice, Plan 499: the physical-charge ledger law [MemoryAccess] + the declared-candidate MAE scale selection law [Compute]; the S3 face on gpu_77 counts toward nothing) prior Batch ~522 (+4: kernel 1226->1229 entries_gpu_201 x3 + perf 670->671 entries_170 x1 — the dunno-engine transcription batch, Plan 498; no sec change; fixtures b522 17/17 standalone debug AND -O) // prior Batch 521 (+4: kernel 1224->1226 entries_gpu_200 ×2 + perf 668->670 entries_169 ×2 — the 12-14b staged remainder pool, Plan 497; no sec change) // prior Batch 520 (+5: perf 665->668 entries_168 ×3 + sec 154->156 entries_11 ×2 — the 12-14b delta-sweep staged pool, Plan 496; no kernel change)9 (+4: kernel 1223->1224 entries_gpu_199 ×1 [the image-split rule] + perf 662->665 entries_167 ×3; prior Batch 518 (+11: kernel 1220->1223 entries_gpu_198 ×3 + perf 656->662 entries_166 ×6 [R4-R7 + the R10/R11 re-routed measurement rows] + sec 152->154 entries_10 ×2 — the 12-13d delta-sweep staged pool, Plan 494; faces count-neutral) // prior Batch 517 (+5: perf 652->656 entries_165 ×4 + ane 34->35 the staged-residue R6 — the mlx-serve v26.12.3 staged residue, the plan-491 T5a routing consumed, Plan 493 / Research 515 landing addendum; 1 count-neutral face: the R15 clamp-before-round ordering note on entries_163's oom rule) // prior Batch 515 (+12: perf 644->652 entries_164 ×8 + sec 146->150 entries_08 ×4 — the mlx-serve v26.12.3 T9 staged pool, Plan 491 / Research 515; 16 count-neutral faces folded across rust_perf/kernel/ane owners; the R7 file renumber 163→164 rode the B514 mid-task landing) // prior Batch 514 (+6: perf 638->644 entries_163 ×6 — the subrosa slice-2 pool, Plan 490 / Research 516; 2240 = 2230 + the perf +8 + the sec +4; B516's +2 rode the rebase) // prior Batch 516 (+2: sec 146->148 entries_08 — the subrosa residue, plan 488 T3b's two deferred rows, Plan 492 / Research 516; the tree read 2230 at its landing) // prior Batch 514 (+6: perf 638->644 entries_163 ×6 — the subrosa slice-2 pool, Plan 490 / Research 516; the rebase chained onto Batch 513's tree 2222) // prior Batch 513 (+2: ane 32->34 — the omarchy-ane M6 dual-ANE wave, Plan 486 / Research 514) // prior Batch 512 (+6: sec 140->146 entr (+6: sec 140->146 entries_07 ×6 — the subrosa distill sec half, the publish-side trust plane, Plan 488 / Research 516: portability-gate-content-scan-machine-private-paths [the verdict's R4 lead] + same-action-different-tree-publish-refused [R3's survivor] + key-derived-sampled-verification-of-shared-cache [the drop routed from B510] + ci-log-workflow-command-stop-token + shard-record-binds-plan-digest-exactly-one + http-proxy-uppercase-ignored-httpoxy; 3 count-neutral faces: the download-verify composite → rust_perf entries_70 B345 + the re-derivation arm → probe-unknown-tri-state + the typed-egress-refusal → egress-control-bypass-flag) // prior Batch 510 (+6: perf 632->638 entries_162 ×6 — the rebasedinc/subrosa distill rust_perf half, Plan 488 / Research 516: stat-settled-re-verification [the GOAT-cell lead, bench 187] + verify-reuse-flaky-vs-unobserved-typing + cross-process-admission-two-regime + generation-adjacent-page-delta + turn-budget-amortized-clock + deferred-value-digest; 2 drops → sec batch 512 + the entries_93 face; the R1 cell bench 187, verdict gate at the landing) // prior Batch 509 (+7: perf 627->632 entries_161 ×5 — the ttsort ct-SIMD sorting-network distill, Plan 489 / Research 517; sec 138->140 entries_06 ×2 — the CT pair) // prior Batch 508 (+4: perf 624->627 entries_160 x3 — the mlx-serve v26.12.3 delta rust_perf half, Plan 487 / Research 515; sec 137->138 entries_05 hangup-kills-process-group-not-only-shell) ← Batch 507 (+2: kernel 1214->1216 entries_gpu_196 x2 — the 12-13c delta-sweep staged rows, Plan 485: output-channel-split-recurrence-bit-exact [G, tensorfold @ 3a4422ec — the parallel-V bit-exact GDN channel-axis decomposition law] + fail-closed-page-pool-tlb-flush-before-remap [A, tensorfold @ a34917a6+729eaf33+af82774f — the HIP VMM flush-gate + ownership-whole cluster]; +2 count-neutral faces on gpu_01 gqa + rust_perf entries_135; fixtures b507 6/6 standalone debug AND -O) // prior Batch 506 (+1: rust_perf 623->624 entries_159 — the ryhl re-distill testing-visibility rule multithreaded-runtime-absorbs-blocking-tasks-in-tests [measurement-honesty], Plan 484 / Research 512, verdict 567a60b6 AGREE) // prior Batch 505 (+1: rust_perf 622->623 entries_158 — the pdiffley tokio mutex-choice lock-CHOICE rule std-mutex-default-in-async-compile-enforced-guard-scope [concurrency, decision content, suggestion-only NotBenchable-by-domain], Plan 483 / Research 511, verdict 1e46263c AGREE; the 2 faces count-neutral) // prior Batch 504 (+3: kernel 1211->1214 entries_gpu_195 x3 — the 12-13 staged-leads kernel slice, Plan 482: likely-uniform-branch-loop-hint-skips-speculative-pre [D, cubecl @ 6ef45d13 #2454] + routed-slot-index-width-covers-global-slot-domain [O, llamacpp @ b7eeced2 #34505] + narrow-consumer-chain-fuses-into-on-chip-producer-epilogue [C, llamacpp @ 8612d68 #34506]; the 4 faces count-neutral) // prior solo lane II 2026-12-12 (+1: clippy 121->122 needless_raw_string_hashes — the post-mining-intake head, the sec entries_04 measured gap) ← Batch 503 slice 1 (+4: shader 19->23 — the SmartImposter impostor family, Plan 481 / Research 509; the SP3 face count-neutral, the standalone-rule promotion refused at verdict r1) ← Batch 502 (+6: rust_perf 616->622 entries_157 ×6 — the foil bitmap-morphology distill, Plan 480 / Research 508) ← Batch 501 slice 2 (+10: rust_perf 611->616 entries_156 ×5 — the webgpu-virtual-mesh rust_perf half; sec 136->137 pool-tail-guard-deliberate-overread; shader 15->19 the webgpu-virtual-mesh shader half ×4; all Plan 479 / Research 507) ← Batch 501 (+6: kernel 1205->1211 entries_gpu_194 ×6 — the webgpu-virtual-mesh WGSL culling slice, Plan 479) ← Batch 500 (+3: kernel 1204->1205 entries_gpu_193 ×1 + rust_perf 610->611 entries_155 ×1 + sec 135->136 ×1 — the 12-12b delta-sweep pool slice, Plan 477) // prior Batch 499 (+4: kernel 1201->1204 entries_gpu_192 ×3 + rust_perf 609->610 entries_154 ×1 — the B497/B498 remainder pool slice, Plan 476) // prior Batch 498 (+1: kernel 1200->1201 entries_gpu_191 — in-graph-moe-cache-lookup-and-fill, the in-graph expert-cache lookup+fill law, Plan 475) // prior Batch 497 (+1: kernel 1199->1200 entries_gpu_190 — the fusion reuse-admission law, Plan 474) // prior Batch 496 (+1: kernel 1198->1199 entries_gpu_189 (+1: kernel 1198->1199 entries_gpu_189 — the group-limited route admission, Plan 473 / Research 505) // prior Batch 495 (+3: rust_perf 606->609 entries_153 — the egui/epaint UI-render transcription, Plan 450 / Research 484) // prior Batch 494 (+4: kernel 1194->1198 entries_gpu_188 — the 11-13 kernel remainder slice, Plan 472) // prior Batch 492 (+2: rust_perf 604->606 entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471; kernel static 1192) (+2: rust_perf 604->606 entries_152 — the 11-13 delta-sweep rust_perf slice, Plan 471; kernel static 1192) ← Batch 490 (+4: rust_perf 601->604 entries_151 + kernel 1191->1192 entries_gpu_186 — the Tsuki batch, Plan 469 / Research 502) ← Batch 491 (+2 rust_perf 599->601) // Batch 491 (+2: rust_perf 599->601 entries_150 — the forge window-pool batch, Plan 470 / Research 501's window rows, faces count-neutral) ← Batch 489 (+4: rust_perf 597->599 entries_149 + sec 133->135 — the forge v0.2.0 corpus batch, Plan 468 / Research 501) ← Batch 488 (+2 sec 131->133, R1 upstream-path-value-validate-encode-before-request + R2 middleware-shared-state-constructed-once — the cratesio-mcp distill, Plan 467 / Research 500) ← the B486 landing already counted (rust_perf 596->597, entries_148 — the Pixel-port measured-GOAT distill, Plan 465 / Research 497; this pin read 2126 = the pre-B488 total) ← Batch 487: +3 (sec 128->131, R1 excluded-sumexp-complement-cancellation + R2 unix-socket-owner-only-three-layer + R3 warned-decode-second-fill-sentinel-agreement — the 11-13 delta-sweep pool sec slice, vllm @ 61968a50 + tensorfold @ 4be8a265/a0da83b4 Apache-2.0, Plan 466) ← Batch 485: +4 (kernel 1187->1191, entries_gpu_185, the tensorfold quartet, Plan 464 / Research 498) ← Batch 483: +3 (perf 595->596 entries_147 + sec 126->128, the flint distill); prior Batch 482: +2 (perf 594->595 entries_146 + sec 125->126 the constructor-validation rule — the prometheus/client_rust metrics-client distill, Plan 461 / Research 495) // Batch 481: +4 (rust_perf 590->594, entries_145 — the magnitude distill, Plan 460 / Research 494) // Batch 480: +5 (kernel 1182->1187 entries_gpu_184 — the merlin distill, Plan 459 / Research 493) ← Batch 479: +6 (kernel 1176->1182 entries_gpu_183 — the nefon serving-engine distill, Plan 458 / Research 492) ← Batch 478: +3 (perf 587->590 entries_144 — the vllm Rust metrics write-path transcription, Plan 457 / Research 491) ← Batch 476: +1 (perf 582->583 entries_142 — the approx_powf follow-up, Plan 455) ← Batch 475: +5 (perf 577->582 entries_142 — the tiny-skia UI-render transcription, Plan 454 / Research 489, faces count-neutral) ← Batch 474 T2: +11 (kernel 1169->1176 entries_gpu_182 + perf 573->577 entries_141, faces count-neutral) ← Batch 474: +8 (perf 566->573 entries_140 + sec 124->125 deletion-fence — the perence tranche 1, Plan 452 / Research 486) // Batch 471: +4 (perf 562->566 entries_139 — the Slint SoftwareRenderer batch, Plan 449 / Research 483) // Batch 470: +3 (perf 559->562 entries_138 — the vello batch, Plan 448 / Research 482) // Batch 469: +1 (perf 558->559 entries_137 — the blit batch, Plan 446 / Research 479) // Batch 468: +3 (perf 555->558 entries_136 — the MFlashKV mini-batch, Plan 447 / Research 481) // Batch 467: +8 (perf 547->555 entries_135 x8 — the vLLM KV-offload distill pool Batch 7, Plan 445 / Research 478) ← Batch 466: +9 (perf 538->547 entries_134 x9 — the vLLM KV-offload distill pool Batch 6, Plan 445 / Research 478) ← Batch 465: +8 (perf 530->538 entries_133 x8 — the vLLM KV-offload distill pool Batch 5, Plan 445 / Research 478: the B-tier remainders, ALL suggestion-only NotBenchable, fixtures b465_perf 32/32 standalone debug AND -O) // Batch 464: +8 (perf 522->530 entries_132 x8 — the vLLM KV-offload distill pool Batch 4, Plan 445 / Research 478: the B+ tier remainders, ALL suggestion-only NotBenchable, fixtures b464_perf 30/30 standalone debug AND -O) Batch 463: +6 (perf 516->522 entries_131 x6 — the vLLM KV-offload distill pool Batch 3, Plan 445 / Research 478: FOUR benchable GOAT cells two-run ParetoDominant + the count-neutral rider face on entries_128) // Batch 462: +7 (perf 509->516 entries_130 x7 — the vLLM KV-offload distill pool Batch 2, Plan 445 / Research 478) // Batch 461: +6 (perf 503->509 entries_129 x6 — the vLLM KV-offload distill pool Batch 1, Plan 445 / Research 478) // Batch 460: +5 (perf 501->503 entries_128 x2 + kernel 1167->1169 entries_gpu_181 x2 + sec 123->124 the marker-compensation rule — the 12-02 delta-sweep pool slice B, Plan 444) // Batch 459: +6 (perf 500→501 entries_127 + kernel 1165→1167 entries_gpu_180 ×2 + sec 121→123 the tensorfold pair ×2 — the 12-02 delta-sweep pool slice A, Plan 443) // Batch 458: +5 (perf 495→500, entries_126 — the meshoptimizer mesh-processing family seed, Plan 442 / Research 475, ALL suggestion-only NotBenchable) // Batch 457: +3 (perf 492→495, entries_125 — the dial9 allocator-contention + thresher transcription, Plan 441 / Research 474) // Batch 456: +2 (perf 490→492, entries_124 — the stateright transcription, Plan 440 / Research 473) // solo lane 2026-12-05: +1 (clippy needless_option_as_deref) // Batch 455: +1 (kernel 1164->1165, entries_gpu_179 — the InferenceForge tranche, Plan 375 / Research 408) ← Batch 454: +3 (perf 488→490 entries_123 + sec 120→121 R1 fts-query-dsl-term-requote, the leviathan transcription — Plan 306 / Research 343) ← Batch 453: +2 (perf 486->488 entries_122, the workerd/DO transcription, RESUMED — Plan 438 / Research 471) <- Batch 452: +5 (perf 482->486 entries_121, the Rivet Actors transcription — Plan 439 / Research 472 + sec 119->120 R4 egress-clients-built-at-one-construction-site) ← Batch 450 remainder: +6 (shader 9->15, the glsl-studies R2-R8 — Plan 437 / Research 470) ← prior slice: +1 (pow-square-undefined-negative-base, R1) ← Batch 447: +2 (perf 473->474 entries_119 + sec 118->119 the R4 guard rule — Plan 385 / Research 418, the codegraph remainder) ← Batch 446: +3 (perf 470->473, entries_118, the turso distill — Plan 435 / Research 468) + the B445 en-route repair +7 (ane 22->29, the direct-framework wave, Plan 434 — B445's one-landing missed this pin); prior Batch 444: +4 (kernel 1160->1164, entries_gpu_178 — the mlx PR #5017 block-FP8 tranche, Plan 427 / Research 459; prior Batch 443: +1 (kernel 1159->1160, entries_gpu_177 — the uzu `exp/ane` tranche, Plan 423 / Research 455); prior Batch 442: +2 (kernel 1157->1159, entries_gpu_176 — the RES dLLM-serving transcription, Plan 431 / Research 464); prior Batch 441 (Plan 428 / Research 460): +5 (perf 465->470, entries_117 — the open-daytona sandbox-pool transcription); prior Batch 440 (Plan 430 / Research 462): +9 (perf 456->465, entries_116 — the git-coworktree CoW-worktree transcription); prior Batch 431 (Plan 424 / Research 456): +4 (perf 452->456, entries_115 — the kumo-engine diskgraph transcription: R1 packed-temporal-range-search-key BENCHABLE + R2/R3/R4 io suggestion-only; 6 count-neutral faces) // Batch 439 ← Batch 439 (Plan 433 / Research 466): +6 (perf 449->452, entries_114 — the nvdriver kernel-init/hygiene distill, QuixiAI/nvdriver @ faf69d52: R1 zero-repr-valid-in-place-init-state-design + R2 static-template-byte-copy-preserves-padding-no-fcns + R3 no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill, all layout suggestion-only NotBenchable-by-domain; sec 115->118: slot-token-serial-epoch-stale-foreign-refusal + device-live-resource-no-freeing-drop-quiescence-close [DropLeak #4] + wire-decode-bounded-fieldwise-never-caller-pointer; fixtures b439 + b439_sec standalone debug AND -O) || prior Batch 438 (Plan 432 / Research 465): +6 (perf 443->449, entries_113 — the unkernel kwemu distill, pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12: rne-host-op-fast-path-with-exact-flag-derivation [arithmetic BENCHABLE, bench_spec pre-registered] + 5 suggestion-only NotBenchable-by-domain) ← Batch 437 (Plan 421 / Research 463): +3 (kernel 1154->1157, entries_gpu_175) ← Batch 436 (Plan 429 / Research 461): +3 (sec 113->115, perf 442->449) ← Batch 432: +3 (rust_perf entries_111, the everystate distill, Plan 425 / Research 457 — mattzcarey/everystate @ 68d7036b405b: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, ALL suggestion-only NotBenchable-by-domain); prior Plan-421 sec tranche (e07965c9, zed-5426a3b4@amo): +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type + two-sided-encoded-magnitude + magic-anchor-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT transcription-only; the lane's corpus string landed with mangled escape sequences that broke the lib build — repaired 2026-11-28 zed-r1262@amo, escapes joined + the pin moved to the measured truth here; the lane's kernel + rust_perf tranches + gates remain LIVE-LEASED, zed-5426a3b4@amo exp 2026-12-01T01:00Z); prior Batch 430: +1 (kernel_opt entries_gpu_174, the omarchy-mlx Vulkan barrier-scope distill, Research 433 — joshuaswarren/omarchy-mlx @ 52ac565 PR 604 MIT fork-local: the narrow compute-to-compute dispatch barrier, NotBenchable-by-domain; the census face count-neutral); prior Batch 429: +3 (rust_perf entries_110, the hunch eg2cpu distill, Plan 311 / Research 350 — undrgrnd-labs/hunch @ 22cf73010b0d: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, ALL suggestion-only NotBenchable-by-domain); prior Batch 426: +7 (rust_perf entries_109, the resin serving-engine conversion, Plan 294 / Research 328); Batch 427: +16 (kernel_opt entries_gpu_173 ×9 + rust_perf entries_108 ×7 — the pico-dgx-ds4 engine distill, Plan 420 / Research 454, Picom-code/pico-dgx-ds4 @ 922dddb1, ALL suggestion-only NotBenchable-by-domain; fixtures b427 43/43 + b427_perf 11/11 standalone pre-entry; the faces F1/F3/F5/F7/F9/F10/F11/F12 count-neutral on their OWNERS); prior Batch 425: +5 (kernel_opt entries_gpu_172 ×4 + rust_perf entries_106 ×1 — the ThunderKittens 2.0 distill, Plan 419 / Research 453, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT, ALL suggestion-only NotBenchable-by-platform; faces F1-F3 count-neutral on the B417/B323/B137 owners; fixtures b425 15/15 standalone pre-entry); prior Batch 424: +5 (sec — the on-chain ledger state-machine family, Plan 418 / Research 452, lean-svm @ dd409de0 + percolator @ afdadeca; fixtures b424_sec 5×4 arms standalone pre-entry); prior Batch 423: +5 (sec — tranche B, Plan 417 / Research 451, trufflehog + semgrep-rules + strix + SkillSpector + nuclei); prior Batch 422: +5 (sec — the security-tools sweep tranche A, Plan 417 / Research 451); prior Batch 421: +7 (kernel_opt entries_gpu_171, the cuda-async non-reactor residue — the B419 T0b staged lane, Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; ALL suggestion-only NotBenchable; the leak.rs funnel folded into the memoized handoff; 5 faces DROPPED unverifiable; the T6 emit-status rule rode per Issue 260); prior Batch 420: +5 (sec entries — the ARTEX transcription, Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only; fixtures b420_sec 20 arms standalone pre-entry); prior Batch 419: +4 (kernel_opt entries_gpu_170, the cuda-async completion-reactor transcription, Plan 415 / Research 450, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; +2 count-neutral faces on gpu_148 + gpu_111); prior Batch 417: +4 (kernel_opt +3 entries_gpu_169 + rust_perf +1 entries_105, Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e); prior Batch 418: +1 rust_perf (entries_104, exact-accumulation-via-operand-mantissa-bound, Plan 414 / Research 449); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 rust_perf (entries_103 — 3 BENCHABLE: sort-key-lazy-when-comparisons-per-item-low + in-loop-interior-remove-single-pass-fold + opaque-call-out-of-line-protects-caller-hot-state; 3 NotBenchable: chain-follow-depth-cap + explicit-stack-dfs-ancestor-set-exit-marker + stat-once-per-path; the R1 demote face + 7 faces count-neutral + T2b sort-by-key correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +3 (rust_perf +1 entries_102 the wal-bulk-write valve + sec +2 the graphicle pair; the 2 rust_perf faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (rust_perf entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (rust_perf entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — six measurement-honesty rules; the bounded-channel face count-neutral); prior Batch 412: +7 (kernel +1 entries_gpu_168 the route-bound rule + rust_perf +4 entries_99 the mlxfast staged pool + sec +2 the retired-mode refusal + the envelope tripwire, Plan 411 / Research 445, 0c7c3923 — the per-step candidate dropped at dedup); prior Batch 411: +4 (kernel entries_gpu_167, the four mlx residual slices — B410's staged leads, Plan 410 / Research 444; prior Batch 410: +6 (kernel entries_gpu_166, the vendored-mlx conv/reduce slice, Plan 409 / Research 449 — winograd mma-chain + admission-floor + atomic-elision + tile-hoist + nan-preflight + logical-bitcast; the 5 faces count-neutral); prior Batch 409: +2 (kernel entries_gpu_165, the Prism fork ternary-quant family residue, Plan 408 / Research 442 — min-max-range-scale-asymmetric-block-codec + offset-block-dot-block-sum-dp4a-correction; the 3 faces count-neutral); prior: Batch 408: +3 (rust_perf entries_98, the TKCC road-blog transcription, Plan 407 — 3 measurement-honesty rules; the 5 kernel faces count-neutral); prior: Batch 407: +1 (rust_perf entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441; the 8 faces count-neutral); prior: Batch 404: +4 (kernel entries_gpu_164, the mlx #4927 cuda-window-sdpa pack, Plan 403 / Research 438: windowed-parameter-nyi-gate-forces-full-work-fallback + slice-operand-to-window-before-kernel + dependency-version-known-wrong-window-refusal + fused-vjp-ungeneric-direction-falls-back-not-throw; the 2 faces count-neutral); prior: Batch 402: +5 (kernel +2 entries_gpu_163 the mlxfast-27b delta residue + rust_perf +2 entries_96 + sec +1 the deny-list rule, Plan 402 / Research 437); prior: Batch 401: +2 (ane +1 the procedure-bank wrong-API-twin + rust_perf +1 entries_95 the lane-split bar law, Plan 401 / Research 434's two staged candidates); prior: Batch 400: +2 (kernel entries_gpu_162 the mvm distill, Plan 400 / Research 435 — version-snapshot-reader-before-next-publisher + parked-waiters-release-off-worker, Bobliuuu/mvm @ 60c42deb; the entries_74 face count-neutral); prior: Batch 399: +10 (ane +8 the mlx-serve ANE seed wave M1–M8, rust_perf +2 entries_94, Plan 399 / Research 432 §Queue slice 2; the 2 count-neutral faces on first-layer-ahead-submission + ane-prediction-gap); prior: Batch 398: +10 (kernel +8 entries_gpu_161 the mlx-serve return-visit delta, rust_perf +1 entries_93, sec +1 the mdns DiscoveryEgress seed, Plan 398 / Research 432); prior: Batch 380: +1 kernel (entries_gpu_160, the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta — the 8-GB tier's expert-miss lane dispatcher; the 3 faces count-neutral); prior: Batch 379: +3 kernel (entries_gpu_159, the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429; the 3 faces count-neutral); prior: Batch 378: +2 perf (entries_92, the humanfia pair distill) +1 sec (agent-child-unsandboxed-account-authority); prior: Batch 377: +2 perf (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428); prior: Batch 373: +2 perf (entries_90, the cargo-atlas pair) +2 sec (the cargo-atlas pair); prior: Batch 376: +2 perf (entries_89) +7 ane (the anemll wave); prior: Batch 375: +5 perf (entries_88) +1 sec (per-item-bound; the in-notes face count-neutral); prior: Batch 374: +4 perf (entries_87, the laya re-distill, Plan 390 / Research 425) +2 sec (the laya serving-boundary pair; the 2 faces count-neutral); prior: Batch 372: +4 perf (entries_86, the infinity tokio-family distill, Plan 310 / Research 349; the 2 faces count-neutral; STALE-PIN REPAIR: this total read 1707 through B371-R1's +1 — the batch moved the corpus without re-pinning here, repaired to the measured truth 1708, +4 = 1712); prior: Batch 370: +4 kernel (entries_gpu_158, the mlx-learn distill, Plan 383 / Research 415; the 2 faces count-neutral) +1 sec (clamp-emits-tail-error-term, suggest-only Numerics); prior: Batch 369: +6 perf (the sybil inference-optimisation-skill distill, entries_84, Plan 384 / Research 417; the 3 faces count-neutral); prior: Batch 368: +2 perf (the kache build-cache distill, Plan 382 / Research 414; the 3 faces count-neutral); prior: Batch 367: +3 perf +2 sec (the opal harness transcription, Plan 381 / Research 413); prior: Batch 366: +5 sec (the rounding-bugs numerics transcription, Plan 380 / Research 412; the R6 face count-neutral); prior: Batch 365: +6 perf (entries_81, the hydradb SECOND storage tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 perf (entries_80, the hydradb distill first tranche, Plan 379 / Research 411); prior: Batch 363: +4 perf (entries_79, the hotpath.rs CI-benchmarking blog quartet, Plan 374 / Research 407); prior: Plan 377: +6 (ane seed, Research 409 R1–R6) + Batch 362: +8 kernel (entries_gpu_157) +1 perf (entries_78) over 1654 — Batch 361: rust_perf +3 (entries_77, the polars staged-leads conversion, Plan 372 / Research 405 residue); prior: Batch 360: rust_perf +2 (entries_76, the polars revisit #2 delta, Plan 371 / Research 405); prior: Batch 359: rust_perf +5 (the ajika persistent-incrementality family, entries_75, Plan 370 / Research 403); prior: Batch 353: sec +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397); prior: Batch 352: sec +4 (the LoNE ANE-numerics four, Plan 362 / Research 395); prior: Batch 358: rust_perf +5 (the splash lane-B ANE/host five, entries_74, Plan 369 / Research 345 lane B); prior: Batch 355: rust_perf +4 (the sglang unified-memory distill, entries_73, Plan 365 / Research 399); prior: Batch 354: kernel +3 (the sgl-muse-mega code-cache + cross-step-routing distill, Plan 364 / Research 398); prior: Batch 356: rust_perf +4 (entries_72, the r/rust AI-appeasement quartet, Plan 366 / Research 400); prior: Batch 357: kernel +2 (the moeshift distill, Plan 367 / Research 401); prior: Batch 351: sec +5 (the foxguard distill, Plan 361 / Research 394); prior: Batch 350: sec +5 (the 0sec distill, Plan 356 / Research 388); prior: Batch 349: rust_perf +2 (entries_71, Plan 360 / Research 393); prior: Batch 348: clippy +2 (approx_constant + useless_vec — the P111 + P112 corpus gaps, plan 359); prior: Batch 347: clippy +1 (let_unit_value — the P120 rulewright-miss trio, plan 358); prior: plan 354: clippy +2 (the doc-section pair, the Bench-141 dual-evidence heads); prior: Batch 345: perf +5 (entries_70, the LocalSR distill, Plan 357 / Research 389) + sec +1 (the execution-artifact trust ladder) + kernel +1 (entries_gpu_154, the backend acceptance gate); prior: Batch 343: perf +2 (entries_69, the sccache cache-layer pair, Plan 355 / Research 387); prior: Batch 342: sec +2 (the harness-adapters pair, Plan 352 / Research 385); prior: Batch 341: kernel +2 (entries_gpu_153) + perf +1 (entries_68, the metal-graph pair + the measurement-honesty rule, Plan 350 / Research 383); prior: Batch 340: perf +2 (entries_67) + sec +2 (the SPILLWAY pair, Plan 349 / Research 381); P118: clippy +3 (plan 353)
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
