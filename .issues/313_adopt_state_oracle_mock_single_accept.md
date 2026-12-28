# Issue 313 — kat_adopt_state_cli: the oracle mock accepts ONE connection while the adopt flow makes multiple dials — the happy-path test cannot pass
**Status:** Active 28 December 2026 ICT. Reproducing the oracle refusal on develop.
**Claimed:** codex-oracle@m3, 1798461361, expires 2026-12-29T12:30:00Z
**Repos:** riir-refine

`tests/kat_adopt_state_cli.rs::adopt_state_oracle_match_adopts_into_the_net_dir`
fails at develop on BOTH boxes (m3 deterministic 1.2 s; bmo plan-608 guard
attempt 12, 2026-12-28) with the oracle leg refusing every read:

```
the matching ack must adopt. output:
adopt-state devnet → http://127.0.0.1:65444: 2 actionable file(s) …
  adopted 0 file(s); 2 refused (discard-only or wrong net)
  REFUSED kat_burn_ack.json: … the oracle: …127.0.0.1:65444/history…: Connection refused (os error 61)
  REFUSED kat_charge.json: … the oracle: …: Connection refused (os error 61)
```

**Root shape (test-side, but it fences a real question):**
`spawn_history_mock` binds a listener, spawns a thread that accepts
EXACTLY ONCE, answers one request, and drops. The adopt flow makes MORE
than one dial before/while walking the two state files (the run's output
shows both file verdicts' oracle reads refused — some earlier dial
consumed the single accept). Whether that earlier dial is LEGITIMATE
flow (a ledger-id/service probe that joined later) or a regression is
the product-side question this test now fences: the test as written
asserts a one-dial world.

- [ ] Read the adopt flow's dial sequence (`heal()`'s CLI path → the
      oracle consult per file + any bootstrap probe); decide flow-vs-test.
- [ ] If the flow is right: the mock serves N requests (a small accept
      loop with the canned body) and the test re-pins.
- [ ] If a bootstrap dial is wrong: fix the flow; the one-accept mock
      stays as the pin.
- [ ] Both failure sites name the remedy in their refusal text
      (fail-closed adoption is CORRECT behavior — the bug is the test
      world, or the extra dial, not the refusal).

Found while running the plan-608 full-guard verification (bmo attempt 12);
reproduced at develop on m3 (`kat_transport,latent_retrieval,rust_perf,
clippy_lints`), 2026-12-28. The 608 lane does not fix it here — it is
product-plane work (the kat adopt flow), not gate furniture.
