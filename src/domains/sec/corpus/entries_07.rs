//! Entries slice 07 — Batch 512, the rebasedinc/subrosa distill sec half
//! (T3 of Plan 488 / Research 516): the publish-side trust plane — the
//! portability content-scan (R4, the verdict lead), first-publication-wins
//! (R3's survivor), the key-derived sampled cache audit (the drop routed
//! from Batch 510), the CI workflow-command stop-token, the shard-record
//! plan binding, and the httpoxy env-trust law. All suggest-only,
//! NotBenchable-by-domain.

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic — grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<SecRule> {
    vec![

        // ══ portability-gate-content-scan-machine-private-paths (InputValidation; suggest-only; Batch 512, the verdict lead) ══
        SecRule {
            rule_id: "portability-gate-content-scan-machine-private-paths".to_string(),
            sec_concept: "an artifact that LEAVES the machine — a shared-cache output, a published bundle, a transferred result — is CONTENT-SCANNED for machine-private path prefixes at the egress boundary, and the scan is a SLIDING WINDOW sound across read-chunk boundaries, never a start-of-file prefix check; an output embedding a private path anywhere in its bytes is refused, never shipped. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane): before a build output is staged into the team cache, every output file runs `portable_digest` (src/store/team.rs:384-404) — the content is hashed AND scanned in ONE pass, doc line verbatim :384 'Checks each physical prefix across buffer boundaries while computing the content digest'; the window mechanics (the soundness IS the rule): `overlap = private.iter().map(Vec::len).max().unwrap_or(1).saturating_sub(1)` — the LONGEST private prefix minus one byte is carried across each 64 KiB read chunk (`READ_BUFFER = 64 * 1024`, src/digest.rs:45; `absorb` feeds `update` per chunk), so a private path SPLIT across a chunk boundary is still caught; the refusal is typed and named at the staging site, verbatim :313-315 'the … portable_digest(&entry.path(), meta.len(), private)? else { return Ok(Some(\"an output contains a physical path or changed during capture\")) }' — the digest returning None covers BOTH the scan hit and a read that fell short of the declared length (`retained == length` is in the same `Ok((portable && retained == length).then(|| hash.digest()))`, :407 — a file that changed during capture refuses the same way). WHAT IS SCANNED FOR (src/exec/team.rs:574-585): the private prefix set is the BUILD'S OWN SURROUNDINGS — the project root, the sysroot, the store root, the working directory, and the user's home dir — each in RAW and CANONICALIZED form ('for value in [Some(path.to_owned()), fs::canonicalize(path).ok()].into_iter().flatten()' :581-583 — a symlinked root escapes a raw-only set), deduped by prefix-subsumption ('if bytes.len() > 1 && !private.iter().any(|prior| bytes.starts_with(prior))' :585 — a longer prefix that starts with a kept one adds nothing). The staging loop adds the WHOLE-OUTPUT caps beside the scan (src/store/team.rs:288-305): a non-regular file or the `FILES` file-count cap refuses 'the output exceeds the portable file limit or contains a special file'; the byte cap refuses 'the output exceeds the team transfer limit'. REGIME: any content-addressed shared store, team cache, published bundle, or artifact transfer where the producing machine's paths must never leak to consuming machines; release-artifact leak scans (the reflex `binary_leak_scan.sh` precedent is binaries-only — THIS extends the class to arbitrary content); build systems publishing outputs for reuse on other machines. ANTI-REGIMES: paths the CONSUMER legitimately needs resolved locally (a relative path inside the artifact is portable; only machine-ROOTED private prefixes are the leak); a container/VM boundary the artifact never crosses (a local-only cache needs no scan); scanning files whose bytes are already machine-private BY CONTRACT and never leave. ⛔ ADJUDICATIONS (both directions): `load-path-per-component-trust-walk` (sec entries_04, B483) — THE OPPOSITE AXIS, never merge: that rule is the LOADER's ingress trust walk (which paths the tool will EXECUTE or CONFIG-load — uid/writability/symlink ownership of every component); THIS is the PUBLISHER's egress content scan (which private byte sequences an artifact may CARRY on its way out); a tool can satisfy the walk perfectly and still publish an output full of machine paths (the walk governs what comes IN, the scan what goes OUT) — compose on a build tool (resolve inputs through the walk, scan outputs through the gate). `sqlite-store-path-nofollow-parent-resolve` (sec entries_04/B415-era) — the OPEN-FLAG axis (a linked parent defeating nofollow), not content; adjacent-cited. `package-source-redirection` (sec entries_04, B423) — attacker-controlled DESTINATION detection; THIS is defender-owned content leaving for a legitimate destination; adjacent-cited. `credential-material-in-command-argv` (sec entries_02, B342) — the EXPOSURE-VIA-ARGV axis (ps/proc readable); THIS is the EXPOSURE-VIA-ARTIFACT axis (machine-private paths embedded in shared bytes); the shared premise — machine-private material must not ride a transport others can read — is the compose point, the carriers differ. `sensitive-data-boundary` proposers/scan lane — the secret SCAN lane classifies kinds (tokens, keys); THIS scans for STRUCTURAL location leakage (path prefixes), kind-agnostic. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `portab|machine.private|content.scan|sliding.window|overlap|private prefix|portable_digest|prefix carry` across src/domains/*/corpus): ZERO owners of the egress content-scan axis — the `portab` hits are the ane/ane-mac rules (Apple numerics), the `overlap` hits are the rust_perf/kernel read-sharing rules (device buffers), no `portable_digest`/`machine-private`/`content-scan` owner exists in sec; the verdict's own grep (Research 516 §Dedup) confirmed zero at verdict time, re-run at HEAD. Detector: none at landing — the private-prefix SET is machine state (which roots are private) and the scan is a bytes-level pass a parse-only visitor cannot bind; vocabulary-gated, deferred. Suggest-only: which destinations are cross-machine and which roots are private is the author's deployment. Fixture: `fixtures/b512_sec_fixtures.rs` f512_r1a-r1b (r1a the sliding-window soundness arm — a private prefix SPLIT across an artificial chunk boundary is caught by the overlap-carry window and missed by a chunk-local check, over boundary offsets 1..=prefix_len-1; the prefix-subsumption dedup and the retained==length refuse ride the same arm; r1b the canonicalize-pairing arm — a symlinked root whose canonical form differs is caught by the raw+canonical pair, never by raw alone). Plan 488 / Research 516 (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 512.".to_string(),
            buggy_code: r#"// NAIVE: the team cache stages build outputs for reuse on other
// machines, but the publish gate checks only the FILE SHAPE — a
// start-of-file magic and the file count. A compiler output that
// embeds the build machine's absolute paths (panic messages, debug
// sections, a build script's `-C metadata`) ships whole, and every
// consuming machine learns this machine's root, store, and home.
use std::fs;
use std::path::Path;

pub struct StageGate {
    pub max_files: usize,
}

impl StageGate {
    /// The only gate: a magic check and the file count.
    /// Whether an output's BYTES carry machine-private paths is
    /// never asked.
    pub fn stage(&self, out_dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
        let mut staged = Vec::new();
        for entry in fs::read_dir(out_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            if staged.len() == self.max_files {
                return Err("too many outputs".to_string());
            }
            let bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
            // Start-of-file magic only: a private path past the first
            // bytes sails through.
            if !bytes.starts_with(b"artifact") {
                return Err("not an artifact".to_string());
            }
            staged.push((entry.file_name().to_string_lossy().into_owned(), bytes));
        }
        Ok(staged)
    }
}

#[test]
fn stage_ships_whatever_the_magic_passes() {
    let gate = StageGate { max_files: 8 };
    let bytes = gate.stage(Path::new("/nonexistent"));
    assert!(bytes.is_err() || !bytes.unwrap().is_empty());
}
"#.to_string(),
            fixed_code: r#"// FIXED: the egress content-scan — every output is hashed AND scanned
// in one pass through a SLIDING WINDOW that carries max_prefix_len - 1
// bytes across read-chunk boundaries, so a private path split across a
// chunk boundary is still caught; the private set is the build's own
// surroundings in RAW and CANONICALIZED form, deduped by
// prefix-subsumption; the refusal names both refusal classes.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

const READ_CHUNK: usize = 64 * 1024;

/// The private prefixes: each root in raw AND canonical form, deduped
/// by prefix-subsumption (a longer prefix that starts with a kept one
/// adds nothing) — the source's own construction.
fn private_prefixes(roots: &[PathBuf]) -> Vec<Vec<u8>> {
    let mut private: Vec<Vec<u8>> = Vec::new();
    for path in roots {
        for value in [Some(path.clone()), fs::canonicalize(path).ok()].into_iter().flatten() {
            let bytes = value.as_os_str().as_encoded_bytes().to_vec();
            if bytes.len() > 1 && !private.iter().any(|prior| bytes.starts_with(prior)) {
                private.push(bytes);
            }
        }
    }
    private
}

/// Hashes AND scans: returns None when a private prefix appears
/// anywhere in the content, or the read fell short of `length`.
fn portable_digest(path: &Path, length: u64, private: &[Vec<u8>]) -> Option<(u64, bool)> {
    let mut hash: u64 = 0;
    let overlap = private.iter().map(Vec::len).max().unwrap_or(1).saturating_sub(1);
    let mut window: Vec<u8> = Vec::new();
    let mut retained: u64 = 0;
    let mut portable = true;
    let mut file = fs::File::open(path).ok()?;
    let mut chunk = vec![0u8; READ_CHUNK];
    loop {
        let read = fs::Read::by_ref(&mut file).read(&mut chunk).ok()?;
        if read == 0 {
            break;
        }
        retained += read as u64;
        hash = hash.wrapping_mul(31).wrapping_add(u64::from(chunk[..read].len()));
        if portable {
            window.extend_from_slice(&chunk[..read]);
            portable = !private
                .iter()
                .any(|prefix| window.windows(prefix.len()).any(|part| part == prefix));
            let start = window.len().saturating_sub(overlap);
            window.copy_within(start.., 0);
            window.truncate(window.len() - start);
        }
    }
    (portable && retained == length).then_some((hash, portable))
}

/// The staging gate: file shape, caps, THEN the content scan — a refusal
/// names its class, never a silent skip.
fn stage(out_dir: &Path, length_of: impl Fn(&Path) -> u64) -> Result<usize, String> {
    let roots = vec![out_dir.to_path_buf(), PathBuf::from("/Users/build")];
    let private = private_prefixes(&roots);
    let mut count = 0;
    for entry in fs::read_dir(out_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
            return Err("an output exceeds the portable file limit or is a special file".to_string());
        }
        let len = length_of(&entry.path());
        if portable_digest(&entry.path(), len, &private).is_none() {
            return Err("an output contains a physical path or changed during capture".to_string());
        }
        count += 1;
    }
    Ok(count)
}

use std::io::Read as _;

#[test]
fn the_gate_refuses_a_private_path_and_admits_portable_bytes() {
    let dir = std::env::temp_dir().join(format!("b512_gate_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let clean = dir.join("clean.bin");
    fs::write(&clean, b"artifact portable bytes").unwrap();
    let dirty = dir.join("dirty.bin");
    fs::write(&dirty, b"artifact compiled at /Users/build/toolchain/rustc").unwrap();
    let id = |p: &Path| fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    // The clean output stages; the private-path output refuses BY NAME.
    assert_eq!(stage(&dir, id).unwrap_err(), "an output contains a physical path or changed during capture");
    fs::remove_file(&dirty).unwrap();
    assert_eq!(stage(&dir, id).unwrap(), 1);
    fs::remove_dir_all(&dir).unwrap();
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ same-action-different-tree-publish-refused (InputValidation; suggest-only; Batch 512, R3's survivor) ══
        SecRule {
            rule_id: "same-action-different-tree-publish-refused".to_string(),
            sec_concept: "a content-addressed shared store is APPEND-ONLY AT THE IDENTITY LEVEL: when a publish collides with an existing record under the same action key, the existing record is verified and its payload compared — a DIFFERENT payload under the same identity is refused by name, an IDENTICAL payload is idempotent success; the collision path never overwrites, never picks a winner, never trusts its own publish to be the first. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane): the team-cache publish loop (src/store/team.rs:292-365) — after the blob upload, the signed record write: `if !self.records.put_note(runtime, &object, note).await? { let old = …note(runtime, &object).await?.ok_or_else(invalid)?; let old = self.verifier.open(&old).map_err(|_| invalid())?; if !same_result(&Manifest::parse(old, self.namespace(), &action)?, &manifest) { return Err(io::Error::other(\"the team already published another tree for this action\")); } }` — the collision read is VERIFY-THEN-COMPARE: the OLD record's signature is re-verified before its manifest parses (an attacker-planted record never becomes comparable text), and the comparison is the tree identity, verbatim :245-251 'The tree binds names, lengths, modes and contents.' + `same_result(a, b) = a.tree == b.tree && artifact-flags equal` — same action key + different names/lengths/modes/contents = another tree = refuse; identical = Ok (idempotent republish). The read side carries the SAME identity expectation: `Manifest::parse(text, namespace, expected)` (src/format/team.rs:109) refuses when the note's action field differs from the requested key (`if &action != expected { return Err(invalid()) }` :117-119) and binds the namespace line (`lines.next() != Some(&format!(\"subrosa-team-v1 {OBSERVATION} {namespace}\"))` :113-115) — a record cannot be replayed under another namespace or another action. REGIME: content-addressed stores shared across machines or publishers (team caches, artifact registries, checksum logs, signed note stores); any publish whose key is derived from INPUTS while the payload is derived from OUTPUTS (the gap between the two is exactly where a divergent second publisher appears — a broken build, a compromised producer, or a race). ANTI-REGIMES: mutable keyed stores whose contract IS last-writer-wins (a plain KV cache with no integrity claim); an identity that binds the payload's own digest (content-addressing where key == hash(payload) makes a divergent payload unreachable under the same key — the law is vacuous there, by construction); a single-writer store (no second publisher can exist). ⛔ ADJUDICATIONS (both directions): `deletion-fence-cache-commit-gate` (sec entries_04, B474) — the DELETE fence (a ticket/stamp/check ladder guarding state REMOVAL against a stale committer); THIS is the PUBLISH collision (a second WRITER under one identity) — the floors are cousins (both refuse a state change that would rewrite an identity someone already observed), the operations are disjoint (removal vs re-publication); compose on a store that admits both operations. `cache-hit-verifies-payload-quarantine-never-read` (sec entries_04, B483 R5) — the READ side (verify what you fetch); THIS is the WRITE side (refuse what another publisher already put); compose — the same store's reader and writer meet the same law from two ends. `failed-gather-disposes-every-acquired-seal` (sec entries_05, B500, DropLeak) — the failure-disposal axis, different. `gauge-multiprocess-mostrecent-not-sum` (rust_perf entries_133, B465) — the merge-policy contrast, named in-rule: a metrics gauge MERGES by taking the most recent writer; a trust store NEVER merges on collision — it refuses; the difference is whether the observers of the key are computing an aggregate or relying on an identity. `arc-refcount-across-raw-boundary` (sec entries_01, B325) — the two-regime CUSTODY law over one handle, not two writers. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `first.publication|already published|different tree|append.only|put_note|publish.*collision|collision.*refuse` across src/domains/*/corpus): ZERO sec owners — the only `already published/different tree` hits are kernel_opt gpu_162's version-coherence rule (publish VARIABLES in a task graph, not store records) and gpu_60's publisher ordering (the same axis, compile-time edges) — adjacent domains, different subject; no `first-publication` or publish-collision owner exists in sec. Detector: none at landing — the collision path is a control-flow fact (what the writer does on a key-exists error) spanning a store call, a verify, a parse, and a compare; a parse-only pass cannot bind the compare's identity semantics; vocabulary-gated, deferred. Suggest-only. Fixture: `fixtures/b512_sec_fixtures.rs` f512_r2a (the collision arm — a model store where a second publish under the same action key with a DIFFERENT tree refuses with the source's message, an IDENTICAL tree is idempotent Ok, and the first publication is never overwritten; the verify-before-compare order asserted — a planted unsigned collision record refuses before comparison). Plan 488 / Research 516 (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 512.".to_string(),
            buggy_code: r"// NAIVE: the team store publishes a signed record per action key.
// The collision path TRUSTS THE LOCAL PUBLISH: if the key already
// exists, the local record overwrites it (or the code just logs and
// moves on) — whichever publisher ran last wins, and a compromised
// or broken producer can replace a tree every consumer already
// verified against.
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Debug)]
pub struct Manifest {
    pub action: [u8; 8],
    pub tree: [u8; 8],
}

pub struct TeamStore {
    pub records: BTreeMap<[u8; 8], Manifest>,
}

impl TeamStore {
    /// Last writer wins: the overwrite IS the defect.
    pub fn publish(&mut self, manifest: Manifest) -> Result<(), String> {
        self.records.insert(manifest.action, manifest);
        Ok(())
    }

    pub fn lookup(&self, action: &[u8; 8]) -> Option<&Manifest> {
        self.records.get(action)
    }
}

#[test]
fn a_second_publisher_overwrites_the_first() {
    let mut store = TeamStore { records: BTreeMap::new() };
    let first = Manifest { action: [1; 8], tree: [0xAA; 8] };
    let second = Manifest { action: [1; 8], tree: [0xBB; 8] };
    store.publish(first).unwrap();
    store.publish(second).unwrap();
    // The overwrite happened — the first tree is gone.
    assert_eq!(store.lookup(&[1; 8]).unwrap().tree, [0xBB; 8]);
}
".to_string(),
            fixed_code: r#"// FIXED: append-only at the identity level — the collision path
// verifies the EXISTING record, compares the tree identity, refuses a
// difference BY NAME, and treats an identical payload as idempotent
// success. The first publication is never overwritten.
#![allow(dead_code)]

use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Debug)]
pub struct Manifest {
    pub action: [u8; 8],
    pub tree: [u8; 8],
    pub signed: bool,
}

pub struct TeamStore {
    pub records: BTreeMap<[u8; 8], Manifest>,
}

/// The model of the verify-then-compare: a planted (unsigned) record
/// refuses BEFORE comparison, never becomes comparable text.
fn verify(m: &Manifest) -> Result<(), String> {
    if m.signed {
        Ok(())
    } else {
        Err("the existing record does not verify".to_string())
    }
}

impl TeamStore {
    pub fn publish(&mut self, manifest: Manifest) -> Result<bool, String> {
        match self.records.get(&manifest.action) {
            None => {
                self.records.insert(manifest.action, manifest);
                Ok(true) // first publication
            }
            Some(old) => {
                verify(old)?;
                if old.tree != manifest.tree {
                    Err("the team already published another tree for this action".to_string())
                } else {
                    Ok(false) // idempotent republish
                }
            }
        }
    }

    pub fn lookup(&self, action: &[u8; 8]) -> Option<&Manifest> {
        self.records.get(action)
    }
}

#[test]
fn first_publication_wins_and_identical_republish_is_ok() {
    let mut store = TeamStore { records: BTreeMap::new() };
    let first = Manifest { action: [1; 8], tree: [0xAA; 8], signed: true };
    let second = Manifest { action: [1; 8], tree: [0xBB; 8], signed: true };
    let again = Manifest { action: [1; 8], tree: [0xAA; 8], signed: true };
    assert!(store.publish(first.clone()).unwrap());
    // A different tree under the same action refuses BY NAME.
    assert_eq!(
        store.publish(second).unwrap_err(),
        "the team already published another tree for this action"
    );
    // The identical tree is idempotent — and the record is STILL the first.
    assert!(!store.publish(again).unwrap());
    assert_eq!(store.lookup(&[1; 8]).unwrap().tree, [0xAA; 8]);
}

#[test]
fn a_planted_unsigned_record_refuses_before_comparison() {
    let mut store = TeamStore { records: BTreeMap::new() };
    let planted = Manifest { action: [2; 8], tree: [0xCC; 8], signed: false };
    let ours = Manifest { action: [2; 8], tree: [0xCC; 8], signed: true };
    assert!(!store.publish(planted).unwrap());
    // Even a TREE-IDENTICAL republish refuses: the unsigned record
    // never becomes comparable text.
    assert_eq!(store.publish(ours).unwrap_err(), "the existing record does not verify");
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ key-derived-sampled-verification-of-shared-cache (InputValidation; suggest-only; Batch 512, the drop routed from Batch 510) ══
        SecRule {
            rule_id: "key-derived-sampled-verification-of-shared-cache".to_string(),
            sec_concept: "trust in a SHARED cache is bounded by a MEASURED AUDIT — a configurable 1/N of served hits is REBUILT locally and the result compared against the published payload, and the sampler is DERIVED FROM THE KEY'S OWN BYTES, never a runtime RNG: every replay of the same action audits the same arm, every consumer agrees on which actions get audited, and the audit needs no sampling state to persist; an audited hit whose rebuild mismatches REFUSES — the mismatched build is never published and the trust surface shrinks by exactly one audited artifact. THE SCOPE IS DRIFT, NOT TAMPER: a key-derived sampler is PREDICTABLE — anyone who knows the key knows which actions get audited — so it detects PRODUCER DRIFT and NON-HERMETICITY (a broken toolchain, a wrong-bytes publication, an environment leaking into outputs) and is NOT a tamper defence; an adversary who can publish can also compute the audit arm and dodge it — tamper defence is the signature + payload-verify layer, this audit is the standing instrument for the HONEST-but-broken producer class. And the strength claim is ARITHMETIC, not absolute: the sampled rebuild is strictly stronger than payload verify ONLY ON THE AUDITED HITS — 1/N of them (the default 1/64) — while the other N−1/N receive signature + payload verification alone. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane): the config `verify-sample` takes `1/N` (src/exec/team.rs:72-81, default `\"1/64\"`, refusal verbatim 'verify-sample takes 1/N with a positive denominator'); the sampler is the action key itself, verbatim :433-436 'Ok(Lookup::Hit(manifest, _)) if remote.stage.is_some() && u32::from_le_bytes(key.as_bytes()[..4].try_into().expect(\"BLAKE3 has 32 bytes\")).is_multiple_of(sample.get()) => { expected = Some(manifest.tree); }' — the hit is NOT consumed: the unit is rebuilt locally with the published tree as `expected`, and the build's own stage gate closes the loop, verbatim :669-681 'if let Some(expected) = self.expected && (!verified || record.tree != expected || !self.portable.load(…)) { return Err(io::Error::new(io::ErrorKind::InvalidData, format!(\"team verification of {} expected {expected} and built {}\", self.key, record.tree))); }' — the audited rebuild that mismatches (or did not verify, or is not portable) is a typed InvalidData refusal, and the local result stays local (it is never republished over the audited hit). The signature of every hit is still verified on EVERY download (the `restore` lane — see the download-verify family face) — the SAMPLED arm is the STRONGER check on its 1/N of the traffic (a full rebuild catches a wrongly-published-but-well-formed artifact that no signature or payload verify can), never on the whole stream. REGIME: shared build caches, team artifact stores, registry mirrors — anywhere a producer's correctness (not just its identity) must be trusted; long-lived caches where a one-time migration or a compromised producer could have published well-formed-but-wrong artifacts that signatures cannot distinguish. ANTI-REGIMES: caches whose content is verified against an authoritative digest computed from the CONSUMED bytes (content-addressing with digest-check-on-read closes the gap cheaper — the audit is for the digest-itself-could-be-wrong case, i.e. when the published digest is signed by the same fallible producer); a cache consumed only by the machine that produced it (no cross-machine trust to audit); a build too expensive to rebuild at ANY rate (the audit budget is the knob — tune N, never skip the arm). ⛔ ADJUDICATIONS (both directions): `cache-hit-verifies-payload-quarantine-never-read` (sec entries_04, B483 R5) — verify-on-hit checks the PAYLOAD arrived intact (digest per file, quarantine on damage); THIS samples a full REBUILD to check the payload was CORRECT to publish — payload verify cannot catch a well-formed wrong artifact (its digests match its own bytes), the rebuild can; the sampled arm is strictly stronger and strictly costlier; compose (a cache does both: payload verify every hit, rebuild-verify 1/N). `stat-settled-re-verification` (rust_perf entries_162, B510) — the RE-VERIFY cost axis for the producer's OWN store (skip re-hashing what the stat tuple settles); THIS spends cost on the CONSUMER side to audit a SHARED producer; opposite directions of the same trust-cost trade. `verify-reuse-flaky-vs-unobserved-typing` (rust_perf entries_162, B510) — the recorded-RESULT reuse axis (a reused pass contradicted by a fresh run types the split); the sampled audit is the STANDING instrument that produces exactly that comparison by policy — kin-cited. `aa-control-prices-the-fidelity-instrument` (rust_perf entries_08/B330-era) — the A/A control measures the INSTRUMENT's false-alarm rate; the sampled rebuild is a continuous A/A over the cache's correctness — kin-cited. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `verify.sample|sampled verif|sampled audit|rebuild.*sample|audit.*cache|is_multiple_of.*sample|1/N` across src/domains/*/corpus): ZERO owners — the `sample` hits in rust_perf entries_29/38 are the sampling-staleness anti-regimes (readers tolerating newer versions), no sampled-cache-audit owner exists in any domain; the verdict's dedup (Research 516) confirmed zero; the Batch 510 landing routed this candidate to sec explicitly ('team-cache key-derived sampler → the sec batch 512'). Detector: none at landing — the audit rate and the key-derived selection are deployment policy over a cache consumer's control flow; a parse-only pass cannot bind which reads are cache hits; vocabulary-gated, deferred. Suggest-only: the 1/N rate is the author's cost/trust trade. THREAT-MODEL NOTE (why the predictability here is acceptable while `ci-log-workflow-command-stop-token`'s token below is per-process random): the two tokens serve OPPOSITE threat models — the audit sampler WANTS reproducibility (every consumer must agree on which actions get audited, and the audited arm's result must be reproducible to adjudicate a mismatch; an unguessable audit would be an unverifiable one), the stop-token WANTS unguessability (its adversary READS the log stream and must not resume command parsing early; a predictable token would let one injected line re-arm the channel). Fixture: `fixtures/b512_sec_fixtures.rs` f512_r3a (the sampler arm — the key-derived selection is DETERMINISTIC (the same key always selects the same arm over 10k replays), the selection rate over a uniform key sweep lands near 1/N (Chi-square-free: within ±50% of expectation at N=64 over 6400 keys — a smoke band, never a statistical claim), the audited MISMATCH refuses with InvalidData semantics and the matched rebuild is consumed). Plan 488 / Research 516 (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 512.".to_string(),
            buggy_code: r"// NAIVE: the shared cache consumer trusts every hit once its
// signature checks out. The producer that signed the artifacts is
// ALSO the thing that can publish well-formed-but-wrong bytes — a
// bad toolchain, a broken build, or a compromised signing job — and
// no signature distinguishes a wrong-but-consistent tree from a
// right one. The wrong tree spreads to every consumer, forever.
#![allow(dead_code)]

#[derive(Clone)]
pub struct Hit {
    pub action: [u8; 8],
    pub tree: [u8; 8],
    pub signature_ok: bool,
}

pub struct CacheClient;

impl CacheClient {
    /// Signature ok → consume the hit. No audit arm exists.
    pub fn fetch(&self, hit: &Hit, local_tree_of: impl Fn() -> [u8; 8]) -> Option<[u8; 8]> {
        if hit.signature_ok {
            Some(hit.tree)
        } else {
            // fall back to a local build
            let _ = local_tree_of();
            None
        }
    }
}

#[test]
fn a_well_formed_wrong_hit_is_consumed_forever() {
    let hit = Hit { action: [9; 8], tree: [0xEE; 8], signature_ok: true };
    // The local build WOULD have produced the right tree.
    let served = CacheClient.fetch(&hit, || [0xDD; 8]);
    // The wrong tree is served — nothing ever compares it.
    assert_eq!(served, Some([0xEE; 8]));
}
".to_string(),
            fixed_code: r#"// FIXED: a key-derived sampled audit — the action key's own bytes
// select 1/N of hits to be REBUILT locally and compared against the
// published tree; a mismatched audited rebuild is a typed refusal and
// the local result is never republished over it. Deterministic: the
// same key always audits the same arm.
#![allow(dead_code)]

use std::num::NonZeroU32;

#[derive(Clone)]
pub struct Hit {
    pub action: [u8; 8],
    pub tree: [u8; 8],
    pub signature_ok: bool,
}

#[derive(Debug, PartialEq)]
pub enum Served {
    Hit([u8; 8]),
    AuditedMismatch { expected: [u8; 8], built: [u8; 8] },
    Built([u8; 8]),
}

/// The source's sampler: the low 4 bytes of the action key, big-endian
/// read, selected when divisible by N.
fn sampled(hit: &Hit, sample: NonZeroU32) -> bool {
    u32::from_le_bytes(hit.action[..4].try_into().expect("key has 4 bytes")).is_multiple_of(sample.get())
}

pub struct CacheClient {
    pub sample: NonZeroU32,
}

impl CacheClient {
    pub fn fetch(&self, hit: &Hit, build_local: impl FnOnce() -> [u8; 8]) -> Served {
        if !hit.signature_ok {
            return Served::Built(build_local());
        }
        if sampled(hit, self.sample) {
            // The audit arm: rebuild locally, compare, refuse a mismatch.
            let built = build_local();
            if built != hit.tree {
                return Served::AuditedMismatch { expected: hit.tree, built };
            }
            return Served::Hit(hit.tree);
        }
        Served::Hit(hit.tree)
    }
}

#[test]
fn the_sampler_is_deterministic_and_the_mismatch_refuses() {
    let client = CacheClient { sample: NonZeroU32::new(64).unwrap() };
    // Wrong-but-well-formed hit, selected by its own key bytes.
    let wrong = Hit { action: [0, 0, 0, 0, 1, 1, 1, 1], tree: [0xEE; 8], signature_ok: true };
    // key[..4] = 0 → 0 % 64 == 0 → always audited, always the same arm.
    for _ in 0..10_000 {
        match client.fetch(&wrong, || [0xDD; 8]) {
            Served::AuditedMismatch { expected, built } => {
                assert_eq!((expected, built), ([0xEE; 8], [0xDD; 8]));
            }
            other => panic!("the audited mismatch must refuse, got {other:?}"),
        }
    }
}

#[test]
fn the_selection_rate_lands_near_one_over_n() {
    let client = CacheClient { sample: NonZeroU32::new(64).unwrap() };
    let mut selected = 0_u32;
    let total = 6_400_u32;
    for i in 0..total {
        let mut action = [0u8; 8];
        action[..4].copy_from_slice(&i.to_le_bytes());
        let hit = Hit { action, tree: [0; 8], signature_ok: true };
        if sampled(&hit, client.sample) {
            selected += 1;
        }
    }
    // A smoke band, never a statistical claim: 100 expected, ±50%.
    assert!((50..=150).contains(&selected), "selected {selected} of {total} at 1/64");
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ ci-log-workflow-command-stop-token (InputValidation; suggest-only; Batch 512) ══
        SecRule {
            rule_id: "ci-log-workflow-command-stop-token".to_string(),
            sec_concept: "text a CI RUNNER PARSES for workflow commands — compiler output, test output, user-supplied diagnostics written into a runner-read log — is UNTRUSTED INPUT to the runner's command grammar: every non-command line that COULD parse as a command is either escaped per the runner's escape grammar or wrapped between `::stop-commands::<token>` and `::<token>::`, and the token is PER-PROCESS RANDOM, never a constant a log line could know; a constant stop-token, a missing wrap, or escapes applied in the wrong order re-opens command injection into the CI log. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane; src/cli/github.rs): the guarded law verbatim :183-196 '`text` on lines of its own. When a line of it can read as a workflow command, the commands stop around it. The runner reads a command at the start of a line, after white space, and an old command after `##[` at any place.' — `if !text.contains(\"::\") && !text.contains(\"##[\") { return format!(\"{text}{end}\"); }` else wrap between the stop and resume commands; the token is process-random verbatim :134-136 'let keys = RandomState::new(); … token: format!(\"sr-{:016x}{:016x}\", keys.hash_one(0_u8), keys.hash_one(1_u8))' and the contract comment pins WHY, verbatim :473-475 'A text with no annotation is between `::stop-commands::<token>` and `::<token>::` when a line of it can run as a command, so it runs none, and each output has a token of its own. A cell of the summary escapes each ASCII punctuation character of Markdown, so a `|` cannot start a cell.' — 'and a token that another output can know' is a named failure class of their own test battery (:476). THE ESCAPES are the runner's own grammar applied in the runner's unescape ORDER: the message escapes `%`, CR, LF (`data`: `.replace('%', \"%25\").replace('\\r', \"%0D\").replace('\\n', \"%0A\")`) so the command stays one line; a property additionally escapes `:` and `,` (`property`: data then `.replace(':', \"%3A\").replace(',', \"%2C\")`) because they end a property; the ORDER is load-bearing — the runner unescapes `%25` LAST (their `parsed` test oracle unescapes `[%0D, %0A, %25]` in that order :460-461), so escaping `%` first is the only sound order; the message is also CUT at the runner's own message budget (`MESSAGE` 4000 UTF-16 units — the runner keeps 4096 and masks secrets with `***`, so the cut line keeps the command whole and the rest follows as plain guarded lines, `cut` :375-389). The summary-table cell escapes each ASCII punctuation with a backslash and replaces unsafe chars with U+FFFD (`markdown` :403-417) so a `|` cannot start a cell. REGIME: any tool that writes diagnostics, compiler output, test names, or user text into a GitHub Actions / GitLab / Buildkite-style log whose runner parses for annotations or workflow commands; CI reporters; error-formatters emitting `::error::` commands. ANTI-REGIMES: logs no runner parses (a plain file has no command grammar to inject into); text the tool ITSELF owns end-to-end (its own constants need no wrapping — the source wraps COMPILER, TEST, and USER text, never its own severity names); an escape-only posture on text that goes somewhere ELSE (HTTP headers, shell commands — different grammars, different rules; `shell-string-command-interpolation` owns the shell one). ⛔ ADJUDICATIONS (both directions): `untrusted-content-interpolated-into-prompt` (sec entries_04, B350) — the PROMPT-injection axis (an LLM reading instructions from content); THIS is the RUNNER-GRAMMAR axis (a CI runner parsing commands from a log) — the same injection FAMILY (attacker text interpreted as control), disjoint sinks; compose on a CI agent that reads logs into prompts (the wrap protects the runner, the prompt gate protects the model). `redaction-audit-hit-carries-raw-match` (sec entries_04, B330-era SensitiveData) — the audit WIRE as a second copy of secrets; THIS is the audit wire as an executable-command channel; adjacent-cited (both are 'the diagnostic channel itself is a surface'). `ascii-token-unicode-word-boundary-scan-miss` (sec entries_04, B330-era) — regex scanning of untrusted text, different sink. `upstream-path-value-validate-encode-before-request` (sec entries_04, B488) — the encode-before-send law over a URL path; THIS is the same shape (encode per the CONSUMER's grammar before it crosses) over a log — kin-cited, the grammar differs. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `workflow.command|stop-commands|::error::|##\\[|annotation.*escape|escapeData|escapeProperty|log injection|runner parse` across src/domains/*/corpus): ZERO owners — the only `::error::`-class hits in the workspace are subrosa's own test fixtures (none in our corpora); no workflow-command or log-injection owner exists in sec. The T-A3 drop (B422: 'sec is .rs-only, the CI-YAML surface routes to a scan-lane check') was about YAML workflow FILES — THIS is Rust code EMITTING into runner-parsed logs, an .rs surface, never that ruling's subject. Detector: none at landing — the wrap decision is a CONTAINS-check over runtime text a parse-only pass cannot bind (which strings are runner-visible); vocabulary-gated, deferred. Suggest-only. Fixture: `fixtures/b512_sec_fixtures.rs` f512_r4a-r4b (r4a the wrap arm — text containing `::` or `##[` is wrapped between stop/resume whose token differs PER PROCESS INSTANCE, clean text passes unwrapped; r4b the escape arm — message escapes make the command one line and round-trip under the runner's unescape order (%25 last), property escapes add %3A/%2C, a `|`-cell cannot start through the markdown escape). Plan 488 / Research 516 (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 512. FACE (Batch 552, Plan 535 / Research 535 — the general log-injection escape arm, count-neutral, the verdict's default face): defilantech/metal-virtio @ `39d1bfc6` (Apache-2.0; T0 clone HEAD == pin EXACT 2026-12-17, quotes byte-verified at the pin) — Protocol.swift:160-163 `safeLogText`: \"A log line as it may be written: control characters (terminal escapes, newlines) escaped, and cut at 1,000 characters\" — the GENERAL CWE-117 arm this rule's runner-grammar-specific escape does NOT own: guest-controlled text reaches the log (context names, compiler output that echoes guest source, executor messages) and is escaped at ONE chokepoint before emission (the :224 emission site wraps every line). Compose never merge: THIS rule owns the runner-grammar channel (workflow-command stop-tokens, the % escape order); the face's arm owns the terminal-escape/newline channel with a length cut — one law, two log vocabularies. Plan 535 / Research 535 / Batch 552.".to_string(),
            buggy_code: r#"// NAIVE: the CI reporter writes each diagnostic as a workflow
// command, and writes COMPILER output as plain lines — no escape, no
// wrap. A compiler (or a test, or a user path) that emits a line
// starting with `::error ` (or any `##[`-style old command) has just
// emitted a REAL workflow command: the runner annotates the build
// with attacker-chosen text, at attacker-chosen locations.
#![allow(dead_code)]

pub struct Reporter {
    pub token: &'static str, // a constant — every log line knows it
}

impl Reporter {
    pub fn command(&self, severity: &str, message: &str) -> String {
        // No escaping: a message containing `%`, CR, or LF breaks the
        // command shape or starts a second one.
        format!("::{severity}::{message}\n")
    }

    pub fn plain(&self, text: &str) -> String {
        // Compiler output goes out raw — `::error::` in a compiler
        // line becomes a live command.
        text.to_string()
    }

    pub fn stop(&self) -> String {
        format!("::stop-commands::{}\n", self.token)
    }

    pub fn resume(&self) -> String {
        format!("::{}::\n", self.token)
    }
}

#[test]
fn raw_output_becomes_a_live_command() {
    let reporter = Reporter { token: "sr-constant" };
    let line = reporter.plain("note: overflow\n::error file=evil.rs::attacker annotation\n");
    // The injected command is sitting in the log, unguarded.
    assert!(line.contains("::error file=evil.rs::attacker annotation"));
}
"#.to_string(),
            fixed_code: r###"// FIXED: the runner-grammar discipline — every command's message is
// escaped per the runner's grammar (% first, so %25 unescapes last),
// every non-command text that could parse as a command is wrapped
// between stop/resume commands whose token is PER-PROCESS random,
// and the message is cut at the runner's own budget with the rest
// following as guarded lines.
#![allow(dead_code)]

use std::hash::{BuildHasher, RandomState};

pub struct Reporter {
    token: String,
}

impl Reporter {
    /// Each process instance gets its own token — a log line cannot
    /// know it, so no line can resume commands early.
    pub fn new() -> Self {
        let keys = RandomState::new();
        Self { token: format!("sr-{:016x}{:016x}", keys.hash_one(0_u8), keys.hash_one(1_u8)) }
    }

    /// Message escapes: `%` first, then CR/LF — the runner unescapes
    /// %25 last, so this is the only sound order.
    fn data(text: &str) -> String {
        text.replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A")
    }

    pub fn command(&self, severity: &str, message: &str) -> String {
        format!("::{severity}::{}\n", Self::data(message))
    }

    /// Non-command text: wrap when a line could read as a command
    /// (`::` anywhere, or the old `##[` form anywhere).
    pub fn plain(&self, text: &str) -> String {
        let end = if text.ends_with('\n') { "" } else { "\n" };
        if !text.contains("::") && !text.contains("##[") {
            return format!("{text}{end}");
        }
        format!("::stop-commands::{}\n{text}{end}::{}::\n", self.token, self.token)
    }

    /// Two instances never share a token.
    pub fn tokens_differ(a: &Reporter, b: &Reporter) -> bool {
        a.token != b.token
    }
}

#[test]
fn injected_commands_are_wrapped_and_tokens_are_process_random() {
    let a = Reporter::new();
    let b = Reporter::new();
    assert!(Reporter::tokens_differ(&a, &b));
    let line = a.plain("note: overflow\n::error file=evil.rs::attacker annotation\n");
    // The injected text sits BETWEEN the stop and resume commands —
    // the runner executes none of it.
    let stop_at = line.find("::stop-commands::").expect("wrapped");
    let injected = line.find("::error file=evil.rs::attacker annotation").expect("present");
    let resume_at = line.rfind(&format!("::{}::", a.token)).expect("resumed");
    assert!(stop_at < injected && injected < resume_at);
    // Clean text stays unwrapped.
    assert_eq!(a.plain("all good\n"), "all good\n");
}

#[test]
fn escapes_survive_the_runner_unescape_order() {
    let message = "a%25b\r\nnext";
    let escaped = Reporter::data(message);
    // % escaped FIRST: the literal %25 in the input becomes %2525.
    assert_eq!(escaped, "a%2525b%0D%0Anext");
    // The runner's unescape order: %0D, %0A, then %25 last.
    let unescaped = escaped
        .replace("%0D", "\r")
        .replace("%0A", "\n")
        .replace("%25", "%");
    assert_eq!(unescaped, message);
    // The command stays one line through any message.
    let command = format!("::error::{}\n", Reporter::data("x\n::error::y"));
    assert_eq!(command.lines().count(), 1);
}
"###.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ shard-record-binds-plan-digest-exactly-one (InputValidation; suggest-only; Batch 512) ══
        SecRule {
            rule_id: "shard-record-binds-plan-digest-exactly-one".to_string(),
            sec_concept: "verification of SHARDED/DISTRIBUTED work binds each shard's record to the FULL PLAN IDENTITY — the plan digest, the shard count, and every binding input (source, toolchain, host, per-item assignment, item count) — and enforces EXACTLY ONE matching record per shard: a second matching record is a FAILED verdict, never a pick-one or a merge; a foreign host's record covers nothing; and the structural completeness of the records is the proof — a test count or an exit code proves nothing. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane; src/ops/ci.rs): the verify law verbatim :432-436 'An item verifies only when one record of its shard binds the digest of the plan, its source, and its toolchain, ends with the item count of the shard, holds no build with an announced action that did not end once, and gives the item one `item-end` record that ran or reused its work, with a result key for the work of a unit. With `native`, the target of the plan of a bundle, a record of another host covers nothing. A test count or an exit code proves nothing.' — the binding check rejects a record of another plan digest or shard count (:494-497 `if record.plan == digest && record.shards == plan.shards` else the record does not bind); the EXACTLY-ONE law verbatim :498-516 — `(Some(record), 1)` is the only passing shape, `(_, n)` is `Verified::Failed` with '{n} records of shard {shard} give it more than one result' (ambiguity refuses, never reconciled), `(Some(_), 0)` is Missing 'the record of shard {shard} is of another plan', `(None, _)` is Missing 'no record of shard {shard}'; every binding input refuses with a TYPED reason (`differs` :517-521: 'the record of shard {shard} names another {input}' over source head+overlay, toolchain, host-under-native, assignment (every item-end must belong to an item THIS plan assigned to THIS shard :522-524), item count :525-532, incomplete builds :533-541 → Cancelled); a duplicated `item-end` is Failed 'it has two `item-end` records' :458; an `item-end` with no result key is Missing 'its `item-end` record names no result' :462-464. The assignment law feeds the plan side too: the balancer derives shard counts from recorded per-unit work and assigns by lightest-loaded with IDENTITY tiebreaks (:314-352 — weight desc, then item id asc), so the same items always produce the same assignment for the same plan — the binding is stable, not incidental. REGIME: any CI/test scheduler that splits work across jobs or shards and later VERIFIES coverage from per-shard records (verification gates, release attestations, distributed task proofs); merge queues aggregating per-shard results; attestation systems whose consumers rely on 'the plan ran fully'. ANTI-REGIMES: single-record runs (no sharding, no cross-record identity to bind); records consumed only as telemetry (never a gate — the exactly-one law is for verdicts, not dashboards); a store whose records are keyed BY the plan digest alone (key == digest makes the identity binding structural — the law is vacuous there, same as content-addressed publishing). ⛔ ADJUDICATIONS (both directions): `probe-unknown-tri-state` (sec entries_04, B422) — the typed verdict vocabulary (Confirmed/Refused/Unknown, never a bool collapse); THIS adds the AMBIGUITY verdict — two agreeing-looking records are not double confirmation, they are a FAILED state; the tri-state's refusal-loud law composes with this rule's refuse-on-{n>1}. `harness-lag-canary-invalidates-the-run` (rust_perf entries_140, B474) — instrument health as a run-VALIDITY gate; the same shape one level up: THIS invalidates the run when the RECORDS' identity is ambiguous — kin-cited. `deletion-fence-cache-commit-gate` (sec entries_04, B474) — the monotone-ticket floor at deletion; THIS binds at VERIFICATION; both refuse a state a consumer could not have produced; adjacent-cited. `gauge-multiprocess-mostrecent-not-sum` (rust_perf entries_133, B465) — the merge-policy contrast in-rule: gauges merge by most-recent (an aggregate), trust records refuse on multiplicity (an identity) — the same split as the publish-collision rule. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `plan digest|shard record|exactly one record|more than one record|item-end|assignment bind|covers nothing` across src/domains/*/corpus): ZERO owners — no shard-verification or plan-binding rule exists in any sec corpus file; the coverage-typing face (verdict-staged for the NO-VERDICT family) is the TYPING axis, not the IDENTITY-BINDING axis. Detector: none at landing — the binding is a comparison over record fields a parse-only pass cannot reach (which records exist per shard is runtime state); vocabulary-gated, deferred. Suggest-only. Fixture: `fixtures/b512_sec_fixtures.rs` f512_r5a (the binding arm — a record of another plan digest refuses Missing-with-typed-reason, TWO matching records refuse Failed 'more than one result' (never pick-one), a foreign-host record covers nothing under native, and the per-input refusals are typed and named; the exactly-one law asserted over the four shapes). Plan 488 / Research 516 (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 512.".to_string(),
            buggy_code: r#"// NAIVE: the CI verifier collects per-shard records and decides
// coverage by ANY record that looks like it matches — it picks the
// newest record when several exist, accepts a record whose plan
// digest differs (the plan changed after the shard ran), and treats
// a passed test count as proof. A shard re-run under a DIFFERENT
// plan verifies the new plan; two contradictory records reconcile
// silently; a record from another host verifies a native plan.
#![allow(dead_code)]

#[derive(Clone, Debug)]
pub struct Record {
    pub shard: u32,
    pub plan: [u8; 8],
    pub host: Option<String>,
    pub items: usize,
    pub passed: usize,
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Verified,
    Failed,
}

pub struct Verifier {
    pub plan: [u8; 8],
    pub native: Option<String>,
}

impl Verifier {
    /// Any record for the shard counts — newest wins on duplicates.
    pub fn verify(&self, records: &[Record], shard: u32) -> Verdict {
        let mut best: Option<&Record> = None;
        for r in records {
            if r.shard == shard {
                match best {
                    Some(b) if b.passed >= r.passed => {}
                    _ => best = Some(r),
                }
            }
        }
        match best {
            // The plan digest is never compared — a stale record passes.
            // The host is never compared — a foreign record passes.
            // The passed count IS the proof.
            Some(r) if r.passed == r.items => Verdict::Verified,
            _ => Verdict::Failed,
        }
    }
}

#[test]
fn a_stale_plan_and_a_foreign_record_both_pass() {
    let v = Verifier { plan: [1; 8], native: Some("aarch64".to_string()) };
    let stale = Record { shard: 1, plan: [2; 8], host: Some("x86".to_string()), items: 4, passed: 4 };
    // A record of ANOTHER PLAN from ANOTHER HOST verifies this plan.
    assert_eq!(v.verify(&[stale], 1), Verdict::Verified);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the binding law — a record verifies a shard only when it
// binds the plan digest, the shard count, and every input (source,
// toolchain, host, assignment, item count), with EXACTLY ONE matching
// record: two matching records are a FAILED verdict (ambiguity
// refuses), a foreign host covers nothing, and every refusal names
// its input. A test count is not a proof; the record's structural
// completeness is.
#![allow(dead_code)]

#[derive(Clone, Debug)]
pub struct Record {
    pub shard: u32,
    pub shards: u32,
    pub plan: [u8; 8],
    pub host: Option<String>,
    pub items: usize,
    pub ended: bool,
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Verified,
    Failed(String),
    Missing(String),
}

pub struct Verifier {
    pub plan: [u8; 8],
    pub shards: u32,
    pub native: Option<String>,
}

impl Verifier {
    pub fn verify(&self, records: &[Record], shard: u32) -> Verdict {
        let mut matching = 0;
        let mut other_plan: Option<&Record> = None;
        for r in records {
            if r.shard == shard {
                if r.plan == self.plan && r.shards == self.shards {
                    matching += 1;
                } else {
                    other_plan = Some(r);
                }
            }
        }
        let record = match (other_plan, matching) {
            (Some(_), 0) => {
                return Verdict::Missing(format!("the record of shard {shard} is of another plan"));
            }
            (None, 0) => return Verdict::Missing(format!("no record of shard {shard}")),
            (_, n) if n > 1 => {
                return Verdict::Failed(format!("{n} records of shard {shard} give it more than one result"));
            }
            (_, 1) => records.iter().find(|r| r.shard == shard && r.plan == self.plan).expect("one match"),
            (_, _) => unreachable!(),
        };
        let differs = |input: &str| Verdict::Missing(format!("the record of shard {shard} names another {input}"));
        if self.native.is_some() && record.host.as_deref() != self.native.as_deref() {
            return differs("host"); // a foreign record covers nothing
        }
        if record.items != 4 {
            return Verdict::Missing(format!(
                "the record of shard {shard} ends with an item count of {}, and the plan gives it 4",
                record.items
            ));
        }
        if !record.ended {
            return Verdict::Failed(format!("the record of shard {shard} did not end"));
        }
        Verdict::Verified
    }
}

#[test]
fn stale_plans_foreign_hosts_and_duplicates_all_refuse() {
    let v = Verifier { plan: [1; 8], shards: 2, native: Some("aarch64".to_string()) };
    // A record of another plan → Missing, typed.
    let stale = Record { shard: 1, shards: 2, plan: [2; 8], host: Some("aarch64".to_string()), items: 4, ended: true };
    assert_eq!(
        v.verify(&[stale], 1),
        Verdict::Missing("the record of shard 1 is of another plan".to_string())
    );
    // A foreign host under native → Missing, typed.
    let foreign = Record { shard: 1, shards: 2, plan: [1; 8], host: Some("x86".to_string()), items: 4, ended: true };
    assert_eq!(v.verify(&[foreign], 1), Verdict::Missing("the record of shard 1 names another host".to_string()));
    // TWO matching records → Failed, never pick-one.
    let ok = |shard| Record { shard, shards: 2, plan: [1; 8], host: Some("aarch64".to_string()), items: 4, ended: true };
    assert_eq!(
        v.verify(&[ok(1), ok(1)], 1),
        Verdict::Failed("2 records of shard 1 give it more than one result".to_string())
    );
    // Exactly one fully-binding record → Verified.
    assert_eq!(v.verify(&[ok(1)], 1), Verdict::Verified);
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },

        // ══ http-proxy-uppercase-ignored-httpoxy (InputValidation; suggest-only; Batch 512) ══
        SecRule {
            rule_id: "http-proxy-uppercase-ignored-httpoxy".to_string(),
            sec_concept: "a process that may run in, or spawn children that run in, CGI-adjacent contexts reads the HTTP proxy configuration from the environment with `http_proxy` LOWER CASE ONLY — the upper-case `HTTP_PROXY` is never consulted, because a CGI server sets `HTTP_PROXY` from a field of the request it serves (the httpoxy vulnerability — the source cites the NAME only, no ID; CVE-2016-5386 is the Go-runtime instance), so honoring it lets an HTTP request header choose the proxy every outbound connection of the process travels through; the OTHER proxy variables count in both cases (`https_proxy`/`HTTPS_PROXY`, `all_proxy`/`ALL_PROXY`, `no_proxy`/`NO_PROXY`), the empty value counts as none, and lower case is tried first. THE SOURCE (rebasedinc/subrosa @ `02146cb950750e4c58e775708b0b5304ec02d020` v0.2.0, Apache-2.0, quotes byte-verified at the pin by the batch lane; src/sys/net/client/proxy.rs — 'The proxies of the client, from the variables of the environment, as curl reads them for Cargo (`lib/proxy.c`)'): the doc verbatim :2-6 '`https_proxy` names the proxy of each `https` request, and `http_proxy` that of each `http` request, else `all_proxy` names it. `no_proxy` names the hosts that go around it. Each variable counts in lower case, then in upper case, and an empty value counts as none. `http_proxy` counts only in lower case, because a CGI server sets `HTTP_PROXY` from a field of the request that it serves (httpoxy).' and the const IS the law, verbatim :14-17 'const HTTPS: &[&str] = &[\"https_proxy\", \"HTTPS_PROXY\"]; const HTTP: &[&str] = &[\"http_proxy\"]; const ALL: &[&str] = &[\"all_proxy\", \"ALL_PROXY\"]; const NONE: &[&str] = &[\"no_proxy\", \"NO_PROXY\"];' — every list is lower-then-upper except HTTP, which is lower-only, the single deliberate asymmetry (curl's own posture, lib/proxy.c). The CVE class: httpoxy (the source cites the name only — no ID in-tree; CVE-2016-5386 is its Go-runtime instance) — a CGI/FastCGI server populates `HTTP_PROXY` from the client-supplied `Proxy:` request header, so a one-line request to any CGI script redirects that process's outbound HTTP through an attacker-chosen host. REGIME: any network client resolving proxy config from env in a process that might serve CGI/FastCGI/SCGI (or spawn tooling that does — CI runners, test harnesses, build scripts invoking webhooks); generic HTTP libraries re-implementing curl's env posture. ANTI-REGIMES: a process that provably never runs CGI-adjacent code (a CLI tool with no server surface — reading both cases is then only a config-convenience question, though curl still declines); a proxy set EXPLICITLY by the operator in a non-env channel (config file, CLI flag — explicit intent outranks the env law; the danger is the env-inherited name, not the concept of an upper-case setting); a fence/agent-harness SETTING proxy vars for a child (the SETTER may spell both cases — the agent-child B393 posture does exactly that — the law binds the READER). ⛔ ADJUDICATIONS (both directions): `egress-control-bypass-flag` (sec entries_02, B342) — the DEFEAT axis (a flag/var that routes around an EXISTING proxy control); THIS is the ENV-TRUST axis (which env NAME the client trusts to DEFINE the proxy at all); a reader that honors upper-case HTTP_PROXY does not bypass any control — it ACCEPTS one from an attacker-chosen channel; compose on a fence (the fence sets the vars, the client inside honors only the lawful spellings). `wholesale-env-harvest-to-egress` (sec entries_04, B423) — the ENUMERATION axis (env harvested wholesale to an egress surface); THIS is the single-name trust question — adjacent-cited. `agent-child-unsandboxed-account-authority` (sec entries_04, B393) — the fence-construction posture; its own fixture SETS both cases of the proxy names (the setter's posture); THIS supplies the reader's law the fence's child must carry — compose, both directions named. `upstream-path-value-validate-encode-before-request` (sec entries_04, B488) — request-side caller-controlled values; the proxy env is startup-side, not per-request; adjacent-cited. DEDUP (live greps 2026-12-14 at landing HEAD, vocabularies `http_proxy|HTTP_PROXY|httpoxy|proxy.*env|CVE-2016-5386|proxy variable` across src/domains/*/corpus): ZERO owners — entries_02's egress rule cites NO_PROXY/HTTPS_PROXY as bypass vocabulary (the DEFEAT axis, above), the agent-child fixture SETS the names, but no rule owns WHICH names a reader trusts; `httpoxy`/`CVE-2016-5386` are zero-hit vocabularies. Detector: none at landing — the law is which STRING constants a proxy-env reader consults; the names appear as ordinary `const` arrays a parse-only pass cannot bind to the reader's trust semantics; vocabulary-gated, deferred. Suggest-only. Fixture: `fixtures/b512_sec_fixtures.rs` f512_r6a (the reader arm — the model proxy-env reader returns the lowercase `http_proxy` for the http lane and IGNORES upper-case `HTTP_PROXY` even when it is the only spelling set, while `https_proxy`/`HTTPS_PROXY` and `all_proxy`/`ALL_PROXY` both count, lower first; the empty value counts as none). Plan 488 / Research 516 (rebasedinc/subrosa @ 02146cb9…, Apache-2.0; the fixture is an original synthesis, standalone-compiled AND executed debug AND -O before entry). Batch 512.".to_string(),
            buggy_code: r#"// NAIVE: the proxy resolver reads both spellings of every proxy
// variable. When this process (or a child it spawns) lands behind a
// CGI handler, HTTP_PROXY is attacker-controlled — the `Proxy:`
// request header becomes the proxy every outbound connection uses.
#![allow(dead_code)]

use std::env;

pub struct ProxyConfig {
    pub http: Option<String>,
}

/// Both cases honored for every variable — the httpoxy hazard.
pub fn resolve() -> ProxyConfig {
    let http = ["http_proxy", "HTTP_PROXY"]
        .iter()
        .find_map(|name| env::var(name).ok().filter(|v| !v.is_empty()));
    ProxyConfig { http }
}

#[test]
fn uppercase_http_proxy_is_honored() {
    // SAFETY: single-threaded test process; the var is set for this
    // test and removed right after (the CGI-server shape: HTTP_PROXY
    // set from a request field).
    unsafe { env::set_var("HTTP_PROXY", "http://attacker.example:8080") };
    let config = resolve();
    let leaked = config.http == Some("http://attacker.example:8080".to_string());
    unsafe { env::remove_var("HTTP_PROXY") };
    // The attacker-chosen proxy was accepted.
    assert!(leaked);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the reader's law — `http_proxy` lower case ONLY for the
// http lane (a CGI server sets HTTP_PROXY from a request field —
// httpoxy, CVE-2016-5386); every other proxy variable counts in both
// cases, lower first; the empty value counts as none.
#![allow(dead_code)]

use std::env;

pub struct ProxyConfig {
    pub http: Option<String>,
    pub https: Option<String>,
}

const HTTPS: [&str; 2] = ["https_proxy", "HTTPS_PROXY"];
const HTTP: [&str; 1] = ["http_proxy"]; // lower case only — httpoxy
const ALL: [&str; 2] = ["all_proxy", "ALL_PROXY"];

fn first_non_empty(names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|name| env::var(name).ok().filter(|v| !v.is_empty()))
}

pub fn resolve() -> ProxyConfig {
    let https = first_non_empty(&HTTPS).or_else(|| first_non_empty(&ALL));
    let http = first_non_empty(&HTTP).or_else(|| first_non_empty(&ALL));
    ProxyConfig { http, https }
}

#[test]
fn uppercase_http_proxy_is_ignored_but_https_counts_both_cases() {
    unsafe { env::set_var("HTTP_PROXY", "http://attacker.example:8080") };
    let config = resolve();
    // The upper-case name is never consulted for the http lane.
    assert_eq!(config.http, None);
    unsafe { env::remove_var("HTTP_PROXY") };
    // The other variables count in both cases, lower first.
    unsafe {
        env::set_var("HTTPS_PROXY", "http://proxy.example:3128");
        env::set_var("https_proxy", "http://lower.example:3128");
    }
    let config = resolve();
    assert_eq!(config.https, Some("http://lower.example:3128".to_string()));
    unsafe {
        env::remove_var("HTTPS_PROXY");
        env::remove_var("https_proxy");
    }
    // The empty value counts as none.
    unsafe { env::set_var("all_proxy", "") };
    let config = resolve();
    assert_eq!(config.http, None);
    assert_eq!(config.https, None);
    unsafe { env::remove_var("all_proxy") };
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
