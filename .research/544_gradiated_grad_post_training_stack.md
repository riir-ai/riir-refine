# 544 — Gradiated/grad: post-training stack (first-visit distill verdict)

**Status:** MINED — standalone fixtures verified, corpus integration open

**Source:** https://github.com/Gradiated/grad — "Open-source post-training stack for developers. Train, evaluate and ship task-specific models." Inspected 2026-12-17 (zed@m3). Clone `riir-refine/.raw/grad` @ `151d2dd63fa730e4b1c9a2116df02b62502b1c12` (2026-12-17 00:40Z — pushed the same day; a beta repo, pin load-bearing, batch T0 re-clones). LICENSE verified MIT at the pin ("MIT License / Copyright (c) 2026 Gradiated"). Crates.io-published surfaces: `grad-sdk`, `grad-cli@0.4.2` (README install rows). First visit — grep of every workspace `.research/`/`.plans/`/`.distill/` for `gradiated` = ZERO hits this session (no prior distill verdict exists).

**Verdict (r2 AGREE): YES B− corpus / LANE INTEL HIGH / PRODUCT COVERAGE modest YES / PROCEDURE YES-weak.** Verdict gate session `bba6726d-5578-48b8-9115-7fbcc97bf6fd` — r1 REVISE (five findings folded: R1 refuse-choice named in-rule, R2 Retry-After corrected to refuse-don't-clamp, R3 split into (a)+(b), lane intel downgraded to harness-comparable, procedure scoped by the modelless mandate) → r2 AGREE (two citation fixes folded: the transport doc block cites `:4-12` not `:1-9`; the README cost figure is "about $0.02" at `README.md:77`, not $0.01 — both re-verified at the pin this session). The reviewer re-checked the pin directly in the clone; recorded in the queue row and the plan.

**Pinned claim:** grad's Rust client-transport surface (hand-followed same-origin redirect gate, keyed-POST idempotency retry matrix, uncapped incremental SSE parser, stream reconnect policy) feeds a 4–5-rule sec/io decision-content batch with zero corpus owners, while its DecisionModelRecipe — per-question heads over the same noul/choice/score question-shape vocabulary as the fleet's decision_wire — is harness-comparable (adapter-gated) for the decision-serving family, and its Trainer API paper library is reference intel for riir-train.

## Shape of the source

Polyglot post-training stack, 8 Rust workspace members (`auth/rust`, `sdks/rust`, `cli`, `core`, `server/store`, `server/rust`, `server/trainer`, `tests/harness`) + Python/TypeScript/Go SDKs. The mining-relevant surfaces: `sdks/rust/` (~20.7k lines — client transport, SSE, events, routing, trainer, decisions), `core/` (~3.4k lines — recipe planning: router/decision/distill/schedule/render/request), `server/trainer/src/lib.rs` (embedded Python runtime install + env-isolated spawn), `server/rust/` (API plane). Recipes: RouterRecipe (cheapest model meeting a quality bar), DecisionModelRecipe (calibrated answers to structured questions), SFTRecipe (shipped), DPO/GRPO/Cartridge/Embedding/Distill (coming soon rows). Trainer API paper library: GRPO, DAPO, Dr. GRPO, GKD, SDFT implementations ("See more in the paper library") + GEPA reflective prompt optimization (`sdks/python/grad/gepa.py`). CLI is agent-facing (`--json` everywhere, `grad docs list`, `grad doctor`).

## Ranked candidates (all decision content — NO GOAT cells; all NotBenchable-by-domain except R3b's benchable-shaped cell)

| # | Rule (proposed id) | Domain / grade | Source site @ pin | Notes |
|---|---|---|---|---|
| R1 | `client-redirect-same-origin-gate-bearer-never-crosses-origin` | sec InputValidation / B | `sdks/rust/src/transport.rs:640-670` + `MAX_REDIRECTS` 5 at :32 | Hand-followed redirect loop; typed `Error::Redirect` with per-reason refusals: "only GET and HEAD requests follow redirects" (:661) and "cross-origin redirect; credentials are never sent to another origin" (:664). THE DECISION CONTENT IS THE REFUSE-VS-STRIP-AND-FOLLOW CHOICE (r1 finding): the common alternative posture (reqwest's default policy) strips sensitive headers and FOLLOWS — legitimate for a resource-API CDN redirect, silent for a credential-leak redirect at a trust boundary. Two-regime carried in-rule. UPSTREAM: present (their own landed decision) → decision content only, never a PR. |
| R2 | `keyed-post-idempotency-retry-matrix` (working name) | io/concurrency (sec-adjacent) / B− | `transport.rs:4-12` (module doc, verbatim-quoted below) + the retry block `:675-690` | Two linked decisions (r1 finding): (a) REFUSE-DON'T-CLAMP — "A Retry-After longer than a call should block returns the error at once" (:12 doc; `too_long` arm returns `Err` at :683-685), the caller decides, the client never silently blocks past its budget; (b) CAPACITY-CAP-IS-NOT-RATE-LIMITING — "A 429 `queue_limit` … is never retried: it returns `Error::QueueLimit` at once" (refused BEFORE retry classification; positive instance of `batch-retry-ladder-classifies-failure-before-permanent-state` rust_perf B331 classify-at-first-sight). The keyed-POST axis (module doc :4-9, verbatim): every POST carries one `Idempotency-Key` across its retries so the server replays the first response; retry classes 408/429/5xx/timeouts/connection; keyed POST also 409-with-Retry-After; unkeyed POSTs only on 429 + connection-never-left. Zero corpus owner of the client idempotency-key axis (greps: `idempoten` → only sec entries_13's context prose + a rustc_errors comment). The entries_13 anti-regime ("idempotency keys/txnId that let the writer identify its own commit", sec B542) names grad's posture as the ESCAPE — face-cite both directions; T0 re-verifies the module doc at the fresh clone. |
| R3a | `sse-client-parser-line-cap` | sec InputValidation / B−, pre-registered demotion | `sdks/rust/src/sse.rs:29-50` (fully read this session) | `buf.extend_from_slice(chunk)` + per-line `data.push(...)` with NO cap anywhere (grep MAX/cap/truncate/limit = zero; both call sites — `events.rs` RunEventStream + `trainer.rs` sample stream — feed raw chunks). A hostile/misbehaving origin or middlebox balloons client memory with a newline-free stream. UPSTREAM: ABSENT at pin → fix-shaped, outbound-PR eligible (`SseParser` is pub, `lib.rs:63`). **Pre-registered demotion (r1):** if the attacker position can't be argued beyond hostile-origin at T0, demote to hardening note + PR lead per the security pre-flow's "missing limit without a demonstrated path" clause; the code's own Decode error naming "a proxy may be buffering the stream" (`events.rs` connect()) is the argument seed. |
| R3b | `incremental-parser-resumes-scan-at-last-offset` | rust_perf io / B, BENCHABLE-shaped | same `sse.rs:29-50` | The push-parser CPU axis (r1 finding): `feed()` runs `self.buf.iter().position(...)` from index 0 per chunk, `drain(..pos+skip)` is O(remaining) per line, each line copies twice (`to_vec` then `from_utf8_lossy`); a terminator-free prefix makes the rescan quadratic in (chunks × prefix). Cost path demonstrable WITHOUT an attacker: an ordinary buffering proxy or one long `data:` line. **Strongest kin (dedup run this session):** `bufread-scan-in-buffer-scratch-fragment` (entries_30, B244) whose context_notes carry "THE RESCAN-AVOIDANCE" verbatim (bstr io.rs:322-326) — THAT owns the PULL-side shape (fill_buf zero-copy drain, reused scratch, alloc axis; the buffer refills, never accumulates); THIS owns the PUSH-side shape (feed-bytes/pull-events accumulating buffer; offset-carry so the scan resumes at the last scanned position) — compose-cite both directions, rule-distinct (neither shape implies the other's obligation). Other `rescan` grep hits are unrelated prose (entries_39 fixture name, entries_142 raster prose); entries_103:38 a cross-reference, not a collision (r2). Exact semantics (same events, byte-identical parse) + deterministic scan-count fixture + quadratic→linear magnitude. **T0 pre-registers the fixture: chunk count × no-terminator-prefix length, bytes-scanned count** (r2 condition); keep-as-decision-content fallback if the validator can't host the cell. |
| R5 | `router-metadata-background-load-never-counts-against-deadline` (face-or-rule at T0) | rust_perf caching/concurrency / B− | `sdks/rust/src/routing.rs` consts + `InfoState` | Metadata TTL 300 s (`ROUTER_INFO_TTL`); background load timeout 5 s that "never counts against a select's timeout" (select deadline 3 s, `DEFAULT_ROUTER_TIMEOUT`); failure backoff 30 s sticky (`InfoState.failed`); `watch::Receiver` = single-flight metadata load. Faces: `singleflight-identical-work-per-content-key` (entries_83 — the watch::Receiver positive instance) + `compat-fallback-observable-once` (B508 — grad's `SelectResponse{fallback: bool, fallback_reason}` is the observable-fallback positive instance). The background-load-vs-deadline atom is the possible rule half; face-or-rule call at T0. |
| R7 | `repeated-observations-averaged-within-prompt-group` (face-or-rule at T0) | measurement-honesty / B− | `core/src/router.rs:1-60` | "Router groups are prompts, not rows" (module doc verbatim); explicit group ID wins, otherwise use the first 24 hex digits of the SHA256 digest of canonical turns (`sort_all_objects` then digest, :17-23); repeated observations averaged within group before scoring; `by_session` remap for single-session groups. Compose both directions with `score-is-lower-median-pair-never-mean` (B402 — THAT owns paired-control score selection with an anti-cherry-pick direction; THIS owns repeated-observation dedup weighting of the SAME prompt — adjacent, distinct axis). The canonical-content-digest group identity is the second atom. |

**Faces (count-neutral, positive instances, on their OWNERS):** deadline split — JSON calls carry a total per-request timeout; streaming downloads and SSE carry only connect + read-idle timeouts (`transport.rs` Deadline::Streaming doc) → `per-read-timeout-vs-request-deadline` (rust_perf entries_55) positive instance; env-isolated child spawn — `server/trainer/src/lib.rs` `isolate()` removes named variables including `DATABASE_URL`/`GRAD_DATABASE_URL`/`ADMIN_API_KEY_HASH`/`GRAD_SECRETS_KEY` names before exec → agent-child / B393 minimal-env positive instance; prefix-preserving secret redaction — `_redact_secrets` (rollouts.py:326-336) keeps the header prefix ("Bearer [REDACTED]") across a 3-group match → SensitiveData family (`sensitive_data_boundary` owns the regex-boundary axis — compose; Python source, Rust fixture per the transcription law); stream-reconnect policy — first connection failure returns at once, an OPEN stream reconnects ≤ 20 (`MAX_EVENT_RECONNECTS`) with 500 ms base backoff + Last-Event-ID resume + cursor dedup (`events.rs`) → face-or-rule vs B331 at T0; stream content-type gate naming the proxy ("expected a text/event-stream response, got '…' (a proxy may be buffering the stream)", events.rs connect()) → diagnosability note on the same host.

**Dropped from corpus, kept as lane intel:** budget-cap honest billing — `max_cost_usd` validated positive at plan time (`core/src/request.rs:208-209`); the run stops with status `stopped_budget`; "It counts the whole step that crossed max_cost_usd; billing stops at the cap" (`sdks/rust/src/generated.rs:3184`); resume with a higher cap keeps checkpoints (generated.rs:3323) — product/eval-harness lane intel, not a Rust-shaped corpus rule. Cost estimates at plan (`grad train --plan`). Calibrated LRs (below).

## Dedup evidence (live greps this session, both vocabularies, over `src/domains/*/corpus`)

- `idempoten` → sec entries_13 context prose only + a rustc_errors test comment — zero owners of the client idempotency-key retry axis. entries_13's ANTI-REGIME names grad's posture ("idempotency keys … that let the writer identify its own commit") — face-cite, not collision.
- `redirect` → `open-redirect-unvalidated-target` (sec foxguard, server-side target validation) only — zero owner of the client redirect-following credential axis.
- `sse|server-sent` → zero rules; only `server_read_timeout`'s long-poll context mention (server-side deadline axis).
- `queue.limit|queue_limit` → zero.
- `retry.after` → sec entries_13's ownership rule (a different axis — retried-create outcome ownership).
- `long.poll` → `server_read_timeout` context only.
- `redact` → `sensitive_data_boundary` (boundary-miss axis — compose).
- R3b kin: `bufread_scan` → `bufread-scan-in-buffer-scratch-fragment` (entries_30:183) — the pull-side rescan-avoidance owner, compose-cited; `rescan|offset-carry` greps → unrelated prose only.
- The cross-domain HTTP-client family (~10 rules: `connect-timeout-walk-over-resolved-addrs`, `per-read-timeout-vs-request-deadline`, `server-connection-without-read-timeout`, `egress-clients-built-at-one-construction-site`, `auth-header-not-marked-sensitive`, `http-proxy-uppercase-ignored-httpoxy`, `client-ip-from-untrusted-forwarded-header`, `custom-header-mutation-gate-unanswered-preflight`) — none owns the redirect-credential, idempotency-key, SSE-parser, or offset-carry axes. Product coverage: grad extends this family on the client-transport axis (reqwest-ecosystem adjacent).

## Lane intel (HIGH)

**The decision-family finding (the big one).** `core/src/decision.rs`'s private `Question` enum parses questions as `Noul | Choice(Vec<String>) | Score { names, levels, range }` — the SAME question-shape vocabulary as the fleet's decision_wire (`choice`/`score`/`noul`, verified both sides this session: reflex `src/serve.rs:488` `Answer::noul(...)`, engine.rs noul precedent comments; grad `core/src/decision.rs`). Per the r1 correction this is **harness-comparable, never "near-drop-in"**: the enum is a private config parser, not a wire type — variant-shape agreement is evidence the question shapes line up, NOT that answers, calibration, or wire format are comparable. A reflex adapter lane mapping grad's served output onto decision_wire `Answer` is a PRECONDITION for any suite seating (the laya/CLM/GLiNER comparison-lane class). Consequence: a grad-trained decision model is a candidate lane for reflex comparison arenas AND for the decision-index-beat lane's "distill the competitor / find or fine-tune a teacher" steps, at managed-training cost (README.md:77 toy-run figure: "This run would cost about $0.02, covered from your free credits" — a located 0.8B/2-epoch Yoda SFT example, never a general-cost claim; r2 corrected my $0.01 misquote and both $0.01 strings live only in test fixtures). Lineage: the coined "noul" on both sides makes shared lineage PLAUSIBLE — **UNKNOWN is the recorded verdict; no lineage claim in this note or the rethink pointer.** Recommended (named, not filed by this verdict): a dated pointer row in riir-rethink (the decision-index-beat lane's records) + optionally a reflex harness lane candidate issue.

**Secondary lane intel.**
- riir-train (reference-design pointers): the Trainer API paper library (GRPO, DAPO, Dr. GRPO, GKD, SDFT — runnable implementations over a forward_backward/optim_step API, `docs/TRAINER_API.md` + `sdks/python/grad/`), `core/src/schedule.rs` calibrated_lrs per recipe with sqrt-batch scaling ("calibrated for {name} at batch 128, sqrt batch scaling" — the lr_source string is in-source), recipe-kind batch defaults (grpo `(items/4).clamp(4,32)`), the budget-stop semantics above, and GEPA reflective prompt optimization (`gepa.py` — {reward, scores, feedback} contract over BYO eval rollouts). The fleet has its own loss family (riir-train `loss_*` + `degrpo*`) — grad is a reference DEFAULTS comparison, not a port source.
- Routing watch-only: RouterRecipe (cheapest model meeting a quality bar from prompt+score data) parallels riir-router / instinct escalation vocabulary. No lane claim.
- Product-coverage axis: the corpus's reqwest/HTTP-client family deepens (client-transport axes above) — modest YES.

## Procedure axis — YES-weak (amend-first)

`riir-rethink/.agents/skills/decision-index-beat/SKILL.md` gets ONE appended section: "External teacher/candidate services — the managed post-train lane (grad)" (trigger overlap verified by charter text: "find or fine-tune a teacher"; no other standing skill claims managed-post-train usage — the two nearest by trigger text are decision-index-beat itself and gram-it's vibe lanes, neither owns it). Steps: import traces (`grad datasets import …`) → `--plan` cost gate → `train --max-cost-usd … --wait` → `grad artifacts download` → seat as external teacher/candidate. Gates: `grad doctor` (stack + auth), the plan-time cost estimate within budget. **The modelless-mandate line (r1 condition):** grad is an EXTERNAL teacher/comparison candidate whose training happens OFF-FLEET (their cloud or the user's own infra); it is never a fleet training path — training stays in riir-train, and rethink/reflex only consume the downloaded artifact. NOT a new skill (stacking law).

## Caveats

- Beta repo, pushed the day of inspection — every quote re-verifies at the batch T0 fresh clone; the pin `151d2dd63` is load-bearing. The r2 cost-figure correction is the live demonstration of why (README drifts).
- The mining-relevant surface is the RUST client + core planner; the server plane (Postgres/S3/Redis store, queue, billing) was STRUCTURE-read only (module names + the trainer install path) — unread files marked unverified, re-read at mine time per the inspection protocol.
- All fixtures at batch time are ORIGINAL minimal Rust reproductions (never grad source pasted) per the corpus fixture law; grad is MIT so transcription is licensed, but the fixtures stay originals.
- The lane-intel cost figure is the README's own toy-run example — never quote it as a general training price.
- The "noul" lineage question is UNKNOWN by record; treat the vocabulary match as convergence-evidence only.

## Queue slot

Plan 544 claimed at `cc56e566`. The checkpoint below supersedes the initial candidate ranking.

## Provenance

- Verdict gate: `request_verdict` session `bba6726d-5578-48b8-9115-7fbcc97bf6fd` (claude_code reviewer), r1 REVISE → r2 AGREE; the reviewer re-checked the pin in the clone directly (transport doc block, entries_30 kin, README cost line) and handed back two citation corrections, both folded.
- Session: zed@m3, epoch 1797517000 (2026-12-17).
- Cleanup: `rm -rf riir-refine/.raw/grad` rides the filing commit.

## Mining checks at cc56e566

Fresh MIT checkout at the source pin. In `transport.rs`, lines 258–279 define the policy predicates and 645–690 combine them with limits. Normalize resolved URLs before comparing origins. A missing location follows the ordinary error path. Reuse one key throughout a logical operation. The retry fixture covers HTTP responses only. Connection loss and authentication refresh have separate branches.

The server redirect rule in sec entries_02 validates a target supplied to a server. R1 protects the client across hops. The ambiguous-create rule in sec entries_13 verifies ownership after an ambiguous response. R2 decides whether a replay is allowed. In rust_perf, entries_30 handles fragments in a pull reader. R3b tracks the first unexamined byte in a push reader, including a pending CR across chunks. Streaming deadline examples belong in entries_55. A reconnect after an established stream uses the retry classification from entries_64 with a cursor and deduplication (`events.rs` 253–273, 317–356, 401). The trainer removes a list of named variables (`server/trainer/src/lib.rs` 35–51). The Python replacement preserves a matched prefix (`rollouts.py` 326–336).

### OwnerGate decisions

- R5 SKIP standalone, Claude `4c0cacea-45ac-475c-af55-3d2f577641c5`. Use the singleflight and observable fallback examples in rust_perf entries_83 and entries_160. The separate bootstrap wait applies only with no cached metadata and no fallback (`routing.rs` 380–395). It can increase overall time. A strict end-to-end budget must cover both waits.
- R7 DO standalone, Claude `85249816-2168-455f-b891-2b03e81a4edc`. B402 selects a representative trial. Equal prompt weights address repetition within each model and split before combining groups (`core/src/router.rs` 15–43, 273–277, 338–340). A row-weighted policy remains appropriate for a traffic-weighted target.
- R3a stays a hardening note. The public parser accumulates partial lines and event data (`sse.rs` 29–50, 86 and `lib.rs` 63). A diagnostic mentioning proxy buffering supplies no evidence of an independent actor controlling the stream.

### Original decision fixtures

The inputs below assume resolved origins and a service that guarantees keyed replay. A queue capacity refusal is distinct from ordinary throttling.

```rust
use std::time::Duration;

type Origin<'a> = (&'a str, &'a str, u16);

fn follow(method: &str, initial: Origin<'_>, next: Origin<'_>, followed: u8) -> bool {
    followed < 5 && matches!(method, "GET" | "HEAD") && initial == next
}

fn replay(method: &str, keyed: bool, status: u16, delay: Option<Duration>,
          capacity_refusal: bool, remaining: u8) -> bool {
    if remaining == 0 || capacity_refusal || delay.is_some_and(|d| d > Duration::from_secs(60)) {
        return false;
    }
    match status {
        429 => true,
        409 => keyed && delay.is_some(),
        408 | 500 | 502 | 503 | 504 => keyed || matches!(method, "GET" | "HEAD" | "PUT" | "DELETE"),
        _ => false,
    }
}

fn balanced(groups: &[&[f64]]) -> Option<f64> {
    let (total, count) = groups.iter().filter(|g| !g.is_empty()).fold(
        (0.0, 0usize), |(s, n), g| (s + g.iter().sum::<f64>() / g.len() as f64, n + 1)
    );
    (count > 0).then(|| total / count as f64)
}

#[test]
fn redirect_boundary() {
    let home = ("https", "a.example", 443);
    for method in ["GET", "HEAD"] {
        assert!(follow(method, home, home, 4));
        assert!(!follow(method, home, home, 5));
        for other in [("http", home.1, 443), ("https", "b.example", 443), ("https", home.1, 444)] {
            assert!(!follow(method, home, other, 0));
        }
    }
    assert!(!follow("POST", home, home, 0));
}

#[test]
fn response_policy() {
    let limit = Some(Duration::from_secs(60));
    for keyed in [false, true] {
        for hint in [None, limit] {
            assert_eq!(replay("POST", keyed, 409, hint, false, 1), keyed && hint.is_some());
            assert!(replay("POST", keyed, 429, hint, false, 1));
            assert!(!replay("POST", keyed, 429, hint, true, 1));
            for code in [408, 500, 502, 503, 504] {
                assert_eq!(replay("POST", keyed, code, hint, false, 1), keyed);
                assert!(replay("PUT", keyed, code, hint, false, 1));
            }
        }
    }
    assert!(!replay("GET", false, 503, Some(Duration::from_millis(60001)), false, 1));
    assert!(!replay("POST", true, 503, limit, false, 0));
    assert!(!replay("POST", true, 404, limit, false, 1));
}

#[test]
fn group_weighting() {
    let a = [1., 1., 1., 0.];
    let b = balanced(&[&[0.625; 3], &[0.625]]).unwrap();
    assert!(a.iter().sum::<f64>() / 4. > b);
    assert_eq!(balanced(&[&a[..3], &a[3..]]), Some(0.5));
    assert!(0.5 < b);
    for first in [&[0., 1.][..], &[0., 1., 0., 1.]] {
        assert_eq!(balanced(&[first, &[1.], &[]]), Some(0.75));
    }
    assert_eq!(balanced(&[&[]]), None);
}
```

### R3b acceptance criteria

Require identical record bytes, including CRLF split across pushes, empty lines and pending suffixes. For k equal chunks of width w without a terminator, require exactly wk(k+1)/2 inspections for restart and wk for carry. This counts delimiter probes only. It excludes copying, storage and wall time.

```rust
fn records(chunks: &[&[u8]], carry: bool) -> (Vec<Vec<u8>>, Vec<u8>, usize) {
    let mut buf = Vec::new();
    let mut rows = Vec::new();
    let mut cursor = 0;
    let mut probes = 0;
    for chunk in chunks {
        buf.extend_from_slice(chunk);
        let mut start = 0;
        if !carry {
            cursor = 0;
        }
        while cursor < buf.len() {
            let byte = buf[cursor];
            probes += 1;
            if byte == b'\r' && cursor + 1 == buf.len() {
                break;
            }
            if matches!(byte, b'\r' | b'\n') {
                rows.push(buf[start..cursor].to_vec());
                cursor += usize::from(byte == b'\r' && buf.get(cursor + 1) == Some(&b'\n'));
                start = cursor + 1;
            }
            cursor += 1;
        }
        buf.drain(..start);
        cursor -= start;
    }
    (rows, buf, probes)
}

#[test]
fn splits() {
    let bytes = b"one\r\ntwo\rthree\n\ntail\r";
    for i in 0..=bytes.len() {
        for j in i..=bytes.len() {
            for carry in [false, true] {
                let (lines, tail, _) = records(&[&bytes[..i], &bytes[i..j], &bytes[j..]], carry);
                assert_eq!(lines, [&b"one"[..], b"two", b"three", b""]);
                assert_eq!(tail, b"tail\r");
            }
        }
    }
}

#[test]
fn probes() {
    for k in [1, 2, 8, 64] {
        for w in [1, 7, 128, 1024] {
            let block = vec![b'x'; w];
            let mut chunks = vec![block.as_slice(); k];
            let expected = vec![b'x'; k * w];
            for carry in [false, true] {
                let (lines, tail, n) = records(&chunks, carry);
                assert!(lines.is_empty());
                assert_eq!(tail, expected);
                assert_eq!(n, if carry { k * w } else { k * w * (k + 1) / 2 });
            }
            chunks.push(b"\r");
            chunks.push(b"\n\n");
            for carry in [false, true] {
                let (lines, tail, _) = records(&chunks, carry);
                assert_eq!(lines, [expected.as_slice(), b""]);
                assert!(tail.is_empty());
            }
        }
    }
}
```

Standalone Rust tests passed 5/5 with warnings denied in both builds. Extract the two Rust blocks below the mining checks into one file and run `rustc --edition 2021 --test -D warnings -C opt-level=0`, then repeat at level 3. This verifies the proposed decisions and record framing. Full event decoding and retrieval gates remain open.
