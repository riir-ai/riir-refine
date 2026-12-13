# 285 — B511 pre-existing clippy `-D warnings` red: entries_gpu_197 + lib.rs doc_markdown class

**Status:** OPEN — routed, unclaimed. The residue of record for the maya-inkling third-delta ik2 landing (`328fbbda`, Batch 511, kernel 1216→1220).

## The finding

`cargo clippy -p riir-refine --lib -- -D warnings` fails at develop HEAD with 32 `doc_markdown` warnings in `src/domains/kernel_opt/corpus/entries_gpu_197.rs` + a handful in `src/lib.rs` — all `item in documentation is missing backticks` (the mechanical backtick class: bare identifiers like `iq-superblock-per-warp-subblock-split-cache-line-share`-style rule names, `entries_gpu_*` cites, and `(PDL && arch >= Hopper)`-style prose in the doc headers). First surfaced by the Batch 509 lane's full-lib clippy gate (`a057f58f`, 2026-12-13); verified pre-existing at `328fbbda` (the file is committed, untouched by 509).

## Why filed, not fixed here

The Batch 509 lane owns its touched surfaces only (`entries_161.rs` + `rust_perf/corpus/mod.rs` — both cleaned in the same commit via the rulewright). These 32+ are another lane's landed surface; the B507 precedent (the gpu_186 red routed to `.issues/282`, landed `57cfda92`) is the standing shape: file the route, the fixing lane claims and lands the mechanical fix via `cargo refine fix` (the class is exactly the rulewright's doc-markdown corpus).

## Fix recipe (for the claiming lane)

```bash
cargo refine fix src/domains/kernel_opt/corpus/entries_gpu_197.rs src/lib.rs
# gates: cargo clippy -p riir-refine --lib --all-features 2>&1 | grep -c 'gpu_197' → 0 (or -D full-lib green)
```

## Claim

`**Claimed:**` line + 48 h lease per the fleet law; close = fix landed + this file removed in the same commit.
