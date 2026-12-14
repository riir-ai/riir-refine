//! Batch 507 — the 12-13c delta-sweep staged rows (Plan 485). TWO rules
//! from the 12-13c addendum's `kernel_opt` pool: R1 the tensorfold parallel-V
//! bit-exact GDN prefill split (channel-axis decomposition law, CUDA) and
//! R2 the tensorfold HIP VMM page-pool flush-gate + ownership-whole cluster
//! (correctness). The pool's R3 (`kv-loads-shared-across-paired-query-heads`,
//! TF `b7e24f7e`) landed as a COUNT-NEUTRAL RIDER on `entries_gpu_01`'s
//! `gqa-kv-head-sharing-bandwidth-reduction` (face-or-rule DECIDED FACE at
//! authoring: the sharing MECHANISM is owned; the instance adds the
//! prefill-posture admission + the merge-unchanged bit-exactness battery,
//! not a new mechanism); the `rust_perf` pool's FACE-or-thin (vllm `fbf80a6`)
//! rides `entries_135`'s `commit-refusal-fail-fast-recompute` the same way
//! (the release contract is owned; `fbf80a6` is the zero-hit-after-deferred
//! commit exit-path instance + the release-path test matrix). T0 re-clone
//! `.raw/b507-{tensorfold,vllm}` 2026-12-13 at the lead pins (the sweep's
//! `.raw/leads1213c` was torn down at its landing); every quote below
//! byte-verified at its pin via `git show`/`git cat-file` in the clone.
//! Dedup at authoring HEAD (3+ vocabularies, re-verified live: greps
//! `output-channel-split|channel-split-recurrence|vsplit`, `parallel-v`
//! over `kernel_opt`+`rust_perf` = ZERO owners; `tlb` real hits ZERO (the
//! matches are the `MTLBuffer`/`hugetlb` substrings); `stale translation`
//! hits are WESL compiler prose, not device translations; `head pair`
//! hits are the paired-PCIe all-reduce workspace family (`gpu_142`), not
//! attention head pairing; `zero-hit` hits are dedup prose inside other
//! entries' notes). NOTHING INVENTED: ORIGINAL Rust CPU-twin fixtures only
//! (the transcription law) — every rule is NotBenchable-by-platform (no
//! GOAT cells owed, asserted, the Batch-136 taxonomy). Fixture:
//! `fixtures/b507_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── G: the channel-axis decomposition law for delta-rule recurrences ──
        // Source: ashhart/tensorfold @ 3a4422ec (+ 45e4a941 + 556ee3a8 +
        // 5a2d137b), Apache-2.0. The V axis splits free; the coupled state axis
        // does not.
        KernelRule {
            rule_id: "output-channel-split-recurrence-bit-exact".to_string(),
            gpu_concept: r#"MECHANISM (the channel-axis decomposition law for delta-rule recurrences; category G — linear-attention recurrence): a delta-rule recurrence (GDN-class prefill: state s = s·g + k·δ, δ = (v − ⟨k,s⟩)·β per output channel) is COUPLED only along the shared input axis — every output channel row's state evolves from ITS OWN data (its v value, its state rows), so the channel axis decomposes into fully independent subproblems while the coupled state axis (K/state rows) carries the reduction whose fold order is load-bearing. THE LAW: parallelize by splitting the CHANNEL axis (V) — never the coupled state axis — and the parallel form needs NO cross-split reduction and NO order change: bit-exactness by channel independence, not by a tree fold. Each channel's kv reduce (⟨k,s⟩ over the K axis) and readout reduce (⟨s,q⟩) run INSIDE the row with the pinned in-pass order, identical in the split and monolithic forms. THE SPECIMEN (ashhart/tensorfold @ 3a4422ecd18899a74e7dadc1ab56f7e96914ef68 "perf(flashnext/cuda): add opt-in bit-exact parallel-V GDN prefill kernel", Apache-2.0): `fn_gdn_chain_v8` — the kernel file's own header pins the law and its numbers, verbatim (zig/kernels/cuda/flashnext_gdn_vsplit.cu:1): "// fn_gdn_chain_v8: parallel-V bit-exact GDN prefill chain (NV=32, V_SPLITS=8, TPR=2, 35328 B cp.async SMEM, 0 ULP)." and the zig module header (cuda_gdn_vsplit.zig:1): "//! Parallel-V bit-exact GDN prefill chain (fn_gdn_chain_v8, TF_FLASHNEXT_GDN_VSPLIT=1, grid 32x8, TPR=2, 0 ULP)." The geometry: NV=32 value heads × DV=128 channel rows split V_SPLITS=8 ways — grid .y = 8 blocks each owning ROWS_PER_BLK=16 contiguous channel rows; per thread TPR=2 threads share a state row (L=16 float4 lanes each = 64 state elements per thread); the per-thread state slice s[L][4] is loaded from state_in, decayed by g, and updated by k·δ — all reads/writes index (hv, row) slots NO other block touches. THE ONLY REDUCE and ITS PINNED ORDER — a WITHIN-ROW reduce over the K axis (⟨k,s⟩ for the delta, ⟨s,q⟩ for the readout), NEVER a cross-split fold (none exists — the split creates no partials to merge), so the pinned order governs only what each row already did monolithically: the staging's "the TPR tree carries the IN-PASS ordering where a reduce does exist", verbatim (flashnext_gdn_vsplit.cu:18): "// Exact gdn_tpr::tree<2> order: in-thread 16 -> 1 halving, then 1 warp XOR shuffle (mask 1)." — each row's kv and o fold the row's 16 in-thread lanes by halving then one XOR shuffle merging the TWO THREADS that share that row (TPR=2); that within-row order is IDENTICAL whether 16 rows or 128 rows live in the block, which is what makes the split invisible to the bits — the split adds no fold and changes no existing one. THE ADMISSION CHAIN (cuda_batch.zig:266 at the pin), verbatim: "const vsplit = self.lanes.len == 0 and n >= 64 and keep.log == 0 and h.eql(.full) and self.k.gdn_vsplit != null;" — single-rank (no shared lanes), at least 64 rows, log == 0 (no deferred rows), FULL attention heads, and the opt-in module loaded; the fused fast path takes everything else. THE ENV LAW (45e4a94157349df530dac09fea192f4c95c5bd71 "flashnext: refuse blank parallel-V GDN settings at startup"): the flag row gained `.blank_default = false` — a BLANK TF_FLASHNEXT_GDN_VSPLIT value is a startup REFUSAL, never a silent default (the entries_gpu_192 env-law's exact-literal discipline instance; default 0 keeps the incumbent). THE REUSE INSTANCE (556ee3a8693f846afb960725003d1f9d448fa85b "refactor(flashnext/cuda): use common/cp_async.cuh in flashnext_gdn_vsplit.cu"): the kernel's cp.async staging folds onto the shared common/cp_async.cuh helpers (cp16/cp8/cp_commit/cp_wait) — the cpasync family's reuse instance, cited not re-owned. THE HERMETIC HALF (5a2d137b81165c3f1724ac77fb351c07d49392a9 "test(cuda): register parallel-V GDN recurrence gates and controls"): a DEDICATED host test step, verbatim (zig/build/flashnext_glue_host.zig:56): b.step("test-flashnext-gdn-vsplit-host", "Parallel-V bit-exact GDN prefill math and contract, without a GPU") — the launch boundary exercised through a Mock launch recorder (grid/block/shared bytes + the 12 launch args asserted for both in-place and separate destinations, "GDN vsplit actual wrapper records32 threads,35328 bytes, both cuts and in-place/separate destinations") and the cut-seam fixtures ("GDN vsplit fixtures always request two distinct nonzero cuts, including short staging edges" over rows {2,15,16,17,64,65,129,257,1024}); the DEVICE contract doc (docs/cuda-gdn-vsplit-contract.md) adds the real-GPU half: "Each case compares every readout, final state and both snapshots with the frozen two-thread predecessor." with controls that "swap query/key inputs or move the first snapshot by one row; each must fail shapes" — the negative-control discipline riding the same commit. DECISION CONTENT: (a) the decomposition axis is the LAW, not a tuning knob — V splits are free BECAUSE channel independence holds (each row's δ needs only its own v and state rows); (b) the coupled axis split is the named anti-pattern: a K/state-axis split re-associates the ⟨k,s⟩ fold (partial sums merged in a different order) and the bits move — the fixture demonstrates both poles; (c) the in-pass reduce order must be CARRIED into the split form per row (the tree<2> pin), because the split must not change any per-row fold it inherits; (d) the opt-in flag is default-off with an exact-literal refusal on blank (the env law), and the admission chain gates the form to the posture where the geometry holds. CLASS SIGNATURE: a recurrence kernel whose state updates are per-output-channel independent; a parallel form that splits the channel axis across blocks/warps with NO inter-block reduction; per-row reduces keep one pinned order; the host fixtures prove the launch boundary and the cut seams device-free, the device contract proves bit-parity against the frozen predecessor. REGIME: delta-rule / linear-attention prefill chains (GDN, Mamba-class, DeltaNet), any per-output-channel recurrence with a shared input axis; multi-block or multi-warp parallelization of recurrences in general — ask WHICH axis is coupled before splitting. ANTI-REGIME: splitting the coupled state axis without a pinned cross-split fold (the bits move — the Issue-940 reduction-order law's device twin, cite both directions); recurrences where channels genuinely couple (e.g. softmax-normalized gates over the whole head — the decomposition premise fails); speculative reordering of the in-pass reduce to "help" the split (the pin exists precisely so this cannot happen). KINSHIP (greps over src/domains/kernel_opt/corpus/ at authoring HEAD, 3+ vocabularies — 'output-channel-split|channel-split-recurrence|vsplit', 'parallel-v|parallel_v', 'chunkwise.*parallel|parallel.*recurrence', 'delta.rule|state.split', every hit read): `chunkwise-parallel-recurrence` (entries_popcorn.rs) owns the SEQUENCE-axis split — intra/inter-chunk parallelism over TIME; this owns the CHANNEL-axis split over output rows: different decomposition axes of the same recurrence family, compose-cite never merge (a chunkwise form may combine with a channel-split form — orthogonal axes); `state-matrix-row-ownership` (entries_gpu_02) owns the (head, row) DECODE-STEP decomposition — ADJACENT, NOT the same mechanism, three atoms distinct: (i) PHASE — gpu_02 owns the decode STEP (one token, state read-modify-write per head-row); this owns the PREFILL pass (a whole prompt walked step-by-step with the state carried through); (ii) THE DECIDING QUESTION — gpu_02 answers WHO OWNS which state rows (an ownership/broadcast law); this answers WHICH AXIS MAY SPLIT (a decomposition-axial law: the coupled axis is named and forbidden, the free axis is named and required); (iii) THE EXACTNESS CONTRACT — gpu_02's exactness is the one-writer-per-row invariant; this is bit-identity-of-the-whole-chain under a spatial split WITH the coupled-axis anti-pattern demonstrated (a K-split re-associates the fold and moves bits — the fixture proves both poles) plus the within-row tree<2> order pin. Cited both directions; compose on a prefill lane that also decomposes decode; the Issue-940 determinism law owns fold-ORDER pinning for synced reductions — this rule's point is that a channel split needs NO fold across splits at all (the law this rule leans on for the per-row tree<2> pin); `moe-router-row-threshold-bit-identical-tile-routing` (gpu_185) owns row-threshold bit-identical ROUTING (a different bit-exactness-via-partition instance, cited). Grade B (a decomposition-axis law with zero prior owners; the mechanism verified by the source's own contract battery + host tests). NotBenchable-by-platform: the win is a CUDA GDN prefill kernel's parallel form (the corpus validator prices CPU ns/iter + allocs and cannot host the CUDA chain); the bit-exactness and admission chains are CPU-fixture-testable and ARE the fixtures. NO GOAT cells owed, asserted (NotBenchable-by-platform, no GOAT cells). P113: the source's own landed feature (shipped at the pin, contract-tested at the pin) — decision content, never an outbound-PR candidate. Source: ashhart/tensorfold @ 3a4422ec + 45e4a941 + 556ee3a8 + 5a2d137b, Apache-2.0 — zig/kernels/cuda/flashnext_gdn_vsplit.cu (the kernel: geometry consts, the tree<2> pin, load_stage/body/fn_gdn_chain_v8) + zig/src/families/flashnext/cuda_gdn_vsplit.zig (the module header) + zig/src/families/flashnext/cuda_batch_gdn_launch.zig (the vsplit launch wrapper: grid 32x8, 32 threads, 35328 shared bytes) + zig/src/families/flashnext/cuda_batch.zig L266 (the admission predicate) + zig/src/families/flashnext/cuda_batch_kernels.zig (the Forms flag + module load) + zig/src/platform/environment_flashnext_rules.zig (the blank refusal, 45e4a941) + zig/build/flashnext_glue_host.zig:56 (the host test step) + zig/tests/cuda/contract_gdn_vsplit_host.zig (the Mock launch + cut-seam tests) + zig/src/core/contract/gdn_vsplit_records.zig (the launch records: 32 threads / 35328 dynamic) + docs/cuda-gdn-vsplit-contract.md (the device contract + controls). T0 clone .raw/b507-tensorfold 2026-12-13, pins exist, quotes byte-verified via git cat-file at the pins, clone removed at the landing commit. Quotes verbatim at the pins. Batch 507 / Plan 485 (the 12-13c delta-sweep staged rows)."#.to_string(),
            ref_shape: r#"#![allow(dead_code)]
// ref_shape: the coupled-axis split — the WRONG decomposition axis.
// The K/state axis carries the ⟨k,s⟩ fold; splitting it for parallelism
// re-associates that fold (each worker sums a partial over its K slice,
// the partials merge afterward), and the merged sum's bits differ from
// the sequential in-pass fold. A recurrence parallelized this way is NOT
// bit-exact no matter how the merge is tuned — the coupled axis is not
// free to split.
const DK: usize = 32;
const NV: usize = 8;

#[derive(Clone, Copy)]
struct Row {
    k: [f32; DK],
    q: [f32; DK],
    v: f32,
    g: f32,
    beta: f32,
}

/// Sequential in-pass fold over the K axis (the pinned order).
fn kv_sequential(s: &[f32; DK], k: &[f32; DK]) -> f32 {
    let mut kv = 0.0f32;
    for i in 0..DK {
        kv += s[i] * k[i];
    }
    kv
}

/// The coupled-axis (K) split: partials over disjoint K slices, merged
/// pairwise afterward — a DIFFERENT association of the same sum.
fn kv_ksplit_pairwise(s: &[f32; DK], k: &[f32; DK], workers: usize) -> f32 {
    assert!(workers >= 2 && DK % workers == 0);
    let slice = DK / workers;
    let mut partials = [0.0f32; 8];
    for (w, p) in partials.iter_mut().enumerate().take(workers) {
        let mut acc = 0.0f32;
        for i in (w * slice)..((w + 1) * slice) {
            acc += s[i] * k[i];
        }
        *p = acc;
    }
    // pairwise merge (the association the split introduces)
    let live = workers;
    let mut n = live;
    while n > 1 {
        for w in (0..n / 2).rev() {
            partials[w] = partials[w] + partials[n - 1 - w];
        }
        n = (n + 1) / 2;
    }
    partials[0]
}

fn step_all(rows: &[Row]) -> ([f32; NV], [[f32; DK]; NV]) {
    let mut s: [[f32; DK]; NV] = [[1.0; DK]; NV];
    let mut out = [0.0f32; NV];
    for (v, r) in rows.iter().enumerate() {
        let kv = kv_sequential(&s[v], &r.k); // the in-pass order
        let delta = (r.v - kv) * r.beta;
        let mut o = 0.0f32;
        for i in 0..DK {
            s[v][i] = s[v][i] * r.g + r.k[i] * delta;
            o += s[v][i] * r.q[i];
        }
        out[v] = o;
    }
    (out, s)
}

#[test]
fn r1_ref_ksplit_reassociates_the_fold() {
    // the anti-pattern demonstrator, standalone: the adversarial products
    // STRADDLE the split boundary (slice = 16). seq folds
    // ...+1e10+1 -> 1e10, then -1e10, then +1 -> 1; the split's slice-0
    // ENDS at 1e10, slice-1 absorbs the +1 into -1e10, and the merge is
    // 1e10 + (-1e10) = 0. The coupled axis is not free to split.
    let mut s = [0.0f32; DK];
    s[14] = 1.0e10;
    s[15] = 1.0;
    s[16] = -1.0e10;
    s[17] = 1.0;
    let k = [1.0f32; DK];
    let seq = kv_sequential(&s, &k);
    let workers = 2usize;
    let slice = DK / workers; // 16: the boundary falls between the pairs
    let mut partials = [0.0f32; 2];
    for (w, p) in partials.iter_mut().enumerate() {
        let mut acc = 0.0f32;
        for i in (w * slice)..((w + 1) * slice) {
            acc += s[i] * k[i];
        }
        *p = acc;
    }
    let split = partials[0] + partials[1];
    assert_ne!(seq.to_bits(), split.to_bits(), "K-split re-association must move bits on the boundary-straddling magnitudes");
}"#.to_string(),
            opt_pattern: r#"// opt_pattern: the channel-axis (V) split — the RIGHT decomposition.
// Each output channel's state evolves from its own data only, so the
// channels partition into independent groups; every group runs the SAME
// per-row in-pass fold order, no cross-group reduction exists, and the
// split form is bit-identical to the monolithic form (0 ULP).
const DK: usize = 32;
const NV: usize = 8;

#[derive(Clone, Copy)]
struct Row {
    k: [f32; DK],
    q: [f32; DK],
    v: f32,
    g: f32,
    beta: f32,
}

fn kv_sequential(s: &[f32; DK], k: &[f32; DK]) -> f32 {
    let mut kv = 0.0f32;
    for i in 0..DK {
        kv += s[i] * k[i];
    }
    kv
}

/// One worker's pass over ITS channel rows — the same code the
/// monolithic form runs per row, unchanged.
fn step_rows(rows: &[Row], chan_range: std::ops::Range<usize>) -> (Vec<(usize, f32)>, Vec<(usize, [f32; DK])>) {
    let mut s: [[f32; DK]; NV] = [[1.0; DK]; NV];
    let mut outs = Vec::new();
    let mut states = Vec::new();
    for v in chan_range {
        let r = &rows[v];
        let kv = kv_sequential(&s[v], &r.k); // the same in-pass order
        let delta = (r.v - kv) * r.beta;
        let mut o = 0.0f32;
        for i in 0..DK {
            s[v][i] = s[v][i] * r.g + r.k[i] * delta;
            o += s[v][i] * r.q[i];
        }
        outs.push((v, o));
        states.push((v, s[v]));
    }
    (outs, states)
}

fn step_all_split(rows: &[Row], splits: usize) -> ([f32; NV], [[f32; DK]; NV]) {
    assert!(NV % splits == 0);
    let per = NV / splits;
    let mut out = [0.0f32; NV];
    let mut states: [[f32; DK]; NV] = [[0.0; DK]; NV];
    for w in 0..splits {
        // the "blocks" run sequentially here; on the device they are
        // concurrent grid blocks — independence is what makes that legal.
        let (outs, sts) = step_rows(rows, (w * per)..((w + 1) * per));
        for (v, o) in outs {
            out[v] = o;
        }
        for (v, st) in sts {
            states[v] = st;
        }
    }
    (out, states)
}

fn step_all_mono(rows: &[Row]) -> ([f32; NV], [[f32; DK]; NV]) {
    step_all_split(rows, 1)
}

#[test]
fn r1_opt_channel_split_bit_identical() {
    let mut rows = Vec::new();
    for j in 0..NV {
        let mut k = [0.0f32; DK];
        let mut q = [0.0f32; DK];
        for i in 0..DK {
            k[i] = 1.0 + (i as f32) * 0.25 + (j as f32) * 0.125;
            q[i] = 0.5 - (i as f32) * 0.125;
        }
        rows.push(Row { k, q, v: 2.0 + (j as f32) * 0.5, g: 0.999, beta: 0.1 });
    }
    let (out_m, st_m) = step_all_mono(&rows);
    for splits in [2usize, 4, 8] {
        let (out_s, st_s) = step_all_split(&rows, splits);
        for v in 0..NV {
            assert_eq!(out_m[v].to_bits(), out_s[v].to_bits(), "readout v={v} must be bit-identical at {splits} splits");
            for i in 0..DK {
                assert_eq!(st_m[v][i].to_bits(), st_s[v][i].to_bits(), "state v={v} lane={i} bit-drift at {splits} splits");
            }
        }
    }
}

/// The admission chain mirror (cuda_batch.zig:266): single-rank, rows >= 64,
/// log == 0, full attention, and the opt-in flag loaded — with the env law's
/// blank refusal (45e4a941: a blank flag value is a startup refusal, never
/// a silent default).
#[derive(Clone, Copy, PartialEq)]
enum Heads {
    Full,
    Sliding,
}

fn parse_flag(raw: Option<&str>) -> Result<bool, &'static str> {
    match raw {
        None => Ok(false),                          // unset = default 0
        Some("") => Err("blank parallel-V setting refused at startup"),
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(_) => Err("parallel-V flag accepts only 0 or 1"),
    }
}

fn use_vsplit(rows: usize, log: u64, heads: Heads, lanes: usize, flag: Result<bool, &'static str>) -> bool {
    let on = matches!(flag, Ok(true));
    lanes == 0 && rows >= 64 && log == 0 && heads == Heads::Full && on
}

#[test]
fn r1_opt_admission_chain_and_blank_refusal() {
    let on = parse_flag(Some("1"));
    assert!(use_vsplit(64, 0, Heads::Full, 0, on));
    assert!(!use_vsplit(63, 0, Heads::Full, 0, on), "rows below the floor refuse");
    assert!(!use_vsplit(64, 3, Heads::Full, 0, on), "deferred rows (log != 0) refuse");
    assert!(!use_vsplit(64, 0, Heads::Sliding, 0, on), "non-full attention refuses");
    assert!(!use_vsplit(64, 0, Heads::Full, 2, on), "shared lanes (multi-rank) refuse");
    assert!(!use_vsplit(64, 0, Heads::Full, 0, parse_flag(None)), "flag off keeps the incumbent");
    assert!(parse_flag(Some("")).is_err(), "a BLANK value refuses at startup (45e4a941), never a silent default");
}"#.to_string(),
        },
        // ── A: the device-translation flush gate + ownership-whole cluster ──
        // Source: ashhart/tensorfold @ a34917a6 + 729eaf33 + af82774f, Apache-2.0.
        // A stale device translation is a correctness hazard, not a
        // lifetime note.
        KernelRule {
            rule_id: "fail-closed-page-pool-tlb-flush-before-remap".to_string(),
            gpu_concept: r#"MECHANISM (the fail-closed device-translation flush gate + ownership-whole page pool; category A — memory access, the device-mapping lifecycle): a paged device-KV pool maps physical pages into reserved virtual ranges (HIP VMM) and unmaps them when a stream ends. TWO correctness classes hide in that lifecycle, and the source's commit names both. CLASS 1 — THE FLUSH GATE (a stale TRANSLATION is a correctness hazard): on gfx12 amdgpu a VMM unmap may skip the TLB flush (fixed upstream, 566ed98e48be), so the pool flushes by freeing a sacrificial buffer — and the DEFECT was that this flush "allocated a 2 MiB buffer at release time and returned silently when that failed, so a page could map again with an old translation still live" (729eaf33 commit body, verbatim). THE LAW, verbatim (the same body): "after any unmap, or a failed map or clear, no page maps anywhere until a flush succeeds: a stream that would grow first fails with KvFlush instead." The machinery: KINSHIP (greps over src/domains/kernel_opt/corpus/ at authoring HEAD, 3+ vocabularies — 'tlb|translation', 'flush.*remap|remap.*flush', 'stale.*translation', 'page pool|kv_pages|vmm', PLUS the widened sweep 'shootdown|shoot-down' ZERO hits, 'invalidate.*mapping|mapping.*invalidat' hits are claim/selection-epoch invalidation (gpu_12/13/15/182 — gpu_182's 'invalidate-on-free' the closest literature note, cited), 'stale mapping|remap.*stale' hits are the row-remap LAYOUT family (gpu_27 — thread/value remapping, not VMM), 'quarantine' hits are custody-shape kins (gpu_111's copy-source quarantine [pinned-copy custody, charges its bytes], gpu_130's crash quarantine [autotune candidates], gpu_138's cache-isolation bank) — the RETAIN-AND-QUARANTINE class here is a third instance of the quarantine CUSTODY shape (failed device retirement keeps the slot owned, the pool refuses admissions), gpu_111 the nearest kin, cited, every hit read): — the source line, verbatim at 729eaf33: `const room = ((try hip.admission.budget(e.gpa, e.io, e.ctx)).room(hip.usage(false).device) +| credited) -| flush_bytes;` where `-|` is Zig's saturating-subtraction operator (the budget always reserves the aid's bytes, 2 MiB), every unmap sets `pending`, a `settle()` gate runs before ANY map and returns the typed `error.KvFlush` while the flush has not succeeded, and the flush REPORTS whether it happened (the mapper's `flush` returns bool — the device's own flush never reports failure, but the recording/test mapper can, and a pool whose spare allocation fails reports `false` rather than lying). CLASS 2 — OWNERSHIP-WHOLE (a clear failure must not strand a mapping): "A page whose zeroing clear failed after a successful map stayed mapped, and the slot never recorded it: release did not unmap it, while the lease still gave its physical page back to the pool. The mapper now maps and clears in two steps, and the slot unmaps a page whose clear failed before returning the error, so every live mapping is one the slot holds" (729eaf33 body, verbatim). The map→clear split: map (may fail — nothing stays mapped, the caller sets pending), clear (the zeroing a fresh allocation promises: "a stream never reads another's stale rows"); a failed clear unmaps BEFORE the error returns and sets pending, so the invariant "every live mapping is one the slot holds" survives every failure arm. CLASS 3 — RETAIN-UNTIL-CHECKED-RETIREMENT (af82774fc "hip: retain KV ownership until checked retirement and flush complete"): a REAL unmap failure (the device call itself fails) leaves the mapping, its page lease and its address OWNED — verbatim in-rule (kv_pages.zig:93): "/// A failed retirement refuses new admissions until this pool is destroyed." and the test name is the law (kv_pages_fault_test.zig:155): "HIP KV retirement: real unmap failure retains mapping, page lease and address" — the failed slot is quarantined (`quarantined: ?*Slot`, "Failed slot teardown stays owned until final pool cleanup retries it"), and the pool refuses new admissions (`failed`) rather than leaking a page whose whereabouts the device disputed. THE POOL ITSELF (a34917a69 "flashnext(hip): paged device KV on a shared HIP VMM pool (kv_pages)"): one shared pool of physical pages every slot maps from; a stream's reply pages are RESERVED AT BEGIN ("returning LaneMemory to wait under pressure" — the admission promise) so a mid-reply pool exhaustion cannot strand a half-served stream; unmapped translations flush via "a plain free flushes them all" (the sacrificial-buffer free), and the policy resolves `kv_pages={auto,on,off}` — off above one rank and without VMM, auto on when flat KV admits fewer streams than requested. THE HOST PROOF (all three commits carry recording-mapper host tests): 729eaf33's battery — "Host tests on the recording mapper fail a clear after a successful map and fail two flushes, checking that every live mapping belongs to the slot, that nothing maps before a flush succeeds, and that every page returns to the pool" — with the test names as pins: "a page whose clear fails is unmapped before the error and maps again only after a flush" and "after a failed flush no page maps anywhere until a flush succeeds"; af82774f adds the real-fault layer (the HIP fault-test file) for the retirement class. DECISION CONTENT: (a) the flush is a CORRECTNESS gate, not hygiene — the gate is fail-closed (typed KvFlush refusal, memory-unchanged: "KV bytes and the zero-on-map behaviour are unchanged") because a stale translation can serve WRONG BYTES as a fresh page; (b) the flush buffer is pre-allocated at creation and charged to admission, because a flush that allocates at release time fails exactly when memory is short — the moment flushes happen; (c) map and clear are separate steps with opposite failure custody: map failure leaves nothing mapped; clear failure unmaps what the map placed BEFORE the error — the "ownership-whole" invariant is the testable contract ("every live mapping is one the slot holds"); (d) a REAL device-side unmap failure is a THIRD class: retain-and-quarantine, never leak-and-continue, never a retry storm; (e) the pending flag is pool-global, not per-slot — one unflushed unmap gates every slot's next map, because the device's translations are not scoped per slot. CLASS SIGNATURE: a page pool over a VMM (or any map/unmap surface with cached translations); unmap→pending→settle-before-next-map with a typed refusal; map/clear split with unmap-on-clear-failure; a pre-allocated flush aid charged to admission; real-failure quarantine. REGIME: device KV paging, VA-range pools, any map/unmap cache where the backend may serve stale translations after unmap (gpu12-class VMM, driver-bug postures, emulation layers). ANTI-REGIME: treating the flush as best-effort hygiene (the original silent-return defect — "a page could map again with an old translation still live"); per-slot flush scoping (the hazard is device-global); clearing the zero-on-map promise on the error path (the stale-rows hazard the clear exists to kill); retrying a failed retirement in place (the pool refuses new admissions until destroyed instead). KINSHIP (greps over src/domains/kernel_opt/corpus/ at authoring HEAD, 3+ vocabularies — 'tlb|translation', 'flush.*remap|remap.*flush', 'stale.*translation', 'page pool|kv_pages|vmm', PLUS the widened sweep 'shootdown|shoot-down' ZERO hits, 'invalidate.*mapping|mapping.*invalidat' hits are claim/selection-epoch invalidation (gpu_12/13/15/182 — gpu_182's 'invalidate-on-free' the closest literature note, cited), 'stale mapping|remap.*stale' hits are the row-remap LAYOUT family (gpu_27 — thread/value remapping, not VMM), 'quarantine' hits are custody-shape kins (gpu_111's copy-source quarantine [pinned-copy custody, charges its bytes], gpu_130's crash quarantine [autotune candidates], gpu_138's cache-isolation bank) — the RETAIN-AND-QUARANTINE class here is a third instance of the quarantine CUSTODY shape (failed device retirement keeps the slot owned, the pool refuses admissions), gpu_111 the nearest kin, cited, every hit read): TLB real hits ZERO (the `tlb` grep matches are the MTLBuffer/hugetlb substrings; the unkernel exec-TLB revalidation family — entries_113's HOST code-cache revalidation — is the host instruction-cache substrate, a different pole: compose-cite); `stale translation` hits are WESL compiler prose (gpu_157), not device translations; the retention/quiescence family (gpu_63/70/111/118 + the B464/B465 KV-offload rules entries_129/130/131/133) owns the HOST-release-scheduling genus (when it is safe to give physical memory back) — the flush-gate is the DEVICE-TRANSLATION pole (a stale translation serves wrong bytes, a correctness class, not a lifetime class), adjacent-distinct, cited both directions; entries_gpu_105's dirty-range clear family owns clear ELISION (skipping clears that cannot be observed) — this owns clear-FAILURE custody (what happens when the clear you needed fails), compose; `mapped-host-kv-capacity-tier-zero-copy` (gpu_183) is the host-mapped capacity sibling (MemoryAccess, same source family's surroundings); `pinned-tail-vmm-chunk-for-graph-dummies` (gpu_182) is the VMM-chunk sibling (the pinned-tail allocation shape, Dispatch) — adjacent VMM-law family members, cited; the Issue-940 fold-order law is unrelated (no numeric fold here — the determinism axis this rule carries is BYTE-level zero-on-map, not reduction order). Grade B− (a correctness-lifecycle law with a three-class structure; the mechanism verified by the source's own recording-mapper battery). NotBenchable-by-platform: the win is HIP VMM/gfx12-class device behavior (the validator prices CPU ns/iter + allocs); the gate machinery is CPU-fixture-testable (the recording mapper IS the fixture's model) and IS the fixture. NO GOAT cells owed, asserted (NotBenchable-by-platform, no GOAT cells). P113: the source's own landed fix chain (three commits, fault-tested) — decision content, never an outbound-PR candidate. Source: ashhart/tensorfold @ a34917a69 + 729eaf33cf0239b024335601df32f45c096d93ae + af82774fc, Apache-2.0 — zig/src/families/flashnext/hip/kv_pages.zig (the Mapper contract, Shared.pending/spare/settle, Slot mapRuns' map→clear split, resolve()'s kv_pages policy, open()'s room −| flush_bytes) + zig/src/families/flashnext/hip/kv_pages_fault_test.zig:155 (the retirement test) + zig/src/hip/vmm.zig + the three commit bodies (quoted). T0 clone .raw/b507-tensorfold 2026-12-13, pins exist, quotes byte-verified via git cat-file/git show at the pins, clone removed at the landing commit. Quotes verbatim at the pins. Batch 507 / Plan 485 (the 12-13c delta-sweep staged rows)."#.to_string(),
            ref_shape: r#"// ref_shape: the TWO DEFECTS the source fixed, in one CPU model.
// (1) The flush is best-effort: it allocates its aid buffer at release
// time and returns silently on failure — a page can then map again with
// an OLD TRANSLATION still live in the device's TLB. (2) Map+clear are
// one step: a clear failure after a successful map leaves the page
// MAPPED but unrecorded — release never unmaps it while the lease gives
// the physical page back (a leaked live mapping).
use std::collections::HashMap;

const PAGE: usize = 16;

#[derive(Default)]
struct BuggyMapper {
    mapped: HashMap<usize, u32>,
    fail_clear_once: bool,
    fail_alloc_once: bool,
    flushed: usize,
}

impl BuggyMapper {
    fn map(&mut self, at: usize, id: u32) {
        self.mapped.insert(at, id); // step 1 (the only step)
        // the zeroing "clear" is folded in — and it can fail AFTER the
        // map succeeded, leaving `at` mapped with garbage contents:
        if self.fail_clear_once {
            self.fail_clear_once = false;
            // the buggy pool ignores this: the page stays mapped, the
            // slot's ids table never records it.
        }
    }
    fn flush(&mut self) {
        // allocates the aid at release time; silent failure:
        if self.fail_alloc_once {
            self.fail_alloc_once = false;
            return; // the device may still hold old translations
        }
        self.flushed += 1;
    }
}

#[derive(Default)]
struct BuggySlot {
    ids: Vec<u32>, // ids[page] = pool id or u32::MAX
}

#[test]
fn r2_ref_stale_translation_and_leaked_mapping() {
    let mut m = BuggyMapper::default();
    let slot = BuggySlot { ids: vec![u32::MAX; 4] };
    // arm 1: the clear fails after the map — the page stays mapped and
    // unrecorded (the ownership hole).
    m.fail_clear_once = true;
    m.map(0 * PAGE, 7);
    assert!(m.mapped.contains_key(&(0 * PAGE)), "DEFECT: the failed-clear page is still mapped");
    assert_eq!(slot.ids[0], u32::MAX, "DEFECT: the slot never recorded it — release will not unmap it");
    // arm 2: the flush silently fails — nothing marks it, the next map
    // proceeds against possibly-stale translations.
    m.fail_alloc_once = true;
    m.flush();
    assert_eq!(m.flushed, 0, "DEFECT: the flush reported nothing; a page can remap over a live old translation");
}"#.to_string(),
            opt_pattern: r#"// opt_pattern: the fail-closed pool — pending/settle, map/clear split,
// pre-held flush aid, ownership-whole.
use std::collections::HashMap;

const PAGE: usize = 16;
const FLUSH_BYTES: usize = 64; // the "2 MiB" aid, fixture-scaled

struct Mapper {
    mapped: HashMap<usize, u32>,
    fail_clear_once: bool,
    flush_fails: usize,
    flushed: usize,
}

impl Mapper {
    fn map(&mut self, at: usize, id: u32) -> Result<(), &'static str> {
        if self.mapped.contains_key(&at) {
            return Err("MappedTwice");
        }
        self.mapped.insert(at, id); // step 1: the map ALONE
        Ok(())
    }
    /// The zero-on-map promise, its own step: "a stream never reads
    /// another's stale rows."
    fn clear(&mut self, _at: usize) -> Result<(), &'static str> {
        if self.fail_clear_once {
            self.fail_clear_once = false;
            return Err("ClearFailed");
        }
        Ok(())
    }
    fn unmap(&mut self, at: usize) {
        self.mapped.remove(&at);
    }
    fn flush(&mut self, spare_held: bool) -> bool {
        if !spare_held {
            return false; // reports whether it happened — never lies
        }
        self.flushed += 1;
        if self.flush_fails > 0 {
            self.flush_fails -= 1;
            return false;
        }
        true
    }
}

struct Pool {
    m: Mapper,
    /// Pages were unmapped and the device may still hold their
    /// translations: nothing maps until a flush succeeds.
    pending: bool,
    /// The flush aid held from creation (admission left room for it).
    spare_held: bool,
}

enum KvErr {
    KvFlush,
    ClearFailed,
}

impl Pool {
    fn settle(&mut self) -> Result<(), KvErr> {
        if !self.pending {
            return Ok(());
        }
        if !self.m.flush(self.spare_held) {
            return Err(KvErr::KvFlush);
        }
        self.pending = false;
        Ok(())
    }
    /// map + clear in two steps; a failed clear unmaps BEFORE the error,
    /// so every live mapping is one the slot holds.
    fn map_page(&mut self, at: usize, id: u32) -> Result<(), KvErr> {
        self.settle()?; // the flush gate: nothing maps before it succeeds
        if let Err(_e) = self.m.map(at, id) {
            self.pending = true; // a failed map may have left state: gate
            return Err(KvErr::ClearFailed);
        }
        if let Err(_e) = self.m.clear(at) {
            self.m.unmap(at); // ownership-whole: unmap before the error
            self.pending = true;
            return Err(KvErr::ClearFailed);
        }
        Ok(())
    }
    fn release(&mut self, pages: &[usize]) {
        for p in pages {
            self.m.unmap(*p);
        }
        if !pages.is_empty() {
            self.pending = true;
            let _ = self.settle(); // best-effort at release; the GATE is at map
        }
    }
}

/// The admission arithmetic: the pool's page budget leaves room for the
/// flush aid (open(): `room -| flush_bytes`).
fn pool_pages(room_bytes: usize, page: usize) -> usize {
    (room_bytes.saturating_sub(FLUSH_BYTES)) / page
}

#[test]
fn r2_opt_clear_failure_unmaps_and_gates() {
    let mut pool = Pool {
        m: Mapper { mapped: HashMap::new(), fail_clear_once: false, flush_fails: 0, flushed: 0 },
        pending: false,
        spare_held: true,
    };
    assert!(pool.map_page(0, 7).is_ok());
    // arm the clear failure for the NEXT clear only:
    pool.m.fail_clear_once = true;
    // arm 1: the clear fails AFTER the map — unmapped before the error.
    assert!(matches!(pool.map_page(PAGE, 8), Err(KvErr::ClearFailed)));
    assert!(!pool.m.mapped.contains_key(&PAGE), "the failed-clear page is unmapped before the error returns");
    assert!(pool.pending, "the failed clear sets the translation gate");
    // the same address maps again only after a flush succeeds:
    assert!(pool.map_page(PAGE, 8).is_ok(), "the retry settles (flushes) first, then maps");
    assert_eq!(pool.m.flushed, 1, "exactly one settle flush ran before the remap");
}

#[test]
fn r2_opt_failed_flush_refuses_every_map_until_success() {
    let mut pool = Pool {
        m: Mapper { mapped: HashMap::new(), fail_clear_once: false, flush_fails: 3, flushed: 0 },
        pending: false,
        spare_held: true,
    };
    assert!(pool.map_page(0, 1).is_ok(), "the first cycle maps normally");
    pool.release(&[0]); // a REAL unmap sets pending; release's settle FAILS (1 of 3)
    assert!(pool.pending);
    assert!(matches!(pool.map_page(0, 1), Err(KvErr::KvFlush)), "the stream that would grow first fails with KvFlush (failure 2 of 3)");
    assert!(matches!(pool.map_page(2, 2), Err(KvErr::KvFlush)), "the gate is pool-global: NOTHING maps anywhere (failure 3 of 3)");
    assert!(pool.m.mapped.is_empty(), "and nothing did map across both refusals");
    // the fourth settle succeeds:
    assert!(pool.map_page(0, 1).is_ok());
    assert!(!pool.pending);
    assert_eq!(pool.m.flushed, 4, "three failed flushes then the successful settle");
}

#[test]
fn r2_opt_flush_aid_held_from_creation_and_charged() {
    // the aid exists at creation (a flush needs no allocation when
    // memory is short) and admission's room subtraction charges it:
    let room = 4096;
    let pages = pool_pages(room, PAGE);
    assert_eq!(pages, (4096 - FLUSH_BYTES) / PAGE, "admission leaves room for the flush buffer");
    // a pool WITHOUT the spare reports the flush as not-done rather than
    // silently proceeding:
    let mut pool = Pool {
        m: Mapper { mapped: HashMap::new(), fail_clear_once: false, flush_fails: 0, flushed: 0 },
        pending: true,
        spare_held: false,
    };
    assert!(matches!(pool.map_page(0, 3), Err(KvErr::KvFlush)), "no spare: the flush cannot be proven, so the gate stays shut");
    assert!(pool.m.mapped.is_empty());
}"#.to_string(),
        },
    ]
}
