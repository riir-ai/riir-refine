# Issue 312: cargo refine misses — the cross-rig unfixed-queue exchange

**Status:** LANDED this commit (feature + gates + docs, 2026-12-27); T2/T3 parked follow-ups below

**Claimed:** amo-idle-hygiene@amo, 1798490760, expires 2026-12-31T20:46:00Z
(scope: T3 the fleet sweep runner — amo leg first: bin-age check + release rebuild (Batch 626a landed 2026-12-29; the bin-age law makes the rebuild due regardless), then `misses --push`/`--pull` on amo; bmo leg via the bridge next; 4090 leg routed separately if its Windows binary lane is live)
**Lease closed:** zed-m3-misses-sync@m3, 1798384385, expires 2026-12-29T00:00Z (work landed same session)

## The ask (owner, 2026-12-27)

"do cargo refine has sync existing unfixed yet? … i expect it to able to do
that and do sync all existing all rigs."

## The verdict (source-checked before any code)

**NO — the capability did not exist.** Evidence at the ask:

- `cargo refine sync` carries APPLIED fixes only: `PayloadRow` =
  shape_id / lint_key / domain / rejected / shape / fix / direction —
  trajectory rows over the v4 signed payload (`src/kat_sync_payload.rs`).
  Zero references to the misses tree anywhere in the transport modules.
- `cargo refine misses` printed the queues read-only, local-only:
  rustc per-code (evolve `.refine/misses/`), per-domain frontier,
  rescue band, corpus-gap / compose-screen / behav intake — every lane
  writes under the scanned repo's `.refine/misses/`, gitignored, per-repo.
- The fixed half IS fleet-wide (sync → service → corpus lease back);
  the unfixed half never crossed a rig boundary.

## What landed (T1 — the file-plane exchange, v1)

`src/misses_sync.rs` (ungated — every build) + the CLI:

- `cargo refine misses --export <file|->` — one JSONL bundle of the whole
  queue tree: header (kind/version/origin_root/created/files/rows_blake3)
  + one row per file (relpath from `.refine/`, blake3, bytes, content).
  `-` = stdout; the identity banner suppresses itself in pipe mode (the
  `--dump-*` law — a downstream parser must never see it).
- `cargo refine misses --merge <file|->` — verify EVERY row's digest AND
  byte count BEFORE anything writes (a tampered bundle is unusable, never
  partially applied); fail-closed path law (relative, under `misses/`,
  no `..` — an illegal row refuses the WHOLE merge); idempotent re-merge;
  same-relpath-different-bytes = counted CONFLICT, never overwritten.
  `-` = stdin, so a rig crosses directly:
  `ssh rig 'cd repo && cargo refine misses --export -' | cargo refine misses --merge -`
- `--export` under the misses verb rides the sync flag field (one parser
  arm, two consumers — the combination law lives in the post-parse
  validation, widened to `sync | misses`).

## Gates

- 7 module tests (round-trip + idempotence, tamper refuses-and-writes-
  nothing, illegal path refuses whole merge, conflict never overwrites,
  honest zero, non-UTF-8 refuses export, foreign kind/version refuse).
- CLI parse gate `misses_exchange_flags_parse_and_stay_standalone` (9/9 in
  the verb table posture).
- clippy `-D warnings` at armed / no-default / default postures — clean
  (6 mechanical findings fixed via `cargo refine fix`, 1 manual
  cast_possible_truncation → `usize::try_from`).
- e2e on this box: export 12 rows / 9,197 B → pipe merge into a fresh git
  repo (12 merged) → reverse merge back (12 already present, 0 conflicts).

## Deliberately out of scope (the follow-ups)

- **T2 — the service lane — DONE + LIVE 2026-12-28** (riir-dapps
  issues 179+181, worker `d54f7c9f` on gen2): `POST|GET /points/misses`
  behind the points plane's Ed25519 account-key signature ladder (the
  join/contribute auth — ZERO provisioning; the original bearer
  posture assumed a KAT-flavored secret that never existed on gen2 and
  was the wrong axis per Proposal 025 Posture C anyway). **LIVE
  PROVEN**: `--push` stored 12 rows on the service; `--pull` merged the
  fleet set back (12 already present) — signed by the owner's current
  key after the stranded-binding fix (dapps 181).
- **T2c — the join-UX fix** (2026-12-28, refine `0906b0e1`+`6c8b49a06`):
  the join verb's P2-era fallback sentence masked typed server refusals
  (the owner's `identity_taken` sat behind "recorded locally…" for
  weeks); typed refusals now render their remedy. The stranded-binding
  root cause + the remedy options: dapps issue 181 (owner-gated).
- **T3 — the fleet sweep runner**: amo/bmo pull develop + rebuild,
  then every rig runs `misses --push`/`--pull` — the queues converge
  through the service with no ssh.
- **T2b — DONE** (this landing): the client flags were pulled forward
  from sugar to requirement the moment the server swapped to the
  signature gate (curl cannot sign).
