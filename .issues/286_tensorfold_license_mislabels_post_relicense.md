# Issue 286 — tensorfold license mislabels: MIT rows cite post-relicense pins (Apache-2.0 from 0.6.0)

**Status:** OPEN — filed by the Batch 521 lane (zed-3ed34f39@amo, 2026-12-14) from the verdict-gate r1 condition (session `0545977d`, AGREE-with-conditions); repair routed, not executed this pass
**Claimed:** zed-93aa9c7f@amo, 1797226487, expires 2026-12-16T06:00:00Z

## The finding

The corpus's tensorfold (`ashhart/tensorfold`) license labels are MIXED — some rows cite MIT,
others Apache-2.0 — and the upstream repo RELICENSED: commit `e3ac0eaad`
"chore: Apache-2.0 from 0.6.0" flipped the root LICENSE from MIT to Apache-2.0 at v0.6.0.

First-hand census this pass (clone `.raw/b521-tensorfold` @ HEAD `cbb2e25b`, pin `fb7791df`,
before teardown): **every corpus pin checked is a DESCENDANT of the relicense commit**
(`merge-base --is-ancestor e3ac0eaad <pin>` → POST for all of: `acd0b6eb` [B519],
`a9e419cc`, `cf947754` [B518], `43c8ef2f` + `48e866eb` + `8b234359` [B520 + B521],
`52fd096b` + `64cbf11a` [B521], `a34917a6` [B507], `1d7b33ca` [B507],
`2dffc954`, `4f8135e8`, `c4646171` [v0.6.0 itself]).

⟹ **The MIT labels on those rows are factually wrong at their pins** — not a
"legitimate at-its-pin" case. The transcription law's license claim is part of the
rule metadata; wrong labels propagate into any future outbound-PR/licensing decision.

Corpus state (grep census, `tensorfold @ <sha>` + adjacent license label):
- Rows already correct: ~18 hits cite `c4646171 (v0.6.0, Apache-2.0)` / `4f8135e8, Apache-2.0` / `6a62797e (Apache-2.0)`.
- Rows carrying MIT at POST-relicense pins: `acd0b6eb, MIT` [B519 entries_gpu_199 + entries_167],
  `a9e419cc, MIT`, and the B520 landing-row text (`43c8ef2f MIT` / `48e866eb MIT` — the LANDING ROWS
  in `.distill/001` + AGENTS.md chain comments, which are historical records), plus scattered
  `MIT` labels inside `gpu_01:800`, `gpu_138`, `gpu_196`, `gpu_198` (the verdict reviewer's grep;
  mine adds the B519/B520-era rows).
- Unknown-label rows (no license label adjacent to the cite — acceptable, repo-level default
  applies): the majority of bare `tensorfold @ <sha>` cites.

## The fix (routed, not this pass)

Mechanical sweep: for every corpus file + chain comment citing a tensorfold pin with `MIT`,
verify the pin against `e3ac0eaad` ancestry and relabel `MIT` → `Apache-2.0` (one commit,
the pins' license facts re-verified at each cite via a fresh shallow clone or the GitHub API).
The `.distill/001` LANDED rows + AGENTS/README chain comments carrying `tensorfold @ <pin>, MIT`
are HISTORICAL records of their batches — relabel there is optional (the landing-row text is the
batch's own provenance; prefer a per-file sweep of the LIVE corpus metadata
(`src/domains/*/corpus/*.rs`) + the count-web heads, leaving historical rows as-is with this
issue as the correction of record).

## Provenance

- Verdict gate r1 session `0545977d-6e3b-4909-92b4-6e31c19f84e5` (2026-12-14): AGREE with
  conditions — the license re-audit issue was its Q3 condition.
- B521's own three tensorfold cites are Apache-2.0 first-hand at the pin (correct at birth).
- The clone `.raw/b521-tensorfold` may be torn down after this issue lands (the ancestry facts
  are recorded above; a re-clone at `fb7791df` reproduces them).

Plan 497 / Batch 521 (the 12-14b staged remainder pool) carries this issue's filing in its
landing commit.
