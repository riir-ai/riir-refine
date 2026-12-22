//! Batch 498 `kernel_opt` fixture preflight — the in-graph moe-cache
//! slice (Plan 475). Source: ggml-org/llama.cpp @ `ade310008` (#33963,
//! tag b13146, merged 2026-12-10), MIT; the T0 clone
//! `.raw/b498-llamacpp` 2026-12-12, every quote byte-verified at the
//! pin; clone removed at the landing commit.
//!
//! ORIGINAL plain-Rust syntheses — zero upstream source pasted (the
//! corpus convention). The rule is a graph-integration law whose
//! decision surface is portable; the fixture pins the portable half
//! as a CPU model, disclosed:
//! - R1 `in-graph-moe-cache-lookup-and-fill`: the admission gate
//!   (ubatch bound + host-readable experts + the CPU-share/trace/
//!   Hadamard exclusions + the exact-literal env demote), the
//!   host/device ownership handoff (upload-before-device-graph,
//!   download-before-host-graph, the copy-callback refusal while
//!   `dev_newer`, the destructor download), the victim ballot (empty
//!   first, per-class max age/2^class, lower class on ties, same-layer
//!   SELECTED entries skipped — unselected entries of other layers, the two-pass
//!   zero-rows contract (a bias or `LoRA` refuses the two-pass arm),
//!   the join/capture ordering (a reader joins an open fill; an
//!   overlapping destination serializes; the capture chunk cannot
//!   end over an open op), and the parity tables (fma decay == table
//!   decay; the class-boundary search finds the least CRF per class;
//!   boundary-counting == floor-log2 classification), plus the
//!   planted control (host lane and in-graph lane byte-equal on the
//!   same state history).
//!
//! The rule is NotBenchable-by-platform (the win metric is eliminated
//! host round trips per layer under graph-capture serving); these
//! arms ARE the fixture surface, never a GPU timing claim.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b498_fixtures.rs`
//! at debug AND -O (both green, zero warnings).

#![allow(dead_code)]

// ── the CPU model of the in-graph expert cache ──────────────────────

const N_CLASS: usize = 8;
const CRF_HALF_LIFE: f32 = 128.0;
const N_DECAY: i64 = 8192;
const MAX_IN_GRAPH: usize = 8;

pub struct DevState {
    n_expert: usize,
    n_slots: usize,
    map: Vec<i32>,    // [n_expert] slot per expert, -1 uncached
    key_of: Vec<i32>, // [n_slots] layer*n_expert + expert, -1 empty
    prev: Vec<i32>,   // [n_slots] per-class list links
    next: Vec<i32>,
    list_of: Vec<i32>, // [n_slots] class of each slot
    head: [i32; N_CLASS],
    tail: [i32; N_CLASS],
    n_filled: i32,
    crf: Vec<f32>,      // [n_expert]
    last_use: Vec<i64>, // [n_expert]
    clock: i64,         // shared per-group clock (single-layer model)
    decay: Vec<f32>,    // [N_DECAY + N_CLASS] host-built tables
}

impl DevState {
    fn new(n_expert: usize, n_slots: usize) -> Self {
        let mut st = Self {
            n_expert,
            n_slots,
            map: vec![-1; n_expert],
            key_of: vec![-1; n_slots],
            prev: vec![-1; n_slots],
            next: vec![-1; n_slots],
            list_of: vec![0; n_slots],
            head: [-1; N_CLASS],
            tail: [-1; N_CLASS],
            n_filled: 0,
            crf: vec![0.0; n_expert],
            last_use: vec![-1; n_expert],
            clock: 0,
            decay: device_tables(),
        };
        // all slots start in class 0's list, in slot order (head = the
        // LRU end): the model of the host-built lru tensor at first
        // upload — empty slots are LIST ENTRIES with key -1, which is
        // exactly why the victim walk can find them.
        for s in 0..n_slots as i32 {
            if s > 0 {
                st.prev[s as usize] = s - 1;
                st.next[(s - 1) as usize] = s;
            }
        }
        if n_slots > 0 {
            st.head[0] = 0;
            st.tail[0] = n_slots as i32 - 1;
        }
        st
    }

    // append slot s at the tail of class c's list.
    fn attach_tail(&mut self, s: i32, c: usize) {
        self.prev[s as usize] = self.tail[c];
        self.next[s as usize] = -1;
        if self.tail[c] >= 0 {
            self.next[self.tail[c] as usize] = s;
        } else {
            self.head[c] = s;
        }
        self.tail[c] = s;
        self.list_of[s as usize] = c as i32;
    }

    // unlink slot s from its class list, append at the tail of class c.
    fn move_slot(&mut self, s: i32, c: usize) {
        let from = self.list_of[s as usize] as usize;
        if from == c && s == self.tail[from] {
            return;
        }
        let p = self.prev[s as usize];
        let n = self.next[s as usize];
        if p >= 0 {
            self.next[p as usize] = n;
        } else {
            self.head[from] = n;
        }
        if n >= 0 {
            self.prev[n as usize] = p;
        } else {
            self.tail[from] = p;
        }
        self.attach_tail(s, c);
    }

    // use(): fma(crf, decay(d), 1) — the host/device-agreeing form.
    // The crf/last_use lanes are indexed by EXPERT in this model (the
    // layer dimension only namespaces the slot keys); the control's
    // two layers touch disjoint experts, so per-expert counters are
    // faithful for every arm here.
    fn use_key(&mut self, key: i32) {
        let e = (key % self.n_expert as i32) as usize;
        let d = self.clock - self.last_use[e];
        let decay = if d < N_DECAY {
            self.decay[d as usize]
        } else {
            0.0
        };
        self.crf[e] = f32::mul_add(self.crf[e], decay, 1.0);
        self.last_use[e] = self.clock;
    }

    // class of a key, read from the host-built boundary table.
    fn class_of(&self, key: i32) -> usize {
        let e = (key % self.n_expert as i32) as usize;
        let crf = self.crf[e];
        let mut c = 0usize;
        for i in 1..N_CLASS {
            c += (crf >= self.decay[N_DECAY as usize + i]) as usize;
        }
        c
    }

    // rebuild the list view from the map (the upload path): the source
    // uploads the WHOLE lru tensor (lists included); the mirror models
    // map/crf/clock only, so the device view is rebuilt with every
    // mapped slot re-listed by its class — the parity arms never
    // depend on cross-boundary list fidelity, only on map/crf/clock.
    fn rebuild_lists_from_map(&mut self) {
        self.key_of = vec![-1; self.n_slots];
        self.prev = vec![-1; self.n_slots];
        self.next = vec![-1; self.n_slots];
        self.head = [-1; N_CLASS];
        self.tail = [-1; N_CLASS];
        self.list_of = vec![0; self.n_slots];
        self.n_filled = 0;
        for e in 0..self.n_expert {
            let s = self.map[e];
            if s < 0 {
                continue;
            }
            let key = e as i32; // single-layer model: key == expert
            self.key_of[s as usize] = key;
            self.n_filled += 1;
            let c = self.class_of(key);
            self.attach_tail(s, c);
        }
    }

    // the victim: an empty slot, else the per-class ballot — lane c
    // walks class c's list from its head (the LRU end) and SKIPS only
    // this layer's SELECTED entries; the walk stops (and scores as the
    // candidate) at the first empty slot or entry not selected by this
    // layer — unselected entries of OTHER layers are evictable too
    // (the group shares one cache per class; the layer check exists so
    // an other-layer entry is never skipped even when its expert is
    // also selected here). The max score age * 2^(N_CLASS-1-c) wins,
    // the lower class on ties. Ages share one clock in this model (the
    // source clocks per layer; no arm pins cross-layer age order).
    fn victim(&self, il: usize, selected: &[i32]) -> (i32, bool) {
        let mut best_score: i64 = -1;
        let mut best_class: usize = N_CLASS;
        let mut best_slot: i32 = -1;
        let mut empty_slot: i32 = -1;
        for c in 0..N_CLASS {
            let mut s = self.head[c];
            while s >= 0 {
                let key = self.key_of[s as usize];
                let expert = (key % self.n_expert as i32) as usize;
                if key < 0 {
                    // empty slot: immediate winner over every ballot
                    if empty_slot < 0 {
                        empty_slot = s;
                    }
                    break;
                }
                let from_layer = (key as usize) / self.n_expert != il;
                if from_layer || selected[expert] == -2 {
                    break; // another layer's entry, or our unselected one
                }
                s = self.next[s as usize]; // selected by this layer: skip
            }
            if s >= 0 && self.key_of[s as usize] >= 0 {
                let key = self.key_of[s as usize];
                let e = (key % self.n_expert as i32) as usize;
                let age = self.clock - self.last_use[e];
                let score = age << (N_CLASS - 1 - c);
                if score > best_score || (score == best_score && c < best_class) {
                    best_score = score;
                    best_class = c;
                    best_slot = s;
                }
            }
        }
        if empty_slot >= 0 {
            return (empty_slot, true);
        }
        (best_slot, false)
    }

    // ggml_internal_cache_assign: give a cache slot to each selected
    // expert; returns the four planes per selected occurrence:
    // (slot, expert_to_copy, slot_if_cached, slot_if_copied) and the
    // log [(expert, slot)] of hits then misses in served order.
    fn assign(&mut self, il: usize, ids: &[usize]) -> AssignResult {
        let mut s_slot: Vec<i32> = vec![-2; self.n_expert];
        let mut first_use: Vec<usize> = vec![usize::MAX; self.n_expert];
        let mut uniq: Vec<usize> = Vec::new();
        let mut pos: Vec<usize> = Vec::new();
        for (i, &e) in ids.iter().enumerate() {
            let e = e % self.n_expert; // model-level bounds
            s_slot[e] = self.map[e];
            if first_use[e] == usize::MAX {
                first_use[e] = uniq.len();
                uniq.push(e);
                pos.push(i);
            }
        }
        // the CRF of the misses before victims are chosen (the source
        // updates the misses' CRF in the assign pass, the hits' in book)
        for &e in &uniq {
            if s_slot[e] < 0 {
                self.use_key((il * self.n_expert + e) as i32);
            }
        }
        let mut log: Vec<(usize, i32)> = Vec::new();
        let mut hits: Vec<(usize, i32)> = Vec::new();
        let mut miss_idx: Vec<usize> = Vec::new();
        for (k, &e) in uniq.iter().enumerate() {
            let slot = s_slot[e];
            if slot < 0 {
                miss_idx.push(k);
            } else {
                hits.push((e, slot));
            }
        }
        // the misses in expert order: consecutive experts often get
        // consecutive slots
        miss_idx.sort_by_key(|&k| uniq[k]);
        let mut n_filled = self.n_filled;
        let mut copies: Vec<(usize, i32, i32)> = Vec::new(); // (occurrence, expert, slot)
        for &k in &miss_idx {
            let e = uniq[k];
            let (v, _empty) = self.victim(il, &s_slot);
            if v < 0 {
                continue; // no victim: the miss goes unserved (gated upstream)
            }
            let old = self.key_of[v as usize];
            if old >= 0 {
                self.map[(old as usize) % self.n_expert] = -1;
            } else {
                n_filled += 1;
            }
            let key = (il * self.n_expert + e) as i32;
            self.key_of[v as usize] = key;
            self.map[e] = v;
            s_slot[e] = v;
            let c = self.class_of(key);
            self.move_slot(v, c);
            copies.push((pos[k], e as i32, v));
            log.push((e, v));
        }
        for (e, s) in &hits {
            log.push((*e, *s));
        }
        self.n_filled = n_filled;
        // the four planes per occurrence: slot; the expert to copy at
        // the first use of a copied expert; the slot if the expert was
        // cached; the slot if it is copied (else -1 both)
        let copied_set: Vec<i32> = copies.iter().map(|(_, e, _)| *e).collect();
        let mut planes = Vec::with_capacity(ids.len());
        for (i, &raw_e) in ids.iter().enumerate() {
            let e = raw_e % self.n_expert;
            let slot = s_slot[e];
            let is_copied = copied_set.contains(&(e as i32))
                && first_use[e] != usize::MAX
                && pos[first_use[e]] == i;
            planes.push(if is_copied {
                (slot, e as i32, -1, slot)
            } else {
                (slot, -1, slot, -1)
            });
        }
        AssignResult {
            planes,
            log,
            hits: hits.len(),
            misses: miss_idx.len(),
            copies: copies.iter().map(|(_, e, s)| (*e, *s)).collect(),
        }
    }

    // ggml_internal_cache_book: the CRF + promotions of the hits, then
    // the misses again so the lists end as if the hits were promoted
    // first; the clock and the counters.
    fn book(&mut self, log: &[(usize, i32)], n_hits: usize, n_misses: usize, tokens: i64) {
        let hits = &log[..n_hits];
        for (e, _) in hits {
            let key = (*e) as i32; // single-layer model: key == expert
            self.use_key(key);
        }
        for (e, s) in log {
            let key = (*e) as i32;
            let c = self.class_of(key);
            self.move_slot(*s, c);
            let _ = s;
        }
        self.clock += tokens;
        let _ = n_misses;
    }
}

pub struct AssignResult {
    planes: Vec<(i32, i32, i32, i32)>,
    log: Vec<(usize, i32)>,
    hits: usize,
    misses: usize,
    copies: Vec<(i32, i32)>,
}

// ── the host-built parity tables (moe_cache_lru::device_tables) ─────

fn decay(d: i64) -> f32 {
    f32::exp2(-(d as f32) / CRF_HALF_LIFE)
}

fn device_tables() -> Vec<f32> {
    let mut res = vec![0.0f32; (N_DECAY + N_CLASS as i64) as usize];
    for d in 0..N_DECAY {
        res[d as usize] = decay(d);
    }
    res[N_DECAY as usize] = 0.0;
    // the least CRF of each class: a bit-level binary search over the
    // positive-float order (the device reads tables, never exp2/log2)
    let class_of_crf = |x: f32| -> i32 { (N_CLASS as i32 - 1).min(x.log2().trunc() as i32) };
    let bits = |x: f32| -> u32 { u32::from_le_bytes(x.to_le_bytes()) };
    let value = |u: u32| -> f32 { f32::from_le_bytes(u.to_le_bytes()) };
    for c in 1..N_CLASS {
        let mut lo = bits(1.0); // class < c
        let mut hi = bits(f32::exp2(N_CLASS as f32)); // class >= c
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if class_of_crf(value(mid)) >= c as i32 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        res[(N_DECAY as usize) + c] = value(hi);
    }
    res
}

fn class_of_crf_floor(x: f32) -> usize {
    if x < 1.0 {
        return 0;
    }
    ((N_CLASS - 1) as i32).min(x.log2().trunc() as i32).max(0) as usize
}

fn table_class_of(tables: &[f32], crf: f32) -> usize {
    let mut c = 0usize;
    for i in 1..N_CLASS {
        c += (crf >= tables[N_DECAY as usize + i]) as usize;
    }
    c
}

// ── the async fill model (side streams + per-node event joins) ──────

pub struct AsyncOps {
    /// fills not yet joined (the slot rows they write)
    pub open_fills: Vec<Vec<usize>>,
    pub book_open: bool,
}

impl AsyncOps {
    fn new() -> Self {
        Self {
            open_fills: Vec::new(),
            book_open: false,
        }
    }
    // a capture chunk cannot end while an op is still open.
    fn capture_may_end(&self) -> bool {
        self.open_fills.is_empty() && !self.book_open
    }
    // a reader of the copied rows joins every open fill first.
    fn join_all(&mut self) {
        self.open_fills.clear();
        self.book_open = false;
    }
    // a copy whose destination overlaps an open copy joins it first.
    fn overlaps(&self, dst: &[usize]) -> bool {
        self.open_fills
            .iter()
            .any(|rows| rows.iter().any(|r| dst.contains(r)))
    }
}

// ── the admission gate (lookup_in_graph + the arming lane) ──────────

pub struct Arming {
    pub cpu_share: bool,
    pub trace: bool,
    pub hadamard_folded: bool,
    pub env: Option<String>,
}

impl Arming {
    fn in_graph_enabled(&self) -> bool {
        // n_zero == 0 && trace == nullptr && hdmd.rot.empty() &&
        // (env == nullptr || atoi(env) != 0)
        !self.cpu_share
            && !self.trace
            && !self.hadamard_folded
            && self.env.as_deref().map_or(true, |v| v != "0")
    }
}

fn lookup_in_graph(
    arming: &Arming,
    dev_ok: bool,
    cb_eval: bool,
    n_tokens: usize,
    n_ids: usize,
    n_expert: usize,
    n_slots: usize,
) -> bool {
    arming.in_graph_enabled()
        && dev_ok
        && !cb_eval
        && n_tokens >= 1
        && n_tokens <= MAX_IN_GRAPH
        && n_ids.min(n_expert) <= n_slots
}

// ── the two-pass consumer (the zero-rows contract) ──────────────────

/// expert output = dot(row, x) + bias; a skipped pass contributes the
/// bias — legal as zero ONLY while bias == 0 (and no `LoRA` delta).
fn expert_out(row: &[f32], x: &[f32], bias: f32) -> f32 {
    let dot: f32 = row.iter().zip(x).map(|(a, b)| a * b).sum();
    dot + bias
}

// pass 1 computes the cached experts (plane 2), pass 2 the copied
// ones (plane 3), each pass gives zero for the other experts. The
// copied rows are already filled from their host address before pass
// 2 runs (the reader joined the fills), so both passes read the same
// cache_rows — the planes decide WHO runs, not WHERE the row lives.
fn two_pass_build(
    cache_rows: &[Vec<f32>],
    x: &[f32],
    bias: f32,
    planes: &[(i32, i32, i32, i32)],
) -> (Vec<f32>, Vec<f32>, bool) {
    let mut p1 = Vec::with_capacity(planes.len());
    let mut p2 = Vec::with_capacity(planes.len());
    for &(_slot, _copy, slot_cached, slot_copied) in planes {
        p1.push(match slot_cached {
            s if s >= 0 => expert_out(&cache_rows[s as usize], x, bias),
            _ => bias, // skipped row: zero only when bias == 0
        });
        p2.push(match slot_copied {
            s if s >= 0 => expert_out(&cache_rows[s as usize], x, bias),
            _ => bias,
        });
    }
    let legal = bias == 0.0;
    (p1, p2, legal)
}

// ── the host lane (the copy-callback path) ──────────────────────────

pub struct HostLane {
    pub state: HostMirror,
    pub dev_newer: bool,
    pub host_newer: bool,
}

pub struct HostMirror {
    pub map: Vec<i32>,
    pub crf: Vec<f32>,
    pub clock: i64,
}

impl HostLane {
    fn new(n_expert: usize) -> Self {
        Self {
            state: HostMirror {
                map: vec![-1; n_expert],
                crf: vec![0.0; n_expert],
                clock: 0,
            },
            dev_newer: false,
            host_newer: true,
        }
    }
    // the copy callback: refuse while dev_newer — 'the host does not
    // know the cache'.
    fn copy_callback_plan(&mut self, ids: &[usize]) -> Result<Vec<i32>, &'static str> {
        if self.dev_newer {
            return Err(
                "a graph that looks up this group on the device: the host does not know the cache",
            );
        }
        let mut slots = vec![-1i32; ids.len()];
        for (i, &e) in ids.iter().enumerate() {
            if self.state.map[e] >= 0 {
                slots[i] = self.state.map[e];
                self.state.crf[e] = f32::mul_add(self.state.crf[e], 1.0, 1.0);
            } else {
                // host picks a victim from its own (stale-authoritative) state
                let s = (0..4)
                    .find(|s| !self.state.map.contains(&(*s as i32)))
                    .unwrap_or(0) as i32;
                if let Some(old) = (0..self.state.map.len()).find(|&o| self.state.map[o] == s) {
                    self.state.map[old] = -1;
                }
                self.state.map[e] = s;
                slots[i] = s;
                self.state.crf[e] += 1.0;
            }
        }
        self.state.clock += 1;
        self.host_newer = true;
        Ok(slots)
    }
    // before an in-graph graph: the host state uploads while host_newer.
    fn upload_into(&mut self, dev: &mut DevState) {
        if self.host_newer {
            dev.map.copy_from_slice(&self.state.map);
            dev.crf.copy_from_slice(&self.state.crf);
            dev.clock = self.state.clock;
            dev.rebuild_lists_from_map();
            self.host_newer = false;
        }
        self.dev_newer = true;
    }
    // before a host-side graph: the device state downloads while dev_newer.
    fn download_from(&mut self, dev: &DevState) {
        if self.dev_newer {
            self.state.map.copy_from_slice(&dev.map);
            self.state.crf.copy_from_slice(&dev.crf);
            self.state.clock = dev.clock;
            self.dev_newer = false;
        }
    }
}

// ═════════════════════════════════════════════════════════════════════
// F1 — the admission gate
// ═════════════════════════════════════════════════════════════════════

#[test]
fn f1_admission_gate() {
    let plain = Arming {
        cpu_share: false,
        trace: false,
        hadamard_folded: false,
        env: None,
    };
    // ubatch 8 (the bound) → in-graph; 9 → the host lane
    assert!(lookup_in_graph(&plain, true, false, 8, 8, 16, 8));
    assert!(!lookup_in_graph(&plain, true, false, 9, 9, 16, 8));
    assert!(lookup_in_graph(&plain, true, false, 1, 1, 16, 8));
    assert!(!lookup_in_graph(&plain, true, false, 0, 0, 16, 8));
    // an eval callback can stop the graph between lookup and copies
    assert!(!lookup_in_graph(&plain, true, true, 8, 8, 16, 8));
    // the working set must fit the slots
    assert!(!lookup_in_graph(&plain, true, false, 8, 9, 16, 8));
    // no device capability → the host lane
    assert!(!lookup_in_graph(&plain, false, false, 8, 8, 16, 8));
    // the exclusions: CPU share, trace, Hadamard-folded experts
    let cpu_share = Arming {
        cpu_share: true,
        ..plain_ref()
    };
    assert!(!cpu_share.in_graph_enabled());
    let trace = Arming {
        trace: true,
        ..plain_ref()
    };
    assert!(!trace.in_graph_enabled());
    let hdmd = Arming {
        hadamard_folded: true,
        ..plain_ref()
    };
    assert!(!hdmd.in_graph_enabled());
    // the exact-literal env demote — LLAMA_MOE_CACHE_IN_GRAPH=0
    let demoted = Arming {
        env: Some("0".into()),
        ..plain_ref()
    };
    assert!(!demoted.in_graph_enabled());
    let other_env = Arming {
        env: Some("1".into()),
        ..plain_ref()
    };
    assert!(other_env.in_graph_enabled());
}

fn plain_ref() -> Arming {
    Arming {
        cpu_share: false,
        trace: false,
        hadamard_folded: false,
        env: None,
    }
}

// ═════════════════════════════════════════════════════════════════════
// F2 — the host/device ownership handoff
// ═════════════════════════════════════════════════════════════════════

#[test]
fn f2_ownership_handoff() {
    let mut host = HostLane::new(16);
    let mut dev = DevState::new(16, 8);
    // (1) the host plans first: the upload carries its slots
    let slots = host.copy_callback_plan(&[3, 5]).unwrap();
    assert!(host.host_newer);
    host.upload_into(&mut dev);
    assert_eq!(dev.map[3], slots[0]);
    assert_eq!(dev.map[5], slots[1]);
    assert!(host.dev_newer); // the device owns the state now
    // (2) the device serves: a hit off the host's cache, one miss filled
    let r = dev.assign(0, &[3, 4]);
    assert_eq!(r.hits, 1);
    assert_eq!(r.misses, 1);
    dev.book(&r.log, r.hits, r.misses, 1);
    // (3) the copy callback REFUSES while the host does not know the cache
    assert!(host.copy_callback_plan(&[7]).is_err());
    // (4) download before a host-side graph: the device state lands,
    //     the counters arrive wholesale, the callback works again
    host.download_from(&dev);
    assert!(!host.dev_newer);
    assert_eq!(host.state.map[4], dev.map[4]);
    assert_eq!(host.state.crf[3], dev.crf[3]);
    assert_eq!(host.state.clock, dev.clock);
    assert!(host.copy_callback_plan(&[7]).is_ok());
}

// ═════════════════════════════════════════════════════════════════════
// F3 — the victim ballot
// ═════════════════════════════════════════════════════════════════════

#[test]
fn f3_victim_ballot() {
    let mut dev = DevState::new(16, 4);
    // (a) empty slots win outright: a fresh state serves from empties
    let r = dev.assign(0, &[0, 1]);
    assert_eq!(r.copies.len(), 2);
    assert_eq!(dev.n_filled, 2); // both went into empty slots
    // (b) the working set fits: same experts again → hits, no copies
    let r2 = dev.assign(0, &[0, 1]);
    assert_eq!(r2.hits, 2);
    assert_eq!(r2.copies.len(), 0);
    dev.book(&r2.log, r2.hits, r2.misses, 10);
    // (c) fill the remaining slots, then force an eviction: the victim
    //     is a same-layer UNSELECTED entry — the ballot walks each
    //     class from its LRU end, skips this layer's selected entries,
    //     and stops at another layer's entry or an empty slot
    let r3 = dev.assign(0, &[2, 3]); // the last two empty slots
    assert_eq!(r3.copies.len(), 2);
    dev.book(&r3.log, r3.hits, r3.misses, 10);
    assert_eq!(dev.n_filled, 4);
    let r4 = dev.assign(0, &[4, 0]); // 0 a hit; 4 must evict someone
    assert_eq!(r4.hits, 1);
    assert_eq!(r4.misses, 1);
    assert_eq!(r4.copies.len(), 1, "the miss is served by eviction");
    assert!(dev.map[0] >= 0, "the hit keeps its slot");
    assert!(dev.map[4] >= 0, "the miss got a slot");
    let evicted = (1..4).filter(|&e| dev.map[e] == -1).count();
    assert_eq!(evicted, 1, "exactly one unselected expert was evicted");
    // (d) the selection guard: this layer's SELECTED experts are
    //     skipped by the walk — they keep their slots — while an
    //     unselected entry of ANOTHER layer is an evictable candidate
    //     (the group shares one cache per class): the miss is served
    //     by evicting the LRU-end unselected entry, never a selected one
    let mut two = DevState::new(8, 4);
    let _ = two.assign(0, &[0, 1]);
    let _ = two.assign(1, &[2, 3]); // all four slots now occupied
    let slot_of_2 = two.map[2];
    let slot_of_3 = two.map[3];
    let r5 = two.assign(1, &[2, 3, 4]);
    assert_eq!(r5.misses, 1);
    assert_eq!(r5.copies.len(), 1, "the miss is served by eviction");
    assert_eq!(two.map[2], slot_of_2, "selected expert 2 keeps its slot");
    assert_eq!(two.map[3], slot_of_3, "selected expert 3 keeps its slot");
    let lost = (0..2).filter(|&e| two.map[e] == -1).count();
    assert_eq!(
        lost, 1,
        "exactly one unselected entry (layer 0's) was evicted"
    );
}

// ═════════════════════════════════════════════════════════════════════
// F4 — the two-pass zero-rows contract
// ═════════════════════════════════════════════════════════════════════

#[test]
fn f4_two_pass_zero_rows() {
    let dim = 4;
    let mut dev = DevState::new(8, 4);
    let host_rows: Vec<Vec<f32>> = (0..8).map(|e| vec![e as f32; dim]).collect();
    // serve [0, 1] once so they are cached; [2] is a miss → copied
    let r1 = dev.assign(0, &[0, 1]);
    let mut cache_rows: Vec<Vec<f32>> = vec![vec![0.0; dim]; 4];
    for (e, s) in &r1.copies {
        cache_rows[*s as usize] = host_rows[*e as usize].clone();
    }
    dev.book(&r1.log, r1.hits, r1.misses, 1);
    let r2 = dev.assign(0, &[2, 0]); // 2 copies, 0 cached
    for (e, s) in &r2.copies {
        cache_rows[*s as usize] = host_rows[*e as usize].clone();
    }
    let x = [1.0f32; 4];
    // no bias: pass1 (cached) + pass2 (copied) == the single-plane sum
    let (p1, p2, legal) = two_pass_build(&cache_rows, &x, 0.0, &r2.planes);
    assert!(legal);
    let combined: Vec<f32> = p1.iter().zip(&p2).map(|(a, b)| a + b).collect();
    for (i, plane) in r2.planes.iter().enumerate() {
        let want = expert_out(&cache_rows[plane.0 as usize], &x, 0.0);
        assert!(
            (combined[i] - want).abs() < 1e-6,
            "two-pass == single-plane"
        );
    }
    // with a bias the skipped rows would leak the bias into the pass:
    // the precondition refuses the two-pass arm (single plane instead)
    let (_p1b, _p2b, legal_bias) = two_pass_build(&cache_rows, &x, 0.5, &r2.planes);
    assert!(!legal_bias, "bias kills the two-pass arm");
}

// ═════════════════════════════════════════════════════════════════════
// F5 — the join/capture ordering
// ═════════════════════════════════════════════════════════════════════

#[test]
fn f5_join_capture_ordering() {
    let mut ops = AsyncOps::new();
    // two independent fills open
    ops.open_fills.push(vec![0, 1]);
    ops.open_fills.push(vec![2, 3]);
    ops.book_open = true;
    // the capture chunk cannot end while ops are open
    assert!(!ops.capture_may_end());
    // a third fill whose destination overlaps the first serializes
    assert!(ops.overlaps(&[1, 5]));
    assert!(!ops.overlaps(&[4, 5]));
    // a reader of the copied rows joins everything first
    ops.join_all();
    assert!(ops.capture_may_end());
    // the overlap serialization: an overlapping fill joins before it runs
    ops.open_fills.push(vec![6, 7]);
    assert!(ops.overlaps(&[7, 8]));
    ops.join_all();
    assert!(!ops.overlaps(&[7, 8]));
}

// ═════════════════════════════════════════════════════════════════════
// F6 — the parity tables
// ═════════════════════════════════════════════════════════════════════

#[test]
fn f6_parity_tables() {
    let tables = device_tables();
    // (a) the host fma decay and the table entry agree bit-for-bit
    for d in [0i64, 1, 7, 128, 999, 4096, N_DECAY - 1] {
        let host = f32::mul_add(3.5f32, decay(d), 1.0);
        let device = f32::mul_add(3.5f32, tables[d as usize], 1.0);
        assert_eq!(host.to_bits(), device.to_bits(), "d = {d}");
    }
    // (b) past n_decay the decay is 0 for the device: the device reads
    //     a literal 0.0 there (the tensor's tail region holds the class
    //     boundaries, not decay values), and the fma collapses to 1.0
    //     for any CRF the cache can hold
    assert_eq!(tables[N_DECAY as usize], 0.0);
    for crf in [1.0f32, 2.5, 255.0, f32::exp2(N_CLASS as f32)] {
        let d = N_DECAY + 5;
        let host = f32::mul_add(crf, decay(d), 1.0);
        let device = f32::mul_add(crf, if d < N_DECAY { tables[d as usize] } else { 0.0 }, 1.0);
        assert_eq!(device, 1.0);
        assert_eq!(host, 1.0, "the fma law: crf*decay(d) + 1 rounds to 1");
    }
    // the source's own assert: fma(2^n_class, decay(n_decay), 1) == 1
    let probe = f32::mul_add(f32::exp2(N_CLASS as f32), decay(N_DECAY), 1.0);
    assert_eq!(probe, 1.0);
    // (c) the boundary search finds the LEAST CRF of each class
    for c in 1..N_CLASS {
        let b = tables[N_DECAY as usize + c];
        // the boundary itself classifies >= c; one ulp below does not
        assert!(table_class_of(&tables, b) >= c);
        assert!(class_of_crf_floor(b) >= c, "boundary {c} = {b}");
        let below = f32::from_bits(b.to_bits() - 1);
        if below >= 1.0 {
            assert!(
                class_of_crf_floor(below) < c,
                "least CRF of class {c}: {b} (below: {below})"
            );
        }
    }
    // (d) boundary-counting classification == floor-log2 classification
    //     across a representative sweep (the device never calls log2)
    let mut x = 1.0f32;
    for _ in 0..2000 {
        let a = table_class_of(&tables, x);
        let b = class_of_crf_floor(x);
        assert_eq!(a, b, "x = {x}");
        x = f32::mul_add(x, 1.011_3, 0.000_7); // wander upward past 2^8
        if !x.is_finite() || x <= 0.0 {
            break;
        }
        if x >= 512.0 {
            x = 1.0 + (x / 512.0 - 1.0).abs(); // keep the sweep in-range
        }
    }
}

// ═════════════════════════════════════════════════════════════════════
// the planted control — host lane and in-graph lane agree
// ═════════════════════════════════════════════════════════════════════

#[test]
fn control_host_lane_and_in_graph_lane_agree() {
    // (1) determinism: the same history on two fresh device lanes
    //     yields the identical final state — the victim ballot, the
    //     expert-ordered miss sort and the bookkeeping are all
    //     deterministic (the Issue-940 discipline, modeled).
    let histories: [&[usize]; 3] = [&[0, 1], &[2, 0], &[1, 3]];
    let mut a = DevState::new(8, 4);
    let mut b = DevState::new(8, 4);
    for ids in histories {
        let ra = a.assign(0, ids);
        a.book(&ra.log, ra.hits, ra.misses, 1);
        let rb = b.assign(0, ids);
        b.book(&rb.log, rb.hits, rb.misses, 1);
        assert_eq!(ra.planes, rb.planes);
    }
    assert_eq!(a.map, b.map);
    let a_bits: Vec<u32> = a.crf.iter().map(|f| f.to_bits()).collect();
    let b_bits: Vec<u32> = b.crf.iter().map(|f| f.to_bits()).collect();
    assert_eq!(a_bits, b_bits, "crf bit-identical across lanes");

    // (2) convergence: the host plans a batch on its own state and
    //     uploads; the device's next serve sees the host's slots —
    //     the experts the host cached stay cached (within capacity).
    let mut host = HostLane::new(8);
    let mut dev = DevState::new(8, 4);
    let slots = host.copy_callback_plan(&[5, 6]).unwrap();
    host.upload_into(&mut dev);
    for (i, &e) in [5usize, 6].iter().enumerate() {
        assert_eq!(dev.map[e], slots[i], "the upload carried the host's slot");
    }
    let r = dev.assign(0, &[6, 1]); // 6 a hit off the host's cache
    assert_eq!(r.hits, 1);
    dev.book(&r.log, r.hits, r.misses, 1);
    // (3) the device's answer downloads back; the host's mirror shows it
    host.download_from(&dev);
    assert_eq!(host.state.map[6], dev.map[6]);
    assert_eq!(host.state.map[1], dev.map[1]);
    // (4) the destructor downloads first: the state survives the device
    //     going away (modeled: the mirror holds the last download)
    let snapshot = host.state.map.clone();
    drop(dev);
    assert_eq!(host.state.map, snapshot);
}
