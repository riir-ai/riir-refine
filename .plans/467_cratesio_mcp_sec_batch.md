# Plan 467 — cratesio-mcp sec transcription batch

**Status:** staged — 2-3 rules + 4 faces after ~50% falsification (Research 500 the controlling record; verdict session b1b350e1)

- [ ] T0: re-clone `.raw/cratesio-mcp` at pin `025b7bdf` + tip-move check; byte-re-verify EVERY Research-500 quote at the pin; read the UNREAD residue (`client/osv.rs`, `docs/cache.rs`, `tools/health_check.rs`, `tools/dependency_tree.rs` rendering half + tests, `middleware.rs` L400–1743 ClientThrottle internals, `validate.rs` tests post-L240, `plugin.rs`, `main.rs`, `resources/*`, `tests/`) — re-grade any candidate its body read changes
- [ ] T1: R1 pre-fixture decision — run `egress_url::detect` on the literal-host format-string specimen (`format!("https://crates.io/api/v1/crates/{name}")` → reqwest): settle suppress-vs-double-fire BEFORE writing the fixture (gate condition; a double-fire is a false-positive tax)
- [ ] T2: author entries (sec): R1 `upstream-path-value-validate-encode-before-request` (B — the B342 both-directions adjudication + the type-specific-grammar-validator generalization + the PROBES attack-log list verbatim as provenance) · R3 `middleware-shared-state-constructed-once` (B− — the gateway-type-forces-security-check adjudication + the generalized per-call-reset control family + the parse-only detector) · R2 `cached-response-correlation-id-rebind` ONLY in the generalized identity-field rewrite (strip + re-stamp request id / trace id / nonce / timestamp; else annotation) — each with regime conditions + anti-regimes
- [ ] T3: faces (count-neutral, never merge): IPv6-/64 + ip:port-strip + rightmost-entry → `client-ip-from-untrusted-forwarded-header`; semver-requirement cache-key cardinality → `untrusted-keyed-state-unbounded`; per-client buckets `make_room`/sweep → same owner (⚠ carries eviction as the COUNTER-EXAMPLE — the owner rule is fail-closed refusal, never eviction); typed budget-truncation → rust_perf `partial-batch-keeps-loaded-prefix-reports-succeeded-count` (B447 SPACE-vs-TIME cross-ref note)
- [ ] T4: fixtures `b<N>_sec_fixtures.rs` — standalone-compiled AND executed pre-entry (debug AND -O), four-arm discipline per law; original reproductions, never pasted source
- [ ] T5: gates — sec lib + default lib + latent; clippy −D ×3 postures; retrieval floors both lanes; fmt bare-per-file
- [ ] T6: count pins one-landing (`pins_manifest --write` + AGENTS + README + `.docs/11_domains/sec.md` head + health_views + the corpus narrative chains); freeze/score-bench owed IF clippy_lints delta (expected none — sec-only batch)
- [ ] T7: records — Research 500 → LANDED (append the landing row, cite the batch number + commit); queue-snapshot LANDING row; commit `feat(batch<N>):` + push; teardown `.raw/cratesio-mcp` at the landing commit

## Honest caveats carried into the batch

- R2 is C+ conditional — if the T0 body read does not support the generalized identity-field form, it lands as an ANNOTATION on the nearest kin, never a rule (the reviewer's ruling, recorded).
- R4 is a face on a rust_perf owner — it rides the same batch commit for count-neutrality, never a second owner.
- The MCP-server adoption question is OUT of scope (owner call).
