# Research 462 — dwisiswant0/git-coworktree CoW-worktree distill verdict

**Status:** DISTILLED — pending owner decision (verdict YES B corpus; batch staged as nominal Batch 435 / Plan 430; this note + the queue line + the plan land in one commit).

## Source

- URL: <https://github.com/dwisiswant0/git-coworktree> — "`git worktree`, but copy-on-write on APFS, btrfs and XFS." Full clone `riir-refine/.raw/git-coworktree`, **PIN `0e6c0234ad7cb14b69d1f35e4ed1c0a6a2a0b771`** (tip 2026-11-30T06:37:12+07:00, tag `v0.1.0`; 21 commits, `init 1` 2026-11-27 — the repo is THREE DAYS old; 15 of the 21 commits carry batched timestamps). License Apache-2.0 (Dwi Siswanto). 45 stars. Language: Go (~10.3k lines incl. tests; ~6.5k non-test) — the transcription law applies: the SOURCE language routes nothing, fixtures are ORIGINAL Rust.
- A FULL clone (not `--depth 1`) was taken because the history is 21 commits and the P113 upstream-state check needs `git log -S`; every probe returned PRESENT (below).
- Read method: two disjoint reader lanes covered all 111 files (Lane A: `internal/reflink/*`, `seed*.go` minus `seed_index.go`, `verify.go`, `source.go`, `git*.go`, `worktrees.go`, `main*.go` + their tests; Lane B: `index.go`, `index_check.go`, `seed_index.go`, `include.go`, `signals.go`, `add.go`, `contrib/`, `docs/`, README + their tests); the coordinator independently verified ~60 load-bearing anchors byte-exact with `sed -n`/`grep -n` (the Research-057 rule). No TODO/FIXME/XXX/HACK anywhere in `*.go` at the pin.
- Completeness: green CI judged by PARITY, not exit code (`docs/CONTRIBUTING.md:80` "run each scenario through native `git worktree add` and through `git coworktree add` on identical repositories, and require the same result"); every mechanism is their own landed decision — the outbound-PR lane is EMPTY by construction.

## Verdict

**YES, B corpus — route `rust_perf` (io + measurement-honesty), with one FACE into `sec`. NOT `kernel_opt`** (no GPU anywhere — the tempting wrong domain is none here; the real routing trap is calling this a "git tool" source with no Rust shape: the decision content is filesystem/verification/measurement law that transcribes directly).

**The grade rests on DECISION CONTENT** (R1, R3, R4, R6 at B+; B-grade NotBenchable precedents exist, e.g. entries_16), **not on R2's benchability.** The only clonefile/FICLONE/reflink owner in either corpus is `restore-via-cow-clone-not-copy` (rust_perf entries_83, kache B368): greps `clonefile` 5 / `FICLONE` 4 / `reflink` 3 / `CoW clone` 2 hits — ALL inside that one rule. This source DEEPENS a one-rule family; it seeds no famous-lib family. Follow-up pool: gitoxide (Rust git implementation), the `rustix`/`reflink` crate clonefile surfaces, git's own `builtin/worktree.c` (the parity oracle this tool is built against).

**Verdict protocol:** delegated-owner Claude verdict (claude_code session `8af278ce-13d8-471d-9f6a-fd0dcfd7466b`) — round 1 REVISE (three real catches: a dedup miss on R10, a conflict on R7 under-called, a false premise in the GOAT section), round 2 AGREE, closed round 3 with two refinements adopted. Every round-1 correction was verified by the coordinator at its anchor BEFORE the revision was written (the Research-057 rule applied to the reviewer too). Both grades' reasoning is preserved below.

## Lane intel — LEAGUE: NONE. TOOL-LANE: MAPPED HIGH (measured on this box).

**League (the mandatory axis):** `grep -i 'worktree|reflink|clonefile|copy-on-write'` over `../riir-ai/.docs/09_performance/perf_rematch_league.md` hits only the word "worktree" in bout-provenance prose (pinned-worktree tuples); over `../riir-ai/.issues/` = 0 relevant files; no source-shelf row. A git/filesystem tool has no inference surface — nothing to map.

**Tool-lane (the atlas/deslop-please convention — named-not-filed; the adopting lane decides):** the source addresses a class the workspace has ALREADY paid for. Facts measured this session:

- `git-coworktree` was **NOT installed** on this box, and a grep for `coworktree` over every sibling's `.agents/`, `AGENTS.md`, `scripts/`, `.docs/`, `~/.agents` and `seal-sprints/TASKS.md` returned **zero hits**. First contact.
- The workspace holds **55 worktrees across 16 repos** (`git worktree list` census): seal-remake 13, seal-game-editor 9, seal-render 7, riir-ai 5, seal-std 5, katgpt-rs 2, riir-neuron-db 2, riir-game-sdk 2; tracked files 181 (seal-render) to 5,787 (riir-ai) per repo. The Cleanup-at-completion law exists because "one `target/gate` profile can hold 200G+" — worktree sprawl is the named incident class.
- **Disk, measured via `df` (the README's own method):** binary built from the pin in `/tmp`, run on a scratch local clone of seal-game-editor @ `e301ab1e0` (2,180 files, 109 MiB checkout), box = APFS, git 2.51.0, macOS 27.2.1:

  | worktree | files | `git status` | `du` | **freed on removal (`df`)** |
  |---|---|---|---|---|
  | `git worktree add` | 2180 | clean | 113,760 KiB | **113 MiB** |
  | `git coworktree add` | 2180 | clean | 113,760 KiB | **≈0 MiB** (a −6 MiB reading is `df` noise) |

  The clone worktree is file- and status-identical to native; `du` reports it as a full copy (which is exactly R5). The README's 93–98% same-commit claim reproduces on a WORKSPACE repo.
- **Timing is WITHHELD — load-invalidated.** Box load was 104.77 / 66.29 / 36.95 during the run; the house box-state law forbids quoting a latency from a BUSY box. The README's own tables (M5 Pro: 0.64–0.84× at the source's commit, **1.21× SLOWER** on rust `HEAD~200` on APFS; XFS: **1.15–1.4× slower** on next.js/rust, no directory clone exists on Linux — `README.md:151`) are provenance, never bars. A quiet-window timing cell is owed by whoever adopts.
- **Named adoption sites:** the seal-game-editor `git-workflow` skill (`git worktree add ../<slug> -b … develop`), riir-ai `scripts/gate_mirror.py` (`create` worktrees the repos under test), riir-train `test_gate_parallel.sh` (APFS-CoW warm-base clones — already CoW, the target-dir half), and the `leftover-sweep` skill's worktree teardown. Savings shrink as the new worktree's commit diverges from the source's (`README.md:139` whole-directory clones held 99.8% of cloned files at the source's commit, 24% at `HEAD~200`) — the regime is SAME-commit or near-same-commit worktrees, which is exactly the ticket-branch shape.
- **HARDENING NOTE, not a selling point (verdict round 1):** `.worktreeinclude` would place `.env` into every worktree. `riir-train/.env` holds `HF_TOKEN`; `seal-remake/.env` holds the Cloudflare tokens; the house convention reads ONE secret file from one path (`set -a; . ../riir-refine/.env; set +a`) and never copies it. An adopter must either keep that convention or list `.env` only with a rotation story — N worktree copies of a secret is N more places it leaks from.
- Linux runtime behaviour was NOT executed (the Linux tests are env-gated on reflink mounts: `COWORKTREE_TEST_REFLINK_DIRS`); the 4090 is Windows, so no fleet box exercises the XFS/btrfs arm today.

## What the source actually does (the one paragraph)

`add` lets git create the worktree WITHOUT checkout, locked `initializing` so `git worktree prune` leaves the half-built tree alone (`add.go:306` "so that \"git worktree prune\" leaves a half-built worktree alone."), then clones every tracked file that is unmodified in the source worktree into the new one — on APFS a whole DIRECTORY in one `clonefileat` call when everything in it qualifies, else per file; on Linux per file via `FICLONE` — hashes each clone in parallel and records the matching ones in the index git wrote with `read-tree`, then runs `git reset --hard` to write whatever is missing. `.worktreeinclude` places ignored files (`.env`, `node_modules/`) into the new worktree before the `post-checkout` hook. Every other subcommand is `git worktree` itself.

## Ranked candidates

Grades are candidate grades BEFORE coordinator falsification; the yield estimate below is what is expected to land. Every fix-shaped row carries its upstream-state proof (all PRESENT — their own landed decisions).

| # | pattern | source (pin) | grade | UPSTREAM |
|---|---|---|---|---|
| R1 | `clone-eligible-only-when-checkout-writes-identical-bytes` — a clone is taken ONLY if a checkout would write exactly its bytes and metadata (git rewrites files under `filter`/`ident`/`working-tree-encoding`/crlf; writes symlinks, submodules, skip-worktree; mode/xattr/BSD-flag mismatches), AND because the APFS primitive COPIES metadata the clone is RE-CHECKED after it is made (a source edited between check and clone is unlinked and left to git) | `seed.go:26` "A clone is kept only if it provably holds the bytes a checkout would write:" · `seed.go:23` "everything here fails closed: any error stops" · `reflink_darwin.go:27` "would create. Chmod'ing afterwards would leave a window with the wrong mode." · `seed_files.go:319-335` keepClone | **B+ LEAD** io | present `836989b` |
| R2 | `clone-directory-whole-when-every-entry-qualifies` — purity (real dir, exact mode, no setuid/setgid/sticky, no BSD flags, no xattr beyond `com.apple.provenance`, non-empty, every entry eligible) propagates UPWARD; "tops" = pure dirs whose parent is not; one syscall per top | `seed_dirs.go:293-297` matchesDir · `:304-323` combine · `reflink_linux.go:105-111` no directory clone on Linux · `README.md:151` | **B+** io (model-FS bench; see GOAT) | present `4352c63` |
| R3 | `first-failure-probe-classifies-filesystem-vs-file` — an "unsupported" error on the FIRST clone means the filesystem cannot clone at all (stop silently); the same error after one success is one item's problem (skip the item); a directory-pass failure must not be read as the probe | `seed_files.go:116-117` "\"unsupported\" error means the file system can't clone at all; afterwards / it's one file's problem, such as a btrfs file with NOCOW set." · `seed_dirs.go:551-553` | **B+** io | present `836989b` |
| R4 | `owning-program-parser-verifies-byte-format-patch` — after a byte-level patch of a format another program OWNS, re-read the bytes AND have the owning program dump it and compare against INTENT (what was meant to be written), never against the patched in-memory copy; on either failure re-derive from the source of truth, never repair | `index_check.go:15-16` "Git's parser shares no code with parseIndex and setStat, so it catches a mistake that readBack can't" · `:23` "from the patched index in memory" · `seed_index.go:37` "can't be trusted, and the caller reads it from the tree again." · corruption matrix `seed_index_internal_test.go:600-639` | **B+** io | present `3fe9a03` |
| R5 | `cow-clone-disk-usage-reads-filesystem-free-delta` — `du` counts a clone as a full copy; the disk cost of a clone population is the filesystem's FREE-SPACE delta | `README.md:127` "`du` counts a clone as a full copy, so it can't measure this." | **B** measurement-honesty | present `318db4e` |
| R6 | `on-disk-layout-check-proves-the-clone-happened` — a suite for an optimisation must assert the optimisation happened ON DISK or it passes with the feature silently off (a native and a cloned worktree look the same); an unobservable case (inline extents) is a NOTE; "nothing was checkable" under a positive claim is a FAILURE; the judge reads the flags COLUMN only (header/footer repeat the word) | `blocks_test.go:15-16` "a suite would pass with seeding silently / off, because a worktree that git wrote and one that was cloned look the same." · `:106` "every file named for sharing is inline (%q), so nothing was checked; name a larger one" · `filefrag_test.go:24-26` · `blocks_darwin_test.go:45-47` F_LOG2PHYS_EXT | **B+** measurement-honesty | present `836989b` |
| R7 | `stable-temp-name-safe-only-when-identity-derived-and-swept-before-decide` — publish under a temp name, rename into place; a STABLE temp name (so a later run finds what an earlier one left) is safe only when the name derives from the entry's identity (never the clock) AND the leftover is swept before every decision, skipped entries included; it is DELETED, never reused — this AGREES with entries_56's never-reuse law, the two differ only in naming | `include.go:34-35` "A run that dies part-way leaves the temporary entry and never a partial one under the real name." · `:456-458` "the same entry gets the same name, so that a later run finds what an earlier one left." · `:459-462` sha256(name) · `:339-341` "A skipped entry has a leftover too" · `rename.go:22-24` | **B− CONDITIONAL** io | present `de958f0` |
| R8 | `xattr-skipped-per-attribute-never-the-entry` + the AppleDouble law — a destination that refuses ONE attribute (EPERM/E2BIG/ERANGE/ENOSPC/EDQUOT) skips that attribute and keeps the entry; only ENOTSUP disables attributes for the tree; copy xattrs only where the volume stores them natively (apfs/hfs) — else macOS writes `._*` files "git sees as untracked" | `xattr.go:66`, `:76` "A full volume is no limit of the attribute, but only the attribute is skipped" · `xattr_darwin.go:18`, `:29-31` | **B−** io | present `de958f0` |
| R9 | `wrapper-passes-through-on-any-parse-doubt` — a drop-in wrapper delegates to the wrapped tool on ANYTHING it would parse differently: unknown options, ABBREVIATIONS (`--det`), single-dash args containing `=` or `test.` — never guess the grammar. Polarity split: an abbreviated *id* is REFUSED (atlas, `sec/fixtures/b389_fixtures.rs:406` "an abbreviated id refuses too"); an abbreviated *option* is PASSED THROUGH — the wrapper does not own the grammar | `add.go:28-29` "Anything pflag cannot parse, and every form it would read differently from git, is left to \"git worktree add\" itself" · `:196` misparsed · `:25-26` NUL sentinels | **B−** dispatch | present `30af3ef` |

### FACES (count-neutral, compose never merge — on their OWNERS)

- **R10 → FACE on sec `sqlite-store-path-nofollow-parent-resolve`** (`sec/corpus.rs:3726`) — the strict whole-path form of its resolve-the-parent-only law: `openat2(RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS)` probed ONCE per opener on the root (`seed_files_linux.go:35-36`), macOS `O_NOFOLLOW_ANY` (`seed_dirs.go:41,74`, `seed_files_darwin.go:8`), falling back to `os.Root` on ENOSYS/EPERM. Surviving narrow clause beside `nonblocking-open-for-head-probes` (entries_06, the READ side against kernel notification files): O_NONBLOCK **at open** so a FIFO swapped into the name cannot park the open (`seed_files.go:294`, `verify.go:233`), then `fstat` + require regular; `stat-once-per-path-consumers-share-the-result` (entries_103, `shred.rs:691` "A FIFO") is the classify-and-share neighbour.
- custody-by-creator-exit-status (`add.go:375-378` "git's exit status says whether it made the worktree: 0 means it did … so add removes nothing") + the SECOND signal forwarded to the child (first = own cleanup, `signals.go:45` "A signal after the second is dropped.") → `fanout-first-error-leaves-siblings-running`.
- errno capability tables per platform, invalid names rejected BEFORE the syscall so EINVAL is not misread as "unsupported" (`reflink.go:68`, `reflink_darwin.go:106-110`, `reflink_linux.go:141-147`; `reflink_test.go:106-129` pins EEXIST/ENOENT/EACCES/ENOSPC never read as unsupported) → `restore-via-cow-clone-not-copy`.
- mtime re-stamped from a POST-clone stat of the source, atime omitted (`reflink_linux.go:26` "FICLONE alone stamps the new file with the current time", `:82` "newer than its data, never older.") → the kache rule's mtime clause.
- lock-before-read then rename (`seed_index.go:121-122`, `:134` "A lock that exists is another process's, and is left alone.") → `exclusive-mkdir-temp-resource-reservation`.
- close-error-is-write-error then unlink-own-creation (`reflink_linux.go:57`, `:68` "This call made the file: O_EXCL created it above") → the degrade family.
- case-fold abstain under `core.ignoreCase` (`seed.go:531`, disclosed gap: Unicode-normalisation pairs not caught) → annotation.

### DROPS (the gate working)

Tuned constants (`seedWorkers` 4, `maxVerifyWorkers` 8, `verifyChunk` 128) — ambient. `dirCursor` prefix-resume; `withFD` SyscallConn — Go-runtime-specific. `splitNUL`/`parseWorktrees`/`dropEnv` — plumbing. Go's signal mangling (`signals.go:142` "Go's runtime dumps stacks on SIGQUIT and ignores a SIGPIPE raised this way") — runtime-specific. Required-vs-optional extension by signature case (`index.go:57-58`) — a git-specific encoding, not a Rust fix-space. The `contrib/claude-code` adapter — POSIX sh, never Rust; its custody rules (never `--force`, delete only `worktree-*` branches with `-d`) are recorded as tool-lane intel only.

## Dedup-grep evidence (one line per candidate, both vocabularies, at landing HEAD)

- R1 — `clonefile|FICLONE|reflink|CoW clone`: hits ONLY in entries_83 (the ladder owner). Eligibility contract + metadata-copying re-check: `eligib|would write|provable|metadata.*copi`: zero owners. kache's rule carries an nlink TOCTOU guard for HARDLINKS only.
- R2 — `whole.dir|directory.clone|purity|pure dir|tops`: zero. The hierarchy axis is unowned.
- R3 — `first.(failure|error).*(probe|clone)|unsupported.*first|one.file.s problem`: zero. entries_83 says the attempt IS the probe; the POSITION law (first vs later) and the directory-pass law are unowned.
- R4 — `independent (reader|parser|implementation)|shares no code|two implementations`: 7 hits, all read — `write-verify-readback-before-publish` (entries_05) = independent HANDLE re-read of payloads; `fallthrough-toggle-oracle` (entries_10) = for NUMERICS flip the SAME entry point, never a hand-written second implementation; `persistent-cache-teardown-needs-second-witness` (entries_39:845) = a second sighting over TIME before a destructive teardown (verdict round 2). None owns "the program that owns the format has the authoritative parser" (reviewer's five-phrasing grep: zero).
- R5 — `df |du |disk free|free space|statfs|statvfs`: hits are substring noise (`0xDF`, `loadu`). Zero owners.
- R6 — `vacuous|silently|absent.work`: the measurement-honesty family is crowded (50+ files) — hence the NARROW name. `vacuous-digest-equals-its-seed-refuse-loud` (entries_108) owns DIGESTS; `extents|FIEMAP|filefrag|blocks` as a CHECK: zero (the sole hit is entries_83's Windows API name).
- R7 — `temp(or ary)? name`: entries_56 `exclusive-mkdir-temp-resource-reservation` — "a previous process's leftover is skipped, never reused" (`entries_56.rs:20`), its test `:360` pins the clock-derived leftover REUSED as the bug. git-coworktree's name is `sha256(entry name)` — identity, not the clock — and `clearLeftover` runs before every decide (skipped entries included): the leftover is DELETED. Agrees with entries_56; differs only in naming. Reverts to entries_56 when the name is not identity-derived or the sweep is skipped.
- R8 — `xattr|extended attribute|AppleDouble|\._`: zero owners.
- R9 — `abbreviat|option grammar|unknown option`: `sec/fixtures/b389_fixtures.rs:406` only — opposite polarity (abbreviated *id* refused), named in-rule.
- R10 — `O_NOFOLLOW|NOFOLLOW|openat2|RESOLVE_BENEATH`: `entries_102.rs:32` (a comment: "NOFOLLOW → ZERO") and sec `sqlite-store-path-nofollow-parent-resolve` (`sec/corpus.rs:3726`) — the OWNER of the symlinked-parent-defeats-last-component-flag axis. Folded to a face (verdict round 1).

## GOAT candidate

**R2, by the MODEL-FILESYSTEM route** (the entries_83 precedent: `entries_83.rs:91` "the model-FS counts pages touched" is how the only clonefile rule earned BENCHABLE — so the validator DOES host a filesystem model). The cell: one directory-clone op replacing N+1 per-file metadata operations, the model pricing each. G1 = the exact-count fixture (the entries_103 precedent, `entries_103.rs:123` "8 -> 3 metadata calls") asserting the file SET is identical and clone-op count N+1 → tops. Magnitude = syscall/op count, deterministic.

**Round-1 correction preserved:** the first draft said "the validator hosts none ⇒ APFS-only, this box class only" — FALSE (entries_83 benches on a model FS), and it conflated two routes (a model-FS cost vs an exact count fixture). **Pre-registered demotion:** if the model cell cannot express directory-clone granularity honestly, R2 lands NotBenchable + exact count fixture and is RE-GRADED to B (verdict round 2) — grade struck in the landing commit, never left as a stale B+.

Every OTHER candidate fails criterion 1 by MODEL, not by domain weakness (syscall counts, filesystem semantics, crash windows), and lands suggestion-only NotBenchable — the Batch-136 annotation class, never a demotion.

## Yield

**~3 rules + 5–7 faces AFTER ~50% falsification.** The nine ranked rows are CANDIDATES, not committed rules: R1/R3/R4 near-certain; R2 bench-or-content at its cell; R5/R6 likely; R7 conditional (may dissolve to a face of entries_56); R8/R9 may thin to faces.

## Honest caveats

- The repo is THREE DAYS OLD and fast-moving (15 of 21 commits share batched timestamps) — re-clone + re-pin at Plan 430 T0; every quote re-verified at the pin THEN.
- Every README number is the author's self-report on an M5 Pro / an EPYC CI runner: provenance, never bars. The one cell measured here is DISK (df), on a BUSY box — timing withheld.
- Linux runtime NOT executed; the XFS/btrfs arm (per-file only, measured slower than native) is read, not run. No fleet box runs Linux with reflink today (the 4090 is Windows).
- Go source ⇒ every fixture is ORIGINAL Rust; no source paste.
- Outbound-PR lane EMPTY by construction (every mechanism their own landed decision).
- Unread residue: none in-tree at this pin (all 111 files read by the lanes); the contributing adapter's shell bodies were read for custody rules only, not mined.

## Queue slot

Nominal Batch 435 / Plan 430 — staged plan-first; the authoring lane claims it. Sits behind the already-staged Plans 424–429.
