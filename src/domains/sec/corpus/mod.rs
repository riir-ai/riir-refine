//! The sec seed corpus — Phase 1 (Plan 018, Proposal 004) + Phase 2
//! (Batch 88, Research 104).
//!
//! Six rules survived Phase-1 mine-time falsification (Bench 046's probe
//! evidence table; 5 of 11 candidates killed). Every Phase-1 rule was
//! verified against real clippy 1.93.0 BEFORE authoring; every Phase-2 rule
//! against real clippy 1.97.0 (same protocol: no default or restriction
//! lint fires on the buggy form with an equivalent fix — the T0.4
//! boundary).
//!
//! | Rule | Family | Proposer | Killed neighbours (evidence) |
//! |---|---|---|---|
//! | `ffi-extern-fn-catch-unwind` | Ffi | yes | — (no lint fires) |
//! | `ptr-deref-null-check-first` | `UnsafeHygiene` | yes | — (no lint fires) |
//! | `drop-impl-no-panic` | `DropLeak` | yes | `unwrap_used` fires w/o any fix |
//! | `extern-fn-reference-param-to-pointer` | `Ffi` | no (suggest-only) | `improper_ctypes_definitions` measured SILENT on 1.93 |
//! | `rc-backedge-field-prefer-weak` | `DropLeak` | no (suggest-only) | — (no lint fires) |
//! | `slice-from-raw-parts-len-guard` | `UnsafeHygiene` | yes | — (no lint fires) |
//! | `unsafe-impl-send-sync-unsound-field` | `UnsafeHygiene` | no (suggest-only) | only `undocumented_unsafe_blocks` fires (1.97; wants a comment, not a redesign) |
//! | `ffi-export-panicking-body` | `Ffi` | no (suggest-only) | only `indexing_slicing` fires w/o fix; Phase-1 catch-unwind owns the UNIT-return shape |
//! | `weak-hash-to-blake3` | `CryptoHygiene` | no (suggest-only, dep-gated) | — (no lint fires on 1.97; cargo-audit owns vulnerable CRATES, not misuse) |
//! | `password-hash-argon2` | `CryptoHygiene` | no (suggest-only, dep-gated) | — (silent on 1.97) |
//! | `constant-time-secret-compare` | `CryptoHygiene` | yes (strict-gated) | — (silent on 1.97) |
//! | `nan-unsafe-sort-comparator` | `PanicSafety` | yes (strict-gated, P8) | — (silent on 1.97; probe: zero lints fire on the shape) |
//! | `length-prefix-validate-before-alloc` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the fix must INVENT a limit + an error path) |
//! | `secret-file-create-without-0600` | `InputValidation` | no (suggest-only) | — (no lint fires; the fix is cfg(unix)-shaped — a portable rewrite is judgment-bearing) |
//! | `unbounded-read-into-vec` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the fix must CHOOSE the limit — a protocol decision) |
//! | `unchecked-wire-arithmetic` | `InputValidation` | no (suggest-only) | `arithmetic_side_effects` SILENT on literal/const operands (`len + 8`, `len + CONST` — measured 1.98 probe, Plan 156 T7 refinement); on variable-operand sites it fires blanket, w/o suggestion or wire-origin scoping — restriction/allow-by-default; `manual_checked_ops` is Div-only at this pin |
//! | `untrusted-path-join-escape` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the refusal path's error type is the fn's choice) |
//! | `webhook-signature-over-raw-bytes` | `CryptoHygiene` | no (suggest-only) | — (no lint fires; the coverage question is per-scheme, and canonical-signature schemes are deliberate) |
//! | `unvalidated-egress-url` | `InputValidation` | no (suggest-only) | — (no lint fires; the allowlist is deployment policy, never mechanical) |
//! | `cors-any-origin-with-credentials` | `InputValidation` | no (suggest-only) | — (no lint fires; legitimate origins are deployment policy) |
//! | `jwt-insecure-validation-flags` | `CryptoHygiene` | no (suggest-only) | — (no lint fires; debug/tooling decodes skip validation deliberately — review decides) |
//! | `auth-cookie-without-secure-flags` | `InputValidation` | no (suggest-only) | — (no lint fires; JS-readable/cross-site cookies are deliberate choices) |
//! | `client-ip-from-untrusted-forwarded-header` | `InputValidation` | no (suggest-only) | — (no lint fires; the trusted-proxy set is deployment policy) |
//! | `shell-string-command-interpolation` | `InputValidation` | no (suggest-only) | — (no lint fires; the shell-features regime is a design decision) |
//! | `ipv4-mapped-range-check-unwrap` | `InputValidation` | no (suggest-only) | — (no lint fires; some guards deliberately treat all V6 as external) |
//! | `abuse-strike-counts-cross-site-requests` | `InputValidation` | no (suggest-only) | — (no lint fires; label-honoring policy is deployment-specific) |
//! | `packed-field-silent-overflow-wrong-key` | `InputValidation` | no (suggest-only) | — (no lint fires; `cast_possible_truncation` is blanket `as`-cast pedantic with no key scoping and no fix; the mask site is invisible to `unchecked-wire-arithmetic` — `BitAnd` is not in its operator set) |
//! | `capacity-exceeded-silent-fallback-not-refusal` | `InputValidation` | no (suggest-only) | — (no lint fires; the refusal path's error type is the fn's choice) |
//! | `sigmoid-minus-one` | `Numerics` | yes (strict-gated, Issue 185 T1) | — (valid code; no lint sees a rounding cliff) |
//! | `softmax-onehot-collapse` | `Numerics` | no (suggest-only, Issue 185 T2) | — (valid code; the repair restructures the pass) |
//! | `neg-ln-softmax-prob` | `Numerics` | no (suggest-only, Issue 185 T3) | — (valid code; the row no longer carries the logits) |
//! | `secret-key-without-zeroize` | `CryptoHygiene` | no (suggest-only, dep-gated) | — (the repair is an API decision — a field-type change every constructor site feels; the dep gate keeps the suggestion buildable) |
//! | `untrusted-keyed-state-unbounded` | `InputValidation` | no (suggest-only) | — (the cap + the full-table policy are protocol decisions — the eviction-vs-refusal axis changes what an attacker can do to honest tenants) |
//! | `gateway-type-forces-security-check` | `InputValidation` | no (suggest-only) | — (the ctor flip ripples to every caller — an API-design decision; precision honestly poor, vocabulary-gated, review decides) |
//! | `untrusted-archive-extract-paths` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the screen is the deployment's trust decision — which archive sources are legitimate is policy — and the repair is the crate's own screened accessor) |
//! | `browser-reachable-service-host-origin-rebinding-gate` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the allowlist + the missing-Origin fail-open stance are deployment policy, and WS handshakes are not CORS-gated so no response-header CORS lint can see the class) |
//! | `custom-header-mutation-gate-unanswered-preflight` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the header name is a deployment decision and bearer-auth/CSRF-token/SameSite=Strict APIs deliberately skip the gate — review decides) |
//! | `ascii-token-unicode-word-boundary-scan-miss` | `SensitiveData` | no (suggest-only) | — (no lint fires; the fix choice among the three Rust spellings (`(?-u:\\b)` / fancy-regex lookarounds / flanking-byte validation) is a dependency + correctness decision, and Unicode boundaries are sometimes deliberate — review decides) |
//! | `luhn-validate-numeric-pii-candidates-before-redact` | `SensitiveData` | no (suggest-only) | — (no lint fires; the validator scheme + the rescan policy are the detector's design decisions, and a compliance-first over-redaction stance deliberately rejects the rule) |
//! | `redaction-audit-hit-carries-raw-match` | `SensitiveData` | no (suggest-only) | — (no lint fires; whether previews ship at all and the tier boundaries are compliance decisions, not physics) |
//! | `externally-authored-edits-by-id-not-counted-index` | `InputValidation` | no (suggest-only) | — (no lint fires on the shape; the addressing scheme is the API designer's choice, and a detector would be vocabulary-gated hard — machine-internal indexing is everywhere) |
//!
//! Phase-1 killed candidates (recorded in the batch research note):
//! `ffi-fnptr-type-unsafe-extern` + `ffi-by-value-no-drop-type`
//! (`improper_ctypes` fires WITH a fix), `ffi-portable-c-alias` (the alias
//! map is platform-dependent — not parse-only-provable),
//! `no-box-leak` + `maybe-uninit-requires-justification` (no bounded fix;
//! clippy owns the direct-chain uninit form at error level).
//!
//! Batch 131 (2026-09-08): the `InputValidation` family opens with two
//! SUGGEST-ONLY rules (dhishwasher/Girder distill, BSL 1.1 — ORIGINAL
//! fixtures below, shapes cited at the pin in `.research/153`). Both ship
//! parse-only DETECTORS with zero-FP negative suites
//! (`proposers::length_prefix_alloc` / `proposers::secret_file_create`);
//! `collect_edits` arms and `FIXABLE_SEC` membership are deliberately
//! absent — these rules emit suggestions, never auto-fixes.
//!
//! Batch 140 (2026-09-09): the rustsec/advisory-db distill (CC0; Research
//! 161 / Plan 120) adds the family's third suggest-only rule — the
//! unbounded stream-read class (RUSTSEC-2024-0003 / CVE-2019-9514 anchor),
//! detector in `proposers::unbounded_read`. The DB is cited as CLASS
//! provenance only; the fixtures are ORIGINAL syntheses.
//!
//! Batch 165 (2026-09-20, Plan 156 / Research 193): the family's fourth
//! suggest-only rule — unchecked arithmetic on wire-byte origins (the
//! overflow sink). The taint walk is SHARED with
//! `length-prefix-validate-before-alloc` (`proposers::wire_taint`, one
//! walker two sinks — Plan 156 T2's sink-distinct adjudication: distinct
//! defect classes, distinct repairs, and the derived-validated shape's
//! overflow already happened at the op, so a composition gate would
//! suppress a true finding). Detector in
//! `proposers::unchecked_wire_arithmetic`; probe evidence (real clippy
//! 0.1.98, the pinned 1.98.1) recorded in Plan 156 T1.
//!
//! Batch 258 (2026-10-20, Plan 262 / Research 292): the web-trust family
//! seed from the cloudflare/security-audit-skill distill (@ `c1c8a8c`,
//! MIT) — THREE suggest-only rules across two existing families
//! (adjudicated at authoring per the plan; no new family): path-traversal
//! (`untrusted-path-join-escape`, `InputValidation` — the `components()`
//! refusal, the riir-deployer `48d63f7` in-house shape), webhook
//! signature-coverage (`webhook-signature-over-raw-bytes`,
//! `CryptoHygiene` — distinct-from the compare primitive on the coverage
//! axis), and egress selection (`unvalidated-egress-url`,
//! `InputValidation` — sink-distinct from unbounded-read's read-source
//! face, the Plan 156 T2 shape). PLUS the count-neutral rider on
//! `unbounded-read-into-vec`: decompression decoders
//! (`GzDecoder`/`ZlibDecoder`/`BzDecoder`/`XzDecoder`/`ZstdDecoder`) are
//! transparent to the taint walk (`take` stays a taint break) and the
//! concept gains the bound-after-every-expansion-stage face. The
//! `poisoned-lock-fail-open` candidate DROPPED at authoring per the plan
//! (thin decision content — the guard is one method call). Detector
//! modules: `proposers::path_join_escape`,
//! `proposers::webhook_raw_bytes`, `proposers::egress_url`; the probe
//! evidence (real clippy, pedantic+nursery+suspicious+correctness, zero
//! lints on the three buggy fixtures) recorded in Plan 262 T7.
//!
//! Batch 291 (2026-10-26, Plan 295 / Research 329): the danoszz/penthera
//! distill (MIT @ `07421f9` — an offline rule-based security agent,
//! Node/TS; the corrected-transcription first: the source contributes
//! CLASS knowledge, the fixtures are OUR original Rust). THREE suggest-only
//! rules across the two existing families: wildcard-CORS + credentials
//! (`cors-any-origin-with-credentials`, `InputValidation` — `very_permissive()`
//! fires alone; `any()`/`permissive()` need the `allow_credentials(true)`
//! marker), JWT decode configured to not verify
//! (`jwt-insecure-validation-flags`, `CryptoHygiene` — the 9.x
//! `insecure_disable_signature_validation` surface + its 10.x
//! `dangerous::insecure_decode` replacement + the `validate_exp = false`
//! skip, jwt-vocabulary-gated), and auth-named cookies without the
//! Secure/HttpOnly hardening (`auth-cookie-without-secure-flags`,
//! `InputValidation` — the name-vocabulary gate, the secret-file-0600
//! fn-wide-suppression shape). Detector modules:
//! `proposers::cors_any_creds`, `proposers::jwt_insecure_validation`,
//! `proposers::auth_cookie_missing_flags`; probe evidence (the boundary
//! gate protocol — the probe crate pins jsonwebtoken 9 so the 9.x fixture
//! compiles) recorded in Plan 295. The two defers (the secrets.json AI-key
//! vocabulary probe for the secret-scan lane; an agent-tooling audit phase
//! for the katgpt-rs security-audit skill) stay named in Research 329,
//! unfiled.
//!
//! Batch 292 (2026-10-27, Plan 296 / Research 330): the hevnsnt/CVEngine
//! distill (GPL-3.0 @ `9dd9c441` — a hardened attack-surface scanner;
//! pure-Python source, the transcription law applies: language is never a
//! gate). FOUR suggest-only rules, all `InputValidation`, on the two most
//! universal std surfaces: spoofed client identity
//! (`client-ip-from-untrusted-forwarded-header` — the header literal +
//! identity/throttle vocabulary, the trusted marker suppresses fn-wide),
//! shell-string interpolation (`shell-string-command-interpolation` — the
//! `sh -c`/`cmd /C` literal + a format!/concat arg; the metacharacter
//! allowlist ≠ safety, CWE-88), the mapped-address bypass
//! (`ipv4-mapped-range-check-unwrap` — the V4/V6 match pair without
//! `to_ipv4_mapped`, range-test vocabulary gated), and the strike-count
//! asymmetry (`abuse-strike-counts-cross-site-requests` — a strike
//! increment beside a rejection with no site-label vocabulary; the
//! honest-drop path recorded in the plan never fired — the fixture
//! carried a zero-FP negative suite). PLUS the count-neutral USE-TIME
//! rider on `unvalidated-egress-url` (stored names rot; the sink
//! re-filters; narrows the rebinding window, never closes it). Detector
//! modules: `proposers::client_ip_forwarded`,
//! `proposers::shell_string_command`, `proposers::ipv4_mapped_range`,
//! `proposers::strike_cross_site`; probe evidence (the boundary-gate
//! protocol — std-only fixtures, no probe deps added) recorded in Plan
//! 296 T7.
//!
//! Batch 294 (2026-10-27, Plan 298 / Research 332): the wasmtime
//! RUSTSEC-2026-0380/0379 distill (CC0 — the two CVSS-9.9 sandbox-escape
//! advisories; the JIT-internal failures generalized to their Rust-shaped
//! userland classes). TWO suggest-only rules, all `InputValidation`:
//! the masked-key packing site (`packed-field-silent-overflow-wrong-key`
//! — a count/ID masked to a 2^k−1 literal then used as a lookup key
//! `packed-field-silent-overflow-wrong-key` — a count/ID masked to a 2^k−1 literal then used as a lookup key
//! silently loses the high bits; CVE-2026-115889's 24-bit packed
//! value-number class; the B258 recorded drop adjudicated in-rule — the
//! mask site is invisible to `unchecked-wire-arithmetic` (`BitAnd` is not
//! in its operator set) and `cast_possible_truncation` is blanket
//! `as`-cast pedantic with no key scoping) and the silent-cap degrade
//! (`capacity-exceeded-silent-fallback-not-refusal` — the cap-exceeded
//! branch truncates and falls through; CVE-2026-115893's `br_table` class,
//! the >65,520-targets REFUSAL half is the lesson; distinct-from
//! `length-prefix-validate-before-alloc` on the missing-check vs
//! lying-cap axis). Detector modules:
//! `proposers::packed_field_wrong_key`,
//! `proposers::capacity_silent_truncate`; probe evidence (the
//! boundary-gate protocol — std-only fixtures, no probe deps added)
//! recorded in Plan 298 T1.
//!
//! Batch 325 (2026-11-02, Plan 327 / Research 361): the mozilla/uniffi-rs
//! FFI-hygiene distill (MPL-2.0 @ `ef9625b68dd51207f55f024a27649e58edb52b09`
//! — cited as class provenance; the fixtures are ORIGINAL syntheses, never
//! uniffi source). FOUR suggest-only rules — the sec FFI-hygiene family
//! (panic containment, ABI hygiene, custody) extended onto the
//! pyo3/cxx/uniffi-class mixed-language surface. ALL NotBenchable-by-domain
//! per the dial9 split (correctness/liveness wins at the boundary, never
//! latency): raw-`Arc` custody across an unsafe boundary
//! (`arc-refcount-across-raw-boundary`, `DropLeak` — the A− lead; the
//! borrowed/consume two-regime law, the integer-exact refcount ledger the
//! test oracle), the callback invoked under a live mutex guard
//! (`ffi-callback-invoke-outside-lock`, `Ffi` — the cross-FFI ABBA
//! deadlock class; ADJACENT-DISTINCT from the `entries_08`
//! `host-lock-across-reentrant-blocking-call` same-lock regime, the
//! in-rule adjudication note mandatory), the caller-initialized repr(C)
//! out-param taken as `&mut MaybeUninit` where `&mut ManuallyDrop` is the
//! honest contract (`out-param-manuallydrop-not-maybeuninit`, `Ffi` — the
//! set-twice = leak single-writer contract), and the error-REPORTING
//! handler doing fallible work without its own `catch_unwind`
//! (`panic-handler-nested-catch-unwind`, `PanicSafety` — the handler path
//! was unowned; the extern body wrapper + Drop bodies keep their own
//!Detector modules: `proposers::arc_raw_boundary`,
//! `proposers::callback_lock_invoke`, `proposers::outparam_init_contract`,
//! `proposers::panic_handler_guard`. The two stretch candidates are HONEST
//! NON-CONVERSIONS at this batch: #5 `null-sentinel-companion-conjunction`
//! (B−) held at its own conjunction-or-demote bar (the conjunction fixture
//! set needs the authoring budget the four mains consumed — a named lead
//! for a future FFI batch); #6 `vec-promote-manuallydrop-not-forget` (C+)
//! thin + perf-neutral (borrowck-prose novelty).
//!
//! Batch 327 (2026-11-03, Plan 332 / Research 364): the firezone/sanstun
//! distill (Apache-2.0 @ `35cb1932948bd0776` — a `sans-IO` `WireGuard`
//! protocol implementation; cited as class provenance; the fixtures are
//! ORIGINAL syntheses, never pasted source). THREE suggest-only rules
//! across the two families: secret lifetime
//! (`secret-key-without-zeroize`, `CryptoHygiene` — the dep-gated
//! `constant-time-secret-compare` shape: a secret-vocabulary struct
//! holding raw key material with no Drop impl and no zeroization wrapper
//! keeps the bytes alive in freed memory; keys.rs's pervasive
//! `Zeroizing<[u8; 32]>` wrap and its `zeroized on drop` docs are the
//! anchor), the resource-exhaustion CARDINALITY face
//! (`untrusted-keyed-state-unbounded`, `InputValidation` — a peer-keyed
//! `HashMap` growing via insert with no cap guard; the fix is the source's
//! own bounded table + fail-closed refusal of NEW keys when full —
//! eviction would reward the attacker over honest entries;
//! ratelimiter.rs's `MAX_SOURCES` guard and its
//! `full_table_refuses_new_sources_until_idle_ones_are_dropped` test are
//! the anchor), and checkpoint bypass via constructor reachability
//! (`gateway-type-forces-security-check`, `InputValidation` — a pub ctor
//! on a message-vocabulary struct beside a same-file gateway fn whose
//! checks the ctor skips; message.rs's crate-private ctors +
//! `Interface::receive` as the single parse dispatch are the anchor;
//! honest poor precision — vocabulary-gated, same-file only, review
//! decides). Detector modules: `proposers::zeroize_secret`,
//! `proposers::keyed_state_cap`, `proposers::gateway_ctor`.
//!
//! Batch 374 (2026-11-20, Plan 390 / Research 425): the laya
//! serving-boundary pair (NandhaKishorM/laya @ `416dd9ed20da2d43fc40e23712e9adceefabf634`
//! — 2 commits past the v0.5.0 tag; Research 425's "0.4.35" label corrected
//! at T0; Apache-2.0, clone read at the pin, quotes byte-verified; the
//! fixtures are ORIGINAL syntheses, never pasted source). TWO suggest-only
//! `InputValidation` rules: the per-request amplification guard
//! (`request-amplification-guard-before-expensive-path` — a
//! caller-controlled per-unit count drives a per-unit expensive path; a
//! typed 413-class refusal raised BEFORE the expensive path, naming field
//! and cap, with BOTH the per-question and the per-request-total caps;
//! adjudicated vs `untrusted-keyed-state-unbounded` (growth-over-time) and
//! `length-prefix-validate-before-alloc` (the alloc face) in-rule both
//! directions) and the callable-field refusal
//! (`callable-naming-wire-fields-refused-not-dropped` — a body field whose
//! NAME binds a server-side executable surface is refused typed naming the
//! field, never silently dropped: the drop is a false-consent surface;
//! benign unknown fields still pass — the over-broad refusal is the pinned
//! tamper). PLUS two count-neutral rider faces on existing hosts: the
//! port-parity-validation face on `gateway-type-forces-security-check`
//! (a port re-validates at the seams the SOURCE validated — the port's
//! public variants are hand-writable even when its types make the check
//! look unreachable) and the calibration-table-fallback face on
//! `capacity-exceeded-silent-fallback-not-refusal` ('A fallback prevents a
//! loading failure; it does not establish calibrated confidence.' — loud
//! degradation with a retained raw, never a quiet substitute). The batch's
//! `rust_perf` half (4 rules + 1 in-note face) lands in
//! `src/domains/rust_perf/corpus/entries_87.rs`, same commit.
//!
//! Batch 375 (2026-11-20, Plan 391 / Research 425 round 2): the laya
//! round-2 — ONE suggest-only `InputValidation` rule from the staged
//! unread-sweep pool (`per-item-bound-not-batch-max` — a per-row
//! invariant checked against the batch-wide max legitimises a malformed
//! row in a mixed-width batch; the refusal names the item + both counts;
//! adjudicated vs `request-amplification-guard-before-expensive-path`
//! (cost cap) + `length-prefix-validate-before-alloc` (alloc face) +
//! `externally-authored-edits-by-id-not-counted-index` (addressing)
//! in-rule; NandhaKishorM/laya @ `416dd9ed` — still the remote tip;
//! the ONNX collate twin verified to carry NO target column, the honest
//! negative second-instance read reported in-rule). The batch's
//! `rust_perf` half (5 rules + the reporting-round face folded in-notes)
//! lands in `src/domains/rust_perf/corpus/entries_88.rs`, same commit.
//!
//! Batch 373 (2026-11-22, Plan 389 / Research 423): the cargo-atlas
//! pair — `external-helper-config-pinned-invocation` +
//! `subprocess-argument-injection-pinned-flags` (+ the F1 rider face
//! on B342 `read-output-trust-inherits-argument-taint`),
//! flowerornament/atlas @ `49d9ee41` MIT OR Apache-2.0 — landed OUT OF
//! BATCH ORDER (374/375/376 landed first; the number was allocated at
//! claim 2026-11-19, the predecessor lane's lease lapsed unlanded, the
//! takeover landed it late), 80→82.
//!
//! Batch 378 (2026-11-22, Plan 393 / Research 427): the humanfia pair's
//! sec half — `agent-child-unsandboxed-account-authority` (the
//! coganchor fence-construction posture: the spawn-shape predicate
//! {open-input task spec × autonomy grant} vs trusted tooling and
//! interactive shells, the faces scratch-fail-closed +
//! remote-status-standin folded in-notes, the family's third source
//! and first large pure-Rust fence), humanfia/humanize @ `565e1205` +
//! humanfia/qda @ `dc39a02b` both Apache-2.0, 82→83. The batch's
//! `rust_perf` half lands in `rust_perf/corpus/entries_92.rs`, same
//! commit.
//!
//! Batch 518 (2026-12-14, Plan 494): the 12-13d delta-sweep staged
//! pool's sec half — TWO suggest-only rules in `entries_10`
//! (`expm1-polyfill-band-covers-loss-region` [Numerics — the PROVIDER-
//! side polyfill accuracy law: a polyfill for a cancellation-prone
//! primitive covers the band where the naive form actually loses
//! (|x| < 0.5 for expm1, not 1e-5), spelled fold-proof (the Horner x·p
//! form never crosses +1/−1), degree keyed at comptime by mantissa
//! bits (9 f32 / 15 f64), specials kept; compose B366
//! kl-penalty-exp-minus-d-cancellation both directions; shardl/cubecl
//! 46939d0 #2153 MIT] + `unproved-completion-poisons-and-retains`
//! [`DropLeak` — a completion whose drain FAILED poisons the engine and
//! RETAINS the owner, every downstream gate answers the typed
//! unproved error, checkHealthy before each submit; compose B439
//! device-live-resource + B500 failed-gather; ashhart/tensorfold
//! 69c45323 Apache-2.0]); the pool's R10/R11 measurement rows re-routed to
//! `rust_perf` at authoring (no trust boundary — the disclosure rides
//! `entries_166`'s header). Fixtures `b518_sec` 14/14 standalone debug
//! AND -O.
//!
//! Batch 515 (2026-12-14, Plan 491 / Research 515): the mlx-serve
//! v26.12.3 delta T9 staged pool's sec half — FOUR suggest-only rules
//! in `entries_09` (`gumbel-uniform-kept-below-one` [Numerics — a
//! transform divergent at u in {0,1} generates its uniform strictly
//! inside (0,1): the +1/2 shift-and-scale so the endpoint hashes stay
//! finite; sampled AND speculative lanes share the keyed noise, one
//! infinite score poisons both] + `loopback-is-not-an-auth-boundary`
//! [the strict-posture law: `--api-key-strict` removes exactly the
//! loopback exemption and is viable only because every local client
//! carries the launch key — local trust explicit-credential, never
//! network-position; the DEFAULT-OFF posture is the designed shape,
//! never a finding] + `timing-oracle-record-loopback-by-default` [a
//! persistent served artifact whose hit/miss moves latency is a timing
//! oracle: loopback lane + opt-in sharing + meta shape-blindness; the
//! gate is key-BLIND (position + `--recall-shared` only) and the
//! default boot binds 0.0.0.0 — the unkeyed wildcard-bind posture is
//! the hazard class, never the key] + `noop-config-option-refused-by-`
//! `name` [an accepted-but-unread config key is refused by name at
//! bind (or disclosed by name where tolerated), never
//! accepted-and-ignored; adjudicated vs `retired-mode-named-refusal-`
//! `not-deletion` (B412) — declared-modes vs no-reader-options]) +
//! THREE count-neutral faces on their owners (F3 the 144-bit CSPRNG
//! tool-call-id + randomSecure-over-random capability-binding extension
//! → `predictable-rng-for-secret-material`; F4 the auth-before-body
//! positive instance → `request-amplification-guard-before-expensive-`
//! `path`; F5 the releasePromise every-exit-path instance →
//! `failed-gather-disposes-every-acquired-seal`). Positives RECORDED
//! never landed: the keyfile fd-scoped checks (keyfile.zig:1-3 — every
//! check on the OPEN descriptor, no TOCTOU, refuse-never-fall-back);
//! the lazy-view strides silent-LIE (src/mlx/ffi.zig:344-346 — an
//! unevaluated view reports default row-contiguous strides until eval;
//! probe-unknown-tri-state kin); the mamba zero-groups-before-remainder
//! predicate (`mamba2_decode.zig:35` — `groups > 0` before the `%`
//! divides). ANNOTATION (Batch 552, Plan 535 / Research 535 — the
//! validateSharedMemory composition gap, decision content recorded
//! never landed): metal-virtio's `validateSharedMemory` — a component's
//! own `validate()` passes while the COMPOSITION fails later (the PCI
//! BAR lands in the guest MMIO window only under direct boot, silently);
//! the derived constraint must be validated at configuration time with
//! a refusal naming the sizes that work (fleet kin: the riir-grams A5
//! boot-drift law) — closer to the fleet's own boot laws than a corpus
//! rule, so the verdict routed it to this annotation row. The B398 parseIp4 fail-open face supersession (#1335 —
//! nullable parseIp4, localhost→127.0.0.1, boot fail-closed) was
//! ALREADY carried at B508's landing — not re-landed here. Source:
//! ddalcu/mlx-serve @ `00687aaa2703aab2ca285a3a7a0182584ada8dbb`
//! (v26.12.3, MIT; T0 clone .raw/mlx-serve, quotes byte-verified at the
//! pin). Fixtures `b515_sec` 5/5 (4 arms + 1 poison sub-arm)
//! standalone debug AND -O. RENUMBERED `entries_08→entries_09` at the
//! landing: Batch 516 (amo, Plan 492, the subrosa residue) landed
//! mid-task and took `entries_08` for its two rows — the first-allocation
//! law and the push-is-arbiter hold theirs; the sec chains rebase
//! 146→148 (B516) →152 (B515).
//!
//! Batch 516 (2026-12-14, Plan 492 / Research 516 residue): the subrosa
//! residue — the two rows plan 488 T3b deferred (amo's lane, f6cdefc1).
//!
//! Batch 539 (2026-12-15, Plan 536 / Research 536): the `InVeil` `sec`
//! transcription — three suggest-only `InputValidation` rules in the
//! consensus/ledger state-machine family in `entries_12`:
//! `quorum-counts-distinct-senders-not-message-multiplicity` (R1, the
//! LEAD — the published PBFT model counts view-change MESSAGES, not
//! senders; one Byzantine sender fills two slots; the fix projects onto
//! the sender key at EVERY threshold site, the upstream 3-site diff),
//! `authority-transition-adopts-latest-committed-state` (R2 — the same
//! model's second cause: a handover computes `min-s` but never adopts
//! it, so the new primary re-derives next-seq from its stale log and
//! reuses a committed sequence number; adopt the checkpoint, move the
//! replay floor, derive above it), and `effect-write-scoped-to-`
//! `canonical-handling-path` (R3, the R0 T0 GATE PASSED — Tenderbake's
//! `updateEndorsable` locks only in the `E`/`E_` arms while the observer
//! `P_` path receives the same Endorse kind; `get_decision` reads the
//! never-written lock).
//!
//! Source verse-lab/`InVeil` @ `42ff1c9e` Apache-2.0 and
//! arXiv:2612.22330v1 — published-model violations with in-tree
//! counterexamples confirmed by the specification authors; T0 re-clone
//! at the pin, tip unmoved, EVERY quote byte-verified (incl. the R3
//! quote the research had carried project-page-sourced). The T0.4 sweep
//! finds Tenderbake issue 2 (the pQC wrong-anchor + formation-round
//! check — a progress defect) — RECORDED never landed
//! (anti-yield-inflation; stages a future candidate). Fixtures
//! `b539_sec`: 3 laws, standalone debug AND -O.

//! Batch 563 (2026-12-25, Plan 577 / Research 584): the ugoa/monet
//! transcription sec half — TWO suggest-only `InputValidation` rules in
//! `entries_20`, seeding the web-trust serving family on the sec side:
//! `cors-wildcard-credentials-constructor-refusal` (S1 — the BOTH-DIRECTIONS
//! builder assert that makes `*`-origin + credentials unrepresentable at
//! CONSTRUCTION, the enforcement plane beside B329's serve-time gate) and
//! `negotiation-carry-vary-and-weak-304` (S2 — the negotiated-response
//! carry: Vary on every response in the family incl. the 304, the
//! compressed-copy tag weakened on revalidation, Vary: origin on echo).
//! Plus 3 count-neutral faces on their owners same commit (B337 socket-FILE
//! stale heal + TCP unconditional-reuse rider, B329 WS `allowed_origins` +
//! absent-Origin carve, B374 pre-parse `size_hint` instance ×2 — faces on
//! `entries_01` ×2 and `entries_02`; the `rust_perf` half + its faces ride
//! `rust_perf/corpus/entries_209.rs` same landing). Source: ugoa/monet @
//! `0e2dd7d4678cc07591e4df4b06577a2293e5603b` (MIT; clone `.raw/monet`,
//! quotes byte-verified at the pin). Fixtures `b563_sec` (standalone
//! debug AND -O).
//!
//! ## Batch 616 (2026-12-26, Plan 605 / Research 610) — google/vrooom
//!
//! `entries_22`: `received-memfd-seal-checked-before-size` and
//! `memoized-depth-cap-checks-depth-plus-height` (`InputValidation`,
//! suggest-only).
//!
//! ## Batch 623 (2026-12-27, Plan 616 / Research 620) — permalloy
//!
//! `entries_23`: `private-folder-triad-check` (`InputValidation`,
//! suggest-only — uid + 0o022 + ACL-allow-scan admission triad,
//! WRITE-tamper scope). Faces on `entries_09` ×3 + `entries_01` +
//! `entries_11` ride the same batch.
//!
//! ## Batch 613 (2026-12-26, Plan 606 / Research 611) — the alderson batch
//!
//! `entries_21`: `signed-webhook-timestamp-and-body` (`CryptoHygiene`,
//! suggest-only; `proposers::webhook_replay_binding`), the outbound half of
//! the webhook family. Plus the wipe-at-cap arm on
//! `proposers::keyed_state_cap` and 3 count-neutral faces on their owners
//! (`entries_01` ×2, `entries_02`).
//!
use super::SecRule;
use crate::corpus::Corpus;
use crate::domains::sec::SecDomain;

mod entries_01;
mod entries_02;
mod entries_03;
mod entries_04;
mod entries_05;
mod entries_06;
mod entries_07;
mod entries_08;
mod entries_09;
mod entries_10;
mod entries_11;
mod entries_12;
mod entries_13;
mod entries_14;
mod entries_15;
mod entries_16;
mod entries_17;
mod entries_18;
mod entries_19;
mod entries_20;
mod entries_21;
mod entries_22;
mod entries_23;
mod entries_24;
mod entries_25;
mod entries_26;

#[cfg(test)]
mod tests;

/// Build the sec seed corpus (BLAKE3-committed via `Corpus<D>`).
#[must_use]
pub fn build_sec_seed_corpus() -> Corpus<SecDomain> {
    Corpus::new(entries())
}

#[allow(clippy::too_many_lines)] // the corpus IS the data
fn entries() -> Vec<SecRule> {
    let mut entries = entries_01::entries();
    entries.extend(entries_02::entries());
    entries.extend(entries_03::entries());
    entries.extend(entries_04::entries());
    entries.extend(entries_05::entries());
    entries.extend(entries_06::entries());
    entries.extend(entries_07::entries());
    entries.extend(entries_08::entries());
    entries.extend(entries_09::entries());
    entries.extend(entries_10::entries());
    entries.extend(entries_11::entries());
    entries.extend(entries_12::entries());
    entries.extend(entries_13::entries());
    entries.extend(entries_14::entries());
    entries.extend(entries_15::entries());
    entries.extend(entries_16::entries());
    entries.extend(entries_17::entries());
    entries.extend(entries_18::entries());
    entries.extend(entries_19::entries());
    entries.extend(entries_20::entries());
    entries.extend(entries_21::entries());
    entries.extend(entries_22::entries());
    // Batch 623 (Plan 616 / Research 620): the permalloy sec half.
    entries.extend(entries_23::entries());
    // Batch 646 (Plan 652): the mr-boxington pool row — the shared-cache
    // descriptor digest law (digest proves match, never secrecy).
    entries.extend(entries_24::entries());
    // Batch 650 (Plan 669 / Research 664): the lumen pair, the in-process
    // media allowlist and the credential-bearing URL in request errors.
    entries.extend(entries_25::entries());
    // Batch 651 (Plan 670 / Research 665): the konyok rule, internal error
    // text goes to the log and the client gets its number.
    entries.extend(entries_26::entries());
    entries
}
