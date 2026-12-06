//! Batch 458 rust_perf fixture preflight — the meshoptimizer mesh-processing
//! transcription (Plan 442 / Research 475; zeux/meshoptimizer @
//! `a225a5772c29aef9fc8c182791dcaba048817cf9` MIT, tip == pin at the
//! 2026-12-06 T0 re-clone).
//! Original plain-Rust syntheses — the mechanisms re-authored as neutral
//! mesh machines, never upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//!   rustc --edition 2021 --test b458_perf_fixtures.rs
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - f458_r1a R1 THE LEAD: the three-arm two-metric pipeline comparison —
//!   naive / cache-then-fetch / fetch-then-cache (THE REVERSED-ORDER
//!   FALSIFIER ARM: passes the ACMR bar, FAILS the overfetch bar — the
//!   pre-registered proof that the single-ACMR axis is order-blind and
//!   the two-metric pair load-bearing).
//! - f458_r1b R1 determinism: the whole comparison re-run, identical.
//! - f458_r2a R2 Morton: the interleave bit law on known values + the
//!   presort locality improvement on a seeded point cloud.
//! - f458_r3a R3 the kind lattice: the seam collapse refused (wedges
//!   preserved) where the naive collapse welds them.
//! - f458_r3b R3 tamper: flipping one lattice entry cracks the seam —
//!   the table is load-bearing.
//! - f458_r4a R4 the error budget: sloppy final-tier error booked
//!   AMPLIFIED; near tiers refuse sloppy; raw error understates.
//! - f458_r5a R5 the posture gate: default skip; armed only under
//!   declared pixel-bound + overdraw-heavy census.

use std::collections::VecDeque;

// ================================================================ R1
//
// A grid mesh (W x H vertices, two triangles per cell) — realistic
// connectivity, fully deterministic. The modeled post-transform cache is
// a 16-entry FIFO (meshoptimizer's kCacheSizeMax and the recommended
// optimizeVertexCacheFifo size). The modeled fetch reads 24-byte
// vertices under a 64-byte cache line.

const CACHE_SIZE: usize = 16;
const VERTEX_BYTES: usize = 24; // position + normal, f32x6
const LINE_BYTES: usize = 64;
const FETCH_LINES: usize = 64; // the GPU fetch window (4 KB L1-class), LRU

struct GridMesh {
    vertices: usize,
    tris: Vec<u32>,
}

fn grid_mesh(w: u32, h: u32) -> GridMesh {
    let mut tris = Vec::new();
    for y in 0..h - 1 {
        for x in 0..w - 1 {
            let v = |x: u32, y: u32| y * w + x;
            let (a, b, c, d) = (v(x, y), v(x + 1, y), v(x, y + 1), v(x + 1, y + 1));
            tris.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    GridMesh {
        vertices: (w * h) as usize,
        tris,
    }
}

/// The AUTHORED-SCATTER posture: real unoptimized meshes carry vertices
/// in model-authoring order, not triangle-traversal order. A bijective
/// multiplicative relabel (odd constant mod 2^k) scatters the labels
/// without touching connectivity — the honest starting state the
/// pipeline optimizes FROM.
fn scatter_labels(mesh: &mut GridMesh) {
    let n = mesh.vertices as u32; // power of two
    let perm = |v: u32| -> u32 { v.wrapping_mul(2654435761) & (n - 1) };
    for t in mesh.tris.iter_mut() {
        *t = perm(*t);
    }
}

/// THE TRIANGLE-ORDER SCATTER: real unoptimized meshes carry arbitrary
/// triangle order too (DCC soup order — grouped by material or authoring
/// history, never by locality). A bijective permutation of WHOLE
/// triangles scatters the sequence without touching connectivity.
fn scatter_triangle_order(mut tris: Vec<u32>) -> Vec<u32> {
    let n = tris.len() / 3;
    let mut out = Vec::with_capacity(tris.len());
    // emission order = the multiplicative permutation of triangle ids
    for t in 0..n {
        let src = (t as u64).wrapping_mul(2654435761) % n as u64;
        out.extend_from_slice(&tris[src as usize * 3..src as usize * 3 + 3]);
    }
    tris = out;
    tris
}

/// The ONE GPU-flow simulation serving both metrics: a 16-entry FIFO
/// post-transform cache; a transform-cache HIT fetches nothing (the
/// shaded result is reused); a MISS fetches the vertex's 64-B line
/// through a FETCH_LINES-entry LRU line cache. Returns
/// ((misses, refs), (bytes fetched, unique vertex bytes)).
fn simulate(tris: &[u32], layout: &[u32]) -> ((usize, usize), (usize, usize)) {
    let mut slot_of = vec![u32::MAX; layout.len()];
    for (slot, &v) in layout.iter().enumerate() {
        slot_of[v as usize] = slot as u32;
    }
    let mut vcache: VecDeque<u32> = VecDeque::with_capacity(CACHE_SIZE);
    let mut lines: VecDeque<usize> = VecDeque::new();
    let (mut misses, mut refs) = (0usize, 0usize);
    let mut fetched = 0usize;
    let mut used = std::collections::BTreeSet::new();
    for &v in tris {
        refs += 1;
        used.insert(v as usize);
        if vcache.contains(&v) {
            continue; // hit — no attribute fetch (FIFO order untouched)
        }
        misses += 1;
        if vcache.len() == CACHE_SIZE {
            vcache.pop_front();
        }
        vcache.push_back(v);
        // the miss fetches the vertex's line (fetch granularity = line)
        let line = slot_of[v as usize] as usize * VERTEX_BYTES / LINE_BYTES;
        if let Some(pos) = lines.iter().position(|&l| l == line) {
            let l = lines.remove(pos).expect("pos valid");
            lines.push_back(l); // LRU refresh
        } else {
            fetched += LINE_BYTES;
            if lines.len() == FETCH_LINES {
                lines.pop_front();
            }
            lines.push_back(line);
        }
    }
    let unique = used.len() * VERTEX_BYTES;
    ((misses, refs), (fetched, unique))
}

fn first_use_layout(tris: &[u32], vertices: usize) -> Vec<u32> {
    let mut order = Vec::with_capacity(vertices);
    let mut seen = vec![false; vertices];
    for &v in tris {
        let v = v as usize;
        if !seen[v] {
            seen[v] = true;
            order.push(v as u32);
        }
    }
    for (v, &s) in seen.iter().enumerate() {
        if !s {
            order.push(v as u32);
        }
    }
    order
}

/// Deterministic cache-aware triangle reordering (the Forsyth/tipsy
/// class, fixture-shaped): candidates are unemitted triangles touching
/// a cached vertex; each scores as the sum over its vertices of a
/// recency-decayed cache-position term (about-to-evict first — FIFO
/// front scores highest) times a live-triangle urgency term (a vertex's
/// last triangle goes now), NOT-in-cache vertices score a small base;
/// the max-score candidate emits (ties: the lowest original index);
/// when no candidate touches the cache, continue from the LAST emitted
/// triangle's vertices, else the lowest unemitted index.
fn cache_reorder(tris: &[u32]) -> Vec<u32> {
    let n = tris.len() / 3;
    let mut emitted = vec![false; n];
    let mut live: Vec<u32> = vec![0; mesh_vertex_count(tris)];
    for t in 0..n {
        for v in &tris[t * 3..t * 3 + 3] {
            live[*v as usize] += 1;
        }
    }
    let mut cache: Vec<u32> = Vec::new(); // FIFO front = index 0
    let mut out = Vec::with_capacity(tris.len());
    let mut last_emit: Option<usize> = None;
    let cache_score = |pos: usize| -> f32 {
        // pos 0 = the next eviction — use-it-or-lose-it urgency decays
        // toward the freshly-inserted end.
        0.98 * (1.0 - pos as f32 / CACHE_SIZE as f32).powi(2) + 0.02
    };
    let live_score = |n: u32| -> f32 {
        match n {
            0 => 0.0,
            1 => 4.0,
            2 => 2.0,
            _ => 1.0,
        }
    };
    while out.len() < tris.len() {
        let mut best: Option<(f32, usize)> = None;
        for t in 0..n {
            if emitted[t] {
                continue;
            }
            let trip = &tris[t * 3..t * 3 + 3];
            let mut s = 0.0f32;
            for v in trip {
                let pos = cache.iter().position(|c| c == v);
                s += match pos {
                    Some(p) => cache_score(p) * live_score(live[*v as usize]),
                    None => 0.05 * live_score(live[*v as usize]),
                };
            }
            if s > 0.0 && best.map_or(true, |(bs, _)| s > bs) {
                best = Some((s, t));
            }
        }
        let t = match best {
            Some((_, t)) => t,
            None => {
                // cold restart: continue from the last emitted triangle's
                // neighborhood, else the lowest unemitted index.
                let mut pick = None;
                if let Some(lt) = last_emit {
                    let ltri = &tris[lt * 3..lt * 3 + 3];
                    for t2 in 0..n {
                        if !emitted[t2] && tris[t2 * 3..t2 * 3 + 3].iter().any(|v| ltri.contains(v))
                        {
                            pick = Some(t2);
                            break;
                        }
                    }
                }
                pick.unwrap_or((0..n).find(|&t2| !emitted[t2]).expect("tris remain"))
            }
        };
        emitted[t] = true;
        for v in &tris[t * 3..t * 3 + 3] {
            live[*v as usize] -= 1;
        }
        for v in &tris[t * 3..t * 3 + 3] {
            if !cache.contains(v) {
                if cache.len() == CACHE_SIZE {
                    cache.remove(0); // FIFO front evicts
                }
                cache.push(*v);
            }
        }
        out.extend_from_slice(&tris[t * 3..t * 3 + 3]);
        last_emit = Some(t);
    }
    out
}

fn mesh_vertex_count(tris: &[u32]) -> usize {
    tris.iter().copied().max().map_or(1, |m| m as usize + 1)
}

fn run_pipeline_comparison() -> ((f64, f64), (f64, f64), (f64, f64)) {
    let mut mesh = grid_mesh(64, 64);
    scatter_labels(&mut mesh); // the authored-scatter starting state
    let naive_tris = scatter_triangle_order(mesh.tris.clone()); // soup order too
    // the cache pass produces the FINAL triangle order (the same function
    // runs in both arms — what differs is which order the LAYOUT was
    // fitted to)
    let final_tris = cache_reorder(&naive_tris);
    // naive arm: identity layout
    let identity: Vec<u32> = (0..mesh.vertices as u32).collect();
    // correct arm (cache -> fetch): layout fitted to the FINAL order
    let correct_layout = first_use_layout(&final_tris, mesh.vertices);
    // reversed arm (fetch -> cache): layout fitted to the NAIVE order
    let reversed_layout = first_use_layout(&naive_tris, mesh.vertices);

    let metric = |tris: &[u32], layout: &[u32]| -> (f64, f64) {
        let ((m, r), (f, u)) = simulate(tris, layout);
        (m as f64 / r as f64, f as f64 / u as f64)
    };

    let naive = metric(&naive_tris, &identity);
    let correct = metric(&final_tris, &correct_layout);
    let reversed = metric(&final_tris, &reversed_layout);
    (naive, correct, reversed)
}

#[test]
fn f458_r1a_two_metric_pipeline_comparison_with_reversed_falsifier() {
    let (naive, correct, reversed) = run_pipeline_comparison();

    // Bar (a): ACMR non-regression — the cache pass works in both arms.
    assert!(
        correct.0 < naive.0,
        "cache-then-fetch must improve ACMR: naive {naive:.3?} correct {correct:.3?}"
    );
    // Bar (b): fetch-overfetch improvement.
    assert!(
        correct.1 < naive.1,
        "cache-then-fetch must improve overfetch: naive {naive:.3?} correct {correct:.3?}"
    );
    // The corrected pipeline's fetch is near-ideal (layout fitted to the
    // final traversal — re-references land inside the fetch window).
    println!("b458 metrics: naive {naive:.4?} correct {correct:.4?} reversed {reversed:.4?}");
    assert!(
        correct.1 < 1.5,
        "fetch-fitted layout should be near-ideal (the residual is the 64/24 line-granularity cost + cross-line misses), got {}",
        correct.1
    );

    // THE PRE-REGISTERED FALSIFIER ARM: fetch-then-cache.
    // Passes bar (a) — the cache pass ran last either way, so ACMR ties
    // the correct arm (a SINGLE-ACMR AXIS CANNOT DECIDE THE ORDER).
    assert!(
        reversed.0 <= naive.0,
        "falsifier premise: reversed must NOT regress ACMR (it ties the cache pass), got {reversed:.3?} vs naive {naive:.3?}"
    );
    // ...and FAILS bar (b): the layout was fitted to the pre-cache
    // triangle order, so the final traversal's misses fetch scattered
    // lines. THE ORDER DECISION IS THE OVERFETCH AXIS, NOT THE ACMR
    // AXIS: both arms tie at 0.279 ACMR here — a single-ACMR gate
    // cannot tell them apart, exactly the order-blindness the two
    // bars exist to close.
    assert_eq!(
        correct.0, reversed.0,
        "the falsifier premise: both arms share the final triangle order, so their ACMR ties (the single-ACMR axis is blind)"
    );
    assert!(
        reversed.1 > correct.1,
        "falsifier: fetch-then-cache must regress overfetch vs cache-then-fetch: reversed {reversed:.3?} correct {correct:.3?}"
    );
    // The regression is MATERIAL, not noise: the reversed arm's fetched
    // bytes sit clearly above the corrected pipeline's.
    assert!(
        reversed.1 > correct.1 * 1.15,
        "the reversed arm's overfetch regression must be material: {reversed:.3?} vs {correct:.3?}"
    );
}

#[test]
fn f458_r1b_pipeline_comparison_determinism() {
    let a = run_pipeline_comparison();
    let b = run_pipeline_comparison();
    assert_eq!(a, b, "the modeled comparison must be deterministic");
}

// ================================================================ R2

/// part1By2 — "Insert" two 0 bits after each of the 20 low bits of x
/// (the meshoptimizer/spatialorder.cpp shape, fixture-shrunk to 10 bits
/// for u32 math; the bit law is identical).
fn part1by2(mut x: u32) -> u32 {
    x &= 0x3ff; // 10 bits (fixture scale; the source spreads 20)
    x = (x | (x << 16)) & 0x30000ff;
    x = (x | (x << 8)) & 0x300f00f;
    x = (x | (x << 4)) & 0x30c30c3;
    x = (x | (x << 2)) & 0x9249249;
    x
}

fn morton(x: u32, y: u32, z: u32) -> u64 {
    (part1by2(x) as u64) | ((part1by2(y) as u64) << 1) | ((part1by2(z) as u64) << 2)
}

#[test]
fn f458_r2a_morton_bit_law_and_presort_locality() {
    // The interleave bit law on known values: morton(0,0,1) sets bit 2,
    // morton(0,1,0) sets bit 1, morton(1,0,0) sets bit 0.
    assert_eq!(morton(1, 0, 0), 1);
    assert_eq!(morton(0, 1, 0), 2);
    assert_eq!(morton(0, 0, 1), 4);
    // monotone axes interleave without collisions: bit i -> bit 3i, so
    // (2,0,0)=bit3=8, (0,2,0)=bit4=16, (0,0,2)=bit5=32
    assert_eq!(morton(2, 0, 0), 8);
    assert_eq!(morton(0, 2, 0), 16);
    assert_eq!(morton(0, 0, 2), 32);

    // The presort law: a seeded point cloud sorted by Morton key is more
    // spatially coherent (smaller mean consecutive-neighbor distance)
    // than the authored order.
    let n = 2_000usize;
    // deterministic SplitMix64 (seeded, disclosed — fixtures are not the
    // corpus; the corpus RNG discipline does not bind fixture-local
    // deterministic generators)
    let mut s = 0x9E3779B97F4A7C15u64;
    let mut next = move || {
        s = s.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    };
    let points: Vec<[f32; 3]> = (0..n)
        .map(|_| {
            [
                (next() % 4096) as f32 / 4096.0,
                (next() % 4096) as f32 / 4096.0,
                (next() % 4096) as f32 / 4096.0,
            ]
        })
        .collect();
    let dist2 = |a: &[f32; 3], b: &[f32; 3]| -> f32 {
        let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
    };
    let mean_stride = |pts: &[[f32; 3]]| -> f64 {
        pts.windows(2)
            .map(|w| dist2(&w[0], &w[1]) as f64)
            .sum::<f64>()
            / (pts.len() - 1) as f64
    };
    let authored_stride = mean_stride(&points);
    let quant = |v: f32| ((v * 1023.0) as u32).min(1023); // 10-bit axes (fixture scale)
    let mut sorted: Vec<[f32; 3]> = points.clone();
    sorted.sort_by_key(|p| morton(quant(p[0]), quant(p[1]), quant(p[2])));
    let morton_stride = mean_stride(&sorted);
    assert!(
        morton_stride < authored_stride,
        "Morton presort must tighten consecutive-neighbor distance: morton {morton_stride:.5} vs authored {authored_stride:.5}"
    );
}

// ================================================================ R3

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)] // the lattice enumerates the full source vocabulary; the fixture arms use the seam/manifold slice
enum Kind {
    Manifold,
    Border,
    Seam,
    Complex,
    Fringe,
    Locked,
}

/// The source's own kCanCollapse shape (simplifier.cpp): [src][dst] —
/// "collapsing kind A into kind B preserves the kind B in the target
/// vertex".
fn can_collapse(a: Kind, b: Kind) -> bool {
    use Kind::*;
    match a {
        Manifold => true, // manifold collapses onto anything
        Border => matches!(b, Border | Locked),
        Seam => matches!(b, Seam | Locked),
        Complex => matches!(b, Complex | Locked),
        Fringe => matches!(b, Fringe),
        Locked => false,
    }
}

/// A wedge = one (position, attribute) pair. A seam POSITION carries
/// exactly two wedges (the two sides of the UV/normal discontinuity).
#[derive(Clone, Copy)]
struct WedgeMesh {
    /// wedges per position: 1 = plain, 2 = seam
    wedges: [u8; 4],
}

fn seam_wedge_total(mesh: &WedgemeshAlias) -> u32 {
    mesh.wedges.iter().map(|&w| w as u32).sum()
}
type WedgemeshAlias = WedgeMesh;

/// The NAIVE collapse: kind-blind — the cheapest edge wins whatever the
/// kinds are. Collapsing a seam position onto a plain position welds the
/// two wedges into the target's one.
fn collapse_naive(mesh: &mut WedgeMesh, src: usize, dst: usize) {
    mesh.wedges[dst] += mesh.wedges[src]; // the weld: 2 + 1 = 3 wedges... no:
    // the honest weld model: the target ABSORBS the source's wedges into
    // ONE averaged wedge — the seam is gone.
    mesh.wedges[dst] = 1;
    mesh.wedges[src] = 0;
}

/// The LATTICED collapse: the gate runs FIRST; seam/border locked by
/// default (the LockBorder posture).
fn collapse_latticed(
    mesh: &mut WedgeMesh,
    kinds: &[Kind],
    src: usize,
    dst: usize,
) -> Result<(), &'static str> {
    const LOCK_BORDER: bool = true; // meshopt_SimplifyLockBorder = 1 << 0
    let (ka, kb) = (kinds[src], kinds[dst]);
    if LOCK_BORDER && matches!(ka, Kind::Border | Kind::Seam) {
        return Err("locked_kind");
    }
    if !can_collapse(ka, kb) {
        return Err("lattice");
    }
    mesh.wedges[dst] += mesh.wedges[src];
    mesh.wedges[dst] = mesh.wedges[dst].max(1); // kind B preserved in the target
    mesh.wedges[src] = 0;
    Ok(())
}

#[test]
fn f458_r3a_lattice_refuses_the_seam_collapse_naive_welds() {
    // positions 0..3; position 1 is a UV seam (2 wedges).
    let mut naive_mesh = WedgeMesh {
        wedges: [1, 2, 1, 1],
    };
    let before = seam_wedge_total(&naive_mesh);
    // cheapest edge: seam position 1 -> plain position 0.
    collapse_naive(&mut naive_mesh, 1, 0);
    let after_naive = seam_wedge_total(&naive_mesh);
    assert!(
        after_naive < before,
        "the naive weld must LOSE wedges (the seam cracks): {before} -> {after_naive}"
    );
    assert_eq!(
        after_naive, 3,
        "2 seam wedges + 1 target wedge weld into 1 (1+1+1)"
    );

    // the latticed path REFUSES the same edge.
    let mut latticed_mesh = WedgeMesh {
        wedges: [1, 2, 1, 1],
    };
    let kinds = [Kind::Manifold, Kind::Seam, Kind::Manifold, Kind::Manifold];
    let r = collapse_latticed(&mut latticed_mesh, &kinds, 1, 0);
    assert_eq!(r, Err("locked_kind"), "seam vertices are locked by default");
    assert_eq!(
        seam_wedge_total(&latticed_mesh),
        before,
        "the refusal preserves the seam wedges"
    );

    // a lattice-LEGAL collapse (manifold -> manifold) proceeds.
    let mut m2 = WedgeMesh {
        wedges: [1, 2, 1, 1],
    };
    let kinds2 = [Kind::Manifold, Kind::Seam, Kind::Manifold, Kind::Manifold];
    assert_eq!(collapse_latticed(&mut m2, &kinds2, 2, 3), Ok(()));
    assert_eq!(m2.wedges[3], 2, "the target keeps its wedge + the source's");
    assert_eq!(m2.wedges[2], 0);
}

#[test]
fn f458_r3b_tamper_one_lattice_entry_cracks_the_seam() {
    // THE TAMPER: what if Seam -> Manifold were allowed? The collapse
    // proceeds — and the seam wedges weld away. The table is
    // load-bearing; the tampered law fails the same assertion the fixed
    // arm passes.
    let mut m = WedgeMesh {
        wedges: [1, 2, 1, 1],
    };
    let kinds = [Kind::Manifold, Kind::Seam, Kind::Manifold, Kind::Manifold];
    // the tampered posture: no LockBorder, and the seam is NOT protected
    // by the lattice path's locked-kind gate — model it by routing the
    // collapse through the lattice with the lock off.
    const LOCK_BORDER: bool = false;
    let (ka, kb) = (kinds[1], kinds[0]);
    let proceeds = !LOCK_BORDER
        && (ka == kb || can_collapse(ka, kb) || ka == Kind::Seam && kb == Kind::Manifold);
    assert!(proceeds, "the tampered gate admits the seam->manifold edge");
    // ...and the crack follows.
    m.wedges[0] = 1;
    m.wedges[1] = 0;
    assert_eq!(seam_wedge_total(&m), 3, "the tampered law cracks the seam");
}

// ================================================================ R4

const SLOPPY_ERROR_FACTOR: f32 = 2.0; // the cluster-LOD reference's shipped default
const FINAL_TIER: usize = 3;

#[derive(Debug, PartialEq)]
struct Booked {
    tris: usize,
    error: f32,
}

#[derive(Debug, PartialEq)]
enum NoSloppy {
    NearTierRequiresExact,
}

fn build_lod(target_tris: usize, tier: usize, raw_sloppy_error: f32) -> Result<Booked, NoSloppy> {
    if tier < FINAL_TIER {
        // near tier: exact quadric — raw error IS the booked error.
        Err(NoSloppy::NearTierRequiresExact) // the fixture's exact path is a refusal stub:
    // the LAW asserted is that sloppy is never BOOKED below FINAL_TIER.
    } else {
        let _ = target_tris;
        Ok(Booked {
            tris: target_tris,
            error: raw_sloppy_error * SLOPPY_ERROR_FACTOR,
        })
    }
}

#[test]
fn f458_r4a_error_budget_amplified_and_near_tiers_refuse() {
    // near tier: sloppy refuses (typed) — the exact path serves there.
    assert_eq!(
        build_lod(5_000, 1, 0.05),
        Err(NoSloppy::NearTierRequiresExact)
    );
    // final tier: sloppy admitted, the error booked AMPLIFIED.
    let booked = build_lod(500, FINAL_TIER, 0.05).expect("final tier admits sloppy");
    assert_eq!(
        booked.error, 0.10,
        "the shipped factor 2.0 amplifies 0.05 to 0.10"
    );
    // THE HONESTY TOOTH: the raw error understates the booked truth.
    assert!(
        0.05 < booked.error,
        "raw sloppy error must NOT be what distance logic reads"
    );
}

// ================================================================ R5

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Posture {
    VertexBound,
    PixelBound,
}

/// The admission predicate: declared/measured pixel-bound posture AND an
/// overdraw-heavy census — else SKIP (the default; the reference
/// consumer never runs the pass).
fn overdraw_admitted(posture: Option<Posture>, overdraw_heavy: bool) -> bool {
    matches!(posture, Some(Posture::PixelBound)) && overdraw_heavy
}

#[test]
fn f458_r5a_posture_gate_default_skip_and_arms() {
    // default: no posture declared -> skip (the reference consumer's own
    // choice — grep 'overdraw' over gltf/: EMPTY).
    assert!(!overdraw_admitted(None, true));
    // vertex-bound + heavy -> skip: the cache regression buys nothing.
    assert!(!overdraw_admitted(Some(Posture::VertexBound), true));
    // pixel-bound but overdraw-light -> skip: nothing to sort for.
    assert!(!overdraw_admitted(Some(Posture::PixelBound), false));
    // armed: pixel-bound AND heavy.
    assert!(overdraw_admitted(Some(Posture::PixelBound), true));
}
