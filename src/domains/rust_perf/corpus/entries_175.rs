//! Batch 503 slice 2 — the `SmartImposter` impostor-family `rust_perf` half
//! (`entries_175`; Plan 481 / Research 509 — slice 2, the desktop CPU-half
//! re-reads at the pin; slice 1 landed the `shader_perf` half 2026-12-13).
//! Source: SamG-Coder/SmartImposter @
//! `a38419b6dbb6d33f1b720b510da7269cee072b4b` (MIT, `.raw/SmartImposter`
//! HEAD == pin EXACT, T0 re-verified THIS pass) + the WebGPU repo's
//! assets-study REPORT (SamG-Coder/SmartImposter-WebGPU @
//! `a7097fd7947a1d15a3873a9575be92decb92c033`, MIT, HEAD == pin EXACT) for
//! RP3. TWO rules, all B− suggestion-only NotBenchable-by-domain (the win
//! metrics are a per-frame CPU profile line and a browser-download byte
//! axis — no CPU validator host prices either; the dial9/Batch-136
//! annotation class), both fully annotated. RP2's outcome is the
//! count-neutral FACE on `entries_98` (cache-restore-adopt-or-drop-whole-
//! entry), landed THERE, never a rule here. Fixture:
//! `fixtures/b503s2_perf_fixtures.rs` (compiled AND executed standalone,
//! debug AND -O, BEFORE entry).

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![
        // ── RP1 — the LOD-state hysteresis rebuild-on-change ────────────
        PerfRule {
            rule_id: "lod-state-hysteresis-rebuild-on-change".to_string(),
            name: "a derived instance list rebuilt only when a per-object state machine CHANGED — and the state machine carries ASYMMETRIC hysteresis bands so a boundary object cannot flip states every frame and make the change flag thrash".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// buggy_code: the derived instance list is rebuilt (and its GPU
// buffers re-uploaded, the TLAS re-recorded) EVERY FRAME — or, the
// subtler defect: the rebuild is keyed on state changes but the state
// machine has NO hysteresis, so an object sitting at the band edge
// flips every frame and the rebuild runs every frame anyway.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lod {
    Mesh,
    Both,
    Impostor,
}

pub struct NaiveLod {
    pub states: Vec<Lod>,
    /// ops charged per rebuild+upload (the counter the test reads)
    pub rebuilds: u32,
}

impl NaiveLod {
    pub fn new(n: usize) -> Self {
        Self { states: vec![Lod::Impostor; n], rebuilds: 0 }
    }

    /// THE DEFECT (form 1): rebuild unconditionally every frame.
    pub fn update_naive(&mut self, _dists: &[f32], _a: f32, _b: f32) {
        self.rebuilds += 1; // every frame pays the full rebuild + upload
    }

    /// THE DEFECT (form 2): change-keyed, but the bands carry no
    /// hysteresis — the enter and leave thresholds are the SAME edge,
    /// so a distance hovering at the edge flips every frame.
    pub fn update_change_keyed_no_hysteresis(&mut self, dists: &[f32], a: f32, b: f32) {
        let mut changed = false;
        for (i, &d) in dists.iter().enumerate() {
            let next = if d < a { Lod::Mesh } else { Lod::Impostor };
            if next != self.states[i] {
                self.states[i] = next;
                changed = true;
            }
        }
        if changed {
            self.rebuilds += 1;
        }
    }
}"#.to_string(),
            fixed_code: r#"// fixed_code: per-object state machine (Mesh/Both/Impostor) with
// ASYMMETRIC hysteresis — enter "Both" at one margin (h1) and LEAVE it
// at a wider one (h2) — and the instance-list rebuild + buffer upload
// gated on the accumulated `changed` flag, so a settled scene costs
// zero rebuilds and a boundary-hovering object costs ONE transition,
// not one per frame.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lod {
    Mesh,
    Both,
    Impostor,
}

pub struct HysteresisLod {
    pub states: Vec<Lod>,
    pub rebuilds: u32,
}

impl HysteresisLod {
    pub fn new(n: usize) -> Self {
        Self { states: vec![Lod::Impostor; n], rebuilds: 0 }
    }

    /// The state step, with the source's asymmetric margins:
    /// enter Both at one half-lod-scale margin, leave it at two.
    fn step(cur: Lod, d: f32, a: f32, b: f32, h1: f32, h2: f32) -> Lod {
        match cur {
            Lod::Mesh if d > a - h1 => Lod::Both,
            Lod::Impostor if d < b + h1 => Lod::Both,
            Lod::Both if d < a - h2 => Lod::Mesh,
            Lod::Both if d > b + h2 => Lod::Impostor,
            s => s,
        }
    }

    pub fn update(&mut self, dists: &[f32], a: f32, b: f32, h1: f32, h2: f32) {
        // `changed` accumulates across the whole scan — the rebuild
        // fires ONCE per frame that actually changed a state, never
        // per object, never per frame.
        let mut changed = false;
        for (i, &d) in dists.iter().enumerate() {
            let next = Self::step(self.states[i], d, a, b, h1, h2);
            if next != self.states[i] {
                self.states[i] = next;
                changed = true;
            }
        }
        if changed {
            self.rebuilds += 1; // the list rebuild + upload + TLAS record
        }
    }
}"#.to_string(),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(lod_state_hysteresis_rebuild_on_change_bench_spec()),
            context_notes: Some("GRADE B−, BENCHABLE on the COUNT axis (the plan T3 exception — the re-adjudicated validator cell LANDED 2026-12-15, verdict in the spec fn doc + the plan row); the underlying win is a per-frame CPU profile economy (a per-frame CPU profile economy; the fixture models the state machine + rebuild counter CPU-side and prices the SHAPE — the counter arms, never a latency bar). SOURCE: SamG-Coder/SmartImposter @ pin a38419b6dbb6d33f1b720b510da7269cee072b4b (MIT; `.raw/SmartImposter` HEAD == pin EXACT, T0 re-verified 2026-12-15, quotes byte-verified). THE LAW (src/renderer.rs, verbatim at the pin): the hysteresis margins (:3066-3067) — 'The shader fade is exactly 1 below a and exactly 0 above b, so \"mesh only\" / \"impostor only\" are safe there; the hysteresis just keeps \"both\" a little longer.' The band step (:3068-3076): `let (a, b) = if lod <= 0.0 { (-1.0, -1.0) } else { ((lod - band * 0.5) * ls, (lod + band * 0.5) * ls) }; let (h1, h2) = (0.5 * ls, 2.0 * ls);` then the four-arm match `Lod::Mesh if d > a - h1 => Lod::Both, Lod::Impostor if d < b + h1 => Lod::Both, Lod::Both if d < a - h2 => Lod::Mesh, Lod::Both if d > b + h2 => Lod::Impostor, s => s` — ENTER Both at the half-scale margin, LEAVE it only past the double margin. THE CHANGE KEY (:3037): `let mut changed = self.first_update || std::mem::take(&mut self.force_rebuild);` — the flag ACCUMULATES across the frame's scans (state transitions :3087-3094 `if next != cur { self.lod_state[i] = next; changed = true; ... }`, the per-cell residency band :3103-3104 `let on = d < c.cull + if c.on { 24.0 } else { 8.0 }; changed |= on != c.on;` — an ASYMMETRIC on/off band, 24 m to turn a cell on but 8 m to turn it off, with the retire at +150 m :3108 and the cell comment :3098-3099 'A complete BLAS is kept a while longer for a camera that turns back'), and the rebuild+upload gates on it (:3118 `if changed {` — the instance list, inst_data, and the TLAS record). THE COUNTER IS THE SOURCE'S OWN PROFILE: the stats line (:626) prints 'cpu: lod {:.2} (states {:.2}, list {:.2}, upload {:.2}, {} rebuilds)' — rebuilds is a first-class profile metric, the win metric IS the count. THE HYSTERESIS IS WHAT MAKES CHANGE-KEYING EFFECTIVE: without it an object at the band edge flips Mesh/Both every frame and `changed` fires every frame — the rebuild-every-frame defect wearing a change-key's clothes; with the asymmetric margins a hovering object costs ONE transition and settles. THE CELL RESIDENCY half carries the same shape at coarser grain (near_cells on/off + retire), so the law applies at BOTH granularities — per-object states and per-cell residency — under ONE accumulated flag. DEDUP (T2 re-verified at claim HEAD, corpus moved through B529; the plan's pre-registered adjudications executed + the hysteresis vocabulary swept): entries_02 own state-machine footprint owns the FOOTPRINT axis (how many states/copies the machine holds — different axis, this owns the REBUILD TRIGGER; the pre-registered different-axis verdict holds); entries_06 bounded-batch-buffer-pool + entries_109 merge-returning-batch-sorted-into-aged-queue own pool-recycle and queue-merge maintenance (compose, not owners); kernel gpu_157 refit-slack-loose-tree-vs-rebuild is the nearest hysteresis owner (BVH refit-vs-rebuild priced in MEASURED ray cost with a slack + loose-side-tree + fold counters — a measured-cost STRUCTURE-maintenance axis; THIS keys a derived LIST's rebuild on DISCRETE state transitions widened by ASYMMETRIC DISTANCE bands — compose, never merge: gpu_157 answers 'refit or rebuild the structure', this answers 'did anything change at all'); kernel gpu_182 schmitt-hysteresis-around-online-breakeven owns the serving-control breakeven band (compose — the same schmitt shape around a different threshold); kernel gpu_206-D residency-set-dirty-flag-batched-commit owns the device-residency commit pacing (compose — the dirty-flag half, device-side); grep 'hysteresis|rebuild-on-change|dirty flag.*rebuild' over rust_perf = zero owners on the derived-list axis. REGIME: per-frame derived views over thousands-to-millions of individually-stateful objects (LOD state machines, residency sets, visibility buckets, sort keys) where the view has a rebuild+upload cost and object distances hover near band edges. ANTI-REGIME: the view is genuinely per-frame (its inputs all change every frame — key on the inputs directly); states without band edges to hover on (a pure toggle changes the economics — asymmetric bands still help, but the win shrinks); rebuild cost comparable to the scan itself (the flag costs more than it saves). THE CELL VERDICT (the Batch-65 measured-winner class): **ParetoDominant 3/0/0** (amo 2026-12-15, the rust_perf_bench demo posture — fixed faster at every size, allocs 1025→2, bytes 1.0 MiB→1.25 KiB at max, G-det stable ×3; the G5 promotion bar PASSES on the count axis). VALIDATOR FIT (the plan's re-adjudication, EXECUTED at this slice — the T3 exception): the rebuild count is priced by a PHYSICAL cell (sizes = frames; run_buggy rebuilds + re-uploads the whole instance list every frame, run_fixed rebuilds only on real state transitions behind the asymmetric bands with a boundary-hovering object in the stream — the time AND alloc axes move with the rebuild count, the modeled work is the actual list build, never a counter proxy); the cell ran 2026-12-15 (amo, the rust_perf_bench demo posture), the verdict recorded in the spec fn doc + the plan row. UPSTREAM: present at pin (P113 — decision content only, never outbound-PR). Fixture: fixtures/b503s2_perf_fixtures.rs f503s2_rp1_* — the settled-scene zero-rebuild arm (N frames, distances constant inside bands → zero rebuilds), the boundary-hover arm WITHOUT hysteresis (F frames at the edge → ~F rebuilds) vs WITH (→ 1-2), the asymmetric-enter arm (approaching enters Both early at h1, retreating leaves late at h2), the cell-residency arm (on at +24, off at +8, retire +150), the falsifier (the no-hysteresis change-key reads ≈ the naive rebuild count at the boundary). Plan 481 / Research 509 / Batch 503 slice 2.".to_string()),
        },
        // ── RP3 — field-split BC blocks over container formats ──────────
        PerfRule {
            rule_id: "field-split-bc-blocks-over-container-formats".to_string(),
            name: "data textures a CUSTOM consumer decodes in-shader ship as raw BC blocks split into per-field planes (endpoints apart from indices, per half block) under a strong generic codec — byte-identical decode, a fraction of container-formats' size, with the depth precision the custom consumer needs kept exactly".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// buggy_code: the block stream ships inside a transcode container
// (KTX2 + Basis ETC1S/UASTC) chosen for hardware decode — the
// transcoder recompresses the blocks into ITS format and the decode
// is lossy: the march's depth/coverage precision (steps the consumer
// reads per texel) degrades below the noise floor, and the size is
// no better than a generic codec over the raw blocks. Or the raw
// blocks ship UNCOMPRESSED and the empty nine tenths ride as bytes.
#![allow(dead_code)]

/// A container-encoded texel: the transcoder's own format. The
/// consumer must decode THIS instead of the block it baked — the
/// depth field arrives rounded to the container's quality.
#[derive(Clone, Copy)]
pub struct ContainerTexel {
    pub depth_steps_lost: u8, // precision the container dropped
}

pub struct ContainerShipment {
    pub bytes: usize,
    pub texels: usize,
}

impl ContainerShipment {
    /// THE DEFECT: size comparable to (or worse than) the generic
    /// codec over raw blocks, AND the consumer's depth field lossy.
    pub fn decode_depth(&self, raw_steps: u8) -> u8 {
        raw_steps.saturating_sub(self.per_texel().depth_steps_lost)
    }
    fn per_texel(&self) -> ContainerTexel {
        ContainerTexel { depth_steps_lost: 4 } // the source's UASTC/ETC1S class
    }
}

pub fn ship_uncompressed(blocks: &[u8]) -> usize {
    blocks.len() // the empty nine tenths ride as bytes
}"#.to_string(),
            fixed_code: r#"// fixed_code: ship the raw BC blocks AS BLOCKS, split into per-field
// planes (per 8-byte half: its endpoint bytes in one plane, its index
// bytes in another), compressed with a strong generic codec — the
// empty nine tenths of every atlas compresses to almost nothing, the
// plane split adds a few more percent, and the consumer's unsplit
// (a few lines) restores blocks BYTE-IDENTICALLY: the depth field the
// custom consumer reads is the field it baked, not a transcode.
#![allow(dead_code)]

/// The plane split: per 16-byte block, its two 8-byte halves'
/// endpoint bytes and index bytes each in a plane of their own
/// (the source's `lossless.rs split` shape).
pub fn split(img_is_colour: bool, data: &[u8]) -> Vec<u8> {
    let n = data.len() / 16;
    let eb = if img_is_colour { 4 } else { 2 }; // second-half endpoint bytes
    let mut a_end = Vec::with_capacity(n * 2);
    let mut a_idx = Vec::with_capacity(n * 6);
    let mut b_end = Vec::with_capacity(n * eb);
    let mut b_idx = Vec::with_capacity(n * (8 - eb));
    for b in data.chunks_exact(16) {
        a_end.extend_from_slice(&b[0..2]);
        a_idx.extend_from_slice(&b[2..8]);
        b_end.extend_from_slice(&b[8..8 + eb]);
        b_idx.extend_from_slice(&b[8 + eb..16]);
    }
    let mut planes = a_end;
    planes.extend_from_slice(&a_idx);
    planes.extend_from_slice(&b_end);
    planes.extend_from_slice(&b_idx);
    planes
}

/// The consumer-side unsplit: exact inverse — blocks come back
/// byte-identical, so the shader reads the field IT BAKED.
pub fn unsplit(img_is_colour: bool, planes: &[u8]) -> Vec<u8> {
    let n = planes.len() / 16;
    let eb = if img_is_colour { 4 } else { 2 };
    let (a_end, rest) = planes.split_at(n * 2);
    let (a_idx, rest) = rest.split_at(n * 6);
    let (b_end, b_idx) = rest.split_at(n * eb);
    let mut out = Vec::with_capacity(n * 16);
    for i in 0..n {
        out.extend_from_slice(&a_end[i * 2..i * 2 + 2]);
        out.extend_from_slice(&a_idx[i * 6..i * 6 + 6]);
        out.extend_from_slice(&b_end[i * eb..i * eb + eb]);
        out.extend_from_slice(&b_idx[i * (8 - eb)..i * (8 - eb) + (8 - eb)]);
    }
    out
}

/// The generic codec stand-in: a run-length pass over the PLANE
/// stream — the empty nine tenths are runs of zeros WITHIN a plane,
/// which is exactly what the split exposes (the model for brotli's
/// own win; the fixture's counter arms price the shape).
pub fn model_codec(planes: &[u8]) -> usize {
    let mut bytes = 0usize;
    let mut i = 0usize;
    while i < planes.len() {
        let b = planes[i];
        let mut run = 1usize;
        while i + run < planes.len() && planes[i + run] == b {
            run += 1;
        }
        bytes += if run > 2 { 2 } else { run }; // run token or literals
        i += run;
    }
    bytes
}

pub fn ship_field_split(img_is_colour: bool, blocks: &[u8]) -> Vec<u8> {
    model_codec(&split(img_is_colour, blocks))
}"#.to_string(),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
            context_notes: Some("GRADE B− suggestion-only, NotBenchable-by-domain (a browser-download byte + decode-fidelity axis; the fixture models the plane split + a run-length codec stand-in CPU-side and prices the SHAPE — byte-identity + the split's gain on empty-heavy streams — never a network byte bar). SOURCE: SamG-Coder/SmartImposter-WebGPU @ pin a7097fd7947a1d15a3873a9575be92decb92c033 (MIT; HEAD == pin EXACT, T0 re-verified 2026-12-15, quotes byte-verified) — assets-study/REPORT.md. THE HEADLINE, verbatim (:13-16): 'Plain HTTP compression of the blocks as they are, picture unchanged, gets the set of 8 plants from 455.6 MB to 77.9 MB (17%) with brotli -11 after splitting the block fields into planes, 81.1 MB without that step, 84.5 MB with zstd -19, 88.4 MB with gzip -9. The blocks that do hold plant hardly compress at all (they are noise to a byte compressor); the gain is the empty space.' THE SPLIT, verbatim (:181-183): '\"Fields split\": every block\\'s endpoint bytes in one plane and its index bytes in another, per half block (`lossless.rs split`, undone exactly by `unsplit`; a few lines of code in the browser). Worth 4%. A larger zstd window is worth nothing, and browsers limit a zstd `Content-Encoding` to 8 MB anyway (the -19 column uses that).' — THE +4% IS THE SOURCE\'S OWN MEASURED NUMBER (brotli -11 over the real atlas set, never re-measured by our fixture — the toy RLE model prices split-vs-raw + the noise boundary only), and the whole lane is nine-tenths empty space (:9-12 'Nine tenths of every atlas is empty. The plant covers 10 to 23% of the texels of its frames.'). THE DECODE SPEEDS ARE THE TRADEOFF, verbatim (:196-197): 'zstd 3.3 GB/s, brotli 0.8 GB/s, putting the fields back 3.7 GB/s. WebAssembly was not timed. A browser does the brotli or zstd part itself when the server sends it as `Content-Encoding`.' — pick by which axis binds: network-bound takes brotli -11 (and a browser serves it free as Content-Encoding), CPU-decode-bound takes zstd. THE CONTAINER VERDICT IS THE ANTI-REGIME ARM (the F2 follow-up, verbatim :601-606): 'No Basis mode keeps the picture. Every row is below the noise floor at L-1 and L0. ETC1S is about half of brotli\\'d BC, but costs 11 to 21 steps of AO, 12 to 17 degrees of normal, 4 to 5 steps of depth and 5 to 13 of coverage.' + 'UASTC is the same size as brotli\\'d BC or larger, and still loses about 4 to 5 steps on the depth. Its slowest quality level changes nothing (4.9 steps), so it is the format, not the effort. KTX2 under brotli is no smaller: its own compression has already taken what there is.' — ETC1S wins size but loses the march\\'s depth/coverage steps; UASTC loses on BOTH axes. THE MECHANISM (assets-study/src/lossless.rs :1-4, the module doc verbatim): 'General-purpose compression of the BC block stream as it is (the picture does not change): gzip, zstd and brotli as a browser gets them over HTTP, on the blocks as stored and on the blocks with their fields split into planes (endpoints apart from indices), which is undone exactly after decompression.' THE BYTE-IDENTITY is the acceptance contract (the unsplit is EXACT — the fixture pins the round trip). THE SCOPE CLAUSE: this is the DATA-TEXTURE lane — textures a CUSTOM consumer decodes in-shader (the impostor march reads depth+coverage per texel and needs the baked precision). Sprint!344\\'s landed albedo lane is NOT reopened (the albedo hardware-decode posture is the anti-regime class below). DEDUP (T2 re-verified at claim HEAD, 3+ vocabularies: brotli/container/field-split/planes/transcode/ktx/basis/BC blocks): entries_151 static-codebook-interleaved-rans4 owns per-page compression-table economics for a custom decoder (compose — both serve custom consumers with generic-codec thinking; THAT eliminates per-page tables, THIS eliminates the container); entries_75 named-outputs-lazy-handles-partial-decode owns lazy partial decode of persisted outputs (different axis — decode economics, not encoding choice); entries_153 prerasterized-disc + subpixel-bin are UI-render cache keys (different family); rust_perf entries_156 hilbert-page-order + exact-capacity-admission-planner own fetch-locality page layout (compose — the download/tile layout half); kernel gpu_04 verbatim-upload-on-format-match owns the DEVICE-side format-match refusal to transcode (the sibling law at the load boundary — compose: never transcode at load when formats match, never container-transcode at ship when the consumer reads fields); grep 'brotli|ktx|basis|field.split|container format' = zero owners on the ship-format axis. REGIME: custom-consumer data textures (march depth+coverage, SDF, collision masks, lookup atlases) shipped over a size-bound channel where a browser/server generic codec is available and the consumer can afford a few lines of unsplit. ANTI-REGIME: albedo-only textures consumed by UNIVERSAL hardware decoders (a container + fixed-function decode wins — no custom consumer to feed, the transcode is the product not the defect); CPU-decode-bound paths (brotli 0.8 GB/s vs zstd 3.3 GB/s — the codec half flips, the split stays); tiny payloads where container metadata is noise; consumers that cannot unsplit (no code path — a container is the only option). UPSTREAM: present at pin (P113 — decision content only, never outbound-PR). Fixture: fixtures/b503s2_perf_fixtures.rs f503s2_rp3_* — the split/unsplit round trip byte-identical (colour AND two-channel widths), the empty-heavy stream compresses far under raw while a noise stream does not (the honest boundary), the container stand-in loses depth steps the split path does not, the falsifier (interleaving the planes back into block order before the codec re-hides the runs — the split IS the load-bearing half). Plan 481 / Research 509 / Batch 503 slice 2.".to_string()),
        },
    ]
}

/// The RP1 validator cell — the rebuild COUNT priced by physical work.
///
/// The model: `n` frames over a 256-object field where ONE object's
/// distance hovers at the leave band edge (dithering across `b` every
/// frame — the no-hysteresis change-key thrash posture) and the rest
/// sit settled inside their bands. `run_buggy` = the naive posture: the
/// whole instance list is rebuilt + re-uploaded EVERY frame (the
/// per-frame rebuild defect). `run_fixed` = the hysteresis form: the
/// list rebuilds only on REAL state transitions — the hover costs ONE
/// entry into Both (asymmetric margins), the settled majority never
/// re-fires, so the fixed arm pays a handful of rebuilds total. The
/// rebuild IS physical work (allocate + fill an N-entry list the
/// `black_box`ed sum reads), so the time and alloc axes move with the
/// rebuild count — the count axis without a counter proxy.
/// CELL VERDICT (amo, 2026-12-15, the `PERF_BENCH_FILTER` demo posture
/// of the `rust_perf_bench` example): `ParetoDominant` 3/0/0 — the fixed arm faster at
/// every size, allocs 1025 → 2 and bytes 1,048,832 → 1,280 at the max
/// size, alloc-determinism stable across 3 repeat runs; G1 + G5 + G-det
/// ALL PASS. The count axis is the win: the buggy arm rebuilds n times,
/// the fixed arm once per real transition.
#[cfg(feature = "rust_perf_bench")]
fn lod_state_hysteresis_rebuild_on_change_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec
{
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![64, 256, 1_024],
        harness: r#"
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lod {
    Mesh,
    Both,
    Impostor,
}

pub struct Input {
    /// per-frame distances: [frame][object]
    frames: Vec<Vec<f32>>,
    pub n_objects: usize,
}

pub fn make_input(n: usize) -> Input {
    // n FRAMES over 256 objects; one object hovers at the leave edge
    // (b = 60.0): its distance dithers 59.9 / 60.1 each frame — the
    // no-hysteresis thrash posture; the rest settle at 50.0 (mid-Both).
    let objects = 256usize;
    let mut frames = Vec::with_capacity(n);
    for f in 0..n {
        let mut ds = vec![50.0f32; objects];
        ds[0] = if f % 2 == 0 { 59.9 } else { 60.1 };
        frames.push(ds);
    }
    Input { frames, n_objects: objects }
}

const A: f32 = 40.0;
const B: f32 = 60.0;
const H1: f32 = 0.5;
const H2: f32 = 2.0;

fn step(cur: Lod, d: f32) -> Lod {
    match cur {
        Lod::Mesh if d > A - H1 => Lod::Both,
        Lod::Impostor if d < B + H1 => Lod::Both,
        Lod::Both if d < A - H2 => Lod::Mesh,
        Lod::Both if d > B + H2 => Lod::Impostor,
        s => s,
    }
}

/// THE REBUILD: physical work — allocate + fill an N-entry list the
/// caller reads (the sum is black_boxed so the build cannot be
/// dead-code-eliminated).
fn rebuild(states: &[Lod]) -> usize {
    let mut list: Vec<u32> = Vec::with_capacity(states.len());
    for (i, s) in states.iter().enumerate() {
        if *s != Lod::Impostor {
            list.push(i as u32);
        }
    }
    let n = list.len();
    std::hint::black_box(n)
}

// BUGGY: the naive posture — rebuild + upload EVERY frame, the
// per-frame rebuild defect (form 1 of the rule).
pub fn run_buggy(input: &Input) {
    let mut states = vec![Lod::Impostor; input.n_objects];
    let mut acc = 0usize;
    for ds in &input.frames {
        for (i, &d) in ds.iter().enumerate() {
            states[i] = step(states[i], d);
        }
        acc = acc.wrapping_add(rebuild(&states));
    }
    std::hint::black_box(acc);
}

// FIXED: the hysteresis form — the accumulated `changed` flag gates
// the rebuild; the hover costs ONE transition (asymmetric margins),
// the settled majority never re-fires.
pub fn run_fixed(input: &Input) {
    let mut states = vec![Lod::Impostor; input.n_objects];
    let mut acc = 0usize;
    for ds in &input.frames {
        let mut changed = false;
        for (i, &d) in ds.iter().enumerate() {
            let next = step(states[i], d);
            if next != states[i] {
                states[i] = next;
                changed = true;
            }
        }
        if changed {
            acc = acc.wrapping_add(rebuild(&states));
        }
    }
    std::hint::black_box(acc);
}
"#
        .to_string(),
    }
}
