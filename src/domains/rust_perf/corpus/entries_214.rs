//! Build cache decisions from Plan 608 / Research 613. Original Rust examples.
use crate::domains::rust_perf::PerfRule;

pub fn entries() -> Vec<PerfRule> {
    vec![
        rule(
            "destructive-cache-cleanup-after-exclusive-recheck",
            "Delay deletion of shared diagnostics until the rebuild is committed to run",
            "caching",
            "fn plan(u: &Unit) { if u.dirty() { u.erase_messages(); u.enqueue(); } }",
            r"fn execute(u: &Unit) -> Result<()> {
    let mut guard = u.lock_exclusive()?;
    if guard.needs_rebuild()? {
        guard.remove_previous_messages_if_present()?;
        guard.compile()?;
    }
    Ok(())
}",
            "Cargo 50f80389. A peer can publish between the dirty scan and execution. Both compiler and documentation jobs must retain the winner's messages when the second worker switches to replay. Hold the guard through publication. Single producers and generation-private paths do not need this protocol.",
        ),
        rule(
            "require-run-record-only-for-active-producer",
            "A declarative override disables the producer of a build script run record",
            "caching",
            "fn stale(u: &Unit) -> bool { u.inputs_changed() || !u.record_exists() }",
            r"fn stale(u: &Unit) -> bool {
    u.inputs_changed() || (u.executes_script() && !u.record_exists())
}",
            "Cargo cbe13b26. Derive the obligation from the configured execution graph, never from the record's absence. Include override settings in ordinary input comparison. Removal of a real producer's record must still invalidate. Distinct from shadowing by a newly present lookup candidate.",
        ),
        rule(
            "contended-output-claim-falls-back-to-private-variant",
            "Avoid holding one output reservation while waiting on a second in reverse order",
            "concurrency",
            "fn reserve(a: &Slot, b: &Slot) -> Pair { Pair(a.lock(), b.lock()) }",
            r"fn reserve_next(slot: &Slot, job: &Job) -> Result<Output> {
    if let Some(claim) = slot.try_claim_current()? {
        if claim.compatible(job)? {
            return Ok(Output::Shared(claim));
        }
    }
    job.create_exclusive_private_variant()
}",
            "Cargo 6eab21b9. Only split reproducible outputs with independently addressable private paths. Recheck file identity and variant inputs after acquiring the claim. Retain the handle through publication. Propagate unexpected errors. A unique external side effect needs ordered locking instead.",
        ),
        rule(
            "install-content-identity-only-for-path-independent-outputs",
            "Share equivalent compiler installations only after proving path independence",
            "io",
            "fn key(i: &Install) -> Key { Key::Shared(i.version()) }",
            r"fn shared_key(job: &Job) -> Option<Key> {
    if job.embeds_paths() || !job.closed_toolchain_inputs() { return None; }
    Some(Key::Shared(job.verified_install_manifest()?))
}
fn publish(job: &Job, captured: &Key) {
    if shared_key(job).as_ref() == Some(captured) { job.store_shared(captured); }
}",
            "Forge f1f01fa1. Replace only the installation component of a complete input key. Cover executable, libraries, helpers and target inputs. A version string cannot certify equality. Keep path-sensitive debug data, opaque wrappers and incomplete scans on a local key. Refuse shared publication after installation drift.",
        ),
    ]
}

fn rule(id: &str, name: &str, category: &str, before: &str, after: &str, note: &str) -> PerfRule {
    PerfRule {
        rule_id: id.into(),
        name: name.into(),
        category: category.into(),
        buggy_code: before.into(),
        fixed_code: after.into(),
        context_notes: Some(format!(
            "Suggestion-only NotBenchable-by-domain. Correctness under concurrent or conditional builds. {note} Plan 608 / Research 613."
        )),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn batch617_pseudocode_parses() {
        let corpus = super::super::build_perf_seed_corpus();
        let rules = super::entries();
        assert_eq!(rules.len(), 4);
        for rule in rules {
            assert_eq!(
                corpus
                    .entries
                    .iter()
                    .filter(|r| r.rule_id == rule.rule_id)
                    .count(),
                1
            );
            syn::parse_file(&rule.buggy_code).unwrap();
            syn::parse_file(&rule.fixed_code).unwrap();
        }
    }
}
