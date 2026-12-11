# 276 — `cargo refine login` (and every account-signing CLI path) refuses a non-riir.ai service host — dapps never share an identity

**Status:** OPEN — filed 2026-12-11 (katgpt-rs-b9@m3) from seal-sprints sprint!462 T3 (owner call). Unclaimed — routed to the riir-refine lane.
**Claimed:** zed-fd1e531e@amo, 1796993423, expires 2026-12-13T12:50:00+00:00

## Why (owner, 2026-12-11)

"`cargo refine login` has nothing to do with the sealmax domain and must not leak — same chain, but dapps don't leak
into each other; logging in across dapps right now is a BUG." Measured: `RIIR_REFINE_KAT_SERVICE_URL=https://mainnet.sealmax.online`
let the refine CLI register a passkey on sealmax's ledger for the shared riir-auth key; the seal editor (same key at the
time) then hit `403 passkey_required … run cargo refine login`. seal-sprints 462 moves the seal surfaces to their own
key home (`<config>/seal/account/`); this issue closes the refine side.

## Tasks

- [ ] T1 the login + every account-signing path (login, claim, bind, factor sessions, wallet) refuse a service host
      outside the riir.ai family (`mainnet.riir.ai`, `riir.ai`, the documented dev/localnet hosts) before any network
      call — the `net-mainnet` pin's posture made the default for these paths; a loud dev escape (env/flag) for
      localnet tests only.
- [ ] T2 the refusal names the reason ("this CLI signs in to riir.ai only — instances such as sealmax have their own
      sign-in") and the escape.
- [ ] T3 the owner admin ops (`refine admin call`, e.g. the sealmax `/tuna/genesis` reservoir mint in riir-dapps
      DEPLOY.md §5) stay allowed against instance hosts — owner-key, not account login. Pin both with tests.
- [ ] T4 docs: the `RIIR_REFINE_KAT_SERVICE_URL` rows say riir.ai family only.

## Refs

seal-sprints sprint!462 · sprint!453 (the live login findings) · riir-dapps `.docs/11_kat_service/DEPLOY.md` §4/§5
