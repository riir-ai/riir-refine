# Issue 316: `charitable_gate.sh` bar 3 is red on `develop`
**Status:** IN PROGRESS. Filed 2026-12-31 while closing riir-dapps issue 181; not caused by it (the gate fails the same way at `d039f0d3^` and at `d039f0d3`).

**Claimed:** katgpt-rs-d2-7c6b@amo, 1798688359, expires 2027-01-02T02:39:19Z

The charitable build (`latent_retrieval,rust_perf,clippy_lints,points,net-mainnet`) fails two rows:

- **Hard-zero strings present:** `X-Kat-Signer-Pubkey` (riir-kat `SIGNER_PUBKEY_HEADER`, sent on every mining-plane POST since riir-kat `7440c0f`) and `mining_consent.json`.
- **R2 pin missing:** `RIIR_REFINE_KAT_CRANK_TOKEN` is no longer in the binary.

- [ ] Decide per string: compile it out of the `points` posture, or move it to the disclosed class with a reason. The header rides the points posture's own `POST /sync`, so it may be legitimate wire.
- [ ] Drop or re-adjudicate the `KAT_CRANK_TOKEN` pin.
- [ ] `./scripts/charitable_gate.sh` exits 0. It guards the shipped binary, so do this before the next release.
