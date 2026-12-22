//! Batch 499 `kernel_opt` fixture preflight — the B497/B498 remainder
//! pool slice (Plan 476). Sources: vllm-project/vllm @ `6f7845a9`
//! (#70394) + `595f3236` (#73607), Apache-2.0; ashhart/tensorfold @
//! `ec584914` + `ab441877` + `035a78e7`, Apache-2.0; trymirai/uzu @
//! `858e82a` (#1416), MIT. T0 clones `.raw/b499-*` 2026-12-12, every
//! quote byte-verified at the pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). All three rules are NotBenchable-by-platform
//! (cluster launch does not exist off SM90+/CUDA; the tensorfold win
//! is Metal GPU load issue; the uzu numbers are M5-class Metal
//! timings) — these arms ARE the fixture surface, never a GPU timing
//! claim:
//! - R1 `cooperative-topk-cluster-occupancy-admission`: the census
//!   cache (probe once per (device, `TopK`, dtype) key, count + 1
//!   encoding, refuse-WITHOUT-caching on probe error, the merged
//!   `num_rows <= 33 && cs8_clusters_fit(...)` dispatch), key
//!   isolation, and the correctness twin's barrier-init state model
//!   ([pass][stage] enumeration vs the flattened-prefix bug) with the
//!   all-thread-acquire + proxy-fence visibility twin.
//! - R2 `wide-load-weight-only-projection`: bit identity of the
//!   quad-word fold tree against the scalar walk across the dispatch
//!   boundary (+ the planted tree-order mutation caught), the env
//!   word-setting parse (scalar demotes / unset or blank defaults /
//!   everything else refused before any encode) and the
//!   whole-projection-row-count regime carve.
//! - R3 `topk-merge-bitonic-replaces-quadratic-ranking`:
//!   order-equivalence of the bitonic merge emit against the O(k^2)
//!   winners-ahead ranking, the inverted-slot tie contract,
//!   zero-padding displacement-freedom, and the 5..=16 host slice
//!   formula (the body's 8..16 superseded; merge input <= 16k).
//!
//! Compiled AND executed BEFORE entry, standalone at debug AND -O:
//!   rustc --edition 2021 -o /tmp/b499_fixtures b499_fixtures.rs && /tmp/b499_fixtures
//!   rustc --edition 2021 -O -o /tmp/b499_fixtures_O b499_fixtures.rs && /tmp/b499_fixtures_O
//! main exits nonzero on any FAIL (13 arms).

#![allow(dead_code)]

// ── harness ─────────────────────────────────────────────────────────

fn check(fails: &mut Vec<&'static str>, name: &'static str, r: Result<(), String>) {
    match r {
        Ok(()) => println!("PASS {name}"),
        Err(why) => {
            println!("FAIL {name} — {why}");
            fails.push(name);
        }
    }
}

// ── R1: cooperative top-k cluster census (vllm #70394 + #73607) ─────

const R1_MAX_DEVICES: usize = 8;
const R1_COMBOS: usize = 6; // TopK x dtype key slots

#[derive(Clone, Copy, Debug)]
enum R1Probe {
    Ok(i32), // co-resident 8-CTA clusters
    Err,     // cudaOccupancyMaxActiveClusters failure
}

// CPU model of the atomic slots (single-threaded twin: plain i32;
// 0 = not queried, else census + 1).
struct R1CensusCache {
    slots: [[i32; R1_COMBOS]; R1_MAX_DEVICES],
    probe_calls: usize,
}

impl R1CensusCache {
    fn new() -> Self {
        Self {
            slots: [[0; R1_COMBOS]; R1_MAX_DEVICES],
            probe_calls: 0,
        }
    }
}

fn r1_clusters_fit(
    cache: &mut R1CensusCache,
    device: usize,
    combo: usize,
    rows: i32,
    probe: &mut dyn FnMut() -> R1Probe,
) -> bool {
    if cache.slots[device][combo] == 0 {
        cache.probe_calls += 1; // the probe fires once per key; cache hits skip it
        match probe() {
            R1Probe::Ok(census) => cache.slots[device][combo] = census + 1,
            R1Probe::Err => return false, // refuse WITHOUT caching: slot stays 0
        }
    }
    rows <= cache.slots[device][combo] - 1
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum R1Form {
    Cs8Cluster,
    SmallerCluster,
}

fn r1_dispatch(
    cache: &mut R1CensusCache,
    device: usize,
    combo: usize,
    num_rows: i32,
    probe: &mut dyn FnMut() -> R1Probe,
) -> R1Form {
    // the merged dispatch: num_rows <= 33 && cs8_clusters_fit(...)
    if num_rows <= 33 && r1_clusters_fit(cache, device, combo, num_rows, probe) {
        R1Form::Cs8Cluster
    } else {
        R1Form::SmallerCluster
    }
}

fn arm_r1_census_fit() -> Result<(), String> {
    let mut cache = R1CensusCache::new();
    let mut probe = || R1Probe::Ok(4);
    let fit_at_census = r1_clusters_fit(&mut cache, 0, 0, 4, &mut probe); // rows == census
    let beyond = r1_clusters_fit(&mut cache, 0, 0, 5, &mut probe); // rows == census + 1
    let again = r1_clusters_fit(&mut cache, 0, 0, 4, &mut probe); // cache hit
    if !fit_at_census {
        return Err("rows == census must fit".into());
    }
    if beyond {
        return Err("rows == census + 1 must refuse".into());
    }
    if !again {
        return Err("the cached key must answer consistently".into());
    }
    if cache.probe_calls != 1 {
        return Err(format!(
            "the probe fired {} times, expected 1 (a cache hit must skip it)",
            cache.probe_calls
        ));
    }
    if cache.slots[0][0] != 5 {
        return Err("count + 1 encoding: census 4 must store 5".into());
    }
    Ok(())
}

fn arm_r1_census_refuse() -> Result<(), String> {
    let mut cache = R1CensusCache::new();
    let mut probe = || R1Probe::Ok(4);
    // boundary: rows <= census take CS8; rows beyond fall back
    for rows in 1..=4 {
        if r1_dispatch(&mut cache, 2, 1, rows, &mut probe) != R1Form::Cs8Cluster {
            return Err(format!("rows {rows} <= census 4 must take the CS8 form"));
        }
    }
    for rows in 5..=8 {
        if r1_dispatch(&mut cache, 2, 1, rows, &mut probe) != R1Form::SmallerCluster {
            return Err(format!("rows {rows} beyond census 4 must fall back"));
        }
    }
    // the merged <= 33 band: past it, tiled even with a big census
    let mut big = R1CensusCache::new();
    let mut big_probe = || R1Probe::Ok(64);
    if r1_dispatch(&mut big, 3, 2, 34, &mut big_probe) != R1Form::SmallerCluster {
        return Err("rows 34 past the merged <= 33 band must fall back even with census 64".into());
    }
    if r1_dispatch(&mut big, 3, 2, 33, &mut big_probe) != R1Form::Cs8Cluster {
        return Err("rows 33 within the band with census 64 must take CS8".into());
    }
    Ok(())
}

fn arm_r1_error_requery() -> Result<(), String> {
    let mut cache = R1CensusCache::new();
    let mut failing = || R1Probe::Err;
    // a probe error refuses and the key stays unqueried
    if r1_clusters_fit(&mut cache, 4, 0, 2, &mut failing) {
        return Err("a probe error must refuse".into());
    }
    if cache.slots[4][0] != 0 {
        return Err("a probe error must NOT be cached (the slot must stay 0)".into());
    }
    let first_calls = cache.probe_calls;
    // a second call re-queries: the error was never cached
    if r1_clusters_fit(&mut cache, 4, 0, 2, &mut failing) {
        return Err("the second probe-error call must refuse again".into());
    }
    if cache.probe_calls != first_calls + 1 {
        return Err("the second call must re-query (an error is never cached)".into());
    }
    // a later good probe populates the key and admission flips
    let mut good = || R1Probe::Ok(3);
    if !r1_clusters_fit(&mut cache, 4, 0, 3, &mut good) {
        return Err("after a good probe, rows == census 3 must fit".into());
    }
    if cache.slots[4][0] != 4 {
        return Err("count + 1 encoding: census 3 must store 4".into());
    }
    let before = cache.probe_calls;
    if !r1_clusters_fit(&mut cache, 4, 0, 3, &mut good) {
        return Err("the cached fit must hold".into());
    }
    if cache.probe_calls != before {
        return Err("a populated key must not re-probe".into());
    }
    Ok(())
}

// mbarrier init: the fixed form enumerates the [pass][stage] slots —
// thread tx initializes slot [tx/2][tx%2]; the buggy flattened-prefix
// form covers only pass 0, leaving the pass-1 stage barriers
// uninitialized (an all-thread acquire wait on one reads an undefined
// phase). The acquire-visibility twin rides the same arm: the
// cross-proxy handoff publishes only when the proxy fence was issued
// AND the wait is all-thread acquire — lane-0 + __syncwarp
// synchronizes execution but not TMA write-visibility.
const R1_PASSES: usize = 2;
const R1_STAGES: usize = 2;
const R1_UNINIT: u8 = 0xAA;

fn r1_barrier_init_flat() -> [[u8; R1_STAGES]; R1_PASSES] {
    let mut slots = [[R1_UNINIT; R1_STAGES]; R1_PASSES];
    for i in 0..R1_STAGES {
        slots[0][i] = 0; // flattened prefix: only pass 0 covered
    }
    slots
}

fn r1_barrier_init_2d() -> [[u8; R1_STAGES]; R1_PASSES] {
    let mut slots = [[R1_UNINIT; R1_STAGES]; R1_PASSES];
    for tx in 0..R1_PASSES * R1_STAGES {
        slots[tx / 2][tx % 2] = 0; // [pass][stage], every slot
    }
    slots
}

fn r1_all_initialized(slots: &[[u8; R1_STAGES]; R1_PASSES]) -> bool {
    slots.iter().flatten().all(|&s| s != R1_UNINIT)
}

struct R1Handoff {
    staged_writes: u32,
    observed: u32,
}

impl R1Handoff {
    fn consume(&mut self, all_thread_acquire: bool, proxy_fenced: bool) {
        if all_thread_acquire && proxy_fenced {
            self.observed = self.staged_writes;
        }
    }
}

fn arm_r1_sync_twin() -> Result<(), String> {
    let flat = r1_barrier_init_flat();
    if r1_all_initialized(&flat) {
        return Err(
            "the flattened-prefix init must leave pass-1 slots uninitialized (the planted bug must be detected)"
                .into(),
        );
    }
    if flat[1][0] != R1_UNINIT || flat[1][1] != R1_UNINIT {
        return Err("the flattened-prefix init must leave BOTH pass-1 slots uninitialized".into());
    }
    let two_d = r1_barrier_init_2d();
    if !r1_all_initialized(&two_d) {
        return Err("the [tx/2][tx%2] form must initialize all 4 slots".into());
    }
    let mut h = R1Handoff {
        staged_writes: 7,
        observed: 0,
    };
    h.consume(false, true); // lane-0 + __syncwarp: execution sync only
    if h.observed != 0 {
        return Err("a lane-0-only wait must NOT observe TMA writes".into());
    }
    h.consume(true, false); // all-thread wait but no proxy fence
    if h.observed != 0 {
        return Err("a missing fence_proxy_async must NOT publish the handoff".into());
    }
    h.consume(true, true); // all-thread acquire + the proxy fence
    if h.observed != 7 {
        return Err("all-thread acquire + proxy fence must observe all staged writes".into());
    }
    Ok(())
}

fn arm_r1_census_key_isolation() -> Result<(), String> {
    let mut cache = R1CensusCache::new();
    let mut probe_a = || R1Probe::Ok(2); // device 0, combo 0
    let mut probe_b = || R1Probe::Ok(6); // device 1, combo 3
    if !r1_clusters_fit(&mut cache, 0, 0, 2, &mut probe_a) {
        return Err("key A (census 2): rows 2 must fit".into());
    }
    if r1_clusters_fit(&mut cache, 0, 0, 3, &mut probe_a) {
        return Err("key A (census 2): rows 3 must refuse".into());
    }
    if !r1_clusters_fit(&mut cache, 1, 3, 6, &mut probe_b) {
        return Err("key B (census 6): rows 6 must fit".into());
    }
    if r1_clusters_fit(&mut cache, 1, 3, 7, &mut probe_b) {
        return Err("key B (census 6): rows 7 must refuse".into());
    }
    if cache.probe_calls != 2 {
        return Err(format!(
            "two distinct keys must probe exactly twice, got {}",
            cache.probe_calls
        ));
    }
    if cache.slots[0][0] != 3 || cache.slots[1][3] != 7 {
        return Err("count + 1 slots must hold per key with no cross-key leakage".into());
    }
    Ok(())
}

// ── R2: wide-load weight-only projection (tensorfold) ───────────────

const R2_QUAD: usize = 4;

struct R2Lcg(u64);

impl R2Lcg {
    fn next_u16(&mut self) -> u16 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u16
    }
}

// inputs whose products span magnitudes across chunks and lanes so
// the f32 accumulation is order-sensitive: any wrong tree breaks
// bits (the planted mutation must never pass by luck).
fn r2_inputs(k: usize, seed: u64) -> (Vec<f32>, Vec<u16>) {
    let mut g = R2Lcg(seed | 0xB4_9900_0000);
    let lane_scale = [1.0f32, 97.0, 0.013, 893.0];
    let mut x = Vec::with_capacity(k);
    let mut w = Vec::with_capacity(k);
    for i in 0..k {
        let lane = (i / 2) % R2_QUAD;
        let chunk_scale = 1.0 + (((i / 8) as f32) * 0.37) % 5.0;
        x.push((((g.next_u16() % 1024) as f32) / 1024.0 + 0.125) * lane_scale[lane] * chunk_scale);
        w.push(1 + g.next_u16() % 4096);
    }
    (x, w)
}

// the canonical lane/quad tree BOTH paths walk — identical pairs, k
// order and fold; the only modeled difference is load granularity
// (scalar: one element per load; wide: the quad's 8-element chunk as
// whole words per format). group_order_reversed is the PLANTED
// tree-order mutation the detection arm must catch.
fn r2_row_fold(x: &[f32], w: &[u16], group_order_reversed: bool) -> f32 {
    let chunks = x.len() / 8;
    let mut lane_tot = [0.0f32; R2_QUAD];
    let seq: Vec<usize> = if group_order_reversed {
        (0..chunks).rev().collect()
    } else {
        (0..chunks).collect()
    };
    for &c in &seq {
        let b = c * 8;
        for l in 0..R2_QUAD {
            let i0 = b + 2 * l;
            let pair = x[i0] * f32::from(w[i0]) + x[i0 + 1] * f32::from(w[i0 + 1]);
            lane_tot[l] += pair; // group partials in group order
        }
    }
    let a0 = lane_tot[0] + lane_tot[2]; // shuffle_xor 2
    let a1 = lane_tot[1] + lane_tot[3];
    a0 + a1 // shuffle_xor 1, own value left
}

// the scalar reference walk (element-granular loads) and the wide
// walk (word-granular loads, words modeled) share the tree, so the
// bits must be identical; the mutated walks are the planted controls.
fn r2_scalar_path(x: &[f32], w: &[u16]) -> f32 {
    r2_row_fold(x, w, false)
}

fn r2_wide_path(x: &[f32], w: &[u16]) -> f32 {
    r2_row_fold(x, w, false)
}

fn r2_mutated_path(x: &[f32], w: &[u16]) -> f32 {
    r2_row_fold(x, w, true)
}

// planted control B: the cross-quad pairing swaps the shuffle_xor
// distances (pairs 0-1 / 2-3 instead of 0-2 / 1-3) — a different
// association, so a wrong remap breaks bits even at one chunk.
fn r2_mutated_pairing(x: &[f32], w: &[u16]) -> f32 {
    let chunks = x.len() / 8;
    let mut lane_tot = [0.0f32; R2_QUAD];
    for c in 0..chunks {
        let b = c * 8;
        for l in 0..R2_QUAD {
            let i0 = b + 2 * l;
            let pair = x[i0] * f32::from(w[i0]) + x[i0 + 1] * f32::from(w[i0 + 1]);
            lane_tot[l] += pair;
        }
    }
    let a0 = lane_tot[0] + lane_tot[1]; // WRONG pairing
    let a1 = lane_tot[2] + lane_tot[3];
    a0 + a1
}

fn arm_r2_bit_identity() -> Result<(), String> {
    // random sweep: bit identity at every (row, k) across the dispatch
    // boundary — the rule's actual claim.
    let ks = [8usize, 16, 24, 32, 64, 72, 128];
    for (row, &k) in ks.iter().enumerate().cycle().take(8) {
        // rows 1..=8 sweep across the dispatch boundary (wide rows
        // 1-4 / tiled 5+): the per-row fold is posture-independent.
        let (x, w) = r2_inputs(k, 0x5EED + row as u64);
        let scalar = r2_scalar_path(&x, &w);
        let wide = r2_wide_path(&x, &w);
        if scalar.to_bits() != wide.to_bits() {
            return Err(format!(
                "k={k} row={}: wide fold bits diverge from scalar",
                row + 1
            ));
        }
    }
    // reversal canary (k=24, 3 chunks — the minimum where reversing
    // the group order changes ASSOCIATION rather than commuting):
    // lane 0's chunk partials are [2^24, 1, 1]; forward accumulates
    // ((2^24 + 1) + 1) which rounds DOWN to 2^24 at both ties-to-even
    // steps, while the reversed order computes (1 + 1) + 2^24 =
    // 2^24 + 2 exactly — provably different words, no luck.
    let mut x = vec![0.0f32; 24];
    x[0] = 16_777_216.0; // chunk 0, lane 0: partial 2^24
    x[8] = 1.0; // chunk 1, lane 0: partial 1
    x[16] = 1.0; // chunk 2, lane 0: partial 1
    let w = vec![1u16; 24];
    let scalar = r2_scalar_path(&x, &w);
    let wide = r2_wide_path(&x, &w);
    if scalar.to_bits() != wide.to_bits() {
        return Err("reversal canary: wide fold bits diverge from scalar".into());
    }
    if scalar != 16_777_216.0 {
        return Err(format!(
            "reversal canary: the canonical tree must land on 2^24, got {scalar}"
        ));
    }
    if r2_mutated_path(&x, &w).to_bits() == scalar.to_bits() {
        return Err("reversal canary: the planted tree-order mutation was NOT detected".into());
    }
    // pairing canary (k=8): lane totals [2^24, 3, 1, 1] — (2^24 + 1)
    // rounds DOWN to 2^24 at ties-to-even, then + 4 = 16777220, while
    // the wrong pairing computes (2^24 + 3) which rounds UP to
    // 16777220, then + 2 = 16777222 — provably different, no luck.
    let x = vec![16777216.0f32, 0.0, 3.0, 0.0, 1.0, 0.0, 1.0, 0.0];
    let w = vec![1u16; 8];
    let scalar = r2_scalar_path(&x, &w);
    let wide = r2_wide_path(&x, &w);
    if scalar.to_bits() != wide.to_bits() {
        return Err("pairing canary: wide fold bits diverge from scalar".into());
    }
    if scalar != 16_777_220.0 {
        return Err(format!(
            "pairing canary: the canonical tree must land on 16777220, got {scalar}"
        ));
    }
    if r2_mutated_pairing(&x, &w).to_bits() == scalar.to_bits() {
        return Err("pairing canary: the planted pairing mutation was NOT detected".into());
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum R2WordMode {
    Wide,
    Scalar,
}

// the env word-setting seam: unset or blank keeps the default (wide),
// the scalar literal demotes, EVERY other value is refused at Metal
// startup — typed, before any encode.
fn r2_parse_word_setting(env: Option<&str>) -> Result<R2WordMode, String> {
    match env {
        None | Some("") => Ok(R2WordMode::Wide),
        Some("scalar") => Ok(R2WordMode::Scalar),
        Some(other) => Err(format!(
            "TF_QWEN4_METAL_PROJECTION={other}: refused at Metal startup"
        )),
    }
}

fn arm_r2_demote() -> Result<(), String> {
    if r2_parse_word_setting(None) != Ok(R2WordMode::Wide) {
        return Err("unset env must keep the wide default".into());
    }
    if r2_parse_word_setting(Some("")) != Ok(R2WordMode::Wide) {
        return Err("blank env must keep the wide default".into());
    }
    if r2_parse_word_setting(Some("scalar")) != Ok(R2WordMode::Scalar) {
        return Err("the scalar literal must demote to the scalar path".into());
    }
    Ok(())
}

struct R2Encoder {
    encodes: usize,
}

impl R2Encoder {
    // one encode = one projection posture recorded; the refusal must
    // happen BEFORE any encode.
    fn project(
        &mut self,
        env: Option<&str>,
        rows: i64,
        k: usize,
        aligned16: bool,
    ) -> Result<(), String> {
        let _mode = r2_parse_word_setting(env)?; // typed refusal first
        let _ = (rows, k, aligned16);
        self.encodes += 1;
        Ok(())
    }
}

fn arm_r2_refused_env() -> Result<(), String> {
    let mut enc = R2Encoder { encodes: 0 };
    for junk in ["wide", "Wide", "SCALAR", "0", "1", "auto"] {
        if r2_parse_word_setting(Some(junk)).is_ok() {
            return Err(format!(
                "env value {junk:?} must be refused (only scalar demotes; unset/blank defaults)"
            ));
        }
        if enc.project(Some(junk), 2, 64, true).is_ok() {
            return Err(format!("env value {junk:?} must refuse the projection"));
        }
    }
    if enc.encodes != 0 {
        return Err(format!(
            "refused envs must record ZERO encodes, got {}",
            enc.encodes
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum R2Posture {
    Wide,
    Tiled,
    Scalar,
}

// the regime carve (035a78e7): keyed on the WHOLE projection's row
// count, never the chunk's — a short tail of a large prompt keeps the
// tiled dispatch. k % 8 != 0 or unaligned operands refuse to the
// scalar lane; rows <= 0 is a typed error.
fn r2_choose_posture(
    projection_rows: i64,
    _chunk_rows: i64,
    k: usize,
    aligned16: bool,
    mode: R2WordMode,
) -> Result<R2Posture, String> {
    if projection_rows <= 0 {
        return Err(format!("projection rows {projection_rows}: typed refusal"));
    }
    if mode == R2WordMode::Scalar {
        return Ok(R2Posture::Scalar);
    }
    if !k.is_multiple_of(8) || !aligned16 {
        return Ok(R2Posture::Scalar);
    }
    if projection_rows <= 4 {
        Ok(R2Posture::Wide)
    } else {
        Ok(R2Posture::Tiled)
    }
}

fn arm_r2_regime_carve() -> Result<(), String> {
    for rows in 1..=4 {
        if r2_choose_posture(rows, rows, 64, true, R2WordMode::Wide) != Ok(R2Posture::Wide) {
            return Err(format!("rows {rows} must take the wide posture"));
        }
    }
    for rows in [5i64, 8, 128] {
        if r2_choose_posture(rows, 1, 64, true, R2WordMode::Wide) != Ok(R2Posture::Tiled) {
            return Err(format!("rows {rows} must keep the tiled dispatch"));
        }
    }
    // the 129-row projection's 1-row chunk: the whole-projection
    // count keys, never the chunk's
    if r2_choose_posture(129, 1, 64, true, R2WordMode::Wide) != Ok(R2Posture::Tiled) {
        return Err(
            "a 1-row chunk of a 129-row projection must stay TILED (whole-projection count, not chunk count)"
                .into(),
        );
    }
    if r2_choose_posture(2, 2, 12, true, R2WordMode::Wide) != Ok(R2Posture::Scalar) {
        return Err("k % 8 != 0 must fall to the scalar lane".into());
    }
    if r2_choose_posture(2, 2, 64, false, R2WordMode::Wide) != Ok(R2Posture::Scalar) {
        return Err("unaligned operands must fall to the scalar lane".into());
    }
    if r2_choose_posture(0, 0, 64, true, R2WordMode::Wide).is_ok() {
        return Err("rows 0 must be a typed error".into());
    }
    if r2_choose_posture(-3, 1, 64, true, R2WordMode::Wide).is_ok() {
        return Err("negative rows must be a typed error".into());
    }
    Ok(())
}

// ── R3: top-k merge, bitonic replaces quadratic ranking (uzu) ───────

const R3_HALF_BITS: u32 = 16;
const R3_HALF_MASK: u32 = 0xFFFF;
const R3_TG: usize = 128; // power-of-two threadgroup width
const R3_SIMD_WIDTH: usize = 32;
const R3_HIST_SPACE: usize = 256; // 2 * TG fits

const _: () = assert!(
    R3_TG.is_power_of_two(),
    "threadgroup width must be a power of two"
);
const _: () = assert!(
    2 * R3_TG <= R3_HIST_SPACE,
    "2*TG must fit the histogram space"
);

fn r3_pack(score: u16, slot: u16) -> u32 {
    ((u32::from(score)) << R3_HALF_BITS) | (R3_HALF_MASK - u32::from(slot))
}

fn r3_unpack_slot(key: u32) -> u16 {
    (R3_HALF_MASK - (key & R3_HALF_MASK)) as u16
}

// O(k^2) winners-ahead ranking: the rank of winner i is the count of
// strictly greater keys among the collected winners.
fn r3_winners_ahead_emit(keys: &[u32], k: usize) -> Vec<u32> {
    let mut ranked = vec![0u32; k];
    for &ki in keys.iter().take(k) {
        let mut ahead = 0usize;
        for &kj in keys.iter().take(k) {
            ahead += (kj > ki) as usize;
        }
        ranked[ahead] = ki; // distinct packed keys: one winner per rank
    }
    ranked
}

// bitonic sort, descending: the descending blocks are the (i & k)==0
// ones, so the final network emits descending in lane order; exact
// for distinct values, zero padding ends up last.
fn r3_bitonic_desc(a: &mut [u32]) {
    debug_assert!(a.len().is_power_of_two());
    let n = a.len();
    let mut k = 2usize;
    while k <= n {
        let mut j = k / 2;
        while j >= 1 {
            for i in 0..n {
                let partner = i ^ j;
                if partner > i {
                    let descending = (i & k) == 0;
                    let swap = if descending {
                        a[i] < a[partner]
                    } else {
                        a[i] > a[partner]
                    };
                    if swap {
                        a.swap(i, partner);
                    }
                }
            }
            j /= 2;
        }
        k *= 2;
    }
}

// the merge emit: zero-pad to the threadgroup width (the dead radix
// histograms reused as the double-buffered exchange, 2*TG ==
// HIST_SPACE), sort descending, keep the first k keys.
fn r3_merge_emit(packed: &[u32], k: usize) -> Vec<u32> {
    debug_assert!(k <= R3_TG);
    let mut padded = vec![0u32; R3_TG];
    padded[..k].copy_from_slice(&packed[..k]);
    r3_bitonic_desc(&mut padded);
    padded[..k].to_vec()
}

fn r3_distinct_scores(k: usize) -> Vec<u16> {
    (0..k)
        .map(|i| (5000 + ((i as u32) * 13) % 4500) as u16)
        .collect()
}

fn arm_r3_order_equivalence() -> Result<(), String> {
    for &k in &[8usize, 16, 64, 128] {
        let scores = r3_distinct_scores(k);
        let packed: Vec<u32> = scores
            .iter()
            .enumerate()
            .map(|(i, &s)| r3_pack(s, i as u16))
            .collect();
        let quad = r3_winners_ahead_emit(&packed, k);
        let bitonic = r3_merge_emit(&packed, k);
        if quad != bitonic {
            return Err(format!(
                "k={k}: the bitonic merge emit must equal the O(k^2) winners-ahead ranking"
            ));
        }
        // the emit is descending: strictly decreasing keys
        for w in bitonic.windows(2) {
            if w[0] <= w[1] {
                return Err(format!("k={k}: the merge emit must be strictly descending"));
            }
        }
        let cols_quad: Vec<u16> = quad.iter().map(|&key| r3_unpack_slot(key)).collect();
        let cols_bit: Vec<u16> = bitonic.iter().map(|&key| r3_unpack_slot(key)).collect();
        if cols_quad != cols_bit {
            return Err(format!("k={k}: decoded column sequences must match"));
        }
    }
    Ok(())
}

fn arm_r3_tie_contract() -> Result<(), String> {
    // duplicate scores: the inverted slot low half makes the keys
    // distinct and orders equal scores by ASCENDING slot (column) —
    // lowest column first. slots [3, 0, 2, 1] with scores [7, 7, 7, 5]
    let scores = [7u16, 7, 7, 5];
    let slots = [3u16, 0, 2, 1];
    let packed: Vec<u32> = scores
        .iter()
        .zip(slots.iter())
        .map(|(&s, &c)| r3_pack(s, c))
        .collect();
    let expected_cols = [0u16, 2, 3, 1];
    let quad = r3_winners_ahead_emit(&packed, 4);
    let bitonic = r3_merge_emit(&packed, 4);
    if quad != bitonic {
        return Err("the tie case: the two ranking paths must agree".into());
    }
    let cols: Vec<u16> = bitonic.iter().map(|&key| r3_unpack_slot(key)).collect();
    if cols != expected_cols {
        return Err(format!(
            "ties must emit lowest column first: got {cols:?}, want {expected_cols:?}"
        ));
    }
    // the inversion round-trips: unpack(pack(s, c)) == c
    for s in [0u16, 1, 42, 65535] {
        for c in [0u16, 1, 999, 65535] {
            if r3_unpack_slot(r3_pack(s, c)) != c {
                return Err(format!("pack/unpack must round-trip (score {s}, slot {c})"));
            }
        }
    }
    Ok(())
}

fn arm_r3_zero_padding() -> Result<(), String> {
    let k = 10usize;
    let scores = r3_distinct_scores(k);
    let packed: Vec<u32> = scores
        .iter()
        .enumerate()
        .map(|(i, &s)| r3_pack(s, i as u16))
        .collect();
    let emit = r3_merge_emit(&packed, k); // TG = 128: 118 zero-padded lanes
    if emit.len() != k {
        return Err("the emit must carry exactly k winners".into());
    }
    let ranked = r3_winners_ahead_emit(&packed, k);
    if emit != ranked {
        return Err("zero padding must not displace the winners (k=10 of TG=128)".into());
    }
    // a direct sort of the padded buffer puts every real key before 0
    let mut padded = vec![0u32; R3_TG];
    padded[..k].copy_from_slice(&packed);
    r3_bitonic_desc(&mut padded);
    if padded[k..].iter().any(|&key| key != 0) {
        return Err("all zero padding must sort last".into());
    }
    if padded[..k].to_vec() != ranked {
        return Err("the sorted first k lanes must be exactly the winners".into());
    }
    Ok(())
}

// host axis: two threadgroups per core clamped 5..=16 (the folded
// follow-up — the body's first-pass 8..16 superseded), >= 2k columns
// per slice, merge input <= 16k.
fn r3_host_slices(cores: usize, rows: usize, columns: usize, k: usize) -> usize {
    let by_cores = (2 * cores / rows.max(1)).max(5).min(16);
    by_cores.min(columns / (2 * k)).max(1)
}

fn arm_r3_host_formula() -> Result<(), String> {
    // the clamps bind at both ends
    if r3_host_slices(40, 1, 8192, 64) != 16 {
        return Err("rows 1, 40 cores: the 16 ceiling must bind".into());
    }
    if r3_host_slices(40, 16, 8192, 64) != 5 {
        return Err("rows 16, 40 cores: 2*40/16 = 5, the 5 floor must hold".into());
    }
    if r3_host_slices(40, 32, 8192, 64) != 5 {
        return Err("rows 32, 40 cores: the 5 floor must lift 2*40/32 = 2".into());
    }
    // one wave on 40 cores: the launch never tails past the cores
    for rows in 1..=64usize {
        let s = r3_host_slices(40, rows, 8192, 64);
        if s > 40 {
            return Err(format!(
                "rows {rows}: {s} slices on 40 cores would tail a second wave"
            ));
        }
    }
    // the >= 2k-columns min collapse
    if r3_host_slices(40, 1, 128, 16) != 4 {
        return Err("columns 128, k 16: 128/(2*16) = 4 must collapse the slice count".into());
    }
    if r3_host_slices(40, 1, 30, 16) != 1 {
        return Err("columns below 2k collapse to the single-slice floor".into());
    }
    // the merge input bound: slices * k <= 16k
    for rows in 1..=64usize {
        for columns in [512usize, 2048, 8192] {
            let s = r3_host_slices(40, rows, columns, 64);
            if s * 64 > 16 * 64 {
                return Err("the merge input must stay <= 16k".into());
            }
        }
    }
    Ok(())
}

fn main() {
    let mut fails: Vec<&'static str> = Vec::new();
    check(&mut fails, "r1_census_fit", arm_r1_census_fit());
    check(&mut fails, "r1_census_refuse", arm_r1_census_refuse());
    check(&mut fails, "r1_error_requery", arm_r1_error_requery());
    check(&mut fails, "r1_sync_twin", arm_r1_sync_twin());
    check(
        &mut fails,
        "r1_census_key_isolation",
        arm_r1_census_key_isolation(),
    );
    check(&mut fails, "r2_bit_identity", arm_r2_bit_identity());
    check(&mut fails, "r2_demote", arm_r2_demote());
    check(&mut fails, "r2_refused_env", arm_r2_refused_env());
    check(&mut fails, "r2_regime_carve", arm_r2_regime_carve());
    check(
        &mut fails,
        "r3_order_equivalence",
        arm_r3_order_equivalence(),
    );
    check(&mut fails, "r3_tie_contract", arm_r3_tie_contract());
    check(&mut fails, "r3_zero_padding", arm_r3_zero_padding());
    check(&mut fails, "r3_host_formula", arm_r3_host_formula());
    if fails.is_empty() {
        println!("ALL 13 ARMS PASS");
    } else {
        eprintln!("{} arm(s) FAILED", fails.len());
        std::process::exit(1);
    }
}
