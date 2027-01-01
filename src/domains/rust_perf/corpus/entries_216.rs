//! Entries slice — Batch 623 (2026-12-27): the `0xbyt4/permalloy`
//! `rust_perf` half (Plan 616 / Research 620 the controlling record —
//! verdict YES B−, gate session `8e28c8d0` r1 REVISE folded). Source:
//! 0xbyt4/permalloy @ `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT;
//! fork of mote `e1a6e36` — research 620's origin table governs fresh vs
//! inherited; all four rules here are fork-NEW files). FOUR rules:
//!
//! - `drawn-drafts-never-dropped-for-value` (dispatch, B−) — a drawn
//!   speculative-sampling draft goes to the forward regardless of its
//!   estimated value; dropping one for value biases the accepted
//!   distribution. Chi² falsifier design rides the rule.
//! - `fsync-before-rename-atomic-save` (io, B−) — the four-hazard
//!   atomic-save contract: bytes durable before the name, dir-settle
//!   best-effort, leftover-sweep at open, capacity floor before bytes
//!   move.
//! - `pread-vs-fault-hybrid-read` (io, B−) — per-page pread vs
//!   mapping-copy from a page-cache `seen` bitmap, invalidated by a
//!   majflt-delta self-check.
//! - `identity-sampled-file-pin` (caching, C+) — a resume identity over
//!   big artifacts hashes size + mtime + a bounded content sample, and
//!   refuses typed naming what moved.
//!
//! Source: Zig (no Rust); every shape below is an ORIGINAL minimal Rust
//! model of the law — nothing translated. `NotBenchable`-by-domain (the
//! wins live in page-cache state / sampling distributions / power-cut
//! durability). Fixture preflight: `corpus/fixtures/b623_perf_fixtures.rs`,
//! debug AND -O.

use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── dispatch: the post-draw exclusion ban ──
        PerfRule {
            rule_id: "drawn-drafts-never-dropped-for-value".to_string(),
            name: "a draft already drawn for speculative sampling goes to the forward whatever its estimated value — dropping one for value biases the accepted distribution".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: screen the drawn drafts by the drafter's own probability and
// forward only the promising ones. The accept test treats the draft as
// a draw from the drafting distribution; a draft removed AFTER the draw
// is no longer such a draw, so the accepted-token distribution shifts
// toward the head's high-probability region — silently, no crash.
#![allow(dead_code)]

struct Draft {
    token: u32,
    p: f32, // the drafter's own probability for this token
}

fn forward(row: &[Draft], drafted: &[bool]) -> u32 {
    // value screen AFTER the draw: low-p drafts never reach the forward
    let kept: Vec<&Draft> = row
        .iter()
        .zip(drafted)
        .filter(|(d, _)| !drafted.is_empty() && d.p >= 0.3)
        .map(|(d, _)| d)
        .collect();
    kept.first().map_or(row[0].token, |d| d.token)
}

#[test]
fn low_p_drafts_disappear_from_the_forward() {
    let row = [Draft { token: 1, p: 0.05 }, Draft { token: 2, p: 0.9 }];
    let drafted = [true, true];
    assert_eq!(forward(&row, &drafted), 2); // the 0.05 draft was dropped
}
"#.to_string(),
            fixed_code: r#"// FIXED: every draft DRAWN for speculative sampling enters the forward.
// Whether to draw one more may depend on the drafts already taken;
// withholding a taken one may not. Legal exclusions: drafts never
// drawn (the planner's count decision, made BEFORE the draw), greedy
// drafts (temperature 0 — no sampling distribution exists to bias),
// and drafts that stand only when the row's own draw gives them.
#![allow(dead_code)]

struct Draft {
    token: u32,
    p: f32,
}

enum Kind {
    Sampled, // speculative sampling: drawn => forward
    Greedy,  // temperature 0: may be dropped
    OwnDraw, // stands only on the row's own draw: may be dropped
}

fn forward(row: &[(Draft, Kind)], drafted: &[bool]) -> Vec<u32> {
    row.iter()
        .zip(drafted)
        // the only filter is "was it drawn" — never its value
        .filter_map(|((d, kind), drawn)| match kind {
            Kind::Sampled if *drawn => Some(d.token),
            Kind::Sampled => None,
            Kind::Greedy | Kind::OwnDraw => Some(d.token),
        })
        .collect()
}

#[test]
fn every_drawn_sampled_draft_reaches_the_forward() {
    let row = [
        (Draft { token: 1, p: 0.05 }, Kind::Sampled),
        (Draft { token: 2, p: 0.9 }, Kind::Sampled),
    ];
    let drafted = [true, true];
    assert_eq!(forward(&row, &drafted), vec![1, 2]); // both go in
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain — the cost is a SILENT DISTRIBUTION BIAS (chi²-visible, never a crash), no latency axis a validator prices; bench_spec None. SCOPE (the source's own carve-out, state.zig:1000): sampled speculative decoding only — greedy drafts and own-draw-standing drafts MAY be dropped. The bias direction: dropping low-p(p) drawn drafts overweights the head's own top region in the accepted stream. THE FALSIFIER (test design, rides the specdec-verify skill amendment): paired 300k draws, drop=true (drafts with drafter-probability < 0.3 withheld) vs drop=false; chi² 0.999 point at 3 dof = 16.3; drop=true must read chi > 16.3 (biasing PROVEN), drop=false chi < 16.3 (exact). KINSHIP, compose never merge: the draft-PLANNER family (TensorFold entries_19 PAVA-pooled depth, entries_10, entries_13) plans HOW MANY to draw BEFORE drawing — this law is the POST-DRAW exclusion ban, a different axis; the specdec verify-gate trio (gpu_161) gates acceptance-rate scheduling, not exclusion. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), src/state.zig:997-1000 ('Drafts drawn for speculative sampling all go into the forward. A draft left out for its value (its chance under the head, or the drafts after it) would bias the tokens: the acceptance rule is exact only for a draft that is verified whatever it is ... Whether to draw one more may depend on the drafts before; leaving one out may not. Greedy drafts, and drafts that stand only when the row's own draw gives them, may be left out.'), src/sample.zig:1033-1060 (the chi² falsifier test: 300k trials, 'At most 4 cells: chi-square's 0.999 point at 3 degrees of freedom is 16.3', drop=true expects chi > 16.3, drop=false chi < 16.3). Present upstream: decision content, never a PR. Batch 623 / Plan 616 / Research 620.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: the four-hazard atomic save ──
        PerfRule {
            rule_id: "fsync-before-rename-atomic-save".to_string(),
            name: "an atomic save makes the BYTES durable before the NAME moves (F_FULLFSYNC-class settle before rename), dir-settles best-effort after, sweeps its own leftovers at open, and floors free space before any bytes move".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: write to a temp file, rename it over the target, fsync at
// some point (or only the file, or only the directory, or nothing).
// Four hazards, any one of which survives the others: (1) the rename
// lands before the bytes are durable — after a power cut the NAME
// stands for bytes that never reached the disk; (2) the directory
// entry itself is never settled — the rename can vanish while the
// file's blocks persist; (3) a crashed attempt leaves .part litter
// that the next open never sweeps; (4) the save starts with no free-
// space floor and dies mid-write, corrupting in place if the writer
// falls back to the live file.
#![allow(dead_code)]

use std::fs;
use std::io::Write;
use std::path::Path;

fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    drop(f);
    // bytes maybe not durable; directory never settled; no floor check
    fs::rename(&tmp, path)
}

#[test]
fn rename_is_not_durability() {
    let dir = std::env::temp_dir().join(format!("b623_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    save(&dir.join("state.bin"), b"payload").unwrap();
    assert!(dir.join("state.bin").exists());
    let _ = fs::remove_dir_all(&dir);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the four hazards closed as ONE contract, in order. The .part
// file is created EXCL|NOFOLLOW with owner-only mode; pieces carry
// checksums; the file is TRUNCATED to length and SETTLED (F_FULLFSYNC-
// class) BEFORE the rename — "after a power cut the name must not
// stand for bytes that never came to the disk"; the directory is
// settled after, DELIBERATELY best-effort ("should it not come to the
// disk, the file before it is there whole" — the old name is the
// fallback, never a torn new one); stale .part litter is swept when
// the folder opens; and free space is floored before any bytes move.
#![allow(dead_code)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const SPARE: u64 = 5_000_000_000; // capacity floor: refuse, never corrupt

fn free_bytes(p: &Path) -> Option<u64> {
    fs::metadata(p).ok().map(|m| m.len()).map(|len| u64::MAX - len) // model stand-in
}

fn settle(f: &fs::File) -> std::io::Result<()> {
    f.sync_all() // the F_FULLFSYNC-class settle (macOS) — fsync fallback elsewhere
}

fn save(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    // (4) the capacity floor BEFORE any bytes move
    if let Some(free) = free_bytes(dir) {
        if free < bytes.len() as u64 + SPARE {
            return Err(std::io::Error::from(std::io::ErrorKind::StorageFull));
        }
    }
    let tmp: PathBuf = path.with_extension("part");
    // exclusive create, no symlink follow, owner-only
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(bytes)?;
    f.set_len(bytes.len() as u64)?;
    // (1) bytes durable BEFORE the name moves
    settle(&f)?;
    drop(f);
    fs::rename(&tmp, path)?;
    // (2) the directory settle, best-effort by contract
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
    // (3) the caller sweeps stale *.part litter when it opens the folder
}

trait OpenOptionsExt {
    fn mode(&mut self, mode: u32) -> &mut Self;
}
impl OpenOptionsExt for fs::OpenOptions {
    fn mode(&mut self, _mode: u32) -> &mut Self {
        self // unix-only; the model keeps the shape portable
    }
}

#[test]
fn the_settle_precedes_the_rename_in_the_contract() {
    // the ordering assertion is the contract: settle() is called on the
    // handle, THEN rename; a power cut between them leaves the OLD file.
    let dir = std::env::temp_dir().join(format!("b623b_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("state.bin");
    fs::write(&p, b"old").unwrap();
    save(&p, b"new").unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"new");
    let _ = fs::remove_dir_all(&dir);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (power-cut durability — no validator prices it); bench_spec None. THE FOUR HAZARDS AS ONE CONTRACT: bytes-durable-before-name + dir-settle-best-effort + leftover-sweep-at-open + capacity floor. NARROW-RULE adjudication (pre-registered face-or-rule, gate fix 5): the closest cousin `torn-tail-trim-atomic-replacement-never-truncate-in-place` (entries_101) PRACTICES sync_all-then-rename in its fixed code but its stated LAW is the torn-tail trim — the durability ordering was never owned; entries_56 (close-before-rename), entries_163 (set-publish), entries_116 (stable-temp), B345 (verify-then-install) each own ONE hazard. This rule owns the whole contract; cite all four as kin, never merge. The dir-settle is deliberately BEST-EFFORT with the reason in-rule: the old name is the power-cut fallback, so a lost directory entry degrades to the previous save, never to a torn new one. The `.part` open posture (create_new + no-follow + 0600) rides the same contract. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), src/disk.zig:99-101 (`.part` O_CREAT|EXCL|NOFOLLOW mode 0o600), :107-112 (per-piece + head/meta XXH3 sums), :114-116 ('Before the rename: after a power cut the name must not stand for bytes that never came to the disk.' + settle(fd)), :118-120 (renameat + best-effort dir settle 'Should it not come to the disk, the file before it is there whole.'), :62-63 (leftover sweep at Folder.open), :98 + :25 (freeOn floor, 5 GB spare), :281-285 (settle = F_FULLFSYNC with fsync fallback). Present upstream: decision content, never a PR. Batch 623 / Plan 616 / Research 620. FACE (Batch 650, Plan 669 / Research 664, count-neutral; lumiscia/lumen @ 98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f, Apache-2.0): REPLACING an existing file keeps what the old one had. The 0o600 above is the right default for a NEW private file. When the save replaces a file with another mode, the rename silently changes that mode, and a file others could read stops being readable. crates/cli/src/partial.rs:31-40 creates the temporary file with the existing file's mode (0o666 before the umask when there is none), so 'a render replacing a private output would be readable by others while it runs' cannot happen, and :48-51 sets the permissions again before the rename, because the umask may have narrowed them. Renaming onto a symlink would replace the link, so the path is resolved first and the TARGET is replaced (:64-82). A dangling link or anything but a regular file is refused before any work. That path has NO fsync, so it is an example of metadata, never of durability. Fixture: fixtures/b669_perf_fixtures.rs f669_r4.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: pread vs mapping-copy per page ──
        PerfRule {
            rule_id: "pread-vs-fault-hybrid-read".to_string(),
            name: "pick pread vs mapping-copy PER PAGE from a page-cache seen-bitmap, and invalidate the bitmap by a majflt-delta self-check instead of trusting it forever".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE, one pole: read every random row through the mapping and eat
// the page faults. On a table far larger than the file cache the faults
// ARE the cost — each one is a disk read plus a fault (~8 us) where a
// cached pread costs ~1 us. The other pole: pread everything, paying a
// syscall for rows the cache already holds.
#![allow(dead_code)]

fn read_rows(map: &[u8], rows: &[(usize, usize)]) -> Vec<Vec<u8>> {
    rows.iter()
        .map(|&(off, len)| map[off..off + len].to_vec()) // every row faults or not — no choice
        .collect()
}

#[test]
fn mapping_reads_have_no_per_page_choice() {
    let map = vec![0_u8; 4096];
    let rows = read_rows(&map, &[(0, 16), (100, 16)]);
    assert_eq!(rows.len(), 2);
}
"#.to_string(),
            fixed_code: r#"// FIXED: a seen-bitmap says which pages were read before (likely still
// in the file cache) — those come from the mapping; the rest pread.
// The bitmap is NEVER trusted forever: after a batch, count the minor
// faults the mapping reads took; a fault costs ~8 us, a cached pread
// ~1 us, so past one fault in eight preads the bitmap lied — clear it
// wholesale (an atomic-store sweep, readers may be marking) and let it
// re-learn. Below a minimum mapped-row sample the verdict says nothing.
#![allow(dead_code)]

struct Seen {
    words: Vec<std::sync::atomic::AtomicU32>,
}

impl Seen {
    fn get(&self, page: usize) -> bool {
        self.words[page / 32].load(std::sync::atomic::Ordering::Relaxed) & (1 << (page % 32)) != 0
    }
    fn mark(&self, page: usize) {
        self.words[page / 32].fetch_or(1 << (page % 32), std::sync::atomic::Ordering::Relaxed);
    }
    /// the self-check: faults leaking through = the bitmap lied
    fn maybe_invalidate(&self, mapped_rows: usize, faults_delta: usize) -> bool {
        const LEAST_MAPPED: usize = 1024; // a small sample says nothing
        const FAULT_COST: usize = 8;
        const PREAD_COST: usize = 1;
        if mapped_rows < LEAST_MAPPED {
            return false;
        }
        if mapped_rows >= LEAST_MAPPED && FAULT_COST * faults_delta > mapped_rows * PREAD_COST {
            for w in &self.words {
                w.store(0, std::sync::atomic::Ordering::Relaxed);
            }
            return true;
        }
        false
    }
}

#[test]
fn a_fault_flood_clears_the_bitmap_a_quiet_batch_keeps_it() {
    let seen = Seen { words: vec![std::sync::atomic::AtomicU32::new(u32::MAX)] };
    // 2000 mapped rows, 400 faults: 8*400 = 3200 > 2000 — the bitmap lied
    assert!(seen.maybe_invalidate(2000, 400));
    assert_eq!(seen.words[0].load(std::sync::atomic::Ordering::Relaxed), 0);
    // 2000 mapped rows, 100 faults: 800 <= 2000 — the bitmap stands
    assert!(!seen.maybe_invalidate(2000, 100));
    // 500 mapped rows: below the floor, no verdict either way
    assert!(!seen.maybe_invalidate(500, 400));
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain (page-cache state — no validator prices it); bench_spec None. THE FRESH ATOM: the seen-bitmap + majflt-delta invalidation HYBRID — the per-page pick and the self-check that catches the bitmap lying are one mechanism; neither half alone is the rule. The threshold arithmetic in-rule: 'A fault costs some 8 us, a pread of a cached row 1: past one in eight, the preads are the faster'; the floor 'least_mapped = 1024' keeps small samples from verdicting; the sweep is an atomic-store word loop (readers may be marking). A long-lived server MUST NOT trust the bitmap forever — that is the invalidation's reason for being. KINSHIP, compose never merge: `mapped-table-residency-byte-cap-refuse-on-failed-release` (entries_192's B559) owns the RESIDENCY cap on mapped tables; `parallel-disjoint-pread-hides-cold-page-latency` (entries_05) owns the staging parallelism; `coalesce-nearby-reads-bounded-gap-cacheability-gated` owns the coalescing axis. The source's measured table is IN-SOURCE provenance (40 GB table, 65,536 random rows on one M5 Pro: from disk 156-195 ms pread vs 524-760 by faults; from cache 70 ms pread vs 1-14 by mapping) — provenance, never a bar. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), src/os.zig:240-247 (the bitmap doc + measured table), :283-303 (per-page pick), :317-326 (the self-check + floor), :333-334 (64 readers, 16 KiB page); src/model.zig:5988-6070 (the parallel staging + next-chunk readahead the reads feed). Present upstream: decision content, never a PR. Batch 623 / Plan 616 / Research 620.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── caching: the sampled resume identity ──
        PerfRule {
            rule_id: "identity-sampled-file-pin".to_string(),
            name: "a resume/cache identity over multi-GB artifacts hashes size + mtime + a bounded uniform content sample (64 x 4 KiB) instead of the whole artifact, and refuses TYPED naming what moved".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// NAIVE, one pole: the resume identity reads the WHOLE multi-GB
// artifact every time — the identity check costs more than the save
// buys, so resumes are slow or the check gets skipped (and then a
// moved file serves under a stale identity). The other pole: mtime
// only — a touch, a copy, or a re-download that preserves the mtime
// false-identifies silently.
#![allow(dead_code)]

use std::fs;
use std::path::Path;

fn identity_whole(path: &Path) -> std::io::Result<Vec<u8>> {
    fs::read(path) // 15 GB read to answer "is this the file I saved?"
}

#[test]
fn whole_file_identity_costs_the_whole_file() {
    let dir = std::env::temp_dir().join(format!("b623c_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let p = dir.join("big.bin");
    fs::write(&p, vec![7_u8; 1 << 20]).unwrap();
    assert_eq!(identity_whole(&p).unwrap().len(), 1 << 20);
    let _ = fs::remove_dir_all(&dir);
}
"#.to_string(),
            fixed_code: r#"// FIXED: the identity folds SIZE + MTIME (sec+nsec) + a bounded
// uniform sample of content — N 4-KiB blocks spread end to end — into
// one digest, beside the program/build identity and every deciding
// option field. An unreadable sample folds to ZEROS, which still
// differs from real content: IO errors fail toward MISMATCH, never
// toward false identity. A mismatch refuses TYPED, naming what moved.
#![allow(dead_code)]

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

struct Pin {
    digest: u64,
}

impl Pin {
    fn file(path: &Path, samples: usize) -> std::io::Result<Pin> {
        let md = std::fs::metadata(path)?;
        let mut h: u64 = 0xcbf29ce484222325;
        let mut fold = |bytes: &[u8], h: &mut u64| {
            for b in bytes {
                *h = (*h ^ *b as u64).wrapping_mul(0x100000001b3);
            }
        };
        fold(&md.len().to_le_bytes(), &mut h);
        fold("mtime-leg", &mut h); // the real pin folds st_mtim sec+nsec
        let mut f = File::open(path)?;
        let size = md.len();
        for i in 0..samples {
            let len = 4096_usize.min(size as usize).max(1);
            let at = (size as u64 - len as u64) * i as u64 / (samples as u64 - 1).max(1);
            f.seek(SeekFrom::Start(at))?;
            let mut block = vec![0_u8; len];
            // an unreadable sample is one of zeros: fail toward mismatch
            let ok = f.read_exact(&mut block).is_ok();
            if !ok {
                block.iter_mut().for_each(|b| *b = 0);
            }
            fold(&block, &mut h);
        }
        Ok(Pin { digest: h })
    }
}

#[test]
fn a_changed_sample_changes_the_pin() {
    let dir = std::env::temp_dir().join(format!("b623d_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("model.bin");
    std::fs::write(&p, vec![1_u8; 1 << 20]).unwrap();
    let a = Pin::file(&p, 64).unwrap().digest;
    let mut bytes = std::fs::read(&p).unwrap();
    bytes[500_000] ^= 0xff;
    std::fs::write(&p, &bytes).unwrap();
    let b = Pin::file(&p, 64).unwrap().digest;
    assert_ne!(a, b);
    let _ = std::fs::remove_dir_all(&dir);
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY, NotBenchable-by-domain; bench_spec None. THE FRESH ATOM: the SAMPLED-cost identity — size + mtime + 64x4KiB uniform samples instead of a whole-artifact hash; 'to read all of a model's would take longer than the prompt that a file saves'. The pin rides the program SHA-256 + build + accelerator arch + every DECIDING option field (bench builds add the tuning env + a kernel-source hash) so the refusal names what moved, typed. DISCLOSED BLIND SPOT (analysis, not an in-source quote): the size+mtime+sample legs can false-identity after a touch that preserves the sampled layout — the source accepts this as the sampling-cost tradeoff; a consumer needing integrity per hit uses the stronger cousin, never this pin. ANTI-REGIME: shared or untrusted stores — the source's own security doc: 'The checksum finds damage. It is not a signature: a program that runs as you can write a file that passes.' There the consumer needs B483's verify-on-hit. KINSHIP, compose never merge: `cache-hit-verifies-payload-quarantine-never-read` (entries_08) = verify-on-hit every hit, stronger and costlier — this pin is the cheap middle; `artifact-load-replaces-whole-state` (entries_85) owns the replace law; `prefix-commit-priced-worthiness-typed-outcome` (entries_93) owns commit worthiness. SOURCE: 0xbyt4/permalloy @ 1f271380469ae04d461389d03a1b9ee9104951c8 (MIT), src/disk.zig:209-228 (the sampled file identity: 'The file at `path` by its length, when it was last written, and `samples` of its bytes from end to end' + samples = 64 + the zeros-on-unreadable note), src/model.zig:3046-3073 (program SHA + systemBuild + arch + option fields + bench env + kernel-source hash), src/disk.zig:124 (typed OtherServer refusal). Present upstream: decision content, never a PR. Batch 623 / Plan 616 / Research 620.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
