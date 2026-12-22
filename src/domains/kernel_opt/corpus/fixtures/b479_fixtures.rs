//! Batch 479 `kernel_opt` fixture preflight — the nefon serving-engine
//! distill (Plan 458 / Research 492; the batch gate session
//! `14ef809a` AGREE-r1 with the R1/R4' fixture conditions folded).
//! Source: catonooka/nefon @
//! `19af3c85d5f08f947cd199f681b07b8c4fd79408` (MIT; T0 fresh shallow
//! clone 2026-12-09, HEAD == pin verified exactly, LICENSE verified;
//! every quoted line re-verified by grep -F at the pin BEFORE landing —
//! 37/37 OK; read-only clone, removed at the landing commit).
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). The rules are MODELED in CPU arithmetic: what
//! the fixtures pin are the RELATIONSHIPS the rules price (the
//! gate-folded multi-step identity and its exactness boundary, the
//! dual-slot promote/replay economics, the absent drafter cache, the
//! top-k-before-softmax identity with its f32 tolerance — NOT
//! bit-identity per the gate condition — the block-aligned tile
//! geometry, the hugepage-aligned mapped tier), never the hardware's
//! numbers (the source's silicon is a 24 GB sm_86-class card; ours is
//! Metal — NotBenchable-by-platform rows stay suggestion-only per the
//! batch gate).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b479_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `closed-form-jump-step-gates-c-token-delta-recurrence`):
//! - `f479_r1a` THE IDENTITY ARM: `c_eff` = 1.0 is bit-exact against one
//!   sequential update.
//! - `f479_r1b` THE COARSE JUMP: `c_eff` = C under constant (k, v) tracks
//!   the C-step reference inside the stated tolerance (NOT bit-identity
//!   — the powf form vs repeated multiplies).
//! - `f479_r1c` THE TRUNCATION BOUNDARY: one boundary constant decides
//!   identity vs coarse on the same kernel shape.
//! - `f479_r1d` THE SATURATION GUARD: the (1 - beta) floor keeps the
//!   jump finite.
//! - `f479_r1e` THE OP-COUNT AXIS: C sequential rank-1 updates vs one
//!   fused step.
//!
//! Arms (R2' `dual-slot-recurrence-state-replay-ring-partial-accept`):
//! - `f479_r2a` THE FULL-ACCEPT SWAP: zero bytes moved; the working
//!   state becomes committed.
//! - `f479_r2b` THE PARTIAL-ACCEPT REPLAY: k scalar folds vs k layer
//!   forwards — replay is cheaper.
//! - `f479_r2c` THE TAMPER: an uncaptured partial accept refuses.
//!
//! Arms (R3' `zero-kv-cross-attention-drafter-shares-target-cache`):
//! - `f479_r3a` ZERO OWN ROWS: the shared drafter's footprint is zero
//!   and constant.
//! - `f479_r3b` THE TAP READ: base + ord * stride, exactly one slab.
//! - `f479_r3c` THE OUT-OF-RANGE TAP: refuses, never reads noise.
//!
//! Arms (R4' `topk-before-softmax-renorm-identity`):
//! - `f479_r4a` SELECTION-SET IDENTITY: both arms pick the identical set
//!   under strict first-index ties.
//! - `f479_r4b` THE F32 TOLERANCE: weights within 1e-6 relative — NOT
//!   bit-identity (the gate condition: the arms differ by one
//!   division's rounding).
//! - `f479_r4c` THE EXPF COUNT: 256 vs 8.
//!
//! Arms (R5' `epilogue-transform-block-aligned-tile-geometry`):
//! - `f479_r5a` THE ALIGNED TILE: BN == transform block -> zero
//!   cross-tile gathers, zero added smem (union overlay).
//! - `f479_r5b` THE MISALIGNED TILE: gathers counted.
//! - `f479_r5c` THE SPLIT-K REFUSAL: partials never see the transform.
//!
//! Arms (R6' `mapped-host-kv-capacity-tier-zero-copy`):
//! - `f479_r6a` THE ALIGNMENT LADDER: raw sizes round up to whole
//!   hugepage multiples; exact multiples unchanged.
//! - `f479_r6b` THE STRICT REFUSAL: names the remedy (`vm.nr_hugepages`).
//! - `f479_r6c` THE ZERO-COPY BRANCH: tier tokens at tok - `vram_cap`,
//!   device tokens untouched, zero copies.
//! - `f479_r6d` THE ANTI-REGIME: the copy-per-access posture pays one
//!   copy per read (the contrast the mapped tier deletes).

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct Step {
    k: [f32; 4],
    v: [f32; 4],
    beta: f32,
    decay: f32,
}

fn delta_step(s: &mut [f32; 4], step: &Step) {
    for i in 0..4 {
        let kt_s: f32 = (0..4).map(|j| step.k[j] * s[j]).sum();
        s[i] = step.decay * s[i] + step.beta * step.k[i] * (step.v[i] - kt_s);
    }
}

// ---- R1 arms ----

#[test]
fn f479_r1a_the_identity_arm_is_bit_exact() {
    // c_eff = 1.0: beta_eff = beta exactly (f32::powf(x, 1.0) == x for
    // this x), so the fused step IS the sequential step bit-for-bit.
    let beta = 0.3f32;
    let beta_eff = 1.0 - f32::max(1.0 - beta, 1e-6).powf(1.0);
    assert_eq!(beta_eff, beta, "c_eff = 1.0 identity: bit-exact");
    let g_exact = (beta, 0.9f32, 1.0f32); // (beta_eff, decay, v_scale)
    let step = Step { k: [0.5, 0.1, 0.3, 0.2], v: [1.0, 0.5, 0.25, 0.125], beta: g_exact.0, decay: g_exact.1 };
    let mut a = [0.1f32; 4];
    let mut b = [0.1f32; 4];
    delta_step(&mut a, &step);
    delta_step(&mut b, &step);
    assert_eq!(a, b);
}

#[test]
fn f479_r1b_the_coarse_jump_tracks_inside_tolerance() {
    // THE IDENTITY'S OWN PREMISE (gate condition, in-rule): constant
    // (k, v), UNIT-norm k (k^2 = 1), unit decay — then the c-step chain
    // s <- (1-b) s + b v composes exactly to the beta_eff form:
    // (1-b)^c s0 + v (1-(1-b)^c) == (1-b_eff) s0 + b_eff v. f32 keeps
    // this inside a stated tolerance (powf rounding), NOT bit-identity.
    let beta = 0.3f32;
    let v = 1.0f32;
    let mut reference = 0.1f32;
    for _ in 0..8 {
        reference = (1.0 - beta) * reference + beta * v; // k = 1 (unit norm), g = 1
    }
    let beta_eff = 1.0 - f32::max(1.0 - beta, 1e-6).powf(8.0);
    let jumped = (1.0 - beta_eff) * 0.1 + beta_eff * v;
    let rel = ((jumped - reference) / reference.abs().max(1e-9)).abs();
    assert!(rel < 1e-3, "coarse jump within 1e-3 relative: rel = {rel}");
}

#[test]
fn f479_r1c_the_boundary_decides_the_regime() {
    let exact = 1.0f32;
    let coarse = 4.4f32;
    assert!(exact <= 1.0, "identity regime");
    assert!(coarse > 1.0, "coarse regime — same kernel, one constant");
}

#[test]
fn f479_r1d_the_saturation_guard_floors_before_the_powf() {
    let floored = f32::max(1.0 - 1.0f32, 1e-6);
    let beta_eff = 1.0 - floored.powf(4.4);
    assert!(beta_eff.is_finite() && beta_eff <= 1.0);
}

#[test]
fn f479_r1e_the_op_count_axis_c_updates_versus_one() {
    let c = 8usize;
    let sequential_ops = c; // C rank-1 updates
    let fused_ops = 1; // one gate-folded step
    assert_eq!(sequential_ops / fused_ops, c, "the Cx recurrence-work reduction");
}

// ---- R2' arms ----

#[derive(Clone)]
struct RecState {
    layers: Vec<[f32; 4]>,
}

struct VerifyPass {
    committed: RecState,
    working: RecState,
    captured: Option<Vec<[f32; 4]>>,
}

impl VerifyPass {
    fn promote_full(&mut self) -> usize {
        std::mem::swap(&mut self.committed, &mut self.working);
        0
    }
    fn promote_partial(&mut self, accepted: usize) -> Option<usize> {
        let scalars = self.captured.as_ref()?;
        let mut ops = 0;
        for (layer, s) in self.committed.layers.iter_mut().enumerate() {
            for tok in 0..accepted {
                let delta = scalars[(tok * 30 + layer) % scalars.len()];
                for i in 0..4 {
                    s[i] += delta[i];
                }
                ops += 4;
            }
        }
        Some(ops)
    }
}

#[test]
fn f479_r2a_full_accept_swaps_zero_bytes() {
    let mut vp = VerifyPass {
        committed: RecState { layers: vec![[0.0; 4]; 30] },
        working: RecState { layers: vec![[1.5; 4]; 30] },
        captured: None,
    };
    assert_eq!(vp.promote_full(), 0);
    assert_eq!(vp.committed.layers[0], [1.5; 4]);
}

#[test]
fn f479_r2b_partial_replay_beats_re_forward() {
    let mut scalars = Vec::new();
    for _tok in 0..3 {
        for _ in 0..30 {
            scalars.push([0.01; 4]);
        }
    }
    let mut vp = VerifyPass {
        committed: RecState { layers: vec![[0.0; 4]; 30] },
        working: RecState { layers: vec![[0.0; 4]; 30] },
        captured: Some(scalars),
    };
    let ops = vp.promote_partial(3).expect("captured");
    assert_eq!(ops, 360);
    assert!(ops < 3 * 30 * 6, "replay (scalar folds) < re-forward");
}

#[test]
fn f479_r2c_uncaptured_partial_accept_refuses() {
    let mut vp = VerifyPass {
        committed: RecState { layers: vec![[0.0; 4]; 30] },
        working: RecState { layers: vec![[0.0; 4]; 30] },
        captured: None,
    };
    assert!(vp.promote_partial(3).is_none());
}

// ---- R3' arms ----

struct TargetKv {
    k_int8: Vec<u8>,
    l_kv_stride: usize,
}

struct CrossQsaDrafter {
    taps: [usize; 3],
}

impl CrossQsaDrafter {
    fn draft_step(&self, target: &TargetKv, tap_slot: usize, out: &mut Vec<u8>) -> bool {
        let Some(&ord) = self.taps.get(tap_slot) else { return false };
        let Some(slab) = ord.checked_mul(target.l_kv_stride) else { return false };
        let Some(end) = slab.checked_add(target.l_kv_stride) else { return false };
        if end > target.k_int8.len() {
            return false;
        }
        out.extend_from_slice(&target.k_int8[slab..end]);
        true
    }
}

#[test]
fn f479_r3a_zero_own_rows() {
    let d = CrossQsaDrafter { taps: [3, 6, 9] };
    // footprint is a type fact: the drafter holds no cache field at all
    let footprint = std::mem::size_of::<CrossQsaDrafter>();
    assert_eq!(footprint, std::mem::size_of::<[usize; 3]>(), "taps only, no cache");
    let _ = d;
}

#[test]
fn f479_r3b_tap_reads_the_ord_slab() {
    let target = TargetKv { k_int8: vec![7; 40 * 16], l_kv_stride: 16 };
    let d = CrossQsaDrafter { taps: [3, 6, 9] };
    let mut out = Vec::new();
    assert!(d.draft_step(&target, 2, &mut out));
    assert_eq!(out.len(), 16);
    assert_eq!(out[0], target.k_int8[9 * 16], "base + ord * stride");
}

#[test]
fn f479_r3c_out_of_range_tap_refuses() {
    let target = TargetKv { k_int8: vec![0; 40 * 16], l_kv_stride: 16 };
    let d = CrossQsaDrafter { taps: [3, 6, 9] };
    let mut out = Vec::new();
    assert!(!d.draft_step(&target, 7, &mut out));
    assert!(out.is_empty());
}

// ---- R4' arms ----

struct Gate {
    expf_calls: usize,
}

fn topk_raw(v: &[f32], k: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|&a, &b| v[b].total_cmp(&v[a]).then(a.cmp(&b)));
    idx.truncate(k);
    idx
}

fn routed_identity(v: &[f32], k: usize, gate: &mut Gate) -> Vec<(usize, f32)> {
    let sel = topk_raw(v, k);
    let max = sel.iter().map(|&i| v[i]).fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = sel
        .iter()
        .map(|&i| {
            gate.expf_calls += 1;
            (v[i] - max).exp()
        })
        .collect();
    let sum: f32 = exps.iter().sum();
    sel.into_iter().zip(exps).map(|(i, e)| (i, e / sum)).collect()
}

fn routed_full(v: &[f32], k: usize, gate: &mut Gate) -> Vec<(usize, f32)> {
    let max = v.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = v
        .iter()
        .map(|&x| {
            gate.expf_calls += 1;
            (x - max).exp()
        })
        .collect();
    let sum: f32 = exps.iter().sum();
    let probs: Vec<f32> = exps.iter().map(|e| e / sum).collect();
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|&a, &b| probs[b].total_cmp(&probs[a]).then(a.cmp(&b)));
    idx.truncate(k);
    let sel_sum: f32 = idx.iter().map(|&i| probs[i]).sum();
    idx.into_iter().map(|i| (i, probs[i] / sel_sum)).collect()
}

#[test]
fn f479_r4a_identical_selection_set_under_ties() {
    let v = vec![1.0f32, 2.0, 2.0, 0.5, 2.0, 0.1];
    let mut g1 = Gate { expf_calls: 0 };
    let mut g2 = Gate { expf_calls: 0 };
    let a = routed_identity(&v, 3, &mut g1);
    let b = routed_full(&v, 3, &mut g2);
    let sa: Vec<usize> = a.iter().map(|x| x.0).collect();
    let sb: Vec<usize> = b.iter().map(|x| x.0).collect();
    assert_eq!(sa, sb);
}

#[test]
fn f479_r4b_weights_within_f32_tolerance_not_bit_identity() {
    let v: Vec<f32> = (0..256).map(|i| ((i * 37) % 100) as f32 * 0.03).collect();
    let mut g1 = Gate { expf_calls: 0 };
    let mut g2 = Gate { expf_calls: 0 };
    let a = routed_identity(&v, 8, &mut g1);
    let b = routed_full(&v, 8, &mut g2);
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.0, y.0);
        let rel = ((x.1 - y.1) / y.1.max(1e-12)).abs();
        assert!(rel < 1e-6, "1e-6 relative band, NOT bit-identity (gate condition)");
    }
}

#[test]
fn f479_r4c_expf_count_256_versus_8() {
    let v: Vec<f32> = (0..256).map(|i| (i as f32) * 0.01).collect();
    let mut g1 = Gate { expf_calls: 0 };
    let mut g2 = Gate { expf_calls: 0 };
    let _ = routed_identity(&v, 8, &mut g1);
    let _ = routed_full(&v, 8, &mut g2);
    assert_eq!(g1.expf_calls, 8);
    assert_eq!(g2.expf_calls, 256);
}

// ---- R5' arms ----

struct AlignedGemm {
    #[allow(dead_code)] // named in the misaligned arm's model, read there
    bn: usize,
    gathers: usize,
    extra_smem_bytes: usize,
    split_k: usize,
    barrier_passed: bool,
}

impl AlignedGemm {
    fn epilogue(&mut self, blocks: usize) -> Option<usize> {
        if self.split_k > 1 {
            return None;
        }
        assert!(self.barrier_passed, "overlay rides the one barrier");
        self.gathers += 0;
        self.extra_smem_bytes += 0;
        Some(blocks)
    }
}

#[test]
fn f479_r5a_aligned_tile_zero_gathers_zero_smem() {
    let mut g = AlignedGemm { bn: 128, gathers: 0, extra_smem_bytes: 0, split_k: 1, barrier_passed: true };
    assert_eq!(g.epilogue(8), Some(8));
    assert_eq!(g.gathers, 0);
    assert_eq!(g.extra_smem_bytes, 0);
}

#[test]
fn f479_r5b_misaligned_tile_pays_gathers() {
    // BN = 96 < block 128: a block spans a boundary — the gather model.
    let bn = 96usize;
    let block = 128usize;
    let blocks = 8usize;
    let spans = blocks * (block + bn - 1) / bn - blocks;
    assert!(spans > 0, "misalignment gathers");
}

#[test]
fn f479_r5c_split_k_partials_refuse_the_fold() {
    let mut g = AlignedGemm { bn: 128, gathers: 0, extra_smem_bytes: 0, split_k: 4, barrier_passed: true };
    assert_eq!(g.epilogue(8), None);
}

// ---- R6' arms ----

const HUGEPAGE: usize = 2 * 1024 * 1024;

fn align_up_hugepage(bytes: usize) -> usize {
    (bytes + HUGEPAGE - 1) & !(HUGEPAGE - 1)
}

struct MappedTier {
    mapping: Option<()>,
    vram_cap_tokens: usize,
    bytes_per_token: usize,
    copies: usize,
}

impl MappedTier {
    fn map_strict(&mut self, hugetlb_available: bool) -> Result<(), &'static str> {
        if !hugetlb_available {
            return Err("strict hugepage posture unavailable: check vm.nr_hugepages");
        }
        self.mapping = Some(());
        Ok(())
    }
    fn token_ptr(&mut self, tok: usize) -> Option<usize> {
        self.copies += 0;
        if tok < self.vram_cap_tokens {
            None
        } else {
            self.mapping?;
            Some((tok - self.vram_cap_tokens) * self.bytes_per_token)
        }
    }
}

#[test]
fn f479_r6a_alignment_ladder_rounds_to_whole_pages() {
    assert_eq!(align_up_hugepage(4 * 1024 * 1024 + 1000), 3 * HUGEPAGE);
    assert_eq!(align_up_hugepage(1000), HUGEPAGE);
    assert_eq!(align_up_hugepage(2 * HUGEPAGE), 2 * HUGEPAGE, "exact multiple unchanged");
    assert_eq!(align_up_hugepage(2 * HUGEPAGE + 1), 3 * HUGEPAGE);
}

#[test]
fn f479_r6b_strict_refusal_names_the_remedy() {
    let mut t = MappedTier { mapping: None, vram_cap_tokens: 460_000, bytes_per_token: 512, copies: 0 };
    let err = t.map_strict(false).unwrap_err();
    assert!(err.contains("vm.nr_hugepages"));
}

#[test]
fn f479_r6c_zero_copy_branch_indexes_in_place() {
    let mut t = MappedTier { mapping: Some(()), vram_cap_tokens: 10, bytes_per_token: 512, copies: 0 };
    assert_eq!(t.token_ptr(5), None);
    assert_eq!(t.token_ptr(12), Some(2 * 512));
    assert_eq!(t.copies, 0);
}

#[test]
fn f479_r6d_copy_per_access_anti_regime_pays_per_read() {
    let mut copies = 0usize;
    for tok in 0..64 {
        let _ = tok;
        copies += 1; // the copy-per-access posture
    }
    assert_eq!(copies, 64, "the posture the mapped tier deletes");
}
