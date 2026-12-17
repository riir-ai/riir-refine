//! Batch 552 — the `metal-virtio` distill's `rust_perf` io half
//! (`entries_186`; Plan 535 / Research 535, the R5 row). Source:
//! defilantech/metal-virtio @ `39d1bfc63f68147bc8406a56539e09e96a97c8c1`
//! (Apache-2.0; T0 re-clone `.raw/metal-virtio` 2026-12-17, HEAD == pin
//! EXACT, quotes re-verified at the pin this window). ONE suggestion-only
//! NotBenchable-by-domain rule: `directional-dirty-flag-window-coherence`
//! (io, B− — a transfer into a bounded shared window is GATED by
//! directional dirty flags, and a full-range flush reclaims the staging
//! shadow). AUTHORED UNDER THE PRE-REGISTERED T2 BRANCH (the verdict
//! gate's condition — a planned branch, not a downgrade): the tiering
//! thresholds grade thin at authoring (soft = ½ window, hard = ¾,
//! per-buffer 4 MiB — tunable placement constants with no boundary the
//! code itself enforces), so the ROW ships as the `CPU_DIRTY`/`GPU_USED`
//! coherence protocol — the transferable half — and the placement
//! thresholds (transport_virtio.cpp:361-371: "Configure Tier-1 direct
//! SHM limits (default: <= 4 MiB per buffer and <= 50% of SHM window)
//! `hard_cap` = ¾) ride as its regime note. Zero corpus owners at claim
//! HEAD `7c5bd81b` (greps re-run this window: `staging blob`, `tier-1`,
//! `aperture`, `shadow reclaim` zero; `windowed` hits are the window-cache
//! axis (`entries_179`/`entries_28`/`entries_27`) and `tier-2` the `entries_65` io-lane prose —
//! different axes). The fixture is ORIGINAL Rust (zero upstream paste).

use crate::domains::rust_perf::PerfRule;

#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
pub fn entries() -> Vec<PerfRule> {
    vec![PerfRule {
        rule_id: "directional-dirty-flag-window-coherence".into(),
        name: "A transfer across a bounded shared window is gated by DIRECTIONAL dirty flags — a read into the window stages only when the consumer actually used it (GPU_USED) and the producer has not dirtied since (CPU_DIRTY clear); a full-range flush reclaims the staging shadow — so idle regions cost zero window traffic and never a per-touch copy.".into(),
        category: "io".into(),
        buggy_code: r#"//! ANTI-PATTERN: every CPU write to a host-side buffer copies through
//! the shared window unconditionally, and the staging shadow lives
//! forever. Idle regions pay window traffic on every touch; the
//! staging blob is allocated once at max size and never reclaimed.
//! ORIGINAL machinery (never source paste); the law it demonstrates
//! is cited to metal-virtio transport_virtio.cpp in context_notes.

struct Window {
    /// The bounded shared aperture (the "PCI BAR" analog).
    window: Vec<u8>,
    /// One staging shadow per region, ALLOCATED EAGERLY at full size.
    shadows: Vec<Vec<u8>>,
    window_used: [bool; 4],
}

impl Window {
    fn new(region: usize) -> Self {
        Self {
            window: vec![0; 64 * 1024],
            // Four full-size shadows allocated up front — even for
            // regions the consumer never reads.
            shadows: vec![vec![0; 64 * 1024]; 4],
            window_used: [false; 4],
        }
    }

    /// THE DEFECT: unconditional copy on every CPU write, no
    /// directionality, no reclaim. A producer that rewrites the same
    /// region 100× between consumer reads pays 100 window copies.
    fn cpu_write(&mut self, region: usize, at: usize, data: &[u8]) {
        self.window[at..at + data.len()].copy_from_slice(data);
        self.shadows[region][at..at + data.len()].copy_from_slice(data);
    }

    fn consumer_read(&mut self, region: usize) -> &[u8] {
        self.window_used[region] = true;
        &self.window
    }
}
"#
        .to_string(),
        fixed_code: r#"//! THE LAW: directional flags gate each transfer. A CPU write marks
//! CPU_DIRTY and skips the window copy while the consumer has not
//! used the region (GPU_USED clear); the copy happens ONCE at the
//! consumer's read (stage only when GPU_USED && !CPU_DIRTY); a
//! full-range flush RECLAIMS the shadow. The staging blob itself
//! rides a downsizing ladder (16 MiB -> 1 MiB -> 64 KiB try order).
//! ORIGINAL machinery; the law is cited to metal-virtio
//! transport_virtio.cpp in context_notes.

#[derive(Clone, Copy, PartialEq)]
enum Dirty {
    /// The CPU wrote; the window copy is PENDING.
    CpuDirty,
    /// The consumer read since the last CPU write — the window is
    /// current, no pending copy.
    Current,
}

struct Window {
    window: Vec<u8>,
    /// The staging shadow: allocated LAZILY at need, reclaimed on
    /// full-range flush (the source's `reclaim_shadow`).
    shadow: Option<Vec<u8>>,
    state: [Dirty; 4],
    /// The consumer-used bit (the source's GPU_USED).
    gpu_used: [bool; 4],
}

impl Window {
    fn new() -> Self {
        Self {
            window: vec![0; 64 * 1024],
            shadow: None,
            state: [Dirty::Current; 4],
            gpu_used: [false; 4],
        }
    }

    /// CPU write: mark dirty, skip the copy while the consumer has
    /// not used the region — coalescing N writes into the ONE copy
    /// the consumer's next read actually needs.
    fn cpu_write(&mut self, region: usize, at: usize, data: &[u8]) {
        // The staging shadow mirrors host truth; the window copy is
        // DEFERRED (the source: stage_read only when GPU_USED &&
        // !CPU_DIRTY).
        let shadow = self.shadow.get_or_insert_with(|| vec![0; 64 * 1024]);
        shadow[at..at + data.len()].copy_from_slice(data);
        self.state[region] = Dirty::CpuDirty;
    }

    /// Consumer read: stage ONCE — only when the consumer uses the
    /// region and the producer dirtied since the last stage.
    fn consumer_read(&mut self, region: usize, range: std::ops::Range<usize>) -> &[u8] {
        self.gpu_used[region] = true;
        if self.state[region] == Dirty::CpuDirty {
            let shadow = self.shadow.as_ref().expect("dirty implies shadow");
            self.window[range.clone()].copy_from_slice(&shadow[range]);
            self.state[region] = Dirty::Current;
        }
        &self.window
    }

    /// Full-range flush: the window is current for EVERY region and
    /// no consumer holds a pending interest — RECLAIM the shadow
    /// (the ladder shrank it at allocation: 16 MiB -> 1 MiB -> 64 KiB
    /// try order; the page floor binds).
    fn flush_full_range_and_reclaim(&mut self) {
        for r in 0..4 {
            if self.state[r] == Dirty::CpuDirty {
                let shadow = self.shadow.as_ref().expect("dirty implies shadow");
                let lo = r * 16 * 1024;
                self.window[lo..lo + 16 * 1024].copy_from_slice(&shadow[lo..lo + 16 * 1024]);
                self.state[r] = Dirty::Current;
            }
        }
        self.shadow = None;
    }
}
"#
        .to_string(),
        context_notes: Some("SUGGESTION-ONLY NotBenchable-by-domain (the win metric is boundary traffic across an aperture — bytes crossing the window per unit of producer/consumer work; no validator hosts a BAR-analog window; the dial9/Batch-136 annotation class). SOURCE (defilantech/metal-virtio @ `39d1bfc63f68147bc8406a56539e09e96a97c8c1`, Apache-2.0; T0 clone .raw/metal-virtio 2026-12-17, HEAD == pin EXACT, every quote byte-verified at the pin this window): poc/mtlcpp/runtime/transport_virtio.cpp — the flag gates verbatim: `stage_read` (:999) runs only under `MTLCPP_PROXY_GPU_USED && !MTLCPP_PROXY_CPU_DIRTY` (the stage gate at :1033: `if (hb.shadow && (mtlcpp_proxy_flags(obj) & MTLCPP_PROXY_CPU_DIRTY))` guards the write-side staging; :1096-1120 the read path re-checks both flags per region, `else if (!(af & MTLCPP_PROXY_GPU_USED)) { set GPU_USED }` marks first use); the flush half verbatim :1029 `flush_host_buffer(obj, reclaim_shadow)` — the full-range call path (:1097, :1107, :1120) passes `false`, the RECLAIM arm is the `reclaim_shadow=true` posture (the shadow is returned to the blob pool on a full-range flush, the doc line: the Tier-2 buffer \"Consumes 0 bytes of PCI BAR and 0 bytes of guest RAM unless contents() is called\" :1044-1046); the staging ladder verbatim :957-968 `ensure_staging` — `16u << 20` first try, `1u << 20` second, `64u << 10` third, page-rounded, shared cap `(caps.shm_size / 16)` — try-descending so the blob pool keeps the SMALLEST workable shadow; the placement thresholds (the regime note, :361-371): \"Configure Tier-1 direct SHM limits (default: <= 4 MiB per buffer and <= 50% of SHM window)\", `hard_cap = (caps.shm_size * 3) / 4`, `shm_soft_limit = caps.shm_size / 2` — buffers above the soft limit spill to Tier-2 host-backed shared MTLBuffers OUTSIDE the window (:131-133 \"Tier-2 host-backed shared MTLBuffers: allocated on host Metal outside the 8/16 GiB PCI BAR\"). AUTHORED UNDER THE PRE-REGISTERED T2 BRANCH (research 535's verdict-gate condition — a planned branch, never a downgrade): the tiering thresholds grade thin at authoring (tunable placement constants; the decision lives in the consumer's sizing, not a boundary the code enforces), so the ROW ships as the `CPU_DIRTY`/`GPU_USED` directional-coherence protocol — stage only when the consumer used it AND the producer dirtied since; a full-range flush reclaims the shadow — and the thresholds + the Tier-1/Tier-2 overflow placement ride as THIS rule's regime note. THE LAW: (a) DIRECTIONALITY is the decision content — producer-side dirt and consumer-side use are INDEPENDENT bits; a copy is owed only at their intersection (used ∧ dirty); (b) the copy is DEFERRED and COALESCED — N producer writes between consumer reads collapse into the one staged copy; (c) the shadow is LAZY and RECLAIMED — allocated at first dirty, returned on full-range flush, sized by the descending try ladder so the pool holds the smallest workable blob; (d) first-use marks the used bit (the `!(af & GPU_USED) → set` arm) so the flag state survives window resizes. REGIME: any bounded window shared between two address spaces where access is block-addressable and directional — BAR-like apertures, ring windows, shared-memory segments behind a GPU/driver boundary, host<->device bounce buffers, exported-dmabuf-style handoffs. ANTI-REGIMES: unconditionally-coherent transports (the window IS memory — mapped shared pages where the hardware snoops; no transfer to gate); single-direction streams (one writer one reader with no re-reads — the dirty bit never clears, the gate degenerates to always-copy); sub-block random access finer than the staging granularity (per-byte directionality costs more than the copy it saves — the block IS the coherence unit). ADJUDICATIONS both directions (dedup greps re-run at landing HEAD `7c5bd81b`, 3+ vocabularies — `staging blob|tier-1|tier-2|windowed|aperture|dirty flag|shadow reclaim` over rust_perf + sec + kernel_opt corpora — ZERO owners of the directional window-coherence axis): `position-carrying-windowed-cache-skip-span-invalidates-never-bridges` (entries_179, B546) owns the CACHE-INVALIDATION half of a windowed structure (a skipped span is a hard boundary — clear + reset, never bridge); THIS owns the TRANSFER-GATING half (which copies cross the boundary at all) — adjacent planes (resident-state validity vs window traffic), compose never merge; `store-fence-keys-on-write-candidate-superset` (entries_128, B460) owns the fence-predicate completeness over WRITES (enumerate every writer in the window); THIS keys on OBSERVED use+dirty, a coherence gate, not a safety fence; `pinned-double-buffer-overlaps-copy-with-hash` (entries_168) owns double-buffer OVERLAP scheduling; THIS owns whether a copy is owed at all. UPSTREAM: the source's own landed decision at the pin — decision content, never a PR (a Swift/ObjC repo; outbound-PR empty by construction). Fixture: `corpus/fixtures/b552_perf_fixtures.rs` (original Rust CPU twins — the flag-gate arm, the coalescing arm, the reclaim arm, the ladder arm; compiled AND executed standalone at debug AND -O before entry). Plan 535 / Research 535 / Batch 552.".to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }]
}

#[cfg(test)]
mod tests {
    #[test]
    fn batch552_rule_present_and_parses() {
        let corpus = crate::build_perf_seed_corpus();
        let e = corpus
            .entries
            .iter()
            .find(|e| e.rule_id == "directional-dirty-flag-window-coherence")
            .unwrap_or_else(|| panic!("batch-552 rule missing from corpus"));
        assert_eq!(e.category, "io");
        syn::parse_file(&e.buggy_code).expect("original pattern");
        syn::parse_file(&e.fixed_code).expect("suggestion");
        #[cfg(feature = "rust_perf_bench")]
        assert!(e.bench_spec.is_none());
    }
}
