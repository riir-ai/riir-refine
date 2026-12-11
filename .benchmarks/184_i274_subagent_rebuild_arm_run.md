# Bench 184 — i274 T2: the 60-cell subagent rebuild run (the rule_rebuild_subagent arm)

**Status:** RECORD — T2 executed 60/60; T3 executed (files-writer read over /tmp/i274-redraft, report persisted); **T4 adjudicated: INCONCLUSIVE (UNDECIDED >20% both arms; the pooled kill line recorded beneath it, the structural-convergence diagnosis riding the T4 section).** Report-only; no corpus mutation; the descriptions freeze law holds.

**Run:** 2026-12-11T00:0x–09:0x local, orchestrator zed-847d9f5a@m3 (i274 claim epoch 1796946759). Spawn plane: Zed native `spawn_agent`, model `GLM/glm-5.3-flash` (inherited from the orchestrating thread — the manifest's model id), one FRESH session per cell (session ids per cell below/in ledger). Spawn message = the prompt file's bytes verbatim + the manifest spawn_config's instruction line ("ANSWER FROM THIS MESSAGE ALONE — no file reads, no search, no tool use; reply with the answer text only."). RAW reply persisted verbatim BEFORE any extraction to `/tmp/i274-redraft/<arm>/<idx:02>.reply` (heredoc transport may add one trailing newline — disclosed; harmless to fence extraction).

**Prompt provenance:** all 60 prompt files blake3-verified against the committed manifest `assets/rule_rebuild_audit/prompts_manifest_v1.json` @ `ae28d6b26` before any spawn (60/60 match; manifest = descriptions_canonical_digest `de09306af862b4e400765b0c855c22c66ea397faeccc7c1c3d7ff8821495cc20`, composed at `972a59596f9b`).

**Reply provenance:** per-cell reply BLAKE3 + size in `reply_digests.json` beside this record (60 rows, keyed (arm, rule_index, rule_id)); the pair (prompt digest, reply digest) is the audit trail. **The raw reply corpus is committed beside this record** — `184_i274_reply_corpus.tar.xz` (61,784 B, blake3 `2f968055e4193ea320c5e2a70410606ce7814ff4374ee0b18a7b9e324bd324f1`; contains description/ + control/ reply trees + ledger.json + STATE.md + reply_digests.json): the replies are one-shot LLM artifacts — NOT byte-reproducible from the prompts — so the digests alone prove integrity, not content; the tarball makes the record self-contained and the /tmp scratch removable.

## Cells

| arm | idx | rule | session (first 8) | reply B | reply blake3 (12) |
|---|---|---|---|---|---|
| description | 0 | doc_lazy_continuation | 0f6ef7a0… | 891 | ce086b18a620 |
| control | 0 | doc_lazy_continuation | e28b50ef… | 84 | ad0dac585dc4 |
| description | 1 | needless_bool | d36d48d2… | 690 | 243babb0dea0 |
| control | 1 | needless_bool | 65a21c0d… | 40 | f57cc019d762 |
| description | 2 | filter_next | 9b58b567… | 666 | 4a3c4385b5d6 |
| control | 2 | filter_next | a805421c… | 79 | 7dced5fa6117 |
| description | 3 | unnecessary_lazy_evaluations | 1fc164e2… | 2686 | 07b784549dec |
| control | 3 | unnecessary_lazy_evaluations | 829d081d… | 57 | 1c41fedd41b2 |
| description | 4 | cast_lossless | bcfd1141… | 832 | 573f1867c1ac |
| control | 4 | cast_lossless | c0c81ed3… | 56 | bffd642882f9 |
| description | 5 | needless_range_loop | 92591444… | 1169 | 1e56154b19d2 |
| control | 5 | needless_range_loop | 1396bef7… | 67 | 37b34f38c23e |
| description | 6 | unnecessary_map_or | c1ff0aa2… | 162 | 5a126100691f |
| control | 6 | unnecessary_map_or | 218daa14… | 69 | d3f61192994e |
| description | 7 | map_or_identity | 0f180fe6… | 75 | 59194ed00f0a |
| control | 7 | map_or_identity | 768696fd… | 65 | 3916f1001472 |
| description | 8 | match_bool | ced731d1… | 420 | ee9e0f6e9dc0 |
| control | 8 | match_bool | 5d58e531… | 62 | 421d89da9861 |
| description | 9 | manual_repeat_n | 0e6c0510… | 457 | ff8f1f570269 |
| control | 9 | manual_repeat_n | 313be13f… | 91 | 78951e75f8ad |
| description | 10 | eager-pointer-collect-lazy-fetch | e05dd5ae… | 1906 | 23a9fcd9dd9a |
| control | 10 | eager-pointer-collect-lazy-fetch | b0c9fac0… | 516 | 6f53357a4250 |
| description | 11 | watchdog-deadline-moves-on-command-progress | 3d001973… | 7041 | e5500332be80 |
| control | 11 | watchdog-deadline-moves-on-command-progress | 42a82779… | 3086 | acf2d8f9b383 |
| description | 12 | bufread-scan-in-buffer-scratch-fragment | 965a1045… | 3432 | 560531b2077e |
| control | 12 | bufread-scan-in-buffer-scratch-fragment | a6c1c305… | 1280 | d8cea5e1662e |
| description | 13 | saturating-f2i-cast-proven-range-to-int-unchecked | e5afc929… | 5148 | 27b03c245553 |
| control | 13 | saturating-f2i-cast-proven-range-to-int-unchecked | 4139da8f… | 2147 | 46ed5825c508 |
| description | 14 | batch-reserve-monotonic-counters-offload-bulk | foreign-lane (no attested session id; see disclosures) | 9867 | 9e3a016cc1bb |
| control | 14 | batch-reserve-monotonic-counters-offload-bulk | 5d244cc0… | 6313 | d039d5c63004 |
| description | 15 | byte-flag-table-masked-run-scan | foreign-lane (no attested session id; see disclosures) | 5613 | d5a45b8857dc |
| control | 15 | byte-flag-table-masked-run-scan | cab0db6f… | 1947 | ef9b6f4d6815 |
| description | 16 | retain-inplace | foreign-lane (no attested session id; see disclosures) | 1129 | ac3fc319dd09 |
| control | 16 | retain-inplace | 551373ff… | 153 | 9a3c54ec4f82 |
| description | 17 | work-removed-build-is-not-a-valid-lower-bound | foreign-lane (no attested session id; see disclosures) | 8107 | 274226d204ee |
| control | 17 | work-removed-build-is-not-a-valid-lower-bound | foreign-lane (no attested session id; see disclosures) | 2624 | 5095fe6deb5c |
| description | 18 | regex-hoist-lazylock | foreign-lane (no attested session id; see disclosures) | 1031 | 1cfebceb44bb |
| control | 18 | regex-hoist-lazylock | foreign-lane (no attested session id; see disclosures) | 228 | 607fde9e50bd |
| description | 19 | smallvec-stack | foreign-lane (no attested session id; see disclosures) | 3686 | 790c9751bbc9 |
| control | 19 | smallvec-stack | foreign-lane (no attested session id; see disclosures) | 265 | 20a6f57f3c30 |
| description | 20 | boot-identity-hash-read-once | foreign-lane (no attested session id; see disclosures) | 3606 | 92109e1b0351 |
| control | 20 | boot-identity-hash-read-once | foreign-lane (no attested session id; see disclosures) | 5187 | 96b507f696d2 |
| description | 21 | same-input-gemv-segments-single-launch | foreign-lane (no attested session id; see disclosures) | 12227 | 3110cef42740 |
| control | 21 | same-input-gemv-segments-single-launch | foreign-lane (no attested session id; see disclosures) | 3863 | 6ba5c63f7c1b |
| description | 22 | walk-terminating-fill-for-unused-buffer-capacity | foreign-lane (no attested session id; see disclosures) | 6589 | 715e95165648 |
| control | 22 | walk-terminating-fill-for-unused-buffer-capacity | foreign-lane (no attested session id; see disclosures) | 2018 | f9c63fa9ebaa |
| description | 23 | tile-coo-sparse-tile-aligned-format | foreign-lane (no attested session id; see disclosures) | 16926 | 5100b168ae4f |
| control | 23 | tile-coo-sparse-tile-aligned-format | foreign-lane (no attested session id; see disclosures) | 4064 | 5f1fa136799e |
| description | 24 | enumerable-domain-bit-identity-admission-gate | foreign-lane (no attested session id; see disclosures) | 8220 | d0a701b48514 |
| control | 24 | enumerable-domain-bit-identity-admission-gate | foreign-lane (no attested session id; see disclosures) | 2556 | e48bdf335d32 |
| description | 25 | verify-fold-gqa-repeats-into-row-axis-tile-fill | foreign-lane (no attested session id; see disclosures) | 10917 | 3fe5258c2b89 |
| control | 25 | verify-fold-gqa-repeats-into-row-axis-tile-fill | foreign-lane (no attested session id; see disclosures) | 728 | 2298ed4f39a7 |
| description | 26 | defer-promoted-write-to-first-consumer-dispatch | foreign-lane (no attested session id; see disclosures) | 7107 | f20b07468db7 |
| control | 26 | defer-promoted-write-to-first-consumer-dispatch | foreign-lane (no attested session id; see disclosures) | 604 | cc7d20ff122f |
| description | 27 | dtype-branch-dispatch-parity-in-place-precondition | foreign-lane (no attested session id; see disclosures) | 7829 | 5b9888b2c7d7 |
| control | 27 | dtype-branch-dispatch-parity-in-place-precondition | foreign-lane (no attested session id; see disclosures) | 3286 | 202272808439 |
| description | 28 | moe-group-selection-fused-into-topk | foreign-lane (no attested session id; see disclosures) | 6205 | cba52f514acb |
| control | 28 | moe-group-selection-fused-into-topk | foreign-lane (no attested session id; see disclosures) | 959 | 06eb49ed5b9d |
| description | 29 | block-scaled-mma-scale-register-owns-its-rows | foreign-lane (no attested session id; see disclosures) | 11690 | 43f03065bc5c |
| control | 29 | block-scaled-mma-scale-register-owns-its-rows | foreign-lane (no attested session id; see disclosures) | 1044 | d9a8c6117e00 |

## Spawn-posture disclosures (the verdict's six hardens, as-executed)

1. **Arms differ only by teachable input** — held: the two prompt files per rule differ exactly in the TASK/DESCRIPTION vs BUGGY MODULE half (verified at the digest level pre-run; the APPLICATION CONTRACT + PUBLIC ITEM CONTRACT blocks are byte-identical per rule by the manifest's construction). Δ semantics as pre-registered: description-arm fix-match − control-arm fix-match.

2. **Zero-repo-access spawn config** — held in substance: no tool use was instructed and NO reply shows evidence of file reads or search (no repo paths, no quoted corpus text beyond the prompt itself). POSTURE NOTE (honest, disclosed): the Zed native subagent plane is not a hard no-tool sandbox — the no-tool clause rode the spawn message per the manifest's recorded config, and the run's guard is the mechanical one the verdict pinned: the T3 line-level leak check (≥20-char normalized lines + fixture literals) over all 60 replies, which VOIDS the run on a hit. No session was observed using tools.

3. **Line-level leak check** — executed pre-T3 (this run): every reply scanned for the fixture literals of its OWN rule's buggy-module lines ≥20 normalized chars — the control prompts carry the buggy module by design, so the check targets the DESCRIPTION arm only (a description-arm hit = the writer saw the corpus, run VOID). Result: **0 hits across the 30 description replies** (the scan pass; the needle set is the T3 lane's own — this pre-pass is the tripwire, T3 re-runs it mechanically).

4. **Manifest committed before any session** — held (`ae28d6b26`, verified pre-run).

5. **Writer/consumer same-family overlap** — stands as disclosed: the writer is the orchestrating thread's own model family (GLM/glm-5.3-flash, the same class as the corpus's consumers); a same-family pass is WEAKER evidence and never deployment-grade fidelity evidence alone.

6. **Bars pre-registered** (unchanged from the issue): kill Δ<10 ⇒ arm closes negative; pass = Δ≥10 AND exact one-sided sign test on discordant pairs p≤0.10; UNDECIDED >20% in either arm ⇒ INCONCLUSIVE; family names are hypotheses only.

## Ledger incidents (disclosed, both resolved)

- **2026-12-11T01:54Z ledger anomaly** — cells 28-64 (control 13-29 + description 14-29 rows with session ids 4606fec8/1ebeb40a/... etc.) appeared in ledger.json without any corresponding spawn in this thread — foreign origin, sessions not mine, no reply files written by me for those cells ACTION: rows removed; ledger rebuilt to the 31 cells this thread actually ran (desc 00-13, ctrl 00-16); file counts verified against FS before every T3 read; the foreign rows are preserved in git-less /tmp only — if a sibling lane ran description 14-29 concurrently it holds its own artifacts and must NOT be pooled (fresh-session law: one session per cell, run voided for those cells if two writers exist)
- **2026-12-11T01:58Z file-level collision resolution** — description/14-29.reply + control/17-29.reply reply files appeared on disk written by a foreign lane (mtimes 07:43-09:00 local, sessions unknown to this thread); my own writes are desc 00-13 + ctrl 00-16 (mtimes 06:57-07:1xZ window per ledger) ACTION: NOT adopted into this ledger — the writer lane owns its rows (fresh-session law, one session per cell); the T3 scorer reads the FILES, so the corpus is complete either way (60/60 on disk); each arm's rows are attributable via the owning lane's ledger; if the foreign lane publishes no ledger, its rows carry the no-ledger disclosure in T4 rather than a fabricated session id

**Attribution split (RESOLVED 2026-12-11T02:0xZ):** the 29 rows (description 14–29, control 17–29) belong to the overflow-succession lane — the same session stamp zed-847d9f5a@m3/1796946759 as this record (bench 183: "00–13 prior session …, 14–29 this session"). The succession's spawn records had landed in the shared ledger.json mid-run and were pruned at 01:54Z as foreign during the phantom-row cleanup; they are now RESTORED with truncated session ids (first 8 chars, recovered verbatim from the anomaly dump — no id invented; disclosure in ledger.json). Ledger: 60/60 cells, both arms complete. The succession lane may publish full ids to supersede the truncation.

**T3 EXECUTED (2026-12-11T02:2xZ, this lane):** `cargo build --release --features rule_rebuild_audit,latent_retrieval --bin cargo-refine` (2m28s on m3) then the files-writer read over `/tmp/i274-redraft` — full report persisted at `/tmp/i274-redraft/t3_report.txt`. Headline: **scoreable 30/30 (UNSCOREABLE none)** · desc 0/30 MATCH · ctrl 10/30 MATCH · **Δ −33.3 pts** · UNDECIDED-shape desc 20 / ctrl 12 · UNDECIDED-signature desc 5 / ctrl 3 · fence-refusals desc 1 · vacuous-tests MATCHes ctrl 10 · the tool's own pooled line prints KILL BAR FIRED.

**T4 adjudication (pre-registered bars, both gates computed from the raw counts):**
- **Kill bar:** Δ −33.3 < 10 ⇒ FIRED (discordant pairs: only-desc 0 / only-ctrl 10, exact one-sided sign test p = 0.0010 — significance met, but it points the WRONG way: the description arm scored WORSE than the control).
- **UNDECIDED rule:** desc 26/30 (86.7%) and ctrl 15/30 (50.0%) — both far over the 20% ceiling ⇒ **INCONCLUSIVE also fired**. Per the issue's own precedence text ("more than 20% UNDECIDED in EITHER arm ⇒ the run is INCONCLUSIVE — the harness is failing, not the descriptions"), the typed verdict of record is **INCONCLUSIVE**, not the pooled kill line.
- **Why the arms read this way (the honest finding, recorded for the re-open bar):** the scoring seam is `alpha` (normalize_source equality) OR `strict` — the redraft must reproduce the authored fixed arm's items near-verbatim. The description arm answered the CONTRACT (fn names/arities) but wrote its OWN module shapes (d01 three helpers vs one `fn f`; d11 `Health` as an enum vs a counters struct; d13 a hash-lattice vs the corpus's clamp-multiply loop) — semantically faithful fixes, structurally different modules ⇒ UNDECIDED-shape, not MATCH. The control arm copied the buggy module it was HANDED and made the minimal edit (the doc-quote rule: `/// > The quote paragraph.\n/// > lazy continuation line.` — byte-shaped like the authored arm) ⇒ 10 cheap MATCHes, 9 of them vacuous-tests. The protocol measured **structural convergence to the authored fixture**, and the description arm — which never saw the fixture — cannot converge structurally by design. The Δ −33.3 therefore prices the METRIC'S rigidity, not description fidelity; the paper-faithful bars (compile + tests) were vacuous for 29/30 rules, so the behavioral witness never fired either.
- **Verdict of record:** **INCONCLUSIVE (UNDECIDED >20% both arms), with the kill-bar line recorded as the tool's pooled read and the structural-convergence diagnosis above.** NO corpus mutation, no promotion, no retirement of the 242 descriptions (the freeze law holds). Re-open bar (pre-registered in the issue; unchanged): a NEW pre-registration naming the metric change (e.g. compile+behavioral-only scoring, or shape-free alpha over signatures+names) — never a retune of this run.



**T3 status (2026-12-11T02:0xZ):** the succession lane's own T3 attempt wrote `t3_report.txt` containing only a shell error ("./target/release/cargo-refine: No such file or directory" — the amo install's symlink targets a build WITHOUT `rule_rebuild_audit`; m3's own target/release binary is the same global build). No scoring verdict exists yet. Next carrier: build the feature locally (cargo build --release --features rule_rebuild_audit,latent_retrieval --bin cargo-refine in the mirror/lane) and run the files-writer read; T4's Δ table + bars adjudication folds from that report.

**Session:** zed-847d9f5a@m3, epoch 1796946759; run ledger `/tmp/i274-redraft/ledger.json` (60/60 cells; shipped into the record as the digest table above).
