//! Entries slice — Batch 616 (Plan 605 / Research 610), google/vrooom @
//! `db9548db076f708a0cb09bc349f0b3b90cd22b89` (Apache-2.0). Mechanisms were
//! read at the pin; the code below is original. Fixtures:
//! `corpus/fixtures/b616_perf_fixtures.rs`. The sec half is sec `entries_22`.

use crate::domains::rust_perf::PerfRule;
#[cfg(feature = "rust_perf_bench")]
use crate::domains::rust_perf::bench::BenchSpec;

#[must_use]
pub fn entries() -> Vec<PerfRule> {
    vec![
        r1_magazine_index_pool(),
        r2_sleeper_flag_fence(),
        r3_publish_held_work_before_pool_wait(),
        r4_baked_handler_replay(),
    ]
}

fn r1_magazine_index_pool() -> PerfRule {
    PerfRule {
        rule_id: "magazine-index-pool-batches-central-transfers".to_string(),
        name: "every worker allocates and frees slot indices through one shared lock-free list → give each worker a private magazine and move whole batches to and from the shared tier".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r"// Every alloc and every free is a contended operation on one ring.
fn alloc(pool: &Pool) -> Option<u32> {
    pool.shared.try_pop()
}
fn free(pool: &Pool, slot: u32) {
    let _ = pool.shared.try_push(slot); // a full ring leaks the slot forever
}
"
        .to_string(),
        fixed_code: r"const BATCH: usize = 64;

fn alloc(local: &mut Magazine, pool: &Pool) -> Option<u32> {
    // Freshly freed slots first: they are the ones still in L1.
    if let Some(slot) = local.free.pop() {
        return Some(slot);
    }
    if local.ready.is_empty() {
        local.ready = pool.batches.try_pop()?;
    }
    local.ready.pop()
}

fn free(local: &mut Magazine, pool: &Pool, slot: u32) {
    if local.free.len() == BATCH {
        // Returning a resource may wait but must never drop it.
        pool.batches.push_until_accepted(std::mem::take(&mut local.free));
    }
    local.free.push(slot);
}
"
        .to_string(),
        context_notes: Some(R1_NOTES.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

const R1_NOTES: &str = "\
Suggestion-only, NotBenchable-by-domain: the win depends on contention the validator does not host. The fixture counts shared operations instead: 6,400 allocations cost 6,400 on the plain pool and 100 with magazines. \
SOURCE: `crates/vrooom-sched/src/lib.rs` `MagazineIndexPool`, 64-entry alloc and free magazines per worker, a batch ring, and an overflow ring for partial magazines. \
THREE DETAILS THAT DECIDE WHETHER IT WORKS: \
(1) Returns must conserve. A job queue may drop on full, but a dropped slot index is gone for the life of the pool. The source spins, then yields, until the ring accepts it. \
(2) Idle workers must flush, or they strand up to two magazines each. Flush only when the shared tier is short: flushing on every idle spin breaks full batches into single indices and brings back the contention. \
(3) On flush, combine the partial alloc and free magazines into one full batch before touching the overflow ring. \
SIZE THE POOL for stranding: workers × 2 × batch slots can be out of circulation at once. If that is a large share of the pool, use smaller batches. \
ANTI-REGIMES: few threads or rare allocation, where one shared list is simpler and as fast; slots that must be handed out in order. \
COMPOSE, NEVER MERGE: `bounded-channel-backpressure` (entries_02) owns dropping JOBS when full, which is the opposite rule for a different thing. `align-64-false-sharing` owns padding the per-worker slots. `publish-held-work-before-waiting-on-an-exhausted-pool` (this slice) owns what a worker does when both tiers are empty. \
Batch 616 / Plan 605 / Research 610 (google/vrooom @ db9548db, Apache-2.0).";

fn r2_sleeper_flag_fence() -> PerfRule {
    PerfRule {
        rule_id: "sleeper-count-notify-skip-needs-fence-on-both-sides".to_string(),
        name: "a producer skips the condvar when no worker is marked asleep → put a SeqCst fence between the store and the load on BOTH sides, and re-check the queue after announcing sleep, or a wakeup is lost".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r"// The queue check can be satisfied before the announcement is visible,
// so the worker sees no job and the producer sees no sleeper.
fn sleep(s: &Shared) {
    let guard = s.lock.lock().unwrap();
    s.sleepers.fetch_add(1, Ordering::Relaxed);
    if s.queue.is_empty_relaxed() {
        drop(s.wake.wait(guard));
    }
    s.sleepers.fetch_sub(1, Ordering::Relaxed);
}
fn submit(s: &Shared, job: Job) {
    s.queue.push(job);
    if s.sleepers.load(Ordering::Relaxed) > 0 {
        s.wake.notify_one();
    }
}
"
        .to_string(),
        fixed_code: r"fn sleep(s: &Shared) {
    let guard = s.lock.lock().unwrap();
    s.sleepers.fetch_add(1, Ordering::SeqCst);
    fence(Ordering::SeqCst); // announce, THEN look
    if s.queue.is_empty_relaxed() {
        drop(s.wake.wait(guard));
    }
    s.sleepers.fetch_sub(1, Ordering::SeqCst);
}
fn submit(s: &Shared, job: Job) {
    s.queue.push(job);
    fence(Ordering::SeqCst); // publish, THEN look
    if s.sleepers.load(Ordering::SeqCst) > 0 {
        // Taking the lock keeps the notify out of the gap between the
        // worker's check and its wait.
        let _guard = s.lock.lock().unwrap();
        s.wake.notify_all();
    }
}
"
        .to_string(),
        context_notes: Some(R2_NOTES.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

const R2_NOTES: &str = "\
Suggestion-only, NotBenchable-by-domain: the fix is correctness, and the thing being kept is the cheap path where nobody sleeps and the producer never touches the mutex. \
THE RACE: the worker stores `sleepers` then loads the queue; the producer stores the queue then loads `sleepers`. Release and Acquire do not order a store before a later load of a different location, so both sides can read the old value. The job sits in the queue and the worker sleeps. x86 hides part of this because its locked read-modify-write is a full barrier; ARM64 does not. \
THREE PARTS, ALL NEEDED: the fence in the worker, the fence in the producer, and the notify made while holding the lock the worker waits with. The fixture explores every interleaving of a store-buffer model: all three together lose no wakeup, and removing any one of them does. \
SOURCE: `crates/vrooom-sched/src/lib.rs:1395` (`wake_all`) and `:1605` (worker sleep), google/vrooom @ db9548db. \
SAME SHAPE ELSEWHERE: `cp_draw.rs:1231` in the source retires a batch by clearing its generation and then waiting for the helper count to reach zero, while a helper raises the count and then checks the generation. If you use that form, lower the count from a Drop guard, or a panicking helper leaves the owner waiting forever. \
SIMPLER FIRST: if submit is not hot, always take the lock and notify. Then none of this is needed. \
COMPOSE, NEVER MERGE: `notify-enable-before-poll-race` (entries_121) owns tokio `Notify` registration order. `spin-lock-one-message-per-exchange` (entries_22) owns spinning against parking on an exchange lock. `channel-send-batching-unpark` (entries_02) owns how often to wake. \
Batch 616 / Plan 605 / Research 610 (google/vrooom @ db9548db, Apache-2.0).";

fn r3_publish_held_work_before_pool_wait() -> PerfRule {
    PerfRule {
        rule_id: "publish-held-work-before-waiting-on-an-exhausted-pool".to_string(),
        name: "producers batch output into blocks from a fixed pool and wait when it runs dry → hand over every block you hold, partial ones included, before waiting, or producers holding all the blocks deadlock".to_string(),
        category: "concurrency".to_string(),
        buggy_code: r"// Every block can end up half-filled in some producer's hands. Consumers
// then have nothing to drain, so no block ever comes back.
fn next_block(pool: &Pool, _held: &mut Vec<Block>) -> Block {
    loop {
        if let Some(block) = pool.try_alloc() {
            return block;
        }
        std::thread::yield_now();
    }
}
"
        .to_string(),
        fixed_code: r"fn next_block(pool: &Pool, held: &mut Vec<Block>, ready: &Queue) -> Block {
    if let Some(block) = pool.try_alloc() {
        return block;
    }
    // Give up everything held, then help drain until a block is free.
    for block in held.drain(..) {
        ready.push(block);
    }
    loop {
        if let Some(block) = pool.try_alloc() {
            return block;
        }
        if !ready.run_one() {
            std::thread::yield_now();
        }
    }
}
"
        .to_string(),
        context_notes: Some(R3_NOTES.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
    }
}

const R3_NOTES: &str = "\
Suggestion-only, NotBenchable-by-domain: this is a liveness rule. \
THE DEADLOCK is hold-and-wait: each producer keeps partial blocks to improve batching and waits for one more. Once the sum of held blocks reaches the pool size, nobody can move. It appears only under load, when the number of open batches (producers × destinations) can exceed the pool. \
SOURCE: `crates/vrooom-icd/src/graphics/geom_shard.rs:253`, verbatim: 'Publish all privately held full + open partial blocks in this bucket so no worker can ever deadlock by hoarding unpublished blocks'. The worker also returns its cached free blocks and helps consume while it waits. \
ORDER MATTERS: count the published blocks as in-flight work before enqueueing them, or a consumer can finish them and report the batch complete while the producer is still going. \
CALLER CONTRACT: after a refill the held set is empty, so any index into it is stale. Look the destination up again. \
ALTERNATIVE: size the pool above producers × destinations and the wait cannot happen. Prefer that when the bound is small. \
COMPOSE, NEVER MERGE: `actor-bounded-channel-cycle-deadlock` owns cycles between bounded channels. `staged-batch-send-capacity-adapts-to-socket-split` (entries_198) flushes a partial batch when input goes idle, which is a latency rule. `magazine-index-pool-batches-central-transfers` (this slice) makes the wait more likely, because idle magazines also hold blocks. \
Batch 616 / Plan 605 / Research 610 (google/vrooom @ db9548db, Apache-2.0).";

fn r4_baked_handler_replay() -> PerfRule {
    PerfRule {
        rule_id: "direct-threaded-replay-baked-handler-for-unpredictable-streams".to_string(),
        name: "a recorded command stream looks its handler up by opcode on every replay → if the stream is long and its opcode order is unpredictable, store the handler pointer in each token when recording; if the order has a pattern, keep an inlined `match`".to_string(),
        category: "dispatch".to_string(),
        buggy_code: r"// The opcode is loaded, then the table, then the call: two dependent
// loads in front of every indirect branch.
fn replay(tokens: &[Token], mut state: u64) -> u64 {
    for token in tokens {
        state = HANDLERS[usize::from(token.opcode)](state, &token.payload);
    }
    state
}
"
        .to_string(),
        fixed_code: r"// `handler` was resolved when the token was recorded, and shares a cache
// line with the payload the handler reads anyway.
fn replay(tokens: &[Token], mut state: u64) -> u64 {
    for token in tokens {
        state = (token.handler)(state, &token.payload);
    }
    state
}
"
        .to_string(),
        context_notes: Some(R4_NOTES.to_string()),
        #[cfg(feature = "rust_perf_bench")]
        bench_spec: Some(r4_bench_spec()),
    }
}

const R4_NOTES: &str = "\
TWO REGIMES, measured on both arches (`.benchmarks/191`; tiny handlers, 32-byte tokens, against an inlined match, a match that calls, a handler table and a two-entry hoist). \
RANDOM opcode order, 100K tokens or more: the baked pointer beats every alternative, 1.20x to 1.25x on Apple M5 Ultra and 1.12x to 1.26x on i7-13700K. \
PATTERNED order (runs of one opcode, or a period of 16): it LOSES to the inlined match, taking up to 2.1x as long on the M5 and 2.5x on the i7. The one exception is a near tie on the i7 at 1M tokens in runs of 64. The branch predictor learns the pattern, so the lookup is free and only the call remains. Short streams replayed many times (1K tokens) are learned too, even in random order, and the result there is unstable. \
SO MEASURE YOUR STREAM FIRST. Real command buffers often repeat (bind, bind, draw), which is the losing regime. Large handlers shrink both effects; that was not measured. \
VALIDATOR PAIR: ParetoDominant on the M5, 1.46x / 1.61x / 1.59x at 100K / 300K / 1M tokens, zero allocations. It prices the baked pointer against the table on a random stream only, so it cannot see the patterned loss. Its table arm ran slower than the cell's for a reason not investigated; quote the cell's figures above. \
SAFETY: a stored function pointer is only valid in the process that recorded it. Never serialize the token, and never accept one from outside. \
COMPOSE, NEVER MERGE: `dispatch-handler-pair-hoist` (entries_05) moves two table entries into registers, and only fits two or so handlers. `mir-destprop-branch-site-merge` (entries_05) splits call sites whose targets are known at compile time. This rule moves the lookup to record time and works for any number of handlers. \
SOURCE: `crates/vrooom-cmd/src/lib.rs:24`, google/vrooom @ db9548db (Apache-2.0), which bakes the pointer for all streams and publishes no measurement. Batch 616 / Plan 605 / Research 610.";

/// Random streams only, and only lengths the predictor cannot memorise. The
/// patterned regime, where this shape loses, lives in `.benchmarks/191`.
#[cfg(feature = "rust_perf_bench")]
fn r4_bench_spec() -> BenchSpec {
    BenchSpec {
        sizes: vec![100_000, 300_000, 1_000_000],
        harness: r"
pub type Handler = fn(u64, &[u64; 2]) -> u64;

macro_rules! handlers {
    ($($name:ident |$s:ident, $p:ident| $body:expr;)*) => {
        $(#[inline(never)] fn $name($s: u64, $p: &[u64; 2]) -> u64 { $body })*
        pub static HANDLERS: [Handler; 8] = [$($name),*];
    };
}
handlers! {
    op0 |s, p| s.wrapping_add(p[0]);
    op1 |s, p| s.wrapping_mul(p[1] | 1);
    op2 |s, p| s ^ p[0].rotate_left(7);
    op3 |s, p| s.rotate_left(13) ^ p[1];
    op4 |s, p| s.wrapping_sub(p[0] ^ p[1]);
    op5 |s, p| (s ^ p[0]).wrapping_mul(31);
    op6 |s, p| s.wrapping_add(p[0]).rotate_right(9);
    op7 |s, p| s ^ (s >> 7) ^ p[1];
}

#[repr(C, align(32))]
pub struct Token { handler: Handler, opcode: u16, payload: [u64; 2] }

#[inline(never)]
pub fn replay_table(tokens: &[Token]) -> u64 {
    let mut state = 1;
    for t in tokens { state = HANDLERS[usize::from(t.opcode & 7)](state, &t.payload); }
    state
}

#[inline(never)]
pub fn replay_baked(tokens: &[Token]) -> u64 {
    let mut state = 1;
    for t in tokens { state = (t.handler)(state, &t.payload); }
    state
}

pub fn make_input(n: usize) -> Vec<Token> {
    let mut seed = 0x243F_6A88_85A3_08D3u64;
    let mut next = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        seed >> 33
    };
    (0..n).map(|_| {
        let opcode = (next() % 8) as u16;
        Token { handler: HANDLERS[usize::from(opcode)], opcode, payload: [next(), next()] }
    }).collect()
}

pub fn run_buggy(input: &Vec<Token>) { std::hint::black_box(replay_table(input)); }
pub fn run_fixed(input: &Vec<Token>) { std::hint::black_box(replay_baked(input)); }
"
        .to_string(),
    }
}
