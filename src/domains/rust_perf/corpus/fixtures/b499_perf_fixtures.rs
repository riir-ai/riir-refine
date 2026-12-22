//! Batch 499 `rust_perf` fixture preflight — the llama.cpp scheduler
//! grow-in-place transcription (Plan 476 / the 12-12 delta-sweep staged
//! pool). Source: github.com/ggml-org/llama.cpp @
//! `2ce91a907516f72be176f3bd9eb39a578b033060` (#34398, MIT; quotes
//! verified at the clone 2026-12-12, pin ancestor of HEAD, drift +8;
//! ORIGINAL MODELS ONLY — the transcription law: original reproductions
//! of the DECISION, zero source pasted).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 -o /tmp/b499_perf b499_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f499_r1a`  grow-in-place keeps assignments: a scheduler sized for
//!   16 nodes takes a bigger graph without asserting, grows to ≥ 2n,
//!   and a tensor assigned to backend B before the growth still
//!   answers B after (the re-insertion law — backend id AND copy flag
//!   carried); the naive grow-and-reset twin loses the assignment
//!   (shown + detected).
//! - `f499_r2a`  policy-vs-size reuse predicate: the fixed `can_reuse`
//!   admits a graph larger than the scheduler was sized for (size
//!   never forces recreation — the dropped `max_nodes <= other`
//!   clause); the pre-fix twin refuses it; flipping parallel or
//!   `op_offload` refuses under BOTH.
//! - `f499_r3a`  copies-not-kept: a reserve WITHOUT reset after a split —
//!   the split's copies (which lived in the context buffer the growth
//!   frees) are NOT reused (fresh copy slots) while assignments ARE
//!   kept; the stale-copy-reuse twin is detected as the defect.
//! - `f499_r4a`  half-full + sync: repeated grows keep size == 2n with
//!   the hash at most half full (live*2 ≤ size every time); a growth
//!   with a previous graph in flight synchronizes the backends once
//!   and leaves `cur_copy` untouched; a fitting graph neither grows nor
//!   syncs.

#![allow(dead_code)]

use std::process::exit;

// ── the fixed model: grow-in-place ──────────────────────────────────────
mod grow_in_place {
    pub type TensorId = u64;
    pub type BackendId = i32; // -1 = unassigned

    #[derive(Clone, Copy)]
    pub struct Entry {
        pub tensor: TensorId,
        pub backend_id: BackendId,
        pub requires_copy: bool,
    }

    #[derive(Clone)]
    pub struct SchedParams {
        pub max_nodes: usize,
        pub parallel: bool,
        pub op_offload: bool,
    }

    pub struct Scheduler {
        pub params: SchedParams, // max_nodes is the INITIAL sizing only
        pub table: Vec<Option<Entry>>,
        pub copies: Vec<Option<TensorId>>, // split copies — NOT kept across growth
        pub context_buffer_freed: u32,
        pub backend_syncs: u32,
        pub cur_copy: usize, // the copy cursor: a growth never touches it
        pub compute_buffer_bytes: usize,
    }

    impl Scheduler {
        pub fn new(p: &SchedParams) -> Self {
            let n = p.max_nodes.max(1);
            Self {
                params: p.clone(),
                table: vec![None; n],
                copies: vec![None; n],
                context_buffer_freed: 0,
                backend_syncs: 0,
                cur_copy: 0,
                compute_buffer_bytes: n * 64,
            }
        }

        // policy keys recreation; the sizing input never does —
        // a scheduler grows to fit larger graphs, max_nodes only
        // sizes a new one (the `max_nodes <= other` clause is gone).
        pub fn can_reuse(&self, new: &SchedParams) -> bool {
            new.parallel == self.params.parallel && new.op_offload == self.params.op_offload
        }

        pub fn fit_graph(&mut self, n_nodes: usize) {
            if self.table.len() >= n_nodes {
                return;
            }
            // the previous graph may still use the split inputs in the
            // context buffer: synchronize WITHOUT the full synchronize
            // so cur_copy never changes
            self.backend_syncs += 1;
            self.set_graph_size(n_nodes * 2);
        }

        // grow the tables and re-insert the live entries WITH their
        // backend ids and copy flags; copies fresh (the context buffer
        // they lived in is freed here).
        pub fn set_graph_size(&mut self, n: usize) {
            let mut grown = vec![None; n];
            for e in self.table.iter().flatten() {
                let mut k = (e.tensor as usize) % n;
                while grown[k].is_some() {
                    k = (k + 1) % n;
                }
                grown[k] = Some(*e);
            }
            self.table = grown;
            self.copies = vec![None; n]; // copies are NOT kept
            self.context_buffer_freed += 1;
            self.compute_buffer_bytes = n * 64;
        }

        pub fn set_backend(&mut self, t: TensorId, b: BackendId) {
            self.insert(Entry {
                tensor: t,
                backend_id: b,
                requires_copy: false,
            });
        }

        pub fn insert(&mut self, e: Entry) {
            let n = self.table.len();
            let mut k = (e.tensor as usize) % n;
            while self.table[k].is_some() {
                k = (k + 1) % n;
            }
            self.table[k] = Some(e);
        }

        pub fn mark_split_copy(&mut self, t: TensorId) {
            let slot = (t as usize) % self.copies.len();
            self.copies[slot] = Some(t);
        }

        pub fn backend_of(&self, t: TensorId) -> Option<BackendId> {
            self.probe(t).map(|e| e.backend_id)
        }

        pub fn requires_copy_of(&self, t: TensorId) -> Option<bool> {
            self.probe(t).map(|e| e.requires_copy)
        }

        fn probe(&self, t: TensorId) -> Option<Entry> {
            let n = self.table.len();
            let mut k = (t as usize) % n;
            for _ in 0..n {
                match self.table[k] {
                    Some(e) if e.tensor == t => return Some(e),
                    Some(_) => k = (k + 1) % n,
                    None => return None,
                }
            }
            None
        }
    }
}

// ── the pre-fix twins ───────────────────────────────────────────────────
mod pre_fix {
    use super::grow_in_place::{SchedParams, Scheduler};

    // the dropped clause: size participates in the reuse decision —
    // a bigger graph refuses reuse and the caller rebuilds wholesale.
    pub fn can_reuse_with_size(cur: &SchedParams, new: &SchedParams) -> bool {
        new.parallel == cur.parallel
            && new.op_offload == cur.op_offload
            && new.max_nodes <= cur.max_nodes
    }

    // the naive "grow": recreate the tables EMPTY — every assignment
    // and every copy is wiped with the old context buffer.
    pub fn grow_naive_reset(s: &mut Scheduler, n_nodes: usize) {
        s.table = vec![None; n_nodes];
        s.copies = vec![None; n_nodes];
        s.compute_buffer_bytes = n_nodes * 64;
    }

    // the stale-copy twin: grow the hash table but CARRY the old copy
    // slots over — the copies dangled with the freed context buffer,
    // so the carried pointers are garbage the consumer would reuse.
    pub fn grow_stale_copies(s: &mut Scheduler, n_nodes: usize) {
        let old_copies = s.copies.clone();
        let mut grown = vec![None; n_nodes];
        for e in s.table.iter().flatten() {
            let mut k = (e.tensor as usize) % n_nodes;
            while grown[k].is_some() {
                k = (k + 1) % n_nodes;
            }
            grown[k] = Some(*e);
        }
        s.table = grown;
        s.copies = vec![None; n_nodes];
        for (slot, c) in old_copies.into_iter().enumerate() {
            if c.is_some() {
                s.copies[slot] = c; // carried across the freed context buffer
            }
        }
    }
}

// ── arm harness ─────────────────────────────────────────────────────────
static mut RUNS: usize = 0;
static mut FAILURES: usize = 0;

fn report(name: &str, ok: bool, why: &str) {
    unsafe { RUNS += 1 };
    if ok {
        println!("PASS {name}");
    } else {
        println!("FAIL {name}: {why}");
        unsafe { FAILURES += 1 };
    }
}

// ── arm 1: grow-in-place keeps assignments ──────────────────────────────
mod r1 {
    use super::grow_in_place::{SchedParams, Scheduler};
    use super::pre_fix;
    use super::report;

    pub fn f499_r1a() {
        let p0 = SchedParams {
            max_nodes: 16,
            parallel: false,
            op_offload: false,
        };
        let mut s = Scheduler::new(&p0);

        // assignments made while the graph was built
        s.set_backend(7, 1);
        s.insert(super::grow_in_place::Entry {
            tensor: 9,
            backend_id: 2,
            requires_copy: true,
        });
        s.mark_split_copy(7);

        // a bigger graph arrives: growth, not an assert
        s.fit_graph(40);

        let ok = s.table.len() == 80
            && s.backend_of(7) == Some(1)
            && s.backend_of(9) == Some(2)
            && s.requires_copy_of(9) == Some(true)
            && s.compute_buffer_bytes == 80 * 64;
        report(
            "f499_r1a grow-in-place keeps assignments",
            ok,
            "the grown scheduler lost a backend assignment / copy flag / capacity",
        );

        // the naive twin: grow-and-reset loses the assignment (shown +
        // detected)
        let mut t = Scheduler::new(&p0);
        t.set_backend(7, 1);
        pre_fix::grow_naive_reset(&mut t, 80);
        let lost = t.backend_of(7).is_none();
        report(
            "f499_r1a the reset twin loses the assignment (detected)",
            lost,
            "the grow-and-reset twin KEPT the assignment — the defect is not modeled",
        );
    }
}

// ── arm 2: policy-vs-size reuse predicate ───────────────────────────────
mod r2 {
    use super::grow_in_place::{SchedParams, Scheduler};
    use super::pre_fix;
    use super::report;

    pub fn f499_r2a() {
        let cur_p = SchedParams {
            max_nodes: 16,
            parallel: false,
            op_offload: false,
        };
        let s = Scheduler::new(&cur_p);

        // a grown graph: the fixed predicate reuses, the pre-fix one
        // refuses (wholesale recreation)
        let grown = SchedParams {
            max_nodes: 40,
            parallel: false,
            op_offload: false,
        };
        let ok_size = s.can_reuse(&grown) && !pre_fix::can_reuse_with_size(&cur_p, &grown);

        // policy flips refuse under BOTH
        let par = SchedParams {
            max_nodes: 40,
            parallel: true,
            op_offload: false,
        };
        let off = SchedParams {
            max_nodes: 40,
            parallel: false,
            op_offload: true,
        };
        let ok_policy = !s.can_reuse(&par) && !s.can_reuse(&off);

        report(
            "f499_r2a policy-vs-size reuse predicate",
            ok_size && ok_policy,
            "size forced recreation, or a policy flip was admitted",
        );
    }
}

// ── arm 3: copies-not-kept ──────────────────────────────────────────────
mod r3 {
    use super::grow_in_place::{Entry, SchedParams, Scheduler};
    use super::pre_fix;
    use super::report;

    pub fn f499_r3a() {
        let p0 = SchedParams {
            max_nodes: 16,
            parallel: false,
            op_offload: false,
        };
        let mut s = Scheduler::new(&p0);

        // a split ran: tensor 7's copy lives in the context buffer,
        // an assignment survives beside it
        s.set_backend(7, 1);
        s.mark_split_copy(7);
        let copy_slot_before = (7usize) % s.copies.len();
        let had_copy = s.copies[copy_slot_before].is_some();

        // a reserve WITHOUT reset (the mtmd case): the scheduler grows,
        // the context buffer is freed — the split copies are NOT reused
        s.fit_graph(40);
        let copy_slot_after = (7usize) % s.copies.len();
        let ok = had_copy
            && !s.copies[copy_slot_after].is_some()
            && s.copies.iter().all(|c| c.is_none())
            && s.backend_of(7) == Some(1)
            && s.context_buffer_freed == 1;
        report(
            "f499_r3a copies-not-kept on a no-reset growth",
            ok,
            "a stale copy survived the freed context buffer, or an assignment was lost",
        );

        // the stale-copy-reuse twin: carrying the copy slots across the
        // freed context buffer is the defect — detected here
        let mut t = Scheduler::new(&p0);
        t.set_backend(7, 1);
        t.mark_split_copy(7);
        pre_fix::grow_stale_copies(&mut t, 80);
        let slot = (7usize) % t.copies.len();
        let stale = t.copies[slot].is_some();
        report(
            "f499_r3a the stale-copy twin detected",
            stale,
            "the honest model must show the carried copy slot the fixed form clears",
        );
        let _ = Entry {
            tensor: 0,
            backend_id: 0,
            requires_copy: false,
        }; // keep the import honest
    }
}

// ── arm 4: half-full + sync ─────────────────────────────────────────────
mod r4 {
    use super::grow_in_place::{SchedParams, Scheduler};
    use super::report;

    pub fn f499_r4a() {
        let p0 = SchedParams {
            max_nodes: 16,
            parallel: false,
            op_offload: false,
        };
        let mut s = Scheduler::new(&p0);

        // repeated grows: size == 2n every time, load ≤ 0.5 every time
        let mut ok_shape = true;
        for n in [40usize, 100, 300] {
            // entries live in the table between grows
            s.set_backend((n as u64) + 1, 1);
            let before_syncs = s.backend_syncs;
            s.fit_graph(n);
            let live = s.table.iter().filter(|e| e.is_some()).count();
            ok_shape &= s.table.len() == 2 * n && live * 2 <= s.table.len();
            ok_shape &= s.backend_syncs == before_syncs + 1;
        }
        report(
            "f499_r4a half-full growth across repeated fits",
            ok_shape,
            "a growth was not 2n, or the table ran past half full",
        );

        // a fitting graph: no growth, no sync
        let before = (s.table.len(), s.backend_syncs, s.cur_copy);
        s.fit_graph(10);
        let after = (s.table.len(), s.backend_syncs, s.cur_copy);
        report(
            "f499_r4a a fitting graph neither grows nor syncs",
            before == after,
            "a fitting graph triggered a growth or a sync",
        );

        // a growth in flight: the backends sync, cur_copy is untouched
        s.cur_copy = 3;
        let syncs = s.backend_syncs;
        s.fit_graph(1000);
        let ok_flight = s.backend_syncs == syncs + 1 && s.cur_copy == 3;
        report(
            "f499_r4a growth-in-flight syncs without touching cur_copy",
            ok_flight,
            "the growth disturbed the copy cursor or skipped the backend sync",
        );
    }
}

fn main() {
    r1::f499_r1a();
    r2::f499_r2a();
    r3::f499_r3a();
    r4::f499_r4a();
    let failures = unsafe { FAILURES };
    let runs = unsafe { RUNS };
    if failures == 0 {
        println!("b499_perf fixtures: {runs}/{runs} checks green (4 arms)");
    } else {
        println!("b499_perf fixtures: {failures}/{runs} check(s) FAILED");
        exit(1);
    }
}
