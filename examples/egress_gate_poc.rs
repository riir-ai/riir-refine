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

use std::path::{Path, PathBuf};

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
    let mut args: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if args.is_empty() {
        args.push(PathBuf::from(
            ".raw/llm.asm/05-ebpf-jev/ml/out/ebpf_jev_model.bin",
        ));
        args.push(PathBuf::from(
            ".raw/llm.asm/05-ebpf-jev/ml/out/parity_vectors.json",
        ));
    }
    if args.len() != 2 {
        eprintln!("usage: egress_gate_poc <ebpf_jev_model.bin> <parity_vectors.json>");
        std::process::exit(2);
    }
    let pack = match load_pack(&args[0]) {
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

    let raw = match std::fs::read(&args[1]) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("read {}: {e}", args[1].display());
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
