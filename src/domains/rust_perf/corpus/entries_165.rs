//! Batch 517 — the mlx-serve v26.12.3 staged residue `rust_perf` half
//! (`entries_165`; the plan-491 T5a routing consumed: R13/R14/R17/R23 here,
//! R6 to the ane corpus, R15 salvaged as the ordering face on `entries_163`
//! `oom-beside-others-reruns-alone-once`, R18 already dropped-to-note at
//! B515) (Plan 493 / Research 515 landing addendum).
//!
//! Source: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb
//! (tag v26.12.3, MIT; the same pin Batch 515 T0-verified; THIS batch's
//! fresh T0 re-clone HEAD == pin EXACT, per-row re-verification 6/6
//! VERIFIED / 0 DRIFTED / 0 GONE).
//!
//! FOUR rules, all decision-content/suggestion-only Not-benchable
//! (`bench_spec` unset — liveness, platform-locked and fidelity wins, no
//! latency axis the validator hosts; the dial9/Batch-136 annotation class):
//! - R13 `host-waits-reads-before-gpu-encode` (concurrency, B — the
//!   ordering/liveness law) — the host synchronizes every stream with a
//!   pending read BEFORE the first GPU encode of the eval pass; a command
//!   buffer that waits on a file read can outlast the GPU watchdog and the
//!   process loses the GPU permanently.
//! - R14 `single-flight-decode-spin-holds-memory-clock` (thermal, B —
//!   platform-locked macOS M5-Ultra) — one ≥20 ms single-request step with
//!   all cores asleep lets macOS downclock MEMORY: ONE performance core
//!   spins for exactly that request, off at ≥2 rows, step-hysteresis gated.
//! - R17 `number-coercion-preserves-source-digits` (io, B — the fidelity
//!   law) — tool-argument coercion parses numbers as SOURCE TEXT
//!   (`parse_numbers = false`): a re-serialized value keeps the model's
//!   exact spelling.
//! - R23 `peer-retry-boundary-identity-scoped-supersede` (concurrency, B−)
//!   — transfer-artifact identity is the FULL (session, seq, boundary)
//!   tuple; retry recovery reuses only the missing member; boundary-id
//!   mismatch refuses stale before admission.
//!
//! Fixture: `fixtures/b517_perf_fixtures.rs` (standalone debug AND -O).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

/// B517 (`entries_165`).
#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub fn b517_rules() -> Vec<PerfRule> {
    vec![
        // ── R13 — the ordering/liveness law (zero corpus owner at dedup:
        // greps gpu.watchdog / file.read.*gpu / reads.*encode /
        // synchronize.*stream hit NOTHING in rust_perf; the
        // watchdog-deadline rules own the DEADLINE axis, never the
        // READ-then-ENCODE ordering). KIN: COMPOSE-NEVER-MERGE
        // `kernel_opt::io-gpu-preemption-dispatch-budget` (B398
        // entries_gpu_161) both directions — that owns the SPLITTING axis
        // (a work budget splits the batch so no single command buffer
        // crosses the preemption ceiling), THIS owns the ORDERING axis
        // (pending reads synchronize before GPU work is encoded); a
        // serving loop composes both (split to the budget AND order the
        // reads first). ──
        PerfRule {
            rule_id: "host-waits-reads-before-gpu-encode".to_string(),
            name: "before a device queue encodes work consuming file-backed bytes, the host synchronizes every stream with a pending read — a GPU command buffer that waits on a file read can outlast the GPU watchdog on a slow disk, and the process loses the GPU permanently (the reads are ORDERED before the encode, never raced into it)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE RACE TRAP: the eval pass encodes GPU work in tape order and
// lets a CPU-side Load primitive's file read complete whenever the
// disk finishes — the GPU command buffer that consumes the loaded
// bytes blocks INSIDE the device queue, and on a slow disk the wait
// outlasts the GPU watchdog: the process loses the GPU for good.
fn eval_pass(tape: &[Op]) -> Result<(), Eval> {
    let mut gpu_open = false;
    for op in tape {
        match op {
            Op::Load(stream) => {
                // issued on a CPU stream; completes whenever the disk does.
                cpu_eval_load(stream)?; // never tracked
            }
            Op::Gpu(work) => {
                gpu_open = true;
                gpu_encode(work)?; // may consume a still-pending read
            }
            Op::Cpu(work) => cpu_eval(work)?,
        }
    }
    if gpu_open { Ok(()) } else { Ok(()) }
}

// THE WATCHDOG CLASS: gpu_encode(W) blocked on load(3 MB from a cold
// disk); the watchdog's ceiling passed; context lost — every later
// GPU call fails permanently.
"
            .to_string(),
            fixed_code: r"// FIXED: the eval pass COLLECTS the streams with pending reads as it
// walks the tape, and the FIRST GPU encode synchronizes every one of
// them first — the wait moves to the host, where a slow disk costs
// latency, never the device, where it costs the context.
fn eval_pass(tape: &[Op]) -> Result<(), Eval> {
    let mut gpu_open = false;
    let mut reading: Vec<StreamId> = Vec::new();
    for op in tape {
        match op {
            Op::Load(stream) => {
                cpu_eval_load(stream)?;
                reading.push(stream); // a stream with a pending read
            }
            Op::Gpu(work) => {
                // ORDER: reads land before GPU work encodes.
                for s in reading.drain(..) {
                    synchronize(s)?;
                }
                gpu_open = true;
                gpu_encode(work)?;
            }
            Op::Cpu(work) => cpu_eval(work)?,
        }
    }
    if gpu_open { Ok(()) } else { Ok(()) }
}
"
            .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-domain — the win metric is LIVENESS (the GPU context survives a slow disk; the failure class is a PERMANENT gpu_context_lost, not a slowdown), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; delta window 96311b26..00687aa; THIS batch's fresh T0 re-clone HEAD == pin EXACT). The law ships as a VENDOR PATCH the source carries: patches/mlx-gpu-waits-for-reads.patch:10-12, attributed verbatim: \"+  // A GPU command buffer that waits on a file read can outlast the GPU\n+  // watchdog on a slow disk, and the process loses the GPU: the host waits\n+  // for the reads issued so far before it encodes GPU work.\" — applied to upstream eval_impl (transforms.cpp): `std::set<Stream> reading;` collected beside the existing open_streams set (:16-18 of the patch); the ORDERING gate before every GPU stream encode: `if (!reading.empty() && stream.device == Device::gpu) { for (auto& s : reading) { synchronize(s); } reading.clear(); }` (:21-27); the Load detection rides the CPU eval arm: `if (typeid(arr.primitive()) == typeid(Load)) { reading.insert(stream); }` (:33-36) — a read is tracked exactly when its primitive is a Load on a CPU stream, so GPU-side and CPU-compute streams never join the set. THE LAW: (a) READS BEFORE ENCODES — the first GPU encode of the pass synchronizes every stream with a pending read; the wait moves to the HOST (where a slow disk costs latency) out of the DEVICE (where it costs the context). (b) THE SET IS DRAINED ON USE — `reading.clear()` after the synchronize: a stream whose read has landed never pays a second wait; the set re-accumulates only while more Loads issue. (c) TRACK THE PRIMITIVE, NOT THE STREAM KIND — the membership test is the Load type on the CPU path, so the set cannot grow unboundedly with unrelated CPU work. REGIME: any host that mixes file-backed loads into a device-ordered tape (weight loads, mmap-backed KV, checkpoint resume) where the device has a watchdog/timeout on queued work. ANTI-REGIMES: reads that complete synchronously (no pending window — nothing to order); device queues without a watchdog (the race costs latency only — still fine to order, never load-bearing); reads served by a different device than the consumer (no cross-queue wait). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: gpu.watchdog / file.read.*gpu / reads.*encode / synchronize.*stream — zero owners in rust_perf): `kernel_opt::io-gpu-preemption-dispatch-budget` (B398 entries_gpu_161) owns the SPLITTING axis — a work-unit budget splits the batch so no single command buffer crosses the interactivity-preemption ceiling; THIS owns the ORDERING axis — pending reads synchronize before GPU work encodes; COMPOSE-NEVER-MERGE (a serving loop wants both: split to the budget AND order the reads first; merging them loses one of the two gates); `entries_117` deadline-enforcer-runs-out-of-process + `watchdog-deadline-moves-on-command-progress` own the ENFORCEMENT-monitor and deadline-RESET axes — the watchdog here is the DEVICE's own ceiling the host cannot move, a different subject; the kernel_opt mapped-staging family (pinned-mapped staging gpu_146) owns the staging-BUFFER lifecycle, not the read-before-encode ordering — cited never merged. UPSTREAM: the law is the source's OWN vendor patch against upstream mlx transforms.cpp — upstream-state open by construction (the patch exists because upstream lacks it); PR-eligible upstream, decision content here. Fixture: fixtures/b517_perf_fixtures.rs f517_r13a (the trap: a GPU encode encoded while a Load stream is pending — the watchdog-loss class fires; the fixed pass synchronizes the pending set before the first encode and drains it — the second encode pays no re-wait; a CPU-only pass never synchronizes; the completed read is never re-waited). Plan 493 (the plan-491 T5a routing) / Research 515 landing addendum. Batch 517.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R14 — the platform-locked thermal law (zero corpus owner at
        // dedup: greps memory.*clock / efficiency.core / keep.awake /
        // qos.*class hit NOTHING in rust_perf beyond the declared kin;
        // entries_74 spin-keep-awake owns the GPU-ARTIFACT axis). ──
        PerfRule {
            rule_id: "single-flight-decode-spin-holds-memory-clock".to_string(),
            name: "on memory-unified Apple silicon, one ≥20 ms compute step with every core asleep lets macOS downclock MEMORY (not CPU) to about half speed — a single-request server asks ONE performance core to spin for exactly that request (QoS USER_INTERACTIVE), turns it OFF at ≥2 concurrent rows (they hold the memory fast on their own), and gates the arm with step-time hysteresis (on at ≥ ON, stays on until < ON/2) plus a per-silicon membership test; it changes WHEN the step runs (speed), never WHAT it computes".to_string(),
            category: "thermal".to_string(),
            buggy_code: r#"// NAIVE A — spin always: the spinner burns power at idle and at
// multi-request (the rows hold the memory fast themselves; the spin
// is pure waste, and on battery it is a regression).
// NAIVE B — spin an efficiency core: the E-core spin does NOT hold
// the memory clock (the SoC still reads the package as quiescent);
// the step stays at half speed with the burn added.
// NAIVE C — no hysteresis: the spinner toggles every tick around the
// threshold (a fast step right after turning it on drops it, the
// next long step re-raises — churn, and the memory clock sags in
// between).
fn spin_gate(rows: usize, step_ns: u64, chip: &str) -> bool {
    // A: no rows check; B: the thread spawns at default QoS (E-core
    // eligible); C: on/off flips at the raw threshold every tick.
    step_ns > 20_000_000 && chip.contains("Apple")
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the SINGLE-FLIGHT predicate — one row, a step long enough
// to let the cores sleep, on the measured silicon — plus the
// hysteresis band (ON at ≥ ON_STEP; while spinning, OFF only below
// ON_STEP/2) and the env override; the spinner thread asks for a
// PERFORMANCE core (QoS USER_INTERACTIVE) before it spins.
const ON_STEP_NS: u64 = 20 * 1_000_000;
const OFF_STEP_NS: u64 = ON_STEP_NS / 2;
const MAX_STEP_NS: u64 = 100 * 1_000_000; // a stalled tick caps here

fn wanted(rows: usize, step: u64, spinning: bool, chip: &str, setting: Option<&str>) -> bool {
    if rows != 1 { return false; } // multi-row holds memory fast itself
    match setting {
        Some("0") => return false,
        Some("1") => return true,
        _ => {}
    }
    if !chip.contains("M5 Ultra") { return false; } // per-silicon gated
    step >= if spinning { OFF_STEP_NS } else { ON_STEP_NS }
}

fn spinner_body() {
    // the core-class ask: an E-core spin does not keep memory fast.
    qos_class_self(USER_INTERACTIVE);
    loop { /* spin while wanted, park on an event otherwise */ }
}
"#
            .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-PLATFORM — the win metric is a macOS memory-clock effect on unified-memory Apple silicon (the source's measured row: 22 → 51 tok/s decode, package RAM power 11 → 32 W on M5 Ultra; PROVENANCE never a bar — the validator cannot host the silicon or the clock governor); platform-locked per the plan-491 T5a routing. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; THIS batch's fresh T0 re-clone HEAD == pin EXACT). Module doc src/engines/mlx/runtime/keep_awake.zig:1-3 attributed verbatim: \"Keeps one CPU core busy while a single request decodes with long steps on an M5 Ultra. When all cores sleep during the GPU work, macOS lowers the memory speed and a long step runs at about half speed. A short step never lets the cores sleep, and two or more decoding requests keep the memory fast on their own.\" The threshold :10-11: `pub const ON_STEP_NS: u64 = 20 * std.time.ns_per_ms;` — \"A single-request step at least this long, timed with the core idle, turns the spinner on.\" + `OFF_STEP_NS = ON_STEP_NS / 2` (the hysteresis band) + `MAX_STEP_NS = 100 ms` (\"One stalled tick (a prefill, a first-use compile) counts as no longer than this\" — the EWMA step estimate is capped so a stalled tick cannot pin the spinner on). The core-class ask :65 attributed verbatim: \"A spinning efficiency core does not keep the memory fast, so ask for a performance core.\" — `pthread_set_qos_class_self_np(.USER_INTERACTIVE, 0)` in the spin loop body; the thread parks on a wake event with a 1000 ms timeout when unwanted (`wake.waitTimeout` — the spin is BOUNDED by the predicate, never a bare loop). The gate `wanted(rows, step, spinning, chip, setting)` :24-34: `rows != 1` refuses (single-flight — the two-or-more-rows arm of the module doc); env `MLX_SERVE_KEEP_AWAKE` \"0\"/\"1\" override, default \"auto\"; `chip` must contain \"M5 Ultra\" (the per-silicon membership — the ONE chip measured; the module doc names the class but the code pins the member); `step >= if (spinning) OFF_STEP_NS else ON_STEP_NS` (the hysteresis). The tick loop EWMAs the step time (`step_ns = (step_ns*3 + dt)/4`) and re-derives `wanted` per decode tick; a 0-row tick parks (resets the estimate, clears the spinner). THE LAW: (a) SINGLE-FLIGHT ONLY — the spin exists for the ONE row whose idle gaps the concurrency of other rows would fill; at ≥2 rows the package is self-sustaining and the spin is pure waste. (b) THE CORE CLASS IS THE MECHANISM — an efficiency-core spin does not hold the memory clock; the ask is QoS USER_INTERACTIVE on the spinning thread, and the measured chip is pinned by membership. (c) HYSTERESIS, NOT A THRESHOLD — the ON bar is 20 ms but the OFF bar is ON/2, so a step fluctuating inside the band never churns the spinner (and the memory clock never sags between toggles). (d) NUMERICS-NEUTRAL — the law changes WHEN the step runs (the memory clock during it), never WHAT it computes (the source's `.same` posture). REGIME: latency-bound single-request serving (a decode/step workload) on memory-unified Apple silicon with idle-core windows ≥ the platform's sleep threshold. ANTI-REGIMES: short steps (the source measured 8–10 ms steps FLAT — never armed; the cores never sleep, so there is nothing to hold); ≥2 concurrent requests (self-sustaining); non-Apple-silicon or non-unified memory (no memory-clock governor of this shape); battery/thermal-constrained postures (the spin is a power spend — disclose it, the source ships the env demote). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: memory.clock / efficiency.core / keep.awake / qos.*class / spin.*clock): `spin-keep-awake-checked-capability-degrade-loud` (B354 entries_74, rust_perf thermal) owns the GPU-SPIN-ARTIFACT axis — a clock-holding spin built as a SEPARATE artifact whose memory scope the platform headers lack, CHECKED at boot that it observes the CPU's end signal, loud-degraded without it; THIS owns the HOST CPU-side axis — WHICH core class spins (P-core ask vs E-core default), the single-flight scope (rows==1), the memory-clock mechanism, and the step-time hysteresis; compose both ways (a keep-awake lane composes: entries_74's checked-artifact discipline + THIS's core-class/scope/mechanism); `gpu-bench-input-values-power-throttling` (entries_106) owns the power-axis MEASUREMENT discipline (input bit-flip density → clocks) — adjacent, cited; `power-source-build-budget-machine-shared` (entries_149) owns the POWER-SOURCE budget split (battery halves the cores) — the policy-side sibling, compose; the splash B354 ane-weight-palette DRAM-stream face owns the weight-stream power axis, different surface. GREPS: zero owners beyond the declared kin. UPSTREAM: n/a — v26.12.3 tagged release. Fixture: fixtures/b517_perf_fixtures.rs f517_r14a (the decision table: 1 row + 45 ms + M5 Ultra → ON; the second row → OFF; the hysteresis band — spinning + 10 ms stays ON, fresh + 15 ms stays OFF; M5 Max → OFF; env 0/1 override both directions; the trap arms: the always-spin form burns at idle/multi-row, the E-core form fails the memory-clock model, the no-hysteresis form churns in the band). Plan 493 (the plan-491 T5a routing — the platform-locked row) / Research 515 landing addendum. Batch 517. FACE (Batch 598, Plan 592 / Research 598, count-neutral — the iOS E-CORE DEMOTION axis, Anemll/anemll-forge @ `3a819580db328afd434e47f4c13a9ceea9d0c07e` MIT, branch `qwen4-35B`, quotes byte-verified at the pin THIS batch): the same spin-to-hold-scheduling-state genus on a different governor — docs/SHARED_EXPERTS_ANE_VS_GPU_STUDY.md the A/B table verbatim: 'GPU ShExp + `Q4H_SPIN_US=1500` (baseline) | 1,923 | `21.3 t/s` | `5.7 -> 17.7 ms` (cliff @ 27s) | ... Hits 3.1x GPU floor at ~28s' vs 'GPU ShExp + `Q4H_SPIN_US=0` | 1,404 | `16.0 t/s` | ... **Worse: CPU demotes to E-cores earlier**' (+ the control twin 'GPU ShExp + `Q4H_WAIT_EVENT=1` | 1,142 | `12.9 t/s` | ... Worse: E-core demotion from t=10s') — on iOS, XNU CLPC demotes a low-duty decode host thread to the EFFICIENCY cores when it sleeps between steps, and a bounded spin window (1500 us) holds the thread's scheduling state; zero the window and the demotion alone costs ~24% of 90s throughput (21.3 -> 16.0 t/s) BEFORE the GPU power cliff — a CPU-SCHEDULING governor axis beside this rule's macOS memory-clock axis. THE DELTA named: the owner holds MEMORY speed by keeping one core busy on unified silicon (the spin's WITNESS is the memory clock); the face holds THREAD PLACEMENT by keeping the decode thread's duty cycle above CLPC's demotion bar (the spin's WITNESS is the P-core residency) — same spin, different governor, different loss; the study's controls also confirm the throttled state is OS-state that survives process relaunch (their kill-and-relaunch A/B), the same hardware-not-app attribution discipline this rule's notes carry. Compose, never merge. Batch 598 / Plan 592 / Research 598, count-neutral.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R17 — the fidelity law (zero corpus owner at dedup: greps
        // source.digits / parse_numbers / argument.*coercion /
        // schema.*fidelity hit NOTHING; entries_164's chokepoint owns
        // SANITIZATION, entries_07's rawvalue-passthrough owns the
        // WRITE-side splice — THIS is the READ-side number-lexeme law). ──
        PerfRule {
            rule_id: "number-coercion-preserves-source-digits".to_string(),
            name: "tool-argument coercion parses numbers as SOURCE TEXT (a parse_numbers=false posture): a value re-serialized to the tool keeps the model's exact spelling — `0.30` must come back `0.30`, never normalized to `0.3` — because the spelling is the caller's load-bearing context; fidelity, not normalization".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// THE NORMALIZING TRAP: the coercion layer parses the argument JSON
// with DEFAULT number handling (every number becomes f64) and
// re-serializes what the tool receives. Two silent degradations:
// (1) the spelling normalizes — "0.30" comes back "0.3" (the model's
//     two-decimal money hint is gone);
// (2) big integers drift — an id past 2^53 round-trips through f64
//     and lands one ulp off (the tool receives a DIFFERENT id).
fn coerce_args(raw: &str) -> String {
    let v: JsonValue = parse(raw).expect("json"); // numbers -> f64
    serialize(&v) // "0.30" -> 0.3 ; 9007199254740993 -> ...992
}
"#
            .to_string(),
            fixed_code: r#"// FIXED: the coercion parses with numbers kept as SOURCE TEXT — the
// lexer hands back the original lexeme (a RawNumber/String variant),
// so a value re-serialized to the tool is BYTE-IDENTICAL to what the
// model wrote; the typed consumer parses to f64/i64 only where it
// does arithmetic, never on the pass-through path.
fn coerce_args(raw: &str) -> String {
    let v: JsonValue = parse_with(raw, ParseNumbers::KeepSource)?;
    // "0.30" survives as the lexeme "0.30"; the integer is the
    // original digits, never an f64 round-trip.
    serialize(&v)
}
"#
            .to_string(),
            context_notes: Some("GRADE: B decision content, suggestion-only NotBenchable-by-MODEL — the win metric is FIDELITY (the tool receives the model's exact spelling; the validator prices code deltas, not wire fidelity), bench_spec None. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; THIS batch's fresh T0 re-clone HEAD == pin EXACT). src/host/chat/tools/schema.zig:337 attributed verbatim: \"// Numbers stay as their source text: a string param spelled `0.30` must not come back as `0.3`.\" + :338 `var parsed = std.json.parseFromSlice(std.json.Value, allocator, call.arguments, .{ .parse_numbers = false }) catch continue;` — the tool-call argument coercion parses with `parse_numbers = false`, so every number survives as its source lexeme through the rewrite-and-serialize round-trip; the parsed container sub-documents the rewrite BORROWS from outlive the stringify (:342-345 the docs list + the defer drain). THE LAW: (a) SOURCE TEXT IS THE IDENTITY — a number argument's spelling (`0.30` vs `0.3`, `1e2` vs `100`, trailing zeros, the exact integer digits) is the CALLER'S payload, not the coercion layer's to normalize; the pass-through re-serialization is byte-preserving. (b) THE f64 ROUND-TRIP IS THE ENEMY — default number parsing demotes every lexeme to f64: spellings normalize AND integers past 2^53 drift one ulp (an id class, not just cosmetics); keeping the lexeme removes both classes at once. (c) TYPED CONSUMERS PARSE WHERE THEY COMPUTE — a tool that does arithmetic parses the lexeme itself at the arithmetic site; the pass-through path never promotes. REGIME: any layer that re-serializes parsed caller payload toward a consumer (tool-argument coercion, proxy rewrite, config echo, envelope re-wrap). ANTI-REGIMES: consumers that genuinely need normalized numbers (parse at THAT consumer, never in the pass-through); payload the layer OWNS (its own computed values may spell freely); binary protocols with no spelling (the law is text-plane only). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: source.digits / parse_numbers / argument.*coercion / schema.fidelity — zero owners): `config-json-nonfinite-quote-chokepoint` (B515 entries_164) owns the SANITIZATION axis at the same parse seam (bare Infinity/NaN quoted so the config parses; a chokepoint with a zero-alloc fast path) — THIS owns the FIDELITY axis (number LEXEMES preserved through a round-trip); compose (one json-reading layer wants both gates: sanitize the non-finite tokens AND keep the finite lexemes); `entries_07` rawvalue-passthrough-defer-parse (the B492 write-side validate-back face) owns the WRITE-side splice — a record writer splices raw bytes through a schema adapter and validates the TYPED form pre-serialization; THIS is the READ-side number-lexeme twin (splice = keep the bytes; parse_numbers=false = keep the lexeme) — cite, the same law on the other plane; `entries_04` sorted-input-previous-row and the format families are unrelated surfaces (grepped, zero overlap). UPSTREAM: n/a — v26.12.3 tagged release. Fixture: fixtures/b517_perf_fixtures.rs f517_r17a (the trap: \"0.30\" → 0.3 and the 2^53+ id drifts through f64; the fixed coercion returns the exact lexemes byte-identically; the typed-consumer arm parses at the arithmetic site; the anti-regime: a consumer that needs f64 parses locally and still receives the source spelling on the wire). Plan 493 (the plan-491 T5a routing — the io/fidelity row) / Research 515 landing addendum. Batch 517.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── R23 — the identity-scoped supersede law (zero corpus owner at
        // dedup: greps retry.*identity / cancelled.*retry / late.*tail /
        // boundary.*identity hit NOTHING beyond the declared kin;
        // entries_130 store-supersedes owns the PROBE-RESOLUTION axis,
        // entries_93 owns commit WORTHINESS, entries_128 owns the FENCE
        // superset). ──
        PerfRule {
            rule_id: "peer-retry-boundary-identity-scoped-supersede".to_string(),
            name: "a transfer/cache artifact's identity is the FULL (session, seq, boundary) tuple — retry recovery reuses only the member that is actually MISSING, matched on the whole identity, so a cancelled request's late-arriving tail never replaces its retry's entry (a boundary_seq ≠ tip's seq refuses BEFORE admission, never after the swap)".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r"// THE LOOSE-KEY TRAP: recovery matches on the boundary alone (or on
// session alone) — the identity dimensions that make a tail THIS
// retry's tail are dropped, and a cancelled request's late tail
// (same session, STALE seq) sails through and REPLACES the retry's
// entry: silent wrong data, no error anywhere.
fn recover_tail(cache: &Cache, tip: &Tip, session: u64) -> Option<Hit> {
    for e in &cache.entries {
        // matches ANY entry at this boundary — including the
        // cancelled request's late tail with an older seq.
        if e.boundary == tip.id {
            if let Some(h) = ram_hit(e) { return Some(h); }
        }
    }
    None
}
"
            .to_string(),
            fixed_code: r"// FIXED: the FULL identity tuple — session AND the tip's seq AND
// the boundary — plus the MISSING-MEMBER scoping (the tail must
// extend the boundary by exactly the tip's token count, one past at
// most) and the zero-sentinel refusals; the stale tail refuses at
// the guard, never after a swap.
fn recover_tail(cache: &Cache, tip: &Tip, session: u64) -> Option<Hit> {
    if session == 0 || tip.seq == 0 { return None; } // sentinels refuse
    for e in &cache.entries {
        let m = e.module.as_ref()?;
        if m.session != session || m.boundary_seq != tip.seq {
            continue; // a cancelled request's late tail lands HERE
        }
        if m.tail_from < tip.tokens.len() || m.tail_from > tip.tokens.len() + 1 {
            continue; // not the missing member's shape
        }
        if let Some(h) = ram_hit(e) { return Some(h); }
    }
    None
}
"
            .to_string(),
            context_notes: Some("GRADE: B− decision content, suggestion-only NotBenchable-by-domain — the win metric is CORRECTNESS under retry/cancel interleaving (the retry's cache state survives a cancelled twin's late writes), no latency axis the validator hosts; the dial9/Batch-136 annotation class. SOURCE: ddalcu/mlx-serve @ 00687aaa2703aab2ca285a3a7a0182584ada8dbb (tag v26.12.3, MIT; THIS batch's fresh T0 re-clone HEAD == pin EXACT). src/engines/mlx/cache/prefix_cache.zig:1660-1663 docstring attributed verbatim: \"Identity rule: the entry was committed by this session's request right after this very boundary commit (its session, and its `boundary_seq` is the tip's seq, so a cancelled request's late tail never replaces its retry's), in the boundary's context (binding with its variant, tools, quant config, no media), its tokens extend the boundary and its prompt is the boundary or one past it.\" The guard chain in ramTailOfTip (:1668-1677): `if (session == 0 or tip.seq == 0) return null;` (the zero sentinels refuse — an unset identity admits nothing); `if (m.tail_from == 0 or m.session != session or m.boundary_seq != tip.seq) continue;` (the full-tuple match); `if (m.tail_from < n or m.tail_from > n + 1) continue;` (the MISSING-MEMBER scoping — the tail extends the boundary by exactly the tip's token count, one past at most). The same discipline scopes the supersede sweeper (dropSupersededTails, :2984 per the B515 T0) and carries a test at :15954. THE LAW: (a) IDENTITY IS THE WHOLE TUPLE — dropping any dimension (session, seq, boundary) admits a look-alike; the cancelled-twin class exists precisely because two requests share session AND boundary and differ only in seq. (b) RECOVER THE MISSING MEMBER ONLY — the recovered entry must have the shape the loss left (the tail extends the boundary by the tip's token count, one past at most); a full-prompt match is a different member. (c) REFUSE BEFORE ADMISSION — the mismatched tail is skipped at the guard, never admitted-then-swapped (a post-swap correction re-introduces the wrong-data window). (d) SENTINELS REFUSE — a zero session or seq is an UNSET identity, and an unset identity matches nothing. REGIME: retry/cancel interleaving over shared-prefix caches, KV-transfer artifacts, resume tokens — any store whose entries two interleaved requests can both produce at the same logical position. ANTI-REGIMES: single-writer stores (no interleaving twin — session alone suffices); artifacts whose content is content-addressed (the bytes ARE the identity — hash-equality supersedes tuple matching); stores where a stale tail is benign (append-only logs). ADJUDICATIONS both directions (dedup verified at THIS batch's HEAD, 3+ vocabularies: retry.identity / cancelled.retry / late.tail / boundary.identity / supersede.scope): `prefix-commit-priced-worthiness-typed-outcome` (B398 entries_93) owns the COMMIT-time WORTHINESS floor (whether a hot prefix entry is worth committing at all — the chat-template prologue class); THIS owns the RECOVERY-time IDENTITY match (which entry a retry may reuse) — compose (the commit prices worthiness, the recovery pins identity); the F10 quiet-supersede face on entries_93's owner (one write per quiet window, never when superseded to within one chunk) is the WRITE-rate axis — adjacent, cited; `store-supersedes-pending-probe-failed-load-marks-resolved-only` (entries_130) owns the PROBE-RESOLUTION axis (a supersede RESOLVES a pending probe; a failed load marks resolved-only) — the lifecycle-after-supersede law, distinct from the identity match that decides supersede at all; `store-fence-keys-on-write-candidate-superset` (entries_128) owns the FENCE-COMPLETENESS axis (a safety fence enumerates every writer in the window) — compose (the fence's candidate set for this store includes the cancelled twin's late tail because the identity guard names it); `generation-token-invalidates-stale-async-results` (entries_130) owns the DROP axis (a stale async result is dropped by its token) — THIS adds the recovery-side twin (what the retry may RECLAIM, scoped to the missing member); `never-release-inflight-write-handle` (entries_129) owns the WRITE-custody polarity — cited. UPSTREAM: n/a — v26.12.3 tagged release. Fixture: fixtures/b517_perf_fixtures.rs f517_r23a (the identity table: the retry's own tail (7,9,B) extends n → reused; the cancelled twin's late tail (7,8,B) → refused at the guard (seq mismatch); a foreign session (8,9,B) → refused; the zero sentinels refuse; the range arm: tail_from n+2 is a different member — skipped; the trap: the loose boundary-only key admits the stale tail and replaces the retry's entry — silent wrong data). Plan 493 (the plan-491 T5a routing — the concurrency row) / Research 515 landing addendum. Batch 517.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
