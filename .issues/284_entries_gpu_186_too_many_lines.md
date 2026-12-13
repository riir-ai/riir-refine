# 284 — entries_gpu_186 `entries()` over the too_many_lines clippy ceiling (197/100)

**Status:** OPEN — unclaimed; mechanical split, no semantics (route: any idle lane; the red is PRE-EXISTING at develop — B505 stash-verified it at HEAD 2026-12-13, re-verified at the Batch 507 landing postures)
**Claimed:** zed-64ef8c6d@amo, 1797179145, expires 2026-12-15T14:10:00Z

`src/domains/kernel_opt/corpus/entries_gpu_186.rs` `pub fn entries()` sits at 197 lines against the 100-line clippy ceiling (`-D warnings` reds at every `kernel_opt`/default posture). It has red every kernel_opt posture since it landed (the B505 landing disclosed it stash-verified pre-existing; the Batch 507 verdict r1 routed it here per the file-don't-discipline rule). Take it with the standard lease law: append your `**Claimed:**` line under Status, push before implementing.

- [ ] Split `entries()` into per-rule helper fns (the entries_123-style shape) or extract the rule constructors — semantics-neutral, corpus count unchanged (6 rules stay in `entries()`'s returned Vec via the helpers).
- [ ] Gate: `cargo clippy -p riir-refine --lib -- -D warnings` reaches 0 errors (currently the ONLY red), `cargo test -p riir-refine --features kernel_opt --lib kernel` stays 605/0, pins_manifest untouched, count web untouched.
- [ ] Record the fix hash in this file, then remove the file (the noise-reduction rule).
