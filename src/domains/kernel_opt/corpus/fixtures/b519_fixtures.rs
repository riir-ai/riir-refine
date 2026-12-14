//! Batch 519 kernel_opt fixture preflight — the 12-14 delta-sweep staged
//! pool's kernel half (Plan 495). Source: ggml-org/llama.cpp @ `3997020…`
//! (#34190, MIT — the SYCL ESIMD grouped GEMM per-dpas-width device-image
//! split). T0 clone `.raw/leads1214/llamacpp` 2026-12-14 — the pin exists
//! in the clone (shallow-since floor 15:43-08:00 ≥ window-open 22:30Z,
//! verified), the quote in the entry byte-verified via `git show` at the
//! pin.
//!
//! ORIGINAL plain-Rust synthesis — zero upstream source pasted (the
//! corpus convention). The rule is NotBenchable-by-platform (the win
//! lives in Intel SYCL/IGC JIT device-image build cost and the acm-g10
//! IGC crash the validator cannot host — the Batch-136 taxonomy posture);
//! these arms ARE the fixture surface, never a GPU timing claim:
//! - RK1 `per-device-capability-kernel-image-split-refuses-unbuildable-width`:
//!   the capability axis partitions the BUILD — an image compiles only
//!   its own class's widths (the instance matrix halves); an
//!   unbuildable width on a crash-class toolchain is a STARTUP FAILURE
//!   in the single-image shape and absent-from-build in the split
//!   shape; the enumerated axis refuses a third width at compile time
//!   (the static_assert arm); the host selector compiles in exactly
//!   ONE image (the dual-symbol hazard); an in-class grid stays
//!   byte-identical (the anti-regime arm).

use std::process::exit;

static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ════════════════════════════════════════════════════════════════════
// RK1 vocabulary — the per-capability image split.
// ════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dpas {
    W8,
    W16,
}

/// The crash-class toolchain posture: a compiler that CRASHES on an
/// unbuildable instantiation instead of rejecting it (IGC on the 16-wide
/// kernels for acm-g10 — "no 2D block loads"). Modeled as a build-time
/// panic so the single-image arm can observe it.
fn build_kernel(name: &str, w: Dpas, device_has_2d_block: bool) -> &'static str {
    if w == Dpas::W16 && !device_has_2d_block {
        panic!(
            "crash-class toolchain: building a 16-wide kernel for a device without 2D block loads"
        );
    }
    let _ = name;
    "compiled"
}

/// ONE image, BOTH widths — the pre-fix shape. A device without 2D
/// block loads builds the 16-wide kernels it can never run; on the
/// crash-class toolchain the STARTUP fails for the whole family.
fn single_image_build(device_has_2d_block: bool) -> usize {
    let mut built = 0;
    for name in ["gemm_f16", "gemm_bf16"] {
        for w in [Dpas::W8, Dpas::W16] {
            build_kernel(name, w, device_has_2d_block);
            built += 1;
        }
    }
    built
}

/// ONE image PER capability class — the fix shape: the device builds
/// only its own width; the unbuildable instantiation never exists on
/// that device's build.
fn split_image_build(own: Dpas, device_has_2d_block: bool) -> usize {
    let mut built = 0;
    for name in ["gemm_f16", "gemm_bf16"] {
        build_kernel(name, own, device_has_2d_block);
        built += 1;
    }
    built
}

/// The enumerated-axis arm: a third width must refuse at compile time.
/// Modeled as the admission gate the static_assert pins.
fn axis_admits(w: usize) -> Result<(), String> {
    if w != 8 && w != 16 {
        return Err("the dpas widths of the two generations".into());
    }
    Ok(())
}

/// The single-selector arm: the host enabled() probe compiles in exactly
/// ONE image. A dual-image build that published the selector from both
/// would duplicate the symbol — the split keeps the probe in the 8-wide
/// image only.
fn selector_publishing_images(split_by_class: bool) -> Vec<&'static str> {
    if split_by_class {
        vec!["image_nw8"] // the selector lives ONLY in the 8-wide image
    } else {
        vec!["image_single"] // the single image carries everything
    }
}

fn f519_rk1() {
    // (a) the single-image shape CRASHES at startup on the crash-class
    // toolchain for a device lacking 2D block loads (the finding).
    let crashed = std::panic::catch_unwind(|| single_image_build(false)).is_err();
    report(
        "f519_rk1_a_single_image_crash",
        crashed,
        "the both-widths build must panic on the no-2D-block device (the IGC crash class)",
    );

    // (b) the split shape builds only the device's own class — the
    // 16-wide image never exists on the no-2D-block device.
    let ok8 = std::panic::catch_unwind(|| split_image_build(Dpas::W8, false))
        .map(|n| n == 2)
        .unwrap_or(false);
    report(
        "f519_rk1_b_split_no_crash",
        ok8,
        "the own-class-only build compiles exactly 2 kernels and never touches W16",
    );

    // (c) the lazy-JIT half: the single image builds FOUR instantiations
    // per device (half never runnable); the split builds TWO.
    let single = std::panic::catch_unwind(|| single_image_build(true)).unwrap_or(0);
    let split = std::panic::catch_unwind(|| split_image_build(Dpas::W16, true)).unwrap_or(0);
    report(
        "f519_rk1_c_instance_matrix_halves",
        single == 4 && split == 2,
        "single-image = 4 instantiations (2 never runnable), split-image = 2 (all runnable)",
    );

    // (d) the enumerated axis refuses a third width at compile time.
    let refuses = axis_admits(12).is_err() && axis_admits(8).is_ok() && axis_admits(16).is_ok();
    report(
        "f519_rk1_d_axis_enumerated",
        refuses,
        "width 12 refuses; the pinned 8/16 set admits",
    );

    // (e) the selector compiles in exactly ONE image.
    let one_selector = selector_publishing_images(true).len() == 1;
    report(
        "f519_rk1_e_single_selector",
        one_selector,
        "the dual-image build publishes the enabled() probe once",
    );

    // (f) the anti-regime arm: a single-generation target keeps ONE
    // image (the incumbent byte-identical) — no split when there is
    // nothing to partition.
    let one_gen = selector_publishing_images(false).len() == 1;
    report(
        "f519_rk1_f_single_gen_one_image",
        one_gen,
        "no capability partition → the single image stays the incumbent",
    );
}

fn main() {
    f519_rk1();

    let runs = unsafe { RUNS };
    let failures = unsafe { FAILURES };
    println!("b519_kernel: {runs} runs, {failures} failures");
    if failures > 0 {
        exit(1);
    }
    exit(0);
}
