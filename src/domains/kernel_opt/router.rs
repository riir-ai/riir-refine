//! Kernel expert router — latent-MoE expert selection via `pick_domain`.
//!
//! Wraps [`katgpt_core::variable_rank_domain_expert::pick_domain`] (Plan 558,
//! Research 453) for the kernel optimization domain. The activity vector is
//! the kernel signature; the domain directions are per-category centroids.
//!
//! ## Plan 003 — corpus wiring (2026-08-14)
//!
//! The router is now wired to the 411-rule corpus via the 15 categories
//! ([`KernelCategory`]). One expert per category (15 experts), each owning
//! its category's `rule_ids` via [`KERNEL_CATEGORIES`] in [`super::corpus`].
//! A future heal pipeline can route a kernel signature → expert index →
//! category → that category's `rule_ids`, consulting category-relevant rules
//! first without scanning all 364.
//!
//! The centroids are **hand-crafted** (not mined via `CommittedFieldBlend`
//! as Proposal 012 originally specified). Mining requires `(signature,
//! observed_speedup)` tuples per rule, which the pseudocode corpus doesn't
//! carry. The hand-crafted centroids encode the kernel-shape signature that
//! triggers each category (M/N/K ratios + dtype/hw signals).
//!
//! ## Plan 004 — 8-dim activity vector (2026-08-14)
//!
//! Plan 003 shipped 5-dim shape-only activity vectors + documented that
//! categories C (fusion) and O (IR strength reduction) were unreachable — a
//! rank-deficiency of the 5-dim encoding. Plan 004 extends to **8 dims** by
//! adding 3 operation-class one-hot axes (`is_attention`, `is_fusion`,
//! `is_ir_transform`). C gets a unique `is_fusion=1.0` signal; O gets a
//! unique `is_ir_transform=1.0` signal; F/G/I get `is_attention=1.0`.
//! **Result: 15/15 categories reachable** (was 13/15).
//!
//! ## Domain classification
//!
//! - **Activity vector** = raw physical (kernel signature: M, N, K, dtype
//!   enum, hw enum, + 3 operation-class one-hot flags). Deterministic +
//!   replayable. See [`build_activity`] for the consumer-facing constructor.
//! - **Domain directions** = latent (hand-crafted centroids, projected to a
//!   scalar expert index via dot-product + argmax). NOT synced — only the
//!   resulting expert index crosses the sync boundary.
//! - **Expert index** = raw categorical (usize, 1 word). Synced.

use katgpt_core::variable_rank_domain_expert::pick_domain;

use super::KernelCategory;
use crate::domains::kernel_opt::corpus::KERNEL_CATEGORIES;

/// Number of kernel optimization experts — one per corpus category (A–O).
///
/// Plan 003 (2026-08-14) raised this from 4 (placeholder) to 15 (one per
/// [`KernelCategory`]). Each expert owns its category's `rule_ids` via
/// [`KERNEL_CATEGORIES`].
pub const NUM_KERNEL_EXPERTS: usize = 15;

/// Activity vector dimension. The kernel signature:
/// `[M, N, K, dtype, hw, is_attention, is_fusion, is_ir_transform]`
/// (normalized to `[0.0, 1.0]` per axis).
///
/// - Axes 0-4 (shape): M, N, K, dtype, hw — cover the common GEMM / matvec /
///   pointwise shapes.
/// - Axes 5-7 (operation class): `is_attention`, `is_fusion`, `is_ir_transform`
///   — one-hot flags set by the consumer based on the kernel's operation type.
///   These resolve the Plan 003 rank-deficiency (C + O were unreachable with
///   shape-only axes).
///
/// See [`build_activity`] for the consumer-facing constructor + the named
/// axis-index constants ([`AXIS_M`] … [`AXIS_IS_IR_TRANSFORM`]).
pub const ACTIVITY_DIM: usize = 8;

// ─── Named axis indices ───────────────────────────────────────────────────
// Consumers should use these constants instead of hardcoding array indices.

/// Axis 0: M dimension (rows / output elements). Normalized to `[0, 1]`.
pub const AXIS_M: usize = 0;
/// Axis 1: N dimension (cols / output elements). Normalized to `[0, 1]`.
pub const AXIS_N: usize = 1;
/// Axis 2: K dimension (reduction inner). Normalized to `[0, 1]`.
pub const AXIS_K: usize = 2;
/// Axis 3: dtype enum (0.0 = f32, 0.5 = f16, 1.0 = i8/u4/etc.). Normalized.
pub const AXIS_DTYPE: usize = 3;
/// Axis 4: hardware enum (0.0 = CPU, 0.5 = Metal, 1.0 = CUDA). Normalized.
pub const AXIS_HW: usize = 4;
/// Axis 5: `is_attention` — one-hot flag for attention-family kernels
/// (flash-attn, linear-attn, NSA). Set by the consumer based on operation type.
pub const AXIS_IS_ATTENTION: usize = 5;
/// Axis 6: `is_fusion` — one-hot flag for multi-op fused kernels
/// (norm+act, quant+matmul, masked softmax). Set by the consumer.
pub const AXIS_IS_FUSION: usize = 6;
/// Axis 7: `is_ir_transform` — one-hot flag for compile-time IR strength
/// reduction (mul/div/mod by pow2 → shift/mask). Set by the consumer.
pub const AXIS_IS_IR_TRANSFORM: usize = 7;

/// Build an activity vector from shape + operation-class flags.
///
/// This is the consumer-facing constructor. A future heal pipeline that
/// receives a kernel signature + operation class calls this then
/// [`KernelExpertRouter::route`].
///
/// # Arguments
///
/// - `m`, `n`, `k`: kernel shape dimensions, normalized to `[0.0, 1.0]`
///   (e.g., `m / MAX_M` where `MAX_M` is the largest expected dim).
/// - `dtype`: dtype signal in `[0.0, 1.0]` (0.0 = f32, 0.5 = f16, 1.0 = low-bit).
/// - `hw`: hardware signal in `[0.0, 1.0]` (0.0 = CPU, 0.5 = Metal, 1.0 = CUDA).
/// - `is_attention`: true for attention-family kernels (flash-attn, linear-attn, NSA).
/// - `is_fusion`: true for multi-op fused kernels.
/// - `is_ir_transform`: true for compile-time IR strength reduction.
///
/// # Zero allocation
///
/// Returns a stack `[f32; ACTIVITY_DIM]` — no heap.
#[must_use]
#[allow(clippy::too_many_arguments)] // 8 args = 8 activity-vector axes
pub fn build_activity(
    m: f32,
    n: f32,
    k: f32,
    dtype: f32,
    hw: f32,
    is_attention: bool,
    is_fusion: bool,
    is_ir_transform: bool,
) -> [f32; ACTIVITY_DIM] {
    [
        m,
        n,
        k,
        dtype,
        hw,
        f32::from(is_attention),
        f32::from(is_fusion),
        f32::from(is_ir_transform),
    ]
}

/// The 15 kernel optimization experts, one per corpus category (A–O).
///
/// Index order matches [`KernelCategory`] discriminant order (A=0 … O=14).
/// Used by [`KernelExpertRouter::route_named`] for human-readable routing output.
pub const KERNEL_EXPERT_NAMES: [&str; NUM_KERNEL_EXPERTS] = [
    "A: memory access",
    "B: compute",
    "C: fusion",
    "D: dispatch",
    "E: parallelism",
    "F: flash-attn tiling",
    "G: linear-attn recurrence",
    "H: MoE dispatch + backward",
    "I: NSA block-sparse",
    "J: varlen + chunked reduction",
    "K: autotune dispatch",
    "L: conv-as-GEMM + layout",
    "M: kernel polymorphism",
    "N: dtype + alignment",
    "O: IR strength reduction",
];

/// Hand-crafted per-category centroids for the 15 kernel experts.
///
/// Each centroid encodes the kernel-shape signature + operation-class flags
/// that trigger that category, as an 8-dim vector
/// `[M, N, K, dtype, hw, is_attention, is_fusion, is_ir_transform]`
/// normalized to `[0.0, 1.0]`. All components are non-negative (negative
/// components would only hurt the dot product with non-negative activity
/// values).
///
/// **Centroid design (Plan 003 + Plan 004):**
/// - Plan 003 assigned each category a primary shape axis + secondary axes.
///   Verified computationally: 13/15 categories reachable.
/// - Plan 004 added 3 operation-class one-hot axes (`is_attention`,
///   `is_fusion`, `is_ir_transform`) to resolve the 2 unreachable categories
///   (C fusion, O IR strength reduction). **15/15 now reachable.**
///
/// **How C + O became reachable (Plan 004):**
/// - C (fusion) gets `is_fusion=1.0` — no other centroid sets it, so any
///   activity vector with `is_fusion>0` routes to C.
/// - O (IR strength) gets `is_ir_transform=1.0` — same uniqueness argument.
///
/// Mining real centroids via `CommittedFieldBlend` (Plan 321) is deferred —
/// needs `(signature, observed_speedup)` tuples.
///
/// # Layout
///
/// `CATEGORY_KERNEL_DIRECTIONS[e][i]` = direction component `i` for expert `e`.
pub const CATEGORY_KERNEL_DIRECTIONS: [[f32; ACTIVITY_DIM]; NUM_KERNEL_EXPERTS] = [
    [0.9, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], // A: memory access — M-dominant
    [0.0, 0.1, 0.9, 0.0, 0.0, 0.0, 0.0, 0.0], // B: compute — K-dominant
    [0.5, 0.5, 0.5, 0.1, 0.1, 0.0, 1.0, 0.0], // C: fusion — balanced + is_fusion
    [0.0, 0.0, 0.0, 0.1, 0.9, 0.0, 0.0, 0.0], // D: dispatch — hw-dominant
    [0.5, 0.5, 0.0, 0.0, 0.7, 0.0, 0.0, 0.0], // E: parallelism — M+N + hw (grid launch)
    [0.8, 0.8, 0.6, 0.0, 0.0, 1.0, 0.0, 0.0], // F: flash-attn tiling — large M+N+K + is_attention
    [0.2, 0.2, 0.6, 0.3, 0.0, 1.0, 0.0, 0.0], // G: linear-attn recurrence — small M+N, K + is_attention
    [0.2, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0], // H: MoE dispatch — moderate M+K + dtype (expert routing)
    [0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0], // I: NSA block-sparse — pure N + is_attention
    [0.85, 0.0, 0.0, 0.3, 0.0, 0.0, 0.0, 0.0], // J: varlen packing — peaked M + some dtype
    [0.0, 0.0, 0.0, 0.5, 0.8, 0.0, 0.0, 0.0], // K: autotune dispatch — dtype + hw (config sweep)
    [0.6, 0.6, 0.0, 0.3, 0.0, 0.0, 0.0, 0.0], // L: conv-as-GEMM + layout — M+N + dtype
    [0.2, 0.2, 0.0, 0.6, 0.3, 0.0, 0.0, 0.0], // M: kernel polymorphism — small shape + dtype + hw (op-family trait)
    [0.0, 0.0, 0.0, 0.9, 0.1, 0.0, 0.0, 0.0], // N: dtype + alignment — dtype-dominant
    [0.0, 0.0, 0.0, 0.05, 0.05, 0.0, 0.0, 1.0], // O: IR strength reduction — is_ir_transform
];

/// The kernel expert router — selects ONE expert from `NUM_KERNEL_EXPERTS`
/// candidates based on the kernel signature.
///
/// Wraps [`pick_domain`] (Plan 558). Modelless: pure argmax on
/// `activity · domain_directions`. Ties broken by lowest index (deterministic).
///
/// Plan 003 wired this to the corpus: each expert index maps to a
/// [`KernelCategory`] + that category's `rule_ids` via [`KERNEL_CATEGORIES`].
#[derive(Debug, Clone, Copy)]
pub struct KernelExpertRouter {
    /// The domain direction matrix. Defaults to [`CATEGORY_KERNEL_DIRECTIONS`]
    /// (Plan 003 hand-crafted centroids). Real consumers inject mined
    /// centroids from `CommittedFieldBlend` on (signature, speedup) tuples.
    pub directions: [[f32; ACTIVITY_DIM]; NUM_KERNEL_EXPERTS],
}

impl KernelExpertRouter {
    /// Create a router with the Plan 003 category centroids.
    #[must_use]
    pub fn new() -> Self {
        Self {
            directions: CATEGORY_KERNEL_DIRECTIONS,
        }
    }

    /// Create a router with explicit domain directions (for when centroid
    /// mining via `CommittedFieldBlend` lands real per-category vectors).
    #[must_use]
    pub fn with_directions(directions: [[f32; ACTIVITY_DIM]; NUM_KERNEL_EXPERTS]) -> Self {
        Self { directions }
    }

    /// Pick the best expert for the given kernel signature.
    ///
    /// Modelless: pure argmax on `activity · directions`. Zero allocation
    /// (scores stay on the stack in a fixed `[f32; N]` array inside
    /// [`pick_domain`]).
    ///
    /// # Returns
    ///
    /// The expert index in `[0, NUM_KERNEL_EXPERTS)`. Deterministic — same
    /// activity + directions → same expert.
    #[must_use]
    pub fn route(&self, activity: &[f32; ACTIVITY_DIM]) -> usize {
        pick_domain::<NUM_KERNEL_EXPERTS, ACTIVITY_DIM>(activity, &self.directions)
    }

    /// Convenience: route + return the expert's display name.
    ///
    /// Uses [`KERNEL_EXPERT_NAMES`]. Returns `"unknown"` if the index is out
    /// of range (shouldn't happen with the category centroids, but guards
    /// against future direction matrices that produce unexpected indices).
    #[must_use]
    pub fn route_named(&self, activity: &[f32; ACTIVITY_DIM]) -> &'static str {
        let idx = self.route(activity);
        KERNEL_EXPERT_NAMES.get(idx).copied().unwrap_or("unknown")
    }

    /// Map an expert index to its [`KernelCategory`].
    ///
    /// Plan 003 corpus wiring: expert index → category → category's `rule_ids`.
    /// Returns `None` if the index is out of range.
    #[must_use]
    pub fn category_for_expert(idx: usize) -> Option<KernelCategory> {
        KERNEL_CATEGORIES.get(idx).map(|(cat, _, _)| *cat)
    }

    /// Map an expert index to its category's `rule_ids`.
    ///
    /// The returned slice is a static reference into [`KERNEL_CATEGORIES`] —
    /// zero allocation, safe to hold across the heal pipeline.
    /// Returns an empty slice if the index is out of range.
    #[must_use]
    pub fn rules_for_expert(idx: usize) -> &'static [&'static str] {
        KERNEL_CATEGORIES
            .get(idx)
            .map_or(&[], |(_, _, rules)| *rules)
    }

    /// Reverse lookup: which expert index owns this `rule_id`?
    ///
    /// Returns `None` if the `rule_id` isn't in any category (orphan rule —
    /// should be caught by the `kernel_categories_cover_all_corpus_rules_exhaustively`
    /// test before it reaches production).
    #[must_use]
    pub fn expert_for_rule(rule_id: &str) -> Option<usize> {
        KERNEL_CATEGORIES
            .iter()
            .position(|(_, _, rules)| rules.contains(&rule_id))
    }
}

impl Default for KernelExpertRouter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact comparisons of known f32 values in tests
mod tests {
    use super::*;

    #[test]
    fn category_centroids_route_shape_signatures() {
        let router = KernelExpertRouter::new();
        // Large-M only → memory access (category A, idx 0).
        let activity = build_activity(0.9, 0.0, 0.0, 0.0, 0.0, false, false, false);
        assert_eq!(router.route(&activity), 0);
        // Large-K only → compute (category B, idx 1).
        let activity = build_activity(0.0, 0.0, 0.9, 0.0, 0.0, false, false, false);
        assert_eq!(router.route(&activity), 1);
        // Large-hw only → dispatch (category D, idx 3).
        let activity = build_activity(0.0, 0.0, 0.0, 0.0, 0.9, false, false, false);
        assert_eq!(router.route(&activity), 3);
        // Large-dtype only → dtype + alignment (category N, idx 13).
        let activity = build_activity(0.0, 0.0, 0.0, 0.9, 0.0, false, false, false);
        assert_eq!(router.route(&activity), 13);
        // Large-N + is_attention → NSA block-sparse (category I, idx 8).
        let activity = build_activity(0.0, 1.0, 0.0, 0.0, 0.0, true, false, false);
        assert_eq!(router.route(&activity), 8);
    }

    #[test]
    fn route_is_deterministic() {
        let router = KernelExpertRouter::new();
        let activity = build_activity(0.5, 0.3, 0.8, 0.1, 0.2, false, false, false);
        let r1 = router.route(&activity);
        let r2 = router.route(&activity);
        assert_eq!(r1, r2);
    }

    #[test]
    fn route_returns_valid_expert_index() {
        let router = KernelExpertRouter::new();
        // Every routed index must be in [0, NUM_KERNEL_EXPERTS).
        for &m in &[0.1, 0.5, 0.9] {
            for &n in &[0.1, 0.5, 0.9] {
                for &k in &[0.1, 0.5, 0.9] {
                    let activity = build_activity(m, n, k, 0.5, 0.5, false, false, false);
                    let idx = router.route(&activity);
                    assert!(
                        idx < NUM_KERNEL_EXPERTS,
                        "route returned {idx}, must be < {NUM_KERNEL_EXPERTS}"
                    );
                }
            }
        }
    }

    #[test]
    fn route_named_returns_category_label() {
        let router = KernelExpertRouter::new();
        // Large-M only → memory access.
        let activity = build_activity(0.9, 0.0, 0.0, 0.0, 0.0, false, false, false);
        let name = router.route_named(&activity);
        assert_eq!(
            name, "A: memory access",
            "large-M-only should route to category A, got '{name}'"
        );
        // Large-hw → dispatch.
        let activity = build_activity(0.0, 0.0, 0.0, 0.0, 0.9, false, false, false);
        let name = router.route_named(&activity);
        assert_eq!(
            name, "D: dispatch",
            "large-hw-only should route to category D, got '{name}'"
        );
    }

    #[test]
    fn with_directions_overrides_category_centroids() {
        // Custom directions where expert 5 dominates all axes.
        let mut custom = [[0.1; ACTIVITY_DIM]; NUM_KERNEL_EXPERTS];
        custom[5] = [0.9; ACTIVITY_DIM];
        let router = KernelExpertRouter::with_directions(custom);
        let activity = [0.5; ACTIVITY_DIM];
        // Expert 5 has the highest dot product (0.9*5 = 4.5 vs 0.1*5 = 0.5).
        assert_eq!(router.route(&activity), 5);
    }

    #[test]
    fn zero_activity_routes_to_lowest_index() {
        // All-zero activity → all scores 0 → tie → lowest index wins.
        let router = KernelExpertRouter::new();
        assert_eq!(router.route(&[0.0; ACTIVITY_DIM]), 0);
    }

    #[test]
    fn nan_activity_routes_deterministically() {
        // NaN in the activity vector should not panic. pick_domain uses
        // partial_cmp which returns Equal on NaN → ties → lowest index.
        let router = KernelExpertRouter::new();
        let mut activity = [0.0f32; ACTIVITY_DIM];
        activity[0] = f32::NAN;
        let _ = router.route(&activity);
        // No panic = pass.
    }

    #[test]
    fn num_experts_and_activity_dim_are_stable() {
        // Pin the const generics so future changes are deliberate.
        // Plan 004: ACTIVITY_DIM raised 5 → 8 (operation-class axes).
        assert_eq!(
            NUM_KERNEL_EXPERTS,
            crate::pins_manifest::count("kernel_opt", "witness/experts")
        );
        assert_eq!(
            ACTIVITY_DIM,
            crate::pins_manifest::count("kernel_opt", "witness/activity_dim")
        );
        assert_eq!(KERNEL_EXPERT_NAMES.len(), NUM_KERNEL_EXPERTS);
        assert_eq!(CATEGORY_KERNEL_DIRECTIONS.len(), NUM_KERNEL_EXPERTS);
        assert_eq!(CATEGORY_KERNEL_DIRECTIONS[0].len(), ACTIVITY_DIM);
    }

    #[test]
    fn category_centroids_match_expert_count() {
        // Every expert has a centroid; every centroid has ACTIVITY_DIM dims.
        assert_eq!(
            CATEGORY_KERNEL_DIRECTIONS.len(),
            NUM_KERNEL_EXPERTS,
            "Plan 003: one centroid per expert"
        );
        for dir in CATEGORY_KERNEL_DIRECTIONS {
            assert_eq!(dir.len(), ACTIVITY_DIM);
        }
    }

    // ════════════════════════════════════════════════════════════════════
    // Plan 003 — corpus wiring accessor tests
    // ════════════════════════════════════════════════════════════════════

    #[test]
    fn category_for_expert_returns_all_15_categories() {
        for idx in 0..NUM_KERNEL_EXPERTS {
            let cat = KernelExpertRouter::category_for_expert(idx)
                .unwrap_or_else(|| panic!("Plan 003: expert {idx} has no category"));
            assert_eq!(
                cat as u8,
                u8::try_from(idx).unwrap(),
                "Plan 003: category discriminant must match expert index"
            );
        }
    }

    #[test]
    fn category_for_expert_out_of_range_returns_none() {
        assert_eq!(KernelExpertRouter::category_for_expert(15), None);
        assert_eq!(KernelExpertRouter::category_for_expert(99), None);
    }

    #[test]
    fn rules_for_expert_returns_nonempty_slices() {
        for idx in 0..NUM_KERNEL_EXPERTS {
            let rules = KernelExpertRouter::rules_for_expert(idx);
            assert!(
                !rules.is_empty(),
                "Plan 003: expert {idx} ({:?}) has zero rules",
                KernelExpertRouter::category_for_expert(idx)
            );
        }
    }

    #[test]
    fn rules_for_expert_out_of_range_returns_empty() {
        assert_eq!(KernelExpertRouter::rules_for_expert(15), [] as [&str; 0]);
        assert_eq!(KernelExpertRouter::rules_for_expert(99), [] as [&str; 0]);
    }

    #[test]
    fn rules_for_expert_total_matches_corpus() {
        // Sum of all experts' rule counts must equal the corpus total.
        let total: usize = (0..NUM_KERNEL_EXPERTS)
            .map(KernelExpertRouter::rules_for_expert)
            .map(<[&str]>::len)
            .sum();
        assert_eq!(
            total,
            1316, // Batch 651 adds the konyok kernel rules (entries_gpu_236 x3, Plan 670 / Research 665); prior Batch 650 adds the lumen kernel rule (entries_gpu_235, Plan 669 / Research 664); prior Batch 648 +4 (entries_gpu_234 — the phase-attn KV-compression transcription, Plan 668 / Research 663, phase-attn @ d9477e7c MIT: e8-gosset-kv-pack-branchless-lut-decode [DtypeAlignment — the 240-root E8 shell pack + the branchless 2 KB packed half-LUT decode, the exact shipped bytes pinned] + two-moment-mmse-equalization-split-lse-bias [Dispatch — the two-moment gain FORM + the per-tier split-LSE bias before the exact softmax merge, never a constant] + kv-invariant-adapter-certificate [Dispatch — the leaf-name K/V-write certificate over the zero-re-prefill hot-swap handoff] + pre-rope-carrier-mean-gauge [MemoryAccess — the stationary per-channel carrier + the exact RoPE unwind]); prior Batch 647 +3 (entries_gpu_233 — the leads-1230 kernel slice, Plan 666 / Research 662: integer-word-total-order-argmax-key [Compute, tensorfold 3164fa7c8] + short-axis-argreduce-one-thread-per-output [Parallelism, mlx 5112022c4] + matrix-load-sink-to-first-product [MemoryAccess, cubecl 56c1012c5 #2639]); prior Batch 633 +2 (entries_gpu_232 — the pool remainder kernel half: the scatter tile joins MemoryAccess, the staged gather joins Dispatch; Plan 635 T6 pool clause / Research 639 wave-2), // Batch 627 +5 (Plan 635 T3 / Research 639, the xirtus tranche-B kernel half, entries_gpu_231: hetero-leaf-tag-meta-byte-packing + per-reader-tile-watermark-cursor join MemoryAccess + structure-transform-version-split-refit-receipt + flag-discriminated-temporal-invalidation join Dispatch + graph-colour-gauss-seidel-dispatch-waves joins Parallelism; Foreplay 2df00741a6de MPL-2.0 + genny 2c9d0e028e14 GPL-3.0-only transcription-only; +1 count-neutral face on gpu_04 counts toward nothing); prior Batch 626 +2 (Plan 613 / Research 617, the refract delta batch, entries_gpu_230: file-backed-mmap-gpu-wrap-headroom-admission-fallback joins MemoryAccess + target-hidden-drafter-kv-refresh-fused-draft-chain joins Dispatch; +16 count-neutral faces on their owners count toward nothing); prior Batch 624 +1 (Plan 615 / Research 619, the mlx #5229+#5217 JACCL batch, entries_gpu_229: cut-through-hop-reduces-inplace-and-forwards-recv-buffer-zero-copy joins MemoryAccess); prior Batch 623 +2 (Plan 616 / Research 620, the permalloy batch, entries_gpu_228: gdn-rank-1-lazy-state-log + lossy-screen-consumer-contract); prior Batch 615 +4 (Plan 590 / Research 596, the DoSA++ indexer batch, entries_gpu_227); prior Batch 610 +1 (Plan 594 / Research 600, the softspace-local-ai D4 dual-shell lattice KV pack — kv-4d-lattice-d4-dualshell-pack joins DtypeAlignment); prior Batch 608 +1 (Plan 601 / Research 606, the mlx PR #5214 fused SDPA backward transcription: band-structure-keys-tile-geometry joins FlashAttnTiling); prior Batch 602 +13 (Plan 596 / Research 580, the Locals v0.2.2 delta-revisit: admission-bills-per-request-fixed-state + kv-preallocated-to-target + prefill-chunk-width-shrinks + prompt-pass-eval-cadence-bounds-transient join MemoryAccess; parallel-branch-certified-by-sequential-argmax + metal-watchdog-dropped-chunk-rewind + decode-and-prefill-mixed-one-pass + budget-aware-mask-shortest-completions + exact-few-path-regions-enumerate + batch-invariance-audited-solo-identity + per-row-sampling-one-pass-seeded-noise + one-request-failure-must-not-poison join Dispatch; parked-row-held-flags-keep-state-bit-exact joins LinearAttnRecurrence); prior Batch 601 +1 (Plan 595 / Research 601, the omlx v0.8.9 delta: group-chunk-layer-sweep-amortizes-streamed-weight-loads joins MemoryAccess); prior Batch 598 +3 (the anemll qwen4-35B batch, Plan 592 / Research 598: va-boundary-guard-band-buffer-placement joins MemoryAccess + threadgroup-scratch-phase-reuse-war-race joins Compute + indirect-dispatch-gate-stops-draft-chain-device-side joins Dispatch); prior Batch 565 +1 (the NeuralSplice kernel half, Plan 588 / Research 594: engine-native-speculation-capability-delegation-refuses-double-speculation joins Dispatch); Batch 580 +2 (the infire kernel half, Plan 579 / Research 585: memset-as-compute-graph-node + equal-cost-tile-flattened-schedule, both join Dispatch); prior Batch 561 +1 (Plan 576 / Research 583 — the 12-17 sweep kernel remainder: indirect-encoder-primed-per-pipeline-threadgroup-pair joins Dispatch, cubecl d03b432) + the six count-neutral faces; prior Batch 558 +2 (Plan 572 / Research 578 — the coldwave transcription: gpu-compaction-preserves-order-prefix-scan-not-atomic-append joins MemoryAccess + the EN-RANGE REPAIR backfill of B557's logic-gate-network-compiled-into-kernel-immediates-zero-vram into Compute — the rule shipped without its category slice, the exhaustive census caught it, the B379/B402 class, disclosed). Prior Batch 553 +3 (entries_gpu_216, Research 556 — the 12-17 delta sweep pool head; MA +1 host-import, E +2 the split-exchange pair). Prior Batch 534 +1 (entries_gpu_215, Plan 530 / Research 530 — joins MemoryAccess). Batch 551 +1 (Plan 543). Batch 550 +2 (Plan 528). Batch 543 +1 (entries_gpu_212 — the omlx PR #6203 sampled-batch verify delta, Plan 521 / Research 521: sampler-kind-homogeneous-batched-verify-masked-fallback joins Dispatch [B−, the kind-routing predicate + per-row NON-atomic fallback law; faces F1/F2 count-neutral on gpu_183/gpu_123]; jundot/omlx @ 63e3e6d9, Apache-2.0) prior: Batch 541 +3 (entries_gpu_211 — the Lachesis PTX-semantics batch, Plan 540 / Research 540: proxy-fence-before-arrive-makes-arrive-mean-done [A, the in-line-vs-done arrive-semantics law; R1 provenance split carried: spec S:27078-27106 + S:7141-7144, model-reading the in-line-vs-done interpretation, HW-witnessed ~1-in-10 author-reported] + release-scope-must-include-receiver-thread [A, K4 folded as the model-reading row] + copy-signal-carries-only-the-copy [A, the carrier law, S:45128-45150]) prior: Batch 538 // Batch 538 +4 (entries_gpu_210 — the SoloSpec LoRA-self-speculation batch, Plan 538 / Research 538: prediction-carry-verifier-topk-seeds-next-draft joins Dispatch [B] + block-shared-moe-draft-routing-depth-decay-reserve joins MoeDispatchBackward [B−] + draft-pass-sparse-tiles-from-verify-toplogits joins MemoryAccess [B−] + depth-marginal-tree-parent-conditioned-rescore joins Dispatch [B−]; faces ×2 count-neutral on gpu_173 + sec entries_09; NVlabs/SoloSpec @ aa145d6d MIT+Apache-2.0, T0 HEAD == pin) prior: Batch 503 slice 2 +2 (entries_gpu_209 — the SmartImposter impostor-family kernel half, Plan 481 / Research 509: two-pass-atomic-depth-id-point-raster joins Compute [B] + tile-relative-quantised-instance-records joins MemoryAccess [A]; fixtures b503s2 5/5 standalone debug AND -O) prior: Batch 528 +1 (entries_gpu_208 — the TurboNAX DET_I32 batch, Plan 525: deterministic-moe-accumulate-fixed-point-atomic [H, the deterministic MoE accumulate law — fixed-point int32 grid before the atomic add, every arrival order identical bits, one finalizer converts back; turbonax aa009195]; renumbered 207→208 at the rebase — Batch 529 landed the entries_gpu_207 slot first) prior: Batch 529 +1 (entries_gpu_207 — the mlx-serve PR-1692 delta batch kernel half, Plan 526: kv-address-range-partition-slab-resident-grid joins MemoryAccess; faces x3 count-neutral on gpu_148/gpu_126/gpu_97) prior: Batch 526 +3 (entries_gpu_206 — the refract batch, Plan 522: verify-window-state-single-read-register-resident [A, the state-side verify-window single-read; pre-registered G2 near-tie ≤ 1.05× + keep-as-rule-on-G1] + cascade-drafter-min-yield-arbitration [D, the two-drafter proposal-length gate + the EMA-tighten axis] + residency-set-dirty-flag-batched-commit [D, the Metal-4 residency dirty-flag single-commit + the deferred-drain-under-lock; refract 45411d91]) prior: Batch 525 +9 (entries_gpu_204 x5 + entries_gpu_205 x4 — the 12-14c staged pool REMAINDER, Plan 501: spec-round-cost-model [K] + chunk-cut-invariant [D] + static-table-ceiling [D] + l2-policy-fractional [A] + bulk-channel-fail-closed [D] + kv-ring-growth-slack [A] + capability-reported-but-silently-wrong [D] + secondary-cost-tiebreak [D] + upload-stage-reuse [A]) prior: Batch 524 +2 (entries_gpu_203 — the 12-14c staged pool HEAD slice, Plan 500: producer-writes-consumer-layout-convert-scratch joins Fusion + constant-pages-never-rewrite-live-bytes joins MemoryAccess; llamacpp 8d406b0 + tensorfold e0a59e36e) prior: Batch 523 +2 (entries_gpu_202 — the dunno-engine follow-up slice, Plan 499: vmm-usage-counter-charges-physical-not-mappings joins MemoryAccess, adaptive-block-scale-evaluates-declared-candidates-by-mae joins Compute; the S3 face on gpu_77 counts toward nothing); prior Batch ~522 +3 (entries_gpu_201 — the dunno-engine batch, Plan 498: R1 idle-warp reshape + R2 graph self-heal join Dispatch, R3 PGMD joins Compute); prior Batch 521 +2 (entries_gpu_200 — the 12-14 staged pool kernel half, Plan 497: simd-group-ownership-k-partition-roots [D, the row-owns-simdgroup K-partition law: the exact tiles/groups ladder, the sparse-tail class, the 512-expert bucket guard, routed-slot scratch, the separate prefill compile unit; tensorfold 64cbf11a] + batched-device-zero-single-command-buffer [D, the batched device-zero law: one command buffer for N clears, the per-buffer typed fill admission; tensorfold 43c8ef2f — the dispatch half, the lifetime half is sec submission-outcome-unknown-retains-operands-until-confirmed at bf6e200a]; both NotBenchable-by-platform, no GOAT cells; fixtures b521 10/10 standalone debug AND -O) prior: Batch 519 +1 (entries_gpu_199 — the 12-14 pool kernel half, Plan 495: per-device-capability-kernel-image-split-refuses-unbuildable-width joins Dispatch; +3 count-neutral faces on gpu_138 + gpu_01 + gpu_150 count toward nothing; + the census EN-RANGE REPAIR 2 backfill of entries_gpu_197 [B511] + entries_gpu_198 [B518] — those files' rules were already counted in their own landings' totals) prior: Batch 518 +3 (entries_gpu_198 — the 12-13d pool kernel half, Plan 494) prior: Batch 511 +4 (entries_gpu_197 — the maya-inkling third-delta ik2 transcription, Plan 478 / Research 429 §Delta: R1 iq-superblock-per-warp-subblock-split-cache-line-share + R2 load-time-quant-format-unification + R4 coalesced-128-bit-store-f16-dequant-prefill + R5 mapped-host-ring-peer-handoff, ALL NotBenchable-by-platform; R3 + F-a + F-b faces on gpu_152/160/161 count-neutral; fixtures b511 9/9 standalone debug AND -O) // Batch 507 +2 (entries_gpu_196 — the 12-13c delta-sweep staged rows, Plan 485: output-channel-split-recurrence-bit-exact [G, tensorfold @ 3a4422ec — the parallel-V bit-exact GDN channel-axis decomposition law] + fail-closed-page-pool-tlb-flush-before-remap [A, tensorfold @ a34917a6+729eaf33+af82774f — the HIP VMM flush-gate + ownership-whole cluster]; +2 count-neutral faces on gpu_01 gqa + rust_perf entries_135; fixtures b507 6/6 standalone debug AND -O)
            // Batch 504 +3 (entries_gpu_195 — the 12-13 staged-leads slice, Plan 482: likely-uniform-branch-loop-hint-skips-speculative-pre [D, cubecl @ 6ef45d13 #2454 — the uniform-branch hint vs speculative PRE law] + routed-slot-index-width-covers-global-slot-domain [O, llamacpp @ b7eeced2 #34505 — the routed-domain index-width law, the ushort wrap silent-wrong-row] + narrow-consumer-chain-fuses-into-on-chip-producer-epilogue [C, llamacpp @ 8612d68 #34506 — the narrow consumer chain absorbed into the producer's on-chip epilogue, segment-routed, the V-range admission]; +4 count-neutral faces on entries_97 + entries_133 [rust_perf] + gpu_175 + gpu_03; ALL NotBenchable-by-platform/-by-model, no GOAT cells) // prior Batch 501 +6 (entries_gpu_194 — the webgpu-virtual-mesh WGSL culling slice, Plan 479 / Research 507: 2×A + 2×B + 2×D, ALL NotBenchable-by-platform) ← Batch 500 +1 (entries_gpu_193 — uniform-operand-never-staged-per-group, the 12-12b pool slice, Plan 477: tensorfold @ 08d044e4 #7556 — an operand shared by every group/wave is never staged per-group: the per-group qs[G][256] + staged V leave LDS, Q wave-uniform scalar pointers, V 2-way batched direct, K chunked over 8-byte-aligned uint2 stores, the 16-byte-alignment launch admission, the 5728/6288 record re-pin; −78–80% LDS 0-bit parity source-reported; NotBenchable-by-platform, no GOAT cells; +2 count-neutral faces on entries_gpu_119 [the llamacpp 87fc32a F32 fewrow face] + entries_gpu_173 [the vllm 88e8042 batch-invariant reduce-scatter face]) // prior Batch 499 +3 (entries_gpu_192 — the B497/B498 remainder pool slice, Plan 476: cooperative-topk-cluster-occupancy-admission [D, the vllm 6f7845a9 #70394 + 595f3236 #73607 cluster-census admission law — the 8-CTA cluster form admitted per (device, TopK, dtype) by a MEASURED occupancy census cached count+1, error-no-cache re-query, all-rows-co-reside admission, the acquire-mbarrier sync twin] + wide-load-weight-only-projection [A, the tensorfold ec584914+ab441877+035a78e7 wide-load law — byte-granular loads re-express the SAME arithmetic over quad word loads bit-identically, the env word-setting + rows 1..=4 carve] + topk-merge-bitonic-replaces-quadratic-ranking [B, the uzu 858e82a #1416 merge-phase law — k² winners-ahead ranking → bitonic sort over the packed total-order key, ties lowest-column-first, the slice tail removed 5..=16]; ALL NotBenchable-by-platform, no GOAT cells; +2 count-neutral faces on entries_gpu_150 [the mlx pytree face] + entries_gpu_35 [the mlx injectivity face]) // prior Batch 498 +1 (entries_gpu_191 — in-graph-moe-cache-lookup-and-fill, the in-graph expert-cache lookup+fill law, Plan 475: llama.cpp @ ade310008 #33963, MIT — the cache state moves INTO device tensors the assign/book/fill ops update in place, small batches look up AND fill within the graph: side-stream fills from pinned host memory, per-node event joins, the capture gate reads async_open, two-pass consumption off the assign planes; joins MoeDispatchBackward; +2 count-neutral faces earlier in the batch: the uzu W8/Hadamard FP32-epilogue cluster [730cb0f2 #1418 + f12a03d1 #1425] on entries_gpu_51) // prior Batch 497 +1 (entries_gpu_190 — fusion-reused-intermediate-refusal, the fusion reuse-admission slice, Plan 474: llama.cpp @ 5feeada #34163 + a420321 #34108 — the fused kernel stores only the last node, so admission refuses any chain whose elided intermediate has a use outside the chain (CUDA operand-identity arms + Metal per-slot use-count); prior Batch 496 +1 (entries_gpu_189 — group-limited-selection-typed-route-refusals-sass-identity, the top-k cluster slice B, Plan 473/505: tensorfold @ b9adcc3b7 #850 step 2 — the typed pre-launch route contract + the template-default SASS identity + the near-tie oracle skip; the mechanism entries_gpu_104's, cited never re-owned; +2 count-neutral faces on entries_gpu_187 [the tie cluster] + sec entries_04 [the NaN cluster]) then Batch 493 +2 (entries_gpu_187, the slice-A top-k pair, Plan 463/499) then Batch 494 +4 (entries_gpu_188, Plan 472, the 11-13 kernel remainder slice: gather-operand-vectorized-along-contraction-refused-by-name + warp-shuffle-group-max-fused-activation-quant-no-cross-warp-sync + unroll-hint-only-where-local-array-index-varies-per-turn + plane-launch-capped-grid-stride-walk-amortizes-launch-startup; cubecl 17c297434/2968bb885/572df66ce + vllm c2a6042014, ALL NotBenchable-by-platform); prior Batch 490 +1 (entries_gpu_186, Plan 469 / Research 502 — frozen-reference-routing-for-training-side-probes, the Tsuki training-side probe lane, NotBenchable-by-domain; R4 face count-neutral on gpu_04) ← Batch 485 +4 (entries_gpu_185, Plan 464 / Research 498 — the tensorfold kernel quartet, slice B of the 11-13 delta-sweep pool: moe-router-row-threshold-bit-identical-tile-routing (D) + segment-stage-chain-one-launch-bit-equal-fusion (F) + row-pair-skew-offset-unpadded-lds-bank-spread (A) + scale-bias-pair-dedupe-u16-index-table (A); ashhart/tensorfold, ALL NotBenchable-by-platform) ← Batch 480 +5 (entries_gpu_184, Plan 459 / Research 493 — the merlin distill: fp32-log-gauge-fp16-recurrent-state (N) + constant-fill-defeats-dram-bandwidth-microbench (K) + zero-spill-accumulator-alloca-audit (B) + gpu-indirect-multi-token-dispatch-chain (D) + cauchy-schwarz-greedy-lm-head-bound-prune (B); 5 count-neutral faces on entries_05 x2 + gpu_47 + gpu_52 + gpu_111; existential-birds/merlin @ ee0de667 Apache-2.0) ← Batch 479 +6 (entries_gpu_183, Plan 458 / Research 492 — the nefon serving-engine distill: closed-form-jump-step-gates-c-token-delta-recurrence (G) + dual-slot-recurrence-state-replay-ring-partial-accept (D) + zero-kv-cross-attention-drafter-shares-target-cache (A) + topk-before-softmax-renorm-identity (B) + epilogue-transform-block-aligned-tile-geometry (L) + mapped-host-kv-capacity-tier-zero-copy (A); 8 count-neutral faces; catonooka/nefon @ 19af3c85d MIT) ← Batch 474 T2 +7 (entries_gpu_182, Plan 452 / Research 486 — the perence tranche-2 kernel half; D+5 B+1 E+1) ← Batch 460 +2 (entries_gpu_181, Plan 444 slice B — both category D)
            // Batch 459 +2 (Plan 443 — the 12-02 delta-sweep pool slice A: restrict-derived-load-hoist [A] + chunk-tier-stable-segmentation [E]); prior Batch 455 +1 (Plan 375 / Research 408 — entries_gpu_179: batch-keyed-split-count-starves-long-request joins Dispatch, jcaip/sglang-fork PR3 @ adc91c6, NotBenchable-by-domain; +2 count-neutral faces on gpu_112 + gpu_07); prior Batch 444 +4 (Plan 427 / Research 459, the mlx PR #5017 block-FP8 tranche @ bb6131ce — entries_gpu_178: new-quant-mode-refused-where-kernels-absent [Dispatch] + scale-block-wider-than-thread-span-chunks-the-group [Compute] + per-expert-scale-stride-advances-by-expert-grid [MoeDispatchBackward] + kernel-crossover-remeasured-per-mode-generation [AutotuneDispatch]; ALL NotBenchable-by-platform; +3 count-neutral faces on gpu_34 x2 + gpu_159); prior Batch 443 +1 (Plan 423 / Research 455, trymirai/uzu `exp/ane` @ f1968388 MIT — entries_gpu_177: hadamard-rotation-lives-inside-the-offload-layer, the offload-boundary rotation CONTRACT, NotBenchable); prior Batch 442 +2 (Plan 431 / Research 464, patrickpynadath1/vllm `res` @ 3e034c8f — entries_gpu_176: two-pass-fused-multi-reduction-logits-sampler [joins Compute — the multi-reduction fanout extension of B269] + rolling-prefix-commit-min-shift-revisable-tail [joins Dispatch — the rolling prefix-commit policy]; ALL NotBenchable-by-platform; +3 count-neutral faces on their OWNERS); prior Batch 437 +3 (Plan 421 / Research 463, the mlx 83-commit window kernel tranche, ml-explore/mlx @ 9cb7f69b — entries_gpu_175, ALL NotBenchable-by-platform); prior Batch 430 +1 (Research 433, the omarchy-mlx barrier-scope distill, omarchy-mlx @ 52ac565 PR 604 — the narrow compute-to-compute dispatch barrier, NotBenchable-by-domain); prior Batch 427 +9 (Plan 420 / Research 454, the pico-dgx-ds4 distill, Picom-code/pico-dgx-ds4 @ 922dddb1, ALL NotBenchable-by-domain: certified-argmax-residual-bound-shared-across-shards [joins Compute] + copy-drafts-verified-never-trusted-single-request-steps [joins Dispatch] + pad-rows-duplicate-last-real-row-mask-state-writers [joins MemoryAccess] + decision-bits-identical-across-shards-fixed-order-on-reduced-stats [joins DtypeAlignment] + gumbel-noise-keyed-seed-position-id-shared-draft-verify + topology-keyed-collective-hop-count-bits-frozen [joins Parallelism x2] + smallest-fitting-slot-class-first-keep-large-for-long [joins Dispatch] + batch-aware-expert-reroute-never-single-session [joins MoeDispatchBackward] + tile-local-exponent-base-coding-raw-escape [joins DtypeAlignment]; the faces F1/F3/F5/F7/F9/F10/F11/F12 count-neutral on their OWNERS); prior Batch 425 +4 (Plan 419 / Research 453, the TK 2.0 distill, HazyResearch/ThunderKittens @ 67845f5fa48d + the tk-2 post, MIT, ALL NotBenchable-by-platform: elect-sync-single-thread-issue-serialization-loop + cluster-dims-strands-remainder-SMs [Dispatch] + proxy-causality-fence-elision + tmem-buffering-regime-pingpong-vs-double-accumulate [MemoryAccess]; faces F1-F3 count-neutral on the B417/B323/B137 owners); prior Batch 421 +7 (Plan 416, the B419 T0b staged lane, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e — ALL suggestion-only NotBenchable-by-domain: frame-confusion-unrepresentable-distinct-atom-variants (joins Dispatch — the distinct-variant type law, two recorded incidents) + thread-local-take-restored-on-every-exit-path (joins Dispatch — the Cell<Option<_>> custody law, the replace(None) incident) + sticky-driver-mode-ends-before-panic-resumes (joins Dispatch — the begin/end protocol re-stated inside the catch arm before resume_unwind) + memoized-device-value-reorders-consumer-stream-on-handoff (joins Dispatch — the provenance event + cross-stream wait, same-stream skip; the leak.rs report_leak funnel folds as its loud-leak face) + graph-capture-bans-allocating-ops-replay-readdresses (joins Dispatch — the marker-bound admission ban, the staged 'replay re-addresses' half DRIFT-CORRECTED at T0: replay replays baked capture-time addresses verbatim, which is the ban's why) + arg-arena-interior-pointers-materialized-at-consume-only (joins MemoryAccess — the MaybeUninit pointer array built only inside the consume closure) + once-executor-unwind-settles-failed-waiters-released (joins Dispatch — the SettleOnUnwind drop guard + the ThreadId re-entry refusal); 5 marginal staged faces DROPPED (names only, unverifiable this lane); prior Batch 419 +4 (Plan 415 / Research 450, NVIDIA/cuda-rust cuda-async @ f35d6ccc2e — ALL suggestion-only NotBenchable-by-domain: flag-write-completion-reactor-amortizes-notification (joins Dispatch — the ONE-scanner-over-a-1024-slot-pinned-slab notification amortization, the in-source fallback ladder + A/B env) + wake-without-complete-fault-resolves-at-waiter-poll (joins Dispatch — the dead-producer retirement, the signal/wake state pair, the error resolves at the waiter's own poll) + bounded-inline-spin-before-completion-registration (joins Dispatch — the wait-site spin ahead of the completion-callback registration, budget = measured Q3) join Dispatch and transition-gated-unpark-scanner-armed-count-park-gate (joins Parallelism — the armed-count park gate + the 0→1 transition unpark, +38% A/B provenance); +2 count-neutral faces on gpu_148 (the probe-memo HOST twin) + gpu_111 (the Drop-path three-way health dispatch + the exclusion half); the B417 census-arm repair rode — entries_gpu_169 joined both G1 censuses, the B379/B404 class); prior: Batch 417 +3 (Plan 413 / Research 448, NVIDIA/cuda-rust @ f35d6ccc2e — the verdict pin 5e5c77b19 one commit behind, re-verified at the NEW pin: hardware-work-queue-steals-pending-tiles (joins Dispatch — the CLC hardware work queue, the THIRD stealing mechanism, the lane-0 async-response ownership rider; B187/B223 compose-not-merge in-rule) + launch-invariant-guard-checks-once-at-dispatch (joins Dispatch — the launch-contract three-way placement law) + pre-arrive-empty-side-barriers-of-double-buffered-pipeline (joins MemoryAccess — the mbarrier init-phase asymmetry, beside the B106 sizing + gpu_141 declaration-order arms); the L2-rasterization face routes to entries_popcorn's owned swizzled-L2 rule, count-neutral); prior: Batch 412 +1 (Plan 411, the mlxfast staged pool — route-bound-at-construction-hot-closure-shape-predicate-only joins Dispatch, Research 445, 0c7c3923; the per-step-shared-scalars candidate DROPPED at dedup — prior coverage by host-mirror-shared-scalar-advance-one-time-verdict entries_10 Batch 182); prior: Batch 411 +4 (Plan 410, the four mlx residual slices — B410's staged leads, Research 444) — per-row-bounds-bitmask-hoisted-loader (joins Dispatch — the mask-precompute pole of the tile hoist) + dilation-base-table-tap-odometer (joins Dispatch — the per-phase alignment table + wrap-to-base odometer + the table-sized trip count) + strided-reduce-shape-ratio-assumption-guarded-tier-ladder (joins Dispatch — the 4-tier shape-ratio ladder + the longcolumn-only widening rider) + reduce-simd-width-fallback-launch-cap-pairing (joins DtypeAlignment — the width-keyed fallback + same-predicate host clamp); prior: Batch 410 +6 (Plan 409, the vendored-mlx conv/reduce slice) — winograd-fixed-transform-as-simdgroup-mma-chain (joins DtypeAlignment — the transform-as-mma law, (G·g)·Gt per tile) + nan-preflight-preserves-propagation-parity (joins DtypeAlignment — the stage-parity preflight) + logical-reduce-width-bitcast-float-carveout (joins DtypeAlignment — the -0.0 carve-out) + winograd-admission-budget-floor-routes-to-generalist (joins Dispatch — the amortization floor refuses to the generalist) + whole-tile-inbounds-hoisted-loader-fast-path (joins Dispatch — the constructor-time tile predicate) + identity-guarded-atomic-elision-packed-bool-word (joins Compute — the identity guard elides the RMW; the 5 count-neutral faces on their OWNERS); prior: Batch 409 +2 (Plan 408, the prism ternary residue) — prior: Batch 404 +4: windowed-parameter-nyi-gate-forces-full-work-fallback (joins Dispatch — the LEAD, the mlx #4927 NYI-gate law, Plan 403 / Research 438) + slice-operand-to-window-before-kernel (joins MemoryAccess — the decode operand reduction, home-validated in gemma4_cubecl) + dependency-version-known-wrong-window-refusal (joins DtypeAlignment — the version-gated known-wrong refusal) + fused-vjp-ungeneric-direction-falls-back-not-throw (joins Dispatch — the VJP direction dispatch); +2 count-neutral faces on their OWNERS (gqa-zero-stride += the stride-0 decode refusal; compiled-handle-key-completeness += the is_equivalent window face); prior: Batch 402 +2: verify-window-weight-load-amortization-exact (joins MemoryAccess — the W4 verify-window load-sharing law with the exactness contract, 0c7c3923, Plan 402 / Research 437) + splitk-reduce-consumed-in-place-by-consumer-kernel (joins Fusion — the reduce folded into its one narrow consumer, the ELIMINATION pole of the reduce axis); prior: Batch 400 +2: version-snapshot-reader-before-next-publisher + parked-waiters-release-off-worker (the mvm distill, Plan 400 / Research 435); prior: Batch 398 +8: the mlx-serve RETURN-VISIT delta, Plan 398 / Research 432 (ddalcu/mlx-serve @ 96311b26 MIT: io-gpu-preemption-dispatch-budget the LEAD joins Dispatch; constant-materializes-in-activation-dtype joins Compute; measured-round-cost-spec-controller joins AutotuneDispatch; the specdec gate cluster x3 + verify-width-named-scalars-supported-width-list join Dispatch; mxu-op-exactness-scoping joins DtypeAlignment; +16 count-neutral faces on their owners); prior: Batch 380 +1: the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta (expert-miss-computes-on-cpu-overlap-gpu-cache — the 8-GB tier's per-miss lane dispatcher joins MoeDispatchBackward: CPU-pool vs PCIe-copy free-first pricing with online-EMA prices, lazy block follow-up, compute-only misses take no slot; +3 count-neutral faces on their owners, F3 folded in-rule); prior: Batch 379 +3: the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429 (decode-attn-cache-rows-register-direct-occupancy-not-smem-tile + fp32-input-hi-lo-two-fp16-mma-columns + bytes-in-flight-concurrency-not-prefetch-ahead); prior: Batch 354 +3: the sgl-muse-mega code-cache + cross-step-routing distill, Plan 364 / Research 398 (launch-time-code-as-data-l2-warm — the kernel's OWN TEXT made L2-hot from the DATA side at launch GOAT lead: one 4-B probe load per 128-B line at the evict_last policy, loads only, re-warm EVERY launch, readers spread never split per-die, the host-bound ELF-relocation range + __noinline__ behind-the-body placement, the ELF-retype portability caveat + the same-L2-backing anti-regime in-rule; joins Dispatch) + dry-pass-icache-warm-before-real — the FINE SM-icache arm: the same instruction addresses executed effects-skipped on garbage in a wait window, the rolled-loop load-bearing, the code-footprint arm moved HERE from gpu_110 at the verdict's round 1 (joins Dispatch, mandatory in-rule compose adjudication vs K1) + speculative-expert-prefetch-prev-step-routing — C+ on the narrowed claim: the prev-step routing histogram fire-and-forget L2 prefetch under a POLICY budget during attention, residency-first tile list, the router stays authoritative, the four-family adjudication set gpu_31/gpu_39/gpu_79+B94+entries_35 in-rule, the host-HBM prior-art narrowing arXiv:2312.17238/arXiv:2401.14361 (joins MoeDispatchBackward); facebookresearch/sgl-muse-mega f009237d MIT; +1 count-neutral face on their OWNER (sentinel-readiness-over-separate-flag += the per-dtype empty arm + the alternating-copy reset); the C+ self-stamp entry DROPPED at authoring (no category slot; the %globaltimer deadline axis is B333/gpu_118's); fixtures 3/3 standalone-compiled AND executed BEFORE entry; T0 every quote byte-verified at the pin; prior: Batch 357 +2: the moeshift Apple-MoE-serving distill, Plan 367 / Research 401 (readiness-partitioned-expert-resident-missing-submit — the KNOWN-PENDING pole of the readiness-trust axis: pending ids as negative sentinels the kernel self-gates on, phase in the sign of one scalar arg, first-threadgroup inactive-column zero-fill, missing pass only after the demand-read completion, pending bytes never computed early; adjudicated both directions vs B337 compute-experts-before-router-lookup-fixup the OPTIMISTIC-SNAPSHOT pole, compose never merge; joins MoeDispatchBackward; + protected-tier-score-gated-admission DROP-ALLOWED B− — the two-tier admission gate + metadata-flip economy over ONE physical slot set, the decayed-demand core a B94 positive instance claimed boundary-only, joins MemoryAccess; davide-troiani/moeshift 2b1b3e87 MIT; +2 count-neutral faces on their OWNERS (rust_perf entries_21 metal-keepalive-residency-unwire += the FREQUENCY axis + the three-posture idle window; B94 decayed-frequency += prefetch-no-vote + the predict-only supply side); fixtures 9/9 standalone-compiled AND executed BEFORE entry; T0 every quote byte-verified at the pin; prior: Batch 345 +1: the LocalSR distill, Plan 357 / Research 389 (the accelerator-backend first-tile acceptance gate joins dispatch); prior: Batch 337 +5: the jitengine MLX/Metal distill, Plan 346 / Research 376 (E verify-parity-position-pure-grid (the grid = f(position) law + the PASS_M1 verify twin; 4-way genus adjudication) + N compiled-vs-eager-per-op-exactness-admission (per-op-class admission, per-pair check; the flint-m2 DETAILS:102 file attribution corrected) + G gdn-state-snapshot-per-position-verify-early-exit (the snapshots ARE the early-exit substrate; adversarial vs the journaling pole) + D command-buffer-declared-input-pacing (the declared-input lever vs the cap lever, compose) + H compute-experts-before-router-lookup-fixup (the device-side snapshot + miss-only rebuild; the one rule of the 7/8/9 trio) — skydiscover-ai/jitengine 2c34508d, Apache-2.0; +5 count-neutral faces on their OWNERS; C9 output-neutral-clock-keeper DROPPED (niche, serving lane-intel); fixtures 6/6 standalone-compiled AND executed BEFORE entry); prior: Batch 339 +4: the TriAttention mixed-precision-attention distill, Plan 348 (N tied-rotation-bilinear-invariance-quant-isotropy the GOAT lead + F diagonal-boundary-pair-o1-policy-storage (NEAR_V8 arm in-rule) + B deferred-correction-rides-rescale-periodic-flush + K lagrangian-shared-budget-policy-allocator suggestion-only; +5 count-neutral faces on their OWNERS gpu_136/gpu_106/gpu_104/gpu_94/gpu_37; TriAttention 805fae2c); prior: Batch 336 +5: the walk-23 B+ pair distill, Plan 345 (B chunked-argmax-strict-gt-tie-identical + A repeat-axis-aliased-index-arena + N load-time-decode-blind-transform-absorption, loopvq 38d5eff3; D graph-fallback-coverage-ladder + O i64-index-promote-before-stride-multiply, vllm-rlt 444638be; +1 count-neutral face on inner-loop-select-division-shift-mask-vgpr-pressure); prior: Batch 333 +2: the sgl-nvidia-mega distill, Plan 341 (E fail-stop-deadline-trap-bounded-cross-rank-wait + E peer-mailbox-rotation-depth-reader-residency-plus-one, sgl-nvidia-mega c396f2ab; +2 count-neutral rider faces gpu_20 + gpu_52); prior: Batch 323 +7: the 10-30i + 10-30j staged leads conversion, Plan 323 (N nan-preserving-select-over-fmaxf-in-scale-reductions + D banded-launch-order-shares-weight-tiles + L quant-block-keyed-index-space + A simdgroup-fragment-whole-store-generation-keyed + A stream-through-load-no-l1-allocate-once-read + B inner-loop-select-division-shift-mask-vgpr-pressure + L activation-layout-mirrors-weight-bit-serialism; +6 count-neutral rider faces gpu_99 x2 + gpu_140 B309 + gpu_111 + gpu_146 + gpu_51 + gpu_141 B310); prior: Batch 322 +3: the 10-30g + 10-30h staged leads conversion, Plan 322 (A checkpoint-boot-staged-upload-bounded-bytes + B boot-identity-hash-read-once, tensorfold 7fce15ce/618625fd; D vendor-intrinsic-staged-operands-by-value-scheduling-attribute, llama.cpp 792fcf4e #31341); prior: Batch 320 +4: the post-B319 staged remainder, Plan 320 (A immutable-operand-device-resident-per-buffer-type (llama.cpp fb59972) + N word-native-byte-pair-minifloat-conversion + B block-scaled-operand-declared-form-refusal-ladder + D plane-storage-barrier-scope-covers-global-exchange, all cubecl 07cd07a)
            "Batch 398 +8: the mlx-serve RETURN-VISIT delta, Plan 398 / Research 432 (ddalcu/mlx-serve @ 96311b26 MIT: io-gpu-preemption-dispatch-budget the LEAD joins Dispatch; constant-materializes-in-activation-dtype joins Compute; measured-round-cost-spec-controller joins AutotuneDispatch; the specdec gate cluster x3 + verify-width-named-scalars-supported-width-list join Dispatch; mxu-op-exactness-scoping joins DtypeAlignment; +16 count-neutral faces on their owners); prior: Batch 380 +1: the maya-inkling-mini moved-surface re-distill, Plan 397 / Research 429 §Delta (expert-miss-computes-on-cpu-overlap-gpu-cache — the 8-GB tier's per-miss lane dispatcher joins MoeDispatchBackward: CPU-pool vs PCIe-copy free-first pricing with online-EMA prices, lazy block follow-up, compute-only misses take no slot; +3 count-neutral faces on their owners, F3 folded in-rule); prior: Batch 379 +3: the maya-inkling-mini kernel_opt transcription, Plan 395 / Research 429 (decode-attn-cache-rows-register-direct-occupancy-not-smem-tile + fp32-input-hi-lo-two-fp16-mma-columns + bytes-in-flight-concurrency-not-prefetch-ahead); prior: Batch 354 +3: the sgl-muse-mega code-cache + cross-step-routing distill, Plan 364 / Research 398 (launch-time-code-as-data-l2-warm — the kernel's OWN TEXT made L2-hot from the DATA side at launch GOAT lead: the kernel's OWN TEXT made L2-hot from the DATA side at launch, one 4-B probe load per 128-B line at the evict_last policy, loads only, re-warm EVERY launch, readers spread never split per-die, the host-bound ELF-relocation range + __noinline__ behind-the-body placement, the ELF-retype portability caveat + the same-L2-backing anti-regime in-rule; joins Dispatch) + dry-pass-icache-warm-before-real — the FINE SM-icache arm: the same instruction addresses executed effects-skipped on garbage inside an existing wait window, the rolled-loop load-bearing, the code-footprint arm moved HERE from gpu_110 at the verdict's round 1 (joins Dispatch, mandatory in-rule compose adjudication vs K1) + speculative-expert-prefetch-prev-step-routing — C+ on the narrowed claim: the prev-step routing histogram fire-and-forget L2 prefetch under a POLICY budget during attention, residency-first tile list, the router stays authoritative, the four-family adjudication set gpu_31/gpu_39/gpu_79+B94+entries_35 in-rule, the host-HBM prior-art narrowing arXiv:2312.17238/arXiv:2401.14361 (joins MoeDispatchBackward); facebookresearch/sgl-muse-mega f009237d MIT; +1 count-neutral face on their OWNER (sentinel-readiness-over-separate-flag += the per-dtype empty arm + the alternating-copy reset); the C+ self-stamp entry DROPPED at authoring (no category slot; the %globaltimer deadline axis is B333/gpu_118's); fixtures 3/3 standalone-compiled AND executed BEFORE entry; T0 every quote byte-verified at the pin; prior: Batch 357 +2: the moeshift Apple-MoE-serving distill, Plan 367 / Research 401 (readiness-partitioned-expert-resident-missing-submit — the KNOWN-PENDING pole of the readiness-trust axis: pending ids as negative sentinels the kernel self-gates on, phase in the sign of one scalar arg, first-threadgroup inactive-column zero-fill, missing pass only after the demand-read completion, pending bytes never computed early; adjudicated both directions vs B337 compute-experts-before-router-lookup-fixup the OPTIMISTIC-SNAPSHOT pole, compose never merge; joins MoeDispatchBackward; + protected-tier-score-gated-admission DROP-ALLOWED B− — the two-tier admission gate + metadata-flip economy over ONE physical slot set, the decayed-demand core a B94 positive instance claimed boundary-only, joins MemoryAccess; davide-troiani/moeshift 2b1b3e87 MIT; +2 count-neutral faces on their OWNERS (rust_perf entries_21 metal-keepalive-residency-unwire += the FREQUENCY axis + the three-posture idle window; B94 decayed-frequency += prefetch-no-vote + the predict-only supply side); fixtures 9/9 standalone-compiled AND executed BEFORE entry; T0 every quote byte-verified at the pin; prior: Batch 345 +1: the LocalSR distill, Plan 357 / Research 389 (the accelerator-backend first-tile acceptance gate joins dispatch); prior: Batch 337 +5: the jitengine MLX/Metal distill, Plan 346 / Research 376 (E verify-parity-position-pure-grid (the grid = f(position) law + the PASS_M1 verify twin; 4-way genus adjudication) + N compiled-vs-eager-per-op-exactness-admission (per-op-class admission, per-pair check; the flint-m2 DETAILS:102 file attribution corrected) + G gdn-state-snapshot-per-position-verify-early-exit (the snapshots ARE the early-exit substrate; adversarial vs the journaling pole) + D command-buffer-declared-input-pacing (the declared-input lever vs the cap lever, compose) + H compute-experts-before-router-lookup-fixup (the device-side snapshot + miss-only rebuild; the one rule of the 7/8/9 trio) — skydiscover-ai/jitengine 2c34508d, Apache-2.0; +5 count-neutral faces on their OWNERS (topk-sampler-specialization-carries-general-tie-rule argpartition tie order, sentinel-readiness-over-separate-flag team counters never-compared, strided-loop-batched-prefetch-unroll-tail uint4 load-before-store POSITIVE INSTANCE, fewrow-mma-fragment-matvec-silicon-tiered-dispatch weight-size admission SOLO_MIN_BYTES, expert-cache-write-path-regime-gated recency-only refresh); C9 output-neutral-clock-keeper DROPPED (niche, serving lane-intel); fixtures 6/6 standalone-compiled AND executed BEFORE entry; T0 5/10 quotes exact as recorded (5 corrections carried: the r2 file flint-m2-not-qwen3.6-m2, the r4 tail wording, reuseaddr 'on the port', miss-only 'on the real slots', uint4 layers.metal-not-prelude); prior: Batch 339 +4: the TriAttention mixed-precision-attention distill, Plan 348 (N tied-rotation-bilinear-invariance-quant-isotropy the GOAT lead + F diagonal-boundary-pair-o1-policy-storage (NEAR_V8 arm in-rule) + B deferred-correction-rides-rescale-periodic-flush + K lagrangian-shared-budget-policy-allocator suggestion-only; +5 count-neutral faces on their OWNERS gpu_136/gpu_106/gpu_104/gpu_94/gpu_37; TriAttention 805fae2c; prior: Batch 336 +5: the walk-23 B+ pair distill, Plan 345 (B chunked-argmax-strict-gt-tie-identical + A repeat-axis-aliased-index-arena + N load-time-decode-blind-transform-absorption, loopvq 38d5eff3; D graph-fallback-coverage-ladder + O i64-index-promote-before-stride-multiply, vllm-rlt 444638be; +1 count-neutral face on inner-loop-select-division-shift-mask-vgpr-pressure; prior:Batch 333 +2: the sgl-nvidia-mega distill, Plan 341 (E fail-stop-deadline-trap-bounded-cross-rank-wait + E peer-mailbox-rotation-depth-reader-residency-plus-one, sgl-nvidia-mega c396f2ab; +2 count-neutral rider faces gpu_20 + gpu_52; prior: Batch 323 +7: the 10-30i + 10-30j staged leads conversion, Plan 323 (N nan-preserving-select-over-fmaxf-in-scale-reductions + D banded-launch-order-shares-weight-tiles + L quant-block-keyed-index-space + A simdgroup-fragment-whole-store-generation-keyed + A stream-through-load-no-l1-allocate-once-read + B inner-loop-select-division-shift-mask-vgpr-pressure + L activation-layout-mirrors-weight-bit-serialism; +6 count-neutral rider faces gpu_99 x2 + gpu_140 B309 + gpu_111 + gpu_146 + gpu_51 + gpu_141 B310; prior: Batch 322 +3: the 10-30g + 10-30h staged leads conversion, Plan 322 (A checkpoint-boot-staged-upload-bounded-bytes + B boot-identity-hash-read-once, tensorfold 7fce15ce/618625fd; D vendor-intrinsic-staged-operands-by-value-scheduling-attribute, llama.cpp 792fcf4e #31341); prior: Batch 320 +4: the post-B319 staged remainder, Plan 320 (A immutable-operand-device-resident-per-buffer-type (llama.cpp fb59972) + N word-native-byte-pair-minifloat-conversion + B block-scaled-operand-declared-form-refusal-ladder + D plane-storage-barrier-scope-covers-global-exchange, all cubecl 07cd07a)",
        );
    }

    #[test]
    fn expert_for_rule_reverse_lookup_works() {
        // Known rules → their owning expert index.
        assert_eq!(
            KernelExpertRouter::expert_for_rule("matvec-coalesce"),
            Some(0),
            "matvec-coalesce is in category A (idx 0)"
        );
        assert_eq!(
            KernelExpertRouter::expert_for_rule("online-softmax-streaming"),
            Some(5),
            "online-softmax-streaming is in category F (idx 5)"
        );
        assert_eq!(
            KernelExpertRouter::expert_for_rule("strength-reduce-mod-pow2"),
            Some(14),
            "strength-reduce-mod-pow2 is in category O (idx 14)"
        );
    }

    #[test]
    fn expert_for_rule_unknown_returns_none() {
        assert_eq!(
            KernelExpertRouter::expert_for_rule("nonexistent-rule"),
            None
        );
        assert_eq!(KernelExpertRouter::expert_for_rule(""), None);
    }

    #[test]
    fn route_then_lookup_yields_consistent_category() {
        // End-to-end: route → category → rules → expert_for_rule matches back.
        let router = KernelExpertRouter::new();
        let activity = build_activity(0.9, 0.0, 0.0, 0.0, 0.0, false, false, false); // → A
        let expert_idx = router.route(&activity);
        assert_eq!(expert_idx, 0, "large-M-only routes to A (idx 0)");
        let category = KernelExpertRouter::category_for_expert(expert_idx).unwrap();
        let rules = KernelExpertRouter::rules_for_expert(expert_idx);
        assert_ne!(rules, [] as [&str; 0]);
        // Reverse lookup of the first rule in the routed category should return
        // the same expert index.
        let first_rule = rules[0];
        let reverse = KernelExpertRouter::expert_for_rule(first_rule).unwrap();
        assert_eq!(
            reverse, expert_idx,
            "Plan 003: route→category→rules→expert_for_rule round-trip mismatch"
        );
        // Category display name should match the expert name.
        assert_eq!(category.as_str(), KERNEL_EXPERT_NAMES[expert_idx]);
    }

    // ════════════════════════════════════════════════════════════════════
    // Plan 004 — 8-dim activity vector + 15/15 reachability
    // ════════════════════════════════════════════════════════════════════

    #[test]
    fn build_activity_sets_flags_correctly() {
        // All shape axes + all flags off.
        let a = build_activity(0.5, 0.3, 0.8, 0.1, 0.2, false, false, false);
        assert_eq!(a, [0.5, 0.3, 0.8, 0.1, 0.2, 0.0, 0.0, 0.0]);
        // All flags on.
        let a = build_activity(0.0, 0.0, 0.0, 0.0, 0.0, true, true, true);
        assert_eq!(a, [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        // Mixed flags.
        let a = build_activity(0.9, 0.1, 0.0, 0.0, 0.0, false, true, false);
        assert_eq!(a[AXIS_M], 0.9);
        assert_eq!(a[AXIS_IS_FUSION], 1.0);
        assert_eq!(a[AXIS_IS_ATTENTION], 0.0);
        assert_eq!(a[AXIS_IS_IR_TRANSFORM], 0.0);
    }

    #[test]
    fn build_activity_dimension_matches_const() {
        let a = build_activity(0.0, 0.0, 0.0, 0.0, 0.0, false, false, false);
        assert_eq!(a.len(), ACTIVITY_DIM);
    }

    #[test]
    fn all_15_categories_reachable() {
        // Plan 004: with the 8-dim activity vector (operation-class axes added),
        // ALL 15 categories should be reachable. Plan 003 had 13/15 (C + O
        // unreachable); the is_fusion + is_ir_transform axes resolve both.
        let router = KernelExpertRouter::new();
        let mut reachable = std::collections::HashSet::new();
        // Coarse grid sweep: 5 values per dim × 8 dims = 390,625 points.
        // Covers shape axes [0..4] + operation-class axes [5..7].
        for &m in &[0.0, 0.25, 0.5, 0.75, 1.0] {
            for &n in &[0.0, 0.25, 0.5, 0.75, 1.0] {
                for &k in &[0.0, 0.25, 0.5, 0.75, 1.0] {
                    for &d in &[0.0, 0.25, 0.5, 0.75, 1.0] {
                        for &h in &[0.0, 0.25, 0.5, 0.75, 1.0] {
                            for &attn in &[0.0, 1.0] {
                                for &fus in &[0.0, 1.0] {
                                    for &ir in &[0.0, 1.0] {
                                        let idx = router.route(&[m, n, k, d, h, attn, fus, ir]);
                                        reachable.insert(idx);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(
            reachable.len(),
            NUM_KERNEL_EXPERTS,
            "Plan 004: expected all {NUM_KERNEL_EXPERTS} categories reachable, \
             got {}: missing = {:?}",
            reachable.len(),
            (0..NUM_KERNEL_EXPERTS)
                .filter(|i| !reachable.contains(i))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn per_category_canonical_routing() {
        // Each category has a canonical activity vector that routes to it.
        // This proves the router can distinguish all 15 categories — not just
        // that some grid point hits each (which could be coincidental).
        let router = KernelExpertRouter::new();
        let cases: [(KernelCategory, [f32; ACTIVITY_DIM]); NUM_KERNEL_EXPERTS] = [
            // Canonical activity vectors found via fine-grid max-margin search.
            // Each maximizes (target_score - max_other_score) over a 21^5×2^3 grid.
            (
                KernelCategory::MemoryAccess,
                build_activity(1.0, 0.05, 0.0, 0.0, 0.0, false, false, false),
            ),
            (
                KernelCategory::Compute,
                build_activity(0.0, 0.0, 1.0, 0.0, 0.0, false, false, false),
            ),
            (
                KernelCategory::Fusion,
                build_activity(0.0, 0.0, 0.0, 0.0, 0.0, false, true, false),
            ),
            (
                KernelCategory::Dispatch,
                build_activity(0.0, 0.0, 0.0, 0.0, 1.0, false, false, false),
            ),
            (
                KernelCategory::Parallelism,
                build_activity(0.3, 0.85, 0.0, 0.0, 1.0, false, false, false),
            ),
            (
                KernelCategory::FlashAttnTiling,
                build_activity(1.0, 1.0, 1.0, 0.0, 0.0, true, false, false),
            ),
            (
                KernelCategory::LinearAttnRecurrence,
                build_activity(0.0, 0.0, 0.05, 1.0, 0.0, true, false, false),
            ),
            (
                KernelCategory::MoeDispatchBackward,
                build_activity(0.5, 0.0, 0.85, 1.0, 0.0, false, false, false),
            ),
            (
                KernelCategory::NsaBlockSparse,
                build_activity(0.0, 1.0, 0.0, 0.0, 0.0, true, false, false),
            ),
            (
                KernelCategory::VarlenChunkedReduction,
                build_activity(1.0, 0.0, 0.0, 1.0, 0.0, false, false, false),
            ),
            (
                KernelCategory::AutotuneDispatch,
                build_activity(0.0, 0.0, 0.0, 1.0, 1.0, false, false, false),
            ),
            (
                KernelCategory::ConvGemmLayout,
                build_activity(0.25, 0.9, 0.0, 1.0, 0.0, false, false, false),
            ),
            (
                KernelCategory::KernelPolymorphism,
                build_activity(0.15, 0.9, 0.0, 0.95, 0.55, false, false, false),
            ),
            (
                KernelCategory::DtypeAlignment,
                build_activity(0.0, 0.0, 0.0, 1.0, 0.0, false, false, false),
            ),
            (
                KernelCategory::IrStrengthReduction,
                build_activity(0.0, 0.0, 0.0, 0.0, 0.0, false, false, true),
            ),
        ];
        for (expected_cat, activity) in cases {
            let expert_idx = router.route(&activity);
            let actual_cat = KernelExpertRouter::category_for_expert(expert_idx)
                .expect("routed expert must have a category");
            assert_eq!(
                actual_cat, expected_cat,
                "canonical activity for {expected_cat:?} routed to {actual_cat:?} (expert {expert_idx}), \
                 activity = {activity:?}"
            );
        }
    }

    #[test]
    fn routed_heal_narrows_candidates_and_drafts_valid_fix() {
        // Verify the Plan 003/004 composition: route → narrow → draft.
        // This is the automated test behind the `kernel_opt_demo` example —
        // it asserts the composition works, not just that it prints.
        use crate::domains::kernel_opt::corpus::build_kernel_seed_corpus;
        use crate::drafter::TernaryDrafter;

        let router = KernelExpertRouter::new();
        let corpus = build_kernel_seed_corpus();

        // Route a flash-attention signature → expert F (idx 5).
        let activity = build_activity(1.0, 1.0, 1.0, 0.0, 0.0, true, false, false);
        let expert = router.route(&activity);
        let category = KernelExpertRouter::category_for_expert(expert)
            .expect("routed expert must have a category");
        assert_eq!(
            category,
            KernelCategory::FlashAttnTiling,
            "flash-attn signature should route to F, got {category:?}"
        );

        // Narrow candidates to the routed category.
        let rule_ids = KernelExpertRouter::rules_for_expert(expert);
        let candidates: Vec<_> = corpus
            .entries
            .iter()
            .filter(|e| rule_ids.contains(&e.rule_id.as_str()))
            .cloned()
            .collect();

        // The narrowed set must be smaller than the full corpus.
        assert!(
            candidates.len() < corpus.entries.len(),
            "narrowed set ({}) should be smaller than full corpus ({})",
            candidates.len(),
            corpus.entries.len()
        );
        assert!(!candidates.is_empty(), "narrowed set should not be empty");

        // Draft a fix from the narrowed set.
        let mut drafter = TernaryDrafter::fallback();
        let rule_id = &candidates[0].rule_id;
        let buggy = &candidates[0].ref_shape;
        let fix = drafter.draft_fix(rule_id, buggy, &candidates);
        assert!(
            fix.is_some(),
            "drafter should produce a fix from narrowed candidates"
        );

        // The drafted fix must come from the narrowed category.
        let result = fix.unwrap();
        let matching = candidates.iter().any(|c| c.opt_pattern == result.code);
        assert!(
            matching,
            "drafted fix must come from the narrowed candidate set"
        );
    }

    #[test]
    fn routed_heal_narrowing_is_category_scoped() {
        // Verify that routing to different categories produces different
        // candidate sets — the router actually discriminates.
        use crate::domains::kernel_opt::corpus::build_kernel_seed_corpus;

        let router = KernelExpertRouter::new();
        let corpus = build_kernel_seed_corpus();

        // Route to category A (memory access) — high M only.
        let activity_a = build_activity(0.9, 0.05, 0.0, 0.0, 0.0, false, false, false);
        let expert_a = router.route(&activity_a);
        let rules_a = KernelExpertRouter::rules_for_expert(expert_a);

        // Route to category O (IR strength reduction) — is_ir_transform flag.
        let activity_o = build_activity(0.0, 0.0, 0.0, 0.0, 0.0, false, false, true);
        let expert_o = router.route(&activity_o);
        let rules_o = KernelExpertRouter::rules_for_expert(expert_o);

        // Different experts.
        assert_ne!(
            expert_a, expert_o,
            "memory-access vs IR-strength-reduction should route to different experts"
        );

        // Different rule sets.
        assert_ne!(
            rules_a, rules_o,
            "different experts should have different rule sets"
        );

        // Both must have non-empty rule sets in the corpus.
        let candidates_a: Vec<_> = corpus
            .entries
            .iter()
            .filter(|e| rules_a.contains(&e.rule_id.as_str()))
            .collect();
        let candidates_o: Vec<_> = corpus
            .entries
            .iter()
            .filter(|e| rules_o.contains(&e.rule_id.as_str()))
            .collect();
        assert!(
            !candidates_a.is_empty(),
            "category A should have corpus rules"
        );
        assert!(
            !candidates_o.is_empty(),
            "category O should have corpus rules"
        );

        // No overlap — categories partition the corpus.
        let overlap: Vec<_> = rules_a.iter().filter(|r| rules_o.contains(r)).collect();
        assert!(
            overlap.is_empty(),
            "categories A and O should not share rules (found: {overlap:?})"
        );
    }
}
