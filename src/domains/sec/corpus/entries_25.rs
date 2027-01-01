//! Entries slice 25, Batch 650 (Plan 669 / Research 664): the lumen
//! transcription's two security rules. Source: lumiscia/lumen @
//! `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (Apache-2.0).
//! The kernel rule is `entries_gpu_235`. Four faces land on `rust_perf` rules
//! and two on `sec` rules in the same commit. The code below is an original
//! model, compiled and run in `fixtures/b669_sec_fixtures.rs`.

use crate::domains::sec::{SecFamily, SecRule};

#[allow(clippy::too_many_lines)] // data table, not logic (the corpus convention)
pub(super) fn entries() -> Vec<SecRule> {
    vec![
        SecRule {
            rule_id: "in-process-media-input-allowlist-probe-bypass".to_string(),
            family: SecFamily::InputValidation,
            sec_concept: "a media library running in this process picks its demuxer by probing the file's BYTES, so a check on the file name decides nothing: a playlist renamed to clip.mp4 is opened as a playlist, and its demuxer then opens the paths or hosts the playlist names. Tell the library what it may use BEFORE the open, and check again what it picked. FOUR PARTS, and the first alone is not enough. (1) ALLOWLIST the demuxers and the protocols in the open options, keeping out every demuxer that opens other files or hosts. crates/ffmpeg/src/format.rs:171-181: 'Everything here keeps a file's data inside that file. Demuxers that open other files or hosts named by the input (`hls`, `dash`, `concat`, `image2`, `imf`, `mlv`, `vobsub`, `rtsp`, `sap`, `sdp`) must stay out', with protocols limited to 'file'. `mov` also has external data references, and the source lists it only because FFmpeg follows them 'with `enable_drefs`, which is never set'. (2) RE-CHECK THE CODEC AFTER THE OPEN for a demuxer that ignores the list: `image2` 'picks one by probing the file's bytes, without consulting `format_whitelist`, so a renamed file could otherwise reach any image decoder FFmpeg has'. The source admits it only for jpg, jpeg and bmp, then refuses any codec but MJPEG and BMP. (3) TURN PATTERN EXPANSION OFF AND REQUIRE A REAL FILE: `pattern_type=none` reads the path itself instead of expanding %d and globs, but 'Given a name with no file behind it, that option leaves an empty stream that opens successfully'. (4) NAME THE REFUSAL: FFmpeg reports a format or protocol off the lists as EINVAL, and the source rewrites that one code to 'container format or protocol is not supported', leaving every other error as it was. SCOPE: this limits which demuxers and decoders untrusted bytes can reach. It does not make the admitted decoders memory safe, so a separate process is a further layer, not a replacement. REGIME: any service or tool that opens user-supplied media through FFmpeg, GStreamer or a similar probing library. ANTI-REGIME: files this program wrote itself, and inputs meant to be playlists, which need their own host and path policy. Rust shape: av_dict_set for format_whitelist, protocol_whitelist and pattern_type before avformat_open_input, then a codec_id check over the streams. The same two whitelists exist as ffmpeg command-line options, so a subprocess caller owes them too. KINSHIP, compose never merge: `untrusted-path-join-escape` owns where a supplied NAME may point, and `egress-resolve-pinned-address-validate` owns which ADDRESS a dial may reach. THIS owns which parser a file's own bytes may select. Dedup at 46d4d567 over sec, rust_perf and kernel_opt (protocol_whitelist, format_whitelist, demuxer, image2, avformat, ffmpeg): no owner, the hits are a process-name list and an OpenCL image type. Suggest-only: which formats a product accepts is its own decision. Detector: none at landing. Fixture: `fixtures/b669_sec_fixtures.rs` f669_r1 (the renamed playlist, the renamed still that passes the format list, the missing still, ordinary media). Source: lumiscia/lumen @ 98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 650 / Plan 669 / Research 664.".to_string(),
            buggy_code: r#"// NAIVE: the file NAME is checked, then the media library picks the
// demuxer by probing the file's BYTES. A playlist renamed to clip.mp4
// passes, and its demuxer opens whatever paths or hosts the playlist
// names. No demuxer or protocol was ever ruled out.
use std::path::Path;

/// What the media library is told before it opens an input.
#[derive(Clone, Debug)]
pub struct OpenOptions {
    /// Demuxers it may use. `None` leaves every demuxer it was built with.
    pub formats: Option<Vec<&'static str>>,
    /// Protocols it may read through. `None` leaves all of them.
    pub protocols: Option<&'static str>,
    /// Whether `%d` and globs in the name expand to other files.
    pub expand_patterns: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    Bmp,
    Exr,
    H264,
    Mjpeg,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub format: &'static str,
    pub codecs: Vec<Codec>,
}

/// The in-process media library. Errors are negative errno values.
pub trait MediaLibrary {
    fn open(&self, path: &Path, options: &OpenOptions) -> Result<Opened, i32>;
}

pub fn open_media(library: &impl MediaLibrary, path: &Path) -> Result<Opened, String> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if !["mp4", "mov", "jpg", "png"].contains(&extension) {
        return Err(format!("unsupported file type: {extension}"));
    }
    let options = OpenOptions {
        formats: None,
        protocols: None,
        expand_patterns: true,
    };
    library
        .open(path, &options)
        .map_err(|code| format!("open failed: {code}"))
}
"#.to_string(),
            fixed_code: r#"// FIXED: the library is told which demuxers and protocols it may use.
// The one demuxer that picks a decoder from the bytes without reading
// that list is admitted only for a few still extensions, only for a file
// that exists, and its codec is checked again after the open.
use std::path::Path;

/// Demuxers that keep a file's data inside that file. Playlist, manifest
/// and concat demuxers, which open other files or hosts, stay out.
const ALLOWED_FORMATS: [&str; 5] = ["mov", "matroska", "png_pipe", "jpeg_pipe", "bmp_pipe"];
const ALLOWED_PROTOCOLS: &str = "file";
const STILL_EXTENSIONS: [&str; 3] = ["jpg", "jpeg", "bmp"];
const STILL_CODECS: [Codec; 2] = [Codec::Mjpeg, Codec::Bmp];
const EINVAL: i32 = 22;

/// What the media library is told before it opens an input.
#[derive(Clone, Debug)]
pub struct OpenOptions {
    /// Demuxers it may use. `None` leaves every demuxer it was built with.
    pub formats: Option<Vec<&'static str>>,
    /// Protocols it may read through. `None` leaves all of them.
    pub protocols: Option<&'static str>,
    /// Whether `%d` and globs in the name expand to other files.
    pub expand_patterns: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    Bmp,
    Exr,
    H264,
    Mjpeg,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub format: &'static str,
    pub codecs: Vec<Codec>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    /// The container, protocol or still codec is not on the lists.
    UnsupportedInput,
    /// Any other error from the library, as it reported it.
    Library(i32),
}

/// The in-process media library. Errors are negative errno values.
pub trait MediaLibrary {
    fn open(&self, path: &Path, options: &OpenOptions) -> Result<Opened, i32>;
}

pub fn open_options(path: &Path) -> OpenOptions {
    let mut formats = ALLOWED_FORMATS.to_vec();
    let is_still = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| STILL_EXTENSIONS.iter().any(|s| e.eq_ignore_ascii_case(s)));
    // With patterns off, a name with no file behind it opens as an empty
    // stream, so the still demuxer also needs a real file.
    if is_still && path.is_file() {
        formats.push("image2");
    }
    OpenOptions {
        formats: Some(formats),
        protocols: Some(ALLOWED_PROTOCOLS),
        expand_patterns: false,
    }
}

pub fn open_media(library: &impl MediaLibrary, path: &Path) -> Result<Opened, OpenError> {
    let opened = library
        .open(path, &open_options(path))
        .map_err(|code| match code {
            // The library's answer for a format or protocol off the lists.
            code if code == -EINVAL => OpenError::UnsupportedInput,
            code => OpenError::Library(code),
        })?;
    let refused_still =
        opened.format == "image2" && opened.codecs.iter().any(|c| !STILL_CODECS.contains(c));
    if refused_still {
        return Err(OpenError::UnsupportedInput);
    }
    Ok(opened)
}
"#.to_string(),
        },
        SecRule {
            rule_id: "request-error-messages-drop-credential-bearing-url".to_string(),
            family: SecFamily::SensitiveData,
            sec_concept: "an HTTP client error usually prints the URL it was requesting, and a presigned URL carries its credential in the query string, so formatting that error into a job failure, an API response or a log line hands out a working link. Take the URL out of the error BEFORE anything formats it, and add the cause back from the source chain so the message still says what went wrong. THE SOURCE, crates/server/src/media_staging.rs:417-429, the doc of request_failure_cause: 'The URL is dropped because it may carry signed query parameters. The cause is only in the source chain, not in reqwest's own message.' The body is `let error = error.without_url();`, then the message followed by each source in turn. Both halves matter: dropping the URL alone leaves a message that says only that a request failed, which invites someone to put the full error back. STATED LIMIT: `without_url` cleans the client's own message and nothing else. Each source is printed as it is, so a custom redirect policy or resolver that names the URL in its own error still shows it. REGIME: failures of requests whose URL carries a credential (presigned object-store links, tokens in query parameters) that reach a user, a stored job record or a log. ANTI-REGIME: URLs with nothing secret in them, where the URL is the most useful part of the message. Naming the host alone keeps most of that value, and the source prints the alias and host beside the cause. KINSHIP, compose never merge: `auth-header-not-marked-sensitive` owns a credential in a HEADER printed with the header map, `credential-material-in-command-argv` owns one on a command line, `redaction-audit-hit-carries-raw-match` owns one repeated by the redaction log. THIS owns the one an ERROR's Display carries. Dedup at 46d4d567 (without_url, signed query, query param, presigned): no owner, the one sec hit is about percent-encoding. Suggest-only: whether a URL holds a credential is the caller's knowledge. Detector: none at landing. Fixture: `fixtures/b669_sec_fixtures.rs` f669_r3 (the signature stays out and the cause stays in, and a source that names the URL still leaks, which pins the limit). Source: lumiscia/lumen @ 98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f (Apache-2.0, quotes checked at the pin 2027-01-01). Batch 650 / Plan 669 / Research 664.".to_string(),
            buggy_code: r#"// NAIVE: the client error is formatted straight into the job's failure
// message. Its Display prints the request URL, and a presigned URL carries
// its credential in the query, so the message shown to the caller and kept
// with the job holds a working download link.
use std::error::Error;
use std::fmt;

/// An HTTP client error that remembers the URL it was requesting.
#[derive(Debug)]
pub struct RequestError {
    pub url: Option<String>,
    pub cause: Option<Box<dyn Error + Send + Sync>>,
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("error sending request")?;
        match &self.url {
            Some(url) => write!(f, " for url ({url})"),
            None => Ok(()),
        }
    }
}

impl Error for RequestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

pub fn failure_message(alias: &str, error: RequestError) -> String {
    format!("media '{alias}': {error}")
}
"#.to_string(),
            fixed_code: r#"// FIXED: the URL is taken out of the error before anything formats it, and
// the cause, which only the source chain holds, is appended so the message
// still says what went wrong.
use std::error::Error;
use std::fmt;

/// An HTTP client error that remembers the URL it was requesting.
#[derive(Debug)]
pub struct RequestError {
    pub url: Option<String>,
    pub cause: Option<Box<dyn Error + Send + Sync>>,
}

impl RequestError {
    /// The same error with no URL to print.
    pub fn without_url(mut self) -> Self {
        self.url = None;
        self
    }
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("error sending request")?;
        match &self.url {
            Some(url) => write!(f, " for url ({url})"),
            None => Ok(()),
        }
    }
}

impl Error for RequestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

/// Only the client's own message is cleaned. Each source is printed as it
/// is, so a source that names the URL itself would still show it.
pub fn failure_message(alias: &str, error: RequestError) -> String {
    let error = error.without_url();
    let mut message = format!("media '{alias}': {error}");
    let mut source = error.source();
    while let Some(next) = source {
        message.push_str(": ");
        message.push_str(&next.to_string());
        source = next.source();
    }
    message
}
"#.to_string(),
        },
    ]
}
