//! Batch 468 — the `MFlashKV` `rust_perf` mini-batch (Plan 447; Research
//! 481). THREE rules, `entries_136`, all from ONE source:
//!
//! MiniMax-AI/MFlashKV @ `d9abc9d4d152347b2ddcc4bfca6352596f69c326`
//! (MIT, © 2026 MiniMax-AI — GPU-initiated NVMe-over-RDMA transport for
//! sparse-attention KV serving; the serving companion to
//! arXiv:2606.13392). ⚠ NAME-MISLEAD: "`FlashKV`" is flash STORAGE
//! transport (NVMe-over-RDMA), NOT KV compression — grep
//! `nvme-over-rdma` / `gpu-initiated-storage`. T0 shallow clone at
//! `.raw/mflashkv447` 2026-12-08: HEAD == pin EXACT, no drift, no
//! re-pin. The CODE quotes live in `src/cuda/rdma.cuh` +
//! `src/cuda/batch.cuh` + `API_IOLINK.md`, byte-verified at the clone;
//! the PAPER quotes (R2/R3) live in the IN-REPO
//! `docs/MFlashKV-MiniMax.pdf` (sha256 294c3d5abba986c48e8318b8e4dc74e7…,
//! `MiniMax` + PKU + UCAS), byte-verified via pdftotext of that exact
//! file — the PDF at the pin IS the quote authority.
//!
//! R1 `ordering-read-then-fenced-ring` (io, the LEAD — the T3
//! pre-registered demotion test EXECUTED and NOT fired: the model
//! harness distinguishes the arms on the completions-per-publish count
//! axis AND the fence tamper on the hazard axis (`f468_r1e`), so the
//! rule carries a `bench_spec` on the round-trips-per-publish axis), R2
//! `exact-lru-headroom-no-pins` (caching, suggestion-only), R3
//! `warm-cache-from-selection-union` (caching REGIME form,
//! suggestion-only). FIVE count-neutral faces recorded in-notes on
//! their owners: completion-collapse → `gpu_62`
//! `in-order-pipe-credit-release-completion-collapse` (R1's notes);
//! contiguous-write coalescing → `entries_131`
//! `copy-plan-coalesces-contiguous-regions` (R1's notes);
//! generation-bump lazy invalidation → `entries_130`
//! `generation-token-invalidates-stale-async-results` + `entries_56`
//! `generation-counter-stale-timer-invalidation` (R2's notes);
//! reject-before-post feasibility → the `entries_99/B274`
//! admission-before-work genus (R1's notes); device-side graph params
//! → `entries_gpu_01` `cuda-graph-scalar-via-device-pointer` (R1's
//! notes).
//!
//! The source ships NO unit tests (hardware-gated examples only —
//! `examples/cuda/{read,write}.cc` run the graph path end-to-end); the
//! paper's own ablations are the upstream pinning evidence for R2/R3
//! (Figure 10: the four exact-LRU pooling scopes; Figure 11: the
//! warm-up strategy comparison — both read before authoring). NOTHING
//! INVENTED — every quote read at the clone at the pin.

use crate::domains::rust_perf::PerfRule;

#[cfg(feature = "rust_perf_bench")]
fn ordering_read_ring_bench_spec() -> crate::domains::rust_perf::bench::BenchSpec {
    crate::domains::rust_perf::bench::BenchSpec {
        sizes: vec![256, 1_024, 4_096, 16_384],
        harness: r#"
// The completions-per-publish axis (Plan 447 T3): the split publish
// (submit -> await -> ring) pays TWO completion round trips per publish
// while the chained publish (payloads -> value-unused ordering read ->
// fenced doorbell, ONE work chain) pays ONE — a single completion
// retires the whole chain. Both arms move the same payload bytes per
// publish (PAYLOADS blocks). The round trip is modelled as a real
// poll-spin of ROUND_TRIP iterations (the await IS a poll loop) — the
// constant is conservative vs the real us-class PCIe round trip against
// a ~ns-class local append by 1-2 orders (disclosed: the source's own
// 3.4x is NEVER this cell — the axis here is the modelled round-trip
// count). Alloc-free by construction (Cell + locals; no Vec growth).
const PAYLOADS: u32 = 8;
const ROUND_TRIP_ITERS: u64 = 64;

pub struct Input {
    publishes: usize,
    sink: std::cell::Cell<u64>,
}

pub fn make_input(n: usize) -> Input {
    Input {
        publishes: n,
        sink: std::cell::Cell::new(0),
    }
}

#[inline]
fn payload_work(sink: &std::cell::Cell<u64>, i: u32) {
    sink.set(std::hint::black_box(sink.get()).wrapping_add(std::hint::black_box(i as u64)));
}

#[inline]
fn completion_round_trip(sink: &std::cell::Cell<u64>) {
    // The modelled poll spin: one completion round trip. A real poll
    // loop iterating until the completion lands — each iteration
    // re-reads the completion flag it cannot predict (black_box keeps
    // the dependency chain irreducible, the absent-work defence — the
    // unreduced form was folded to a closed form at -O and measured
    // absent work). The split form pays this TWICE per publish; the
    // chain ONCE.
    let mut state = std::hint::black_box(0x9E37_79B9_7F4A_7C15u64);
    for i in 0..ROUND_TRIP_ITERS {
        let observed = std::hint::black_box(state);
        state = observed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(std::hint::black_box(i).wrapping_add(0xB468));
    }
    sink.set(std::hint::black_box(sink.get()).wrapping_add(std::hint::black_box(state)));
}

pub fn run_buggy(input: &Input) {
    // The split form: per publish, submit PAYLOADS writes, AWAIT (one
    // round trip), then post the doorbell separately and wait again.
    for _ in 0..input.publishes {
        for i in 0..PAYLOADS {
            payload_work(&input.sink, i);
        }
        completion_round_trip(&input.sink); // the await
        payload_work(&input.sink, PAYLOADS); // the doorbell write
        completion_round_trip(&input.sink); // the ring's own completion
    }
}

pub fn run_fixed(input: &Input) {
    // The chained form: payloads -> ordering read (value unused) ->
    // fenced doorbell, ONE chain; ONE completion retires it.
    for _ in 0..input.publishes {
        for i in 0..PAYLOADS {
            payload_work(&input.sink, i);
        }
        payload_work(&input.sink, PAYLOADS); // the ordering read (value unused)
        payload_work(&input.sink, PAYLOADS.wrapping_add(1)); // the fenced doorbell
        completion_round_trip(&input.sink); // the chain's ONE completion
    }
}
"#
        .to_string(),
    }
}

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b468_rules() -> Vec<PerfRule> {
    vec![
        // ── R1 — the ordering read then the fenced ring, ONE chain. ────
        PerfRule {
            rule_id: "ordering-read-then-fenced-ring".to_string(),
            name: "a publish whose ordering contract is VISIBILITY-ONLY is submitted as ONE work chain — payload writes, a small VALUE-UNUSED ordering read into private scratch, then a FENCED ring/doorbell write — so one completion retires the whole chain; never submit, await, then ring as a separate posted op (two round trips per publish), and never chain at all when the read's VALUE gates what follows (that ordering is value-dependent and needs the await)".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE DEFECT: the publish path splits into two sequential round
// trips — submit the payload writes, AWAIT their completions, then
// ring the doorbell as a separately posted op. The await's completions
// are never READ; they only gate the ring, which the transport's own
// ordering (chain + fence) could have provided in one submission.
#![allow(dead_code)]

#[derive(Clone, Copy)]
enum Op {
    PayloadWrite { bytes: u32 },
    Doorbell,
}

struct QueueBuggy {
    posted: Vec<Op>,
    round_trips: u32,
}

impl QueueBuggy {
    /// One publish: two round trips — the await, then the ring.
    fn publish(&mut self, payloads: u32, bytes_per_payload: u32) {
        for i in 0..payloads {
            self.posted.push(Op::PayloadWrite { bytes: bytes_per_payload });
        }
        self.round_trips += 1; // round trip 1: the await (completions unread)
        self.posted.clear();
        self.posted.push(Op::Doorbell);
        self.round_trips += 1; // round trip 2: the separately posted ring
        self.posted.clear();
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: ONE chained submission — payload writes, a small
// VALUE-UNUSED ordering read into private scratch (the PCIe ordering
// probe), then a FENCED doorbell write. One completion retires the
// whole chain; the fence is what orders the doorbell behind the
// payloads on the device. Value-dependent orderings still await.
#![allow(dead_code)]

#[derive(Clone, Copy)]
enum Op {
    PayloadWrite { bytes: u32 },
    /// A small readback into private scratch; the VALUE is unused.
    OrderingRead,
    Doorbell { fence: bool },
}

struct QueueChained {
    chain: Vec<Op>,
    round_trips: u32,
}

impl QueueChained {
    /// One publish: one chain, one completion.
    fn publish(&mut self, payloads: u32, bytes_per_payload: u32, value_used: bool) -> Result<(), &'static str> {
        for i in 0..payloads {
            self.chain.push(Op::PayloadWrite { bytes: bytes_per_payload });
        }
        if value_used {
            self.chain.clear();
            // The two-regime clause: the follow-on reads the value —
            // the chain is illegal; await instead.
            return Err("value-dependent ordering requires an await, never a chain");
        }
        self.chain.push(Op::OrderingRead); // the value-unused ordering probe
        self.chain.push(Op::Doorbell { fence: true }); // the FENCED ring
        self.round_trips += 1; // ONE completion retires the chain
        self.chain.clear();
        Ok(())
    }
}"#
            .to_string(),
            context_notes: Some("GRADE: BENCHABLE — MEASURED ParetoDominant 4/0/0 TWO-RUN stable on the completions-per-publish count axis (m3, AC Power, powermode 2 high, load 2.87-8.15 disclosed — a contended box; the axis is count-dominated, the band 1.69-1.87x at 256/1024/4096/16384 publishes of 8-block batches; allocs 0→0 deterministic both runs; the validator cell = the batch468_ordering_read_ring_goat_cell test). The G0 absent-work defence is load-bearing and RECORDed: the first harness folded the whole workload to a closed form at -O (42 ns for 16384 publishes = absent work, the timed-region-guard class) — the poll spin is black_boxed PER ITERATION (each iteration re-reads the completion flag it cannot predict — what a real poll loop does) and the arms measure real work; a 1.00-Tie verdict from an unproven harness is the demotion trigger, not a result. Plan 447 T3's pre-registered demotion test EXECUTED, NOT fired: the model harness distinguishes the arms at every payload count — 1 chain + 1 completion vs 2 round trips — AND distinguishes the fence tamper on the hazard axis; the deliberately-blind waits-only control cannot see the fence, so the hazard axis is load-bearing and present (fixtures f468_r1e records the verdict). The source's own 3.4x is decision content — NEVER this cell. SOURCE: MiniMax-AI/MFlashKV @ d9abc9d4d152347b2ddcc4bfca6352596f69c326 (MIT; T0 shallow clone 2026-12-08 at .raw/mflashkv447: HEAD == pin EXACT, no drift; ⚠ name-mislead: flash STORAGE transport, NOT KV compression). THE LAW, verbatim at the pin (src/cuda/rdma.cuh:155-159, the publish_nvme_sq module comment): 'Queue SQ publication without waiting on the GPU. Ordered target MRs and their peer-DMA visibility contract are still required: the small Read is the PCIe ordering round trip, and the fenced doorbell waits for it on NIC. No success CQE is requested here. The first finish publication ends in a signaled WQE and retires this entire chain, including any unsignaled error.' The body (rdma.cuh:160-173) shows the shape: two payload enqueues (signal=false) splitting at the ring wrap, the ordering read 'enqueue(q, L, false, q->remote.memory.sq, last_off, &backend->ordering_scratch, backend->lkey, sizeof(backend->ordering_scratch), false)' (a READ of the SQ's last entry into private scratch — the value is never consumed), then 'enqueue(q, L, true, q->remote.memory.sqdb, 0, ..., 4, false, true)' (the doorbell write, signal=false, fence=TRUE), then ring(). The unsignaled-WQE law (rdma.cuh:48-49): 'signal=false posts an unsignaled WQE (a CQE is generated only on error); the caller retires it with the signaled WQE that ends the window.' THE ATOM: an ordering requirement that needs only VISIBILITY (nothing consumes the read's value) is satisfiable by the transport's own ordering machinery — a linked chain whose final write is fenced — and paying an await round trip for it converts one completion per publish into two; but the SAME read whose VALUE gates what follows is a data dependency no fence provides — the two-regime clause is load-bearing and its violation is a correctness bug, not a tuning choice. RUST SHAPE: io_uring IOSQE_IO_LINK chains (the linked SQEs retire as one; the final SQE carries IOSQE_IO_FENCE / drain semantics), or any submission API with ordered chains + a fenced final op; the ordering probe reads into private scratch, never into a branch condition. REGIME: storage/transport publish paths with visibility-only ordering contracts (NVMe/doorbell submissions, write-combined register publish, any queue-pair ring where a fence exists); batched block I/O where the completion count per publish is the cost. ANTI-REGIMES: value-dependent ordering (the read's value branches — await, never chain); transports with no fence primitive (the await is the ONLY ordering — the split form is forced, and the rule degrades to 'prefer transports with fenced rings'); engines where the await's completion IS consumed (it is not an ordering probe there). MEASURED LAW: the modeled completions-per-publish axis (fixtures + the bench_spec: the split form pays 2 round trips per publish at every size; the chained form pays 1 + the fence's ordering work). The source's own 3.4x (GPU-initiated doorbell publication vs the host round trip) is decision content — NEVER this cell. FIVE count-neutral faces recorded here (all on their OWNERS, never new rules): (1) COMPLETION-COLLAPSE → entries_gpu_62 in-order-pipe-credit-release-completion-collapse — the second engine of the collapse law: 'The first finish publication ends in a signaled WQE and retires this entire chain, including any unsignaled error' (rdma.cuh:158-159) — one completion covers every unsignaled WQE in the chain; completions scale with CHAINS, not ops, the same law gpu_62 states for on-device in-order pipes ('One completion covers both scale loads on the same queue'); (2) CONTIGUOUS-WRITE COALESCING → entries_131 copy-plan-coalesces-contiguous-regions — submit_wave's contiguity probe (src/cuda/batch.cuh:36-38: 'contiguous &= req[i].lkey == req[0].lkey && uintptr_t(req[i].address) - uintptr_t(req[0].address) == uint64_t(i) * kBlockBytes') collapses a contiguous block run into ONE write of n * kBlockBytes (batch.cuh:52-53) instead of scatter_pages(n), and publish_nvme_sq's SQ payload itself splits only at the ring wrap ('if (count > first) enqueue(... sq + first * 64 ...)') — the same both-sides-contiguous collapse in a transport wire; (3) GENERATION-BUMP LAZY INVALIDATION → entries_130 generation-token-invalidates-stale-async-results + entries_56 generation-counter-stale-timer-invalidation — the paper's §6.2: 'Each cached block records its history's generation; freeing a history increments that counter, invalidating all its blocks in O(1) as their slots age out at the cold end' — the O(1) lazy invalidation by generation bump, the entries_130/56 law in a third engine; (4) REJECT-BEFORE-POST FEASIBILITY → the entries_99 prepare-fallible-metadata-then-commit-without-allocation / B274 admission-before-work genus — submit_wave counts the chain's EXACT WQE requirement BEFORE posting ('const uint32_t required = sq_writes + 2 + cq_reads + (contiguous ? 1 : scatter_blocks(n));' batch.cuh:48, the +2 being the ordering read and the doorbell) and refuses when 'required + q->state.nic.sq_pending_blocks > min(uint32_t(nic.sq_wqe_num), nic.cq_sq.cqe_num)' (batch.cuh:49-50), with the contract comment 'On rejection no command or payload has been posted' (batch.cuh:28-29) — feasibility priced per-submit-shape before any post, the genus's transport instance; (5) DEVICE-SIDE GRAPH PARAMS → entries_gpu_01 cuda-graph-scalar-via-device-pointer — the batch API takes the request count as a DEVICE scalar ('RequestView { items, count: Device scalar, stable from submit through finish, capacity }', include/mflashkv/batch.hpp:31-35; API_IOLINK.md:20 'd_count points to one device-side uint32_t per link') so 'A CUDA Graph or ACL graph can replay the same pair with different requests and counts. Update the device inputs before replay.' (API_IOLINK.md:24) — the captured-graph scalar lives in device memory, updated before launch, never baked into the capture. DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies per axis: doorbell|ring|publish / fence|ordering|barrier / io_link|linked-sqe|chain|iosqe|uring): ZERO owner of the submission-chain axis — entries_05 write-verify-readback-before-publish is the VALUE-CHECKED readback pole (its readback is an independent-reader hash comparison gating a rename publish; THIS read's value is deliberately UNUSED, the probe's whole point) — compose cite, opposite poles; entries_128 store-fence-keys-on-write-candidate-superset owns the fence KEYING completeness law (which paths a safety fence must enumerate) — THIS owns fence PLACEMENT in a submission chain — compose; entries_118 sq-overflow-lane-drains-before-next-submit owns the io_uring SQ overflow drain discipline (when the SQ ring itself is full) — THIS owns the chain shape WITHIN one submission — compose; the kernel_opt fence family (gpu_124 host-context-mirror-fenced-drain-avoidance, gpu_82 staggered-segments-two-queue-fences, gpu_138 page-reuse-fenced-behind-reader-completion, gpu_14 in-place-write-through-input-emits-fence-consumer) is all ON-DEVICE (no submission chain, no publish) — the Research-481 ledger rows stand, one line each: gpu_124 drains a host mirror behind a fence (no publish), gpu_82 fences two on-device queues (no ordering readback), gpu_138 fences REUSE behind a completion (not a publish behind a read), gpu_14 emits a producer/consumer fence through an input (no single chain); B272 proxy-causality-fence-elision is the fence-ELISION opposite move (elide a fence causality proves absent; THIS ADDS the fence the visibility contract requires) — compose both directions. T0b PINNING TESTS: the source ships NO unit tests (examples/cuda/{read,write}.cc exercise the graph path on hardware; examples/ascend/{read,write}.cc the UDMA path) — the publish path's pinning evidence is the paper's own transport section (§7) and the in-source comment contract quoted above; the two-regime clause's evidence is rdma.cuh's own await_nivme/finish path (the value-consuming consumers await; only publish_nvme_sq chains). UPSTREAM: present at the pin — decision content only, never a PR (the transport is DOCA GPUNetIO CUDA; the Rust shape is io_uring-linked). Fixture: b468_perf_fixtures.rs f468_r1a-r1e (the chained publish 1-completion hazard-clean, the split form 2 round trips, the two-regime refusal + the legal await form, the unfenced tamper, the T3 demotion control). Plan 447 / Research 481. Batch 468.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: Some(ordering_read_ring_bench_spec()),
        },
        // ── R2 — exact recency + reserved headroom replace per-slot pins.
        PerfRule {
            rule_id: "exact-lru-headroom-no-pins".to_string(),
            name: "in-flight and planned cache entries are protected by EXACT recency plus a reserved worst-case headroom — every plan moves its claims to the hot end and the pool reserves room for the worst cases, so cold-end eviction structurally cannot reach them and no per-slot pin bookkeeping exists (nothing to leak when a plan falls through); never pin each slot individually — the pins leak on every unguarded exit and cost two bookkeeping ops per block per plan".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: in-flight blocks are protected by pinning each slot
// individually — bookkeeping per block per plan, and the plan's
// fall-through exit never unpins, so the pins leak and the slots are
// permanently unevictable.
#![allow(dead_code)]

use std::collections::HashSet;

struct PinnedPool {
    evictable: Vec<u64>, // cold end first
    pinned: HashSet<u64>,
}

impl PinnedPool {
    /// One plan: pin every slot it touches... and leak them all.
    fn plan(&mut self, working_set: &[u64]) {
        for &b in working_set {
            self.pinned.insert(b); // the pin...
            // ...and NO exit path unpins: a dropped plan leaks every pin.
        }
    }

    /// Eviction scans past pinned slots — per-slot checks every time.
    fn evict(&mut self, want: usize) -> Vec<u64> {
        let mut taken = Vec::new();
        self.evictable.retain(|b| {
            if taken.len() < want && !self.pinned.contains(b) {
                taken.push(*b);
                false
            } else {
                true
            }
        });
        taken
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: reserve headroom for the worst cases and keep recency
// EXACT — every plan moves its claims to the hot end, so cold-end
// eviction structurally cannot reach them. No pin bookkeeping exists
// at all: nothing to leak, nothing to scan past.
#![allow(dead_code)]

use std::collections::VecDeque;

struct HeadroomPool {
    /// cold front → hot back.
    lru: VecDeque<u64>,
    /// Reserved worst-case room the cold end never crosses.
    headroom: usize,
}

impl HeadroomPool {
    /// One plan: the claim IS the protection (moved hot), zero pins.
    fn plan(&mut self, working_set: &[u64]) {
        debug_assert!(working_set.len() <= self.headroom);
        for &b in working_set {
            if let Some(pos) = self.lru.iter().position(|&x| x == b) {
                self.lru.remove(pos);
            }
            self.lru.push_back(b); // exact recency: the claim reads hot
        }
    }

    /// Eviction stops at the reserve line — a blind pop, no per-slot
    /// checks: the line's cold side always holds finished victims.
    fn evict(&mut self, want: usize) -> Vec<u64> {
        let mut taken = Vec::new();
        while taken.len() < want && self.lru.len() > self.headroom {
            if let Some(b) = self.lru.pop_front() {
                taken.push(b);
            }
        }
        taken
    }
}"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (correctness-of-protection class — the deciding defect is the leaked pin making slots permanently unevictable; a CPU validator cannot host an eviction-reachability model; the dial9/Batch-136 annotation class, not a demotion). SOURCE: MiniMax-AI/MFlashKV @ d9abc9d4d152347b2ddcc4bfca6352596f69c326 (MIT; T0 clone HEAD == pin EXACT 2026-12-08; the paper in-repo docs/MFlashKV-MiniMax.pdf sha256 294c3d5abba986c48e8318b8e4dc74e7… IS the quote authority). THE LAW, verbatim from the paper §6.2 (the Design subsection): 'Blocks being read or awaiting attention stay in the chain, protected by exact recency order: each plan moves its blocks to the hot end, and the pool reserves room for two layers' worst-case working sets, so cold-end eviction cannot reach them and needs no per-slot check.' The mechanism's frame (§6.2): 'MFlashKV places all HBM left on a decode GPU after weights, runtime buffers, the compressed index, and layers 0-1's KV into one exact-LRU pool shared by all offloaded layers and requests, with no partitions.' + the exactness prerequisite: 'Exactness is what makes eviction safe without per-slot pins (below), but a per-slot linked list over millions of slots is pointer chasing.' THE ATOM: a pin is per-slot STATE that must be maintained on every path — the protection exists only while the bookkeeping is correct, and an unguarded plan exit leaks it (the slot is unevictable forever, the pool wedges); exact recency + a reserved worst-case bound convert the same guarantee into STRUCTURE — the claim's position in the order IS the protection, the reserve line IS the bound, and both survive every exit path because they are not written per-block at all. The count axis is real and recorded as decision content: the pinned form pays a bookkeeping op per block per plan plus a scan-past per eviction (fixtures f468_r2c), the headroom form pays zero — but the deciding defect is the leak, not the cost, so the rule stays suggestion-only. REGIME: shared LRU pools with transient in-flight/planned entries whose lifetime spans several plans (KV block pools, buffer pools, connection caches, any pool where a consumer's working set must survive other consumers' evictions). ANTI-REGIMES: pools where entries are evictable the moment they are created (no in-flight window); single-owner pools (no other consumer's eviction to survive — the reserve would just be dead capacity); hard real-time bounds on pool occupancy (the reserve caps usable capacity by construction — capacity-starved pools cannot afford the reserve). FACE (count-neutral, recorded on its OWNERS): the paper §6.2's generation law — 'Each cached block records its history's generation; freeing a history increments that counter, invalidating all its blocks in O(1) as their slots age out at the cold end.' — is the THIRD engine of entries_130 generation-token-invalidates-stale-async-results + entries_56 generation-counter-stale-timer-invalidation (the bump-invalidates-lazily family: one counter increment retires every member; the members die on their own check, never an explicit sweep). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies: pin|headroom|lru / recency|hot end / reserve|worst case): entries_05 prefault-admission-keyed-to-ram-headroom + entries_119 memory-headroom-cgroup-honest-not-host-counter own the RAM-ADMISSION axis (whether to fault eagerly by available memory) — THIS owns the cache-PROTECTION axis (how in-flight entries survive eviction) — the Research-481 ledger rows stand, compose cite; entries_58 mtime-encoded-lru-recency-persistence owns recency PERSISTENCE across restarts (encoding recency in the mtime) — THIS owns recency as PROTECTION within a live pool — compose; entries_54 tier-hit-refreshes-lru-recency-at-owning-tier owns the refresh-at-owning-tier law — THIS owns the claim-moves-hot law — compose (both are exact-recency disciplines, different axes); B461 evict-running-request-tail-first-protect-prefix is the ADJACENT pole (eviction ORDER protection by prefix-aware victim choice; THIS protects by reserve structure, no victim choice at all) — compose; B345/B327's token/bounded-admission family owns ADMISSION, not protection. T0b PINNING TESTS: the source ships no unit tests; the paper's own ablation is the pinning evidence — Figure 10 (per-layer hit rate under four exact-LRU pooling scopes vs an infinite cache at Q = 32K) is the evidence that the ONE-POOL-NO-PARTITIONS posture holds hit rate; the reserve clause is the paper's own correctness argument (§6.2, quoted above). UPSTREAM: present at the pin (the HBM pool is serving-side; the Rust shape is any LRU with a reserve line). Fixture: b468_perf_fixtures.rs f468_r2a-r2d (the headroom protects under aggressive eviction, exact recency across plans, the pin bookkeeping growth + leak, the no-reserve tamper). Plan 447 / Research 481. Batch 468.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R3 — the warm cache seeded from the selection union. ───────
        PerfRule {
            rule_id: "warm-cache-from-selection-union".to_string(),
            name: "at a COLD session handoff, seed the cache from the union of blocks the last N tokens/steps SELECTED, N scaled to the preload budget (the cap binds, never a fixed token count), instead of seeding cold or from the recent contiguous tail — the selections find salient blocks wherever they lie; the seeder is a cold-boundary lane only and a warm cache is never re-seeded".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// THE DEFECT: the handoff starts the decode cache COLD (or seeds it
// from the recent contiguous tail), so the first steps miss nearly
// every selected block and read several times a steady-state step;
// the selections the producer JUST computed were thrown away.
#![allow(dead_code)]

use std::collections::HashSet;

struct Handoff {
    cache: HashSet<u64>,
}

impl Handoff {
    /// Seed with the most recent contiguous blocks, capped — salient
    /// blocks can lie anywhere in the history.
    fn handoff(&mut self, tail_blocks: &[u64], budget: usize) {
        self.cache = tail_blocks.iter().rev().take(budget).copied().collect();
    }
}"#
            .to_string(),
            fixed_code: r#"// THE FIX: the union of blocks the last N tokens SELECTED, N scaled
// to the preload budget; the seeder runs at the cold boundary only.
#![allow(dead_code)]

use std::collections::HashSet;

struct Handoff {
    cache: HashSet<u64>,
    warm: bool,
}

/// Per-step selection records the producer already holds.
struct Step {
    selected: Vec<u64>,
}

impl Handoff {
    fn handoff(&mut self, history: &[Step], budget: usize) {
        if self.warm {
            return; // REGIME: the cold boundary only — never re-seed warm.
        }
        self.cache = HashSet::new();
        'outer: for step in history.iter().rev() {
            for &b in &step.selected {
                if self.cache.len() >= budget {
                    break 'outer; // the budget scales N, never a constant
                }
                self.cache.insert(b);
            }
        }
        self.warm = true;
    }
}"#
            .to_string(),
            context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain, written as a REGIME (serving-outcome class — the deciding axis is the step-1 hit rate of a serving tier; no CPU validator hosts it; the dial9/Batch-136 annotation class, not a demotion). SOURCE: MiniMax-AI/MFlashKV @ d9abc9d4d152347b2ddcc4bfca6352596f69c326 (MIT; T0 clone HEAD == pin EXACT 2026-12-08; paper docs/MFlashKV-MiniMax.pdf sha256 294c3d5abba986c48e8318b8e4dc74e7… IS the quote authority). THE LAW, verbatim from the paper §6.3 (the Design subsection): 'Let 𝐿ext count the prompt tokens that prefill computes rather than reuses from the prefix cache. MFlashKV warms the cache with the blocks selected by the last min(𝐿ext, 512) prompt tokens, capped at the per-layer quota (2,048 blocks at 𝑄 = 32K); a 1,024-token tail adds under 0.4 percentage points of step-1 hit rate under this cap.' + the mechanism: 'A per-layer kernel records, for each block, the last such token that selected it (atomicMax), and prefill keeps the most recently selected blocks.' + the REGIME: 'Before the request joins a decode batch, prefill writes them from its HBM over RDMA into slots lent from the cold end of the decode GPU's pool. Between two decode steps, decode installs the blocks at the hot end, deduplicates blocks that other requests already cache, and returns unused or stale slots to the cold end.' + the short-tail clause: 'When 𝐿ext is short, as after a brief follow-up or tool output, prefill uses whatever tail it has, so selections over cached prefixes need never be stored or recomputed.' THE MEASURED BASIS (decision content, NEVER the trigger): the paper §6.3's comparison at Q = 32K — random historical blocks 'barely help (18% on step 1 even when filling the entire cache)'; the most recent contiguous KV 'a 16K-token tail hits 40% at step 1 ... and filling all 32K tokens reaches only 49%'; the union of blocks selected by prefill's last x tokens 'at about the same preload volume as 16K recent KV, the 64-token union doubles the step-1 hit rate to 74% ... and the 512-token union—capped to 512 MiB, less than 32K recent KV—reaches 84% on step 1 and 90% on step 2'; 'Even a 16-token tail raises the step-1 hit rate to 61%—well above filling all 32K tokens with recent KV (49%) at under a quarter of the preload volume.' THE ATOM: a selection record IS a salience map — the producer computed which blocks matter; the recent tail is salience-blind contiguity; seeding from the union of recent selections carries the producer's knowledge across the handoff for a fraction of the bytes, and the budget-scaling (N = min(N_ext, until the cap binds)) is what keeps the preload priced. REGIME: cold handoffs between a producing phase and a consuming phase over a block-addressed cache (session handoffs, process restarts with a selection journal, tier migrations where the producer's access pattern is recorded). ANTI-REGIMES: warm caches (never re-seed — the REGIME clause; the seeder is a cold-boundary lane); producers with no selection records (nothing to union — the recent tail or plain cold start is the honest fallback); caches whose next access pattern is uncorrelated with the recorded selections (the union degenerates to random). DEDUP (live greps at HEAD 2026-12-08, 3+ vocabularies: warm|preload|prefetch|seed / selection|union|salien / handoff|cold start): entries_121 adaptive-read-ahead-window-miss-driven-grow-shrink owns the MISS-DRIVEN WINDOW SIZING axis (grow/shrink a read-ahead window from observed misses at serve time) — THIS seeds ONCE at a handoff from RECORDED selections, no feedback loop — compose; entries_05's warm-cache notes (parallel-disjoint-pread: 'warm cache hides the cost' — the anti-regime disclosure) is a measurement note, not an owner; entries_05 prefault-admission-keyed-to-ram-headroom owns the EAGER-FAULT ADMISSION axis — THIS owns WHAT to preload, not WHETHER to fault eagerly — compose; gpu_156 dry-pass-icache-warm-before-real is the INSTRUCTION-cache warm arm (a dry pass to warm icache) — a different medium and a different seeding source (the real execution, not recorded selections) — compose; B461 evict-running-request-tail-first-protect-prefix + R2 exact-lru-headroom-no-pins own what happens AFTER the seed lands (protection/eviction) — compose; NO owner of handoff seeding from selection unions — CLEAN (the family seed: this is the corpus's first cache-seeding law). T0b PINNING TESTS: the source ships no unit tests; Figure 11 of the paper (hit-rate ramp + step-1 vs preload cost, the x-sweep from 1 to 1,024) IS the pinning evidence — read before authoring; the fixtures reconstruct the comparison structurally (union vs recent vs random at the same budget on a scattered-salience history, f468_r3a/r3d). UPSTREAM: present at the pin (the seeder is prefill-side over RDMA; the Rust shape is any recorded-selection journal + a cold-boundary installer). Fixture: b468_perf_fixtures.rs f468_r3a-r3d (the union beats recent at the same budget, the budget scales N, the warm pass-through, the recent-tail tamper). Plan 447 / Research 481. Batch 468.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
