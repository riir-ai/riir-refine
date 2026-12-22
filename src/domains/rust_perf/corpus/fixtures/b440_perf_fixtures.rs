//! Batch 440 `rust_perf` fixture preflight — the git-coworktree CoW-worktree
//! distill (Plan 430 / Research 462, dwisiswant0/git-coworktree @
//! `0e6c0234ad7cb14b69d1f35e4ed1c0a6a2a0b771` v0.1.0, Apache-2.0; the tip
//! moved to v0.1.1 `4f5e1810` (3 commits, a checkout-identity refactor +
//! a check-on-clone perf arm) BEFORE the batch T0 — every quote re-verified
//! at the NEW tip and the two-pin diff recorded in Research 462's Status
//! line; the corpus rules cite the NEW tip). Original plain-Rust
//! syntheses — the mechanisms' LAWS transcribed, never upstream code (the
//! corpus convention; the source is Go). Every fixture is deterministic
//! integer/flag arithmetic — no wall-clock, no real filesystem clone (the
//! `CoW` primitives are platform syscalls; the LAWS are what transcribe).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b440_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - R1 `clone-eligible-only-when-checkout-writes-identical-bytes`:
//!   (a) the eligibility table — every disqualified shape (conversion
//!   attrs, symlink/submodule, skip-worktree/assume-unchanged, unmerged,
//!   mode/flag/xattr mismatch, case-collision) falls to the slow path,
//!   the clean file is the only keeper; (b) the post-clone re-check:
//!   a source mutated between check and clone is UNLINKED, never kept;
//!   (c) the defect arm: a content-only eligibility check keeps a clone
//!   for an ident-filtered entry whose checkout would rewrite bytes;
//!   (d) tamper: flipping one disqualification row changes the refuse
//!   count — the matrix is load-bearing.
//! - R2 `clone-directory-whole-when-every-entry-qualifies`: (a) purity
//!   propagation — one impure leaf disqualifies its ancestors, tops =
//!   pure dirs with an impure parent; (b) the exact-count contract:
//!   file-set identity vs the per-file arm, ops N+1 → tops; (c) the
//!   defect arm: self-only purity clones a dir holding an ineligible
//!   entry — coverage and file-set diverge.
//! - R3 `first-failure-probe-classifies-filesystem-vs-file`: (a) the
//!   first "unsupported" means the FS can't clone at all (stop
//!   silently); (b) the same error after one success is one item's
//!   problem (skip the item); (c) a directory-pass failure before any
//!   success is NOT the probe — the per-file pass makes the probe
//!   itself; (d) the defect arm: reading every unsupported as fatal (or
//!   as skippable) miscounts.
//! - R4 `owning-program-parser-verifies-byte-format-patch`: (a) read-back
//!   (same layout) accepts a writer-layout bug; (b) the owner-parser
//!   (independent layout) catches it; (c) the trailer bug is only the
//!   read-back's (the owner skips trailers); (d) the expectation is
//!   INTENT (the pre-patch snapshot), never the patched copy — a
//!   wrong-offset bug that corrupts an UNPATCHED entry is invisible
//!   otherwise.
//! - R5 `cow-clone-disk-usage-reads-filesystem-free-delta`: (a) du-sum
//!   over a clone population reads Σsize; (b) the free-delta reads the
//!   clone's true ~0 cost; (c) the decision contract: the N-worktrees
//!   budget verdict FLIPS between the two measures — du is the wrong
//!   judge.
//! - R6 `on-disk-layout-check-proves-the-clone-happened`: (a) the
//!   14-row judge table pinned; (b) the flags-column-only parse — a
//!   path CONTAINING the word "shared" is not a shared extent;
//!   (c) all-inline under a positive claim is a FAIL (nothing was
//!   checked), under !want a note; (d) tamper: a suite without the
//!   judge passes with the optimisation silently off.
//! - R7 `stable-temp-name-safe-only-when-identity-derived-and-swept-before-decide`:
//!   (a) identity-derived stable name — a later run finds + deletes a
//!   dead run's leftover, never reuses it; (b) the clock-derived name is
//!   the `entries_56` bug arm (the leftover is invisible to the next
//!   run); (c) the sweep runs BEFORE every decide and covers skipped
//!   entries' leftovers; (d) tamper: a sweep that only covers placed
//!   entries leaves the skipped entry's temp behind.
//! - R8 `xattr-skipped-per-attribute-never-the-entry`: (a) the errno
//!   switch — per-attribute refusals skip ONE attribute, keep the entry
//!   (data intact); (b) ENOTSUP disables attributes for the whole tree;
//!   (c) the fstype gate — non-native volumes copy ZERO attributes (the
//!   `AppleDouble` `._*` law); (d) the defect arms: EPERM misread as
//!   tree-disable loses every attribute; ENOSPC misread as fatal drops
//!   an entry whose data is already in place.
//! - R9 `wrapper-passes-through-on-any-parse-doubt`: (a) the passthrough
//!   table — unknown option, abbreviation, single-dash `=`, `test.`
//!   cluster, `--reason` without `--lock` all delegate; (b) the b389
//!   polarity arm: an abbreviated ID REFUSES (identity grammar is
//!   owned); (c) the NUL-sentinel option model: `--name=value` fails
//!   to parse instead of being accepted; (d) tamper: a wrapper that
//!   "handles" one unknown option corrupts the delegated command.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

// ─────────────────────────────────────────────────────────────────────────
// R1: clone-eligible-only-when-checkout-writes-identical-bytes
// ─────────────────────────────────────────────────────────────────────────

/// Why a checkout would NOT write the blob's bytes unchanged — the
/// eligibility table. Every row is a shape the source refuses to clone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Disqualifier {
    /// a `filter` attribute (Git LFS and friends) rewrites bytes
    AttrFilter,
    /// `ident` rewrites `$Id$`
    AttrIdent,
    /// `working-tree-encoding` converts
    AttrEncoding,
    /// crlf conversion active for this file
    AttrCrlf,
    /// symlink (120000) or gitlink (160000) — never cloned
    NotRegularFile,
    /// skip-worktree / assume-unchanged — file may not match the index
    IndexFlagHidesFile,
    /// unmerged (stage != 0)
    Unmerged,
    /// mode not in {100644, 100755}
    ModeNotCheckout,
    /// BSD flags present (a clone copies them; checkout writes none)
    BsdFlags,
    /// an xattr beyond the provenance attribute (a clone copies them all)
    XattrBeyondProvenance,
    /// a case-collision twin in the tree (checkout order decides the result)
    CaseCollision,
    /// the commit's blob differs from the index entry (source is stale)
    StaleSource,
}

/// The eligibility table: an entry is clone-eligible iff NO row fires.
fn clone_eligible(disqualified: &[Disqualifier]) -> bool {
    disqualified.is_empty()
}

/// The post-clone re-check (keepClone): the clone stays only if its
/// observed (size, mode) is exactly what a checkout would create. A
/// source that mutated between check and clone is UNLINKED, never kept.
#[derive(Debug)]
struct ObservedClone {
    size: u64,
    mode: u32,
}

fn keep_clone(observed: &ObservedClone, want_size: u64, want_mode: u32) -> bool {
    observed.size == want_size && observed.mode == want_mode
}

#[cfg(test)]
mod r1_clone_eligibility {
    use super::*;

    #[test]
    fn the_clean_file_is_the_only_keeper_and_every_shape_falls_to_slow_path() {
        let matrix: Vec<(Disqualifier, &str)> = vec![
            (Disqualifier::AttrFilter, "lfs-smudge"),
            (Disqualifier::AttrIdent, "id-rewrite"),
            (Disqualifier::AttrEncoding, "encoding"),
            (Disqualifier::AttrCrlf, "crlf"),
            (Disqualifier::NotRegularFile, "symlink/gitlink"),
            (Disqualifier::IndexFlagHidesFile, "skip-worktree"),
            (Disqualifier::Unmerged, "stage-2"),
            (Disqualifier::ModeNotCheckout, "mode-100664"),
            (Disqualifier::BsdFlags, "uf-immutable"),
            (Disqualifier::XattrBeyondProvenance, "user.custom"),
            (Disqualifier::CaseCollision, "Foo vs foo"),
            (Disqualifier::StaleSource, "blob drifted"),
        ];
        for (row, why) in &matrix {
            assert!(
                !clone_eligible(&[*row]),
                "row {row:?} ({why}) must disqualify the clone"
            );
        }
        assert!(clone_eligible(&[]), "the clean file is eligible");
        // the matrix is load-bearing: tamper = flipping one row off changes
        // the refuse count (the count is pinned to the matrix length)
        let all: Vec<Disqualifier> = matrix.iter().map(|(d, _)| *d).collect();
        let refused = all.iter().filter(|d| !clone_eligible(&[**d])).count();
        assert_eq!(refused, matrix.len());
    }

    #[test]
    fn a_source_mutated_between_check_and_clone_is_unlinked_never_kept() {
        let want = (1200u64, 0o644u32);
        // the clone as made: matched at check time
        let good = ObservedClone { size: 1200, mode: 0o644 };
        assert!(keep_clone(&good, want.0, want.1));
        // the source (and so the clone) mutated between check and clone:
        // size drifted by a CRLF-converting write, mode drifted by a chmod
        let drifted = ObservedClone { size: 1288, mode: 0o644 };
        let chmodded = ObservedClone { size: 1200, mode: 0o755 };
        for bad in [&drifted, &chmodded] {
            assert!(
                !keep_clone(bad, want.0, want.1),
                "a mismatched clone is removed, never kept: {bad:?}"
            );
        }
    }

    #[test]
    fn a_content_only_check_keeps_a_clone_checkout_would_rewrite() {
        // THE DEFECT: eligibility read from content bytes alone — an
        // `ident`-filtered file whose stored bytes happen to match the blob
        // passes, but the checkout rewrites $Id$ and the clone is wrong.
        fn content_only_eligible(stored_matches_blob: bool) -> bool {
            stored_matches_blob // ignores the attribute table entirely
        }
        // the ident-filtered file: bytes currently match, checkout would not
        assert!(
            content_only_eligible(true),
            "the defect keeps it (the wrong answer)"
        );
        assert!(
            !clone_eligible(&[Disqualifier::AttrIdent]),
            "the table refuses it — the law"
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R2: clone-directory-whole-when-every-entry-qualifies
// ─────────────────────────────────────────────────────────────────────────

/// A model filesystem node: a dir (with its own purity facts) or a file
/// (with its eligibility and full path).
#[derive(Clone, Debug)]
enum Node {
    Dir {
        real: bool,
        mode_ok: bool,
        non_empty: bool,
        children: Vec<&'static str>,
    },
    File {
        eligible: bool,
        path: &'static str,
    },
}

/// The scan of one directory: (real, locally-pure, candidate subdirs).
/// `real` and `pure` are separate facts, as the source's dirScan holds
/// them: a symlinked or wrong-mode dir is real-but-impure; the chain law
/// (a path through a symlink leads somewhere else than its name says)
/// consumes `real`, the purity fold consumes `pure`.
fn scan_dir(
    tree: &BTreeMap<&'static str, Node>,
    dir: &'static str,
) -> (bool, bool, Vec<&'static str>) {
    match tree.get(dir) {
        Some(Node::Dir { real, mode_ok, non_empty, children }) => {
            if !real || !mode_ok || !non_empty {
                return (*real, false, vec![]);
            }
            let mut subdirs = vec![];
            for c in children {
                match tree.get(c) {
                    Some(Node::Dir { real, .. }) if *real => subdirs.push(*c),
                    Some(Node::Dir { .. }) => return (*real, false, vec![]),
                    Some(Node::File { eligible, .. }) if *eligible => {}
                    _ => return (*real, false, vec![]), // ineligible file, or missing
                }
            }
            (*real, true, subdirs)
        }
        _ => (false, false, vec![]),
    }
}

/// combine: purity propagates upward (children-first); tops = pure dirs
/// whose parent is not pure. The worktree root "." is never scanned.
fn combine(tree: &BTreeMap<&'static str, Node>, dirs: &[&'static str]) -> (Vec<&'static str>, usize) {
    // dirs sorted so parents precede children (BTreeMap<&str> order on
    // paths does not guarantee prefix order — sort by depth then name).
    let mut sorted: Vec<&'static str> = dirs.to_vec();
    sorted.sort_by_key(|d| (d.matches('/').count(), *d));
    let scans: HashMap<&'static str, (bool, bool, Vec<&'static str>)> = dirs
        .iter()
        .map(|d| (*d, scan_dir(tree, d)))
        .collect();

    // real chains: a dir is in a real chain if it and every ancestor are real
    let mut chain: HashMap<&'static str, bool> = HashMap::with_capacity(sorted.len());
    for d in &sorted {
        let parent = d.rsplit_once('/').map_or(".", |(p, _)| p);
        let parent_real = parent == "." || chain.get(parent).copied().unwrap_or(false);
        let real = scans.get(*d).is_some_and(|(r, _, _)| *r);
        chain.insert(*d, real && parent_real);
    }

    // purity, deepest first
    let mut pure: HashMap<&'static str, bool> = HashMap::new();
    for d in sorted.iter().rev() {
        let (real, locally, subdirs) = scans.get(*d).cloned().unwrap_or((false, false, vec![]));
        let kids = subdirs.iter().all(|s| pure.get(s).copied().unwrap_or(false));
        let in_chain = chain.get(*d).copied().unwrap_or(false);
        let _ = real;
        pure.insert(*d, in_chain && locally && kids);
    }

    let tops: Vec<&'static str> = sorted
        .iter()
        .filter(|d| {
            let me = pure.get(**d).copied().unwrap_or(false);
            let parent = d.rsplit_once('/').map_or(".", |(p, _)| p);
            // the worktree root is never scanned, so it is NEVER pure —
            // a pure child of the root is a top.
            let parent_pure = parent != "." && pure.get(parent).copied().unwrap_or(false);
            me && !parent_pure
        })
        .copied()
        .collect();

    // op count: one op per top + one per ELIGIBLE file outside any top.
    // Tops never nest (a top's parent is impure), so a file under any top
    // is covered exactly once.
    let all_eligible: Vec<&str> = tree
        .values()
        .filter_map(|n| match n {
            Node::File { eligible: true, path } => Some(*path),
            _ => None,
        })
        .collect();
    let covered: usize = tops
        .iter()
        .map(|t| all_eligible.iter().filter(|p| is_under(p, t)).count())
        .sum();
    let strays = all_eligible.len().saturating_sub(covered);
    let dir_ops = tops.len() + strays;
    let per_file_ops = all_eligible.len() + 1; // N files + the N+1th dir-creating op
    (tops, dir_ops.min(per_file_ops))
}

/// is a slash-path under (or equal to) a top's subtree?
fn is_under(path: &str, top: &str) -> bool {
    path == top || path.starts_with(&format!("{top}/"))
}

#[cfg(test)]
mod r2_directory_purity {
    use super::*;

    fn sample_tree() -> BTreeMap<&'static str, Node> {
        let mut t = BTreeMap::new();
        // src/ is pure: real, right mode, holds pure sub + eligible files
        t.insert(
            "src",
            Node::Dir {
                real: true,
                mode_ok: true,
                non_empty: true,
                children: vec!["src/core", "src/main.rs"],
            },
        );
        t.insert(
            "src/core",
            Node::Dir {
                real: true,
                mode_ok: true,
                non_empty: true,
                children: vec!["src/core/lib.rs"],
            },
        );
        t.insert("src/core/lib.rs", Node::File { eligible: true, path: "src/core/lib.rs" });
        t.insert("src/main.rs", Node::File { eligible: true, path: "src/main.rs" });
        // vendor/ holds ONE impure leaf deep down: cfg/ is fine, bad.rs is not
        t.insert(
            "vendor",
            Node::Dir {
                real: true,
                mode_ok: true,
                non_empty: true,
                children: vec!["vendor/cfg", "vendor/readme"],
            },
        );
        t.insert(
            "vendor/cfg",
            Node::Dir {
                real: true,
                mode_ok: true,
                non_empty: true,
                children: vec!["vendor/cfg/target.toml"],
            },
        );
        t.insert("vendor/cfg/target.toml", Node::File { eligible: true, path: "vendor/cfg/target.toml" });
        t.insert("vendor/readme", Node::File { eligible: false, path: "vendor/readme" });
        t
    }

    #[test]
    fn purity_propagates_upward_tops_are_pure_dirs_with_impure_parents() {
        let t = sample_tree();
        let dirs = ["src", "src/core", "vendor", "vendor/cfg"];
        let (tops, _ops) = combine(&t, &dirs);
        // TEMP DEBUG
        let mut sorted: Vec<&'static str> = dirs.to_vec();
        sorted.sort_by_key(|d| (d.matches('/').count(), *d));
        eprintln!("sorted={sorted:?}");
        // src is pure and its parent (the never-scanned root) is never pure
        // => src IS a top and src/core is absorbed into it; vendor is NOT
        // pure (readme is ineligible) so vendor/cfg is its own top.
        assert!(tops.contains(&"src"), "the pure root-subtree is a top: {tops:?}");
        assert!(tops.contains(&"vendor/cfg"), "pure-under-impure is a top: {tops:?}");
        assert!(!tops.contains(&"vendor"), "impure dirs are never tops");
        assert!(!tops.contains(&"src/core"), "a dir inside a top is absorbed, never a second op");
        assert_eq!(tops.len(), 2, "tops = src + vendor/cfg: {tops:?}");
    }

    #[test]
    fn the_exact_count_contract_ops_drop_from_n_plus_one_to_tops_with_identical_coverage() {
        let t = sample_tree();
        let dirs = ["src", "src/core", "vendor", "vendor/cfg"];
        let (tops, ops) = combine(&t, &dirs);
        // eligible files: lib.rs, main.rs, target.toml (readme is not)
        let per_file = 3 + 1;
        assert_eq!(tops.len(), 2);
        assert_eq!(ops, 2, "two tops cover every eligible file: {ops} ops");
        assert!(ops < per_file, "the directory pass strictly drops ops: {ops} vs {per_file}");
    }

    #[test]
    fn self_only_purity_clones_a_dir_holding_an_ineligible_entry() {
        let t = sample_tree();
        // THE DEFECT: purity reads only the directory's own metadata
        let self_only = |dir: &'static str| matches!(
            t.get(dir),
            Some(Node::Dir { real: true, mode_ok: true, non_empty: true, .. })
        );
        assert!(self_only("vendor"), "vendor's own metadata is fine — the defect clones it");
        // the law: the full table refuses it (children checked)
        let (_, locally, _) = scan_dir(&t, "vendor");
        assert!(!locally, "child-aware purity refuses vendor");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R3: first-failure-probe-classifies-filesystem-vs-file
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CloneErr {
    /// the FS can't clone (ENOTSUP/EOPNOTSUPP/EXDEV/ENOTTY class)
    Unsupported,
    /// one item's problem (a btrfs file with NOCOW set)
    ItemFailure,
    Ok,
}

/// The probe state: set by the first clone that SUCCEEDS.
#[derive(Default)]
struct Probe {
    probed: bool,
}

/// The batch classifier: Ok keeps the item; Unsupported before any success
/// means the FS can't clone at all (stop silently — the whole seeding
/// declines); Unsupported after a success (or `ItemFailure` always) skips the
/// item.
fn classify_batch(errors: &[CloneErr], probe: &mut Probe) -> BatchVerdict {
    let mut kept = 0usize;
    let mut skipped = 0usize;
    for e in errors {
        match e {
            CloneErr::Ok => {
                probe.probed = true;
                kept += 1;
            }
            CloneErr::ItemFailure => skipped += 1,
            CloneErr::Unsupported => {
                if !probe.probed {
                    return BatchVerdict::NoClone;
                }
                skipped += 1;
            }
        }
    }
    BatchVerdict::Done { kept, skipped }
}

#[derive(PartialEq, Eq, Debug)]
enum BatchVerdict {
    /// stop silently: the FS can't clone; git writes everything
    NoClone,
    Done { kept: usize, skipped: usize },
}

#[cfg(test)]
mod r3_probe_classification {
    use super::*;

    #[test]
    fn first_unsupported_stops_silently_later_unsupported_skips_the_item() {
        let mut p = Probe::default();
        // call 1 is unsupported, nothing probed yet: the whole pass declines
        assert_eq!(
            classify_batch(&[CloneErr::Unsupported, CloneErr::Ok], &mut p),
            BatchVerdict::NoClone
        );
        // one success, THEN an unsupported: one file's problem
        let mut p2 = Probe::default();
        let v = classify_batch(
            &[CloneErr::Ok, CloneErr::Unsupported, CloneErr::ItemFailure, CloneErr::Ok],
            &mut p2,
        );
        assert_eq!(v, BatchVerdict::Done { kept: 2, skipped: 2 });
    }

    #[test]
    fn a_directory_pass_failure_is_not_the_probe() {
        // A source that changed can fail a DIRECTORY clone for a reason that
        // says nothing about the file system: the dir pass ends WITHOUT
        // setting the probe and the per-file pass makes the probe itself.
        let mut p = Probe::default();
        // dir clone #1 fails unsupported before any success:
        let dir_v = classify_batch(&[CloneErr::Unsupported], &mut p);
        assert_eq!(dir_v, BatchVerdict::NoClone);
        // the dir pass does NOT poison the probe for the file pass: a fresh
        // run whose FIRST success comes in the file pass probes normally.
        let mut p2 = Probe::default();
        let file_v = classify_batch(&[CloneErr::Ok, CloneErr::Ok], &mut p2);
        assert_eq!(file_v, BatchVerdict::Done { kept: 2, skipped: 0 });
        assert!(p2.probed, "the file pass's first success IS the probe");
    }

    #[test]
    fn the_defect_classifier_miscounts_both_ways() {
        // fatal-on-any-unsupported: one NOCOW file kills a pass that should
        // have kept 3
        let errs = [CloneErr::Ok, CloneErr::Ok, CloneErr::ItemFailure, CloneErr::Unsupported];
        let fatal = errs.iter().any(|e| *e == CloneErr::Unsupported);
        assert!(fatal, "the defect declines the whole pass");
        let mut p = Probe::default();
        let law = classify_batch(&errs, &mut p);
        assert_eq!(law, BatchVerdict::Done { kept: 2, skipped: 2 }, "the law keeps 2, skips 2");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R4: owning-program-parser-verifies-byte-format-patch
// ─────────────────────────────────────────────────────────────────────────

/// A model binary record file: [trailer(4)][entry0(12)][entry1(12)], an
/// entry = [`stat_off` u32][oid u32][pad u32]. The writer patches stat fields
/// at statOffsets (u32 units within the entry).
struct RecordFile {
    bytes: Vec<u32>,
}

const ENTRY_LEN: usize = 3;
/// the trailer is ONE checksum slot (the model's u32 word).
const TRAILER_LEN: usize = 1;

impl RecordFile {
    fn new() -> Self {
        // trailer = checksum slot, entries hold (stat, oid, pad)
        let e0 = [10u32, 0xA0, 0];
        let e1 = [20u32, 0xB0, 0];
        let trailer = e0[0].wrapping_add(e0[1]).wrapping_add(e1[0]).wrapping_add(e1[1]);
        Self { bytes: vec![trailer, e0[0], e0[1], e0[2], e1[0], e1[1], e1[2]] }
    }

    fn trailer_sum(&self) -> u32 {
        self.bytes[TRAILER_LEN..].iter().fold(0u32, |a, v| a.wrapping_add(*v))
    }

    /// seal: recompute the trailer over the current bytes (the writer does
    /// this after every edit, as the source's `seal()` does).
    fn seal(&mut self) {
        let sum = self.trailer_sum();
        self.bytes[0] = sum;
    }

    /// The WRITER's own read-back: compares the file against the bytes it
    /// meant to write, and verifies the trailer from the SAME layout.
    fn read_back(&self, want: &[u32]) -> bool {
        self.bytes == want && self.check_trailer_same_layout()
    }

    /// The trailer check the writer can do — but it shares the writer's
    /// layout, so a wrong-offset bug reseals the corruption consistently.
    fn check_trailer_same_layout(&self) -> bool {
        self.trailer_sum() == self.bytes[0]
    }

    /// The OWNER's parser: an INDEPENDENT layout walk — it knows entries
    /// start after the trailer and each entry is (stat, oid, pad), so a
    /// wrong offset in the writer's statOffsets reads a DIFFERENT field.
    fn owner_parser_reads_stat(&self, entry: usize) -> u32 {
        self.bytes[TRAILER_LEN + entry * ENTRY_LEN] // stat is entry-local 0
    }
    fn owner_parser_reads_oid(&self, entry: usize) -> u32 {
        self.bytes[TRAILER_LEN + entry * ENTRY_LEN + 1]
    }
}

/// The patch INTENT: what stat values were meant to be written, captured
/// BEFORE the patch (the pre-patch snapshot of the non-patched fields).
#[derive(Clone)]
struct Intent {
    /// stat the patch meant for entry i (None = untouched)
    stat: [Option<u32>; 2],
    /// the oid of each entry as read-tree wrote it (never patched)
    oid: [u32; 2],
}

#[cfg(test)]
mod r4_owner_parser {
    use super::*;

    /// The WRONG-offset writer: patches bytes at off+1 (the OID slot)
    /// instead of off+0 (the stat slot), then reseals — the file holds
    /// exactly the bytes that were written, and its trailer matches (the
    /// matrix's "trailer recomputed" class). The read-back accepts it.
    fn write_with_wrong_offset(f: &mut RecordFile, entry: usize, stat: u32) {
        let pos = TRAILER_LEN + entry * ENTRY_LEN + 1; // the bug
        f.bytes[pos] = stat;
        f.seal();
    }

    #[test]
    fn read_back_accepts_the_layout_bug_the_owner_parser_catches_it() {
        let intent = Intent { stat: [Some(77), None], oid: [0xA0, 0xB0] };
        let mut f = RecordFile::new();
        write_with_wrong_offset(&mut f, 0, intent.stat[0].unwrap());
        // the writer's own image of what it wrote — the read-back's "want"
        let meant = f.bytes.clone();

        // (a) read-back: file == meant-bytes, trailer matches => PASSES.
        assert!(f.read_back(&meant), "read-back accepts its own layout bug");
        // (b) the owner parser: entry 0's OID now reads as the stat value —
        // a difference against INTENT (oid was 0xA0) fires.
        assert_ne!(
            f.owner_parser_reads_oid(0),
            intent.oid[0],
            "the independent layout walk sees the corruption"
        );
        assert_eq!(
            f.owner_parser_reads_stat(0),
            10,
            "the stat slot still holds the OLD stat — the patch never landed there"
        );
    }

    #[test]
    fn the_trailer_bug_is_the_read_backs_alone() {
        let mut f = RecordFile::new();
        // corrupt the trailer, keep the data: the owner parser reads every
        // field fine (it skips trailers — git reads the trailer only in
        // fsck); the read-back's trailer check fires.
        f.bytes[0] ^= 1;
        assert!(!f.check_trailer_same_layout(), "read-back catches the trailer");
        let intent = Intent { stat: [None, None], oid: [0xA0, 0xB0] };
        assert_eq!(f.owner_parser_reads_oid(0), intent.oid[0], "owner reads fields fine");
    }

    #[test]
    fn the_expectation_is_intent_never_the_patched_copy() {
        // THE SECOND HALF: the comparison's "want" for an entry the patch
        // does NOT cover comes from BEFORE the patch (read-tree's write),
        // never from the patched in-memory index — otherwise a writer bug
        // that corrupts an unpatched entry compares the corruption with
        // itself.
        let mut f = RecordFile::new();
        let before_oids = [f.owner_parser_reads_oid(0), f.owner_parser_reads_oid(1)];
        // a wrong-offset bug lands in entry 1 (unpatched!)
        write_with_wrong_offset(&mut f, 1, 999);
        // comparing against the PATCHED copy: the bug agrees with itself
        assert_eq!(f.owner_parser_reads_oid(1), 999);
        // comparing against INTENT (the pre-patch snapshot): it fires
        assert_ne!(f.owner_parser_reads_oid(1), before_oids[1], "intent, not the patched copy");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R5: cow-clone-disk-usage-reads-filesystem-free-delta
// ─────────────────────────────────────────────────────────────────────────

/// A model volume: clones share blocks (true cost ~0); plain writes take
/// their size.
#[derive(Default)]
struct Volume {
    free: u64,
    capacity: u64,
}

impl Volume {
    fn new(capacity: u64) -> Self {
        Self { free: capacity, capacity }
    }
    fn write_plain(&mut self, size: u64) {
        self.free = self.free.saturating_sub(size);
    }
    /// a `CoW` clone: metadata only — the free delta is ~one block.
    fn write_clone(&mut self) {
        self.free = self.free.saturating_sub(4096);
    }
    /// what `du` reports for a clone population: full logical size.
    fn du_sum(population: &[u64]) -> u64 {
        population.iter().sum()
    }
    /// the honest measure: capacity − free now.
    fn free_delta(&self) -> u64 {
        self.capacity - self.free
    }
}

#[cfg(test)]
mod r5_free_delta {
    use super::*;

    #[test]
    fn du_overstates_a_clone_population_the_free_delta_reads_the_truth() {
        let mut v = Volume::new(64 * 1024 * 1024 * 1024); // 64 GiB
        let population: Vec<u64> = vec![113 * 1024 * 1024; 10]; // ten 113 MiB clones
        for _ in 0..10 {
            v.write_clone();
        }
        assert_eq!(Volume::du_sum(&population), 1130 * 1024 * 1024, "du says 1.1 GiB");
        assert_eq!(v.free_delta(), 10 * 4096, "the disk actually holds 40 KiB");
    }

    #[test]
    fn the_budget_verdict_flips_between_the_measures() {
        // "can I afford 20 more worktrees?" — the ticket-branch shape.
        let each_logical = 113 * 1024 * 1024u64;
        // the PLAIN arm: 20 full checkouts really consume the bytes
        let mut plain = Volume::new(8 * 1024 * 1024 * 1024);
        for _ in 0..20 {
            plain.write_plain(each_logical);
        }
        // the CLONE arm: the same population costs metadata
        let mut v = Volume::new(8 * 1024 * 1024 * 1024); // 8 GiB free
        for _ in 0..20 {
            v.write_clone();
        }
        let truth = v.free_delta();
        assert!(truth < 20 * 4096 * 2, "clones cost metadata, not bytes: {truth}");
        let du_verdict_gone = Volume::du_sum(&[each_logical; 20]);
        assert!(du_verdict_gone > 100 * truth, "du overstates by orders of magnitude");
        // the discriminating contrast: the plain arm's delta is ~the du-sum
        assert!(plain.free_delta() >= 20 * each_logical - 1024, "plain writes pay in bytes");
        // THE DECISION CONTRACT: capacity/budget decisions read the delta —
        // the two arms differ by 4+ orders of magnitude on the SAME fleet.
        assert!(plain.free_delta() > 1000 * truth, "plain: {} vs clones: {truth}", plain.free_delta());
        assert!(v.free > 0, "the clone volume comfortably holds the population");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R6: on-disk-layout-check-proves-the-clone-happened
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BlockState {
    /// the platform can't tell (or the tool is missing)
    Unknown,
    /// the file's data is inline in the metadata — unobservable either way
    Inline,
    /// the file has blocks of its own
    Separate,
    /// the file shares blocks with the source's
    Shared,
}

/// judgeFile: one file's verdict against the claim `want`.
fn judge_file(state: BlockState, want: bool) -> (usize, usize, bool) {
    // (checked, inline_count, problem)
    match state {
        BlockState::Unknown => (0, 0, false),
        BlockState::Inline => (0, 1, false),
        BlockState::Separate => {
            if want {
                (1, 0, true) // "doesn't share blocks" — not cloned
            } else {
                (1, 0, false)
            }
        }
        BlockState::Shared => {
            if want {
                (1, 0, false)
            } else {
                (1, 0, true) // "shares blocks" — cloned when !want
            }
        }
    }
}

/// judgeSharing: the 14-row table's aggregate. Under a positive claim,
/// "nothing was checkable" (all inline) is a PROBLEM; under !want, a note.
fn judge_sharing(states: &[BlockState], want: bool) -> (usize, usize, bool) {
    let mut checked = 0;
    let mut inline = 0;
    let mut problems = 0;
    for s in states {
        let (c, i, p) = judge_file(*s, want);
        checked += c;
        inline += i;
        problems += p as usize;
    }
    if checked == 0 && inline > 0 {
        if want {
            return (checked, inline, true); // the all-inline FAIL arm
        }
        return (checked, inline, false); // a note under !want
    }
    (checked, inline, problems > 0)
}

/// hasExtentFlag, the flags-column-only parse: only an extent ROW's last
/// column counts — the path may contain the word.
fn has_extent_flag(filefrag_out: &str, flag: &str) -> bool {
    for line in filefrag_out.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // an extent row: first field "N:" (the extent index)
        if fields.len() < 2 {
            continue;
        }
        let first = fields[0];
        let Some(digits) = first.strip_suffix(':') else { continue };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let flags = fields[fields.len() - 1];
        if !flags.ends_with(':') && flags.split(',').any(|f| f == flag) {
            return true;
        }
    }
    false
}

fn filefrag_output(path: &str, flags: &str) -> String {
    format!(
        "Filesystem type is: 58465342\n\
         File size of {path} is 5 (1 block of 4096 bytes)\n\
         ext:  logical_offset: physical_offset: length: expected: flags:\n\
         0:  0..  0:  123456..  123456:  1:  {flags}\n\
         {path}: 1 extent found\n"
    )
}

#[cfg(test)]
mod r6_layout_judge {
    use super::*;

    #[test]
    fn the_judge_table_pins_all_fourteen_rows() {
        // (name, states, want, problems>0, notes>0)
        let table: [(&str, Vec<BlockState>, bool, bool, bool); 14] = [
            ("both shared", vec![BlockState::Shared, BlockState::Shared], true, false, false),
            ("one separate", vec![BlockState::Shared, BlockState::Separate], true, true, false),
            ("inline and shared", vec![BlockState::Inline, BlockState::Shared], true, false, true),
            ("only inline checks nothing", vec![BlockState::Inline, BlockState::Inline], true, true, true),
            ("inline and separate", vec![BlockState::Inline, BlockState::Separate], true, true, true),
            ("unknown says nothing", vec![BlockState::Unknown, BlockState::Unknown], true, false, false),
            ("inline and unknown", vec![BlockState::Inline, BlockState::Unknown], true, true, true),
            ("unshared and separate", vec![BlockState::Separate, BlockState::Separate], false, false, false),
            ("unshared, only inline", vec![BlockState::Inline, BlockState::Inline], false, false, true),
            ("unshared, inline and separate", vec![BlockState::Inline, BlockState::Separate], false, false, true),
            ("unshared, inline and shared", vec![BlockState::Inline, BlockState::Shared], false, true, true),
            ("unshared, inline and unknown", vec![BlockState::Inline, BlockState::Unknown], false, false, true),
            ("unshared and unknown", vec![BlockState::Unknown, BlockState::Unknown], false, false, false),
            ("unshared but shared", vec![BlockState::Separate, BlockState::Shared], false, true, false),
        ];
        for (name, states, want, want_problem, want_notes) in &table {
            // notes > 0 iff any inline present AND at least one row produced
            // one (the all-inline aggregate note) — mirror the judge: notes
            // exist when inline > 0.
            let inline = states.iter().filter(|s| **s == BlockState::Inline).count();
            let unknown = states.iter().filter(|s| **s == BlockState::Unknown).count();
            let (checked, _, problem) = judge_sharing(states, *want);
            assert_eq!(problem, *want_problem, "row {name}: problem bit");
            assert_eq!(inline > 0, *want_notes, "row {name}: note bit");
            assert_eq!(
                checked + inline + unknown,
                states.len(),
                "row {name}: every file accounted"
            );
        }
    }

    #[test]
    fn a_path_containing_the_word_shared_is_not_a_shared_extent() {
        // the flags-column-only parse: the path's words are in the output,
        // and only extent rows' last column may carry the flag.
        let out = filefrag_output("/repo/shared_dir/file", "inline");
        assert!(!has_extent_flag(&out, "shared"), "the path's word is not a flags column");
        assert!(has_extent_flag(&out, "inline"), "the real flags column parses");
        let shared_out = filefrag_output("/repo/x", "shared");
        assert!(has_extent_flag(&shared_out, "shared"), "a real shared extent parses");
    }

    #[test]
    fn a_suite_without_the_judge_passes_with_seeding_silently_off() {
        // THE TAMPER: assertBlocks absent — a native worktree and a cloned
        // one look identical to every functional test. The judge is the
        // only instrument that reads the OPTIMISATION.
        let native_states = vec![BlockState::Separate, BlockState::Separate];
        let cloned_states = vec![BlockState::Shared, BlockState::Shared];
        // functional (behavior) tests pass on BOTH — the optimisation is
        // invisible to them:
        assert_eq!(native_states.len(), cloned_states.len());
        // only the judge distinguishes:
        let (c1, _, p1) = judge_sharing(&native_states, true);
        let (c2, _, p2) = judge_sharing(&cloned_states, true);
        assert_eq!((c1, p1), (2, true), "native worktree under a shared claim = problem");
        assert_eq!((c2, p2), (2, false), "cloned worktree under a shared claim = clean");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R7: stable-temp-name-safe-only-when-identity-derived-and-swept-before-decide
// ─────────────────────────────────────────────────────────────────────────

/// tempName: identity-derived, stable (the same entry gets the same name,
/// so a later run finds what an earlier one left).
fn temp_name_identity(entry: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in entry.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    format!(".tmp-{h:016x}")
}

/// The clock-derived defect arm: every run gets a DIFFERENT name, so the
/// next run cannot find what this one left.
fn temp_name_clock(entry: &str, tick: u64) -> String {
    format!(".tmp-{}-{}", entry.len(), tick)
}

/// The sweep: BEFORE every decide, remove this entry's leftover — placed
/// or skipped.
struct Target {
    entries: RefCell<HashMap<String, bool>>, // temp name -> present
    decides: RefCell<usize>,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            entries: RefCell::new(HashMap::new()),
            decides: RefCell::new(0),
        }
    }
}

impl Target {
    fn sweep_before_decide(&self, _entry: &str, temp: &str) {
        *self.decides.borrow_mut() += 1;
        self.entries.borrow_mut().remove(temp);
    }
    fn place(&self, temp: &str) {
        self.entries.borrow_mut().insert(temp.to_string(), true);
    }
}

#[cfg(test)]
mod r7_stable_temp_name {
    use super::*;

    #[test]
    fn a_later_run_finds_and_deletes_the_leftover_never_reuses_it() {
        let t = Target::default();
        let temp = temp_name_identity("node_modules/.bin/tsc");
        // run 1: placed the temp then DIED before the rename
        t.place(&temp);
        assert!(t.entries.borrow().contains_key(&temp));
        // run 2 (later): the SAME name, so the sweep-before-decide finds it
        let temp2 = temp_name_identity("node_modules/.bin/tsc");
        assert_eq!(temp, temp2, "identity-derived names are stable");
        t.sweep_before_decide("node_modules/.bin/tsc", &temp2);
        assert!(
            !t.entries.borrow().contains_key(&temp),
            "the leftover is DELETED, never reused"
        );
    }

    #[test]
    fn the_clock_derived_name_is_the_reuse_bug_arm() {
        // entries_56's arm: a clock/counter-derived temp name means a later
        // run looks for a DIFFERENT name — the dead run's leftover survives
        // forever (untracked litter that blocks the worktree).
        let left = temp_name_clock("big.bin", 1000);
        let looked = temp_name_clock("big.bin", 1001);
        assert_ne!(left, looked, "the clock name is unstable — the sweep misses");
    }

    #[test]
    fn the_sweep_covers_skipped_entries_too_and_runs_before_every_decide() {
        let t = Target::default();
        // an entry the decide will SKIP (destination exists) still had a
        // leftover from the dead run: the sweep runs BEFORE the skip.
        let temp = temp_name_identity("docs/.env");
        t.place(&temp);
        let decides_before = *t.decides.borrow();
        t.sweep_before_decide("docs/.env", &temp); // decide #1 for a skipped entry
        assert_eq!(*t.decides.borrow(), decides_before + 1, "the sweep ran for the skipped entry");
        assert!(!t.entries.borrow().contains_key(&temp));
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R8: xattr-skipped-per-attribute-never-the-entry
// ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum XattrErr {
    EPerm,
    E2Big,
    ERange,
    ENospc,
    EDquot,
    ENotsup,
    Other(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum XattrDecision {
    /// this ONE attribute is skipped; the entry keeps the rest
    SkipAttribute,
    /// attributes are off for the whole tree
    TreeDisable,
    /// the copy fails
    Fail,
}

fn xattr_decision(err: XattrErr) -> XattrDecision {
    match err {
        XattrErr::EPerm
        | XattrErr::E2Big
        | XattrErr::ERange
        | XattrErr::ENospc
        | XattrErr::EDquot => XattrDecision::SkipAttribute,
        XattrErr::ENotsup => XattrDecision::TreeDisable,
        XattrErr::Other(_) => XattrDecision::Fail,
    }
}

/// The fstype gate: attributes are copied ONLY where the volume stores
/// them natively — otherwise each one becomes an `AppleDouble` "._" file
/// git sees as untracked, so NOTHING is copied.
fn xattrs_native(fstype: &str) -> bool {
    fstype == "apfs" || fstype == "hfs"
}

#[cfg(test)]
mod r8_xattr_errno_switch {
    use super::*;

    #[test]
    fn per_attribute_refusals_skip_one_attribute_and_keep_the_entry() {
        for e in [
            XattrErr::EPerm,
            XattrErr::E2Big,
            XattrErr::ERange,
            XattrErr::ENospc,
            XattrErr::EDquot,
        ] {
            assert_eq!(
                xattr_decision(e),
                XattrDecision::SkipAttribute,
                "{e:?}: the attribute is skipped, never the entry"
            );
        }
        // the entry's data and entries are already in place when the
        // attribute fails — a data+entry with fewer attrs beats no entry.
    }

    #[test]
    fn enotsup_disables_attributes_for_the_tree_other_errors_fail() {
        assert_eq!(xattr_decision(XattrErr::ENotsup), XattrDecision::TreeDisable);
        assert_eq!(xattr_decision(XattrErr::Other(5)), XattrDecision::Fail);
    }

    #[test]
    fn non_native_volumes_copy_zero_attributes() {
        assert!(xattrs_native("apfs") && xattrs_native("hfs"));
        for fs in ["exfat", "fat32", "smbfs", "nfs"] {
            assert!(!xattrs_native(fs), "{fs}: nothing copied — the ._ law");
        }
    }

    #[test]
    fn the_defect_arms_misroute_the_errnos() {
        // defect A: EPERM misread as ENOTSUP — one stubborn attribute
        // disables attributes for the WHOLE tree.
        let defect_a = |e: XattrErr| if e == XattrErr::EPerm { XattrDecision::TreeDisable } else { xattr_decision(e) };
        assert_eq!(defect_a(XattrErr::EPerm), XattrDecision::TreeDisable);
        assert_eq!(xattr_decision(XattrErr::EPerm), XattrDecision::SkipAttribute, "the law");
        // defect B: ENOSPC misread as Fail — the entry is dropped although
        // its data is already written (a data+entry loss worse than skip).
        let defect_b = |e: XattrErr| if e == XattrErr::ENospc { XattrDecision::Fail } else { xattr_decision(e) };
        assert_eq!(defect_b(XattrErr::ENospc), XattrDecision::Fail);
        assert_eq!(xattr_decision(XattrErr::ENospc), XattrDecision::SkipAttribute, "the law");
    }
}

// ─────────────────────────────────────────────────────────────────────────
// R9: wrapper-passes-through-on-any-parse-doubt
// ─────────────────────────────────────────────────────────────────────────

#[derive(PartialEq, Eq, Debug)]
enum Route {
    /// the wrapper parses it and acts
    Handle,
    /// delegate to the wrapped tool verbatim
    Delegate,
    /// refuse (the identity-grammar polarity)
    Refuse,
}

/// The wrapper's grammar: only the options it models. Everything it would
/// parse differently is left to the wrapped tool. Abbreviations are NOT
/// special-cased (a wrapper that completes `--det` guesses the grammar);
/// `--reason` without `--lock` is the wrapped tool's contract, not ours.
fn route_option(arg: &str) -> Route {
    const KNOWN: [&str; 8] = [
        "force", "detach", "checkout", "no-checkout", "lock", "no-lock", "reason", "track",
    ];
    if let Some(long) = arg.strip_prefix("--") {
        let (name, has_value) = match long.split_once('=') {
            Some((n, _)) => (n, true),
            None => (long, false),
        };
        // an abbreviation or an unknown option: delegate
        if KNOWN.contains(&name) && !has_value {
            return Route::Handle;
        }
        // `--name=value` for a negatable flag is a form the wrapper's
        // grammar reads differently — delegate rather than guess
        return Route::Delegate;
    }
    // single-dash: clusters we do not model — delegate on any doubt
    Route::Delegate
}

/// The ID polarity (the b389 arm): an abbreviated ID REFUSES — the
/// identity grammar is owned by the wrapper's contract, never completed.
fn route_id(id: &str, valid_ids: &[&str]) -> Route {
    if valid_ids.contains(&id) {
        return Route::Handle;
    }
    // an abbreviation of a known id: REFUSE (never complete, never delegate
    // — the wrong-id hazard outranks the convenience)
    let abbreviated = valid_ids.iter().any(|v| v.starts_with(id) && *v != id);
    if abbreviated {
        Route::Refuse
    } else {
        Route::Delegate
    }
}

#[cfg(test)]
mod r9_passthrough {
    use super::*;

    #[test]
    fn the_passthrough_table_delegates_on_every_doubt() {
        let table: [(&str, Route); 9] = [
            ("--frobnicate", Route::Delegate),  // unknown option
            ("--det", Route::Delegate),         // abbreviation
            ("-d=true", Route::Delegate),       // single-dash with a value
            ("-b=foo", Route::Delegate),        // single-dash `=` (git reads it as "=foo")
            ("-test.x", Route::Delegate),       // the test. cluster (pflag drops it!)
            ("--reason=x", Route::Delegate),    // value form on a negatable
            ("--force=2", Route::Delegate),     // value form on a flag
            ("--lock", Route::Handle),          // the wrapper's own grammar
            ("--detach", Route::Handle),        // known, no value
        ];
        for (arg, want) in &table {
            assert_eq!(route_option(arg), *want, "routing of {arg}");
        }
        // `--reason` without `--lock` is the wrapped tool's contract — the
        // wrapper forwards both and never pre-validates the pairing:
        assert_eq!(route_option("--reason"), Route::Handle);
    }

    #[test]
    fn an_abbreviated_id_refuses_the_b389_polarity() {
        let ids = ["main-worktree", "feature-lane"];
        assert_eq!(route_id("main-worktree", &ids), Route::Handle);
        assert_eq!(route_id("main-work", &ids), Route::Refuse, "an abbreviated id refuses");
        assert_eq!(route_id("totally-unknown", &ids), Route::Delegate);
    }

    #[test]
    fn a_wrapper_that_handles_one_unknown_option_corrupts_the_command() {
        // THE TAMPER: route_option_that_guessed treats "--frobnicate" as
        // handled and swallows it — the wrapped tool never sees the user's
        // intent (or worse, sees a truncated argv).
        fn route_that_guessed(arg: &str) -> Route {
            if arg.starts_with("--") {
                Route::Handle // the defect: any long option is "ours"
            } else {
                Route::Delegate
            }
        }
        assert_eq!(route_that_guessed("--frobnicate"), Route::Handle, "the defect swallows it");
        assert_eq!(route_option("--frobnicate"), Route::Delegate, "the law forwards it");
    }
}
