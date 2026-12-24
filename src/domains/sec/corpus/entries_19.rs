//! Entries slice 19 — Batch 605, the tellus transcription sec half
//! (Plan 600 / Research 605): ONE suggest-only `InputValidation` rule.
//!
//! `registration-snapshot-reassembled-receive-side-capped` — a multi-chunk
//! transfer reassembled on the receive side is bounded at EVERY stage of
//! the reassembly grammar: the registry count caps at intake
//! (`MAX_REGISTRATIONS`), the total snapshot size caps at the manifest
//! (`MAX_SNAPSHOT_BYTES`), each chunk carries a per-chunk budget checked
//! DURING reassembly (not only at the end), chunks land in a sparse
//! receive-side buffer sized to the declared total, a chunk naming a
//! stale transfer is dropped before buffering, and a malformed chunk
//! drops the snapshot — never a silent partial accept.
//!
//! SOURCE: tellus-rs/tellus @
//! `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0, tip
//! 2026-12-23; clone `.raw/tellus`, checkout verified HEAD == pin EXACT
//! THIS batch). Quotes byte-verified at the pin this session: the caps
//! are named consts (receptionist.rs:37 `MAX_REGISTRATIONS = 1 << 20`,
//! :40 `MAX_SNAPSHOT_BYTES = 64 << 20`); the chunk grammar is
//! :513-522 (malformed chunk → warn + drop the snapshot), stale-
//! before-buffer :523-528, superseded :536-539, chunk-count-change
//! :545-548, per-chunk budget :531-533. Fixtures:
//! `fixtures/b605_sec_fixtures.rs` (standalone debug AND -O — the arms
//! named in-rule). Detector none at landing (the grammar is a
//! protocol-shape fact; vocabulary-gated, deferred). Faces: F4 rides
//! the wire-decode owner (sec `entries_03`), F6 the ambiguous-append
//! owner (sec `entries_13`), F7 the read-timeout owner (sec `entries_02`).

use crate::domains::sec::{SecFamily, SecRule};

/// Data table, not logic - grows with distillation batches.
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        SecRule {
            rule_id: "registration-snapshot-reassembled-receive-side-capped".to_string(),
            sec_concept: "a multi-chunk snapshot reassembled on the RECEIVE side is bounded at every stage of the reassembly grammar, never only at the end: the registry count caps at intake, the total size caps at the manifest, each chunk carries its own budget checked DURING reassembly, chunks land in a sparse receive-side buffer sized to the DECLARED total (never grown by arrival), a stale transfer's chunk is dropped before it is buffered, and a malformed chunk drops the WHOLE snapshot with a warn — a silent partial accept is the defect. THE CLASS: the decode-bounded family's multi-chunk member — `length-prefix-validate-before-alloc` (sec entries_01) owns the single-buffer length gate and `per-item-bound-not-batch-max` (sec entries_02) owns the per-item-vs-batch distinction; THIS rule owns the REASSEMBLY GRAMMAR (what must stay true between the first chunk and the last). SOURCE: tellus-rs/tellus pin `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0; clone `.raw/tellus`, checkout verified HEAD == pin EXACT THIS batch; quotes byte-verified at the pin this session): tellus/src/cluster/receptionist.rs:37 `MAX_REGISTRATIONS = 1 << 20` + :40 `MAX_SNAPSHOT_BYTES = 64 << 20` (the named consts ARE the contract) + the chunk grammar :513-522 (a malformed chunk — wrong index beyond the declared count, a size past the per-chunk budget, a payload that fails its framing — warns and DROPS the snapshot) + stale-before-buffer :523-528 (a chunk naming a transfer already superseded or unknown is dropped BEFORE it allocates) + superseded :536-539 (a newer snapshot for the same key retires the older reassembly) + chunk-count-change :545-548 (a chunk whose declared total count disagrees with the manifest's refuses the transfer) + the per-chunk budget :531-533 (each chunk's size is bounded against the budget DURING reassembly, not audited at the end). THE LAW: the receive-side reassembly of an untrusted multi-part transfer enforces FIVE bounds in ONE grammar — (1) COUNT at intake (how many live registrations may hold reassemblies at once — the memory the waiting set itself pins), (2) TOTAL at the manifest (the declared snapshot size caps the whole transfer), (3) PER-CHUNK during reassembly (each chunk is bounded when it arrives, not after the fact — a bad chunk never enters the buffer), (4) SPARSE-BUFFER sized to the DECLARED total (the receive buffer is allocated once at the declared size, never grown by arrival order — an attacker cannot grow the buffer by sending chunks in a hostile order), (5) STALE-DROP-BEFORE-BUFFER (a chunk for a superseded/unknown transfer is dropped before any allocation). A malformed chunk anywhere drops the WHOLE snapshot with a counted warn — partial acceptance is the vulnerability (the consumer would serve a snapshot only some of whose chunks passed). RUST SHAPE: the intake check against the registry cap, the manifest check against the total cap, the per-chunk budget check at arrival into a pre-sized sparse slot map, the stale-transfer drop before buffer, the typed drop path with the warn counter. REGIME: replicated-state snapshots over cluster transports, registry/handoff syncs, multi-part config distribution, OTA image reassembly, checkpoint pull. ANTI-REGIMES: single-chunk transfers (the length-prefix family owns that gate); trusted-transport reassembly where both ends share the writer's framing (the bounds still worth keeping at the receive side — the transport is not the trust boundary); streaming consumption where chunks are applied as they arrive (the sparse-buffer grammar assumes reassemble-then-apply; a streaming consumer needs its own per-chunk bounds instead). ⛔ ADJUDICATIONS (in-rule, both directions, never merge): `length-prefix-validate-before-alloc` (sec entries_01) owns the SINGLE-buffer gate (one length field, one allocation) — THIS owns the MULTI-chunk grammar (the bounds BETWEEN chunks: count, per-chunk, stale-drop, sparse sizing — compose on a chunked transport, cite never merge); `per-item-bound-not-batch-max` (sec entries_02) owns the per-item-vs-batch distinction at VALIDATION time — the per-chunk budget is that law's arrival-time instance inside THIS grammar (face-level cite, no separate rule); `untrusted-keyed-state-unbounded` (sec entries_02) owns the keyed-table GROWTH axis — the registry-count cap is its intake-side sibling (compose); `untrusted-read-into-vec` (B328) owns the read-into-vec growth sink (the sparse-buffer law is its reassembly-plane contrast). UPSTREAM: PRESENT at the pin — decision content, never a PR. Detector: none at landing (the grammar is protocol-shape knowledge; vocabulary-gated, deferred). Fixture: `fixtures/b605_sec_fixtures.rs` f605_s1_reassembly_grammar (the count cap refuses at intake, the total cap refuses at the manifest, a hostile-order chunk stream lands in the pre-sized sparse buffer without growth, the per-chunk budget drops an oversized chunk's snapshot, the stale-transfer chunk drops before buffering, the malformed chunk drops the whole snapshot with the warn counted — and the clean transfer reassembles byte-identical). Batch 605 / Plan 600 / Research 605 (gate session `ad10c138` r1 AGREE).".to_string(),
            buggy_code: "// NAIVE: the receiver accepts snapshot chunks as they arrive
// and concatenates into a growable buffer. There is no registry
// cap (any number of half-finished reassemblies can pile up),
// no total cap (the buffer grows to whatever the sender sends),
// no per-chunk check (a hostile chunk inflates the buffer on
// arrival), and a chunk for a transfer that was already
// superseded still allocates. A malformed chunk in the middle
// leaves a PARTIAL snapshot that the consumer serves anyway.
use std::collections::HashMap;

#[derive(Default)]
struct Receptionist {
    partials: HashMap<String, Vec<u8>>, // unbounded count + unbounded size
}

impl Receptionist {
    fn on_chunk(&mut self, key: &str, idx: usize, total: usize, chunk: &[u8]) {
        let buf = self.partials.entry(key.to_string()).or_default();
        // grow-by-arrival: idx * chunk_len assumed, no declared size
        let needed = (idx + 1) * chunk.len();
        if buf.len() < needed {
            buf.resize(needed, 0);
        }
        buf[idx * chunk.len()..needed].copy_from_slice(chunk);
    }

    fn finish(&self, key: &str) -> Option<&[u8]> {
        self.partials.get(key).map(|v| v.as_slice()) // partials served as-is
    }
}
".to_string(),
            fixed_code: r#"// FIXED: the reassembly grammar bounds every stage. The
// registry caps live reassemblies; the manifest caps the total;
// the receive buffer is allocated ONCE at the declared size and
// chunks land in sparse slots (arrival order cannot grow it);
// each chunk is budget-checked on arrival; a stale transfer's
// chunk drops before any allocation; a malformed chunk drops the
// whole snapshot with a counted warn — finish() only serves a
// COMPLETE assembly.
use std::collections::HashMap;

const MAX_REGISTRATIONS: usize = 1 << 20;
const MAX_SNAPSHOT_BYTES: usize = 64 << 20;
const MAX_CHUNK_BYTES: usize = 1 << 20;

#[derive(Default)]
struct Receptionist {
    partials: HashMap<String, Partial>,
    dropped_snapshots: u64,
}

struct Partial {
    total: usize,
    have: Vec<bool>, // sparse slot map, sized once at the manifest
    buf: Vec<u8>,    // allocated ONCE at `total`, never grown
}

impl Receptionist {
    fn on_manifest(&mut self, key: &str, total: usize) -> Result<(), String> {
        if self.partials.len() >= MAX_REGISTRATIONS {
            return Err("registry cap reached".to_string());
        }
        if total > MAX_SNAPSHOT_BYTES {
            return Err("snapshot exceeds total cap".to_string());
        }
        self.partials.insert(
            key.to_string(),
            Partial { total, have: vec![false; total], buf: vec![0u8; total] },
        );
        Ok(())
    }

    /// Returns Ok(true) when this chunk COMPLETED the snapshot.
    fn on_chunk(
        &mut self,
        key: &str,
        gen: u64,
        chunk_gen: u64,
        offset: usize,
        chunk: &[u8],
    ) -> Result<bool, String> {
        // stale-drop BEFORE any allocation:
        let Some(p) = self.partials.get_mut(key) else {
            return Ok(false);
        };
        if chunk_gen != gen {
            self.partials.remove(key);
            return Ok(false);
        }
        // per-chunk budget DURING reassembly:
        if chunk.len() > MAX_CHUNK_BYTES || offset + chunk.len() > p.total {
            self.partials.remove(key);
            self.dropped_snapshots += 1; // counted warn — malformed chunk
            return Err("malformed chunk; snapshot dropped".to_string());
        }
        p.buf[offset..offset + chunk.len()].copy_from_slice(chunk);
        p.have[offset..offset + chunk.len()].fill(true);
        Ok(p.have.iter().all(|&h| h))
    }

    fn finish(&self, key: &str) -> Option<&[u8]> {
        // only a COMPLETE assembly is served — never a partial.
        self.partials
            .get(key)
            .filter(|p| p.have.iter().all(|&h| h))
            .map(|p| p.buf.as_slice())
    }
}
"#.to_string(),
            family: SecFamily::InputValidation,
        },
    ]
}
