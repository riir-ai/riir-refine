# Research 501 — forge (0xtlt/forge) v0.2.0 re-distill — the delta re-grade over Research's 2026-12-06 build-lane verdict

**Status:** LANDED 2026-12-11 — Batch 489 (Plan 468; rust_perf 597 → 599 + sec 133 → 135 + 3 count-neutral sec faces; see the landing row at the bottom)

## Source state

- **URL:** https://github.com/0xtlt/forge
- **Re-distill pin:** `dd88c427c389355f21372f0a737e8c94f149fd22` (2026-12-11), **v0.2.0 shipped the same day**; MIT OR Apache-2.0 (unchanged).
- **Prior verdict:** 2026-12-06, zed-forge-distill@m3 (queue snapshot §BUILD-LANE INTEL): MARGINAL C+ corpus / build-lane intel HIGH / adoption BLOCKED on the toolchain gate, at pin `ea9b8a3c` (v0.1.0-era).
- **Inspection:** 2026-12-11, shallow clone (depth 50) at `riir-refine/.raw/forge`, removed at the recording commit. The clone covers 2026-12-10..11; the 2026-12-06..10 segment between the prior pin and the visible window was NOT individually enumerated (⭐ verdict-gate condition 2: the batch's T0 re-clones at FULL depth and re-checks each candidate's code at the pin; anything new in the window files as its own row, never a quiet merge into this batch).
- **Verdict gate:** session `2968a6a5-e043-4b29-ae74-34e496310557`, round 1 **AGREE** with three conditions (all folded into Plan 468's task text).

## The re-grade headline

**Verdict: YES B− corpus / adoption lane CLOSED-NEGATIVE STANDS / product-coverage MODERATE (build-tool-hygiene family's second member) / procedure NO.** Upgrade over the prior MARGINAL C+: the v0.2.0 delta carries three new substantive candidates + the persisting power-source row, dedup-clean at live HEAD, and the flint sibling mining (B483, 2026-12-10) proves the codegen-tool class mines well. The adoption lane produces a RECORD update, never a batch.

## The adoption lane — the pilot ran, and it closed negative

The prior verdict's blocker was the toolchain gate (prebuilt backends served only 1.100.1 + nightly; fleet pins 1.99.0/1.98.1). The re-distill found the gate MOVED and the question ANSWERED before availability could matter:

- **sprint!363 (the pre-registered pilot) RAN and CLOSED-NEGATIVE 2026-12-07** (mmorpg-sprints `4e2e545`, close `440de41a`, issue file removed, recorded in mmorpg-sprints at `HISTORY.md` L2383):
  - A2 second-directory **PASS 14.1489×** (bar 2.0) — the store axis, kache's turf.
  - A3 dev-loop **FAIL 0.9944×** median over 5 artifact-verified pairs (bar 1.3) — forge is at PARITY on the warm edit→test-green loop; the ~550 ms single-leaf loop is frontend+test-dominated, codegen barely matters.
  - G1 GREEN → **ADOPT-RUNG NO** per the conjunctive bars.
- **Recorded re-open triggers (unchanged, neither fired):** fleet pins at 1.100.1+, or a forge warm-loop codegen WIN class.
- **v0.2.0 does not reopen:** fleet pins re-grepped 2026-12-11 UNMOVED (1.99.0 ×6 + 1.98.1 ×1). The NEW 1.99.1 prebuilt backend does not match the pins; the 1.99.1-vs-1.99.0 patch-ABI question is **plausible-but-unverified and MOOT** — written here so no later lane reads it as a re-open signal. The v0.2.0 perf claims (AVX-512 EVEX/IFMA/VPCLMULQDQ exposure; "crc32 and ed25519_mul with AVX-512 exposed within 1% of LLVM on Zen 4"; "inflate, nbody and mandelbrot below LLVM's time"; arm64 chacha20_rng_fill + memchr to LLVM speed) are generated-code QUALITY (kernel runtime), not build-wall wins — a different measure than the failed bar.
- What the toolchain move DID fix from the prior verdict: v0.2.0 `install.sh`/README now document per-pin plugin builds generally and ship 1.99.1 — the availability blocker is half-lifted (1.98.1 still unserved). Moot while closed.

## Ranked candidates (all UPSTREAM: PRESENT at the pin — decision content, never a PR)

| # | Candidate | Grade | Domain | Notes |
|---|---|---|---|---|
| 1 | `scheduler-memory-gate-smooth-falloff-above-critical-floor` | **B, NEW** | rust_perf (concurrency/build-scheduling) | #1138 (2026-12-10), `crates/forge-tool/src/scheduler.rs` `refusal()`/`critical_bytes()` (~:846-881): the cliff law — below headroom (15% RAM) admit while committed (reserved + estimates) fits above the critical floor (headroom/3); concurrency falls smoothly with available memory (their measured 14/7/4/2/1 vs the cliff's 14/4/1/1/1; the cliff measured 2.6–2.9× wall regression on an M4 Pro audit) + the forward-progress guarantee (`active_jobs == 0` always admits — a large crate on a small machine can never deadlock) + the claim anti-starvation law (a job that waited 3 s claims its place; small crates cannot keep a large one out). ⭐ verdict-gate condition 3: the fixture prices the ADMISSION DECISION (cliff vs falloff curve at fixed memory levels, the zero-jobs admit, the 3 s claim) — forge's `mem-state.tsv`/flock cross-process plumbing stays OUT of the rule. NotBenchable-by-domain (scheduler wall-fairness — the dial9/136 annotation class). Compose-cite: rust_perf `prefault-admission-keyed-to-ram-headroom` (entries_05) owns single-job sizing admission — THIS owns the multi-job concurrency-falloff axis (re-verified at live HEAD 2026-12-11). |
| 2 | `power-source-build-budget-machine-shared` | **B−, PERSISTING** | rust_perf (caching/measurement-admission) | Pool row (a) carried from the prior verdict; `crates/forge-tool/src/power.rs` at v0.2.0 confirms: build CPU budget follows power source (battery → half P-cores + macOS QoS utility), eco/auto/max modes, machine-shared by every forge build; `-j`/`FORGE_JOBS`/`CARGO_BUILD_JOBS`/`build.jobs` override the jobs leg. The FIRST power-source-axis admission candidate in the corpus (battery greps at live HEAD hit only fixture/test-battery senses + bench_preflight measurement discipline — never an app-side admission key). NotBenchable-by-domain. |
| 3 | `shared-scheduler-state-files-private-heal-existing` | **B− with explicit fold-to-face risk, NEW** | sec (InputValidation, suggest-only) | #1145 (2026-12-11): state/lock files created 0600, dirs 0700 — another account could open a 0644 slot file and flock it, so builds waited for a slot no process of the user held (cross-account flock DoS); an existing permissive scheduler/ of the user's own is HEALED to 0700; `$FORGE_HOME/cache`/`index-cache` parents created private. ⭐ verdict-gate condition 1: HALF-OWNED — the 0600-temp+rename + O_NOFOLLOW write mechanics sit VERBATIM inside B483's flint rule text; the rule scopes to mode-at-creation + heal + the flock-DoS axis ONLY, citing write mechanics to `load-path-per-component-trust-walk` (B483), `sqlite-store-path-nofollow-parent-resolve` (B415), `exclusive-temp-close-before-rename` (B414). **If the surviving axis cannot state the flock-DoS + heal as its own fixture, it FOLDS to a face on B483.** Batch yield counts 2–3 and never assumes 3. |
| 4 | `userns-gid0-identity-map-trust` | **B−, NEW** | sec (InputValidation, suggest-only) | #1149 (2026-12-11): trust gid 0 on Linux ONLY when `/proc/self/gid_map` is the identity map — nested user namespaces otherwise make every uid/gid read as 0 (the container-privilege conflation; "Supersedes #809, #962, #678"). Zero corpus owner (gid_map/userns greps zero at live HEAD). Rust-shaped fixture easy (write a fake gid_map, trust/refuse by its content). |

**Face rows (3, count-neutral, recorded as class evidence):**
- forge S3 missing-key probe reporting `ok` on HTTP 2xx (#1016) — **positive instance of sec `probe-unknown-tri-state` (B422)**: the probe's health IS the negative arm (a synthetic missing key must 404); 2xx means the probe key EXISTS so HEAD cannot discriminate hit/miss — warn + exit 1. Fires at a real build tool's cache probe.
- forge store verify-on-read + BLAKE3 single-pass copy+verify (`store.rs:24`, `:1133` `copy_and_verify`) — **second instance of B483 `cache-hit-verifies-payload-quarantine-never-read`**.
- forge backend-plugin trust check — **second instance of B483 `load-path-per-component-trust-walk`**.

**DROP rows:** the opt/AVX-512/adc-sbc/mask-eq-fold/chacha20/memchr commits — compiler-INTERNAL codegen work, not hand-codeable decision content for our corpora; demangler/Mach-O/CodeView fixes — forge-internal; SPDX LicenseRef + unused-deps raw-string scan — audit-tool-internal, thin; iconst-truncation rejection — codegen-internal; HostRecord v2 stamp — adjacent to owned wire-versioning families (face at best, thin).

## Dedup evidence (live greps 2026-12-11 at develop `4c54de2f6`, 3+ vocabularies)

- `battery|power_source` — zero owner (all hits: fixture/test-battery senses; bench_preflight measurement discipline).
- memory cliff/smooth falloff — zero owner (`cliff` hits are numerics-only: sigmoid/softmax collapse family).
- `headroom` — compose-cite `prefault-admission-keyed-to-ram-headroom` (entries_05, rust_perf; single-job sizing) — distinct axis, cited never merged.
- `flock` — only `caller-exclusive-lock-asserted-never-taken` (entries_96; custody assertion — different axis, cited).
- `gid_map|userns` — zero.
- `0600|O_NOFOLLOW|temp.*rename` — OWNED by B483 (flint), B415, B414 (compose, never re-own).
- `probe-unknown-tri-state` (B422, entries_03:204) — the S3 probe is its positive instance.
- Live counts at HEAD (`.benchmarks/pins_manifest.json`): rust_perf 597 (168 benchable / 429 notbenchable), sec 133, kernel_opt 1191, ane 32.

## Closest cousins (the 3 that bind)

1. sec `load-path-per-component-trust-walk` (B483, `Ataraxy-Labs/flint @ e68e3673`) — the SAME tool class landed two days before this re-distill; owns the load-trust walk + 0600-temp+rename + O_NOFOLLOW axes; forge composes as the family's second codegen-tool member.
2. sec `cache-hit-verifies-payload-quarantine-never-read` (B483) — owns verify-on-hit; forge's store is its second instance.
3. rust_perf `prefault-admission-keyed-to-ram-headroom` (entries_05) + `caller-exclusive-lock-asserted-never-taken` (entries_96) — the sizing and custody neighbors of the scheduler candidates.

## Lane-intel line (the recording half)

The build-lane verdict's adoption question is CLOSED-NEGATIVE by executed pilot (sprint!363). The lane value of this re-distill is the record update: the toolchain gate half-lifted (1.99.1 prebuilt; 1.98.1 unserved), the pins unmoved, the re-open triggers unchanged and un-fired, and the build-hygiene rung-3b row + mmorpg-sprints issue-363 closure stand as-is. The mmorpg-sprints `002` Arm B was already updated at the pilot close (2026-12-07) — no further lane file needed.

## Product-coverage axis

MODERATE — the build-tool security-hygiene family just seeded via flint (B483, 2026-12-10); forge is the second member. Follow-up pool (accumulation clause): sccache (partially mined, plan 328 staged), cargo itself, nextest, dist, cargo-chef. A batch touching this family folds pool reads into the same window.

## Procedure axis

NO — forge is a tool source; build-hygiene already carries the rung-3b row from the prior verdict; no agent-executable procedure to author or amend.

## Yield estimate

2–3 rules after ~50% coordinator falsification (candidates 1 + 4 the load-bearing pair per the gate; candidate 2 carried; candidate 3 folds to a face if its fixture cannot stand alone). 3 face rows + the adoption-record update ride regardless.

## Honest caveats

1. Candidate 3's fold risk is real (half-owned by B483) — carried in the grade, never hidden.
2. The pin-window gap: 2026-12-06..10 not individually read (shallow clone) — the batch's T0 re-clones full-depth per condition 2.
3. Candidate 1's fix-space is the decision shape, not forge's file protocol — the fixture prices `refusal()` + the claim law only.
4. The 1.99.1-vs-1.99.0 ABI note is unverified-and-moot — recorded so no lane reads it as a re-open signal.
5. Shallow-clone provenance: every quote in this note read at `dd88c427` (the visible window); pre-window commits re-verified at batch T0.

## Queue slot

Plan 468 STAGED (`.plans/468_forge_v020_corpus_batch.md`, claim-before-corpus-edit); nominal batch number re-derives at landing HEAD from the score_history tail. Teardown: `.raw/forge` removed at the recording commit (re-clone at T0 per the standing law).

NOTHING INVENTED — every quote read at the clone at the pin; every corpus/issue claim a live grep or git read this session.

Session: zed@m3 (owner-directed re-distill), verdict gate `2968a6a5-e043-4b29-ae74-34e496310557` round 1 AGREE, epoch 1797072000.

## Landing row (Batch 489, 2026-12-11, claude-code-b489@amo)

LANDED as Batch 489 — ALL FOUR candidates survived as rules (yield 4 of the estimated 2–3; nothing folded or dropped) + the 3 faces:

- **T0 (gate condition 2):** full-depth re-clone of `https://github.com/0xtlt/forge` (1713 commits) — tip `dd88c427c389355f21372f0a737e8c94f149fd22` == this note's pin EXACT (zero pin-vs-tip drift); license dual MIT OR Apache-2.0 (LICENSE-MIT + LICENSE-APACHE, unchanged). The prior pin `ea9b8a3c` → tip window is 496 commits; the 2026-12-06..10 segment was read at T0 (non-codegen subjects scanned; the codegen/opt/ISA/IR/wasm/demangler commits are the DROP class above). Every candidate's code PRESENT at the pin.
- **T0b:** every quote re-verified at the pin. Corrections to this note's dated quotes: candidate 4's "every uid/gid read as 0" is imprecise — the source's law is that gid 0 inside a non-identity namespace is the group the map takes from the PARENT (`0 1000 1` / nested `0 0 1` / keep-id `1001 0 1`), and that the map must be read FIRST (trust.rs :140-141) — the rule carries the source's wording; the store face's `copy_and_verify` sits at `store.rs:1135` (doc :1133-1134), not `:1133`.
- **R1** `scheduler-memory-gate-smooth-falloff-above-critical-floor` → rust_perf entries_149 (concurrency, B, NotBenchable-by-domain). Gate condition 3 honored (admission decision only; the mem-state.tsv/mem.lock/marker plumbing OUT). The fixture's independent model reproduces the source's measured tiers exactly (falloff [14,7,4,2,1] vs cliff [14,4,1,1,1]). Compose cites: entries_05 (sizing), entries_119 `memory-headroom-cgroup-honest-not-host-counter` (the available-memory READING — found at T1, not in this note's cousin list; #1138's macOS reclaimable-page fix recorded as its second-instance note inside R1, never re-owned), entries_96 (custody).
- **R2** `power-source-build-budget-machine-shared` → rust_perf entries_149 (category **concurrency**, not this note's "caching/measurement-admission" — the decision is a job-count budget; disclosed). Compose: entries_21 `thermal-hysteresis-band-pacing-chunk-placement` (the temperature-keyed sibling energy axis), entries_119 (the cpuset-honest parallelism reading). Window rows #351 (Windows battery + P-cores) and #593 (headless containers take every core) are this table's own history — carried in-rule, not separate rows.
- **R3** `shared-scheduler-state-files-private-heal-existing` → sec entries_04 (InputValidation suggest-only). **Gate condition 1 adjudicated: the fold did NOT fire** — the fixture carries all three arms standalone (mode-at-creation; a REAL flock where a read-only fd — all 0644 grants a stranger — takes the exclusive lock and the owner's try-lock reports WouldBlock; the heal of the own 0755 dir with the home untouched + the foreign-uid decision + the planted-link non-follow). Write mechanics cited to B483/B415/B414 (the B414 face on rust_perf entries_56 `exclusive-mkdir-temp-resource-reservation`), never re-owned. T1 found a fourth cousin this note did not name: `secret-file-create-without-0600` owns the 0600 shape on the CONFIDENTIALITY axis (credential vocabulary) — R3 is the AVAILABILITY axis for files holding no secret (cited both directions); `unix-socket-owner-only-three-layer` (B487) cited as the local-IPC sibling.
- **R4** `userns-gid0-identity-map-trust` → sec entries_04 (InputValidation suggest-only); refines the trusted-group predicate B483's load-trust-walk fixed code passes (`|gid| gid == 0`). The in-window precursor #720 (2026-12-09, "trust private groups and user-namespace parents on Linux") is the same law's first half — carried in-rule.
- **Faces (count-neutral):** `probe-unknown-tri-state` (entries_03) ← the S3 missing-key 2xx probe (#1016, front.rs :5668-5673); B483 `cache-hit-verifies-payload-quarantine-never-read` ← forge store verify-on-read + single-pass copy+verify; B483 `load-path-per-component-trust-walk` ← the backend-plugin trust check (front.rs `resolve_trusted` :1748, `FORGE_ALLOW_UNTRUSTED_BACKEND`).
- **Fixtures:** `b489_perf` 8/8 + `b489_sec` 8/8, standalone `rustc --edition 2021 --test` at debug AND -O, zero warnings, original syntheses.
- **Window POOL rows (gate condition 2 — found in the 2026-12-06..10 window, filed as OWN rows, NOT mined in this batch, unclaimed):** (w1) #732 `80f02ac7` single-flight compilation dedup (concurrency — dedup of identical in-flight units across concurrent builds; dedup grep owed against the single-flight/coalescing family before staging); (w2) #783 `08b530a0` concurrent hardlink-restore ctime/mtime race (io — restore races between concurrent builds sharing a store); (w3) #657 `9f63cb54` evict final links before libraries in size-bounded store GC (caching — eviction order by rebuild cost); (w4) #138 `f762cf4a` a cut-off index download must not replace the cache (io/integrity — the partial-download-replaces-good-cache shape; likely a face on an existing atomic-replace owner); (w5) #365 `a81aa8e2` shared-runner benchmark jitter via CPU time + Cachegrind Ir + statistical gating (measurement-honesty — likely a face on the existing measurement-honesty family). Routing: the riir-refine mining queue (this snapshot) — a future forge/build-tool pool batch reads them at its own T0.
- **Gates:** see the Batch 489 commit body (lib postures, clippy, retrieval floors both lanes, fmt, pins_manifest).

NOTHING INVENTED — every quote re-read at `dd88c427` this session. Session: claude-code-b489@amo, epoch 1797004585.

## Batch 491 addendum (2026-12-11T21:5xZ, zed-6f55f5d1@m3) — the window POOL rows' disposition

All five rows mined in Batch 491 (Plan 470, claim `df8f04edd` pre-T0). **RULE-grade (2):** (w2) → rust_perf entries_150 `hardlink-share-claim-serialized-and-ctime-tolerant` (io — zero corpus owners on the ctime-tolerance axis; entries_83's exclusive-carrier gate adjudicated compose-never-merge: the restore-ladder STRATEGY vs THIS the claim SERIALIZATION + the VERIFICATION); (w3) → entries_150 `gc-evicts-reconstructable-first-by-reconstruction-availability` (caching — `reconstruct|rebuild.?cost` zero owners; entries_140 value-density + entries_133 two-class adjudicated compose, the key differs). **FACE-grade (3, count-neutral on their owners, matching this note's own priors):** (w1) → entries_83-R2 (the singleflight owner; the cross-process flock + typed terminal outcome + stopped-leader grace + acquire-before-slot axes); (w4) → entries_70-B345 (the download-verify owner; the no-digest structural completeness + per-transfer exit attribution); (w5) → entries_79 (both rules; the CPU-time/Ir/statistical-gate remedy layers). **Drift disclosure:** the tip moved past this note's pin `dd88c427` → `e4b785bd` (25+ commits, ~10.5k insertions) between Batch 489's T0 and this batch's T0 — every row's code re-read AT the new pin (w1 scheduler.rs untouched; w2/w3 store.rs delta = private_size doc + cfg only; w4 deps.rs grew +1300 lines elsewhere, the law intact in place at :1609/:1695/:1747; w5 bench.py untouched). The pool is DISCHARGED — no open window rows remain from the 12-06..10 read.
