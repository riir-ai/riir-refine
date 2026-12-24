# Rule candidates — owner perf notes: fast-release dev profile, sha2 asm arm, path-byte sort

**Status:** OPEN — routed to the mining queue (`.distill/001_mining_queue_snapshot.md`, 2026-12-24 row). Not claimed; candidates route through the normal mining lane (fixtures + `pins_manifest` + freeze tables + score-bench per the batch landing protocol — do not hand-edit corpus files in this issue).

Owner ask 2026-12-24: "expect riir-refine should check and fix this if possible for me with suggestion or warning." The tier answer: all three are **suggestion/warning tier** — dist manifest advice cannot compile-verify, and the path-sort swap has an order-observability caveat that must gate any fix.

- [ ] Adjudicate + mine dist rule: `sha2-without-asm-arm-apple-silicon` (manifest advice, suggestion tier)
- [ ] Adjudicate + mine dist rule: `release-incremental-off-suggests-fast-release-local-profile` (manifest advice, suggestion tier, noise-barred)
- [ ] Adjudicate + mine rust_perf rule: `path-ord-sort-by-encoded-bytes` (suggestion tier; NEVER a blind fix where the sorted order is read)
- [ ] Post-mine: `cargo refine --suggest` census over the sha2 consumers listed below; sweep residue per the guard-landing protocol

## The three notes (owner-provided, 2026-12-24)

1. **Fast-release local profile** — Cargo turns `incremental` OFF for release
   profiles, so small edits recompile the whole crate (~28 s). A separate
   `[profile.fast-release]` (`inherits = "release"`, `opt-level = 2`,
   `codegen-units = 256`, `lto = false`, `incremental = true`) rebuilds in
   <5 s; the normal `[profile.release]` stays the shipping profile.
2. **sha2 `asm` on Apple Silicon** — sha2 0.10 uses the ARMv8 SHA extension
   instructions only behind the `asm` feature. A
   `[target.'cfg(all(target_os="macos", target_arch="aarch64"))'.dependencies]`
   row with `features = ["asm"]` measured ~3.4× faster on a big-folder hash
   (3.1 s → 0.9 s), digests identical; server builds unchanged.
3. **Path sorts** — `Path`'s `Ord` compares component-by-component; sorting
   raw bytes first (`as_os_str().as_encoded_bytes()`) and building the
   `BTreeSet` from the nearly-ordered list made a 1M-event read ~15% faster;
   sorts nobody reads were dropped outright. Answers verified unchanged over
   3,000 random recordings.

The numbers are the note's own single-box measurements — **provenance, never
a bar**; grading re-measures or grades decision-content per the house
discipline. T0 verification rows owed before any landing: (a) the `asm`
feature compiles on the stable channel at the pinned toolchain for
`aarch64-apple-darwin`; (b) `OsStr::as_encoded_bytes` is 1.74+ — carry the
MSRV note in-rule.

## Candidate detail

### dist 1 — `sha2-without-asm-arm-apple-silicon`

- Trigger: a `[dependencies]` row `sha2 = "0.10"` (range touching 0.10.x) with
  NO `[target.'cfg(all(target_os = "macos", target_arch = "aarch64"))'.dependencies]`
  arm carrying `features = ["asm"]`.
- Suggestion: add the target-specific row (target tables ADD features to the
  base declaration; on other targets the feature is inert, so the cfg row is
  the safe shape). Decline classes: optional/workspace-inherited rows the
  advice cannot rewrite confidently; INDIRECT consumers (a dep enabling sha2
  itself, e.g. `rsa = { features = ["sha2"] }` — not armable from outside);
  wasm32-only workers (asm inert there — row is harmless but worthless;
  suppress rather than suggest).
- Tier: suggestion (dist is suggest-only by design).

### dist 2 — `release-incremental-off-suggests-fast-release-local-profile`

- Trigger: a manifest with `[profile.release]` and no custom local-work
  profile anywhere (`incremental = true` absent).
- Suggestion: the `[profile.fast-release]` block verbatim, with the warning
  that benches/receipts/shipping stay `--release` (the build-hygiene box-state
  law; cite the skill, never re-own the profile discipline).
- Noise bar: silent when the workspace has no release profile row, or already
  carries ANY custom profile with `incremental = true`. Adjudicator decides
  whether single-crate apps without CI-shaped release profiles warrant the
  line at all.

### rust_perf 1 — `path-ord-sort-by-encoded-bytes`

- Trigger: `sort`/`sort_unstable`/`sort_by(|a, b| a.cmp(b))` over
  `Vec<PathBuf>`/`Vec<Path>` feeding an ordered container (`BTreeSet`,
  `BTreeMap`, binary-search consumers), or any path sort whose output order
  is unobserved.
- Suggestion: sort by `as_os_str().as_encoded_bytes()` first, build the
  ordered container from the nearly-sorted input; drop unread sorts.
- **The order-observability caveat is the decision content:** byte order ≠
  `Path` component order (`.`/`..` components, trailing separators,
  case-sensitivity interplay). The rule must NOT propose the swap where a
  consumer reads the sorted sequence's `Path`-order semantics; in doubt →
  suggestion with the caveat, never a blind fix.

## Workspace census (grep 2026-12-24, direct `sha2` rows only)

- riir-auth `Cargo.toml:201` (unconditional — TOTP/SSHSIG/PKCE surface)
- riir-dapps root (optional ×3 + dev) + `cloudflare/kat-service` (wasm32 dep — asm inert there)
- riir-deployer `crates/riir-deployer/Cargo.toml:62`
- riir-infer root (optional `kv_share_align`) + clef (optional) + laya (optional)
- riir-refine root (optional `update_check` — SHA256SUMS verify, cold path)
- riir-train root (workspace) + riir-train-engine (`workspace = true`)
- seal-game-editor `crates/editor-auth/Cargo.toml:28` (SSHSIG + PKCE S256)
- NOT armable: reframe-serve (sha2 via `rsa`'s features — indirect)

Skill notes landed same-day (katgpt-rs, the canonical skill home):
`optimize-rust` (checklist items 14–15 + Do § Build Config + a Sorted-Indexes
bullet) and `rust-developer` (§2 sha2 asm, §4 path sorts, §6 fast-release
profile). seal-game-editor's `rust-developer` is a symlink to the katgpt-rs
canonical file.

Session: zed@m3, epoch 1798077963.
