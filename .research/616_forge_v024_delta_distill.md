# Research 616 — Forge v0.2.4 delta distill verdict

**Status:** DISTILLED — Batch 621 LANDED 2026-12-26 (4 rules + faces deferred; claim `83260ab9f`; fixtures b621 5/5; gates green); the deferred faces LANDED 2026-12-27 as the count-neutral completion pass (F1-F6, the R4 fold, the ± R6/R7 faces, the #1509 bijection — hosts entries_149/150/162/171/210/214/215/93 + sec 03/04/05; count-neutral, floors 31/0 held).

## Verdict

**YES B− corpus (delta sweep) / LANE INTEL MEDIUM / product-coverage: family continuation, no new gap / procedure: NO.**

Gate session `f6aaa36a-a9ca-409c-9718-5a3e2815a805` — round 1 REVISE (six must-fix items), round 2 AGREE (four citation fixes folded at filing). Nominal **Batch 621** (619/620 reserved); plan: `.plans/612_forge_v024_delta_batch.md` (staged, unclaimed).

## Source

- URL: https://github.com/0xtlt/forge/releases/tag/v0.2.4 — tag object `c1e37760`, **commit pin `8df6d5b6ec4eaeced5cf2ca24384caf62c3503e9`** ("Prepare Forge 0.2.4" #1784), MIT OR Apache-2.0, published 2026-12-25T16:18Z. **185 commits** v0.2.3 → v0.2.4 (release body + git log agree).
- Provenance: forge is mined **four times** — B489 @ `dd88c427` (4 rules + 3 sec faces), B491 @ `e4b785bd` (2 rules + 3 faces), B603 @ `1a743bd2` (3 rules + 2 faces), **B617 @ `f1f01fa1`** (#1775 alone — the +2049-line toolchain-sharing commit, landed as `entries_214::install-content-identity-only-for-path-independent-outputs` + the entries_171 linker-settings example). The 2026-12-26T06:0xZ candidate-pool row (forge `f1f01fa1` + 3 huacnlee/cargo commits) is **CONSUMED by Batch 617** per the snapshot's "Sources below are consumed"; the huacnlee commits are NOT this verdict's scope.
- This verdict covers the post-`1a743bd2` window only, minus what B617 landed. Clone `.raw/forge` read at the pin by two independent reader lanes + coordinator greps at authoring HEAD `f942f5ebb`; clone removed at the recording commit (verdict-only lane; the batch re-clones at T0).

## Pinned claim

The v0.2.3→v0.2.4 host-orchestration window yields **2–4 rules (centre 3: R5 flagship, R3, then R1 or R4) + ~5–7 faces** after falsification; R2 dropped as a landed duplicate (entries_214); R6/R7 demoted to faces; ~150 compiler-internal commits stay in the standing forge DROPS class (B612).

## Ranked candidates (all UPSTREAM: present at the pin — decision content, never PRs)

### Rules (2–4 landing, centre 3)

| # | Pattern | Source | Grade | Core |
|---|---|---|---|---|
| R5 | `noop-fastlane-replays-authority-verdict` — **B, FLAGSHIP** | #1519 (`92f66c7`) | The no-op seal "replays Cargo's own no-op verdict once a build has been observed to be a complete no-op with identical settled file identities before and after (I_pre == I_post)" (noop_seal.rs:3-6); any ambiguity (unsettled file, unsupported FS, held lock, cached warnings, identity mismatch) fails closed (:13-14); TTL 24h, LRU 8 (:42-43). DISCLOSED: `FORGE_FAST_NOOP` is off by default ("unset / `0`: off (default)", doc comment noop_seal.rs:30; the flag row is docs/cli.md:676) and is armed two ways — directly (`FORGE_FAST_NOOP=1`) or via `FORGE_TURBO` (docs/cli.md:717) — and carries a shadow mode (verify seal, still run Cargo, log disagreements to `noop-shadow.log`, surfaced by `forge doctor`). Gate: fixture plants the I_pre==I_post replay vs a derived-freshness violator + ambiguity fail-closed arms + the shadow disagreement arm. |
| R3 | `restored-session-crash-is-no-evidence` — B− | #1770 (`6da7089`) | wrapper.rs:7041-7045 verbatim: "The store proves that a session is the one that was stored, not that rustc can use it, so the crash is no evidence against the backend or a proc-macro: nothing is remembered of it, and the unit's next compile, without the session, tells." Digest-bound hints voided by concurrent replacement under the same keys (snapshot.rs:20-22); restore into a private fresh directory; restored artifacts DROPPED on crash (not quarantined); downstream handoff held CONDITIONALLY — `hold_metadata: restored.is_some() && self.survives_restored_crash()` (wrapper.rs:9423); retry CONDITIONAL (`runs_again_without_session`). B483 separation: that rule quarantines unread payloads on the READ side; this law refuses to record crash EVIDENCE from a restored artifact. |
| R1 | `host-knob-two-channel-reuse-coupling` — B− | #1518 (`c509e8d`) + #1550 (`9fdb4ab`) + #1520 (`68087f2`) | Two-channel split: a knob the codegen backend reads invalidates INCREMENTAL REUSE through a tracked-excluded channel — `forge_config_lint_flag` (wrapper.rs:11426-11438, `-Aclippy::forge_config_{id}`, 16-char alphanumeric clamp; TRACKED_NO_CRATE_HASH cited from the #1518 commit message only) — while the STORE KEY and SVH stay unchanged. Complement: docs/cli.md:682 byte-exact: "`FORGE_TURBO` is excluded from store keys and Cargo compilation-config digests (and stripped from child `cargo` / `rustc` environments), so toggling it does not split unrelated store entries." #1520's cgu-body-cache-key v2 hashes `-Ctarget-cpu`/`-Ctarget-feature` (the settings-that-change-output half). Cousin: `entries_171::transform-settings-in-content-cache-key` owns "settings that change output join the key"; R1 owns the incremental-reuse channel. **PRE-REGISTERED fold to face on entries_171 if the split fails adjudication.** Gate: knob toggle changes the reuse verdict AND the store key asserted unchanged. |
| R4 | `speculative-encode-prerefusal-asymmetric-margin` — B− | #1769 (`c773a91`) | The MARGIN law (chunks.rs:102-105): "A wrong refusal costs a cold build in another checkout. Encoding for nothing costs far less." — `MARGIN: u64 = 8`, up to 0.5% of exactly-filling sessions refused, none at 97% of the limit, all 20%-over refused. The "Do not judge content here, or damage would steer every later session" clause (chunks.rs:23-25) is a NOTE — it governs chunk selection, not the size refusal. **PRE-REGISTERED fold to face** if the asymmetric-margin axis reads as an `entries_93` commit-worthiness retune. |
| R8 | `registration-section-crates-never-cross-dylib-boundary` — C+ | #1547 (`ccad149`) | DENY_LIST verified at dev_dylib.rs:53 (linkme, inventory, ctor, dtor, typetag, distributed_slice — crates whose link/init-section registration semantics lose entries across a dylib boundary); the link unit marked uncacheable (`dev-dylib`); bounded 7-day negative cache with fail-back to static. Counts toward the 2–4 if it lands as a rule; lane-intel routing (below) is its main value. |

### Faces (5–7)

- **F1** `entries_149::scheduler-memory-gate-smooth-falloff-above-critical-floor` ← #1728 (`db9cb54`): the second instance (memory-gated heavy admission, critical floor, idle forward-progress admit; scheduler.rs:630-634 slot-division ladder HEAVY_SLOT_BYTES 12 GiB / ×2 peak spike reserve / floor 2 / 35% cliff) + the waits-by-cause diagnostics split as new rider content (never re-owned).
- **F2** `entries_150::gc-evicts-reconstructable-first-by-reconstruction-availability` ← #1768 (`2f5fac1`): the cache doctor — removal authority derived from a BLAKE3 receipt bound to directory+child inodes ("A copied receipt is useless", cache_disk.rs:475); protection-first (live locks, hard-linked debugger targets, unknown second references, failed liveness SEARCH protects — fail-closed, "budget unmet: protected data remains" :1284); concurrent doctors take turns and RE-MEASURE before reporting unmet (:1151). Ordering is LRU `used`, NOT reconstruction availability — compose, never merge.
- **F3** sec `load-path-per-component-trust-walk` ← #1585 (`d7760a6`): the trusted-group predicate's SSSD-unconfigured instance — positive-inertness probe (no sssd.conf, empty conf.d, no nss socket, empty cache dir, dirs exist, every path inspectable, none a symlink — trust.rs:153); any unreadable probe means IN USE (fail-closed, trust.rs:83).
- **F4** sec `hangup-kills-process-group-not-only-shell` ← #1670 (`7cc2bd0`): Windows Job Object kill-on-close assigned while suspended (tree captured before first instruction); PID-reuse identity guard ("A PID could have been reused. Never wait on an unrelated process." child_job.rs:174; "A child being created during termination can join the job late" :122) — new decision content, never merged; demote-by-step-kind (shared linker servers released).
- **F5** `entries_210` (coarse-mtime-settled-guard) / `entries_162` (stat-settled) ← #1515 (`022710c`): Windows FileIdentity stamps (vol:fileid128:len:lastwrite:changetime) — the unforgeable change-time identity ("Unlike the modification time, a program cannot set the change time", wrapper.rs:2285); fail closed to hashing when the identity channel is unsupported (wrapper.rs:2131); the post-rename accept law (rename updates ChangeTime without content — accepted only same verified file with matching length+mtime).
- **F6** #1578 (`c299615`): an exclusion predicate must test the HAZARD PROPERTY, not a correlating category — the proc-macro exclusion was removed because the real condition is debug-info + is-link + apple target (a stripped proc-macro keeps the old key shape, test-pinned).
- **(±)** R6 → face on sec `probe-unknown-tri-state` (#1602: `Unproven` is the DEFAULT verdict — "No proof either way: not armed, a wrong token, no `clean` line", wrapper.rs:8720 — refusal of the shared store; verdict joins the key; report resets before any re-run) UNLESS the refused-unit-local-reuse half passes its own falsifier (promotion bar pre-registered in plan 612); R7 → face (#1772: a miss-attribution witness digest rides OUTSIDE the key — explain.rs:11 "is not a key input"; test "The digest alone is no difference: it is not in the key").

### Dropped / capped

- **R2 DROPPED — duplicate.** #1775 landed TODAY as `entries_214::install-content-identity-only-for-path-independent-outputs` (Batch 617): content identity verified, local key when in doubt, path-bearing outputs local, refuse shared publication after drift — all covered. Round-1 dedup grep missed it on vocabulary (grepped "content-derived identity/in doubt"; the landed rule spells "installation").
- **#1509 (`c293a88`) capped at a face on entries_214**: the content-over-stat identity + transitive libLLVM dep-hash halves ride the landed rule; the NEW atom is the (dev,ino) alias-group **bijection** verification ("actual (dev, ino) pairs must form a bijection with recorded group IDs", native_objects.rs:1065-1069) — stated WITH its graceful metadata fallback for unreadable/execute-only helper binaries (native_objects.rs:3614-3615).

## DROPS (compiler internals — the standing forge class, B612)

~150 of the 185 commits: optimizer/codegen/PGO/ELF/DWARF/regalloc/ISel (e.g. #1513 CGU dep-graph, #1668 asm fingerprints, #1628 AArch64 ORR/BIC ISel, #1779 zero-test-implies — unprovable parse-only, #1583 identical-functions-apart, the wide SIMD-lowering family). One line each in the batch note; never mined.

## Dedup evidence (coordinator greps at authoring HEAD `f942f5ebb`)

1. Knob↔reuse / "reuse predicate"/"config change"/"out-of-band" → only unrelated senses (RawValue opaque slots entries_152/07, versioned manifests entries_204, env gates entries_12).
2. Replay-authority / no-op seal → unrelated (metric gating entries_166, deterministic replays entries_148).
3. "In doubt"/"content-derived identity" → zero — but the LANDED owner exists under "installation" vocabulary (entries_214) — the round-1 miss, fixed by the reviewer.
4. Bijection/equivalence-class → entries_156 fixture self-check only (read, unrelated — Hilbert-curve test comment).
5. Dylib-boundary/link-section/linkme/distributed_slice → zero corpus-wide.
6. Quarantine → B483 read-side owner confirmed (compose, distinct axis).
7. Change-time → entries_162 tuple + entries_210 ctime-preferred own the identity axes (#1515 → face).
8. Hint/margin → entries_93 commit-worthiness + B534 late-prefix-mark kin; R4 adjudicates at the batch.

Named closest cousins: `entries_99::cache-restore-adopt-or-drop-whole-entry` (B412), `entries_210::coarse-mtime-settled-guard-before-cache-trust` (B612), sec `cache-hit-verifies-payload-quarantine-never-read` (B483), `entries_171::transform-settings-in-content-cache-key` (B524), `entries_214::install-content-identity-only-for-path-independent-outputs` (B617).

## Pre-registered gates / falsifiers

Every row lands fixture + falsification arm + pre-registered gate BEFORE corpus edits (ungoat law). R5: replay-vs-derived-freshness fixture + ambiguity fail-closed arms + shadow disagreement arm. R3: concurrent-replacement-voids-hint + crash-drops-artifacts + conditional hold/retry arms. R1: toggle changes reuse verdict AND store key asserted unchanged + the fold-or-keep decision RECORDED before any corpus edit. R4: the margin band (0.5%/97%/20%) reproduced on the fixture; fold-or-keep recorded first. R8: the DENY_LIST membership + uncacheable-unit arms.

## Lane-intel (MEDIUM)

1. **#1547 DENY_LIST → the pilot_dylib / bevy dynamic-linking dev loop** (build-tricks skill; seal-remake `just dev`): the list names exactly which crates lose link/init-section registrations across a dylib boundary (linkme, inventory, ctor, dtor, typetag, distributed_slice). Note at the next build-tricks touch.
2. **Rung-3 build-tool adoption row** (build-hygiene, katgpt-rs): v0.2.4 strengthens forge's case — vendor figures (worktree-stress −58.9%, first-edit −50.5%, local rebuilds −44.0%/−34.4%/−20.3%, Unicode suite −12.5%) cited to the release body URL (github.com/0xtlt/forge/releases/tag/v0.2.4) beside them, **never quoted as measured** (their box, unverified by us).
3. No league mapping — build tools don't touch the inference lanes.

## Coverage / procedure

- **Coverage:** family continuation of build-tool caching/hygiene (entries_93/99/149/150/202/210/214 + B483/B510/B553/B612/B617). No new famous-lib gap fired. Follow-up pool beside it: huacnlee/cargo (consumed by B617).
- **Procedure: NO.** No new named trigger unclaimed by a standing skill; build-hygiene/build-tricks own the dev-loop and build-speed triggers. Note-only.

## Honest caveats

- All rows decision-content suggestion-only **NotBenchable-by-domain** (build-tool win metrics — the dial9/B136 annotation class); **no GOAT cells**; fixtures carry the counted G1.
- Forge-tool-specific quotes re-anchored at pin `8df6d5b6` this session for every corrected row; the batch's T0 re-verifies every quote byte-exact at the batch's own clone.
- The round-1 verdict's R2/F3/provenance errors were caught by the gate (round 1 REVISE) and repaired here — the vocabulary-miss class (grep under BOTH the source's and the corpus's vocabulary, plus read the family's NEWEST landed entries directly) is a standing dedup hazard this gate instance demonstrates.
- Vendor figures unverified by us; cited to the release URL as claims.
- `.raw/forge` removed at the recording commit; stale-clone hazard noted for the claiming lane (re-clone at the pin, never trust a leftover `.raw/`).

## Queue slot

**Batch 621** (nominal; 619/620 reserved) — plan `.plans/612_forge_v024_delta_batch.md`, staged unclaimed. Yield: 2–4 rules (centre 3) + 5–7 faces. Session: zed@m3 (GLM 5.3 Flash, katgpt-rs workspace), epoch recorded in the queue snapshot line and the recording commit.
