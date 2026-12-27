//! Batch 524 — the 12-14c delta-sweep staged pool HEAD slice, `rust_perf`
//! half (`entries_171`; Plan 500; the `.distill/001_mining_queue_snapshot.md`
//! staged-leads addendum (12-14c) is the controlling record). Source:
//! vllm-project/vllm (Apache-2.0) — T0 clone `/tmp/b524-vllm` 2026-12-14;
//! every quote byte-verified at the pinned shas (f0bbc81ec, 562b8b37a; both
//! ancestors of the pins-after tip 8d441869). Both rules suggestion-only
//! NotBenchable-by-domain (the custody/cache-key wins live in the SHM
//! serving cache and the media decode pipeline — nothing the validator
//! prices; the Batch-136 taxonomy posture), `bench_spec: None`.
//! Dedup re-verified at claim HEAD (3+ vocabularies per rule; the same-source
//! vllm kv-offload family hits adjudicated adjacent — `entries_132`'s
//! barrier-join failure release is a different axis, cite).

#![allow(dead_code)]

use crate::domains::rust_perf::PerfRule;

#[allow(clippy::too_many_lines)]
pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "request-pins-on-shared-cache-entries-release-on-drop".to_string(),
            name: "Request-owned RAII pins over shared cache entries release on every exit path".to_string(),
            category: "caching".to_string(),
            buggy_code: r#"// buggy_code: a request borrows the SHARED cache and records its
// handles in a request struct with no Drop — a failed submission
// (PromptTooLong, greedy-parallel rejection) exits through the error
// path WITHOUT releasing, the entries stay "touched" forever, the
// reclaimer can never free them, and later distinct requests can
// neither evict nor cache.
#![allow(dead_code)]

struct Cache {
    touched: std::collections::HashMap<u32, ()>,
    reader_count: u64,
    writer_flag: std::collections::HashMap<u32, u64>,
}

impl Cache {
    fn put(&mut self, id: u32) {
        self.touched.insert(id, ()); // touched until handed out...
        *self.writer_flag.entry(id).or_insert(0) += 1;
    }
    // NO release path for the failure arm — the caller drops the struct
    // and the touch leaks.
}

struct Request<'a> {
    cache: &'a mut Cache,
    handles: Vec<u32>,
}

impl<'a> Request<'a> {
    fn submit(self) -> Result<(), String> {
        if self.handles.len() > 4 {
            return Err(String::from("PromptTooLong")); // handles stay touched
        }
        self.cache.reader_count += 1; // handed out
        Ok(())
    }
}
"#
            .to_string(),
            fixed_code: r"// fixed_code: the request owns PINS (an RAII guard holding the ids it
// touched) whose Drop untouches each one; the pins are acquired at
// put/get_cached, released at handout (explicit drop after the send
// succeeded), and every failure path drops them on the way out — the
// reclaimer frees a chunk when it is untouched AND every reader has
// read every handout (reader_count >= writer_flag * n_readers).
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

struct CacheInner {
    touched: std::collections::HashMap<u32, ()>,
    reader_count: u64,
    writer_flag: std::collections::HashMap<u32, u64>,
}

struct Cache {
    inner: Mutex<CacheInner>,
}

struct CachePins {
    cache: Arc<Cache>,
    ids: Mutex<Vec<u32>>,
}

impl CachePins {
    fn touch(&self, id: u32) {
        self.ids.lock().unwrap().push(id); // the pin IS the touch
        self.cache.inner.lock().unwrap().touched.insert(id, ());
    }

    /// the send succeeded: hand out — reads count, the pins stop guarding
    fn hand_out(&self) -> u64 {
        let mut inner = self.cache.inner.lock().unwrap();
        inner.reader_count += 1;
        inner.reader_count
    }
}

impl Drop for CachePins {
    fn drop(&mut self) {
        let ids = self.ids.get_mut();
        if ids.is_empty() {
            return;
        }
        let mut inner = self.cache.inner.lock().unwrap();
        for id in ids.drain(..) {
            inner.touched.remove(&id); // untouch on EVERY exit path
        }
    }
}

/// reclaimable: not touched AND every reader read every handout
fn reclaimable(inner: &CacheInner, id: u32, n_readers: u64) -> bool {
    if inner.touched.contains_key(&id) {
        return false;
    }
    let writer_count = inner.writer_flag.get(&id).copied().unwrap_or(0);
    inner.reader_count >= writer_count * n_readers
}
"
            .to_string(),
            context_notes: Some(r#"SUGGESTION-ONLY NotBenchable-by-domain (custody/reclamation class — the win is cache longevity under failed requests, nothing the validator prices; the dial9/Batch-136 annotation posture). SOURCE: vllm-project/vllm @ f0bbc81ec ("[Bugfix][Rust Frontend] Release unsent SHM mm cache handles on request failure", #72617, Apache-2.0). THE LAW, verbatim at the pin (rust/src/mm-cache/src/sender.rs:206-209): "The items one request gets from or puts into the cache, kept cached until the pins drop: after every engine request carrying their handles has been handed out, or the request failed before sending one." — `MmCachePins { cache: Arc<MmProcessorShmCache<Entry>>, ids: Mutex<Vec<u32>> }` whose Drop drains the ids through `inner.untouch(id)` (sender.rs:315-326); the pins are minted at request start (`pins()`), pushed at the get path ("self.ids.lock().push(monotonic_id);" after get_cached) and the put path alike, and released at handout — the send site (rust/src/llm/src/lib.rs:410) states the boundary: "A send that fails after this leaves the handles counted but unread, so their items are kept rather than reclaimed before a read." THE FAILURE ARM IS THE COMMIT'S OWN TEST, verbatim (rust/src/server/src/routes/tests.rs:8448-8450): "Chat requests that fail downstream after caching media (`PromptTooLong` or submission-time `GreedyParallelSampling`) must release their SHM entries so subsequent distinct requests can evict them." — test `failed_chat_requests_release_shm_mm_cache_handles` walks three phases (PromptTooLong releases its handle; the greedy-parallel rejection evicts the previous failed entry AND releases its own; a valid request then caches normally, each phase asserted via cache.is_cached). THE RECLAMATION PREDICATE, verbatim (rust/src/shm-object-storage/src/object_storage.rs:49-53): "Readers increment `reader_count` after each read. The writer counts the handles it hands out per chunk in `writer_flag`, and a chunk is reclaimable once it is not touched and `reader_count >= writer_flag * n_readers`, i.e. every reader has read every handout. A handle is touched from `put` or `get_cached` until it is handed out, so it cannot be reclaimed in between." — the free_buf predicate (object_storage.rs:297-310): "Touched items stay until every touch is released." then `reader_count >= writer_count * n_readers`. THE HANDLE AUTHENTICITY half: `is_handle` verifies (address, monotonic_id) against the key index AND an HMAC-SHA256 signature over sha256(key)+address_le8+monotonic_id_le4 keyed by the segment's auth_secret (object_storage.rs:154-179) — a handle is a capability, not a guessable id. RUST SHAPE: request-owned pins whose Drop untouches, hand-out counting, the two-term reclaim predicate. REGIME: shared caches whose entries are staged per request (SHM media caches, KV-offload regions, resident working sets handed across a boundary), any custody model where a failure path must not pin. ANTI-REGIME: retain-until-outcome custody (sec entries_11 `submission-outcome-unknown-retains-operands-until-confirmed` — the OPPOSITE arm: outcomes UNKNOWN retain until confirmed; HERE the failure outcome is KNOWN and release is the point — compose both directions, the predicate is which outcomes are known); hand-out-time release without the pins (a mid-pipeline failure between get and hand leaks the touch — the RAII guard is what closes the window); release-before-read (the lib.rs comment's law — unread handouts are kept); a reclaim predicate on touched-ness alone (the writer_flag×n_readers term is what lets a chunk die only after every reader consumed every handout). KINSHIP (greps at claim HEAD over src/domains/rust_perf/corpus/ + sec/corpus/, 3+ vocabularies — 'cache pins|CachePins|untouch', 'release.*failed|failed request|release on failure', 'writer_flag|reader_count|reclaimable|n_readers', every hit read): `barrier-join-on-failure-peers-released-error-preserved` (entries_132) is the SAME-SOURCE vllm kv-offload family (a43016526) — its axis is the failure arm of a COLLECTIVE rendezvous (join the owed barrier passes, preserve the setup error); THIS is the failure arm of a REQUEST-side cache custody (RAII untouch) — coordinate, cite both directions, never merge; `stat-settled-re-verification` (entries_162) owns change DETECTION by stat tuple — different axis (the reclaim predicate here is custody, not change detection); `kv-growth-demand-doubling` (entries_155) + `evict-running-request-tail-first-protect-prefix` (entries_129) own cache GROWTH and eviction-order axes — no custody law; sec `submission-outcome-unknown-retains-operands-until-confirmed` (entries_11, B520) — the two-regime pair recorded above; sec `failed-gather-disposes-every-acquired-seal` (B500) owns DISPOSAL on a failed multi-accept gather — the failure-path-completeness half composes (every acquired unit disposed through ONE path), THIS adds the request-lifetime RAII form; `arc-refcount-across-raw-boundary` (B325) owns borrowed/consume custody at an FFI boundary — adjacent. GRADE B+: the custody law's first request-lifetime owner, an in-source three-phase failure test, a two-term reclaim predicate and a capability-verified handle — decision content × novelty × dedup clean (the same-source hit adjudicated adjacent in-rule). P113: upstream's own landed decision — outbound-PR lane empty by construction. T0 clone /tmp/b524-vllm 2026-12-14, tip == 8e4242168, f0bbc81ec ancestor-verified, quotes byte-verified at the pin. Batch 524 / Plan 500 (the 12-14c staged pool HEAD slice)."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
        },
        PerfRule {
            rule_id: "transform-settings-in-content-cache-key".to_string(),
            name: "Decode settings that change the decoded value join the content cache key".to_string(),
            category: "caching".to_string(),
            buggy_code: r"// buggy_code: the media cache keys items by their ENCODED bytes only
// (or by a hash of the payload); decode settings that alter the decoded
// frames (num_frames, backend, image mode) are invisible to the key, so
// two requests with identical bytes but different decode settings share
// a cache entry and the second silently gets the first's frames.
#![allow(dead_code)]

#[derive(Hash, PartialEq, Eq, Clone)]
struct MediaKey {
    bytes_hash: u64, // the payload's hash — nothing else
}

struct MediaEntry {
    frames: Vec<u8>,
}

struct MediaCache {
    map: std::collections::HashMap<MediaKey, MediaEntry>,
}

struct DecodeSettings {
    num_frames: usize,
    image_mode: Option<String>,
}

impl MediaCache {
    fn get_or_load(&mut self, bytes: &[u8], _settings: &DecodeSettings) -> &MediaEntry {
        let key = MediaKey { bytes_hash: hash_bytes(bytes) };
        // settings ignored: identical bytes → identical key → the WRONG
        // frames served for the second caller
        self.map.entry(key).or_insert_with(|| decode(bytes, _settings))
    }
}

fn hash_bytes(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf29ce484222325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x100000001b3))
}

fn decode(bytes: &[u8], s: &DecodeSettings) -> MediaEntry {
    let _ = s; // the settings change the decode; the key does not know
    MediaEntry { frames: bytes.to_vec() }
}
"
            .to_string(),
            fixed_code: r#"// fixed_code: the load records the settings that altered the result
// relative to the source bytes (io_config); the hasher folds the config
// into the key BESIDE the original bytes, and parsing carries the config
// through so parity survives a re-wrap.
#![allow(dead_code)]

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
struct IoConfig {
    num_frames: usize,
    image_mode: Option<String>,
}

#[derive(Hash, PartialEq, Eq, Clone)]
struct MediaWithBytes {
    data: Vec<u8>, // the ORIGINAL encoded bytes
    io_config: Option<IoConfig>, // settings that altered the decoded value
}

struct MediaKey2;

fn media_key(item: &MediaWithBytes) -> (u64, Option<IoConfig>) {
    // "video": io_config first, then the bytes — the settings travel with
    // the item so they participate in the processor cache key
    (
        hash_bytes(&item.data),
        item.io_config.clone(),
    )
}

fn decode2(bytes: &[u8], s: &IoConfig) -> Vec<u8> {
    // the same bytes + different settings → a different key → its own entry
    let _ = (bytes, s);
    Vec::new()
}
"#
            .to_string(),
            context_notes: Some(r#"SUGGESTION-ONLY NotBenchable-by-domain. Cargo 6eab21b9 (Plan 608): identical source bytes built with different linkers require distinct output directory keys before workers claim them. (cache-key fidelity class — the win is correctness of cached decode results, nothing the validator prices; the dial9/Batch-136 annotation posture). SOURCE: vllm-project/vllm @ 562b8b37a ("[Bugfix] Hash video decode settings in MediaWithBytes.io_config", #73763, Apache-2.0). THE LAW, verbatim at the pin (tests/multimodal/media/test_video.py:439-441): "Decode settings that altered the frames must travel with the item so they participate in the processor cache key (see `MediaWithBytes`)." — the item's `_io_config` (vllm/multimodal/media/video.py:135-146) is documented "Decode settings that altered the result relative to the source bytes" and carries video_backend/num_frames/video_kwargs/image_io; the hasher folds it (vllm/multimodal/hasher.py:136-146): identical original bytes WITH an io_config hash as {"io_config": obj.io_config, "data": obj.original_bytes} — a DIFFERENT digest from the same bytes without one; the parse half preserves parity (vllm/multimodal/parse.py:735-738 carries video.io_config into the re-wrapped MediaWithBytes). THE TEST PAIR PINS BOTH DIRECTIONS: test_load_base64_jpeg_sets_io_config asserts the same payload under a different image_mode yields a DIFFERENT io_config ("Same payload, different frame decoding options: the decoded frames may differ, so the item must not share a cache key with the default one."), and test_hash_video_io_config asserts "Decode settings that altered the frames must change a video's hash even when the encoded bytes are identical, and must survive parsing" (eight != thirty_two, eight == same, eight != plain). DECISION CONTENT: (a) the key's discriminating set is every setting that changes the DECODED VALUE — not the bytes that changed; identical encoded bytes with different decode settings are different items by construction; (b) the settings record rides the ITEM (io_config on MediaWithBytes), so every downstream consumer (hasher, processor cache, parse re-wrap) sees the same discriminating facts without re-deriving them; (c) absence stays absent — no io_config hashes as the bare-bytes form, so a settings-free caller never pays a key widening; (d) the config survives reparsing (parity through parse). RUST SHAPE: a key struct carrying (content-hash, settings-config), the config recorded at load, folded at hash time, carried through re-wrap. REGIME: content-addressed caches feeding a transform whose parameters alter the output (media decode caches, render caches keyed on texture, tokenizer caches keyed on options, compiled-kernel caches keyed on env the bytes do not show). ANTI-REGIME: hashing only the payload bytes when any decode option can alter the result (silent wrong-item service); folding the ENTIRE settings struct (key churn on settings that provably cannot alter the output — the discriminating-set discipline keeps the key minimal); deriving the config at hash time from global state (the record rides the item); dropping the config on reparse. KINSHIP (greps at claim HEAD over src/domains/rust_perf/corpus/, 3+ vocabularies — 'io_config|decode settings|transform settings', 'cache key|content key|key discriminates', 'settings.*key|key.*settings', every hit read — ZERO owners on the transform-settings axis): `stat-settled-re-verification` (entries_162) owns change DETECTION by stat tuple (did the bytes move) — THIS owns the settings half of identity (did the decode settings differ) — the two compose into a full content-identity key; `verify-reuse-flaky-vs-unobserved-typing` (entries_162's R2) — different axis; `adoption-outcome-identity` (entries_99-family) keys an outcome row by (rule, fix text) — the same ride-the-record discipline at a different sink, cite; `version-snapshot-reader-before-next-publisher` (gpu_162, kernel) — reader/publisher ordering, no key axis; `encoder-constant-table-dedup-verifies-bytes` (entries_168) owns byte-verified dedup — the byte half of this key's identity, cite. GRADE B: a cache-key fidelity law with an in-source discriminating-set docstring, a two-test pin (hash discrimination + parse parity) and zero owners on the axis — decision content × novelty × dedup clean. P113: upstream's own landed decision — outbound-PR lane empty by construction. T0 clone /tmp/b524-vllm 2026-12-14, tip == 8e4242168, 562b8b37a ancestor-verified, quotes byte-verified at the pin. Batch 524 / Plan 500 (the 12-14c staged pool HEAD slice). FACE (Batch 601, Plan 595 / Research 601, count-neutral — the NUMERICS-REVISION second engine instance): jundot/omlx tag v0.8.9 @ 7053ba8ec993290e17856c317e184a20a4a016f7 (Apache-2.0; clone `.raw/omlx`, checkout verified at the pin THIS batch) — omlx/cache/paged_cache.py `compute_block_hash` (:89, :113-115) folds the cache's NUMERICS revision into the block-hash chain: `if cache_revision: hasher.update(b"\0cache-revision\0"); hasher.update(cache_revision.encode("utf-8"))` — the docstring names the field 'Numerics revision of the KV state', so the same TOKENS under a different numerics config are DIFFERENT cached blocks by construction: a quantization/rope/precision change cannot silently serve KV blocks produced under the old numerics (the prefix match simply misses and recomputes — the discriminator rides the IDENTITY, not a staleness sweep). The host's law unchanged: the key's discriminating set is every setting that changes the DECODED VALUE — the face's instance extends the set from DECODE settings (media decode params) to NUMERICS revisions (what the decode RUNS with); both hash into the item/block identity, absence stays absent (no revision hashes as the bare form, :113 `if cache_revision:`). Batch 601 / Plan 595 / Research 601. FACE (Batch 621, Plan 612 / Research 616, count-neutral — the WITNESS-OUTSIDE-KEY complement, 0xtlt/forge v0.2.4 @ 8df6d5b6, #1772, quotes byte-verified at the pin by the research reader lanes): the include-side law's mirror — a MISS-ATTRIBUTION witness digest (diagnosis metadata explaining why a cache entry was rejected) rides OUTSIDE the key, verbatim (explain.rs:11) 'is not a key input'; the upstream test pins the direction 'The digest alone is no difference: it is not in the key'. LAW: key membership is decided by VALUE-AFFECTATION alone (this rule) — diagnostic provenance that explains a verdict must never join the key, or the diagnosis fragments the very cache it explains. Compose: the host owns what MUST join (decode settings that change the decoded value); the face owns what must NOT (witness digests) — together the complete membership test. Plan 612 / Research 616 / Batch 621."#.to_string()),
            #[cfg(feature = "rust_perf_bench")]
        bench_spec: None,
        },
    ]
}
