//! Build cache decisions from Plan 608 / Research 613. Original Rust examples.
use crate::domains::rust_perf::PerfRule;

// Keep one literal initializer per decision for the corpus-stats source walk.
pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "destructive-cache-cleanup-after-exclusive-recheck".into(),
            name: "Delay deletion of shared diagnostics until the rebuild is committed to run"
                .into(),
            category: "caching".into(),
            buggy_code: "fn plan(u: &Unit) { if u.dirty() { u.erase_messages(); u.enqueue(); } }"
                .into(),
            fixed_code: r"fn execute(u: &Unit) -> Result<()> {
    let mut guard = u.lock_exclusive()?;
    if guard.needs_rebuild()? {
        guard.remove_previous_messages_if_present()?;
        guard.compile()?;
    }
    Ok(())
}"
            .into(),
            context_notes: Some(note(
                "Cargo 50f80389. A peer can publish between the dirty scan and execution. Both compiler and documentation jobs must retain the winner's messages when the second worker switches to replay. Hold the guard through publication. Single producers and generation-private paths do not need this protocol.",
            )),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "require-run-record-only-for-active-producer".into(),
            name: "A declarative override disables the producer of a build script run record"
                .into(),
            category: "caching".into(),
            buggy_code: "fn stale(u: &Unit) -> bool { u.inputs_changed() || !u.record_exists() }"
                .into(),
            fixed_code: r"fn stale(u: &Unit) -> bool {
    u.inputs_changed() || (u.executes_script() && !u.record_exists())
}"
            .into(),
            context_notes: Some(note(
                "Cargo cbe13b26. Derive the obligation from the configured execution graph, never from the record's absence. Include override settings in ordinary input comparison. Removal of a real producer's record must still invalidate. Distinct from shadowing by a newly present lookup candidate.",
            )),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "contended-output-claim-falls-back-to-private-variant".into(),
            name: "Avoid holding one output reservation while waiting on a second in reverse order"
                .into(),
            category: "concurrency".into(),
            buggy_code: "fn reserve(a: &Slot, b: &Slot) -> Pair { Pair(a.lock(), b.lock()) }"
                .into(),
            fixed_code: r"fn reserve_next(slot: &Slot, job: &Job) -> Result<Output> {
    if let Some(claim) = slot.try_claim_current()? {
        if claim.compatible(job)? {
            return Ok(Output::Shared(claim));
        }
    }
    job.create_exclusive_private_variant()
}"
            .into(),
            context_notes: Some(note(
                "Cargo 6eab21b9. Only split reproducible outputs with independently addressable private paths. Recheck file identity and variant inputs after acquiring the claim. Retain the handle through publication. Propagate unexpected errors. A unique external side effect needs ordered locking instead.",
            )),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "install-content-identity-only-for-path-independent-outputs".into(),
            name: "Share equivalent compiler installations only after proving path independence"
                .into(),
            category: "io".into(),
            buggy_code: "fn key(i: &Install) -> Key { Key::Shared(i.version()) }".into(),
            fixed_code: r"fn shared_key(job: &Job) -> Option<Key> {
    if job.embeds_paths() || !job.closed_toolchain_inputs() { return None; }
    Some(Key::Shared(job.verified_install_manifest()?))
}
fn publish(job: &Job, captured: &Key) {
    if shared_key(job).as_ref() == Some(captured) { job.store_shared(captured); }
}"
            .into(),
            context_notes: Some(note(
                "Forge f1f01fa1. Replace only the installation component of a complete input key. Cover executable, libraries, helpers and target inputs. A version string cannot certify equality. Keep path-sensitive debug data, opaque wrappers and incomplete scans on a local key. Refuse shared publication after installation drift. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the ALIAS-GROUP BIJECTION atom, 0xtlt/forge v0.2.4 window, #1509 c293a88, quotes byte-verified at the pin by the research reader lanes): the identity verification deepens one atom — the alias-group admission verifies a BIJECTION: 'actual (dev, ino) pairs must form a bijection with recorded group IDs' (native_objects.rs:1065-1069), stated WITH its graceful metadata fallback for unreadable/execute-only helper binaries (:3614-3615) — an unreadable helper degrades the check for THAT member, never voids the whole admission. ADJUDICATION: the host owns the path-independence admission contract (which outputs may share); the face adds the alias-group bijection as the VERIFICATION FORM inside that contract — group IDs recorded at capture must correspond one-to-one with the live (dev, ino) pairs at verify, else refuse. Plan 612 / Research 616 / Batch 621.",
            )),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}

fn note(detail: &str) -> String {
    format!(
        "Suggestion-only NotBenchable-by-domain. Correctness under concurrent or conditional builds. {detail} Plan 608 / Research 613."
    )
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
