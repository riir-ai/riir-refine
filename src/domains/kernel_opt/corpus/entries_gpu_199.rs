//! Batch 519 — the 12-14 delta-sweep staged pool `kernel_opt` half
//! (`entries_gpu_199`; Plan 495; the snapshot §"STAGED LEADS ADDENDUM —
//! 12-14" consumed: the kernel pool RK1). Source: ggml-org/llama.cpp @
//! `3997020…` (#34190, MIT — the SYCL ESIMD grouped GEMM per-dpas-width
//! device-image split). T0 re-clone `.raw/leads1214/llamacpp` 2026-12-14
//! — pin checked out EXACT (shallow-since floor 15:43-08:00 ≥ window-open,
//! verified); the quote below byte-verified at the pin via `git show`.
//! NOTHING INVENTED: the CPU-twin fixture arms ARE the fixture surface
//! (the transcription law) — the rule is NotBenchable-by-platform (the
//! win lives in Intel SYCL/IGC JIT device-image build cost and the
//! acm-g10 IGC crash the validator cannot host — the Batch-136 taxonomy
//! posture). Fixture: `fixtures/b519_kernel_fixtures.rs` (standalone
//! debug AND -O). THE CENSUS-BACKFILL DISCLOSURE (this landing): the
//! `goat_g1` expected-file range sat at `1..=196` through B511's
//! `entries_gpu_197` and B518's `entries_gpu_198` — both files shipped
//! absent from the census store (the B379/B404 blind-list class twice
//! more); this batch repairs the range to `1..=199` with the two
//! backfill files named, the B498 EN-RANGE REPAIR precedent.

#![allow(dead_code)]

use crate::domains::kernel_opt::KernelRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<KernelRule> {
    vec![
        // ── the per-capability kernel-image split — a kernel family with
        // a per-generation capability axis compiles into separate device
        // IMAGES so no device JIT-builds kernels its hardware cannot
        // represent; the compiler that crashes instead of rejecting
        // turns unbuildable into a startup failure ──
        // Source: ggml-org/llama.cpp @ 3997020 (#34190), MIT.
        KernelRule {
            rule_id: "per-device-capability-kernel-image-split-refuses-unbuildable-width"
                .to_string(),
            gpu_concept: r#"MECHANISM (the per-capability kernel-image split; category Dispatch — build partition): a kernel family with a per-device-GENERATION capability axis splits into separate COMPILE IMAGES (translation units) keyed on that axis, so each device JIT-builds only the kernels of its own capability class — never the whole family. THE SPECIMEN (ggml-org/llama.cpp @ 3997020e0 "sycl: build the ESIMD grouped GEMM per dpas width in its own device image (#34190)", MIT): the fused grouped GEMM ESIMD kernels instantiate per dpas width — Xe-HPG at 8, Xe2/Xe-HPC at 16 — and the pre-fix translation unit instantiated BOTH widths for every device. The fix, verbatim from the in-source comment at the pin (fused-gemm-esimd.cpp:4-17): "This file is compiled twice: as itself, it instantiates the Xe-HPG kernels (dpas 8 wide), and fused-gemm-esimd-xe2.cpp includes it with GGML_SYCL_GROUPED_GEMM_ESIMD_NW 16 for the Xe2 / Xe-HPC ones. Two translation units are two JIT device images, so a device only builds the image of its own dpas width. DG2 has no 2D block loads, and IGC (2.40.13) crashes instead of rejecting the 2 KB ones of the 16-wide f16/bf16 kernels when it builds them for acm-g10; and each device's first MoE prefill compiles half the kernels." THE MECHANISM AT THE PIN: one `#ifndef GGML_SYCL_GROUPED_GEMM_ESIMD_NW / #define … 8 / #endif` axis + a `static_assert(… == 8 || … == 16, "the dpas widths of Xe-HPG and of Xe2 / Xe-HPC")` pinning the enumerated axis; the instance macro collapses from four per-block-type instantiations (half × bf16 × width 16 + width 8) to TWO (`GROUPED_GEMM_ESIMD_INSTANCE_T(block_q_t, sycl::half, GGML_SYCL_GROUPED_GEMM_ESIMD_NW)` + the bf16 twin) — each image carries exactly its own generation's widths; the enabled()/mode() host probe stays `#if GGML_SYCL_GROUPED_GEMM_ESIMD_NW == 8` only (the selector lives in ONE image — a dual-image build must not double-publish the selector symbol). DECISION CONTENT: (a) THE AXIS IS THE BUILD UNIT — a capability axis that partitions a kernel family (dpas width, SM generation, simd width) partitions the BUILD, not just the runtime dispatch: one image per capability class, the class constant a compile-time define, a static_assert pinning the enumerated set so a third width cannot silently build an empty image; (b) THE CRASH-IS-A-REJECTION BOUNDARY IS THE FINDING — a backend compiler that CRASHES on kernels its hardware cannot represent (IGC on the 16-wide kernels for acm-g10: "no 2D block loads" — a capability the ISA lacks) turns every over-instantiated build into a startup failure for the whole family on that device; the image split is the fix because it removes the unbuildable instantiation from the device's build entirely, not because it handles the crash; (c) LAZY-JIT PAYS FOR THE FAMILY — under per-call JIT (SYCL device images), an over-instantiated image costs every device a first-use compile of the half it can never run ("each device's first MoE prefill compiles half the kernels") — the split halves the warmup build; (d) THE HOST SELECTOR STAYS SINGLE — the enabled/disabled probe compiles in exactly one image (`#if NW == 8`), so a two-image build keeps one selector symbol and the other image stays a pure instantiation unit. REGIME: JIT-compiled kernel families with a hardware-generation axis (SYCL/ESIMD dpas widths, PTX arch gates that must not build for older archs, Metal shader libraries keyed on GPU family, vendor oneAPI/IGC toolchains whose unsupported-instantiation behavior is a crash); kernel registries instantiating per-type × per-width matrices. ANTI-REGIME: runtime-dispatchable families whose compiler REJECTS unbuildable instantiations cleanly (a loud compile error is the correct posture — the split is a build-time saving, not a correctness need; compose); kernels whose capability axis is a RUNTIME probe with per-call fallback (the dispatch-selection family owns the runtime side — THIS the build partition); single-generation targets (one image is the incumbent). KINSHIP (greps at authoring HEAD over src/domains/kernel_opt/corpus/, 3+ vocabularies — 'device image|translation unit|JIT device', 'dpas|ESIMD|Xe', 'instantiat.*width|per-width.*compile', every hit read): `compiled-handle-direct-launch-key-completeness` (entries_gpu_150, B338) owns the SPECIALIZATION-KEY axis of a cached handle (the key must cover every axis the backend specializes on) — THIS owns the BUILD partition by capability class (which kernels get compiled per class, never keyed/cached) — adjacent axes, compose (a split build still needs complete keys at the runtime cache); `capability-gate-allow-list-not-deny-fallthrough` (entries_gpu_198, B518) owns the RUNTIME admission gate enumerated by denial (the allow-list + the wrong-branch complement) — THIS the compile-time instantiation partition by the same capability class — the two compose (the gate admits at dispatch, the image split removes the build); `new-quant-mode-refused-where-kernels-absent` (entries_gpu_178, B444) owns the dispatch-completeness refusal when kernels are ABSENT — the image split is the disciplined way to make absence per-generation without starving present ones; 'device image|translation unit' greps returned ZERO other owners at HEAD. GRADE B+ (the lead): a build-partition law with a named crash-vs-reject boundary (the IGC crash class), a lazy-JIT cost half, and a clean mechanism (the define + static_assert + macro collapse + single selector). NotBenchable-by-platform: the win is build-time + not-crashing on SYCL/IGC toolchains the validator cannot host; the axis enumeration + instance-matrix + single-selector arms are CPU-fixture-testable and ARE the fixtures. NO GOAT cells owed, asserted (NotBenchable-by-platform, the Batch-136 taxonomy). P113: merged upstream (3997020 in ggml-org master) — decision content, never a PR. Source: ggml-org/llama.cpp @ 3997020e0 (#34190, merged; co-authored cwriter), MIT — ggml/src/ggml-sycl/fused-gemm-esimd.cpp:4-17 (the two-TU comment, verbatim), the static_assert + the instance-macro collapse :1761-1769, fused-gemm-esimd-xe2.cpp (the 16-wide image include). T0 clone .raw/leads1214/llamacpp 2026-12-14 @ 0f8f3d7b9 (shallow-since floor 15:43-08:00 ≥ window-open 22:30Z, verified), quotes byte-verified via git show at the pin. Quotes verbatim at the pin. Batch 519 / Plan 495 (the 12-14 delta-sweep staged pool)."#.to_string(),
            ref_shape: r#"// ref_shape: ONE translation unit instantiates the kernel family
// for EVERY capability class — each device's JIT build compiles the
// whole matrix, including the widths its hardware cannot represent.
// On a toolchain that rejects cleanly this is build-time waste; on
// one that crashes on unbuildable instantiations it is a STARTUP
// FAILURE for the family on that device.
#![allow(dead_code)]

/// every width, every image — the device builds what it cannot run.
const SUPPORTED_WIDTHS: [usize; 2] = [8, 16];

#[derive(Clone, Copy, PartialEq)]
enum DpasWidth {
    W8,
    W16,
}

struct KernelImage {
    // one image, both widths instantiated
    compiled: Vec<(&'static str, DpasWidth)>,
}

fn build_image(device: DpasWidth) -> KernelImage {
    let mut compiled = Vec::new();
    for name in ["gemm_f16", "gemm_bf16"] {
        for w in SUPPORTED_WIDTHS {
            // the 16-wide kernels need 2D block loads the device may
            // lack — the build does not know or check; on IGC-class
            // toolchains THIS LINE crashes the process at startup.
            compiled.push((name, match w { 8 => DpasWidth::W8, _ => DpasWidth::W16 }));
        }
    }
    let _ = device; // the build ignores the device's own class
    KernelImage { compiled }
}

fn enabled_for(_device: DpasWidth) -> bool { true } // every image publishes the selector
"#
            .to_string(),
            opt_pattern: r#"// opt_pattern: the capability axis partitions the BUILD — one
// image per class, the class constant a compile-time define, a
// static_assert pinning the enumerated set, the instance macro
// keyed on the axis, the host selector compiled in exactly ONE
// image. A device JIT-builds only its own class; the unbuildable
// instantiation never exists on that device.
#![allow(dead_code)]

/// the enumerated capability set — a third width is a compile error.
const _: () = assert!(IMG_WIDTH == 8 || IMG_WIDTH == 16, "the dpas widths of the two generations");

#[cfg(not(target_feature = "xe2"))]
const IMG_WIDTH: usize = 8; // Xe-HPG image: this file as itself
#[cfg(target_feature = "xe2")]
include!("fused_gemm_esimd_xe2.rs"); // the Xe2 image: includes this file with IMG_WIDTH = 16

#[derive(Clone, Copy, PartialEq)]
enum DpasWidth {
    W8,
    W16,
}

fn width() -> DpasWidth {
    if IMG_WIDTH == 16 { DpasWidth::W16 } else { DpasWidth::W8 }
}

struct KernelImage {
    /// exactly this image's own class — half the old matrix.
    compiled: Vec<(&'static str, DpasWidth)>,
}

fn build_image() -> KernelImage {
    let w = width();
    KernelImage {
        compiled: ["gemm_f16", "gemm_bf16"]
            .iter()
            .map(|name| (*name, w))
            .collect(),
    }
}

/// the selector compiles in exactly ONE image (the 8-wide one).
#[cfg(not(target_feature = "xe2"))]
fn enabled_for(device_capable: bool) -> bool {
    device_capable
}
"#
            .to_string(),
        },
    ]
}
