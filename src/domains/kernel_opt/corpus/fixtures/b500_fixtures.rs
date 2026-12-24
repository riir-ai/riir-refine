//! Batch 500 kernel_opt fixture preflight — the kernel_opt slice (Plan
//! 477). Source: ashhart/tensorfold @ `08d044e4d75dadca6f744f834b2191793e061578`
//! (#7556 'perf(hip): reduce LDS and vectorize Flash Next sparse_lanes
//! attention', merged), Apache-2.0. T0 clone `.raw/b500-tensorfold`
//! 2026-12-12, pin ancestor-verified of origin/main, every quote
//! byte-verified at the pin.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). The rule is NotBenchable-by-platform (the win
//! is HIP/RDNA LDS occupancy + e2e prefill TTFT; the corpus validator
//! prices CPU ns/iter + allocs — the B475/B493/B496 taxonomy posture)
//! — these arms ARE the fixture surface, never a GPU timing claim:
//! - R1 `uniform-operand-never-staged-per-group`: the footprint model
//!   (per-group staging of a wave-uniform operand multiplies the LDS
//!   budget by the group count while a staged-once copy stays flat;
//!   the per-bucket records 5728/6288 and the incumbent 26560
//!   RECONSTRUCT exactly from the varying-only staging shape, so the
//!   arithmetic is the decision content), value parity of the
//!   wave-uniform direct-read path against the per-group staged path
//!   (per-head scalar pointers, out-of-range heads clamp to head 0),
//!   the chunked-alignment-split staging contract (136-B row stride is
//!   8-byte aligned and not 16-byte; the uint2 split assembles the bulk
//!   bytes; the planted 132-B misaligned stride caught by the % 8
//!   gate), and the launch-side admission gate (one unaligned pointer
//!   poisons the OR form; unaligned refuses to the byte-identical
//!   fallback, aligned admits).
//!
//! Compiled AND executed BEFORE entry, standalone at debug AND -O:
//!   rustc --edition 2021 -o /tmp/b500_fixtures src/domains/kernel_opt/corpus/fixtures/b500_fixtures.rs && /tmp/b500_fixtures
//!   rustc --edition 2021 -O -o /tmp/b500_fixtures_O src/domains/kernel_opt/corpus/fixtures/b500_fixtures.rs && /tmp/b500_fixtures_O
//! main exits nonzero on any FAIL (4 arms).

#![allow(dead_code)]

// ── harness ─────────────────────────────────────────────────────────

fn check(fails: &mut Vec<&'static str>, name: &'static str, r: Result<(), String>) {
    match r {
        Ok(()) => println!("PASS {}", name),
        Err(why) => {
            println!("FAIL {} — {}", name, why);
            fails.push(name);
        }
    }
}

// ── R1: uniform-operand-never-staged-per-group (tensorfold 08d044e4) ─

const R1_MOST_DIMS: usize = 256; // kSparseMostDims (sparse.hpp:10)
const R1_TILE: usize = 32; // kSparseTile
const R1_CHUNK: usize = 64; // kLanesChunk
const R1_CHUNK_PAD: usize = R1_CHUNK + 4; // kLanesChunkPad — 68 u16 == 136 B

/// r1a — the footprint model: staging a wave-uniform operand per-group
/// multiplies the LDS budget by the group count while a staged-once
/// copy stays flat; and the per-bucket LDS records (5728/6288) plus the
/// incumbent's 26560 reconstruct EXACTLY from the staging shapes, so
/// the uniform-Q stage's 8192 B is integer-visible in the delta.
fn arm_r1a_footprint() -> Result<(), String> {
    // staged-once stays flat: one group's copy == the operand's size,
    // regardless of how many groups consume it.
    let once = R1_MOST_DIMS * 4;
    // per-group staging multiplies by G: the incumbent qs[G][256].
    let per_group = |groups: usize| groups * R1_MOST_DIMS * 4;
    if per_group(8) != 8 * once || per_group(12) != 12 * once {
        return Err(
            "per-group staging must multiply the uniform operand by the group count".into(),
        );
    }
    if per_group(8) == once {
        return Err("the planted flat-staging mutation must not read as multiplication".into());
    }
    // the LANDED shape (pin sparse_lanes.hpp:114-117): ONLY the
    // per-group-varying stage remains — ks[TILE][68] u16 +
    // ps[TILE][ps_stride] f32 + fs/m_sh/l_sh[ps_stride] + koffs[TILE].
    let landed = |ps_stride: usize| {
        R1_TILE * R1_CHUNK_PAD * 2 + R1_TILE * ps_stride * 4 + 3 * ps_stride * 4 + R1_TILE * 8
    };
    // kPsStride = ((G + 3) / 4) * 4 — 8 for the lanes8 bucket, 12 for lanes12.
    let ps_stride = |groups: usize| ((groups + 3) / 4) * 4;
    if landed(ps_stride(8)) != 5728 {
        return Err(format!(
            "lanes8 varying-only footprint must reconstruct the 5728-B record, got {}",
            landed(ps_stride(8))
        )
        .into());
    }
    if landed(ps_stride(12)) != 6288 {
        return Err(format!(
            "lanes12 varying-only footprint must reconstruct the 6288-B record, got {}",
            landed(ps_stride(12))
        )
        .into());
    }
    // the INCUMBENT decomposition (parent :27-32): qs[G][256] (the
    // per-group uniform stage) + kv[TILE][264] u16 (the V stage) +
    // ps[G x TILE] + tree/tops/sums + fs/m/l + keys — 26560 at lanes8.
    let incumbent = |groups: usize| {
        groups * R1_MOST_DIMS * 4 // qs
            + R1_TILE * (R1_MOST_DIMS + 8) * 2 // kv
            + groups * R1_TILE * 4 // ps[kLanesTiles][G][TILE]
            + 3 * groups * 4 // tree/tops/sums
            + 3 * groups * 4 // fs/m/l
            + R1_TILE * 8 // keys
    };
    if incumbent(8) != 26560 {
        return Err(format!(
            "lanes8 incumbent must reconstruct the 26560-B figure, got {}",
            incumbent(8)
        )
        .into());
    }
    if incumbent(12) != 31264 {
        return Err(format!(
            "lanes12 incumbent must reconstruct the 31264-B figure, got {}",
            incumbent(12)
        )
        .into());
    }
    // the delta IS the law: incumbent - landed == the removed uniform
    // Q stage + the removed V stage + the dropped tree arrays - the
    // new K chunk (integer-visible by inspection).
    let delta8 = incumbent(8) - landed(ps_stride(8));
    if delta8
        != per_group(8) + R1_TILE * (R1_MOST_DIMS + 8) * 2 + 3 * 8 * 4 - R1_TILE * R1_CHUNK_PAD * 2
    {
        return Err("the incumbent-to-landed delta must decompose into the removed stages".into());
    }
    // and the uniform operand contributes ZERO to the landed record:
    // no G-multiple of MOST_DIMS*4 can be peeled off the varying-only shape.
    if landed(ps_stride(8)) > per_group(8) {
        return Err(
            "the varying-only footprint must sit below the per-group uniform staging alone".into(),
        );
    }
    Ok(())
}

/// r1b — value parity: the wave-uniform direct-read path (per-head
/// scalar pointers into global, out-of-range heads clamped to head 0)
/// returns the same values the per-group staged path served.
fn arm_r1b_value_parity() -> Result<(), String> {
    // the uniform operand: every head's dims-length slice of Q — the
    // same bytes every group/wave consumes.
    let dims = R1_MOST_DIMS;
    let group_heads = 8usize;
    let q: Vec<f32> = (0..group_heads * dims)
        .map(|i| (i as f32) * 0.25 - 3.0)
        .collect();

    // per-group staged path: EACH group stages the same head slices
    // into its own LDS copy and serves reads from the copy.
    let staged_g0: Vec<f32> = q.clone();
    let staged_g1: Vec<f32> = q.clone(); // a second group's identical stage
    if staged_g0 != staged_g1 {
        return Err("every group's staged copy of a uniform operand must be identical".into());
    }

    // wave-uniform direct path: per-head scalar pointers into global
    // (qp[kQHeads] — the source's own form), out-of-range heads clamp
    // to head 0. Model the lanes8 shape: group 8, waves 4, 2 heads/wave.
    let k_q_heads = 2usize;
    let wave = 3usize; // the last wave: h0 = 6, heads 6..7 in range
    let h0 = wave * k_q_heads;
    let head_ptr = |q_base: usize, a: usize| -> usize {
        let h = h0 + a;
        let h = if h < group_heads { h } else { 0 };
        q_base + h * dims
    };
    for a in 0..k_q_heads {
        let hp = head_ptr(0, a);
        for d in 0..dims {
            let got = q[hp + d]; // the direct global read
            if got != staged_g0[hp + d] {
                return Err(format!(
                    "direct read must equal the staged copy at head {} dim {}",
                    h0 + a,
                    d
                )
                .into());
            }
        }
    }
    // the out-of-range clamp: a wave past the group reads head 0 —
    // still the SAME uniform bytes, never a second stage.
    let oob_ptr = |q_base: usize, a: usize| -> usize {
        let h = 8 + a; // h0 = 8 (past group_heads = 8)
        let h = if h < group_heads { h } else { 0 };
        q_base + h * dims
    };
    for a in 0..k_q_heads {
        let hp = oob_ptr(0, a);
        for d in 0..dims {
            if q[hp + d] != staged_g0[d] {
                return Err(
                    "the clamped out-of-range head must serve head 0's uniform bytes".into(),
                );
            }
        }
    }
    Ok(())
}

/// r1c — the chunked staging contract: chunked staging with
/// alignment-split stores assembles the same bytes as bulk staging,
/// and a misaligned row stride is caught by the alignment-split (the
/// planted mutation).
fn arm_r1c_chunk_alignment() -> Result<(), String> {
    // the specimen's LDS row stride is 136 B (the 68-u16 pad):
    // 8-byte aligned, NOT 16-byte aligned (136 % 16 == 8) — a 16-byte
    // store would misalign at odd rows, so the staging splits each
    // 16-byte vector into two 8-byte stores.
    let stride_bytes = R1_CHUNK_PAD * 2; // 136
    if stride_bytes % 8 != 0 {
        return Err("the pad row stride must stay 8-byte aligned".into());
    }
    if stride_bytes % 16 == 0 {
        return Err(
            "the specimen's 136-B stride is the misalignment that motivates the split".into(),
        );
    }
    // one K row across dims: 256 dims as u16 = 512 B, staged in four
    // 64-dim chunks; each chunk's 16-byte vectors split into uint2
    // halves at sub_c and sub_c + 4.
    let k_row: Vec<u16> = (0..R1_MOST_DIMS).map(|d| (d * 7 + 0x102) as u16).collect();
    // bulk staging bytes (what a whole-row 16-byte-store assembly lands).
    let bulk: Vec<u8> = k_row.iter().flat_map(|w| w.to_le_bytes()).collect();
    // chunked + split: four chunks of 64, each chunk's 8-u16 groups
    // split into two 4-u16 halves.
    let mut lds = vec![0u16; R1_MOST_DIMS];
    let mut chunk_starts = Vec::new();
    for (c, chunk) in k_row.chunks(R1_CHUNK).enumerate() {
        chunk_starts.push(c * R1_CHUNK);
        for (g, group8) in chunk.chunks(8).enumerate() {
            let sub_c = g * 8;
            lds[c * R1_CHUNK + sub_c..c * R1_CHUNK + sub_c + 4].copy_from_slice(&group8[..4]);
            lds[c * R1_CHUNK + sub_c + 4..c * R1_CHUNK + sub_c + 8].copy_from_slice(&group8[4..]);
        }
    }
    if chunk_starts != vec![0, R1_CHUNK, 2 * R1_CHUNK, 3 * R1_CHUNK] {
        return Err("the dims-axis chunk starts must be the 64-dim grid".into());
    }
    let split: Vec<u8> = lds.iter().flat_map(|w| w.to_le_bytes()).collect();
    if split != bulk {
        return Err("the chunked alignment-split stores must assemble the bulk bytes".into());
    }
    // the planted mutation: a 132-B stride is NOT 8-byte aligned — the
    // alignment gate (stride % 8 == 0) must catch it, since even the
    // uint2 split's 8-byte stores would misalign.
    let planted: usize = 132; // 132 % 8 == 4
    if planted % 8 == 0 {
        return Err("the planted misaligned stride must fail the % 8 gate".into());
    }
    // and the split itself requires 8-byte alignment: assert the guard
    // that would refuse the planted stride before any store issues.
    let alignment_ok = |stride: usize| stride % 8 == 0;
    if alignment_ok(planted) || !alignment_ok(stride_bytes) {
        return Err("the alignment guard must pass 136 B and refuse 132 B".into());
    }
    Ok(())
}

/// r1d — the admission guard: an unaligned pointer set refuses the
/// staged-lane route (the byte-identical fallback serves it), an
/// aligned one admits; one bad pointer poisons the OR form.
fn arm_r1d_admission() -> Result<(), String> {
    struct Launch {
        q: usize,
        k: usize,
        v: usize,
        parts_o: usize,
        dims: usize,
        cache_kind: u32,
        kernel_auto: bool,
    }
    impl Launch {
        // the source's own predicate (flashnext.zig:564):
        // ((ad(q) | ad(k) | ad(v) | ad(parts_o)) & 15) == 0 — ONE
        // unaligned pointer poisons the OR.
        fn aligned16(&self) -> bool {
            (self.q | self.k | self.v | self.parts_o) & 15 == 0
        }
        fn admits(&self) -> bool {
            self.kernel_auto
                && (self.cache_kind == 1 || self.cache_kind == 2)
                && self.dims > 0
                && self.dims % 8 == 0
                && self.aligned16()
        }
    }
    let ok = Launch {
        q: 0x1000,
        k: 0x2000,
        v: 0x3000,
        parts_o: 0x4000,
        dims: 128,
        cache_kind: 1,
        kernel_auto: true,
    };
    if !ok.admits() {
        return Err("an aligned pointer set must admit the staged-lane route".into());
    }
    // 8-byte-but-not-16-byte aligned: the OR gate poisons.
    let nearly = Launch {
        q: 0x1000,
        k: 0x2000,
        v: 0x3008,
        parts_o: 0x4000,
        dims: 128,
        cache_kind: 1,
        kernel_auto: true,
    };
    if nearly.aligned16() || nearly.admits() {
        return Err("an 8-byte-aligned (not 16-byte) pointer must poison the OR gate".into());
    }
    // each of the four pointers unaligned alone refuses.
    for (name, ptr) in [
        ("q", 0x1004usize),
        ("k", 0x2004),
        ("v", 0x3004),
        ("parts_o", 0x4004),
    ] {
        let bad = Launch {
            q: if name == "q" { ptr } else { 0x1000 },
            k: if name == "k" { ptr } else { 0x2000 },
            v: if name == "v" { ptr } else { 0x3000 },
            parts_o: if name == "parts_o" { ptr } else { 0x4000 },
            dims: 128,
            cache_kind: 1,
            kernel_auto: true,
        };
        if bad.admits() {
            return Err(format!(
                "a misaligned {} pointer must refuse the staged-lane route",
                name
            )
            .into());
        }
    }
    // dims % 8 and the kind/auto conjuncts refuse too.
    let mutations: Vec<(&str, Box<dyn Fn(&mut Launch)>)> = vec![
        ("dims%8", Box::new(|l: &mut Launch| l.dims = 125)),
        ("dims=0", Box::new(|l: &mut Launch| l.dims = 0)),
        ("kind", Box::new(|l: &mut Launch| l.cache_kind = 3)),
        ("auto", Box::new(|l: &mut Launch| l.kernel_auto = false)),
    ];
    for (name, mk) in &mutations {
        let mut bad = Launch {
            q: 0x1000,
            k: 0x2000,
            v: 0x3000,
            parts_o: 0x4000,
            dims: 128,
            cache_kind: 1,
            kernel_auto: true,
        };
        mk(&mut bad);
        if bad.admits() {
            return Err(format!("the {} conjunct must refuse the staged-lane route", name).into());
        }
    }
    // both kind arms admit.
    for kind in [1u32, 2] {
        let good = Launch {
            q: 0x1000,
            k: 0x2000,
            v: 0x3000,
            parts_o: 0x4000,
            dims: 128,
            cache_kind: kind,
            kernel_auto: true,
        };
        if !good.admits() {
            return Err(format!("cache_kind {} must admit", kind).into());
        }
    }
    Ok(())
}

fn main() {
    let mut fails: Vec<&'static str> = Vec::new();
    check(&mut fails, "r1a_footprint", arm_r1a_footprint());
    check(&mut fails, "r1b_value_parity", arm_r1b_value_parity());
    check(&mut fails, "r1c_chunk_alignment", arm_r1c_chunk_alignment());
    check(&mut fails, "r1d_admission", arm_r1d_admission());
    if fails.is_empty() {
        println!("ALL 4 ARMS PASS");
    } else {
        eprintln!("{} arm(s) FAILED", fails.len());
        std::process::exit(1);
    }
}
