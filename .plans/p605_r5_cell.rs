//! Plan 605 T5 — R5's falsifier: does baking the handler pointer into each
//! token at record time beat the best incumbent dispatch shape on replay?
//! `rustc --edition 2024 -C opt-level=3 -C codegen-units=1 .plans/p605_r5_cell.rs`
//!
//! Every arm walks the same 32-byte tokens and runs the same handler bodies.
//! Bar, fixed before the first run: "win" means faster than EVERY incumbent by
//! more than 5% on the LCG stream at two of three sizes. Anything else is a face.
use std::hint::black_box;
use std::time::Instant;

type Handler = fn(u64, &[u64; 2]) -> u64;

#[derive(Clone, Copy)]
#[repr(C, align(32))]
struct Token {
    handler: Handler,
    opcode: u16,
    payload: [u64; 2],
}

macro_rules! ops {
    ($($i:literal $name:ident |$s:ident, $p:ident| $body:expr;)*) => {
        $(#[inline(never)] fn $name($s: u64, $p: &[u64; 2]) -> u64 { $body })*
        static TABLE: [Handler; 16] = [$($name),*];
        #[inline(never)]
        fn replay_match(tokens: &[Token]) -> u64 {
            let mut state = 1u64;
            for t in tokens {
                state = match t.opcode {
                    $($i => { let ($s, $p) = (state, &t.payload); $body })*
                    _ => unreachable!(),
                };
            }
            state
        }
        /// The jump table picks the call but the bodies stay out of line.
        #[inline(never)]
        fn replay_match_calls(tokens: &[Token]) -> u64 {
            let mut state = 1u64;
            for t in tokens {
                state = match t.opcode {
                    $($i => $name(state, &t.payload),)*
                    _ => unreachable!(),
                };
            }
            state
        }
    };
}

ops! {
    0 op0 |s, p| s.wrapping_add(p[0]);
    1 op1 |s, p| s.wrapping_mul(p[1] | 1);
    2 op2 |s, p| s ^ p[0].rotate_left(7);
    3 op3 |s, p| s.rotate_left(13) ^ p[1];
    4 op4 |s, p| s.wrapping_sub(p[0] ^ p[1]);
    5 op5 |s, p| (s ^ p[0]).wrapping_mul(31);
    6 op6 |s, p| s.wrapping_add(p[0]).rotate_right(9);
    7 op7 |s, p| s ^ (s >> 7) ^ p[1];
    8 op8 |s, p| s.wrapping_mul(33) ^ p[0];
    9 op9 |s, p| (s & p[0]) ^ p[1];
    10 op10 |s, p| (s | p[0]).wrapping_add(p[1]);
    11 op11 |s, p| s.swap_bytes() ^ p[0];
    12 op12 |s, p| s.wrapping_add(s << 3) ^ p[1];
    13 op13 |s, p| (s ^ p[1]).rotate_left(29);
    14 op14 |s, p| s.wrapping_sub(p[1]).wrapping_mul(17);
    15 op15 |s, p| !s ^ p[0];
}

#[inline(never)]
fn replay_table(tokens: &[Token]) -> u64 {
    let mut state = 1u64;
    for t in tokens {
        state = TABLE[usize::from(t.opcode & 15)](state, &t.payload);
    }
    state
}

/// The hoist shape needs one register per handler, so it only exists for a
/// two-opcode stream.
#[inline(never)]
fn replay_hoist2(tokens: &[Token]) -> u64 {
    let (f0, f1) = (black_box(TABLE[0]), black_box(TABLE[1]));
    let mut state = 1u64;
    for t in tokens {
        state = if t.opcode & 1 == 0 {
            f0(state, &t.payload)
        } else {
            f1(state, &t.payload)
        };
    }
    state
}

#[inline(never)]
fn replay_baked(tokens: &[Token]) -> u64 {
    let mut state = 1u64;
    for t in tokens {
        state = (t.handler)(state, &t.payload);
    }
    state
}

type Replay = fn(&[Token]) -> u64;

fn record(n: usize, opcodes: u64, shape: &str) -> Vec<Token> {
    let mut seed = 0x243F_6A88_85A3_08D3u64;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed >> 33
    };
    (0..n)
        .map(|i| {
            let random = next();
            let opcode = match shape {
                "runs" => (i as u64 / 64) % opcodes,
                "period" => (i as u64 % 16) % opcodes,
                _ => random % opcodes,
            } as u16;
            Token {
                handler: TABLE[usize::from(opcode)],
                opcode,
                payload: [next(), next()],
            }
        })
        .collect()
}

fn main() {
    let incumbents: [(&str, Replay); 4] = [
        ("match", replay_match),
        ("match_calls", replay_match_calls),
        ("table", replay_table),
        ("hoist2", replay_hoist2),
    ];
    let mut lcg_wins = [0; 2];
    for (set, opcodes) in [2u64, 16].into_iter().enumerate() {
        let arms = if opcodes == 2 {
            &incumbents[..]
        } else {
            &incumbents[..3]
        };
        for shape in ["runs", "period", "lcg"] {
            for n in [1_000usize, 100_000, 1_000_000] {
                let tokens = record(n, opcodes, shape);
                let expect = replay_baked(&tokens);
                for (name, f) in arms {
                    assert_eq!(f(&tokens), expect, "{name}");
                }
                let reps = (400_000 / n).max(1);
                let mut times = vec![Vec::new(); arms.len() + 1];
                for round in 0..15 {
                    for k in 0..times.len() {
                        let i = (k + round) % times.len();
                        let f = arms.get(i).map_or(replay_baked as Replay, |a| a.1);
                        let start = Instant::now();
                        for _ in 0..reps {
                            black_box(f(black_box(&tokens)));
                        }
                        times[i].push(start.elapsed().as_nanos() as f64 / (reps * n) as f64);
                    }
                }
                let medians: Vec<f64> = times
                    .iter_mut()
                    .map(|t| {
                        t.sort_by(f64::total_cmp);
                        t[t.len() / 2]
                    })
                    .collect();
                let baked = medians[arms.len()];
                let best = medians[..arms.len()]
                    .iter()
                    .copied()
                    .fold(f64::INFINITY, f64::min);
                if shape == "lcg" && best / baked > 1.05 {
                    lcg_wins[set] += 1;
                }
                print!("ops={opcodes:<2} {shape:<6} n={n:<7} baked={baked:.3}");
                for (arm, m) in arms.iter().zip(&medians) {
                    print!(" {}={m:.3}", arm.0);
                }
                println!(" best/baked={:.3}", best / baked);
            }
        }
    }
    println!(
        "lcg wins over every incumbent: ops=2 {}/3, ops=16 {}/3",
        lcg_wins[0], lcg_wins[1]
    );
}
