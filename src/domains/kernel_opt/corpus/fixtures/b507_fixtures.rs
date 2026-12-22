//! Batch 507 `kernel_opt` fixture preflight — the 12-13c delta-sweep staged
//! rows (Plan 485). Sources: ashhart/tensorfold @ `3a4422ecd…` +
//! `45e4a9415…` + `556ee3a86…` + `5a2d137b8…` (Apache-2.0, the parallel-V GDN
//! split) + @ `a34917a69…` + `729eaf33c…` + `af82774fc…` (Apache-2.0, the HIP VMM
//! page-pool flush-gate + ownership-whole cluster). T0 clone
//! `.raw/b507-tensorfold` 2026-12-13 — every pin exists in the clone, every
//! quote in the entries byte-verified via `git cat-file`/`git show` at its
//! pin. The pool's R3 and the vllm `fbf80a6` rows landed as count-neutral
//! RIDERS on their owners (`entries_gpu_01` + `entries_135`) — no fixture arms
//! of their own (faces are in-note, the B505 convention).
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the corpus
//! convention). Every rule is NotBenchable-by-platform (the wins live in a
//! CUDA GDN prefill kernel and a HIP VMM page pool the validator cannot
//! host — the Batch-136 taxonomy posture); these arms ARE the fixture
//! surface, never a GPU timing claim:
//! - R1 `output-channel-split-recurrence-bit-exact`: the channel-axis
//!   decomposition law — a delta-rule recurrence's output channels are
//!   independent given the shared coupling input, so splitting the V axis
//!   across "blocks" is bit-identical to the monolithic form at every
//!   split factor (f32 `to_bits` equality, readouts AND state lanes), while
//!   the coupled K-axis split re-associates the ⟨k,s⟩ fold and MOVES the
//!   bits (the adversarial-magnitude demonstrator); the admission-chain
//!   mirror (single-rank, rows ≥ 64, log == 0, full attention, flag on)
//!   with the env law's blank refusal (45e4a941: blank is a startup
//!   refusal, never a silent default).
//! - R2 `fail-closed-page-pool-tlb-flush-before-remap`: the
//!   recording-mapper pool twin — (a) the clear-failure arm: a clear that
//!   fails after a successful map is UNMAPPED before the error returns
//!   (ownership-whole: every live mapping is one the slot holds), the
//!   translation gate sets pending, and the same address maps again only
//!   after a flush succeeds; (b) the flush-gate arm: after any unmap (or
//!   failed map/clear) NOTHING maps anywhere until a flush succeeds — the
//!   typed `KvFlush` refusal, pool-global; (c) the flush-aid arm: the aid is
//!   held from creation and admission's room subtraction charges it; a
//!   pool without the spare reports the flush not-done and the gate stays
//!   shut (never a silent best-effort flush).

use std::collections::HashMap;

/// ── R1 shared model ──────────────────────────────────────────────────
const DK: usize = 32;
const NV: usize = 8;

#[derive(Clone, Copy)]
struct Row {
    k: [f32; DK],
    q: [f32; DK],
    v: f32,
    g: f32,
    beta: f32,
}

/// Sequential ascending-index fold — the pinned in-pass order.
fn kv_sequential(s: &[f32; DK], k: &[f32; DK]) -> f32 {
    let mut kv = 0.0f32;
    for i in 0..DK {
        kv += s[i] * k[i];
    }
    kv
}

/// One row's recurrence step: kv (in-pass), δ = (v − kv)·β, s′ = s·g + k·δ,
/// readout o = Σ s′·q (same ascending order).
fn step_row(s: &mut [f32; DK], r: &Row) -> f32 {
    let kv = kv_sequential(s, &r.k);
    let delta = (r.v - kv) * r.beta;
    let mut o = 0.0f32;
    for i in 0..DK {
        s[i] = s[i] * r.g + r.k[i] * delta;
        o += s[i] * r.q[i];
    }
    o
}

/// The monolithic form: all NV channels in one pass, initial state 1.0.
fn step_all_mono(rows: &[Row]) -> ([f32; NV], [[f32; DK]; NV]) {
    let mut s: [[f32; DK]; NV] = [[1.0; DK]; NV];
    let mut out = [0.0f32; NV];
    for v in 0..rows.len().min(NV) {
        out[v] = step_row(&mut s[v], &rows[v]);
    }
    (out, s)
}

/// The channel-split form: each "block" w owns a disjoint channel range
/// and runs the SAME per-row code; results merged by index. On the device
/// the blocks are concurrent grid blocks — independence is what makes
/// concurrency legal, so running them sequentially here is the same math.
fn step_all_split(rows: &[Row], splits: usize) -> ([f32; NV], [[f32; DK]; NV]) {
    assert!(splits >= 1 && NV % splits == 0);
    let per = NV / splits;
    let mut out = [0.0f32; NV];
    let mut states: [[f32; DK]; NV] = [[0.0; DK]; NV];
    for w in 0..splits {
        let mut s: [[f32; DK]; NV] = [[1.0; DK]; NV];
        for v in (w * per)..((w + 1) * per) {
            out[v] = step_row(&mut s[v], &rows[v]);
            states[v] = s[v];
        }
    }
    (out, states)
}

fn adversarial_rows() -> Vec<Row> {
    let mut rows = Vec::with_capacity(NV);
    for j in 0..NV {
        let mut k = [0.0f32; DK];
        let mut q = [0.0f32; DK];
        for i in 0..DK {
            // mixed magnitudes: the fold order matters for these
            k[i] = 1.0e4 / ((i + 1) as f32) + (j as f32) * 0.125;
            q[i] = 0.5 - (i as f32) * 0.125 - (j as f32) * 0.062_5;
        }
        k[3] = -1.0e4; // cancellation inside the fold
        rows.push(Row {
            k,
            q,
            v: 2.0 + (j as f32) * 0.5,
            g: 0.999,
            beta: 0.1,
        });
    }
    rows
}

#[test]
fn f507_r1_channel_split_bit_identical_at_every_split() {
    let rows = adversarial_rows();
    let (out_m, st_m) = step_all_mono(&rows);
    for splits in [2usize, 4, 8] {
        let (out_s, st_s) = step_all_split(&rows, splits);
        for v in 0..NV {
            assert_eq!(
                out_m[v].to_bits(),
                out_s[v].to_bits(),
                "readout v={v} moved bits at {splits} channel-splits — the split is not order-free"
            );
            for i in 0..DK {
                assert_eq!(
                    st_m[v][i].to_bits(),
                    st_s[v][i].to_bits(),
                    "state v={v} lane={i} moved bits at {splits} channel-splits"
                );
            }
        }
    }
}

#[test]
fn f507_r1_coupled_ksplit_reassociates_the_fold() {
    // the anti-pattern: split the K axis, merge partials pairwise — a
    // DIFFERENT association of the same sum. The adversarial products
    // straddle the split boundary (slice = 16): seq folds ...+1e10+1→1e10,
    // then -1e10, then +1 → 1; the split's slice-0 ENDS at 1e10, slice-1
    // absorbs the +1 into -1e10, and the merge is 1e10 + (-1e10) = 0.
    // The coupled axis is not free to split.
    let mut s = [0.0f32; DK];
    s[14] = 1.0e10;
    s[15] = 1.0;
    s[16] = -1.0e10;
    s[17] = 1.0;
    let k = [1.0f32; DK];
    let seq = kv_sequential(&s, &k);
    let workers = 2usize;
    let slice = DK / workers; // 16: the boundary falls between the pairs
    let mut partials = [0.0f32; 2];
    for (w, p) in partials.iter_mut().enumerate() {
        let mut acc = 0.0f32;
        for i in (w * slice)..((w + 1) * slice) {
            acc += s[i] * k[i];
        }
        *p = acc;
    }
    let split = partials[0] + partials[1]; // the merge the split introduces
    assert_ne!(
        seq.to_bits(),
        split.to_bits(),
        "the coupled-axis split MUST move bits on the boundary-straddling magnitudes — the fixture proves the axis distinction is real"
    );
}

#[test]
fn f507_r1_admission_chain_and_blank_refusal() {
    #[derive(Clone, Copy, PartialEq)]
    enum Heads {
        Full,
        Sliding,
    }
    fn parse_flag(raw: Option<&str>) -> Result<bool, &'static str> {
        match raw {
            None => Ok(false),
            Some("") => Err("blank parallel-V setting refused at startup"),
            Some("0") => Ok(false),
            Some("1") => Ok(true),
            Some(_) => Err("parallel-V flag accepts only 0 or 1"),
        }
    }
    fn use_vsplit(
        rows: usize,
        log: u64,
        heads: Heads,
        lanes: usize,
        flag: Result<bool, &'static str>,
    ) -> bool {
        let on = matches!(flag, Ok(true));
        lanes == 0 && rows >= 64 && log == 0 && heads == Heads::Full && on
    }
    let on = parse_flag(Some("1"));
    assert!(
        use_vsplit(64, 0, Heads::Full, 0, on),
        "the admitted posture: single rank, rows>=64, log==0, full, on"
    );
    assert!(!use_vsplit(63, 0, Heads::Full, 0, on));
    assert!(!use_vsplit(64, 3, Heads::Full, 0, on));
    assert!(!use_vsplit(64, 0, Heads::Sliding, 0, on));
    assert!(!use_vsplit(64, 0, Heads::Full, 2, on));
    assert!(!use_vsplit(64, 0, Heads::Full, 0, parse_flag(None)));
    assert!(
        parse_flag(Some("")).is_err(),
        "blank refuses at startup (45e4a941), never a silent default"
    );
    assert!(parse_flag(Some("2")).is_err());
}

/// ── R2 shared model: the recording mapper + fail-closed pool ─────────
const PAGE: usize = 16;
const FLUSH_BYTES: usize = 64;

struct Mapper {
    mapped: HashMap<usize, u32>,
    fail_clear_once: bool,
    flush_fails: usize,
    flushed: usize,
    unmap_witness: Vec<usize>,
}

impl Mapper {
    fn map(&mut self, at: usize, id: u32) -> Result<(), &'static str> {
        if self.mapped.contains_key(&at) {
            return Err("MappedTwice");
        }
        self.mapped.insert(at, id);
        Ok(())
    }
    fn clear(&mut self, _at: usize) -> Result<(), &'static str> {
        if self.fail_clear_once {
            self.fail_clear_once = false;
            return Err("ClearFailed");
        }
        Ok(())
    }
    fn unmap(&mut self, at: usize) {
        if self.mapped.remove(&at).is_none() {
            panic!("unmapped a page never mapped");
        }
        self.unmap_witness.push(at);
    }
    fn flush(&mut self, spare_held: bool) -> bool {
        if !spare_held {
            return false;
        }
        self.flushed += 1;
        if self.flush_fails > 0 {
            self.flush_fails -= 1;
            return false;
        }
        true
    }
}

enum KvErr {
    KvFlush,
    MapFailed,
    ClearFailed,
}

struct Pool {
    m: Mapper,
    pending: bool,
    spare_held: bool,
    ids: Vec<u32>, // ids[page_index] = pool id or u32::MAX — the slot's record
}

impl Pool {
    fn settle(&mut self) -> Result<(), KvErr> {
        if !self.pending {
            return Ok(());
        }
        if !self.m.flush(self.spare_held) {
            return Err(KvErr::KvFlush);
        }
        self.pending = false;
        Ok(())
    }
    /// The map→clear split with the ownership-whole custody.
    fn map_page(&mut self, page: usize, id: u32) -> Result<(), KvErr> {
        self.settle()?;
        let at = page * PAGE;
        if let Err(_e) = self.m.map(at, id) {
            self.pending = true; // a failed map may have left device state
            return Err(KvErr::MapFailed);
        }
        if let Err(_e) = self.m.clear(at) {
            self.m.unmap(at); // unmap BEFORE the error: ownership-whole
            self.ids[page] = u32::MAX;
            self.pending = true;
            return Err(KvErr::ClearFailed);
        }
        self.ids[page] = id;
        Ok(())
    }
    fn release(&mut self, pages: &[usize]) {
        let mut unmapped = 0;
        for &p in pages {
            if self.ids[p] != u32::MAX {
                self.m.unmap(p * PAGE);
                self.ids[p] = u32::MAX;
                unmapped += 1;
            }
        }
        if unmapped > 0 {
            self.pending = true;
            let _ = self.settle(); // best-effort at release; the GATE is at map
        }
    }
    /// THE INVARIANT: every live mapping is one the slot holds.
    fn owned(&self) -> bool {
        let mut live = 0;
        for id in &self.ids {
            if *id != u32::MAX {
                live += 1;
            }
        }
        live == self.m.mapped.len()
    }
}

fn pool(fail_clear_once: bool, flush_fails: usize, spare_held: bool) -> Pool {
    Pool {
        m: Mapper {
            mapped: HashMap::new(),
            fail_clear_once,
            flush_fails,
            flushed: 0,
            unmap_witness: Vec::new(),
        },
        pending: false,
        spare_held,
        ids: vec![u32::MAX; 4],
    }
}

#[test]
fn f507_r2_clear_failure_unmaps_before_error_then_maps_after_flush() {
    let mut p = pool(false, 0, true);
    assert!(p.map_page(0, 7).is_ok());
    assert!(p.owned());
    // arm the clear failure for the NEXT clear only:
    p.m.fail_clear_once = true;
    // the clear fails after the map succeeded:
    assert!(matches!(p.map_page(1, 8), Err(KvErr::ClearFailed)));
    assert!(
        !p.m.mapped.contains_key(&(1 * PAGE)),
        "the failed-clear page is unmapped before the error returns"
    );
    assert_eq!(p.ids[1], u32::MAX, "the slot never recorded it");
    assert!(p.owned(), "ownership-whole survives the failure arm");
    assert!(p.pending, "the failed clear sets the translation gate");
    // the same address maps again only after a flush succeeds:
    let flushed_before = p.m.flushed;
    assert!(
        p.map_page(1, 8).is_ok(),
        "the retry settles first, then maps"
    );
    assert_eq!(
        p.m.flushed,
        flushed_before + 1,
        "exactly one settle flush ran before the remap"
    );
    assert!(!p.pending);
    assert!(p.owned());
    // release: every page returns to the pool's view (unmapped + cleared ids)
    p.release(&[0, 1]);
    assert!(p.m.mapped.is_empty() && p.ids.iter().all(|&i| i == u32::MAX));
    assert!(p.owned());
}

#[test]
fn f507_r2_failed_flush_refuses_every_map_until_success() {
    let mut p = pool(false, 3, true);
    assert!(p.map_page(0, 1).is_ok(), "the first cycle maps normally");
    assert!(p.owned());
    p.release(&[0]); // a REAL unmap sets pending; release's settle FAILS (1 of 3)
    assert!(p.pending, "the failed release flush leaves the gate shut");
    assert!(
        matches!(p.map_page(0, 1), Err(KvErr::KvFlush)),
        "the stream that would grow first fails with KvFlush (failure 2 of 3)"
    );
    assert!(
        matches!(p.map_page(2, 2), Err(KvErr::KvFlush)),
        "the gate is pool-global: nothing maps ANYWHERE until a flush succeeds (failure 3 of 3)"
    );
    assert!(
        p.m.mapped.is_empty(),
        "and nothing did map across both refusals"
    );
    assert!(p.owned());
    // the fourth settle succeeds:
    assert!(p.map_page(0, 1).is_ok());
    assert!(!p.pending);
    assert_eq!(
        p.m.flushed, 4,
        "three failed flushes then the successful settle"
    );
    assert!(p.owned());
}

#[test]
fn f507_r2_flush_aid_held_from_creation_and_charged_to_admission() {
    // admission's room subtraction charges the aid (open(): room -| flush_bytes):
    let room = 4096usize;
    let pages = (room.saturating_sub(FLUSH_BYTES)) / PAGE;
    assert_eq!(pages, (4096 - FLUSH_BYTES) / PAGE);
    assert!(
        pages * PAGE + FLUSH_BYTES <= room,
        "the aid fits beside the pages the admission sold"
    );
    // a pool WITHOUT the spare: the flush cannot be proven, the gate stays
    // shut — never a silent best-effort flush (the original defect).
    let mut p = pool(false, 0, false);
    p.pending = true; // as if an unmap happened
    assert!(matches!(p.map_page(0, 3), Err(KvErr::KvFlush)));
    assert!(p.m.mapped.is_empty());
    assert_eq!(
        p.m.flushed, 0,
        "the flush never even charged: no aid to run it with"
    );
    // with the spare, the same gate opens:
    p.spare_held = true;
    assert!(p.map_page(0, 3).is_ok());
}
