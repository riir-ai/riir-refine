//! Batch 616 (Plan 605). Counted and modelled, never timed. Standalone:
//! `rustc --edition 2024 -D warnings [-O] b616_perf_fixtures.rs`.
use std::collections::{HashSet, VecDeque};

// R1: shared operations per allocation, and conservation of slots.

const BATCH: usize = 64;

struct Pool {
    batches: Vec<Vec<u32>>,
    loose: Vec<u32>,
    shared_ops: usize,
}

#[derive(Default)]
struct Magazine {
    ready: Vec<u32>,
    free: Vec<u32>,
}

impl Pool {
    fn new(slots: u32) -> Self {
        let all: Vec<u32> = (0..slots).collect();
        Self {
            batches: all.chunks(BATCH).map(<[u32]>::to_vec).collect(),
            loose: Vec::new(),
            shared_ops: 0,
        }
    }

    fn alloc(&mut self, local: &mut Magazine) -> Option<u32> {
        if let Some(slot) = local.free.pop().or_else(|| local.ready.pop()) {
            return Some(slot);
        }
        self.shared_ops += 1;
        local.ready = match self.batches.pop() {
            Some(batch) => batch,
            None => {
                let from = self.loose.len().saturating_sub(BATCH);
                self.loose.split_off(from)
            }
        };
        local.ready.pop()
    }

    fn free(&mut self, local: &mut Magazine, slot: u32) {
        if local.free.len() == BATCH {
            self.shared_ops += 1;
            self.batches.push(std::mem::take(&mut local.free));
        }
        local.free.push(slot);
    }

    fn flush(&mut self, local: &mut Magazine, combine: bool) {
        let mut held = std::mem::take(&mut local.free);
        let ready = std::mem::take(&mut local.ready);
        if combine {
            held.extend(ready);
            while held.len() >= BATCH {
                self.shared_ops += 1;
                self.batches.push(held.split_off(held.len() - BATCH));
            }
        } else {
            held.extend(ready);
        }
        self.shared_ops += held.len();
        self.loose.extend(held);
    }

    fn slots(&self) -> usize {
        self.batches.iter().map(Vec::len).sum::<usize>() + self.loose.len()
    }
}

fn r1_magazine() {
    let mut pool = Pool::new(8192);
    let mut local = Magazine::default();
    let taken: Vec<u32> = (0..6400).map(|_| pool.alloc(&mut local).unwrap()).collect();
    assert_eq!(pool.shared_ops, 100, "one shared operation per batch");
    assert_eq!(
        taken.iter().collect::<HashSet<_>>().len(),
        6400,
        "no slot handed out twice"
    );
    let last = *taken.last().unwrap();
    for slot in taken {
        pool.free(&mut local, slot);
    }
    assert_eq!(
        pool.alloc(&mut local),
        Some(last),
        "most recently freed comes back first"
    );
    pool.free(&mut local, last);

    // An idle worker strands slots until it flushes; nothing is lost.
    assert!(pool.slots() < 8192);
    pool.flush(&mut local, true);
    assert_eq!(pool.slots(), 8192);

    // 40 ready + 40 free: combining keeps one full batch out of the loose tier.
    let partial = || Magazine {
        ready: (0..40).collect(),
        free: (40..80).collect(),
    };
    let cost = |combine| {
        let mut pool = Pool::new(0);
        pool.flush(&mut partial(), combine);
        assert_eq!(pool.slots(), 80);
        pool.shared_ops
    };
    assert_eq!((cost(true), cost(false)), (17, 80));
}

// R2: exhaustive interleavings over a model where a store may stay invisible
// to the other thread until a fence or an arbitrary later moment.

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct State {
    worker: u8,
    producer: u8,
    announced: (bool, bool), // (stored, visible)
    pushed: (bool, bool),
    locked_by_worker: bool,
    asleep: bool,
    woken: bool,
}

fn loses_a_wakeup(worker_fence: bool, producer_fence: bool, notify_under_lock: bool) -> bool {
    let start = State {
        worker: 0,
        producer: 0,
        announced: (false, false),
        pushed: (false, false),
        locked_by_worker: false,
        asleep: false,
        woken: false,
    };
    let mut seen = HashSet::from([start]);
    let mut todo = vec![start];
    while let Some(s) = todo.pop() {
        let mut next = Vec::new();
        if s.announced == (true, false) {
            next.push(State {
                announced: (true, true),
                ..s
            });
        }
        if s.pushed == (true, false) {
            next.push(State {
                pushed: (true, true),
                ..s
            });
        }
        match s.worker {
            0 => next.push(State {
                worker: 1,
                locked_by_worker: true,
                ..s
            }),
            1 => next.push(State {
                worker: 2,
                announced: (true, false),
                ..s
            }),
            2 if !worker_fence || s.announced.1 => next.push(State { worker: 3, ..s }),
            // Sees the job: does not sleep, releases the lock.
            3 if s.pushed.1 => next.push(State {
                worker: 6,
                locked_by_worker: false,
                ..s
            }),
            3 => next.push(State { worker: 4, ..s }),
            4 => next.push(State {
                worker: 5,
                asleep: true,
                locked_by_worker: false,
                ..s
            }),
            _ => {}
        }
        match s.producer {
            0 => next.push(State {
                producer: 1,
                pushed: (true, false),
                ..s
            }),
            1 if !producer_fence || s.pushed.1 => next.push(State { producer: 2, ..s }),
            2 if s.announced.1 => next.push(State { producer: 3, ..s }),
            2 => next.push(State { producer: 4, ..s }),
            3 if !notify_under_lock || !s.locked_by_worker => {
                next.push(State {
                    producer: 4,
                    woken: s.woken || s.asleep,
                    ..s
                });
            }
            _ => {}
        }
        if next.is_empty() && s.asleep && !s.woken {
            return true;
        }
        todo.extend(next.into_iter().filter(|n| seen.insert(*n)));
    }
    false
}

fn r2_fences() {
    assert!(!loses_a_wakeup(true, true, true));
    assert!(
        loses_a_wakeup(false, true, true),
        "worker fence is load-bearing"
    );
    assert!(
        loses_a_wakeup(true, false, true),
        "producer fence is load-bearing"
    );
    assert!(
        loses_a_wakeup(true, true, false),
        "the lock around notify is load-bearing"
    );
}

// R3: producers fill blocks for several destinations from a small pool.

fn finishes(pool_size: usize, producers: usize, destinations: usize, publish: bool) -> bool {
    const ITEMS: usize = 40;
    const CAPACITY: usize = 4;
    let mut available = pool_size;
    let mut ready: VecDeque<usize> = VecDeque::new();
    let mut held = vec![vec![0usize; destinations]; producers];
    let mut sent = vec![0usize; producers];
    let mut consumed = 0;
    for _ in 0..100_000 {
        let mut moved = false;
        for p in 0..producers {
            if sent[p] == ITEMS {
                for block in held[p].iter_mut().filter(|b| **b > 0) {
                    ready.push_back(std::mem::take(block));
                    moved = true;
                }
                continue;
            }
            let destination = sent[p] % destinations;
            if held[p][destination] == 0 {
                if available == 0 {
                    if publish {
                        for block in held[p].iter_mut().filter(|b| **b > 0) {
                            ready.push_back(std::mem::take(block));
                            moved = true;
                        }
                    }
                    continue;
                }
                available -= 1;
            }
            held[p][destination] += 1;
            sent[p] += 1;
            moved = true;
            if held[p][destination] == CAPACITY {
                ready.push_back(std::mem::take(&mut held[p][destination]));
            }
        }
        if let Some(items) = ready.pop_front() {
            consumed += items;
            available += 1;
            moved = true;
        }
        if !moved {
            break;
        }
    }
    consumed == producers * ITEMS
}

fn r3_publish_before_wait() {
    assert!(
        !finishes(4, 2, 4, false),
        "all four blocks are held half-full"
    );
    assert!(finishes(4, 2, 4, true));
    assert!(
        finishes(1, 3, 5, true),
        "one block is enough when it is published"
    );
    assert!(
        finishes(8, 2, 4, false),
        "a pool of producers x destinations never waits"
    );
}

// R4: all replay forms agree, and a baked token ignores later table edits.

type Handler = fn(u64, u64) -> u64;
const HANDLERS: [Handler; 3] = [
    u64::wrapping_add,
    |s, p| s.rotate_left(5) ^ p,
    |s, p| s.wrapping_mul(p | 1),
];

struct Token {
    handler: Handler,
    opcode: u8,
    payload: u64,
}

fn r4_replay_forms_agree() {
    let record = |opcode: u8, payload| Token {
        handler: HANDLERS[usize::from(opcode)],
        opcode,
        payload,
    };
    let tokens: Vec<Token> = (0..500u64)
        .map(|i| record((i * i % 7 % 3) as u8, i * 0x9E37))
        .collect();
    let table = tokens
        .iter()
        .fold(1, |s, t| HANDLERS[usize::from(t.opcode)](s, t.payload));
    let baked = tokens.iter().fold(1, |s, t| (t.handler)(s, t.payload));
    let matched = tokens.iter().fold(1u64, |s, t| match t.opcode {
        0 => s.wrapping_add(t.payload),
        1 => s.rotate_left(5) ^ t.payload,
        _ => s.wrapping_mul(t.payload | 1),
    });
    assert_eq!((baked, matched), (table, table));
    // Tamper: a handler that disagrees with the opcode changes the result.
    let mut tampered = tokens;
    tampered[3].handler = HANDLERS[usize::from((tampered[3].opcode + 1) % 3)];
    assert_ne!(
        tampered.iter().fold(1, |s, t| (t.handler)(s, t.payload)),
        table
    );
}

/// The face on `nan-preflight-preserves-propagation-parity`: which NEON max a
/// clamp uses decides whether NaN survives it.
#[cfg(target_arch = "aarch64")]
fn face_neon_clamp_nan() {
    use std::arch::aarch64::{vdupq_n_f32, vgetq_lane_f32, vmaxnmq_f32, vmaxq_f32};
    unsafe {
        let (nan, low) = (vdupq_n_f32(f32::NAN), vdupq_n_f32(-1.0));
        assert!(vgetq_lane_f32::<0>(vmaxq_f32(nan, low)).is_nan());
        assert_eq!(vgetq_lane_f32::<0>(vmaxnmq_f32(nan, low)), -1.0);
    }
}

/// On x86 the operand ORDER decides: the second operand is returned.
#[cfg(target_arch = "x86_64")]
fn face_neon_clamp_nan() {
    use std::arch::x86_64::{_mm_cvtss_f32, _mm_max_ps, _mm_set1_ps};
    unsafe {
        let (nan, low) = (_mm_set1_ps(f32::NAN), _mm_set1_ps(-1.0));
        assert_eq!(_mm_cvtss_f32(_mm_max_ps(nan, low)), -1.0);
        assert!(_mm_cvtss_f32(_mm_max_ps(low, nan)).is_nan());
    }
}

fn main() {
    r1_magazine();
    r2_fences();
    r3_publish_before_wait();
    r4_replay_forms_agree();
    face_neon_clamp_nan();
    println!("b616 perf: 5/5");
}
