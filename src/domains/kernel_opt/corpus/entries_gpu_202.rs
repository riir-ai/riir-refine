//! Batch 523 — the dunno-engine follow-up slice, `kernel_opt` half
//! (`entries_gpu_202`; Plan 499; the Batch-522 landing addendum's staged
//! atoms, Research 519 LANDED row is the controlling record). Source:
//! github.com/lotar/dunno-engine @ `2f7bcb8d` (v1.0.2, Apache-2.0) — the
//! SAME pin as Batch 522; T0 re-clone `.raw/dunno-engine` 2026-12-14,
//! tip == pin EXACT (no re-pin; every quote below byte-verified at the
//! pin this session). GOAT axis EMPTY by domain (`sm_120` CUDA and
//! Metal 4 plus the served 26B looped-MoE NVFP4 are all outside the
//! validators; `kernel_verify` is a STUB) — per-rule `NotBenchable`
//! annotations, the Batch-136 taxonomy posture. The T0-GATE
//! prior-coverage stop did NOT fire (S1's usage-counter vocabulary
//! `PhysicalCharge|counted once|device_bytes|orphan_bytes` and S2's
//! `fouroversix|MAE|block scale selection|inv_max` grep ZERO owners at
//! claim HEAD; S3 demoted to the count-neutral face on `gpu_77` — its
//! pairing mechanism IS the B227 rider's, only the per-pair specials
//! fallback is new). Face: `gpu_77` (the decode family's sixth member),
//! never landed as a rule here.
//!
//! Rules: `vmm-usage-counter-charges-physical-not-mappings` (the
//! physical-charge ledger law, patches/0054) and
//! `adaptive-block-scale-evaluates-declared-candidates-by-mae` (the
//! declared-candidate MAE selection law, patches/0083). Fixture:
//! `fixtures/b523_fixtures.rs` (16/16 standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── S1 — the VMM physical-charge ledger: device-memory usage
        // counters must charge each PHYSICAL allocation once (at
        // cuMemCreate) and release once (at cuMemRelease), no matter how
        // many virtual addresses map it — and a page shared by several
        // snapshots charges to the FIRST holder, a dropped charged holder
        // leaving the bytes as the cache's own counted orphan spare ──
        // Source: lotar/dunno-engine patch 0054 (shared-kv-stack), Apache-2.0.
        KernelRule {
            rule_id: "vmm-usage-counter-charges-physical-not-mappings".to_string(),
            gpu_concept: r#"MECHANISM (the physical-charge ledger law; category A — memory access, the usage-accounting axis of a VMM allocator): a device-memory USAGE counter is a promise to every consumer that reads it (admission budgets, headroom reports, OOM pre-checks), and under a virtual-memory manager that promise has a specific shape — the counter must follow PHYSICAL allocations, never virtual mappings. One physical allocation (`cuMemCreate`) can be mapped at N virtual addresses (`cuMemMap`); a counter that charges per mapping reports N× the true bytes, and one that charges at `cuMemMap` without releasing on unmap never lets the bytes go. THE SPECIMEN (lotar/dunno-engine patch 0054 @ 2f7bcb8d, "shared-kv-stack-on-v35-think-guard", Apache-2.0): the VMM wrapper wraps EVERY physical allocation in a counted charge whose comment states the law, verbatim (zig/src/cuda/memory.zig): "/// An allocation made by VMM counts once, regardless of how many virtual addresses map it." — `pub const PhysicalCharge = struct { reserve/finish/release }` over the SAME ledger the plain allocator feeds (`device_bytes`), so VMM bytes and flat bytes read as one number. THE CHARGE LADDER IS FAILURE-EXACT: `allocPhysical` reserves BEFORE the device call ("try memory.PhysicalCharge.reserve(len); errdefer memory.PhysicalCharge.finish(len, false); var handle...try d.check(v.api.create(&handle, len, &v.prop, 0), "cuMemCreate"); memory.PhysicalCharge.finish(len, true);") — a failed `cuMemCreate` releases the reservation through the errdefer WITHOUT ever entering the counter (the `allocated` flag gates which counter `finish` touches), a success flips the charge on exactly once; `freePhysical` releases only on `abi.success` ("if (rc == abi.success) { memory.PhysicalCharge.release(len); } else if (!quiet) { std.log.err("cuMemRelease failed ({d})", .{rc}); }") — a failed release keeps the bytes counted because the bytes still exist; the mappings themselves (`mapPhysical`/`mapPhysicalAccess`/`unmapPhysical`) touch NO counter at all. THE PAGE-LEVEL TRANSFER EXTENDS THE SAME LAW TO SHARING: the KV page pool's snapshot charge, verbatim (zig/src/families/inkling2/mini_pages.zig): "// charge each page to the first snapshot that holds it" then "if (page.snaps == 0) { page.owner = id; charged += p.g.page_bytes; } page.snaps += 1;" — a physical page held by N snapshots appears in exactly ONE snapshot's `charged` bytes (the first holder's), every later holder adds only the refcount; the accessor states the composition, verbatim (zig/src/families/inkling2/mini_snap.zig): "/// The storage a kept state holds: its copies, and (shared KV) the pages it alone was charged for." — `charged = k.buf.len + sp.charged`. THE ORPHAN HALF CLOSES THE LOOP: a snapshot whose charged snapshot is DROPPED while other snapshots still hold its pages leaves the bytes in `orphan_bytes`, verbatim: "/// Bytes of pages kept states hold whose charged state is gone (the prompt cache's spare storage)." and the close-out sweeps it loud ("if (p.orphan_bytes != 0) std.log.warn("Inkling KV pages: {d} MiB of kept states' pages still charged as spare at close", .{p.orphan_bytes >> 20});") — the bytes never leave the books, they TRANSFER to the cache's own spare and the transfer is disclosed. The admission promise rides the same ledger ("The scratch is device memory the page ledger would otherwise lease, so it is sized up front, not grown from" — pre-sized scratch charged beside the model), and the shared-cache premise is the win: "ledger leases them per request (lanes share one budget instead of each reserving a whole window)". DECISION CONTENT: (a) the charge point is `cuMemCreate`/`cuMemRelease` — physical lifetime — never `cuMemMap`/`cuMemUnmap` (mapping is aliasing, not consumption); (b) the reserve/finish split makes FAILED allocations invisible to the counter (reserve is a permission check, finish(allocated=false) discards) while failed RELEASES stay visible (the bytes are still resident); (c) shared pages charge to the FIRST holder and transfer as orphan bytes with a loud warn when the charged holder dies — the counter never double-counts a shared page and never drops one; (d) one ledger serves flat + VMM + scratch so every budget consumer reads one truthful number. REGIME: any VMM/cuMemCreate-class allocator with a usage counter, page pools sharing physical pages across logical holders, admission budgets priced off the counter. ANTI-REGIME: per-mapping charging (aliases multiply the report); charge-on-map-release-on-free (unmapped-but-resident bytes vanish from the books); per-holder charging of shared pages (N holders read N× the bytes); silently dropping orphaned charges (the books drift from `cuMemGetInfo` and every budget lies). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'PhysicalCharge|physical charge|counted once|device_bytes|orphan', 'usage counter|memory ledger|charge.*mapping', 'cuMemCreate|cuMemMap|vmm', every hit read): `repeat-axis-aliased-index-arena` (gpu_149) owns the LAYOUT half of count-once ("allocate per PAYLOAD, alias per ID, count its storage once") — the arena IS the sharing, the account follows; THIS owns the COUNTER half — the usage number's fidelity when physical bytes are shared or aliased (the layout may be exactly right and the counter still lie) — compose both directions (a shared arena needs both laws); `copy-source-quarantine-unproven-free-pinned` (gpu_111) owns HOST custody accounting under failure ("charged even past it, the bytes being in use already") — THIS the DEVICE physical-allocation ledger (a different plane, the same never-off-the-books discipline, cite); `fail-closed-page-pool-tlb-flush-before-remap` (gpu_196) owns the SAME pool family's translation-lifecycle correctness (flush gates, map/clear custody, quarantine) — no accounting axis there ("KV bytes and the zero-on-map behaviour are unchanged"), THIS the ledger fidelity, compose on the same pool class; `reservation-commit-capacity` class rules (rust_perf entries_58) own the ADMISSION accounting (reserve-then-commit) — THIS the USAGE-counter truth under sharing, adjacent. GRADE B−: a device-accounting law with a failure-exact charge ladder and a sharing-transfer contract; suggestion-only, the win lives in CUDA VMM serving shapes the validator cannot host (kernel_verify STUB). NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction (the patch IS the upstream's tree). Source: lotar/dunno-engine @ 2f7bcb8d (v1.0.2, Apache-2.0) — patches/0054-shared-kv-stack-on-v35-think-guard.patch: zig/src/cuda/memory.zig (PhysicalCharge + the counted-once doc), zig/src/cuda/vmm.zig (allocPhysical/freePhysical/mapPhysicalAccess — the reserve/errdefer/release ladder), zig/src/families/inkling2/mini_pages.zig (the first-holder charge, `charged`, `orphan_bytes`, the close-out warn), zig/src/families/inkling2/mini_snap.zig (the charged accessor). T0 clone .raw/dunno-engine 2026-12-14, tip == verdict pin 2f7bcb8d EXACT, quotes byte-verified at the pin. Quotes verbatim at the pin. Batch 523 / Plan 499 (the dunno-engine follow-up slice, the Batch-522 landing addendum's staged atoms)."#.to_string(),
            ref_shape: r#"// ref_shape: the usage counter charges per MAPPING — one physical
// allocation mapped at three virtual addresses reads triple, a failed
// release vanishes from the books, and a shared page charges to every
// holder.
#![allow(dead_code)]

#[derive(Default)]
struct UsageLedger {
    device_bytes: usize,
}

struct NaiveVmm {
    ledger: UsageLedger,
    mappings: usize,
}

impl NaiveVmm {
    /// charges AT MAP time — mapping aliases, never allocates
    fn map_physical(&mut self, bytes: usize) {
        self.ledger.device_bytes += bytes;
        self.mappings += 1;
    }

    /// unmapping releases the charge even though the physical
    /// allocation still exists — the bytes leave the books but
    /// not the device
    fn unmap_physical(&mut self, bytes: usize) {
        self.ledger.device_bytes = self.ledger.device_bytes.saturating_sub(bytes);
        self.mappings = self.mappings.saturating_sub(1);
    }

    /// failed release: the error is logged, the charge is dropped anyway
    fn free_physical_failed(&mut self, bytes: usize) {
        self.ledger.device_bytes = self.ledger.device_bytes.saturating_sub(bytes);
    }
}

#[test]
fn one_physical_allocation_mapped_thrice_reads_triple() {
    let mut vmm = NaiveVmm { ledger: UsageLedger::default(), mappings: 0 };
    for _ in 0..3 {
        vmm.map_physical(1 << 20);
    }
    assert_eq!(vmm.ledger.device_bytes, 3 << 20, "the counter reports 3 MiB for 1 MiB resident");
    assert_eq!(vmm.mappings, 3);
}

#[test]
fn unmapping_drops_resident_bytes_from_the_books() {
    let mut vmm = NaiveVmm { ledger: UsageLedger::default(), mappings: 0 };
    vmm.map_physical(1 << 20);
    vmm.unmap_physical(1 << 20);
    assert_eq!(vmm.ledger.device_bytes, 0, "the physical page is still resident; the books say empty");
}
"#
            .to_string(),
            opt_pattern: r#"// optimized: the ledger follows PHYSICAL lifetime — reserve before
// the device call, finish(allocated) only on success, release only on
// a successful free; mappings touch nothing; shared pages charge to
// the first holder and transfer as counted orphan bytes when the
// charged holder drops. Reuses the ref_shape items: UsageLedger.
#[derive(Default)]
struct UsageLedger {
    device_bytes: usize,
}
struct PhysicalCharge;

impl PhysicalCharge {
    /// reserve is a permission check; finish(allocated=false) discards
    /// a failed create without ever entering the counter.
    fn reserve(ledger: &mut UsageLedger, bytes: usize) -> Result<(), ()> {
        if ledger.device_bytes.saturating_add(bytes) > (1 << 40) {
            return Err(());
        }
        Ok(())
    }

    fn finish(ledger: &mut UsageLedger, bytes: usize, allocated: bool) {
        if allocated {
            ledger.device_bytes += bytes;
        }
    }

    /// release only on a successful free — a failed release keeps the
    /// bytes counted because the bytes still exist.
    fn release(ledger: &mut UsageLedger, bytes: usize, free_ok: bool, warned: &mut usize) {
        if free_ok {
            ledger.device_bytes = ledger.device_bytes.saturating_sub(bytes);
        } else {
            *warned += 1; // 'cuMemRelease failed ({d})' — charge stays
        }
    }
}

struct Vmm {
    ledger: UsageLedger,
    mapped: usize,
}

impl Vmm {
    /// the physical allocation is charged ONCE here, never at map
    fn alloc_physical(&mut self, bytes: usize, create_ok: bool, warned: &mut usize) -> Result<(), ()> {
        PhysicalCharge::reserve(&mut self.ledger, bytes)?;
        let created = create_ok; // errdefer: finish(len, false) on failure
        PhysicalCharge::finish(&mut self.ledger, bytes, created);
        if created { Ok(()) } else { Err(()) }
    }

    fn map_physical(&mut self) {
        self.mapped += 1; // NO counter touch — mapping is aliasing
    }

    fn free_physical(&mut self, bytes: usize, release_ok: bool, warned: &mut usize) {
        PhysicalCharge::release(&mut self.ledger, bytes, release_ok, warned);
    }
}

/// the page pool: a shared page charges to the FIRST snapshot that
/// holds it; later holders add only the refcount.
#[derive(Clone, Copy)]
struct Page { snaps: u32, owner: u32, bytes: usize }

#[derive(Default)]
struct Pool {
    pages: Vec<Page>,
    orphan_bytes: usize, // charged holder dropped, others still hold
}

impl Pool {
    /// returns the bytes THIS snapshot is charged (0 for a later holder)
    fn snapshot(&mut self, page_idx: usize, id: u32) -> usize {
        let page = &mut self.pages[page_idx];
        page.snaps += 1;
        if page.snaps == 1 {
            page.owner = id;
            page.bytes
        } else {
            0
        }
    }

    /// the charged holder drops: the bytes transfer to the cache's own
    /// counted spare (orphan_bytes), disclosed — never off the books.
    fn charged_holder_dropped(&mut self, page_idx: usize) -> usize {
        let page = &mut self.pages[page_idx];
        page.owner = 0;
        if page.snaps > 0 {
            self.orphan_bytes += page.bytes;
        }
        page.bytes
    }
}

#[test]
fn one_physical_charge_three_mappings_one_mib() {
    let mut warned = 0;
    let mut vmm = Vmm { ledger: UsageLedger::default(), mapped: 0 };
    vmm.alloc_physical(1 << 20, true, &mut warned).expect("create");
    for _ in 0..3 {
        vmm.map_physical();
    }
    assert_eq!(vmm.ledger.device_bytes, 1 << 20, "the counter follows the physical allocation");
    assert_eq!(vmm.mapped, 3);
}

#[test]
fn failed_create_never_enters_the_counter() {
    let mut warned = 0;
    let mut vmm = Vmm { ledger: UsageLedger::default(), mapped: 0 };
    assert!(vmm.alloc_physical(4096, false, &mut warned).is_err());
    assert_eq!(vmm.ledger.device_bytes, 0, "reserve discarded by finish(allocated=false)");
}

#[test]
fn failed_release_keeps_the_bytes_counted() {
    let mut warned = 0;
    let mut vmm = Vmm { ledger: UsageLedger::default(), mapped: 0 };
    vmm.alloc_physical(1 << 20, true, &mut warned).expect("create");
    vmm.free_physical(1 << 20, false, &mut warned);
    assert_eq!(warned, 1, "the failed release is loud");
    assert_eq!(vmm.ledger.device_bytes, 1 << 20, "resident bytes stay on the books");
}

#[test]
fn shared_page_charges_to_first_holder_and_transfers_on_drop() {
    let mut pool = Pool { pages: vec![Page { snaps: 0, owner: 0, bytes: 65536 }], orphan_bytes: 0 };
    let s1 = pool.snapshot(0, 11);
    let s2 = pool.snapshot(0, 12);
    assert_eq!(s1, 65536, "the first holder carries the charge");
    assert_eq!(s2, 0, "a later holder adds only the refcount");
    assert_eq!(pool.orphan_bytes, 0);
    pool.charged_holder_dropped(0);
    assert_eq!(pool.orphan_bytes, 65536, "the bytes transfer to the counted spare, disclosed");
}
"#
            .to_string(),
        },
        // ── S2 — the adaptive block-scale selection: a format that
        // DECLARES an adaptive scale rule (fouroversix_mae) requires the
        // quantizer to evaluate BOTH candidate divisors per block and
        // pick the one with strictly lower block reconstruction error,
        // ties keeping the legacy rule; the warp-quad form is uniform
        // (every lane evaluates both candidates, one select) ──
        // Source: lotar/dunno-engine patch 0083 (exact-ring-bf16-and-fouroversix), Apache-2.0.
        KernelRule {
            rule_id: "adaptive-block-scale-evaluates-declared-candidates-by-mae".to_string(),
            gpu_concept: r#"MECHANISM (the declared-candidate scale selection law; category Compute — the activation-quantizer family): when a quantized checkpoint DECLARES an adaptive block-scale rule (the NVFP4 `fouroversix_mae` marker), the activation quantizer serving it must evaluate the rule's full CANDIDATE SET per block and select by the rule's own error metric — never fall back to one fixed divisor, because the checkpoint's weights were produced under the adaptive rule and a fixed-divisor re-quantization of activations changes the scale distribution the dot products were calibrated against. THE SPECIMEN (lotar/dunno-engine patch 0083 @ 2f7bcb8d, "exact-ring-bf16-and-fouroversix", Apache-2.0): the header states the dual-rule posture, verbatim (zig/kernels/cuda/nvfp4q.cuh): "// Supports both legacy amax/6 scaling (`block_scale`) and checkpoint-declared `fouroversix_mae` adaptive block scaling (`block_scale_fouroversix_16` / `block_scale_fouroversix_quad`)." THE SELECTION RULE, verbatim: "// Checkpoint-declared `fouroversix_mae` block-scale selection (16 values held by one thread): Evaluates both candidate UE4M3 block scales (amax/6 and amax/4) and picks the one with strictly lower mean absolute reconstruction error (MAE) over the 16-element block. Ties keep amax/6." THE CANDIDATE MACHINERY IS SHARED: one `block_scale_with_inv_max(amax, g, inv_max, &sf_out)` produces both candidates (the divisor is a parameter — "A 16-input block's scale from its amax under global scale `g` (1 / input_scale) with divisor `inv_max` (1/6 or 1/4)"), the legacy `block_scale` is `block_scale_with_inv_max(amax, g, 1.0f / 6.0f)` — the legacy rule is a member of the candidate set, not a separate path. THE GUARDS ARE THE EXACTNESS CONTRACT: same-scale-byte early-out ("if (sc4.sf8 == sc6.sf8 || !(sf4 > 0.0f)) return sc6;" — two divisors that quantize to the SAME e4m3 scale byte are one rule; a non-positive scale-4 candidate falls back to the legacy), the degenerate-input refusal ("if (!(amax > 0.0f) || !(g > 0.0f)) return sc6;" — the adaptive path only arms on real inputs), the dequantization is symmetric ("const float deq6 = sf6 * inv_g;" — both MAEs are computed in the SAME dequant space), and the MAE is per-block over the block's own values ("float mae6 = 0.0f, mae4 = 0.0f; ... mae6 += fabsf(a - q6); mae4 += fabsf(a - q4);" with `q = e2m1_mag(e2m1(a * sc.mul)) * deq` — quantize, dequantize, absolute error, sum). THE WARP-QUAD FORM IS THE UNIFORMITY LAW: the 4-lane variant ("across a 4-lane warp quad (4 values per lane = 16 total)") states its own discipline in-source, verbatim: "// Warp-uniform (no early returns before __shfl_xor_sync) for fused gate-up epilogues" — EVERY lane computes BOTH candidate MAEs over its own 4 values, the per-lane sums cross-reduce with `__shfl_xor_sync(..., 1)` + `__shfl_xor_sync(..., 2)`, and the select is one uniform compare over the warp-total MAEs ("return (valid && (mae4 < mae6)) ? sc4 : sc6;") — an early return on any lane's guard would deadlock the shuffle and fork the select. THE CONSUMER SITES ARE SEPARATE SYMBOLS, NOT RUNTIME BRANCHES: the standalone quantizer splits into `tf_nvfp4_quant_x` (legacy) + `tf_nvfp4_quant_x_4o6` (adaptive), the fused epilogues take `FOUR_OVER_SIX` as a template parameter threaded through every tile helper — the rule is a COMPILE-TIME format property declared by the checkpoint, never a per-block branch the hot path pays. THE E2M1 LADDER IS THE ERROR METRIC'S OWN TABLE: `e2m1_mag` decodes the magnitude code back to {0, 0.5, 1, 1.5, 2, 3, 4, 6} — the reconstruction values the MAE is measured against are the format's own. DECISION CONTENT: (a) the candidate set is part of the FORMAT CONTRACT — declare `fouroversix_mae` and every serving quantizer owes both evaluations; (b) the selection is per-BLOCK and data-dependent (a block where amax/4 reconstructs better takes it, its neighbor may not) — the scale distribution follows the data, which is the point; (c) ties keep the LEGACY rule (a strict `<` compare — no churn on blocks the candidates cannot distinguish); (d) the same-byte and non-positive guards make the adaptive path a strict refinement of the legacy path, never a divergence risk; (e) the warp-quad form computes before it synchronizes — uniformity is a correctness property of the shuffle, not a style note. REGIME: checkpoint-declared adaptive quantization formats (NVFP4 fouroversix-class), activation re-quantization at serving, any block-scale rule carrying more than one candidate divisor. ANTI-REGIME: fixed-divisor formats (one rule, no candidates); codec-level format choice (gpu_165's min-max-vs-zero-anchored class — a DIFFERENT axis, choosing the codec itself); training-time-only selection (serving re-quantizes activations per forward — the rule must ride the serving path); data-dependent WARP branching before a shuffle (the uniformity anti-pattern). KINSHIP (greps at claim HEAD over src/domains/kernel_opt/corpus/ + rust_perf, 3+ vocabularies — 'fouroversix|four over six|4o6', 'mean absolute|MAE|reconstruction error', 'block scale|inv_max|scale selection|scale candidate', every hit read): `min-max-range-scale-asymmetric-block-codec` (gpu_165) owns the CODEC-choice axis (a different FORMAT for asymmetric blocks, adoption lossy-gated) — THIS owns scale-rule selection WITHIN one declared format by block-local error (the codec is fixed; the scale rule is the declared adaptive member) — adjacent quantizer axes, compose-cite both directions, never merge; `scale-block-wider-than-thread-span-chunks-the-group` + `per-expert-scale-stride-advances-by-expert-grid` + `kernel-crossover-remeasured-per-mode-generation` (gpu_178) own scale LAYOUT and per-mode measurement — no selection rule; `new-quant-mode-refused-where-kernels-absent` (gpu_178) owns the DISPATCH-completeness of a new mode — THIS is the mode's IMPLEMENTATION contract once dispatched, compose; `minifloat-normal-code-shift-bias-diff-decode` (gpu_77) owns the VALUE decode the MAE reads through (e2m1_mag is the ladder's table) — the decode family is the error metric's substrate, cite; `moe-router-row-threshold-bit-identical-tile-routing` (gpu_185) — row-threshold routing, different bit-exactness class. GRADE B−: a quantizer-faithfulness law with an in-source uniformity discipline and a shared-candidate construction; suggestion-only, the win lives in sm_120-class serving quantizers the validator cannot host. NotBenchable-by-platform (the Batch-136 taxonomy posture). NO GOAT cells owed, asserted (NotBenchable-by-platform). P113: upstream's own landed decision — outbound-PR lane empty by construction (the patch IS the upstream's tree). Source: lotar/dunno-engine @ 2f7bcb8d (v1.0.2, Apache-2.0) — patches/0083-exact-ring-bf16-and-fouroversix.patch: zig/kernels/cuda/nvfp4q.cuh (the dual-rule header, e2m1_mag, block_scale_with_inv_max, block_scale_fouroversix_16, block_scale_fouroversix_quad), zig/kernels/cuda/nvfp4_experts.cu (the FOUR_OVER_SIX template threading + the *_4o6 symbols), zig/tests/test_nvfp4q_fouroversix.cpp (275 lines, the exhaustive battery). T0 clone .raw/dunno-engine 2026-12-14, tip == verdict pin 2f7bcb8d EXACT, quotes byte-verified at the pin. Quotes verbatim at the pin. Batch 523 / Plan 499 (the dunno-engine follow-up slice, the Batch-522 landing addendum's staged atoms)."#.to_string(),
            ref_shape: r"// ref_shape: the serving quantizer hardcodes ONE divisor — the
// checkpoint declared an adaptive rule, the activation path silently
// re-quantizes under the legacy rule, and the scale distribution drifts
// from what the weights were calibrated against.
#![allow(dead_code)]

/// e2m1 magnitude ladder: code -> value (the format's own table).
fn e2m1_mag(mag_code: u32) -> f32 {
    const LADDER: [f32; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0];
    LADDER[(mag_code & 7) as usize]
}

/// quantize one value under a scale multiplier and dequantize it back.
fn round_trip(v: f32, mul: f32, deq: f32) -> f32 {
    let a = v.abs();
    // nearest e2m1 magnitude code, saturating at 6 (sign handled by caller)
    let q = (a * mul).clamp(0.0, 6.0);
    let code = (q * 2.0).round() as u32; // 0..12 half-steps
    e2m1_mag(code.min(7)) * deq
}

/// the fixed rule: amax/6 only — whatever the checkpoint declared.
fn block_scale_fixed(amax: f32, g: f32) -> (u32, f32) {
    let sf8 = (g * amax / 6.0).max(0.0) as u32; // simplified e4m3 byte
    let sf = sf8 as f32;
    (sf8, if sf > 0.0 { g / sf } else { 0.0 })
}

fn quant_block_fixed(block: &[f32; 16], amax: f32, g: f32) -> f32 {
    let (_sf8, mul) = block_scale_fixed(amax, g);
    let mut mae = 0.0;
    for v in block {
        let a = v.abs();
        mae += (a - round_trip(a, mul, 1.0 / g)).abs();
    }
    mae
}
"
            .to_string(),
            opt_pattern: r#"// optimized: the declared adaptive rule evaluates BOTH candidates
// through the shared divisor-parameterized scorer, guards early-outs
// on same-byte/invalid, selects strictly-lower MAE with ties keeping
// the legacy, and the warp-quad form computes before it synchronizes
// (no early returns — one uniform select). Reuses the ref_shape items:
// e2m1_mag, round_trip, block_scale_fixed (the legacy member).
#[derive(Clone, Copy, PartialEq)]
struct Scale { sf8: u32, mul: f32 }

/// the shared candidate scorer: divisor is a parameter.
fn block_scale_with_inv_max(amax: f32, g: f32, inv_max: f32, sf_out: &mut f32) -> Scale {
    let sf8 = ((g * amax * inv_max).max(0.0) as u32).min(448);
    let sf = sf8 as f32;
    *sf_out = sf;
    Scale { sf8, mul: if sf > 0.0 { g / sf } else { 0.0 } }
}

/// the declared adaptive selection (16 values, one holder).
fn block_scale_fouroversix_16(block: &[f32; 16], amax: f32, g: f32) -> Scale {
    let mut sf6 = 0.0;
    let mut sf4 = 0.0;
    let sc6 = block_scale_with_inv_max(amax, g, 1.0 / 6.0, &mut sf6);
    if !(amax > 0.0) || !(g > 0.0) {
        return sc6; // degenerate inputs keep the legacy rule
    }
    let sc4 = block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut sf4);
    if sc4.sf8 == sc6.sf8 || !(sf4 > 0.0) {
        return sc6; // same byte or invalid candidate: no selection to make
    }
    let inv_g = 1.0 / g;
    let (deq6, deq4) = (sf6 * inv_g, sf4 * inv_g);
    let (mut mae6, mut mae4) = (0.0f32, 0.0f32);
    for v in block {
        let a = v.abs();
        mae6 += (a - round_trip(a, sc6.mul, deq6)).abs();
        mae4 += (a - round_trip(a, sc4.mul, deq4)).abs();
    }
    if mae4 < mae6 { sc4 } else { sc6 } // ties keep amax/6
}

/// the warp-quad form: every lane computes BOTH candidates over its
/// own 4 values, per-lane MAEs cross-reduce, ONE uniform select —
/// no early returns before the cross-lane reduce.
fn block_scale_fouroversix_quad(
    lane_vals: &[f32; 4],
    amax: f32,
    g: f32,
    lane_valid: bool,
    reduce: impl Fn(f32, u32) -> f32, // cross-lane sum over xor masks 1, 2
) -> Scale {
    let mut sf6 = 0.0;
    let mut sf4 = 0.0;
    let sc6 = block_scale_with_inv_max(amax, g, 1.0 / 6.0, &mut sf6);
    let sc4 = block_scale_with_inv_max(amax, g, 1.0 / 4.0, &mut sf4);
    // the guard is folded into `valid` — a lane NEVER returns early;
    // invalid lanes contribute zero MAE and the select stays uniform.
    let valid = lane_valid && amax > 0.0 && g > 0.0 && sf4 > 0.0 && sc4.sf8 != sc6.sf8;
    let inv_g = if valid { 1.0 / g } else { 0.0 };
    let (deq6, deq4) = (sf6 * inv_g, sf4 * inv_g);
    let mut mae6 = 0.0f32;
    let mut mae4 = 0.0f32;
    if valid {
        for v in lane_vals {
            let a = v.abs();
            mae6 += (a - round_trip(a, sc6.mul, deq6)).abs();
            mae4 += (a - round_trip(a, sc4.mul, deq4)).abs();
        }
    }
    let (m6, m4) = (reduce(mae6, 1 | 2), reduce(mae4, 1 | 2));
    if valid && m4 < m6 { sc4 } else { sc6 }
}

#[test]
fn adaptive_selection_picks_the_lower_mae_candidate() {
    // values at 3/8 of amax: the amax/4 scale quantizes them exactly
    // (1.5 x deq 2 = 3.0) while amax/6 rounds them up to 4 — amax/4
    // reconstructs better, and the selection moves off the legacy byte.
    let amax = 8.0f32;
    let mut block = [0.0f32; 16];
    for v in block.iter_mut() {
        *v = amax * 0.375;
    }
    let g = 1.0;
    let picked = block_scale_fouroversix_16(&block, amax, g);
    let legacy = block_scale_with_inv_max(amax, g, 1.0 / 6.0, &mut 0.0);
    assert_ne!(picked.sf8, legacy.sf8, "the adaptive rule moved off the legacy byte");
}

#[test]
fn ties_and_guards_keep_the_legacy_rule() {
    let g = 1.0;
    // same sf8 byte: the two divisors quantize to one scale — legacy wins
    let small = [0.001f32; 16];
    let picked = block_scale_fouroversix_16(&small, 0.001, g);
    let legacy = block_scale_with_inv_max(0.001, g, 1.0 / 6.0, &mut 0.0);
    assert_eq!(picked.sf8, legacy.sf8);
    // degenerate amax: the adaptive path never arms
    assert_eq!(block_scale_fouroversix_16(&[0.0; 16], 0.0, g).sf8, block_scale_with_inv_max(0.0, g, 1.0 / 6.0, &mut 0.0).sf8);
}

#[test]
fn warp_quad_select_is_uniform_across_lanes() {
    let g = 1.0;
    let amax = 8.0;
    // 4 lanes x 4 values = 16; lane 1 carries the high-amplitude values
    let lanes = [[2.0, 2.0, 2.0, 2.0], [5.0, 5.0, 5.0, 5.0], [2.0, 2.0, 2.0, 2.0], [2.0, 2.0, 2.0, 2.0]];
    let cross = |lane_sum: f32, _mask: u32| lane_sum * 4.0; // xor-tree stand-in: 4 equal lanes
    let mut picks = Vec::new();
    for lane in 0..4 {
        picks.push(block_scale_fouroversix_quad(&lanes[lane], amax, g, true, cross));
    }
    assert!(picks.windows(2).all(|w| w[0] == w[1]), "every lane selects the SAME scale");
}
"#
            .to_string(),
        },
    ]
}
