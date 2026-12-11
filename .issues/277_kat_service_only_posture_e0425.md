# Issue 277 — kat_service-only posture fails to compile: 8 E0425 (`learn_root`/`dialed_ledger_hex`)

**Status:** OPEN — the `kat_service`-without-`kat_transport` combination (bin required-features satisfied) fails to compile the `cargo-refine` bin at `origin/develop`.

**Claimed:** zed-1e2bd02d@amo, 1796996240, expires 2026-12-13T13:45:00+00:00

- [ ] T1: reproduce the break at `cargo check --features kat_service,latent_retrieval,rust_perf,clippy_lints --bin cargo-refine` — 8 E0425 (4× `learn_root`, 4× `dialed_ledger_hex`) at heal.rs 4530/4532 (`run_kat_stake`), 4716/4718 (`run_kat_unstake`), 4781/4783 (`run_kat_vote`), 6973/6975 (`run_kat_wetrun`).
- [ ] T2: root-cause fix — the four `kat_service`-only fns carry legitimate no-transport degraded postures (`stake --info` local read; `vote` queues the SIGNED intent; `unstake`/`wetrun` refuse via `build_stamp::refuse` / the acct-hex requirement), and the account compose already falls back to the legacy local id when the dialed read returns `None`. Fix = no-transport twin helpers with EXACT degraded semantics (`learn_root` no-op — v1 writes nothing; `dialed_ledger_hex` → `None` — identical to the transient-read-failure path), NOT call-site cfg piecemeal and NOT narrowing the commands.
- [ ] T3: gate — 0 errors at the broken posture; the `kat_transport` posture still compiles (the real versions keep their cfg; the twins are `all(kat_service, not(kat_transport))`); clippy clean on the touched file; rustfmt.
- [ ] T4: land on `develop` (`fix:` prefix) + fold this issue per the noise rule (ref the commit hash in the record).

Found by the zed-fd1e531e housekeeping sweep 2026-12-11; verified PRE-EXISTING at pristine `origin/develop` commits in an isolated worktree — NOT introduced by the i276 identity-gate lane (which shares heal.rs). The two helpers live `#[cfg(feature = "kat_transport")]` (`kat_service` does NOT imply `kat_transport` — only the reverse), while `stake`/`unstake`/`vote`/`wetrun` are `#[cfg(feature = "kat_service")]`.
