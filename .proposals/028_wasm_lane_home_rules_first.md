# Proposal 028 — the wasm lane: pin the measured wasm-size discipline as corpus rules

**Status:** OPEN — pending verdict + owner read (filed 2026-12-23, m3)

- [ ] V0 verdict negotiation on this proposal (`request_verdict`, record session id here)
- [ ] V1 the demand-case census is RE-MEASURED at proposal acceptance (the table below is a 2026-12-23 m3 snapshot; `du -k` over `*/assets/**/**.wasm` + `*/target/wasm32-unknown-unknown/release/*.wasm` + `*/dist/**pkg/*.wasm`)
- [ ] P1 Phase 1 batch (dist/rust_perf home rules): author the four home-measured rules below from THIS workspace's own build lanes — zero external clone needed, `cargo refine`'s internal-mining precedent
- [ ] P2 the dist charter question: build-SCRIPT (`.sh`/justfile) rules need either a dist charter extension or their own detector arm — decide at P1 authoring with a verdict
- [ ] P3 external seeding sources allocated (rustwasm/wasm-shrink, wasm-snip, walrus, twiggy, wasm-bindgen, wasm-tools/wasm-split — all Rust, transcription-law clean; binaryen + wasmshake transcription-grade only)
- [ ] P4 Phase 2 (the `wasm` HealDomain extension per Plan 001): ONLY if P1–P3 rule volume justifies a dedicated detector arm — the `ane` precedent (opened on one owner call 2026-11-14, now 38 rules across 7 sources) is the bar shape, not the requirement
- [ ] P5 GOAT gates per rule class (below)
- [ ] P6 companion game-repo ticket (named here, filed in seal-sprints by the owning lane): seal-remake 67 MB bundle trim (feature-trim audit + the R1 two-regime re-measure at the current bundle)

## TL;DR

The workspace ships fat wasm and the knowledge that would slim it is scattered in build-script comments as measured-but-unpinned decisions. wasmshake (sudo-kw/wasmshake, MIT) proves the vendor-binary half of the size problem publicly; our own lanes already hold the better half — two OPPOSITE measured tradeoffs on the same pass (`-Oz`), a leak gate, and a pinned size gate — none of it corpus-pinned, so every future wasm lane re-derives it. This proposal: (1) land the home-measured rules now (Phase 1, existing domains), (2) open the `wasm` domain only if the seeding volume justifies it (Phase 2, the ane precedent), and (3) name the game-repo trim ticket that is the actual demand case. The earlier wasmshake distill verdict (conversation-only NO for a corpus batch, session `7198b863-d489-4e8b-8654-e5e8f38df1e9`, AGREE r1) is NOT superseded — it scoped wasmshake as a batch source; THIS proposal is the separate act that verdict's own scoping pointed at: the lane question, answered by home-measured rules first, domain second.

## The demand case (measured 2026-12-23, m3 — V1 re-measures)

| artifact | size (KiB) | posture |
|---|---|---|
| seal-remake shipped browser bundle `assets/browser/webgpu/seal_view_wasm_bg.wasm` | **~67 MB** | `wasm-opt --strip-dwarf` ONLY — a MEASURED choice (their script comment: "binaryen's -O/-Oz ladders raise the gzip number, so wasm-opt stays --strip-dwarf only") |
| seal-remake pre-bindgen release `seal_view.wasm` | ~105 MB (lane dir copy 142 MB) | raw cargo release |
| riir-mmorpg-examples `client_wasm_bg.wasm` | ~25 MB | raw bindgen output |
| riir-shader deployed pkg | ~21 MB on the stale release-prev; the size gate pins **12.9 MiB** shipped (was 23.5) | the model citizen: `opt-level z` + `wasm-opt -Oz --converge` + `scripts/size_gate.sh` pinned, fails on regression |
| zed `fleet_web/edge` `main.wasm` | ~20 MB | — |
| riir-dapps `kat-service` worker | ~7 MB | worker-class acceptable |

"The ffmpeg 30 MB → 997 KB" shape (wasmshake's table) is the VENDOR-binary class — 95%+ dead code in a third-party module. Our bundles are the opposite class: one reachable game/engine where the size levers are feature-trim, pass choice, and splitting — and where the two home lanes made OPPOSITE measured calls on the same lever. That contradiction is unpinned decision content.

## The rule classes (first batch — all home-measured, R1 at BOTH poles)

- **R1 `wasm-opt-pass-raw-vs-gzip-two-regime`** — the pass choice is a two-regime decision keyed on WHICH number the lane optimizes: riir-shader measured `-Oz --converge` = −45% raw (23.5 → 12.9 MiB); seal-remake measured the `-Oz` ladder RAISING the gzip number and scoped to `--strip-dwarf` only. Same tool, opposite landed verdicts, both measured, neither pinned anywhere but a script comment. Regime: raw-delivery vs compressed-delivery budget. This is the corpus's favorite shape (two-regime, constant-vs-measured) and it fires at home on every wasm build lane we add.
- **R2 `wasm-unstripped-artifact-leak-gate`** — seal-remake REFUSES an unstripped bundle: `-C strip=debuginfo` does not remove the wasm `name` custom section, a build script can embed the manifest dir past the remap, and `wasm-opt --strip-dwarf` is mandatory with a loud refusal naming the install line — the comment explicitly calls it a leak gate. Sec-adjacent decision content (path/provenance leakage through a binary artifact) with a bounded fix-space (the gate + the refusal).
- **R3 `wasm-size-gate-pinned-regression-fails`** — riir-shader's `size_gate.sh`: a pinned shipped-size ceiling with the dated re-pin history, a failure = lane regression. The generalization of `dist`'s `shipped-binary-missing-size-profile` to a runtime gate; new content = the gate pattern (pin + dated re-pin + fail-on-regression) applied to a shipped artifact class.
- **R4 `wasm-profile-size-posture`** — extends the dist rule with the wasm32 specifics: `opt-level = "z"` + `panic = "abort"` + `codegen-units = 1` + `strip = "debuginfo"` + the bindgen/binaryen pass ladder ORDER (strip before bindgen, opt after — seal-remake's ordering with its reasons).

Phase 2 candidates (external Rust sources, P3): wasm-shrink/wasm-snip (function-body retention classes), twiggy (size-analysis accounting classes), walrus (binary-format passes), wasm-bindgen (output shaping — already in the soroban pool), wasm-tools `wasm-split` (lazy-split admission), binaryen (transcription-grade), wasmshake (transcription-grade ONLY — its verify-shake fail-stop + mutation-verify discipline are process positives; `research/02_rust_walrus_wasmtools_twiggy.md` in that repo names this exact pool).

## Domain question — the honest design

Phase 1 needs NO new domain if `dist`'s charter extends to build-SCRIPT advice (P2 decides) or the rules land as rust_perf decision-content. Phase 2 (`wasm` domain via the Plan 001 `HealDomain` extension) earns its keep only with a distinct detector surface — build-script + Cargo-profile scanning keyed on wasm32 targets — and only when the seeding volume clears the ane-shaped bar. New domains are NOT banned and have six post-launch precedents (`sec`, `docker`, `rustc_errors`, `dist`, `shader_perf`, `ane`) — every one opened through this same proposal path. "No new lane until we die" is false; the honest bar is a named consumer + a seeding source set, both of which now exist.

## GOAT gates (per rule class)

- G1: behavior parity of the produced bundle — `Game::digest()` (seal-tactics) / the e2e smoke lanes prove a pass change did not change the game.
- G2: the size claim carries before/after on a real bundle with `bench_preflight` PROVENANCE and box state; gzip AND raw both recorded (R1's regime IS the measurement).
- G3: feature-off / pass-off byte-identity disclosed (the incumbent posture).
- G4: the gate is a script/test that runs in the owning repo's CI posture, never prose.

## 2026-12-23 empirical cells (the V1 pre-measure, run same day as filing — m3, interactive laptop, ratios not absolutes)

wasmshake 0.10.2 (npm engine, `shake` + fallback `inspect` only — the heavier passes need the native Odin binary) + binaryen wasm-opt, on a copy of the shipped bundle (`assets/browser/webgpu/seal_view_wasm_bg.wasm`, 69,251,201 B, 628 imports / 45 exports, keep-list = the 44 glue-referenced exports extracted from `seal_view_wasm.js`):

| posture | raw B | gzip −9 B | delta vs incumbent |
|---|---|---|---|
| incumbent (`wasm-opt --strip-dwarf` only) | 69,251,201 | 18,682,295 | — |
| wasmshake static shake (44-export keep-list) | 69,250,963 | 18,680,699 | **−238 B (0.0003%) — the static-shake negative** |
| wasm-opt `-Oz --converge` (9m32s wall) | 55,413,830 | 18,320,297 | raw −20%, gzip −1.9% — **R1's two-regime confirmed at the big bundle: the -Oz ladder is raw-only territory** |

Third finding: the npm `inspect` reports **brotli 12,089,531 B** — the served-wire size of the 66 MiB bundle is ~11.5 MiB; the raw 66 MiB is a V8-compile/parse cost, not a transfer cost. Verification: the shaken output validated clean under `wasmtime compile` (exit 0). Unexplored lever (expensive): profile-guided `wasmshake auto` — needs a `--run` harness driving real gameplay to record a V8 profile; today's static evidence (fully-reachable bundle) sets LOW prior. Dispositions: R1 gains its second measured pole at scale; **new anti-regime clause for the lane — profile/static shaking on SELF-AUTHORED wasm measures ~zero (the ffmpeg-class iceberg is a vendor-binary phenomenon)**; the bundle's real levers are Bevy feature-trim + lazy-split (P6 ticket), not post-hoc shaking. A rust-port of wasmshake is NOT recommended on this evidence (0.0003% on the primary consumer); the portable parts worth keeping alive if the lane ever needs them: the keep-list-from-glue extraction (one grep), the fail-stop attest class, the bloat census (native build required).

## Provenance

- wasmshake product page + repo tree @ `dac09a63e2488b656cf53aeb6db553993897c25c` (MIT, 212★, Odin+TS — no Rust source; the earlier NO verdict session `7198b863-d489-4e8b-8654-e5e8f38df1e9` AGREE r1 covers the batch question, not this one).
- Home census: m3 `find + du -k` over `/Users/kat/git` 2026-12-23 (unprimed `target/` dirs included; V1 re-measures at acceptance).
- Home quotes: `seal-remake/scripts/build-wasm.sh` (strip-dwarf-only + leak gate, at the working tree), `riir-shader/scripts/build-wasm.sh` + `size_gate.sh` (the 12.9 MiB pin, at the working tree), `seal-tactics/scripts/build_web.sh` (`wasm-opt -O3` conditional).
