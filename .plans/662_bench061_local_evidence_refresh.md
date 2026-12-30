# Plan 662 — Bench 061 local-half refresh: the workspace fired histogram at the current toolchain

**Status:** CLOSED 2026-12-30 ICT — all phases landed. P1 R4b landing-rule PASS (six-repo dataset `662_t01` BLAKE3 `a91f32d8…`, COMMITTED 4796e50d); P2 drift recorded (126 lints / 34 fresh / 8 dropped); P3 dual-evidence 18 (wave-5 ZERO flips at the lint level); P4 uncovered-dual stays 0 = the honest finding (all 18 corpus-covered), head order unchanged, pack-19 verdicts survive; P5 bench 061 §Local-refresh block (0328b8ee+c1fc5612) + snapshot row (4d6bc9f5) + corpus counts unchanged (zero corpus delta confirmed). Claim `1798588087` closed same lease. Session glm-5.3-flash@amo.
**Lease closed:** glm-5.3-flash@amo, 1798588087, was expires 2026-12-31T23:59:00Z — the plan CLOSED same lease (R4b landing-rule PASS, closure a50a8768).

The screening lane's own record names the remaining evidence lane: the
[wave-5 row](../.distill/001_mining_queue_snapshot.md) (2026-12-30) closes
with "ZERO dual-evidence rows still (the Bench-061 local half is a separate
lane)". Bench 061's local half — the 6-repo in-context clippy capture
(T0.1: katgpt-rs, riir-ai, riir-train, riir-chain, riir-neuron-db,
riir-dapps at their recorded HEADs; `--workspace --all-targets -W
clippy::all -W clippy::pedantic -W clippy::nursery`, primary-span
attribution, hard-error files excluded wholesale) — was captured 2026-08-30
at cargo 1.97 and is STALE-FLAGGED by the same law that flagged Bench 094
("counts RANK, they do not measure today"). The default-eco half refreshed
2026-12-30 (wave 5, plan 661, t05 at the pinned 0.1.99 driver `b940084d7e`);
this plan refreshes the LOCAL half at the same driver so the coverage join
can produce DUAL-EVIDENCE rows for the first time (both sources agree a lint
fires in the wild AND in our own workspace = the strongest intake ordering
signal the re-rank has).

Zero GPU. Plain `cargo clippy` over the six workspace repos — hours of CPU,
zero wall-clock sensitivity (a census) → bmo `--shared`, never a timing bar,
never on a busy rig. amo keeps adjudication only.

- [x] P0 — pre-flight: `cargo clippy --version` reads the pinned 0.1.99
  `b940084d7e` ON BMO IN THE PIN DIR (run the gate from `~/git/riir-refine`,
  never from `~` — the 2026-12-30 first attempt read bmo's DEFAULT toolchain
  1.98.1 → clippy 0.1.98 and tripped the gate exit 3, job
  `01a2c435-955f`; the pin-dir resolution is 1.99.0 → 0.1.99 ✓, retry job
  `01a2c436-bee8`); the six repos ff'd to origin/develop and their HEADs
  recorded per repo (the capture binds per-repo HEAD like T0.1 did); the
  original instrument re-read (`examples/t01_real_repo_label.rs` — reuse
  VERBATIM, never a second capture script; the plan-494 corpus-expansion
  lane consumed this dataset shape).

  R2 corrections from the 01a2c436 retry log (2026-12-30): the ≥300
  finding-bearing bar is a PER-INVOCATION dataset bar — the first script
  ran one repo per invocation, so each panicked below the bar (chain 239,
  neuron-db 260, dapps 136), wrote NOTHING (spans/manifest are written
  after the bar check), and the runner's exit 0 was the epilogue `ls`, not
  the capture. The scans run `cargo clippy` with cwd = the scanned repo, so
  each repo's own pin governs — all six pin 1.99.0 at origin/develop
  (verified 2026-12-30), and R2 pins `T01_TOOLCHAIN=1.99.0` explicitly
  anyway. R2 binds HEADs via detached worktrees at origin/develop (bmo's
  katgpt-rs/riir-ai/riir-train carry sibling dirt; in-place ff unavailable),
  self-removed in the job epilogue.
- [x] P1 — the capture on bmo: the six repos, one at a time, `--shared`,
  resume-safe partial JSONL per repo (crash = re-run the one repo), est 4h;
  the T0.1 exclusions carried (hard-error files excluded wholesale,
  primary-span attribution unchanged).

  R2 job (`c662_capture_r2.sh`): ONE invocation, `T01_REPOS` = the six
  worktrees in plan order, `T01_OUT_DIR` = `.benchmarks/data/662_t01`,
  instrument commit pinned (68d933d3). The instrument is all-or-nothing
  (write follows the full loop + bar check) — per-repo partial JSONL is
  unimplementable verbatim, so a crash = re-run the capture (~5h,
  worktree-bound → deterministic re-runs).

  R2 outcome (job 01a2c441, rc=0): dataset truncated to katgpt-rs — the
  instrument's early-break (`labeled_count >= T01_TARGET_LABELED`, default
  330) fired after repo 1 because the corpus vocabulary GREW since the
  August capture (049_t01 manifest: 2128 rows, labeled 20, all six repos
  walked; R2: katgpt-rs alone = 1518 labeled). R2 dataset preserved at
  `662_t01_r2_trunc_katgptrs_only/`. R3 = same job with
  `T01_TARGET_LABELED=100000` (documented env knob, instrument untouched)
  so the loop walks all six; the ≥300 assert still binds. P2 drift axis:
  use the FIRED histogram (vocabulary-stable) for vs-August deltas —
  labeled counts moved with the vocabulary, not lint frequency; disclose
  both.

  R3 incident + verdict (2026-12-30): all six walked, but FOUR repos
  returned `exit_ok=false` / 0 events (ai, train, neuron-db, dapps) — the
  worktree mirror root lacked the cargo graphs' sibling closure. Reproduced
  on bmo: a fresh neuron-db worktree fails `cargo metadata` naming
  `../riir-auth` (workspace member neuron-db-cli). The closure is 13 repos
  (the six + riir-auth, riir-grams, riir-infer, riir-kat, riir-ledger,
  riir-llm, riir-shader; the second-order walk adds nothing). Delegated
  verdict session `1d3cc45e` REVISE r1, adopted as written (the reviewer
  waived further rounds on adoption). R4 = the fleet mirror pattern
  (gate_mirror.py's design) — six detached worktrees at origin/develop +
  seven SYMLINKS to the live clones (links removed `rm <link>`, never -r,
  before any recursive delete); lock-copy into scanned worktrees whose
  Cargo.lock is untracked (ndb + dapps measured) with a digest recorded
  before/after (cargo may rewrite it); sibling provenance rows (HEAD,
  dirty, behind) for the seven; PREFLIGHT = full `cargo metadata` (not
  --no-deps) per scanned repo at 1.99.0, stderr kept, abort on failure;
  LANDING RULE — pass = exit_ok ∧ events>0; invalid = (¬exit_ok ∧
  error_files=0) ∨ events=0 → exit 4; hold = ¬exit_ok ∧ error_files>0 →
  exit 5, stop for a verdict naming the errors + the unlinted crate count;
  the wrapper re-runs each failed repo's exact clippy command with stderr
  logged before teardown, and exits nonzero when the landing rule fails.
  Comparability correction (c): WITHDRAWN as written — fresh worktrees have
  cold targets and bmo has no shared CARGO_TARGET_DIR / sccache, yet R2/R3
  scan wall-clock (~45-80s for a big workspace) is inconsistent with a cold
  compile; the reuse mechanism is UNVERIFIED, R4's total wall-clock makes
  the class measurable, and the replay claim is not relied on. P1 lands
  only when all six repos meet the pass arm.

  Round 2 (same session, REVISE): three required edits adopted — the
  stderr re-run keeps BOTH streams (with --message-format=json the rustc
  errors ride stdout: `| grep '"level":"error"'` → 662_r4_diag/
  clippy_errors_<r>.jsonl, stderr → clippy_stderr_<r>.log, both OUTSIDE
  the mirror so teardown cannot delete them); the landing verdict is
  decided ONCE after the loop (INVALID if any fail, else HOLD if any hold,
  else PASS — a later HOLD can no longer overwrite an INVALID); plus the
  non-blocking set — re-run scope narrowed to exactly the failed/held
  repos (wrapper emits the failing names), a REPO-SET-MISMATCH arm
  asserting source_repos == the six names, the seven siblings FETCHED
  before their behind-count is measured, per-worktree
  `git status --porcelain Cargo.lock` after the capture (tracked-lock
  rewrites caught), and per-attempt preserve names
  (662_t01_prev_<UTC-timestamp>) so repeat attempts never nest. Reviewer
  waived a further round once these are in; queued on that basis.
  R1/R2/R3 partial datasets preserved under 662_t01_* / 662_t01_prev_*.

  R4b LANDED (job 01a2c454-fea8, exit 0 = landing-rule PASS): all six
  repos exit_ok ∧ events>0 — katgpt-rs 50730, riir-ai 53008, riir-train
  18087, riir-chain 3936, riir-neuron-db 3791, riir-dapps 1655 events;
  dataset 662_t01/ = 7339 rows / 3485 labeled / BLAKE3
  a91f32d822724573f3e082391c7162c1bb890a5490f9c2420cf9adfc15995c21;
  preflight rc=0 ×6 (the 13-repo mirror closure resolves). Disclosure
  rows: riir-ai's TRACKED Cargo.lock was rewritten in its worktree
  (resolution drift vs origin/develop's committed lock; worktree torn
  down, live tree untouched); copied locks (ndb, dapps) digest-identical
  before/after. R4 first attempt failed exit 3 on a script bug (the DIAG
  dir was never mkdir'd — the preflight redirect aborted before cargo
  ran); fixed in one line, re-queued as R4b. Capture wall=253s for all
  six — cold-compile-inconsistent, reuse mechanism still unverified
  (measured, not relied on).
- [x] P2 — the local fired histogram at 0.1.99: per-repo + merged tables,
  BLAKE3 dataset pin, side-by-side vs the 2026-08-30 capture (drift rows:
  new heads, dropped heads, moved counts — the same drift discipline wave 5
  used; toolchain-attributed deltas disclosed, never patched).
- [x] P3 — the DUAL-EVIDENCE join: inner-join the local histogram against
  `094_t05`'s default-eco histogram; count the dual-evidence rows (the wave-5
  row's ZERO should flip > 0 — if it stays 0, that is the honest finding and
  the re-rank's intake signal stays default-eco-ranked).
- [x] P4 — coverage-report re-read at the joined evidence: the
  evidence-carrying uncovered default-firing head set re-ranked
  (dual-evidence rows first); the top-20 standing pack-19 adjudications
  re-checked against the new ordering (survive unchanged in direction =
  recorded; a flipped head = a NEW screen candidate, never an auto-unrefuse).
- [x] P5 — bench doc §Local-refresh block (or a new bench doc if 061's
  identity is wrong for this — decide at write time by what the record
  cites), plan close, snapshot row, corpus counts unchanged (zero corpus
  delta expected — this is an evidence lane; a corpus change would need its
  own batch plan per Protocol A).

  P2 results (2026-12-30): merged fired histogram 126 distinct lints
  (August: 100); 34 fresh, 8 dropped. Per-repo fired-span counts new/old:
  katgpt-rs 6398/2832, riir-ai 5672/285, riir-train 1571/691, riir-chain
  437/302, riir-neuron-db 436/169, riir-dapps 175/53 — riir-ai's 20× is
  the repo that grew most (HEAD 84b1dc6d→7d39edeb). Top drift rows:
  cast_precision_loss 2386/463, must_use_candidate 2114/1011,
  missing_const_for_fn 2035/723, suboptimal_flops 1172/206,
  cast_possible_truncation 973/195. Fresh head classes include
  assert_is_empty (207), large_stack_frames, significant_drop_in_
  scrutinee, mut_mut, uninhabited_references; dropped classes
  explicit_counter_loop, len_zero, needless_range_loop — the 2026-08
  sweep surface (those spans healed since). Deltas disclosed, never
  patched.

  P3 result: 18 dual-evidence lints (fire BOTH in-context at 0.1.99 AND
  default-eco at 0.1.99) — missing_const_for_fn 2035/2,
  cast_possible_truncation 973/6, cast_sign_loss 302/3, too_many_lines
  283/3, missing_panics_doc 240/4, missing_errors_doc 222/1, use_self
  204/4, return_self_not_must_use 114/1, ignored_unit_patterns 58/2,
  elidable_lifetime_names 44/3, trivially_copy_pass_by_ref 43/1,
  significant_drop_tightening 40/1, uninlined_format_args 36/13,
  map_unwrap_or 30/1, unused_self 29/1, redundant_else 28/2,
  unnecessary_wraps 5/1, significant_drop_in_scrutinee 2/1 (local/eco).
  The wave-5 ZERO flips to 18 — at the LINT level.

  P4 result (coverage-report repointed at 662_t01, commit 79a2ab1b; lib
  4545/0, clippy clean): the report's dual-evidence head over the
  UNCOVERED set stays 0 — the honest finding the plan named. All 18 dual
  lints are corpus-covered (missing_panics_doc, missing_errors_doc,
  use_self, uninlined_format_args, map_unwrap_or keyed; the rest
  pattern-mentioned or name-covered) — NOT screen candidates. The
  dual-evidence class strengthens existing corpus coverage; it creates no
  new staging rows. Head order top-20 UNCHANGED → pack-19 standing
  verdicts survive unchanged in direction (no flipped head). Local-
  evidence rows over uncovered: 19→19 (cloned_instead_of_copied,
  manual_midpoint, redundant_clone, redundant_pub_crate in;
  elidable_lifetime_names, too_long_first_doc_paragraph,
  unnecessary_literal_bound, wildcard_imports out — top-30 membership
  shift, disclosed). The coverage flip is unchanged (92→104 was wave 5's).
  Provenance: the report prints the local capture as cargo 1.99.0 with
  the conservative ⚠ (the manifest has no clippy_version field — the
  instrument stayed verbatim); the measured driver for every scan is
  recorded in the R4b log (pin-dir + forced gates both printed clippy
  0.1.99 b940084d7e) — the ⚠ is refuted for THIS dataset by that receipt.


Discipline: the claim row rides this plan (pushed before any capture); bmo
job posts start/end mails; any verdict-relevant surprise (a repo fails to
compile at -W nursery on the new driver, a histogram inversion) stops for a
recorded Claude verdict before conclusions land.
