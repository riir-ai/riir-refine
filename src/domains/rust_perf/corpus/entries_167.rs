//! Batch 519 — the 12-14 delta-sweep staged pool `rust_perf` half
//! (`entries_167`; Plan 495; the snapshot's STAGED LEADS ADDENDUM — 12-14
//! section consumed: the `rust_perf` pool RP1–RP3).
//! Sources: `ashhart/tensorfold` @ `acd0b6eb…` (Apache-2.0, RP1 — the DELETE
//! uncharge-before-reply) and @ `8b234359…` (Apache-2.0, RP2 — the block-0
//! projection memo + bit-stability admission); `bevyengine/bevy` @
//! `dd2c413…` (#26969, MIT OR Apache-2.0, RP3 — the visibility-gated
//! skip losing its change ticks). T0 re-clone
//! `.raw/leads1214` 2026-12-14 — pins checked out EXACT (shallow-since
//! floors ≥ window-open, verified per repo); every quote below
//! byte-verified at its pin via `git show`. NOTHING INVENTED: the
//! CPU-twin fixture arms ARE the fixture surface — every rule here is
//! suggestion-only NotBenchable(-by-domain/-by-platform) (the wins live
//! in a Zig job store's accounting visibility, a Metal decode lane and a
//! Bevy scheduler frame — no latency axis the validator hosts; the
//! Batch-136 annotation class). Fixture: `fixtures/b519_perf_fixtures.rs`
//! (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub fn b519_rules() -> Vec<PerfRule> {
    vec![
        // ── RP1: the resource accounting release settles BEFORE the
        // caller-visible success reply — a 204 that leaves the bytes
        // charged lies to the next reader ──
        // Source: ashhart/tensorfold @ acd0b6eb, Apache-2.0.
        PerfRule {
            rule_id: "resource-uncharges-before-the-success-reply".to_string(),
            name: "Uncharge freed resources before replying success".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// buggy_code: the DELETE handler marks the job deleted and replies
// 204; the bytes stay charged until the worker's exit path relocks the
// store on its way out of run. A stats read — or a create that needs
// the room — sees the deleted clip still charged in the window.
#![allow(dead_code)]

#[derive(Default)]
struct Store {
    charged_bytes: u64,
    deleted: Vec<u64>,
}

struct Job {
    id: u64,
    bytes: u64,
    ended: bool,
    worker_active: bool,
}

impl Store {
    /// DELETE arrives after the job finished but before the worker
    /// relocked on its way out of run: remove takes no uncharge branch.
    fn remove(&mut self, job: &mut Job) -> bool {
        if job.ended && job.worker_active {
            self.deleted.push(job.id);
            // marks deleted, replies 204 — the uncharge happens LATER
            // on the worker's relock path; the store test's
            // "expected 0, found 32" window is open right here.
            return true;
        }
        false
    }

    fn stats_charged(&self) -> u64 {
        self.charged_bytes // still carries the deleted clip's bytes
    }
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: finish is the LAST thing run does to the job, so an
// ended job detaches at DELETE — remove uncharges and unlists it AT
// ONCE; a worker still returning from run frees it as before (the
// late-free path unchanged). The reply no longer precedes the
// accounting: a stats read or a create needing the room cannot see
// the deleted clip charged.
#![allow(dead_code)]

#[derive(Default)]
struct Store {
    charged_bytes: u64,
    listed: Vec<u64>,
}

struct Job {
    id: u64,
    bytes: u64,
    ended: bool,
    worker_active: bool,
}

impl Store {
    /// ended ⇒ detach here: uncharge + unlist in the SAME critical
    /// section that answers the DELETE. Not-ended ⇒ the worker's
    /// finish path frees it, as before.
    fn remove(&mut self, job: &mut Job) -> bool {
        if job.ended {
            self.charged_bytes -= job.bytes; // settle BEFORE the reply
            self.listed.retain(|id| *id != job.id);
            return true;
        }
        false // !ended: the worker still returning frees it in finish
    }

    /// the worker's own exit path — the late-free branch for the
    /// not-yet-ended race, unchanged by the fix.
    fn finish(&mut self, job: &mut Job) {
        if !job.ended {
            self.charged_bytes -= job.bytes;
        }
    }

    fn stats_charged(&self) -> u64 {
        self.charged_bytes // no deleted-clip charge ever visible
    }
}
"#
            .to_string(),
            context_notes: Some("GRADE: B+ decision content, suggestion-only NotBenchable-by-domain — the win metric is ACCOUNTING VISIBILITY (a deleted resource's bytes are invisible to every reader the moment the success reply lands), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ashhart/tensorfold @ acd0b6eb \"server: uncharge a deleted video clip before DELETE replies\", Apache-2.0 — the commit body attributed verbatim: \"The videos cancel test failed under heavy -j32 load with 'expected 0, found 32'. The finished clip is 32 bytes. When DELETE arrived after the job's finish but before the worker relocked the store on its way out of run, remove took no branch: it only marked the job deleted and replied 204, and the worker uncharged the bytes later. A stats read, or a create that needed the room, could see the deleted clip still charged.\" + the fix half: \"finish is the last thing run does to the job, so an ended job can be detached at DELETE. remove now uncharges and unlists it at once, and a worker still returning from run frees it as before.\" + the test discipline: \"A store test reopens that window deterministically (it fails without the fix with the same 'expected 0, found 32'), and a server test repeats complete-then-DELETE 64 times checking no bytes stay charged.\" THE LAW: (a) THE REPLY IS A CONTRACT ON VISIBLE STATE — a success reply (204) asserts the accounting a subsequent reader (stats, an admission needing room) will see; any release the reply still owes is a lie with a deterministic reproducer; (b) SETTLE-AT-THE-REQUEST-SITE — the ended-job detach uncharges and unlists in the SAME critical section that answers the request, never on a later worker-exit path (the late path stays for jobs still running — the branch structure preserved, not deleted); (c) THE ORDERING HALF IS THE DETACH RULE — \"finish is the last thing run does to the job\" is what licenses detaching an ended job at DELETE: once the terminal state is reached, custody of the accounting moves to whichever lock holder arrives first; (d) THE WINDOW TEST IS DETERMINISTIC — reopen the exact interleaving (finish → DELETE-before-worker-relock) and assert the post-reply charge is zero, 64× repeated. REGIME: job/object stores with caller-visible accounting (bytes/token/memory charged per resource), DELETE/evict/cancel handlers replying before cleanup, quota admission reading the same ledger, dashboards reading charged totals. ANTI-REGIMES: eventually-consistent ledgers whose readers are TOLD the lag (the contract is disclosed, not lied); resources freed without any accounting surface (nothing to settle); release-vs-QUIESCE ordering under failure (B465 creator-election / entries_129 never-release-inflight own WHEN-custody under failure/timeout — THIS the success-path reply ordering, compose both directions); entries_58 reserve-then-commit-capacity-accounting owns the ALLOCATION side (reserve before work; THIS the RELEASE side before the reply — the two poles of one ledger, compose). UPSTREAM: the source's own landed fix at the pin — decision content. Fixture: fixtures/b519_perf_fixtures.rs f519_rp1 (the trap: remove replies 204 with the bytes still charged and the stats reader sees them; the fixed detach uncharges at the request site; the worker-still-returning branch frees in finish; the deterministic window arm repeats the interleaving and asserts zero). Plan 495 / Batch 519 (the 12-14 delta-sweep staged pool).".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── RP2: a projection that depends only on the token id is
        // position-independent — memoize by full id and copy back,
        // REFUSED while any mid-run kernel-bit override is armed ──
        // Source: ashhart/tensorfold @ 8b234359, Apache-2.0.
        PerfRule {
            rule_id: "position-independent-single-row-projection-memo".to_string(),
            name: "Memo position-independent projections by full token id".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// buggy_code: block 0's one-row qkv/zba projections recompute on
// every decode step even though the input IS the token id — the same
// id at a different position recomputes identical bits. Worse: the
// memo (when someone adds one) is kept armed under a kernel-override
// mechanism that can swap the projection's kernel mid-run, so a kept
// row silently holds the OLD kernel's bits.
#![allow(dead_code)]

#[derive(Clone, PartialEq)]
struct TokenId(u32);

struct ProjKernel;

impl ProjKernel {
    /// block 0 one-row projection: input = the token embedding only.
    fn project(&self, tok: &TokenId) -> [f32; 8] {
        // full recompute every call — position never enters.
        let mut out = [0.0_f32; 8];
        for (i, o) in out.iter_mut().enumerate() {
            *o = ((tok.0 as i32 + i as i32) as f32) * 0.5;
        }
        out
    }
}

fn decode_step(k: &ProjKernel, tok: &TokenId, _pos: usize) -> [f32; 8] {
    k.project(tok) // recompute; the memo case is absent
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: a bounded full-id-tagged memo (≤ 512 rows) with the
// BIT-STABILITY ADMISSION: installing it is REFUSED while a mid-run
// kernel-override mechanism is armed — a reused projection would keep
// the overridden kernel's bits. Feature-off byte-identical; the audit
// diagnostic serializes its rounds off the async queue.
#![allow(dead_code)]

use std::collections::HashMap;

#[derive(Clone, PartialEq, Eq, Hash)]
struct TokenId(u32);

struct ProjKernel;

impl ProjKernel {
    fn project(&self, tok: &TokenId) -> [f32; 8] {
        let mut out = [0.0_f32; 8];
        for (i, o) in out.iter_mut().enumerate() {
            *o = ((tok.0 as i32 + i as i32) as f32) * 0.5;
        }
        out
    }
}

/// the admission: no memo while overrides can change bits mid-run.
fn memo_admitted(myelin_armed: bool) -> Result<(), String> {
    if myelin_armed {
        return Err("memo refused: --myelin may swap a projection's kernel mid-run, a reused projection would keep the old kernel's bits".into());
    }
    Ok(())
}

const MEMO_CAP: usize = 512;

struct Memo {
    rows: HashMap<TokenId, [f32; 8]>, // FULL-id tags — no aliasing key
}

impl Memo {
    fn copy_back(k: &ProjKernel, tok: &TokenId, memo: &mut Memo) -> [f32; 8] {
        if let Some(v) = memo.rows.get(tok) {
            return *v; // a kept one-row projection, copied back
        }
        let v = k.project(tok);
        if memo.rows.len() < MEMO_CAP {
            memo.rows.insert(tok.clone(), v);
        }
        v
    }
}

fn decode_step(k: &ProjKernel, tok: &TokenId, _pos: usize, memo: &mut Memo) -> [f32; 8] {
    Memo::copy_back(k, tok, memo) // position never enters the key
}
"#
            .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-platform (the win lives in a Metal decode lane's one-row projection recompute — copy-back vs kernel dispatch; the memo/admission/byte-identity arms are CPU-fixture-testable and ARE the fixtures). SOURCE: ashhart/tensorfold @ 8b234359 \"metal: Qwen 4B history drafts and block-0 projection reuse behind strict opt-ins\", Apache-2.0 — the commit body attributed verbatim: \"TF_Q27_PATH_B (0 to 3) adds two decode options for the tied-head Qwen 4B on one Mac: Bit 0 keeps block 0's one-row GDN qkv and zba projections for up to 512 token ids (full-id tags) and copies a kept one back instead of recomputing it. Block 0's input depends only on the token, and the projection writes nothing else. It is refused with --myelin, whose kernel overrides could change a projection's bits mid-run.\" + the admission side (fd74f58d, same batch window): \"--myelin may swap a projection's kernel mid-run: a reused projection would keep the old kernel's bits\" + the diagnostics half: \"TF_Q27_PATH_AUDIT is a diagnostic. It logs each one-row round's token id with layer-input, logits and state digests, and keeps those rounds off the async queue.\" + the identity half: \"unset or 0 leaves a fake host untouched\" (feature-off byte-identity). THE LAW: (a) THE DEPENDENCE PROOF IS THE ADMISSION — a memo on a projection is sound only while the projection's output is a pure function of the memo key (block 0's input IS the token; the write set is the row) — position, batch neighbors and stream state must provably not enter; (b) THE BIT-STABILITY CONTRACT IS LOAD-BEARING — a memoized value is only as stable as the producer that would have recomputed it: any mechanism that can change a producer's BITS mid-run (kernel override swaps, retune latches, hot-swap adapters) REFUSES the memo BY NAME, never degrades to a stale-tolerant read; (c) FULL-ID TAGS, NEVER A PROJECTION KEY — the memo key is the complete token id (up to 512 rows, bounded), never a hash or a truncated form that could alias two ids; (d) THE DIAGNOSTIC SERIALIZES — an audit path that reads mid-flight rounds keeps its rounds OFF the async queue (a diagnostic must not reorder the schedule it observes); (e) FEATURE-OFF BYTE-IDENTITY — unset/zero leaves the host untouched (the env law). REGIME: decode-lane one-row projections keyed by token (block-0 qkv/zba, embedding lookups with side outputs, tied-head first-block paths); any memo whose producer bits a hot-swap mechanism can change. ANTI-REGIMES: projections whose input carries position/state (no dependence proof — no memo); producers with a runtime retune that only changes TIMING (bit-stable — memo composes); whole-cache invalidation classes (entries_89 snapshot-state-kv-prefix owns KV-prefix snapshot validity — compose; entries_77 thread-local-codec-context-reuse owns STATEFUL-HANDLE reuse, not result memo — distinct axis; gpu_04 host-cache-immutable-device-weights owns weight immutability — the producer-stability premise THIS names, compose). UPSTREAM: the source's own landed opt-in at the pin — decision content. Fixture: fixtures/b519_perf_fixtures.rs f519_rp2 (the trap: a memo installed under an armed override serves the old kernel's bits; the fixed admission refuses by name; the dependence arm proves position never enters (same id at two positions, identical bits); the full-id arm refuses aliasing; the byte-identity arm leaves the unarmed host untouched). Plan 495 / Batch 519.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── RP3: a visibility-gated skip may skip the work but must not
        // lose the CHANGE SIGNAL — the skipped tick's dirty state
        // evaporates at frame end and re-visible output goes stale ──
        // Source: bevyengine/bevy @ dd2c413 (#26969), MIT OR Apache-2.0.
        PerfRule {
            rule_id: "visibility-gated-skip-preserves-its-change-flags".to_string(),
            name: "Visibility-gated skips must consume change flags first".to_string(),
            category: "complexity".to_string(),
            buggy_code: r#"// buggy_code: the layout update filters cameras by sprite-visibility
// class BEFORE checking the change flags. With every entity off
// screen (or on the first frame before visibility runs) no camera
// passes the filter — the change flags are never consumed, and once
// the frame ends those ticks are lost. Moving the text back on
// screen leaves it permanently stale; it can never catch up.
#![allow(dead_code)]

#[derive(Default)]
struct Text2d {
    text: String,
    layout_done: bool,
    changed: Option<u64>, // the change tick, cleared at frame end
}

#[derive(Default)]
struct Camera {
    visible_sprites: usize,
}

struct Frame {
    tick: u64,
    ended: bool,
}

fn update_layout_buggy(cameras: &[Camera], text: &mut Text2d, frame: &mut Frame) {
    // the visibility filter gates EVERYTHING — including the flag read
    if !cameras.iter().any(|c| c.visible_sprites > 0) {
        return; // skipped: `changed` stays set until the frame ends…
    }
    if text.changed.take().is_some() {
        text.layout_done = true; // …and a tick lost at frame end is lost forever
    }
    let _ = frame;
}
"#
            .to_string(),
            fixed_code: r#"// fixed_code: the change flags are consumed BEFORE (independent of)
// the visibility filter — a skipped frame's dirty state survives the
// skip, so re-visible output updates on the first visible frame. The
// filter still skips the WORK; only the signal is frame-independent.
#![allow(dead_code)]

#[derive(Default)]
struct Text2d {
    text: String,
    layout_pending: bool, // survives off-screen frames
    changed: Option<u64>,
}

#[derive(Default)]
struct Camera {
    visible_sprites: usize,
}

struct Frame {
    tick: u64,
    ended: bool,
}

fn update_layout_fixed(cameras: &[Camera], text: &mut Text2d, frame: &mut Frame) {
    // consume the change signal FIRST — visibility never gates it
    if text.changed.take().is_some() {
        text.layout_pending = true;
    }
    // the WORK stays visibility-gated (the skip is the perf win)
    if !cameras.iter().any(|c| c.visible_sprites > 0) || !text.layout_pending {
        return;
    }
    text.layout_pending = false; // done while visible; off-screen work skipped
    text.layout_done_marker();
    let _ = frame;
}

impl Text2d {
    fn layout_done_marker(&mut self) {
        self.text.push('\u{2713}'); // the layout pass happened
    }
}
"#
            .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-domain — the win metric is CORRECTNESS of a skip path (re-visible output updates; an off-screen grow becomes visible), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: bevyengine/bevy @ dd2c413 \"Fix Text2d not updating when off screen (#26969)\" (fixes #26968), MIT OR Apache-2.0 — the commit body attributed verbatim: \"When all Sprite and Text2d entities are off screen (or hidden, or on the first frame before CheckVisibility runs), VisibleEntities on the camera contains no Sprite visibility-class entities. update_text2d_layout filtered cameras using !visible_entities.get(TypeId::of::<Sprite>()).is_empty(), yielding no target scale factor and skipping layout before checking single-frame change flags like text2d.is_changed(), bounds.is_changed(), or hinting.is_changed(). Once the frame ended, those change ticks were lost, so moving the Text2d back on screen left it permanently displaying stale text (and off-screen text that grew wide enough to enter the frustum could never update its Aabb to become visible).\" THE LAW: (a) THE SIGNAL OUTLIVES THE FILTER — a visibility-gated skip may skip the WORK but must consume (or durably carry) the change signal BEFORE the filter: change ticks are frame-scoped, so a skipped tick's dirty state evaporates at frame end and the re-visible consumer never learns it changed; (b) THE ONE-WAY STALENESS IS THE FAILURE SHAPE — the bug is not a wrong frame, it is a PERMANENT one: the flag-less path can never catch up (re-visible text stays stale forever; the newly-visible Aabb never recomputes), so any test must exercise the re-entry transition, not one skipped frame; (c) THE FIRST-FRAME HOLE IS THE SAME CLASS — visibility itself is uninitialized on the first frame (CheckVisibility has not run); a filter keyed on visibility classes silently skips frame one too — the signal-first order covers both holes with one rule; (d) THE SKIP STAYS — the fix keeps the visibility gate on the work (the perf win is real); only the signal read moves out from under it. REGIME: frame/tick schedulers with visibility or activity gating (render-adjacent layout passes, ECS systems filtered by visibility classes, UI update passes keyed on window exposure, any skip keyed on a predicate computed LATER than the change flags). ANTI-REGIMES: skips whose predicate is computed from state that does not expire (a config flag read every frame — the skip cannot lose a signal); work with no dirty-state semantics (recompute is idempotent and cheap — no catch-up contract to break); deferred-work queues that PERSIST the signal themselves (the queue IS the durable carry — compose: the rule binds where no queue exists). UPSTREAM: merged in bevy main at the pin — decision content, never a PR. Fixture: fixtures/b519_perf_fixtures.rs f519_rp3 (the trap: all cameras empty → the buggy filter returns, the frame ends, the tick is lost, re-entry never updates; the fixed order consumes the flag first — the pending marker survives the off-screen frames and the first visible frame lays out; the first-frame arm (visibility uninitialized) updates too; the skip-stays arm proves visible idle frames do no layout work). Plan 495 / Batch 519.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
