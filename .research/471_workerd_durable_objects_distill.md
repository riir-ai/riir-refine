# 471 — workerd / Durable Objects distill (user-directed)

**Status:** DISTILLED — pending owner decision · Source: https://github.com/cloudflare/workerd @ `2358d16361402f5f378d05940fdda4a46e5e8df7` (shallow clone `riir-refine/.raw/workerd`, 67 MB, **Apache-2.0**, removed at close; clone 2026-12-04T00:4xZ) + the Cloudflare DO docs (rules-of-durable-objects, best-practices/websockets, platform/limits, deployments/durable-objects-code-updates, workerd.dev DO page — all fetched 2026-12-03/04). Companion lane output (same session): riir-ai **Proposal 065** (`riir-net` × DO posture) + the `game_state_sync_flow.md` staleness fixes — the lane intel below EXECUTED, not just recorded.

## Verdict

**YES B− corpus** (transcription batch — nominal Batch 451, **Plan 438** staged plan-first) / **lane-intel HIGH — executed this session** (Proposal 065 is the lane output; the idle-clock/coalescing corpus rows below cite our own landed incidents as home evidence) / **product-coverage YES — seeds the corpus's first Cloudflare-Workers/actors family** (grep `workerd|durable.?object|acceptWebSocket|sleepAfter` over the corpora = 0 owners; follow-up pool: `cloudflare/workers-rs` DO bindings, `cloudflare/actors` storage utils, miniflare/vitest-plugin test surfaces).

Provenance chain: workerd is the runtime IMPLEMENTING the DO semantics the CF docs describe — the docs are the decision-content primary (dated, versioned by compatibility date), the source pins the mechanisms (gates in `src/workerd/io/actor-sqlite.h` + `worker-entrypoint.c++`, unique-key generation handover in `src/workerd/server/factory/worker-factory*.c++` + `repl/`, hibernation in `hibernation-manager*`). Both cited; quotes below are from the DOCS (the stable contract), source-file pointers from the clone.

## Ranked candidates

| # | pattern | source | grade | notes |
|---|---|---|---|---|
| R1 | `await-boundary-breaks-write-coalescing-window` | rules-of-durable-objects | B− LEAD | "Multiple storage writes without intervening `await` calls are automatically batched into a single atomic implicit transaction"; the await-between-writes anti-example is the doc's own fixture. **The atom: the suspension point is the implicit atomicity delimiter** — no begin/commit exists; batching is delimited by awaits. Rust shape: batch the commit inside one await-free span; an `await` between writes forks the transaction. Dedup: `checkpoint-coalesce-rewrite-units` (B365) owns coalesce-rewrite UNITS, `group-flush-barrier-latch` (B414) the batch-then-latch ordering, `flush-batching` (entries_08) the barrier batching, `reserve-then-commit` (entries_58) the capacity axis — none owns the AWAY-BOUNDARY-as-delimiter framing; home positive instance = our `mirror_queue.rs` (keyed coalescing is OUR queue, not the law). Suggestion-only, NotBenchable-by-domain (atomicity class). |
| R2 | `idle-detector-renewed-by-outbound-traffic-never-expires` | @cloudflare/containers sleepAfterMs + our idle.mjs incident record | B− | An idle/eviction clock renewed by SERVICING OUTBOUND traffic (the library's `isActivityExpired()` renews while `inflightRequests > 0`; the WS proxy renews on container→client sends) never expires a dead client population — measured at home: "devnet awake every minute for 24 h with zero `/ws` requests" (idle.mjs header, issue 105 A7/A8). **The atom: renewal must key on inbound/client-originated activity; outbound servicing of a peer is not activity.** Rust shape: idle/LRU/eviction clocks fed only by inbound events. Dedup: eviction families (entries_69 vanished-entry, entries_74 writeclass) own capacity; `deadline-enforcer-runs-out-of-process` (B432 R2) owns WHERE the monitor runs; `slow-consumer-latest-value-single-slot` (B345) owns the queue shape — the SELF-RENEWAL axis unowned (0 hits `renew.*outbound|self.?renew|activity.*expire`). Liveness/cost class, NotBenchable. |
| R3 | `hibernation-wake-runs-constructor-keep-wake-minimal` | websockets + rules docs; `hibernation-manager*` | C+/B− face-or-rule | Every event on a hibernated instance re-runs the constructor ("Minimize work in the constructor when using hibernation"); per-connection state survives only in `serializeAttachment` (≤ 2,048 B) or storage. Rust shape: hot-swap/wake lanes (instinct `LaneSlot` epoch swap, freeze/thaw, npc_brain) keep the wake path minimal + rebuild-from-durable. Adjacent to instinct A2 (epoch swap) + `capture-order` (entries_80) — face-or-rule at authoring. |
| F1 | face on `deadline-enforcer-runs-out-of-process` (B432 R2) + `server-connection-without-read-timeout` | limits + rules docs | face | The single-actor wedge law priced by the platform: 30 s CPU per request (each message resets), single-threaded, no guaranteed clean close — a loop that can wedge starves every client on the actor. Our G1 (Proposal 065) is the lane consumer; the corpus gets the FACE naming the hosted-actor class beside the landed deadline rules. |
| D1 | DROP `toWire` cross-realm Blob duck-typing | our idle.mjs (issue 117) | drop | Language-absent in Rust (no realm analog); already landed at home as code, nothing to transcribe. |
| D2 | DROP no-shutdown-hooks / persist-incrementally | code-updates + rules docs | drop (positive instance) | The house law already owns it: Compute-law resumable-by-construction, `WriteBatch`, torn-tail (B414). Record as positive instance, never a rule. |
| D3 | DROP version-skew / first-expiry-adopts-latest / gradual deployments | code-updates page | drop | Deployment vocabulary; no Rust fix-space. Our guard (WIRE_VERSION + NETV) already implements the consumer half — Proposal 065 G5 documents it. |
| D4 | DROP exports-state class declarations (`renamed`/`deleted` map) | workerd.dev DO page + rules | drop | Config vocabulary; the naming/migration hazard rides Proposal 065 G4 (runbook), not a corpus rule. |
| A1 | ANNOTATION unique-key generation handover | `worker-factory*.c++`, `repl-server.c++` | annotation | Zero-downtime generation handover under new unique keys — decision content only; our lite-promote epoch-conflict law (riir-chain plan 071) already implements the consumer. Revisit if a riir-net generation-handover lane opens. |

## Dedup evidence (greps this session, both vocabularies)

`coalesc` → B365 + mirror_queue (ours) + entries_08 kin — the await-boundary framing: 0. `idle|evict.*renew|self.?renew|activity.*expir` → 0 owners on the self-renewal axis. `hibernat|acceptWebSocket|serializeAttachment` → 0 (no CF family exists). `constructor.*wake|wake.*constructor` → 0. `single.?actor|wedge` → the deadline families (B432 R2, gpu_60) — F1 is the face, not a rule.

## GOAT axis

EMPTY by construction — every candidate is atomicity/liveness/cost class (criterion-1 metric mismatch; the dial9/Batch-136 annotation class). All rules suggestion-only, `bench_spec: None`, never a demotion.

## Lane intel (mandatory output — EXECUTED this session)

1. **riir-ai Proposal 065** (filed this session): the drain-stall deadline law (G1, feature `drain_deadline`), the stall census line (G1b), wake-free keepalive guard (G3), naming/migration runbook rows (G4), skew-window + META-coherence docs (G5/G6), and the honest no-change audit (bounded fan-out, drop-newest, slow-evict, relay-wide guard, drain census, in-process uplink, mirror coalescing, toWire, idle clock, SIGKILL stop, stale-port revive — all already correct against the DO lawbook).
2. **`game_state_sync_flow.md` staleness fixes** (same commit): the client-first framing superseded by the authority-replica doctrine; Plan-211 deploy items marked design-record-not-landed (grep-empty) with the shipped surface (riir-deployer ladder + seal-land + CF deferral); ShardIndex/NeuronShard paths re-pointed to riir-neuron-db (the seal-online-remaster path is RETIRED); reconnection + a new DO-posture section.
3. Not transferable (closes): workerd-local semantics (namespace-key naming, no jurisdiction, no local hibernation) — localnet smokes disclose, never claim parity; the 30 s CPU / 1k req/s numbers are PLATFORM facts, not our cells.

## Caveats

- Docs move (compatibility dates gate behavior — `web_socket_auto_reply_to_close` flips 2026-04-07+); re-fetch at mine time. The clone pins the runtime, not the docs — quotes above are DOC quotes, source pointers are file-level only (the C++ bodies unread: `actor-cache.h`, `worker-entrypoint.c++`, `hibernation-manager*.c++`, `repl/*` — re-read rows in Plan 438 T0b).
- Home incidents (issues 105/117/140/200) are OUR records — the corpus rows must cite the general class, with idle.mjs as the positive instance, never the only evidence.
- workerd changes daily; re-clone + re-pin at T0 (Plan 438).

NOTHING INVENTED — every doc quote read live this session; every corpus claim a live grep; source pointers from the pinned clone. Session: zed-m3-workerd-distill, epoch 1796345565.
