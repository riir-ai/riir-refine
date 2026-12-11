# Plan 470: forge window-pool batch (nominal Batch 491)

**Status:** LANDED 2026-12-11T21:5xZ — Batch 491 complete: 2 rules (entries_150) + 3 count-neutral faces (entries_83-R2 / entries_70-B345 / entries_79); rust_perf 599 → 601; fixtures b491_perf 9/9 standalone debug AND -O; all gates green; see the snapshot landing row
**Research:** 501_forge_v020_redistill.md (Landing row — the 5 window POOL rows, filed UNCLAIMED by Batch 489)
**Source:** github.com/0xtlt/forge — batch pin `e4b785bd` (tip 2026-12-11 20:55Z, dual MIT OR Apache-2.0) — see T0 drift disclosure below
**Lease closed:** zed-6f55f5d1@m3, 1797023421, was expires 2026-12-13T21:10:21Z — discharged by the Batch 491 landing (folded 2026-12-12 by the Batch 493 lane zed-111d3784@m3 in-passing after the holder thread overflowed; the plan-459 lint-class repair)

## Task

### T0 — clone + pin + drift (the young-repo law)

- [x] T0.1 Full clone `.raw/forge`; tip moved past Batch 489's pin `dd88c427` -> **`e4b785bd`** (25+ commits, ~10.5k insertions/96 files, the 12-06..11 window). Batch pin = `e4b785bd`. **Drift adjudication per row:** w1 scheduler.rs untouched since pin; w2/w3 store.rs delta is `private_size` doc + cfg only (hardlink-restore + gc sections untouched); w4 deps.rs grew +1300 lines in OTHER areas but the row's law is intact in place (`complete_index` :1609, `--write-out` per-transfer exit :1695, the keep-only-whole gate :1747 + the test battery :2108-2132); w5 bench/bench.py untouched. All quotes below re-verified at `e4b785bd`.

### T1 — dedup greps at landing HEAD (3+ variants per row, every hit read)

- [x] T1.1 w1 single-flight: `single.?flight|in.?flight|elected.?leader|coalesc` — the kache `singleflight-identical-work-per-content-key` owner expected; adjudicate the cross-process flock + typed-outcome wait + at-most-one re-election + acquire-before-slot axes (face vs compose).
- [x] T1.2 w2 hardlink-restore: `ctime|hard.?link|nlink|link\(2\)|same_file` — expect zero owners of the ctime-tolerance + serialized-claim axes.
- [x] T1.3 w3 gc eviction order: `evict|reconstruct|rebuild.?cost|final.?link` — expect entries_130/B461/B465 eviction-order owners on OTHER axes (protection/lease/running-request); the reconstructability key should be unowned.
- [x] T1.4 w4 completeness: `truncat|complet|cut.?off|newline|partial` — expect the B345 `untrusted-download-verify-then-atomic-install` owner; the no-digest structural-completeness detector is the face content.
- [x] T1.5 w5 bench jitter: `noise.?floor|cachegrind|instruction.?count|cpu.?time|mann.?whitney|wilcoxon` — expect entries_79 `wall-clock-ungated-shared-ci-noise-floor` + `instruction-count-cache-blindness` owners; the three-layer remedy is the face content.

### T2 — authoring (expected shape: 2 rules + 3 faces; re-grade after T1)

- [x] T2.1 rust_perf R1 (w2 -> io): `hardlink-share-claim-serialized-and-ctime-tolerant` — (a) the first-claim transition (touch mtime + chmod 0444 + hard_link) is serialized under an exclusive flock on the blob fd, re-checking dev/ino after open (a concurrent gc may unlink between open and lock), bounded wait with copy fallback on timeout or LOCK-unsupported filesystems; (b) peer link/unlink on the shared inode legitimately advances st_ctime, so an integrity re-check of read-only hardlinks compares dev/ino/len/uid/gid/mtime/mode and IGNORES ctime (general: never read a metadata field peers are licensed to mutate into a freshness verdict).
- [x] T2.2 rust_perf R2 (w3 -> caching): `gc-evicts-reconstructable-first-by-reconstruction-availability` — a size-bounded GC over artifacts that differ in how they can be re-derived evicts first what remains derivable from what stays stored (final links relinkable from the retained libraries), each class in LRU within itself; recency alone never orders a store whose entries differ in reconstruction availability; shared blobs/records leave with the last referencing unit (refcount).
  (F1/F2/F3 all confirmed FACE-grade at T1 — the owners held, the extension axes carried as face text.)
- [x] T2.3 rust_perf F1 (w1) -> the singleflight owner (grep-confirmed: entries_83-R2): cross-process flock-based leader/waiter with pid+state metadata, typed terminal outcome the waiter ACTS on (restore on Shared, immediate compile on Unshareable/Failed), at-most-one leader re-election after LeaderCrashed, stopped-leader (^Z) grace detection, acquire BEFORE the scheduler slot so waiters hold no CPU/memory slot, graceful degrade on unsupported FS.
  (F2 landed on rust_perf entries_70, not sec — the B345 rule lives in the rust_perf corpus, Batch 345.)
- [x] T2.4 sec F2 (w4) -> `untrusted-download-verify-then-atomic-install`: the no-digest truncation detector (newline-terminated + every line a parsable entry — structural self-evidence where the content carries no digest) + per-transfer exit-code attribution via `--write-out` (a failed transfer known by its output file); failed refreshes named on stderr, cached index kept.
- [x] T2.5 rust_perf F3 (w5) -> entries_79 (both rules): the three-layer shared-runner remedy — child CPU time via wait4/RUSAGE_CHILDREN deltas as the steal-immune primary, deterministic Cachegrind Ir for core suites, and the three-conjunct statistical gate (relative median > pct AND Mann-Whitney U / paired Wilcoxon-on-log-ratios significance with the small-n strict-separation fallback AND absolute median >= dual noise floor — the floor shrinks only when significance is established).

### T3 — fixtures (standalone-compiled AND executed BEFORE entry, debug AND -O, four-arm discipline)

- [x] T3.1 b491_perf fixture: R1's arms (peer-link ctime mutation must not false-InvalidData; concurrent claim serialized — no writable-blob link, no double-touch; bounded-lock timeout falls back to copy; gc-unlink between open and lock re-checked) + R2's arms (final link evicted before its libraries at equal LRU position; program re-derivable after its final link is evicted; LRU within class; refcount frees the last-referenced blob).
- [x] T3.2 F1/F2/F3 faces are count-neutral notes on their owners (no fixtures of their own unless a detector arms).

### T4 — gates

- [x] T4.1 Fixture standalone `rustc --edition 2021 --test` debug AND -O, zero warnings.
- [x] T4.2 rust_perf lib + clippy -D (default, no-default; all-features errors disclosed per the B481 class if pre-existing).
- [x] T4.3 pins_manifest --write (one landing, sequential with the in-flight plan-469 lane on this box — rebase onto its landing if it lands first; the counts re-read at merged HEAD).
- [x] T4.4 Count web one-landing (AGENTS + README + .docs/11_domains/rust_perf.md + health_views + the corpus chain) + retrieval floors HELD re-check; score-bench/freeze/release-binary NOT owed if the delta is suggestion-only (re-check at landing if a benchable rule survives).
- [x] T4.5 Snapshot + Research 501 landing-row addendum (the pool rows' disposition); `.raw/forge` + `/tmp/plan470-refine` removed at the recording; worktree pruned.

## Coordination note

Plan 469 (Tsuki, Batch 490) is IN FLIGHT on this box in the main clone — this batch runs in an isolated worktree at origin/develop, disjoint rules (Tsuki: RLVR source; this: forge window pool), sequential landings. Its uncommitted pins_manifest.json write is ITS WIP — never stashed, never committed from this lane.
