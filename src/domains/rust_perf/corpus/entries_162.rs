//! Batch 510 — the rebasedinc/subrosa distill `rust_perf` half
//! (Plan 488 / Research 516).
//!
//! Source: rebasedinc/subrosa @
//! 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0; the
//! pin load-bearing — T0 re-clone HEAD == pin verified at the batch,
//! every quote below byte-verified with sed at the exact <file:line>).
//!
//! SIX rules — R1 the GOAT-cell lead (BENCHABLE-shaped on the
//! bytes-hashed axis, cell PASSED — bench 187), R2/R3 decision
//! content NotBenchable-by-domain, R4 per-platform Darwin
//! (the Batch-136 annotation class), R5/R6 BENCHABLE-shaped with
//! `bench_spec` None (the generic validator cannot model the
//! cooperative scheduler or the deferred-encoding lifecycle — the
//! fixture's counters are the disclosure):
//! - R1 `stat-settled-re-verification` (caching) — a reuse pass
//!   re-hashes only the files the stat seal record settles: the
//!   record binds each verified file's six-field stat tuple to its
//!   digest beside the tree digest; a settled file's digest is taken
//!   FROM THE RECORD (tuple equality, no byte read), only moved-tuple
//!   files re-read; a tree-digest mismatch discards + refunds + cold
//!   rebuilds; the explicit full-verify lane stays the catcher of last
//!   resort. GOAT CELL PASSED (bench 187): the clean warm pass hashes
//!   0 bytes vs the re-digest-all incumbent's every byte.
//! - R2 `verify-reuse-flaky-vs-unobserved-typing`
//!   (measurement-honesty) — a reused test pass contradicted by a
//!   fresh run splits TYPED: flaky (the fresh run failed then passed)
//!   vs unobserved-input (persistent disagreement — the recorded pass
//!   answered an input the harness never observed); the unobserved
//!   class grants no later reuse; the fresh outcome wins; both
//!   outputs archived side by side.
//! - R3 `cross-process-admission-two-regime-estimate-runs-alone-demand-fails`
//!   (concurrency) — a memory ESTIMATE above capacity clamps the job
//!   to run-ALONE (the estimate is uncertain); an EXPLICIT demand
//!   above capacity fails the request (refuse, never clamp); the
//!   ordering law releases the memory grant before awaiting CPU; the
//!   local token pool serves AS a jobserver so legacy make/cargo
//!   children interoperate.
//! - R4 `generation-adjacent-page-delta-object-sharing` (io) — a store
//!   writing generation N+1 clones the sealed generation-N predecessor
//!   (Darwin `fclonefileat`; ⛔ per-platform, never a cross-platform
//!   claim), compares 4 KiB pages, patches only the changed pages,
//!   installs by atomic rename with the compiler's timestamps
//!   preserved; budget caps refuse to a full rewrite.
//! - R5 `turn-budget-amortized-clock-yield-on-expiry` (concurrency) —
//!   a long synchronous walk cooperates on a time budget: the clock is
//!   read once per 128 steps through a modulo counter, the budget is
//!   small (1 ms), and the boxed yield future is allocated ONLY on
//!   expiry (the fast path stays alloc-free). Per-record cadence, not
//!   per-dependency.
//! - R6 `deferred-value-digest-until-a-reader-compares` (caching) — a
//!   freshly computed value is stored with a DEFERRED digest (size
//!   recorded, bytes not hashed); hashing is needed only when an OLD
//!   value exists to compare against (early cutoff), so the first
//!   computation skips hashing entirely; the digest materializes
//!   lazily when a reader compares and is memoized; values above 64
//!   KiB hash off the hot lane on the compute worker.
//!
//! DROPPED at authoring (the honest grade, reasons recorded):
//! - `team-cache-sample-verify-by-key-bytes` — the key-derived 1/N
//!   sampler that verifies a sampled member by its key bytes is a
//!   SEC-batch candidate (Batch 512, the supply-chain trust lane);
//!   the team-cache stage-refusal taxonomy rides `entries_93`
//!   `prefix-commit-priced-worthiness` as a count-neutral face (the
//!   coordinator's landing carries it).
//! - `peer-metadata-speculation-one-strike` +
//!   `traced-pass-reuse-purity-gated` — held for the next slice
//!   (over the six-rule batch bar; recorded in plan 488's T0 note;
//!   the traced-pass two-key mechanism folds as R2 kin-notes below,
//!   cited never re-owned).
//!
//! Lane intel stays in the research note, never corpus: key-derived
//! sampling vs order-correlated strides (riir-infer Bench-1254's
//! stride-64 tail — the fixed-stride drift-guard calibration found a
//! 1.60% tail vs the pinned 1.0% bar, so a stride is an input class,
//! never a neutral default), observed-set hygiene for fingerprinting
//! harnesses (what a trace observed vs what a key covers), and
//! unknown-cost mean-imputation for queue packing.
//!
//! Fixture: `fixtures/b510_perf_fixtures.rs` (the coordinator's;
//! standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B510.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b510_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the GOAT-CELL LEAD (bench 187 PASSED: G1–G4, the demotion
        // clause did not fire; dedup at landing HEAD: zero owners for
        // settle/stat-floor re-verification — entries_05 owns re-digest-ALL
        // (the cost incumbent this rule refines), entries_99 owns the
        // all-or-nothing adoption transaction this rule composes). ──
        PerfRule {
            rule_id: "stat-settled-re-verification".to_string(),
            name: "a cache/store reuse pass re-digests EVERY stored part on every reuse → re-hash only the files a stat seal record settles: at each seal, record beside the tree digest one (stat-tuple, digest) row per verified file; a later reuse takes a settled file's digest FROM THE RECORD on full six-field tuple equality (dev, ino, size, mtime, ctime, mode) and reads no byte of it, re-reading only files whose tuple moved or that the seal never settled; the walk's tree digest must match the snapshot's, else discard the restore, refund the slot, and rebuild cold; an explicit full-verify lane reads every byte and stays the catcher of last resort — the record is a SETTLEMENT LEDGER, not the state identity (the tree digest still folds content digests, never tuples)".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE RE-DIGEST-ALL INCUMBENT: every reuse pass re-hashes every
// stored part to prove it is still the bytes the cache recorded —
// correct, and it pays the whole store's byte volume on every warm
// pass, forever.
fn reuse_pass(files: &[(PathBuf, [u8; 32])]) -> bool {
    for (path, recorded) in files {
        let bytes = fs::read(path).ok()?;
        if blake3(&bytes) != *recorded {
            return false; // one mismatch refuses the restore
        }
    }
    true
}
// A 4 GiB toolchain store = 4 GiB of reads per warm start.

// The DEFENSIVE alternative is worse: trust the recorded path blindly
// (no verification at all) — a moved or damaged part restores stale
// bytes silently.
fn reuse_pass_trusting(files: &[PathBuf]) -> bool {
    files.iter().all(|p| p.exists()) // existence is not integrity
}
".to_string(),
            fixed_code: r"// THE SETTLEMENT LEDGER: each seal binds (stat-tuple, digest) per
// verified file beside the tree digest. The stat tuple is NOT the
// state identity — it is the COST guide that decides which files a
// later pass may trust.
type Tuple = (u64, u64, u64, i64, i64, u32); // dev, ino, size, mtime, ctime, mode

fn seal(files: &[(PathBuf, [u8; 32])]) -> Seal {
    let mut rows = Vec::with_capacity(files.len());
    let mut hasher = TreeHash::new();
    for (path, digest) in files {
        let tuple = stat_tuple(path); // one stat, no byte read
        rows.push((tuple, *digest));
        hasher.fold(&path.file_name().unwrap(), is_exec(path), size(path), digest);
    }
    Seal { rows, tree: hasher.finish() }
}

// THE REUSE PASS: tuple equality settles a file (no byte read);
// a moved tuple re-reads exactly that file; a mismatched TREE
// digest discards + refunds + rebuilds cold.
fn reuse_pass(seal: &Seal, floor: i64) -> Restore {
    let mut hash = TreeHash::new();
    for (path, _) in &seal.rows {
        let tuple = stat_tuple(path);
        let digest = match seal.row_of(&key_of(tuple)) {
            // Full-tuple equality: settled — take the digest from the
            // record, read no byte. (A file whose change time predates
            // the seal's floor; each later write moves the tuple.)
            Some(row) if row.tuple == tuple => row.digest,
            // Moved or unsettled: read the bytes, re-fold the tree.
            _ => { let d = hash_file(path); hash.fold_file(path, d); d }
        };
        hash.fold_entry(path, digest);
    }
    if hash.finish() == seal.tree { Restore::Ok } else { Restore::DiscardRefundCold }
}

// THE CATCHER OF LAST RESORT: the explicit full-verify lane reads
// every byte, and its verdict re-seals the ledger.
fn full_verify(seal: &Seal) -> bool { /* every byte, every file */ }
".to_string(),
            context_notes: Some("GOAT CELL PASSED (bench 187, .benchmarks/187_b510_r1_stat_settled_goat_cell.md — G1-a/G1-b/G2/G3/G4 all PASS, the pre-registered demotion clause did not fire): (c) clean warm pass ledger 0 bytes hashed vs the incumbent 262,144; (a) stat-changed-bytes-same hashes exactly the touched file's 4,096 (the skip decision is deterministic from the full tuple); (b1) post-seal preserved-mtime mutation caught at the take (utimensat cannot restore ctime — the tuple mismatches, the re-read fires, the digest mismatch discards + refunds + rebuilds cold); (b2) the IN-WINDOW class disclosed honestly — a mutation inside take→seal is ABSORBED (the seal's (size,mtime) match carries the stale digest AND the settle writes the mutated ctime into the record, so later takes trust it too) and is caught ONLY by the verify lane's full read, the repair eviction + cold acquire; G3 cold parity (no stat record = every byte, identical to the incumbent); G4 determinism ×3 identical totals, both postures. GRADE: BENCHABLE-shaped on the bytes-hashed axis — bench_spec None (the generic validator cannot model the stat-seal semantics; the model-FS cell IS the record). SOURCE: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0). ANCHORS: src/store/slot.rs:72-75 the Known doc verbatim: 'A walk settles a file when the change time of the file is before `floor`: each later change then moves the stat tuple, because no process sets a change time. A later walk takes the digest of a settled file from its tuple, and reads no byte of it.'; the owner-acknowledged RESIDUAL slot.rs:84-90 verbatim: 'A take thus trusts the tuple of a file, not its bytes (owner, 2026-11-29). A change that moves no field of the tuple stays until `sr store verify` reads the slot: a damaged block, a write through a shared mapping whose page is dirty, and a write of Windows through a handle that stays open. At the seal the same holds for a write in place of a file of the take that sets the modification time back.' — the three named no-ctime-move classes are NAMED RESIDUALS the rule carries, never claimed away; the settle gate slot.rs:832-836: 'fn settle(&mut self, tuple: Tuple, digest: B3) { if self.floor.is_some_and(|floor| tuple.4 < floor) { self.settled.push((tuple, digest)); } }'; the match arms slot.rs:761-765 known(): Take kind = FULL tuple equality ('known == tuple'), Seal kind = '(known.2, known.3) == (tuple.2, tuple.3)' — the (size,mtime) match is both the re-link tolerance (rustc moves the change time when it links a file into a new session directory, not the bytes) AND the b2 residual window; the restore-refund doc slot.rs:149-153 verbatim: 'The writer reads each file that the stat record of the seal does not settle ([`Known`]). A failed restore starts cold.'; the Tuple definition src/sys/fs/metadata.rs:33 'pub type Tuple = (u64, u64, u64, i64, i64, u32);' (doc :25-29: device, inode, size, modification and change times, mode); the floor mint metadata.rs:240-255 change_now() — the TWO-CHANGE COARSE-CLOCK DANCE verbatim :245-247: 'The call changes the file twice, with a stat after each change. Linux stamps a change with its coarse clock, and gives a finer time only to a change of a file whose last stamp a stat read and whose tick is the same (multigrain timestamps, Linux 6.13). So the second change gets a time after the stamp of each earlier change of that tick.' — the floor must be a time the volume has PROVEN reachable, else a same-tick write could settle under it; the FAT-granularity race constant metadata.rs:40-42 RACY_NS = 2_000_000_000 ('How close (ns) a modification may come to a stat before the stat cannot show a later edit: the coarsest timestamp granularity in use (FAT)'). THE TUPLE-IS-NOT-THE-IDENTITY LAW: the tree digest folds (name, exec, size, content-digest) per file — slot.rs:652-659 the Walk::dir file arm: 'self.hash.tag(0); self.hash.bool(super::executable(&metadata)); self.hash.u64(size); let digest = self.file(...)?; self.hash.digest(&digest);' — an mtime touch moves the tuple (-> re-hash) without moving the state identity (-> the restore still succeeds); folding the tuple into the tree would break every timestamp-only relink, and the cell's first draft did exactly that (a modeling bug the cell caught, bench 187 finding 2). REGIME: content stores restored across sessions (toolchain/build caches, artifact stores) where the reuse pass is on the warm path and the byte volume >> the tuple volume. ANTI-REGIMES: content addressed by digest alone (no named files, no stat to read — plain dedup needs no ledger); files mutated through mappings/open handles without a stat move (the named residual — the verify lane exists for it); a volume whose stat tuple is unreliable (no monotone ctime — the ledger is then unsound and the full verify is the only posture). ADJUDICATIONS both directions (plan 488 T0 corrected the verdict's dedup quote owner): resume-revalidates-provenance-before-reuse (entries_05, B412) owns the re-digest-ALL incumbent — its 're-digest each cached part before any reuse' is exactly the cost this rule REFINES (re-digest only unsettled parts); THE DEMOTION FACE TARGET is entries_05 for that reason (compose entries_99); cache-restore-adopt-or-drop-whole-entry (entries_99, B412) owns the all-or-nothing adoption transaction — COMPOSED: the discard + refund + cold-rebuild path IS its law, the settlement ledger changes only WHICH parts re-digest, never the adoption atomicity; mmap-settled-size-gated-read (entries_06, B172) owns read-ADMISSION settle-age (map-vs-read choice) — different axis (admission vs re-verification cost), compose note. UPSTREAM: n/a — 0.2.0 tagged release. Fixture b510_perf f510_r1a_* (the cell arms as named disclosures: clean/zero-hashed, touched-file-only, the take-window catch, the in-window absorption + verify catch, cold parity, determinism). Plan 488 / Research 516. Batch 510. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the FileIdentity tuple instance, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1515 022710c, quotes byte-verified at the pin by the research reader lanes): the stat-TUPLE widened on Windows — the re-verification tuple becomes (vol, fileid128, len, lastwrite, changetime), where changetime is the OS-owned change stamp a program cannot set ('Unlike the modification time, a program cannot set the change time', wrapper.rs:2285); an unsupported identity channel fails closed to hashing (:2131); the post-rename accept only for the same verified file with matching length+mtime (rename moves ChangeTime without content). ADJUDICATION: the host owns the stat-tuple DETECTOR law (the tuple is a change DETECTOR, never state identity); the face re-instances the tuple's Windows member set — the detector's field choice is platform law, the tuple-is-a-detector discipline unchanged. Compose with the settled-guard ladder (entries_210, same face batch) that consumes this detector. Plan 612 / Research 616 / Batch 621.".to_string()),
            // Not benchable: the stat-seal semantics need the model-FS cell (bench 187).
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R2 — the typing rule (measurement-honesty; the traced-pass
        // two-key mechanism folds here as kin-notes, cited never re-owned). ──
        PerfRule {
            rule_id: "verify-reuse-flaky-vs-unobserved-typing".to_string(),
            name: "a reused/cached test PASS contradicted by a fresh run is one undifferentiated 'cache is wrong' failure → split the contradiction TYPED: run the case fresh once more — a fresh run that FAILED then PASSED is FLAKY (order-dependent instability; the reuse was honest, the test is not) — a fresh run that PERSISTENTLY disagrees is UNOBSERVED-INPUT (the recorded pass answered an input the harness never observed, and its pass was reused in error); the unobserved class grants NO later reuse for that record, the fresh outcome is the result the harness reports, and both runs' outputs are archived side by side so the difference is diagnosable — never pool the two classes into one flaky bucket (a flaky test wants a stability fix, an unobserved input wants the observer widened)".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// THE UNDIFFERENTIATED REFUTATION: a fresh run that disagrees with a
// recorded pass blames "the cache" and stops — the two root causes
// (an unstable test, an unobserved input) are indistinguishable, so
// every case lands in one bucket and neither gets the right repair.
fn on_reuse_contradicted(record: &Pass, fresh: &Outcome) -> Report {
    Report {
        verdict: "reused pass did not repeat; record invalidated",
        // No second run, no class split, no archive of both outputs:
        // the flaky test is "fixed" by disabling reuse, the unobserved
        // input stays invisible, and the flaky bucket grows forever.
        retry: None,
        class: None,
    }
}
"#.to_string(),
            fixed_code: r#"// THE TYPED SPLIT: the first fresh failure runs the case once more
// with the SAME seed — the SECOND outcome decides the class, and both
// outputs are archived side by side.
fn on_reuse_contradicted(record: &Pass, fresh: &Outcome) -> Report {
    let second = run_fresh(&record.seed);
    let class = match (fresh, &second) {
        // failed then passed: order-dependent instability. The reuse
        // was honest — the TEST is at fault.
        (Outcome::Fail, Outcome::Pass) => Class::Flaky,
        // persistent disagreement: the recorded pass answered an input
        // the harness never observed. The record was reused in error.
        (Outcome::Fail, Outcome::Fail) => Class::UnobservedInput,
        (Outcome::Fail, Outcome::Absent) => Class::UnobservedInput,
        _ => Class::Flaky,
    };
    if class == Class::UnobservedInput {
        // The record grants no later reuse, and the fresh outcome is
        // the result of the test.
        poison(record);
        archive_outputs("verify-reuse/", &[fresh, &second]);
    }
    Report { verdict: second, retry: Some(second), class: Some(class) }
}
"#.to_string(),
            context_notes: Some("GRADE: decision content, suggestion-only NotBenchable-by-domain — the win metric is TRUST-CLASSIFICATION honesty (a contradiction that names its cause vs one that blames 'the cache'), the dial9/Batch-136 annotation class; bench_spec None. SOURCE: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0). ANCHOR src/cli/surface/codes.rs:1538-1550 SR5076 verbatim: 'summary: \"a reused pass that a fresh run did not repeat\"' + the explanation: '`sr test --verify-reuse` runs each test whose recorded pass would stand for its run. The fresh run takes the seed of that pass and no result from the store. Here the fresh run failed, so the test ran once more. When that run passed, the test is flaky. Otherwise the test reads an input that subrosa does not observe, and its pass was reused in error. The message names the record, the outcome of each run, and each input that both traces observed with another value. A record of a pass keeps no output. So the output of both fresh runs stays in `verify-reuse/` in the profile directory of `target/`, and the message names each file. The record grants no later reuse, and the fresh outcome is the result of the test. Make a flaky test give one outcome for one set of inputs.'; the implementation enum src/exec/runner.rs:493-510 Fresh { Failed, Flaky, Absent, Ended{..} } — the typed split carried by the code, not just the diagnostic: :496 'Each fresh process failed: reuse missed an input.' (the unobserved class), :498 'A fresh process failed, and a later one passed: the test is flaky, and reuse is not at fault.'; the flag doc src/exec/runner.rs:81: '`--verify-reuse`: each case whose pass the store would reuse runs fresh, and its outcome compares with that pass.' THE MECHANISM COUSIN (kin-notes, cited never re-owned): the traced-pass two-key reuse itself — src/exec/reuse.rs:1-5 module doc verbatim: 'The reuse of the pass of a test case: a case of a libtest binary runs under the tracer, and a later run takes its pass while each input that its trace observed keeps its value. The first key of a case is what is known before it runs. The invocation record of that key holds the path sets of its clean passes, and the full key of each set with its values now finds the result record of a pass.'; the once-demotion reuse.rs:84-86 Untraced doc: 'The last traced run of the key could not be reused, so the case runs with no trace while the key stays: the tracer costs each binary once.'; the purity gates reuse.rs:100-103 reason() doc: 'Why the traced run whose trace is `trace` cannot be reused, or `None` when it can: its trace is tracked, no image read the realtime clock or requested system entropy, and no process stayed after its end (`leaked`). A tool-bound run is not reused: a program with no record, such as `/bin/sh` on macOS, reads what no key holds' — THIS RULE owns none of that: the two-key KEYING, the purity gates, and the once-demotion are the source's own reuse machinery; this rule owns only the CONTRADICTION TYPING when a reuse is refuted. THE DECISION CONTENT (the pair): (a) the SECOND fresh run decides the class — one contradiction is two causes (flaky: fail-then-pass; unobserved: persistent), and only a repeat with the SAME seed separates them; (b) asymmetric consequences — the flaky class blames the TEST (make it give one outcome for one set of inputs), the unobserved class poisons the RECORD (grants no later reuse) and widens the OBSERVER (name each input whose value differed: reuse.rs:396 differences() formats each observed path/env whose value moved); both classes keep the fresh outcome as the reported result and archive both outputs side by side. REGIME: any result cache or memo layer over non-deterministic work (test runners, CI verdict caches, snapshot testers). ANTI-REGIMES: a deterministic cache miss (plain re-computation, no contradiction); a cache whose entries carry no observable inputs to widen (the unobserved class cannot name its input — fail loud, still never fold into flaky); flakiness already priced in (retry ladders — the split rides BESIDE the ladder, it does not replace it). ADJUDICATIONS both directions (verified on disk): lane-split-self-consistency-bar-straddle-blind (entries_95) owns the split-CONVERTER blindness axis (structural split whose pieces cross an alignment stride and self-consistency passes every comparison) — different axis: converter corruption vs cache-refutation typing, distinct; aa-control-prices-the-fidelity-instrument (entries_08, complexity) owns instrument-noise pricing (the A/A control that prices the fidelity instrument) — different axis: measuring the measurer vs typing a reuse contradiction, distinct; dead-result-timing-loop-folded-under-lto (entries_05) owns the VANOSED-WORK axis (a timing loop whose result is dead, so the bar is satisfied by absent work) — different axis: the recorded result that was never EARNED vs the recorded result contradicted on REUSE, distinct. GREPS run at landing HEAD: 'flaky|verify-reuse|SR5076' zero owners in the corpus. UPSTREAM: n/a — 0.2.0 tagged release. Fixture b510_perf f510_r2a (the typing table: fail-then-pass -> Flaky; fail-fail -> UnobservedInput + poison + archive; fail-absent -> UnobservedInput; the fresh outcome wins in every arm). Plan 488 / Research 516. Batch 510.".to_string()),
            // Not benchable: trust-classification metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the admission two-regime rule. ─────────────────────────
        PerfRule {
            rule_id: "cross-process-admission-two-regime-estimate-runs-alone-demand-fails".to_string(),
            name: "a cross-process admission service treats a memory figure above capacity as one failure mode → split it TWO-REGIME by who asserted the number: an ESTIMATE (from history/measured peaks — uncertain by construction) above capacity CLAMPS the job to run-ALONE (reserve the capacity, schedule nothing beside it — the estimate is wrong about how MUCH, not about needing isolation); an EXPLICIT demand (the caller asserted a need) above capacity FAILS the request (refuse, never clamp — clamping a declared requirement would run the caller past its own stated need); plus the ordering law: never keep a memory grant while waiting for CPU (grants are not reservations — release before await), and serve the local CPU pool AS a jobserver so legacy make/cargo children interoperate with the same admission".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// REGIME 1 — THE CLAMP-EVERYTHING FAILURE: an explicit demand above
// capacity is silently clamped down. The caller declared it needs
// 8 GiB; the service admits it with 2 GiB and the job OOMs deep in
// its run — the refusal the caller asked for became a failure the
// caller must diagnose.
fn admit(demand: u64, capacity: u64) -> Grant {
    let bytes = demand.min(capacity); // clamps a DECLARED need
    Grant { bytes }                   // the job runs past its stated need
}

// REGIME 2 — THE REFUSE-EVERYTHING FAILURE: an uncertain estimate
// above capacity refuses outright. A measured peak of 9 GiB on a
// 8 GiB machine is an estimate error, not an unservable job — running
// it ALONE is exactly right, and refusing wastes the machine.
fn admit_estimate(estimate: u64, capacity: u64) -> Result<Grant, ()> {
    if estimate > capacity { return Err(()); } // refuses a servable job
    Ok(Grant { bytes: estimate })
}

// THE HOARDING FAILURE: a job takes its memory grant, then queues for
// CPU — the grant sits idle while every other start starves.
async fn start(job: Job, mem: Grant, cpu: impl Future<Output = Cpu>) {
    cpu.await; // holds `mem` across the wait: grants as reservations
    run(job, mem);
}
".to_string(),
            fixed_code: r#"// THE TWO-REGIME ARMS: the figure's ORIGIN decides the arm — the
// clamp takes the CAPACITY (isolation), the demand keeps its BYTES
// (refusal at admission).
fn reserved(&self) -> u64 {
    // An estimate from history above the capacity takes the capacity,
    // and the request runs alone. An explicit demand keeps its bytes,
    // so a demand above the capacity fails.
    self.estimate.min(self.capacity.max(self.demand.memory))
}

fn alone(&self) -> bool {
    self.reserved() >= self.capacity // never fits beside live credits
}

// At admission: an estimate above the complete action capacity
// FAILS the request — the estimate arm's own bound.
fn ask(&mut self, demand: Demand) -> Result<(), &'static str> {
    let queued = Queued::new(demand);
    if queued.reserved() > queued.capacity {
        return Err("the memory estimate exceeds the complete action capacity");
    }
    self.pending.push(queued);
    Ok(())
}

// THE ORDERING LAW: the memory grant is taken AFTER the CPU place,
// and released BEFORE the native wait — grants are never held across
// a wait they do not need.
async fn case_slot(&self, demand: (Unit, u64)) -> io::Result<Granted> {
    let cpu = self.cpu_place().await?; // released on a native wait
    let mem = self.memory_grant(demand).await?;
    let outcome = run(&demand).await;
    drop(cpu); // never keep a memory grant while waiting for CPU
    drop(mem);
    outcome
}

// THE JOBSERVER SERVE: the local CPU pool serves its tokens AS a
// jobserver while a build runs, so make/cargo children acquire the
// SAME admission.
let served = Arc::new(Mutex::new(None::<Arc<Jobserver>>));
// During builds, the pool is a jobserver. Children acquire tokens
// for extra threads, and the tool acquires action tokens the same way.
"#.to_string(),
            context_notes: Some("GRADE: decision content, suggestion-only NotBenchable-by-domain (the win is admission-correctness under contention — refuse-vs-clamp is a trust axis, no latency number the validator hosts); bench_spec None. SOURCE: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0). ANCHORS: src/sys/rt/machine/policy.rs:32-36 verbatim: '/// The bytes that this request reserves. An estimate from history above the capacity takes the capacity, and the / /// request runs alone. An explicit demand keeps its bytes, so a demand above the capacity fails.' + the body 'fn memory(&self) -> u64 { self.estimate.min(self.capacity.max(self.demand.memory)) }' — the ONE expression carries both regimes (the estimate arm clamps DOWN to capacity = runs-alone; the explicit-demand arm keeps its bytes = fails at admission); alone() policy.rs:48-52: '/// Whether this request runs alone: its bytes reach the capacity, so they never fit beside the credits of live / /// runtimes.' + 'fn alone(&self) -> bool { self.memory() >= self.capacity }'; the needed() idle-floor policy.rs:55-62 ('An explicit demand below capacity still sets its minimum'); the admission fail arm policy.rs:210-211: 'if queued.memory() > queued.capacity { return Err(\"the memory estimate exceeds the complete action capacity\"); }' — an estimate above the COMPLETE action capacity fails even in the clamp arm (the clamp is to a ROOT's capacity, never past the machine); the service frame src/sys/rt/machine.rs:1 verbatim: '//! One user's machine admission. The service owns order. Clients retain native CPU and memory leases.'; the ORDERING LAW src/sys/rt/tokens.rs:496-497 verbatim: '/// One running case needs one local CPU place and one machine memory grant. Release the local place on / /// a native wait so another binary can list its cases. Never keep a memory grant while waiting for CPU.'; the JOBSERVER SERVE src/sys/rt/tokens.rs:1-3 module doc verbatim: '//! The token pool of a root: the only CPU admission. Each child process holds a token while / //! it runs. During builds, the pool is a jobserver. Children acquire tokens for extra threads, and subrosa acquires / //! action tokens in the same way.' (MOST_TOKENS tokens.rs:26: 'The most tokens that a jobserver serves. A fifo holds them all at once, far below the pipe capacity of each host.'). THE SAME-REPO SIBLING FOLD (cited, never a second rule): the per-START memory-room ladder src/exec/runner/room.rs — the Room doc :18-22: 'The bytes of the starts of the test runs of one command: one FIFO semaphore of 8 MiB units, sized to the action capacity of the host, and the last sample of host pressure.'; the take() doc :64-69: 'the peak rounded up to 8 MiB, plus 25 percent, or with no record the share of a token, the capacity over `jobs`, for each token'; the units computation :74-77 'peak.div_ceil(UNIT).saturating_mul(5).div_ceil(4)' (recorded-peak × 1.25 in 8 MiB units; UNIT room.rs:31 = 8 MiB); the PRESSURE TTL room.rs:33 Duration::from_millis(10); the alone-when-pressed arm :80-83 'match alone || (held && self.pressed(runtime).await) { true => self.all, false => ...clamp(1, self.all) }' — the same-process twin of the estimate-runs-alone arm, composed by construction (the machine service admits the PROCESS; the room paces its STARTS). REGIME: any admission/bookkeeping surface where two kinds of numbers meet a capacity (job servers, CI pools, build orchestrators, query planners). ANTI-REGIMES: figures with no trust distinction (a single source — the two-regime split needs the estimate/demand pair to mean something); a capacity that is a preference, not a bound (nothing fails past it — the demand arm has no teeth); single-process in-process semaphores with no cross-process layer (the jobserver serve is what makes the SAME numbers readable by make/cargo children — without it the two-regime still stands, the interop arm is absent). ADJUDICATIONS both directions: scheduler-memory-gate-smooth-falloff-above-critical-floor (entries_149, B489) owns the smooth-falloff SHAPE (graded admission 14/7/4/2/1 above a critical floor + the forward-progress admit) — different shape: falloff vs BINARY two-regime (this rule's arms are exact: alone or refuse, no graded middle), adjudicated distinct with a compose note (a scheduler can falloff for the middle range and binary-clamp at the top); power-source-build-budget-machine-shared (entries_149, B489) owns power-source-derived budgets (battery halves the cores) — compose: the power budget is another input to the capacity this rule splits; caller-fair-round-robin-dispatch (B429, tests_06) owns caller-fairness scheduling (the dispatch ORDER axis) — different axis (who goes first vs what their figures mean), distinct; measured-resident-clamped-at-static-bill (entries_160, B508) owns the estimate-vs-measured trust ladder at the BILLING surface (the measured clamps the static bill DOWNWARD only) — KIN in the trust direction (both rules price an uncertain figure against a bound) but adjudicated distinct: B508 clamps a BILL by a measurement (one-directional min), this rule splits ADMIT/REFUSE by figure ORIGIN (estimate vs declaration), different axis and different monotonicity. GREPS run at landing HEAD: 'memory grant|jobserver|run alone' zero owners in the corpus (entries_149's falloff + power rows are the named kin). UPSTREAM: n/a — 0.2.0 tagged release. Fixture b510_perf f510_r3a (the decision table: estimate > root capacity -> alone; estimate > complete capacity -> fail; demand > capacity -> fail; demand < capacity -> minimum enforced; the ordering law asserted as data — grant dropped before the CPU await). Plan 488 / Research 516. Batch 510.".to_string()),
            // Not benchable: admission-correctness metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R4 — the per-platform page-delta rule (Darwin annotation). ──
        PerfRule {
            rule_id: "generation-adjacent-page-delta-object-sharing".to_string(),
            name: "a store writing generation N+1 of a file rewrites it WHOLE even though a sealed generation N exists → when the adjacent predecessor exists and a cheap clone primitive can snapshot it, CLONE the predecessor into a temporary, compare 4 KiB pages fresh-vs-clone, patch ONLY the changed pages into the clone in place, then install by atomic rename with the compiler's timestamps preserved — budget caps refuse to the full rewrite (a directory-entries cap, a total-bytes-read cap, at most two same-size candidates tried per file, and a changed-pages fraction ceiling that bails to the fresh file when too much moved); a failed comparison leaves the fresh file in place and the predecessor's readers keep its inode — ⛔ PER-PLATFORM (Darwin fclonefileat + clone-aware extended attributes): the SHAPE is the portable content, the syscall is not, never a cross-platform claim".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE REWRITE-WHOLE PATH: each generation writes every output from
// scratch. Between two compilations a 12 MiB object changes by a few
// pages — the fresh write replaces every block, the old inode dies,
// and every page of the file pays the write again.
fn write_generation(dir: &Path, outputs: &[(PathBuf, Vec<u8>)]) -> io::Result<()> {
    for (path, bytes) in outputs {
        let tmp = dir.join(format!("{}.tmp", file_name(path)));
        fs::write(&tmp, bytes)?;      // every byte, every generation
        preserve_times(path, &tmp)?;
        fs::rename(&tmp, path)?;      // the old inode is discarded
    }
    Ok(())
}
"#.to_string(),
            fixed_code: r"// THE PAGE-DELTA PATH: the adjacent sealed predecessor supplies a
// clone; only the changed pages are written into the clone; the
// rename preserves the compiler's timestamps.
fn share_generation(
    fresh: &mut File,
    fresh_stat: &Metadata,
    previous: &Path,
    tmp: &Path,
    remaining: &mut u64,
) -> Option<u64> {
    let (older, before) = plain(previous)?;
    if before.len() != fresh_stat.len() || before.dev() != fresh_stat.dev() {
        return None; // sizes must match: this is a PATCH, not a rewrite
    }
    // Darwin snapshots the open source before comparison.
    if unsafe { fclonefileat(older.as_raw_fd(), AT_FDCWD, tmp_cstr.as_ptr(), 0) } != 0 {
        return None; // no clone primitive: the fresh file stays
    }
    let mut clone = open_read(tmp)?;
    let mut changed = 0u64;
    let mut offset = 0u64;
    while offset < fresh_stat.len() {
        let n = read_page_pair(fresh, &mut clone, offset)?; // 4 KiB pages
        for (page, idx) in n.new_vs_old() {
            if page.new != page.old {
                changed += page.len();
                if changed > fresh_stat.len() / 8 {
                    return None; // > one eighth: the full write is cheaper
                }
                writer.write_all_at(page.new, offset + idx * PAGE)?;
            }
        }
        offset += n.len();
    }
    install(tmp, fresh_stat)?; // timestamps + rename + the old inode intact
    Some(fresh_stat.blocks() * 512 - charged(&clone))
}
".to_string(),
            context_notes: Some("GRADE: decision content, suggestion-only NotBenchable-by-PLATFORM (the clone primitive is Darwin-only — fclonefileat + the attrlist/clone-id attribute reads; the SHAPE — adjacent-generation clone, page compare, in-place patch, capped bail — is the portable content; the Batch-136 per-platform annotation class); bench_spec None. SOURCE: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0). ANCHORS: src/store/objects.rs:1 module doc verbatim: '//! APFS shares compiler objects and compresses private compiler outputs before publication.'; the caps objects.rs:13-16 verbatim: '/// Examine one sealed predecessor. Cap its directory entries and the bytes read from both sides.' + :19-21 'const ENTRIES: usize = 1024; const READ_BYTES: u64 = 64 * 1024 * 1024; const MIN_OBJECT: u64 = 4096;'; the entry objects.rs:23-24 '/// Shares top-level object files. Each comparison uses a private snapshot of the preceding file.'; the ADJACENT-GENERATION resolution objects.rs:30-39 — the ordinal() closure decrements the dir name's `-N` suffix ('0 => dir.with_file_name(base), n => dir.with_file_name(format!(\"{base}-{n}\"))') then 'let previous = adjacent.as_deref().or(previous)?;'; the ≤2-candidates cap objects.rs:110 verbatim: '// Trying more than two same-size objects can spend the budget comparing unrelated bytes.' + the '.take(2)' arm; the FAILURE-LEAVES-FRESH doc objects.rs:141 verbatim: '/// A failed comparison leaves the compiler's object in place. Readers of the preceding object keep its inode.'; the clone call objects.rs:163 verbatim: 'if unsafe { libc::fclonefileat(older.as_raw_fd(), libc::AT_FDCWD, name.as_ptr(), 0) } != 0 { return None; }' (the expect-reason :161: 'Darwin snapshots the open source before comparison'); the install objects.rs:219-230 '/// Preserves the compiler timestamps and replaces only the private inode that supplied the data.' — set_times(accessed, modified, created) then an unchanged() inode re-check then 'fs::rename(temporary, path)'; the page patch objects.rs:243-263 verbatim doc: '/// Copies differing 4 KiB pages to a private clone. A change to more than one eighth keeps the fresh file.' + 'const PAGE: usize = 4096;' :245 and the bail :256-258 'if changed > length / 8 { return None; }'. THE SIBLING MECHANISM (same module, cited never re-owned): objects.rs:341+ compact() compresses a private rlib/rmeta/build-script output with gzip + UF_COMPRESSED before its first reader — the same don't-rewrite-doctrine's compression arm, sharing the plain()/attributes()/install() seams. REGIME: generation-adjacent stores where most outputs change by a few pages between generations (compiler target dirs, incremental artifact stores) AND the volume exposes a cheap clone primitive. ANTI-REGIMES: no clone primitive on the volume (the clone call fails -> the fresh file stays, by construction — the rule never falls back to an emulated copy, the caps exist so the ATTEMPT stays bounded); files that change wholesale between generations (> the eighth — the bail IS the design); files below MIN_OBJECT (patching overhead exceeds the saving); shared/predecessor files with links or native flags (the st_flags/nlink gates refuse — an immutable clone would break cleanup, objects.rs:149-150 'A clone inherits native flags. An immutable clone would prevent cleanup of this operation.'). ADJUDICATIONS both directions (the verdict's own adjudication, kept): restore-via-cow-clone-not-copy (entries_83, B368) owns the capability-gated CLONE-first RESTORE ladder (restore choice at cache-entry adoption) — different axis: store-internal cross-generation dedup vs restore-time transport choice; the verdict kept both, compose on a store that does both; clone-directory-whole-when-every-entry-qualifies (entries_116, B440) owns the whole-DIRECTORY clone admission (every entry qualifies -> clone at dir granularity) — compose: the directory arm is the degenerate all-pages-changed pole of this rule's per-file decision; clone-eligible-only-when-checkout-writes-identical-bytes (entries_116, B440) owns the post-copy RE-CHECK (a source mutated between check and copy is unlinked) — the patch arm's verify cousin, compose (this rule's unchanged() inode re-check + equal-bytes gate carry the same posture). GREPS run at landing HEAD: 'fclonefileat|page delta|patch pages' zero owners in the corpus (entries_83/entries_116 own the named kin axes). UPSTREAM: n/a — 0.2.0 tagged release. Fixture b510_perf f510_r4a (model-FS: one-page change -> patch; > eighth -> bail to fresh; size mismatch -> refuse; caps enforced; the failed-comparison leaves-fresh invariant). Plan 488 / Research 516. Batch 510.".to_string()),
            // Not benchable: Darwin-only primitive.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R5 — the turn-budget cooperate rule. ────────────────────────
        PerfRule {
            rule_id: "turn-budget-amortized-clock-yield-on-expiry".to_string(),
            name: "a long synchronous walk inside an async runtime either never yields (starves every sibling future) or polls the clock on EVERY step (the fairness check costs more than the work) → cooperate on a TIME BUDGET with an amortized clock: count steps in a small integer and read the clock only when the counter wraps (once per K steps — the other K-1 checks are one increment + compare, no clock read), keep the budget small (≈1 ms — long enough to amortize, short enough to stay fair), and allocate the yield ONLY on expiry (the fast path holds no boxed future — `None`, never a pre-allocated yield); check once per RECORD, never per dependency step — a dependency step is a few nanoseconds, a record is a unit of work worth a fairness check".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// FORM 1 — THE STARBVING WALK: a long synchronous pass inside an
// async task never reaches an await — every sibling future on the
// worker stalls for the whole walk.
fn walk(records: &[Record]) -> Summary {
    let mut summary = Summary::default();
    for r in records {          // seconds of synchronous work
        summary.absorb(r);      // no yield, ever
    }
    summary
}

// FORM 2 — THE PER-STEP CLOCK: the walk polls the clock on every
// dependency step. The check costs a clock read (a syscall-class
// vDSO call) per step that takes a few nanoseconds — fairness
// overhead exceeds the work.
fn walk_polled(records: &[Record]) -> Summary {
    let started = Instant::now();
    let mut summary = Summary::default();
    for r in records {
        for dep in &r.deps {
            if started.elapsed() >= TURN { runtime().yield_now(); }
            summary.absorb(dep);  // the check costs more than absorb
        }
    }
    summary
}
".to_string(),
            fixed_code: r"// THE AMORTIZED CLOCK: the counter rides the hot loop; the clock is
// read once per 128 steps; the boxed yield exists ONLY on expiry.
struct Turn {
    steps: u8,
    started: Instant,
}

// How long a walk keeps the thread before it yields.
const TURN: u64 = 1; // ms

#[inline]
fn cooperate(turn: &mut Turn) -> Option<Pin<Box<dyn Future<Output = ()>>>> {
    turn.steps = (turn.steps + 1) % 128;      // one increment, no clock
    if turn.steps == 0 && turn.started.elapsed_ms() >= TURN {
        turn.started = Instant::now();
        // Only the end of a turn makes a future that waits.
        return Some(Box::pin(yield_now()));
    }
    None
}

// THE CADENCE LAW: check once per RECORD, not per dependency.
fn walk(records: &[Record], turn: &mut Turn) -> Summary {
    let mut summary = Summary::default();
    for r in records {
        cooperate(turn);          // per record: a few ns each
        for dep in &r.deps {
            summary.absorb(dep);  // per dependency: no check at all
        }
    }
    summary
}
".to_string(),
            context_notes: Some("GRADE: BENCHABLE-shaped — two countable axes (fast-path allocations: 0 vs the boxed-yield-per-check class; clock reads: 1 per K steps vs per step) — bench_spec None (the generic validator cannot model the cooperative scheduler; the fixture's counters are the disclosure). SOURCE: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0). ANCHORS: src/engine/mod.rs:2189-2190 '/// How long a walk keeps the root thread before it yields.' + 'const TURN: Duration = Duration::from_millis(1);'; the amortized clock mod.rs:2192-2196 '/// The share of the root thread that a walk used since it last yielded. It reads the clock once in 128 steps.' + 'struct Turn { steps: u8, started: Instant }'; the cooperate fn mod.rs:2202-2213 doc verbatim: '/// Gives other futures a turn during a walk that has no input waits. A walk checks once for each record, not for / /// each dependency: a dependency step is a few nanoseconds. The check is inline, and only the end of a turn makes a / /// future that waits.' + the body: 'turn.steps = (turn.steps + 1) % 128; if turn.steps == 0 && turn.started.elapsed() >= TURN { turn.started = Instant::now(); return Cooperate(Some(Box::pin(rt::yield_now()))); } Cooperate(None)' with '#[inline]' riding it; the wait type mod.rs:2215 '/// The wait of [`cooperate`]: none, or one yield to the runtime when a turn ends.' — the Cooperate(Option<Pin<Box<dyn Future>>>) wrapper IS the alloc-on-expiry law (the fast path constructs Cooperate(None), zero allocation). THE THREE ATOMS the name carries: (a) the amortized clock read (one per 128 steps — the counter is u8, the increment+compare is 2-3 cycles, the Instant::elapsed is ~20-30 ns even on the vDSO clock; at a record of ~100 ns the per-step form would spend ~30% on the clock, the amortized form ~0.15%); (b) the small budget (1 ms — long enough that the yield cost amortizes over real work, short enough that a sibling's latency stays human-imperceptible; the budget is a CONSTANT beside the loop, never per-call tunable); (c) alloc-on-expiry (the boxed future is constructed only when the turn ends — the fast path never allocates, so the fairness mechanism cannot itself become the allocation hotspot). THE CADENCE LAW: per-record, not per-dependency — 'a dependency step is a few nanoseconds' (mod.rs:2203) is the quantitative boundary: a check on a step cheaper than the check is negative-value work. REGIME: long synchronous passes over an async runtime's worker (walks, reductions, graph traversals) where the pass has no natural await points of its own. ANTI-REGIMES: the walk HAS natural awaits (input waits — cooperate is for the walk that has NO input waits, mod.rs:2202); the pass is short (under the budget — the counter never wraps, the atoms are dead weight but harmless; do not add a budget to a 100-µs function); a dedicated thread (no siblings to starve — yield is meaningless); inside spawn_blocking (a blocking context — the async sleep/thread-park rules govern there, this rule never fires). ADJUDICATIONS both directions: adaptive-yield-consecutive-ready (entries_06) owns the ASYNC-poll fairness axis — its trigger is a DYNAMIC ready-count (consecutively-Ready polls = starvation signal), its yield is the runtime's coop budget; THIS rule's trigger is a WALL-CLOCK turn inside a SYNC walk (no polls at all — the walk never parks), its atoms are the amortized clock + alloc-on-expiry; the trigger AND the mechanism differ, adjudicated distinct with a compose note (a hybrid worker that both polls async fns and runs sync walks can carry both); async-yield-point (entries_02) owns the statically-await-less async LOOP needing a yield INSERTED at a fixed interval — same axis family, different shape (an async fn that forgot its awaits vs a sync fn that cannot await; the 100-iteration structural interval is its coarse form); the RUNTIME-BUDGET NOTE (entries_02's annotation, cited never re-owned): tokio's own resources self-yield on a per-task budget of 128 ops per tick since 0.2.14 (tokio.rs/blog/2020-04-preemption; coop::cooperative public since 1.47.0 #7405) — the RUNTIME-side sibling of the same axis: the runtime budgets leaf ops; a long SYNC walk inside one of those leaves is exactly the workload this rule serves (the runtime cannot see into the walk; the walk must budget itself). GREPS run at landing HEAD: 'turn budget|cooperate|yield_now' zero owners in the corpus (entries_02/entries_06 own the named kin axes). UPSTREAM: n/a — 0.2.0 tagged release. Fixture b510_perf f510_r5a (counter model: 128-step wrap; clock reads counted — amortized 1/128 vs per-step; fast-path allocations 0 asserted; the per-record/per-dependency cadence asserted). Plan 488 / Research 516. Batch 510.".to_string()),
            // Not benchable: cooperative-scheduler metric (fixture counters).
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R6 — the deferred-digest rule. ──────────────────────────────
        PerfRule {
            rule_id: "deferred-value-digest-until-a-reader-compares".to_string(),
            name: "a compute-and-cache layer hashes every freshly computed value EAGERLY (to enable early cutoff later) → store the fresh value with a DEFERRED digest — record the ENCODED SIZE, hash nothing; the digest is needed only when an OLD value exists to compare against (early cutoff), so a FIRST computation skips hashing entirely; the digest materializes lazily at the first reader that compares (a fingerprint query) and is then MEMOIZED; values whose encoding exceeds a size threshold hash OFF the hot lane on a compute worker (file-backed/encoded ranges read there) — the cache pays for hashing only when comparison can actually happen, and never on the thread that computed".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// THE EAGER-DIGEST PATH: every computed value is hashed at birth so
// a LATER computation can early-cutoff against it — but a first
// computation has nothing to compare against, and its hash may never
// be read (the value is replaced before the next run, or the graph
// node is dropped). The bytes are paid regardless.
fn compute_and_store<T: Encode>(input: Input) -> Arc<Value<T>> {
    let value = Arc::new(Value::new(heavy(input)));
    let encoded = value.encode();
    let digest = blake3(&encoded); // paid on EVERY computation
    cache.insert(key, Entry { value, size: encoded.len(), digest });
    value
}

fn early_cutoff(old: &Entry, new: &Entry) -> bool {
    old.digest == new.digest // the only consumer of the eager hash
}
".to_string(),
            fixed_code: r"// THE DEFERRED DIGEST: a first value waits for a reader — the entry
// carries the size, the digest slot is empty, and the memo fills it
// lazily on the first comparison. Large values hash on the worker.
struct Entry {
    value: Arc<dyn Decoded>,
    size: usize,          // the encoded size, recorded at birth
    digest: OnceLock<B3>, // nowhere, until a reader compares
}

fn compute_and_store<T: Encode>(input: Input) -> Arc<Entry> {
    let value = Arc::new(Value::new(heavy(input)));
    let size = measure_encoding(&value);
    let entry = Arc::new(Entry { value, size, digest: OnceLock::new() });
    cache.insert(key, entry); // NO hashing on the hot lane
    entry
}

// Early cutoff compares with an earlier value now. A first value
// waits for a reader.
fn fingerprint(runtime: &Runtime, entry: &Arc<Entry>) -> B3 {
    if let Some(d) = entry.digest.get() { return *d; } // memoized
    let hash = move || blake3_of_encoding(&entry.value);
    let d = if entry.size <= INLINE {
        hash() // small: hash inline
    } else {
        runtime.compute(hash) // > 64 KiB: the compute worker reads it
    };
    entry.digest.set(d).ok();
    d
}

fn early_cutoff(old: &Entry, new: &Entry) -> bool {
    fingerprint(runtime, old) == fingerprint(runtime, new) // lazily
}
".to_string(),
            context_notes: Some("GRADE: BENCHABLE-shaped on the op-count axis — BLAKE3 bytes hashed per fresh value: 0 (deferred) vs all-of-it (eager); the fixture models the counter — bench_spec None (the generic validator cannot model the deferred-encoding lifecycle: the entry's digest slot flips Deferred->memoized at a reader, a state machine the model-FS harness cannot price). SOURCE: rebasedinc/subrosa @ 02146cb950750e4c58e775708b0b5304ec02d020 (v0.2.0, Apache-2.0). ANCHORS: src/engine/mod.rs:2310 verbatim: '// Early cutoff compares with an earlier value now. A first value waits for a reader.' + the dispatch :2311-2314 'let fingerprint = match old { Some(_) => Some(hash_live(runtime, &engine.names, &value, size).await), None => None, };' and :2315 '(Slot::Live(value, Encoding::Deferred(size)), fingerprint, Ok(()))' — the fresh entry carries Encoding::Deferred(size) and the fingerprint slot is None when no old value exists; the Encoding enum mod.rs:300-306: 'enum Encoding { Stored(Range<usize>), /// Nowhere. A save encodes the value into this many bytes. Deferred(usize), }'; the LAZY MATERIALIZATION mod.rs:1548-1556 fingerprint_of(): 'if let Some(fingerprint) = self.records[id].fingerprint { return fingerprint; }' then 'if let Slot::Live(value, Encoding::Deferred(size)) = &self.records[id].value { let fingerprint = hash_live(...).await; self.records[id].fingerprint = Some(fingerprint); return fingerprint; }' — computed on first reader, memoized after; the worker dispatch mod.rs:2403-2411 hash_live() doc verbatim: '/// The fingerprint of a value with no encoding yet, whose encoding takes `size` bytes. A value larger than 64 KiB / /// hashes on the compute worker.' + the body 'if size <= INLINE_STATE { hash() } else { runtime.compute(hash).await }' with INLINE_STATE mod.rs:65-66 = 64 * 1024 ('/// State hashes through 64 KiB stay local. Larger buffers use compute admission.'). THE PAYOFF CLASS: a first computation whose digest is never read (the value is overwritten before any early-cutoff read, or the node is dropped) pays ZERO hash bytes under the deferred form — and a value that IS compared pays exactly one hash (memoized), just later; the eager form pays every value's bytes at birth unconditionally. The worker arm is the SECOND half: even when the digest is needed, a >64 KiB encoding hashes on the compute worker so the fingerprint never stalls the thread that asked. REGIME: compute-and-cache layers with early-cutoff comparisons (incremental compilers, build graph engines, memoized planners) where first computations are common and comparisons are sparse. ANTI-REGIMES: every value's digest is read immediately after computation (the deferred form just moves the same work); digests feed a Merkle/attestation surface that needs them at write time (the durability law — hash at write, no deferral); values below the threshold whose hash is trivially cheap (sub-KiB — the machinery outweighs the saving, still correct to defer but the win is noise). ADJUDICATIONS both directions: single-entry-last-key-lookup-cache-hash-avoidance (entries_66, caching) owns hash avoidance on the LOOKUP side (a one-slot last-key memo answers with one cheap Eq BEFORE hashing+probing the table) — THIS owns hash avoidance on the WRITE side (a fresh value is stored unhashed until a reader compares); the axes are disjoint (lookup vs materialization), compose in a cache that does both; prompt-state-fingerprint-probe-bits-keyed-persistence (entries_20, caching) owns fingerprint PROBE BITS for persistence-keying (what goes into the fingerprint's key material) — different axis (digest content vs digest timing), distinct; sort-key-cache-precompute-out-of-lock (entries_04, caching) owns precomputing a comparator key OUT OF the lock — the comparator-cache cousin in spirit (defer expensive derivation off the hot path) but its axis is lock-scope, not hash-lifecycle, distinct with a compose note. GREPS run at landing HEAD: 'deferred digest|early cutoff|lazy fingerprint' zero owners in the corpus (entries_66/entries_20 own the named kin axes). UPSTREAM: n/a — 0.2.0 tagged release. Fixture b510_perf f510_r6a (op-count model: first value -> 0 bytes hashed; compared value -> exactly once, memoized (second read 0); > threshold -> worker-lane dispatch asserted; the eager incumbent hashes every value). Plan 488 / Research 516. Batch 510.".to_string()),
            // Not benchable: deferred-encoding lifecycle metric.
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
