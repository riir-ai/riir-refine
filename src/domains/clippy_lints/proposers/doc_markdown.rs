//! `clippy::doc_markdown` — backtick-wrap identifier-shaped words in doc
//! comments (Issue 120: the Plan 134 landing's ~35-finding manual backtick
//! pass, the fifth recorded instance of the family in HISTORY — rows #107
//! and #112, Batches 35 and 36 all paid it by hand before the issue
//! existed).
//!
//! This crate compiles with `#![warn(clippy::pedantic)]` at the root, so
//! EVERY new module landing generates the family; the healer being silent
//! on it meant a manual pass per landing — exactly the mechanical work it
//! exists to own.
//!
//! ## Detection: a faithful port of clippy's own predicates
//!
//! The word-level logic is ported VERBATIM from
//! `clippy_lints/src/doc/markdown.rs` (clippy 1.98-era master, fetched
//! 2026-09-16): split on whitespace + `'`, end-trim keeping `:`, the `()`
//! claw-back, start-trim, single-`:` strips, `doc-valid-idents` membership
//! (the 84-entry `DEFAULT_DOC_VALID_IDENTS` default list, embedded), then
//! fire on `has_underscore || contains("::") || is_camel_case ||
//! ends_with("()")` — including the `es`/`ified`/`s` plural stripping in
//! `is_camel_case` (`IDs`, `Vecs`, `Clippy` all stay silent) and the
//! escaped-underscore (`\_`) and underscore+hyphen refusals.
//!
//! ## Why syn attributes, not a line scan
//!
//! Doc comments are located through `syn::visit::Visit` over REAL
//! `#[doc]` attributes (comment-style only — the source at the attribute's
//! byte range must start `///` or `//!`). A raw line scan cannot
//! distinguish a doc comment from a STRING LITERAL containing `///`
//! text — and this repo's own fixtures embed Rust source in strings;
//! backticking those would change behavior. Macro token trees are opaque
//! to syn, so doc-shaped text inside `macro_rules!` bodies is invisible
//! here (divergence: silent, the safe direction).
//!
//! ## Fix shape
//!
//! One `SourceEdit` per word: the word's byte extent replaced by
//! `` `word` `` — byte-identical to real clippy's `MachineApplicable`
//! suggestion (verified by probe, clippy 0.1.98) — or, for bare URLs,
//! by `<word>` (clippy's separate angle-bracket escape, see the URL arm
//! below). Comment-local edits can never change compilation, which is
//! why this sits in `FIXABLE_LINTS`.
//! The P21 oracle lane consumes clippy's own spans verbatim for the same
//! lint once it is in the lane set — the proposer and the oracle lane are
//! complements (the oracle is exact on context, the proposer runs without
//! a feed).
//!
//! ## Context approximations (documented divergences, all skip-direction)
//!
//! Clippy parses the CONCATENATED doc text with pulldown-cmark; this
//! proposer approximates per doc line:
//! - **Fenced code** — a triple-backtick or `~~~` fence toggles tracked
//!   across a doc block (state resets when doc attrs are not on adjacent
//!   lines); fenced lines are skipped. Clippy consumes them as
//!   `CodeBlock` events.
//! - **Indented code** — 4+ spaces after the marker skipped (`CommonMark`
//!   indented code block).
//! - **Inline code spans** — segments between backtick pairs skipped.
//! - **Multi-line inline spans (P125)** — the span state crosses lines:
//!   a line's odd backtick count OPENS a span that keeps following
//!   backtick-free lines inside code until the closing tick. The b360
//!   incident (the fixer wrapped words on the middle lines of a giant
//!   `cargo test …` span, clippy then flagged the words it had just
//!   "fixed") is the regression this carrier closes.
//! - **Unbalanced ticks** — a line with an ODD raw backtick count is
//!   skipped whole (clippy suppresses word checks for the entire
//!   paragraph and fires the help-only "backticks are unbalanced" shape,
//!   which has no suggestion to consume); with P125 the state CARRIES
//!   into the next line, and a span-closing line is skipped whole too
//!   (a missed cosmetic wrap on its trailing prose — never a wrong edit).
//! - **Blockquotes** — lines starting `>` skipped (clippy skips words at
//!   `blockquote_level > 0`).
//! - **Link-shaped tokens** — a raw token containing `](` or `][` is
//!   skipped whole (markdown-link destinations are pulldown territory),
//!   as is a token carrying a `CommonMark` autolink (`<scheme:...>`) —
//!   clippy consumes those as Autolink events and never word-checks them
//!   (probe-silent; without the guard the trim dance unwraps the angles
//!   and double-wraps the inner URI). The guards live on the RAW token,
//!   not the trimmed word: a link whose text is a code span splits across
//!   tick segments, the outside segment starts `](`, and the trim dance
//!   strip that boundary — the riir-chain usage artifact where a bare
//!   `super::` path got backticked INSIDE a link target (2026-09-17).
//! - **Bare URLs** — the OPPOSITE of a skip: clippy's URL arm (the first
//!   arm in `check_word`) fires on any word that parses as an absolute
//!   URL and suggests `<word>`. Probe-verified against installed clippy
//!   0.1.98 (the `target/urlprobe` scratch-crate record): `https://`,
//!   `ftp://`, `wss://` (any RFC scheme, not just http/https), drive
//!   paths `E:/git/...` and `C:/...`, single-slash `http:/x`, and
//!   `file:///usr/bin` all get the angle-bracket suggestion, while
//!   opaque-path words (`foo:bar`, `mailto:x@y`, `localhost:8080`,
//!   `12:30:45`), dangling bare schemes (`https://` with nothing after),
//!   autolinks and markdown links stay silent. Implemented as a bounded
//!   predicate — no `url`-crate dep (the default build stays light);
//!   documented divergences: `IPv6 http://[::1]:8080/` (clippy backticks
//!   the `::1` fragment — a pulldown text-mangling artifact we do not
//!   replicate; our wrap is the whole URL) and special schemes without
//!   `//` (`http:foo` — url normalizes to a host form and fires; we stay
//!   silent).
//! - **`#[doc = "..."]` attribute form** — skipped (the `+3` marker
//!   slicing only holds for comment-style docs).
//! - **`#[doc(hidden)]` items** — clippy skips them entirely; we do not
//!   (the wrap is cosmetic there, never wrong syntax).
//! - **Shell-command lines** (Issue 135 T4) — a doc line whose first word
//!   is a command (`cargo`, `rustup`, `npm`, `git`, …), a `$ ` prompt, or
//!   a relative script path (`./x`, `../x`, `scripts/x`) is skipped whole.
//!   Below the 4-space indented-code threshold such a line IS a paragraph
//!   and clippy suggests backticking one argv token (`--bin gen_corpus` →
//!   ``--bin `gen_corpus` ``), which leaves a line that no longer
//!   copy-pastes into a shell. The right repair is to fence or indent the
//!   command — a human edit. The oracle lane declines the same lines
//!   ([`doc_source_line_is_command`]).

use super::SourceEdit;
use syn::File;

/// clippy's `DEFAULT_DOC_VALID_IDENTS` (`clippy_config/src/conf.rs`, fetched
/// 2026-09-16 from master ≈ 1.98). A consumer's `clippy.toml`
/// `doc-valid-idents` may extend this — we embed the default only; extra
/// exemptions a repo configures are a documented over-wrap divergence
/// (cosmetic, and the oracle lane stays exact).
const DOC_VALID_IDENTS: &[&str] = &[
    "KiB",
    "MiB",
    "GiB",
    "TiB",
    "PiB",
    "EiB",
    "MHz",
    "GHz",
    "THz",
    "AccessKit",
    "CoAP",
    "CoreFoundation",
    "CoreGraphics",
    "CoreText",
    "DevOps",
    "Direct2D",
    "Direct3D",
    "DirectWrite",
    "DirectX",
    "ECMAScript",
    "GPLv2",
    "GPLv3",
    "GitHub",
    "GitLab",
    "IPv4",
    "IPv6",
    "InfiniBand",
    "RoCE",
    "ClojureScript",
    "CoffeeScript",
    "JavaScript",
    "PostScript",
    "PureScript",
    "TypeScript",
    "PowerPC",
    "PowerShell",
    "WebAssembly",
    "NaN",
    "NaNs",
    "OAuth",
    "GraphQL",
    "SQLite",
    "MySQL",
    "PostgreSQL",
    "MariaDB",
    "MongoDB",
    "OCaml",
    "OpenAL",
    "OpenDNS",
    "OpenGL",
    "OpenMP",
    "OpenSSH",
    "OpenSSL",
    "OpenStreetMap",
    "OpenTelemetry",
    "OpenType",
    "WebAuthn",
    "WebGL",
    "WebGL2",
    "WebGPU",
    "WebRTC",
    "WebSocket",
    "WebTransport",
    "WebP",
    "OpenExr",
    "YCbCr",
    "sRGB",
    "TensorFlow",
    "TrueType",
    "iOS",
    "macOS",
    "FreeBSD",
    "NetBSD",
    "OpenBSD",
    "NixOS",
    "TeX",
    "LaTeX",
    "BibTeX",
    "BibLaTeX",
    "MinGW",
    "CamelCase",
];

/// Collect the lint's edits against the original source. Empty = no match.
pub(crate) fn collect_edits(source: &str, file: &File) -> Vec<SourceEdit> {
    let mut edits = Vec::new();
    let mut in_fence = false;
    // P125: inline code spans cross lines — a backtick that opened on an
    // earlier line keeps every following backtick-free line INSIDE code
    // until the closing tick. Without this carrier, a span's middle lines
    // scan as outside-backtick prose and the word pass backticks words that
    // are already inside a span — breaking the span early (the b360
    // incident: `cargo test …` opened on line 3, the fixer wrapped words on
    // line 4, clippy then flagged the words it had just "fixed").
    let mut in_span = false;
    for line in super::helpers::doc_lines(source, file) {
        if line.new_block {
            // A gap between doc attrs = a new doc block: unbalanced-fence
            // state from the previous block must not leak (an unbalanced
            // fence is already broken markdown; suppressing later
            // unrelated docs for it would be a false skip). A span does
            // not cross a doc block either — same reset law.
            in_fence = false;
            in_span = false;
        }
        process_doc_line(
            line.text,
            line.base,
            &mut in_fence,
            &mut in_span,
            &mut edits,
        );
    }
    edits
}

/// Issue 135 T4: first words that make a doc line a shell command. Case
/// sensitive on purpose — `Python`/`Git` in prose stay prose.
const COMMAND_HEADS: &[&str] = &[
    "cargo", "rustup", "rustc", "npm", "npx", "pnpm", "yarn", "uv", "pip", "python", "python3",
    "bash", "sh", "git", "docker", "wrangler", "curl",
];

/// Whether a doc line's text (after the `///` / `//!` marker) reads as a
/// shell command: a `$ ` prompt, a relative script path as the first word,
/// or a [`COMMAND_HEADS`] word followed by at least one argument. A prose
/// line that happens to start `cargo resolves …` is skipped too — a missed
/// cosmetic wrap, the safe direction.
#[must_use]
pub fn doc_line_is_command(text: &str) -> bool {
    let t = text.trim_start();
    if t.starts_with("$ ") {
        return true;
    }
    let mut words = t.split_whitespace();
    let Some(head) = words.next() else {
        return false;
    };
    if head.starts_with("./") || head.starts_with("../") || head.starts_with("scripts/") {
        return true;
    }
    COMMAND_HEADS.contains(&head) && words.next().is_some()
}

/// [`doc_line_is_command`] for the comment-style doc line holding byte
/// `offset` of `src` — the oracle lane's door (it holds a span, not a
/// parsed doc line). A non-doc line is never a command line here.
#[must_use]
pub fn doc_source_line_is_command(src: &str, offset: usize) -> bool {
    let Some(before) = src.get(..offset) else {
        return false;
    };
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    let end = src[start..].find('\n').map_or(src.len(), |i| start + i);
    let line = src[start..end].trim_start();
    match line
        .strip_prefix("//!")
        .or_else(|| line.strip_prefix("///"))
    {
        Some(text) => doc_line_is_command(text),
        None => false,
    }
}

/// Process one doc line's text (`base` = byte offset of `text[0]` in the
/// file). Skips code/quote contexts, then applies clippy's word logic to
/// every outside-backtick segment. `in_span` carries the multi-line inline
/// code-span state ACROSS lines (P125): a span opened on an earlier line
/// keeps this whole line inside code; a line's odd backtick count opens a
/// span that survives into the next line. Single-line balanced pairs keep
/// the old per-line split semantics exactly.
fn process_doc_line(
    text: &str,
    base: usize,
    in_fence: &mut bool,
    in_span: &mut bool,
    edits: &mut Vec<SourceEdit>,
) {
    let indent = text.len() - text.trim_start_matches(' ').len();
    let t = &text[indent..];
    // Fence toggle / fenced-content skip.
    if t.starts_with("```") || t.starts_with("~~~") {
        *in_fence = !*in_fence;
        return;
    }
    if *in_fence {
        return;
    }
    // CommonMark indented code block (4+ spaces).
    if indent >= 4 {
        return;
    }
    // Blockquote content is exempt (clippy: blockquote_level > 0).
    if t.starts_with('>') {
        return;
    }
    // Issue 135 T4: a shell-command line is fenced/indented by a human,
    // never token-backticked (the result stops copy-pasting).
    if doc_line_is_command(t) {
        return;
    }
    // A reference definition can separate its destination from the
    // label with whitespace. Token-level link checks lose that context.
    if !*in_span && t.starts_with('[') && t.contains("]:") {
        return;
    }
    let tick_count = text.matches('`').count();
    // P125: inside a span opened on an earlier line — the whole line is
    // code (clippy's pulldown walk checks no words in a Code event). The
    // span's parity toggles on this line's ticks; the whole-line skip is
    // the same conservative posture as the unbalanced-tick arm below (a
    // missed cosmetic wrap on a span-closing line, never a wrong edit).
    if *in_span {
        if tick_count % 2 == 1 {
            *in_span = false;
        }
        return;
    }
    // Per-line unbalanced-tick approximation: an odd raw backtick count
    // suppresses the paragraph in clippy (help-only fire). With P125 the
    // state now CARRIES: the next line resumes inside the span instead of
    // scanning as prose. Balanced pairs are inline code spans — handled by
    // segment splitting below.
    if tick_count % 2 == 1 {
        *in_span = true;
        return;
    }
    // Outside-backtick segments only (even indices after splitting on '`').
    let mut seg_base = base;
    for (seg_idx, segment) in text.split('`').enumerate() {
        let seg_end = seg_base + segment.len();
        if seg_idx % 2 == 0 {
            for (token_off, orig_word) in split_words(segment) {
                let token_start = seg_base + token_off;
                // Link + autolink guards run on the RAW token. The trim
                // dance can strip the very boundary the guard exists for:
                // a link whose text is a code span splits across tick
                // segments, the outside segment starts `](`, and both the
                // start-trim and end-trim eat it — leaving a bare path
                // that fires and backticks the rustdoc link target (a
                // break `--verify` cannot certify: broken intra-doc links
                // are a rustdoc diagnostic, not a rustc one). Same for
                // the `<`/`>` angles an autolink guard needs.
                if token_has_autolink(orig_word)
                    || orig_word.contains("](")
                    || orig_word.contains("][")
                {
                    continue;
                }
                if let Some((word_off, word)) = clippy_trimmed_word(orig_word) {
                    let (open, close) = match fix_shape(word) {
                        FixShape::Silent => continue,
                        FixShape::Backtick => ('`', '`'),
                        FixShape::AngleUrl => ('<', '>'),
                    };
                    let word_start = token_start + word_off;
                    edits.push(SourceEdit {
                        start: word_start,
                        end: word_start + word.len(),
                        replacement: format!("{open}{word}{close}"),
                    });
                }
            }
        }
        // +1 for the consumed '`' separator.
        seg_base = seg_end + 1;
    }
}

/// Split a segment on whitespace and `'` (clippy's separator set),
/// yielding each whitespace-token with its byte offset within the segment.
fn split_words(segment: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0usize;
    let mut rest = segment;
    std::iter::from_fn(move || {
        let lead = rest
            .find(|c: char| !(c.is_whitespace() || c == '\''))
            .unwrap_or(rest.len());
        rest = &rest[lead..];
        offset += lead;
        if rest.is_empty() {
            return None;
        }
        let len = rest
            .find(|c: char| c.is_whitespace() || c == '\'')
            .unwrap_or(rest.len());
        let word = &rest[..len];
        rest = &rest[len..];
        let at = offset;
        offset += len;
        Some((at, word))
    })
}

/// Apply clippy's trim dance to one whitespace-token. Returns the byte
/// offset of the resulting word within the token plus the word, or `None`
/// when the word is empty / all-`:` / a known valid ident.
///
/// Ported from `markdown.rs::check`: end-trim keeping `:`, the `()`
/// claw-back, start-trim, single-`:` strips, valid-ident skip, and the
/// trailing-paren balancing (whose start offset mirrors clippy's
/// `original_len - word.len()` arithmetic).
fn clippy_trimmed_word(orig_word: &str) -> Option<(usize, &str)> {
    let trim_pattern = |c: char| !c.is_alphanumeric() && c != ':';
    // Trim punctuation as in `some comment (see foo::bar).`
    let end_trimmed = orig_word.trim_end_matches(trim_pattern);
    let mut word = end_trimmed;
    // If the word is immediately followed by `()`, claw it back.
    if let Some(tmp) = orig_word.get(..word.len() + 2) {
        if tmp.ends_with("()") {
            word = tmp;
        }
    }
    let original_len = word.len();
    let start_trimmed = word.trim_start_matches(trim_pattern);
    let mut word_off = original_len - start_trimmed.len();
    word = start_trimmed;
    // Remove a leading/trailing single `:` which may be part of a sentence.
    if word.starts_with(':') && !word.starts_with("::") {
        let stripped = word.trim_start_matches(':');
        word_off += word.len() - stripped.len();
        word = stripped;
    }
    if word.ends_with(':') && !word.ends_with("::") {
        word = word.trim_end_matches(':');
    }
    if word.chars().all(|c| c == ':') {
        return None;
    }
    if DOC_VALID_IDENTS.contains(&word) {
        return None;
    }
    // Ensure that all reachable matching closing parens are included as
    // well (clippy's `size_diff` arithmetic, faithfully — it can exceed
    // the true leading offset when a trailing `:` was stripped; that only
    // matters when unclosed parens coexist with both strips, where clippy
    // makes the same move).
    let size_diff = original_len - word.len();
    let mut open_parens = 0usize;
    let mut close_parens = 0usize;
    for c in word.chars() {
        if c == '(' {
            open_parens += 1;
        } else if c == ')' {
            close_parens += 1;
        }
    }
    while close_parens < open_parens
        && orig_word
            .get(size_diff..=(word.len() + size_diff))
            .is_some_and(|tmp| tmp.ends_with(')'))
    {
        word = &orig_word[size_diff..(word.len() + size_diff)];
        word_off = size_diff;
        close_parens += 1;
    }
    if word.is_empty() {
        return None;
    }
    Some((word_off, word))
}

/// The fix shape clippy's `MachineApplicable` suggestion carries for this
/// word: silent, the backtick wrap, or the bare-URL angle-bracket escape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FixShape {
    Silent,
    Backtick,
    AngleUrl,
}

/// The firing predicate, ported from `markdown.rs::check_word` including
/// the URL arm.
fn fix_shape(word: &str) -> FixShape {
    /// clippy's `is_camel_case`: starts upper (not digit/lower), ≥2
    /// uppercase, ≥1 lowercase, all alphanumeric — with the plural strips
    /// (`IDs`, `Vecs`, `Clippy` stay silent).
    fn is_camel_case(s: &str) -> bool {
        // Nested fns FIRST (items_after_statements) and the plural strips
        // ported without let-chains (this crate is pre-2024 edition):
        // `-es` after an all-upper S|X stem ("Boxes"), `-ified` after an
        // all-upper stem, then a single trailing `s`.
        fn all_upper(p: &str) -> bool {
            p.chars().all(|c| c.is_ascii_uppercase())
        }
        fn ends_s_or_x(p: &str) -> bool {
            matches!(p.chars().last(), Some('S' | 'X'))
        }
        if s.starts_with(|c: char| c.is_ascii_digit() || c.is_ascii_lowercase()) {
            return false;
        }
        let s = if let Some(prefix) = s.strip_suffix("es") {
            if all_upper(prefix) && ends_s_or_x(prefix) {
                prefix
            } else {
                s.strip_suffix('s').unwrap_or(s)
            }
        } else if let Some(prefix) = s.strip_suffix("ified") {
            if all_upper(prefix) {
                prefix
            } else {
                s.strip_suffix('s').unwrap_or(s)
            }
        } else {
            s.strip_suffix('s').unwrap_or(s)
        };
        s.chars().all(char::is_alphanumeric)
            && s.chars().filter(|c| c.is_uppercase()).take(2).count() > 1
            && s.chars().filter(|c| c.is_lowercase()).take(1).count() > 0
    }
    fn has_underscore(s: &str) -> bool {
        s != "_" && !s.contains("\\_") && s.contains('_')
    }
    fn has_hyphen(s: &str) -> bool {
        s != "-" && s.contains('-')
    }

    // Arm order is load-bearing (clippy's check_word): the URL arm runs
    // before the shape arms, so an `ftp://foo_bar-baz.com` word angle-wraps
    // rather than backtick-wrapping.
    if is_absolute_url(word) {
        return FixShape::AngleUrl;
    }

    // Mixed-case words with BOTH separators are names, not idents
    // (clippy Issue #2343 class) — refused before any arm fires.
    if has_underscore(word) && has_hyphen(word) {
        return FixShape::Silent;
    }
    if has_underscore(word) || word.contains("::") || is_camel_case(word) || word.ends_with("()") {
        FixShape::Backtick
    } else {
        FixShape::Silent
    }
}

/// clippy's URL-arm predicate without the `url`-crate dep. Master (and the
/// probe-verified installed 0.1.98) test `Url::parse(word)` +
/// `!url.cannot_be_a_base()`; for single doc-line tokens that reduces to:
/// an RFC-3986 scheme (`[a-zA-Z][a-zA-Z0-9+.-]*`) then a `/`-rooted
/// remainder (the `//` authority form for any scheme, or a `/`-absolute
/// path — probe-fired: `x://y`, `x:/y`, `file:///usr/bin`, and the
/// drive-letter `E:/git/...` shape, scheme `e` being legal per RFC).
///
/// The cannot-be-a-base guard is what keeps the Rust-shaped words in the
/// backtick arms: `foo::bar` parses as scheme `foo` + opaque path `:bar`
/// (no `/`), `12:30:45` has no valid scheme (digit start), and a scheme
/// word without any `/` (`mailto:x@y`, `localhost:8080`) parses but stays
/// cannot-be-a-base — all silent, all probe-verified. Dangling bare
/// schemes (`https://` with nothing after) never reach the `/` test:
/// the upstream trim dance end-trims the `/` tail and strips the lone
/// `:`, collapsing the token to the bare scheme name (probe-silent).
fn is_absolute_url(word: &str) -> bool {
    let Some(colon) = word.find(':') else {
        return false;
    };
    let scheme = &word[..colon];
    let mut chars = scheme.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return false;
    }
    word[colon + 1..].starts_with('/')
}

/// A `CommonMark` autolink anywhere in the raw token: `<` + URI + `>` with
/// an RFC-3986 scheme (`<https://a>`, `<mailto:x@y>`, `<b::c>` — a URI
/// path may carry `:`, so `b::c` qualifies). Pulldown consumes these as
/// Autolink events before `check_word` runs — clippy is probe-silent on
/// the shape — while the trim dance alone would unwrap the angles and
/// fire the URL arm on the inner URI. A `<word>` with no scheme (the
/// HTML-tag-shaped token) is NOT an autolink and keeps its pre-existing
/// trim-dance behavior.
fn token_has_autolink(orig_word: &str) -> bool {
    let Some(lt) = orig_word.find('<') else {
        return false;
    };
    let Some(gt_rel) = orig_word[lt..].find('>') else {
        return false;
    };
    let inner = &orig_word[lt + 1..lt + gt_rel];
    let Some(colon) = inner.find(':') else {
        return false;
    };
    let scheme = &inner[..colon];
    let mut chars = scheme.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return false;
    }
    !inner[colon + 1..].is_empty()
}

#[cfg(test)]
mod tests {
    use super::super::propose_fix;

    #[test]
    fn p44_multibyte_doc_content_no_panic_correct_edits() {
        // P44: the evidence class — multi-byte chars (curly quote / em-dash)
        // in doc comments while doc_lines slices byte-indexed lines. A clean
        // parse of this text has boundary-safe spans, so the propose path
        // must neither panic nor misplace the rewrite.
        let src = "/// The seat’s shader_perf pool —uléiš decisions only.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        // The rewrite lands on the code word, not shifted into the
        // multi-byte region on either side of it.
        assert!(out.contains("`shader_perf`"), "{out}");
        assert!(out.contains("uléiš"), "{out}");
        assert!(out.contains('’'), "{out}");
        assert!(syn::parse_file(&out).is_ok(), "{out}");
    }

    #[test]
    fn snake_case_and_camel_case_wrap() {
        let src = "/// Runs the shader_perf stage over a HashMap of buckets.\nfn stage() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert_eq!(
            out,
            "/// Runs the `shader_perf` stage over a `HashMap` of buckets.\nfn stage() {}"
        );
        assert!(syn::parse_file(&out).is_ok(), "{out}");
    }

    #[test]
    fn reference_definition_preserves_destination_and_adjacent_prose() {
        let src = "/// See [`kind`].\n///\n/// [`kind`]: WindowsPrefixComponent::kind\n///\n/// Use some_value.\nfn go() {}";
        let fixed = propose_fix("doc_markdown", src).expect("adjacent prose");
        assert_eq!(fixed, src.replace("some_value", "`some_value`"));
        for line in [
            "[kind]:super::some_type",
            "  [two words]: https://example.org/a_b",
            "[name]: <super::ItemName> \"a_title\"",
        ] {
            let src = format!("/// {line}\nfn go() {{}}");
            assert!(propose_fix("doc_markdown", &src).is_none(), "{line}");
        }
    }

    #[test]
    fn path_words_wrap_whole() {
        let src = "/// See std::vec::Vec for details.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("`std::vec::Vec`"), "{out}");
    }

    #[test]
    fn call_suffix_wraps_with_parens() {
        let src = "/// Call foo() first.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("`foo()`"), "{out}");
    }

    #[test]
    fn wrapped_parens_word_wraps_inner_only() {
        // clippy strips the leading `(` (start-trim) and the balancing
        // claw-back only re-adds CLOSING parens — so `(shader_perf)`
        // wraps the inner word: `(`shader_perf`)`.
        let src = "/// Call (shader_perf) here.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("(`shader_perf`)"), "{out}");
    }

    #[test]
    fn backticked_words_untouched() {
        let src = "/// The `shader_perf` lane and the `HashMap` pool.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn fenced_code_skipped_and_prose_after_fence_resumes() {
        let src = "/// Example:\n///\n/// ```\n/// let shader_perf = 1;\n/// ```\n/// Then shader_perf again.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires after the fence");
        assert!(out.contains("Then `shader_perf` again."), "{out}");
        assert!(
            !out.contains("let `shader_perf`"),
            "fenced line must stay untouched: {out}"
        );
    }

    #[test]
    fn indented_code_skipped() {
        let src = "/// Text:\n///\n///     let shader_perf = 1;\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn blockquote_lines_skipped() {
        let src = "/// Quote:\n/// > shader_perf lives here.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn shell_command_lines_skipped_issue_135() {
        // The reflex-site `466e331` artifact: 3 spaces is below the
        // indented-code threshold, so the line is a paragraph — and still a
        // command nobody should backtick one argv token of.
        for line in [
            "//!   cargo run -p arena-head-wasm --bin gen_corpus",
            "/// cargo test --features shader_perf",
            "/// $ make shader_perf",
            "/// scripts/full_gate.sh --allow_partial",
            "/// ./gen_corpus.sh --out corpus_dir",
            "/// git log --grep=shader_perf",
        ] {
            let src = format!("{line}\nfn go() {{}}");
            assert!(propose_fix("doc_markdown", &src).is_none(), "{line}");
        }
        // Prose around the command line still fires; a capitalised head and
        // a lone head word are prose.
        let src =
            "//! Regen the shader_perf corpus:\n//!\n//!   cargo run --bin gen_corpus\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires on the prose line");
        assert!(
            out.contains("`shader_perf`") && out.contains("--bin gen_corpus"),
            "{out}"
        );
        assert!(propose_fix("doc_markdown", "/// Python runs shader_perf.\nfn go() {}").is_some());
        assert!(propose_fix("doc_markdown", "/// cargo\nfn go() {}").is_none());
    }

    #[test]
    fn source_line_command_probe_reads_the_doc_marker() {
        use super::doc_source_line_is_command as probe;
        let src = "fn a() {}\n//!   cargo run --bin gen_corpus\n/// The shader_perf lane.\nlet s = \"cargo run x\";\n";
        let at = |needle: &str| src.find(needle).unwrap();
        assert!(probe(src, at("gen_corpus")));
        assert!(!probe(src, at("shader_perf")));
        assert!(
            !probe(src, at("run x")),
            "a string literal is not a doc line"
        );
        assert!(!probe(src, src.len() + 5), "out-of-range offset");
    }

    #[test]
    fn unbalanced_tick_line_skipped() {
        let src = "/// A stray ` tick then shader_perf.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    /// P125: the b360 incident shape — a multi-line inline code span (one
    /// backtick on the opener, one on the closer). The span's middle lines
    /// carry bare `snake_case` words; the span-blind per-line model wrapped
    /// them, breaking the span early so real clippy then flagged the very
    /// words the fixer had just "fixed". The cross-line carrier keeps the
    /// whole span silent.
    #[test]
    fn multiline_span_keeps_middle_lines_silent_p125() {
        let src = "/// Batch GOAT. SLOW: run explicitly with `cargo test -p x --lib\n/// --features rust_perf_bench batch334_cache --\n/// --ignored --nocapture --release`.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    /// P125: the LITERAL b360 incident text (pre-fixer), replayed — the
    /// old per-line model wrapped `rust_perf_bench` and
    /// `batch334_goat_single_entry_cache` on the span's middle line here,
    /// which broke the span early and made real clippy flag the words the
    /// fixer had just "fixed" (the `--features rust_perf_bench --tests`
    /// posture, the only lane that compiles cfg(bench) docs).
    #[test]
    fn b360_incident_replay_stays_silent() {
        let src = concat!(
            "/// Batch 334 GOAT (the single-entry cache lead is the batch's benchable\n",
            "/// rule): run the validator and print the verdict. SLOW (spawns a cargo\n",
            "/// build + run): run explicitly with `cargo test -p riir-refine --lib\n",
            "/// --features rust_perf_bench batch334_goat_single_entry_cache --\n",
            "/// --ignored --nocapture --release`.\n",
            "#[cfg(feature = \"rust_perf_bench\")]\n",
            "#[test]\n",
            "fn batch334_goat_single_entry_cache() {}"
        );
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    /// P125: the state must not stick — a span that OPENS on line 1 (odd
    /// tick) and CLOSES on line 2 leaves later prose scanning exactly as
    /// before.
    #[test]
    fn prose_resumes_after_multiline_span_closes() {
        let src = "/// Run the pinned cell: `cargo test --release --ignored\n/// --nocapture`.\n/// Then the shader_perf stage runs.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires after the span closes");
        assert!(out.contains("`shader_perf`"), "edit: {out}");
    }

    /// P125: a doc-block gap resets the span state — an unbalanced opener
    /// in one comment must not suppress the NEXT comment's scanning.
    #[test]
    fn doc_block_gap_resets_span_state() {
        let src = "/// A stray ` opens a span here.\nfn first() {}\n\n/// The shader_perf stage runs.\nfn second() {}";
        let out = propose_fix("doc_markdown", src).expect("the second block scans");
        assert!(out.contains("`shader_perf`"), "edit: {out}");
    }

    /// P125: a span-closing line's trailing prose is skipped whole (the
    /// same conservative posture as the unbalanced-tick arm) — disclosed,
    /// never a wrong edit. Line 1 opens (odd), line 2 closes (odd) with
    /// trailing prose that stays unwrapped.
    #[test]
    fn span_closing_line_skipped_whole() {
        let src = "/// Run the stage `cargo test --release\n/// --nocapture`. Then shader_perf stays bare.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn valid_idents_stay_silent() {
        for ident in [
            "macOS",
            "GraphQL",
            "sRGB",
            "WebAssembly",
            "MySQL",
            "CamelCase",
        ] {
            let src = format!("/// The {ident} lane.\nfn go() {{}}");
            assert!(
                propose_fix("doc_markdown", &src).is_none(),
                "{ident} is a valid ident"
            );
        }
    }

    #[test]
    fn all_caps_and_plain_words_silent() {
        for word in ["NASA", "TODO", "IDs", "Vecs", "Clippy", "foo", "Bar"] {
            let src = format!("/// The {word} lane.\nfn go() {{}}");
            assert!(
                propose_fix("doc_markdown", &src).is_none(),
                "{word} must stay silent"
            );
        }
    }

    #[test]
    fn underscore_hyphen_mix_silent() {
        let src = "/// The foo_bar-baz shape.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn escaped_underscore_silent() {
        let src = "/// The foo\\_bar emphasis.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn possessive_split_silent() {
        let src = "/// clippy's own lint.\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn link_shaped_tokens_skipped() {
        // Intra-doc and external link shapes: clippy checks the link TEXT
        // through pulldown events; our token-level approximation refuses
        // the whole link-shaped word (documented divergence).
        for src in [
            "/// See [shader_perf](Vec) now.\nfn go() {}",
            "/// See [shader_perf](https://example.com/a_b) now.\nfn go() {}",
            "/// See <https://example.com/foo_bar> now.\nfn go() {}",
        ] {
            assert!(propose_fix("doc_markdown", src).is_none(), "{src}");
        }
    }

    #[test]
    fn inner_docs_process() {
        let src = "//! Crate shader_perf docs.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("`shader_perf`"), "{out}");
    }

    #[test]
    fn attr_form_doc_skipped() {
        // The `#[doc = "..."]` attribute form is a documented divergence:
        // the +3 marker slicing only holds for comment-style docs.
        let src = "#[doc = \"the shader_perf lane\"]\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn string_literal_fake_doc_untouched() {
        // THE load-bearing safety property: a string literal containing
        // doc-shaped text is never an attribute — a line scan would
        // backtick (and so rewrite) STRING CONTENT here.
        let src =
            "fn fixture() -> &'static str {\n    \"/// the shader_perf lane\\n\"\n}\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none());
    }

    #[test]
    fn fixpoint_stable() {
        let src = "/// Runs the shader_perf stage over a HashMap.\nfn stage() {}";
        let once = propose_fix("doc_markdown", src).expect("fires");
        assert!(propose_fix("doc_markdown", &once).is_none(), "idempotent");
    }

    #[test]
    fn multiple_words_one_line() {
        let src = "/// shader_perf meets ArcSwapGuard.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("`shader_perf` meets `ArcSwapGuard`"), "{out}");
    }

    #[test]
    fn bare_urls_angle_wrap_not_backtick() {
        // Probe-verified against installed clippy 0.1.98 (the
        // target/urlprobe scratch-crate record): the URL arm fires for ANY
        // RFC scheme and suggests the `<word>` escape — including shapes
        // carrying an underscore, which proves the URL arm precedes the
        // backtick shape arms.
        for (url, wrapped) in [
            ("https://example.com/foo", "<https://example.com/foo>"),
            ("ftp://foo_bar.com", "<ftp://foo_bar.com>"),
            ("wss://chat.example.com/ws", "<wss://chat.example.com/ws>"),
            ("s3://bucket/key", "<s3://bucket/key>"),
        ] {
            let src = format!("/// See {url} for details.\nfn go() {{}}");
            let out = propose_fix("doc_markdown", &src).expect("fires");
            assert!(out.contains(wrapped), "{url} -> {out}");
            assert!(syn::parse_file(&out).is_ok(), "{out}");
            assert!(
                !out.contains(&format!("`{url}`")),
                "backtick shape is wrong: {out}"
            );
        }
    }

    #[test]
    fn drive_letter_and_single_slash_paths_fire() {
        // The url crate treats a `/`-absolute remainder as host/path-based
        // for any legal scheme — including the single-letter drive scheme.
        let src = "/// Lives at E:/git/riir-refine via file:///usr/bin.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("<E:/git/riir-refine>"), "{out}");
        assert!(out.contains("<file:///usr/bin>"), "{out}");
    }

    #[test]
    fn url_trailing_punctuation_stays_outside_the_wrap() {
        // The trim dance strips the sentence period and the wrapping paren
        // BEFORE the URL arm — clippy's span covers the inner word only.
        let src = "/// Ends with https://example.com. Wrapped (http://a.b) here.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("<https://example.com>."), "{out}");
        assert!(out.contains("(<http://a.b>)"), "{out}");
    }

    #[test]
    fn opaque_scheme_words_stay_silent() {
        // Probe-silent: opaque paths parse but stay cannot-be-a-base, and a
        // dangling `scheme://` collapses to the bare scheme in the trim
        // dance (the trailing `/` pair end-trims, the lone `:` strips).
        for src in [
            "/// Email mailto:foo@bar.com here.\nfn go() {}",
            "/// Port localhost:8080 shape.\nfn go() {}",
            "/// Time 12:30:45 and ratio 1:2.\nfn go() {}",
            "/// Single foo:bar colon word.\nfn go() {}",
            "/// Dangling https:// scheme alone.\nfn go() {}",
        ] {
            assert!(propose_fix("doc_markdown", src).is_none(), "{src}");
        }
    }

    #[test]
    fn autolinks_stay_silent_even_with_punctuation() {
        // The autolink guard runs on the RAW token because the trim dance
        // strips the angles: `<url>.` and `(<url>)` would otherwise feed
        // the inner URI to the URL arm (double-wrap / no-op-edit FPs).
        // `<b::c>` is an autolink too — a URI path may carry `:`.
        for src in [
            "/// Visit <https://example.com>. Now.\nfn go() {}",
            "/// Wrapped (<https://example.com>) tight.\nfn go() {}",
            "/// A <b::c> autolink.\nfn go() {}",
            "/// Mail <mailto:foo@bar.com> me.\nfn go() {}",
        ] {
            assert!(propose_fix("doc_markdown", src).is_none(), "{src}");
        }
    }

    #[test]
    fn code_span_link_target_untouched() {
        // The sibling's riir-chain usage artifact (2026-09-17): a link whose
        // TEXT is a code span splits across tick segments — the outside
        // segment starts `](`, and the trim dance strips that boundary, so
        // the trimmed word is a bare path that fires. The link-target guard
        // must run on the RAW token (where `](` still exists), or the fix
        // backticks the rustdoc path and breaks the link — a break the
        // compile gate cannot certify (broken intra-doc links are a rustdoc
        // diagnostic, not a rustc one).
        let src =
            "/// [`DelegationAuthoriser`](super::delegation::DelegationAuthoriser)\nfn go() {}";
        assert!(propose_fix("doc_markdown", src).is_none(), "{src}");
        // Reference-style and plain-text link shapes too:
        for src in [
            "/// See [the doc][shader_perf_ref] now.\nfn go() {}",
            "/// See [the doc](crate::shader_perf) now.\nfn go() {}",
        ] {
            assert!(propose_fix("doc_markdown", src).is_none(), "{src}");
        }
    }

    #[test]
    fn colon_path_words_still_backtick() {
        // THE cannot-be-a-base guard's load-bearing direction: `foo::bar`
        // parses as a URL (scheme `foo`, opaque path `:bar`) but must fall
        // through to the backtick arms, not be stolen by the URL arm.
        let src = "/// Control foo::bar and std::vec::Vec here.\nfn go() {}";
        let out = propose_fix("doc_markdown", src).expect("fires");
        assert!(out.contains("`foo::bar`"), "{out}");
        assert!(out.contains("`std::vec::Vec`"), "{out}");
        assert!(!out.contains("<foo"), "URL arm must not fire: {out}");
    }
}
