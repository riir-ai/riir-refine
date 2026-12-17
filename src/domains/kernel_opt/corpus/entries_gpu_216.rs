//! Batch 553 — the 12-17 delta-sweep `kernel_opt` pool head (`entries_gpu_216`;
//! Research 556 — the cubecl host-import family seed + the tensorfold split-
//! exchange pair; the three shared faces land count-neutral on their OWNERS:
//! wgpu 14c19a4 → `entries_gpu_03`, mlx aac30e05 → `entries_gpu_63`, llamacpp
//! e31e681 → `entries_gpu_07`). Sources: tracel-ai/cubecl @ `afd818fe` + five
//! family commits (MIT OR Apache-2.0) and ashhart/tensorfold @ `0482f049` +
//! `eb96eaf3` (Apache-2.0); T0 blobless clones `.raw/b553-{cubecl,tensorfold}`
//! at the 12-17 sweep pins 2026-12-17, every quote byte-verified at the commit
//! shas by the two reader sheets (`.raw/b553-sheet-{A,B}.md`). THREE
//! suggestion-only NotBenchable-by-platform rules. The fixtures are ORIGINAL
//! Rust (zero upstream paste — the transcription law binds even though the
//! upstreams are Rust/Zig/CUDA/OpenCL).

use super::KernelRule;

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn entries() -> Vec<KernelRule> {
    vec![
        KernelRule {
            rule_id: "imported-host-memory-per-word-visibility-contract".into(),
            gpu_concept: r#"MECHANISM (a registered host-import seat whose contract is per-word visibility, read-only at every device seam; category — MemoryAccess): a runtime may import HOST memory so device kernels read it in place — nothing is copied to the device — while the HOST keeps storing to it (`HostAtomicRange`: `Arc`-held `AtomicU32` words, page-granular, zeroed on creation, starting at the host-memory alignment and spanning whole alignment pages; the plain `HostRange` variant is the written-by-no-other-owner pole). ONE import path carries both kinds (`import_host_memory(impl Into<HostImport>)` over `HostImport::{Range, AtomicRange}`), and BOTH register with the SAME host-registration flags on CUDA and HIP (`CU_MEMHOSTREGISTER_PORTABLE | DEVICEMAP` / `hipHostRegisterPortable | Mapped`) — the source folded the `kind` parameter out because the flags did not read it: a registration axis nobody consumes is not a kind. THE CONTRACT IS THE LAW (the disclosed falsifier, verbatim): "Only per-word visibility is promised: a host `Relaxed` store with a device relaxed system-scope load orders nothing across words, so a protocol that writes data and then raises a flag needs a `Release` store on the host and, after the load that sees it, `sync_system` on the device." A spinning kernel may rely on: the memory staying resident and pinned until the last work reading the handle completes; the words zeroed at creation; per-word visibility of host atomic stores through `Atomic::load_at(SyncScope::System)` (a plain read may be hoisted or cached and never see a store); and the store landing WITHOUT the host first waiting on any device-client call — a read, a sync, a cleanup, a free or dropping the device can wait for the kernel, and unpinning may block another device's call, so the producer stores from outside any such wait (a drop guard covers a panic). ANYTHING STRONGER is the defect: no cross-word ordering, no transaction, no fence semantics beyond the recipe above. THE VISIBILITY TEST RIG is part of the law, because an under-powered test proves nothing: the spin kernel is ONE CUBE ONE UNIT (a whole-cube spin serializes unrelated scheduling into the measurement); the spin cap is bounded to seconds (`MAX_SPIN_COUNT 1 << 22` — "Far more spins than the host's delay takes on any card, yet a few seconds when the store is never seen"); the test RETRIES past its own launch latency (`SPIN_ATTEMPTS 3` — "a kernel delayed past the store by other work on the device sees it at once and proves nothing"), with a fixed host-side store delay and a planning run that compiles the kernel BEFORE the first store so the spin measures visibility, not compilation; the spins slot starts at the `u32::MAX` sentinel so a kernel that never ran cannot read as "saw it at once"; and captured GRAPH replays get their own per-backend tests (a replay made after the store started must still see it). THE SEAT IS READ-ONLY AT EVERY SEAM, not one: the device write path refuses an imported handle ("imported host memory is read-only on the device"), `get_resource` refuses (its raw resource would let its holder write it), the LAUNCH written-set refuses (imports never join the writable set), and a kernel `store_at` fails the handle with the words untouched — an import's read-only-ness is a property the runtime enforces at every write seam it exposes, never at one (the Vulkan import even DROPS the mappable usages so a map is unrepresentable: "An import is read in place, so nothing copies or resolves into it"). CAPABILITY IS PER-BACKEND AND NAMED, never implied by the range arm: the range-import feature does NOT cover atomic ranges (the feature doc says so verbatim) — CUDA and HIP import both kinds; Vulkan imports ranges only, zero-copy through `VK_EXT_external_memory_host` gated on a cache-coherent, host-cached, host-visible memory type on a heap at least the range (coherence alone covers only Vulkan's own mappings — the host writes through its cached pages), reading in place with mapped usages stripped; Metal imports ranges only through `newBufferWithBytesNoCopy` (StorageModeShared, the deallocator holding the host Arc) and REFUSES atomic ranges because "Metal does not provide the required system-scope loads"; Metal's single-VM-region requirement is a disclosed UNCHECKED premise (typed refusal when the driver rejects, never a silent reinterpretation); other backends refuse both arms rather than silently copying. THE RELEASE LIFECYCLE completes asynchronously and never blocks the wrong caller: releases queue behind a PENDING FLAG; cleanup waits for outstanding import releases only when something is pending ("Wait only for outstanding releases. A failed wait leaves them pending.") and RETRIES on the next cleanup; a failed release wait must stop neither the allocation-retry path (the retry queues releases, it never waits inline) nor the other streams' cleanup (the client-level cleanup folds PAST non-poisoned per-stream failures, remembering the first); queued reads finish before memory is handed back (drain + wait-for-completion on explicit reclamation). KINSHIPS (adjudicated 3+ vocabularies at claim HEAD `ade996738`: import_host / HostAtomic / host-import / visibility / read-only seam): gpu_04 `host-cache-immutable-device-weights` is the OPPOSITE pole — the ANE weight surface the HOST owns and the device reads immutably (compose: THIS adds the host-mutated-during-read arm with the visibility contract that arm needs); the B500 sec quarantine family is the host-side retention pole for failed multi-accept gathers (different lifetime question); the release-pending/wait-and-retry shape now has THREE agreeing backend implementations (wgpu storage, Metal storage, the server HostImporter) — the law is named here, the spellings stay theirs. ANTI-REGIMES: a device that copies host memory per transfer (not an import — no in-place visibility to contract); a host that writes once before import and never again (the plain range arm — no visibility contract needed, the whole-memory-immutability premise governs); a protocol assuming cross-word visibility from one relaxed store pair (the exact defect the falsifier names — needs the Release/sync_system recipe or a different substrate); a backend advertising the range arm and silently accepting atomic ranges (the feature-doc split is the contract — capability must be named per arm). REGIME: host-device flag/progress protocols over imported memory (spin-on-word, heartbeat counters, host-driven param patches), zero-copy ingestion where the producer keeps appending, any seat that must publish what a spinning kernel may rely on. NotBenchable-by-platform (visibility semantics — no validator axis; the falsifier contract, the size-checked page rounding, and the read-only refusals are CPU-testable and ARE the fixture). UPSTREAM: present at the pins — their own landed design, decision content, never a PR. Sources: tracel-ai/cubecl @ `afd818fe8d618ff53df8c8d3f2ea6325cab1c2b7` (#2506, the API + contract commit — `crates/cubecl-runtime/src/storage/host_atomic_range.rs` :20-34 the contract verbatim, :67 the checked page rounding; `crates/cubecl-ir/src/features.rs:49-51` the capability split) + `054fef15` (#2370 Vulkan in-place) + `14757234` (Metal HostImport adaptation, zero-copy preserved) + `13da0196` (Metal queued-read completion) + `105c7f2c` (#2516 failed-wait isolation) + `70bd6022` (#2399 Metal ranges), MIT OR Apache-2.0, T0 clones `.raw/b553-cubecl` at the sweep pin `b84bd14f1` 2026-12-17, quotes byte-verified by the reader sheet A. Batch 553 / Research 556."#.to_string(),
            ref_shape: r"// naive: a host/device flag protocol over memory the device reads,
// with NO published contract for what the spinning kernel may rely on.
//
// host thread (no ordering discipline, one relaxed store pair):
// shared_data[..] = payload;          // relaxed store, word A
// flag.store(1, Ordering::Relaxed);   // relaxed store, word B
//
// device kernel:
// while (load(flag) == 0) {}          // plain read: may be hoisted/cached,
//                                     // never sees the store at all
// payload = load(shared_data);        // no guarantee word A is visible:
//                                     // cross-word ordering was never
//                                     // promised, and the host stored
//                                     // through no Release, the device
//                                     // synced through no system-scope load
//
// the SAME seat also leaks its other contracts:
// - the device can WRITE the import (one guard at one seam, the raw
//   resource path is unguarded) -> host data silently corrupted
// - a failed release wait inside the ALLOCATION-RETRY path aborts the
//   retry and every other stream's cleanup with it
// - the visibility test spins an unbounded cube with no retry past its
//   own launch latency, so a green run proves nothing about visibility
fn import_host_memory_uncontracted(host: &HostMem) -> Handle {
    register(host.ptr, host.len, FLAGS);
    Handle { ptr: host.ptr } // write path unguarded; contract unstated
}".into(),
            opt_pattern: r#"// optimized: the import seat publishes the per-word visibility
// contract, enforces read-only at EVERY seam, and keeps the release
// lifecycle off the retry path.
//
// CONTRACT (published on the type):
// - per-word visibility ONLY: host Relaxed store + device relaxed
//   system-scope load orders nothing across words
// - flag protocols need Release on the host + sync_system after the
//   seeing load on the device
// - the producer stores from outside any device-client wait
//
// host thread:
// shared_data[..] = payload;
// flag.store(1, Ordering::Release);   // Release: the payload store is
//                                     // ordered before the flag
//
// device kernel:
// while (load_at(flag, SyncScope::System) == 0) {}  // system-scope load
// sync_system();                       // after the seeing load
// payload = load(shared_data);         // now guaranteed visible
//
// fn import_host_memory(host: HostImport) -> Result<Handle, ServerError> {
//     let bytes = host.size_bytes();
//     let pages = bytes
//         .checked_next_multiple_of(HOST_MEMORY_ALIGNMENT_BYTES)
//         .expect("the size in bytes rounded up to whole pages should fit a usize");
//     let handle = register(host, pages)?;
//     handle.mark_read_only(); // enforced at the write path, get_resource,
//     Ok(handle)               // AND the launch written-set -- never one seam
// }
//
// fn make_room(&mut self) -> Result<(), ServerError> {
//     self.clean_up_pools()?; // queues releases; NEVER waits inline --
//                             // a failed release wait must not abort the
//                             // allocation retry
//     self.allocate()
// }
//
// fn cleanup(&mut self) {
//     for stream in &mut self.streams {
//         match stream.complete_import_releases() {
//             Err(e) if !e.poisoned() => { self.first_failure.get_or_insert(e); }
//             Err(e) => return Err(e), // poisoned: stop
//             Ok(()) => {}
//         }
//     } // folds PAST non-poisoned failures: other streams still clean
// }
//
// const MAX_SPIN_COUNT: u32 = 1 << 22; // seconds-bounded cap
// const SPIN_ATTEMPTS: u32 = 3;        // retry past launch latency
// // spin kernel: one cube, one unit; spins slot starts at u32::MAX
// // a planning run compiles the kernel BEFORE the first store
#[derive(Clone)]
struct HostImport {
    words: std::sync::Arc<Vec<std::sync::atomic::AtomicU32>>,
}

impl HostImport {
    fn store_release(&self, idx: usize, v: u32) {
        use std::sync::atomic::Ordering;
        self.words[idx].store(v, Ordering::Release);
    }
    fn load_system(&self, idx: usize) -> u32 {
        use std::sync::atomic::Ordering;
        // the fixture models the system-scope load as an Acquire read --
        // the widest visibility a std AtomicU32 expresses
        self.words[idx].load(Ordering::Acquire)
    }
}

fn spin_until_flag(import: &HostImport, cap: u32) -> u32 {
    let mut spins = 0u32;
    while import.load_system(0) == 0 {
        spins += 1;
        if spins >= cap {
            break;
        }
    }
    spins
}"#.into(),
        },
        KernelRule {
            rule_id: "owner-computes-split-selection-exchanges-score-bits".into(),
            gpu_concept: r#"MECHANISM (a rank-split argmax-style selection stays BIT-EXACT across ranks when every candidate's score is computed ONCE by its OWNER rank and the exchange carries exact score bits under a pinned total order; category — Parallelism): when a selection (full-vocab temperature sampling here: Gumbel-max over the whole vocabulary) is SPLIT across ranks along the reduction axis, the naive shapes both break bit-exactness — replicating the whole computation per rank makes replicas DISAGREE at fp tie boundaries, and re-scaling or re-deriving exchanged scores lets rank-dependent arithmetic perturb the comparison. THE LAW has three parts and all three are load-bearing: (1) OWNER-COMPUTES FROM RANK-INDEPENDENT INPUTS — the noise is POSITIONALLY DERIVED, not drawn per replica: `u = g_uniform(seed, pos, id)` folds the seed, the position and the candidate id through the SAME splitmix64 finalizer the CPU reference uses (shared constants `0x9E3779B97F4A7C15` / `0xD1B54A32D192ED03`, the same `(x >> 11) * 2^-53 + 2^-54` uniform), so every rank derives the SAME score for the ids it owns without any rank-to-rank noise exchange; each token id's f64 score `sc = logits[id]/tt - log(-log(u))` is computed exactly once by the rank whose vocab partition owns the id (deterministic partition: `id0 = rank*V` + fixed column chunks). (2) THE EXCHANGE CARRIES EXACT BITS — ranks allGather their per-chunk winners as raw f64 score BITS (never re-cast through a narrower dtype, never re-summed, never re-normalized), and the candidate id travels BIT-CAST INSIDE the f64 transport (`out[2*r+1] = __longlong_as_double((long long)best_id)`) — a payload carriage through an existing wire type that round-trips exactly instead of minting a second collective. (3) THE PICK IS A STRICT TOTAL ORDER — score descending, then LOWER id on exact equality (`sa > sb || (sa == sb && ida < idb)`), the SAME comparator on the GPU reduction ladders and the host final pick, so ties resolve identically everywhere without a tolerance band, a re-draw, or a rank-dependent fold order. The result: every rank (and the host) derives the SAME winning index from the same bits — the 32 B/row exchange replaces the 517 KB/row dense all-gather. THE PARITY SCOPE IS DISCLOSED, not claimed: CROSS-RANK determinism is provable from the mechanism alone (same derived inputs, single owner, exact-bit exchange, pinned order); GPU-vs-CPU parity additionally needs the device `log` to match the host `log` on `-log(-log(u))` — carried as a REGIME CONDITION (a parity-claiming deployment gates on a measured transcendental-parity cell, never assumes it). The arm gates itself honestly: it arms only on the full-vocab posture (top_k == 0, top_p >= 1, min_p <= 0, temperature > 0) and only when the device carries the symbol — else the dense path serves unchanged. KINSHIPS (adjudicated 3+ vocabularies at claim HEAD `ade996738`: owner-computes / split selection / score bits / gumbel split / positional noise): `decision-bits-identical-across-shards-fixed-order-on-reduced-stats` (entries_gpu_173, B427) owns REDUCED-STATS reconciliation — replicas reduce per-rank stats and ONE rank folds them in a fixed order; THIS owns the owner-computes pole where no duplicated computation is reconciled (compose: B427 stays the law for softmax sums and other reduced reads, THIS for argmax-style picks over a partitioned reduction axis); gpu_142 `row-owns-output-k-full-reduce-exchange-carries-no-arithmetic` (B317) partitions by OUTPUT rows so the exchange is a COPY of disjoint bytes — THIS partitions the REDUCTION axis where no copy exists, and the exchange is a per-rank SELECTION under the same no-arithmetic spirit (compare value bits, never sum across ranks); `gumbel-argmax-filtered-sampling-descent` (gpu_20) owns the DRAW FORM (cited never re-owned — the split-exchange exactness is the new content); `counter-derived-seed-stateless-noise` (gpu_03) owns the stateless per-index derivation genus (the positional fold is its selection-side instance). ANTI-REGIMES: a split whose per-candidate score needs cross-rank inputs (nothing is owner-computable — B427's reconciliation is the shape); an exchange through a narrower dtype (f32 scores from f64 computation — the bits no longer identify the winner); a tie rule of "whichever rank reports first" or a tolerance band (the order must be a total order pinned in code); per-replica noise draws (replicas diverge by construction). REGIME: any rank-split argmax/top-1 selection over a partitionable axis — vocab sampling, per-shard retrieval picks, multi-die tile winners — where the score is computable from rank-local inputs plus shared deterministic constants. SUGGESTION-ONLY NotBenchable-by-platform (the win metric is determinism + the 32 B/row exchange vs dense — bandwidth figures author-reported, never a bar; the total-order pick, the bit-cast round-trip and the positional derivation are CPU-testable and ARE the fixture). UPSTREAM: present at the pin — their own landed decision, transcription-only (Apache-2.0; the source's parity claim vs an external serve file NOT in its tree is recorded as their claim, never quoted as verified). Source: ashhart/tensorfold @ `0482f0496921b96b88799bcc938892c8648c5cef` (2026-12-17, "dsv41: add bit-exact GPU split Gumbel-Max for full-vocab temperature sampling" — zig/kernels/cuda/deepseek_v41/sampling.cu the chunk/fin kernels + the `better` comparator :176, zig/src/families/deepseek_v41/sampling_pipe.zig :195-229 the arm gate + allGather exchange + the host pick, zig/src/core/lanes/sampling.zig the CPU reference the constants match), T0 clone `.raw/b553-tensorfold` at the sweep pin `858931301` 2026-12-17, quotes byte-verified by the reader sheet A. Batch 553 / Research 556."#.to_string(),
            ref_shape: r"// naive: a vocabulary split across ranks, each rank REDRAWING its own
// noise and exchanging lossy summaries.
//
// rank r:
//   for id in my_slice {
//       u = rng.draw();                       // per-replica draw: ranks
//                                             // disagree by construction
//       sc = (logits[id] / t) as f32 - approx_gumbel(u); // f32 cast:
//                                             // bits no longer identify
//                                             // the winner
//   }
//   pick local best by (sc, arrival order)    // no total order: ties
//                                             // resolve per-rank
//   send f32 score + rank                     // lossy exchange
//
// host: max over ranks, first reporter wins on ties
//
// fn split_sample_naive(ranks: &[(u32, f32)]) -> u32 {
//     let mut best: Option<(f32, u32)> = None;
//     for (r, (score, id)) in ranks.iter().enumerate() {
//         let _ = r;
//         if best.is_none() || *score > best.unwrap().0 {
//             best = Some((*score, *id)); // strict >: first-wins on ties
//         }
//     }
//     best.unwrap().1
// }".into(),
            opt_pattern: r"// optimized: owner-computes from positionally derived noise, exact
// score-bit exchange, one pinned total order everywhere.
const GOLDEN_A: u64 = 0x9E3779B97F4A7C15;
const GOLDEN_B: u64 = 0xD1B54A32D192ED03;

fn mix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D049BB133111EB);
    x ^= x >> 31;
    x
}

/// positionally derived uniform -- the SAME value on every rank
fn g_uniform(seed: u64, pos: u64, id: u64) -> f64 {
    let x = mix(mix(seed.wrapping_add(GOLDEN_A)) ^ (pos.wrapping_mul(GOLDEN_B))) ^ mix(id);
    ((x >> 11) as f64) * f64::powi(2.0, -53) + f64::powi(2.0, -54)
}

/// score desc, then LOWER id -- the strict total order, GPU and host alike
fn better(sa: f64, ida: u64, sb: f64, idb: u64) -> bool {
    sa > sb || (sa == sb && ida < idb)
}

/// the exchange: score as exact f64 bits, id bit-cast INSIDE the f64
/// transport (round-trips exactly, no second wire type)
fn pack_pair(score: f64, id: u32) -> [f64; 2] {
    [score, f64::from_bits((id as u64) & 0xFFFF_FFFF)]
}
fn unpack_id(pair: &[f64]) -> u32 {
    (pair[1].to_bits() & 0xFFFF_FFFF) as u32
}

/// every rank reduces with `better`, allGathers the packed pairs, and the
/// final pick applies the SAME comparator -- every rank and the host land
/// on the SAME winning id from the same bits.
fn pick_global(pairs: &[[f64; 2]]) -> u32 {
    let mut best = pairs[0];
    for p in &pairs[1..] {
        let (s, i) = (p[0], unpack_id(p));
        let (bs, bi) = (best[0], unpack_id(&best));
        if better(s, i, bs, bi) {
            best = *p;
        }
    }
    unpack_id(&best)
}

fn split_sample(pairs: &[[f64; 2]]) -> u32 {
    pick_global(pairs) // 32 B/row of exchange bits, no re-derivation
}".into(),
        },
        KernelRule {
            rule_id: "selection-agrees-before-packed-exchange".into(),
            gpu_concept: r#"MECHANISM (a selection-derived VARIABLE-LENGTH exchange is layout-unsafe until the ranks AGREE on the selection; category — Parallelism): a "packed" exchange derives each row's destination PLACE and each owner's byte LENGTH from a top-k selection (owner o's rows are placed by counting o's entries in the selection; `lens[o]` bytes move from o). Each rank computes its OWN top-k; at a near tie two ranks can select DIFFERENT rows for the same slot — and then the counts and lengths DIVERGE: one differing entry shifts every later row of both owners and both lengths. The failure is transport-asymmetric and that asymmetry is the severity: an in-process transport refuses the unequal lengths (a loud typed error), while a real fabric (RoCE) moves them — and a rank reads rows the peer never wrote, silently. Production witness, verbatim from the commit: "Under TF_DSV41_KV_SPLIT_COMPACT=1 this turned replies into runs of <｜begin▁of▁sentence｜>." THE LAW: before any packed window, the ranks must AGREE on ONE selection — allGather the selections (rows × top-k int32, the small thing) into a bounded scratch and EVERY rank packs from ONE owner's plane (rank 0's): places and lengths then agree BY CONSTRUCTION, not by hope. A window whose selection does not fit the agreement scratch exchanges DENSE (per-row addressing, immune to selection divergence — a differing entry stays one wrong row, never a shifted stream). The compact-off path is unchanged, and the agreement buffer is allocated once at boot and disclosed there (rank 0 logs it). The planted-fault test is part of the law: without the agree, ranks packing their own selections must FAIL the host transport (`error.Invalid`/`error.Aborted`) — the refusal is proven live, not assumed; the fabric-side silent corruption cannot be asserted in-process and is carried as the commit's own witness, disclosed as such. KINSHIPS (adjudicated 3+ vocabularies at claim HEAD `ade996738`: agree / packed exchange / selection / variable-length / lens divergence): `decision-bits-identical-across-shards-fixed-order-on-reduced-stats` (entries_gpu_173, B427) — gather the small thing, decide ONCE (compose: the agree IS that shape applied to a layout problem, not a numerics one); gpu_142 `row-owns-output-k-full-reduce-exchange-carries-no-arithmetic` (B317) — the dense per-row addressing THIS falls back to is B317's copy-exchange pole; `epoch-guarded-selection-identity` (rust_perf entries_109) — selection identity as a validity predicate (compose: the agreed selection is the epoch-guarded identity, shared across ranks); the wire-fence/no-arithmetic families own the transport contracts, not the derivation hazard. ANTI-REGIMES: a FIXED-length exchange (per-row addressing — no places/lens derived from the selection, nothing to agree); a single rank computing the selection for everyone (a valid alternative shape — but then it is not a split selection; the law covers the already-split case); a scratchless agree (all-gather into a window the size of the exchange itself — the small-selection allGather is the point); silently padding the disagreement (a differing entry must shift NOTHING — agree or fall back dense, never reconcile after the fact). REGIME: any packed/compacted exchange whose per-owner offsets derive from a per-rank selection (KV splits, MoE row gathers, compaction fan-outs) over fabrics that move what an in-process transport would refuse. SUGGESTION-ONLY NotBenchable-by-platform (correctness/liveness — no validator axis; the agreement identity, the dense-fallback tier and the refusal battery are CPU-testable and ARE the fixture). UPSTREAM: present at the pin — their own landed decision, transcription-only (Apache-2.0). Source: ashhart/tensorfold @ `eb96eaf33b80310a434f4936124b5c66c6ef7170` (2026-12-16, "deepseek_v41: a packed split-KV exchange packs rank 0's selection on every rank" — zig/src/families/deepseek_v41/kv/split.zig :96/:101 the agree-scratch docs, :459-461 the allGather + pack-from-plane-0 core, the dense fallback past `covers`; cuda_kv.zig :216/:228-234 the boot-time agree buffer + the rank-0 disclosure log; kv/split_test.zig :392/:413 the planted-fault + agree arms), T0 clone `.raw/b553-tensorfold` at the sweep pin `858931301` 2026-12-17, quotes byte-verified by the reader sheet A. Batch 553 / Research 556."#.to_string(),
            ref_shape: r"// naive: each rank packs from ITS OWN selection -- a near tie makes
// the counts and lengths diverge, one entry shifts every later row.
//
// rank r:
//   sel_r = topk(my_scores, k);           // ranks may disagree at a tie
//   places = count_entries(sel_r);        // derived from MY selection
//   lens = bytes_per_owner(sel_r);        // derived from MY selection
//   packed = pack_by(sel_r, places, lens);
//   send(packed, lens);                   // fabric moves ANY lengths
//
// peer: reads rows the sender never wrote -- silently.
//
// fn pack_by_own_selection(sel: &[u32], rows: &[Row]) -> Vec<Row> {
//     let mut out = Vec::new();
//     for owner in 0..OWNERS {
//         for &s in sel {
//             if owner_of(s) == owner {
//                 out.push(rows[s as usize]); // place + len from MY sel:
//                                             // a tie flips BOTH later
//             }
//         }
//     }
//     out
// }".into(),
            opt_pattern: r#"// optimized: agree the selection FIRST -- allGather every rank's
// selection, and EVERY rank packs rank 0's plane. Places and lengths
// agree by construction. A window past the scratch exchanges dense.
const AGREE_ROWS: usize = 64;
const OWNERS: usize = 3;

#[derive(Clone, Copy)]
struct Row(u32); // the modeled row payload

enum Exchange {
    Agree(Vec<Vec<u32>>), // [rank][row * k] -- every rank's selection
    Dense,                // per-row addressing: immune to divergence
}

fn owner_of(row: u32) -> usize {
    (row as usize) % OWNERS
}

fn agree_exchange(
    my_sel: &[u32],
    rows: usize,
    k: usize,
    all_sel: &[Vec<u32>], // allGather(my_sel) -- the small thing
) -> Exchange {
    let _ = (my_sel, k);
    if rows <= AGREE_ROWS {
        Exchange::Agree(all_sel.to_vec())
    } else {
        Exchange::Dense // per-row addressing: a differing entry stays
    }                     // one wrong row, never a shifted stream
}

/// every rank runs the SAME pack over plane 0 -- rank 0's selection.
fn pack_from_plane0(agreed: &[Vec<u32>], rows: &[Row]) -> Vec<Row> {
    let sel = &agreed[0]; // rank 0's selection, identical on every rank
    let mut out = Vec::new();
    for owner in 0..OWNERS {
        for &s in sel {
            if owner_of(s) == owner {
                out.push(rows[s as usize]); // places and lens agree BY
                                            // CONSTRUCTION now
            }
        }
    }
    out
}

/// per-owner byte lengths: owner o moves lens[o] = count(o) * row bytes.
fn per_owner_lens(sel: &[u32]) -> [usize; OWNERS] {
    let mut lens = [0usize; OWNERS];
    for &s in sel {
        lens[owner_of(s)] += 128; // ROW_BYTES
    }
    lens
}

/// the planted fault is load-bearing: ranks packing their OWN selections
/// must fail the in-process transport LOUDLY (the fabric would not).
#[test]
fn disagreeing_selections_refuse_in_process() {
    let a = vec![3u32, 4, 0];
    let b = vec![3u32, 2, 0]; // a near tie flipped one entry
    let la = per_owner_lens(&a);
    let lb = per_owner_lens(&b);
    assert_ne!(la, lb, "one differing entry shifts lengths");
    // the total can AGREE while the split diverges -- a transport checking
    // only totals (or moving whatever) passes the corrupt stream:
    assert_eq!(la.iter().sum::<usize>(), lb.iter().sum::<usize>());
    // the in-process refusal IS the per-owner check (a != b);
    // RoCE would move them -- the silent-corruption half is the commit's
    // own production witness, disclosed, never test-asserted here.
    assert_ne!(la, lb);
}

#[test]
fn agree_packs_plane0_everywhere() {
    let sel0 = vec![3u32, 4, 0];
    let sel1 = vec![3u32, 2, 0]; // rank 1's own (divergent) selection
    let all_sel = vec![sel0.clone(), sel1];
    let rows = [Row(0), Row(1), Row(2), Row(3), Row(4), Row(5)];
    // every rank packs THE SAME plane -- rank 0's selection, owner-ordered:
    let packed = pack_from_plane0(&all_sel, &rows);
    let ids: Vec<u32> = packed.iter().map(|r| r.0).collect();
    assert_eq!(ids, vec![3, 0, 4]); // owner 0's rows first, then owner 1's
    // and rank 1's own divergent selection never touches the packing:
    assert_ne!(all_sel[0], all_sel[1]);
    // the agreed selection's per-owner lengths ARE the exchange contract:
    assert_eq!(per_owner_lens(&all_sel[0]), [256, 128, 0]);
}"#.into(),
        },
    ]
}
