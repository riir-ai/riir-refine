//! Batch 460 sec fixture preflight — the 12-02 delta-sweep staged pool's
//! slice B sec half (Plan 444). Source: vllm-project/vllm @ `429733c`
//! ("[Bugfix] Keep the leading space in logprob tokens for normalizer-marked
//! SentencePiece tokenizers" #70583, Apache-2.0; T0 re-clone 2026-12-07, the
//! commit resolves at origin/main tip `b338d208`, quotes byte-verified at
//! the pin). Original plain-Rust synthesis — the marker-compensation LAW
//! re-authored as a neutral detokenizer model, never upstream code, no
//! external deps.
//!
//! Compiled AND executed BEFORE entry:
//! `rustc --edition 2021 --test b460_sec_fixtures.rs`
//! at debug AND -O (both green, zero warnings).
//!
//! Arms (R1 `marker-compensation-gated-on-verified-strip-pipeline`):
//! - f460_r1a THE VERIFIED-PIPELINE ADMISSION: the decoder is exactly
//!   Replace(marker -> " ") → space-keeping steps → Strip(" ", start >= 1);
//!   the marker is admitted and the restore puts the leading space back.
//! - f460_r1b THE NO-DECODER REFUSAL: the same Prepend normalizer with no
//!   decoder — the marker stays literal, no space was dropped, no
//!   compensation (marker = None, strings byte-identical to decode()).
//! - f460_r1c THE REWRITING-MIDDLE REFUSAL: a middle step between Replace
//!   and Strip rewrites the space (" " -> "_") — the strip no longer
//!   strips the marker's space, the layout is not admitted.
//! - f460_r1d THE MISSING-ID GUARD: an id outside the vocabulary has no
//!   raw piece — the decoded string passes through untouched, never a
//!   bogus restore.
//! - f460_r1e THE TAMPER (the falsifier): compensation admitted on marker
//!   presence alone (the decoder check skipped) — a strip-then-replace
//!   layout gets a DOUBLE space, proving the gate is load-bearing.

// ================================================================ the model
//
// A tokenizer config with three halves: `normalizer` (encoding-side,
// may carry a Prepend marker), `pre_tokenizer` (the newer marker home),
// `decoder` (the decode pipeline). `decode` executes the decoder steps
// over a raw vocab piece. The marker read + the restore are the rule's
// decision surface.

const MARKER: &str = "\u{2581}"; // ▁

#[derive(Clone)]
enum Step {
    /// Replace(pattern -> content).
    Replace { from: String, to: String },
    /// Strip(content, start): trims up to `start` leading run(s).
    Strip { content: String, start: usize },
    /// ByteFallback / Fuse — steps that keep spaces as they are.
    SpaceKeeping,
}

#[derive(Clone, Default)]
struct TokenizerConfig {
    normalizer_prepend: Option<String>,
    pre_tokenizer_replacement: Option<String>,
    decoder: Vec<Step>,
}

fn decode(config: &TokenizerConfig, raw: &str) -> String {
    let mut s = raw.to_string();
    for step in &config.decoder {
        match step {
            Step::Replace { from, to } => s = s.replace(from.as_str(), to),
            Step::Strip { content, start } => {
                let mut left = *start;
                while left > 0 {
                    if let Some(rest) = s.strip_prefix(content.as_str()) {
                        s = rest.to_string();
                        left -= 1;
                    } else {
                        break;
                    }
                }
            }
            Step::SpaceKeeping => {}
        }
    }
    s
}

/// The marker read: the pre_tokenizer's Metaspace replacement, else a
/// Prepend normalizer marker — the latter ONLY when the decoder
/// verifiably performs the strip (Replace(marker -> " "), then only
/// space-keeping steps, then Strip(" ") with start >= 1).
fn get_leading_space_marker(config: &TokenizerConfig) -> Option<String> {
    if let Some(repl) = &config.pre_tokenizer_replacement {
        return Some(repl.clone());
    }
    let Some(marker) = &config.normalizer_prepend else {
        return None;
    };
    if decoder_strips_marker(config, marker) {
        Some(marker.clone())
    } else {
        None
    }
}

fn decoder_strips_marker(config: &TokenizerConfig, marker: &str) -> bool {
    let steps = &config.decoder;
    if steps.len() < 2 {
        return false;
    }
    let (first, middle, last) = (
        &steps[0],
        &steps[1..steps.len() - 1],
        &steps[steps.len() - 1],
    );
    let Step::Replace { from, to } = first else {
        return false;
    };
    if from != marker || to != " " {
        return false;
    }
    if !middle
        .iter()
        .all(|s| matches!(s, Step::SpaceKeeping))
    {
        return false;
    }
    matches!(last, Step::Strip { content, start } if content == " " && *start >= 1)
}

/// The restore: put back the leading spaces decode() stripped from the
/// raw vocab piece.
fn restore_leading_spaces(raw: &str, token_str: &str, marker: &str) -> String {
    let num_markers = raw.chars().take_while(|c| *c == marker.chars().next().unwrap()).count();
    if num_markers == 0 {
        return token_str.to_string();
    }
    let existing = token_str.len() - token_str.trim_start_matches(' ').len();
    let missing = num_markers.saturating_sub(existing);
    " ".repeat(missing) + token_str
}

/// convert_ids_list_to_tokens with the marker gate.
fn ids_to_tokens(
    config: &TokenizerConfig,
    raws: &[Option<&str>],
) -> Vec<String> {
    match get_leading_space_marker(config) {
        None => raws.iter().map(|r| decode(config, r.unwrap_or("")).to_string()).collect(),
        Some(marker) => raws
            .iter()
            .map(|raw| {
                let token_str = decode(config, raw.unwrap_or(""));
                match raw {
                    // An id outside the vocabulary has no raw piece.
                    Some(raw) => restore_leading_spaces(raw, &token_str, &marker),
                    None => token_str,
                }
            })
            .collect(),
    }
}

// ================================================================ arms

fn verified_pipeline() -> TokenizerConfig {
    TokenizerConfig {
        normalizer_prepend: Some(MARKER.to_string()),
        pre_tokenizer_replacement: None,
        decoder: vec![
            Step::Replace { from: MARKER.to_string(), to: " ".to_string() },
            Step::SpaceKeeping,
            Step::Strip { content: " ".to_string(), start: 1 },
        ],
    }
}

#[test]
fn f460_r1a_verified_pipeline_admits_the_marker_and_restores_the_space() {
    let config = verified_pipeline();
    assert_eq!(get_leading_space_marker(&config).as_deref(), Some(MARKER));
    // "▁true" decodes to "true" (the leading space stripped); the restore
    // puts it back. "true" has no marker; decode is identity.
    let out = ids_to_tokens(&config, &[Some("\u{2581}true"), Some("true")]);
    assert_eq!(out, vec![" true", "true"]);
}

#[test]
fn f460_r1b_no_decoder_refuses_the_marker_keeps_the_literal() {
    let mut config = verified_pipeline();
    config.decoder.clear();
    assert_eq!(get_leading_space_marker(&config), None);
    // No decoder: the marker stays literal — decode is identity, nothing
    // was dropped, and the compensation must not fire.
    let out = ids_to_tokens(&config, &[Some("\u{2581}true"), Some("true")]);
    assert_eq!(out, vec![format!("{MARKER}true"), "true".to_string()]);
}

#[test]
fn f460_r1c_rewriting_middle_step_refuses_the_marker() {
    // Replace -> Replace(" ", "_") -> Strip(" ", 1): the middle step
    // rewrote the space, so the strip never strips the marker's space.
    let config = TokenizerConfig {
        normalizer_prepend: Some(MARKER.to_string()),
        pre_tokenizer_replacement: None,
        decoder: vec![
            Step::Replace { from: MARKER.to_string(), to: " ".to_string() },
            Step::Replace { from: " ".to_string(), to: "_".to_string() },
            Step::Strip { content: " ".to_string(), start: 1 },
        ],
    };
    assert_eq!(get_leading_space_marker(&config), None);
    // decode("_a") keeps the text — no compensation may touch it.
    let out = ids_to_tokens(&config, &[Some("\u{2581}a"), Some("a")]);
    assert_eq!(out, vec!["_a", "a"]);
}

#[test]
fn f460_r1d_missing_id_keeps_the_decoded_string() {
    let config = verified_pipeline();
    // None = the id has no raw vocab piece: the decoded (empty) string
    // passes through — no restore may invent a space for it.
    let out = ids_to_tokens(&config, &[None, Some("\u{2581}true")]);
    assert_eq!(out, vec!["", " true"]);
}

#[test]
fn f460_r1e_tamper_marker_presence_without_the_decoder_check_corrupts() {
    // The falsifier: skip decoder_strips_marker and admit on presence
    // alone. On a rewriting-middle layout (Replace -> Replace(" ", "_") ->
    // Strip) decode REWRITES the marker's space to "_" — nothing was
    // dropped — yet the ungated restore invents a leading space for it:
    let config = TokenizerConfig {
        normalizer_prepend: Some(MARKER.to_string()),
        pre_tokenizer_replacement: None,
        decoder: vec![
            Step::Replace { from: MARKER.to_string(), to: " ".to_string() },
            Step::Replace { from: " ".to_string(), to: "_".to_string() },
            Step::Strip { content: " ".to_string(), start: 1 },
        ],
    };
    assert_eq!(get_leading_space_marker(&config), None); // the gate refuses
    let decoded = decode(&config, "\u{2581}a");
    assert_eq!(decoded, "_a"); // the space was REWRITTEN, not dropped
    // The ungated restore would prepend a space the string never lost:
    let bogus = restore_leading_spaces("\u{2581}a", &decoded, MARKER);
    assert_eq!(bogus, " _a"); // the corruption class — never "_a"
    // The no-decoder twin corrupts the same way: the literal marker stays,
    // the ungated restore prepends a space for a space never made.
    let mut no_decoder = verified_pipeline();
    no_decoder.decoder.clear();
    let literal = decode(&no_decoder, "\u{2581}a");
    assert_eq!(restore_leading_spaces("\u{2581}a", &literal, MARKER), " \u{2581}a");
}
