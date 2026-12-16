//! Batch 541 — the Lachesis PTX-semantics transcription batch (`entries_gpu_211`;
//! Plan 540; Research 540 is the controlling record, verdict AGREE r1 session
//! `1d9bb20c-f86c-486c-9758-45b2b7b27dc8`, closing `47f2d93d-7648-4d4f-9e89-62c37eb6d7a1`).
//! Sources (POST-ONLY + repo pins): p-b-p-b.github.io/blog/2026/lachesis-part-1/ (the blog,
//! fetched live 12-16) + github.com/builtin-pb/lachesis @ `bff6b9f7802ff73a7f4776241f99f93f0fa5f50b`
//! (Apache-2.0 + per-file NOTICE; CUTLASS/FlashAttention BSD-3 + Triton MIT inside hardware/tests —
//! transcription-only), T0 clone tip==pin EXACT, the PTX ISA 9.4 manual REBUILT on-box
//! (reference/rebuild.py → ptx-isa-9.4.txt 53,835 lines, sha256 91faad997d4a14ba0f1117e59307482a78c7705
//! 0a8f8080136b5371c798a9934) — every quote verified at source. **R1 the three-way provenance split
//! carried in-rule**: each rule names spec-mandated / model-reading / hardware-observed per row.
//! **R2 the hardware scope named in-rule**: A100/H200/B300 (`sm_80/90/100`), author-reported,
//! "not re-measured in-fleet (no NVIDIA box)"; the corruption-frequency magnitudes (1-in-10, 96%, 44%,
//! 48%) are PROVENANCE, never bars. **R3 the fixtures are PROTOCOL MODELS** (Rust threads/atomics on ARM
//! model the ordering logic, never GPU behaviour — a green ARM fixture is never hardware evidence).
//! Dedup re-verified at the claim HEAD `d961a75b` (the Research-540 compose set: `gpu_172` [the elision
//! regime + the generic-STORE pole — K1 owns the complementary generic-LOAD in-flight + arrive-semantics
//! pole], `gpu_106/gpu_141/gpu_169` [placement/lifecycle/CLC], tma-single-issuer-bulk-tile, `gpu_118`, `gpu_162`,
//! `entries_08` aa-control, `entries_116` R6, the B109/pico-R12 loud-zero class — zero owners on all three
//! laws' axes). GOAT axis EMPTY by construction (correctness/synchronization laws; the magnitudes are
//! corruption FREQUENCIES, never perf bars — the Batch-136 annotation posture).
//! Fixture: `fixtures/b541_fixtures.rs` (PROTOCOL MODELS).
//!
//! Rules: `proxy-fence-before-arrive-makes-arrive-mean-done` (K1, the B+ lead),
//! `release-scope-must-include-receiver-thread` (K2, K4 folded as its model-reading row per rider 4),
//! `copy-signal-carries-only-the-copy` (K3).

use super::KernelRule;

pub fn entries() -> Vec<KernelRule> {
    vec![
        // == K1 — the in-line-vs-done law ==
        KernelRule {
            rule_id: "proxy-fence-before-arrive-makes-arrive-mean-done".to_string(),
            gpu_concept: r#"MECHANISM (the in-line-vs-done law; category D — memory model / synchronization semantics, the arrive-semantics axis): an `mbarrier.arrive.release` makes the arriving thread's prior accesses IN LINE at the SM's single memory-ordering unit — not DONE — so a same-block consumer that observes the arrive is safe (it reaches the same unit later and waits behind them), but anything that does NOT join that line — the TMA writing shared memory directly, a peer block over the network — is ordered by the arrive only if the prior accesses are actually COMPLETE. PROVENANCE (R1 three-way): (1) spec-mandated (the PTX ISA 9.4 manual, rebuilt on-box sha256 91faad99…): S:7141–7144 (§8.8) "The release pattern makes prior operations from the current thread visible to some operations from other threads" (mbarrier.arrive.release among the forms) + S:27078–27106 (the fence.proxy block) "Value .async of the .proxykind qualifier specifies that the memory ordering is established between the async proxy and the generic proxy" and "bi-directional proxy fences take effect within a single thread... Their cross-proxy synchronizing effect composes with other forms of synchronization according to the rules of the Memory Consistency Model" + S:20838–20843 "Accessing the same memory location across multiple proxies needs a cross-proxy fence. For the async proxy, fence.proxy.async should be used to synchronize memory between generic proxy and the async proxy"; (2) model-reading (the Lachesis model + blog): the "in line, not done" interpretation is the model's own reading of the thin spec text — "So when a thread arrives, its earlier accesses may only be in line, not done. For another thread of the same block, in line is enough, because whatever that thread does after seeing the arrive reaches the same unit later and waits behind them"; (3) hardware-observed-only (author-reported, B300, "not re-measured in-fleet — no NVIDIA box"): "about one word in ten that the readers loaded came from the next tile" (~1-in-10 stale words) when a producer re-arms on the readers' arrive and the TMA refills — every rule met, the reads still stale, because the arrive protects against same-block later accesses and the TMA does not join the line. THE LAW: where a consumer outside the arrive's line-joining set (the TMA engine, a remote proxy) must never see pre-arrive accesses as complete, `fence.proxy.async` precedes the arrive — "the proxy fence, fence.proxy.async, appears to hold the thread until its accesses in line are done. An arrive after it then means 'done', not just 'in line', so even a unit outside the line can safely come after it. With the fence before the readers' arrive, no word in any of our tests came from the next tile." The complementary half of gpu_172's proxy-fence law (THAT owns the elision regime + the generic-STORE input-staleness pole; THIS owns the generic-LOAD in-flight + arrive-semantics pole — two-regime compose, adjudicated in-rule). Regime: A100/H200/B300 (sm_80/90/100), author-reported; mbarrier arrive-consumer protocols with any non-line-joining reader (TMA/remote-writer refill over an arrive-gated ring). NotBenchable here (correctness — the magnitudes are stale-read frequencies, the Batch-136 posture). Suggestion-tier. Source: the Lachesis blog (p-b-p-b.github.io/blog/2026/lachesis-part-1/) + builtin-pb/lachesis @ bff6b9f7 (Apache-2.0) — Lachesis/SURFACE.md rows S:7147–7151/S:27078–27106/S:20838–20843, the blog's ring section. Batch 541 / Research 540 / Plan 540."#.to_string(),
            ref_shape: r#"// naive: the producer re-arms on the readers' arrive and the TMA
// refills the slot -- the readers' prior loads are "in line" at the SM,
// not done, and the TMA does not join that line.
loop {
    mbarrier.arrive.release.cta.b64 [empty], 1; // readers done reading?
    // producer: wait for empty, then TMA-refill the slot
    mbarrier.try_wait.parity.acquire.cta ..., [empty], phase;
    cp.async.bulk.shared::cta.global [slot], [src], BYTES; // TMA refill
    mbarrier.arrive.expect_tx ..., BYTES; // re-announce
}
// reader:
ld.global [x];                          // prior access: in line, NOT done
mbarrier.arrive.release.cta.b64 [empty], 1;  // "I'm done" -- it isn't
"#.to_string(),
            opt_pattern: r#"// optimized: fence.proxy.async BEFORE the arrive -- the fence
// holds the thread until its in-line accesses are DONE, so the arrive
// then means "done" to every consumer, line-joining or not.
loop {
    fence.proxy.async;                         // in-line becomes done
    mbarrier.arrive.release.cta.b64 [empty], 1;
    mbarrier.try_wait.parity.acquire.cta ..., [empty], phase;
    cp.async.bulk.shared::cta.global [slot], [src], BYTES;
    mbarrier.arrive.expect_tx ..., BYTES;
}
// reader: the arrive now means done -- no stale word from the next tile
// (author-reported: 0 stale in every test; without the fence, ~1 in 10).
"#.to_string(),
        },
        // == K2 — the scope-inclusion law + machine meanings (K4 folded as the model-reading row) ==
        KernelRule {
            rule_id: "release-scope-must-include-receiver-thread".to_string(),
            gpu_concept: r#"MECHANISM (the scope-inclusion law; category D — memory model / synchronization semantics, the scope axis): a release and an acquire synchronize ONLY when each one's scope includes the other's thread — a `.cta` release/acquire between BLOCKS orders NOTHING (PTX: "A strong operation specifies a scope, the threads that may interact with it directly", S:7012–7040; the machine meanings are the scope's reading: `.cta` = nothing extra happens at the receiver, `.cluster`/`.gpu` = the receiver waits for/involves the other SM's invalidate or wait machinery). PROVENANCE (R1 three-way): (1) spec-mandated — the scope rule S:7012–7040 verbatim + §8.8's release/acquire patterns (S:7141–7144); (2) model-reading (K4, folded here per rider 4 — which thread PERFORMS a cross-cluster TMA copy's release: the model-reading row, the copy engine is not the issuing thread, so the issuer's release scope names threads the copy's writes reach only through the copy's own completion machinery); (3) hardware-observed-only (author-reported, B300, "not re-measured in-fleet — no NVIDIA box"): a flag hand-off between two SMs — the reader had read the data before, so its SM's L1 holds the old copy; its flag check goes to the L2 and sees the new flag, but the data read stops at the L1 — "on a B300, a B that had read the data before read the old value in 96% of the runs in which it saw the new flag, even with the writer's end fixed"; and the cluster-scope pair: "a thread there that waited on the mbarrier and then read those words, over the links, got old words in up to 44% of reads on the B300, even after a cluster-scope acquire. With a cluster-scope release as well, it read none." THE LAW: "a scope is part of a program's meaning, not a hint about speed" — the release's scope must name the receiver thread's reach (the reader needs `.gpu` when the writer is on another SM and the L1 may hold a stale line; the flag path needs `.acq_rel.gpu` at BOTH ends, not `.cta`). The writer's end "fails only rarely" — the asymmetry (writer-side release usually survives, reader-side stale-L1 is common) is the diagnostic: a stale read seen mostly on the reader's side is a scope bug, not a fence bug. Dedup: B430's compute-to-compute family owns the COMPUTE-to-compute scope pair; THIS owns the flag/data hand-off pair with the machine-meaning table. NotBenchable here (correctness — the rates are stale-read frequencies, the Batch-136 posture). Suggestion-tier. Source: the Lachesis blog (the flag + cluster sections) + builtin-pb/lachesis @ bff6b9f7 (Apache-2.0) — Lachesis/SURFACE.md S:7012–7040 + the litmus/memory/mp-release-gpu-flag-* trio. Batch 541 / Research 540 / Plan 540."#.to_string(),
            ref_shape: r"// naive: a cross-SM flag hand-off with CTA-scoped ordering -- the
// release's scope doesn't name the receiver's SM, so nothing orders the
// data relative to the flag for the other block.
// writer (SM 0):
st.relaxed.cta [data], v;      // data write, CTA scope
fence.release.cta;             // CTA scope: orders nothing cross-SM
st.relaxed.gpu [flag], 1;      // the flag itself reaches SM 1
// reader (SM 1): saw the new flag, read the OLD data (L1 line survives)
ld.relaxed.cta [data], out;    // 96% stale on B300, author-reported
".to_string(),
            opt_pattern: r"// optimized: the scope names the receiver's reach -- GPU scope at
// BOTH ends orders the data against the flag for the other SM.
// writer (SM 0):
st.relaxed.gpu [data], v;
fence.release.gpu;             // release scope includes SM 1's thread
st.relaxed.gpu [flag], 1;
// reader (SM 1):
ld.acquire.gpu [flag], t;      // acquire scope includes SM 0's thread
ld.relaxed.gpu [data], out;    // the data read cannot predate the write
".to_string(),
        },

        // == K3 — the carrier law ==
        KernelRule {
            rule_id: "copy-signal-carries-only-the-copy".to_string(),
            gpu_concept: r#"MECHANISM (the carrier law; category D — memory model / synchronization semantics, the signal-carrier scope axis): waiting on an async copy's mbarrier signal (mbarrier try_wait after expect_tx, tcgen05.commit's completion signal, a TMA bulk copy's completion) tells the waiter about THE COPY'S OWN WRITES and nothing else — the issuing thread's earlier generic writes are NOT carried by the copy's signal, at any scope the waiter uses. PROVENANCE (R1 three-way): (1) spec-mandated — S:45128–45150 (tcgen05.commit): the commit "makes the mbarrier object... track the completion of all the PRIOR ASYNCHRONOUS tcgen05 operations" — the signal orders the tracked ASYNC operations, and the litmus header's own citation "PTX S:45128-45150 states no order between the arrive-on and the issuer's earlier instructions" (HW ledger tc4: the completion is "not of TMA copies or the issuer's loads", hardware-observed) + S:20841–20843 ("The completion of a cp{.reduce}.async.bulk operation is followed by an implicit generic-async proxy fence. So the result of the asynchronous operation is made visible to the generic proxy as soon as its completion is observed" — the IMPLICIT FENCE covers the copy's result, not the issuer's program); (2) model-reading — the carrier scope is the model's reading (the signal's causal set is the copy's writes; SURFACE's `Cross`/`Fenced`/`CarriedBy`/`CompletedBy` definitions); (3) hardware-observed-only (author-reported, B300, "not re-measured in-fleet — no NVIDIA box"): "B missed A's earlier write in about 48% of reads, even with a cluster-scope wait and a cluster-scope fence after it. PTX says the same: the copy's signal comes after the copy's own writes, not after what its thread did before asking for it." THE LAW: an issuer whose earlier writes must reach the waiter through the copy's completion must FENCE before the copy request (so the writes land in the copy's own input ordering) — the waiter's fence/wait cannot recover them after the fact (the litmus family commit-to-peer-does-not-carry-issuer-load + its fence twins: the commit "does not carry" the issuer's outstanding load/strong-store, the after-fence variants still "do not carry" the strong store — the fix lives at the ISSUER's pre-copy fence, never at the waiter's post-wait fence). Dedup: gpu_172's elision law owns WHEN the fence can be elided (the regime pole); THIS owns WHAT the signal carries (the carrier scope — the complementary semantic half). NotBenchable here (correctness — the Batch-136 posture). Suggestion-tier. Source: the Lachesis blog (the TMA section) + builtin-pb/lachesis @ bff6b9f7 (Apache-2.0) — Lachesis/SURFACE.md S:45128–45150 + S:20841–20843 + the litmus/tcgen05/commit-to-peer-* family. Batch 541 / Research 540 / Plan 540."#.to_string(),
            ref_shape: r"// naive: the issuer writes x, asks the copy, the waiter expects the
// copy's completion to have carried the issuer's earlier write. It
// didn't -- the signal orders the copy's own writes only.
// issuer:
st.relaxed.gpu [x], v;             // earlier generic write: NOT carried
mbarrier.expect_tx.relaxed.cta [bar], BYTES;
cp.async.bulk.shared::cluster.global [dst], [src], BYTES, [bar]; // signal
// waiter (peer):
mbarrier.try_wait.parity.acquire.cluster ..., [bar], phase;
ld.relaxed.gpu [x], out;           // ~48% missed A's earlier write (B300)
".to_string(),
            opt_pattern: r"// optimized: the ISSUER fences before the copy request -- the earlier
// write joins the copy's input ordering, so the completion's implicit
// generic-async proxy fence (S:20841-20843) makes it visible to the waiter.
// issuer:
st.relaxed.gpu [x], v;
fence.proxy.async;                 // the write lands before the copy runs
mbarrier.expect_tx.relaxed.cta [bar], BYTES;
cp.async.bulk.shared::cluster.global [dst], [src], BYTES, [bar];
// waiter: the wait + the implicit fence now covers the copy AND the
// issuer's fenced write -- the read sees v (0% missed, author-reported).
".to_string(),
        },
    ]
}
