//! Plan 335 P1.3 — the cluster client's per-repo consent layer.
//!
//! Plan 333 T4 landed the per-repo consent (`riir_refine::repo_consent`)
//! on the HOSTED dispatch path (the consult rides `escalate_rerank`).
//! Under the 335 pivot the consumer code path is the CLUSTER client, so
//! the same seam lands here as THIS crate's consent layer: the
//! disclosure-parametrized cluster consult (the §7a-rowed ask words —
//! `DISCLOSURE_CLUSTER_*` in `repo_consent`), wrapped in the one decision
//! fn the cluster transports call AFTER the `RIIR_REFINE_CODE_EGRESS`
//! gate and BEFORE any socket. DORMANT with `repo_consent::ENABLED`
//! (the posture doc §9 flip list): while the pin is `false` the decision
//! is `Ok(())` with zero side effects — the shipped behavior is
//! byte-identical to pre-P1.3. The flip is an owner act (the memo
//! signature + the posture-doc verdict); the wiring may land dark (the
//! Plan 049 T0.0d guard (a)).
//!
//! The vocabulary law holds per lane: the cluster lane's `Unset` refusal
//! names the cluster fixer, never the hosted path.

use std::path::Path;

/// The cluster lane's consent decision for one send. `Ok(())` proceeds;
/// `Err(vocabulary)` refuses with the exact refusal line (printed, never
/// guessed around). Resolves the account dir through the shared
/// `kat_mining_consent::default_dir` seam (env-overridable —
/// `RIIR_REFINE_KAT_ACCOUNT_DIR`), consults the cluster lane, maps:
///
/// - `Disabled` (the dark pin) → `Ok(())` — zero side effects;
/// - `Allowed` → `Ok(())`;
/// - `Refused(vocab)` → `Err(vocab)`.
pub fn cluster_consent_decision(
    repo_root: &Path,
    snippet_lines: usize,
    yes_armed: bool,
) -> Result<(), String> {
    let dir = riir_refine::kat_mining_consent::default_dir();
    let decision =
        riir_refine::repo_consent::consult_cluster(&dir, repo_root, snippet_lines, yes_armed);
    cluster_consent_decision_with(decision)
}

/// The decision-injectable core (the `_checked_with` seam pattern — no
/// test consults the process-state pin). Maps a
/// [`riir_refine::repo_consent::RepoConsentDecision`] to the transport's
/// proceed/refuse answer.
pub fn cluster_consent_decision_with(
    decision: riir_refine::repo_consent::RepoConsentDecision,
) -> Result<(), String> {
    match decision {
        riir_refine::repo_consent::RepoConsentDecision::Disabled => Ok(()),
        riir_refine::repo_consent::RepoConsentDecision::Allowed => Ok(()),
        riir_refine::repo_consent::RepoConsentDecision::Refused(vocab) => Err(vocab.to_string()),
    }
}

/// The honest disclosure size for a prepared batch: the LARGEST single
/// snippet the transport would send (the ask says "≤ N lines"; the
/// payload is per-case span + minimal context, never the whole batch at
/// once — the max is the bound the ask's `≤` claims).
#[must_use]
pub fn max_snippet_lines<'a, I: IntoIterator<Item = &'a str>>(snippets: I) -> usize {
    snippets
        .into_iter()
        .map(|s| s.lines().count())
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use riir_refine::repo_consent::{RepoAnswer, RepoConsentDecision, read, write};

    #[test]
    fn the_cluster_lane_is_dark_and_proceeds_side_effect_free() {
        // The deliberate tripwire (the repo_consent pin shape): reds LOUD
        // at the flip, forcing the flipper to update this gate in the
        // same commit as the posture-doc §9 arming act.
        const {
            assert!(
                !riir_refine::repo_consent::ENABLED,
                "the ENABLE flip is an owner act (plan 333 Phase B + posture doc §9) — flip this pin with the signature and update the cluster consent gates in the same commit"
            );
        }
        let tmp = std::env::temp_dir().join(format!("fixer_p13_dark_{}", std::process::id()));
        let dir = tmp.join("account");
        let repo = tmp.join("repo");
        std::fs::create_dir_all(&dir).unwrap();
        // A prior refusal record sits on disk; the dark consult must NOT
        // read it (zero side effects, byte-identical shipped behavior).
        write(&dir, &repo, RepoAnswer::Refused).unwrap();
        let d = riir_refine::repo_consent::consult_cluster(&dir, &repo, 40, false);
        let r = cluster_consent_decision_with(d);
        assert!(r.is_ok(), "dark consult must proceed: {r:?}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn refused_decision_carries_the_exact_vocabulary() {
        let r = cluster_consent_decision_with(RepoConsentDecision::Refused(
            riir_refine::repo_consent::REFUSAL_NEVER,
        ));
        assert_eq!(r.unwrap_err(), riir_refine::repo_consent::REFUSAL_NEVER);
        let r = cluster_consent_decision_with(RepoConsentDecision::Refused(
            riir_refine::repo_consent::REFUSAL_UNSET_CLUSTER,
        ));
        assert!(
            r.unwrap_err()
                .contains("the cluster fixer asks once per repo")
        );
    }

    #[test]
    fn allowed_decision_proceeds() {
        let r = cluster_consent_decision_with(RepoConsentDecision::Allowed);
        assert!(r.is_ok());
    }

    #[test]
    fn records_are_per_repo_through_the_cluster_lane() {
        let tmp = std::env::temp_dir().join(format!("fixer_p13_per_repo_{}", std::process::id()));
        let dir = tmp.join("account");
        let repo_a = tmp.join("repo_a");
        let repo_b = tmp.join("repo_b");
        std::fs::create_dir_all(&dir).unwrap();
        write(&dir, &repo_a, RepoAnswer::Refused).unwrap();
        assert_eq!(read(&dir, &repo_a), RepoAnswer::Refused);
        assert_eq!(read(&dir, &repo_b), RepoAnswer::Unset);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn max_snippet_lines_is_the_batch_bound() {
        assert_eq!(max_snippet_lines(["a", "b\nc", "x\ny\nz"]), 3);
        assert_eq!(max_snippet_lines([]), 0);
        // An empty string has no lines (Rust's Lines semantics).
        assert_eq!(max_snippet_lines([""]), 0);
        // The trailing-newline shape does not inflate the count.
        assert_eq!(max_snippet_lines(["fn a() {}\n"]), 1);
    }
}
