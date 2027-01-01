# Plan 669 — Lumen Mining Batch (lumiscia/lumen)
**Status:** CLOSED 2027-01-01 — landed as Batch 650: 3 rules (2 sec, 1 kernel_opt) and 6 faces.
**Lease closed:** katgpt-rs-e2@amo, 1798812844, expires 2027-01-03T14:00:44Z
**Lease closed:** codex-391d28241eb0@m3, 1798812538 — handed to the amo mining lane by its holder (agent-mail 01a2d199-4138-7793-9b10-5da8f891c18c).

Converts Research 664's verdict (YES B− corpus / LEAGUE-INTEL HIGH / procedure NO; verdict session `daa322c6-029a-4d11-8e28-5f26d4445189`, AGREE r2) into corpus entries: 3 rules (R1 media-input allowlist / R2 borrowed-foreign-image sync writeback / R3 signed-URL error drop) + up to 6 count-neutral faces (R4, F1–F5) on their named owners. Source pin `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (Apache-2.0, v0.9.0); the `.raw/lumen` clone was removed at the research filing — re-clone at the pin before any quote re-check.

**Proof path (pre-registered, per the ungoat law):** fixtures are original Rust reproductions, standalone-compiled AND executed debug AND -O before entry, one per rule + one per face where the owner's law needs a distinguishing arm. All rules suggestion-only NotBenchable-by-domain — no GOAT cells owed, asserted per rule in the entry strings.

- [x] Re-clone `.raw/lumen` at the pin; re-verify every quote in Research 664 against the checkout before authoring (batch and verdict can be days apart).
- [x] Dedup re-verification at claim HEAD (all greps from Research 664 §Dedup re-run; record one evidence line per pattern in the entries).
- [x] R1 `in-process-media-input-allowlist-probe-bypass` (sec, new family media-decode trust): entry + fixtures — the allowlist arm (format/protocol whitelist + pattern_type=none), the probe-bypass arm (probe-driven demuxer defeats extension/format allowlists → post-open codec-ID refusal), the real-file precondition arm, the named-refusal arm (EINVAL → UNSUPPORTED_INPUT).
- [x] R2 `borrowed-foreign-image-sync-writeback` (kernel_opt): entry + fixtures — read-owner-words arm (img/sem/sem_value/layout, NOT access[0]), wait+signal value/value+1, writeback-only-after-successful-submit arm, lock_frame window arm; compose-cites entries_gpu_63 + sec entries_11 (never merged).
- [x] R3 `request-error-messages-drop-credential-bearing-url` (sec): entry + fixture — the `.without_url()` arm + the stated limit (source chain still printed unredacted).
- [x] R4 face on `fsync-before-rename-atomic-save` (rust_perf): destination-metadata preservation on REPLACE-existing-file only (owner rule's 0o600 is safe for a NEW private file; the silent-mode-change is the replace case); symlink-resolves-to-target arm; the no-fsync disclosure.
- [x] F1 face on `egress-resolve-pinned-address-validate` (sec entries_02): resolver-seam filtering + `.no_proxy()` + per-hop redirect re-check arms.
- [x] F2 face on `request-amplification-guard-before-expensive-path`: admission-before-body-parse arm.
- [x] F3 face on `driver-pipeline-cache-sealed-adapter-keyed` (rust_perf entries_78): deployment-provenance seed arm + the exact fail semantics (validation → warn+Ok(None); OOM/internal → Err; bad digest/size → disable+warn).
- [x] F4 face on `batch-retry-ladder-classifies-failure-before-permanent-state` (rust_perf entries_64), kin entries_202: ErrorKind-match-everywhere + errno-table-`#[cfg(unix)]` arms.
- [x] F5 face on rust_perf entries_02's Batch-510 face: stage+delta wakes, status-always arm.
- [x] Standing gates: b669 fixtures standalone debug AND -O; lib + corpus tests; clippy -D ×3 postures; retrieval floors (both lanes); fmt bare-per-file; pins_manifest --write (counts: sec +2, rust_perf +1, kernel_opt +1 — verify with the pins tool, never hand-typed); count web one-landing; numbering gate + dual_allocation_gate.
- [x] Research note 664 already filed (same-commit reference); update `.distill/001_mining_queue_snapshot.md` with the LANDED row; reframe items stay owned by the reframe lane (never edited here).
- [x] Commit + push (feat:), remove `.raw/lumen` + scratch targets at landing.

Gate results, 2027-01-01 on amo: fixtures sec 8/8, rust_perf 6/6 and kernel 6/6, each in debug and -O3. Removal test: 14 of 15 protections caught, and the one survivor got its own test. Kernel G1 407 green, 0 failed. Lib 4961 passed, 0 failed. Retrieval 31/31 in both lanes. Clippy clean in the three postures and fmt passed. rust_perf did not move, because R4 landed as a face.
