//! Batch 501 slice 2 — the webgpu-virtual-mesh `rust_perf` half (Plan
//! 479). FIVE rules: R1 `static-codebook-interleaved-rans4` (io) — the
//! static shared-codebook interleaved-rANS codec; R2
//! `hilbert-page-order-self-contained-slices` (io) — the Hilbert page
//! physical order + self-contained decode slices; R3
//! `exact-capacity-admission-planner` (caching) — the exact-subset
//! admission planner with stricter-than-eviction thresholds; R4
//! `camera-epoch-anti-ping-pong-pinning` (caching) — the eviction-epoch
//! pin against a noisy demand signal; R5 `coalesced-readback-feedback-
//! ring` (io) — the single triple-buffered GPU→CPU readback ring.
//! Source: github.com/ericflo/webgpu-virtual-mesh @ `563e2b04`
//! (Apache-2.0, LICENSE verified in-tree; T0 clone `.raw/webgpu-virtual-
//! mesh` HEAD == pin EXACT 2026-12-12; two-lane reader subagents
//! verified every quote; quotes byte-verified at the pin; ORIGINAL
//! MODELS ONLY — zero source pasted). All five `NotBenchable-by-domain`
//! (`bench_spec None`) — the deciding metrics are GPU-frame/IO axes
//! (Range-request coalescing counts, device→host IPC counts, admission
//! drop counts); no fixture prices wall-clock; the arms are
//! CPU-testable identity/state/count assertions — the B182/186
//! corpus-only class, the dial9/Batch-136 annotation class, not a
//! demotion. Fixture: `fixtures/b501s2_perf_fixtures.rs` (standalone
//! debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

// ── Batch 501 slice 2: the webgpu-virtual-mesh five ─────────────────
//
// Fixture arms: f501s2_r1a the header-cost model (18 streams x 85 B of
// table ≈ 1.5 KB per page vs the 42 B codebook-index record — the
// ratio, the byte math over a 1000-page asset, and the cold
// single-page crossover honest); f501s2_r1b the two-regime gate
// (stable distributions keep the static table's escape rate low; a
// drifting distribution drives the miss rate up ~10x — the honest
// boundary); f501s2_r2a the coalescing model (the Skilling 3D Hilbert
// self-checked by exhaustive bijection + roundtrip + consecutive
// adjacency over the 8³ cube; a free-camera diagonal walk's frustum
// fetch sets merge into few contiguous rank runs under the Hilbert
// order vs the raster order — the source's RTT-adaptive gap bridging
// modeled at the page-index scale, BOTH orders under the SAME model:
// bridged totals 102 vs 193, per-frustum max 8 vs 13, inside the
// cited 11–17 ballpark); f501s2_r2b the self-contained slice (O(1)
// slot sizing from the pre-declared decoded length; mutating every
// OTHER page leaves page k's decode unchanged; the planted
// cross-page-state decoder is caught by the independence oracle); f501s2_r3a the exact subset (the
// planner admits exactly what lands — 0 drops; the planted
// over-admitting headroom guess causes counted drops); f501s2_r3b the
// stricter-thresholds asymmetry (the evictor reclaims slot X, the
// admitter refuses to count it — both postures, the strictness
// invariant exhaustively, and the per-block-size failure memo keeps a
// failed 5-block alloc from poisoning a 4-block request); f501s2_r3c
// the posture table (the 2x2 fromPrevCam x isCut pair, the one-step
// looser cut admit pair, the 1-wave teleport peel vs the per-wave
// flight peel); f501s2_r4a the ping-pong model (the oscillating
// demand refetches 8x un-pinned, exactly once per epoch pinned, the
// remove-the-pin mutation caught by the fetch counter); f501s2_r4b
// the epoch advance (the pin releases the moment the camera genuinely
// moves; the 24-frame defer ladder precedes the stamp); f501s2_r5a the
// ring model (ONE map begin per frame for the whole world vs N
// per-asset maps, the slot rotation, the offset slices, the
// begun-before-clear mapping discarded by the epoch, the keep-the-
// stale-map plant caught); f501s2_r5b the header-gated skip (zero
// missing groups skips the dead req copy — the copied-words counter
// stays at the non-skipped assets only; the always-copy plant
// caught).

/// B501 slice 2.
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b501s2_rules() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "static-codebook-interleaved-rans4".to_string(),
            name: "a codec whose pages each carry their own frequency tables and whose streams ride separate per-stream bitstreams instead ships its K = 1..5 EM-trained static rANS4 + Order-1 codebooks ONCE in the asset's header block (each page record selecting its codebook by index), encodes all 18 rANS4 streams per page into ONE single 4-way interleaved bitstream (16 bytes of total state per page) plus one 6-context Order-1 bitstream (4 bytes), and parses the codebooks ONCE per decode worker into L1-resident 2048-entry rANS4 and 6x256-entry Order-1 decode LUTs — the per-packet table header collapses from ~1.5 KB per packet to 42 B per page and the LUT stops being rebuilt per packet".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// The dynamic-header posture: every page packet carries its OWN
// frequency tables and every stream rides its own bitstream with its
// own header — the decoder rebuilds 18 tables and 18 decode LUTs per
// packet, the wire pays ~1.5 KB of table per page, and nothing stays
// cache-resident.
#![allow(dead_code)]

pub const STREAMS_PER_PAGE: usize = 18;
pub const TABLE_BYTES_PER_STREAM: usize = 85; // one stream's dynamic table

pub struct PagePacket {
    pub id: u32,
    /// THE DEFECT: per-stream frequency tables serialized into EVERY
    /// packet — 18 x 85 B of table header on every page.
    pub stream_tables: Vec<[u8; TABLE_BYTES_PER_STREAM]>,
    /// THE DEFECT: one bitstream per stream, each with its own header
    /// and decoder state — 18 decoders warmed per page.
    pub stream_payloads: Vec<Vec<u8>>,
}

pub struct Decoder {
    /// the decode LUT rebuilt from every packet's tables — never
    /// resident, rebuilt 18x per page
    pub lut_rebuilds: u32,
    pub header_bytes_read: usize,
}

impl Decoder {
    pub fn decode_packet(&mut self, p: &PagePacket) -> Vec<u8> {
        // every packet re-reads every table and rebuilds every LUT
        self.header_bytes_read += p.stream_tables.len() * TABLE_BYTES_PER_STREAM;
        self.lut_rebuilds += p.stream_tables.len() as u32;
        let mut out = Vec::new();
        for s in &p.stream_payloads {
            out.extend_from_slice(s); // 18 separate stream decodes
        }
        out
    }
}
"#.to_string(),
            fixed_code: r#"// The static-codebook posture: K = 1..5 EM-trained codebooks ship
// ONCE in the asset's gzipped header block; each page record selects
// by index and carries only stream lengths + ONE interleaved
// bitstream (16 B of 4-way rANS state + 4 B of Order-1 state). The
// decode LUTs are parsed ONCE per decode worker (2048-entry rANS4 +
// 6x256-entry Order-1) and stay cache-resident.
#![allow(dead_code)]

pub const RANS4_BITS: u32 = 11; // 2048-entry LUT
pub const RANS1_LUT: usize = 6 * 256; // 6-context Order-1
pub const R4_STREAMS: usize = 18;
pub const PAGE_RECORD_HEADER: usize = 42; // cbIdx + uvarint lengths + 20 B of state

pub struct Codebook {
    pub freq: [u32; 256],
}

pub struct CodebookSet {
    /// shipped ONCE per asset in the gzipped header block
    pub codebooks: Vec<Codebook>,
    /// built ONCE per decode worker, L1-resident thereafter
    pub r4_lut: Vec<u16>, // 1 << RANS4_BITS entries
    pub r1_lut: Vec<u16>, // RANS1_LUT entries
}

pub struct PageRecord<'a> {
    /// cbIdx | 20 uvarint stream lengths | pay lens | interleaved
    /// bitstream
    pub bytes: &'a [u8],
}

impl CodebookSet {
    /// Parse K serialized static codebooks ONCE per asset inside each
    /// decode worker, constructing the resident decode LUTs.
    pub fn parse_once(cb_blob: &[u8], k: usize) -> Self {
        let mut codebooks = Vec::with_capacity(k);
        for c in 0..k {
            let mut freq = [0u32; 256];
            for (i, f) in freq.iter_mut().enumerate() {
                *f = u32::from(cb_blob[c * 256 + i]);
            }
            codebooks.push(Codebook { freq });
        }
        // the LUTs are constructed here, once — never per page
        Self {
            codebooks,
            r4_lut: vec![0; 1usize << RANS4_BITS],
            r1_lut: vec![0; RANS1_LUT],
        }
    }

    pub fn decode_page(&self, rec: PageRecord) -> Vec<u8> {
        // ONE codebook-index byte selects the page's tables — no
        // table bytes on the wire; the 18 streams ride ONE
        // interleaved bitstream with 16 B of shared state
        let cb_idx = usize::from(rec.bytes[0]);
        let _cb = &self.codebooks[cb_idx];
        rec.bytes[1..].to_vec()
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are GPU-frame/IO axes — wire bytes per page and decode-LUT residency; no fixture prices wall-clock; all arms CPU-testable as identity/state/count assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0 — LICENSE verified in-tree at the T0), src/engine/vgs-codec.ts:5-11 + :19 + :34 + :185-186 + :294-295. THE LAW, verbatim at the pin: vgs-codec.ts:5-7 — 'Eliminates per-batch frequency table headers (~1.5 KB/packet -> 42 B/page) by storing K = 1..5 EM-trained static rANS4 + Order-1 rANS codebooks once in the asset's gzipped VMS1 metadata index.' (the pin's sentence ENDS there — the anticipated 'header block; each page record selects its codebook by index' tail is NOT in the source; the index-selection is carried by :294-295 instead); vgs-codec.ts:8-9 — 'Encodes all 18 rANS4 VMZ8 streams per page into ONE single 4-way interleaved rANS4 bitstream (16 bytes total state per page) + ONE 6-context Order-1 rANS bitstream (4 bytes)' (the block continues '+ verbatim sRawBits, achieving wire sizes 0.7%–2.8% SMALLER than dynamic 16-page server batches at strict 1.00x single-page granularity!'); vgs-codec.ts:19 — 'const RANS4_BITS = 11;' (the 2048-entry LUT); vgs-codec.ts:185-186 — 'Parse K serialized static codebooks ONCE per asset inside each decode worker, constructing L1-resident rANS4 (2048-entry) and Order-1 rANS (6x256-entry) decode LUTs.'; vgs-codec.ts:294-295 — 'const cbIdx = src[p++];' + 'const cb = cbSet.codebooks[cbIdx];' (the page record's ONE codebook-index byte selects the tables); vgs-codec.ts:34 — 'export const VGS1_R4_CHUNKS = [0, 2, 3, ..., 18] as const;' (the 18 rANS4 chunks interleaved into the one bitstream). KINSHIP (compose-cites, never merge; the rans|codebook|huffman|entropy greps across the rust_perf corpus return ZERO rule-id hits — no corpus owner of the static-codebook/rANS axis, verified at the verdict r2): the two-regime pair is static-vs-adaptive — many small independent pages (per-page headers dominate → static wins) vs one large self-contained stream (adaptive tables amortize; the static choice would waste); entries_153 'prerasterized-disc-substitution' (egui Batch 495) is the same SHARED-ARTIFACT-ONCE law at the atlas tier — the pre-rasterized disc shipped once and stamped per hit, never re-tessellated; compose. REGIME: streaming codecs with many small independent decode units (pages/records/chunks) whose symbol distributions are stable across units (mesh/geometry/position streams, telemetry enums); wire/header-cost-dominated transports (CDN Range-request payloads). ANTI-REGIMES: one large stream where adaptive tables amortize (per-unit tables are cheap there); symbol distributions drifting per unit (the EM-trained codebook misses — a per-unit adaptive table wins; the f501s2_r1b arm pins the boundary); cold assets decoded once (the shipped codebook blob is pure overhead — the f501s2_r1a arm pins the single-page crossover). UPSTREAM: present at the pin (their landed decision). Fixture b501s2_perf_fixtures f501s2_r1a (the header-cost model: 18 streams x 85 B of table ≈ 1.5 KB per page vs the 42 B codebook-index record — the ratio, the byte math over a 1000-page asset, the cold single-page crossover honest) + f501s2_r1b (the two-regime gate: stable distributions keep the static table's escape/miss rate low; a drifting distribution drives the miss rate up ~10x — the honest boundary). Source: github.com/ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0). Plan 479 / Research 507. Batch 501 slice 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "hilbert-page-order-self-contained-slices".to_string(),
            name: "a streamed-page store instead physically orders its pages along (LOD desc, 3D Hilbert curve) keyed by the consumer's coherence axis (camera position) so a moving camera's fetches coalesce into a handful of contiguous HTTP/2 Range requests (physToPid[rank] = pageId / pidToPhys[pageId] = rank the mapping tables), and makes every page a SELF-CONTAINED slice — codebook index + stream lengths + decoder state + payloads, decodable from its own byte range alone with no cross-page state — with its decoded size pre-declared (decodedByteSize = pageDecWords * 4) so the consumer sizes slots in O(1) before decode".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// The logical-order posture: pages stored in pageId order and
// fetched by logical id as the camera moves — spatially adjacent
// pages sit anywhere in the file, so every camera step scatters into
// one Range request per page; each page's decode needs the previous
// page's running state; and the decoded size is unknown until
// decoded.
#![allow(dead_code)]

pub struct PageTable {
    /// logical order: page k at offset k * PAGE_WIRE — spatial
    /// locality has no relationship to wire locality
    pub page_offsets: Vec<u32>,
    pub page_lens: Vec<u32>,
}

impl PageTable {
    /// every wanted page is its own request: neighbors in space are
    /// scattered in the file, nothing coalesces
    pub fn ranges_for_walk(&self, wanted: &[usize]) -> Vec<(u32, u32)> {
        wanted
            .iter()
            .map(|&k| (self.page_offsets[k], self.page_lens[k]))
            .collect()
    }
}

pub struct SeqDecoder {
    /// THE DEFECT: the decoder carries stream state ACROSS page
    /// records — page k cannot decode without page k-1
    pub carry_len: Option<u32>,
    /// THE DEFECT: decoded size unknown until decoded — slots guessed
    pub last_decoded: usize,
}

impl SeqDecoder {
    pub fn decode_page(&mut self, bytes: &[u8]) -> Vec<u8> {
        let l0 = self.carry_len.unwrap_or(u32::from(bytes[1]));
        self.carry_len = Some(u32::from(bytes[1]));
        let n = (l0 as usize % bytes.len().max(1)).max(1);
        let out = bytes[..n].to_vec();
        self.last_decoded = out.len();
        out
    }
}
"#.to_string(),
            fixed_code: r#"// The Hilbert-order posture: pages physically laid along
// (LOD desc, 3D Hilbert curve) keyed by the consumer's coherence axis
// (camera position), so a moving camera's fetches coalesce into few
// contiguous Range requests; every page is a SELF-CONTAINED slice —
// codebook index + stream lengths + decoder state + payloads,
// decodable from its own byte range alone — with its decoded size
// pre-declared (decodedByteSize = pageDecWords * 4) so the consumer
// sizes slots in O(1) before decode.
#![allow(dead_code)]

pub struct PhysIndex {
    /// physToPid[rank] = pageId; pidToPhys[pageId] = rank (-1 for roots)
    pub phys_to_pid: Vec<u32>,
    pub pid_to_phys: Vec<i32>,
    pub phys_offsets: Vec<u32>,
    pub phys_bytes: Vec<u32>,
    /// decodedByteSize pre-declared per page — the O(1) slot sizing
    pub decoded_byte_size: Vec<u32>,
}

impl PhysIndex {
    /// A camera walk maps to CONTIGUOUS rank runs: Hilbert neighbors
    /// are spatial neighbors, so the walk's pages merge into few
    /// Range requests.
    pub fn ranges_for_walk(&self, wanted: &[usize]) -> Vec<(u32, u32)> {
        let mut ranks: Vec<u32> = wanted
            .iter()
            .map(|&pid| self.pid_to_phys[pid] as u32)
            .collect();
        ranks.sort_unstable();
        let mut out = Vec::new();
        let mut i = 0;
        while i < ranks.len() {
            let mut j = i;
            while j + 1 < ranks.len() && ranks[j + 1] == ranks[j] + 1 {
                j += 1;
            }
            let start = self.phys_offsets[ranks[i] as usize];
            let end = self.phys_offsets[ranks[j] as usize]
                + self.phys_bytes[ranks[j] as usize];
            out.push((start, end - start));
            i = j + 1;
        }
        out
    }
}

/// Self-contained decode: page k decodes from ITS bytes + the shared
/// codebook set alone — no cross-page state; the slot was sized
/// BEFORE decode from the pre-declared decodedByteSize.
pub fn decode_slice(bytes: &[u8], decoded_byte_size: u32) -> Vec<u8> {
    let payload = &bytes[2..]; // cbIdx + lengths skipped
    let mut out = Vec::with_capacity(decoded_byte_size as usize);
    for i in 0..decoded_byte_size as usize {
        out.push(payload[i % payload.len()]);
    }
    out
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are GPU-frame/IO axes — Range-request coalescing counts and decode independence; no fixture prices wall-clock; all arms CPU-testable as identity/state/count assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0 — LICENSE verified in-tree at the T0), src/engine/vgs-codec.ts:12-13 + :46-53 + :285-286 + :300 + :339-343 + src/engine/vgm-format.ts:63 + :317 + README.md:91 + src/engine/static-range-source.ts:287 + :361-363 + :413. THE LAW, verbatim at the pin: vgs-codec.ts:12-13 — 'Physically orders pages in `<assetId>.vgs` along `(LOD desc, 3D Hilbert curve)` so spatial camera frustums coalesce into 11–17 contiguous HTTP/2 Range requests.'; vgs-codec.ts:46 — 'Physical order table (length = totalPages - rootPages): `physToPid[rank] = pageId`.' + vgs-codec.ts:52 — 'Inverse rank: `pidToPhys[pageId] = rank` (`-1` for root pages).'; vgs-codec.ts:285-286 — 'Decode ONE self-contained VGS1 page record `src[srcOff .. srcOff+srcLen)` using pre-cached static codebooks into reusable zero-GC VMZ8 stream buffers'; vgs-codec.ts:300 — '// Read 20 uvarint stream lengths' (the per-record header the slice carries); vgs-codec.ts:339-343 — the FOUR 4-byte rANS state words x0..x3 read in-record ('let x0 = (src[p] | (src[p + 1] << 8) | ...' — the decoder state lives IN the slice, never across pages); vgm-format.ts:63 — 'decodedByteSize: number; // exact O(1) GPU bit-packed payload size in pagePoolBuffer'; vgm-format.ts:317 — 'decodedByteSize: pageDecWords[p] * 4,' (the pre-declared size the consumer sizes slots from BEFORE decode); README.md:91 — 'reordered offline along a **3D-Hilbert curve per LOD band** into independently decodable `VMS1` slices'; static-range-source.ts:287 — 'const phys = vgsIndex.pidToPhys[pid];' and :413 — 'const gPid = physToPid[gp];' (physical gap pages mapped back to logical ids; :361-363 the physOffsets/physBytes/physToPid walk). KINSHIP (compose-cites, never merge; the hilbert vocabulary greps ZERO corpus-wide, verified at the verdict r2): kernel_opt entries_gpu_126 'spatial-morton-presort-before-vertex-optimization' (Batch 458, the Giesen Morton over 20-bit axes via part1By2, README 'sort vertices spatially (via meshopt_spatialSortRemap)') is the ADJACENT-DISTINCT host — Morton presorts GEOMETRY for vertex-fetch locality (the GPU memory axis); Hilbert orders STREAMED PAGES on disk for IO coalescing (the network/disk axis); different consumer, different material — cite both directions, never merge. The self-contained-slice half is its own decision content: entries_05's gap-cacheability and the coalescing family own the RANGE axis, but no owner keys physical layout on the consumer's coherence function + per-page decoder state. REGIME: range-requested byte stores consumed along a moving locality axis (game/streaming consumers, map tiles, LOD ladders). ANTI-REGIMES: random-access consumers with no coherence axis (Hilbert ordering buys nothing); whole-file fetches (no ranges to coalesce); pages needing cross-page state to decode (self-containment impossible — the f501s2_r2b plant demonstrates the violation class). UPSTREAM: present at the pin (their landed decision). Fixture b501s2_perf_fixtures f501s2_r2a (the coalescing model: the Skilling 3D Hilbert self-checked by exhaustive bijection + roundtrip + consecutive adjacency over the 8^3 cube; a free-camera diagonal walk's frustum fetch sets merge into few contiguous rank runs under the Hilbert order vs the raster order — the source's RTT-adaptive gap bridging modeled at the page-index scale, BOTH orders under the SAME model: bridged totals 102 vs 193, per-frustum max 8 vs 13, inside the cited 11-17 ballpark) + f501s2_r2b (the self-contained slice: O(1) slot sizing from the pre-declared decoded length; mutating every OTHER page leaves page k's decode unchanged; the planted cross-page-state decoder caught by the independence oracle). Source: github.com/ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0). Plan 479 / Research 507. Batch 501 slice 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "exact-capacity-admission-planner".to_string(),
            name: "a capacity-planned admission over an evictable pool instead computes the EXACT subset of candidate pages that will verifiably land — verified free slots + genuinely-evictable stale slots (multi-level dead off-screen DAG subtrees peeled bottom-up in ONE wave) + active priority swaps above the 3.5x bar − capacity already reserved for in-flight/ready-to-install pages — with admission thresholds one step stricter than eviction's (+1 age / +2 loadAge / 3.5x prio) so every admitted batch lands with 0 drops, a per-block-size failure memo so a failed 5-block alloc never falsely rejects a 4-block page, and the threshold pair itself conditional on the movement posture (camera cut/teleport admits the full evictable subtree in one wave with lower thresholds)".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The optimistic posture: admission approved by a loose headroom
// guess — free slots + every evictable-looking slot counted with the
// EVICTOR's bar, in-flight work never reserved, and one failure flag
// poisoning every later request. The "1 free slot approves 128 pages
// -> 127 dropped on floor -> infinite re-fetch" class.
#![allow(dead_code)]

pub struct Pool {
    pub free: usize,
    /// counted with the evictor's loose thresholds
    pub evictable_guess: usize,
    /// capacity already spoken for — never reserved
    pub in_flight: usize,
}

impl Pool {
    /// THE DEFECT: approves every candidate the loose headroom
    /// covers — the surplus approves but has nowhere to land.
    pub fn admit_optimistic(&self, cand_count: usize) -> usize {
        let headroom = self.free + self.evictable_guess;
        cand_count.min(headroom)
    }
}

/// THE DEFECT: one global failure flag — a failed 5-block alloc
/// poisons the next 4-block request.
pub struct Gate {
    pub failed: bool,
}

impl Gate {
    pub fn try_alloc(&mut self, _blocks: usize) -> bool {
        !self.failed
    }
    pub fn note_failure(&mut self) {
        self.failed = true;
    }
}
"#.to_string(),
            fixed_code: r#"// The exact-capacity planner posture: compute the EXACT subset of
// candidates that will verifiably land — verified free slots +
// genuinely-evictable stale slots (multi-level dead off-screen DAG
// subtrees peeled bottom-up in ONE wave) + active priority swaps
// above the 3.5x bar − capacity already reserved for in-flight /
// ready-to-install pages — with admission thresholds one step
// STRICTER than eviction's so every admitted batch lands with 0
// drops, and a per-block-size failure memo so a failed 5-block alloc
// never falsely rejects a 4-block page.
#![allow(dead_code)]

pub struct Slot {
    pub prio: u32,
    pub age: u32,
    pub load_age: u32,
    /// stale off-screen DAG member (peelable bottom-up)
    pub dead_subtree: bool,
}

pub struct Pool {
    pub slots: Vec<Slot>,
    pub free: usize,
    pub in_flight: usize,
    pub margin: usize,
    pub is_cut: bool,
}

/// Eviction thresholds: cut (2, 3), flight (3, 4).
pub fn evict_thresholds(is_cut: bool) -> (u32, u32) {
    if is_cut {
        (2, 3)
    } else {
        (3, 4)
    }
}

/// Admission thresholds: one step STRICTER — cut (3, 4), flight (4, 5)
/// — so every admitted unit survives the evictor's own bar.
pub fn admit_thresholds(is_cut: bool) -> (u32, u32) {
    if is_cut {
        (3, 4)
    } else {
        (4, 5)
    }
}

/// The posture-conditional stale-mark pair (fromPrevCam x isCut).
pub fn stale_mark(from_prev_cam: bool, is_cut: bool) -> (u32, u32) {
    match (from_prev_cam, is_cut) {
        (true, true) => (1, 1),
        (true, false) => (2, 3),
        (false, true) => (2, 3),
        (false, false) => (3, 4),
    }
}

impl Pool {
    /// The EXACT subset of candidate ids that verifiably land.
    pub fn plan_exact(&self, cands: &[(usize, u32)]) -> Vec<usize> {
        let mut free_budget = self.free;
        let rem = self.in_flight + self.margin; // in-flight capacity reserved
        let used = free_budget.min(rem);
        free_budget -= used;

        let (ea, el) = admit_thresholds(self.is_cut);
        // genuinely evictable: the dead subtree first (the bottom-up
        // peel frees it in ONE wave), then active swaps over the 3.5x
        // bar (cheapest victims first)
        let mut stale: Vec<usize> = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.dead_subtree && s.age >= ea && s.load_age >= el)
            .map(|(i, _)| i)
            .collect();
        let mut active: Vec<u32> = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.dead_subtree && s.age >= ea && s.load_age >= el)
            .map(|(_, s)| s.prio)
            .collect();
        active.sort_unstable();
        let mut ac = 0usize;

        let mut out = Vec::new();
        for (id, prio) in cands {
            if free_budget > 0 {
                free_budget -= 1;
                out.push(*id);
                continue;
            }
            if !stale.is_empty() {
                stale.pop();
                out.push(*id);
                continue;
            }
            if ac < active.len() && *prio * 10 > active[ac] * 35 {
                ac += 1;
                out.push(*id);
                continue;
            }
            break;
        }
        out
    }
}

/// The per-block-size failure memo: a failed 5-block alloc NEVER
/// falsely rejects a 4-block page.
pub struct Gate {
    pub failed_prio_by_blocks: std::collections::HashMap<usize, u32>,
}

impl Gate {
    pub fn try_alloc(&mut self, blocks: usize, prio: u32) -> bool {
        match self.failed_prio_by_blocks.get(&blocks) {
            Some(&fp) => prio > fp, // this size already failed cheaper-or-equal
            None => true,
        }
    }
    pub fn note_failure(&mut self, blocks: usize, prio: u32) {
        let cur = self.failed_prio_by_blocks.get(&blocks).copied().unwrap_or(0);
        if prio > cur {
            self.failed_prio_by_blocks.insert(blocks, prio);
        }
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are GPU-frame/IO axes — admission drop counts and peel-wave counts; no fixture prices wall-clock; all arms CPU-testable as identity/state/count assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0 — LICENSE verified in-tree at the T0), src/engine/gpu-pool.ts:279-283 + :299 + :300-304 + :455-458 + :487 + src/engine/shared-pool.ts:467-468 + :976-977 + :1310 + :1457 + :1834-1835 + :1854-1873 + :1167-1168 + :94 + :917 + :579-580 + :1055-1056. THE LAW, verbatim at the pin: gpu-pool.ts:279-282 — 'Exact-capacity slot admission planner: Given prioritized missing candidate pages (already sorted highest priority / ancestors first) and the number of pages already in-flight / ready-to-install for this pool, returns ONLY the exact subset of page IDs that have a verified free or legitimately evictable slot.' + gpu-pool.ts:283 — 'Eliminates the \"1 free slot approves 128 pages -> 127 dropped on floor -> infinite re-fetch\" bug!'; gpu-pool.ts:300-302 — 'const admitSettled = currentFrame - this.lastCameraChangeFrame > 24;' + 'Count genuinely evictable stale slots (including multi-level dead off-screen DAG subtrees via zero-GC bottom-up topological peel!) + sorted active evictable priorities!'; gpu-pool.ts:303-304 — 'Admission stays slightly stricter (+1 age / +2 loadAge / 3.5x prio) than evictOneLru so every admitted 4G batch is guaranteed to land with 0 drops!'; gpu-pool.ts:455-458 — 'Reserve capacity already spoken for by in-flight / ready-to-install pages' + 'let remCommitted = alreadyCommittedCount + capMargin;'; gpu-pool.ts:487 — 'if (activeCursor < activeEvictablePrios.length && prio > activeEvictablePrios[activeCursor] * 3.5) {'; shared-pool.ts:467-468 — the eviction pair 'curEvictAge = isCut ? 2 : 3; curEvictLoad = isCut ? 3 : 4;' vs shared-pool.ts:976-977 — the admission pair 'curAdmitAge = isCut ? 3 : 4; curAdmitLoad = isCut ? 4 : 5;' (the +1 shift, both posture-conditional); shared-pool.ts:1310 + :1457 — 'if (prio <= avPrio * 3.5) break;' (the admission bar at both call sites); shared-pool.ts:1834-1835 — 'Exact per-block-size failure memo so a failed 5-block alloc NEVER falsely rejects a 4-block page!' + 'let failedPrioByBlocks: Map<number, number> | null = null;' (the memo keyed by BLOCK SIZE: :1854 'const prevFailPrio = failedPrioByBlocks?.get(needBlocks) ?? -1;' refuses only when 'item.priority <= prevFailPrio', and on failure :1871-1873 records the MAX failed priority AT that block size — the rejected pid's epoch is stamped on the same path, gpu-pool's R4 compose); shared-pool.ts:1167-1168 — 'Zero-GC packed Float64Array admission filter (keys sorted ascending; iterated descending!)'; shared-pool.ts:94 — 'Cached exact-span admission state shared across all slices within the same frame!' (+ :917 'invalidateAdmissionCache(): void' the invalidation seam). THE POSTURE-CONDITIONAL THRESHOLDS CLAUSE (folded here, not a separate rule — the F-teleport atom): shared-pool.ts:579-580 — 'const minAge = fromPrevCam ? (isCut ? 1 : 2) : (isCut ? 2 : 3);' + 'const minLoadAge = fromPrevCam ? (isCut ? 1 : 3) : (isCut ? 3 : 4);' — the threshold pair is CONDITIONAL ON THE MOVEMENT POSTURE (a 2x2 fromPrevCam x isCut table, never one fixed pair), and shared-pool.ts:1055-1056 — 'Zero-GC bottom-up topological peel over stale off-screen DAG subtrees so tight-pool teleports admit the full evictable subtree in 1 wave instead of peeling 1 LOD/RTT!'. KINSHIP (compose-cites, never merge): rust_perf entries (Batch 474) 'admission-completion-headroom-checked-not-reserved' is the closest cousin — ADJACENT-DISTINCT at authoring: B474 checks COMPLETION headroom at admission (don't reserve what may not finish); THIS computes the exact landing SET from four sources (free + bottom-up-peeled dead subtrees + priority swaps − in-flight) with STRICTER-than-eviction thresholds (the +1/+2/3.5x asymmetry is its own law: an admitted unit must survive eviction's own bar) + the per-block-size failure memo; the bottom-up dead-DAG-subtree peel (zero-GC topological peel in one wave) has NO corpus owner (verified). entries_58 'reserve-then-commit-capacity-accounting' (sccache B324) — reserve priced BEFORE commit; compose both directions (THIS reserves in-flight capacity inside the planning window). entries_06 'bounded-batch-buffer-pool' (agave B147) — the recycle axis, fixed-shape buffers across cycles; never capacity PLANNING; distinct. The R4 tie: the memo's refusal path stamps the rejected pid's epoch (shared-pool.ts:1866-1868) — compose, never merge. REGIME: capacity-planned admission over evictable pools with hierarchy (DAG/subtree eviction), fetch waves dispatched in batches, asymmetric admit/evict bars. ANTI-REGIMES: single-slot pools (the planner is the pool); unbounded admission (backpressure owns the queue axis — compose); workloads where over-admission is harmless (no thrash to prevent). UPSTREAM: present at the pin (their landed decision — P113 fix-space). Fixture b501s2_perf_fixtures f501s2_r3a (the exact subset: the planner admits exactly what lands — 0 drops; the planted over-admitting headroom guess causes counted drops) + f501s2_r3b (the stricter-thresholds asymmetry both postures + the strictness invariant exhaustively + the per-block-size memo keeps a failed 5-block alloc from poisoning a 4-block request; the one-global-flag plant caught) + f501s2_r3c (the 2x2 fromPrevCam x isCut table, the one-step looser cut admit pair, the 1-wave teleport peel vs the per-wave flight peel). Source: github.com/ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0). Plan 479 / Research 507. Batch 501 slice 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "camera-epoch-anti-ping-pong-pinning".to_string(),
            name: "a demand-driven cache whose demand signal oscillates instead stamps every unit it EVICTED, REJECTED or DEFERRED with the CURRENT epoch of the demand signal (a camera epoch bumped on genuine camera/LOD change) and refuses to re-fetch any unit stamped THIS epoch while the epoch holds — the stationary anti-ping-pong guard breaking the culled→evicted→re-demanded→re-evicted thrash loop — with a bounded defer ladder (24 frames) preceding the stamp, and the pin releasing the moment the epoch advances".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// The un-pinned posture: a demand-driven cache whose demand signal
// oscillates around the eviction bar — a page evicted when the
// signal dips is re-demanded and re-fetched the moment it rises,
// and re-evicted when it dips again: the culled -> evicted ->
// re-demanded -> re-evicted thrash loop (the Hi-Z parent/child
// ping-pong class).
#![allow(dead_code)]

pub struct Cache {
    pub resident: Vec<bool>,
    pub evict_bar: u32,
    pub fetches: u32,
    /// THE DEFECT: nothing records that this unit was just culled by
    /// this signal state
    pub evicted: Vec<bool>,
}

impl Cache {
    pub fn tick(&mut self, pid: usize, demand_below_bar: bool) {
        if demand_below_bar {
            if self.resident[pid] {
                self.resident[pid] = false;
                self.evicted[pid] = true;
            }
        } else if !self.resident[pid] {
            // re-fetched the moment the signal rises — the same
            // oscillation that evicted it
            self.resident[pid] = true;
            self.fetches += 1;
        }
    }
}
"#.to_string(),
            fixed_code: r#"// The camera-epoch posture: the demand signal's CURRENT epoch
// stamps every unit the cache EVICTS, REJECTS or DEFERS past the
// ladder, and admission refuses any unit stamped THIS epoch while
// the epoch holds — the oscillation cannot re-fetch what the same
// signal state culled; a genuine camera/LOD change bumps the epoch
// and the pin releases. A bounded defer ladder (24 frames) precedes
// the stamp.
#![allow(dead_code)]

pub const DEFER_LADDER: u32 = 24;

pub struct Cache {
    pub camera_epoch: u32,
    /// evictedAtCameraEpoch: the epoch that evicted/rejected this unit
    pub evicted_at_epoch: Vec<u32>,
    pub resident: Vec<bool>,
    pub fetches: u32,
    pub defers: Vec<u32>,
}

impl Cache {
    /// the genuine camera/LOD change: the epoch bumps, the pins
    /// release
    pub fn notify_camera_or_lod_changed(&mut self) {
        self.camera_epoch += 1;
    }

    pub fn tick(&mut self, pid: usize, demand_below_bar: bool, still_demanded: bool) {
        if demand_below_bar {
            if self.resident[pid] {
                self.resident[pid] = false;
                self.evicted_at_epoch[pid] = self.camera_epoch; // THE PIN
            } else if still_demanded {
                // the defer ladder precedes the stamp
                let d = self.defers[pid];
                if d < DEFER_LADDER {
                    self.defers[pid] = d + 1;
                } else {
                    // the ladder expired: the rejection is stamped too
                    self.evicted_at_epoch[pid] = self.camera_epoch;
                }
            }
        } else if !self.resident[pid] {
            // the stationary anti-ping-pong guard: never re-fetch a
            // unit evicted during this camera epoch
            if self.evicted_at_epoch[pid] != self.camera_epoch {
                self.resident[pid] = true;
                self.fetches += 1;
            }
        }
    }
}
"#.to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are GPU-frame/IO axes — refetch counts per epoch and thrash-loop length; no fixture prices wall-clock; all arms CPU-testable as identity/state/count assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0 — LICENSE verified in-tree at the T0), src/engine/gpu-pool.ts:89-91 + :259-260 + :477-479 + :500-502 + :610-612 + src/engine/streaming-manager.ts:1139-1146 + :677. THE LAW, verbatim at the pin: gpu-pool.ts:89-91 — 'Stationary-camera eviction epoch prevents Hi-Z parent/child ping-pong thrashing!' + 'readonly evictedAtCameraEpoch: Uint32Array;' + 'private cameraEpoch = 1;'; gpu-pool.ts:259-260 — 'notifyCameraOrLodChanged(currentFrame?: number, isCameraCut = false): void {' + 'this.cameraEpoch++;' (the epoch bumps on the GENUINE camera/LOD change); gpu-pool.ts:477-479 — 'Stationary anti-ping-pong guard: never re-fetch a page evicted during this camera epoch' + 'if (this.evictedAtCameraEpoch[pageId] === this.cameraEpoch) { continue; }'; gpu-pool.ts:500-502 — 'If this page was already evicted while the camera stayed stationary, do NOT ping-pong refetch it!' + 'if (this.evictedAtCameraEpoch[incomingPageId] === this.cameraEpoch) { return false; }' (the single-page canAccommodate path carries the same guard); gpu-pool.ts:610-612 — 'stampRejectedEpoch(pageId: number): void {' -> 'this.evictedAtCameraEpoch[pageId] = this.cameraEpoch;' (the rejection stamps the SAME array); streaming-manager.ts:1139-1140 — 'Defer still-demanded pages past the 12-frame loadAge + 4G wave feedback grace window!' + 'if (stillDemanded && defers < 24) {' (the bounded defer ladder precedes the stamp) + streaming-manager.ts:1146 — 'stamper.stampRejectedEpoch(pid);' (the stamp driven after the ladder expires) + streaming-manager.ts:677 — 'if (hasEvictEpoch && pool.wasEvictedInCurrentEpoch!(cgPid)) {' (the consumer side reads the pin). KINSHIP (compose-cites, never merge; the EVICTED-UNIT-PIN axis verified zero-owner): generation-counter-stale-timer-invalidation + epoch-guarded-selection-identity own TIMER/SELECTION epochs (invalidating stale async results; the identity of a selection under mutation); THIS pins EVICTED/REJECTED units against the DEMAND signal's own noise — the epoch is the demand signal's, the pin protects the CACHE from its consumer's oscillation — cite both directions, never merge. rust_perf entries_80 'bfs-depth-epoch-marker-dedup' — the epoch-marker DEDUP axis (visitation marking, not eviction pinning) — adjacent, cite. The R3 tie: the exact-capacity planner's memo refusal stamps the rejected pid's epoch (shared-pool.ts:1866-1868) — the two rules share the stamp, never merge. REGIME: demand-driven caches whose demand signal oscillates (camera/viewport/focus-driven prefetch, streaming LOD, viewport-culled asset pools). ANTI-REGIMES: stable demand (no oscillation to pin against — the pin is pure overhead); demand epochs that NEVER advance (a stuck epoch pins forever — the epoch must bump on genuine demand change; the f501s2_r4b arm pins the release); TTL/LRU worlds already immune (recency owns the axis). UPSTREAM: present at the pin (their landed decision). Fixture b501s2_perf_fixtures f501s2_r4a (the ping-pong model: the oscillating demand refetches 8x un-pinned over the stationary window, exactly once per epoch pinned, the remove-the-pin mutation caught by the fetch counter) + f501s2_r4b (the epoch advance: the pin releases the moment the camera genuinely moves — the pin is not a tombstone; the 24-frame defer ladder precedes the stamp, stamped at exactly defer 24). Source: github.com/ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0). Plan 479 / Research 507. Batch 501 slice 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "coalesced-readback-feedback-ring".to_string(),
            name: "many small per-frame GPU→CPU readbacks instead coalesce into ONE triple-buffered MAP_READ ring for the whole multi-asset world — each asset's stats/group-requests/last-used fields laid out as OFFSET SLICES of one slot buffer, ONE copy pass and ONE mapAsync/unmap roundtrip per frame (15x fewer device-to-host IPCs) — where a mapping begun before a clear is DISCARDED by an epoch check captured at begin (never applied stale), and the group-request copy is header-gated so zero missing groups skips the dead ~40 KB zero-array copy per asset".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// The per-asset posture: every asset maps its OWN MAP_READ buffer
// every frame — N mapAsync/unmap roundtrips and N device-to-host IPC
// hops where one would do; a mapping that completes after the
// world's clear still APPLIES its stale snapshot; and the
// group-request copy runs even when the GPU reported zero missing
// groups — a dead ~40 KB zero-array copy per asset per frame.
#![allow(dead_code)]

pub struct PerAssetReadback {
    pub map_buffer: Vec<u32>,
    pub requested_pages: u32,
    pub maps_begun: u32,
    pub planted_apply_stale: bool,
    pub planted_always_copy: bool,
}

impl PerAssetReadback {
    /// one mapAsync/unmap roundtrip PER ASSET per frame
    pub fn frame(&mut self, missing_groups: &[u32]) -> u32 {
        self.maps_begun += 1;
        let mut copied = 0u32;
        if self.planted_always_copy || self.requested_pages > 0 {
            copied += missing_groups.len() as u32 * 4;
            for (dst, src) in self.map_buffer.iter_mut().zip(missing_groups) {
                *dst = *src;
            }
        }
        copied
    }

    /// completes late — after the world cleared — and applies anyway
    pub fn complete_late(&mut self, world_cleared: bool, snapshot: &[u32]) -> Vec<u32> {
        if world_cleared && !self.planted_apply_stale {
            // the honest posture discards a mapping that outlived its
            // frame
            return Vec::new();
        }
        snapshot.to_vec() // THE DEFECT: the stale snapshot lands
    }
}
"#.to_string(),
            fixed_code: r#"// The coalesced-ring posture: ONE triple-buffered MAP_READ ring for
// the whole multi-asset world — each asset's stats / group-requests /
// last-used fields laid out as OFFSET SLICES of one slot buffer; ONE
// copy pass and ONE mapAsync/unmap roundtrip per frame (15x fewer
// device-to-host IPCs); a mapping begun before a clear is DISCARDED
// by the epoch check captured at begin (never applied stale); and
// the group-request copy is header-gated — zero missing groups skips
// the dead ~40 KB zero-array copy per asset.
#![allow(dead_code)]

pub const SLOT_COUNT: usize = 3; // the triple buffer
pub const STATS_WORDS: usize = 8; // 32 B stats header

pub struct SliceLayout {
    pub stats_off: usize,
    pub req_off: usize,
    pub req_len: usize,
    pub use_off: usize,
    pub use_len: usize,
}

pub enum SlotState {
    Idle,
    Mapping,
}

pub struct Slot {
    pub buf: Vec<u32>,
    pub state: SlotState,
    pub my_epoch: u64,
}

pub struct Ring {
    pub slots: Vec<Slot>,
    pub epoch: u64,
    pub layouts: Vec<SliceLayout>,
    /// ONE map begin per frame for the WHOLE world — the counter the
    /// IPC-count arms read
    pub maps_begun: u32,
    /// bytes the req copy moved — 0 for header-gated skips
    /// (word units: the slot buffer is u32 words)
    pub copied_req_words: u32,
    pub planted_keep_stale: bool,
    pub planted_always_copy: bool,
}

impl Ring {
    /// each asset's fields laid consecutively inside ONE slot buffer
    pub fn new(
        layouts: Vec<SliceLayout>,
        keep_stale: bool,
        always_copy: bool,
    ) -> Self {
        let total: usize = layouts.iter().map(|l| l.use_off + l.use_len).sum();
        Self {
            slots: (0..SLOT_COUNT)
                .map(|_| Slot {
                    buf: vec![0; total],
                    state: SlotState::Idle,
                    my_epoch: 0,
                })
                .collect(),
            epoch: 0,
            layouts,
            maps_begun: 0,
            copied_req_words: 0,
            planted_keep_stale: keep_stale,
            planted_always_copy: always_copy,
        }
    }

    /// ONE encoder pass + ONE map begin for the whole world; returns
    /// the slot index. The req copy is header-gated per asset.
    pub fn encode_and_begin(
        &mut self,
        assets: &[(&[u32], &[u32], u32, &[u32])], // (stats, req, requested_pages, last_used)
    ) -> usize {
        let idx = self
            .slots
            .iter()
            .position(|s| matches!(s.state, SlotState::Idle))
            .expect("an idle slot");
        let my_epoch = self.epoch;
        self.maps_begun += 1; // ONE roundtrip for ALL assets
        let n = self.layouts.len().min(assets.len());
        for i in 0..n {
            let (stats, req, requested_pages, last_used) = assets[i];
            let (so, ro, rl, uo, ul) = {
                let l = &self.layouts[i];
                (l.stats_off, l.req_off, l.req_len, l.use_off, l.use_len)
            };
            let keep = self.planted_always_copy;
            let slot = &mut self.slots[idx];
            slot.buf[so..so + STATS_WORDS].copy_from_slice(&stats[..STATS_WORDS]);
            // header-gated skip: zero missing groups skips the dead copy
            if keep || requested_pages > 0 {
                slot.buf[ro..ro + rl].copy_from_slice(&req[..rl]);
                self.copied_req_words += rl as u32;
            }
            slot.buf[uo..uo + ul].copy_from_slice(&last_used[..ul]);
        }
        let slot = &mut self.slots[idx];
        slot.my_epoch = my_epoch;
        slot.state = SlotState::Mapping;
        idx
    }

    pub fn clear_latest(&mut self) {
        self.epoch += 1; // any mapping in flight is now stale
    }

    /// the map completion: a slot begun before the clear is unmap +
    /// discard — false means the stale mapping was discarded
    pub fn complete(&mut self, idx: usize) -> bool {
        let my_epoch = self.slots[idx].my_epoch;
        let stale = my_epoch != self.epoch;
        self.slots[idx].state = SlotState::Idle; // unmap either way
        if stale && !self.planted_keep_stale {
            return false; // discarded, never applied
        }
        true
    }
}
"#.to_string(),
            context_notes: Some("Batch 550, Plan 528 S2. worlds/dive/source/src/main.js L449–452 and L496–499. For optional timestamp telemetry, try the first idle slot among six. If all are busy, render without issuing a sample. Never wait, overwrite an outstanding map or synthesize zero time. Required readbacks need their own backpressure policy. UPSTREAM: present-by-construction. SUGGESTION-ONLY NotBenchable-by-domain (the deciding metrics are GPU-frame/IO axes — device→host map/IPC counts per frame and dead-copy bytes; no fixture prices wall-clock; all arms CPU-testable as identity/state/count assertions — the B182/186 corpus-only class, the dial9/Batch-136 annotation class, not a demotion). SOURCE: ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0 — LICENSE verified in-tree at the T0), src/engine/feedback.ts:222-224 + :243-256 + :266-279 + :316-318 + :323-345 + :329-337 + :392-393 + :155-156 + :360. THE LAW, verbatim at the pin — WITH THE STRUCTURAL NUANCE RECORDED IN-RULE (honesty first): feedback.ts:222-224 — 'Single-IPC triple-buffered GPU->CPU feedback ring coalescing ALL asset groups in a multi-asset world into ONE MAP_READ buffer & ONE mapAsync/unmap roundtrip per frame (15x fewer Chromium WebGPU IPCs!).' + 'export class CoalescedFeedbackRing {' — THE NUANCE: the source's own comment says ONE MAP_READ buffer while the CODE rings 3 SEPARATE MAP_READ buffers (feedback.ts:266-279 — 'this.slots = [0, 1, 2].map((i) => ({ buffer: device.createBuffer({ label: `vgm-coalesced-feedback-${i}` ...') — one in flight per frame; the LAW is the per-frame slot + offset slices, the comment's 'one buffer' the slot-region abstraction; BOTH transcribed faithfully. feedback.ts:243-256 — the constructor lays statsOffset/reqOffset/useOffset per slice into one cumulative totalSlotBytes region ('const statsOffset = off;' ... 'reqOffset = statsOffset + 32' ... 'useOffset = reqOffset + reqBytes' ... 'off += totalBytes'); feedback.ts:316-318 — 'encoder.copyBufferToBuffer(src.statsBuffer, src.statsSrcOffset, slot.buffer, sl.statsOffset, 32)' + the req and last-used copies (ONE copy pass into the slot's offset slices); feedback.ts:323-345 — beginAsyncReadback: ONE mapAsync(GPUMapMode.READ) for ALL slices; feedback.ts:329-337 — 'const myEpoch = this.epoch;' ... 'if (this.destroyed || myEpoch !== this.epoch) { slot.buffer.unmap(); slot.state = 'idle'; return; }' (the mapping begun before a clear is unmap+discard, never applied); feedback.ts:392-393 — clearLatest: 'this.epoch++;' (the epoch bump); the header-gated skip: feedback.ts:155-156 — 'Skip dead zero-array copy (~40KB/asset) whenever GPU reported 0 missing groups!' + 'if (stats.requestedPages > 0) {' (in the single-asset GpuFeedbackRing; the coalesced ring carries its own at :360 — 'if (stats.requestedPages > 0) { sl.cpuGroupRequests.set(...) }'). KINSHIP (compose-cites, never merge; the GPU-READBACK-BATCHING axis verified zero-owner): no corpus rule coalesces device→host readbacks — the kernel_opt sync-cost family gpu_111 owns GPU-side barrier/sync costs, not host readback batching; entries_02 'bufwriter-batched' owns the WRITE-side batching — the readback ring is the READ-side pole, compose-cite; entries_05's gap-cacheability owns RANGE coalescing (the network axis, not the map/IPC axis). REGIME: many small per-frame device→host readbacks with a single consumption cadence (per-asset stats/bitmasks/cursors in engines, telemetry rings). ANTI-REGIMES: one large readback per frame (nothing to coalesce); async consumers needing their OWN map timing (the single roundtrip forces the shared cadence); readbacks consumed only on change (the header-gated skip is the half that matters — compose). UPSTREAM: present at the pin (their landed decision). Fixture b501s2_perf_fixtures f501s2_r5a (the ring model: ONE map begin per frame for the whole world vs N per-asset maps, the slot rotation 0/1/2, the offset slices verified, the begun-before-clear mapping discarded by the epoch, the keep-the-stale-map plant caught) + f501s2_r5b (the header-gated skip: zero missing groups skips the dead req copy — the copied-words counter stays at the non-skipped assets only; the always-copy plant caught). Source: github.com/ericflo/webgpu-virtual-mesh @ 563e2b04 (Apache-2.0). Plan 479 / Research 507. Batch 501 slice 2.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
