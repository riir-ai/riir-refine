---
name: distill
description: Verdict workflow for evaluating external code sources (GitHub repos, crates, kernel libraries, benchmark suites, perf articles) as mining candidates for riir-refine's rule corpora — kernel_opt, rust_perf, clippy_lints, sec, and future domains (wasm, ...). Use when the user asks whether a repo/crate is a good distill source or mining candidate, before opening a mining batch on an external source, when deciding which domain a source routes to, or when grading rule candidates and estimating batch yield. Enforces corpus dedup grep, domain routing, decision-content testing, GOAT candidate identification (two failure classes — domain-unbenchable is an annotation, pattern weakness is MARGINAL), the product-coverage axis for famous-lib families, the procedure axis for authoring agent skills from sources (skill.md stacking), and honest WIP/provenance caveats.
---

# Distillation-Source Verdict Workflow — riir-refine Mining

This skill does for CODE SOURCES what the `research` skill does for papers: a disciplined verdict on whether an external source is worth mining, which domain it feeds, what the rule candidates are, and what will falsify. The units of value are a **corpus rule** — a named pattern with a bounded fix-space — and, when the procedure axis fires, an **agent skill** — a repeatable procedure an agent can execute — never a summary of the source.

## When to use

- The user asks "is `<repo/crate>` a good distill source / mining candidate?" (canonical case: raygon-renderer/thermite, 2026-08-18).
- Before opening any mining batch on a NEW external source (already-approved in-repo mining is the `riir-refine` skill's workflow, not this one).
- Deciding which domain a source routes to (the CPU-SIMD-vs-kernel_opt trap).
- Grading individual rule candidates + estimating realistic batch yield.
- A future domain is being proposed (wasm, ...) and the source would be its seed.
- Do git clone to ./raw for grep while ditill and rm when done.

Do NOT activate for: in-repo hazard audits of already-mined files, proposer bug fixes, clippy fix sweeps, or paper distillation (that is `research`).

## The domains — routing table

| Domain | Corpus | Accepts | Rejects / reroutes |
|---|---|---|---|
| `kernel_opt` | GPU kernel rules (`src/domains/kernel_opt/`, corpus COMPLETE for riir-gpu files since Batch 51) | CubeCL/WGSL/CUDA/Metal kernel patterns, host-orchestration around GPU, measured-GOAT distillations of landed fixes | CPU SIMD → `rust_perf`; generic Rust → `rust_perf` |
| `rust_perf` | CPU hot-path rules (`src/domains/rust_perf/`) | simd, allocation, layout, concurrency, arithmetic, iterators, dispatch, caching, io, bevy, wasm categories | GPU kernels → `kernel_opt` |
| `clippy_lints` | Structural lint fix patterns | Parse-only provable lint shapes | Perf patterns |
| `sec` | Security-pattern rules (`src/domains/sec/`, 19 rules — LIVE since Batch 258 / plan 262) | Transcribed security CLASSES with a Rust-shaped bounded fix-space — web-trust (CORS/JWT/cookies/egress/path-join/wire), crypto hygiene (dep-gated swaps), input validation, unsafe/FFI hygiene; source may be ANY language (the transcription law below); suggestion-grade entries, NotBenchable-by-domain (the dial9 split) | Architectural posture with no Rust code shape (session/auth architecture, rate-limit policy) → skill-checklist material; secrets-in-code detection → the scanner lane, never corpus |
| Future (`wasm`, ...) | **DOES NOT EXIST YET** | — | A source whose ONLY home is an unlanded domain is NOT mineable today. The verdict may RECOMMEND opening the domain (Proposal + `HealDomain` trait extension per Plan 001), but must state the gap explicitly — never pretend the domain exists. |

**The transcription law — source language is never a gate (added 2026-10-26, the penthera miss).** The `Accepts` column names the RULE's Rust shape, never the SOURCE's language. Fixtures are ALWAYS our own original Rust reproductions (Constraints), so a source in ANY language is mineable in any domain whose class carries Rust-shaped decision content. Precedent chain: B258 landed 3 sec rules from a pure-Markdown audit procedure (cloudflare/security-audit-skill — zero Rust in the source); dial9 landed 3 tokio rules from a blog; penthera (Node/TS, zero `.rs`) graded YES B− with 3 transcription candidates (Research 329 / Plan 295). The founding failure: penthera's first pass graded NO on "no Rust surface to transcribe" — a gate that exists NOWHERE in this skill; the Accepts columns' Rust-shaped wording invited the misread. ⛔ "Zero `.rs` files in the source" is NEVER a kill. The kill questions are unchanged: does the CLASS have a bounded fix-space + regime conditions, and can WE author the Rust fixture? Both yes → transcribe. Either no → drop, with the reason recorded.

**Routing rule of thumb:** CPU SIMD tiering/polyfill libraries → `rust_perf` simd. GPU shader/kernel code → `kernel_opt`. Lint-shaped fix patterns → `clippy_lints`. A source landed a perf fix we can re-measure → measured-GOAT distillation (B49/B52/B54/B55 precedent), any domain. The source's LANGUAGE routes nothing — any-language sources transcribe into whichever domain owns their class shape (the transcription law above).

**Domain-complete state awareness:** the kernel_opt riir-gpu file-mining frontier is CLOSED. Live intake paths are (a) `rust_perf` external sources, (b) measured-GOAT distillations, (c) new-domain proposals. A verdict proposing "mine this GPU repo file-by-file" must check the mining queue snapshot first.

## Pre-flight — MANDATORY before any verdict

1. Read the mining queue snapshot in `riir-refine/.distill/001_mining_queue_snapshot.md` (corpus counts, sibling-blocked files, active frontier).
   ⛔ **Snapshot counts are claims, not facts (2026-10-31):** sibling sessions land batches continuously — re-derive the live rule count from the domain `corpus.rs` at verdict time and check `git log --oneline -5 .distill/` for commits since the snapshot's last update. The same LIVE-STATE check applies to every sibling citation: before calling another repo's issue/plan OPEN or blocked (lane-intel step 2), `git log --follow` it for a close commit and confirm the file is on disk — the Research-485 arc filed three wait-gates on an issue a sibling session had already implemented and closed, and one full verdict round paid for it.
2. Grep the target domain's corpus file (`src/domains/<domain>/corpus.rs`) to know the category taxonomy + current rule count.
3. Internalize the falsification history: coordinator verification kills ~50% of seeds (ambient structure, dedup, wrong regime, unreachable code). Recent batches land 1-3 rules. Yield claims above ~5 rules need extraordinary evidence.

## Source inspection protocol

Parallelize round 1: repo structure fetch (2-3 levels deep) + web search (what is it, crates.io presence, maintenance) + nothing local yet. Round 2 after structure: read `Cargo.toml` + `lib.rs` + the 3-5 files **whose names carry mechanism** (`divider.rs`, `dp.rs`, `policy.rs` — the load-bearing heuristic). For a non-Rust source the equivalents are its own manifest + entrypoint + the mechanism-named files in ITS language (penthera: `package.json` + `cli.js` + `lib/rules/*.json`) — the protocol is language-agnostic even though the FIXTURE output is always Rust. Round 3: dedup greps (below).

Inspection checklist:

- **Workspace + release profile** — `opt-level = 3`, `lto`, `codegen-units = 1` in Cargo.toml means they benchmark their code. Good signal, cite it.
- **Completeness signals** — README presence, `todo!()`/`unimplemented!()` density, `#![allow(unused)]`, commented-out impls. WIP *modules* are not mineable; *completed modules inside a WIP repo* are (thermite: `divider.rs` complete while `thermite-special` was mostly `todo!()`). Grade at MODULE level, not repo level.
- **Provenance chain** — is it a port of a known technique? Cite BOTH the port and the upstream (thermite divider ← libdivide). The upstream often holds the deeper variant set; if mining the pattern, cite upstream for the math and the repo for the Rust shape.
- **Maintenance** — stars/last commit matter only for the provenance note, never for the grade. Patterns are timeless; abandoned repos still mine fine.
- **Upstream state (the P113 check)** — for each fix-shaped lead, one `git log -S<mechanism-token>` / blame at the pin BEFORE grading: ABSENT = open fix space (outbound-PR eligible); PRESENT = their landed decision (decision content only, never a PR). A fix-shaped lead graded without it is an ungraded lead.
- **Unread files** — anything that timed out or wasn't read gets marked "unverified — re-read at mine time" in the verdict. Never grade an unread file.

### Full-source access — clone into `.raw/` (ephemeral, `rm` when done)

Round 1/2 structure fetches go over the wire; **mining batches and byte-accurate verdicts need the full tree** — full-text grep, multi-file reads, quote verification against the exact commit. When inspection outgrows URL fetches, clone into `.raw/`:

```bash
git clone --depth 1 https://github.com/<org>/<repo>.git .raw/<repo>   # shallow unless mining git history
git -C .raw/<repo> rev-parse HEAD                                     # PIN this sha + license in the verdict BEFORE deleting
```

Rules (all mandatory):

1. **Location:** `riir-refine/.raw/<repo>/` (gitignored — a vendored upstream tree would be swept into sibling bulk adds and bloats the repo). Ephemeral scratch, never committed, never a sibling repo, never a Cargo/path dep target.
2. **Pin before verdict:** the verdict/note records `@ <full-sha>` + license BEFORE the clone is deleted — the sha is the provenance; the clone is throwaway (precedent: Batches 96–98 cite `antirez/ds4 @ 110afdd8…` / `PrismML/llama.cpp @ e311ed38f` with quotes "re-verified at mine time"). A beta-quality fast-moving repo makes the pin load-bearing — quotes against an unpinned checkout are worthless.
3. **Read-only.** Never modify files inside `.raw`; copy out for patch experiments.
4. **Grep scope hygiene:** `.raw` is NOT shipped substrate — it stays OUT of dedup-gate/pre-flight grep scopes over `riir-refine/src/` (a hit inside the clone is the source's own code, not coverage).
5. **Cleanup is part of the batch:** when the verdict/note/plan/queue line is committed, `rm -rf .raw/<repo>`. A landed batch with a live `.raw/` entry is an unfinished batch. On session resume, any stale `.raw/` entry is UNTRUSTED — delete and re-clone at the pinned sha; never verdict against a checkout whose commit you did not pin yourself.
6. **Shallow unless history-mining:** `--depth 1` default; full clone only when the task needs `git log`/diff archaeology — say so in the note. `--filter=blob:none` for very large repos with few read files.

## Dedup gate — MANDATORY before claiming any candidate is new

For EACH candidate pattern, grep `riir-refine/src/` under BOTH vocabularies:

- The source's own term (`divider`, `libdivide`, `double pump`, `target_feature`).
- The corpus's operator-name variant (`invariant multiplication`, `register pairing`, `cpu feature tier`).

Vocabulary translation is load-bearing — corpus concepts ship under rule_ids, not library names (same defense as the research skill's R296 lesson). Zero hits under BOTH vocabularies = passes. Record one line of evidence per pattern in the verdict. A single hit is a LEAD, not coverage — read the hit before calling it a duplicate.

## Decision-content test — the #1 kill reason

Every candidate must be a **named pattern with a bounded fix-space + regime conditions** (when it applies AND when it does not).

- KEEP: two-regime shapes (constant-vs-dynamic divisor, sparse-vs-dense read sets, lane-local-vs-cross-lane ops) — the corpus's favorite.
- KEEP: placement decisions (fold-at-gather vs fold-at-upload; branchful vs branchfree).
- KILL: ambient structure — type boilerplate, import organization, macro plumbing, "uses const fn", API surface area.
- KILL: positive instances of existing rules (the file IS rule N) — that is not a new rule; it may be a hazard filing instead.
- **FOLD — the upstream-state check (P113, the Research-362 founding miss):** every fix-shaped lead ("the repo should do X") grades ONLY with its one-line upstream-state proof at the pin — `git log -S<mechanism-token>` / blame in the `.raw` clone: **ABSENT** = open fix space (outbound-PR eligible) · **PRESENT** = their OWN landed decision (mineable decision content ONLY, never a PR). The miss: Research 362 graded sccache's `pre_exec`-disables-posix_spawn as the A-lead GOAT candidate — the mechanism was sccache's own landed fix at the pin (`mock_command.rs:269–282` + the `share_jobserver` opt-in flag), caught only because the wetrun lane re-derived the fix site in-source; the outbound-PR lane would have shipped a duplicate-of-their-own-code PR. Cost: one grep per lead at the already-open clone. The batch authoring step re-checks it (Protocol A, the riir-refine skill) — the verdict and the authoring can be days apart.
- KILL/ANNOTATE: monitor-shaped candidates whose regime conditions presuppose a STATEFUL host (drifting rates, sloping values, oscillating selection) when the target surface is feed-forward/exact — a fixture must reproduce the REAL host posture; no mutated host state ⇒ unreachable-in-regime (the stationary-surface category error, rethink Issue 047 round 1, 2026-10-31).

## GOAT candidate identification

The verdict MUST name the single strongest benchable candidate and test it against:

1. **Benchable** on an existing validator (rust_perf → perf-bench Pareto validator + exact alloc-count axis; kernel_opt → measured-GOAT distillation shape).
2. **Exact semantics achievable** — integer math → bit-identical G1 trivially; float → needs a tolerance strategy stated up front.
3. **Magnitude story** — a mechanism-level cycle/instruction/allocation argument (hardware div 20-40+ cycles vs mul+shift ~5), not "probably faster".
4. **Deterministic** — same input, same output, no timing-dependent verdicts.

If no candidate passes all four, record WHICH criterion failed and WHY before grading — the two failure classes grade differently (the 2026-09-17 dial9 correction; both grades preserved in Research 179):

- **Criterion 1 fails for a DOMAIN reason** — the win metric lives in a runtime the validator cannot host (tokio fairness/contention latency, bevy frame pacing, wasm FFI), so *no* rule from this domain can ever Pareto-bench. That is a per-rule ANNOTATION (`NotBenchable`, `bench_spec: None`), not a demotion: the corpus lands suggestion-only decision-content entries as first-class (**Batch 136 precedent — the Lattimore rayon blog distill landed 3 NotBenchable rules from a source with NO measured numbers**; the corpus's tokio/bevy/wasm families are built this way). Grade on decision content × novelty × dedup clearance × yield; the verdict can be YES.
- **Criteria 2–4 fail** (or 1 fails because the PATTERN is unbenchable while its domain siblings are not) — the pattern itself is weak: no exact semantics, no magnitude story, timing-dependent. That is MARGINAL **as a corpus batch** at best — say so, then run the lane-intel axis below before recording: a corpus-MARGINAL source can still be the highest-value verdict of the session when it maps onto an open perf lane (the qwen38-recipe precedent).

⛔ **A domain-level limitation must never demote a source — only source-level properties can** (thin decision content, dedup collisions, unreachable code). The retired veto reading ("no benchable candidate ⇒ MARGINAL") meant no tokio source could EVER grade YES while the corpus contained a tokio family graded in by earlier verdicts; that contradiction is the tell that the gate was misread.

## The lane-intel axis — MANDATORY second output (added 2026-09-05, the qwen38-recipe miss)

The corpus grade answers ONE question: "how many rules does this source feed riir-refine?" It does NOT answer "does this source move one of the workspace's OPEN perf lanes?" — and a source can be corpus-MARGINAL while its lane intelligence is the single most valuable thing in it. The qwen38-flash-6bit-m3-ultra-recipe verdict (2026-09-05) was graded C+/MARGINAL correctly on the corpus axis and simultaneously filed the owner-challenged finding — a production-qualified instance of the ANE-GDN configuration our own Bench 775/779 named as the sign-flip path for the open Issue 769 lane — as a conversation footnote. That was the miss this section exists to prevent.

**For EVERY verdict on a perf-relevant source, BEFORE recording, map the source's techniques against the workspace's open lanes:**

1. Read the league durable record (`../riir-ai/.docs/09_performance/perf_rematch_league.md`) scoreboard — which rows FAIL and by how much (prefill 0.53–0.57× vs llama.cpp at the 2026-09 regate; decode WON).
2. Grep the target lane's open issues (`../riir-ai/.issues/*.md` for M3/GPU lanes; `../riir-react/.issues/` when the source touches GUI-automation / motor / input surfaces — the desktop-body lane) for the source's mechanism keywords (e.g. ANE, offload, prefill, quant).
3. Check the source-shelf docs (`../riir-ai/.docs/09_performance/*sources*.md`) — a named-unmined-lead row pointing at this source family is a STRONG prior that the distill should run even if the repo looks small.

**If a mapping to an open lane exists, the verdict MUST produce — regardless of corpus grade:**

- A dated **league/lane-intel line in the mining queue snapshot** (`.distill/001_mining_queue_snapshot.md`) recording: the mapped lane + issue numbers, the source's config/mechanism deltas vs our measured-negative config, what is NOT transferable (with the measured negative that closes it), and the offered follow-up (targeted distill / re-arm probe / issue addendum).
- A recommendation to **file or update the target issue** with the reference design (config deltas, pin sha) — the verdict alone does not update sibling-repo issues; it names the file and the content.
- The absolute-numbers caveat: a serving recipe's tok/s on different silicon / different model / different quant is NOT headroom evidence — only the same-box league cells own that comparison.

**Corpus-MARGINAL + lane-mapped is a valid combined verdict.** It produces the lane-intel artifacts above but NOT a mining batch. Do not let a C+ corpus grade suppress a lane mapping; do not let a lane mapping inflate the corpus grade.

**Source-class note:** serving-recipe / measured-config repos (env-gated patches around someone else's runtime, JSON tuning tables, benchmark JSONs) are corpus-MARGINAL by construction — their unit of value is the QUALIFIED CONFIGURATION, not kernels. Grade them on the lane axis; mine them only when a component survives the dedup gate as a new rule.

## The product-coverage axis — MANDATORY third output (added 2026-09-17, the dial9 tokio miss)

The lane-intel axis greps OUR workspace issue ledger — it answers "does this move OUR open lanes?" and nothing else. But `cargo refine` ships publicly (gist-rs releases + tap/bucket + the KAT mining network); its consumers are the world's Rust repos. **"Famous lib" coverage is a first-class corpus goal**: tokio, rayon, serde, regex, bevy — the ecosystem's top-tier infrastructure. A 3-rule tokio family against tokio's real surface (hyper/axum/reqwest/sqlx/tonic/aws-sdk) is a PRODUCT GAP, not a niche interest. The corpus carries bevy/wasm/rayon families for exactly this reason; ecosystem coverage is why the corpus exists.

**For EVERY verdict, BEFORE recording:**

1. Identify which ecosystem libraries the source's patterns live in (tokio async? rayon parallel? serde wire? std io?).
2. Grep the target corpus for that lib's family size (e.g. `tokio|spawn_blocking|yield_now` in `rust_perf` corpus entries).
3. Read a SMALL family on a top-tier lib as a COVERAGE GAP — a seeding source can grade YES on decision content even with zero workspace lane mapping and no benchable GOAT. The founding case: the dial9 tokio verdict (2026-09-17) recorded "0 tokio hits in riir-ai/.issues" — an ISSUE-LEDGER fact that must never be read as a surface fact (our own repos run tokio; the rules fire at home too).

**When the product-coverage axis fires, the research note MUST also name the family's follow-up pool** — the canonical upstream sources for that lib (tokio → Alice Ryhl "What is Blocking?" + the official blocking docs + tokio-rs/mini-redis; rayon → the Lattimore posts; ...) — with an accumulation clause: pool sources read before the batch window folds into the same batch (the Batch-145/146 staged-charter precedent).

Do not let a lane-intel zero suppress a product-coverage YES; do not let product coverage inflate a weak corpus grade — the grade still counts rules, the axis sets the family's priority and continuation.

**The self-evolve product aim + ungoat law (owner directive 2026-10-31):** the product is the SELF-EVOLVE stack — this rulewright's corpus + self-evolve loop, and the Rethink (Reflex+Instinct) decision family it shares machinery with. Batches feeding the self-evolve surfaces (`self_evolve.rs`, `tier_guard.rs`, the escalation chain `seat_rerank`/`hosted_expert`/`escalation_dispatch`, `score_bench/generations.rs` freeze tables) tier FIRST when a source feeds several domains equally. **Ungoat:** a candidate that FAILS its gate at landing is DEMOTED in the landing commit — grade struck, evidence tier → Withdrawn, queue line updated; stale grades and zombie candidates are noise, and demotion is a same-commit act, never a deferred note. Every batch plan carries its proof path (fixture + falsification arm + pre-registered gate) BEFORE the first corpus edit — no runnable proof path ⇒ the candidate stays an annotation, not a graded rule.

## The procedure axis — skill.md stacking (added 2026-12-07, the Astra vector-DB gist; owner-directed "stack md too, not just corpus")

The corpus grade, lane-intel axis and product-coverage axis all answer questions about RULES. Some sources carry none of those but DO carry a **repeatable procedure an agent would follow under a named trigger** — the founding case is jxmorris12's Astra vector-DB gist (2026-12-07): dataset-specific derived retrieval systems, graded corpus-MARGINAL / lane-intel split / procedure-YES. The procedure axis is the FOURTH verdict output — **does the source carry an agent-executable procedure? YES → author or amend an agent SKILL.md; NO → note only.**

**The stacking law — amend first, create second.** When the source's procedure overlaps a standing skill's trigger, the default output is a SECTION APPENDED to that skill (a procedure block + its gates under the existing trigger). A new `SKILL.md` opens only when NO standing skill's trigger overlaps. The workspace holds 86 skill directories (2026-12-07 count across `*/.agents/skills/` + the global `~/.agents/skills` symlinks — derive fresh at authoring; typed counts rot); one new skill per source without this rule is how sprawl happens.

**The kill rule is testable — a candidate must carry ALL of:** (1) a **named trigger** not already claimed by a standing skill — grep names + descriptions across the standing skills before authoring, citing the two nearest BY TRIGGER TEXT, never by title; (2) at least **3 ordered steps**; (3) at least **one gate that can fail** (refuse / stop / report). Anything less is a note and stays in the queue row. At most ONE new skill per source per verdict.

**Separation law — the skill stack lives APART from the corpus (owner directive 2026-12-07).** Different consumer (agent sessions vs the rulewright L0–L4 pipeline), different dedup surface (the standing skills vs the corpus), different gates (the fleet skill gates — the 80 KB size ceiling, `skill_repo_set_gate` when a katgpt-rs skill moves). Never counted in rule pins. A source may yield BOTH; neither substitutes for the other. **Direction inverts the research note:** the note is the RECORD (proves what was found), the skill is the DRIVE (executable procedure) — a skill that restates its note is a duplicate; kill.

**Leakage ordering for evaluation procedures.** When the source's own protocol tuned against the benchmark it reports (the gist class — iterative full-test feedback + inspected queries), the transcribed skill FLIPS the order — leakage gates FIRST: freeze the holdout split before deriving any feature; no structure keyed on test queries (the ArguAna exact-lookup class); no prior keyed on row position (the NFCorpus class); aggregate feedback on the dev split only. Cite `grammar-not-answers` (riir-reflex) as the GOVERNING doctrine, not just a neighbor. Transcribe the procedure, never its contaminated protocol.

**Routing:** canonical home = the owning repo's `.agents/skills/<name>/SKILL.md`; fleet-global craft → `katgpt-rs/.agents/skills/` (global availability via the `~/.agents/skills` symlink — the cargo-refine/riir-refine precedent); domain-bound → the owning repo. Frontmatter descriptions stay colon-free (the Zed skill-parser law). Provenance line cites the source + pin; transcribe the procedure, never paste source text wholesale — the same hygiene as corpus fixtures.

## Verdict format — exact output shape, in conversation

1. **Verdict line** — YES / NO / MARGINAL + letter grade, PLUS the lane-intel verdict when that axis fires (e.g. "MARGINAL C+ corpus / LEAGUE INTEL HIGH"), PLUS the product-coverage verdict when a famous-lib family is in play (e.g. "YES B− corpus / no lane mapping / seeds the tokio family"), PLUS the procedure verdict when that axis fires (e.g. "MARGINAL C corpus / lane intel HIGH / procedure YES").
2. **Domain routing** — target corpus + category, explicitly naming the tempting WRONG domain (the CPU-SIMD-is-not-kernel_opt trap).
3. **Lane mapping** — when the axis fires: mapped lane + issues, transferable vs not-transferable (each with its measured negative), follow-up offered. **Product-coverage** — when a famous-lib family is in play: the family's current size, the gap, and the follow-up source pool (this lives in the research note; the verdict line just names it). **Procedure** — when the axis fires: the routing (amend into WHICH standing skill, else which new SKILL.md), the dedup pass citing the two nearest skills by trigger text, and the leakage-ordering flip when the source's protocol tuned on its own benchmark.
4. **Ranked candidate table** — pattern | source file | grade | notes. Include the Drop rows (killed candidates) for transparency. Every fix-shaped row carries its upstream-state token (`UPSTREAM: absent/present at <pin>`) in notes — a fix-shaped row without one is an ungraded row (the P113 check).
5. **Yield estimate** — expected rules landing after ~50% coordinator falsification.
6. **Honest caveats** — WIP status, provenance, maintenance, consumer-base narrowness, unread files.
7. **Bottom line** — "mine as one batch (next batch number), lead with `<GOAT rule>`" + offer to add to the mining queue; or the lane-intel follow-up when corpus-MARGINAL; or the family-seeding follow-up pool when product-coverage fires on a MARGINAL corpus grade.

## Recording the verdict

Every path below passes through the **Verdict gate** (next section) first — the delegated-owner negotiation precedes the recording at EVERY grade.

- **NO / MARGINAL, no lane mapping** → conversation only. No files, no queue entry.
- **NO / MARGINAL, WITH lane mapping** → the lane-intel line in the queue snapshot (committed, `docs:` prefix) + the issue-filing recommendation recorded in that line. No research note, no plan, no corpus batch. When the procedure axis fired, the skill artifact rides the same commit (see the YES rule's item 4).
- **YES** (any B-band grade — B+/B/B−; a C-band YES records the same artifacts plus an explicit weak-grade caveat; the letter is informational, the STATUS drives recording) → three artifacts, same commit:
  1. One line in the mining queue snapshot at `riir-refine/.distill/001_mining_queue_snapshot.md`.
  2. A `.research/` note in riir-refine following the repo's research-note shape — `**Status:** DISTILLED — pending owner decision` (the vocabulary is RECORD / DISTILLED / NEGATIVE), born-complete, no checkboxes. Number per `.research/.highwater` monotonic discipline. The note records: source URL, inspection date, provenance chain, ranked table, dedup-grep evidence, caveats, queue slot. Future mining batches cite it.
  3. **The batch plan** — `riir-refine/.plans/NNN_*.md` (next number per `.plans/.highwater`, re-scan the folder at write time), created BEFORE any corpus edit when the verdict proceeds to a mining batch. `- [ ]` checkbox tasks for: dedup re-verification, entry authoring, standing gates, count pins, GOAT (G1/G2/G3 + retrieval floors), research note, docs/AGENTS/queue-snapshot updates, commit+push. Mark `[x]` on completion, `- [-]` for defers with a reason. The verdict note + queue line cite the plan number. (Adopted 2026-08-18, owner call — the canonical retroactive plan is 006/Batch 60; every batch after it is plan-FIRST.)
    4. When the procedure axis fired (ANY grade): the skill artifact — amend-first per the procedure axis (a section on the overlapping standing skill, else one new SKILL.md in its routing home), committed in the SAME unit as the queue update with the verdict-gate session id recorded beside the skill's provenance line.

## Verdict gate — EVERY verdict negotiates before recording (added 2026-12-06, the meshoptimizer miss; made unconditional same day — owner decree "call verdict every time")

**Every** distill verdict — YES, MARGINAL (with or without lane mapping), NO — runs the research skill §5's delegated-owner negotiation (`request_verdict`, the `#Verdict: AGREE/REVISE` contract; Summary carries the paraphrase, the pinned one-sentence claim, the per-track verdict, the dedup evidence, the 2–3 closest cousins, and the weakest points named by you) BEFORE the verdict is recorded, at every grade:

- **YES (files artifacts: research note + plan)** → negotiate BEFORE or WITH the filing commit; reviewer session id recorded in the research note + queue row.
- **MARGINAL with a lane-intel line** → negotiate BEFORE the lane-intel line is committed; session id recorded in the queue-snapshot line.
- **NO / MARGINAL conversation-only** → negotiate BEFORE the verdict is delivered in conversation; the session id is quoted in the verdict line itself.

**A "docs-only recording" exemption does NOT exist** — conversation-only is a RECORDING POSTURE, not a gate exemption. The gate's deadline is the recording act, whatever medium records it.

Provenance (the miss that added this section): the meshoptimizer verdict (2026-12-06, YES B−) was committed without the gate under that misread — while the fleet's own YES verdicts (stateright, turso, ane-cgtools, open-daytona, RES dLLM) all carry negotiation session ids in their queue rows. When the gate ran late (owner challenge), it caught a real technical defect in the filed artifacts: the pre-registered R1 bench axis was ORDER-BLIND (a single-ACMR metric cannot discriminate the pipeline order — the reversed fetch→cache order ties or wins ACMR while regressing fetch overfetch) and would have crowned the wrong order in a staged plan. The gate is cheap; a wrong pre-registered axis is not.

The reviewer's scope is the same at every grade: the graded verdict, the routing, the dedup evidence, the ranked table's grades + falsifiers, the lane-intel claims (live-state verified), the pre-registered gates/bars, and — when the recording act authors or amends a skill — the procedure verdict, its dedup pass against the standing skills, and the leakage-ordering flip — every condition folds into the recording act, session id recorded. (Pre-gate precedent stays honest: the Tacit MARGINAL verdict of 2026-12-05 recorded conversation-only without a negotiation — a valid recording SHAPE, but under this gate its verdict would have negotiated first.)

## Canonical worked example (thermite, 2026-08-18)

User: "is raygon-renderer/thermite a good distill source?" Verdict: **YES, B+, route `rust_perf` NOT kernel_opt.**

- Inspection: no_std portable-SIMD lib, tiered x86 backends (v1/v2/v3 + polyfills), libdivide-derived `divider.rs`, `DoublePump` register pairing, capability-gated approx ops, benched release profile. WIP signals: no README, `todo!()`s in thermite-special.
- Dedup grep: zero corpus hits for divider / branch-hint / double-pump under both vocabularies → all novel.
- GOAT: `division-by-invariant-multiplication` — branchful-for-constant vs branchfree-for-dynamic two-regime design; integer → bit-identical G1; 5-10x expected; trivially benchable on the Pareto validator.
- Ranked: divider A (GOAT) · capability-gated-approx-op B · double-pump B− · input-domain algorithm selection C · branch-hint-cold-fn C · MM_SHUFFLE macros + packed-struct drop.
- Caveats: WIP repo (mine completed modules only), CPU-SIMD-only domain fit, cite libdivide upstream, `math/policy.rs` unread (timed out — verify at mine time).
- Yield: 1-3 rules. Record: `.research/` note + queue line, same commit.

## Second worked example (dial9 tokio blog, 2026-09-17 — the corrected-verdict precedent)

User: distill `dial9-rs "Principles for fast Tokio applications"`. First pass graded MARGINAL B− — every candidate failed GOAT criterion 1 (fairness/coordination metrics live outside the Pareto validator), and "no candidate passes all four ⇒ MARGINAL" was applied as a veto. Owner challenge ("why you ditch B grade?") forced the re-examination that produced this skill's GOAT two-class split and the product-coverage axis. Re-graded: **YES B− / no lane mapping / seeds the tokio family** (Research 179 / Plan 142, nominal Batch 152).

- Dedup: 2 kills were positive instances of the existing tokio family (`tokio-guard-across-await`, `papaya-lockfree`), 1 kill was the corpus's own park-vs-spin rejection — the gate working; recorded as evidence, never as a grade penalty.
- Candidates: `batch-blocking-pool-segment` B (zero corpus hits; distinct from buffered-io/bufwriter-batched SYSCALL batching) · adaptive-yield-K-consecutive-ready B+ content (distinct-from `async-yield-point` BOTH directions + the light/heavy-load anti-regime — long polls are benign until the runtime OR the OS is loaded) · bounded-fanout-semaphore B− (expected drop; adjacent to `bounded-channel-backpressure`, same family distinct fix-space).
- The reusable lesson: **a corrected verdict keeps BOTH grades in the research note** — the correction is resolved precedent the next borderline call cites, not history to quietly overwrite.

## Third worked example (penthera, 2026-10-26 — the language-gate miss)

Source: danoszz/penthera — an offline security agent in Node/TS with ZERO `.rs` files. First pass graded NO C+ on "no Rust surface to transcribe": the then-stale routing table ("`sec` DOES NOT EXIST YET") plus the Rust-shaped `Accepts` columns were read as a language gate the skill never owned. Owner challenge ("the distill should just map to the right domain and not skip it by language — rewrite anylang to Rust") forced the correction: **YES B−** (Research 329 / Plan 295 / nominal Batch 291) with 3 transcription candidates — `cors-any-origin-with-credentials` (tower-http dep-gated co-occurrence), `jwt-insecure-validation-flags` (jsonwebtoken field-literal), `auth-cookie-without-secure-flags` (cookie crate + session-vocabulary name gate) — all suggest-only, all NotBenchable-by-domain, all dedup-clean. The lesson is the transcription law above; the dial9 lesson (a corrected verdict keeps BOTH grades) applied unchanged.

## Fourth worked example (Astra vector-DB gist, 2026-12-07 — the procedure-axis founding instance)

Source: gist.github.com/jxmorris12/e46b73b75415f98a3e25c435a5d6f8d8 — "LLMs can natively read and write entire vector databases". Astra (GPT-6.2) authored dataset-specific classical retrieval systems (sparse reply matrices, PMI-SVD term vectors, TF-IDF + Dirichlet query likelihood, stable matching, citation-passage margin rescoring, coverage weighting) that outscore CDE/BM25/DPR on three BEIR suites. Graded: **MARGINAL C corpus / lane intel split / procedure YES** — zero corpus rules (retrieval-accuracy decision content has no Rust-shaped home in any domain; forcing one in is the wrong-domain trap) and the founding skill-stacking artifact. Caveats that bound every future citation: ArguAna's 8,674×8,565 matrix "supports exact lookup because ArguAna queries are public corpus passages" — a test-query lookup, its 76.38 not transferable; NFCorpus's `prior = 61 / [61..70]` is a positional prior over corpus rows; the evaluation notes admit "iterative benchmark development with repeated aggregate feedback" + inspected queries — the grammar-not-answers violation class, measured live at home by the Bench-089 shadow read (banking77 mammoth −10.2pp on paraphrases). Lane-intel split-graded per the verdict amendment: derived-lane seat in the reflex harness HIGH · encoder-as-base + derived rescoring MEDIUM (pending a frozen-read gate) · the CDE threat read LOW (+2.8/+4.7 under full-test tuning is not evidence).

## Constraints (non-negotiable)

- Corpus fixtures are ORIGINAL minimal reproductions. Never paste external source verbatim into `buggy_code`/`fixed_code` — license hygiene + the binary-only distribution rule.
- **Ported numeric algorithm ⇒ exhaustive equivalence gate.** When a batch ports a numeric construction (magic-number division, approx identities, bit tricks), an exhaustive/boundary equivalence test against the reference op (e.g. all divisors 1..=4096 × boundary + LCG numerators vs hardware `/`) is MANDATORY before landing — casual tests miss subtle wrongness (Batch 59: floor-vs-ceil magic at d=3 x=3 + u32-wrap carry loss at d=7 x=u32::MAX, both caught pre-landing, both invisible at small random tests).
- WIP sources: snapshot/quote at mine time (siblings drift), mine completed modules only.
- Unlanded domains (wasm, ...) require a Proposal + `HealDomain` trait extension before any corpus entry — a verdict may recommend opening one but must not assume it (`sec` is LANDED — Batch 258; route to it, never re-propose).
- Large sources: split inspection across 2 subagent lanes by module tree with disjoint scopes (the established 2-lane mining pattern); the coordinator verifies every CRITICAL reachability claim with its own grep (the Research 057 lesson — a subagent's failed grep is not evidence of absence).
- **Plan-first for mining batches.** A YES verdict that proceeds to implementation opens its `.plans/NNN_*.md` plan (checkbox tasks per the global rule) BEFORE the first corpus edit; the batch's Research note and queue line reference the plan. A batch implemented without a plan is a process defect — record it honestly if it ever happens again (precedent: Plan 006 was created retroactively at owner request).
- **Skill hygiene:** a skill.md transcribes PROCEDURE, never pastes source (the fixture law applies); amend-first into an overlapping standing skill, at most one new skill per source; frontmatter descriptions colon-free; the fleet skill gates apply once landed (80 KB ceiling, `skill_repo_set_gate` when a katgpt-rs skill moves).
- Commit the queue update + research note in the same unit (idle-loop commit discipline), `feat:`/`docs:` prefix per convention, on `develop`.
