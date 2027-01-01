# Plan 671 — rustc-brr macOS pilot: build, patch, measure the dev loop

**Status:** OPEN — owner directive 2027-01-01 ("untested on macOS means we should test it and patch if need to see the result"). Follow-through of the rustc-brr distill verdict (session `27557fdc`, NO corpus / build-hygiene lane intel, queue row riir-refine `c265a150b`, build-hygiene rung-3c note katgpt-rs `0d3e7b498`) — this pilot supersedes that verdict's platform-gate refusal with a measurement; the corpus verdict itself stands.

**Claimed:** zed@m3, 1798788000, expires 2027-01-03T18:00Z

Boundary note (owner correction, same day): the pilot was misfiled one hour at seal-sprints `.issues/676` (commit `148ecbc7`, reverted `b521cbed`) — it is fleet build-tooling, not seal work; its home is the distill program's own repo (this plan). Canonical fleet-sprint home on boxes carrying mmorpg-sprints would be the forge-precedent shape (`.issues/363_forge_codegen_backend_dev_loop_rung_pilot.md` lineage).

License facts (re-verified live 2027-01-01): rustc-brr IS MIT (pin `269823b4e88cb1e26860574392698353fa1a9cdb`, Mark Ruvald Pedersen) — recorded correctly at the verdict. The "unlicensed" word was **Headstart** (the fork base, PowderworksCode/headstart), from upstream's own README "had no license of its own **when this was written**" — re-checked today: the Headstart tree still carries **no LICENSE file** (README, scripts/, patches/, docs/ only). Posture: **MEASUREMENT-ONLY** — build + run on our rigs, no redistribution, no adoption talk unless Headstart ships a license or an upstreaming path lands. The owner directive overrides the verdict's "not worth the pilot today" posture; recorded here so the record stays honest.

## Facts at the pin (read this session)

- `build.sh` needs Headstart at EXACTLY `02ec0bf314ca9628844f6dbfdd6cc8a9e7ea1fe7` (hard check, exits otherwise).
- Needs cargo+rustc ≥ 1.98 in PATH; jq + rsync only for WORK mode.
- Builds stage1 with `--set 'rust.codegen-backends=["llvm","cranelift"]'` — the Cranelift backend must build on aarch64-apple-darwin (unknown → phase 0 answers).
- WORK mode = `optimized.sh` + `train.sh` (PGO profile builds; both exist in the candidate dir) — required for fair numbers (their dev rustc is ~2× slower than PGO'd nightly, their own docs).
- `brr` needs mold in PATH — **use time only**, enters via `RUSTFLAGS="-Clink-arg=-fuse-ld=mold"` in the `brr` script (one-line patch surface).
- Huge pages: jemalloc-worded requests via `huge_pages.rs` in the rustc.patch + `huge_pages()` in wrapper.rs ("rustc stops using them when the kernel has no free ones left" — may degrade gracefully on darwin; verify).
- rustc.patch has ZERO darwin/macho mentions → their unwind patch targets ELF x86_64/aarch64 only ("all but ELF on x86_64 and aarch64" cannot unwind) → **expect panics to abort under Cranelift on darwin** (their own README).
- Known limits (their README): `brr clippy` broken (gates use a separate stock-clippy target dir); wasm32 std missing (`can't find crate for std`); peak memory higher; debugger lines-only.

## Tasks

- [ ] **Phase 0 — feasibility build on amo** (m5 Ultra, macOS, GitHub-capable; job `01a2d054-…`, re-queued with this plan's id in the title): clone Headstart @ `02ec0bf3`, run its `scripts/setup.sh`, clone rustc-brr @ `269823b4`, run `build.sh` **no-WORK** (test build). Portability patches applied LOGGED, never silent: `sha256sum`→`shasum -a 256`, `JOBS` pinned (avoids BSD nproc). Outcome A: `BUILD_EXIT=0` + `out/rustc/bin/rustc -V` prints → phase 1. Outcome B: failure → the log IS the patch surface — grow the phase 1 list from it, patch, retry.
- [ ] **Phase 1 — macOS patch list** (expected, from source reads; each entry confirmed-or-refuted by phase 0's log): (a) `brr` script: drop `-fuse-ld=mold` on darwin → default ld64 or lld; linker penalty recorded honestly in every number; (b) huge-page requests no-op or degrade on darwin — verify from the log, patch if they fail compile; (c) `-Zmemory-pool` huge-page handoff — same; (d) remaining BSD nits in build.sh/brr (`realpath -m`, `nproc`, jq/rsync presence); (e) Cranelift-on-darwin unwind: record the panics-abort limit; semantics legs run `BRR_BACKEND=llvm`.
- [ ] **Phase 2 — WORK build (PGO, hours — night window) + measured cells.** PRE-REGISTERED BARS, written before any data (build-hygiene §5.2; the forge-pilot bar lineage): target = **seal-std** (leaf crates, fast deterministic suite) for edit cells + **ripgrep (pinned tag)** for full-build cells; interleaved A→B pairs; per-arm isolated `CARGO_TARGET_DIR`; binary-sha-changed verification on every timed row; `bench_preflight.sh` provenance line beside every number; both arms at `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, NO mold, NO `--jobs-frontend` (the verdict's own finding: 8 frontend threads cost the edit loop).
  - B1 full build: brr ≥ 1.3× vs plain cargo AND ≥ 1.2× vs tuned-cargo (line-tables-only) — else NEGATIVE
  - B2 edit→test-green (warm): ≥ 1.3× vs same-toolchain cargo — else NEGATIVE
  - B3 `cargo check` after edit: ≥ 1.5× — else NEGATIVE
  - B4 `BRR_BACKEND=llvm` arm: same bars; programs run at normal speed (their claim — verify with the seal-std suite runtime)
  - B5 correctness: seal-std suite green on the brr build; panics-abort-on-darwin recorded if the Cranelift arm hits it
  - Any bar pass + B5 → build-hygiene rung-3c note amended with measured numbers; all-fail → the note records the measured negative (forge 0.9944× precedent)
- [ ] **Phase 3 — record + teardown:** numbers into this plan + the build-hygiene note; rig `/tmp/brrp0*` removed; `.raw/rustc-brr` removed; queue snapshot line updated if the disposition changes.

## Non-goals

No CGCLIFT darwin-unwind implementation (upstream-scale job); no adoption work while Headstart is unlicensed; no wasm32 expectations (their std is host-only).
