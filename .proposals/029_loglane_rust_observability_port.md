# Proposal 029 — Loglane in Rust: an OTLP-native observability platform on our own Cloudflare account (the coreplanelabs/loglane port lane)

Status: **draft** (2026-12-24, filed by zed@m3)
Branch: `develop` (per global rule — no feature branches)
Owner: unassigned (implementation likely mints a dedicated repo — owner act, Phase 0)
Fusion of: the `rust-port` skill (katgpt-rs `.agents/skills/rust-port`) × riir-refine's CF ops surface (`.env` contract + ops workers) × the fleet telemetry planes (decstat / runetrace / bench provenance / rig status)
Related: [riir-dapps DEPLOY runbook](../../riir-dapps/.docs/11_kat_service/DEPLOY.md), [mmorpg-sprints sprint!540 cost truth + the DO WS cost hard gate](../../seal-sprints/.issues/563_do_ws_message_cost_hard_gate.md), riir-refine Issue 151 (the secret-blind scan), riir-neuron-db `Bm25Index` (optional query substrate)

## TL;DR

**Propose:** port [coreplanelabs/loglane](https://github.com/coreplanelabs/loglane) — an MIT-licensed, OpenTelemetry-native observability platform (logs, traces, metrics; ingest workers; Iceberg-class lake on your own R2; alerts; dashboards; **an MCP server so coding agents query production themselves**) — to **Rust on our own Cloudflare account**, under the `rust-port` skill's behavior-parity discipline. **Why:** (a) the owner's 2026-12-22 decree — every engine in Rust, no JS layer decided silently — applies to our own ops/telemetry stack, and loglane is TypeScript; (b) the fleet's telemetry is six scattered planes of local jsonl/launchd/GraphQL reads with no queryable lake and no agent-facing query surface — this unifies them; (c) consume-never-DIY: porting a working OSS product with parity tests is the sanctioned consume path, not a rewrite. **Cost:** a multi-phase port (ingest → lake/query → workspace/alerts → UI/MCP → fleet cutover), three genuine keep-or-replace decisions against Cloudflare's platform (Basin, Analytics Engine, OTLP/gRPC), and new R2/Worker spend on our account under the standing cost gates. This is a **distillation-by-port of prior art** (loglane itself), not an invention claim.

## The problem this solves

The fleet already produces rich telemetry — decision stats, game-runtime belts, fixer score-bench strata, rig health, deploy ledgers (inventory in §"What the fleet already has about telemetry" below) — but every plane lands as **local artifacts** (`.ndjson`, `players.md`, `jsonl`, launchd cranks, ad-hoc CF GraphQL reads). Nothing cross-queries them; agents inspect production by grepping files over ssh; nothing has retention, trace joins, or alerting. Meanwhile the owner decreed (2026-12-22, riir-retro/seal-tactics law 7) that riir-* engines are Rust and that adding a `.js` layer is a decision to name to the owner — our ops plane currently reads telemetry through Python/GraphQL scripts and any new observability surface would otherwise arrive as another TS worker. Loglane (MIT, by Polylane) solves exactly this shape — self-hosted OTLP observability **on your own Cloudflare account, with an MCP server and agent skills so Claude Code/Cursor/Zed-class agents query production and verify their own fixes** — and it is the kind of product we would otherwise buy or DIY. The port converts it into fleet-native Rust: same observable behavior, our account, our laws.

## What the fleet already has about telemetry (alignment inventory)

This proposal is **noted against every standing telemetry plane** so the port aligns with, and never re-owns, existing work:

| # | Plane | Where it lives today | What the port does with it |
|---|---|---|---|
| 1 | **Decision-serving telemetry** (decstat) | riir-instinct `decstat` feature (`kat_protocol_decstat` composer + push over the riir-kat wire), riir-rethink ESC lanes (escalation receipts, the VoI readout line per 200 decisions, Plan 023's opt-in outcome-capture); rows land in the **kat ledger** (riir-dapps), consent-gated | **Reads/derives, never re-owns.** The kat ledger stays the canonical decision-telemetry sink (money-adjacent, tamper story = the anchor chain). The port gains an OTLP exporter over decstat-derived metrics (escalation rate, precision, value legs) so they chart/alert like any metric |
| 2 | **Game-runtime telemetry** (seal runetrace) | seal-remake: `SEAL_RUNETRACE` belt → `SEAL_RUNETRACE_OUT` per-tick `NNNN_<tick>.md` + `manifest.ndjson` (brain pods: state/goal/emotion axes), `players.md` rewritten 1 Hz; relay drain census `[ccu-relay-drain]`, gate trace `[relay-gate-trace]`, lite-promote instruments | **Exporter beside, format unchanged.** Runetrace stays the in-game instrument (a debug-lane law); the port ships an OTLP bridge that tails a run's manifest/players output into traces + metrics (per-hero, per-zone), so a headless e2e's PROGRESS assertions become queryable traces |
| 3 | **LLM-ops telemetry** (this repo's CF ops plane) | `riir-kat-housekeeping` + `riir-ops-dashboard` workers; `scripts/ops_nightly.sh` + `gen_dashboard.py` reading CF Account Analytics GraphQL (`CLOUDFLARE_OPS_API_TOKEN`); the deploy-ledger audit (bench 018, `deploy_ledger_audit.py`); `cf_billing_split.py`; corpus-days sync (verified pushes, launchd `com.gist.rs.corpus-days-sync`) | **The cutover consumer.** Phase 5 migrates the ops dashboard/housekeeping reads onto the port's query API (same GraphQL inputs become ingested metrics), and adds what the nightly dashboard lacks: alerts + history. Deploy-ledger rows and billing splits become ingested events with the audit's exit codes unchanged |
| 4 | **Fleet/rig telemetry** | `agent-mail rig status` (QUIET/BUSY, load/mem/disk/GPU, job queues), job mail on start/poison/end; `bench_preflight.sh` PROVENANCE discipline + the mid-run load watch (`load_mid_run_max=`, sprint!136); `box_state::capture()` | **Exporter + retention.** Rig status snapshots and preflight PROVENANCE lines become metric events (a latency claim's box state lands in the same lake as the measurement it certifies — the Issue-021 law made queryable) |
| 5 | **Fixer self-telemetry** (cargo-refine) | score-bench provenance strata, `.refine/trajectories.kv` + `ev:` evidence rows, `adoption_outcomes.jsonl`, the `--misses` intake queues, meta-blueprint rows (BLAKE3 digest-keyed) | **Consumes the discipline.** Loglane's secret scrubbing mirrors this repo's secret-blind scan classes (Issue 151) — the port's ingest rules reuse the same benign-class guard vocabulary; fix-run outcomes optionally export as events so a regression's context (build, corpus epoch, store digest) travels with it |
| 6 | **Training/inference telemetry** | riir-train stage reports + `lclm_telemetry` erank fields; riir-infer's offline census lanes (report-only artifacts, BLAKE3-pinned); the perf-league scoreboard | **Deferred consumer.** Census artifacts stay report-only by their own laws; only the scoreboard + bench rows export. Never pipeline offline census data through a shared lake without its issue's re-open (the pre-registration discipline binds) |

**Alignment laws this proposal adopts (noted for every future lane that touches this port):**

- **Rust-only decree (owner, 2026-12-22):** loglane is TypeScript/bun — the port is the decree applied to our ops plane. Any JS the port needs is a named exception, never a silent layer (the retro/seal-tactics law wording).
- **Consume-never-DIY (owner, 2026-12-23):** a `rust-port` port of a working OSS product — characterization tests, keep-or-fix ledger, upstream attribution — is the sanctioned consume path. A from-scratch observability platform would be the DIY slop the decree bans.
- **Cost hard gates (owner, 2026-12-20):** the platform runs on OUR CF account; ingest defaults to sample/drop rules ON; any WS/DO surface it adds obeys the sprint!540 projection-first gate; R2 read/write costs are disclosed per the m3 box note.
- **The kat ledger stays canonical:** decision telemetry's sink, tamper story and consent law are riir-dapps'. The port is a read/derive plane above it.
- **Credential law:** every deploy of the port's workers rides the existing CF auth law (Touch-ID-sealed gen2 token for mainnet routine deploys, dev-lane token for devnet) — the ONLY owner gate is the credential touch (gating law).

## The proposed design

### The port map (loglane TS/bun → Rust)

| loglane component | Rust port | Notes |
|---|---|---|
| **ingest worker** (OTLP/HTTP + OTLP/gRPC + JSON events + syslog; tokens, datasets) | workers-rs worker crate; OTLP/protobuf decode via `opentelemetry-proto` (prost-generated), JSON events via serde (typed structs, never `HashMap<String, Value>`); tokens in D1; batched **zstd NDJSON objects into R2** keyed `dataset/service/day/batch.blake3` | gRPC is a keep-or-replace decision (caveat 5); Workers have no raw TCP listener |
| **Basin Pipelines + Basin Catalog** (CF managed Iceberg on R2) | keep-or-replace decision (caveat 2). Default plan: **lake-ops container (native Rust)** compiles batches → **Parquet** (arrow-rs/parquet crate) + a **manifest catalog** (per-table manifest rows, BLAKE3-pinned, sorted-row canonical encoding — the house encoding pattern) | plain-R2+Parquet is not Iceberg-compatible (caveat 2) |
| **Analytics Engine** (sampled copy for charts/counts/alerts) | keep-or-replace decision (caveat 3): D1 rollup tables or a second small R2 index. Never silently keep a deprecated binding | decided at T0 against current CF guidance |
| **api worker** (query/search/aggregation API) | workers-rs; reads rollups + dispatches heavy scans to the lake-ops container | |
| **web worker** (Nuxt UI) | **server-rendered Rust** (askama/maud) + static SVG charts (the gfflow/outbound-PR G-PR3 SVG precedent) + static CSS + a one-line module loader; no JS app, no Nuxt | the biggest UX trade (caveat 1) |
| **D1** (people/workspaces/keys) | workers-rs `d1` feature | schema parity |
| **one Durable Object per workspace** (dashboards, alerts, issues) | workers-rs `#[durable_object]`; hibernation posture decided per the seal-remake DO lessons (defer-by-default code updates, byte-safe WS override precedent) | WS features gate on the cost projection first |
| **lake-ops container** (daily retention, compaction) | native Rust container (full crate access: parquet, scans, optional `ndb::Bm25Index` substrate for full-text — the sanctioned cross-repo edge this repo already holds via `latent_retrieval` → riir-rag) | |
| **MCP server** (read-only by default) | std-only HTTP MCP over the api worker's edge (fleet precedent: `seat_rerank` is std-only HTTP/1.1; `rmcp` if the plan wants the SDK — plan-time choice); **read-only sessions by default kept** | agents query production like loglane advertises |
| **CLI + agent skills** | Rust CLI (clap) + skills as data rows in this repo's `.agents/skills/` family | |
| **secret scrubbing + ingest rules** (mask/drop/sample/extract) | rule engine over typed events; benign-class guards mirror the cargo-refine secret-scan classes (pin-tagged hex, GUIDs, bodyless PEM) | secrets never stored: the CF auth law + the Issue-151 vocabulary carry over |

### The port method (the `rust-port` skill, verbatim discipline)

1. **Understand the original:** clone to `.raw/loglane` (gitignored, the house research-clone law), read the tests + everything calling each module; list every public behavior — the OTLP/JSON wire shapes, token/dataset auth, alert issue grouping + reopen semantics, MCP envelope echo, retention cutoffs, and the quiet parts (empty datasets, ordering, timestamp edge cases, what counts as an error).
2. **Port the tests first:** loglane ships tests (coverage badge). One Rust test per original test, named to map back; anything uncovered gets **characterization tests recorded from the running original** (label `characterization`, capture return value + error class + side effects).
3. **Keep-or-fix ledger:** CF-platform quirks and original bugs are recorded decisions, never silent fixes; the three platform decisions (Basin / Analytics Engine / gRPC) are the ledger's first rows.
4. **Honest pass:** the port computes its answers — no recorded-output tables, never calls the original at runtime; held-out inputs recorded from the original in the gate harness match the port.
5. **Upstream lane:** MIT license → fixes found during the port can go upstream as PRs under the `pr` skill's trust rules (attribution ban + rate ceiling respected); `THIRD_PARTY_LICENSES.md` attribution ships with every artifact (the release lane's existing pattern).

### Suggested repo shape (minted at Phase 0 — owner act)

```
riir-loglane/            (name TBD by owner; precedent: riir-infer-watch, riir-retro registrations)
  crates/ingest-worker   workers-rs; OTLP/JSON decode, ingest rules, R2 batches
  crates/api-worker      workers-rs; query/search/aggregation API + MCP edge
  crates/web-worker      server-rendered Rust UI + SVG charts
  crates/lake-ops        native Rust container; Parquet compile, catalog, retention
  crates/loglane-core    shared: event model, ingest rules, OTLP types (leaf, wasm32-safe)
  crates/loglane-cli     the CLI
  workspace DO + D1 schema per loglane's model
```

Leaf law per the fleet norm: `loglane-core` self-contained; workers take `worker`-crate deps; zero sibling path deps (this proposal lives in riir-refine but the product is standalone — riir-refine's default build never carries it).

## Honest caveats — READ BEFORE IMPLEMENTING

1. **The UI is the biggest lift and the biggest trade.** Loglane's Nuxt UI is half its product surface (explorer, heatmaps with box-draw outlier selection, waterfalls, service maps). Server-rendered SVG + static CSS delivers a materially different (calmer, less interactive) UX. If the owner wants interactive parity, the honest alternative is a wasm UI (leptos/dioxus) — a much larger lane. Keep-or-fix decision at plan time; do not quietly ship a reduced UI as "the port".
2. **Basin keep-or-replace changes the lake's compatibility class.** Loglane stores events as Apache Iceberg tables in your R2 via CF's Basin catalog. A plain R2 + Parquet + own-manifest port is **not** readable by external Iceberg engines (Spark/duckdb/Athena) without iceberg-rs (official `apache/iceberg-rust` exists but is young — unverified for our shapes at write time). If external-SQL-engine reads matter, that is a different Phase-2 design. Recorded decision, never implicit.
3. **Analytics Engine status is unverified here.** Loglane uses Workers Analytics Engine for the fast sampled copy. I have not verified AE's current deprecation posture at write time; the port either keeps the binding or replaces it (D1 rollups / second R2 index) based on T0's read of current CF guidance — flagged in the keep-or-fix ledger either way.
4. **Scale honesty: the fleet does not need loglane's scale.** Our telemetry volume is modest (agents, one game, a fixer, ~42 repos). The port's value here is **unification + agent-facing query + alerts + retention + the Rust decree**, not petabyte lakes. If we never outgrow grep, this remains a product-and-decree lane, not an infra necessity — priced accordingly (small instances, sampled ingest).
5. **OTLP/gRPC likely does not port to Workers.** Workers terminate HTTP, not raw TCP/gRPC servers; loglane's `otel-grpc.<domain>` endpoint's mechanics on Workers are unverified at write time. Default: port OTLP/HTTP + JSON only, document that gRPC senders use the Collector's gRPC→HTTP bridge (standard OTel practice). Keep-or-fix row.
6. **New spend on our account.** Workers requests, D1 reads/writes, R2 storage + Class A/B ops, container hours. Ingest rules default to sample/drop; every load test against the deployed port obeys the sprint!540 cost gate (>10 clients or ≥10 min needs an owner-approved projection). The billing split tool (`cf_billing_split.py`) gains a new worker class to watch.
7. **Upstream drift.** Loglane is actively developed (release badge); the port pins a commit (the distill-corpus pin discipline), re-syncs deliberately, and never chases `main` mid-phase. Parity is to the PIN, disclosed.
8. **Two owner gates bind.** (a) The repo mint itself (owner act — Phase 0 T0.1); (b) any CF credential touch at first deploy (gating law: credential/secret touches are the only owner gate). Everything else proceeds under delegated verdicts.

## Fusion lineage

1. **The `rust-port` skill** (katgpt-rs, from morganlinton/BeautifulRust @ `355776404b` + erkamyaman/rust-anything mechanics) — the port's entire method: tests-first, characterization, keep-or-fix ledger, honest-pass gate.
2. **This repo's CF ops plane + `.env` contract** (§"CF ops surface"): the housekeeping/dashboard workers, the CF credential law, the deploy-ledger audit — the port's Phase-5 consumer and its deployment discipline.
3. **The fleet telemetry planes** (inventory table above): decstat, runetrace, bench provenance, rig status — the port's first producers via OTLP exporters, and the alignment note that keeps the kat ledger canonical.
4. **The cost hard gates** (sprint!540 / `.issues/563`) + `cf_billing_split.py` — the port's spending law on our account.
5. **riir-neuron-db's `Bm25Index`** — optional full-text substrate for the lake's query side, consumed via the already-sanctioned `latent_retrieval` → riir-rag edge (never forked).

What the combination produces that none alone can: a **Rust-native, agent-queryable observability lake on our own account** that the decree permits, the port method makes honest, and the existing planes feed — without moving any existing telemetry's ownership.

## Port gate (the GOAT analogue for a port lane)

- **G1 parity:** every original test mapped to a Rust counterpart and passing; characterization suite recorded from the original covers the uncovered surface (OTLP decode fixtures, JSON event schema, issue grouping/reopen, MCP echo contract, retention cutoffs); fresh held-out inputs recorded from the original match the port byte-for-byte where the wire is bytes, structurally elsewhere.
- **G2 perf:** ingest p95 within the Workers CPU/wall budget at the fleet-real batch sizes; lake compile throughput ≥ ingest sustained rate at fleet volume; query p95 on the fleet-real corpus (not synthetic TB). All latency claims quote `bench_preflight` PROVENANCE (Issue 021 law).
- **G3 no-regression:** existing workers untouched (byte-identical deploys); decstat → kat ledger flows unchanged; the audit exit codes of the deploy ledger and corpus-days sync unchanged.
- **G4 discipline:** no per-event allocation beyond budgeted scratch on the decode hot path; the wasm worker stays inside CF's script-size cap (heavy crates live native-side — this is WHY the lake split exists).
- **UQ note:** any percentile the platform reports to users carries tail support (`n − idx`), the percentile-index law — the port inherits it, not just our benches.

## What ships now (riir-refine) vs deferred (the minted repo)

### Ships now — this proposal
- [ ] This proposal + the alignment inventory (committed with the highwater bump).
- [ ] Nothing else. No code, no repo, no CF surface — Phase 0 adjudication first.

### Deferred — the minted repo (name TBD, owner act)
- Phases 1–5 below, each behind its own plan in the new repo (numbering from ITS folders).

### Explicitly NOT shipped by this proposal
- Any change to the kat ledger, decstat semantics, consent law, or the runetrace format — the port reads/derives, never re-owns.
- Loglane Cloud parity (hosted multi-tenant SaaS), SSO beyond loglane's own workspaces model, or external Iceberg-engine compatibility (unless caveat 2 resolves that way).
- OTLP/gRPC server-side on Workers (caveat 5 default: HTTP + JSON + Collector bridge).
- A JS/TS layer of any kind (the decree's named-exception rule binds; none is currently named).

## Phased rollout (sketch — a plan would expand this)

### Phase 0 — adjudication (riir-refine, ~1 session)
- [ ] T0.1 Owner mint approval + repo name + BOUNDARY.md (new-repo registration, owner act).
- [ ] T0.2 The three keep-or-replace decisions against current CF docs: Basin (managed Iceberg vs plain R2+Parquet), Analytics Engine (keep vs replace), gRPC (defer + Collector bridge). Recorded in the keep-or-fix ledger.
- [ ] T0.3 Clone original to `.raw/loglane` at a pinned commit; run ITS suite; open the characterization baseline.

### Phase 1 — ingest (the minted repo)
- [ ] T1.1 `loglane-core` leaf: typed event model (OTLP + JSON shapes), ingest rules engine, secret scrubbing.
- [ ] T1.2 ingest worker: OTLP/HTTP + JSON → validated events → zstd NDJSON R2 batches; tokens/datasets auth from D1.
- [ ] T1.3 characterization gates green (G1 half); sample/drop defaults armed.

### Phase 2 — lake + query
- [ ] T2.1 lake-ops container: batch → Parquet + manifest catalog (BLAKE3 pins); retention job (30-day default, configurable).
- [ ] T2.2 query API worker: filter/group/aggregate + full-text (chosen substrate); G2/G4 cells.

### Phase 3 — workspace plane
- [ ] T3.1 D1 schema (people/workspaces/members/keys/audit) + per-workspace DO (dashboards, alerts, issues).
- [ ] T3.2 alerts + cron monitoring (Slack/Discord/email/webhook); issue grouping + reopen parity tests.

### Phase 4 — UI + agents
- [ ] T4.1 server-rendered dashboards + SVG charts (+ the wasm-UI decision if caveat 1 goes that way).
- [ ] T4.2 MCP server (read-only default) + CLI + agent skills.
- [ ] T4.3 OTLP exporters for the fleet planes (decstat-derived metrics, runetrace bridge, rig/preflight events).

### Phase 5 — fleet cutover
- [ ] T5.1 ops dashboard + housekeeping reads onto the port's API; deploy-ledger/billing events ingested.
- [ ] T5.2 keep-or-retire decision for the old nightly dashboard lane; doc-sync across affected repos.

## Risks

1. **Perf/architectural:** Workers wasm size + CPU caps force the native/container split (by design); DO hibernation maturity in workers-rs is younger than the JS runtime's — the seal-remake DO lessons (defer-by-default updates, byte-safe overrides) are the playbook.
2. **Correctness:** OTLP protobuf edge cases (partial records, out-of-order timestamps, resource/spans nesting) — covered by characterization fixtures, never by inference.
3. **Architectural coupling:** the port must NOT couple the game repos to CF SDK shapes — exporters live beside producers (feature/env-armed, byte-identical when off, the env-switch law).
4. **Cost:** caveat 6; the split tool watches the new worker class from day one.
5. **Upstream divergence:** pinned-commit discipline + deliberate resyncs (caveat 7).
6. **Scope creep:** the UI parity pull (caveat 1) is the lane-killer — decide it once, in writing, at T0.

## Out of scope

Rust ports of other TS tools; migrating reflex/rethink serve telemetry (their receipts law stays); replacing riir-ai's relay census lines (they stay printed logs; an exporter may tail them); any tokenomics change (the platform is cost-only); Lean proofs (nothing here is consensus-critical).

## References

1. coreplanelabs/loglane — README + architecture (fetched 2026-12-24; the port target, MIT) — **distilled** (this proposal is its port plan).
2. Quickwit — Rust search-on-object-storage engine — **cited-only** (feasibility precedent for the lake side).
3. Parseable — Rust log platform on columnar Parquet, agent/LLM observability data lake — **cited-only** (same precedent class).
4. OpenObserve / GreptimeDB — Rust observability/TSDB engines with Parquet storage — **cited-only**.
5. `cloudflare/workers-rs` docs — D1/Durable Object/R2 bindings — **cited** (the runtime's capability map).
6. Datadog engineering, "Is Parquet good enough for your logs?" + grepr.ai "Store Logs in S3 With Parquet and Apache Iceberg" — **cited-only** (the parquet-in-bucket cost argument loglane's lake rides).
7. The `rust-port` skill (katgpt-rs) — **the method of record** for this lane.

## TL;DR

File the port: loglane → Rust on our own CF account under `rust-port` discipline, aligned to (never re-owning) the six existing telemetry planes, with the three platform keep-or-replace decisions adjudicated at Phase 0 and the repo mint as the one owner act before any code. Next action: owner reads this; on a GO, Phase 0 T0.1–T0.3 run from this repo's next session.
