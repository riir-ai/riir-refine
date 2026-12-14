# Issue 279 — i274 re-open: shape-free signature re-scoring of the frozen bench-184 corpus (pre-registration)

**Status:** Open — pre-registration filed BEFORE any scoring run, per bench 184's re-open bar ("a NEW pre-registration naming the metric change — never a retune of this run"). Scoring-only over the committed reply corpus; no new LLM cells; no corpus mutation; the descriptions freeze law holds; 242's T1 hosted leg untouched (still owner-gated).
**Claimed:** zed-9bfe24de@amo, 1797215684, expires 2026-12-16T02:34:44+00:00
**Claim scope:** the shape-free seam columns (additive) + one re-scoring pass over the committed corpus + the bench-188 record + adjudication under the bars below. Nothing else changes.

## Background (the diagnosis this resolves)

Bench 184 (60-cell subagent rebuild arm, T2+T3+T4): desc 0/30 alpha/strict MATCH vs ctrl 10/30, delta -33.3, UNDECIDED-shape desc 20 / ctrl 12, UNDECIDED-signature desc 5 / ctrl 3, T4 INCONCLUSIVE (UNDECIDED >20% both arms). Recorded diagnosis: the seam (alpha normalize_source equality OR strict byte equality) measures structural convergence to the authored fixture; the description arm — which never saw the fixture — cannot converge structurally by design, so the delta priced the metric's rigidity, not description fidelity.

## The metric change (named, per the re-open bar)

Two additive shape-free columns computed from the existing public-item-contract surface (item_signatures — the same lines pinned into BOTH arms' prompts), both parse-level text metrics: deterministic, compile-independent, zero LLM calls:

1. **alpha_sf (primary)** — signature-SUBSET: every non-empty signature line of the authored fixed arm appears among the redraft's item-signature lines. The redraft may add private helpers; it may not drop or rename the authored public surface.
2. **alpha_sf_exact (secondary)** — exact equality of the full signature strings. Breaks under the Mutated replay marker (keeps the every-column-breaks falsifier honest).

The existing alpha/strict columns, ArmVerdict, and all seam semantics are UNCHANGED — additive only, so the re-run's frozen-seam columns double as the validity gate against bench 184's T3.

## Bars (pre-registered NOW, before any run)

Per-arm rates over the 60 committed cells; denominator = replies that parse as Rust (fence-refusals and unparseable replies disclosed and counted, excluded from rates):

- **kill**: delta_sf = desc% - ctrl% < 10 → the shape-free seam ALSO closes the arm negative: the descriptions carry no measurable re-derivability signal beyond the buggy-module baseline even shape-free. The rebuild arm closes (bench record carries the verdict; this issue removed at landing per the issue law).
- **pass**: delta_sf >= 10 AND exact one-sided sign test on discordant pairs p <= 0.10 → the fidelity claim revives under the sf seam; a follow-up pre-registration decides any promotion.
- **inconclusive**: sf-unparseable > 20% in either arm → INCONCLUSIVE again, census recorded.
- **Validity gate**: the re-run's frozen-seam columns (alpha/strict/verdict) must reproduce bench 184's T3 headline (desc 0/30 MATCH, ctrl 10/30 MATCH, undecided census at tolerance) — a mismatch = fixture drift since 12-11 → run VOID, disclosed, no adjudication.

Report-only regardless of outcome: no promotion, no retirement of the 242 descriptions (the freeze law holds). Toolchain + commit pins recorded in the bench record.

## Corpus of record

.benchmarks/184_i274_reply_corpus.tar.xz (blake3 2f968055e4193ea320c5e2a70410606ce7814ff4374ee0b18a7b9e324bd324f1) — verified before unpack; the reply files are the writers' verbatim outputs (digests beside the bench-184 record).

## Routing note

The predecessor lane's boss work order 01a27255-ea73 (filed under a false workspace-block premise — sibling-repo writes verified working this session) is SUPERSEDED by this direct claim; no boss re-fire needed.
