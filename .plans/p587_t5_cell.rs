//! Plan 587 T5 — the aarch64 `fmla` accumulator sweep (std only).
//! `rustc --edition 2024 -C opt-level=3 -C target-cpu=native .plans/p587_t5_cell.rs`
//!
//! Three in-cell calibrations make the sweep readable without a spec sheet:
//! the clock (a dependent `eor` chain, one cycle per link), the register-only
//! `fmla` probe (latency × throughput with no loads), and the load-only loop.
//!
//! Prediction written before the exclusive run, from a contended smoke run at
//! U in {1, 2, 4, 8, 16, 32}: latency ~3 cycles and a load-bound rate of ~1.5
//! `fmla` per cycle put the knee at U = 5 (ceil(3 * 1.5)), not at the 16 that
//! latency times the four `fmla` pipes gives.
use std::alloc::{GlobalAlloc, Layout, System};
use std::arch::aarch64::*;
use std::arch::asm;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

unsafe extern "C" {
    fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
}

// Divisible by 4 * U for every swept U; both arrays stay inside L1d.
const N: usize = 3840;
const ROUNDS: usize = 41;

#[inline(never)]
fn scalar(a: &[f32; N], b: &[f32; N]) -> f32 {
    let mut sum = 0.0;
    for i in 0..N {
        sum += a[i] * b[i];
    }
    sum
}

macro_rules! dot {
    ($name:ident, $step:expr) => {
        #[inline(never)]
        fn $name<const U: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
            const { assert!(N % (4 * U) == 0) };
            unsafe {
                let mut acc = [vdupq_n_f32(0.0); U];
                let mut i = 0;
                while i < N {
                    for (j, lane) in acc.iter_mut().enumerate() {
                        let x = vld1q_f32(a.as_ptr().add(i + 4 * j));
                        let y = vld1q_f32(b.as_ptr().add(i + 4 * j));
                        *lane = $step(*lane, x, y);
                    }
                    i += 4 * U;
                }
                let mut total = acc[0];
                for lane in &acc[1..] {
                    total = vaddq_f32(total, *lane);
                }
                vaddvq_f32(total)
            }
        }
    };
}
dot!(fused, |s, x, y| vfmaq_f32(s, x, y));
dot!(split, |s, x, y| vaddq_f32(s, vmulq_f32(x, y)));

const PROBE_ITERS: u64 = 4096;

#[inline(never)]
fn clock_links() -> u64 {
    let mut x: u64 = black_box(1);
    let y: u64 = black_box(3);
    unsafe {
        asm!("2:", ".rept 64", "eor {x}, {x}, {y}", ".endr", "subs {n}, {n}, #1", "b.ne 2b",
             x = inout(reg) x, y = in(reg) y, n = inout(reg) PROBE_ITERS => _);
    }
    black_box(x);
    PROBE_ITERS * 64
}

macro_rules! fmla_probe {
    ($name:ident, $u:literal, $($r:literal)*) => {
        #[inline(never)]
        fn $name() -> u64 {
            unsafe {
                asm!("movi v30.4s, #0", "movi v31.4s, #0",
                     "2:", ".rept 8",
                     $(concat!("fmla v", $r, ".4s, v30.4s, v31.4s"),)*
                     ".endr", "subs {n}, {n}, #1", "b.ne 2b",
                     n = inout(reg) PROBE_ITERS => _,
                     out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _,
                     out("v6") _, out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
                     out("v12") _, out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _,
                     out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
                     out("v30") _, out("v31") _);
            }
            PROBE_ITERS * 8 * $u
        }
    };
}
fmla_probe!(p1, 1, 0);
fmla_probe!(p4, 4, 0 1 2 3);
fmla_probe!(p8, 8, 0 1 2 3 4 5 6 7);
fmla_probe!(p12, 12, 0 1 2 3 4 5 6 7 8 9 10 11);
fmla_probe!(p16, 16, 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
fmla_probe!(p24, 24, 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23);

macro_rules! load_probe {
    ($name:ident, $($line:literal)*) => {
        #[inline(never)]
        fn $name(a: &[f32; N], b: &[f32; N]) {
            unsafe {
                asm!("2:", $($line,)* "subs {n}, {n}, #16", "b.ne 2b",
                     p = inout(reg) a.as_ptr() => _, q = inout(reg) b.as_ptr() => _,
                     n = inout(reg) N => _,
                     out("v0") _, out("v1") _, out("v2") _, out("v3") _,
                     out("v4") _, out("v5") _, out("v6") _, out("v7") _,
                     options(readonly, nostack));
            }
        }
    };
}
load_probe!(loads_ldr,
    "ldr q0, [{p}]" "ldr q1, [{q}]" "ldr q2, [{p}, #16]" "ldr q3, [{q}, #16]"
    "ldr q4, [{p}, #32]" "ldr q5, [{q}, #32]" "ldr q6, [{p}, #48]" "ldr q7, [{q}, #48]"
    "add {p}, {p}, #64" "add {q}, {q}, #64");
load_probe!(loads_ldp,
    "ldp q0, q1, [{p}]" "ldp q2, q3, [{q}]" "ldp q4, q5, [{p}, #32]" "ldp q6, q7, [{q}, #32]"
    "add {p}, {p}, #64" "add {q}, {q}, #64");

type Dot = fn(&[f32; N], &[f32; N]) -> f32;

fn time(reps: u32, mut f: impl FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..reps {
        f();
    }
    start.elapsed().as_nanos() as f64 / f64::from(reps)
}

fn summary(samples: &mut [f64]) -> (f64, f64) {
    samples.sort_by(f64::total_cmp);
    (samples[0], samples[samples.len() / 2])
}

fn main() {
    unsafe { assert_eq!(pthread_set_qos_class_self_np(0x21, 0), 0) };
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 40) as f32 / (1u64 << 24) as f32 - 0.25
    };
    let mut a = Box::new([0.0f32; N]);
    let mut b = Box::new([0.0f32; N]);
    for i in 0..N {
        a[i] = next();
        b[i] = next();
    }
    let exact: f64 = (0..N).map(|i| f64::from(a[i]) * f64::from(b[i])).sum();
    let magnitude: f64 = (0..N)
        .map(|i| (f64::from(a[i]) * f64::from(b[i])).abs())
        .sum();

    let arms: [(&str, usize, Dot); 25] = [
        ("scalar", 1, scalar),
        ("fused", 1, fused::<1>),
        ("fused", 2, fused::<2>),
        ("fused", 3, fused::<3>),
        ("fused", 4, fused::<4>),
        ("fused", 5, fused::<5>),
        ("fused", 6, fused::<6>),
        ("fused", 8, fused::<8>),
        ("fused", 12, fused::<12>),
        ("fused", 16, fused::<16>),
        ("fused", 24, fused::<24>),
        ("fused", 32, fused::<32>),
        ("split", 1, split::<1>),
        ("split", 2, split::<2>),
        ("split", 3, split::<3>),
        ("split", 4, split::<4>),
        ("split", 5, split::<5>),
        ("split", 6, split::<6>),
        ("split", 8, split::<8>),
        ("split", 12, split::<12>),
        ("split", 16, split::<16>),
        ("split", 24, split::<24>),
        ("split", 32, split::<32>),
        ("scalar-again", 1, scalar),
        ("fused-again", 8, fused::<8>),
    ];
    let probes: [(usize, fn() -> u64); 6] =
        [(1, p1), (4, p4), (8, p8), (12, p12), (16, p16), (24, p24)];

    for (name, u, f) in arms {
        let got = f64::from(f(&a, &b));
        let error = (got - exact).abs() / magnitude;
        assert!(
            error < N as f64 * f64::from(f32::EPSILON),
            "G1 {name} U={u}: {error:e}"
        );
    }

    let mut clock = Vec::with_capacity(ROUNDS);
    let mut arm_ns: Vec<Vec<f64>> = arms.iter().map(|_| Vec::with_capacity(ROUNDS)).collect();
    let mut probe_ns: Vec<Vec<f64>> = probes.iter().map(|_| Vec::with_capacity(ROUNDS)).collect();
    let mut load_ns: [Vec<f64>; 2] = std::array::from_fn(|_| Vec::with_capacity(ROUNDS));
    let before = ALLOCS.load(Ordering::Relaxed);
    for round in 0..ROUNDS {
        clock.push(time(20, || {
            black_box(clock_links());
        }));
        // Rotate the start so no arm always inherits the same predecessor.
        for k in 0..arms.len() {
            let i = (k + round) % arms.len();
            arm_ns[i].push(time(2000, || {
                black_box(arms[i].2(black_box(&a), black_box(&b)));
            }));
        }
        for (i, (_, probe)) in probes.iter().enumerate() {
            probe_ns[i].push(time(20, || {
                black_box(probe());
            }));
        }
        load_ns[0].push(time(2000, || loads_ldr(black_box(&a), black_box(&b))));
        load_ns[1].push(time(2000, || loads_ldp(black_box(&a), black_box(&b))));
    }
    assert_eq!(
        ALLOCS.load(Ordering::Relaxed),
        before,
        "G4: the timed region allocates"
    );

    let links = clock_links() as f64;
    let (clock_min, clock_median) = summary(&mut clock);
    let ghz = links / clock_median;
    println!("clock_ghz median={ghz:.3} best={:.3}", links / clock_min);
    for (i, (u, probe)) in probes.iter().enumerate() {
        let ops = probe() as f64;
        let (best, median) = summary(&mut probe_ns[i]);
        println!(
            "probe fmla U={u:<2} fmla_per_cycle median={:.3} best={:.3}",
            ops / median / ghz,
            ops / best / ghz
        );
    }
    for (name, samples) in ["ldr", "ldp"].iter().zip(&mut load_ns) {
        let (best, median) = summary(samples);
        let loads = (2 * N / 4) as f64;
        println!(
            "loads {name} q_per_cycle median={:.3} best={:.3}",
            loads / median / ghz,
            loads / best / ghz
        );
    }
    for (i, (name, u, _)) in arms.iter().enumerate() {
        let (best, median) = summary(&mut arm_ns[i]);
        let vector_ops = (N / 4) as f64;
        println!(
            "dot {name:<12} U={u:<2} ns median={median:.1} best={best:.1} gflops={:.1} vec_ops_per_cycle={:.3}",
            2.0 * N as f64 / median,
            vector_ops / median / ghz
        );
    }
}
