//! The repair-harness rollout record (Issue 268 T4; riir-train plan 392).
//!
//! One row per repair episode, in the existing trajectory store
//! (`.refine/trajectories.kv`), under its own `repair:` key namespace. That
//! namespace is disjoint from `traj:` / `learn:` / `pair:` by construction,
//! so these rows never touch evidence tiers, outcome counters or retrieval.
//! riir-train harvests them as bytes through the store it already reads
//! (riir-train plan 510 T0.2); there is no crate edge between the repos.
//!
//! Rows are construction-deterministic: no wall-clock field. The key is the
//! episode digest, so re-recording an identical episode writes nothing (the
//! `pair:` family's idempotence law).

use crate::repair_oracle::OracleVerdict;
use crate::reward_guard::GuardRefusal;
use crate::traj_store::TrajStore;

/// The key namespace for repair episodes.
pub const REPAIR_PREFIX: &[u8] = b"repair:";

/// One repair episode at rest.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RepairEpisodeRow {
    /// The run that produced the episode (joins to the heal run log).
    pub run_id: String,
    /// blake3 hex of the task statement (the miss / failing-pin spec).
    pub task_digest: String,
    /// The tool calls in order, by tool name (`read_file`, `apply_patch`,
    /// `cargo_check`, `cargo_clippy`, `cargo_test`).
    pub tool_calls: Vec<String>,
    /// blake3 hex of the final diff (empty diff hashes the empty string).
    pub diff_digest: String,
    /// The oracle verdict label ([`verdict_label`]).
    pub verdict: String,
    /// The pin the verdict names, when it names one.
    pub verdict_pin: Option<String>,
    /// The guard refusal label, when the diff was refused before grading.
    pub guard_refusal: Option<String>,
}

/// Stable label + named pin for an oracle verdict.
#[must_use]
pub fn verdict_label<'a>(v: &OracleVerdict<'a>) -> (&'static str, Option<&'a str>) {
    match *v {
        OracleVerdict::Pass => ("pass", None),
        OracleVerdict::NoTarget => ("no-target", None),
        OracleVerdict::NotRedBefore(k) => ("not-red-before", Some(k)),
        OracleVerdict::NotGreen(k) => ("not-green", Some(k)),
        OracleVerdict::Regressed(k) => ("regressed", Some(k)),
        OracleVerdict::Unmeasured(k) => ("unmeasured", Some(k)),
    }
}

/// blake3 hex of `bytes`.
#[must_use]
pub fn digest_hex(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

impl RepairEpisodeRow {
    /// Build a row from one episode's parts. A guard refusal takes precedence
    /// over the verdict: the oracle never grades a refused diff, so the
    /// verdict is recorded as `refused`.
    #[must_use]
    pub fn new(
        run_id: &str,
        task: &str,
        tool_calls: &[&str],
        diff: &str,
        verdict: &OracleVerdict<'_>,
        refusal: Option<GuardRefusal>,
    ) -> Self {
        let (label, pin) = match refusal {
            Some(_) => ("refused", None),
            None => verdict_label(verdict),
        };
        Self {
            run_id: run_id.to_string(),
            task_digest: digest_hex(task.as_bytes()),
            tool_calls: tool_calls.iter().map(|t| (*t).to_string()).collect(),
            diff_digest: digest_hex(diff.as_bytes()),
            verdict: label.to_string(),
            verdict_pin: pin.map(str::to_string),
            guard_refusal: refusal.map(|r| r.label().to_string()),
        }
    }

    /// The row key: `repair:{first 12 bytes hex of blake3(run|task|diff)}`.
    #[must_use]
    pub fn key(&self) -> Vec<u8> {
        let mut h = blake3::Hasher::new();
        h.update(self.run_id.as_bytes());
        h.update(b"\x1f");
        h.update(self.task_digest.as_bytes());
        h.update(b"\x1f");
        h.update(self.diff_digest.as_bytes());
        let id = h.finalize().to_hex();
        let mut key = REPAIR_PREFIX.to_vec();
        key.extend_from_slice(&id.as_bytes()[..24]);
        key
    }
}

impl TrajStore {
    /// Record one repair episode. Returns `true` if bytes were written
    /// (`false` = the identical episode was already stored).
    ///
    /// # Errors
    ///
    /// KV put / JSON encode failure.
    pub fn record_repair_episode(&self, row: &RepairEpisodeRow) -> Result<bool, String> {
        self.put_row_if_changed(&row.key(), row)
    }

    /// All stored repair episodes, in key order. A corrupt row is named and
    /// skipped, never fatal (the import-path convention).
    #[must_use]
    pub fn repair_episodes(&self) -> Vec<RepairEpisodeRow> {
        self.scan_prefix_docs(REPAIR_PREFIX, "repair")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_root(name: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("riir_repair_episode_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn episodes_round_trip_and_re_record_is_idempotent() {
        let root = tmp_root("rt");
        let (store, bad) = TrajStore::open(&root).unwrap();
        assert_eq!(bad, 0);
        let pass = RepairEpisodeRow::new(
            "run-1",
            "fix E0308 in src/a.rs",
            &["read_file", "apply_patch", "cargo_check"],
            "--- a\n+++ b\n",
            &OracleVerdict::Pass,
            None,
        );
        let refused = RepairEpisodeRow::new(
            "run-1",
            "fix E0308 in src/a.rs",
            &["apply_patch"],
            "--- tests/x.rs\n",
            &OracleVerdict::Pass,
            Some(GuardRefusal::TestFile),
        );
        assert!(store.record_repair_episode(&pass).unwrap());
        assert!(store.record_repair_episode(&refused).unwrap());
        assert!(
            !store.record_repair_episode(&pass).unwrap(),
            "identical episode writes nothing"
        );
        let rows = store.repair_episodes();
        assert_eq!(rows.len(), 2);
        assert!(rows.contains(&pass) && rows.contains(&refused));
        assert_eq!(refused.verdict, "refused");
        assert_eq!(refused.guard_refusal.as_deref(), Some("test-file"));
        // The repair namespace never leaks into trajectory retrieval.
        assert_eq!(store.dump(), [] as [crate::traj_store::TrajRowDoc; 0]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn verdict_labels_name_their_pin() {
        assert_eq!(
            verdict_label(&OracleVerdict::Regressed("test:lib")),
            ("regressed", Some("test:lib"))
        );
        assert_eq!(verdict_label(&OracleVerdict::Pass), ("pass", None));
        let row = RepairEpisodeRow::new(
            "r",
            "t",
            &[],
            "",
            &OracleVerdict::NotGreen("clippy:x"),
            None,
        );
        assert_eq!(row.verdict_pin.as_deref(), Some("clippy:x"));
        assert_eq!(row.key().len(), REPAIR_PREFIX.len() + 24);
    }
}
