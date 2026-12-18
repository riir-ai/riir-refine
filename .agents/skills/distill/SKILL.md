---
name: distill
description: Verdict workflow for evaluating external code sources (GitHub repos, crates, kernel libraries, benchmark suites, perf articles) as mining candidates for riir-refine's rule corpora — kernel_opt, rust_perf, clippy_lints, sec, and future domains (wasm, ...). Use when the user asks whether a repo/crate is a good distill source or mining candidate, before opening a mining batch on an external source, when deciding which domain a source routes to, or when grading rule candidates and estimating batch yield. Enforces corpus dedup grep, domain routing, decision-content testing, GOAT candidate identification (two failure classes — domain-unbenchable is an annotation, pattern weakness is MARGINAL), the product-coverage axis for famous-lib families, the procedure axis for authoring agent skills from sources (skill.md stacking), and honest WIP/provenance caveats.
---

# Distillation-Source Verdict Workflow — riir-refine Mining

Does for CODE SOURCES what `research` does for papers: a disciplined verdict — worth mining? which domain? which candidates? what falsifies? Units of value: a **corpus rule** (named pattern + bounded fix-space) and, when Axis 4 fires, an **agent skill** — never a summary of the source.

**Reference files** (same dir; read on demand — they keep this file loadable):
- `examples.md` — four canonical worked examples (thermite / dial9 / penthera / Astra). Read before your first verdict; re-read when a borderline call matches one.
- `history.md` — the miss behind each law. Read for the WHY; laws stand without it.

## When to use

- "Is `<repo/crate>` a good distill source / mining candidate?"
- Before opening a mining batch on a NEW external source (in-repo mining of approved sources = the `riir-refine` skill, not this).
- Deciding domain routing; grading rule candidates + batch yield; seeding a proposed future domain.
- Clone sources into `.raw/` for grep; `rm` when done (§Full-source access).

NOT for: in-repo hazard audits of mined files, proposer bug fixes, clippy fix sweeps, paper distillation (`research`).

## Domain routing

| Domain | Accepts | Rejects / reroutes |
|---|---|---|
| `kernel_opt` | CubeCL/WGSL/CUDA/Metal kernel patterns, host-orchestration around GPU, measured-GOAT distillations. riir-gpu file-mining frontier CLOSED | CPU SIMD / generic Rust → `rust_perf` |
| `rust_perf` | simd, allocation, layout, concurrency, arithmetic, iterators, dispatch, caching, io, bevy, wasm | GPU kernels → `kernel_opt` |
| `clippy_lints` | Parse-only provable lint shapes | Perf patterns |
| `sec` (LANDED, Batch 258) | Transcribed security CLASSES with a Rust-shaped bounded fix-space — web-trust (CORS/JWT/cookies/egress/path-join/wire), crypto hygiene, input validation, unsafe/FFI hygiene; ANY source language (transcription law); suggestion-grade, NotBenchable-by-domain | Posture with no Rust code shape → skill-checklist material; secrets-in-code → scanner lane, never corpus |
| Future (`wasm`, ...) | DOES NOT EXIST YET | A source whose ONLY home is unlanded is NOT mineable today — recommend opening it (Proposal + `HealDomain` extension per Plan 001) and state the gap; never pretend it exists |

**Transcription law — source language is never a gate.** Accepts names the RULE's Rust shape, not the SOURCE's language; fixtures are always our own Rust reproductions. Precedents: sec rules from a pure-Markdown audit; dial9 3 tokio rules from a blog; penthera (Node/TS, zero `.rs`) graded YES B−. ⛔ "Zero `.rs` files" is NEVER a kill. Kill questions: does the CLASS have a bounded fix-space + regime conditions, and can WE author the Rust fixture? Both yes → transcribe; either no → drop, reason recorded.

**Routing thumb:** CPU SIMD libs → `rust_perf` simd · GPU shader/kernel → `kernel_opt` · lint shapes → `clippy_lints` · a landed perf fix we can re-measure → measured-GOAT distillation, any domain. LANGUAGE routes nothing.

**Frontier:** live intake = (a) `rust_perf` external sources, (b) measured-GOAT distillations, (c) new-domain proposals. A "mine this GPU repo file-by-file" verdict must check the mining queue snapshot first.

## Pre-flight — MANDATORY

1. Read `.distill/001_mining_queue_snapshot.md`. ⛔ Snapshot counts are CLAIMS — re-derive the live rule count from `src/domains/<domain>/corpus.rs` at verdict time + check `git log --oneline -5 .distill/` for commits since the snapshot. Same LIVE-STATE check for every sibling citation: `git log --follow` an issue/plan + confirm the file on disk before calling it OPEN or blocked.
2. Grep the target corpus file for taxonomy + current rule count.
3. Falsification history: coordinator verification kills ~50% of seeds; recent batches land 1-3 rules; yield > ~5 needs extraordinary evidence.

## Source inspection

R1 (parallel): structure fetch (2-3 levels) + web search (what/crates.io/maintenance). R2: `Cargo.toml` + `lib.rs` + the 3-5 files whose NAMES carry mechanism (`divider.rs`, `dp.rs`, `policy.rs` heuristic); non-Rust sources use their own manifest + entrypoint + mechanism-named files (protocol language-agnostic; FIXTURES always Rust). R3: dedup greps.

Checklist:
- **Release profile** — `opt-level = 3`/`lto`/`codegen-units = 1` = they benchmark. Cite it.
- **Completeness** — README, `todo!()` density, `#![allow(unused)]`. WIP *modules* unmineable; *completed modules in a WIP repo* mineable. Grade at MODULE level.
- **Provenance chain** — port of a known technique? Cite BOTH port and upstream (upstream holds the deeper variants).
- **Maintenance** — stars/last commit = provenance note only, never the grade.
- **Upstream state (P113)** — per fix-shaped lead, one `git log -S<token>`/blame at the pin BEFORE grading: ABSENT = open fix space (outbound-PR eligible); PRESENT = their landed decision (decision content only, never a PR). Unchecked = ungraded lead.
- **Unread files** — mark "unverified — re-read at mine time"; never grade an unread file.

### `.raw/` clone (ephemeral, `rm` when done)

```bash
git clone --depth 1 https://github.com/<org>/<repo>.git .raw/<repo>
git -C .raw/<repo> rev-parse HEAD   # PIN sha + license in the verdict BEFORE deleting
```

1. `riir-refine/.raw/<repo>/` (gitignored) — scratch; never committed, never a sibling/dep target.
2. **Pin before verdict** — record `@ <full-sha>` + license BEFORE deleting; quotes vs an unpinned checkout are worthless.
3. **Read-only** — copy out for patch experiments.
4. **Grep hygiene** — `.raw` stays OUT of dedup/pre-flight grep scopes over `riir-refine/src/`.
5. **Cleanup is part of the batch** — committed ⇒ `rm -rf .raw/<repo>`; live `.raw/` after landing = unfinished batch. Stale `.raw/` on resume = UNTRUSTED, delete + re-clone at the pinned sha.
6. **Shallow unless history-mining**; `--filter=blob:none` for very large repos.

## Dedup gate — MANDATORY

Per candidate, grep `riir-refine/src/` under BOTH vocabularies: the source's term (`divider`, `double pump`) AND the corpus's operator name (`invariant multiplication`, `register pairing`). Zero hits both = passes (record one evidence line per pattern); a single hit is a LEAD — read it before calling duplicate.

## Decision-content test — the #1 kill reason

Candidate = **named pattern + bounded fix-space + regime conditions** (applies-when AND not-when).

- KEEP: two-regime shapes (constant-vs-dynamic divisor, sparse-vs-dense, lane-local-vs-cross-lane) — the corpus's favorite.
- KEEP: placement decisions (fold-at-gather vs fold-at-upload; branchful vs branchfree).
- KILL: ambient structure (type boilerplate, import org, macro plumbing, "uses const fn", API surface).
- KILL: positive instances of existing rules (the file IS rule N) — hazard-filing material at most.
- **FOLD — upstream-state check (P113):** every fix-shaped lead grades ONLY with its upstream-state proof at the pin: ABSENT = open fix space (outbound-PR eligible) · PRESENT = their OWN landed decision (decision content ONLY, never a PR). One grep per lead; the batch authoring re-checks (verdict and authoring can be days apart).
- KILL/ANNOTATE: monitor-shaped candidates presupposing a STATEFUL host (drifting rates, sloping values) against a feed-forward/exact target — no mutated host state ⇒ unreachable-in-regime.

## GOAT candidate identification

Name the single strongest benchable candidate; test against:
1. **Benchable** on an existing validator (rust_perf → perf-bench Pareto + alloc-count axis; kernel_opt → measured-GOAT shape).
2. **Exact semantics** — integer → bit-identical G1; float → tolerance strategy stated up front.
3. **Magnitude story** — mechanism-level cycle/instruction/alloc argument (hw div 20-40+ cycles vs mul+shift ~5), not "probably faster".
4. **Deterministic** — no timing-dependent verdicts.

No candidate passes all four ⇒ record WHICH criterion failed and WHY before grading — two failure classes grade differently (`history.md`, `examples.md` §dial9):
- **C1 fails for a DOMAIN reason** (win metric lives outside any validator host — tokio fairness, bevy pacing, wasm FFI) ⇒ per-rule ANNOTATION (`NotBenchable`, `bench_spec: None`), NOT a demotion. Corpus lands suggestion-only decision-content as first-class (Batch 136 precedent). Grade on decision content × novelty × dedup × yield — verdict can be YES.
- **C2–4 fail** (or C1 pattern-level) ⇒ weak pattern: MARGINAL as corpus batch at best — then run Axis 2 before recording; corpus-MARGINAL can still be the session's best verdict via lane mapping.

⛔ A domain-level limitation never demotes a source — only source-level properties can (thin decision content, dedup collisions, unreachable code).

## Axis 2 — lane-intel (MANDATORY second output, perf-relevant sources)

Corpus grade ≠ "does this move an open perf lane?" — a corpus-MARGINAL source can carry the session's most valuable lane intelligence. BEFORE recording:
1. League scoreboard `../riir-ai/.docs/09_performance/perf_rematch_league.md` — which rows FAIL, by how much.
2. Grep open issues for the source's mechanism keywords (`../riir-ai/.issues/` M3/GPU lanes; `../riir-react/.issues/` GUI-automation/motor/input).
3. Source-shelf `../riir-ai/.docs/09_performance/*sources*.md` — a named-unmined-lead row at this family = STRONG prior.

If mapped, the verdict MUST produce — regardless of corpus grade:
- A dated lane-intel line in the queue snapshot: mapped lane + issues, source deltas vs our measured-negative config, what is NOT transferable (each with its measured negative), offered follow-up.
- A recommendation to file/update the target issue (config deltas, pin sha) — the verdict names file + content, never edits sibling issues itself.
- Absolute-numbers caveat: tok/s on different silicon/model/quant is NOT headroom evidence — same-box league cells only.

Corpus-MARGINAL + lane-mapped = valid combined verdict (lane artifacts, NOT a batch). A C+ grade never suppresses a mapping; a mapping never inflates the grade.

Source-class note: serving-recipe / measured-config repos (env-gated patches, JSON tuning tables, bench JSONs) are corpus-MARGINAL by construction — value = the QUALIFIED CONFIGURATION; grade on the lane axis; mine only a component that survives dedup as a new rule.

## Axis 3 — product-coverage (MANDATORY third output)

`cargo refine` ships publicly; famous-lib coverage (tokio, rayon, serde, regex, bevy) is a first-class corpus goal — a 3-rule tokio family vs tokio's real surface is a PRODUCT GAP. BEFORE recording:
1. Which ecosystem libs do the patterns live in?
2. Grep the corpus for that lib's family size.
3. A SMALL family on a top-tier lib = COVERAGE GAP — a seeding source can grade YES on decision content with zero lane mapping and no benchable GOAT. An ISSUE-LEDGER zero is never a surface fact (our repos run these libs; rules fire at home).

When fired, the research note MUST name the family's **follow-up pool** (canonical upstream sources per lib) with an accumulation clause: pool sources read before the batch window fold into the same batch.

A lane-intel zero never suppresses a coverage YES; coverage never inflates a weak grade — grades count rules, axes set priority/continuation.

**Self-evolve tiering + ungoat (owner directive):** batches feeding self-evolve surfaces (`self_evolve.rs`, `tier_guard.rs`, escalation chain, freeze tables) tier FIRST when a source feeds several domains equally. **Ungoat:** a candidate FAILING its gate at landing is DEMOTED in the landing commit — grade struck, tier → Withdrawn, queue line updated; same-commit act, never deferred. Every batch plan carries its proof path (fixture + falsification arm + pre-registered gate) BEFORE the first corpus edit — none ⇒ annotation, not a graded rule.

## Axis 4 — procedure (skill.md stacking)

Does the source carry a **repeatable procedure an agent would follow under a named trigger**? YES → author/amend a SKILL.md; NO → note only.

- **Amend first, create second:** procedure overlapping a standing skill's trigger ⇒ SECTION APPENDED there (block + gates under the existing trigger). New `SKILL.md` only when NO trigger overlaps. Grep names + descriptions across standing skills at authoring (counts rot). One new skill per source max.
- **Kill rule — ALL of:** (1) named trigger unclaimed by a standing skill (cite the two nearest BY TRIGGER TEXT, never title); (2) ≥ 3 ordered steps; (3) ≥ 1 gate that can fail (refuse/stop/report). Less ⇒ a note in the queue row.
- **Separation law:** skill stack lives APART from the corpus — different consumer, dedup surface, gates; never counted in rule pins. A source may yield both. Note = RECORD, skill = DRIVE — a skill restating its note is a duplicate; kill.
- **Leakage ordering:** source protocol tuned on its own benchmark (iterative full-test feedback, inspected queries) ⇒ the skill FLIPS the order — leakage gates FIRST: freeze the holdout split before deriving features; no structure keyed on test queries; no prior keyed on row position; dev-split-only aggregate feedback. Cite `grammar-not-answers` (riir-reflex) as GOVERNING. Transcribe the procedure, never its contaminated protocol.
- **Routing:** owning repo `.agents/skills/<name>/`; fleet-global craft → `katgpt-rs/.agents/skills/` (global via `~/.agents/skills` symlink); domain-bound → owning repo. Descriptions colon-free (Zed parser law). Provenance line cites source + pin; transcribe, never paste source wholesale.

## Verdict format — in conversation

1. **Verdict line** — YES/NO/MARGINAL + grade, PLUS lane-intel when fired ("MARGINAL C+ corpus / LEAGUE INTEL HIGH"), PLUS product-coverage ("YES B− corpus / no lane mapping / seeds the tokio family"), PLUS procedure ("... / procedure YES").
2. **Domain routing** — target corpus + category, naming the tempting WRONG domain.
3. **Axes** — lane mapping (lane + issues, transferable vs not, each with measured negative, follow-up); coverage (family size, gap, follow-up pool — pool lives in the note); procedure (amend into WHICH skill else new SKILL.md, dedup vs two nearest by trigger text, leakage flip).
4. **Ranked candidate table** — pattern | file | grade | notes, Drop rows included. Every fix-shaped row carries `UPSTREAM: absent/present at <pin>` — without it the row is ungraded (P113).
5. **Yield estimate** — rules landing after ~50% coordinator falsification.
6. **Honest caveats** — WIP, provenance, maintenance, narrow consumer base, unread files.
7. **Bottom line** — "mine as one batch (next number), lead with `<GOAT rule>`" + queue offer; or lane-intel follow-up; or family-seeding pool on a MARGINAL grade.

## Verdict gate — EVERY verdict negotiates BEFORE recording

**Every** verdict — YES, MARGINAL (± lane mapping), NO — runs research skill §5's delegated-owner negotiation (`request_verdict`, `#Verdict: AGREE/REVISE`; Summary = paraphrase, pinned one-sentence claim, per-track verdict, dedup evidence, 2–3 closest cousins, weakest points named by you) BEFORE recording:

- **YES** → negotiate before/with the filing commit; session id in research note + queue row.
- **MARGINAL + lane-intel line** → negotiate BEFORE the line commits; session id in the queue line.
- **NO / conversation-only** → negotiate BEFORE delivery; session id quoted in the verdict line.

**No "docs-only recording" exemption** — conversation-only is a RECORDING POSTURE; the deadline is the recording act, whatever medium. (Founding miss: `history.md` — the late gate caught an order-blind pre-registered axis in already-filed artifacts.)

Reviewer scope at every grade: graded verdict, routing, dedup evidence, ranked table grades + falsifiers, lane-intel claims (live-state verified), pre-registered gates/bars — plus, when the act authors/amends a skill: the procedure verdict, its dedup pass, the leakage flip. Every condition folds into the recording act, session id recorded.

## Recording the verdict

Gate first, always.

- **NO / MARGINAL, no lane mapping** → conversation only. No files, no queue entry.
- **NO / MARGINAL, WITH lane mapping** → lane-intel line in the queue snapshot (committed, `docs:`) + issue-filing recommendation in that line. No note, no plan, no batch. Procedure axis fired ⇒ skill artifact rides the same commit (YES item 4).
- **YES** (any B-band; C-band YES = same artifacts + explicit weak-grade caveat — the letter informs, the STATUS records) → same commit:
  1. One line in `.distill/001_mining_queue_snapshot.md`.
  2. `.research/` note — repo research-note shape, `**Status:** DISTILLED — pending owner decision` (vocabulary: RECORD / DISTILLED / NEGATIVE), born-complete, no checkboxes, numbered per `.research/.highwater`; records source URL, inspection date, provenance chain, ranked table, dedup evidence, caveats, queue slot.
  3. Batch plan `.plans/NNN_*.md` (next number per `.plans/.highwater`, re-scan at write) BEFORE any corpus edit. `- [ ]` tasks: dedup re-verification, entry authoring, standing gates, count pins, GOAT (G1/G2/G3 + retrieval floors), research note, docs/AGENTS/queue updates, commit+push. `[x]` done, `- [-]` defer + reason.
  4. Procedure axis fired (ANY grade) ⇒ skill artifact, amend-first per Axis 4, same commit, verdict-gate session id beside the provenance line.

## Constraints (non-negotiable)

- Fixtures are ORIGINAL minimal reproductions — never paste external source into `buggy_code`/`fixed_code` (license hygiene + binary-only distribution).
- **Ported numeric algorithm ⇒ exhaustive equivalence gate** (e.g. all divisors 1..=4096 × boundary + LCG numerators vs hardware `/`) before landing — casual tests miss subtle wrongness (Batch 59: `history.md`).
- WIP sources: snapshot/quote at mine time (siblings drift); completed modules only.
- Unlanded domains need Proposal + `HealDomain` extension first — recommend, never assume (`sec` IS landed; route, never re-propose).
- Large sources: 2 subagent lanes by module tree, disjoint scopes; coordinator verifies every CRITICAL reachability claim with its own grep (a subagent's failed grep ≠ absence).
- **Plan-first:** a YES proceeding to implementation opens its plan BEFORE the first corpus edit; no plan = process defect, recorded honestly.
- **Skill hygiene + loadability:** skills transcribe PROCEDURE, never paste source; amend-first; ≤ 1 new skill per source; colon-free descriptions; fleet skill gates apply (80 KB ceiling). ⛔ Keep every SKILL.md lean enough for Zed's main-prompt injection — split reference material (examples, provenance) into sibling files read on demand; this skill is the precedent (its 40 KB SKILL.md was truncated at load 2026-12-18).
- Commit queue update + research note in the same unit, `feat:`/`docs:`, on `develop`.
