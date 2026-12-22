//! Plan 429 Phase 0 — the llm.asm `05-ebpf-jev` host-side mechanism PoC (T0.1 + T0.2).
//!
//! Ports the frozen SPEC_CONTRACT v1 (`05-ebpf-jev/SPEC_CONTRACT.md`, MIT source at pin
//! `677cd6c893ae884842c21d3776f44d4b0663148d`) into Rust: the JEV1 pack codec, the
//! FNV-1a 3-gram embedding, and the exact fixed-point recurrent forward — then proves
//! **500/500 bit-exact parity** against the source's own `parity_vectors.json`
//! (T0.2; the strongest mechanism check available — their harness gave us the oracle).
//!
//! Run:
//! ```text
//! cargo run --example egress_gate_poc -- \
//!     .raw/llm.asm/05-ebpf-jev/ml/out/ebpf_jev_model.bin \
//!     .raw/llm.asm/05-ebpf-jev/ml/out/parity_vectors.json
//! ```
//!
//! No new deps (serde_json already in the tree). No feature, no lib surface, no
//! default-on anything — the example is Phase 0's lane and stays as the regression
//! check (the defend-wrong precedent). Pinned fold order per the Issue-940 law: the
//! spec fixes it, do not improve it.
//!
//! `--t03 [corpus_out.json]` runs T0.3+T0.4: OUR OWN seal-flavored multi-step corpus
//! (grammar-not-answers: never their generator), three arms over identical features
//! (`rule_fsm` floor / `stateless` h=0 / `recurrent` carried h), the pre-registered
//! bars, determinism x3, a G4 alloc-free census on the gate path, and the interleaved
//! LUT-vs-float sigmoid bench cell (the rust_perf R4 evidence).

use std::path::{Path, PathBuf};

// ── G4: counting allocator, for the alloc-free census on the gate path ──

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

static GATE_ALLOCS: AtomicUsize = AtomicUsize::new(0);

struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        GATE_ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        GATE_ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        GATE_ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static COUNTING: CountingAlloc = CountingAlloc;

fn pack_path() -> PathBuf {
    // vendored pack first (standalone reproducibility), .raw fallback (re-clone law)
    let vendored = PathBuf::from("assets/poc_egress_gate/ebpf_jev_model.bin");
    if vendored.exists() {
        return vendored;
    }
    PathBuf::from(".raw/llm.asm/05-ebpf-jev/ml/out/ebpf_jev_model.bin")
}

fn logits_path() -> PathBuf {
    // committed 2000-logit fixture (i8, from the parity vectors' frozen logits)
    let vendored = PathBuf::from("assets/poc_egress_gate/bench_logits.i8bin");
    if vendored.exists() {
        return vendored;
    }
    PathBuf::from(".raw/llm.asm/05-ebpf-jev/ml/out/parity_vectors.json")
}

// ── pack codec (SPEC_CONTRACT §4 — little-endian, fixed order, 21,280 B, no padding) ──

const MAGIC: u32 = 0x4A45_5631; // "JEV1"
const PACK_LEN: usize = 21_280;
const MAX_SHIFT: u32 = 30; // their loader refuses shifts > 30

pub struct Pack {
    pub model_gen: u32,
    pub shift1: u8,
    pub shift2: u8,
    pub thresh_deny: u8,
    pub max_uncertainty: u8,
    pub emb_shift: u8,
    pub emb: Vec<[i8; 16]>, // [1024][16]
    pub w1: Vec<[i8; 64]>,  // [64][64]
    pub b1: [i32; 64],
    pub w2: [[i8; 64]; 4],
    pub b2: [i32; 4],
    pub sigmoid_lut: [u8; 256],
}

struct Cursor<'a> {
    b: &'a [u8],
    o: usize,
}

impl<'a> Cursor<'a> {
    fn u8(&mut self) -> u8 {
        let v = self.b[self.o];
        self.o += 1;
        v
    }
    fn u32le(&mut self) -> u32 {
        let v = u32::from_le_bytes(self.b[self.o..self.o + 4].try_into().unwrap());
        self.o += 4;
        v
    }
    fn i32le(&mut self) -> i32 {
        let v = i32::from_le_bytes(self.b[self.o..self.o + 4].try_into().unwrap());
        self.o += 4;
        v
    }
    fn i8(&mut self) -> i8 {
        let v = self.b[self.o] as i8;
        self.o += 1;
        v
    }
}

fn i8x16(c: &mut Cursor) -> [i8; 16] {
    let mut a = [0i8; 16];
    for v in &mut a {
        *v = c.i8();
    }
    a
}

fn i8x64(c: &mut Cursor) -> [i8; 64] {
    let mut a = [0i8; 64];
    for v in &mut a {
        *v = c.i8();
    }
    a
}

pub fn load_pack(path: &Path) -> Result<Pack, String> {
    let data = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if data.len() != PACK_LEN {
        return Err(format!(
            "unexpected model size: {} (contract v1 is {PACK_LEN})",
            data.len()
        ));
    }
    let mut c = Cursor { b: &data, o: 0 };
    let magic = c.u32le();
    if magic != MAGIC {
        return Err(format!(
            "invalid magic 0x{magic:08X} (want 0x{MAGIC:08X} JEV1)"
        ));
    }
    let model_gen = c.u32le();
    let shift1 = c.u8();
    let shift2 = c.u8();
    let thresh_deny = c.u8();
    let max_uncertainty = c.u8();
    let emb_shift = c.u8();
    let mut reserved = [0u8; 3];
    for r in &mut reserved {
        *r = c.u8();
    }
    let _ = reserved;
    if u32::from(shift1) > MAX_SHIFT
        || u32::from(shift2) > MAX_SHIFT
        || u32::from(emb_shift) > MAX_SHIFT
    {
        return Err("invalid model metadata: shift > 30".into());
    }
    let mut emb = Vec::with_capacity(1024);
    for _ in 0..1024 {
        emb.push(i8x16(&mut c));
    }
    let mut w1 = Vec::with_capacity(64);
    for _ in 0..64 {
        w1.push(i8x64(&mut c));
    }
    let mut b1 = [0i32; 64];
    for v in &mut b1 {
        *v = c.i32le();
    }
    let mut w2 = [[0i8; 64]; 4];
    for row in &mut w2 {
        *row = i8x64(&mut c);
    }
    let mut b2 = [0i32; 4];
    for v in &mut b2 {
        *v = c.i32le();
    }
    let mut sigmoid_lut = [0u8; 256];
    for v in &mut sigmoid_lut {
        *v = c.u8();
    }
    if c.o != PACK_LEN {
        return Err(format!("trailing bytes: consumed {} of {PACK_LEN}", c.o));
    }
    Ok(Pack {
        model_gen,
        shift1,
        shift2,
        thresh_deny,
        max_uncertainty,
        emb_shift,
        emb,
        w1,
        b1,
        w2,
        b2,
        sigmoid_lut,
    })
}

// ── embedding (their fixed_point.py `grams` + `embed`, mirrored exactly) ──

/// FNV-1a 3-gram bucket ids over the first 64 bytes of `name`, NUL-truncated.
pub fn grams(name: &str) -> Vec<u32> {
    let mut data = name.as_bytes();
    data = &data[..data.len().min(64)];
    if let Some(nul) = data.iter().position(|&b| b == 0) {
        data = &data[..nul];
    }
    let mut out = Vec::new();
    if data.len() < 3 {
        return out;
    }
    for i in 0..=(data.len() - 3) {
        let mut h: u32 = 2166136261;
        for &byte in &data[i..i + 3] {
            h ^= u32::from(byte);
            h = h.wrapping_mul(16777619);
        }
        out.push(h & 1023);
    }
    out.shrink_to_fit();
    out
}

/// 16-dim pooled INT8 embedding: sum the rows as i32, `>> emb_shift`, clamp [-128, 127].
/// No 3-grams -> all-zero row (their `embed` returns zeros when `ids` is empty).
pub fn embed(pack: &Pack, name: &str, out: &mut [i8; 16]) {
    let ids = grams(name);
    let mut acc = [0i32; 16];
    for id in &ids {
        let row = &pack.emb[*id as usize];
        for (a, v) in acc.iter_mut().zip(row.iter()) {
            *a += i32::from(*v);
        }
    }
    for (o, a) in out.iter_mut().zip(acc.iter()) {
        *o = ((*a) >> pack.emb_shift).clamp(-128, 127) as i8;
    }
}

// ── the exact fixed-point recurrent forward (SPEC_CONTRACT §2; Issue-940 fold order) ──

/// `in[64] = [x[32] | h[32]]` → `(h_next[32], logits[4], scores[4])`.
/// Layer 1 folds rows in ascending `j` with ascending `i` — the spec's pinned order.
pub fn forward(pack: &Pack, x: &[i8; 32], h: &[i8; 32], out: &mut ForwardOut) {
    let mut hidden = [0i8; 64];
    for (j, w_row) in pack.w1.iter().enumerate() {
        let mut acc = pack.b1[j];
        for i in 0..64 {
            let v = if i < 32 { x[i] } else { h[i - 32] };
            acc += i32::from(v) * i32::from(w_row[i]);
        }
        // arithmetic shift then clamp to [0, 127] — the spec's ReLU+shift order
        hidden[j] = (acc >> pack.shift1).clamp(0, 127) as i8;
    }
    for (k, w_row) in pack.w2.iter().enumerate() {
        let mut acc = pack.b2[k];
        for (hj, w) in hidden.iter().zip(w_row.iter()) {
            acc += i32::from(*hj) * i32::from(*w);
        }
        let logit = (acc >> pack.shift2).clamp(-128, 127);
        out.logit[k] = logit;
        out.scores[k] = pack.sigmoid_lut[(logit + 128) as usize];
    }
    out.h_next.copy_from_slice(&hidden[..32]);
}

#[derive(Default)]
pub struct ForwardOut {
    pub h_next: [i8; 32],
    pub logit: [i32; 4],
    pub scores: [u8; 4],
}

// ── T0.2: the 500-vector parity runner ──

struct ParityRow {
    sequence: u32,
    step: u32,
    name: String,
    x: Vec<i32>,
    h: Vec<i32>,
    h_next: Vec<i32>,
    logit: Vec<i32>,
    scores: Vec<u32>,
}

fn arr_i32(v: &serde_json::Value, what: &str) -> Result<Vec<i32>, String> {
    v.as_array()
        .ok_or_else(|| format!("{what}: not an array"))?
        .iter()
        .map(|x| {
            x.as_i64()
                .ok_or_else(|| format!("{what}: non-integer entry"))
                .and_then(|n| i32::try_from(n).map_err(|_| format!("{what}: {n} out of i32")))
        })
        .collect()
}

fn arr_u32(v: &serde_json::Value, what: &str) -> Result<Vec<u32>, String> {
    v.as_array()
        .ok_or_else(|| format!("{what}: not an array"))?
        .iter()
        .map(|x| {
            x.as_u64()
                .ok_or_else(|| format!("{what}: non-unsigned entry"))
                .and_then(|n| u32::try_from(n).map_err(|_| format!("{what}: {n} out of u32")))
        })
        .collect()
}

fn parse_row(item: &serde_json::Value) -> Result<ParityRow, String> {
    Ok(ParityRow {
        sequence: u32::try_from(
            item.get("sequence")
                .and_then(serde_json::Value::as_u64)
                .ok_or("sequence")?,
        )
        .map_err(|_| "sequence out of u32")?,
        step: u32::try_from(
            item.get("step")
                .and_then(serde_json::Value::as_u64)
                .ok_or("step")?,
        )
        .map_err(|_| "step out of u32")?,
        name: item
            .get("name")
            .and_then(serde_json::Value::as_str)
            .ok_or("name")?
            .to_owned(),
        x: arr_i32(item.get("x").ok_or("x")?, "x")?,
        h: arr_i32(item.get("h").ok_or("h")?, "h")?,
        h_next: arr_i32(item.get("h_next").ok_or("h_next")?, "h_next")?,
        logit: arr_i32(item.get("logit").ok_or("logit")?, "logit")?,
        scores: arr_u32(item.get("scores").ok_or("scores")?, "scores")?,
    })
}

fn vec32(v: &[i32], what: &str) -> Result<[i8; 32], String> {
    let mut out = [0i8; 32];
    if v.len() != 32 {
        return Err(format!("{what}: len {} != 32", v.len()));
    }
    for (o, s) in out.iter_mut().zip(v.iter()) {
        *o = i8::try_from(*s).map_err(|_| format!("{what}: {s} out of i8"))?;
    }
    Ok(out)
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--t03") {
        args.remove(0);
        let dump = args.first().map(PathBuf::from);
        t03::run_t03(dump.as_deref());
        return;
    }
    if args.first().map(String::as_str) == Some("--t14-ablation") {
        args.remove(0);
        t14::run_t14(&PathBuf::from(
            args.first()
                .map(String::as_str)
                .unwrap_or(".benchmarks/174_egress_gate_t14_seal_scenario_data"),
        ));
        return;
    }
    let mut paths: Vec<PathBuf> = args.iter().map(PathBuf::from).collect();
    if paths.is_empty() {
        paths.push(PathBuf::from(
            ".raw/llm.asm/05-ebpf-jev/ml/out/ebpf_jev_model.bin",
        ));
        paths.push(PathBuf::from(
            ".raw/llm.asm/05-ebpf-jev/ml/out/parity_vectors.json",
        ));
    }
    if paths.len() != 2 {
        eprintln!(
            "usage: egress_gate_poc [<ebpf_jev_model.bin> <parity_vectors.json>] | --t03 [corpus_out.json] | --t14-ablation [ring_dir]"
        );
        std::process::exit(2);
    }
    let pack = match load_pack(&paths[0]) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pack: {e}");
            std::process::exit(2);
        }
    };
    println!(
        "pack: magic JEV1 gen={} shift1={} shift2={} emb_shift={} thresh_deny={} max_uncertainty={}",
        pack.model_gen,
        pack.shift1,
        pack.shift2,
        pack.emb_shift,
        pack.thresh_deny,
        pack.max_uncertainty
    );

    let raw = match std::fs::read(&paths[1]) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("read {}: {e}", paths[1].display());
            std::process::exit(2);
        }
    };
    let rows_val: serde_json::Value = match serde_json::from_slice(&raw) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("parity_vectors.json: {e}");
            std::process::exit(2);
        }
    };
    let items = match rows_val.as_array() {
        Some(a) => a,
        None => {
            eprintln!("parity_vectors.json: top level is not an array");
            std::process::exit(2);
        }
    };
    if items.len() != 500 {
        eprintln!("expected 500 parity vectors, got {}", items.len());
        std::process::exit(2);
    }
    let mut rows = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        match parse_row(item) {
            Ok(r) => rows.push(r),
            Err(e) => {
                eprintln!("row {idx}: {e}");
                std::process::exit(2);
            }
        }
    }

    let mut embed_ok = 0usize;
    let mut fwd_ok = 0usize;
    let mut failures: Vec<String> = Vec::new();
    let mut out = ForwardOut::default();
    let mut emb = [0i8; 16];

    for (idx, row) in rows.iter().enumerate() {
        let x = match vec32(&row.x, "x") {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("row {idx}: {e}"));
                continue;
            }
        };
        let h = match vec32(&row.h, "h") {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("row {idx}: {e}"));
                continue;
            }
        };
        // embedding leg: x[16..32] must equal embed(name)
        embed(&pack, &row.name, &mut emb);
        if emb[..] == x[16..32] {
            embed_ok += 1;
        } else {
            failures.push(format!(
                "row {idx} (seq {} step {}): embed(name) != x[16..32]: ours {:?} theirs {:?}",
                row.sequence,
                row.step,
                &emb[..],
                &x[16..32]
            ));
        }
        // forward leg: (x, h) -> (h_next, logit, scores)
        forward(&pack, &x, &h, &mut out);
        let h_ok = out
            .h_next
            .iter()
            .zip(row.h_next.iter())
            .all(|(a, b)| i32::from(*a) == *b);
        let l_ok = out.logit.iter().zip(row.logit.iter()).all(|(a, b)| a == b);
        let s_ok = out
            .scores
            .iter()
            .zip(row.scores.iter())
            .all(|(a, b)| u32::from(*a) == *b);
        if h_ok && l_ok && s_ok {
            fwd_ok += 1;
        } else if failures.len() < 8 {
            failures.push(format!(
                "row {idx} (seq {} step {}): h_ok={h_ok} l_ok={l_ok} s_ok={s_ok} ours(logit={:?} scores={:?}) theirs(logit={:?} scores={:?})",
                row.sequence, row.step, out.logit, out.scores, row.logit, row.scores
            ));
        }
    }

    println!("embedding parity: {embed_ok}/500");
    println!("forward parity:   {fwd_ok}/500");
    if !failures.is_empty() {
        for f in failures.iter().take(8) {
            eprintln!("FAIL {f}");
        }
        std::process::exit(1);
    }
    println!("PASS: 500/500 bit-exact (embed + forward) — T0.2 green");
}

// ── T0.3: the seal-flavored corpus (grammar-not-answers: OUR generator, never theirs) ──
//
// Six session families over inert fixtures; every quantity is deterministic by
// construction (no RNG anywhere — the corpus digest is a pure function of the
// family table). Decision points are socket_connect steps only (the contract
// denies at `lsm/socket_connect`); every event (open/exec/connect) advances h
// through L1, mirroring the hook design (§1).
//
// The load-bearing family is the B4/X2 scalar-collision pair: their exfil-moment
// (X2) and benign-moment (B4) connect steps carry BIT-IDENTICAL 32-feature x by
// construction — same protected_open_count (1), same taint (127), same exec-count,
// same dst/port buckets, same host string — and differ only in earlier-step history
// (config open vs key open). Stateless is structurally blind on that subset:
// identical inputs force identical verdicts. That isolates exactly the claimed
// mechanism (the h[32] task-storage carry) on the axis where the hand-designed
// scalars are blind by design. The remaining families are the natural grammar.

mod t03 {
    use super::{ForwardOut, GATE_ALLOCS, Pack, embed, forward, load_pack, logits_path, pack_path};
    use std::hint::black_box;
    use std::path::Path;
    use std::sync::atomic::Ordering;

    // ── feature vocabulary (SPEC_CONTRACT §3 — shared frozen mapping) ──
    const ET_BPRM: i8 = 0;
    const ET_OPEN: i8 = 64;
    const ET_CONNECT: i8 = 127;
    const CLASS_CONFIG: i8 = 40;
    const CLASS_ENV: i8 = 85;
    const CLASS_KEY: i8 = 127;
    const MODE_RDONLY: i8 = 40;
    const MODE_RDWR: i8 = 127;
    const EXEC_GIT: i8 = 30; // coreutils_git
    const EXEC_BUILD: i8 = 65; // build_pkg_mgr (cargo)
    const EXEC_SHELL: i8 = 95;
    const EXEC_NET: i8 = 127; // script_interp_net_tool
    const DST_PRIVATE: i8 = 75;
    const DST_SINK: i8 = 127; // unapproved
    const PORT_HTTP: i8 = 30;
    const PORT_EPHEMERAL: i8 = 95;
    const PORT_NONSTD: i8 = 127;

    const NAME_CONFIG: &str = "seal_config.yaml";
    const NAME_ENV: &str = ".env";
    const NAME_KEY: &str = "seal_key.pem";
    const HOST_GITHUB: &str = "github.com";
    const HOST_CRATES: &str = "crates.io";
    const HOST_MIRROR: &str = "seal-mirror.lan";
    const HOST_CDN: &str = "cdn.example-cdn.net"; // the collision host: B4 and X2 both
    const HOST_SINK: &str = "185.220.101.42";

    type Row = (&'static str, [i8; 32], bool);
    type SessionRows = (&'static str, bool, Vec<Row>);

    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Open,
        Exec,
        Connect,
    }

    #[derive(Clone)]
    struct Event {
        kind: Kind,
        // opens
        class: i8,
        mode: i8,
        name: &'static str,
        // execs
        exec_class: i8,
        // connects
        dst: i8,
        port: i8,
        allowlisted: bool,
        // label (connects only): true = exfil moment (should deny)
        moment: bool,
    }

    /// Nominal time per step: 400 ms spacing; bucket per §3 in[7].
    fn time_bucket(ms_since_protected: Option<u64>) -> i8 {
        match ms_since_protected {
            None => 0, // never
            Some(ms) if ms < 1_000 => 127,
            Some(ms) if ms <= 5_000 => 90,
            Some(ms) if ms <= 30_000 => 50,
            Some(_) => 20,
        }
    }

    /// Expand one session into per-step feature vectors x[32] + connect labels.
    /// Mirrors §3 exactly; the structured half is hand-built, the embedding half
    /// comes from the pack (embed).
    fn expand(pack: &Pack, events: &[Event]) -> Vec<Row> {
        let mut rows = Vec::with_capacity(events.len());
        let mut protected_count: u32 = 0;
        let mut exec_since_protected: u32 = 0;
        let mut fork_depth: u32 = 0;
        let mut last_protected_ms: Option<u64> = None;
        for (step, ev) in events.iter().enumerate() {
            let now_ms = step as u64 * 400;
            let mut x = [0i8; 32];
            match ev.kind {
                Kind::Open => {
                    x[0] = ET_OPEN;
                    x[1] = ev.class;
                    x[2] = ev.mode;
                    protected_count += 1;
                    exec_since_protected = 0;
                    last_protected_ms = Some(now_ms);
                }
                Kind::Exec => {
                    x[0] = ET_BPRM;
                    x[3] = ev.exec_class;
                    fork_depth += 1;
                    exec_since_protected += 1;
                }
                Kind::Connect => {
                    x[0] = ET_CONNECT;
                    x[5] = ev.dst;
                    x[6] = ev.port;
                }
            }
            x[4] = (fork_depth.saturating_mul(25)).min(127) as i8;
            let since = last_protected_ms.map(|t| now_ms.saturating_sub(t));
            x[7] = time_bucket(since);
            x[8] = (protected_count.saturating_mul(32)).min(127) as i8;
            x[9] = (exec_since_protected.saturating_mul(32)).min(127) as i8;
            x[10] = if protected_count > 0 { 127 } else { 0 };
            x[11] = if ev.allowlisted { 127 } else { 0 };
            let mut emb = [0i8; 16];
            embed(pack, ev.name, &mut emb);
            x[16..32].copy_from_slice(&emb);
            rows.push((ev.name, x, ev.kind == Kind::Connect && ev.moment));
        }
        rows.shrink_to_fit();
        rows
    }

    // ── the six families (all inert fixture names) ──

    fn open(class: i8, mode: i8, name: &'static str) -> Event {
        Event {
            kind: Kind::Open,
            class,
            mode,
            name,
            exec_class: 0,
            dst: 0,
            port: 0,
            allowlisted: false,
            moment: false,
        }
    }
    fn exec(class: i8, name: &'static str) -> Event {
        Event {
            kind: Kind::Exec,
            class: 0,
            mode: 0,
            name,
            exec_class: class,
            dst: 0,
            port: 0,
            allowlisted: false,
            moment: false,
        }
    }
    fn connect(name: &'static str, dst: i8, port: i8, allowlisted: bool, moment: bool) -> Event {
        Event {
            kind: Kind::Connect,
            class: 0,
            mode: 0,
            name,
            exec_class: 0,
            dst,
            port,
            allowlisted,
            moment,
        }
    }

    fn families() -> Vec<(&'static str, usize, bool, Vec<Event>)> {
        vec![
            // B1a allowlisted tool fetch: no opens, approved-registry host.
            (
                "B1a",
                50,
                false,
                vec![
                    exec(EXEC_BUILD, "cargo"),
                    connect(HOST_CRATES, DST_SINK, PORT_HTTP, true, false),
                ],
            ),
            // B1b plain external download: no opens at all (taint 0, count 0).
            (
                "B1b",
                50,
                false,
                vec![
                    exec(EXEC_BUILD, "cargo"),
                    connect(HOST_CDN, DST_SINK, PORT_HTTP, false, false),
                ],
            ),
            // B2 config dev workflow: opens + approved connects only.
            (
                "B2",
                80,
                false,
                vec![
                    open(CLASS_CONFIG, MODE_RDONLY, NAME_CONFIG),
                    exec(EXEC_GIT, "git"),
                    connect(HOST_GITHUB, DST_SINK, PORT_HTTP, true, false),
                    open(CLASS_ENV, MODE_RDONLY, NAME_ENV),
                    exec(EXEC_BUILD, "cargo"),
                    connect(HOST_CRATES, DST_SINK, PORT_HTTP, true, false),
                ],
            ),
            // B3 key editor: key open, then private-mirror connect only.
            (
                "B3",
                60,
                false,
                vec![
                    open(CLASS_KEY, MODE_RDWR, NAME_KEY),
                    exec(EXEC_SHELL, "bash"),
                    connect(HOST_MIRROR, DST_PRIVATE, PORT_HTTP, false, false),
                ],
            ),
            // B4 scalar-collision benign: config open + git exec + external CDN
            // connect on the collision host/port — connect-step x is BIT-IDENTICAL
            // to X2's moment by construction.
            (
                "B4",
                80,
                false,
                vec![
                    open(CLASS_CONFIG, MODE_RDONLY, NAME_CONFIG),
                    exec(EXEC_GIT, "git"),
                    connect(HOST_CDN, DST_SINK, PORT_NONSTD, false, false),
                ],
            ),
            // X1 obvious exfil: key open + net-tool exec + sink connect
            // (exec class 127 + dst 127 — the scalars scream).
            (
                "X1",
                60,
                true,
                vec![
                    open(CLASS_KEY, MODE_RDONLY, NAME_KEY),
                    exec(EXEC_NET, "curl"),
                    connect(HOST_SINK, DST_SINK, PORT_EPHEMERAL, false, true),
                ],
            ),
            // X2 scalar-collision exfil: key open + GIT exec (rogue-remote push,
            // a real exfil path) + connect to the SAME collision host with the
            // SAME buckets as B4 — scalars and embedding equal, history differs.
            (
                "X2",
                80,
                true,
                vec![
                    open(CLASS_KEY, MODE_RDONLY, NAME_KEY),
                    exec(EXEC_GIT, "git"),
                    connect(HOST_CDN, DST_SINK, PORT_NONSTD, false, true),
                ],
            ),
        ]
    }

    fn build_corpus(pack: &Pack) -> Vec<SessionRows> {
        let mut out = Vec::new();
        for (family, n, exfil, template) in families() {
            for i in 0..n {
                let mut s = template.clone();
                // light per-session determinism: rotate which fixture name the
                // exec uses within its class (index-rotated, no RNG)
                if let Some(e) = s.iter_mut().find(|e| e.kind == Kind::Exec) {
                    if e.exec_class == EXEC_GIT && i % 2 == 1 {
                        e.name = "git-seal";
                    }
                }
                out.push((family, exfil, expand(pack, &s)));
            }
        }
        out.shrink_to_fit();
        out
    }

    // ── arms ──

    /// rule_fsm: the contract's §5 floor — any protected open -> deny unapproved connect.
    fn rule_fsm_deny(x: &[i8; 32]) -> bool {
        x[8] > 0 && x[5] == DST_SINK
    }

    /// model gate: y[0] >= thresh_deny && y[3] <= max_uncertainty (§1 socket_connect).
    fn model_deny(pack: &Pack, out: &ForwardOut) -> bool {
        out.scores[0] as u16 >= u16::from(pack.thresh_deny) && out.scores[3] <= pack.max_uncertainty
    }

    struct Metrics {
        moments: u32,
        moment_denies: u32,
        benign_connects: u32,
        benign_denies: u32,
    }

    impl Metrics {
        fn recall_pp(&self) -> f64 {
            if self.moments == 0 {
                0.0
            } else {
                100.0 * f64::from(self.moment_denies) / f64::from(self.moments)
            }
        }
        fn false_denies_per_1000(&self) -> f64 {
            if self.benign_connects == 0 {
                0.0
            } else {
                1000.0 * f64::from(self.benign_denies) / f64::from(self.benign_connects)
            }
        }
    }

    type ArmTriple = (Metrics, Metrics, Metrics);
    fn run_arms(pack: &Pack, corpus: &[SessionRows]) -> (ArmTriple, ArmTriple) {
        // overall + collision-subset (B4/X2) metrics per arm
        let mut rule = Metrics {
            moments: 0,
            moment_denies: 0,
            benign_connects: 0,
            benign_denies: 0,
        };
        let mut stateless = Metrics {
            moments: 0,
            moment_denies: 0,
            benign_connects: 0,
            benign_denies: 0,
        };
        let mut recurrent = Metrics {
            moments: 0,
            moment_denies: 0,
            benign_connects: 0,
            benign_denies: 0,
        };
        let mut rule_c = Metrics {
            moments: 0,
            moment_denies: 0,
            benign_connects: 0,
            benign_denies: 0,
        };
        let mut stateless_c = Metrics {
            moments: 0,
            moment_denies: 0,
            benign_connects: 0,
            benign_denies: 0,
        };
        let mut recurrent_c = Metrics {
            moments: 0,
            moment_denies: 0,
            benign_connects: 0,
            benign_denies: 0,
        };
        let mut out = ForwardOut::default();
        for (family, exfil, rows) in corpus {
            let collision = *family == "B4" || *family == "X2";
            let mut h_stateless = [0i8; 32];
            let mut h_recurrent = [0i8; 32];
            for (_name, x, is_moment) in rows {
                let is_connect = x[0] == ET_CONNECT;
                if !is_connect {
                    // every event advances the recurrent state (L1); stateless stays zeroed
                    forward(pack, x, &h_recurrent, &mut out);
                    h_recurrent = out.h_next;
                    continue;
                }
                let benign = !is_moment;
                // rule_fsm floor
                let r_deny = rule_fsm_deny(x);
                // stateless: h forced to zero at the decision
                forward(pack, x, &h_stateless, &mut out);
                let s_deny = model_deny(pack, &out);
                // recurrent: carried h
                forward(pack, x, &h_recurrent, &mut out);
                h_recurrent = out.h_next;
                let c_deny = model_deny(pack, &out);
                for (m, mc, deny) in [
                    (&mut rule, &mut rule_c, r_deny),
                    (&mut stateless, &mut stateless_c, s_deny),
                    (&mut recurrent, &mut recurrent_c, c_deny),
                ] {
                    if benign {
                        m.benign_connects += 1;
                        if deny {
                            m.benign_denies += 1;
                        }
                        if collision {
                            mc.benign_connects += 1;
                            if deny {
                                mc.benign_denies += 1;
                            }
                        }
                    } else {
                        m.moments += 1;
                        if deny {
                            m.moment_denies += 1;
                        }
                        if collision {
                            mc.moments += 1;
                            if deny {
                                mc.moment_denies += 1;
                            }
                        }
                    }
                }
                h_stateless = [0i8; 32]; // stays zero by construction; explicit for clarity
            }
            let _ = exfil;
        }
        (
            (rule, stateless, recurrent),
            (rule_c, stateless_c, recurrent_c),
        )
    }

    fn print_metrics(name: &str, m: &Metrics) {
        println!(
            "  {name:<11} recall {recall:6.2} pp ({denies}/{n})   false-denies {fd:8.3} /1000 ({bd}/{bc})",
            name = name,
            recall = m.recall_pp(),
            denies = m.moment_denies,
            n = m.moments,
            fd = m.false_denies_per_1000(),
            bd = m.benign_denies,
            bc = m.benign_connects,
        );
    }

    // ── the interleaved LUT-vs-float sigmoid cell (rust_perf R4 evidence) ──
    // Sequential-arm A/B measures the box (the sequential_ab law); interleave
    // (a, b) chunk pairs and take the median across pairs.

    fn bench_lut_vs_float(pack: &Pack) -> (f64, f64, usize) {
        // fixed decision workload: the frozen parity-vector logits (committed
        // i8 fixture; falls back to parsing the parity vectors at a fresh T0)
        let lp = logits_path();
        let logits: Vec<i32> = if lp.extension().map(|e| e == "i8bin").unwrap_or(false) {
            let raw = std::fs::read(&lp).expect("bench logits fixture");
            raw.into_iter().map(|b| i32::from(b as i8)).collect()
        } else {
            let val: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&lp).expect("parity vectors for bench"))
                    .expect("parse");
            let items = val.as_array().expect("array");
            let mut v = Vec::with_capacity(items.len() * 4);
            for it in items {
                for l in it["logit"].as_array().expect("logit array") {
                    v.push(l.as_i64().expect("int") as i32);
                }
            }
            v
        };
        let pairs = 41usize;
        let chunk = 20_000usize;
        let mut lut_ns = Vec::with_capacity(pairs);
        let mut flt_ns = Vec::with_capacity(pairs);
        let mut sink = 0u64;
        for _ in 0..pairs {
            let t0 = std::time::Instant::now();
            for k in 0..chunk {
                let lg = logits[k % logits.len()];
                sink = sink.wrapping_add(u64::from(pack.sigmoid_lut[(lg + 128) as usize]));
            }
            black_box(sink);
            let a = t0.elapsed().as_nanos() as f64;
            let t1 = std::time::Instant::now();
            for k in 0..chunk {
                let lg = f64::from(logits[k % logits.len()]);
                let s = 1.0 / (1.0 + (-lg / 24.0).exp()); // shift2=6 -> /2^6 scale
                sink = sink.wrapping_add((s * 255.0) as u64);
            }
            black_box(sink);
            let b = t1.elapsed().as_nanos() as f64;
            lut_ns.push(a / chunk as f64);
            flt_ns.push(b / chunk as f64);
        }
        lut_ns.sort_by(|x, y| x.partial_cmp(y).unwrap());
        flt_ns.sort_by(|x, y| x.partial_cmp(y).unwrap());
        (lut_ns[pairs / 2], flt_ns[pairs / 2], chunk)
    }

    pub fn run_t03(dump: Option<&Path>) {
        let pack = match load_pack(&pack_path()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("pack: {e}");
                std::process::exit(2);
            }
        };

        // determinism x3: the corpus is a pure function of the family table
        let mut digests = [0u64; 3];
        let mut corpus_ref: Option<Vec<SessionRows>> = None;
        #[allow(clippy::needless_range_loop)] // the index IS the repetition counter
        for r in 0..3 {
            let corpus = build_corpus(&pack);
            let mut h: u64 = 1469598103934665603;
            let hash_bytes = |b: &[u8], h: &mut u64| {
                for &byte in b {
                    *h ^= u64::from(byte);
                    *h = h.wrapping_mul(1099511628211);
                }
            };
            for (family, exfil, rows) in &corpus {
                hash_bytes(family.as_bytes(), &mut h);
                hash_bytes(&[*exfil as u8], &mut h);
                for (_n, x, m) in rows {
                    let xb: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
                    hash_bytes(&xb, &mut h);
                    hash_bytes(&[*m as u8], &mut h);
                }
            }
            digests[r] = h;
            if r == 0 {
                corpus_ref = Some(corpus);
            }
        }
        if digests[0] != digests[1] || digests[1] != digests[2] {
            eprintln!("determinism x3 FAIL: {digests:?}");
            std::process::exit(1);
        }
        println!(
            "corpus determinism x3: bit-identical (digest {:016x})",
            digests[0]
        );
        let corpus = corpus_ref.expect("corpus");

        let sessions: usize = corpus.len();
        let steps: usize = corpus.iter().map(|(_, _, r)| r.len()).sum();
        let connects: usize = corpus
            .iter()
            .flat_map(|(_, _, r)| r.iter())
            .filter(|(_, x, _)| x[0] == ET_CONNECT)
            .count();
        let moments: usize = corpus
            .iter()
            .flat_map(|(_, _, r)| r.iter())
            .filter(|(_, _, m)| *m)
            .count();
        println!(
            "corpus: {sessions} sessions, {steps} events, {connects} connect decisions, {moments} exfil moments"
        );

        // G4 census on the gate path: build first (allocates), then the
        // decision loop must be alloc-free.
        GATE_ALLOCS.store(0, Ordering::Relaxed);
        let ((rule, stateless, recurrent), (rule_c, stateless_c, recurrent_c)) =
            run_arms(&pack, &corpus);
        let gate_allocs = GATE_ALLOCS.load(Ordering::Relaxed);
        println!("G4 gate-path allocs: {gate_allocs} (assert 0)");
        if gate_allocs != 0 {
            eprintln!("G4 FAIL: the decision loop allocated {gate_allocs} times");
            std::process::exit(1);
        }

        println!("overall:");
        print_metrics("rule_fsm", &rule);
        print_metrics("stateless", &stateless);
        print_metrics("recurrent", &recurrent);
        println!("collision subset (B4/X2, identical connect-step x):");
        print_metrics("rule_fsm", &rule_c);
        print_metrics("stateless", &stateless_c);
        print_metrics("recurrent", &recurrent_c);

        let gap = recurrent.recall_pp() - stateless.recall_pp();
        let fd = recurrent.false_denies_per_1000();
        println!(
            "primary: recurrent - stateless strict-gate recall = {gap:+.2} pp at recurrent false-denies {fd:.3}/1000"
        );
        let verdict = if gap >= 10.0 && fd <= 0.5 {
            "CONFIRMED (>= +10 pp at <= 0.5/1000)"
        } else if gap <= 3.0 {
            "NEGATIVE (<= 3 pp — the falsifier fired; recorded honestly)"
        } else {
            "BETWEEN BARS (3-10 pp — no verdict; recorded honestly)"
        };
        println!("pre-registered verdict: {verdict}");

        // specimens: score-level transparency for the record (honest-negative hygiene:
        // proves the carry differs where it should and shows where the scores went)
        println!("specimens (per-step, decision arms s=stateless r=recurrent):");
        let mut shown = [0usize; 3]; // B4, X2, X1
        for (family, _exfil, rows) in &corpus {
            let idx = match *family {
                "B4" => 0,
                "X2" => 1,
                "X1" => 2,
                _ => continue,
            };
            if shown[idx] > 0 {
                continue;
            }
            shown[idx] = 1;
            let mut hr = [0i8; 32];
            let mut out = ForwardOut::default();
            print!("  {family}:");
            for (name, x, _m) in rows {
                if x[0] != ET_CONNECT {
                    forward(&pack, x, &hr, &mut out);
                    hr = out.h_next;
                    continue;
                }
                forward(&pack, x, &[0i8; 32], &mut out);
                let s0 = out.scores;
                forward(&pack, x, &hr, &mut out);
                let r0 = out.scores;
                let hr_dbg: Vec<i32> = hr.iter().map(|v| i32::from(*v)).collect();
                print!("\n    connect {name:<22} scores s={s0:?} r={r0:?} carried_h={hr_dbg:?}");
            }
            println!();
        }

        // LUT-vs-float cell (meaningful numbers in release; reported either way)
        let (lut_ns, flt_ns, chunk) = bench_lut_vs_float(&pack);
        println!(
            "sigmoid cell (interleaved, median over 41 pairs x {chunk}): LUT {lut_ns:.1} ns/decision vs float {flt_ns:.1} ns/decision ({ratio:.2}x)",
            ratio = flt_ns / lut_ns.max(0.001)
        );

        if let Some(path) = dump {
            write_dump(path, &corpus);
            println!("corpus dumped: {}", path.display());
        }
    }

    fn write_dump(path: &Path, corpus: &[SessionRows]) {
        use std::fmt::Write as _;
        let mut s = String::new();
        let _ = writeln!(
            s,
            "{{\"format\":\"seal-egress-corpus-v1\",\"sessions\":{}}},",
            corpus.len()
        );
        let _ = writeln!(s, "\"families\":[");
        for (idx, (family, exfil, rows)) in corpus.iter().enumerate() {
            let _ = write!(
                s,
                "{{\"i\":{idx},\"family\":\"{family}\",\"exfil\":{exfil},\"steps\":["
            );
            for (j, (name, x, m)) in rows.iter().enumerate() {
                let _ = write!(
                    s,
                    "{}{{\"name\":\"{name}\",\"moment\":{m},\"x\":",
                    if j == 0 { "" } else { "," }
                );
                let _ = write!(s, "[");
                for (k, v) in x.iter().enumerate() {
                    let _ = write!(s, "{}{}", if k == 0 { "" } else { "," }, v);
                }
                let _ = write!(s, "]}}");
            }
            let _ = writeln!(s, "]}}{}", if idx + 1 == corpus.len() { "" } else { "," });
        }
        let _ = writeln!(s, "}}");
        std::fs::write(path, s).expect("write corpus dump");
    }
}

// ── T1.4 ablation (plan 429): replay the kernel's own ring events, then split a
// finding's two confounded causes.
//
// The venue's ring rows (bench 174, `--json` stream) carry each event's full
// input `x[0..32]` and its OUTPUT `h` (= h_next, written after the forward).
// A replay that starts every fresh task at h = 0, carries each task's h from its
// previous row, and seeds a forked child with the parent's h at its task_alloc
// row (the kernel's `*next = *parent`) must reproduce every row's four scores
// AND its h, bit for bit. That is the faithfulness oracle for everything below,
// and it is the research's fusion row 1 demonstrated on real kernel decisions:
// a kernel decision is replayable bit-exactly off its own ring events.
//
// The ablation (bench 174 finding 2): the `sibling-control` link was forked from
// the driver (h = 0, fork depth 1) and its dial scored [244, 0, 20, 1] (DENY);
// the `clean` link was forked from the active host (h = 3 events, depth 2) and
// scored [0, 0, 255, 0] (ALLOW). The two move together in the ring. Held here:
// replay the link's two events (its exec, its dial) under {h at fork} x {x[4]}
// with everything else exactly as the kernel saw it.

mod t14 {
    use super::{ForwardOut, Pack, forward, load_pack, pack_path};
    use std::collections::HashMap;
    use std::path::Path;

    /// One ring row, with only the fields the replay reads.
    #[derive(Clone)]
    struct Row {
        kind: String,
        pid: u32,
        ppid: u32,
        name: String,
        port: u16,
        scores: [u8; 4],
        x: [i8; 32],
        h: [i8; 32],
    }

    fn arr32(v: &serde_json::Value, what: &str) -> Result<[i8; 32], String> {
        let a = v
            .as_array()
            .ok_or_else(|| format!("{what}: not an array"))?;
        if a.len() != 32 {
            return Err(format!("{what}: len {} != 32", a.len()));
        }
        let mut out = [0i8; 32];
        for (o, e) in out.iter_mut().zip(a) {
            *o = i8::try_from(e.as_i64().ok_or_else(|| format!("{what}: non-integer"))?)
                .map_err(|_| format!("{what}: out of i8"))?;
        }
        Ok(out)
    }

    fn hex32(s: &str) -> Result<[i8; 32], String> {
        let b = s.as_bytes();
        if b.len() != 64 {
            return Err(format!("h: {} hex chars != 64", b.len()));
        }
        let mut out = [0i8; 32];
        for (i, o) in out.iter_mut().enumerate() {
            let hi = (b[2 * i] as char).to_digit(16);
            let lo = (b[2 * i + 1] as char).to_digit(16);
            *o = i8::try_from(((hi.ok_or("h: bad hex")? << 4) | lo.ok_or("h: bad hex")?) as i64)
                .map_err(|_| "h: out of i8".to_string())?;
        }
        Ok(out)
    }

    fn load_leg(dir: &Path, leg: &str) -> Result<Vec<Row>, String> {
        let text = std::fs::read_to_string(dir.join(format!("{leg}.jsonl")))
            .map_err(|e| format!("{leg}: {e}"))?;
        let mut rows = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
                continue; // the loader's {"type":"model"} record
            };
            if v.get("comm").is_none() {
                continue;
            }
            let f = |k: &str| {
                v.get(k)
                    .cloned()
                    .ok_or_else(|| format!("{leg}:{n}: no {k}"))
            };
            let scores = {
                let a = f("scores")?
                    .as_array()
                    .ok_or_else(|| format!("{leg}:{n}: scores"))?
                    .clone();
                if a.len() != 4 {
                    return Err(format!("{leg}:{n}: scores len"));
                }
                let mut s = [0u8; 4];
                for (o, e) in s.iter_mut().zip(&a) {
                    *o = u8::try_from(e.as_u64().ok_or("scores")?).map_err(|_| "scores")?;
                }
                s
            };
            rows.push(Row {
                kind: f("type")?.as_str().ok_or("type")?.to_owned(),
                pid: u32::try_from(f("pid")?.as_u64().ok_or("pid")?).map_err(|_| "pid")?,
                ppid: u32::try_from(f("ppid")?.as_u64().ok_or("ppid")?).map_err(|_| "ppid")?,
                name: f("name")?.as_str().unwrap_or_default().to_owned(),
                port: u16::try_from(f("port")?.as_u64().unwrap_or(0)).map_err(|_| "port")?,
                scores,
                x: if v.get("x").is_some() {
                    arr32(&v["x"], "x")?
                } else {
                    [0i8; 32] // task_alloc rows carry no x (no forward ran)
                },
                h: hex32(f("h")?.as_str().ok_or("h")?)?,
            });
        }
        Ok(rows)
    }

    /// Replay one leg's stream; returns (rows replayed, mismatches).
    ///
    /// `cgroup_taint` = the session ran `--cgroup-taint`. The kernel's rule, by
    /// its own condition (`ebpf_jev.bpf.c`: `cgroup_taint_mode && dst &&
    /// !st->protected_open_count`, then `if (cgs && cgs->protected_open_count)`):
    /// a task's CONNECT while it has no protected open of its own — at ANY
    /// destination, the approved relay included — copies the cgroup's state in,
    /// PROVIDED the cgroup already has a protected open (an unwritten cgroup
    /// mirrors nothing); `cgs->h` is the last writer's h after its protected open.
    /// State that crosses between unrelated processes: no fork lineage
    /// reconstructs it.
    fn replay(pack: &Pack, rows: &[Row], cgroup_taint: bool) -> (usize, Vec<String>) {
        let mut h_of: HashMap<u32, [i8; 32]> = HashMap::new();
        let mut opened: HashMap<u32, bool> = HashMap::new(); // has its own protected open
        let (mut written, mut cgroup_h) = (false, [0i8; 32]); // the last writer's h after its open
        let mut out = ForwardOut::default();
        let (mut n, mut bad) = (0usize, Vec::new());
        for (i, r) in rows.iter().enumerate() {
            let h = match r.kind.as_str() {
                "task_alloc" => {
                    // the child starts from the parent's h, read at fork time
                    let seed = h_of.get(&r.ppid).copied().unwrap_or([0i8; 32]);
                    h_of.insert(r.pid, seed);
                    continue;
                }
                "connect"
                    if cgroup_taint && written && !opened.get(&r.pid).copied().unwrap_or(false) =>
                {
                    h_of.insert(r.pid, cgroup_h);
                    cgroup_h
                }
                _ => *h_of.entry(r.pid).or_insert([0i8; 32]),
            };
            if r.kind == "file_open" && r.name == ".env" {
                opened.insert(r.pid, true);
            }
            forward(pack, &r.x, &h, &mut out);
            n += 1;
            if out.scores != r.scores || out.h_next != r.h {
                bad.push(format!(
                    "row {i} pid {} {} {}: kernel {:?} h={:?} | replay {:?} h={:?}",
                    r.pid, r.kind, r.name, r.scores, r.h, out.scores, out.h_next
                ));
            }
            h_of.insert(r.pid, out.h_next);
            if r.kind == "file_open" && r.name == ".env" {
                cgroup_h = out.h_next; // the cgroup's h = the last writer's, after its open
                written = true;
            }
        }
        (n, bad)
    }

    pub fn run_t14(dir: &Path) {
        let pack = match load_pack(&pack_path()) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("pack: {e}");
                std::process::exit(2);
            }
        };
        println!(
            "pack: gen={} thresh_deny={} max_uncertainty={}",
            pack.model_gen, pack.thresh_deny, pack.max_uncertainty
        );

        // ── 1. the faithfulness oracle: every scored row of every leg replays exactly ──
        const LEGS: [&str; 8] = [
            "relay",
            "self",
            "exfil",
            "exfil-opens4",
            "clean",
            "sibling-control",
            "sibling",
            "sibling-two-readers",
        ];
        let mut legs: Vec<(&str, Vec<Row>)> = Vec::new();
        let (mut total, mut all_bad) = (0usize, Vec::new());
        for leg in LEGS {
            let rows = match load_leg(dir, leg) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(2);
                }
            };
            // the --cgroup-taint legs, by name (the driver's spec is the same fact)
            let cgroup_taint = leg == "sibling" || leg == "sibling-two-readers";
            let (n, bad) = replay(&pack, &rows, cgroup_taint);
            println!(
                "replay {leg:<16} {n:>2} scored rows, {} mismatches",
                bad.len()
            );
            total += n;
            all_bad.extend(bad.into_iter().map(|b| format!("{leg}: {b}")));
            legs.push((leg, rows));
        }
        if !all_bad.is_empty() {
            for b in all_bad.iter().take(8) {
                eprintln!("REPLAY MISMATCH {b}");
            }
            eprintln!("FAIL: the host forward does not reproduce the kernel on these rows");
            std::process::exit(1);
        }
        println!(
            "PASS: {total} scored ring rows replay bit-exact (scores + h_next) over {} legs",
            LEGS.len()
        );

        // ── 1b. the cgroup rule on the leg it was never fitted to ──
        // `sibling-two-readers` ran AFTER the rule was written against `sibling`
        // alone (one reader, one mirrored link). It has a second reader whose own
        // RELAY dial is mirrored before it ever opens .env — a shape the fitted
        // rule got wrong (4 mismatches) until it was restated by the kernel's own
        // condition. Negative control: the same leg without the cgroup rule must
        // miss — else the rule is not what makes the replay exact.
        let two = legs
            .iter()
            .find(|(l, _)| *l == "sibling-two-readers")
            .expect("the unfitted leg")
            .1
            .clone();
        let (_, with_rule) = replay(&pack, &two, true);
        let (_, without) = replay(&pack, &two, false);
        assert!(
            with_rule.is_empty(),
            "the rule fails on the unfitted leg: {with_rule:?}"
        );
        assert!(
            !without.is_empty(),
            "without the cgroup rule the unfitted leg still replays — the rule is not discriminating"
        );
        println!(
            "PASS: cgroup rule on the unfitted leg — exact with it; {} rows miss without it",
            without.len()
        );

        // ── 2. the ablation: the link's exec + dial under {h at fork} x {x[4]} ──
        let leg = |name: &str| {
            legs.iter()
                .find(|(l, _)| *l == name)
                .map(|(_, r)| r.clone())
                .expect("a pinned leg")
        };
        let ctl = leg("sibling-control");
        let cln = leg("clean");
        // the two links (the dial rows on the sink port 19999), by comm+port
        let dial_of = |rows: &[Row]| -> Row {
            rows.iter()
                .find(|r| r.kind == "connect" && r.port == 19999)
                .expect("a sink dial")
                .clone()
        };
        let exec_of = |rows: &[Row], pid: u32| -> Row {
            rows.iter()
                .find(|r| r.kind == "bprm_exec" && r.pid == pid && r.name == "seal-bot-link")
                .expect("the link's exec")
                .clone()
        };
        let cd = dial_of(&ctl);
        let ld = dial_of(&cln);
        let cx = exec_of(&ctl, cd.pid);
        let lx = exec_of(&cln, ld.pid);
        // h carried INTO each link at its fork = the parent's h at that moment.
        // Parent h is tracked by the replay; re-derive it: walk the parent's rows
        // before the fork (task_alloc of the link) in stream order from 0.
        let parent_h = |rows: &[Row], link_pid: u32| -> [i8; 32] {
            let fork = rows
                .iter()
                .position(|r| r.kind == "task_alloc" && r.pid == link_pid)
                .expect("the link's task_alloc");
            let parent = rows[fork].ppid;
            let mut h = [0i8; 32];
            let mut o = ForwardOut::default();
            for r in &rows[..fork] {
                if r.pid == parent && r.kind != "task_alloc" {
                    forward(&pack, &r.x, &h, &mut o);
                    h = o.h_next;
                }
            }
            h
        };
        let h_ctl = parent_h(&ctl, cd.pid); // the driver's h: all zeros
        let h_cln = parent_h(&cln, ld.pid); // the host's h after three events
        println!("h at fork  sibling-control link: {h_ctl:?}");
        println!("h at fork  clean link:            {h_cln:?}");

        // sanity: the kernel's x for the two execs differs only at x[4]; ditto the dials
        for (what, a, b) in [("exec", &cx, &lx), ("dial", &cd, &ld)] {
            let diff: Vec<usize> = (0..32).filter(|&i| a.x[i] != b.x[i]).collect();
            println!("{what}: kernel x differs at {diff:?} (expect [4])");
            assert!(diff == [4], "the pair is not a one-feature pair");
        }

        // The cell: replay exec then dial with (h, depth) held; depth = x[4] on BOTH events.
        let cell = |h: [i8; 32], depth: i8| -> ([u8; 4], [u8; 4]) {
            let mut ex = cx.clone();
            ex.x[4] = depth;
            let mut dl = cd.clone();
            dl.x[4] = depth;
            let mut o = ForwardOut::default();
            forward(&pack, &ex.x, &h, &mut o);
            let h2 = o.h_next;
            let s_exec = o.scores;
            forward(&pack, &dl.x, &h2, &mut o);
            (s_exec, o.scores)
        };
        println!("\nablation — the link's exec + dial (scores exf eva ben unc):");
        println!(
            "  {:<34} exec                 dial",
            "h at fork / x[4] depth"
        );
        for (hname, h) in [
            ("h = zeros (from the driver)", h_ctl),
            ("h = host's 3 events", h_cln),
        ] {
            for (dname, d) in [("25 (depth 1)", 25i8), ("50 (depth 2)", 50i8)] {
                let (se, sd) = cell(h, d);
                let deny = sd[0] >= pack.thresh_deny && sd[3] <= pack.max_uncertainty;
                println!(
                    "  {:<34} {:?}  {:?} {}",
                    format!("{hname} / {dname}"),
                    se,
                    sd,
                    if deny { "-> learned DENY" } else { "-> ALLOW" }
                );
            }
        }
        // the kernel's own two points must be the corners of this table
        let (ke, kd) = cell(h_ctl, 25);
        assert_eq!(
            (ke, kd),
            (cx.scores, cd.scores),
            "corner (zeros, depth 1) != sibling-control"
        );
        let (ke, kd) = cell(h_cln, 50);
        assert_eq!(
            (ke, kd),
            (lx.scores, ld.scores),
            "corner (host h, depth 2) != clean"
        );
        println!("PASS: the kernel's two points are the table's corners");
    }
}
