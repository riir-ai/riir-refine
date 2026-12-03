# Fixer cluster serving posture — the local-cluster re-anchor of the leak sign-off (Plan 335 P1.1)

**Status:** DRAFTED 2026-12-03 (zed-cafcec28@amo, plan 335 lease `d67572d9`) — the POSTURE OF RECORD for the fixer serving lane's local-cluster posture. **DORMANT: the lane stays shut until Plan 335 P3 (the GLM re-gate) passes** — P0 failed at Q4_K_M (Bench 146: strict-keep 4/9 < 5/9), and no serving posture opens on an unmeasured local model. This doc replaces the memo's vendor half for the fixer lane, per that memo's own PIVOT note; the vendor half (`fixer_leak_posture_vendors.md`) stays load-bearing for the TRAINER WINDOW only.

**Decision lineage (nothing new is decided here):** owner directives 2026-11-03 (Q4-enough / bench-on-bmo / CF+Groq stay options via `../riir-llm` / OSS-class leak relaxation with a fail-closed check / TUNA-only, no KAT / superset-repo composition); plan 335 delegated-verdict round AGREE 2026-11-07 (reviewer session 351ce841); the OSS-class fail-closed check = verdict round 3. This doc codifies those decisions into the standing posture the lane arms under.

**Gating note (the 2026-11-11 decree):** arming the lane when P3 passes is NOT an owner gate — the arming record is a delegated Claude verdict over this doc plus the P3 re-gate receipt (the P0 protocol re-run on the winning serving seam), recorded here and in plan 335's status line. No credential/secret touch exists in the local posture, so the decree's owner-gate exception does not arise.

**1 — What the lane is (shape unchanged from the memo).** The modelless pre-pass stays first and unchanged (the default; `decline` remains a correct answer). Only reachable misses route onward: span + the modelless candidate diff + retrieved corpus few-shots → the **cluster fixer node** (whichever serving seam the P3 re-gate elects — a model swap is a re-gate, never a rewrite) → `fix_verify` compile gate + clippy oracle strict-keep → keep or decline. The never-wrong contract is unchanged.

**2 — The trust surface is first-party.** Consumer code crosses to OUR operated cluster, never to a vendor. The trust re-anchors on the commitments in items 3–5 below — ours to keep, ours to verify — not on a third party's terms. The trust boundary follows CODE OWNERSHIP, not node class (plan 335 P2's rule): the contributor cluster serves the OSS-checked class only; private-repo targets are the code owner's self-host problem, and the fixer CLI (`cargo-refix`) exists precisely so custody never becomes ours.

**3 — The consent gate (unchanged, shipped).** Explicit per-run consent: `RIIR_REFINE_CODE_EGRESS=snippet` — unset/junk refuses BEFORE any socket; snippet-only payload, never whole files; the interactive prompt asks once per repo and persists the choice. Plan 333 T4's opt-in-dark per-repo consent UX completes here as the cluster client's consent layer (plan 335 P1.3 — the seam is identical, the destination is now the cluster instead of a CF-bound path).

**4 — The numbered exclusions (each is a P1 arming check, local-cluster spelling):**

- a. **NO payload logging on serving nodes**: no snippet logging anywhere in the serving path; **no distillation capture on live consumer code** — mined/donated data remains the corpus path (the sync ToS license is unchanged); the CF `store` param's local analog does not exist and must not be built.
- b. **NO retention past the response**: the request is answered, the payload bytes are dropped — no store, no cache, no queue persistence of request or response bodies. (The ToS/data-license ROWS that state this to consumers are plan 335 P1.2, not here.)
- c. **NO egress without the scanner**: `kat_redact` (fail-closed) runs BEFORE the socket; any finding drops the span. Real secrets live in public repos — catching them before transit is a service, not friction; the scanner holds for the OSS class too.
- d. **NO unconfirmed-class egress**: the leak relaxation for the Mozilla lane is a **CHECKED property, fail-closed** (verdict round 3). A target is OSS only if its remote is PUBLICLY REACHABLE and carries an OSI LICENSE, verified client-side BEFORE any network connection. Anything unconfirmable — unreleased branches, private forks, not-yet-public repos (the W3 cohorts will send all three) — is treated as PRIVATE and takes the self-host route.
- e. **The local circuit breaker is CAPACITY, not USD**: queue/concurrency caps per node (per-node GPU fairness) replace the USD cap for LOCAL serving. Hosted arms keep the USD circuit breaker exactly as shipped (`llm_spend.rs` reserve-then-reconcile; hard-decline at cap).

**5 — Provider ladder (owner 2026-11-03).** LOCAL-FIRST: amo/bmo serve through rig capacity. CF/Groq stay OPTIONS through `../riir-llm` (the shared transport leaf — protocol only; pricing/caps/spend live consumer-side); hosted arms are always USD-cap-checked exactly as today, local costs $0 marginal. The cluster never silently swaps models — the serving model changes only through a re-gate (per-family retention; the lossy-surface law: record what ran).

**6 — First-party scope.** Operator nodes (amo/bmo) serve under THIS posture. Contributor nodes (plan 335 P2, `cargo-refix`) are code-class-scoped: the OSS-checked class + own-repo/donated/public-corpus work — never P1's blanket posture. Contributor launch waits for P0-equivalent PASS + the owner-armed TUNA weights, per plan 335's non-goals.

**7 — The consumer-facing disclosure (the local spelling of memo item 5; pinned text — a change reopens this doc):**

> This fix sends the code snippet (≤ N lines, the span plus minimal context) to OUR fixer serving node over an encrypted connection. It is not logged and is not retained after the response — nothing about your code is kept or trained on. A local secret scanner runs first; anything with a finding never leaves your machine. Everything else — the scan, the draft, the verify — stays local. [Ask once per this repo / Always / Never]

**7a — The terms rows (plan 335 P1.2; authored DORMANT — they lift into the client-facing terms beside the item-7 disclosure at arming, per section 9):** the four consumer-facing rows behind items 4a/4b, scoped FIRST-PARTY (contributor nodes inherit P2's code-class scoping and never serve under these rows until P2 lands). Source list: Proposal 005 caveat #7 — the Phase-1 exit criteria. These rows state the SAME facts items 3-4 enforce in participant-facing spelling; nothing new is decided here.

| Row | Terms |
|---|---|
| **What we retain** | Nothing beyond the request. The payload exists to answer the current request only — no store, no cache, no queue persistence of request or response bodies (item 4b). |
| **How long we keep it** | Not past the response. Payload bytes are dropped when the response returns; serving logs carry metadata (timing, verdict, sizes) and never snippet or response content (item 4a). |
| **No-training commitment** | Live consumer code sent to a fixer node is never trained on, never mined, never added to any corpus. Mined and donated data remain the corpus path under the unchanged sync ToS license (Proposal 005 caveat #7's data-license grant) — the fixer lane adds no second license and no new corpus intake. |
| **Refunds / chargebacks** | Via non-transferable credit, unchanged (Proposal 005 caveats #7/#8): service credit is closed-loop prepaid — non-transferable, non-redeemable, no yield. A card dispute claws back through freeze/clawback against the reserved credit (the ops runbook step); Solana legs are final — no dispute path. The local lane bills the consumer nothing; hosted arms keep the shipped USD-cap posture. |

Caveat #7's remaining Phase-1 exit rows — privacy policy, sanctions screening, sales-tax/VAT handling, the transferability/counsel gate — are shared service-plane surfaces, not fixer-lane rows: they stay in Proposal 005's launch checklist (one home, no duplication).

**8 — Kill switches.** `RIIR_REFINE_CODE_EGRESS` unset = refuse (always, shipped); the per-node kill (the serving node's manifest row demote); the cluster-level kill (the lane's manifest/table demote — one edit stops every node); and the standing rule that serving takes rig capacity through `agent-mail rig run` like any other tenant — `--exclusive` benchmarks pre-empt serving or are scheduled around it, never raced.

**9 — What arming flips (executed only after the P3 gate PASSES + the delegated verdict):** the ENABLE flip on the cluster lane; the item-7 disclosure lift into the client copy; plan 333 Phase B's rows re-anchored to the cluster posture; plan 335 P1.2 (ToS/data-license rows) and P1.3 (consent UX) land beside the flip. Until then this doc is the standing ruleset, dormant by construction.
