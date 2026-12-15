# Batch 531 — Clippy line input
**Status:** CLOSED — diagnostic only. No automatic edit qualifies.

## Source and reproduction

Plan 527 reserved this review in `78e8180c`. Two independent reads agreed on the first-use and whitespace limitations. The pinned [Clippy implementation](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/clippy_lints/src/methods/read_line_without_trim.rs#L27-L122) resolves a standard input receiver and local binding. It checks the first use for primitive numeric or boolean parsing, literal equality in either direction, or a literal suffix. A previous use such as popping the newline ends the search. Parsing a String falls outside the primitive set.

On m3 with Rust 1.99.1, `clippy-driver --edition 2024 --crate-name line_input --emit metadata --error-format=json` reported the lint at lines 11, 16, 21, 26, 31, 42 and 49 of the [UI source](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/tests/ui/read_line_without_trim.rs). Applying the seven MachineApplicable spans from the end of the buffer backward exactly reproduced the [.fixed fixture](https://github.com/rust-lang/rust-clippy/blob/3908db84fa183f43713298ae61603ddaca755559/tests/ui/read_line_without_trim.fixed). That file emitted zero diagnostics.

## Discriminating controls

A separate Rust executable read one record from stdin and compared integer parsing directly, after removing at most one CRLF or LF, and after trim_end(). Each row used a fresh process.

| Input | Direct | Record terminator removed | trim_end() |
|---|---|---|---|
| 7 followed by LF or CRLF | error | 7 | 7 |
| 7 at EOF | 7 | 7 | 7 |
| 7 followed by a space at EOF | error | error | 7 |
| 7 followed by space, tab or U+00A0, then LF | error | error | 7 |
| Empty input | error | error | error |

The space-at-EOF example also changed a space suffix check from true to false. An empty suffix matched even with a final LF. The parser alone cannot decide whether the caller intended to accept padded input.

## Decision

The Clippy seed corpus and proposer directory have no matching stdin rule. The structural safety condition in `src/domains/clippy_lints/proposers/mod.rs` lines 36–43 rules out a general fix, even for an immediate primitive parse. The existing typed suggestion feed in `src/draft/clippy_feed.rs` lines 44–59 restricts application to eligible lints. Keep that restriction. No new proposer, changes to freeze tables or performance claims. Revisit only with a caller contract specifying accepted trailing whitespace.
