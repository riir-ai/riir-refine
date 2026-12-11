# Research 500 — cratesio-mcp distill

**Status:** DISTILLED — pending owner decision (sec YES B-band batch staged; Plan 467 carries the tasks)

## Source

- `github.com/joshrotenberg/cratesio-mcp` @ `025b7bdf58398845b09ad6774fedf2bccc63f9bb` — MIT OR Apache-2.0 dual, tip==pin VERIFIED at clone 2026-12-11 (v0.7.0, active). Clone `.raw/cratesio-mcp`, removed at recording; every quote byte-verify at mine time (the pin is load-bearing on an actively developed repo).
- Inspection: subagent lane `zed-50fb9af4@m3` (session `50fb9af4-34be-4653-bf32-955c566b0342`) read README, Cargo.toml, entrypoint, middleware.rs, validate.rs, dependency_tree.rs + cache internals; verdict gates in the coordinator lane.
- What it is: an MCP server for crates.io — search, version/feature queries, dependency analysis, OSV audits. Thin client surface, dense middleware (rate-limiter layers, response cache, upstream path validator, typed budget-truncation walk).

## Verdict record (delegated-owner negotiation)

- Verdict gate round 1: **session `b1b350e1-6d3e-494c-9ea2-ad8ecb79b1e9` — AGREE with folds** (two owner misses the reviewer found: B342 egress adjudication for R1; R4's real owner is a rust_perf rule, moving it out of the sec batch). The subagent lane could not call `request_verdict` (tool absent from its toolset); the gate ran in the coordinator lane per the batch contract.
- **Final grades: sec YES — R1 (B) + R3 (B−) + R2 (C+ conditional) + 3 sec faces + 1 rust_perf face. rust_perf/kernel_opt/clippy_lints NO. Procedure NO** (the dep-audit surface duplicates `deny_gate.sh` + BOUNDARY.md allowlists; crate existence is compiler-caught E0432/E0463; no skill — rust-developer owns the choosing-crates trigger).
- MCP-server ADOPTION (should fleet agents use it) is explicitly OUT of distill scope — owner call.

## Ranked candidates (post-gate)

| # | Candidate | Grade | Notes |
|---|---|---|---|
| R1 | `upstream-path-value-validate-encode-before-request` | **B (lead)** | Caller-controlled value interpolated into an UPSTREAM URL path (fixed trusted host): allowlist-validate, **type-specific grammar validator per path slot** (semver the specimen — reviewer's generalization, never crates.io-narrow), reject `""`/`.`/`..` even percent-encoded, encode-as-one-segment, typed error with truncated echo (MAX_ECHO_CHARS 64), **validate BEFORE the request** so a malicious arg costs the upstream nothing. The in-source PROBES list is real docs.rs-log attack evidence (`../../../etc/passwd`, `..%2f`, `%2e%2e`, `~/.ssh/id_rsa`, `/proc/self/environ`, JS-injection strings) — keep verbatim as provenance. **MANDATORY adjudications (gate conditions):** (a) B342 `unvalidated-egress-url` BOTH directions — B342 owns who picks the destination host (SSRF; fix = host allowlist), R1 owns a trusted host's caller-controlled path segment (`..%2f` re-routes to a different endpoint ON the trusted host where the host allowlist cannot help) — compose, never merge; (b) state in-rule how `egress_url::detect` behaves on a literal-host format string (suppress vs double-fire) — a double-fire is a false-positive tax; settle by running the detector on the R1 specimen BEFORE the fixture. |
| R3 | `middleware-shared-state-constructed-once` | **B− (raised from C+)** | A stateful control (rate limiter / bulkhead / dedupe / nonce set / strike counter) constructed per `layer()`/per call silently resets every call — "every request met a full allowance and neither limit ever applied" (#213, their own sentence = the specimen). The failure mode is a security control present, compiling, and INERT. Generalize past tower; `build_with_handle()` + the pair-returned-as-one-stack so a half-shared config cannot ship. **MANDATORY adjudication:** `gateway-type-forces-security-check` (sec.md:396) — THAT owns a check callers can skip by constructing message types directly; THIS owns a check that runs but whose state resets per call. Adjacent, distinct. Parse-only detector feasible (`*Layer::new` / `RateLimiter::new` inside a fn/closure reached per request). |
| R2 | `cached-response-correlation-id-rebind` | **C+ CONDITIONAL** | A response cache storing a whole protocol envelope replays the PRODUCER request's correlation id on hit (#199). Lands as a sec row ONLY in the generalized security form: **"a memoized envelope must strip and re-stamp every per-request identity field (request id, trace id, nonce, timestamp)"** — the security angle is a cached nonce/replay token served to a second caller. Without that rewrite: annotation, never a rule. Nearest kin `epoch-guarded-selection-identity` + `hybrid-state-prefix-snapshot-reuse` own state-consistency, adjacent genus (in-rule note). |
| R4 | typed budget-truncation partial | **FACE (rust_perf owner)** | The reviewer found the real owner the lane missed: `partial-batch-keeps-loaded-prefix-reports-succeeded-count` (rust_perf, the vLLM KV-offload family) — "keep the prefix you paid for and report how far you got" is the same law. R4's `TruncationReason` token + resumable cursor = **a face on that rule**, NOT a sec rule. Keep the B447 SPACE-vs-TIME line as a cross-reference note on the face (B447 discards untrusted partials; this returns trusted resumable ones — opposite fix-spaces, compose both directions). |

## Faces (count-neutral, on OWNED rules)

1. IPv6-/64 prefix bucketing + IPv4-mapped unwrap + `ip:port` strip + rightmost-entry-of-list key refinements → `client-ip-from-untrusted-forwarded-header` (sec, OWNED).
2. Free-form semver-requirement cache-key cardinality (`1`/`^1`/`>=1`/`*` → separate keys, same artifact; narrow the input grammar to exact versions) → `untrusted-keyed-state-unbounded` (OWNED).
3. Per-client keyed buckets + `make_room`/sweep → same owner. **⚠ Gate caveat:** `untrusted-keyed-state-unbounded`'s fixed shape is fail-closed REFUSAL, never eviction — eviction rewards the attacker. cratesio-mcp's `make_room` evicts, so this face carries it as the COUNTER-EXAMPLE, not the fix.

## Dedup evidence (one line per candidate)

- R1: `path segment|percent-encode|interpolat` over sec corpus → zero owners; only fs-join (B328) + algorithm-name-segment hits. Sink-distinct both ways from B328 (fs join) AND B342 (host choice) — recorded above.
- R3: `build_with_handle|ServiceBuilder|per.request.*state` → zero owners; no tower-vocabulary rule in either corpus.
- R2: `correlation|request id|stale.*response` → zero owners; adjacent genus only.
- R4: reviewer grep found `partial-batch-keeps-loaded-prefix-reports-succeeded-count` (rust_perf.md:14 region, vLLM KV-offload family) — owned, face.

## Yield estimate

2–3 rules (R1 near-certain; R3 strong; R2 conditional on the generalized rewrite) + 4 faces after ~50% falsification. "One 4-rule sec batch" REFUTED by the gate. Batch shape: R1 + R3 + R2-conditional + the four faces, one batch window, `middleware.rs` + `validate.rs` + `dependency_tree.rs` clusters.

## Caveats

- UNREAD at verdict (re-read rows in Plan 467 T0): `client/osv.rs`, `docs/cache.rs`, `tools/health_check.rs` (grep only), `tools/dependency_tree.rs` rendering half + tests, `middleware.rs` L400–1743 (ClientThrottle internals), `validate.rs` tests post-L240, `plugin.rs`, `main.rs`, `resources/*`, remaining prompts, `tests/`.
- DROPS (reasoned): mutex-across-sleep `Throttle::wait` (deliberate design per its own doc, source-mitigated via DepsCache); TtlLru linear `min_by_key` eviction (max_entries 10 default — regime trivial); OSV `querybatch` batching (positive instance of the io-batching families); `per_page=10` silent-pagination chunk duty (annotation, folds into the typed-disclosure law at most).
- Fixtures: ORIGINAL minimal Rust reproductions only, never pasted source. All candidates suggest-only NotBenchable-by-domain (the win metrics are cache-identity/control-liveness correctness, no validator hosts them) — bench_spec None, Batch-136 annotation class, never a demotion.
- Fleet context (weighed, did not gate the verdict): `deny_gate.sh` (RustSec@lockfile, membership-pinned ignore list) + BOUNDARY.md allowlists cover the dep-selection surface; the corpus candidates stand INDEPENDENT of that flow — they are middleware/validation code shapes, not dep-selection procedure.

## Queue slot

Nominal next sec batch window after the currently-staged pools; Plan 467 carries T0–T7.
