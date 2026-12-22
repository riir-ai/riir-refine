//! Batch 459 `rust_perf` fixture preflight — the 12-02 delta-sweep staged
//! pool's `rust_perf` slice (Plan 443; the pool record in
//! `.distill/001_mining_queue_snapshot.md`). Source: ml-explore/mlx @
//! `b16ae445` ("Make `config::get` faster" #5024, MIT — the lead commit IS
//! the pool pin; T0 re-clone 2026-12-07, tip drift +16 disclosed, quotes
//! byte-verified at the pin). Original plain-Rust synthesis — the
//! three-tier shadow LAW re-authored as a neutral config machine, never
//! upstream code, no external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b459_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R3 `global-config-read-through-thread-local-shadow`):
//! - `f459_r3a` THE READ-THROUGH PROMOTION: the second same-name read on
//!   the thread never touches the lock (the lock's acquisition count is
//!   1 after N reads between writes); the enum-slot hit beats the
//!   scoped list (the hot tier answers without string work).
//! - `f459_r3b` THE WHOLESALE INVALIDATION: a write drops the WHOLE
//!   shadow — the next read re-locks and observes the new value (and
//!   the enum slot AND the promoted list row both drop).
//! - `f459_r3c` THE ENUM SLOT: a hot key survives interleaved reads of
//!   other names (N-slot, not a one-slot streak memo — the `entries_66`
//!   adjudication's fixture half).
//! - `f459_r3d` THE TAMPER (the falsifier): a write path that forgets the
//!   invalidation serves a STALE value — the soundness half is
//!   load-bearing.
//! - `f459_r3e` THE SMALL-MAP SWAP: the linear-compare dict answers the
//!   handful-entry lookup and matches the reference map on every name.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

// ================================================================ the model
//
// A global settings map under a lock + a per-thread shadow (enum slots
// + promoted rows). The lock counts its acquisitions so the fixture can
// assert the promotion (the win axis) and the invalidation (the
// soundness axis) from OBSERVED lock traffic.

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // MaxBytes/FastMath stand for the source's other hot rows
enum Hot {
    MaxOps,
    MaxBytes,
    FastMath,
    Num,
}

#[derive(Clone, Copy)]
struct Slot {
    valid: bool,
    val: i64,
}

struct Shadow {
    slots: Vec<Slot>,
    promoted: Vec<(String, i64)>,
}

impl Shadow {
    fn new() -> Self {
        Self {
            slots: vec![Slot { valid: false, val: 0 }; Hot::Num as usize],
            promoted: Vec::new(),
        }
    }
    fn drop_whole(&mut self) {
        for s in self.slots.iter_mut() {
            s.valid = false;
        }
        self.promoted.clear();
    }
}

struct Config {
    global: RwLock<HashMap<String, i64>>,
    lock_acquires: AtomicUsize,
    shadow: RefCell<Shadow>, // the modeled per-thread tier
}

impl Config {
    fn new(rows: &[(&str, i64)]) -> Self {
        Self {
            global: RwLock::new(rows.iter().map(|(k, v)| (k.to_string(), *v)).collect()),
            lock_acquires: AtomicUsize::new(0),
            shadow: RefCell::new(Shadow::new()),
        }
    }

    fn get_hot(&self, key: Hot, name: &str, default: i64) -> i64 {
        // Tier 1: the enum slot — no lock, no string work. Hot::Num is
        // the "not an enum-slot name" sentinel: it skips straight to the
        // promoted rows / the locked global.
        if key != Hot::Num {
            if let Some(v) = self.shadow.borrow().slots[key as usize]
                .valid
                .then_some(self.shadow.borrow().slots[key as usize].val)
            {
                return v;
            }
        }
        // Tier 2: the promoted rows (the shadow's list half).
        if let Some((_, v)) = self.shadow.borrow().promoted.iter().rev().find(|(k, _)| k == name) {
            return *v;
        }
        // Tier 3: the locked global — the hit is PROMOTED before returning.
        self.lock_acquires.fetch_add(1, Ordering::SeqCst);
        let val = self
            .global
            .read()
            .ok()
            .and_then(|m| m.get(name).copied())
            .unwrap_or(default);
        let mut sh = self.shadow.borrow_mut();
        if key != Hot::Num {
            sh.slots[key as usize] = Slot { valid: true, val };
        } else {
            sh.promoted.push((name.to_string(), val));
        }
        val
    }

    fn update(&self, name: &str, val: i64) {
        // THE SOUNDNESS HALF: every write drops the WHOLE shadow first.
        self.shadow.borrow_mut().drop_whole();
        self.lock_acquires.fetch_add(1, Ordering::SeqCst);
        self.global.write().unwrap().insert(name.to_string(), val);
    }
}

// ================================================================ arms

#[test]
fn f459_r3a_read_through_promotion_pays_the_lock_once() {
    let cfg = Arc::new(Config::new(&[("mlx_max_ops", 32), ("enable_tf32", 1)]));
    // N reads of the same name between writes: the lock is paid ONCE
    assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 32);
    for _ in 0..9 {
        assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 32);
    }
    assert_eq!(cfg.lock_acquires.load(Ordering::SeqCst), 1);
    // a DIFFERENT name pays its own once
    assert_eq!(cfg.get_hot(Hot::Num, "enable_tf32", 0), 1);
    assert_eq!(cfg.lock_acquires.load(Ordering::SeqCst), 2);
}

#[test]
fn f459_r3b_wholesale_invalidation_observes_the_write() {
    let cfg = Config::new(&[("mlx_max_ops", 32)]);
    assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 32);
    cfg.update("mlx_max_ops", 64);
    // the whole shadow dropped (slot AND promoted rows): the next read
    // re-locks and observes the new value
    assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 64);
    // the ScopedUpdate-dtor shape: any write path invalidates the whole
    cfg.update("other", 1);
    assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 64); // re-read, still fresh
    assert_eq!(cfg.lock_acquires.load(Ordering::SeqCst), 5); // get, upd, get, upd, get
}

#[test]
fn f459_r3c_the_enum_slot_survives_interleaved_names() {
    // N-SLOT, not a one-slot streak memo: reads of other names do not
    // evict the hot slot
    let cfg = Config::new(&[("a", 1), ("b", 2), ("mlx_max_ops", 32)]);
    assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 32);
    for (name, expect) in [("a", 1), ("b", 2), ("a", 1), ("b", 2)] {
        assert_eq!(cfg.get_hot(Hot::Num, name, 0), expect);
    }
    // the hot slot survived the interleaved traffic; the lock was paid
    // once per DISTINCT name (the promoted rows are a tier too)
    assert_eq!(cfg.get_hot(Hot::MaxOps, "mlx_max_ops", 0), 32);
    assert_eq!(cfg.lock_acquires.load(Ordering::SeqCst), 3);
}

#[test]
fn f459_r3d_tamper_a_write_that_forgets_invalidation_serves_stale() {
    struct BrokenConfig {
        global: RwLock<HashMap<String, i64>>,
        shadow: RefCell<Shadow>,
    }
    impl BrokenConfig {
        fn get(&self, name: &str, default: i64) -> i64 {
            if let Some((_, v)) = self.shadow.borrow().promoted.iter().rev().find(|(k, _)| k == name) {
                return *v;
            }
            let val = self
                .global
                .read()
                .unwrap()
                .get(name)
                .copied()
                .unwrap_or(default);
            self.shadow.borrow_mut().promoted.push((name.to_string(), val));
            val
        }
        /// THE TAMPER: the write path forgot the shadow drop.
        fn update(&self, name: &str, val: i64) {
            self.global.write().unwrap().insert(name.to_string(), val);
        }
    }
    let cfg = BrokenConfig {
        global: RwLock::new(HashMap::from([("mlx_max_ops".to_string(), 32)])),
        shadow: RefCell::new(Shadow::new()),
    };
    assert_eq!(cfg.get("mlx_max_ops", 0), 32);
    cfg.update("mlx_max_ops", 64);
    // the defect: the thread keeps serving the stale value forever
    assert_eq!(cfg.get("mlx_max_ops", 0), 32, "stale — the invalidation was load-bearing");
}

#[test]
fn f459_r3e_the_small_map_swap_matches_the_reference() {
    // the second atom: a linear-compare dict over a handful of entries
    // answers exactly what the reference map answers
    let entries: Vec<(String, i64)> = [
        ("max_ops", 32),
        ("max_bytes", 64),
        ("fast_math", 1),
        ("stream", 7),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), *v))
    .collect();
    let get_linear = |name: &str| -> Option<i64> {
        entries
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| *v)
    };
    let reference: HashMap<String, i64> = entries.iter().cloned().collect();
    for name in ["max_ops", "max_bytes", "fast_math", "stream", "missing"] {
        assert_eq!(get_linear(name), reference.get(name).copied());
    }
    // and the in-place update keeps the vector small (overwrite, not dup)
    let mut small = entries.clone();
    if let Some(it) = small.iter_mut().find(|(k, _)| k == "max_ops") {
        it.1 = 96;
    } else {
        small.push(("max_ops".to_string(), 96));
    }
    assert_eq!(small.len(), 4);
    assert_eq!(small.iter().find(|(k, _)| k == "max_ops").unwrap().1, 96);
}
