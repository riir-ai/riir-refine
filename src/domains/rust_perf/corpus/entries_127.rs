// Batch 459 — the 12-02 delta-sweep staged pool's rust_perf slice (Plan 443,
// the pool record: `.distill/001_mining_queue_snapshot.md` "STAGED LEADS
// ADDENDUM — 12-02 delta sweep" + the 2026-12-04 T0 freshness receipt).
// Source: ml-explore/mlx @ `b16ae44524713ebcb6399b63cdde1541acaeb1bd` ("Make
// config::get faster" #5024 — the lead commit IS the pin; MIT; T0 re-clone
// 2026-12-07, tip drift +16 disclosed, every quote byte-verified at the pin:
// config.cpp's three-tier `get` + the read-through `list.back().push_back(*it)
// // copy to fast scoped configs` + `clear_cached_configs()` =
// `cached_configs().fill({})` at every write path + config.h's
// `// Only used by very frequently accessed configs.` enum + the
// `ConfigDict = std::vector<std::pair<std::string, int>>` swap).
//
// ONE rust_perf rule — R3 `global-config-read-through-thread-local-shadow`
// (caching, suggestion-only NotBenchable-by-domain: the win metric is the
// MLX C++ config surface's lock traffic; the validator prices OUR Rust
// config reads — the law is decision content, fixtures original).
//
// T1 dedup (landing HEAD 60b3b8df, 3+ vocabularies): `thread_local|read
// .?through|config.?cache|wholesale.?invalid|scoped.?config|shadow` over
// src/domains/rust_perf/ — the nearest kin is `single-entry-last-key-
// lookup-cache-hash-avoidance` (entries_66, Batch 334): a ONE-SLOT memo of
// the SAME key streak, owned by the reading pass; THIS is an N-slot
// enum-indexed hot tier + a full thread-local shadow of a LOCKED global
// with wholesale invalidation — the read-through-promotion-of-a-LOCKED-
// lookup axis has ZERO owners (entries_02/04/06/15/18/114 hits are the
// thread_local scratch-buffer family, the lock-guard narrow accessor, and
// the page-cache mmap family — none a config-shadow law).

use crate::domains::rust_perf::PerfRule;

#[must_use]
pub fn b459_rules() -> Vec<PerfRule> {
    vec![r3_global_config_read_through_thread_local_shadow()]
}

// ---------------------------------------------------------------------------
// R3 — global-config-read-through-thread-local-shadow
// ---------------------------------------------------------------------------
#[must_use]
#[allow(clippy::too_many_lines)] // the notes carry the full adjudication (the corpus convention)
fn r3_global_config_read_through_thread_local_shadow() -> PerfRule {
    let name = "a hot config/setting lookup guarded by a shared lock gets a per-thread shadow: the FIRST locked hit is PROMOTED into a thread-local tier the reader owns, and every write path invalidates the whole shadow wholesale — the locked global is read at most once per (thread, name) between writes".to_string();
    let notes = "DECISION CONTENT, suggestion-only NotBenchable-by-domain (the win metric is the source's lock traffic on ITS C++ surface; the validator prices OUR Rust config reads — the law is decision content, fixtures original; the Batch-136 annotation class). SOURCE: ml-explore/mlx @ `b16ae44524713ebcb6399b63cdde1541acaeb1bd` ('Make config::get faster' #5024 — the lead commit IS the pin; MIT; T0 re-clone 2026-12-07, tip drift +16 disclosed, quotes byte-verified at the pin). THE THREE-TIER READ PATH, config.cpp verbatim: (1) the hot tier `thread_local std::array<std::pair<bool, int>, NUM_CACHED_CONFIGS> configs` indexed by an ENUM — config.h `// Only used by very frequently accessed configs.` with members MLX_MAX_OPS_PER_BUFFER / MLX_MAX_MB_PER_BUFFER / MLX_ENABLE_TF32 (an enum key is a zero-cost slot: no string compare, no hash); (2) the scoped tier `thread_local std::list<ConfigDict> configs = {{}}` (the ScopedUpdate stack — least recently pushed wins); (3) the global `global_configs()` under `std::shared_mutex`. THE READ-THROUGH PROMOTION is the decision content — the locked global's hit is COPIED into the thread's own fast tier before returning: `list.back().push_back(*it); // copy to fast scoped configs`; the env fallback lands the same way (`list.back().push_back({name, val})`), so after the first (thread, name) read the lock is never taken again for that name. THE WHOLESALE INVALIDATION is the soundness half: every write path — `update()`, the `ScopedUpdate` ctor, its copy ctor, and its dtor — calls `clear_cached_configs()` = `cached_configs().fill({})` (generation-free: the whole shadow drops, no per-key tracking), sound BECAUSE config is write-rare / read-hot; a hot-write surface would churn the shadow and the tier would be dead weight (the regime condition). THE SMALL-MAP SWAP is the second atom (never a second rule): `ConfigDict = std::vector<std::pair<std::string, int>>` replacing `std::unordered_map` — `config_get` walks with `it->first == name` and `config_update` overwrites-in-place or push_back; over a handful of entries a linear string compare beats hashing + bucket probing (the entries_05 dense-slot / entries_76 small-map regime, carried as this rule's atom). ⛔ ADJUDICATION (both directions, in-rule): `single-entry-last-key-lookup-cache-hash-avoidance` (entries_66, Batch 334) is the nearest kin — a ONE-SLOT memo of the SAME-KEY STREAK owned by the reading pass (hit = the previous lookup's key repeats); THIS is an N-SLOT tier (a per-name slot: interleaved names all stay hot) + a shadow OF A LOCKED GLOBAL (the promotion moves the data across the lock boundary, not just the hash work) + wholesale invalidation driven by WRITES (entries_66 has no invalidation story — its window is the read-stable streak). They compose: an enum-keyed hot name uses the one-slot memo per call site; a locked map uses this rule. `hasher-choice-by-key-provenance-not-habit` (entries_88) owns the hasher policy axis (which hash for keys you control) — orthogonal to whether the locked lookup is promoted at all. The thread_local SCRATCH-BUFFER family (entries_02/06 — reader buffers, steal-batch slots) shares only the thread_local spelling; no lock-promotion law there. REGIME: process-wide settings read on hot paths (per-op flags, buffer sizing, format toggles) under a shared lock; env-sourced config re-read per call. ANTI-REGIMES: write-hot config (invalidation churn — the tier never warms); per-request scoped config only (no global to shadow); a config read once at boot (nothing to shadow). UPSTREAM: n/a (their landed decision — P113 present-at-pin). Fixture b459_perf F3 (the three-tier hit walk: the second same-name read never touches the lock; the write drops the whole shadow; the enum slot hits before the scoped list; the tamper arm — a write that forgets the invalidation serves a stale value, the soundness half is load-bearing). Plan 443 (the 12-02 delta-sweep staged pool, slice A). Batch 459. FACE (Batch 608, count-neutral, the DEFAULT-FREEZE HAZARD instance — ml-explore/mlx PR #5214 merge d21fc3576d72f07705f003b8fd7910d3ae777276, MIT, clone .raw/mlx-pr5214 checkout verified at the merge THIS batch, quotes byte-verified at the pin): the promotion caches the DEFAULT ARGUMENT TOO — a call-site-variable default is frozen at the first read, and a context-dependent default silently never updates. In-source authority at the merge (scaled_dot_product_attention.cpp, sdpa_vjp_blocks): '// The first lookup caches its default, so the default must not vary.' followed by the fix shape 'int blk = config::get(\"MLX_SDPA_VJP_BLOCK\", 0); if (blk <= 0) { blk = default_block; }' — read a FIXED sentinel (0 = unset), resolve the context-dependent default OUTSIDE the getter (here: the window-derived tile ladder). The hazard's real-world bite is IN-SOURCE: the read-through optimization landed ~12-02 (#5024, this rule's own source) and this comment was added 12-21 — the SDPA vjp block-size selection was the victim within three weeks, exactly the silent-freeze class (no error, one stale constant, a wrong tile for every later feed). The tier's wholesale invalidation cannot help: a write to the config name would clear the shadow, but the hazard is the DEFAULT path — the config is never written, the context just changed. EXTENSION the face carries over the host law: the shadow caches (name → value) hits; THIS freezes (key → fallback-default) misses — the promoted tier must either never cache misses, or cache only a sentinel and let the caller resolve context every call. The b608_fixtures f608_r2 arms pin both shapes (the variable-default freeze; the sentinel + resolve-outside fix answering each context freshly; the explicit operator override passing through). Batch 608 / Plan 601 / Research 606.".to_string();
    PerfRule {
        rule_id: "global-config-read-through-thread-local-shadow".to_string(),
        name,
        category: "caching".to_string(),
        buggy_code: r"//! ANTI-PATTERN: a hot settings read takes the shared lock EVERY call —
//! the global map is the only tier, so per-op flags pay lock traffic on
//! every op. ORIGINAL machinery (never source paste); the law it
//! demonstrates is cited to mlx #5024 in the rule's context_notes.
//!
//! Reads (buggy): every get() contends on the RwLock — even the same
//! name the thread read a microsecond ago.

use std::sync::RwLock;
use std::collections::HashMap;

pub struct Config {
    global: RwLock<HashMap<String, i64>>,
}

impl Config {
    pub fn get(&self, name: &str, default: i64) -> i64 {
        // THE DEFECT: the lock is on EVERY read path — the hot per-op
        // flag pays shared-lock traffic each call, and an env fallback
        // re-parses per call too.
        if let Ok(map) = self.global.read() {
            if let Some(v) = map.get(name) {
                return *v;
            }
        }
        default
    }

    pub fn update(&self, name: &str, val: i64) {
        self.global.write().unwrap().insert(name.to_string(), val);
    }
}"
        .to_string(),
        fixed_code: r"// FIXED: the three-tier read — an enum-keyed per-thread hot tier, a
// per-thread scoped list, and the locked global LAST. The locked hit is
// PROMOTED into the thread's own tier (read through: the lock is paid at
// most once per (thread, name) between writes), and every write path
// invalidates the whole shadow wholesale — sound because config is
// write-rare / read-hot.

use std::sync::RwLock;
use std::collections::HashMap;

/// The hot tier's slot keys — only the very frequently accessed names.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HotConfig {
    MaxOpsPerBuffer,
    MaxBytesPerBuffer,
    EnableFastMath,
    NumSlots,
}

struct Slot {
    valid: bool,
    val: i64,
}

pub struct Config {
    global: RwLock<HashMap<String, i64>>,
}

thread_local! {
    /// The per-thread shadow: enum slots + the promoted scoped rows.
    static SHADOW: std::cell::RefCell<(Vec<Slot>, Vec<(String, i64)>)> =
        std::cell::RefCell::new((vec![Slot { valid: false, val: 0 }; HotConfig::NumSlots as usize], Vec::new()));
}

impl Config {
    pub fn get_hot(&self, key: HotConfig, name: &str, default: i64) -> i64 {
        // Tier 1: the enum slot — no lock, no string work.
        if let Some(v) = SHADOW.with(|s| {
            let (slots, _) = &*s.borrow();
            slots[key as usize].valid.then_some(slots[key as usize].val)
        }) {
            return v;
        }
        // Tier 3: the locked global — the hit is PROMOTED before returning.
        let val = self.global
            .read()
            .ok()
            .and_then(|m| m.get(name).copied())
            .unwrap_or(default);
        SHADOW.with(|s| {
            let (slots, _) = &mut *s.borrow_mut();
            slots[key as usize] = Slot { valid: true, val };
        });
        val
    }

    pub fn update(&self, name: &str, val: i64) {
        // THE SOUNDNESS HALF: every write drops the WHOLE shadow
        // (wholesale, generation-free) before touching the global.
        SHADOW.with(|s| {
            let (slots, list) = &mut *s.borrow_mut();
            for slot in slots.iter_mut() {
                slot.valid = false;
            }
            list.clear();
        });
        self.global.write().unwrap().insert(name.to_string(), val);
    }
}"
        .to_string(),
        context_notes: Some(notes),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}
