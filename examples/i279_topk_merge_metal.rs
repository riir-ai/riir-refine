//! Issue 279 (the B499 Metal-cell tracked unblock) — the R3 top-k merge Metal cell.
//!
//! The two merge arms of `topk-merge-bitonic-replaces-quadratic-ranking`
//! (entries_gpu_192) hosted over u32 arrays on this box's Metal (wgpu):
//!
//! - QUADRATIC (the replaced body): the sorted top-k emit ranks its k collected
//!   winners with the nested O(k²) winners-ahead counting loop — for each winner,
//!   count the strictly greater packed keys, place at that rank.
//! - BITONIC (the challenger): a bitonic sort over the ALREADY-PACKED total-order
//!   key — score in the high half, INVERTED slot (`HALF_MASK - slot`) in the low
//!   half — zero-padded to the power-of-two threadgroup width, descending, so the
//!   sorted position IS the winners-ahead count; equal scores sort by ascending
//!   slot (column order); zero padding ends up last.
//!
//! One workgroup per merge instance; a dispatch carries `--batch B` instances
//! (default 8 — upstream's disclosed batch). The threadgroup width is a
//! compile-time shader const, and the cell sweeps TG ∈ {64, 128, 256} beside
//! the k sweep — the rule's regime admits any power-of-two TG with k <= TG,
//! and the fixed-128 ladder over-prices the bitonic at small k. Timing = wgpu
//! pass timestamp deltas (the same instrument class as tensorfold's
//! `gpuSeconds`), interleaved A/B per iteration with the pass order
//! alternating, median over the iterations, `--rounds` independent rounds
//! (default 3).
//!
//! Exactness: both arms' outputs are pinned BIT-IDENTICAL against the host CPU
//! twins (sorted descending; the fixture's winners-ahead emit) and against each
//! other, at both a full-range score corpus and a tie-heavy corpus (the
//! column-order tie contract).
//!
//! Regime guards (the rule's static asserts, enforced before any dispatch):
//! threadgroup width a power of two; k <= threadgroup width.
//!
//! Run:
//! `cargo run --release --features metal_cell_i279 --example i279_topk_merge_metal`
//! Quote `../riir-reflex/scripts/bench_preflight.sh`'s PROVENANCE line beside any
//! number (the issue's quoted-number law). The record of record is `.issues/279`.

use std::num::NonZeroU64;

use wgpu::util::DeviceExt;

const DEFAULT_TG: u32 = 128; // the rule fixture's threadgroup width
const DEFAULT_BATCH: u32 = 8; // upstream's disclosed batch
const DEFAULT_ITERS: u32 = 64; // timestamped iterations per round
const DEFAULT_ROUNDS: u32 = 3; // independent rounds; medians reported per round

// The WGSL is templated on the threadgroup width (a compile-time const in
// the shader: workgroup_size, the shared buffer and the sort's ladder all
// key on it). The rule's regime allows any power-of-two TG with k <= TG,
// and uzu sizes TG to k — a fixed 128-wide ladder over-prices the bitonic
// arm at small k, so the cell sweeps TG ∈ {64, 128, 256} beside the k
// sweep to price the sizing axis honestly.
fn wgsl_for(tg: u32) -> String {
    WGSL_TEMPLATE.replace("{TG}", &format!("{tg}u"))
}

const WGSL_TEMPLATE: &str = r"
struct Params {
    k: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}

@group(0) @binding(0) var<storage, read> keys_in: array<u32>;
@group(0) @binding(1) var<storage, read_write> ranked_out: array<u32>;
@group(0) @binding(2) var<uniform> params: Params;

const TG: u32 = {TG};

// ── Quadratic arm: the O(k^2) winners-ahead counting loop ─────────────
// Lane i < k counts the strictly greater packed keys and places its key
// at that rank. The packed keys are distinct (slot in the low half), so
// the ahead counts are a permutation of 0..k-1 — no atomics.
@compute @workgroup_size(TG)
fn merge_quadratic(@builtin(workgroup_id) wgid: vec3<u32>,
                   @builtin(local_invocation_index) lane: u32) {
    if (lane >= params.k) {
        return;
    }
    let base = wgid.y * params.k;
    let ki = keys_in[base + lane];
    var ahead = 0u;
    for (var j = 0u; j < params.k; j = j + 1u) {
        ahead = ahead + select(0u, 1u, keys_in[base + j] > ki);
    }
    ranked_out[base + ahead] = ki;
}

// ── Bitonic arm: descending sort over the packed total-order key ─────
// One uint per lane, descending in lane id; exact for distinct values,
// zero padding ends up last. Equal scores sort by ascending slot (the
// inverted-slot low half), so the sorted position IS the winners-ahead
// count and lanes < k emit by decoding.
var<workgroup> buf: array<u32, TG>;

@compute @workgroup_size(TG)
fn merge_bitonic(@builtin(workgroup_id) wgid: vec3<u32>,
                 @builtin(local_invocation_index) lane: u32) {
    let base = wgid.y * params.k;
    buf[lane] = select(0u, keys_in[base + lane], lane < params.k);
    workgroupBarrier();
    var width = 2u;
    loop {
        if (width > TG) { break; }
        var j = width / 2u;
        loop {
            if (j == 0u) { break; }
            let partner = lane ^ j;
            if (partner > lane) {
                let descending = (lane & width) == 0u;
                let a = buf[lane];
                let b = buf[partner];
                let swap = select(a > b, a < b, descending);
                if (swap) {
                    buf[lane] = b;
                    buf[partner] = a;
                }
            }
            workgroupBarrier();
            j = j / 2u;
        }
        width = width * 2u;
    }
    if (lane < params.k) {
        ranked_out[base + lane] = buf[lane];
    }
}
";

// SplitMix64 — the fleet's stateless keyed draw; the corpus regenerates
// identically on every run (seed carries the config so configs differ).
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

const HALF_BITS: u32 = 16;
const HALF_MASK: u32 = 0xFFFF;

fn pack(score: u16, slot: u16) -> u32 {
    (u32::from(score) << HALF_BITS) | (HALF_MASK - u32::from(slot))
}

fn unpack_slot(key: u32) -> u16 {
    (HALF_MASK - (key & HALF_MASK)) as u16
}

// The CPU twin both GPU arms must match bit-identically, PER INSTANCE:
// the packed keys are distinct within one merge (slot in the low half),
// so the descending sort position IS the winners-ahead rank.
fn expected_ranked(instances: &[Vec<u32>]) -> Vec<u32> {
    let mut out = Vec::new();
    for inst in instances {
        let mut sorted = inst.clone();
        sorted.sort_by(|a, b| b.cmp(a)); // descending — the winners-ahead order
        out.extend_from_slice(&sorted);
    }
    out
}

// The fixture's winners-ahead CPU twin — the direct oracle for the
// quadratic arm's mechanism (rank = count of strictly greater keys),
// per instance.
fn winners_ahead_emit(instances: &[Vec<u32>]) -> Vec<u32> {
    let mut out = Vec::new();
    for keys in instances {
        let mut ranked = vec![0u32; keys.len()];
        for &ki in keys {
            let ahead = keys.iter().filter(|&&kj| kj > ki).count();
            ranked[ahead] = ki;
        }
        out.extend_from_slice(&ranked);
    }
    out
}

fn u32_bytes(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}

struct CtxError(String);

impl std::fmt::Display for CtxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut batch = DEFAULT_BATCH;
    let mut iters = DEFAULT_ITERS;
    let mut rounds = DEFAULT_ROUNDS;
    let mut i = 0usize;
    while i < argv.len() {
        let (name, value) = (argv[i].as_str(), argv.get(i + 1));
        match (name, value) {
            ("--batch", Some(v)) => batch = v.parse().expect("--batch <u32>"),
            ("--iters", Some(v)) => iters = v.parse().expect("--iters <u32>"),
            ("--rounds", Some(v)) => rounds = v.parse().expect("--rounds <u32>"),
            _ => {
                eprintln!(
                    "unknown/incomplete arg {name:?} (usage: [--batch B] [--iters N] [--rounds R])"
                );
                std::process::exit(2);
            }
        }
        i += 2;
    }
    if iters == 0 || rounds == 0 || batch == 0 {
        eprintln!("--iters/--rounds/--batch must be >= 1");
        std::process::exit(2);
    }

    // Regime guards are per-config now (k <= tg, tg a power of two) —
    // checked in the cell loop below; the default posture keeps the
    // compile-time assert.
    const _: () = assert!(
        DEFAULT_TG.is_power_of_two(),
        "threadgroup width must be a power of two"
    );

    let ctx = match block_on(gpu_context()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("i279: {e}");
            std::process::exit(2);
        }
    };
    println!(
        "i279 top-k merge Metal cell — adapter: {} ({:?}), timestamp period {:.3} ns/tick, batch {batch}, iters {iters}, rounds {rounds}",
        ctx.adapter_name, ctx.adapter_backend, ctx.timestamp_period_ns
    );
    println!(
        "DISCLOSE: numbers are per-pass GPU timestamp deltas (interleaved A/B, alternating pass order); quote bench_preflight PROVENANCE beside them."
    );

    let cfgs = [
        Cfg {
            tg: 128,
            k: 64,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: 128,
            k: 64,
            batch,
            tie_heavy: true,
        },
        Cfg {
            tg: 128,
            k: 32,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: 128,
            k: 16,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: 64,
            k: 64,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: 64,
            k: 64,
            batch,
            tie_heavy: true,
        },
        Cfg {
            tg: 64,
            k: 32,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: 64,
            k: 16,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: 256,
            k: 64,
            batch,
            tie_heavy: false,
        },
        Cfg {
            tg: DEFAULT_TG,
            k: 64,
            batch: 1,
            tie_heavy: false,
        },
    ];

    let mut failed = false;
    for cfg in &cfgs {
        if !cfg.tg.is_power_of_two() || cfg.k == 0 || cfg.k > cfg.tg {
            eprintln!(
                "i279: tg={} k={} refuses (the rule's guards: TG a power of two, k <= TG)",
                cfg.tg, cfg.k
            );
            failed = true;
            continue;
        }
        if let Err(e) = cell(&ctx, cfg, iters, rounds) {
            eprintln!(
                "i279: cell tg={} k={} batch={} FAILED: {e}",
                cfg.tg, cfg.k, cfg.batch
            );
            failed = true;
        }
    }
    if failed {
        std::process::exit(1);
    }
    println!("i279: all cells green (outputs bit-identical at every config)");
}

struct Cfg {
    tg: u32,
    k: u32,
    batch: u32,
    tie_heavy: bool,
}

fn scores_label(cfg: &Cfg) -> &'static str {
    if cfg.tie_heavy { "tie-heavy" } else { "full" }
}

fn cell(ctx: &GpuCtx, cfg: &Cfg, iters: u32, rounds: u32) -> Result<(), CtxError> {
    let device = &ctx.device;
    let (tg, k, batch) = (cfg.tg, cfg.k, cfg.batch);
    let n = (k * batch) as usize;
    let (pipeline_quad, pipeline_bit) = ctx.pipelines_for(tg)?;

    // Deterministic corpus. Scores full-range u16, or 4-bit for the
    // tie-heavy posture (exercises the column-order tie contract — the
    // slot half keeps every packed key distinct either way).
    let mut rng = SplitMix64(0x12_79_00_00 ^ u64::from(k) ^ (u64::from(batch) << 16));
    let mut instances: Vec<Vec<u32>> = Vec::with_capacity(batch as usize);
    for _ in 0..batch {
        let mut keys = Vec::with_capacity(k as usize);
        for slot in 0..k {
            let raw = rng.next();
            let score = if cfg.tie_heavy {
                (raw & 0xF) as u16
            } else {
                (raw >> 32) as u16
            };
            keys.push(pack(score, slot as u16));
        }
        instances.push(keys);
    }
    // The twins are PER INSTANCE: the law's distinctness (slot in the low
    // half) holds within one merge instance; across a batch, two requests
    // may legitimately carry equal scores for equal slots, and a flattened
    // corpus would then hold duplicate keys — breaking the winners-ahead
    // permutation and the sorted-rank identity that only per-instance
    // distinctness licenses.
    let mut keys = Vec::with_capacity(n);
    for inst in &instances {
        keys.extend_from_slice(inst);
    }
    let expected = expected_ranked(&instances);
    let cpu_quad = winners_ahead_emit(&instances);
    if cpu_quad != expected {
        return Err(CtxError(
            "host twins disagree (winners-ahead != sorted) — fixture bug".into(),
        ));
    }

    let keys_bytes = u32_bytes(&keys);
    let keys_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("i279 keys"),
        contents: &keys_bytes,
        usage: wgpu::BufferUsages::STORAGE,
    });
    let out_quad = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("i279 out quad"),
        size: (n as u64) * 4,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let out_bit = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("i279 out bitonic"),
        size: (n as u64) * 4,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let params_bytes = u32_bytes(&[k, 0, 0, 0]);
    let params_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("i279 params"),
        contents: &params_bytes,
        usage: wgpu::BufferUsages::UNIFORM,
    });

    let bg_quad = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("i279 bg quad"),
        layout: &ctx.bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: keys_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: out_quad.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: params_buf.as_entire_binding(),
            },
        ],
    });
    let bg_bit = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("i279 bg bitonic"),
        layout: &ctx.bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: keys_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: out_bit.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: params_buf.as_entire_binding(),
            },
        ],
    });

    // Timing infrastructure: 4 timestamps per iteration (a start/end pair
    // per arm), resolved + read once per round.
    let queries = u64::from(iters * 4);
    let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("i279 ts"),
        ty: wgpu::QueryType::Timestamp,
        count: u32::try_from(queries).unwrap_or(u32::MAX),
    });
    let resolve_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("i279 ts resolve"),
        size: queries * 8,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let map_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("i279 ts map"),
        size: queries * 8,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let period = f64::from(ctx.timestamp_period_ns);
    let mut round_medians = Vec::new();
    for round in 0..rounds {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("i279 timing"),
        });
        for it in 0..iters {
            // Alternate the pass order per iteration — interleaved A/B
            // without a fixed-order bias. One workgroup ROW per instance
            // (dispatch (1, batch, 1): workgroup_id.y = instance).
            let (first, second, bg_first, bg_second) = if it % 2 == 0 {
                (&pipeline_quad, &pipeline_bit, &bg_quad, &bg_bit)
            } else {
                (&pipeline_bit, &pipeline_quad, &bg_bit, &bg_quad)
            };
            let q = it * 4;
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("i279 arm A"),
                    timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                        query_set: &query_set,
                        beginning_of_pass_write_index: Some(q),
                        end_of_pass_write_index: Some(q + 1),
                    }),
                });
                pass.set_pipeline(first);
                pass.set_bind_group(0, bg_first, &[]);
                pass.dispatch_workgroups(1, batch, 1);
            }
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("i279 arm B"),
                    timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                        query_set: &query_set,
                        beginning_of_pass_write_index: Some(q + 2),
                        end_of_pass_write_index: Some(q + 3),
                    }),
                });
                pass.set_pipeline(second);
                pass.set_bind_group(0, bg_second, &[]);
                pass.dispatch_workgroups(1, batch, 1);
            }
        }
        encoder.resolve_query_set(&query_set, 0..iters * 4, &resolve_buf, 0);
        encoder.copy_buffer_to_buffer(&resolve_buf, 0, &map_buf, 0, queries * 8);
        ctx.queue.submit([encoder.finish()]);
        let ticks_u8 = map_wait(device, &map_buf, queries * 8)?;
        let mut ticks = Vec::with_capacity((iters * 4) as usize);
        for chunk in ticks_u8.as_chunks::<8>().0 {
            ticks.push(u64::from_le_bytes(*chunk));
        }
        map_buf.unmap();

        // Per-arm µs per iteration: timestamp delta × period. Iteration 0
        // is warmup (shader first-touch); the median reads the rest.
        let mut quad_us = Vec::with_capacity((iters - 1) as usize);
        let mut bit_us = Vec::with_capacity((iters - 1) as usize);
        for it in 1..iters {
            let q = (it as usize) * 4;
            let us = |start: u64, end: u64| (end.saturating_sub(start)) as f64 * period / 1000.0;
            let (first_quad, a, b) = if it % 2 == 0 {
                (true, (ticks[q], ticks[q + 1]), (ticks[q + 2], ticks[q + 3]))
            } else {
                (
                    false,
                    (ticks[q + 2], ticks[q + 3]),
                    (ticks[q], ticks[q + 1]),
                )
            };
            if first_quad {
                quad_us.push(us(a.0, a.1));
                bit_us.push(us(b.0, b.1));
            } else {
                quad_us.push(us(b.0, b.1));
                bit_us.push(us(a.0, a.1));
            }
        }
        quad_us.sort_by(f64::total_cmp);
        bit_us.sort_by(f64::total_cmp);
        let (mq, mb) = (quad_us[quad_us.len() / 2], bit_us[bit_us.len() / 2]);
        round_medians.push((mq, mb));
        println!(
            "tg={tg} k={k} batch={batch} scores={} round={round} quad_us={mq:.2} bitonic_us={mb:.2} ratio_quad_over_bitonic={:.2}",
            scores_label(cfg),
            mq / mb
        );
    }

    // Exactness: run each arm once more, download both outputs, pin them
    // bit-identical against the CPU twins and each other.
    {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("i279 exactness"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("i279 exact quad"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&pipeline_quad);
            pass.set_bind_group(0, &bg_quad, &[]);
            pass.dispatch_workgroups(1, batch, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("i279 exact bitonic"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&pipeline_bit);
            pass.set_bind_group(0, &bg_bit, &[]);
            pass.dispatch_workgroups(1, batch, 1);
        }
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("i279 staging"),
            size: (n as u64) * 8,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(&out_quad, 0, &staging, 0, (n as u64) * 4);
        encoder.copy_buffer_to_buffer(&out_bit, 0, &staging, (n as u64) * 4, (n as u64) * 4);
        ctx.queue.submit([encoder.finish()]);
        let bytes = map_wait(device, &staging, (n as u64) * 8)?;
        let to_u32s = |slice: &[u8]| -> Vec<u32> {
            slice
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| u32::from_le_bytes(*c))
                .collect()
        };
        let quad_out = to_u32s(&bytes[..n * 4]);
        let bit_out = to_u32s(&bytes[n * 4..n * 8]);
        staging.unmap();
        if quad_out != expected {
            let i = quad_out
                .iter()
                .zip(&expected)
                .position(|(a, b)| a != b)
                .unwrap_or(0);
            return Err(CtxError(format!(
                "quadratic arm diverges at index {i}: gpu={} cpu={} (slot gpu={} cpu={})",
                quad_out[i],
                expected[i],
                unpack_slot(quad_out[i]),
                unpack_slot(expected[i])
            )));
        }
        if bit_out != expected {
            let i = bit_out
                .iter()
                .zip(&expected)
                .position(|(a, b)| a != b)
                .unwrap_or(0);
            return Err(CtxError(format!(
                "bitonic arm diverges at index {i}: gpu={} cpu={} (slot gpu={} cpu={})",
                bit_out[i],
                expected[i],
                unpack_slot(bit_out[i]),
                unpack_slot(expected[i])
            )));
        }
    }

    let medians: Vec<String> = round_medians
        .iter()
        .map(|(q, b)| format!("({q:.2}, {b:.2})"))
        .collect();
    println!(
        "tg={tg} k={k} batch={batch} scores={} → rounds quad/bitonic µs: {} — outputs_equal=true",
        scores_label(cfg),
        medians.join(" ")
    );
    Ok(())
}

// Blocking buffer download for already-submitted work: map, poll-wait,
// copy the mapped bytes out. The CALLER unmaps (some callers read the
// same buffer across rounds).
fn map_wait(device: &wgpu::Device, buffer: &wgpu::Buffer, bytes: u64) -> Result<Vec<u8>, CtxError> {
    let slice = buffer.slice(..bytes);
    slice.map_async(wgpu::MapMode::Read, |_| ());
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .map_err(|e| CtxError(format!("poll: {e}")))?;
    let view = slice
        .get_mapped_range()
        .map_err(|e| CtxError(format!("map: {e}")))?;
    Ok(view.to_vec())
}

struct GpuCtx {
    device: wgpu::Device,
    queue: wgpu::Queue,
    bgl: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    timestamp_period_ns: f32,
    adapter_name: String,
    adapter_backend: wgpu::Backend,
}

impl GpuCtx {
    // One shader module + pipeline pair per threadgroup width (the WGSL
    // keys its workgroup_size, shared buffer and sort ladder on the
    // compile-time TG const). Modules are tiny; per-tg compilation is a
    // one-time cost per config.
    fn pipelines_for(
        &self,
        tg: u32,
    ) -> Result<(wgpu::ComputePipeline, wgpu::ComputePipeline), CtxError> {
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("i279 merge wgsl"),
                source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Owned(wgsl_for(tg))),
            });
        let quad = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("i279 quad"),
                layout: Some(&self.layout),
                module: &module,
                entry_point: Some("merge_quadratic"),
                compilation_options: Default::default(),
                cache: None,
            });
        let bit = self
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("i279 bitonic"),
                layout: Some(&self.layout),
                module: &module,
                entry_point: Some("merge_bitonic"),
                compilation_options: Default::default(),
                cache: None,
            });
        Ok((quad, bit))
    }
}

async fn gpu_context() -> Result<GpuCtx, CtxError> {
    // Metal-scoped: the instance requests ONLY the Metal backend, so a
    // non-Mac box refuses with no adapter (the issue's cell is a Metal
    // cell — never a fallback posture).
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        })
        .await
        .map_err(|_| {
            CtxError(
                "no Metal adapter on this box — the i279 cell is a Metal cell, refusing".into(),
            )
        })?;
    let info = adapter.get_info();
    if !adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
        return Err(CtxError(
            "adapter lacks TIMESTAMP_QUERY — refusing (no quiet zero)".into(),
        ));
    }
    let limits = adapter.limits();
    // The experimental_features gate is wgpu-30's device-request contract
    // (the riir-infer-gpu Issue-828 posture — the request refuses without
    // it); no experimental feature is used by this harness.
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("i279 merge cell"),
            required_features: wgpu::Features::TIMESTAMP_QUERY,
            required_limits: limits,
            experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
            ..Default::default()
        })
        .await
        .map_err(|e| CtxError(format!("device: {e}")))?;
    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("i279 bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(4),
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(4),
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: NonZeroU64::new(16),
                },
                count: None,
            },
        ],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("i279 pl"),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    Ok(GpuCtx {
        timestamp_period_ns: queue.get_timestamp_period(),
        adapter_name: info.name,
        adapter_backend: info.backend,
        device,
        queue,
        bgl,
        layout,
    })
}

// A std-only block_on: a no-op waker + yield loop. The wgpu adapter and
// device futures here resolve under the instance's own native machinery;
// no async runtime is pulled into the example.
fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::pin::pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    fn noop(_: *const ()) {}
    fn noop_clone(ptr: *const ()) -> RawWaker {
        RawWaker::new(ptr, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(noop_clone, noop, noop, noop);

    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut fut = pin!(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(out) => return out,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}
