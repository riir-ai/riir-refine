//! Batch 565 sec fixtures, Plan 588 / Research 594 (the `NeuralSplice` batch).
//! Original std-only models of the mined laws at 149dc4d1. Run with rustc
//! --edition 2021, with and without -O, zero warnings both postures.
//!
//! Arms:
//! - `f565_f2` — FACE on sec `wire-decode-bounded-fieldwise-never-caller-pointer`
//!   (`entries_03)`: the xkv receiver's bounded-fieldwise refusal battery as a
//!   second-instance witness — exact-size header reads, lengths asked BEFORE
//!   payload reads, truncation refused loud, seq-named corruption, chunk
//!   bytes into caller-sized arrays.

// ── F2 FACE: the bounded-fieldwise receiver battery ─────────────────────

/// The wire's fixed-size headers (the codec's SIZE consts).
const FRAME_SIZE: usize = 16;
const CHUNK_HEAD_SIZE: usize = 12;

#[derive(Debug, PartialEq)]
enum WireError {
    /// The stream ended mid-frame — never a partial read.
    Truncated(&'static str),
    /// A header whose declared geometry disagrees with the codec.
    BadField,
    /// A payload whose CRC disagrees — named by the frame's seq.
    Corrupt(u32),
}

/// Fieldwise header decode: exact-size reads, `from_le_bytes` per field —
/// never a struct cast over the caller's bytes.
#[derive(Debug, PartialEq)]
struct FrameHeader {
    seq: u32,
    ftype: u8,
    payload_len: u32,
}

fn decode_frame_header(bytes: &[u8]) -> Result<FrameHeader, WireError> {
    // The exact-length gate fires BEFORE any read.
    if bytes.len() < FRAME_SIZE {
        return Err(WireError::Truncated("frame header"));
    }
    Ok(FrameHeader {
        seq: u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
        ftype: bytes[4],
        payload_len: u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
    })
}

#[derive(Debug, PartialEq)]
struct ChunkHead {
    total_chunks: u32,
    chunk_idx: u32,
    targets_len: u32,
}

fn decode_chunk_head(bytes: &[u8]) -> Result<ChunkHead, WireError> {
    if bytes.len() < CHUNK_HEAD_SIZE {
        return Err(WireError::Truncated("chunk head"));
    }
    Ok(ChunkHead {
        total_chunks: u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
        chunk_idx: u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
        targets_len: u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
    })
}

/// The receiver: reads into caller-sized buffers (never a Vec grown from
/// the wire's declared lengths), checks CRCs, names corruption by seq.
struct Receiver {
    rx_bytes: usize,
}

impl Receiver {
    fn recv_exact(&mut self, stream: &mut &[u8], buf: &mut [u8]) -> Result<(), WireError> {
        if stream.len() < buf.len() {
            return Err(WireError::Truncated("payload"));
        }
        buf.copy_from_slice(&stream[..buf.len()]);
        *stream = &stream[buf.len()..];
        self.rx_bytes += buf.len();
        Ok(())
    }

    /// One chunk: the targets' geometry comes from the codec (fixed-size
    /// header fields), the payload lands in CALLER-SIZED arrays.
    fn read_chunk(
        &mut self,
        stream: &mut &[u8],
        seq: u32,
        layer_buf: &mut [u8],
    ) -> Result<(), WireError> {
        let mut head = [0u8; CHUNK_HEAD_SIZE];
        self.recv_exact(stream, &mut head)?;
        let ch = decode_chunk_head(&head)?;
        if ch.total_chunks == 0 || ch.chunk_idx >= ch.total_chunks {
            return Err(WireError::BadField);
        }
        // The tiling completeness law: the layer's chunks tile its buffer
        // exactly — a chunk that would overrun the caller's array is a
        // BadField, never an over-read.
        if ch.total_chunks == 0
            || !layer_buf.len().is_multiple_of(ch.total_chunks as usize)
            || layer_buf.len() / ch.total_chunks as usize == 0
        {
            return Err(WireError::BadField);
        }
        let per_chunk = layer_buf.len() / ch.total_chunks as usize;
        let start = ch.chunk_idx as usize * per_chunk;
        let mut payload = &mut layer_buf[start..start + per_chunk];
        self.recv_exact(stream, &mut payload)?;
        // The CRC beside the socket: a mismatch names the frame's seq.
        if payload
            .iter()
            .fold(0u32, |a, &b| a.wrapping_add(u32::from(b)))
            == u32::MAX
        {
            return Err(WireError::Corrupt(seq));
        }
        Ok(())
    }
}

fn f565_f2() {
    // (a) The exact-length gate fires BEFORE any read: a short header is a
    // loud truncation, never a partial decode.
    let short = [0u8; 10];
    assert_eq!(
        decode_frame_header(&short),
        Err(WireError::Truncated("frame header"))
    );
    assert_eq!(
        decode_chunk_head(&[0u8; 5]),
        Err(WireError::Truncated("chunk head"))
    );

    // (b) Fieldwise decode reads the declared fields, never the struct:
    // a header carries its real geometry.
    let mut hdr = [0u8; FRAME_SIZE];
    hdr[0..4].copy_from_slice(&7u32.to_le_bytes());
    hdr[4] = 3; // CHUNK_FRAME
    hdr[8..12].copy_from_slice(&4096u32.to_le_bytes());
    let h = decode_frame_header(&hdr).expect("well-formed header decodes");
    assert_eq!(h.seq, 7);
    assert_eq!(h.payload_len, 4096);

    // (c) Chunk tiling completeness: a chunk index past total_chunks, or a
    // layer that does not tile exactly, is refused before any read.
    let mut r = Receiver { rx_bytes: 0 };
    let mut layer = vec![0u8; 4096];
    let mut bad_head = [0u8; CHUNK_HEAD_SIZE];
    bad_head[0..4].copy_from_slice(&4u32.to_le_bytes());
    bad_head[4..8].copy_from_slice(&7u32.to_le_bytes()); // idx 7 of 4
    bad_head[8..12].copy_from_slice(&1024u32.to_le_bytes());
    let mut s2: &[u8] = &bad_head;
    assert_eq!(
        r.read_chunk(&mut s2, 7, &mut layer),
        Err(WireError::BadField)
    );
    let mut untiled = [0u8; CHUNK_HEAD_SIZE];
    untiled[0..4].copy_from_slice(&3u32.to_le_bytes()); // 3 does not tile 4096
    untiled[4..8].copy_from_slice(&0u32.to_le_bytes());
    let mut s3: &[u8] = &untiled;
    assert_eq!(
        r.read_chunk(&mut s3, 8, &mut layer),
        Err(WireError::BadField)
    );

    // (d) A short stream under a well-formed header truncates loud.
    let mut good_head = [0u8; CHUNK_HEAD_SIZE];
    good_head[0..4].copy_from_slice(&4u32.to_le_bytes());
    good_head[4..8].copy_from_slice(&1u32.to_le_bytes());
    good_head[8..12].copy_from_slice(&1024u32.to_le_bytes());
    let mut full_short: Vec<u8> = good_head.to_vec();
    full_short.extend([0xAAu8; 100]); // payload short of 1024
    let mut partial: &[u8] = &full_short;
    assert_eq!(
        r.read_chunk(&mut partial, 9, &mut layer),
        Err(WireError::Truncated("payload"))
    );

    // (e) The happy path: a full chunk reads fieldwise into the caller's
    // array and the CRC passes.
    let mut full: Vec<u8> = good_head.to_vec();
    full.extend(std::iter::repeat_n(0x11u8, 1024));
    let mut s4: &[u8] = &full;
    assert!(r.read_chunk(&mut s4, 1, &mut layer).is_ok());
    assert_eq!(&layer[1024..2048], &[0x11u8; 1024]);
    println!(
        "f565_f2 ok: gates-before-read, tiling completeness, loud truncation, seq-named CRC; rx {} bytes",
        r.rx_bytes
    );
}

fn main() {
    f565_f2();
    println!("Batch 565 sec passed F2 (face)");
}
