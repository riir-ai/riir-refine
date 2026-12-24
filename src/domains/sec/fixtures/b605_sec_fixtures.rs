//! Batch 605 `sec` fixture preflight — the tellus transcription sec
//! half (Plan 600 / Research 605). Source: `tellus-rs/tellus` pin
//! `f89d6a3cd0e6b7e71493a195ce81420cb6ba08a7` (Apache-2.0). ORIGINAL
//! MODELS ONLY (the transcription law — every arm below is our own
//! Rust model of the source's LAW; never translated source).
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b605_sec_fixtures.rs` (debug AND
//! `-C opt-level=3`), zero deps, zero warnings.
//!
//! Arms:
//! - S1 reassembly-grammar (the rule): the registry count cap refuses
//!   at intake; the total cap refuses at the manifest; a hostile-order
//!   chunk stream lands in the pre-sized sparse buffer WITHOUT growth;
//!   the per-chunk budget drops an oversized chunk's snapshot (counted);
//!   the stale-transfer chunk drops BEFORE buffering; the malformed
//!   chunk drops the whole snapshot with the warn counted; the clean
//!   transfer reassembles byte-identical and a PARTIAL snapshot is
//!   never served by finish().

const MAX_REGISTRATIONS: usize = 4;
const MAX_SNAPSHOT_BYTES: usize = 1024;
const MAX_CHUNK_BYTES: usize = 256;

struct Partial {
    gen: u64,
    total: usize,
    have: Vec<bool>, // sparse slot map, sized once at the manifest
    buf: Vec<u8>,    // allocated ONCE at `total`, never grown
}

#[derive(Default)]
struct Receptionist {
    partials: std::collections::HashMap<String, Partial>,
    dropped_snapshots: u64,
}

impl Receptionist {
    fn on_manifest(&mut self, key: &str, gen: u64, total: usize) -> Result<(), String> {
        if self.partials.len() >= MAX_REGISTRATIONS {
            return Err("registry cap reached".to_string());
        }
        if total > MAX_SNAPSHOT_BYTES {
            return Err("snapshot exceeds total cap".to_string());
        }
        self.partials.insert(
            key.to_string(),
            Partial {
                gen,
                total,
                have: vec![false; total],
                buf: vec![0u8; total],
            },
        );
        Ok(())
    }

    /// Ok(true) = this chunk COMPLETED the snapshot.
    fn on_chunk(
        &mut self,
        key: &str,
        chunk_gen: u64,
        offset: usize,
        chunk: &[u8],
    ) -> Result<bool, String> {
        // stale-drop BEFORE any allocation:
        let Some(p) = self.partials.get_mut(key) else {
            return Ok(false);
        };
        if chunk_gen != p.gen {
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

    /// only a COMPLETE assembly is served — never a partial.
    fn finish(&self, key: &str) -> Option<&[u8]> {
        self.partials
            .get(key)
            .filter(|p| p.have.iter().all(|&h| h))
            .map(|p| p.buf.as_slice())
    }
}

#[test]
fn f605_s1_reassembly_grammar() {
    let mut r = Receptionist::default();

    // the registry count cap refuses at intake.
    for i in 0..MAX_REGISTRATIONS {
        r.on_manifest(&format!("k{i}"), 1, 64).unwrap();
    }
    let err = r.on_manifest("overflow", 1, 64).unwrap_err();
    assert!(err.contains("registry cap"), "count-cap arm: {err}");
    r.partials.clear();

    // the total cap refuses at the manifest.
    let err = r.on_manifest("big", 1, MAX_SNAPSHOT_BYTES + 1).unwrap_err();
    assert!(err.contains("total cap"), "total-cap arm: {err}");

    // the clean transfer: a HOSTILE-ORDER chunk stream (delivered
    // backwards) lands in the pre-sized sparse buffer WITHOUT growth,
    // and the completed snapshot is byte-identical to the original.
    let payload: Vec<u8> = (0..=255u8).cycle().take(600).collect();
    r.on_manifest("good", 7, payload.len()).unwrap();
    let buf_cap_before = r.partials.get("good").unwrap().buf.capacity();
    let mut completed = false;
    for (i, chunk) in payload.chunks(64).enumerate().rev() {
        let offset = i * 64;
        let done = r.on_chunk("good", 7, offset, chunk).unwrap();
        completed = done || completed;
    }
    assert!(completed, "the hostile-order stream must complete");
    let served = r.finish("good").expect("completed snapshot served");
    assert_eq!(served, &payload[..], "byte-identical reassembly");
    let buf_cap_after = r.partials.get("good").unwrap().buf.capacity();
    assert_eq!(
        buf_cap_before, buf_cap_after,
        "arrival order must not grow the pre-sized buffer"
    );

    // the per-chunk budget: an oversized chunk drops the snapshot,
    // counted.
    r.on_manifest("fat", 2, 512).unwrap();
    let err = r
        .on_chunk("fat", 2, 0, &[0u8; MAX_CHUNK_BYTES + 1])
        .unwrap_err();
    assert!(err.contains("malformed chunk"), "chunk-budget arm: {err}");
    assert_eq!(r.dropped_snapshots, 1, "the drop must be counted");
    assert!(
        r.finish("fat").is_none(),
        "a dropped snapshot is never served"
    );

    // the stale-transfer chunk drops BEFORE buffering.
    r.on_manifest("stale", 9, 128).unwrap();
    let done = r.on_chunk("stale", 8, 0, &[1, 2, 3]).unwrap(); // older gen
    assert!(!done);
    assert!(
        r.partials.get("stale").is_none(),
        "stale chunk removes the transfer"
    );
    assert_eq!(
        r.dropped_snapshots, 1,
        "the stale drop is silent-remove, not a warn"
    );

    // the unknown-transfer chunk is a no-op (never buffered).
    let done = r.on_chunk("ghost", 1, 0, &[1, 2, 3]).unwrap();
    assert!(!done);

    // an offset past the total is malformed (same counted drop).
    r.on_manifest("far", 3, 64).unwrap();
    let err = r.on_chunk("far", 3, 100, &[1, 2, 3]).unwrap_err();
    assert!(err.contains("malformed chunk"), "offset arm: {err}");
    assert_eq!(r.dropped_snapshots, 2);

    // a PARTIAL snapshot is never served by finish().
    r.on_manifest("half", 4, 128).unwrap();
    r.on_chunk("half", 4, 0, &[9u8; 64]).unwrap();
    assert!(r.finish("half").is_none(), "partial must not serve");
    // completing it serves:
    r.on_chunk("half", 4, 64, &[8u8; 64]).unwrap();
    assert_eq!(r.finish("half").unwrap().len(), 128);
}
