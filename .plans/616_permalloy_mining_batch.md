# 616 — permalloy mining batch (0xbyt4/permalloy)

**Status:** LANDED — Batch 623 (2026-12-27, commit 6cbe1c64). Distill verdict recorded (`.research/620_permalloy_distill.md`, gate session `8e28c8d0-6c2b-410e-960e-9e6d1add4619` r1 REVISE folded per the reviewer's fold-condition); lease closed zed-11827867@amo at landing (see body).
**Lease closed:** zed-11827867@amo, 1798340472 (claim folded at landing 2026-12-27 — Batch 623 LANDED: 7 rules + 22 faces + 3 fixture files 19/19 debug AND -O + G1 full PASS 389/0 store 1295 rows + retrieval floors green + clippy 3 postures clean + pins_manifest re-written (kernel 1295 / perf 789 / sec 182); the batch amendments: R4 adjudicated narrow-rule, R6/R8 rules, R7 + R9 + R10 faces/notes, T7 verified (the amendment landed in the verdict unit, gates pass), T9 cleanup = .raw/permalloy removed at landing

Source: https://github.com/0xbyt4/permalloy @ `1f271380469ae04d461389d03a1b9ee9104951c8` (MIT; fork of mote `e1a6e36` — the origin table in research 620 governs what is fresh vs inherited). Clone `.raw/permalloy` KEPT for this batch; rm at landing.

Nominal Batch 623 (re-derived at claim — 614 HKV staged, 615 mlx JACCL staged). Leads: R1 drawn-drafts-never-dropped → R2 gdn-rank-1-lazy-state-log → R3 lossy-screen-consumer-contract → R4 fsync-before-rename (face-or-rule, entries_101 contrast). Yield bar: 4–6 rules + 14–18 faces.

- [x] T0 — re-clone/verify at the pin (`git -C .raw/permalloy rev-parse HEAD` == `1f271380469ae04d461389d03a1b9ee9104951c8`); re-verify EVERY load-bearing quote byte-for-byte (research 620's table cites file:line); verify the not-checked-at-verdict items: screen TV 1e-4 figure, 146-191 tok/s range, R6-R10 + F7-F15 detail reads
- [x] T1 — dedup re-verification at landing HEAD (corpus moves between verdict and claim): R1 vs TensorFold entries_19/gpu_161/gpu_222/entries_98-99 + the specdec verify gates; R2 vs B337 gdn-state-snapshot/B510 deferred-digest/B242 GDN family; R3 vs gpu_158 + uzu screen F6 (ane corpus) + gpu_161 gates; R4 vs entries_101 (sync_all-then-rename PRACTICED — adjudicate face vs narrow rule with the contrast written in) + entries_56/116/163/B345; R5 vs B489/B483 + sec re-grep; R6 vs B559/B118/entries_05; R8 vs entries_85/93/130; F-faces vs their owners' current face lists
- [x] T2 — authoring slice A (kernel_opt): R2 (gdn_rank lazy log), R3 (screen consumer contract + gpu_158 contrast face), F3/F4/F6/F8/F9/F10 faces, hi-lo face on gpu_159 (with the left-operand-rows placement clause + the entries_gpu_66-remedy line marked HYPOTHESIS), min·Σx face (F7), adaptive-window top-k compose-or-C adjudication
- [x] T3 — authoring slice B (rust_perf): R1 (drawn-drafts law + the falsifier fixtures), R4 (face-or-rule), R6 (pread-vs-fault), R8 (identity-sampled pin), planner faces + the outlier-clamp candidate, F_NOCACHE pairing face, source-hash pin candidate
- [x] T4 — authoring slice C (sec): R5 private-folder triad (write-tamper scope — mode 0o022 blocks writers, never describe as confidentiality), F5 loopback/timing-oracle/noop faces, B329 dns-rebinding refinement face
- [x] T5 — fixtures: every rule standalone-compiled AND executed debug AND -O; R1's fixtures MUST include the chi² drop-bias negative arm (biasing side > 16.3, exact side < 16.3) + the greedy/own-draw carve-out arms; R2 the bit-identical lazy arm + the lossy rank arm's disclosed-KL shape; R3 the coarse-fallback + typed whole-head demotion arms; R5 the ACL-allow + deny-only arms
- [x] T6 — standing gates: corpus needle + parse; G1 full cascade `--full --emit-status`; clippy -D three postures; retrieval floors; count pins re-pinned (`pins_manifest.py --write` only if the corpus genuinely moved); freeze/score-bench per the corpus-delta rule; GOAT cells only where a candidate survives the NotBenchable screen (R1/R2/R3 are decision-content suggestion-only — asserted, no cells owed)
- [x] T7 — procedure artifact: the `specdec-verify` amendment (falsifier designs + distribution-not-sample law + PQLOG-as-bench-audit) — LANDED IN THE VERDICT UNIT (katgpt-rs side-commit, same session); verify the skill's gates still pass
- [x] T8 — docs: AGENTS.md rule-count lines + `.docs/11_domains/kernel_opt.md` + rust_perf/sec ledgers + queue snapshot landing row + research 620 status flip (DISTILLED → LANDED) in the same commit
- [x] T9 — commit+push (conventional prefix; `Session:` line in the body; highwaters already bumped at the verdict commit), then cleanup: `rm -rf .raw/permalloy` — the df delta reported in the landing Summary

Adjudication notes carried from the verdict gate (binding):
1. The origin table (research 620) is the fresh-vs-inherited authority — inherited mote files yield NOTHING here.
2. hi-lo = face on gpu_159, never a standalone rule; the entries_gpu_66 near-tie "remedy" is a hypothesis (no A/B in source) and is written as one.
3. R1 scope: speculative sampling only — greedy drafts and own-draw-standing drafts may be dropped (state.zig:1000 verbatim carve-out).
4. R5 scope: write-tamper guard (0o022), never confidentiality.
5. The 2-2.2× "cooperative tensors" mechanism claim is WITHDRAWN (no row isolates the matrix units); lane intel carries the corrected fair-comparison rows only.
6. Issue-1262 re-open is argued by a LANE through the class-change trigger record — never by this batch.
