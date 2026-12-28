// Batch 625 face cells (plan 635 T1 / research 639 wave-2) — the standalone
// deciding-cell programs for the two polymour FACE verdicts, committed at
// verdict session e8e75a9c r1's ask ("commit cell625.rs before /tmp is swept").
//
//   cell A: polymour whitewater SpatialHash rebuild (physics/whitewater.rs:47-66,
//           rebuilt per classify :236 AND per emit :390) vs counting-sort CSR grid
//           over a per-frame bbox. 50k particles, 2 builds/frame.
//           VERDICT: FACE on kernel_opt `csr-index-via-prefix-sum` — build-only
//           (the atom) 12.96-14.23x >= 3x but NOT atom-specific (the owned
//           CSR/dense-slot law applied); full pass 2.48-2.51x; allocs 29,370->10/frame.
//   cell B: cad_sketch.rs:345 `let mut a = jtj.clone()` — nested Vec<Vec<f64>>
//           storage clone vs flat-buffer clone (the clone is semantically
//           required: the LM solve mutates `a` destructively :783-833).
//           VERDICT: FACE on kernel_opt `caller-owned-split-scratch` — allocs n+1->1
//           at every size, wall 1.58x/2.30x/1.18x (n=512/1024/2048) < 3x.
//
// Compile + run: rustc --edition 2021 -O scripts/batch625_face_cells.rs -o /tmp/cell625 && /tmp/cell625 ab
// (a debug run: drop the -O). Interleaved A/B pairs, median, counting allocator;
// GPL-3.0 source quoted as decision content only — nothing upstream is linked.
//
// NOT reproducible here (disclosed): the #3 skyline and flora-F2 cell programs
// ran in the earlier wave-2 tranche session as /tmp-ephemeral scripts lost before
// this landing — their numbers are accepted-as-reported in the records.
// Batch 625 face cells (plan 635 T1 / research 639 wave-2):
//   A: polymour whitewater SpatialHash rebuild (physics/whitewater.rs:47-66,
//      rebuilt per classify :236 AND per emit :390) vs counting-sort CSR grid
//      over a per-frame bbox. 50k particles, 2 builds/frame.
//   B: cad_sketch.rs:345 `let mut a = jtj.clone()` — nested Vec<Vec<f64>>
//      storage clone vs flat-buffer clone (the clone is semantically
//      required: the LM solve mutates `a` destructively :783-833).
// Interleaved A/B pairs, median, counting allocator. GPL-3.0 source quoted
// as decision content only — nothing upstream is linked.
#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashMap;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32))
    }
}

// ── buggy arm: the source's SpatialHash, verbatim shape ─────────────────
struct SpatialHash {
    inv_cell: f32,
    cells: HashMap<(i64, i64, i64), Vec<usize>>,
}
impl SpatialHash {
    fn key_of(p: Vec3, inv_cell: f32) -> (i64, i64, i64) {
        (
            (p.x * inv_cell).floor() as i64,
            (p.y * inv_cell).floor() as i64,
            (p.z * inv_cell).floor() as i64,
        )
    }
    fn build(positions: &[Vec3], cell_size: f32) -> Self {
        let inv_cell = 1.0 / cell_size.max(1e-5);
        let mut cells: HashMap<(i64, i64, i64), Vec<usize>> =
            HashMap::with_capacity(positions.len());
        for (i, &p) in positions.iter().enumerate() {
            let key = Self::key_of(p, inv_cell);
            cells.entry(key).or_default().push(i);
        }
        Self { inv_cell, cells }
    }
    fn query_neighbors(&self, p: Vec3, radius: f32, mut f: impl FnMut(usize)) {
        let c = Self::key_of(p, self.inv_cell);
        let span = (radius * self.inv_cell).ceil().max(1.0) as i64;
        for dx in -span..=span {
            for dy in -span..=span {
                for dz in -span..=span {
                    if let Some(bucket) = self.cells.get(&(c.0 + dx, c.1 + dy, c.2 + dz)) {
                        for &idx in bucket {
                            f(idx);
                        }
                    }
                }
            }
        }
    }
    fn build_and_fold(positions: &[Vec3], r: f32) -> u64 {
        let hash = SpatialHash::build(positions, r);
        let r_sq = r * r;
        let mut acc = 0u64;
        for (i, &p) in positions.iter().enumerate() {
            let mut count = 0u64;
            hash.query_neighbors(p, r, |j| {
                if j == i {
                    return;
                }
                let d = positions[j];
                let dx = d.x - p.x;
                let dy = d.y - p.y;
                let dz = d.z - p.z;
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 <= r_sq && d2 > 1e-12 {
                    count += 1;
                }
            });
            acc = acc.wrapping_add(count);
        }
        acc
    }
}

// ── fixed arm: counting-sort CSR over a per-frame bbox grid ─────────────
struct CsrGrid {
    origin: [f32; 3],
    inv_cell: f32,
    dims: [usize; 3],
    starts: Vec<u32>,
    items: Vec<u32>,
}
impl CsrGrid {
    fn cell_of(&self, p: Vec3) -> Option<[usize; 3]> {
        let mut c = [0usize; 3];
        for a in 0..3 {
            let v = match a {
                0 => p.x,
                1 => p.y,
                _ => p.z,
            };
            let g = ((v - self.origin[a]) * self.inv_cell).floor();
            if g < 0.0 {
                return None;
            }
            let gi = g as usize;
            if gi >= self.dims[a] {
                return None;
            }
            c[a] = gi;
        }
        Some(c)
    }
    fn build(positions: &[Vec3], cell_size: f32) -> Self {
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        for p in positions {
            for (a, v) in [p.x, p.y, p.z].into_iter().enumerate() {
                if v < min[a] {
                    min[a] = v;
                }
                if v > max[a] {
                    max[a] = v;
                }
            }
        }
        let inv_cell = 1.0 / cell_size.max(1e-5);
        let dims = [
            (((max[0] - min[0]) * inv_cell).floor() as usize + 1).max(1),
            (((max[1] - min[1]) * inv_cell).floor() as usize + 1).max(1),
            (((max[2] - min[2]) * inv_cell).floor() as usize + 1).max(1),
        ];
        let cells_n = dims[0] * dims[1] * dims[2];
        let mut counts = vec![0u32; cells_n + 1];
        let mut cell_idx = vec![0u32; positions.len()];
        for (i, &p) in positions.iter().enumerate() {
            let c = Self::grid_index(p, min, inv_cell, dims);
            cell_idx[i] = c as u32;
            counts[c] += 1;
        }
        let mut starts = vec![0u32; cells_n + 1];
        let mut run = 0u32;
        for c in 0..cells_n {
            starts[c] = run;
            run += counts[c];
        }
        starts[cells_n] = run;
        let mut cursor = starts.clone();
        let mut items = vec![0u32; positions.len()];
        for (i, &c) in cell_idx.iter().enumerate() {
            let slot = cursor[c as usize] as usize;
            items[slot] = i as u32;
            cursor[c as usize] += 1;
        }
        Self {
            origin: min,
            inv_cell,
            dims,
            starts,
            items,
        }
    }
    fn grid_index(p: Vec3, min: [f32; 3], inv_cell: f32, dims: [usize; 3]) -> usize {
        let gx = (((p.x - min[0]) * inv_cell).floor().max(0.0) as usize).min(dims[0] - 1);
        let gy = (((p.y - min[1]) * inv_cell).floor().max(0.0) as usize).min(dims[1] - 1);
        let gz = (((p.z - min[2]) * inv_cell).floor().max(0.0) as usize).min(dims[2] - 1);
        gz * dims[0] * dims[1] + gy * dims[0] + gx
    }
    fn build_and_fold(positions: &[Vec3], r: f32) -> u64 {
        let grid = CsrGrid::build(positions, r);
        let r_sq = r * r;
        let mut acc = 0u64;
        for (i, &p) in positions.iter().enumerate() {
            let mut count = 0u64;
            if let Some([cx, cy, cz]) = grid.cell_of(p) {
                let (dxs, dys, dzs) = (grid.dims[0], grid.dims[1], grid.dims[2]);
                for dx in -1i64..=1 {
                    for dy in -1i64..=1 {
                        for dz in -1i64..=1 {
                            let gx = cx as i64 + dx;
                            let gy = cy as i64 + dy;
                            let gz = cz as i64 + dz;
                            if gx < 0 || gy < 0 || gz < 0 {
                                continue;
                            }
                            let (gx, gy, gz) = (gx as usize, gy as usize, gz as usize);
                            if gx >= dxs || gy >= dys || gz >= dzs {
                                continue;
                            }
                            let c = gz * dxs * dys + gy * dxs + gx;
                            for k in grid.starts[c]..grid.starts[c + 1] {
                                let j = grid.items[k as usize] as usize;
                                if j == i {
                                    continue;
                                }
                                let d = positions[j];
                                let ddx = d.x - p.x;
                                let ddy = d.y - p.y;
                                let ddz = d.z - p.z;
                                let d2 = ddx * ddx + ddy * ddy + ddz * ddz;
                                if d2 <= r_sq && d2 > 1e-12 {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
            acc = acc.wrapping_add(count);
        }
        acc
    }
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v[v.len() / 2]
}

fn cell_a() {
    println!("═══ cell A: whitewater SpatialHash rebuild vs counting-sort CSR ═══");
    const N: usize = 50_000;
    const R: f32 = 0.12;
    // a fluid slab + a spray scatter — the whitewater emission posture
    let mut rng = Rng::new(0x625_F007);
    let mut positions = Vec::with_capacity(N);
    for _ in 0..40_000 {
        positions.push(Vec3 {
            x: rng.range(-1.5, 1.5),
            y: rng.range(-0.5, 0.0),
            z: rng.range(-1.5, 1.5),
        });
    }
    for _ in 0..10_000 {
        positions.push(Vec3 {
            x: rng.range(-1.8, 1.8),
            y: rng.range(-0.1, 0.9),
            z: rng.range(-1.8, 1.8),
        });
    }

    // equivalence: both arms fold the SAME neighbor counts (integers)
    let acc_buggy = SpatialHash::build_and_fold(&positions, R);
    let acc_fixed = CsrGrid::build_and_fold(&positions, R);
    assert_eq!(acc_buggy, acc_fixed, "fold equivalence: arms disagree");
    println!("equivalence: fold acc {acc_buggy} == {acc_fixed} ✓");

    const PAIRS: usize = 11;
    let mut full_ratios = Vec::with_capacity(PAIRS);
    let mut build_ratios = Vec::with_capacity(PAIRS);
    let mut buggy_allocs = 0usize;
    let mut fixed_allocs = 0usize;
    let mut buggy_full_ns = 0f64;
    let mut fixed_full_ns = 0f64;
    let mut buggy_build_ns = 0f64;
    let mut fixed_build_ns = 0f64;
    for pair in 0..PAIRS {
        let (t_bug, t_fix, b_build, f_build, ba, fa);
        let _ = pair;
        if pair % 2 == 0 {
            ALLOCS.store(0, Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            let a1 = black_box(SpatialHash::build_and_fold(&positions, R));
            let a2 = black_box(SpatialHash::build_and_fold(&positions, R));
            let el = t0.elapsed();
            t_bug = el.as_nanos() as f64;
            ba = ALLOCS.load(Ordering::Relaxed);
            black_box((a1, a2));
            ALLOCS.store(0, Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            let a1 = black_box(CsrGrid::build_and_fold(&positions, R));
            let a2 = black_box(CsrGrid::build_and_fold(&positions, R));
            let el = t0.elapsed();
            t_fix = el.as_nanos() as f64;
            fa = ALLOCS.load(Ordering::Relaxed);
            black_box((a1, a2));
        } else {
            ALLOCS.store(0, Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            let a1 = black_box(CsrGrid::build_and_fold(&positions, R));
            let a2 = black_box(CsrGrid::build_and_fold(&positions, R));
            let el = t0.elapsed();
            t_fix = el.as_nanos() as f64;
            fa = ALLOCS.load(Ordering::Relaxed);
            black_box((a1, a2));
            ALLOCS.store(0, Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            let a1 = black_box(SpatialHash::build_and_fold(&positions, R));
            let a2 = black_box(SpatialHash::build_and_fold(&positions, R));
            let el = t0.elapsed();
            t_bug = el.as_nanos() as f64;
            ba = ALLOCS.load(Ordering::Relaxed);
            black_box((a1, a2));
        }
        // build-only split (the atom), untimed relative to the fold pass:
        // time one build alone per arm this pair
        let t0 = std::time::Instant::now();
        black_box(SpatialHash::build(&positions, R));
        b_build = t0.elapsed().as_nanos() as f64;
        let t0 = std::time::Instant::now();
        black_box(CsrGrid::build(&positions, R));
        f_build = t0.elapsed().as_nanos() as f64;
        full_ratios.push(t_bug / t_fix.max(1.0));
        build_ratios.push(b_build / f_build.max(1.0));
        buggy_allocs += ba;
        fixed_allocs += fa;
        buggy_full_ns += t_bug / 2.0;
        fixed_full_ns += t_fix / 2.0;
        buggy_build_ns += b_build;
        fixed_build_ns += f_build;
    }
    let med_full = median(&mut full_ratios);
    let med_build = median(&mut build_ratios);
    println!(
        "cell A 2-builds+2-folds/frame: buggy {:.2}ms allocs {} | fixed {:.2}ms allocs {} | full-pass median ratio {:.2}x",
        buggy_full_ns / 1e6,
        buggy_allocs / PAIRS,
        fixed_full_ns / 1e6,
        fixed_allocs / PAIRS,
        med_full
    );
    println!(
        "cell A build-only (the atom, per build): buggy {:.2}ms | fixed {:.2}ms | median ratio {:.2}x",
        buggy_build_ns / PAIRS as f64 / 1e6,
        fixed_build_ns / PAIRS as f64 / 1e6,
        med_build
    );
    let dims_note = {
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        for p in &positions {
            for (a, v) in [p.x, p.y, p.z].into_iter().enumerate() {
                if v < min[a] {
                    min[a] = v;
                }
                if v > max[a] {
                    max[a] = v;
                }
            }
        }
        let inv = 1.0 / R;
        format!(
            "grid dims {:.0}x{:.0}x{:.0}",
            ((max[0] - min[0]) * inv).floor() + 1.0,
            ((max[1] - min[1]) * inv).floor() + 1.0,
            ((max[2] - min[2]) * inv).floor() + 1.0
        )
    };
    println!("cell A {dims_note} (bbox bounded per frame — the regime assumption)");
}

fn cell_b() {
    println!("═══ cell B: nested Vec<Vec<f64>> clone vs flat buffer (cad_sketch LM scratch) ═══");
    for &n in &[512usize, 1024, 2048] {
        let jtj: Vec<Vec<f64>> = (0..n)
            .map(|r| {
                (0..n)
                    .map(|c| (((r * 31 + c) % 97) as f64) * 0.01)
                    .collect()
            })
            .collect();
        let flat: Vec<f64> = jtj.iter().flatten().copied().collect();
        // verification: the flat layout carries the same bytes (exact
        // sampled equality — a summed comparison would compare two
        // DIFFERENT reduction orders, not the layouts)
        assert_eq!(flat.len(), n * n, "flat element count");
        for probe in 0..1024usize {
            let r = (probe * 7919) % n;
            let c = (probe * 104729) % n;
            assert_eq!(
                flat[r * n + c],
                jtj[r][c],
                "flat layout bytes differ at ({r},{c})"
            );
        }
        const PAIRS: usize = 11;
        let mut ratios = Vec::with_capacity(PAIRS);
        let mut nested_allocs = 0usize;
        let mut flat_allocs = 0usize;
        let mut nested_ns = 0f64;
        let mut flat_ns = 0f64;
        for pair in 0..PAIRS {
            let (tn, tf, an, af);
            if pair % 2 == 0 {
                ALLOCS.store(0, Ordering::Relaxed);
                let t0 = std::time::Instant::now();
                let a = black_box(jtj.clone());
                let el = t0.elapsed();
                tn = el.as_nanos() as f64;
                an = ALLOCS.load(Ordering::Relaxed);
                black_box(a);
                ALLOCS.store(0, Ordering::Relaxed);
                let t0 = std::time::Instant::now();
                let a = black_box(flat.clone());
                let el = t0.elapsed();
                tf = el.as_nanos() as f64;
                af = ALLOCS.load(Ordering::Relaxed);
                black_box(a);
            } else {
                ALLOCS.store(0, Ordering::Relaxed);
                let t0 = std::time::Instant::now();
                let a = black_box(flat.clone());
                let el = t0.elapsed();
                tf = el.as_nanos() as f64;
                af = ALLOCS.load(Ordering::Relaxed);
                black_box(a);
                ALLOCS.store(0, Ordering::Relaxed);
                let t0 = std::time::Instant::now();
                let a = black_box(jtj.clone());
                let el = t0.elapsed();
                tn = el.as_nanos() as f64;
                an = ALLOCS.load(Ordering::Relaxed);
                black_box(a);
            }
            ratios.push(tn / tf.max(1.0));
            nested_allocs += an;
            flat_allocs += af;
            nested_ns += tn;
            flat_ns += tf;
        }
        let med = median(&mut ratios);
        println!(
            "cell B n={n} ({:.1} MiB): nested clone {:.2}ms allocs {} | flat clone {:.2}ms allocs {} | median {:.2}x",
            (n * n * 8) as f64 / (1024.0 * 1024.0),
            nested_ns / PAIRS as f64 / 1e6,
            nested_allocs / PAIRS,
            flat_ns / PAIRS as f64 / 1e6,
            flat_allocs / PAIRS,
            med
        );
    }
    // context row: the diag touch the consumer pays right after the clone
    // (cad_sketch.rs:346-349: a[i][i] += lambda * diag — nested double
    // indirection vs flat stride arithmetic)
    let n = 2048usize;
    let jtj: Vec<Vec<f64>> = (0..n)
        .map(|r| {
            (0..n)
                .map(|c| (((r * 31 + c) % 97) as f64) * 0.01)
                .collect()
        })
        .collect();
    let flat: Vec<f64> = jtj.iter().flatten().copied().collect();
    let mut a_nested = jtj.clone();
    let mut a_flat = flat.clone();
    let t0 = std::time::Instant::now();
    for i in 0..n {
        let diag = a_nested[i][i].abs().max(1.0);
        a_nested[i][i] += 0.001 * diag;
    }
    let tn = t0.elapsed().as_nanos() as f64;
    let t0 = std::time::Instant::now();
    for i in 0..n {
        let diag = a_flat[i * n + i].abs().max(1.0);
        a_flat[i * n + i] += 0.001 * diag;
    }
    let tf = t0.elapsed().as_nanos() as f64;
    black_box((a_nested, a_flat));
    println!(
        "cell B context: diag touch n=2048 nested {:.1}µs | flat {:.1}µs | {:.2}x",
        tn / 1e3,
        tf / 1e3,
        tn / tf.max(1.0)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let which = args.get(1).map(|s| s.as_str()).unwrap_or("ab");
    if which.contains('a') {
        cell_a();
    }
    if which.contains('b') {
        cell_b();
    }
}
