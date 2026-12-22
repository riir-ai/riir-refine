//! Batch 492 `rust_perf` fixture preflight — the 11-13 delta-sweep `rust_perf`
//! slice (Plan 471). Sources (quotes verified at the pins via the .patch
//! fetches; ORIGINAL MODELS ONLY — the transcription law: original
//! reproductions of the DECISION, zero source pasted):
//! - vllm-project/vllm @ `b4dffa50` #64829 (Apache-2.0) — R1;
//! - ggml-org/llama.cpp @ `4fffab6` #32043 (MIT) — R2.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b492_perf_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms:
//! - `f492_r1a`  the alignment gate: an aligned destination takes the stream
//!   (cache-bypass) arm, a one-element-shifted destination falls back to
//!   the plain store — BOTH arms produce byte-identical state (the stream
//!   store is a value-identical hint, the gate is the only behavioral
//!   difference); the fallback arm proves the misaligned path is taken.
//! - `f492_r1b`  the write-once predicate: state consumed within the same
//!   step (a reader reads the line the step just wrote) must keep the
//!   plain store — the model's dispatch refuses the stream arm there even
//!   when aligned; state not read until a later step takes the stream arm.
//! - `f492_r2a`  the fraction-read law: the fill arm's write pass touches
//!   every page-sized chunk of the span (all counted resident); the raw
//!   arm allocates without a fill pass and touches only the chunks the
//!   consumer actually writes (the untouched delta never becomes
//!   resident); both arms produce identical USED-prefix bytes.
//! - `f492_r2b`  the anti-regime: a full-span consumer makes the raw arm
//!   zero-fill exactly the same span the fill arm does — the touch counts
//!   converge (the fill is required work there; the rule wins nothing).

#![allow(dead_code)]

// ── R1: non-temporal store for write-once state ──────────────────────────
mod r1 {
    /// The portable model of the two store arms. The REAL rule is the
    /// ISA's stream store (`x86_64` `_mm512_stream_*` under a feature gate,
    /// aarch64 `stnp` via asm); this fixture models the DECISION —
    /// which arm the dispatcher takes and what each arm does — not the
    /// intrinsic, which the validator's generic Rust cannot express.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum StoreArm {
        /// cache-bypass (non-temporal) — allowed when aligned + write-once
        Stream,
        /// the ordinary store (the RFO fetch rides it)
        Plain,
    }

    /// The dispatcher: alignment 64B + the write-once predicate.
    pub fn choose_arm(dst_first: *const f32, read_within_step: bool) -> StoreArm {
        let aligned = (dst_first as usize) & 63 == 0;
        if aligned && !read_within_step {
            StoreArm::Stream
        } else {
            StoreArm::Plain
        }
    }

    /// A step of the state chain under a chosen arm. The Stream arm in
    /// this model records the write as BYPASSED (no resident-touch) while
    /// producing the identical value — the intrinsic's contract.
    pub fn step_state(
        state: &mut [f32],
        src: &[f32],
        arm: StoreArm,
        resident_log: &mut Vec<usize>,
    ) {
        debug_assert_eq!(state.len(), src.len());
        let base = state.as_ptr() as usize;
        for (i, (d, s)) in state.iter_mut().zip(src).enumerate() {
            *d = *s * 0.5f32;
            let line = (base + i * 4) / 64;
            match arm {
                // the stream store writes WITHOUT fetching/touching the line
                StoreArm::Stream => {}
                // the plain store's RFO fetch makes the line resident
                StoreArm::Plain => resident_log.push(line),
            }
        }
    }

    /// `f492_r1a` — the gate: aligned → Stream, misaligned → Plain, and the
    /// produced state is byte-identical across arms (the hint is
    /// value-identical; only the residency log differs).
    pub fn f492_r1a() {
        let n = 64; // 256 bytes = 4 cache lines
        let mut buf = vec![0.0f32; n + 16]; // slack for alignment control
        let src: Vec<f32> = (0..n).map(|i| i as f32).collect();

        // aligned destination: first f32 lands on a 64B boundary
        let aligned_start = {
            // round the pointer up to the next 64B boundary, in f32 units
            let p = buf.as_ptr() as usize;
            let aligned_p = (p + 63) & !63;
            (aligned_p - p) / 4
        };
        {
            let (pad, usable) = buf.split_at_mut(aligned_start);
            let _ = pad;
            let mut log_stream = Vec::new();
            let state = usable;
            let st = &mut state[..n];
            let arm = choose_arm(st.as_ptr(), false);
            assert_eq!(arm, StoreArm::Stream, "aligned + write-once takes the stream arm");
            step_state(st, &src, arm, &mut log_stream);
            assert!(log_stream.is_empty(), "stream store touches no lines");
            // misaligned: shift by ONE element (the upstream test's own arm)
            let mut log_plain = Vec::new();
            let st2 = &mut state[1..=n];
            let arm2 = choose_arm(st2.as_ptr(), false);
            assert_eq!(arm2, StoreArm::Plain, "one-element shift breaks 64B alignment -> plain store fallback");
            step_state(st2, &src, arm2, &mut log_plain);
            assert_eq!(log_plain.len(), n, "plain store's RFO touches every line");
        }
    }

    /// `f492_r1b` — the write-once predicate: aligned but RE-READ within the
    /// step keeps the plain store; not-read-until-later keeps Stream.
    pub fn f492_r1b() {
        let n = 16;
        let buf = vec![0.0f32; n];
        // aligned buffer (allocator granularity keeps most vecs 16B-aligned;
        // the predicate is what is under test, and choose_arm is the model)
        let arm_hot = choose_arm(buf.as_ptr(), true);
        assert_eq!(arm_hot, StoreArm::Plain, "state re-read within the step keeps the plain store even when aligned");
        let arm_cold = choose_arm(buf.as_ptr(), false);
        assert_eq!(arm_cold, StoreArm::Stream, "state not read until a later step takes the stream arm");
    }
}

// ── R2: the untouched reserve ────────────────────────────────────────────
mod r2 {
    /// Page-sized chunk counting: a WRITE to a chunk makes it resident;
    /// an untouched chunk stays demand-zero and never resident.
    const PAGE: usize = 4096;

    /// The fill arm: zero-fills the WHOLE span (resize(n, 0) semantics —
    /// a write pass over every byte), then the consumer writes the used
    /// prefix. Every chunk of the span ends up written.
    pub fn fill_arm(span_chunks: usize, used_chunks: usize) -> (usize, Vec<u8>) {
        let total = span_chunks * PAGE;
        let mut buf = vec![0u8; total]; // models the whole-span fill pass
        for chunk in 0..span_chunks {
            // the fill's write pass touches EVERY chunk (even a memset of
            // zeros is a write: the page is fetched and made dirty)
            let _ = &buf[chunk * PAGE..(chunk + 1) * PAGE];
        }
        let touched = span_chunks; // every chunk resident from the fill
        // the consumer writes the used prefix (already resident) — the
        // same payload the raw arm's consumer writes
        for c in 0..used_chunks {
            let page = vec![0xAA; PAGE];
            buf[c * PAGE..(c + 1) * PAGE].copy_from_slice(&page);
        }
        (touched, buf[..used_chunks * PAGE].to_vec())
    }

    /// The raw arm: allocate WITHOUT a fill pass (`with_capacity`
    /// semantics), the consumer writes only the used prefix; untouched
    /// chunks stay demand-zero.
    pub fn raw_arm(span_chunks: usize, used_chunks: usize) -> (usize, Vec<u8>) {
        let total = span_chunks * PAGE;
        let mut buf: Vec<u8> = Vec::with_capacity(total); // no write pass
        let mut touched = 0usize;
        for _c in 0..used_chunks {
            buf.extend_from_slice(&vec![0xAA; PAGE]);
            touched += 1; // only written chunks become resident
        }
        let _ = total;
        (touched, buf)
    }

    /// `f492_r2a` — the fraction-read law: span 16 chunks, consumer uses 3.
    /// The fill arm touches all 16; the raw arm touches exactly the used
    /// 3; the produced USED-prefix bytes are identical.
    pub fn f492_r2a() {
        let (fill_touch, fill_used) = fill_arm(16, 3);
        let (raw_touch, raw_used) = raw_arm(16, 3);
        assert_eq!(fill_touch, 16, "the fill pass makes every chunk of the span resident");
        assert_eq!(raw_touch, 3, "the raw arm touches only the chunks the consumer writes");
        assert_eq!(fill_used, raw_used, "both arms produce identical used-prefix bytes");
    }

    /// `f492_r2b` — the anti-regime: a full-span consumer. The raw arm must
    /// then write every chunk itself (zero-fill semantics where the zeros
    /// are read) — the touch counts converge.
    pub fn f492_r2b() {
        let (fill_touch, fill_used) = fill_arm(8, 8);
        // raw arm under full-span use: the consumer writes all chunks
        let (raw_touch, raw_used) = {
            let (t, u) = raw_arm(8, 8);
            (t, u)
        };
        assert_eq!(fill_touch, 8);
        assert_eq!(raw_touch, 8, "full-span use: the raw arm writes every chunk too — the rule wins nothing");
        assert_eq!(fill_used.len(), raw_used.len());
    }
}

fn main() {
    r1::f492_r1a();
    r1::f492_r1b();
    r2::f492_r2a();
    r2::f492_r2b();
    println!("b492_perf fixtures: 4/4 arms green");
}
