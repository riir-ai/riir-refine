//! Entries slice — Batch 605 (2026-12-24): the `tellus-rs/tellus`
//! transcription batch (Plan 600 / Research 605 — verdict YES B−→B corpus
//! mixed `rust_perf` + sec; gate session `ad10c138` r1 AGREE, five
//! conditions folded into the plan). THE `rust_perf` HALF: FIVE rules:
//!
//! - `vec-u8-byte-string-declaration-under-cbor` (io, the A− GOAT lead) —
//!   a large binary payload declared as a typed array under a
//!   self-describing schema costs a per-element encode+decode walk
//!   (element tags, varint lengths, per-element branches); declaring it
//!   as a BYTE STRING moves the field to one length-prefixed memcpy on
//!   both sides, and that wire-shape change is a VERSION bump, never a
//!   silent re-read.
//! - `encode-fallible-loop-reserves-not-collects` (allocation) — a
//!   fallible encode loop that `collect()`s into a `Result<Vec<_>, _>`
//!   cannot reserve: the vec grows one push at a time; collect the
//!   UNFALLIBLE parts into a pre-reserved buffer and push the fallible
//!   items in a loop (`Vec::with_capacity(events.len())` + push).
//! - `swap-queue-batched-receive-under-one-lock` (concurrency) — a
//!   consumer that drains a shared queue pays one lock acquisition PER
//!   ITEM; the batched receive swaps the whole queued set out under ONE
//!   lock (`mem::swap`) and processes it unlocked, the parked-buffer
//!   trim riding the same handoff.
//! - `versioned-manifest-schema-reject-unknown-upcast-on-read` (io) — a
//!   versioned store's manifest names its schema version; reads upcast
//!   KNOWN older versions in place (the store is never rewritten) and
//!   REJECT an unknown version loud — a forward-written file must
//!   refuse, never decode garbage.
//! - `seq-gap-replay-refuses-never-skips` (io) — event replay keyed by
//!   sequence numbers REFUSES a gap (`ReplayError::Gap`), never skips
//!   past one; a store that returns fewer events while more remain is
//!   a truncation the contract must name, and the pre-decode seq check
//!   refuses before any event is decoded.
//!
//! Source: `tellus-rs/tellus` pin
//! `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0, tip
//! 2026-12-23T17:39Z; read-only clone `.raw/tellus`, checkout verified
//! at the pin this batch — HEAD == pin EXACT). Every quote byte-verified
//! at the pin this session (the verification pass: 19 exact / 6 anchor
//! corrections adopted — R8→stash.rs:540-542, R11→codec.rs:509-513,
//! R15→frame.rs:419, R18→docs/persistence.md:181-182,
//! R20→spawn.rs:577/:1165-1168, R24→docs/cluster.md:676-678 — and the
//! R4 quote relocation to docs/actors.md:683; 0 missing). Fixtures:
//! `corpus/fixtures/b605_perf_fixtures.rs` — ORIGINAL models only,
//! standalone debug AND -O. Dedup greps re-run at authoring HEAD
//! `f001cafb`; results recorded in-rule.
use crate::domains::rust_perf::PerfRule;

/// Data table, not logic - grows with distillation batches.
#[allow(clippy::too_many_lines)]
pub(super) fn entries() -> Vec<PerfRule> {
    vec![
        // ── io: the byte-string declaration under a self-describing codec ──
        PerfRule {
            rule_id: "vec-u8-byte-string-declaration-under-cbor".to_string(),
            name: "a large binary payload declared as a typed array under a self-describing schema pays a per-element encode/decode walk; declaring it as a byte string moves the field to one length-prefixed copy on both sides — and that wire-shape change bumps the schema VERSION, never a silent re-read".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: the snapshot carries its kernel weights as a typed
// array of integers under the self-describing schema. Every
// element gets its own tag, its own length prefix, and its own
// decode branch — the encoder walks element by element, the
// decoder does the same, and a 4 MiB tensor costs tens of
// thousands of tag/branch steps per side. The wire shape is
// never revisited: new payloads keep the array form because the
// schema "already works".
#[derive(Debug, Clone, PartialEq)]
struct Snapshot {
    name: String,
    weights: Vec<u32>, // 1M elements -> 1M tagged elements on the wire
}

fn encode_snapshot(s: &Snapshot, out: &mut Vec<u8>) {
    // tag "name" + string
    out.extend_from_slice(b"\x63name");
    encode_text(&s.name, out);
    // tag "weights" + ARRAY header + one tagged uint per element
    out.extend_from_slice(b"\x67weights");
    encode_array_header(s.weights.len(), out);
    for &w in &s.weights {
        out.push(0x00); // uint tag — repeated per element
        encode_varint(w as u64, out);
    }
}

fn decode_snapshot(bytes: &[u8]) -> Result<Snapshot, String> {
    let mut i = 0;
    // ... per-field tag dispatch, then per-element:
    let mut weights = Vec::new();
    // array header
    let n = decode_array_header(bytes, &mut i)?;
    for _ in 0..n {
        match bytes[i] {
            0x00 => { i += 1; weights.push(decode_varint(bytes, &mut i)? as u32); }
            other => return Err(format!("unexpected element tag {other:#x}")),
        }
    }
    // ...
    Ok(Snapshot { name: String::new(), weights })
}
"#.to_string(),
            fixed_code: r#"// FIXED: the SAME payload is declared as a BYTE STRING — one
// tag, one length prefix, one memcpy-style bulk copy per side.
// The element walk disappears from both the encoder and the
// decoder; what remains is an O(1)-in-elements framing cost.
// Because this changes what the field IS on the wire (an array
// becomes a byte string), the schema VERSION bumps: old readers
// refuse the new tag shape loudly instead of silently misreading
// a byte string as a zero-length array.
#[derive(Debug, Clone, PartialEq)]
struct Snapshot {
    name: String,
    weights: Vec<u32>, // same in-memory type...
}

fn encode_snapshot(s: &Snapshot, out: &mut Vec<u8>) {
    out.extend_from_slice(b"\x63name");
    encode_text(&s.name, out);
    // tag "weights" + BYTE STRING header: ONE tag, ONE length,
    // then the payload bytes verbatim (little-endian u32s here).
    out.extend_from_slice(b"\x67weights");
    let payload_len = s.weights.len() * 4;
    encode_bytes_header(payload_len, out);
    out.reserve(payload_len);
    for &w in &s.weights {
        out.extend_from_slice(&w.to_le_bytes()); // bulk, no tags
    }
}

fn decode_snapshot(bytes: &[u8]) -> Result<Snapshot, String> {
    let mut i = 0;
    // ... per-field tag dispatch, then the byte-string arm:
    // byte-string header -> ONE length check, then a bulk read.
    let (start, len) = decode_bytes_header(bytes, &mut i)?;
    let end = start.checked_add(len).ok_or("byte-string length overflow")?;
    if end > bytes.len() {
        return Err("byte-string payload truncated".to_string());
    }
    let raw = &bytes[start..end];
    if raw.len() % 4 != 0 {
        return Err("byte-string payload not u32-aligned".to_string());
    }
    let mut weights = Vec::with_capacity(raw.len() / 4);
    for chunk in raw.chunks_exact(4) {
        weights.push(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    // ...
    Ok(Snapshot { name: String::new(), weights })
}
"#.to_string(),
            context_notes: Some(r#"Grade A−, BENCHABLE GOAT lead, suggestion-only NotBenchable-by-model EXCEPT the fixture cell (the standalone preflight IS the instrument of record — the crate validator's harness prices ns/iter + allocs on a modeled input; a wire-encode wall is expressible, so bench_spec stays None and the -O fixture cell carries the measured pair, the entries_17 precedent). SOURCE: tellus-rs/tellus pin f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7 (Apache-2.0; clone `.raw/tellus`, checkout verified HEAD == pin EXACT THIS batch) — docs/cluster.md:1079 verbatim: '2,204 us under CBOR to encode and decode one such message on x86_64' + :1080 verbatim: 'With the payload declared as a byte string, it took 2.5 and 5.3 us' (an ~880x/415x encode/decode wall cut on their measured message) + :1087 verbatim: 'it changes the field from an array to a byte string, which bumps `VERSION`'. THE LAW: under a SELF-DESCRIBING encoding (CBOR, JSON, MessagePack-with-arrays), a large homogeneous binary payload declared as a typed array pays the encoding's per-element protocol on BOTH sides — an element tag, a length prefix, and a decode dispatch per element — while the SAME bytes declared as a byte string pay one tag + one length + one bulk copy total. The in-memory type does not change (a Vec<u8>/Vec<u32> stays a Vec); the WIRE SHAPE does, and because a wire-shape change alters what every reader must accept, it is a SCHEMA VERSION bump: old readers refuse loudly (unknown-version rejection — compose versioned-manifest-schema-reject-unknown-upcast-on-read in this batch), never silently re-read bytes under the old meaning. THE MEASURED-EXCEPTION CLAUSE (gate condition 1): the rule's fixture arm (a) is a small in-tree std-only element-tagged encoder — NO serde/CBOR dep is introduced for the cell; a serde-based measured exception (postcard/serde_json arms) would need a measured-exception record BEFORE the dep lands, never a silent drop. PER-CODEC BARS (gate condition 2, PRE-REGISTERED BEFORE THE RUN, 2026-12-24): arm (a) the std-only element-tagged encoder vs the byte-string encoder — the byte-string arm must be ≥ 10x on both encode and decode walls for a ≥64 KiB payload (the source's own ~880x/415x on their message is their provenance, not our bar); arm (b) the postcard/serde_json pair = a NULL ROW (not measurable std-only) — a big arm-(a) win with a null arm (b) is the VALID NARROWER-RULE result, trigger 'only under element-tagged/self-describing codecs', never a failure. RUST SHAPE: the encoder writes one bytes-header + reserve + extend_from_slice per element chunk (to_le_bytes into the reserved buffer); the decoder reads one header, bounds-checks the length, and walks chunks_exact over the slice; alignment validated before the cast loop. REGIME: config/snapshot/manifest codecs carrying large homogeneous binary payloads (weights, images, audio frames, terrain tiles, baked buffers) under self-describing schemas. ANTI-REGIMES: codecs that are already binary-framed end to end (postcard's default — no per-element tags to delete); small element counts where the array form's debuggability wins; heterogeneous element payloads that genuinely need per-element types. COMPOSE-CITES (adjudicated in-rule, never merge): entries_52 `lcg-shared-prefix-byte-strings-order-and-search-alike` owns byte-string KEY-ORDER equality for index/search (a different axis: how keys COMPARE, not how one field FRAMES); entries_160 `config-json-nonfinite-quote-chokepoint` owns the JSON reader's sanitization chokepoint (the F3 face below is its writer-side sibling field-shape note); the decode-side guard composes `versioned-manifest-schema-reject-unknown-upcast-on-read` (THIS batch — the version bump the shape change demands is that rule's refusal arm). DEDUP (re-run at authoring HEAD f001cafb, 3+ vocabularies over src/): grep `byte.string|byte_string` over rule_id/name lines → the only owner is entries_52's fixture fn (key-order axis, above); `CBOR|cbor` over rule ids → ZERO owners; `bump.*VERSION` → prose hits only, no rule owns wire-shape-version-bump. UPSTREAM: PRESENT at the pin (their landed docs + codec) — decision content, never a PR. FIXTURE: corpus/fixtures/b605_perf_fixtures.rs f605_r1_byte_string_wire (the arm-(a) pair: element-tagged encode+decode wall vs byte-string encode+decode wall over a 256 KiB payload, the ≥10x pre-registered bar asserted at -O, the VERSION refusal arm — an old reader refuses the byte-string tag shape typed) + f605_r1_null_arm (arm (b): the postcard/serde_json row prints NULL — disclosed, never silently dropped). Batch 605 / Plan 600 / Research 605."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── allocation: the fallible collect that cannot reserve ──
        PerfRule {
            rule_id: "encode-fallible-loop-reserves-not-collects".to_string(),
            name: "a fallible encode loop that collect()s into a Result<Vec<_>, _> cannot reserve the output; collect the known-count items into a with_capacity buffer and push the fallible items in a loop".to_string(),
            category: "allocation".to_string(),
            buggy_code: r#"// NAIVE: encode N events, any of which may fail. The natural
// spelling collects — but collect() into a Result<Vec<_>, _>
// starts with an EMPTY vec and grows it one push at a time as
// each item encodes, because the collector cannot know the final
// length of a fallible fold. For 50k events that is ~17 reallo-
// cations plus memcpy of every prior element at each growth.
#[derive(Clone)]
struct Event {
    kind: u8,
    payload: Vec<u8>,
}

fn encode_events(events: &[Event]) -> Result<Vec<u8>, String> {
    events
        .iter()
        .map(|e| {
            if e.payload.len() > MAX_EVENT_BYTES {
                return Err(format!("event too large: {}", e.payload.len()));
            }
            let mut out = Vec::with_capacity(e.payload.len() + 4);
            out.push(e.kind);
            out.extend_from_slice(&(e.payload.len() as u32).to_le_bytes());
            out.extend_from_slice(&e.payload);
            Ok(out)
        })
        .collect() // Result<Vec<Vec<u8>, _> — and the INNER vecs are fine,
                   // but the collected vec itself grew push-by-push
}
"#.to_string(),
            fixed_code: r#"// FIXED: the outer buffer is reserved UP FRONT — the item count
// is known before the loop, so one with_capacity covers the
// whole encode; the fallible part stays a plain loop that pushes
// into the reserved buffer and returns early on the first error
// (the reservation is wasted work only on the error path, and
// the error path aborts the call anyway).
#[derive(Clone)]
struct Event {
    kind: u8,
    payload: Vec<u8>,
}

fn encode_events(events: &[Event]) -> Result<Vec<u8>, String> {
    // the COUNT is known: reserve for the frames, not per item
    let approx = events
        .iter()
        .map(|e| e.payload.len() + 4)
        .sum::<usize>();
    let mut out = Vec::with_capacity(approx);
    for e in events {
        if e.payload.len() > MAX_EVENT_BYTES {
            return Err(format!("event too large: {}", e.payload.len()));
        }
        out.push(e.kind);
        out.extend_from_slice(&(e.payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&e.payload);
    }
    Ok(out)
}
"#.to_string(),
            context_notes: Some(r#"Grade B+/A−, BENCHABLE-shaped on the alloc axis — MEASURED at the standalone fixture (the fixture cell IS the instrument of record — the crate validator's alloc harness cannot express a per-call encode loop's realloc count on a modeled input; bench_spec None; the fixture's -O cell carries the measured pair: growth-steps counted on the reserved arm, one reallocation on the collect arm). SOURCE: tellus-rs/tellus pin f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7 (Apache-2.0; clone `.raw/tellus` at the pin THIS batch) — tellus/src/persistence/spawn.rs:1196 verbatim: 'Not collect(): collecting into a Result cannot reserve events.len()!' with `Vec::with_capacity(events.len())` at :1197 and the push loop at :1198+ (the author's own landed decision, the comment IS the law). THE LAW: `collect()` into `Result<Vec<_>, E>` (or any fallible collector) starts from an EMPTY vec because a fallible fold's final length is unknown at collection start — every item then pays amortized growth (realloc + memcpy of the prefix). When the item count IS known before the loop (a slice encode, a batch flush, an event page), the correct shape is one `Vec::with_capacity(known_or_approx_len)` + a plain `for` loop that pushes and returns early on the first error: the happy path allocates ONCE, the error path discards the buffer (the call aborts anyway — the wasted reservation is on the path that stops). The approximation is allowed to overshoot (sum of per-item upper bounds); it must not UNDER-shoot repeatedly, or the growth returns through the back door. RUST SHAPE: `Vec::with_capacity(count)` + for-loop + early `return Err`; `Iterator::collect` reserved for infallible folds where the collector CAN size (ExactSizeIterator collect reserves — the carve-out: `collect` on an ExactSizeIterator into an infallible Vec already reserves; THIS rule is the fallible-collect sink that cannot). REGIME: encoders/serializers over known-count batches (event pages, WAL frame batches, network frame batches, export writers). ANTI-REGIMES: streams whose length is genuinely unknown (reserve a chunked budget instead); single-item encodes (nothing to amortize); error-heavy paths where most calls fail early (the reservation is then the waste — measure before flipping). COMPOSE-CITES (adjudicated in-rule): entries_06 `retain-vec-clear-pool` + `bounded-batch-buffer-pool` own the BUFFER-REUSE axis (keep the buffer across calls — different lever: THIS reserves within one call, that pools across calls; compose on a hot encoder, cite never merge); entries_01 `precompute-table`/`prefix-sum-2d` own the allocation-once-per-context genus (different sink); entries_58 `reserve-then-commit-capacity-accounting` owns the CAPACITY-ADMISSION accounting (the F2 face below folds the quota sibling); the `with_capacity` family (entries_03 count-over-window, entries_04 unaligned-word-load) cited as the sizing neighbors. DEDUP (re-run at authoring HEAD f001cafb, 3+ vocabularies over src/): grep `cannot reserve` → ZERO rule owners; `with_capacity.*push` over rule ids → sizing neighbors only (above); `Result.*collect|collect.*reserve` → ZERO owners. UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b605_perf_fixtures.rs f605_r2_reserve_not_collect (the buggy collect arm measures N growth steps on a 50k-item encode, the fixed arm allocates once — the realloc counts asserted, plus the error-path early-return arm: the first bad event aborts before the rest encode). Batch 605 / Plan 600 / Research 605."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── concurrency: the one-lock batched receive ──
        PerfRule {
            rule_id: "swap-queue-batched-receive-under-one-lock".to_string(),
            name: "a consumer draining a shared queue pays one lock acquisition per item; the batched receive swaps the whole queued set out under ONE lock (mem::swap) and processes it lock-free, the parked-buffer trim riding the same handoff".to_string(),
            category: "concurrency".to_string(),
            buggy_code: r#"// NAIVE: the consumer polls the shared queue item by item.
// Every take() locks the mutex, pops one item, unlocks — so a
// burst of 1k messages costs 1k lock/unlock cycles while the
// producer contends for each one, and the consumer holds the
// lock while it HANDLES nothing (the handle step is outside),
// yet still re-enters for the next item.
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Mailbox {
    queue: Vec<Message>,
}

#[derive(Clone)]
struct Shared(Arc<Mutex<Mailbox>>);

impl Shared {
    fn deliver(&self, m: Message) {
        let mut mb = self.0.lock().unwrap();
        mb.queue.push(m);
    }

    fn receive_one(&self) -> Option<Message> {
        let mut mb = self.0.lock().unwrap();
        if mb.queue.is_empty() {
            None
        } else {
            Some(mb.queue.remove(0)) // O(n) shift too
        }
    }
}
"#.to_string(),
            fixed_code: r#"// FIXED: ONE lock acquisition drains the WHOLE queued set — the
// receiver swaps the queued vec out under the lock (mem::swap
// leaves the queue empty for the producer in O(1)) and then
// processes the batch with NO lock held. The parked slot's
// oversized buffer is trimmed at the same handoff (the capacity
// above the retention cap is dropped while nobody is contending
// for it).
use std::mem;
use std::sync::{Arc, Mutex};

const RETAINED_CAPACITY: usize = 1024;

#[derive(Default)]
struct Mailbox {
    queue: Vec<Message>,
}

#[derive(Clone)]
struct Shared(Arc<Mutex<Mailbox>>);

impl Shared {
    fn deliver(&self, m: Message) {
        let mut mb = self.0.lock().unwrap();
        mb.queue.push(m);
    }

    /// Take the whole queued batch under ONE lock; process unlocked.
    fn receive_batch(&self) -> Vec<Message> {
        let mut batch = Vec::new();
        let mut mb = self.0.lock().unwrap();
        mem::swap(&mut batch, &mut mb.queue);
        // trim the parked buffer while we hold the (brief) lock
        if mb.queue.capacity() > RETAINED_CAPACITY {
            mb.queue = Vec::new(); // drop the oversized parking buffer
        }
        drop(mb);
        batch // handled with zero locks held
    }
}
"#.to_string(),
            context_notes: Some(r#"Grade B+, face-or-rule DECIDED RULE at T2 (the full-swap handoff atom is unowned; the CachePadded positive instance folds as a compose cite) — MEASURED at the standalone fixture (the counted lock-acquisition probe IS the instrument of record; bench_spec None). SOURCE: tellus-rs/tellus pin f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7 (Apache-2.0; clone `.raw/tellus` at the pin THIS batch) — tellus/src/channel.rs:202-204: `fn refill` at :202, `mem::swap(batch, &mut state.queue)` at :203 (verbatim mechanism), `batch_len.store(...)` at :204 on the CachePadded count; RETAINED_CAPACITY 1024 at :16 and the trim (`capacity() > RETAINED_CAPACITY` → mem::take) at :207-210. THE LAW: a shared-queue consumer that takes ONE item per lock acquisition serializes against the producer per item — the batched receive pays ONE acquisition for the whole drain: swap the queued set out under the lock (O(1) — the swap leaves an empty queue for the producer), release, then process the batch lock-free. Two riders ride the same handoff: (a) the parked-buffer trim — a queue that once held a burst keeps its oversized allocation parked forever unless the handoff drops the capacity above a retention cap (the entries_06 outlier-shrink face rides here as the positive instance); (b) the batch length is published to the waiter count at the handoff (the CachePadded counter — cache-line isolation for the contended count). RUST SHAPE: `mem::swap(&mut batch, &mut guard.queue)` + drop(guard) + process; the trim check `capacity() > RETAINED_CAPACITY` at the same lock window. REGIME: actor mailboxes, work queues, relay inboxes, any MPSC-ish drain where the consumer runs in bursts. ANTI-REGIMES: strict per-item backpressure (the consumer MUST handle each item before taking the next — take one, handle, loop); queues where ORDER-across-batches is load-bearing beyond FIFO-within-batch (the swap preserves FIFO within the batch and delivers batches in order — interleaving producers see batch-level coalescing, usually fine, name it if not); lock-free channels that already batch (crossbeam's steal-batch — the corpus's entries_06). COMPOSE-CITES (adjudicated in-rule, never merge): entries_06 `steal-batch-not-per-item` owns the WORK-STEALING amortization (take HALF of what is left per steal — a shared-removal-pool axis with a bounded take); THIS owns the FULL-DRAIN handoff (take EVERYTHING queued in one swap — a mailbox axis with an unbounded take). Both are lock-acquisition amortization; the mechanism differs (steal-half vs swap-all) and the domains differ (shared pools vs owned mailboxes) — cite both directions. entries_02 `align-64-false-sharing` owns the cache-line isolation law (the CachePadded batch-count is its positive instance — cited in-rule, no separate face); entries_02 `bounded-channel-backpressure` owns the producer-side bound (the F5 face below folds the system-frame bypass instance). DEDUP (re-run at authoring HEAD f001cafb, 3+ vocabularies over src/): grep `mem::swap` over rule bodies → six incidental hits, zero swap-handoff rule owners; `steal-batch` → entries_06 only (adjudicated above); `batched receive|drain.*lock` → ZERO owners. UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b605_perf_fixtures.rs f605_r3_swap_batch_receive (the buggy arm counts N lock acquisitions for N items, the fixed arm counts ONE for the same batch — the counters asserted; the oversized-buffer trim arm drops the parked capacity above the retention cap; the FIFO-within-batch order asserted). Batch 605 / Plan 600 / Research 605."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: versioned schema upcast-on-read, reject-unknown ──
        PerfRule {
            rule_id: "versioned-manifest-schema-reject-unknown-upcast-on-read".to_string(),
            name: "a versioned store's manifest names its schema version: reads upcast KNOWN older versions in place (the store is never rewritten for them) and reject an unknown version loud — a newer writer's file must refuse, never decode as garbage".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: the snapshot manifest carries a version field that
// everyone ignores. A reader from an older build opening a
// newer writer's file either reads the new fields as garbage
// (the trailing bytes land in the old struct's padding) or
// silently drops them — and the store "helpfully" rewrites the
// manifest to its own version on open, so a colleague's newer
// client silently DOWNGRADES the file under the older build.
#[derive(Debug, Clone)]
struct Manifest {
    // version written but never checked
    #[allow(dead_code)]
    version: u32,
    entries: Vec<(String, u64)>,
}

fn open_manifest(bytes: &[u8]) -> Manifest {
    let version = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let mut i = 4;
    let mut entries = Vec::new();
    while i + 4 <= bytes.len() {
        let klen = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
        i += 4;
        let key = String::from_utf8_lossy(&bytes[i..i + klen]).into_owned();
        i += klen;
        let seq = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
        i += 8;
        entries.push((key, seq)); // v2's extra fields are NEVER read;
    }                               // they just shift the tail into garbage
    Manifest { version, entries }
}

fn save_manifest(m: &Manifest, out: &mut Vec<u8>) {
    out.extend_from_slice(&1u32.to_le_bytes()); // always writes v1
    // ...
}
"#.to_string(),
            fixed_code: r#"// FIXED: the version is the SCHEMA CONTRACT. Known older
// versions UPCAST on read — each older version has a named
// migration to the current in-memory form (defaults for fields
// it predates) and the store is NEVER rewritten just to bump
// the version (the upcast is in-place at decode). An UNKNOWN
// version — anything a forward writer produced that this build
// never learned — REFUSES loud with a typed error naming the
// version: garbage-in-decode is unreachable, and the colleague's
// file survives the older build untouched.
#[derive(Debug, Clone)]
struct Manifest {
    entries: Vec<(String, u64)>,
    // v2 fields, defaulted on v1 upcast:
    tenant: Option<String>,
}

const VERSION_V1: u32 = 1;
const VERSION_V2: u32 = 2;
const VERSION_CURRENT: u32 = VERSION_V2;

#[derive(Debug)]
struct UnknownVersion(u32);

fn open_manifest(bytes: &[u8]) -> Result<Manifest, UnknownVersion> {
    let version = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    let mut i = 4;
    let mut entries = Vec::new();
    let mut tenant = None;
    match version {
        VERSION_V1 => {
            // v1: key->seq pairs only; upcast in place, never rewrite.
            while i + 4 <= bytes.len() {
                let klen = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
                i += 4;
                let key = String::from_utf8_lossy(&bytes[i..i + klen]).into_owned();
                i += klen;
                let seq = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
                i += 8;
                entries.push((key, seq));
            }
        }
        VERSION_V2 => {
            while i + 4 <= bytes.len() {
                let klen = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
                i += 4;
                let key = String::from_utf8_lossy(&bytes[i..i + klen]).into_owned();
                i += klen;
                let seq = u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
                i += 8;
                let tlen = u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()) as usize;
                i += 4;
                let t = if tlen > 0 {
                    Some(String::from_utf8_lossy(&bytes[i..i + tlen]).into_owned())
                } else {
                    None
                };
                i += tlen;
                entries.push((key, seq));
                tenant = t;
            }
        }
        other => return Err(UnknownVersion(other)), // forward-written: refuse loud
    }
    Ok(Manifest { entries, tenant })
}

fn save_manifest(m: &Manifest, out: &mut Vec<u8>) {
    out.extend_from_slice(&VERSION_CURRENT.to_le_bytes()); // the real version
    // ...
}
"#.to_string(),
            context_notes: Some(r#"Grade B, decision content, suggestion-only NotBenchable-by-domain (the win axis is the avoided silent-corruption class + no rewrite churn; bench_spec None). SOURCE: tellus-rs/tellus pin f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7 (Apache-2.0; clone `.raw/tellus` at the pin THIS batch) — tellus/src/persistence/versioned.rs:10-12 verbatim: 'Old versions can be upcast on read by overriding' + 'A version which is neither current nor upcast is rejected on read' (the module doc's two clauses ARE the law; cited range :8-48 verified at the pin). THE LAW: a store whose manifest names a schema version answers THREE ways at read — (1) CURRENT: decode directly; (2) KNOWN OLDER: upcast IN PLACE — every older version this build knows has a named migration to the current in-memory form (defaults for fields it predates) and the STORE IS NEVER REWRITTEN just to bump the version (rewrite-on-open is a downgrade machine: an older build silently re-versioning a newer colleague's file under them); (3) UNKNOWN: REFUSE LOUD with a typed error naming the version — a forward-written file must never decode as garbage (the trailing new fields silently misread into the old struct), and the refusal is what makes forward compatibility SAFE (the file survives until a build that knows it opens it). The version number is written by the saver, never assumed. RUST SHAPE: `match version { KNOWN_OLDER => upcast_in_place(...), CURRENT => decode_direct(...), other => Err(UnknownVersion(other)) }`; the upcast arms carry the defaults; the saver stamps VERSION_CURRENT. REGIME: on-disk manifests/stores with schema evolution (snapshots, indexes, config caches, checkpoint manifests, export archives). ANTI-REGIMES: single-version formats (no evolution to manage — but adding the field before the FIRST evolution is the cheap insurance); stores that legitimately migrate-on-open as a product decision (a deliberate upgrade step — then the rewrite is the FEATURE and must be disclosed, never silent); wire formats with out-of-band versioning (the schema IS the contract, this rule owns the versioned-file shape). COMPOSE-CITES (adjudicated in-rule, never merge): entries_75 `derived-cache-throwaway-version-reset-recovery` owns the CACHE-side evolution answer (writer+app schema versions key a THROWAWAY-AND-RESET — a cache may rebuild; a STORE may not lose data, so THIS rule's upcast-in-place is the store-side twin — different consequence class, compose); the numerics upcast family (`batched-upcast-map`, `upcast-before-loss`, `f16-upcast-at-foreign-graph-translation`) owns VALUE widening (f16→f32) — unrelated axis; entries_164 `config-json-nonfinite-quote-chokepoint` owns the reader-sanitization seam (adjacent decode plane). R1 (THIS batch) composes THIS rule: the byte-string wire-shape change bumps VERSION and old readers refuse via this law's unknown arm. DEDUP (re-run at authoring HEAD f001cafb, 3+ vocabularies over src/): grep `upcast` over rule ids → numerics owners only (above); `rejected on read|reject.*version` → ZERO owners; `versioned manifest|schema version` → ZERO owners (the cache-reset rule is entries_75, adjudicated above). UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b605_perf_fixtures.rs f605_r4_versioned_manifest (a v1 file opens under the v2 build with defaulted new fields and is NOT rewritten — the re-serialized bytes still stamp v1 content on a v1-shaped round trip until a real save; a v2 file opens with its fields; a v99 forward file refuses typed naming 99; the tamper — a reader that ignores the version — decodes v99 as garbage, pinning why the check is load-bearing). Batch 605 / Plan 600 / Research 605."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        // ── io: seq-gap replay refuses, never skips ──
        PerfRule {
            rule_id: "seq-gap-replay-refuses-never-skips".to_string(),
            name: "event replay keyed by sequence numbers refuses a gap loud (typed Gap), never skips past one — and the seq check runs BEFORE any event is decoded, while a store returning fewer events while more remain is a truncation the store contract must name".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// NAIVE: replay applies events by walking the page and decoding
// each. A missing event (a lost page, a torn write, a bug in the
// writer) just... isn't there: the loop skips the hole, applies
// the rest, and the rebuilt state silently diverges from the
// writer's — every later seq check "passes" because nothing
// compares against the expected next-seq. The decode happens
// FIRST, so a corrupt payload panics before the gap is noticed.
#[derive(Debug, Clone)]
struct Event {
    seq: u64,
    payload: String,
}

fn replay(events: &[Event]) -> Vec<String> {
    let mut applied = Vec::new();
    for e in events {
        // decode first, gap never checked:
        applied.push(format!("{}:{}", e.seq, e.payload));
    }
    applied
}
"#.to_string(),
            fixed_code: r#"// FIXED: the EXPECTED next seq is carried from the caller
// (the last applied seq + 1) and checked BEFORE each decode:
// an event whose seq jumps past the expectation is a typed Gap
// naming both numbers — the replay refuses, it never silently
// applies a divergent suffix. A page that ends short while the
// store says more remain is a truncation the STORE CONTRACT
// names (a short page with more pages behind is a store bug the
// caller reports, not a hole it skips).
#[derive(Debug)]
enum ReplayError {
    /// expected next-seq vs the seq actually found
    Gap { expected: u64, found: u64 },
}

#[derive(Debug, Clone)]
struct Event {
    seq: u64,
    payload: String,
}

fn replay(
    events: &[Event],
    mut expected_next: u64,
    more_pages_behind: bool,
) -> Result<Vec<String>, ReplayError> {
    let mut applied = Vec::with_capacity(events.len());
    for e in events {
        // the GAP check runs BEFORE any decode of this event:
        if e.seq != expected_next {
            return Err(ReplayError::Gap { expected: expected_next, found: e.seq });
        }
        applied.push(format!("{}:{}", e.seq, e.payload));
        expected_next += 1;
    }
    // a short page while the store says more remain = truncation
    // the store contract must name — refuse, never skip.
    if more_pages_behind {
        return Err(ReplayError::Gap { expected: expected_next, found: u64::MAX });
    }
    Ok(applied)
}
"#.to_string(),
            context_notes: Some(r#"Grade B, decision content, suggestion-only NotBenchable-by-domain (the win axis is the avoided silent-divergence class; bench_spec None). SOURCE: tellus-rs/tellus pin f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7 (Apache-2.0; clone `.raw/tellus` at the pin THIS batch) — tellus/src/persistence/spawn.rs:577 the `ReplayError::Gap` variant (enum at :572; the verification pass corrected the anchor: the gap REFUSE return is :1165-1168, :1185-1190 is the apply loop) + the pre-decode check riding the same walk + tellus/src/persistence/store.rs:57 verbatim: 'returning fewer events while more remain truncates recovery without any error' — the store contract's OWN honest-warning sentence naming the truncation class. THE LAW: replay over seq-keyed events carries the EXPECTED next seq and refuses on divergence BEFORE decoding the divergent event — a gap (expected 41, found 43) is `ReplayError::Gap { expected, found }`, never a silent skip (the applied suffix would diverge from the writer's state FOREVER, and every later read trusts the wrong state). Two riders: (a) the pre-decode ordering — the seq check runs before any per-event decode work, so a corrupt payload behind a gap never panics first; (b) the store-contract half — a page that returns fewer events while the store says more remain is a TRUNCATION, and an honest store contract says so (the caller refuses); a store that silently truncates is the defect the contract sentence names. RUST SHAPE: `Result<Applied, ReplayError::Gap { expected, found }>`; the check-then-decode order inside the loop; the page-short check at the walk end against the store's has-more signal. REGIME: event-sourced state rebuild, WAL replay, replicated-log catchup, queue redelivery, checkpoint restore. ANTI-REGIMES: streams where holes are MEANINGFUL and skippable by design (a lossy telemetry feed — name the skip in the type, never silent); single-writer in-memory apply where the seq is derivable from position (no page boundary to lose); idempotent re-apply-what-you-have catchups that re-derive from a full scan (the scan IS the gap repair — different lane). COMPOSE-CITES (adjudicated in-rule, never merge): entries_20 `seq-...` — none; the closest owners: entries_81 `wal-watermark-pinned-before-snapshot` (the read-ORDER invariant over the same WAL plane — the F1 face below; different law: capture-before-pin vs gap-refusal, compose) and entries_09's WAL-valve (the WRITE-side cadence — compose cite); `entries_75` derived-cache reset owns the CACHE-side rebuild answer (a cache MAY rebuild on corruption — a replay MUST refuse; the consequence asymmetry adjudicated there and here); kernel gpu_105 journaled replay owns the rollback-replay DATA shape (cited). DEDUP (re-run at authoring HEAD f001cafb, 3+ vocabularies over src/): grep `ReplayError|seq.*gap|gapless` over rule ids → ZERO owners; `never skip|skip.*gap` → ZERO owners; `truncate.*recovery|short page` → ZERO owners. UPSTREAM: PRESENT at the pin — decision content, never a PR. FIXTURE: corpus/fixtures/b605_perf_fixtures.rs f605_r5_seq_gap_refuse (a [40,41,43] walk refuses Gap{expected:42, found:43} typed; a contiguous walk applies in order; the pre-decode order asserted — a corrupt payload AFTER a gap is never reached; the short-page arm refuses while more pages remain; the tamper — the skip-the-hole arm — applies the divergent suffix silently, pinning the class). Batch 605 / Plan 600 / Research 605."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
