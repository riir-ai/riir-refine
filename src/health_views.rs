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

/// Render the `stats` panel — the standing aggregate the owner asked for
/// (2026-11-06): the fixer's success rate (this machine's campaign ledger,
/// scope + sample size named), the trainer's output, the corpus growth,
/// and the network aggregate. Every line states its precondition when its
/// data is absent — no fake numbers, ever (the verdict's law).
#[must_use]
pub fn render_stats(root: &Path, network_line: Option<&str>) -> String {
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
            let _ = writeln!(
                out,
                "  {}",
                crate::kat_footer::colorize(&["2"], "coverage feed pending (dapps #162)")
            );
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
    fn corpus_line_carries_the_pinned_counts() {
        let line = corpus_counts_line();
        assert!(line.contains("clippy 120"), "{line}");
        assert!(line.contains("kernel 1157"), "{line}"); // Batch 437: +3 (entries_gpu_175, the mlx 83-commit window kernel tranche — Plan 421 / Research 463, ml-explore/mlx @ 9cb7f69b MIT: affine-bias-term-trailing-group-axis-mma-hi-lo-sums + few-outputs-split-second-pass-break-even + class-relative-split-cap-min-partition-work, ALL NotBenchable-by-platform); prior Batch 430: +1 (entries_gpu_174, the omarchy-mlx Vulkan barrier-scope distill — Research 433, joshuaswarren/omarchy-mlx @ 52ac565 PR 604, MIT fork-local (MLX upstream has NO Vulkan backend): compute-to-compute-narrow-barrier-transfer-guarded (Dispatch), NotBenchable-by-domain; +1 count-neutral census face on merge-dispatches gpu_02; prior Batch 427: +9 (entries_gpu_173, the pico-dgx-ds4 engine distill — Plan 420 / Research 454, Picom-code/pico-dgx-ds4 @ 922dddb1, ALL NotBenchable-by-domain: certified-argmax-residual-bound-shared-across-shards (B) + copy-drafts-verified-never-trusted-single-request-steps (D) + pad-rows-duplicate-last-real-row-mask-state-writers (A) + decision-bits-identical-across-shards-fixed-order-on-reduced-stats (N) + gumbel-noise-keyed-seed-position-id-shared-draft-verify (E) + topology-keyed-collective-hop-count-bits-frozen (E) + smallest-fitting-slot-class-first-keep-large-for-long (D) + batch-aware-expert-reroute-never-single-session (H) + tile-local-exponent-base-coding-raw-escape (N); fixtures b427 43/43 standalone debug AND -O; the faces F1/F3/F5/F7/F9/F10/F11/F12 count-neutral on their OWNERS); prior Batch 425: +4 (entries_gpu_172, the TK 2.0 distill — Plan 419 / Research 453, ALL NotBenchable-by-platform); prior Batch 421: +7 (entries_gpu_171, the cuda-async non-reactor residue — the B419 T0b staged lane, Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e: frame-confusion-unrepresentable-distinct-atom-variants + thread-local-take-restored-on-every-exit-path + sticky-driver-mode-ends-before-panic-resumes + memoized-device-value-reorders-consumer-stream-on-handoff + graph-capture-bans-allocating-ops-replay-readdresses [all Dispatch] + arg-arena-interior-pointers-materialized-at-consume-only [MemoryAccess] + once-executor-unwind-settles-failed-waiters-released [Dispatch]; ALL suggestion-only NotBenchable-by-domain; the leak.rs funnel folds into the memoized handoff; 5 faces DROPPED unverifiable; prior Batch 419: +4 (entries_gpu_170, the cuda-async completion-reactor transcription — flag-write-completion-reactor-amortizes-notification + wake-without-complete-fault-resolves-at-waiter-poll + bounded-inline-spin-before-completion-registration [all Dispatch] + transition-gated-unpark-scanner-armed-count-park-gate [Parallelism], Plan 415 / Research 450, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; ALL suggestion-only NotBenchable-by-domain; +2 count-neutral faces on gpu_148 [the probe-memo HOST twin] + gpu_111 [the Drop-path three-way health dispatch + the exclusion half]; the B417 census-arm repair rode — entries_gpu_169 joined both G1 censuses, the B379/B404 class); prior Batch 417: +3 (entries_gpu_169, the cuda-rust distill — hw-queue stealing + launch-invariant guard placement + empty-side pre-arrive, Plan 413 / Research 448, f35d6ccc2e); prior Batch 412: +1 (entries_gpu_168, the mlxfast staged pool — route-bound-at-construction-hot-closure-shape-predicate-only joins Dispatch, Plan 411 / Research 445, the Research 437 staged candidates, 0c7c3923; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict entries_10 Batch 182, same repo lineage); prior Batch 411: +4 (entries_gpu_167, the four mlx residual slices — B410's staged leads: bounds bitmask + dilation odometer + width-fallback pairing + tier ladder); prior Batch 410: +6 (entries_gpu_166, the vendored-mlx conv/reduce slice); prior Batch 409: +2; prior Batch 404: +4 (entries_gpu_164, the mlx #4927 cuda-window-sdpa pack, Plan 403 / Research 438: windowed-parameter-nyi-gate-forces-full-work-fallback (D, the LEAD) + slice-operand-to-window-before-kernel (A) + dependency-version-known-wrong-window-refusal (N) + fused-vjp-ungeneric-direction-falls-back-not-throw (D), ml-explore/mlx @ 58d91ee81a86dd9710123ec42e7ff91f6d1d21b1 MIT; +2 count-neutral faces on gpu_65 gqa-zero-stride + gpu_150 compiled-handle-key-completeness); prior: Batch 402: +2 (entries_gpu_163, the mlxfast-27b delta residue, Plan 402 / Research 437: verify-window-weight-load-amortization-exact + splitk-reduce-consumed-in-place-by-consumer-kernel, Layr-Labs/mlxfast-bonsai2-27b-engine @ 0c7c3923 MIT; +2 count-neutral faces on gpu_14 + ane-procedure-bank); prior: Batch 400: +2 (entries_gpu_162, the mvm distill, Plan 400 / Research 435: version-snapshot-reader-before-next-publisher + parked-waiters-release-off-worker, Bobliuuu/mvm @ 60c42deb Magni-license transcription-only; +1 count-neutral FACE on rust_perf entries_74); prior: Batch 398: +8 (entries_gpu_161, the mlx-serve return-visit delta, Plan 398 / Research 432: io-gpu-preemption-dispatch-budget (the LEAD) + constant-materializes-in-activation-dtype + measured-round-cost-spec-controller + specdec-gate-metric-normalized-by-drafts-per-round + specdec-gate-threshold-arch-normalized + specdec-gate-sticky-decline-tail-match-re-enable + mxu-op-exactness-scoping + verify-width-named-scalars-supported-width-list, all suggestion-only NotBenchable; ddalcu/mlx-serve @ 96311b26 MIT — the B242 return visit, every candidate survived the dedup re-run); rust_perf cross-domain +1 (entries_93: prefix-commit-priced-worthiness-typed-outcome); sec +1 (the mdns DiscoveryEgress family seed); +16 count-neutral faces on their OWNERS; prior: Batch 380: +1 (entries_gpu_160, the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta: expert-miss-computes-on-cpu-overlap-gpu-cache — the 8-GB tier's per-miss lane dispatcher joins MoeDispatchBackward; the 3 faces count-neutral, F3 folded in-rule); prior: Batch 379: +3 (entries_gpu_159, the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429: decode-attn-cache-rows-register-direct-occupancy-not-smem-tile + fp32-input-hi-lo-two-fp16-mma-columns + bytes-in-flight-concurrency-not-prefetch-ahead; the 3 faces count-neutral on their owners; F3 the graph-family cluster is a record never a landing); prior: Batch 370: +4 (entries_gpu_158, the mlx-learn certified-KNN + compensated-numerics distill, Plan 383 / Research 415: certified-prefilter-omission-bound-escalate-exact + device-fp64-absent-two-float-compensated-accumulation + exact-ordering-escalating-precision-ladder + overflow-guard-authoritative-sum-repair-after-loop; the 2 faces count-neutral; the batch renumbered 370 pre-landing — the plan-384 sybil lane allocated 369 first-push); prior: Batch 362: +8 (entries_gpu_157, the ThreeRT wgpu-RT distill, Plan 373 / Research 406); prior: Batch 361: 1081 standing (the 07-30i+07-30j staged leads, entries_gpu_146-147 lineage)
        assert!(line.contains("perf 470"), "{line}"); // Batch 441 +5 (entries_117, the open-daytona sandbox-pool control-plane transcription — andylizf/open-daytona @ tip 1cccac4 Apache-2.0 [pin 6c4dfd13 ancestor-verified at T0, quotes re-verified at the tip, two-pin diff in Research 460's Status], Plan 428 / Research 460: R1 queued-timeout-parks-place-for-idempotent-retry [concurrency, the B LEAD — the park/resume admission-fairness law, both falsifiers + the SDK counter-fixture pinned] + R2 deadline-enforcer-runs-out-of-process + R3 enforcement-effect-latch-blocks-retrigger-until-release [R2/R3 separate per the rider] + R4 idempotency-pin-released-on-route-failure + R5 polled-counter-reconciles-only-post-write-rounds, ALL suggestion-only NotBenchable-by-domain — the metric class, the Batch-136 annotation; R6 = the F-R6 FACE on entries_55 (exactly-once stale-pooled retry, count-neutral); R7 floor-epsilon recorded DROP; F1–F4 count-neutral on their OWNERS (entries_58/100/64 + gpu_150); fixtures b441 14/14 standalone debug AND -O; GOAT NONE benchable asserted) ← Batch 440 +9 (entries_116, the git-coworktree CoW-worktree transcription — dwisiswant0/git-coworktree @ v0.1.1 4f5e1810 [tip moved past the verdict pin 0e6c0234, quotes re-verified, two-pin diff in Research 462], Plan 430 / Research 462: R1 clone-eligible-only-when-checkout-writes-identical-bytes + R2 clone-directory-whole-when-every-entry-qualifies [io BENCHABLE model-FS op-count 6.50x/7.77x/7.99x at 64/512/8192, deterministic counts load-invariant] + R3 first-failure-probe-classifies-filesystem-vs-file + R4 owning-program-parser-verifies-byte-format-patch + R5 cow-clone-disk-usage-reads-filesystem-free-delta + R6 on-disk-layout-check-proves-the-clone-happened + R7 stable-temp-name-safe-only-when-identity-derived-and-swept-before-decide + R8 xattr-skipped-per-attribute-never-the-entry + R9 wrapper-passes-through-on-any-parse-doubt, 8 suggestion-only NotBenchable + 1 benchable; fixtures b440 standalone debug AND -O; benchable 148→149, notbenchable 308→316) ← Batch 431 +4 (entries_115, the kumo-engine diskgraph transcription — NVIDIA/kumo-engine @ f4a29e4492ce282da300f9e02f822d440e8171b2, Plan 424 / Research 456: R1 packed-temporal-range-search-key [arithmetic BENCHABLE, bench_spec — the T5 outcome gate read RULE-WITH-CITE: 55.2x/566.9x/4899.8x vs decode-per-entry + the raw-scan control 13.7x/145.7x/1399.3x proving the range-search consumer is the lesson] + R2 sort-access-batch-by-storage-key + R3 k-of-n-sample-sorted-jump-skip + R4 file-backed-mmap-load-refuses-truncation, all io suggestion-only NotBenchable-by-domain — R2's pre-registered falsifier FIRED honestly in the ALU proxy (0.506x/0.295x on the hub mix, 29.1x at 0% dup), regime hardened to parse-cost-dominated; fixtures b431 standalone debug AND -O; 6 count-neutral faces on entries_33/01/04/48/06 + the dist cli-panic-unwind-tables advice) // Batch 439: +3 (entries_114, the nvdriver kernel-init/hygiene distill — QuixiAI/nvdriver @ faf69d52, Plan 433 / Research 466) ← Batch 438 re-pin: 449 (443 + 6: Batch 438 (Plan 432 / Research 465, the unkernel kwemu distill — pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12 — entries_113: rne-host-op-fast-path-with-exact-flag-derivation [arithmetic BENCHABLE, bench_spec pre-registered] + code-cache-survives-coarse-invalidation-by-content-revalidate + guarded-entry-hoists-per-callsite-validation + cohort-admission-warm-keys-at-threshold-quarter + artifact-size-scaled-regroup-threshold + last-byte-tag-subsumes-straddle-check — 1 benchable + 5 suggestion-only NotBenchable-by-domain bench_spec None); prior // Batch 436: +1 (entries_112, the llm.asm eBPF-LSM sigmoid LUT — Plan 429 / Research 461) ← Batch 432: +3 (entries_111, the everystate distill — Plan 425 / Research 457, mattzcarey/everystate @ 68d7036b405b, ALL suggestion-only NotBenchable-by-domain: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial; faces F1 + intern + compile-fallback folded into R1, F2 big-stack on entries_51, count-neutral; fixtures b432_perf 12/12 standalone debug AND -O); prior Batch 429: +3 (entries_110, the hunch eg2cpu distill — Plan 311 / Research 350, undrgrnd-labs/hunch @ 22cf73010b0d, ALL suggestion-only NotBenchable-by-domain: caller-fair-round-robin-dispatch [concurrency B+ lead] + bfmmla-below-fp32-fmla-apple-m5 [simd measured anti-regime] + per-length-thread-pool-selection [concurrency B−]; candidate 5 DROPPED pre-registered, candidate 4 SME lane-intel routed; fixtures b429 3 standalone debug AND -O); prior Batch 426: +7 (entries_109, the resin serving-engine conversion — Plan 294 / Research 328, ekzhang/resin @ 157eb81d, ALL suggestion-only NotBenchable); Batch 427: +7 (entries_108, the pico-dgx-ds4 distill — Plan 420 / Research 454: R6 certified-fast-path-verified-by-slow-path-beside-it + R7 gain-within-bench-swing-paired-held-out-plus-per-step-time-is-the-proof [the GOAT lead; the pre-registered falsifier did NOT fire — paired 153/200 vs median 117/200] + R8 measured-simulated-modelled-label-per-number + R9 external-figures-read-at-pinned-commit-best-per-row-dated + R10 copies-share-experts-and-drafts-distinct-is-the-honest-row + R12 vacuous-digest-equals-its-seed-refuse-loud + R13 io-completion-batch-padded-to-interrupt-threshold; all suggestion-only NotBenchable bench_spec None; fixtures b427_perf 11/11 standalone debug AND -O); prior Batch 425: +1 (entries_106, gpu-bench-input-values-power-throttling — Plan 419 / Research 453, the TK 2.0 distill); prior Batch 417 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin): +1 (entries_105 bench-ratio-omitted-when-baseline-not-live, measurement-honesty suggestion-only NotBenchable-by-domain — the live-baseline provenance axis: hardcoded/borrowed baseline = omit the ratio or measure live via a OnceLock-cached bench binary; fires at home, the box-state law's cousin); prior Batch 418 (Plan 414 / Research 449, the tunazip exact-numerics transcription): +1 (entries_104 exact-accumulation-via-operand-mantissa-bound, arithmetic decision-content NotBenchable-by-model — the pre-registered G2 falsifier fired, bench demoted); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 (entries_103 — sort-key-lazy-when-comparisons-per-item-low [complexity BENCHABLE] + in-loop-interior-remove-single-pass-fold [complexity BENCHABLE, ParetoDominant 71x/4392x/25545x] + opaque-call-out-of-line-protects-caller-hot-state [layout BENCHABLE, 0.838/0.838 two-rustc] + chain-follow-depth-cap-not-visited-set [complexity decision-only] + explicit-stack-dfs-ancestor-set-exit-marker [allocation] + stat-once-per-path-consumers-share-the-result [io]; the R1 GOAT lead DEMOTED at its pre-registered falsifier (18/21 SLOW) to a face on prefilter-skip-density-demotion + 7 more count-neutral faces + T2b sort-by-key mechanism correction); prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +1 (entries_102, wal-bulk-write-defers-auto-checkpoint-growth-keyed-valve — the SQLite-WAL family seed, codegraph + graphicle two-instance landing, io suggestion-only NotBenchable; the 2 count-neutral faces on entries_62 + entries_78); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (entries_101, the relate storage/durability distill — membership-set-inline-words-tier-promote-at-seventeenth (BENCHABLE layout lead) + torn-tail-trim-atomic-replacement-never-truncate-in-place + tolerated-tail-taxonomy-active-only-integrity-tolerance + group-flush-barrier-latch-skip-synced-segment-barrier + hasher-choice-by-key-provenance-not-habit + checkpoint-coalesce-rewrite-units-anti-oscillation-manifest-bound; relatedb/relate @ 144a9c14de RE-PINNED past c20fc310 (#742 docs+refactor moved the WAL sources), quotes re-verified at the NEW pin 2026-11-25; +3 count-neutral faces on exclusive-mkdir-temp-resource-reservation + pack-store-gc-decides-by-recovered-index + the fxhashmap proposer doc; seeds the WAL/durability-integrity family's 3rd-8th members — the corpus had TWO: entries_08 + entries_81 hydradb); prior Batch 413: +6 (entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — allocator-census-blind-to-unprefixed-c-deps + thp-mappings-invisible-to-allocator-resident + sampled-gauge-extremum-between-sparse-exports + reactive-memory-gate-needs-hard-backstop + jemalloc-narenas-scales-with-host-not-cgroup-quota + body-limit-before-decompression-bounds-the-wrong-size, all measurement-honesty suggestion-only NotBenchable-by-domain, totodore.github.io/memory-backpressure/ POST-ONLY, quotes byte-verified at the live page 2026-11-24; +1 count-neutral face on bounded-channel-backpressure; seeds tower·axum admission + jemalloc·allocator-observability, both 0-rule families); prior Batch 412: +4 (entries_99, the mlxfast staged pool, Plan 411 / Research 445 — cache-restore-adopt-or-drop-whole-entry (caching) + acceptance-band-derived-from-own-axis-measured-cv + readiness-wait-liveness-first-deadline-bounded + calibration-band-two-sided-straddles-one-zero-cv-frozen-clock, 0c7c3923 MIT); prior Batch 408: +3 (entries_98, the TKCC road-blog transcription, Plan 407: benchmark-input-distribution-realism + isolated-bench-cache-state-vs-live + harness-overhead-contaminates-us-kernels, all measurement-honesty suggestion-only NotBenchable, together.ai/blog/road-to-together-compiler POST-ONLY the URL the pin; +5 count-neutral faces on kernel hosts gpu_23/gpu_111/gpu_57/gpu_44/gpu_156); prior: Batch 407: +1 (entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441: output-buffer-prezero-when-kernel-writes-all-rows — DEMOTED NotBenchable-by-platform at landing (the falsifier fired: validator ParetoDominated 0/3/0 + the isolated probe 0.967/0.979 twice; the Rust class rides alloc_zeroed's zero-page path — the TORCH win stays decision content), alloc; vLLM 92b52792d + 78f20a5a3 + 34c653886 Apache-2.0; +8 count-neutral faces on kernel hosts gpu_126/gpu_152/gpu_65/popcorn-gated-view/gpu_164/gpu_09/gpu_51/gpu_78; prior: Batch 402: +2 (entries_96, the mlxfast-27b delta residue, Plan 402 / Research 437: score-is-lower-median-pair-never-mean + caller-exclusive-lock-asserted-never-taken, 0c7c3923); prior: Batch 401: +1 (entries_95, the lane-split bar law, Plan 401 / Research 434's staged candidate #2, measurement-honesty suggestion-only NotBenchable-by-domain, ddalcu/mlx-serve @ 96311b26 MIT); prior: Batch 399: +2 (entries_94, the mlx-serve ANE seed's rust_perf half, Plan 399 / Research 432 §Queue slice 2: calibration-probe-swept-band-single-point-outlier + metric-after-normalizer-measures-the-normalizer, both measurement-honesty suggestion-only NotBenchable-by-model; ddalcu/mlx-serve @ 96311b26 MIT); prior: Batch 398: +1 (entries_93, the mlx-serve delta's rust_perf half, Plan 432: prefix-commit-priced-worthiness-typed-outcome — the commit-time worthiness floor + the typed CommitStatus, caching, suggestion-only NotBenchable-by-model; ddalcu/mlx-serve @ 96311b26 MIT); prior: Batch 378: +2 (entries_92, the humanfia pair distill, Plan 393 / Research 427: tuning-source-contamination-filter-vs-scorer-reference + proxy-selection-runs-behavioral-catch-on-survivors, both measurement-honesty suggestion-only NotBenchable; qda @ dc39a02b + humanize @ 565e1205 both Apache-2.0; prior: Batch 377: +2 (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428: sync-async-twin-duplication + box-dyn-future-in-hot-path-colorless, both concurrency suggestion-only NotBenchable — R2 KEPT at the drop-or-keep gate with the anti-regime bounded; prior: Batch 373: +2 (entries_90, the cargo-atlas transcription, Plan 389 / Research 423: child-exchange-concurrent-bounded-drain + serialize-under-cap-refuses-before-spawn, both io suggestion-only NotBenchable — R4 landed DISTINCT at authoring vs B274 (admission-before-work, metadata-derivable) + entries_58 (reserve-commit-evict accounting, race window); prior: Batch 376: +2 (entries_89, the anemll branch-delta rust_perf half, Plan 387 / Research 421: 2 caching rules — snapshot-state-kv-prefix-consistency-drop-invalid + hybrid-state-prefix-snapshot-reuse, all suggestion-only NotBenchable; 2 count-neutral FACES on entries_74 hosts; prior: Batch 375: +5 (entries_88, the laya round-2, Plan 391 / Research 425: 2 measurement-honesty + 1 arithmetic + 1 allocation + 1 caching, all suggestion-only; prior: Batch 374: +4 (entries_87, the laya 0.5.0-surface re-distill, Plan 390 / Research 425: 2 complexity + 2 measurement-honesty, 1 face folded in-notes); prior: Batch 372: +4 (entries_86, the infinity tokio-family distill, Plan 310 / Research 349: 3 concurrency + 1 allocation, 2 count-neutral faces); prior: Batch 369: +6 (entries_84, the sybil inference-optimisation-skill distill, Plan 384 / Research 417: the six measurement-honesty rules, all suggestion-only NotBenchable; the 3 faces count-neutral); prior: Batch 368: +2 (entries_83, the kache build-cache distill, Plan 382 / Research 414); prior: Batch 367: +3 (entries_82, the opal reactive-optimizer harness measurement-integrity tranche, Plan 381 / Research 413: eval-window-state-restore-roundtrip-detection + capacity-gated-exact-undo-loud-degrade + self-caused-wait-excluded-from-rate-estimate, all suggestion-only NotBenchable); prior: Batch 365: +6 (entries_81, the hydradb SECOND storage tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 (entries_80, the hydradb object-store-graph-db distill first tranche, Plan 379 / Research 411); prior: Batch 363: +4 (entries_79, the hotpath.rs CI-benchmarking blog quartet, Plan 374 / Research 407); prior: Batch 362: +1 (entries_78, the ThreeRT sealed driver pipeline cache, Plan 373 / Research 406 R6); prior: Batch 361: 337 (entries_77, the polars staged-leads conversion, Plan 372 / Research 405 residue); prior: Batch 360: 334 (entries_76, the polars revisit #2 delta, Plan 371 / Research 405); prior: Batch 359: +5 (the ajika persistent-incrementality family, entries_75, Plan 370 / Research 403); prior: Batch 358: +5 (the splash lane-B ANE/host five, entries_74, Plan 369 / Research 345 lane B); prior: Batch 355: +4 (the sglang unified-memory distill, entries_73, Plan 365 / Research 399) ← Batch 439: 452 (449 + 3: entries_114, the nvdriver kernel-init/hygiene distill — QuixiAI/nvdriver @ faf69d52, Plan 433 / Research 466: R1 zero-repr-valid-in-place-init-state-design + R2 static-template-byte-copy-preserves-padding-no-fcns + R3 no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill, all layout suggestion-only NotBenchable-by-domain; fixtures b439 standalone debug AND -O); sec 115 -> 118 (+3: slot-token-serial-epoch-stale-foreign-refusal + device-live-resource-no-freeing-drop-quiescence-close [DropLeak #4] + wire-decode-bounded-fieldwise-never-caller-pointer, fixtures b439_sec standalone debug AND -O)
        assert!(line.contains("sec 118"), "{line}"); // Batch 436: +2 (the llm.asm eBPF-LSM egress-gate pair — calibrated-egress-gate-confidence-gated-deny + process-recurrent-taint-carry-across-spawn, Plan 429 / Research 461) ← Plan-421 tranche: +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type-narrow-once-at-store + two-sided-encoded-magnitude-matching + magic-anchor-bits-encode-via-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT, all suggest-only Numerics, Detector-none-at-landing); Batch 424 (Plan 417 / Research 451, the security-tools sweep — SkillSpector @ 02894ec5 Apache-2.0 + trufflehog @ 23255461 AGPL-3.0 transcription-only + strix @ 9ed84f99 Apache-2.0 LICENSE-verified at T0 + nuclei @ 12d12a40 MIT): +5 (unicode-deception-trojan-source-identifiers + nested-archive-unbounded-depth + consent-digest-bound-approval + static-handler-serves-dotfiles + probe-unknown-tri-state, all suggest-only InputValidation; T-A3 dropped at the pre-registered scope ruling — sec is .rs-only, the CI-YAML surface routes to a scan-lane check; tranche B (9 contestables) + faces NOT landed, drop paths named in the plan; fixtures b422_sec 5×4 arms standalone-executed pre-entry, the gate caught the F4 final-component-only check serving .git/config); prior Batch 420 (Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only, RE-PINNED at T0 from the verdict pin 38c7477c — upstream revived, quotes re-verified at the tip): +5 (safety-prompt-hardening-code-owned-tail + approval-rule-parsed-argv-prefix-not-string + llm-gate-closed-schema-decision-in-code + first-run-admin-claim-one-time-token + credential-rebind-partial-update-explicit-position, all suggest-only InputValidation; the R3 bounded-reparse fold + the alwaysallow_denylist face ride R2, the R5/R8 faces ride their owners, R7 intake thin; fixtures b420_sec 20 arms standalone-executed pre-entry; T0b: PinnedDialer = the batch-415 egress-resolve rule's positive instance, count-neutral); prior Batch 415 (Plan 396 / Research 430): +2 (the graphicle sec half — egress-resolve-pinned-address-validate + sqlite-store-path-nofollow-parent-resolve, both suggest-only InputValidation, Graphicle-AI/graphicle @ b0bb4140 Apache-2.0; fixtures b415_sec 7/7 standalone-executed pre-entry, the gate caught the shared-temp race + the double-resolve model); prior Batch 412: +2: +2 (the mlxfast staged pool, Plan 411 / Research 445 — retired-mode-named-refusal-not-deletion + entity-keyed-envelope-widen-tripwire, both suggest-only InputValidation, 0c7c3923); prior Batch 402: +1 (deny-list-completeness-gated-emitted-last, the confinement-profile assembly law, Plan 402 / Research 437, InputValidation suggest-only, mlxfast-bonsai2-27b-engine @ 0c7c3923 — the arena reorg's submission-security lane); prior: Batch 398: +1 (mdns-discovery-fed-egress-unauthenticated, the zero-config-discovery-fed-egress family SEED — the new SecFamily::DiscoveryEgress APPEND-ONLY, Plan 398 / Research 432, ddalcu/mlx-serve @ 96311b26 MIT, InputValidation-class sibling suggest-only; prior: Batch 378: +1 (agent-child-unsandboxed-account-authority, the coganchor fence-construction posture, Plan 393 / Research 427, InputValidation suggest-only, humanize @ 565e1205 + qda @ dc39a02b both Apache-2.0; prior: Batch 373: +2 (the cargo-atlas pair, Plan 389 / Research 423: external-helper-config-pinned-invocation + subprocess-argument-injection-pinned-flags, both InputValidation suggest-only, CWE-88/CWE-426-adjacent; the F1 helper-output-membership face on B342 count-neutral; prior: Batch 375: +1 (per-item-bound-not-batch-max, Plan 391 / Research 425 round 2; prior: Batch 374: +2 (the laya serving-boundary pair, Plan 390 / Research 425: request-amplification-guard-before-expensive-path + callable-naming-wire-fields-refused-not-dropped, both InputValidation suggest-only; the 2 faces count-neutral); prior: Batch 370: +1 (clamp-emits-tail-error-term, the mlx-learn clamp-accounting transcription, Plan 383 / Research 415, suggest-only Numerics); prior: Batch 367: +2 (the opal harness sec half, Plan 381 / Research 413: agent-code-static-boundary-diagnostics-never-gate + stale-proposal-merges-against-shown-base, both InputValidation suggest-only); prior: Batch 366: +5 (the rounding-bugs numerics transcription, Plan 380 / Research 412: gelu-tanh, kl-penalty, variance, decay-gate, logit-clamp) + the R6 accumulation FACE (count-neutral, riding wide-reduction-precision-split); prior: Batch 353: +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397: the lead rides PanicSafety, TrustedImpl x2, ProcessState x1); prior: Batch 352: +4 (the LoNE ANE-numerics four, the sec Numerics family, Plan 362 / Research 395); prior: Batch 351: +5 (the foxguard distill, Plan 361 / Research 394) ← Batch 439: sec 118 (115 + 3: the nvdriver distill, Plan 433 / Research 466 — slot-token-serial-epoch-stale-foreign-refusal [InputValidation] + device-live-resource-no-freeing-drop-quiescence-close [DropLeak family member #4] + wire-decode-bounded-fieldwise-never-caller-pointer [InputValidation, the wire family STRUCTURE axis lead]; QuixiAI/nvdriver @ faf69d52 MIT, fixtures b439_sec standalone debug AND -O)
        assert!(line.contains("docker 31"), "{line}");
        assert!(line.contains("dist 8"), "{line}");
        assert!(line.contains("shader 8"), "{line}");
        assert!(line.contains("ane 22"), "{line}"); // Plan 377 seed (6) + Batch 376 (+7) + Batch 399 (+8) + Batch 401: +1 (the procedure-bank wrong-API-twin, Plan 401 / Research 434's staged candidate #1, ddalcu/mlx-serve @ 96311b26 MIT); prior: Batch 376: +7 (the anemll wave, Plan 387 / Research 421) + Batch 399: +8 (the mlx-serve ANE seed wave M1–M8, Plan 399 / Research 432 §Queue slice 2)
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
        assert_eq!(by_label("shader"), 8);
        assert_eq!(by_label("ane"), 22); // Plan 377 seed (6) + Batch 376: +7 (the anemll wave) + Batch 399: +8 (the mlx-serve wave) + Batch 401: +1 (the procedure-bank wrong-API-twin)
        // Biggest first, ties stable (dist before shader): the eight
        // compiled domains, no unnumbered survivors in the bars.
        let labels: Vec<&str> = rows.iter().map(|r| r.label).collect();
        assert_eq!(
            labels,
            vec![
                "kernel", "perf", "clippy", "sec", "docker", "ane", "dist", "shader"
            ]
        );
        assert_eq!(rows[0].total, 1934); // Batch 441 (Plan 428 / Research 460): +5 (perf 465->470, entries_117 — the open-daytona sandbox-pool transcription); prior Batch 440 (Plan 430 / Research 462): +9 (perf 456->465, entries_116 — the git-coworktree CoW-worktree transcription); prior Batch 431 (Plan 424 / Research 456): +4 (perf 452->456, entries_115 — the kumo-engine diskgraph transcription: R1 packed-temporal-range-search-key BENCHABLE + R2/R3/R4 io suggestion-only; 6 count-neutral faces) // Batch 439 ← Batch 439 (Plan 433 / Research 466): +6 (perf 449->452, entries_114 — the nvdriver kernel-init/hygiene distill, QuixiAI/nvdriver @ faf69d52: R1 zero-repr-valid-in-place-init-state-design + R2 static-template-byte-copy-preserves-padding-no-fcns + R3 no-fill-copy-calls-byte-loop-blackbox-defeats-llvm-fill, all layout suggestion-only NotBenchable-by-domain; sec 115->118: slot-token-serial-epoch-stale-foreign-refusal + device-live-resource-no-freeing-drop-quiescence-close [DropLeak #4] + wire-decode-bounded-fieldwise-never-caller-pointer; fixtures b439 + b439_sec standalone debug AND -O) || prior Batch 438 (Plan 432 / Research 465): +6 (perf 443->449, entries_113 — the unkernel kwemu distill, pithings/unkernel @ ad2302694d52105f94d9ea5afeaf92ad22deca12: rne-host-op-fast-path-with-exact-flag-derivation [arithmetic BENCHABLE, bench_spec pre-registered] + 5 suggestion-only NotBenchable-by-domain) ← Batch 437 (Plan 421 / Research 463): +3 (kernel 1154->1157, entries_gpu_175) ← Batch 436 (Plan 429 / Research 461): +3 (sec 113->115, perf 442->449) ← Batch 432: +3 (rust_perf entries_111, the everystate distill, Plan 425 / Research 457 — mattzcarey/everystate @ 68d7036b405b: parallel-results-identical-ordered-merge-impure-fallback + sound-cache-admission-read-set-delta + cache-pays-measured-per-unit-interleaved-trial, ALL suggestion-only NotBenchable-by-domain); prior Plan-421 sec tranche (e07965c9, zed-5426a3b4@amo): +4 (the mlx 83-commit window numerics quartet — round-to-odd-intermediate-narrowing + accumulate-in-accumulator-type + two-sided-encoded-magnitude + magic-anchor-unsigned-wrap, ml-explore/mlx @ 9cb7f69b MIT transcription-only; the lane's corpus string landed with mangled escape sequences that broke the lib build — repaired 2026-11-28 zed-r1262@amo, escapes joined + the pin moved to the measured truth here; the lane's kernel + rust_perf tranches + gates remain LIVE-LEASED, zed-5426a3b4@amo exp 2026-12-01T01:00Z); prior Batch 430: +1 (kernel_opt entries_gpu_174, the omarchy-mlx Vulkan barrier-scope distill, Research 433 — joshuaswarren/omarchy-mlx @ 52ac565 PR 604 MIT fork-local: the narrow compute-to-compute dispatch barrier, NotBenchable-by-domain; the census face count-neutral); prior Batch 429: +3 (rust_perf entries_110, the hunch eg2cpu distill, Plan 311 / Research 350 — undrgrnd-labs/hunch @ 22cf73010b0d: caller-fair-round-robin-dispatch + bfmmla-below-fp32-fmla-apple-m5 + per-length-thread-pool-selection, ALL suggestion-only NotBenchable-by-domain); prior Batch 426: +7 (rust_perf entries_109, the resin serving-engine conversion, Plan 294 / Research 328); Batch 427: +16 (kernel_opt entries_gpu_173 ×9 + rust_perf entries_108 ×7 — the pico-dgx-ds4 engine distill, Plan 420 / Research 454, Picom-code/pico-dgx-ds4 @ 922dddb1, ALL suggestion-only NotBenchable-by-domain; fixtures b427 43/43 + b427_perf 11/11 standalone pre-entry; the faces F1/F3/F5/F7/F9/F10/F11/F12 count-neutral on their OWNERS); prior Batch 425: +5 (kernel_opt entries_gpu_172 ×4 + rust_perf entries_106 ×1 — the ThunderKittens 2.0 distill, Plan 419 / Research 453, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT, ALL suggestion-only NotBenchable-by-platform; faces F1-F3 count-neutral on the B417/B323/B137 owners; fixtures b425 15/15 standalone pre-entry); prior Batch 424: +5 (sec — the on-chain ledger state-machine family, Plan 418 / Research 452, lean-svm @ dd409de0 + percolator @ afdadeca; fixtures b424_sec 5×4 arms standalone pre-entry); prior Batch 423: +5 (sec — tranche B, Plan 417 / Research 451, trufflehog + semgrep-rules + strix + SkillSpector + nuclei); prior Batch 422: +5 (sec — the security-tools sweep tranche A, Plan 417 / Research 451); prior Batch 421: +7 (kernel_opt entries_gpu_171, the cuda-async non-reactor residue — the B419 T0b staged lane, Plan 416, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; ALL suggestion-only NotBenchable; the leak.rs funnel folded into the memoized handoff; 5 faces DROPPED unverifiable; the T6 emit-status rule rode per Issue 260); prior Batch 420: +5 (sec entries — the ARTEX transcription, Plan 404 / Research 439, BaaRai/ARTEX @ 3cb0638 AGPL-3.0 transcription-only; fixtures b420_sec 20 arms standalone pre-entry); prior Batch 419: +4 (kernel_opt entries_gpu_170, the cuda-async completion-reactor transcription, Plan 415 / Research 450, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e; +2 count-neutral faces on gpu_148 + gpu_111); prior Batch 417: +4 (kernel_opt +3 entries_gpu_169 + rust_perf +1 entries_105, Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e); prior Batch 418: +1 rust_perf (entries_104, exact-accumulation-via-operand-mantissa-bound, Plan 414 / Research 449); prior Batch 416 (Plan 405 / Research 440, the uutils/coreutils 0.13.0 transcription): +6 rust_perf (entries_103 — 3 BENCHABLE: sort-key-lazy-when-comparisons-per-item-low + in-loop-interior-remove-single-pass-fold + opaque-call-out-of-line-protects-caller-hot-state; 3 NotBenchable: chain-follow-depth-cap + explicit-stack-dfs-ancestor-set-exit-marker + stat-once-per-path; the R1 demote face + 7 faces count-neutral + T2b sort-by-key correction); prior prior Batch 415 (Plan 396 / Research 430 + the staged Plan 385 / Research 418): +3 (rust_perf +1 entries_102 the wal-bulk-write valve + sec +2 the graphicle pair; the 2 rust_perf faces count-neutral); prior Batch 414 (nominal, Plan 388 / Research 422): +6 (rust_perf entries_101, the relate storage/durability distill — relatedb/relate @ 144a9c14de RE-PINNED past c20fc310, quotes re-verified at the NEW pin 2026-11-25; the 3 faces count-neutral); prior Batch 413: +6 (rust_perf entries_100, the memory-backpressure blog distill, Plan 412 / Research 446 — six measurement-honesty rules; the bounded-channel face count-neutral); prior Batch 412: +7 (kernel +1 entries_gpu_168 the route-bound rule + rust_perf +4 entries_99 the mlxfast staged pool + sec +2 the retired-mode refusal + the envelope tripwire, Plan 411 / Research 445, 0c7c3923 — the per-step candidate dropped at dedup); prior Batch 411: +4 (kernel entries_gpu_167, the four mlx residual slices — B410's staged leads, Plan 410 / Research 444; prior Batch 410: +6 (kernel entries_gpu_166, the vendored-mlx conv/reduce slice, Plan 409 / Research 449 — winograd mma-chain + admission-floor + atomic-elision + tile-hoist + nan-preflight + logical-bitcast; the 5 faces count-neutral); prior Batch 409: +2 (kernel entries_gpu_165, the Prism fork ternary-quant family residue, Plan 408 / Research 442 — min-max-range-scale-asymmetric-block-codec + offset-block-dot-block-sum-dp4a-correction; the 3 faces count-neutral); prior: Batch 408: +3 (rust_perf entries_98, the TKCC road-blog transcription, Plan 407 — 3 measurement-honesty rules; the 5 kernel faces count-neutral); prior: Batch 407: +1 (rust_perf entries_97, the vLLM GDN family rust_perf half, Plan 406 / Research 441; the 8 faces count-neutral); prior: Batch 404: +4 (kernel entries_gpu_164, the mlx #4927 cuda-window-sdpa pack, Plan 403 / Research 438: windowed-parameter-nyi-gate-forces-full-work-fallback + slice-operand-to-window-before-kernel + dependency-version-known-wrong-window-refusal + fused-vjp-ungeneric-direction-falls-back-not-throw; the 2 faces count-neutral); prior: Batch 402: +5 (kernel +2 entries_gpu_163 the mlxfast-27b delta residue + rust_perf +2 entries_96 + sec +1 the deny-list rule, Plan 402 / Research 437); prior: Batch 401: +2 (ane +1 the procedure-bank wrong-API-twin + rust_perf +1 entries_95 the lane-split bar law, Plan 401 / Research 434's two staged candidates); prior: Batch 400: +2 (kernel entries_gpu_162 the mvm distill, Plan 400 / Research 435 — version-snapshot-reader-before-next-publisher + parked-waiters-release-off-worker, Bobliuuu/mvm @ 60c42deb; the entries_74 face count-neutral); prior: Batch 399: +10 (ane +8 the mlx-serve ANE seed wave M1–M8, rust_perf +2 entries_94, Plan 399 / Research 432 §Queue slice 2; the 2 count-neutral faces on first-layer-ahead-submission + ane-prediction-gap); prior: Batch 398: +10 (kernel +8 entries_gpu_161 the mlx-serve return-visit delta, rust_perf +1 entries_93, sec +1 the mdns DiscoveryEgress seed, Plan 398 / Research 432); prior: Batch 380: +1 kernel (entries_gpu_160, the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta — the 8-GB tier's expert-miss lane dispatcher; the 3 faces count-neutral); prior: Batch 379: +3 kernel (entries_gpu_159, the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429; the 3 faces count-neutral); prior: Batch 378: +2 perf (entries_92, the humanfia pair distill) +1 sec (agent-child-unsandboxed-account-authority); prior: Batch 377: +2 perf (entries_91, the colorless write-once controlflow family seed, Plan 394 / Research 428); prior: Batch 373: +2 perf (entries_90, the cargo-atlas pair) +2 sec (the cargo-atlas pair); prior: Batch 376: +2 perf (entries_89) +7 ane (the anemll wave); prior: Batch 375: +5 perf (entries_88) +1 sec (per-item-bound; the in-notes face count-neutral); prior: Batch 374: +4 perf (entries_87, the laya re-distill, Plan 390 / Research 425) +2 sec (the laya serving-boundary pair; the 2 faces count-neutral); prior: Batch 372: +4 perf (entries_86, the infinity tokio-family distill, Plan 310 / Research 349; the 2 faces count-neutral; STALE-PIN REPAIR: this total read 1707 through B371-R1's +1 — the batch moved the corpus without re-pinning here, repaired to the measured truth 1708, +4 = 1712); prior: Batch 370: +4 kernel (entries_gpu_158, the mlx-learn distill, Plan 383 / Research 415; the 2 faces count-neutral) +1 sec (clamp-emits-tail-error-term, suggest-only Numerics); prior: Batch 369: +6 perf (the sybil inference-optimisation-skill distill, entries_84, Plan 384 / Research 417; the 3 faces count-neutral); prior: Batch 368: +2 perf (the kache build-cache distill, Plan 382 / Research 414; the 3 faces count-neutral); prior: Batch 367: +3 perf +2 sec (the opal harness transcription, Plan 381 / Research 413); prior: Batch 366: +5 sec (the rounding-bugs numerics transcription, Plan 380 / Research 412; the R6 face count-neutral); prior: Batch 365: +6 perf (entries_81, the hydradb SECOND storage tranche, Plan 379 T3 / Research 411); prior: Batch 364: +5 perf (entries_80, the hydradb distill first tranche, Plan 379 / Research 411); prior: Batch 363: +4 perf (entries_79, the hotpath.rs CI-benchmarking blog quartet, Plan 374 / Research 407); prior: Plan 377: +6 (ane seed, Research 409 R1–R6) + Batch 362: +8 kernel (entries_gpu_157) +1 perf (entries_78) over 1654 — Batch 361: rust_perf +3 (entries_77, the polars staged-leads conversion, Plan 372 / Research 405 residue); prior: Batch 360: rust_perf +2 (entries_76, the polars revisit #2 delta, Plan 371 / Research 405); prior: Batch 359: rust_perf +5 (the ajika persistent-incrementality family, entries_75, Plan 370 / Research 403); prior: Batch 353: sec +4 (the FORGE Lab std memory-safety transcription, Plan 363 / Research 397); prior: Batch 352: sec +4 (the LoNE ANE-numerics four, Plan 362 / Research 395); prior: Batch 358: rust_perf +5 (the splash lane-B ANE/host five, entries_74, Plan 369 / Research 345 lane B); prior: Batch 355: rust_perf +4 (the sglang unified-memory distill, entries_73, Plan 365 / Research 399); prior: Batch 354: kernel +3 (the sgl-muse-mega code-cache + cross-step-routing distill, Plan 364 / Research 398); prior: Batch 356: rust_perf +4 (entries_72, the r/rust AI-appeasement quartet, Plan 366 / Research 400); prior: Batch 357: kernel +2 (the moeshift distill, Plan 367 / Research 401); prior: Batch 351: sec +5 (the foxguard distill, Plan 361 / Research 394); prior: Batch 350: sec +5 (the 0sec distill, Plan 356 / Research 388); prior: Batch 349: rust_perf +2 (entries_71, Plan 360 / Research 393); prior: Batch 348: clippy +2 (approx_constant + useless_vec — the P111 + P112 corpus gaps, plan 359); prior: Batch 347: clippy +1 (let_unit_value — the P120 rulewright-miss trio, plan 358); prior: plan 354: clippy +2 (the doc-section pair, the Bench-141 dual-evidence heads); prior: Batch 345: perf +5 (entries_70, the LocalSR distill, Plan 357 / Research 389) + sec +1 (the execution-artifact trust ladder) + kernel +1 (entries_gpu_154, the backend acceptance gate); prior: Batch 343: perf +2 (entries_69, the sccache cache-layer pair, Plan 355 / Research 387); prior: Batch 342: sec +2 (the harness-adapters pair, Plan 352 / Research 385); prior: Batch 341: kernel +2 (entries_gpu_153) + perf +1 (entries_68, the metal-graph pair + the measurement-honesty rule, Plan 350 / Research 383); prior: Batch 340: perf +2 (entries_67) + sec +2 (the SPILLWAY pair, Plan 349 / Research 381); P118: clippy +3 (plan 353)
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
