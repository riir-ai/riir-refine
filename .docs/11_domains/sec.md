# `sec` — security-pattern fixing (4th retrieval domain)

> Phase 0+1 shipped 2026-08-22 (Plan 018 / Proposal 004 / Research 078-079 /
> Bench 046). Opt-in feature `sec`, default-off — promotion needs measured
> consumer pull (the `rust_perf` precedent). **Phase 2 (Batch 88) landed

**Batch 651 (konyok, Plan 670, 2027-01-01): sec 185 → 186.** `internal-error-redaction-log-correlation` [SensitiveData: internal error text goes to the log under a number, and the client gets the number], with a face on `client-redirect-same-origin-gate-bearer-never-crosses-origin` || **Batch 650 (lumen, Plan 669, 2027-01-01): sec 183 → 185.** `in-process-media-input-allowlist-probe-bypass` [InputValidation: demuxer and protocol allowlists before the open, and a codec check after it for the demuxer that ignores the list] + `request-error-messages-drop-credential-bearing-url` [SensitiveData: take the URL out of a request error before formatting it, and keep the cause from the source chain], with faces on `request-amplification-guard-before-expensive-path` and `egress-resolve-pinned-address-validate` || **Batch 646 (mr-boxington — Plan 652, 2026-12-29): sec 182 → 183.** `entries_24` ×1: `cache-key-digest-proves-match-not-secrecy` [InputValidation suggest-only — a key/digest stored beside a shared or remote-cache entry proves the value matched at store time and nothing about secrecy — the descriptor is a blob in the shared cache too and a script may watch a token (the field doc verbatim); environment_digest = blake3 over the portable spelling, unset ships null, the cargo_environment FIXED list the key-completeness half; jdx/mr-boxington @ `8c0ebfe2` MIT, build_script.rs; distinct-from the constant-time-compare token-verification axis, entries_01] || **Batch 623 (permalloy — Plan 616 / Research 620, 2026-12-27): sec 181 → 182.** `entries_23` ×1: `private-folder-triad-check` [InputValidation suggest-only — uid + 0o022 + ACL-allow-scan admission triad at folder open; WRITE-tamper scope (0o022 blocks other WRITERS, never readers — not confidentiality), deny-only ACLs pass, flock LOCK_EX|NB InUse; 0xbyt4/permalloy @ `1f2713804` MIT, disk.zig:243-279; faces ×5 on entries_09 ×3 + entries_01 + entries_05] || prior **Batch 616 (google/vrooom — Plan 605 / Research 610, 2026-12-26): sec 179 → 181.** `received-memfd-seal-checked-before-size` and `memoized-depth-cap-checks-depth-plus-height` (`entries_22`, `InputValidation`, suggest-only). Both are guards that exist but run in an order that defeats them.

**Batch 613 (the alderson transcription — Plan 606 / Research 611, 2026-12-26): sec 178 → 179.** `signed-webhook-timestamp-and-body` (`entries_21`, `CryptoHygiene`, suggest-only; divergentlabsxyz/alderson @ `f305633f`, Apache-2.0): outbound deliveries sign `"{ts}.{body}"`. Detector `webhook_replay_binding`. `keyed_state_cap` also stops treating a wipe-at-cap as a guard and now sees `contains_key` under `!`. Census over 14,925 files: 0 new findings and 0 lost ones from either detector. 3 count-neutral faces.
**Batch 563 (the ugoa/monet transcription sec half — Plan 577 / Research 584, 2026-12-25): sec 176 → 178 — TWO suggest-only `InputValidation` rules in `entries_20`, the web-trust serving family seed: `cors-wildcard-credentials-constructor-refusal` (S1 — the BOTH-DIRECTIONS builder assert with the named const message "CORS can't allow credentials for any origin, because browsers refuse them with `*`" — the impossible policy is unrepresentable at CONSTRUCTION, the enforcement plane beside B329's serve-time gate) and `negotiation-carry-vary-and-weak-304` (S2 — the negotiated-response carry as one rule: `Vary` on every response in the family even when THIS response went out uncompressed (RFC 9110 §12.5.3 posture), the 304 repeats the 200's Vary, the compressed-held client's strong tag gets the weak form on revalidation (a strong tag would revalidate the WRONG representation — a content-deception class), `Vary: origin` on echo unless wildcard, the preflight vary pair). + 3 count-neutral faces on their OWNERS same commit (entries_01 B337 += the socket-FILE stale heal [is-socket ∧ ConnectionRefused conjunction] + the TCP unconditional-reuseaddr anti-instance rider; entries_01 B329 += the WS allowed_origins positive instance + the absent-Origin carve; entries_02 B374 += the pre-parse size_hint().lower() instance at two sites). The rust_perf half (8 rules + its 4 faces) is recorded in `.docs/11_domains/rust_perf.md`. Source: ugoa/monet @ `0e2dd7d4678cc07591e4df4b06577a2293e5603b` (MIT; clone `.raw/monet`, quotes byte-verified at the pin). Fixtures `b563_sec` (standalone debug AND -O).
**Batch 605 (the tellus transcription sec half — Plan 600 / Research 605, 2026-12-24)** adds one InputValidation rule, bringing the count to 176. `registration-snapshot-reassembled-receive-side-capped` (tellus-rs/tellus @ `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` Apache-2.0, receptionist.rs:37-40 + :513-548): the decode-bounded family's MULTI-CHUNK member — a receive-side reassembly is bounded at every stage of the grammar: the registry count caps at intake (MAX_REGISTRATIONS 1<<20), the total caps at the manifest (MAX_SNAPSHOT_BYTES 64<<20), each chunk is budget-checked DURING reassembly (never audited at the end), chunks land in a sparse buffer sized to the DECLARED total (arrival order cannot grow it), stale transfers drop BEFORE buffering, a malformed chunk drops the WHOLE snapshot with a counted warn — partial acceptance is the vulnerability; the per-chunk budget is `per-item-bound-not-batch-max`'s arrival-time instance; adjudicated vs length-prefix-validate-before-alloc (single-buffer gate) both directions. Faces ×3 count-neutral on their owners: entries_03 wire-decode ← the trailing-bytes-refuse-exactly-one-value consumption law (codec.rs:509-513); entries_13 retry-after-ambiguous-create ← the append-plane ambiguous-outcome + replay-as-reconciler + the EMPTY-APPEND count-blindness atom (postgres lib.rs:121-139 'The row count cannot reveal the conflict of an empty append!'); entries_02 read-timeout ← the handshake-wait-bound-derived-from-heartbeat + dial+accept symmetry + happy-path-free atoms (peer.rs:374/:2891-2892/:2910-2911). Detector none at landing. Fixtures b605_sec standalone debug AND -O.

**Batch 558 (the coldwave engine transcription sec half — Plan 572 / Research 578, 2026-12-19)** adds two Ffi rules, bringing the count to 175. (1) `flat-number-ffi-surface` (Coldwave-Engine/coldwave @ `3b7ef0aeff2dcfa2c81be47e9258709f6439642f`, Coldwave License transcription-only, DISCIPLINE.md §2): the foreign-FFI surface-shape design law — a foreign library's shim takes numbers/arrays-of-numbers/handles so NO foreign structure is ever declared in Rust ('so no Box2D structure is ever declared in Rust' verbatim); a #[repr(C)] struct mirror silently misreads when the foreign side drifts (field insertion shifts every later read), the flat surface reads by declared arity and refuses a mismatch loud; kin out-param (compose) + wire-decode/extern-fn/arc (the avoided consequences). (2) `opaque-provenance-ffi-tile` (recast.rs:62-64 — the research note's ffi.rs cite corrected at the reader sheet): cross-FFI BYTES enter only through an opaque provenance type the producer alone can construct — 'a tile is a type no other code can make or change' verbatim; the raw seam cannot tell baked from forged, the type wall makes forgery unrepresentable; adjacent-distinct compose with wire-decode-bounded-fieldwise (construction-time provenance vs decode-time verification — stack, never merge) + slot-token (the release-time sibling). Detector none at landing (design-time contracts, the B412 posture). Fixtures b558 f558_r7a/f558_r7b standalone debug AND -O.

**Batch 556 (the 12-17 delta sweep's sec pool head — the tensorfold agent-policy cluster, 2026-12-18)** adds three InputValidation rules, bringing the count to 173. (1) `compound-package-install-network-override` (tensorfold 9ac2a436): a capability-class network override keys on the STANDALONE shape of the command — one shell invocation, no control operators / redirections / command substitutions / leading env assignments — never the classification alone; a compound line whose head or body is a package install keeps the network DENIED and asks even in the permissive mode; the standalone shape unchanged. (2) `credential-read-approval-position-independent` (tensorfold ab7989d4): a credential approval reason computed by a pattern lane is its own verdict, checked BEFORE any permissive-mode class bypass — a head-derived class-miss must never demote a computed credential ask to silent (embedded readers, subshells, newline chains, unlisted utilities like sort/cut/ln all ask). (3) `approval-scope-key-input-completeness` (tensorfold 2cec9dd5): a saved approval scope key is derived from the FULL normalized input — per-field targets, sorted keystroke modifiers, digests of typed text and form fields (never plaintext in key or label), the raw trimmed command classified and hashed as-is. Faces ×2 count-neutral on entries_03 hosts: the eb9ae81d display-honesty instance (controls/bidi as `[U+XXXX]` escapes + blank-line collapse + LTR pane, the command bytes unchanged) on `unicode-deception-trojan-source-identifiers`; the c6e6f67f owned-path + exclusive-0600 temp arm (world-shared /tmp fallback dropped, per-user root refuses typed, dirs 0700 owned-verified, temps O_EXCL|O_NOFOLLOW 0600, atomic rename, read-side ownership verify) on `predictable-temp-dir-security-operation`. Source: ashhart/tensorfold @ `858931301` (Apache-2.0), every commit body + diff read first-hand. Fixtures b556_sec 8 arms standalone debug AND -O.

**Batch 555 (the post-mining-intake head solo, 2026-12-18)** adds the P114 intake-conversion rule, bringing the count to 170. The walk×strict-parse availability law — a directory walk or keyed store-read that feeds EVERY entry into a strict parser and propagates the parse error turns one foreign/corrupt/foreign-version entry into a hard failure of the whole operation; the walk arm skips non-owned entries (marker-gated) and degrades per-entry failures to a counted warn; the hot keyed-read arm degrades to a typed MISS with a loud named log ("a miss rather than a failed compilation; the miss path overwrites it"). Fail-closed boundary: when the parse IS the load-bearing decision, the strict failure is correct — a silent skip is a fail-open hole. Source: mozilla/sccache @ `97bd4af` (Apache-2.0), both instances re-derived in-source (the debug walk + the hot `generate_hash_key` cache read behind a ProcessError-only downcast); upstream main `d4fbd237c7` read 2026-12-18 carries the exact remedy shape. Fixtures b555_sec 6 arms standalone debug AND -O.

**Batch 552 (Plan 535 / Research 535, 2026-12-17)** adds four metal-virtio rules, bringing the count to 169. The parse-once snapshot law — input a second writer can mutate between validation and use is copied to a private buffer ONCE; only the copy is parsed; oversize answers from its header alone. The exact-denial sandbox self-check — every named check present AND denied, any ALLOWED or MISSING refuses, work held until verified, on a deadline. The generated-allowlist law — methods with unchecked index/offset/range args are LEFT OFF by construction, omissions counted into a reasons file, reviewed exemptions explicit named sets. The quota-release law — accounting releases at the resource's ACTUAL free, never at the free request; in-flight users keep the count. Source: defilantech/metal-virtio @ `39d1bfc6` (Apache-2.0); fixtures b552_sec 16 arms standalone debug AND -O.

**Batch 549 (Plan 544)** adds a client redirect suggestion, bringing the count to 165. Compare the resolved scheme, host and effective port before following a redirect. Limit the number of hops and the methods eligible to replay.

**Batch 542 (2026-12-16, Plan 541 / Research 541)**: sec 159 → 164 — the ReFlex findings-transcription (`entries_13` ×5, all suggest-only NotBenchable-by-domain; reflex-prover/reflex @ `e244672c` MIT, the T0 re-derivation of ALL the verdict's graded rows from the per-case findings docs — two independent reader passes, ALL FIVE SURVIVED + the KAD-03 face; corrections carried in-rule: findings-doc ids KAD-11/12/13 + E1b/E1c, the raft-rs `#600` strike, the quinn premise inversion, D1-only grounding): `retry-after-ambiguous-create-reverifies-outcome-ownership` (delta-rs D1) + `config-bound-checked-at-intake-not-at-use` (libp2p KAD-11/12/13 + smoltcp TCP-02/03) + `credit-check-arithmetic-matches-its-saturating-counter` (quinn Q5, Numerics) + `response-binds-to-request-instance-not-reused-slot` (raftrs Finding 9) + `replayed-op-revalidation-must-not-reject-own-recorded-decision` (qdrant E1b/E1c); the KAD-03 face folded count-neutral onto `quorum-counts-distinct-senders-not-message-multiplicity` (entries_12 — the direction split: PBFT duplicate senders = safety hole, KAD-03 duplicate destinations = liveness hole); fixtures b542_sec standalone debug AND -O, 0 warnings, both postures exit 0. Prior **Batch 539 (2026-12-16, Plan 536 / Research 536)**: sec 156 → 159 — the InVeil protocol-verification transcription (`entries_12` ×3, all InputValidation suggest-only): R1 `quorum-counts-distinct-senders-not-message-multiplicity` (the PBFT/Tenderbake TLA+-confirmed quorum law — a quorum certificate counts DISTINCT SENDER ids, never message multiplicity: one Byzantine replica's two signed view-change messages for one view fill two quorum slots under message-counting; the `< cap` twin counted the same way) + R2 `authority-transition-adopts-latest-committed-state` (the Tenderbake handover law — a new primary ADOPTS the newest committed checkpoint as its log floor; its own stale log never seeds sequence numbers, the seq-1 reuse re-commits old payloads; the missing half the source's own TODO marks) + R3 `effect-write-scoped-to-canonical-handling-path` (ProcessState — `update_endorsable` writes its lock ONLY on the canonical phase path; the observer path collecting the same quorum advances without the lock, and the decided block reads a lock never written — the source's in-tree counterexample); verse-lab/InVeil @ `42ff1c9e` Apache-2.0 + arXiv:2612.22330v1; **R3 gate PASSED** — the `updateEndorsable` passage found verbatim in-tree; fixtures b539_sec 22/22 standalone debug AND -O; detector none at landing (quorum/multiplicity and lock-write placement are runtime facts). Prior **Batch 520 (2026-12-14, Plan 496)**: sec 154 → 156 — the 12-14b delta-sweep staged pool sec half (`entries_11` ×2, all suggest-only NotBenchable-by-domain): R1 `submission-outcome-unknown-retains-operands-until-confirmed` (DropLeak #6 — the submission-OUTCOME member of the leak family: ownership records PRE-RESERVED before any queue work, recorded on success OR unknown execution, operands retained until a wait/drain confirms, a racing free deferred and destroyed ONCE at the confirmed collect, the drain must SUCCEED before the uncertain flag clears; compose B439 device-live-resource [the WHEN-TO-LEAK pole] + B500 failed-gather [dispose-on-KNOWN-failure — the two-regime pair by outcome certainty] + ambiguous-outcome-staging-retention [the remote-staging cousin]; ashhart/tensorfold @ `bf6e200a` + `e11f73b6` Apache-2.0) + R2 `recv-retries-after-readiness-consumed-by-correlator` (ProcessState — a POLLIN readiness can be consumed between the poll and the recv by an internal stale-reply discard: the recv retries the typed transient, NEVER re-sends [send_multipart.call_count == 1 pinned], empty readiness exits typed, the deadline bounds the loop; compose notify-enable-before-poll-race B452 [the registration-side twin]; vllm @ `2af61a3` #74104 Apache-2.0); fixtures b520_sec 21/21 standalone debug AND -O; detector none at landing. Prior **Batch 518 (2026-12-14, Plan 494)**: sec 152 → 154 — the 12-13d delta-sweep staged pool sec half (`entries_10` ×2, all suggest-only NotBenchable-by-domain): R8 `expm1-polyfill-band-covers-loss-region` (Numerics — the PROVIDER-side polyfill accuracy law: the switch band covers the loss region (|x| < 0.5 for expm1, not 1e-5), the Horner x·p fold-proof spelling (never crosses +1/−1), degree keyed at comptime by mantissa bits (9 f32 / 15 f64), specials kept; compose B366 kl-penalty-exp-minus-d-cancellation both directions; shardl/cubecl @ `46939d0` #2153 MIT) + R9 `unproved-completion-poisons-and-retains` (DropLeak — a completion whose drain FAILED poisons the engine and RETAINS the owner, every downstream gate answers the typed unproved error, checkHealthy before each submit; compose B439 device-live-resource + B500 failed-gather; ashhart/tensorfold @ `69c45323` Apache-2.0); the pool's R10/R11 measurement rows re-routed to rust_perf at authoring (no trust boundary — the disclosure rides entries_166's header); fixtures b518_sec 14/14 standalone debug AND -O; detector none at landing.

**Batch 516 (2026-12-14, Plan 492 / Research 516 residue)**: sec 146 → 148 — the subrosa residue, the two rows plan 488 T3b deferred (rebasedinc/subrosa @ `02146cb9` Apache-2.0, all suggest-only, fixtures `b516_sec` 15/15 standalone debug AND -O, amo's lane f6cdefc1): `step-summary-bounded-rows-counted-never-silent` (InputValidation — the host-cap counted-past law: rows past the table cap tallied + one disclosure line, the step summary kept below the host's silent-drop cliff, the message cut at a whole line with the past-bound text relocated as guarded plain lines — never a silent truncate) + `panic-across-channel-caught-then-resumed` (PanicSafety — catch_unwind at the producer, custody released before the send on every path, the Result crosses the channel verbatim, resume_unwind at the consumer).

**Batch 515 (2026-12-13, Plan 491 / Research 515)**: sec 148 → 152 — the mlx-serve v26.12.3 T9 staged pool sec half (ddalcu/mlx-serve @ `00687aa` tag v26.12.3 MIT, all suggest-only, fixtures `b515_sec` 5/5 standalone debug AND -O, 3 count-neutral faces on entries_02 ×2 + entries_03; `entries_09` — 08 taken by B516 mid-task, the first-allocation law, the sec chains rebased 146→148 B516 →152 B515): `gumbel-uniform-kept-below-one` (Numerics — a transform divergent at u∈{0,1} generates its uniform STRICTLY INSIDE (0,1) by arithmetic, never by a clamp: the +½-shift hash scale keeps endpoint hashes finite; sampled AND speculative decode share the noise, so one infinite score poisons both; adjudicated vs logit-clamp-epsilon-absorption B366 — input-domain clamp vs arithmetic interiority) + `loopback-is-not-an-auth-boundary` (InputValidation — the strict posture REMOVES the loopback exemption: the app's own requests and every launched agent carry the LAUNCH key; local trust is explicit-credential, never network-position; the DEFAULT-OFF posture carried in-rule per the T0 falsifier) + `timing-oracle-record-loopback-by-default` (InputValidation — a persistent served artifact whose hit/miss moves latency is a TIMING ORACLE; loopback-only under a key, sharing opt-in, LAN peers must not see the record's SHAPE; the key-blind gate + the 0.0.0.0 default bind posture stated in-rule per the T0 falsifier) + `noop-config-option-refused-by-name` (InputValidation — an option with no behaviour is a promise the engine does not keep: a config key no code path reads is REFUSED BY NAME at bind, never accepted-and-ignored; adjudicated vs retired-mode-named-refusal-not-deletion B402 — declared-modes vs no-reader-options, adversarial both directions). Faces: F3 the 144-bit CSPRNG tool-call-id + randomSecure capability-binding extension on predictable-rng-for-secret-material + F4 the auth-gate-before-body-read positive instance on request-amplification-guard-before-expensive-path + F5 the releasePromise every-exit-path instance on failed-gather-disposes-every-acquired-seal.

**Batch 512 (2026-12-14, Plan 488 / Research 516)**: sec 140 → 146 — the rebasedinc/subrosa distill sec half, the publish-side trust plane (rebasedinc/subrosa @ `02146cb9` v0.2.0 Apache-2.0, all InputValidation suggest-only, fixtures `b512_sec` 9/9 standalone debug AND -O): `portability-gate-content-scan-machine-private-paths` (the verdict's R4 LEAD — an artifact leaving the machine is content-scanned for machine-private path prefixes at the egress boundary; the sliding window carries max_prefix_len−1 bytes across the 64 KiB read chunks so a prefix split across a boundary is still caught; the private set = project root / sysroot / store root / cwd / home in RAW + CANONICALIZED form, deduped by prefix-subsumption; a short read refuses the same way, 'an output contains a physical path or changed during capture'; adjudicated vs `load-path-per-component-trust-walk` B483 — the LOADER's ingress trust walk vs the PUBLISHER's egress content scan, compose both directions) + `same-action-different-tree-publish-refused` (R3's survivor — a content-addressed shared store is append-only at the IDENTITY level: on a publish collision the existing record is re-verified (signature BEFORE parse) and its tree compared; different tree refuses 'the team already published another tree for this action', identical is idempotent Ok; the read side binds namespace + expected action the same way; adjudicated vs deletion-fence B474 (delete vs re-publish) + cache-hit-verifies B483 R5 (read side vs write side) both directions) + `key-derived-sampled-verification-of-shared-cache` (the drop routed from Batch 510 — trust in a shared cache is bounded by a MEASURED audit: `verify-sample` 1/N (default 1/64) of served hits are REBUILT locally and tree-compared against the published manifest; the sampler is derived from the action key's own bytes (`u32::from_le_bytes(key[..4]).is_multiple_of(N)`) — deterministic, stateless, every consumer agrees; a mismatched audited rebuild refuses InvalidData ('team verification of {key} expected {tree} and built {tree}') and the local result never republishes over it; adjudicated vs cache-hit-verifies B483 R5 — payload verify every hit vs a sampled FULL rebuild, strictly stronger and strictly costlier, compose) + `ci-log-workflow-command-stop-token` (runner-grammar log injection — text a CI runner parses for workflow commands is untrusted input: escape per the runner's grammar (`%` FIRST so %25 unescapes last; CR/LF for messages, + `:`/`,` for properties) or wrap between `::stop-commands::<token>` / `::<token>::` where the token is PER-PROCESS RANDOM (`RandomState` keys — 'a token that another output can know' is their named failure class); the runner reads commands at line start after whitespace and the old `##[` form anywhere; adjudicated vs untrusted-content-interpolated-into-prompt B350 — prompt-injection vs runner-grammar, same family disjoint sinks) + `shard-record-binds-plan-digest-exactly-one` (verification of sharded work binds each shard's record to the FULL plan identity — plan digest + shard count + source + toolchain + host + per-item assignment + item count — and enforces EXACTLY ONE matching record: two matching records are Failed ('{n} records of shard {shard} give it more than one result'), never pick-one; a foreign host covers nothing under native; a test count or an exit code proves nothing; adjudicated vs probe-unknown-tri-state B422 (the ambiguity verdict composes the tri-state — two agreeing records are not double confirmation)) + `http-proxy-uppercase-ignored-httpoxy` (the reader's env-trust law — `http_proxy` LOWER CASE ONLY, because a CGI server sets `HTTP_PROXY` from a request field (httpoxy — CVE-2016-5386 the Go-runtime instance, the source cites the name only); `https_proxy`/`all_proxy`/`no_proxy` count both cases lower-first, the empty value counts as none; adjudicated vs egress-control-bypass-flag B342 (DEFEAT vs ENV-TRUST) + agent-child B393 (the SETTER may spell both cases, the law binds the READER)). 3 count-neutral faces: the signed-note verify-before-reuse composite → rust_perf entries_70 B345 (signature-before-parse, per-file digest+length bounds, typed `Lookup::Incomplete` + stage-dir delete, caps refuse-never-truncate) + the re-derivation arm → probe-unknown-tri-state (Step::Sent persists the uncertainty; the authoritative observable — the public index — proves the outcome; 'it checks the index first, so it never publishes twice') + the typed-egress-refusal → egress-control-bypass-flag (every withheld artifact names its reason, 'the result stays local: {reason}')). Zero owners at dedup (portab/machine.private/content.scan/stop-commands/workflow.command/httpoxy/plan-digest/exactly-one-record/verify-sample vocabularies across sec + rust_perf + kernel_opt). Deferred (unowned, over the batch bar): step-summary-bounded-rows-counted-never-silent (host caps counted-past, the 960 KiB pre-drop cliff), panic-across-channel-caught-then-resumed (catch at the producer, resource released, resume_unwind at the consumer, never mapped to an error).

**Batch 509 (2026-12-13, Plan 489 / Research 517)**: sec 138 → 140 — `ct-scalar-mask-cmov-hazard` + `secure-zero-memset-barrier-vs-volatile-byte-loop` (both CryptoHygiene suggest-only, sortforge/ttsort @ `394c4b69` v0.1.0 MIT OR Apache-2.0 — R1: branchless scalar masks on SECRET-derived values must not lower to cmov/cmovs (`0 - (v>>63)`, `-(int64_t)(a < b)`, `!!mark` — the source's measured Clang pitfall, their AGENTS.md Known Pitfalls :43); the fix: the opt-blocker fold (black_box/volatile barrier) + verification under BOTH optimization postures; masks on public data the anti-regime; compose constant-time-secret-compare both directions. R2: scrubbing secret bytes = memset-family write + compiler barrier (`ptr::write_bytes` + `black_box` defeats DSE), never a volatile BYTE loop (their ~20% x86 figure provenance only); compose secret-key-without-zeroize both directions. Zero owners at dedup (cmov/constant-time/side.channel/optblocker/dudect/taint/zeroize/write_bytes vocabularies); fixtures `b509_sec` 5/5 standalone debug AND -O).

**Batch 508 (2026-12-13, Plan 487 / Research 515)**: sec 137 → 138 — `hangup-kills-process-group-not-only-shell` (ProcessState suggest-only — the NEGATED-pid process-group kill: a hangup on a spawned shell kills the whole group `kill(-pid)` TERM → bounded 500 ms reap-and-group-empty wait → KILL; the group is established DOUBLE-SIDED — the child `setpgid(0,0)` in its fork arm AND the parent `setpgid(pid,pid)` right after fork so the hangup-between-fork-and-setpgid race window is closed; THE GRANDCHILD TEST-BLINDNESS LESSON load-bearing: the old test asserted only the shell pid and PASSED while leaking `sleep 60` — the fixed test asserts BOTH pids gone within 2 s; the portable Rust fix-space is libc/nix `setpgid` + `kill(-pid)`, the nightly `CommandExt::process_group` disclosed; source ddalcu/mlx-serve @ `00687aa` vz_agent.zig MIT; the Tsuki face cite both directions, entries_90 the IO half compose; zero owners at dedup; fixtures `b508_sec` 5/5 standalone debug AND -O).

**Batch 501 slice 2 (2026-12-12, Plan 479 / Research 507)**: sec 136 → 137 — `pool-tail-guard-deliberate-overread` (UnsafeHygiene suggest-only — the +16B tail-guard deliberate-overread allocator-contract law, the Rust-porting UB hazard named at BOTH sites; ericflo/webgpu-virtual-mesh @ `563e2b04` Apache-2.0; fixtures b501s2_sec 4/4 standalone debug AND -O).
**Batch 500 (2026-12-12, Plan 477)**: sec 135 → 136 — `failed-gather-disposes-every-acquired-seal` (DropLeak suggest-only, the family's fifth member — the failed-PARTIAL-acquisition disposal law, tensorfold @ `c73c056a` + `5215db89` Apache-2.0: a multi-accept gather that fails partway disposes EVERY unit it already acquired through ONE disposal path per unit — pointer cleared, the whole struct secureZero'd (keys + plaintext wiped), memory returned to the SAME injectable allocator that made it (`seal_heap` through the comptime Ops call table so tests watch it), gather's failure path ONE errdefer closing each accepted line once + disposing its seal + resetting BOTH outputs; on SUCCESS the units pass to the process-life consumer and are NOT disposed (the quiescence clause); the recording allocator counts wipe-before-free; compose B439 `device-live-resource-no-freeing-drop-quiescence-close` (the success-path WHEN-TO-LEAK member — THIS the failure-path half) + the Batch-459 failed-half ORDER face (the PREVENTION half); fixtures `b500_sec` 5/5 standalone debug AND -O).

**Batch 489 (2026-12-11, Plan 468)**: sec 133 → 135 — R1 `shared-scheduler-state-files-private-heal-existing` (InputValidation suggest-only — coordination lock/state files private from birth because an advisory lock needs only a read fd (readable == lockable: a 0644 slot file lets another account flock it and starve the user's builds), plus the heal of the tool's own existing permissive state dir, never through a link, the user's home untouched; fold-to-face gate NOT FIRED, write mechanics cited to B483/B415/B414) + R2 `userns-gid0-identity-map-trust` (InputValidation suggest-only — trust gid 0 for group writes only when `/proc/self/gid_map` is exactly `0 0 4294967295`, read first, fail closed; `0 1000 1` / nested `0 0 1` / keep-id `1001 0 1` refuse — refines B483's trusted-group predicate). 3 count-neutral faces (probe-unknown-tri-state S3 2xx probe; B483 cache-hit-verify + load-trust walk second instances). 0xtlt/forge @ dd88c427 MIT OR Apache-2.0; fixtures b489_sec 8/8 debug AND -O.
**Batch 488 (2026-12-11, Plan 467)**: sec 131 → 133 — R1 `upstream-path-value-validate-encode-before-request` (InputValidation suggest-only — a caller-controlled value interpolated into a FIXED trusted host's path re-routes the request within that host; per-slot grammar validator + refuse ""/./.. even percent-encoded + one-segment encode + typed truncated echo, validate BEFORE the request so a malicious argument costs the upstream nothing; the executable B342 authority-position partition — a placeholder inside the authority is B342's, after a complete literal authority is R1's, no overlap no gap; joshrotenberg/cratesio-mcp @ `025b7bdf` dual MIT OR Apache-2.0) + R2 `middleware-shared-state-constructed-once` (InputValidation suggest-only — a stateful control constructed inside a per-request `Layer::layer`/`Service::call` resets every call: present, compiling, INERT — "every request met a full allowance and neither limit ever applied" #213; the three-part law: state in the layer struct Arc-cloned in layer(), the once-only shared constructor, the pair-as-one-stack; gateway-type-forces-security-check adjudicated both directions in-rule). Detector pair lands with the corpus (`proposers::upstream_path` + `proposers::middleware_state`); +5 count-neutral faces (client-ip bucketing refinements + the B342 partition face + the keyed-state cardinality pair + the rust_perf typed-truncation face + the epoch-guarded cached-envelope annotation). Fixtures b488_sec standalone debug AND -O. Research 500 / verdict `b1b350e1` AGREE.
> **Batch 487 (2026-12-11, Plan 466)**: sec 128 → 131 — R1 `excluded-sumexp-complement-cancellation` (Numerics suggest-only — a FEATURE whose quantity of interest is the complement mass computes the EXCLUDED sum directly; full-sum-then-subtract-the-max's-own-1 cancels the mass below an fp32 ulp of 1.0 (~6e-8); the TIE law (add back all but one) + the all--inf PADDING arm carried; the two cliff spellings corroborate Issue 185's margin 24·ln2 from the sum side; vllm @ `61968a50` #65229 Apache-2.0) + R2 `unix-socket-owner-only-three-layer` (InputValidation suggest-only — refuse an existing path / refuse a parent writable-by-others unless sticky / verify each peer's uid via SO_PEERCRED-getpeereid, unknown = fail-closed; mode-before-listen + the dev+ino custody unlink + the --host/--port CLI refusal; tensorfold @ `4be8a265` Apache-2.0) + R3 `warned-decode-second-fill-sentinel-agreement` (InputValidation suggest-only — a warned decode re-decodes over a 0xFF twin and refuses unless both fills agree; zeros pre-fill load-bearing; clean decodes skip the pass; the wroteAll order: fatal twin refuses, bytes decide; tensorfold @ `a0da83b4` Apache-2.0). Fixtures b487_sec 12/12 standalone debug AND -O — the gate caught SIX defects incl. two that had infected the corpus strings themselves (f32::From<u32> + a wroteAll control-flow deviation that refused warning-twins before the byte compare).
> 2026-08-29** — see below. **The secret-blind scan surface (Issue 151)
> landed 2026-10-06 — see the section at the bottom.**

> **Batch 482 (2026-12-10, Plan 461 / Research 495)**: sec 125 → 126 — R2 `histogram-bucket-bounds-monotonic-unvalidated` (InputValidation suggest-only — a metric CONSTRUCTOR whose semantic contract depends on INPUT ORDER validates that order at construction: client_rust's Histogram::new never checks monotonicity/duplicates of caller-supplied bounds, observe_classic files by the FIRST bound >= v in vec order, and the encoder emits a non-ascending le ladder — spec-invalid; the harm scope is caller-supplied bounds only [C2 — the built-in helpers sort]; UPSTREAM ABSENT at pin d363408a, outbound-PR eligible, no PR act from this lane; fixtures b482_sec 4/4 standalone debug AND -O; gate 8a075fb0 AGREE-r1)
> **Batch 474 (2026-12-08, Plan 452 / Research 486)**: sec 124 → 125 — R2 `deletion-fence-cache-commit-gate` (InputValidation suggest-only — the perence run_fence three-site delete law: ticket-at-admit / stamp-at-delete / check-at-commit UNDER EACH STORE'S OWN LOCK + the tombstone read-fence for `tombstone_lifetime` + the monotonic floor "a ticket older than it may predate a deletion whose record is gone, so it is refused (a lost save, never a resurrected run)"; adjudicated vs rust_perf B462 generation-token-invalidates-stale-async-results BOTH directions; PcificLtd/perence @ `72e5739f` MIT, run_fence.rs re-read in full at the pin; fixtures b474_sec 5 arms standalone debug AND -O). (The rust_perf half — R1 + the measurement-honesty family — lands in rust_perf.md, same commit.)
> **Batch 460 (2026-12-07, Plan 444 / Research 477)**: sec 123 → 124 — R1 `marker-compensation-gated-on-verified-strip-pipeline` (InputValidation suggest-only — the compensation-for-declared-marker gate: a compensation derived from a config-DECLARED marker is admitted only when the config's decode half VERIFIABLY performs the loss — an enumerated pipeline whitelist (Replace(marker -> space), space-keeping middle steps, leading-Strip start >= 1); every other layout keeps the literal; the missing-id guard rides it; vllm @ `429733c` #70583, the 113-line test matrix byte-verified) + the F2 softplus-log1p FACE count-neutral on `kl-penalty-exp-minus-d-cancellation` (llama.cpp @ 7d58ebd — the log1p twin of the expm1 arm); fixtures b460_sec 5/5 standalone debug AND -O. (B459's tensorfold slice A row omitted from this file — see AGENTS.md; noted, never backfilled here.)

> **Batch 454 (2026-12-04, Plan 306 / Research 343)**: corpus 120 → 121 — `fts-query-dsl-term-requote` (InputValidation, suggest-only; the query-DSL family seed — free text into FTS5/Lucene/tantivy MATCH is tokenized → re-quoted → term-capped with a never-silent truncation notice; operators inert, the 908 ms @ 10K OR-terms measured harm, the sge issue-273 known-good fixture; elstongun/leviathan @ `f1070fe5` Apache-2.0, two-pin diff to 21563697 v0.3.0 touched none of the anchors, quotes byte-verified at BOTH pins). Fixtures b454_sec 4/4 standalone debug AND -O.
> **Batch 452 (2026-12-04, Plan 439 / Research 472)**: corpus 119 → 120 — `egress-clients-built-at-one-construction-site` (InputValidation, suggest-only; the enforcement-PLACEMENT law — egress policy binds only if every outbound client mints at ONE guarded site; rivet-dev/rivet @ `e0c3f070e` Apache-2.0) + two count-neutral faces: F1 the digest-compare positive instance on `constant-time-secret-compare` (auth.rs:78-83 `tokens_match` — ct_eq over 32-byte digests makes the guarantee length-independent) + F2 the typed `AddressClass` table on the egress families (14 classes with per-class reasons, the Ipv4Embedded smuggling arm named). Fixtures b452_sec 4/4 standalone debug AND -O.

## What it is

Security-relevant **source-code patterns with bounded fix-spaces**: FFI
panic containment, Drop-glue panic safety, raw-pointer null hygiene, the
`from_raw_parts` len-zero contract, Rc backedge leaks — and since Phase 2:
unsound thread-safety impls, panicking FFI exports, weak-hash / password-
KDF hygiene, and constant-time secret comparison. NOT dependency auditing
(cargo-audit/cargo-deny), NOT a lint engine (dylint), NOT judgment-bearing
detection — every rule is parse-only provable with a bounded fix, or
suggest-only.

## The Phase-1 corpus (6 rules, 5 of 11 candidates killed)

| Rule | Family | fix | The bounded fix |
|---|---|---|---|
| `ffi-extern-fn-catch-unwind` | `Ffi` | ✓ | wrap unit-return extern fn bodies in `std::panic::catch_unwind` (the in-house `#[riir_ffi]` rule generalized) |
| `ptr-deref-null-check-first` | `UnsafeHygiene` | ✓ | `let Some(p) = (unsafe { p.as_ref() }) else { return None };` prologue in Option-returning unsafe fns |
| `drop-impl-no-panic` | `DropLeak` | ✓ | `.unwrap()`/`.expect()` → `.unwrap_or_default()` inside drop glue (double-panic = abort) |
| `slice-from-raw-parts-len-guard` | `UnsafeHygiene` | ✓ | `if len == 0 { &[] } else { from_raw_parts(..) }` (ptr must be non-null even at len 0) |
| `extern-fn-reference-param-to-pointer` | `Ffi` | suggest-only | `&T` param → `*const T` + explicit deref (signature-changing — the C-side caller ripples) |
| `rc-backedge-field-prefer-weak` | `DropLeak` | suggest-only | direct `Rc<Self>` backedge field → `Weak<Self>` (constructor sites change too) |

## The Phase-2 corpus (Batch 88 — 5 rules, probe vs clippy 1.97)

All 5 candidates probed OPEN against real clippy 1.97.0 (pedantic +
restriction + nursery; zero equivalent-fix firings). The crypto trio is
**dep-gated** (the `fxhashmap` pattern: fires only when the file already
imports the replacement crate — the rulewright never edits `Cargo.toml`).

| Rule | Family | fix | The bounded fix / gate |
|---|---|---|---|
| `unsafe-impl-send-sync-unsound-field` | `UnsafeHygiene` | suggest-only | `unsafe impl Sync/Send` on a same-file type with `Rc`/`RefCell`/`Cell` fields — the Rudra unsound-impl class clippy cannot see; fix = Arc/Mutex redesign (type-level, never mechanical) |
| `ffi-export-panicking-body` | `Ffi` | suggest-only | panicking body (unwrap/expect/panic/indexing/assert) in a `#[no_mangle] extern` fn — the VALUE-return complement of Phase-1's catch-unwind (unit-return); fix needs a caller-chosen sentinel |
| `weak-hash-to-blake3` | `CryptoHygiene` | suggest-only, dep-gated | SHA1/MD5 (broken) + SHA256 (house loser) digest calls → blake3; fires only when the file imports blake3 |
| `password-hash-argon2` | `CryptoHygiene` | suggest-only, dep-gated | fn named `*password*` calling a bare digest → argon2 (memory-hard KDF); name-based trigger — false-NEGATIVES honest and expected |
| `constant-time-secret-compare` | `CryptoHygiene` | yes (strict-gated) | `a == b` → `a.ct_eq(b).into()` via `subtle::ConstantTimeEq`; gates: file imports subtle + (enclosing-fn name OR operand name hits the secret vocabulary) + both operands plain idents + `#[cfg(test)]` mods skipped |

Honest scope notes: the R5 proposer is shape-based, so a `String`-typed
secret (subtle has no `ConstantTimeEq` for `String`) FIRES and then the
fix lane's compile gate reverts it — the type backstop, recorded as
a fixture. The `!=` form stays out of Phase-2 scope.

## P8 intake (2026-09-01) — the 12th rule, new `PanicSafety` family

| Rule | Family | fix | The bounded fix / gate |
|---|---|---|---|
| `nan-unsafe-sort-comparator` | `PanicSafety` | yes (strict-gated) | `partial_cmp(..).unwrap_or(Equal)` (or `.unwrap()`) inside a sort comparator → `total_cmp(..)` — NaN becomes deterministically ordered instead of equal-to-everything (an inconsistent order the std sorts MAY PANIC on since 1.81). Gates: enclosing fn contains a `sort_by`/`sort_unstable_by`/`select_nth_unstable_by` call + exact chain shape + `Equal`-only default + comment guard + macro args refuse. The arg carries over VERBATIM (`PartialOrd::partial_cmp` pins `(&self, other: &Self)` — the same shape `total_cmp` takes), so the output is the idiomatic human form; non-float receivers (`Option<f32>`, other Ord primitives) fail E0599 → the `--verify` gate auto-reverts. Probe 2026-09-01: zero clippy lints fire on the shape (real clippy 1.97, pedantic+nursery+perf+suspicious+correctness+style) — the boundary holds with margin. Source: riir-ai Issue 832 T5's P8 intake (≈300 sibling library sites); the intake's type-blindness concern dissolved by `total_cmp` (direction-preserving recv/arg order + name-identical on f32/f64) — recorded in the intake close-out. Honest recall limit: a comparator defined in a helper fn and passed to `sort_by(helper)` by name is not detected — the sort call and the chain must share the enclosing fn. Property: KANI-VERIFIED (harnesses g1a/g1b/g1c, Issue 127 — see the "Property evidence" section below)

## Batch 131 (2026-09-08) — the `InputValidation` family opens, suggest-only

Two rules from the dhishwasher/Girder distill (BSL 1.1 — ORIGINAL fixtures
below; the evidence shapes are cited at the pin in `.research/153`), both
SUGGEST-ONLY: parse-only detectors with zero-FP negative suites ship in
`proposers::{length_prefix_alloc, secret_file_create}`; `FIXABLE_SEC` and
the `collect_edits` arms are deliberately untouched — these rules emit
suggestions, never auto-fixes (the `ffi-export-panicking-body` shape).

| Rule | Family | fix | The detection + the bounded form |
|---|---|---|---|
| `length-prefix-validate-before-alloc` | `InputValidation` | suggest-only | a length parsed in-fn (`from_be_bytes`-class byte-swap or a header `.parse()`) reaching `vec![0u8; len]` with NO intervening bound comparison = allocation-size DoS (one peer-controlled header demands a multi-GB buffer). The bounded form: `if len == 0 \|\| len > MAX { return Err(..) }` BEFORE the alloc. Gates: same-fn chain only (cross-fn origins undetected — the helper-fn recall limit), identity tracking through casts/`?`/`ok_or`/`Some`/arithmetic, any comparison/match/assert on the tracked ident suppresses (validating a derived length bounds its source), `vec!`-repeat form only (`with_capacity` out of scope), `#[cfg(test)]` mods skipped. The evidence was BOTH WAYS in one codebase: an unbounded transport beside its own bounded twin (same author) — the class recurs even in careful code |
| `secret-file-create-without-0600` | `InputValidation` | suggest-only | a credential-named file (`secret`/`password`/`passwd`/`credential`/`token`/`hmac`, word-boundary, plural stems count — `secrets.json`) created by `File::create` / `fs::write` / an OpenOptions create-chain WITHOUT `.mode(..)` is 0644-by-umask, world-readable. The bounded forms: `#[cfg(unix)] OpenOptions::mode(0o600)` at create, or portably after create `#[cfg(unix)] set_permissions(Permissions::from_mode(0o600))` (the house `kat_account::write_private` form). Gates: narrow vocabulary (the ambiguous words are EXCLUDED — `key`/`identity`/`private`/`pem`, so `api_key` writes are missed, honest), create-class writes only (reads out), ANY hardening marker anywhere in the fn suppresses the whole fn (one hardened file hides a sibling — conservative). Suggest-only because a portable mechanical rewrite is not parse-only-provable (Windows `from_mode` maps coarsely) |

Gates at landing: sec lib 1261 passed / 0 failed (count pins: corpus 12→14,
`rule_ids_unique_and_kebab`, FIXABLE_SEC unchanged), boundary gate 2/2 (real
clippy over the grown probe crate — the new fixtures are compile-clean, the
E0425 class the parse gate cannot see), clippy 0 default + sec, score-bench
#80 FLAT 96.2/1.9 (suggest-only adds no fixer), retrieval: kernel+latent
byte-identical (94.7/96.9/97.7 blended, kernel 100/100/100, router 93/131),
sec self-variant top-1 holds for both new rules, ROUTER ANNOTATION re-pinned
per the Issue 020 contract — the two sec arms re-measured: 41/101 → 35/101
(floor 36→30/101) and 82/131 → 79/131 (floor 77→74/131); the new wire/fs
vocabulary ATTRACTS generic Rust spans to the sec centroid — first measured
sec-arm decay, recorded not weakened. The no-docker sec arms (Plan-018 pins)
are no longer measurable build states (the tree grew default-feature hard
deps) — noted in the floor fn.

## Batch 140 (2026-09-09) — the advisory-db distill, the family's 3rd suggest-only rule

One rule from the rustsec/advisory-db seed (CC0 @ `b50980aa`; Research 161 /
Plan 120 — the DB is a class TAXONOMY with real-world frequency, cited as
class provenance only; fixtures are ORIGINAL syntheses):

| Rule | Family | fix | The detection + the bounded form |
|---|---|---|---|
| `unbounded-read-into-vec` | `InputValidation` | suggest-only | an unbounded stream read into a growable Vec from a network reader (`read_to_end`/`read_to_string`, or a `loop { read?; extend }` drain, no `Read::take` cap) grows the buffer without limit on peer-controlled bytes — the RUSTSEC-2024-0003 / CVE-2019-9514 (h2) resource-exhaustion class. The bounded form: `Read::take(reader, MAX_BYTES)` + `Vec::with_capacity(..)`. Gates: untrusted-source vocabulary is parse-provable only (TcpStream-typed params/bindings, listener `accept()`/`incoming()` children, `connect()`/`reqwest::get()` results — a bare `R: Read` is an honest NO); File readers are the trusted regime and never track; `.take(` anywhere in the receiver chain suppresses; the loop-drain shape needs BOTH halves (read on a tracked reader + extend on a local Vec) and caps suppress (`resize` fn-wide, `buf.len()` in a loop comparison, the read-count binding vs a non-zero operand — `n == 0` is the EOF sentinel, not a cap); `#[cfg(test)]` mods skipped. Suggest-only: choosing the limit is a protocol decision |

Gates at landing: default lib 1188/0 + sec lib 1290/0 (batch140 detector suite
18/18); clippy 0 default + sec; boundary gate 2/2 (real clippy over the grown
probe crate — and the E0425-class lesson fired again as designed: the first
buggy fixture was E0596-broken (`stream` not `mut`) and the gate red'd via the
`unwrap_used` pin going vacuous BEFORE anything could claim fixture readiness);
score-bench #87 FLAT 96.2/1.9 (suggest-only adds no fixer, same as B131);
corpus-stats sec 14 → 15; retrieval: blended 93.1/96.0/97.0 of 101 (floors
93/95/97 held), sec self-variant top-1 holds for the new rule, ROUTER
ANNOTATION re-measured per the Issue-020 contract — sec+docker 34/101 (33.7%,
was 35/101; the read_to_end/TcpStream vocabulary keeps the B131 sec-centroid
drift ticking −1 span; floor re-pinned 30 → 29/101) and full state 83/131
(63.4%, was 79/131 — +4 UP, cross-arm divergence consistent with the B130
kernel-vocabulary raise; floor re-pinned 74 → 78/131); both deltas recorded,
neither weakened silently. En-route fix on develop: `ce74bac`'s rulewright
`redundant_closure` rewrite of the `--score-bench` filter was load-bearing
(`&String` → `&str` deref-coercion — the documented rulewright escape class) and
compiled to nothing under default features; restored + verified via the
score-bench run itself.

## Batch 165 (2026-09-20) — the overflow sink, the family's 4th suggest-only rule

One rule from Research 193's staged lead (Plan 156; the Issue-127 Kani
pre-validation carried it through the probe gate): unchecked arithmetic on
wire-byte origins — the overflow SINK beside the alloc sink, on the SHARED
walker. `proposers::wire_taint` extracts the Batch-131 taint walk as a
`WireSink`-parameterized substrate (`length_prefix_alloc` consumes the same
walker — its 14-test suite pins the extraction behavior-identical);
`unchecked_wire_arithmetic` adds the arithmetic sink: `+ - * << >>` and the
syn-2 assign spellings (`len += 8` parses as `Expr::Binary` with an
assign-suffixed `BinOp`) where either operand is a tracked, unvalidated
bare ident. The repair is the checked op + an INVENTED error path
(`len.checked_add(FRAME_OVERHEAD)` — the Option/Result type the fn may not
carry), so suggest-only like the rest of the family.

| Rule | Family | fix | The detection + the bounded form |
|---|---|---|---|
| `unchecked-wire-arithmetic` | `InputValidation` | suggest-only | a wire-byte-origin integer (`from_{be,le,ne}_bytes` / header `.parse()`) through a BARE overflow-prone operator with no intervening bound check — panic in debug, silent WRAP in release, and the wrapped length corrupts the frame parse ("check the multiplication, not just the result": the derived-validated shape's post-hoc range check validates the WRAPPED value). Bounded form: `checked_add`/`checked_sub`/`checked_mul`/`checked_shl` + an error path. Sink-distinct from `length-prefix-validate-before-alloc` (Plan 156 T2, recorded): distinct defect classes, distinct repairs, no composition gate — both sinks fire on the unvalidated composition shape with disjoint spans, and in the derived-validated shape the alloc rule is correctly silent while this one correctly still fires. Boundary (measured, Plan 156 T1 + T7 refinement): `arithmetic_side_effects` is SILENT on literal/const operands (`len + 8`, `len + CONST`) and where it fires (variable operands) it is blanket/unscoped/no-suggestion, restriction/allow-by-default; `manual_checked_ops` is Div-only at this pin; Div/Rem are NOT this sink. Honest recall limits: same-fn bare-ident origins only; `vec![0u8; len + 8]` (arithmetic INLINE in the repeat) is unreached — the shared walk never descends into macro tokens |

Gates at landing: sec lib 2156/0 (batch165 suite 15/15; the walker-extraction
pinned by the unchanged 131 suite); clippy 0 default + sec (--all-targets sec);
boundary gate 2/2 (real clippy over the grown probe crate — our fixture adds
NO banned-lint firing at all: the restriction is silent on const operands);
score-bench FLAT 96.36 (suggest-only adds no fixer, 15th consecutive FLAT);
corpus-stats sec 15 → 16; retrieval floors HELD zero re-pins (blended
93.1/95.0/96.0 of 101 vs floors 93/95/97), sec self-variant top-1 holds for
the new rule, ROUTER ANNOTATION re-measured per the Issue-020 contract —
sec+docker 31/101 (30.7%, was 34/101 at B140; the sec-centroid drift ticks
−3 spans; floor 29/101 STANDS, not weakened) and full state 78/131 (59.5%,
was 77/131 — +1, the kernel-vocabulary raise dominating; floor 72/131
stands). Property evidence: the landed rule's Kani row pair (g2c/g2d)
passed both ways on the WSL2 lane — see §Property evidence; the
pre-validation block returns to EMPTY.

## Batch 258 (2026-10-20) — the web-trust family seed

The cloudflare/security-audit-skill distill (Research 292 / Plan 262; source
@ `c1c8a8c`, MIT, a PROSE skill — every fixture an original synthesis).
Three suggest-only rules across TWO existing families (no new family —
adjudicated at authoring per the plan's prefer-existing-if-honest rule),
the sec domain's web/multi-tenant trust classes:

| Rule | Family | The class + the bounded form |
|---|---|---|
| `untrusted-path-join-escape` | `InputValidation` | a caller-supplied name joined onto a trusted base and sunk into `fs::*`/`File::*` with no component check lets `..`/absolute/prefix components escape the base (path traversal). Bounded form: the `components()` walk refusing everything but `Component::Normal(_)` — the riir-deployer `48d63f7` in-house shape. Gates: guard vocabulary (`components()`/`canonicalize`/`Component::{ParentDir,RootDir,CurDir,Prefix}`) suppresses fn-wide; lexical `starts_with`/`strip_prefix` do NOT suppress (the `..` escape survives both — a TRUE finding); literal/const args never fire; field origins (`entry.file_name()`) are an honest NO; detector `path_join_escape::detect` |
| `webhook-signature-over-raw-bytes` | `CryptoHygiene` | a verify computed over a re-serialized body (`serde_json::to_string`/`to_vec` of a just-parsed value) instead of the exact received bytes — canonicalization drift makes attacker bodies verify (envelope/payload identity mismatch). Bounded form: verify over the raw bytes before/alongside any parse. Distinct-from `constant-time-secret-compare`: compare primitive (timing) vs coverage axis. Honest limits: canonical-signature schemes fire by design (review decides); detector `webhook_raw_bytes::detect` |
| `unvalidated-egress-url` | `InputValidation` | a URL assembled from request/tenant input reaching a `reqwest::`/`ureq::` sink with no scheme/host allowlist and no private-range refusal — the caller picks the egress target (SSRF: cloud metadata, loopback admin edges). Bounded form: policy (allowlist + private-range refusal), never mechanical. Sink-distinct from `unbounded-read-into-vec` (URL choice vs read source, the Plan 156 T2 shape). Honest limits: client-binding method sinks + framework extractors are honest NOs; detector `egress_url::detect` |

## Batch 291 (2026-10-26) — the penthera distill, the CORS/JWT/cookie classes

Three suggest-only rules from the danoszz/penthera distill (MIT @ `07421f9` —
an offline rule-based security agent, Node/TS; Research 329's corrected
transcription: the source contributes CLASS knowledge, the fixtures are
original Rust). The first kill-gate refuted in-record: the corpus's own
history (B258 = a pure-Markdown audit source, dial9 = a blog) already
routed non-Rust sources.

| Rule | Family | Shape |
|---|---|---|
| `cors-any-origin-with-credentials` | `InputValidation` | permissive origins coupled with credentialed requests: `allow_origin(Any)`/`AllowOrigin::any()`/`permissive()` + `allow_credentials(true)` in one fn — or `CorsLayer::very_permissive()` ALONE (tower-http 0.7: credentials + the preflight origin reflected back, the one-call leak). The wildcard+credentials pair is protocol-inert for credentialed reads (dead misconfiguration); the naive repair (`very_permissive`) ACTIVATES the leak. Bounded form: `AllowOrigin::list` / the origins-array form beside credentials, or drop credentials. Gates: `very_permissive` fires unconditionally; `any()`/`permissive()` need the credentials marker in the same fn; `allow_origin(Any)` WITHOUT credentials is silent (not this graded class); `allow_credentials(false)` silent; list/predicate/dynamic forms never fire. Honest limits: same-fn co-occurrence only; cross-fn builder assembly undetected; detector `cors_any_creds::detect` |
| `jwt-insecure-validation-flags` | `CryptoHygiene` | a JWT decode configured to NOT verify: the 9.x `insecure_disable_signature_validation()` (method or field form — REMOVED at jsonwebtoken 10.0), its 10.x replacement `dangerous::insecure_decode` (the alg:none bypass class), and `validate_exp = false` (the expiry skip). Bounded form: the default posture (alg list pinned, sig + exp ON). Gates: signature surfaces fire on unique names (any receiver); `validate_exp = false` is jwt-vocabulary-gated (`jsonwebtoken::` path or a `Validation`/`DecodingKey`/`Algorithm` token in the fn) — other crates' fields silent; explicit `validate_exp = true` silent. Honest limits: statement/field-init shapes only; helper-based decodes unconnected. The probe crate pins jsonwebtoken 9 (the 9.x fixture must COMPILE — the pin is load-bearing); detector `jwt_insecure_validation::detect` |
| `auth-cookie-without-secure-flags` | `InputValidation` | an auth/session-named cookie (session/sid/token/auth/jwt literal vocabulary — penthera's severity gate) built via `Cookie::build`/`Cookie::new` with NO `.secure(..)`/`.http_only(..` marker anywhere in the fn — the session ships JS-readable over plain http. Bounded form: `.http_only(true).secure(true).same_site(SameSite::Lax)` on the builder chain. Gates: the name must be a string literal (direct or tuple-first — variable names an honest NO); non-auth names never fire (the FP control); ANY flag marker suppresses fn-wide (the secret-file-0600 conservative rule — an explicit `.secure(false)` is a written decision, never flagged). Honest limits: framework `SET_COOKIE` writes out of scope; detector `auth_cookie_missing_flags::detect` |

## Batch 292 (2026-10-27) — the CVEngine distill, the std `IpAddr`/`Command` + identity classes

Four suggest-only rules from the hevnsnt/CVEngine distill (GPL-3.0 @
`9dd9c441` — a hardened attack-surface-management scanner, pure Python;
Research 330: the transcription law applies — the source contributes
class knowledge, the fixtures are original Rust). All `InputValidation`
— the corpus's first rules on the two most universal std surfaces.

| Rule | Family | Shape |
|---|---|---|
| `client-ip-from-untrusted-forwarded-header` | `InputValidation` | an `x-forwarded-for` header read used as the client identity (rate-limit key, ban key, audit actor) with no trusted-proxy gate — the header is attacker-settable, so the leftmost read rotates the identity a throttle keys on. Bounded form: the three-regime resolver (no trusted proxies → ignore; peer trusted → right-to-left walk, first untrusted hop; malformed hop → fail closed to the peer). Gates: the header STRING LITERAL + identity/throttle vocabulary (client_ip/rate_limit/ratelimit/throttle/identity/audit/banned) co-fire; any `trusted` token suppresses fn-wide (the fixed resolver names it — `untrusted` implies the same awareness); a bare header read with no identity use stays silent. Honest limits: framework extractors that never name the literal are honest NOs; cross-fn identity flow undetected; detector `client_ip_forwarded::detect` |
| `shell-string-command-interpolation` | `InputValidation` | user data interpolated into a shell-string command (`Command::new("sh")` + `.arg("-c")` + a `format!`/concat arg) — a metacharacter allowlist does NOT make the shell string safe (argument injection, CWE-88, survives it; the CVEngine tlsx site is the live specimen). Bounded form: the ARG ARRAY on the real binary — no shell, no metacharacter layer. Gates: shell-name literal (sh/bash/zsh/cmd/powershell/pwsh) + a `-c`/`-Command`/`/C` literal + an interpolated `.arg(..)` in the same fn; a format! arg on a NON-shell binary stays silent (a different, narrower class); a static `-c` script with no interpolation stays silent; `Command::new(..)` is an ASSOCIATED-FN Call, not a method call (the cors_any_creds parse precedent). Honest limits: builder assembled across helpers unconnected; detector `shell_string_command::detect` |
| `ipv4-mapped-range-check-unwrap` | `InputValidation` | an `IpAddr` match whose V4 arm runs a range/allowlist test and whose V6 arm rejects WITHOUT unwrapping — `::ffff:127.0.0.1` is a V6 address whose bits are loopback, so a version-split check waves it through every guard (the bypass class for SSRF refusals, allowlists, firewall rules). Bounded form: `to_ipv4_mapped()` before the test (the V6 arm routes mapped addresses down the V4 path). The companion law rides the context: pass the PARSED form onward, never the raw token (Rust's parser already refuses scope ids — `fe80::1%eth0`). Gates: the V4/V6 match PAIR + range-test vocabulary (contains/is_loopback/is_private/is_link_local/allowlist/blocked/nets) fire; ANY `to_ipv4_mapped` in the fn suppresses (the normalize-up-front form); a debug-print match stays silent. Honest limits: a folded single-arm match is parse-only unreachable; non-IpAddr enums with V4/V6-shaped variants fire and review decides; detector `ipv4_mapped_range::detect` |
| `abuse-strike-counts-cross-site-requests` | `InputValidation` | an abuse/strike counter incremented on EVERY rejected request regardless of the browser's site label — a hostile page can forge attack-shaped requests from a victim's browser, so counting those rejections bans the VICTIM (denial-of-service via the defense itself; CVEngine's guard docstring is the decision content). Bounded form: the site-label gate before the increment (`sec-fetch-site` cross-site/same-site — or Origin/Referer fallback) rejects but never counts. Gates: strike/abuse/penalty vocabulary + a rejection marker (400/403/BAD_REQUEST/FORBIDDEN/reject) co-fire; ANY site-label token (sec_fetch/same-site/cross-site/origin_header/referer) suppresses fn-wide (the guard already classifies); a strike counter with no rejection path stays silent. Honest limits: counting split across fns unconnected; detector `strike_cross_site::detect` |

PLUS the count-neutral USE-TIME rider on `unvalidated-egress-url` (corpus
DATA): an admission-time check on a STORED name rots — DNS moves, and a
name a tenant controls can be pointed at metadata or an internal range
AFTER it was validated — so every path that aims an outbound sink at a
stored host list re-filters at the sink; use-time re-validation narrows
the DNS-rebinding window, never closes it (CVEngine `scannable_hosts` /
`discovery.py` verbatim law). The `abuse-strike` rule's honest-drop path
recorded in the plan never fired — the fixture carried a zero-FP
negative suite.

PLUS the count-neutral rider on `unbounded-read-into-vec`: decompression
decoders (`GzDecoder`/`ZlibDecoder`/`BzDecoder`/`XzDecoder`/`ZstdDecoder`)
are transparent to the taint walk (`take` stays a taint break) and the
concept gains the bound-after-every-expansion-stage face — `Read::take`
belongs on the DECODER (the decompressed side); the wrong-side-take
composition (`GzDecoder::new(stream.take(n))`) is a disclosed recall
limit, not a verified-safe form. `poisoned-lock-fail-open` (the verdict's
C-grade fifth candidate) DROPPED at authoring: thin decision content.

Gates at landing: sec lib 2848/0, default lib 2700/0; clippy `-D` ×3
postures (`--all-targets` default/all-features/no-default); T7 probe (real
clippy, pedantic+nursery+suspicious+correctness: ZERO lints on the three
buggy fixtures — the doc-presence family excluded at the crate level, the
only remaining output rustc `dead_code` on the private probe fixtures);
boundary gate 2/2 (the probe crate grew `serde_json` + `ureq` deps — the
Batch-88 compile contract); score-bench #192 FLAT (96.4/1.0, the P74
expectation — 16th consecutive FLAT); retrieval floors HELD no re-pin
(default state blended 125/131/133 of 141 == the B244 measured values;
sec self-variants 19/19 top-1 at the sec posture, n=16 → 19;
`poisoned-lock-fail-open` — see the drop above); freeze NOT owed (zero
clippy-corpus delta — `generations.rs` builds from the clippy seed corpus
only, verified); maintained-binary rebuild NOT owed (sec not in the
release set).

## Batch 294 (2026-10-27) — the RustSec transcription, the JIT classes userland-shaped

Two suggest-only rules from the wasmtime RUSTSEC-2026-0380/0379 distill
(Research 332, CC0 — the two CVSS-9.9 sandbox-escape advisories behind
riir-ai's pinned 28.0.1; the JIT-internal failures generalized to their
Rust-shaped userland classes). Both `InputValidation`.

| Rule | Family | Shape |
|---|---|---|
| `packed-field-silent-overflow-wrong-key` | `InputValidation` | a count/ID masked to a 2^k−1 literal (`& 0xFFF`) and used as a LOOKUP KEY silently loses the high bits — values past the field width alias onto wrong keys: wrong-item access, no panic (CVE-2026-115889: the 24-bit packed value-number class). Bounded form: range assert at the packing site / checked newtype / widen the field. Gates: lookup-key scoping (index form only) + origin gate (same-fn parse origin or counter/ID vocabulary segments) + 2^k−1 mask literals; `try_from`/`checked_` anywhere in the fn suppresses, any comparison/match/assert naming the origin suppresses. Distinct-from: `unchecked-wire-arithmetic` owns the bare-op sink (BitAnd is not in its operator set); `cast_possible_truncation` is blanket as-cast pedantic with no key scoping; the B258 recorded drop adjudicated in-rule — this rule owns neither half. Honest limits: designed aliases (ring buffers, hash buckets) fire and review decides; type-blind (`u8 & 0xFF` no-ops fire); named-const masks and method lookups out; detector `packed_field_wrong_key::detect` |
| `capacity-exceeded-silent-fallback-not-refusal` | `InputValidation` | the cap-exceeded branch TRUNCATES and falls through — the encode/build continues with silently-dropped entries: wrong encoding, wrong dispatch, no refusal (CVE-2026-115893: the br_table class; the fix's >65,520-targets REFUSAL half is the lesson). Bounded form: `if items.len() > CAP { return Err(..) }` — a cap that lies is worse than no cap. Gates: the same-cap shape (`.len() > CAP` + the branch truncates the SAME receiver to the SAME cap text) + encode/build vocabulary (fn-name segments or `to_{be,le,ne}_bytes` in the body); the refusal twin (any return/?/panic-family in the branch) suppresses. Distinct-from `length-prefix-validate-before-alloc`: missing-check (alloc-DoS sink) vs lying-cap (wrong-dispatch sink). Honest limits: benign truncation inside encode-vocabulary fns fires and review decides; slice form + `take(n)` out; cross-fn builds unconnected; detector `capacity_silent_truncate::detect` |

Gates at landing: sec module 215/0 (19 new detector tests); sec lib 2964/0;
default lib 2749/0; clippy `-D` ×4 postures (default / sec / all-features /
no-default) + all-targets+sec; T7 wide probe (real clippy,
pedantic+nursery+suspicious+correctness+perf+style+complexity: ZERO
default/suspicious/correctness safety lints on either buggy shape —
`cast_possible_truncation` fires on r2's unrelated `as u16` length-encode
(the B258-owned axis, not the rule's site, no fix) + two nursery
fixture-noise candidates; boundary gate 2/2 — `indexing_slicing` fires on
the packed-key fixture with no machine fix (the ffi-export additive
precedent), the silent-cap fixture fully silent); retrieval floors
re-measured at the sec posture: sec self-variants 28/28 top-1, fixture
labels green, router annotation (sec arm) re-pinned 60/167 → 62/169
(measured 67/169 = 39.6%; both new spans routed correctly — delta +2
correct +0.7pp); score-bench run 204 appended (sec spans ride the
demonstrability column at n=28, constant 1.000); freeze NOT owed
(`generations.rs::atoms()` builds from the clippy seed corpus only —
verified live; the P30 confirm, sec-only delta); release-set binary
rebuild + install executed (sec compiles into the default build).

## Batch 378 (2026-11-22) — the humanfia pair's sec half: the coganchor fence

corpus 82 → 83, ONE suggest-only rule (`agent-child-unsandboxed-account-authority`, InputValidation, no detector at landing; humanfia/humanize @ 565e1205 + humanfia/qda @ dc39a02b both Apache-2.0, Plan 393 / Research 427): a harness spawns an agent-driven child — open-input task spec × autonomy grant, the bounded product-free spawn-shape predicate (vs trusted tooling's closed verb grammar vs the user-approved interactive shell, both carried as anti-regimes) — with full invoking-account authority; the fix posture is fence CONSTRUCTION at spawn (scoped filesystem grants with the carve-out fail-closed algebra, the loopback egress proxy with NO_PROXY emptied, scratch + cache redirection, a grant that cannot be held REFUSED never widened). coganchor is the agent-harness family's THIRD source (0sec/spillway/safeagents + opal lineage) and its first large pure-Rust fence. Faces folded in-notes: scratch-fail-closed + remote-status-standin (a stand-in stub that may run reads exit-0-as-success → the process is killed). Adjudications both directions: opal R2 (diagnostics vs FENCE posture), egress-control-bypass-flag (DEFEAT vs ABSENCE), credential-argv (exposure vs scoping), shell-string (injection vs authority). Fixtures `fixtures/b393_fixtures.rs` F3. The batch's rust_perf half lands in `rust_perf/corpus/entries_92.rs`, same commit.

## Batch 353 (2026-11-13) — the FORGE Lab std memory-safety post: the soundness-of-consumer-unsafe surface

corpus 65 -> 69 (landed on top of Batch 352's 65 — the two batches shared one base and landed in sequence), FOUR suggest-only rules + TWO new APPEND-ONLY families (the Microsoft FORGE Lab post, forge-blog.github.io, CC BY 4.0 — no repo pin, the blog is the source; Plan 363 / Research 397): `unsafe-invariant-panic-exposed` (PanicSafety — the lead; unsafe code breaks an owned invariant (uninit under an armed destructor, a length prefix unwritten) and invokes code it does not control (clone/drop/comparison/closure) before restoring; the verbatim ManuallyDrop/SetLenOnDrop law carried; origin #156501 MapWindows::clone; the T1 family decision: PanicSafety's DOC WIDENED to the exception-safety axis, no UnwindSafety synonym-shard variant; detector `invariant_panic_exposed`) + `user-impl-call-once-keep-result` (TrustedImpl — the new family seed: invariant-carrying code calls a caller-provided safe trait method TWICE and assumes agreement; the post's AsRef get example + join's Borrow-twice CVE-2020-36323 + the 2026 grow-path #155708; the verbatim call-once law; per-(receiver, method) counting keeps distinct receivers silent; detector `call_once_keep_result`) + `user-impl-derived-property-validate` (TrustedImpl — unsafe code derives a property from a caller-provided value (one-byte pattern ⇒ ASCII) and skips validation before an unchecked constructor; origin #156491 str::replace Pattern, the 0x80 corruption + from_utf8_unchecked laundering; the verbatim fix ladder (validate / encode in the type / make the trait unsafe); detector `derived_property_validate`) + `process-global-write-under-shared-lock` (ProcessState — the new family seed, the post's Pattern 3 "trusting the underlying system": a process-global written under a lock's READ side; origin #156951 CommandExt::exec environ (2018 fix, 2021 RW-lock regression), the 2024 set_var-unsafe consumer face quoted; the detector scopes to env::set_var/remove_var under a live .read() guard, the static-swap axis carried as generalization (alias analysis out of bounded shape); detector `global_write_read_lock`). TWO honest drops — the gate worked: the process::exit altstack bug (#161018 — teardown-mutating-another-thread's-registered-state too thin to bound, std-specific mechanism) and the Allocator no-unwind contract (a trait CONTRACT for implementors, not a consumer fix pattern — annotation material in the lead's concept). Fixtures `fixtures/b353_fixtures.rs` 17/17 standalone-compiled AND executed pre-entry (the four-arm discipline: F1 the armed-Window drop ledger with sentinel stand-ins — the production shape is uninit memory, the sentinel keeps the harness defined; F2 the flip-flop AsRef, the disagreement observed at the trust boundary, the OOB named never performed; F3 the 0x80 corruption observed through the CHECKED constructor, the laundering named never performed; F4 the toy-RwLock deterministic interleaving, the reader-sees-the-child-value demo of the post's own sentence). Gates: sec lib 478/0 incl. the 3 batch gates + the T1 label arms, default lib 3861/0, health pins sec 65 + total 1640 same-commit, clippy -D clean x4 postures (default / no-default / all-features / all-targets), retrieval floors HELD 29/0 latent (160 s, no re-pin), pins_manifest sec 61 → 65 via --write, score-bench run 248 appended (gen-1 SATURATED, sec DROPPED-by-design), release-set binary NOT owed (sec not in RELEASE_FEATURES).
## Batch 352 (2026-11-13) — the LoNE ANE-numerics transcription: the Numerics family grows ×4
corpus 61 -> 65, FOUR suggest-only rules, ALL Numerics-family `NotBenchable-by-domain` (the parity-win metric has no validator host; `AJ-Gonzalez/LoNE` @ afb99463 Apache-2.0 — the disclosed newer pin, tip moved `4806171d`→`afb99463` on ring-cache plumbing only, all four mechanism sites byte-identical; Plan 362 / Research 395): `fp16-subnormal-product-power-of-two-rescale` (weight ×2^k / output ×2^-k when reduction-dim products fall subnormal on an fp16/NE-class backend; the threshold k > 1024 is the regime condition carried with its model-family-measured caveat; measured 0.99916 → 0.9999998 provenance; detector `subnormal_rescale`) + `wide-reduction-precision-split` (split a projection at a width threshold into halves summed AT THE END for parity, never throughput; in-rule adjudication vs the split-K family both directions — parity motivation, no work-partition content; measured 6656-wide 0.9972 vs two 3328 0.999994; detector `wide_reduction_split`) + `fused-activation-approximation-expansion` (expand an approximate fused activation to the primitive composition to escape the backend's approximate NE op; MANDATORY in-rule adjudication vs the GLU-fusion family BOTH directions — fuse-for-speed vs expand-for-parity, the `silu` vocabulary collision made this load-bearing; measured ~1e-3 fused approx vs 0.99935 → 0.999991; detector `activation_expansion`) + `position-keyed-additive-cache-mask` (preallocated caches masked by ABSOLUTE position, never buffer index — the rotated newest row is the silent refusal, the fp16 −65504 sentinel; C+ on the compact-append-only agreement which is why the bug is silent until the first rotation; detector `cache_mask_key`). Every rule carries the RegimeConditions (fp16/NE-class arithmetic; NOT needed on f32 hosts; the ANE-generation caveat) + the source provenance. Fixtures `fixtures/b352_fixtures.rs` 15/15 standalone-compiled AND executed pre-entry (the half-free IEEE-binary16 stand-in disclosed coarse within the flush octave; F3's exp-form arm proved zero parity cost — bit-identical to the reference path — while the fused stand-in drifts; F4 demonstrates the rotated-cache refusal the compact-append agreement hides). En-route at the gate battery (all caught pre-landing, fixed same-session): the F3 fixture's original exp-form arm round-tripped through f16 output storage (its ~2^-11 quantization masked the zero-parity-cost claim — both arms re-typed to f32 compute-path returns) + the exp-form marker accepted only the free-fn spelling `exp(-x)`, missing the method-call form `(-x).exp()` the fixed fixture uses (both spellings accepted now). Gates: sec lib 4310/0 (the count-pin red at 61-vs-65 was the landing's own --write step), default 3861/0, no-default 1070/0, all-features 5080/0, clippy −D ×4 postures clean (13 mechanical edits via the rulewright, compile-gated), retrieval floors HELD 29/0 latent (157.8 s, no re-pin), pins_manifest --write sec 61→65 + prose AGREE same-commit, score-bench run appended (expect FLAT — suggest-only sec rows), release-set binary NOT owed (sec not in RELEASE_FEATURES); freeze NOT owed (zero clippy-lint surface).

## Batch 351 (2026-11-12) — the 0sec-labs/foxguard distill: FOUR new families + the SQL value-position half

corpus 56 -> 61, FIVE suggest-only rules + two rider faces + two honest drops (`0sec-labs/foxguard` @ fbeab16 MIT OR Apache-2.0, Plan 361 / Research 394): `sql-query-value-interpolation-unbound` (InputValidation — the VALUE-position SQLi face: a dynamic value formatted into statement TEXT becomes executable SQL; the bind-parameter fix; MANDATORY in-rule adjudication vs B350's identifier rule BOTH directions — value vs identifier position, ORDER BY/GROUP BY refused here, `.bind(` suppresses here never there; the source's no-placeholder FP law + the trusted-constant anti-regime carried; detector `sql_query_value_bind`) + `quantum-vulnerable-primitive-selection` (CryptoHygiene — the PQ family seed, ZERO prior owners: the classical inventory, the ml_dsa/ml_kem/slh_dsa/fn_dsa/hqc skip list, the crypto_token_in_path leading-word boundary law, the direct-call law, the CNSA 2.0 migration table; fires at home on the SSH Ed25519 surface — honest, not wrong; detector `pq_primitive_selection`) + `regex-backtracking-engine-untrusted-pattern` (InputValidation — the ReDoS family seed: the nested-quantifier shape gate; THE ENGINE SPLIT IS THE DECISION CONTENT — the `regex` crate is linear-time and NEVER flagged on shape (the anti-regime), fancy-regex/pcre2 are the surface; the plain-alternation FP reduction carried; detector `redos_engine_pattern`) + `server-connection-without-read-timeout` (InputValidation — the slowloris family seed: a std accept loop with no set_read_timeout/write_timeout pins the worker; ADJACENT-DISTINCT from `untrusted-keyed-state-unbounded` in-rule (per-CONNECTION wait vs peer-KEYED table); the deadline is a VALUE never a kill — long-poll bounded-but-long suppresses; detector `server_read_timeout`) + `open-redirect-unvalidated-target` (InputValidation — CWE-601: a caller-controlled redirect target bounces through your origin; relative-only + route-name builders + the allowlist fix; the source's safe half (url_for/reverse + constant bindings) carried as suppressions; detector `open_redirect_gate`). FACES: weak-hash use-site-only + complete-`::`-segment riders on `weak-hash-to-blake3` ("deliberately do NOT flag `use md5;` imports" + the sha1sum_path boundary) + the PROGRAM-IDENTITY face on `shell-string-command-interpolation` (R6 rescoped-dropped: foxguard flags every dynamic Command::new — the FP pressure is structural; CWE-426/427 carried as face text). TWO honest drops — the gate worked: the jwt `decode-without-verify` face (the WRONG-API axis in Rust IS `dangerous::insecure_decode`, already named by `jwt-insecure-validation-flags`) + R6 (the face above) + the full Research-394 ledger (unsafe-block/transmute ambient; no-unwrap-in-lib clippy-owned; hardcoded-secret scanner lane; tls-verify-disabled + no-ssrf POSITIVE INSTANCES of B342's egress rules; no-path-traversal ambient cousin; pq-inventory/certscan scanner lane; every taint-* rule product architecture; js/py/rb/swift-only classes language-absent). Fixtures `fixtures/b351_fixtures.rs` 20/20 standalone-executed pre-entry (the four-arm discipline; the R1 fixture carries the trusted-constant anti-regime arm + the identifier-vs-value disambiguation pair). Gates: sec lib 4300/0, default lib 3855/0, clippy -D x4 postures (sec + default clean; no-default/all-features failures PROVEN PRE-EXISTING at HEAD by stash test — latent_matcher + index_cache, not this batch's files), retrieval floors HELD both lanes (31/0 sec+latent, 29/0 default; no re-pin), pins_manifest sec 61 + health_views 1618 rows same-commit, score-bench run appended (245 runs, gen-1 SATURATED, heal_rate 0.964, parse_safety 1.0), release-set binary NOT owed (sec not in RELEASE_FEATURES — build_stamp verified at landing). Home-firing evidence: reflex serve.rs:72 + instinct serve_edge.rs:113 carry set_read_timeout (the R4 class fixed at both named sites — the rules ship clean); riir-auth's SSH id_ed25519 = R2's home class (documented in-rule); katgpt-rs + riir-data carry fancy-regex deps (R3's surface).

## Issue 227 (2026-11-12) — the D1–D7 fidelity adjudication (the verification must-fixes, fixed)

The pre-landing verification report lost a race with the landing commit by ~40 seconds; the seven rows are the durable record, now all fixed (this commit). D1 block descent in `scan_stmts` (all four stmt-walking proposers descend If/Match/Block/Unsafe/Return — the arm ordered BEFORE the bare-Expr arm; the R5 corpus `fixed_code` restructured to the route-builder shape it was accidentally passing through blindness for) · D2 explicit-path precedence in the R3 Call arm (a crate-prefixed `regex::Regex::new` — 3+ segments, first seg `regex` — is NEVER flagged whatever the file imports; a bare `Regex::new` keeps the import-scope gate and fires in a fancy-importing file, review decides — the honest limit added to the doc + mod row) · D3 the R1 const-binding suppression IMPLEMENTED (file-level `const` idents collected at scan; every `{}`-slot operand a declared const → silent; any dynamic operand keeps the finding — the corpus's trusted-constant anti-regime contract now true in code, +3 detector tests incl. the mixed-const-dynamic still-fires arm) · D4 ROUTE_BUILDERS aligned to the source's exact five (`url_for`/`url_for_external`/`reverse`/`reverse_lazy`/`get_absolute_url` — the invented `route_to`/`path_for` removed) · D5 all five proposers' spans now `span().byte_range()` (house convention, `sql_identifier_allowlist.rs:229` — line-columns were misused as byte offsets) · D6 the F1 identifier-vs-value disambiguation arm LANDED (the toy model: the value axis crosses the quote, the identifier axis absorbs the craft and a quote-free identifier rides as bare structure — the allowlist's domain; the R1 detector's ORDER BY refusal was already tested) · D7 the R4 dead stub deleted. Nits: the R2 "recognised **here**" quote restored, `.bind(` suppression tightened to the documented shape (the vacuous test now uses the buggy shape + `.bind(`), the fixture `unused_mut` silenced. Fixtures 21/21 standalone-executed post-fix (was 20/20 — D6 added the pair). Gates: sec lib 4303/0, default 3855/0, clippy -D sec+default clean (no-default/all-features crate-wide failures remain the PRE-EXISTING draft-domain cluster — latent_matcher unused-macro + index_cache, baseline-proven at the landing state, sec-disjoint), retrieval floors re-held 29/0, pins manifest+prose agree (the landing's README prose row said 56 — repaired to 61 same-commit), score-bench run 246 appended (gen-1 SATURATED, sec DROPPED-by-design — no labeled measurement spans).

## Issue 228 (2026-11-12) - the draft-domain posture cluster FIXED (file removed at the doc-sync sweep)

The PRE-EXISTING no-default/all-features failures the Issue-227 row above disclosed are since fixed (issue 228, all rows): D-a the feature-gated decline arm asserted unconditionally (the test now exists only under clippy_lints; the compiled-out posture gets its own loudly-named test) (773700fc) - D-b the no-default unused-macro allow with the gating posture named (6ed552a6) - D-c the index_cache clippy trio: doc position, LATENT_DIM-bounded cast allow, iter_mut (6ed552a6) - D-d the all-features posture: the dual-net overlap guard is BY DESIGN so the 5 service-dialing tests are cfg-skipped at any net pin, and the kernel_route_narrow store-skip is asserted posture-aware; the env-race hypothesis is REFUTED (the PoisonErrors were cascades) (90b99aec). Gates: all-features lib 5073/0 (was 8 failures), no-default 1070/0, default 3855/0, clippy -D clean at every posture, fmt clean. Full ledger: the HISTORY.md Batch-351 row; the removed issue file: git history.

## Batch 350 (2026-11-11) — the 0sec-labs/0 distill: the SQLi + crypto-misuse + agent folds

corpus 51 -> 56, FIVE suggest-only rules + one rider face (`0sec-labs/0` @ f7020eb2 MIT OR Apache-2.0, Plan 356 / Research 388; the owner-GO wait discharged per the 2026-11-11 gating decree, delegated reviewer verdict AGREE recorded in the plan): `sql-identifier-interpolation-unallowlisted` (InputValidation — the corpus's FIRST SQLi rule; the identifier-position two-regime law — values bind, identifiers cannot — with the bind-never-suppresses law; the allowlist fix; detector `sql_identifier_allowlist`) + `predictable-rng-for-secret-material` (CryptoHygiene — deterministic-seed PRNGs feeding secret vocabulary, CWE-338; the OsRng/getrandom fix; detector `predictable_rng_secret`) + `ecb-block-mode-selection` (CryptoHygiene — the structure leak, no context gate by the source's own law; the Ecb-suffix + cipher-stem literal anchors bound the substring hazard; detector `ecb_mode_selection`) + `jwt-alg-family-confusion-allowlist` (CryptoHygiene — mixed HS/asymmetric or NONE-accepting allowlists; the DISABLED-vs-WRONG-allowlist adjudication vs jwt-insecure-validation-flags mandatory in-rule; the no-allowlist face an honest NO — Validation::new defaults safe; detector `jwt_alg_allowlist`) + `untrusted-content-interpolated-into-prompt` (InputValidation — the indirect prompt-injection class, the R6+R7 conjunction's LONE SURVIVOR, R7 dropped — dispatch-gating has no bounded parse surface; NO new SecFamily variant, the schema untouched; detector `untrusted_prompt_content`) + the weak-hash security-context co-occurrence rider face on `weak-hash-to-blake3` ("we do NOT flag every MD5"). SIX recorded drops — the gate worked: R5 SSTI (the defer-or-drop gate: an ATTACK playbook, no bounded detector vocabulary), R7, hardcoded-key → scanner lane, pickle/deser + eval (language-absent), typosquat/install-script → scan lane, refusal-classifier + score-only-suppression (annotations). Fixtures b350_fixtures.rs 16/16 standalone-executed (the four-arm discipline); gates: default lib 3842/0, sec 4248/0, clippy −D ×4 postures, retrieval floors HELD 29/0 no re-pin, pins_manifest sec 56 + prose rows same-commit, score-bench clippy lane FLAT, release-set binary NOT owed (sec not in RELEASE_FEATURES).

## Batch 345 (2026-11-09) — the `LocalSR` distill: the execution-artifact trust ladder

corpus 50 -> 51, ONE suggest-only rule (`execution-artifact-trust-ladder-before-deserialize`, InputValidation; `HerRei/local-upscale` @ cf6f8b55 MIT, Plan 357 / Research 389): an artifact handed to an execution-capable runtime is gated through a trust ladder (safe format / catalog digest / explicit consent) evaluated BEFORE the loader is invoked, two-sided across the process boundary (the Rust host refuses independently at commands.rs:1614); adjudicated vs the 0sec verdict's deserialize-DATA drop -- THIS is the execution-capable-ARTIFACT class; the in-house positive instance = the wasm-validator store manifest; fixtures 5/5 executed pre-entry.

## Batch 342 (2026-11-08) — the harness-adapters/safeagents distill: the agent-egress-guard family's second source

corpus 48 -> 50, TWO suggest-only rules (huggingface/safeagents @ 0de8e22d, Apache-2.0 + its atif-scan dependency @ 0228cd9d, MIT — Plan 352 / Research 385):

- `credential-material-in-command-argv` (SensitiveData, no detector at landing — token-shape + secret-name vocabulary reaching `.arg` sites is the seed, deferred) — credential MATERIAL in a spawned command's argv is world-readable for the process lifetime (ps / /proc/<pid>/cmdline): token shapes, `Authorization:`/`x-api-key:` header values, secret-named env interpolation. The fix is the TRANSPORT (`Command::env` / stdin / config file), never a cleaner argv. Adjacent-DISTINCT from `shell-string-command-interpolation` (injection axis vs exposure axis), in-rule. Fixtures F1 (the bearer-header exposure, the env-transport fix, the token-file + stdin anti-regimes, the all-safe stub arm).
- `egress-control-bypass-flag` (InputValidation, no detector at landing — the wildcard/empty proxy shapes + the `danger_accept_invalid_certs` method name are the seed, deferred) — a flag that DEFEATS an egress control the deployment operates: wildcard proxy exclusions, proxy vars removed/emptied, TLS-verification opt-outs. The source law verbatim at the pin ('A proxy is how many sandboxes enforce their network policy, so this routes around it'); the source's own carve-outs carried in-rule (local-only clients, `--noproxy localhost` name-lists, non-network-client programs). Sink-distinct from `unvalidated-egress-url` (URL CHOICE vs policy-LAYER defeat). Fixtures F2 (wildcard defeat, carve-outs, git empty-proxy, TLS opt-outs, the tampered-verdict arm).

+2 count-neutral faces on the spillway `read-output-trust-inherits-argument-taint` host: HOST-SANCTION-PROVENANCE (the sanction source derives from the human turns only — policy.py:59-62 'a host the model wrote earlier is no more sourced than one it writes now'; model-echo never self-authorizes) + AUTHORED-ONLY SCOPING (detectors match agent-authored fields, never tool outputs nor the model's reasoning — 'Reasoning is left out' — the per-field-class trust inversion). Candidate 3 `verifier-self-modification` honestly DROPPED at authoring (the runtime-vs-build mutation distinction is not parse-provable — the plan's expected-drop allowance). En-route repair: the B337 prose that claimed `proposers::reuseaddr_gate` exists (it never landed) repaired to the honest none-at-landing posture, disclosed in the landing commit. Fixtures `fixtures/b342_fixtures.rs` 11/11 standalone-executed pre-entry.

## Batch 337 (2026-11-06) — the jitengine distill's sec half: InputValidation +1

corpus 45 -> 46: `conditional-reuseaddr-after-liveness-probe` (InputValidation, suggest-only) — the explicit SO_REUSEADDR call site is the take-over surface: on BSD/macOS a loopback bind WITH reuse sits beside a LIVE wildcard listener and shadows it for local clients (the port hijack); the law binds WITHOUT reuse first, on EADDRINUSE runs a LIVENESS PROBE, rebinds with reuse ONLY when no live server answers on the port (TIME_WAIT ends only) — the quick restart keeps working, the hijack posture refuses. The std-safe-by-default anti-regime carried in-rule (`TcpListener::bind` never sets reuseaddr); the platform split is the decision content (BSD/macOS permits the wildcard-shadow bind, Linux refuses live-over-live same-addr — probe-first is the portable posture). Zero corpus owners at T0 (reuseaddr/SO_REUSE/EADDRINUSE all zero). Detector: none at landing (the seed vocabulary is an explicit reuseaddr/set_reuseaddr call site — a future lane, deferred; an earlier version of this page wrongly named `proposers::reuseaddr_gate` as landed — repaired in Batch 342). Fixture F6 in b337_fixtures.rs (the bind-table model: beside-live refusal loopback AND wildcard, the probe-pass quick restart, the unconditional-reuse hazard demonstrated). skydiscover-ai/jitengine @ 2c34508d, Apache-2.0; quotes re-verified at the pin with the 'on the port' record correction carried. Full record: Research 376 + Plan 346.

## Batch 331 (2026-11-05) — the hindsight round-2 pool: InputValidation +1

`externally-authored-edits-by-id-not-counted-index` (InputValidation, suggest-only, no detector at landing) — an edit API addressed by an index the AUTHOR COUNTED from a rendered view cannot be range-validated into correctness: an off-by-one is still in range, silently overwrites an unrelated block, is recorded as success, and leaves length unchanged so no shrink guard notices. The repair: address externally-authored edits by a COPIED id, resolve it, skip-and-report a non-resolving one — validity is identity membership, never range membership. The same genus as `luhn-before-redact` (syntactic validity ≠ semantic validity before acting) at the edit-addressing sink. vectorize-io/hindsight @ 841979df (MIT), the round-2 pool (Plan 339 / Research 368 + addendum); the pool's fusion pair (A/B) recorded as cited drops — decision content without a fix-space (Research 368's own Drops rows); the pool's retry-classification candidate landed as rust_perf's `batch-retry-ladder-classifies-failure-before-permanent-state` (entries_64). Corpus 44 → 45.

## Batch 330 (2026-11-04) — the hindsight distill: the SensitiveData family

Three suggest-only rules from the vectorize-io/hindsight distill (Research
368, Plan 338, MIT @ `841979df` — an agent-memory product's redaction lane;
cited as class provenance; the fixtures are ORIGINAL syntheses, standalone
rustc-compiled AND executed before landing). This batch FOUNDs the
`SensitiveData` family (the scan/redact/audit lane that keeps secrets and
PII out of stored text — detection precision, redaction precision,
audit-emission hygiene; distinct from `InputValidation` (untrusted input
into sinks) and `CryptoHygiene` (crypto-API misuse)):

- `ascii-token-unicode-word-boundary-scan-miss` — a `\\b`-anchored
  ASCII-prefix secret pattern silently MISSES tokens butted against
  non-ASCII word characters (regex `\\b`/`\\w` are Unicode-aware by
  default: there is no boundary between 为 and s). The bounded Rust
  spellings: `(?-u:\\b)`, fancy-regex lookarounds, flanking-byte
  `is_ascii_alphanumeric` validation. The ASCII alphabet is a subset of
  Unicode `\\w`, so nothing that matched before stops matching. Detector:
  `sensitive_data_boundary`.
- `luhn-validate-numeric-pii-candidates-before-redact` — digit-format-only
  detectors redact timestamps/port lists as cards; Luhn-validate + the
  repeated-digit guard + the bounded UUID-neighborhood before substituting,
  and a REJECTED candidate must not consume a later valid start (rescan
  from rejected_start+1, never resume past the span). Detector:
  `luhn_before_redact`.
- `redaction-audit-hit-carries-raw-match` — audit emissions carrying the
  matched value verbatim re-leak the secret into logs/APMs (the audit wire
  IS a second copy of the data at rest); emit length-tiered fingerprint
  previews (<6 mask / 6-15 first2+last2 / >15 first4+last4), and absent
  stays absent — receivers must distinguish 'no preview info' from
  'scanned, nothing matched'. Detector: `audit_hit_fingerprint`.

All three suggest-only (the fix choices are dependency/compliance
decisions), never `FIXABLE_SEC`; T0 found the fan-out sibling candidate
(#3) STRENGTHENED by the consolidator body read (the await-before-propagate
law) and the audit-preview candidate (#4) corroborated verbatim.

## Batch 329 (2026-11-04) — the tembo/voxl distill: the browser-reachable service gate

Two suggest-only rules from the tembo/voxl distill (Research 367, Plan 337,
MIT @ `eba3b7ce` — a browser-reachable local AI service; cited as class
provenance; the fixtures are ORIGINAL syntheses, never voxl source).
NotBenchable-by-domain (security axis, never latency — the dial9 split):

| Rule | Family | Shape |
|---|---|---|
| `browser-reachable-service-host-origin-rebinding-gate` | `InputValidation` | a browser-reachable local service (dev tool, dashboard, debugger, agent API — anything bound to localhost/0.0.0.0 with a browser-facing API or WS endpoint) answering requests whose Host it never checks: ANY web page can open a WebSocket to it or POST to it (WS handshakes are NOT CORS-gated — no preflight exists, so response-header CORS policy is irrelevant), and a DNS-rebound page even presents a same-origin-looking Host. Fix (the source's gate, verbatim structure): refuse the Host unless it parses as an IP literal, is the localhost family, or the allowlist names it (`--allowed-hosts`; entries like `.example.com` cover subdomains, `*` any); refuse the Origin unless its canonical key equals the requested host:port or the allowlist names it (`--allowed-origins`); the 403 refusal names the fix flag. The missing-Origin allowance is fail-open BY DESIGN with the reason in-source: "Browsers always send a Host, so one without it comes from another kind of client." — the regime boundary: a non-browser client is allowed; the gate is anti-browser-drive-by, not auth. DISTINCT-FROM `cors-any-origin-with-credentials` IN-RULE: that owns the RESPONSE-header issuance policy (tower-http co-occurrence), this the REQUEST-side handshake gate — the mechanism reason is distinct: a WS server setting no CORS headers is still reachable from any page, so the server itself must gate; also distinct-from `client-ip-from-untrusted-forwarded-header` (spoofed PROXY-header trust — different header, different axis) and `gateway-type-forces-security-check` (constructor reachability); the Host-rebinding/allowlist vocabulary has ZERO corpus owners (the `unvalidated-egress-url` rider's DNS-rebinding phrase is the OUTBOUND sink axis, not an inbound Host gate). Two count-neutral faces carried in-concept: origin default-port canonicalization BEFORE comparison (`https://a.example` == `https://a.example:443` — compare canonical keys, never raw header strings), and non-UTF-8 header values read as "" → fail-closed refusal. Honest recall limits: the shape proves a MISSING GATE, not an attacker — an internal-only tool fires too and review decides (the regime IS browser-reachability, unknowable parse-only); same-fn only, cross-fn gate assembly undetected; a handler that never reads Host/Origin vocabulary is an honest NO; the gate vocabulary anywhere in the fn suppresses. Detector `origin_rebind_gate::detect` |
| `custom-header-mutation-gate-unanswered-preflight` | `InputValidation` | a browser-reachable MUTATING route (the upload class: an upload/multipart handler streaming a request body to disk) performing NO custom-header / CSRF-token check is writable by ANY web page the victim's browser visits — a hostile page POSTs the upload cross-site (auto-submitted form or simple fetch) and the browser attaches the victim's ambient credentials. The defense is MECHANICAL, the source's law verbatim: "Uploads must carry this header. Browsers only send custom headers cross-origin after a CORS preflight, which we never answer, so other sites can't upload." — require a custom header on the mutating route and never answer the CORS preflight; the gate closes the cross-site write path while same-origin clients keep working. Suggest-only: the header name is a deployment decision, and bearer-auth/CSRF-token/SameSite=Strict APIs deliberately skip the gate — bearer auth is the SAME mechanism class (Authorization also cannot cross sites without a preflight), so an authorization-checked handler is the FIXED shape, not a finding. DISTINCT-FROM the B258 declined bulk IN-RULE (adjudicated at authoring): that is session ARCHITECTURE (rate limiting, IDOR, authz, session management, OpenAPI), this the specific MECHANICAL header-gate form with an in-source mechanism reason; DISTINCT-FROM the sibling `browser-reachable-service-host-origin-rebinding-gate`: that gates WHO may connect (Host/Origin handshake), this gates WHICH requests may mutate (the write path) — a server can pass the handshake gate and still take a cross-site upload; also distinct-from `cors-any-origin-with-credentials` (response-header issuance) and `abuse-strike-counts-cross-site-requests` (classification policy, not a write gate); the csrf/preflight/custom-header vocabulary has ZERO corpus owners. Honest recall limits: both gates are fn-level — a handler whose write delegates to a helper with no upload vocabulary, or whose gate lives in middleware (cross-fn), is undetected; an offline batch uploader fires too and review decides; the broader mutating-route surface (rename/delete/create without an upload file-write shape) is OUT of the fire set — same class, deliberately refused for precision. Detector `mutation_header_gate::detect` |

## Batch 328 (2026-11-04) — the oss-fuzz distill: the archive-member zip-slip

One suggest-only rule from the google/oss-fuzz distill (Research 366, Plan
336, Apache-2.0 @ `a380569f` — the OSS-fuzz CI infrastructure itself;
`infra/cifuzz/http_utils.py` downloads a remote zip then `extractall` with
no member screen; the fixtures are ORIGINAL syntheses, never oss-fuzz
source). NotBenchable-by-domain (security axis, never latency — the dial9
split):

| Rule | Family | Shape |
|---|---|---|
| `untrusted-archive-extract-paths` | `InputValidation` | a path extracted from an UNTRUSTED ARCHIVE whose member names are attacker-chosen: `ZipArchive::extract(dest)` with no member screen, or a `by_index`/`by_name` loop joining `entry.name()` into a destination path — a member named `../../etc/cron.d/x` (or an absolute path, or a Windows prefix) escapes the destination directory: arbitrary file write (zip-slip). Fix: the crate's own screened accessor `entry.enclosed_name()` (`Some(p) => dest.join(p), None => skip/refuse`), the generic `components()` walk refusing everything but Normal, or mangled extraction (sanitize separators before the join). DISTINCT-FROM `untrusted-path-join-escape` IN-RULE: that owns the CALLER-SUPPLIED name joined onto a trusted base (fn-parameter args → fs sinks), this the ARCHIVE-MEMBER surface — names come from the untrusted file's own central directory and the repair is the crate's own screened accessor, a different fix-space (the `unvalidated-egress-url` sink-distinct precedent); also distinct-from `unbounded-read-into-vec`: that owns the VOLUME of the read, this the PATHS the members carry. Advisory posture VERIFIED at authoring (rustsec.org fetch 2026-11-04): RUSTSEC-2025-0168 (zip crate — incorrect path canonicalization during archive extraction → arbitrary file write, https://rustsec.org/advisories/RUSTSEC-2025-0168) plus a same-surface 2026 wave (symlink targets, SUID/SGID preservation, permissions through symlinks); the class fires in consumers too (RUSTSEC-2026-0434 ant-releases, RUSTSEC-2026-0427 sn-releases — both zip-slip); the extract() surface's screening posture is version-dependent — consumers re-derive the advisory posture at adoption. Detector `archive_extract::detect` |

Two count-neutral rider faces landed on the neighbors (notes only, no new
triggers): the BASENAME-REDUCTION fix-form on `untrusted-path-join-escape`
(a single untrusted NAME → extracting the basename before the join IS the
repair — the source's own `fuzz_target.py::_save_crash` does
`os.path.basename(crash.input_path)` before joining the artifact
directory), and the SECOND-EXPANSION-STAGE corroboration on
`unbounded-read-into-vec` (download-then-extract = untrusted read source +
a second unbounded expansion — `http_utils.py::download_and_unpack_zip` is
the real regime instance; the zip-bomb adjacency).

## Batch 327 (2026-11-03) — the sanstun trio: secret lifetime, cardinality, checkpoint bypass

Three suggest-only rules from the firezone/sanstun distill (Research 364,
Plan 332, Apache-2.0 @ `35cb1932` — a sans-IO WireGuard protocol
implementation in Rust; the fixtures are ORIGINAL syntheses, never sanstun
source). ALL NotBenchable-by-domain (correctness/security axes, never
latency — the dial9 split):

| Rule | Family | Shape |
|---|---|---|
| `secret-key-without-zeroize` | `CryptoHygiene` | a struct in the secret vocabulary (Key/Secret/Seed/Token/Password/Credential as underscore segments) holding RAW key material (`[u8; N]`/`Vec<u8>`/`String`) with no Drop impl and no zeroization wrapper keeps secret bytes alive in freed memory (heap spray, core dumps, swap). Fix: `Zeroizing::new(..)` or `Zeroize`/`ZeroizeOnDrop`. DEP-GATED on a zeroize import (the constant-time-secret-compare shape — the suggestion cannot break the build). DISTINCT-FROM `constant-time-secret-compare` IN-RULE: that owns the COMPARE primitive (timing leak at comparison), this the LIFETIME/ERASE axis (bytes persisting after drop) — CryptoHygiene's first lifetime member. Source anchor: keys.rs 'An X25519 static private key, zeroized on drop.' over `Zeroizing<[u8; 32]>` fields; Zeroizing wraps owned key material in 8 source files. Detector `zeroize_secret::detect` |
| `untrusted-keyed-state-unbounded` | `InputValidation` | the resource-exhaustion family's CARDINALITY face: a HashMap/HashSet keyed by peer-derived distinct keys (addr/ip/peer/session/device/tenant/origin/client/conn vocabulary) growing via insert with NO cap guard admits a many-keys memory DoS — one adversarial peer family minting distinct keys exhausts memory. The fix shape (the source's own): a bounded table + FAIL-CLOSED refusal of NEW keys when full (`const MAX_SOURCES: usize = 65536;` + `if self.buckets.len() >= MAX_SOURCES { return false; }` before insert — eviction would reward the attacker by admitting them over honest entries; the source's test name says it: `full_table_refuses_new_sources_until_idle_ones_are_dropped`). DISTINCT-FROM `length-prefix-validate-before-alloc` + `unbounded-read-into-vec` IN-RULE: those own the VOLUME faces (one length → one alloc; one stream → one growing buffer), this the CARDINALITY face (many distinct keys → unbounded entry count). Detector `keyed_state_cap::detect` |
| `gateway-type-forces-security-check` | `InputValidation` | a security-relevant message/handler type with PUBLIC constructors lets any caller synthesize inputs and bypass the gateway's checkpoint (rate limit, MAC verification, replay check) — the checks exist but are skippable. Fix: crate-private constructors + the gateway type as the only producer, so the dangerous handler is UNREACHABLE without passing the checkpoint. Source anchor: message.rs — every message-type constructor crate-private, the only public consumption `ReceivedMessage` produced by `Interface::receive` (mac1 ct_eq → under-load window → cookie → rate_limiter.allow); the source doc: 'Messages can only be obtained through that method and cannot be cloned or constructed directly.' DISTINCT-FROM `client-ip-from-untrusted-forwarded-header` IN-RULE: that owns rate-limit KEY SPOOFING (untrusted header as key), this CHECKPOINT BYPASS via constructor reachability. Honest recall limits: 'which handler is security-relevant' is vocabulary-gated, cross-file gateway relationships invisible — policy-class suggest-only, the SSRF-rule shape. Detector `gateway_ctor::detect` |

The verdict's fifth candidate (`reject-before-expensive-sink`, the
pre-decryption replay check) DROPPED at T0: the buggy direction requires
INVENTING the check (nobody writes decrypt-then-replay-check — the B258
recorded-drop class); the admission-before-work genus is owned by
`batch-load-admission-sized-from-files-refuses-past-the-hard-budget`
(rust_perf entries_47) and its family.

## Batch 325 (2026-11-02) — the uniffi-rs FFI-hygiene quartet

Four suggest-only rules from the mozilla/uniffi-rs distill (Research 361,
MPL-2.0 @ `ef9625b6` — cited as class provenance; the fixtures are ORIGINAL
syntheses, never uniffi source). The sec FFI-hygiene family extended onto
the pyo3/cxx/uniffi-class mixed-language surface. ALL
NotBenchable-by-domain (correctness/liveness wins at the boundary, never
latency — the dial9 split; the proof path is the fixture falsification
arms + the integer-exact refcount ledger):

| Rule | Family | Shape |
|---|---|---|
| `arc-refcount-across-raw-boundary` | `DropLeak` | a raw `Arc` pointer crossing an unsafe boundary has TWO custody regimes — BORROWED (`increment_strong_count` + deref) or CONSUMING (`from_raw` exactly once); mixing them (from_raw+forget, double from_raw, increment stacked on a consume) double-frees or leaks. The `into_raw` round-trip is the legitimate shape and suppresses the fn; `ManuallyDrop` custody suppresses. Detector `arc_raw_boundary::detect`; the waker-vtable class (uniffi future.rs clone/wake arms) |
| `ffi-callback-invoke-outside-lock` | `Ffi` | a callback/waker INVOKED while its mutex guard is live — the cross-FFI ABBA deadlock (internal Mutex vs the foreign GIL/event-loop lock). Extract-under-lock, invoke-after-release. ADJACENT-DISTINCT from `host-lock-across-reentrant-blocking-call` (same-lock re-entry vs cross-FFI two-lock — in-rule adjudication note mandatory, reviewer-flippable). Detector `callback_lock_invoke::detect`; drop(g)/inner-scope/guard-tail gates |
| `out-param-manuallydrop-not-maybeuninit` | `Ffi` | a caller-initialized repr(C) out-param takes `&mut ManuallyDrop<T>` (safe reads, set-twice = a visible leak), never `&mut MaybeUninit<T>`; MaybeUninit stays for callee-initializes scratch. Full-write sites fire; partial field-init keeps MaybeUninit (its legitimate home). Detector `outparam_init_contract::detect` |
| `panic-handler-nested-catch-unwind` | `PanicSafety` | an error-REPORTING handler doing fallible work (`format!`/alloc) carries its own `catch_unwind` + graceful degradation — a panic on the handler path double-panics an active unwind and masks the original error. The handler PATH was unowned (`ffi-extern-fn-catch-unwind` owns the extern body wrapper, `drop-impl-no-panic` Drop bodies). Detector `panic_handler_guard::detect`; vocabulary-gated, logging-only bodies silent |

The two stretch candidates are HONEST NON-CONVERSIONS at this batch: #5
`null-sentinel-companion-conjunction` (B−) held at its own
conjunction-or-demote bar (the conjunction fixture set needs the authoring
budget the four mains consumed — a named lead for a future FFI batch); #6
`vec-promote-manuallydrop-not-forget` (C+) thin + perf-neutral.

Gates at landing: sec self-variants 35/35 top-1 (the out-param fixture
carries a status-code return — the unit-return extern shape is the
catch-unwind proposer's territory by its own scope line, and a fixture in
that territory reads as that rule's bug under Structural rerank);
router annotation (full seven-domain arm) re-pinned 84/195 → 85/210
(measured 90/210 = 42.9%; the B131 sec-centroid mechanism compounding with
the kernel arm's generic Rust-span attraction — the re-pin recorded
in-code, gating stays killed); all-features lib 4466/0 (the b324-missed
kernel-side rust_perf count witness repaired en route 289 → 292, the
B266/B271/B305 missed-pin class); clippy −D × postures
(default/sec/no-default/all-features) clean; score-bench run #220
recorded (gen-1 heal 0.9636 FLAT, parse 1.0 — the clippy-seeded bench
corpus unmoved, freeze tables NOT moved); binary rebuild NOT owed (sec is
NOT in the release set — the manifest verified live).

## Property evidence — machine-checked (Kani, Issue 127)

A second evidence axis beside probe evidence: Kani (model checking over
CBMC) decides the property BOTH ways on real MIR — the buggy form must
VIOLATE it (existence witness), the fixed form must SATISFY it. The
harness crate is deliberately DETACHED:
[`.proofs/kani_sec_poc/`](../../.proofs/kani_sec_poc/README.md)
(`[workspace]`-marked, zero deps, Kani 0.68.0 / CBMC 6.11.0 / its own
pinned `nightly-2026-08-21` — never the workspace's stable
`rust-toolchain.toml`), run on the 4090 box's WSL2 lane only
(Windows-native Kani is unsupported), **never in CI, never a per-push
gate** — a dev-time oracle. Measured 2026-09-20 (5 harnesses at the POC
landing; 7 after the Batch 165 g2c/g2d extension); witnesses captured via
`-Z concrete-playback --concrete-playback print`.

| Rule | Family | Harness | Property | Verdict | Solver |
|---|---|---|---|---|---|
| `nan-unsafe-sort-comparator` | `PanicSafety` | `g1a_buggy_cmp_violates_transitivity_of_equal` | the `partial_cmp(..).unwrap_or(Equal)` comparator is non-total | **VIOLATED + witness** — x=`-inf`, y=`+NaN`, z=`+inf`: cmp(x,y)=Equal, cmp(y,z)=Equal, cmp(x,z)=Less | 0.046 s |
| `nan-unsafe-sort-comparator` | `PanicSafety` | `g1b_total_cmp_equal_is_transitive` | `total_cmp` transitive on Equal | **VERIFIED** | 0.060 s |
| `nan-unsafe-sort-comparator` | `PanicSafety` | `g1c_total_cmp_is_total_antisymmetric_nan_self_equal` | `total_cmp` total + antisymmetric + NaN-self-Equal | **VERIFIED** | 0.074 s |
| `unchecked-wire-arithmetic` | `InputValidation` | `g2c_buggy_framed_len_reaches_overflow` | the corpus fixture's bare `parse + FRAME_OVERHEAD` reaches overflow (its u32-domain twin — the fixture's `as usize` widening absorbs the overflow on 64-bit hosts, so the machine-checkable property lives in the wire-width domain the rule's advice targets: checked_add BEFORE any widening) | **VIOLATED + witness** — `"attempt to add with overflow"` inside the buggy callee (any header above `u32::MAX - 8`) | 0.023 s |
| `unchecked-wire-arithmetic` | `InputValidation` | `g2d_checked_framed_len_never_silently_wraps` | the bounded repair is exact two-sided: Some ⟺ u64-exact length, None ⟺ true length > u32::MAX | **VERIFIED** (every check SUCCESS, 0 failures) | 0.027 s |

### Pre-validation (staged leads, NOT shipped rules)

This block is deliberately separate: a machine-checked property on a rule
that does not exist yet is the strongest-looking row in the section and
the weakest claim in it — it must never read as corpus coverage.

**EMPTY — as designed.** The `unchecked-wire-arithmetic` rows moved UP
into the shipped table at the Batch 165 landing (Plan 156 T6): the
g2a/g2b probe-shape harnesses (two parses summed) pre-validated the
Research-193 staged lead; the g2c/g2d fixture-shape harnesses
post-validate the shipped rule. The block refills when the next staged
lead earns machine-checked pre-validation before its batch.

**Scope caveat (verbatim from the POC record):** these numbers are the
FLOOR, not the ceiling. The harnesses are loop-free, dependency-free,
≤6 symbolic variables, and needed no unwinding config; solver times of
0.03–0.07 s say nothing about loop/unwind bounds, heap structures, or
workspace-real-code harnesses — the "minutes per fixture" ceiling was
never approached and remains UNMEASURED. Every cost figure in this
section is a loop-free-fixture figure.

## The boundary discipline (non-negotiable)

`tests/sec_boundary_gate.rs` runs REAL clippy over the corpus fixtures with
the banned list enabled (`mem_forget`, `indexing_slicing`,
`arithmetic_side_effects`, `unwrap_used`/`expect_used`, `improper_ctypes*`,
`partialeq_ne_impl`, `undocumented_unsafe_blocks`, `disallowed_methods`):
no banned lint may fire MachineApplicable on a sec fixture — a future
clippy that auto-fixes one of our territories FAILS the gate and that rule
retires. The pinned allowed overlaps (all fire with NO suggestion — our
fixes are additive): `unwrap_used` on the drop fixture, `indexing_slicing`
on the panicking-FFI fixture, `undocumented_unsafe_blocks` on the
unsound-impl fixture.

## The unsafe counter (geiger taxonomy, zero deps)

`count_unsafe` / `UnsafeCounts` / `file_forbids_unsafe`: unsafe fns +
methods, attribute-unsafety (`#[no_mangle]`/`#[export_name]` on otherwise
safe fns), unsafe impls/traits, unsafe exprs. Feeds
`SecVerdict.unsafe_count_delta` — a review SIGNAL, never a gate.

## Negative control

riir-viewbridge IS the negative control: its whole FFI surface is
`riir_ffi!`-wrapped (catch_unwind inside), and the dry fix-lane `--domain sec`
run over its 24 files proposes 0 edits. A nonzero there falsifies the
proposer.

## Status

- Phase 0 (scaffold + wiring + boundary gate + unsafe counter): DONE
- Phase 1 (corpus + 4 proposers + GOAT): DONE (Bench 046)
- Phase 2 (unsafe + crypto hygiene): UNBLOCKED (≥6-rule gate met) but
  deferred per Plan 018 — a future batch
- Batch 291 (2026-10-26): corpus 19 → 22 (6 fixable + 16 suggest-only;
  the penthera distill, Plan 295) — retrieval floors re-measured at the
  sec posture: sec self-variants 22/22 top-1, router annotation (sec arm)
  re-pinned 85/157 → 58/163 with the PRE-BATCH ALREADY-RED attribution
  recorded in-code (the Issue-170 shared-vocab decay, not this batch —
  pre-batch baseline measured 62/160 = 38.8% in a sibling worktree at the
  landing base)
- Batch 292 (2026-10-27): corpus 22 → 26 (6 fixable + 20 suggest-only;
  the CVEngine distill, Plan 296) — sec self-variants 26/26 top-1 (the
  sec Fixture_labels gate green at the new population), router annotation
  (sec arm) re-pinned 58/163 → 60/167 (measured 65/167 = 38.9%; all 4 new
  spans routed correctly, delta +2 correct +0.2pp — the std-only
  identity/IpAddr/Command vocabulary is retrieval-neutral); boundary gate
  2/2 (real clippy fires no equivalent-fix lint on the std-only buggy
  fixtures — no probe deps added); sec-module detectors 196/0; clippy −D
  ×4 postures (default/sec/all-features/no-default) + all-targets+sec
- Batch 294 (2026-10-27): corpus 26 → 28 (6 fixable + 22 suggest-only;
  the RustSec transcription, Plan 298) — sec self-variants 28/28 top-1,
  router annotation (sec arm) re-pinned 60/167 → 62/169 (measured 67/169
  = 39.6%; both new spans routed correctly, delta +2 correct +0.7pp);
  boundary gate 2/2 (indexing_slicing on the packed-key fixture, no
  machine fix — additive; silent-cap fully silent); wide probe clean
  (zero default/suspicious/correctness safety lints); freeze NOT owed
  (clippy-seeded corpus unmoved); binary rebuilt + installed
- Issue 185 (2026-10-27): corpus 28 → 31 (7 fixable + 24 suggest-only;
  the softmax-collapse family, new APPEND-ONLY `SecFamily::Numerics`,
  arXiv:2610.31642) — `sigmoid-minus-one` (mechanical, strict-gated:
  logistic-name allowlist, no comparison/`.abs()` context, bare-context
  split form, comment guard; a `cargo refine fix` end-to-end on a
  /tmp fixture crate: 2 edits kept, 0 reverted, the collapse-premise test
  flips red → green) + `softmax-onehot-collapse` / `neg-ln-softmax-prob`
  (suggest-only detectors, `proposers::softmax_collapse::detect`). Router
  annotation (sec arm) re-pinned 62/169 → 64/172 (measured 69/172 =
  40.1%; the 3 new spans routed Sec). Fixtures self-contained (σ/softmax
  defined in-fixture) so the boundary-gate probe crate compiles. Workspace
  sweep: `examples/softmax_collapse_sweep.rs` (read-only; hits recorded in
  the issue).
- Batch 329 (2026-11-04): corpus 39 → 41 (7 fixable + 34 suggest-only;
  the tembo/voxl distill, Plan 337 / Research 367) — 2 detectors joined
  (`browser-reachable-service-host-origin-rebinding-gate` +
  `custom-header-mutation-gate-unanswered-preflight`); the B258
  CSRF-bulk drop adjudicated IN-RULE (the declined bulk is session
  ARCHITECTURE, the mechanical header-gate form survives); +2
  count-neutral rider faces this batch: the symlink-listing re-check on
  `untrusted-path-join-escape` (the listing must re-check each entry's
  canonical target, not just the base path — voxl files.rs::list L94-105)
  + the wire-header reserve-in-place law on rust_perf's
  `reserve-then-commit-capacity-accounting` (cross-domain face,
  rust_perf.md); R5 (untrusted-shared-memory-attach-pid-and-content-
  verify) DROPPED honestly at T0 (niche population); corpus-count pin
  (`sec.rules` 39 → 41) landed via the `pins_manifest.py --write`
  manifest diff; retrieval floors + freeze/rebuild disposition are this
  landing's calls (recorded in the landing commit).
- Batch 328 (2026-11-04): corpus 38 → 39 (7 fixable + 32 suggest-only;
  the oss-fuzz distill, Plan 336 / Research 366) — 1 detector joined;
  boundary-gate probe crate gains the `zip` dep (2.6.1 verified);
  corpus-count pin (`sec.rules` 38 → 39) owed the `pins_manifest.py
  --write` manifest diff at the central landing; retrieval floors +
  freeze/rebuild disposition are the central landing's calls (this block
  authored by the batch agent).
- Batch 327 (2026-11-03): corpus 35 → 38 (7 fixable + 31 suggest-only;
  the sanstun distill, Plan 332 / Research 364) — 3 detectors joined;
  retrieval floors re-measured at the landing; freeze NOT owed
  (clippy-seeded corpus unmoved); binary rebuild OWED at the landing HEAD
  (rust_perf IS release-set — the batch's rust_perf half rides the same
  rebuild; sec itself is not release-set).
- Batch 325 (2026-11-02): corpus 31 → 35 (7 fixable + 28 suggest-only;
  the uniffi-rs FFI-hygiene distill, Plan 327) — sec self-variants 35/35
  top-1, router annotation (full seven-domain arm) re-pinned 84/195 →
  85/210 (measured 90/210 = 42.9%, the re-pin recorded in-code); freeze
  NOT owed (clippy-seeded corpus unmoved); binary rebuild NOT owed (sec
  not in the release set).
- Promotion to default: needs ≥1 workspace repo adopting sec in CI

## See also

- [Proposal 004](../../.proposals/004_sec_domain_fourth_heal_domain.md) — the design argument
- [Plan 018](../../.plans/018_sec_domain_phase0_batch1.md) — execution plan
- [Research 078](../../.research/078_sec_domain_seed_verdict_rust_secure_code_index.md) — the seed survey
- [Research 079](../../.research/079_sec_domain_phase0_1.md) — the Phase-0+1 record
- [Bench 046](../../.benchmarks/046_sec_domain_phase0_1_goat.md) — the GOAT numbers

## The secret-blind surface (Issue 151, 2026-10-06)

Detection of secrets in code is **scan-based, not corpus-match** — the
verdict record: secret formats are exact enumerable facts (fixed prefix +
body charset + length), so detection is deterministic and versioned
(`redact v4`), while corpus-match (latent retrieval over buggy fixtures)
stays the FIX-suggestion machinery. A "hardcoded secret" corpus entry would
carry a fake key in its fixture (tripping our own scanners), match fuzzily
where exactness matters, and its fix is a process change (env var / secret
store) — never a mechanical rewrite.

One canonical scanner, three consumers:

| Consumer | Boundary | Posture |
|---|---|---|
| `kat_redact::RedactionGate` (riir-kat v4) | **egress** — mining sync, the LLM harness lanes | fail-closed deny-by-default; any finding drops the span |
| `structural_admission::scan_secret_shapes` (reef P2) | **persistence** — structural proposals | the SAME table, post-filtered: prefix kinds ∪ private-key blocks only + the word-boundary check (entropy rules would block every payload carrying hashes) |
| `secret_blind` (`--secret-scan`) | **developer surface** | suggest-only warn + report + blind transform; values and fingerprints never shown |

The v4 pattern set consolidates the industry sources: gitleaks `b58d3f1`
(MIT — the transcription source, parity-fixture-pinned),
secrets-patterns-db (CC BY-SA 4.0 — coverage cross-check ONLY; ShareAlike
forbids table copying), secret-regex-list (no license — reference only).
Provider prefixes are functional facts, not creative expression; the
scanner's transcription is prefix + charset predicate + length, not a regex
copy (no ReDoS surface by construction).

**The shareable-output rule:** a finding's fingerprint is an unkeyed
`blake3(bytes)[..12]` — safe in the gate's LOCAL JSONL log, a
dictionary-reversal leak on stdout. Every stdout surface (report, warn
lines, `--blind`) carries kind + location only. Recorded upgrade path if
cross-run correlation is ever needed: a per-install `blake3::keyed_hash`
key.

**Digest-pin adjudication (P63, 2026-10-15):** the developer surface
splits from the gate on ONE class — contextually-evidenced digest pins.
A high-entropy-hex run carrying a digest-scheme tag (blake3:/sha256:/…,
glued or across whitespace + one opening quote — the blake3: "<hex>"
field shape) or opening the fresh-literal value of a pin-named
declaration (_SHA/_DIGEST/_BASELINE/_COMMITMENT + algo spellings,
rustfmt-wrap carried) is adjudicated benign in the REPORT count only,
with the suppressed count DISCLOSED (never a silent drop). Exact
provider formats are never adjudicated (aws/sk-/AQ. keep firing under
both guards; probe-pinned by test), and the egress gate + --blind keep
the RAW canonical verdicts — a report FP costs noise, a gate FP never
ships a secret, and only the former is a defect (REDACT_VERSION
untouched). Live basis: 65 suppressions workspace-wide at first run,
100% digest-pin class (instinct 4, refine 53 incl. the 49-row corruption
corpus, reflex 3 wrapped BLAKE3 fixture pins, katgpt-rs 5 _BLAKE3/_DIGEST
fixture pins); zero non-digest findings moved.

**Egress census (the trust claim's basis):** every span-text egress passes
the gate — `push_mining_batch`/`load_mining_rows` (heal.rs), the
`fixer_regate` harness (`gate_samples` before any arm), the `kat_drain`
daily loop (same gate; all-blocked = exit 4). Transports that carry no code
text: burn/lease/fixstat/replay (counts + rule ids only). Honest limits:
unknown formats are caught only by the entropy rules (the Bench-052 hex
story — 37% of hex-wrapped AWS-shaped keys pre-v2, unconditional since);
arbitrary-transform classes (byte arrays, xor, split literals) are uncaught
BY DISCLOSURE; PII is out of scope (the span itself is the asset — no
pattern set closes that); a redacted payload is terminal and is never
re-gated.

## Batch 423 (2026-11-26) — the security-tools sweep's tranche B (the contestables)

corpus 99 → 104, FOUR suggest-only InputValidation rules + THREE recorded drops (Plan 417 tranche B /
Research 451 — sources re-cloned at T0: trufflehog @ `23255461` AGPL-3.0 transcription-only, semgrep-rules
@ `a5ad1714` LGPL-2.1 + Semgrep Rules License transcription-only, strix @ `9ed84f99` Apache-2.0,
SkillSpector @ `02894ec5` Apache-2.0, nuclei @ `dd2df86c` MIT): `wholesale-env-harvest-to-egress` (the
SkillSpector E2 enumeration law — the whole environment walked into one outbound payload; the
child-env LOW carve verbatim "A copy traced only to a child process's `env=` is reported LOW" is
decision content; adjudicated vs credential-material-in-command-argv B342 walk-all-vs-fetch-one +
unvalidated-egress-url B342 compose in-rule) + `predictable-temp-dir-security-operation` (the semgrep
temp-dir.yml law quoted in-rule; the fix is the PAIR — unique name + create_new, either half alone
loses; kin secret-file-create-without-0600 permissions-axis compose; the workspace's own
shared_temp_path_gate cited as the third-source corroboration, never landed) +
`ambiguous-outcome-staging-retention` (the strix handle_response_failure law verbatim; cleanup only on
DEFINITIVE outcomes, ambiguity RETAINS + names the artifact, the retry reconciles first — blind retry
duplicates it; adjudicated vs agent-child B393 REMOTE-STATUS-STANDIN (the exec-sink cousin) +
probe-unknown-tri-state B422 compose + B330 in-rule) + `auth-header-not-marked-sensitive` (the semgrep
reqwest-set-sensitive shape; set_sensitive BEFORE insert — the late-marking tamper arm pins the
stored-clone law; adjudicated vs credential-argv B342 + secret-key-without-zeroize B327 +
redaction-audit B330 in-rule) + `package-source-redirection` (the SkillSpector SC10 trust model verbatim
"Canonical public defaults... reported uniformly" + "Dynamic destinations are reported as `unresolved`
rather than ignored"; THE LOAD-BEARING ANTI-REGIME house-carved: the committed [patch.crates-io] +
local vendor/ tree PAIR is this workspace's by-design posture — the carve is the PAIR, a patch without
the tree is the finding; adjudicated vs untrusted-download B345 + external-helper-config B373 +
callable-naming B374 in-rule). DROPS: B1 probe-tri-state LANDED in Batch 422 (the tranche-A promotion);
B2 capability-declaration-drift → review-checklist (the analyzer is a skill-manifest cross-referencer —
manifest+code co-residence a parse-only pass cannot bind; the plan's drop risk fired); B7
sandbox-bypass-read-path → staged thin (the loader's doc-comment-enforced unsandboxed reader exists at
ONE call site — template-display; the sealed-type fix-space is real but the surface is single-caller);
B9 batched-query-order-pairing → DROPPED at the T0b read (the #4285 surface is a SQL pagination law —
order_by + limit+1 the extra-row sentinel — not a Rust-shaped decision contract; the domain-routing
decision NEGATIVE). Fixtures `fixtures/b423_sec_fixtures.rs` 5 rules × 4 arms standalone-compiled AND
executed pre-entry (debug AND -O).

## Plan 421 tranche (2026-11-28) — the mlx 83-commit window numerics quartet

corpus 109 → 113, FOUR suggest-only Numerics rules (ml-explore/mlx @ `9cb7f69b` MIT — the T0
window over the B410-412-era pin `c69303b0`, +84 commits; Plan 421 / Research 350's window;
transcription-only): `round-to-odd-intermediate-narrowing` (the A− lead — the double-rounding
tie law: plain RN at the intermediate hop can land ON the narrow format's tie and round the
wrong way; RNO makes the tie impossible; the source's own 1.0625+2^-30 fixture verbatim at
unary_ops.h:121-127; joins the B366 rounding family as its first DOUBLE-ROUNDING law;
adjudicated vs entries_104 exact-accumulation [representability axis] + B375
reference-round-replication [parity axis] both directions) + `accumulate-in-accumulator-type-
narrow-once-at-store` (the ReduceAccum trait shape — accumulate in the op's accumulator type,
narrow once at the store, never a per-iteration RMW on the typed output; reduce_ops.cuh:158-160
+ row_reduce.cu:316 + the CPU quantized.cpp scratch twin; composes the B366-R6
wide-reduction face) + `two-sided-encoded-magnitude-matching` (the QQMatmul general case's
global-scale cancellation — fold each side's ratio into its own encode scale, the ratios cancel
in the product; quantized.cpp:1545-1550, the identity arms load-bearing) +
`magic-anchor-bits-encode-via-unsigned-wrap` (the exp epart bit-read — the anchor half is a
count-neutral FACE on the gpu_136/B251 family's 1.5·2^23 constant; the OWNED axis is the
float-to-int UB avoidance via bit-read + unsigned modular bias with downstream select
sanitization; math.h:65-72, the old signed conversion quoted). Detector: none-at-landing on
all four (vocabulary-gated; deferred). Fixtures: original syntheses, standalone-compiled AND
executed pre-entry (the tie walk + parity oracles). Sibling tranches in the same plan:
kernel_opt 3 rules + 4 faces (entries_gpu_175) + rust_perf 1 benchable rule
(per-group-reciprocal-scale-fold, the window's only Pareto candidate).

## Batch 424 (2026-11-26, tranche B+) — the on-chain ledger state-machine sec family

corpus 104 → 109, FIVE suggest-only InputValidation rules + R6 dropped at its pre-registered
first-drop (Plan 418 / Research 452 — lean-svm @ `dd409de0` + percolator @ `afdadeca`, both Apache-2.0
educational-only: decision-content citation only, never runtime adoption): `division-rounds-against-the-account`
(the LEAD — percolator spec.md L77 verbatim "All divisions round against the account unless explicitly
stated" + the explicit-residue-sink law L49 + lean-svm's two-helper floor/ceil discipline (mulDiv64 for
payouts, mulDiv64Ceil for fees/debt); the dust-loop tamper arm — iterating a ceil-payout extracts the
reserve one epsilon per pass; adjudicated vs unchecked-wire-arithmetic (wrap vs checked-direction) +
packed-field-silent-overflow-wrong-key (bit-loss vs rounding-side) BOTH directions in-rule) +
`account-revival-tombstone-close-discipline` (lean-svm §1 verbatim — permanent nonzero tombstone magic
distinct from every live magic AND the fresh sentinel, zeroWords on init AND close incl. padding, exact
len never >=; the revival arm — a naive close leaves the stale balance and 0xFF tail into the next init's
memory; adjudicated vs execution-artifact-trust-ladder B345 lifecycle-vs-reader in-rule) +
`share-pool-first-depositor-boundary-states` (lean-svm §7 verbatim — the FOUR boundary states as
falsifier arms: drained-pool revival (assets==0 ∧ totSh>0 donates to wiped LPs), donation inflation
(totSh==1 + large donation truncates honest deposits to 0 minted), receipt-to-total desync, trapped
rent; the reset-base + zero-mint-guard fix; compose with division-rounds inside the share math) +
`account-pair-aliasing-distinct-key` (lean-svm §5 verbatim — the SPL no-op self-transfer (vault→vault:
nothing moves while the program credits, tokens materialize from nothing) + the read-both-write-both
overwrite (the debit vanishes); the distinct-key check FIRST before any read; adjudicated vs
packed-field-silent-overflow-wrong-key (bit-packing vs pair-identity) in-rule) + `cpi-callee-id-unpinned`
(lean-svm §4 verbatim — the noop.so attack: a request-supplied callee succeeds without doing the work and
the program credits on nothing; the pin-against-immutable-config fix; the request-supplied-right-id arm
refuses on PROVENANCE; THE HOME ANTI-REGIME arm — riir-chain's compiled-match dispatch is the structural
counter-instance; adjudicated vs external-helper-config-pinned-invocation B389 spawn-vs-CPI sink BOTH
directions + B329 inbound + B420 explicit-position in-rule). R6 stale-leg-refresh DROPPED at its
pre-registered first-drop (regime unreachable in a bounded fixture); abort-semantics recorded as the home
POSITIVE INSTANCE (MintCeiling "refusals write nothing"); drops PDA-pre-fund + is_signer recorded
(vocab-specific, no bounded Rust-general shape). Fixtures `fixtures/b424_sec_fixtures.rs` 5×4 arms
standalone-compiled AND executed pre-entry (debug AND -O; two arm defects caught: the vault-type mismatch
in F5 and the conservation-assert framing in F4 — both fixed pre-entry).

## Batch 424 (2026-11-26, B+) — the on-chain ledger state-machine sec family

corpus 104 → 109, FIVE suggest-only InputValidation rules + R6 dropped at its pre-registered first-drop
(Plan 418 / Research 452 — lean-svm @ `dd409de0` + percolator @ `afdadeca`, both Apache-2.0
educational-only): `division-rounds-against-the-account` (the LEAD — spec.md L77 verbatim "All divisions
round against the account unless explicitly stated" + the explicit-residue-sink law L49 + the two-helper
floor/ceil discipline; the dust-loop tamper arm; unchecked-wire-arithmetic + packed-field
BOTH-directions in-rule) + `account-revival-tombstone-close-discipline` (lean-svm §1 verbatim — permanent
nonzero tombstone distinct from 0 AND every live magic, zero on init AND close incl. padding, exact len
never >=; the revival arm; execution-artifact-trust-ladder lifecycle-vs-reader in-rule) +
`share-pool-first-depositor-boundary-states` (lean-svm §7 verbatim — the FOUR boundary states as
falsifier arms: drained revival / donation inflation / receipt desync / trapped rent; reset-base +
zero-mint-guard; compose with division-rounds) + `account-pair-aliasing-distinct-key` (lean-svm §5
verbatim — the SPL no-op self-transfer + the read-both-write-both overwrite; distinct-key FIRST;
packed-field bit-packing-vs-pair-identity in-rule) + `cpi-callee-id-unpinned` (lean-svm §4 verbatim —
the noop.so attack; pin-against-immutable-config; the request-supplied-right-id arm refuses on
PROVENANCE; THE HOME ANTI-REGIME arm — riir-chain's compiled-match dispatch is the structural
counter-instance; external-helper-config B389 spawn-vs-CPI BOTH directions + B329 + B420 in-rule). R6
stale-leg-refresh DROPPED (regime unreachable in a bounded fixture); abort-semantics the home POSITIVE
INSTANCE (MintCeiling "refusals write nothing"). Fixtures `fixtures/b424_sec_fixtures.rs` 5×4 arms
standalone-executed pre-entry (debug AND -O; two arm defects caught and fixed pre-entry).

## Batch 423 (2026-11-26, tranche B) — the sweep's contestables

corpus 99 → 104, FOUR suggest-only InputValidation rules + three recorded drops (Plan 417 tranche B /
Research 451): `wholesale-env-harvest-to-egress` (the E2 enumeration law — the whole env walked into
one outbound payload; the child-env LOW carve verbatim is decision content; B342 walk-all-vs-fetch-one
+ B342 compose in-rule) + `predictable-temp-dir-security-operation` (the semgrep temp-dir.yml law
in-rule; the PAIR — unique name + create_new — either half alone loses; secret-file-create-without-0600
permissions-axis compose; the workspace's shared_temp_path_gate the third-source corroboration cited
never landed) + `ambiguous-outcome-staging-retention` (cleanup only on DEFINITIVE outcomes, ambiguity
RETAINS + names the artifact, the retry reconciles first — blind retry duplicates it; B393
REMOTE-STATUS-STANDIN + B422 tri-state compose + B330 in-rule) + `auth-header-not-marked-sensitive`
(set_sensitive BEFORE insert — the late-marking tamper arm pins the stored-clone law; B342 + B327 +
B330 in-rule) + `package-source-redirection` (the SC10 trust model verbatim; the ANTI-REGIME
house-carved: the committed-patch + local-vendor-tree PAIR is the carve, a patch without the tree is
the finding; B345/B373/B374 in-rule). DROPS: B2 → review-checklist (manifest+code co-residence a
parse-only pass cannot bind); B9 → dropped at the T0b read (the #4285 surface is a SQL pagination law,
not a Rust-shaped decision contract); B7 → staged thin (single-caller doc-comment-enforced reader).
Fixtures `fixtures/b423_sec_fixtures.rs` 5×4 arms standalone-executed pre-entry (debug AND -O).

## Batch 422 (2026-11-26) — the security-tools sweep transcription

corpus 94 → 99, FIVE suggest-only InputValidation rules (Plan 417 / Research 451 — the 12-source
security-tools sweep; sources at pinned T0 clones, licenses verified: NVIDIA/SkillSpector @ `02894ec5`
Apache-2.0, trufflesecurity/trufflehog @ `23255461` AGPL-3.0 transcription-only, usestrix/strix @
`9ed84f99` Apache-2.0 LICENSE-file verified at T0 (the verdict's badge-only caveat closed),
projectdiscovery/nuclei @ `12d12a40` MIT): `unicode-deception-trojan-source-identifiers` (the
SkillSpector B.3.2 lead — RTL overrides U+202E/D + U+2066–2069, zero-width U+200B/C/D + soft hyphen
+ CGJ + word joiner, homoglyph confusables, mixed scripts, in identifiers AND shipped text metadata
— the remediation verbatim 'Restrict identifiers to ASCII-only characters. Remove RTL overrides and
invisible formatting from all fields', the ALL-FIELDS clause the tamper arm pins; adjudicated vs
ascii-token-unicode-word-boundary-scan-miss B330 in-rule) + `nested-archive-unbounded-depth`
(trufflehog archive.go — the depth counter rides EVERY recursion level, the typed
`ErrMaxDepthReached`, the COUNTED `incMaxArchiveDepthCount`; the source's own double-increment
warning verbatim 'a temporary workaround for |openArchive| incrementing depth twice per archive';
adjudicated vs unbounded-read-into-vec B328 (volume vs depth — compose) +
request-amplification-guard B374 in-rule) + `consent-digest-bound-approval` (strix AGENTS.md +
source_scan.py:206-222 verified in-source — review binds `source.archive_sha256`, 'A changed
snapshot is rejected', the blanket `--yes` stamps ONLY the invocation's own snapshot; adjudicated
vs untrusted-download-verify-then-atomic-install B345 — the UPLOAD twin of the verify-bind genus,
both directions in-rule) + `static-handler-serves-dotfiles` (the nuclei-class handler law —
PER-COMPONENT dot-prefix refusal with the `.well-known` exemption; the fixture gate caught the
final-component-only arm serving `.git/config` pre-entry; adjudicated vs path-join-escape B328 —
`..` deliberately NOT classified here, the two fixtures disagree by construction — in-rule) +
`probe-unknown-tri-state` (the trufflehog verification taxonomy — Confirmed/Refused/Unknown; the
bool collapse lands an API outage in the negative arm and clears a security decision silently; the
consumer law fails closed AND LOUD; adjudicated vs capacity-exceeded-silent-fallback-not-refusal
B330 (the fallback axis vs the result-type collapse) + llm-gate-closed-schema-decision-in-code
B420 (the typed gate vocabulary — compose) in-rule). T-A3 (ci-action-ref-unpinned) dropped at its
pre-registered scope ruling: sec is `.rs`-only, the CI-YAML surface routes to a scan-lane check.
Tranche B (9 contestables) + the faces NOT LANDED this batch — drop paths named in the plan, the
thin rows stay staged for a future sec window. Fixtures `fixtures/b422_sec_fixtures.rs` 5 rules ×
4 arms standalone-compiled AND executed pre-entry at debug AND -O (the gate caught ONE arm defect:
the F4 final-component-only check serving `.git/config`).

## Batch 415 (2026-11-25) — the graphicle transcription's sec half

corpus 87 → 89, TWO suggest-only InputValidation rules (Plan 396 / Research 430, Graphicle-AI/graphicle @ `b0bb41407d1ffe863221181112656c28c483046c` Apache-2.0, the pin re-verified tip-unmoved 2026-11-25): `egress-resolve-pinned-address-validate` (the outbound DNS-rebind window — a name-policy + connect-by-NAME is two lookups and the second is ungoverned; resolve-once-at-the-policy-seam, EVERY resolved address checked against the blocked-range tables, the PINNED SocketAddr connected, never a second resolve; the metadata hostname refuses pre-resolve; `resolve_and_validate` verbatim; adjudicated vs unvalidated-egress-url B342 (URL-CHOICE vs RESOLUTION — compose) + browser-reachable-service-host-origin-rebinding-gate B329 (inbound vs outbound) + entries_55 connect-timeout walk (resilience consumes the pinned set) in-rule) + `sqlite-store-path-nofollow-parent-resolve` (a symlink-refusing open policy defeated by PATH SEMANTICS — final-component-only nofollow follows a linked parent silently, whole-path-strict breaks the legitimate macOS /var→/private/var layout; the repair covers both: canonicalize the PARENT only, carry the FILE NAME; db.rs:2311-2315 verbatim; adjudicated vs untrusted-path-join-escape B328 — the member-name escape vs the OPEN-FLAG integrity axis — in-rule); fixtures b415_sec 7/7 standalone-executed pre-entry (debug AND -O; the gate caught the shared-temp race — three f2 tests on one pid-suffixed path — and the naive-dial double-resolve model).

## Batch 412 (2026-11-24) — the mlxfast staged pool's sec half

corpus 85 → 87, TWO suggest-only InputValidation rules (Plan 411 / Research 445, Layr-Labs/mlxfast-bonsai2-27b-engine @ `0c7c3923` MIT — the SAME pin B402 mined, the Research 437 staged candidates re-surfaced + re-verified in-source this session): `retired-mode-named-refusal-not-deletion` (no detector at landing — the refusal grammar needs policy history, not syntax; a RETIRED declaration mode is a NAMED typed refusal — mode + replacement + reason — kept as a live enum case, never deleted: deletion collapses it into the unknown-source typo diagnostic and nothing reds if the fetch path is restored; the flipped refusal test is the mutation killer; Gemma4MTPHeadDeclaration.swift:200-205 verbatim; the stakes a leaderboard vector — a substituted draft head moves the accept rate at composite weight 0.75; two layers enforce one ruling: manifest editablePaths + the parser's fetch-declaration refusal — 'Neither half is sufficient alone, so both land together'; the retired numeric gate survives the narrowing; adjudicated vs entries_93 prefix-commit priced-worthiness (loud-verdict DOCTRINE kin, different sinks) + gpu_161 specdec gates + gpu_123 eligibility in-rule) + `entity-keyed-envelope-widen-tripwire` (no detector at landing — the tripwire needs the tested-envelope history; an admission envelope keyed PER ENTITY (structural ceiling outer + contract-permitted set inner, the inner authoritative) is guarded by a WIDEN TRIPWIRE: tightening is silent, widening is a schema change that must turn a pinned test red — the tripwire pins the FIRST depth above each set; spec-declaration.sh:94-97 + test-spec-declaration.sh:14-19 verbatim; the envelopes INDEPENDENT (depth 16 permitted dflash refused mtp, depth 3 the reverse); every refusal at the parse seam BEFORE any engine spawns; adjudicated vs per-item-bound-not-batch-max B375 (per-item bounds vs the envelope DRIFT DIRECTION — compose) + request-amplification-guard B374 (the pre-expensive-path scheduling twin) + this batch's retired-mode rule (what the refusal SAYS vs what the envelope ADMITS) in-rule); fixtures b412_sec 8/8 standalone-executed pre-entry (debug AND -O).

## Batch 402 (2026-11-23) — the deny-list assembly law

corpus 84 → 85, ONE suggest-only InputValidation rule (`deny-list-completeness-gated-emitted-last`, no detector at landing — the regime is the review checklist; Layr-Labs/mlxfast-bonsai2-27b-engine @ `0c7c3923` MIT, the arena reorg's submission-security infra): the deny/allow rule-engine assembly law for a LATER-RULES-WIN engine (Seatbelt + the class: seccomp filter emitters, WASI preopen composers, nftables/ipc-filter generators) — a profile fails SILENTLY: a missing deny rule does not error, it WIDENS the sandbox. (1) protective denies emitted LAST so they win over every allow (tools/seatbelt-profile.py:21-25 verbatim "* last, so that they win over every allow"); (2) the deny set sourced from ONE authoritative channel — the env, never caller arguments (:26-28); (3) the official posture refuses INCOMPLETE naming every unset deny input, exit 2 with the full list (:33-36); the resolution rider (:41-47) — Seatbelt matches resolved paths, resolved at the deepest EXISTING ancestor with the tail kept ("/tmp becomes /private/tmp"), because an output tree may not exist yet; adjudicated vs egress-control-bypass-flag B342 (defeat vs correct assembly) + agent-child-unsandboxed-account-authority B378/coganchor (grant scoping vs deny ordering+provenance+completeness — compose on a job-runner fence) + external-helper-config-pinned-invocation B373/atlas (spawn-side twin) + the jitengine F14 face in-rule; fixtures b402_sec 4/4 standalone pre-entry.

## Batch 398 (2026-11-23) — the DiscoveryEgress family seed

corpus 83 → 84, ONE suggest-only rule founding the NEW `SecFamily::DiscoveryEgress` family (APPEND-ONLY; `mdns-discovery-fed-egress-unauthenticated`, no detector at landing; ddalcu/mlx-serve @ 96311b26 MIT, Plan 398 / Research 432): a zero-config discovery plane (mDNS/Bonjour advertisement browse, Docker label walks, K8s endpoint watches) feeding an EGRESS destination — the discovered peer's self-described model list is mirrored and request bodies are proxied to the resolved ip:port, so one unauthenticated advertisement plants both the inventory and the destination and the next request naming a planted model exfiltrates its body to the attacker's listener; the only source check is the SELF-recognition token (lan.zig:668 — the token lets a peer recognize ITSELF, it authenticates nothing about anyone else); the honest-disclosure contrast carried in-rule (the host-side plaintext disclosure is honest; the PEER-side destination trust has no control) so the rule targets the class, not this repo's UX. Fix vocabulary: pairing PSK echoed on the discovered surface, first-use consent, peer allowlist, ownership proof. Regime names the Rust discovery surfaces: mdns-sd/libmdns, Docker labels, K8s endpoint watches. Adjudications both directions: browser-reachable (ingress gate vs egress trust — mirror images), unvalidated-egress-url (URL choice vs a discovery-derived peer table), reuseaddr (listener acquisition — different axis). Fixtures `fixtures/b398_sec_fixtures.rs`. The batch's kernel half (8 rules, entries_gpu_161) and rust_perf half (entries_93) land in the same commit.

## Batch 447 (2026-12-02) — the codegraph kernel-transcription remainder's R4

**now 119 rules** (Plan 385 remainder / Research 418, colbymchenry/codegraph @ `cc17b69a66adeb41eab9b4bf6d2f61e8cd311b81` MIT, tip == pin at claim, one suggest-only rule): `unbounded-depth-walker-needs-stack-guard-typed-defer` (InputValidation, CWE-674 — a recursive WALKER over attacker-controlled structure carries a STACK BUDGET with a TYPED DEFER, never an overflow crash: the SP probe + per-thread OS-bounds threshold + RED_ZONE + the latch-and-discard `run_guarded` + the typed `defer:` routed to the per-file fallback; entries_51 kin + recursive-input-walk safety-vs-perf both-directions + sec-B351 wall-clock/space compose in-rule; fixtures b447_sec 4/4 debug AND -O — the guarded form on a 1 MiB thread: defer, latch reset, shallow unaffected, fallback bounds; the buggy arm documented-unexecutable). The en-route repair rides this batch: B439's `wire-decode-bounded-fieldwise-never-caller-pointer` fixed_code carried `#![forbid(unsafe_code)]` after a doc comment — invalid Rust (rustc + syn both refuse), the sec-posture `every_fixture_parses` has been RED since B439 and first surfaced here — moved to the file top, semantics byte-identical; the stale 115 count literal re-pinned 119 with the dated chain. R3 `memory-headroom-cgroup-honest-not-host-counter` routes to rust_perf the same batch (the rust_perf head row carries its record).

## Batch 439 (2026-12-01) — the nvdriver kernel-init/hygiene distill's sec trio

**now 118 rules** (Plan 433 / Research 466, QuixiAI/nvdriver @ `faf69d527585e6e98b866774df315481265a6566` MIT, tip == pin at T0, three suggest-only rules): `slot-token-serial-epoch-stale-foreign-refusal` (InputValidation, Ffi-adjacent — a slot releases by a TOKEN binding namespace-epoch + serial, never by index; Foreign/Stale typed refusals return the token; exhaustion = typed Capacity never a wrap) + `device-live-resource-no-freeing-drop-quiescence-close` (DropLeak family member #4, the WHEN-TO-LEAK axis — no freeing Drop on device-live resources, explicit close at quiescence, forgotten cleanup blocks namespace close, Drop rolls back only UNPUBLISHED reservations; in-rule adjudication vs all three prior members mandatory and landed) + `wire-decode-bounded-fieldwise-never-caller-pointer` (InputValidation, the LEAD, the wire family STRUCTURE axis — untrusted buffers decode fieldwise through a bounded codec (SIZE const + exact-length check + from_le_bytes), never by struct-ptr cast; pointer-shaped fields stay opaque integers under forbid(unsafe_code); the four wire members own numbers/length/names/keys, none owned the decode shape). F4 epoch-overflow micro-face rides R4. Fixtures b439_sec 3×4 arms standalone-compiled AND executed debug AND -O [the gate caught: a misaligned [u8]-to-struct deref UB (fixed with an align-8 storage wrapper), an epoch test using two counters (the law is ONE shared counter), a widened-field assert needing a non-zero reserved half].

## Batch 436 (2026-11-30) — the llm.asm eBPF-LSM egress gate's sec pair

corpus 113 → 115, TWO suggest-only InputValidation rules + one staged candidate DROPPED at authoring (alesha-pro/llm.asm dir `05-ebpf-jev` @ `677cd6c8` MIT, tip unmoved at the T0 re-clone; Plan 429 / Research 461; the source is a fixed-point INT8 recurrent gate in five Linux LSM hooks policing AI-agent secret exfiltration — decision-content citation, the fixtures are original syntheses):

- `calibrated-egress-gate-confidence-gated-deny` (the LEAD): a learned deny at an enforcement boundary fires only when the model is CONFIDENT — `risk >= thresh_deny && uncertainty <= max_uncertainty` (`bpf/ebpf_jev.bpf.c:323-325` verbatim) — never on risk alone; the deterministic FLOOR (`dst==2 && st->protected_open_count`, `:285`) is the fail-closed backstop; a floor deny on an uncertain model is the typed `ABSTAIN_DENY` (enforced, never counted as a confident decision); an allowed uncertain event is still emitted. **The label-collapse law** (measured in this workspace's kernel venue, riir-refine bench 174): when the floor fires, one label collapses a confidently-BENIGN and a confidently-MALICIOUS read into the same `DENY` — the pack's `exfil-opens4` chain scores `[0, 0, 255, 0]` and reads as a calibrated deny with the model's risk at zero — so the event carries the floor bit and the scores SEPARATE. **The value caveat** (the source's own `eval_report.md:9-15`): with the floor, every comparator scores 500.0 false denies / 1,000 and recall 1.0 — the 0-FP / +25 pp figures are model-only; the learned gate's marginal value is measured AGAINST the floor it ships with, and here it is unmeasured at zero. Adjudications: compose `probe-unknown-tri-state` (B422 — the consumer's bool-collapse vs this gate EMITTING the third action); adjacent genus `llm-gate-closed-schema-decision-in-code` (B420); `removed-span-veto-outscopes-recovery-path` (B340 — the floor IS that axis, cited never re-owned); `unvalidated-egress-url` (B342, the URL-choice axis vs the confidence-gating axis); rust_perf kin `reactive-memory-gate-needs-hard-backstop`.
- `process-recurrent-taint-carry-across-spawn`: a process's detection state is carried parent → child across fork AND exec — `*next = *parent; … next->inherited_taint = parent->protected_open_count ? 127 : 0;` (`bpf/ebpf_jev.bpf.c:36-44`), the 32-byte hidden state inherited (`README.md:8`); the evidence is the source's ablation: `stateless_mlp` 0.0 FD / 50.0% recall vs `recurrent_jev` 0.0 / 75.0% at the same 21,280 B. **Two-edged** (bench 174): the COLD-START false positive — a zero-history task is denied by the head alone (`exf 244 >= 192`, zero taint), so a learned deny is reported as Learned, never as taint; and the cgroup mirror arm (`--cgroup-taint`, `:267-277` / `:328-337`) taints EVERY later process in the cgroup at its first connect once any member has a protected open, benign or not. Adjudications: adjacent genus `read-output-trust-inherits-argument-taint` (B340 — a CALL's arguments vs fork/exec lineage), distinct `agent-child-unsandboxed-account-authority` (B393) and `external-helper-config-pinned-invocation` (B373), compose `untrusted-keyed-state-unbounded` (B327) and `abuse-strike-counts-cross-site-requests`.
- **DROPPED at authoring** — the staged `public-weights-deterministic-gate-optimization-surface`, per its pre-registered C+ face-or-drop default: the T0 read found the source never frames weights as an adversarial surface (that inference is ours), the hot-swap's "generation check" is equality-only with no signature or digest (`warden.c:75`), and there is no `.rs` parse surface.

Fixtures: `fixtures/b436_sec_fixtures.rs`, F1 + F2 (eleven arms), standalone-compiled AND executed at debug AND -O before entry. No detector at landing (both rules are labeling/state contracts inside a deny path, not parse-time shapes). The batch's rust_perf member (`sigmoid-lut-integer-domain-no-float-env`) rides `entries_111.rs`.
