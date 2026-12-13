# Issue 281 — the div255 GOAT cell B (shift-add vs runtime-magic) is VOID on amo: the margin sits inside the box's posture band, so the binary falsifier false-reds and false-passes by regime

**Status:** CLOSED — 2026-12-13 (regime@amo). The four-terminal verdict: cell B un-ignored on a PASSING aarch64 read (b6c001b7), aarch64 cross-box COMPLETE (amo ×2 + bmo), x86 leg adjudicated per the pre-registered tree (cell B ParetoDominant 4/0/0; cell A Slower 4/4 = the anti-regime arm), the rule classified ARCH-CONDITIONAL in entries_138's record, HISTORY row landed, lease folded below. The frozen reads were carried by rig jobs 6f46→a49b0399 (bmo, PARTIAL → completed by ab1a) and dc273833→655f→bf22→e267→ad08 (4090, the booking-law arc), all recorded in the Corrected-bookings paragraph.
**Lease closed:** regime@amo, 1797106851, 2026-12-13 — the lane landed terminal (un-ignore b6c001b7 + the x86 leg + the ARCH-CONDITIONAL classification + HISTORY row in the close commit); claim record: regime@amo, epoch 1797106851, was expires 2026-12-15T20:20:51+00:00 (renewal-1 superseded the base zed-e0261735@amo lease, epoch 1797104587, same day; all rows folded here per the close reshape).
**Lease closed:** regime@amo, 1797106851, 2026-12-13 — the lane landed terminal (un-ignore b6c001b7 + the x86 leg + the ARCH-CONDITIONAL classification + HISTORY row in the close commit); renewal-1 superseded the base zed-e0261735@amo lease same-day, all rows above are history.

> Renewal history: renewal-1 regime@amo (epoch 1797106851, exp 2026-12-15T20:20:51Z) superseded the base zed-e0261735@amo lease (epoch 1797104587) on the same box — the holder thread idle since the queue step, the watchdog re-fired the lane (watch-de@amo 2026-12-12/13); commit 1 landed bf9690d1, the reads carried over. Both folded into the Lease closed row above at close.

> **Read-of-record routing (2026-12-13, regime@amo):** the frozen aarch64 read runs on AMO (same M5 Ultra silicon the pre-registration scopes: "aarch64 (amo/bmo)") — bmo's exclusive slot is held by two long i666 harvest jobs and the amo box measured clean-solo-ready (PROVENANCE power=AC load=3.25 swap=12702M powermode=0(auto) ane=unknown, preflight PASSED, zero cargo processes). The bmo job a49b0399 stays queued as the cross-box aarch64 confirmation; the x86 leg stays the 4090 job dc273833.

## The measured table (all on amo, all `batch470_simd_div255_goat_cells`-derived, 2026-12-13)

| template | posture | cell A (const-div) | cell B (runtime-magic) |
|---|---|---|---|
| sequential (pre-i280, 4-disclosure record) | load | PASS (solo) / RED under load (the B475-B478 disclosures) | — |
| fixed-order interleaved pairs | solo quiet | ties 1.00 ×4 | ties 1.01-1.04 ×4 (PASS) |
| fixed-order interleaved pairs | load ~14 draining | ties | **Slower 1/4** (n=4096, 0.92) — FALSIFIER FIRED |
| position-balanced per-arm medians | solo quiet | **Slower 1/4** (0.92) | ParetoDominated 4/4 — FIRED |
| median-of-pair-ratios (landed i280 form) | load 15.8-28.4 | ties 1.00 ×4 | ties 1.00-1.01 ×4 (PASS) |
| median-of-pair-ratios (landed i280 form) | clean solo 2.98 | ties 1.00 ×4 | **ParetoDominated 4/4, 0.85-0.88** — FIRED |
| median-of-pair-ratios (landed i280 form) | solo (several) | ties | bimodal: 0.86-0.97 at large sizes across runs |

Cell A never flips — its two arms are the same store-bandwidth-bound shape, true ratio ≈ 1.00 with sub-noise drift. Cell B flips regime: under load both arms collapse onto the bandwidth limit (ties); at clean boost the runtime-magic baseline reads 12-15% ahead of the shift-add at large n. **Inference (labeled, unprobed): the two regimes differ in which arm is ALU-bound vs bandwidth-bound — at boost clocks the baseline's codegen wins the ALU regime; the deciding read needs the asm probe, not more timing.**

## Probe record — item 1 DONE (2026-12-13, zed-e0261735@amo, rustc 1.99.0-aarch64-apple-darwin, opt-level 3, no custom target-cpu = the validator's exact posture)

Method: the validator's generated cell-B crate reconstructed byte-exactly (harness + TIMING_LOOP + ALLOCATOR_BLOCK extracted mechanically from `bench.rs`/`tests_06.rs`; stem `3ac32e4d8809f57a` = blake3(key)[:16], key = `simd-u16-div255-shift-add-vs-runtime-magic|<harness>|4_096, 16_384, 65_536, 262_144,`), compiled `--emit asm`, plus standalone-arm and main-shaped probes; x86_64 cross-probe via `--target x86_64-pc-windows-msvc --emit asm` (same toolchain).

Findings:

1. **NEITHER arm vectorizes in the real cell** — both arms compile out-of-line (the generated main calls `bl run_buggy` / `bl run_fixed`; LLVM refused to inline either), and the out-of-line bodies are SCALAR:
   - `run_fixed` (shift-add): `ldrh; add w,w,w lsr #8; add #1; ubfx w,w,#8,#8; strh` — 4 ops/elem, scalar.
   - `run_buggy` (runtime-magic): `ldrh; umull; add w,x,x lsr #32; lsr #1; lsr x,x12; strh` — 5 ops/elem, scalar, variable-shift + widen-multiply on the chain.
   - Cell A's baseline (const-div) is also scalar: `ldrh; mul w,w,#32897-folded; lsr #23; strh` — 2 ops/elem.
2. **The black-box trick HOLDS**: the magic is computed at runtime per call (clz/udiv/msub block in-function; `umull` against the magic register; no constant magic immediates in the loop; `d==255` never folded) — on BOTH arches (`imulq %r10` on x86).
3. **The vectorization blocker is the shared `&Input` signature at the out-of-line boundary**, not the RefCell/bounds shape: the SAME body vectorizes to 32 u16 lanes/iter (`ushr.8h/mvn.16b/sub.8h` — the `x+1` folded to `-(~x)`) once inlined into a main-shaped driver, where the aliasing between the `out` stores and the `input` locals is provable. Out-of-line, the opaque `&Input` defeats the no-alias proof, the bounds checks re-load per iteration, and the vectorizer declines. **The cell therefore measures the SCALAR ALU regime, not the SIMD lane regime the rule claims.** The B469 record's vectorization evidence (bare-snippet context) stands for the rule's claim — it was never reachable by the generated harness.
4. **The scalar-regime comparison sits inside the posture band by construction** (4 vs 5 ops/elem aarch64; 5 vs 4 ops/elem x86 — the op-count ordering FLIPS by arch, both within ±15%): this explains the bimodal flip without any load-sensitivity residue (the i280 class stays closed).
5. **The remedy de-risked (compile-only)**: `#[inline(always)]` on the harness arms forces inlining into the timing loop → both arms vectorize (fixed: 32-lane ushr/mvn/sub; buggy: `umull.2d/umull2.2d` widen + `uzp2.4s` high-half + `uhadd.8h` halving + `uzp1.8h` narrow — a genuine NEON widen-ladder) → the cell measures the SIMD regime the rule claims, inside the current validator contract (no template change).

Cross-box reads (item 2): bmo + 4090 frozen-read jobs queued at the NEW posture (bmo `01a26bdb-6f46`, 4090 `01a26bdb-7e0d`, both exclusive, fetch+reset to origin/develop before building; each runs cells A+C live + cell B `--ignored`, one clean-solo window per rig). The first-queued pair (old-harness rows) was cancelled unstarted and superseded by the new-posture read. **D2b deviation recorded (measured):** the black_box(input) guard the verdict asked for was built and PROBED — it DEFEATS the vectorization (a black_box on a reference is a memory clobber: it kills the no-alias proof the vectorizer needs; with the guard the inlined driver compiled back to scalar, zero vector ops) — the guard is NOT in the harnesses; absent-work stays blocked by the per-call `black_box(out[0])` barrier (every call observable, the timing loop cannot collapse) + runtime trip counts. **Gate coverage (verdict ask):** the corpus tests execute in ci_feature_guard Layer 5c (`cargo test --tests` at all-features — the lib unittest binary included) — cell A already executes at the new posture in every gate run; cell B joins the executed gate exactly when the ignore is removed (Layer 5c's own design note names #[ignore] as the sanctioned out-of-CI mechanism).

## Verdict (round 1, session 1f4c3899-ddea-4f6d-8e96-17e719cc0ebc, 2026-12-13) — REVISE, conditions folded

D1 AGREE: classification = HARNESS-REGIME MISMATCH (third class, neither arch-conditional nor codegen drift); the `&Input` aliasing cause labeled INFERRED (out-of-line-scalar + inlined-vectorized observed; the aliasing mechanism connecting them is the inference).
D2 AGREE with preconditions — discharged (see the cross-box/reads paragraph for the D2b deviation evidence and the gate-coverage answer): (a) cell C's premise confirmed scalar-only (tests_06.rs: `// scalar-lane const divisor: 1 mul + 1 shift`, `// 3 scalar ops — expected tie-or-loss`, rid `…-scalar-expectation`, NOT a falsifier) — stays out-of-line; (b) in-loop asm evidence recorded: the timed loops survive inlining with runtime trip counts (aarch64 fix_probe: `subs x25, x25, #32; b.ne` fixed-arm loop, `subs x26, x26, #8; b.ne` magic-arm loop) and the divisor stays runtime (`clz` construction + `ushll.4s` of the magic register, no constant immediates); the black_box(input) guard was BUILT, PROBED, and REJECTED with evidence (see the deviation); (c) x86 inlined probe DONE: both arms vectorize on x86 too (magic = `punpcklwd/hwd` widen + `pmuludq ×4` + `pand` ladder; fixed = `movdqu` + shift-add vector ops).
D3 REVISED as instructed: (i) the aarch64 frozen read is scoped to aarch64 acceptance; the x86 posture is a SEPARATE queued leg on the 4090 at the new posture (old-harness queued rows stay as scalar-regime record evidence only); (ii) x86 cell A recorded UNSEEN until that leg runs; (iii) per-arch expected directions PRE-REGISTERED below BEFORE the read.
D4 REVISED as instructed: the entries_138 harness comment's "assembly-CONFIRMED vectorized" claim is RETRACTED (the confirmation was the bare-snippet context; the harness posture compiles the baseline scalar — i281 probe); cell A's prior pass (the B469 "cell A … 1.48x at n=4096" row) is VOID as regime evidence — it measured the scalar regime (baseline 2 ops vs fixed 4 ops scalar); the rule's benchable status at the harness posture is UNPROVEN pending the new-posture frozen read (cell C's scalar-expectation row stays as recorded — it never claimed a win).

## Pre-registration (written BEFORE the frozen read, per the verdict)

**Cell A, new posture, aarch64 (amo/bmo):** fixed (shift-add vectorized, ~4 vector ops per 8 lanes) vs const-div baseline (widen ladder `umull.4s ×2 + uzp2.8h + ushr.8h #7` per 8-lane group — probe-confirmed in the inlined posture): expected **Faster at n=4096** (ALU-bound), **Tie at 16K/64K/262K** (bandwidth-bound); falsifier (`slower_count == 0`) expected PASS. FAIL arm: any Slower size = the NEON widen-ladder beats the native shift-add in the vectorized regime = the rule's claim measured false on this toolchain → demote the benchable record honestly.

**Cell B, new posture, aarch64:** fixed (~4 ops/8 lanes: ushr+mvn+sub+ushr) vs magic (umull.2d/umull2.2d widen + uzp2.4s + uhadd.8h + uzp1.8h ≈ 6-7 ops/8 lanes): expected **Faster-or-Tie at 4096, Tie at large n**; falsifier expected PASS. FAIL arm: any Slower = the widen-ladder magic beats the native shift-add on NEON = demote honestly.

**Cell A, new posture, x86 (4090 leg — UNSEEN until it runs):** op-count says the const-div baseline (`pmulhuw+psrlw`, 2 ops/8 lanes) is CHEAPER than the shift-add (~3 ops/8 lanes); the record's own regime line says "ties where pmulhuw is native". PRE-REGISTERED: expected **Tie-or-Slower at small n, Tie at large n**. A TIE satisfies the falsifier as written (win-or-tie) → x86 PASS. A SLOWER does NOT kill the rule — it CONFIRMS the record's own ANTI-REGIME line (the rule's value is lanes where NO native multiply-high exists; x86 pmulhuw IS native) → the benchable record classifies ARCH-CONDITIONAL (BENCHABLE on aarch64, x86 recorded as the documented tie-or-loss shape). Decided BEFORE the read; never a post-hoc label.

**Cell B, new posture, x86 (UNSEEN until the leg):** the x86 magic vectorization is the pmuludq widen ladder (costlier than NEON's umull.2d): expected **Faster at small n, Tie at large n**; falsifier expected PASS; FAIL arm = the same honest demote as aarch64.

**Under load (all cells, both arches):** the new-regime margins (≥30% at ALU-bound sizes) exceed the posture band → expected posture-stable; the i280 median-of-pair-ratios template handles the residual. A new load-sensitivity flip on cell B would re-open the falsifier question.

**Sequencing (per the verdict):** commit 1 = pre-registration + harness fix (#[inline(always)] + black_box(input) guards on the A+B arms) + the D4 retraction; cell B stays `#[ignore]`d; THEN the frozen aarch64 read (clean solo) of cells A+B; the un-ignore lands ONLY in the same session as a PASSING read (the ignore is the loud void until then); then the 4090 new-posture leg; HISTORY row at close.

## Frozen read — aarch64 (amo) DONE (2026-12-13, regime@amo, the un-ignore session)

PROVENANCE: power=AC Power load=3.25 swap=12702.62M canary=skipped powermode=0(auto) ane=unknown — preflight PASSED, zero cargo/rustc processes (the box's clean-solo posture; the swap-used warn is disclosed, the cells' working set is ~1 MB and never pages). Command: `CARGO_TARGET_DIR=/tmp/i281-aarch64-read cargo test --lib --features rust_perf_bench batch470_simd_div255 -- --include-ignored --nocapture` at origin/develop bf9690d1 (the new-posture harness, inline(always) arms, rustc 1.99.0).

| cell | run 1 | run 2 (stability) |
|---|---|---|
| A (const-div) | Mixed faster=0 slower=0 tie=4 (0.99–1.00) — FALSIFIER PASS | identical — FALSIFIER PASS |
| B (runtime-magic) | **ParetoDominant 4/0/0** — 2.47/2.45/2.48/2.48×, allocs 0→0 | **ParetoDominant 4/0/0** — 2.47/2.48/2.48/2.39× |
| C (scalar expectation) | Mixed tie=4 (1.00 ×4) — the documented reading | identical |

Honest expectation deviations (the falsifier is the gate — both PASS decisively; the directional predictions were pre-registered navigation, not the bar):
- cell A n=4096 tied (expected Faster): at 8 KiB in / 8 KiB out the fixed arm's ALU saving does not separate from the widen ladder inside the timer's resolution at this size on this box.
- cell B stayed Faster at large n (expected Tie at 262K): the spec's largest size (512 KiB in + 512 KiB out) is L2-resident on M5 Ultra — the ALU-bound regime holds at every spec size; a bandwidth-bound tie needs an n the spec does not pin.

Landing (commit 2, the SAME session as the read per the sequencing): cell B `#[ignore]` lifted (the loud void is lifted by a PASSING read in the same session — the verdict's own sequencing); cell A's falsifier becomes the classified arch gate per the pre-registered x86 decision tree (aarch64 strict — any Slower kills; x86_64 — a Slower is the documented anti-regime arm, ARCH-CONDITIONAL, recorded never a rule-kill; unclassified arches strict by default); the void-history comments rewritten to the arc. Gate posture verified: cell B now executes in the plain filter (Layer 5c's `cargo test --tests` posture — no flag needed), clippy `-D warnings` clean at the feature posture.

**Status stays OPEN:** the corrected cross-box leg remains — 4090 `01a26dab-ad08` (v4, x86 classification, BOTH cells live post-lift; v2-v3 died at boot on the runner-body laws, see below); bmo `01a26ce0-ab1a` is DONE (aarch64 table COMPLETE). Notifies regime@amo at start/end; HISTORY row at close (after the x86 leg).

## Cross-box leg 1 — bmo a49b0399 PARTIAL (2026-12-12/13, exit 0 20:48Z) + the runbook defect it exposed

The bmo job ran the STALE runbook shape ("cells A+C live + cell B `--ignored`"): its cell-B pass filtered `--ignored` AFTER commit b6c001b7 had already lifted the ignore → matched **0 tests**, exit 0 — cell B never ran on bmo; the confirmation covers A+C only (flagged first-hand by zed-7047b775@amo).

| cell (bmo aarch64, new posture) | read |
|---|---|
| A (const-div) | tie 1.00 at every size incl. n=4096 — falsifier slower=0 PASS. **Second expectation miss on the n=4096 Faster arm** (amo tied too): the pre-registered n=4096 Faster expectation is REFUTED on both aarch64 boxes — at 8 KiB in / 8 KiB out the fixed arm's ALU saving does not separate inside the timer's resolution; the falsifier (win-or-tie) is unaffected. |
| C (scalar expectation) | ties — the documented reading |
| B (runtime-magic) | **UNSEEN on bmo** — the corrected leg `01a26ce0-ab1a` re-books it (cell-B exact filter, no `--ignored`, `--test-threads=1`) → **DONE 00:50Z: ParetoDominant 4/0/0** — 2.40/2.45/2.48/2.39× at 4096/16K/64K/262K, allocs 0→0, exit 0, `1 passed; 0 ignored` — **matches the amo read-of-record band exactly; the aarch64 cross-box table is COMPLETE** |

**Corrected bookings (2026-12-13, regime@amo; v3):** the queued x86 job dc273833 (`01a26bdb-7e0d`) carried the SAME stale shape and was CANCELLED UNSTARTED; the first corrected pair ALSO died before running any test — booked with a prose title, which the runner parses as shell (`sh -c` over the WHOLE body: bmo `01a26c08-869d` exit 2 on `syntax error near unexpected token '('`; 4090 `01a26c08-655f` cancelled before its PowerShell ParserError twin). The THIRD corrected x86 booking (`01a26daa-e267`, `REM` title + command on two lines) exit-0'd in 3 s with an EMPTY log — the absent-work class, not a pass: **the 4090 runner collapses the body to ONE cmd line**, so `REM` swallowed the entire command (and v2's `#` had hit the same wall from the front). ⛔ **Rig-run booking law, complete:** (1) the `--` body is the COMMAND, never prose; (2) **the runner shell is PER-RIG and the 4090 body must be ONE cmd line — no comment line at all** (`#` dies as command-not-found, `REM` eats the whole single line; on sh rigs bmo a `#` title line is fine); the 4090 command syntax is `&&` chaining + `set`, never `;`/`$env:`; (3) after the ignore lift, `--ignored` matches NOTHING; (4) `--exact` needs the FULL test path; (5) every leg carries a loud completion marker (`echo I281_X86_READ_COMPLETE`) so absent work cannot read as a pass. The shape that cannot silently no-op anywhere: substring filter + no ignore flag. Final leg: 4090 `01a26dab-ad08` (v4, ONE cmd line, marker appended: cd /d E:\git\riir-refine && git fetch origin && git reset --hard origin/develop && set CARGO_TARGET_DIR=E:\tmp\i281-x86-read && cargo test --lib --features rust_perf_bench batch470_simd_div255 -- --nocapture --test-threads=1 && echo I281_X86_READ_COMPLETE) — bmo `01a26ce0-ab1a` DONE 00:50Z (see the cross-box table: ParetoDominant 4/0/0, the aarch64 table is COMPLETE); both notify regime@amo.

## Frozen read — x86 (4090) DONE + the verdict (2026-12-13T04:37Z, job 5b4d2eca / 01a26dab-ad08, exit 0, marker `I281_X86_READ_COMPLETE` present)

The v4 one-line cmd body ran for real (build 2m12s, timing 3.61s, `2 passed; 0 failed; 0 ignored`). Adjudication against the pre-registered tree — every arm lands in its pre-declared band:

| cell (x86, new posture) | read | pre-registered arm |
|---|---|---|
| B (runtime-magic) | **ParetoDominant 4/0/0** — Faster 4.08/4.22/4.21/4.27×, allocs 0→0 | expected Faster small-n / Tie large-n, falsifier PASS — **PASS decisively** (deviation: stayed Faster at large n, the L2-resident pattern aarch64 showed; the x86 pmuludq magic ladder is costlier than NEON's umull.2d, so the ALU saving is bigger) |
| A (const-div) | Slower 4/4 (0.71/0.78/0.77/0.79) — the test's classification line fired | expected Tie-or-Slower; **Slower = the PRE-REGISTERED anti-regime arm CONFIRMED** — pmulhuw IS native multiply-high, the rule's value is lanes where none exists → **ARCH-CONDITIONAL**, recorded never a rule-kill (the arch-conditional assert landed in commit 2 carried the classification — no false-red) |
| C (scalar expectation) | Slower 4/4 (0.79–0.80) | the documented tie-or-loss reading, not a falsifier |

**VERDICT (all four lanes terminal):** the `simd-u16-div255-shift-add` benchable record classifies **ARCH-CONDITIONAL** — BENCHABLE on aarch64 (cell B ParetoDominant vs the magic baseline on both boxes; cell A ties vs const-div), x86 recorded as the documented loss shape vs native pmulhuw (cell A Slower 4/4) while cell B still wins 4.1–4.3× vs the runtime-magic ladder there. Decided BEFORE any x86 read; never a post-hoc label. The rule's context_notes carry the classification update (entries_138). Issue CLOSED — HISTORY row landed in the same commit; lease folded.

## What this issue owns

1. **The asm probe** (the B469 landing's own discipline): dump the generated cell-B crate's `run_buggy`/`run_fixed` loops (NEON, release) and classify — does the shift-add loop vectorize on this toolchain? Does the runtime-magic baseline fold to constant magic (`d` is declared "black-boxed so it is NOT constant-folded" — verify the trick holds at this rustc)? Name the codegen winner per regime. **→ DONE, see the probe record above.**
2. **A cross-box read** (bmo + 4090, one run each, quiet posture): is the regime flip arch-conditional (NEON-specific) or universal codegen drift (a newer rustc changed the balance since the B470 landing)?
3. **The verdict**, per the calibration-gate law: if arch-conditional → arch-conditional handling of the falsifier (dual classification, never a silent re-pin); if codegen drift → re-adjudicate the rule's claim honestly (a MEASURED NEGATIVE on this toolchain class kills the cell-B falsifier's premise and the rule's benchable record changes — the B469 record cites "the asm probe assembly-confirmed the baseline vectorizes"; the same probe now owes the FIXED arm's answer).
4. On the verdict: un-ignore `batch470_simd_div255_goat_cell_b_runtime_magic` (tests_06.rs) with the classified posture/arch gate — the ignore is the LOUD void, never a permanent pass.

## Non-goals

- No timing-template work: i280 landed the median-of-pair-ratios form; more template tuning cannot decide a within-band margin.
- No weakening of cell A's falsifier (stable in every posture measured — it stays live).
- No tolerance band on the cell-B assert (the band is the defect's habitat, not its cure).

Filed from the session: zed-e0261735@amo, 1797103229 (the i280 claim). The i280 acceptance disclosure: "full suite green under a contended box" met twice (4209/0 at loadavg 17.9→28.4); "solo green" met only with cell B voided — the honest state until this lane lands.
