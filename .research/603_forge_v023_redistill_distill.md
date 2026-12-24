# 603 — Forge v0.2.3 re-distill (the third delta re-grade)

**Status:** DISTILLED — Batch 603 LANDED 2026-12-24 (the 3 rules + 2 faces transcribed into `entries_202` + faces on the sec timing host + entries_99; claim `209ff2169` → landing commit this file's sibling; fixtures b603 8/8 standalone debug AND −O; the plan-598 gates all green)

- **Source:** https://github.com/0xtlt/forge — release v0.2.3, COMMIT pin `1a743bd24ca2e8a974fd0e7007f985ef19d27873` (tag object `bf0fdc058d8c3b0c8232e60ebe070d69131ccc38`; the commit is the checkout target — `git cat-file -t` on the tag object returns `tag`), MIT OR Apache-2.0 (LICENSE-MIT + LICENSE-APACHE verified in-tree).
- **Inspection:** 2026-12-24, full clone `.raw/forge` checked out AT the commit pin; all five cited commits verified `merge-base --is-ancestor` of the pin; every quote re-read there; clone removed at the recording commit.
- **Delta scope:** `e4b785bd..v0.2.3` = 210 commits, 300 files, +132k/−9k lines.
- **Provenance chain (standing source):** 2026-12-06 v0.1.0-era MARGINAL C+ build-lane intel (queue row) → 2026-12-11 v0.2.0 YES B− = Batch 489 / Plan 468 / Research 501 (4 rules + 3 faces) → 2026-12-11 window Batch 491 @ `e4b785bd` (Plan 470, 2 io/caching rules + 3 faces) → this note (the third delta re-grade).

## Verdict

**YES B− corpus (delta thinner) / adoption lane CLOSED-NEGATIVE STANDS / product-coverage continues (build-tool-hygiene family) / procedure NO.**

Gate: session `44dc18e4-62c7-4eeb-8e7e-03cc19c5dbde` round 1 REVISE (pin = commit not tag object; clone must sit at the pin; numbers from committed counters, not a rewound worktree) → round 2 AGREE (conditions folded: R1 decision-content framing, R2 custody+refusals falsifiers, R3 Rust-shaped regime + sound-fallback fold-to-face) → closing acknowledged round 3 (recording executed after the AGREE).

## Delta census

~170 of 210 commits are `perf(opt)/perf(x86-64)/perf(aarch64)/perf(codegen)/perf(simd)` — forge's OWN codegen-backend optimizer (SROA/SLP/LICM/CSE/instcombine/unswitch/rangever, x86-64/aarch64/wasm lowering, NEON dotprod, AVX-512 EVEX, countdown canonicalization, `carry_lanes`). That is Cranelift-family compiler internals — not hand-codeable Rust patterns; the 12-06 verdict's DROPS row ("the opt/AVX-512/demangler/Mach-O internals — compiler-internal, not hand-codeable") governs. The release notes' headline numbers are all generated-code quality: obs-rust full suite **0.844× Cargo/LLVM (15.6% faster runtime)**, 3.94× faster than C, "0 fallbacks, 2,610/2,610 release tests passing", `clamp_i64` 14× vs v0.2.2, lock-or fence 7.9× on Zen 4 — all unmineable codegen claims. ~15 `fix(forge-tool)/feat(forge-tool)` commits carry the mineable delta.

## Ranked candidates

| # | pattern | grade | commit | upstream (P113) |
|---|---|---|---|---|
| 1 | `transient-executable-busy-bounded-spawn-retry` | B− suggestion-only NotBenchable-by-domain | 431da293 #1465 | present (decision content, never a PR) |
| 2 | `windows-command-line-argfile-overflow` | B− suggestion-only NotBenchable-by-domain | 271ef92b #1382 | present (decision content) |
| 3 | `absence-keyed-shadowing-cache-invalidation` | C+/B− suggestion-only NotBenchable-by-domain | 3ac0918a #1464 | present in forge AND ccache (decision content) |
| F1 | build-script probe caching in OUT_DIR → face on B483 cache-hit-verifies / entries_99 | face | ce31a3ef #1462 | present |
| F2 | Windows startup caches + space-path OUT_DIR remap → face on the caching family | face | b30d8c51 #1422 | present |
| DROP | ~170 codegen-internal commits | compiler-internal | — | n/a |

### Candidate 1 — `transient-executable-busy-bounded-spawn-retry` (rust_perf concurrency)

Commit 431da293 #1465: a spawn of a freshly-written binary/shim fails transiently with `ETXTBSY` (`io::ErrorKind::ExecutableFileBusy`) on Linux — a forked child briefly inherits the fd open for writing until `execve` closes `O_CLOEXEC` descriptors, so a concurrent `execve` of the script hits ETXTBSY. Fix: bounded retry on ONLY that error kind — 10 attempts, 1→5 ms doubling sleeps (≤37 ms total), zero overhead on success — routed through one seam (`child::{spawn,output,status}`), every forge-tool subprocess invocation through it. Regime: build/test drivers spawning binaries concurrent with their writers (CI flake elimination). Anti-regimes: retry other errnos (ENOENT/EACCES are persistent), unbounded retry, retry outside the fresh-writer concurrency window. **DECISION CONTENT framing** (gate r2 condition): home-fire weak on this macOS/Windows-heavy fleet; the rule is sound as corpus decision content. DEDUP EVIDENCE: grep `etxtbsy|text file busy|ExecutableFileBusy` over src/ + corpus/ = ZERO hits; the retry-family owners (entries_109 pre-accept-restore, entries_117 parked-timeout/idempotency-pin, entries_118 group-commit, entries_121 three-surface-effects, entries_134 admission-count-once) own queue/commit/pin retry semantics — none owns errno-specific bounded spawn retry; spawn families (entries_05/45/105/149/162) own pools/temp/timeouts. CLEAN.

### Candidate 2 — `windows-command-line-argfile-overflow` (rust_perf io)

Commit 271ef92b #1382: Windows CreateProcess caps the command line at 32K UTF-16 units (os error 206 — our own riir-refine AGENTS.md §Formatting documents `cargo fmt --all` dying exactly this way, Issue 1254; the seal-game-editor windows-build lane carries the same limit). Fix: when the conservative upper-bound UTF-16 length of compiler+args exceeds 30,000 units, pass args through a private-temp `@argfile` (one per line). Two typed REFUSALS skip the wrap: an argument containing newline/`\r` (rustc's `@file` is line-based — splitting corrupts the argument) or starting with `@` (rustc does not recursively expand nested `@file` references). CUSTODY: the argfile outlives the compiler (`PrivateDir` held beside the Command). FIRES AT HOME: the riir-refine os-error-206 lane + the windows-build lane. DEDUP: grep `argfile|E2BIG|os error 206|command-line-too-long` over src/ + corpus/ = only the unrelated B440 xattr errno table (entries_116 — attribute-copy fidelity, a different class). CLEAN. Falsification arm (gate r2 condition) pins custody + both refusals.

### Candidate 3 — `absence-keyed-shadowing-cache-invalidation` (rust_perf caching)

Commit 3ac0918a #1464 ("sound direct mode" for the native C/C++ object cache): a cache keyed on the result of a search-path resolution records every included file's BLAKE3 digest + symlink shape AND every higher-priority candidate path that must STAY ABSENT — a header created later in a higher-priority directory (or a new `__has_include` target) silently changes the resolution, so absence is part of the key. Anything direct mode cannot prove sound falls back to the exact re-run (`-E`). Macro-expanded `__DATE__`/`__TIME__`/`__TIMESTAMP__` detected via `-Wdate-time` bypass caching best-effort; token-pasted `##` `__has_include` disclosed outside the static-scan guarantee. Provenance: ccache direct mode (their own header cites it; ccache's manifest also records nonexistent files) — UPSTREAM PRESENT in both, decision content only. **Rust-shaped regime (gate r2 condition):** any cache keyed on the result of a PRIORITY-ORDERED SEARCH where a new higher-priority entry changes the answer — PATH tool-lookup caches, `rerun-if-*` probe caches, cargo config layering. The falsifier = the SOUND FALLBACK (re-run the exact search) missing ⇒ FOLD TO FACE on the caching family. DEDUP: the caching family (B483 flint cache-hit-verifies, entries_99 cache-restore-adopt, B491 forge gc-evicts/hardlink-share, sccache B324/343) owns verify-on-read/restore/eviction/claim axes — the NEGATIVE-KEY/ABSENCE axis for search-path shadowing is unowned.

## Lane intel (Axis 2)

- **Adoption lane CLOSED-NEGATIVE stands** (sprint!363: A2 store 14.1× PASS = kache's turf; A3 warm dev-loop 0.9944× vs bar 1.3 FAIL). Re-open triggers re-checked 2026-12-24: (1) fleet pins ≥1.100.1 — UNFIRED (9 sampled fleet `rust-toolchain.toml` all `1.99.0`: katgpt-rs, riir-ai, riir-refine, riir-reflex, riir-reflexer, riir-infer, seal-game-editor, seal-remake, riir-train); (2) warm-loop codegen-win — UNFIRED (the v0.2.3 headline is RUNTIME codegen quality — the B489 verdict's own words: "generated-code QUALITY … a different measure than the failed bar").
- #1493 enforces `--no-llvm-fallback` strictly across host proc-macros + external subcommands — divergence-class discipline strengthening; the build-hygiene rung-3 Cranelift-family watch note stands.
- Absolute-numbers caveat: their benchmark medians (M4 Pro / Zen 4, load disclosed) are provenance, never bars; same-box league cells only.

## Coverage (Axis 3)

Build-tool-hygiene family, third delta from the standing source. No new follow-up pool — B489's pool note stands (sccache plan 328 staged / nextest / dist). Candidate 2 has direct home-fire evidence (our own Windows os-error-206 lane).

## Procedure (Axis 4)

NO — the release notes carry no agent procedure.

## Yield estimate

2 own rules + 2-3 faces realistic after ~50% coordinator falsification (candidates 1-2 near-certain; candidate 3 at falsification risk — the regime statement is the bar; fold-to-face on failure).

## Caveats

- The delta is thin relative to the 132k-line diff: 3 small suggestion-only rules + faces from a mostly-compiler-internal release; the headline numbers are unmineable codegen quality.
- Probe-cache (#1462) read at commit-subject + doc-comment level only (the 1,419-line test diff unread — disclosed; re-read at batch T0).
- Maintenance/provenance: single-author cadence, 3 releases in 13 days — recurring delta value; each re-grade is a delta sweep like this one.
- The number allocation happened against committed counters (research 602 → 603, plans 597 → 598) after the working-tree counters were found REWOUND by a stale main-clone index (HEAD moved to origin/develop while the index stayed on an older tree — escalated to the owner by lane 0d; recorded from a detached worktree).

## Queue slot

Plan 598 (forge v0.2.3 delta batch) — 3 candidates + 2 faces + falsification arms; T0 re-clone at the commit pin. NOTHING INVENTED — every quote re-read at the pinned checkout this session; every count/counter a live git read. Session: zed-70455e7d@m3, epoch 1798078607.
