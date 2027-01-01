//! Batch 650 `sec` fixtures, the lumen transcription (Plan 669 /
//! Research 664). Source: lumiscia/lumen @
//! `98f33e4c0323ce301d7d5c5d1fa80f3db7ab062f` (Apache-2.0). Original Rust
//! models, no source code copied.
//!
//! The `r1_*` and `r3_*` modules hold the code shipped in `entries_25`.
//! Each naive module runs too, so every refusal has the failure it stops.
//!
//! Compiled and run before entry, debug and `-C opt-level=3`, no
//! dependencies, no warnings: `rustc --edition 2021 --test b669_sec_fixtures.rs`

use std::cell::RefCell;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
mod r1_naive {
    // NAIVE: the file NAME is checked, then the media library picks the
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
}

#[allow(dead_code)]
mod r1_fixed {
    // FIXED: the library is told which demuxers and protocols it may use.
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
}

#[allow(dead_code)]
mod r3_naive {
    // NAIVE: the client error is formatted straight into the job's failure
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
}

#[allow(dead_code)]
mod r3_fixed {
    // FIXED: the URL is taken out of the error before anything formats it, and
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
}

/// A scratch directory of this test's own, removed when it is dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("b669_sec_{}_{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const MOV: &[u8] = b"ftypisom";
const JPEG: &[u8] = b"\xff\xd8\xff\xe0";
const EXR: &[u8] = b"\x76\x2f\x31\x01";

/// A probing media library. It picks the demuxer from the bytes, follows a
/// playlist to the file it names, and, like the source's library, lets
/// `image2` choose a decoder without reading the format list.
#[derive(Default)]
struct ProbingLibrary {
    followed: RefCell<Vec<String>>,
}

impl ProbingLibrary {
    /// `(demuxer, codec index)` or a negative errno, where the codec index
    /// is 0 for H264, 1 for MJPEG, 2 for EXR and `None` for no stream.
    fn probe(
        &self,
        path: &Path,
        formats: Option<&[&'static str]>,
    ) -> Result<(&'static str, Option<usize>), i32> {
        let allowed = |format: &str| formats.is_none_or(|list| list.contains(&format));
        let still_name = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e == "jpg");
        let Ok(bytes) = fs::read(path) else {
            // No file: `image2` with patterns off is an empty stream.
            return if still_name && allowed("image2") {
                Ok(("image2", None))
            } else {
                Err(-2)
            };
        };
        if let Some(target) = bytes.strip_prefix(b"#EXTM3U ") {
            if !allowed("hls") {
                return Err(-22);
            }
            let target = String::from_utf8_lossy(target).into_owned();
            self.followed.borrow_mut().push(target);
            return Ok(("hls", Some(0)));
        }
        let codec = match &bytes[..] {
            MOV => return allowed("mov").then_some(("mov", Some(0))).ok_or(-22),
            JPEG => 1,
            EXR => 2,
            _ => return Err(-22),
        };
        if still_name && allowed("image2") {
            return Ok(("image2", Some(codec)));
        }
        (codec == 1 && allowed("jpeg_pipe"))
            .then_some(("jpeg_pipe", Some(1)))
            .ok_or(-22)
    }
}

impl r1_naive::MediaLibrary for ProbingLibrary {
    fn open(&self, path: &Path, options: &r1_naive::OpenOptions) -> Result<r1_naive::Opened, i32> {
        use r1_naive::Codec;
        let (format, codec) = self.probe(path, options.formats.as_deref())?;
        let codecs = codec.map(|index| [Codec::H264, Codec::Mjpeg, Codec::Exr][index]);
        Ok(r1_naive::Opened {
            format,
            codecs: codecs.into_iter().collect(),
        })
    }
}

impl r1_fixed::MediaLibrary for ProbingLibrary {
    fn open(&self, path: &Path, options: &r1_fixed::OpenOptions) -> Result<r1_fixed::Opened, i32> {
        use r1_fixed::Codec;
        let (format, codec) = self.probe(path, options.formats.as_deref())?;
        let codecs = codec.map(|index| [Codec::H264, Codec::Mjpeg, Codec::Exr][index]);
        Ok(r1_fixed::Opened {
            format,
            codecs: codecs.into_iter().collect(),
        })
    }
}

/// f669_r1 allowlist arm: a playlist renamed to `.mp4` passes the name
/// check and is followed. With the lists set it is refused unopened.
#[test]
fn f669_r1_a_renamed_playlist_is_followed_only_by_the_naive_open() {
    let scratch = Scratch::new("playlist");
    let path = scratch.file("clip.mp4", b"#EXTM3U http://169.254.169.254/latest");

    let library = ProbingLibrary::default();
    assert_eq!(r1_naive::open_media(&library, &path).unwrap().format, "hls");
    assert_eq!(
        *library.followed.borrow(),
        ["http://169.254.169.254/latest"]
    );

    let library = ProbingLibrary::default();
    assert_eq!(
        r1_fixed::open_media(&library, &path),
        Err(r1_fixed::OpenError::UnsupportedInput)
    );
    assert!(library.followed.borrow().is_empty());
}

/// f669_r1 probe-bypass arm: the format list alone lets a renamed still
/// reach a decoder nobody listed. The codec check after the open stops it.
#[test]
fn f669_r1_the_format_list_alone_does_not_stop_a_renamed_still() {
    let scratch = Scratch::new("probe");
    let path = scratch.file("photo.jpg", EXR);
    let library = ProbingLibrary::default();

    let options = r1_fixed::open_options(&path);
    let opened = r1_fixed::MediaLibrary::open(&library, &path, &options).unwrap();
    assert_eq!(opened.codecs, [r1_fixed::Codec::Exr]);

    assert_eq!(
        r1_fixed::open_media(&library, &path),
        Err(r1_fixed::OpenError::UnsupportedInput)
    );
}

/// f669_r1 real-file arm: granted to a name with no file behind it, the
/// still demuxer opens an empty stream and reports success.
#[test]
fn f669_r1_a_missing_still_is_an_error_not_an_empty_stream() {
    let scratch = Scratch::new("missing");
    let path = scratch.0.join("missing.jpg");
    let library = ProbingLibrary::default();

    let opened = r1_naive::open_media(&library, &path).unwrap();
    assert!(opened.codecs.is_empty());

    assert!(
        !r1_fixed::open_options(&path)
            .formats
            .unwrap()
            .contains(&"image2")
    );
    assert_eq!(
        r1_fixed::open_media(&library, &path),
        Err(r1_fixed::OpenError::Library(-2))
    );
}

/// f669_r1 control arm: ordinary media still opens, and the options never
/// expand patterns or leave a protocol open.
#[test]
fn f669_r1_ordinary_media_still_opens() {
    let scratch = Scratch::new("control");
    let library = ProbingLibrary::default();
    let movie = scratch.file("clip.mov", MOV);
    let still = scratch.file("photo.jpg", JPEG);
    assert_eq!(
        r1_fixed::open_media(&library, &movie).unwrap().format,
        "mov"
    );
    let opened = r1_fixed::open_media(&library, &still).unwrap();
    assert_eq!(opened.codecs, [r1_fixed::Codec::Mjpeg]);
    let options = r1_fixed::open_options(&still);
    assert!(!options.expand_patterns);
    assert_eq!(options.protocols, Some("file"));
}

const SIGNED: &str = "https://cdn.example/clip.mp4?X-Signature=deadbeef";

/// f669_r3 leak arm: the naive message carries the signature, the fixed
/// one does not and still names the cause.
#[test]
fn f669_r3_the_signature_stays_out_and_the_cause_stays_in() {
    let naive = r3_naive::failure_message(
        "intro",
        r3_naive::RequestError {
            url: Some(SIGNED.to_string()),
            cause: Some("connection refused".into()),
        },
    );
    assert!(naive.contains("X-Signature=deadbeef"));
    assert!(!naive.contains("connection refused"));

    let fixed = r3_fixed::failure_message(
        "intro",
        r3_fixed::RequestError {
            url: Some(SIGNED.to_string()),
            cause: Some("connection refused".into()),
        },
    );
    assert_eq!(
        fixed,
        "media 'intro': error sending request: connection refused"
    );
}

/// f669_r3 limit arm: a source that prints the URL itself is not cleaned.
/// This pins the stated limit, it is not a wanted outcome.
#[test]
fn f669_r3_a_source_that_names_the_url_still_leaks() {
    let message = r3_fixed::failure_message(
        "intro",
        r3_fixed::RequestError {
            url: Some(SIGNED.to_string()),
            cause: Some(format!("redirect loop at {SIGNED}").into()),
        },
    );
    assert!(message.contains("X-Signature=deadbeef"));
}

/// Whether an address is refused. A short list stands in for the full block
/// table. Only `2000::/3` passes as IPv6, so an IPv4-mapped address is
/// refused unless it is first read as the IPv4 address it reaches.
fn is_refused(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        IpAddr::V6(ip) => (ip.segments()[0] & 0xe000) != 0x2000,
    }
}

/// Follows redirects the way a client does: names go through the filtered
/// resolver, literal addresses skip it. `check_hops` is the per-hop check.
fn fetch(hops: &[&str], check_hops: bool) -> Result<IpAddr, &'static str> {
    let resolve = |host: &str| -> Option<IpAddr> {
        let answer: IpAddr = match host {
            "media.example" => "93.184.216.34",
            "rebind.example" => "10.0.0.5",
            _ => return None,
        }
        .parse()
        .unwrap();
        (!is_refused(answer)).then_some(answer)
    };
    let mut reached = Err("no hops");
    for host in hops {
        reached = match host.parse::<IpAddr>() {
            Ok(ip) if check_hops && is_refused(ip) => return Err("non-public host"),
            Ok(ip) => Ok(ip),
            Err(_) => Ok(resolve(host).ok_or("non-public host")?),
        };
    }
    reached
}

/// f669_f1: the resolver refuses a name that resolves inside, but a
/// redirect to a literal address never asks it, so each hop is checked.
#[test]
fn f669_f1_a_literal_redirect_skips_the_resolver() {
    assert!(fetch(&["media.example"], true).is_ok());
    assert!(fetch(&["rebind.example"], false).is_err());
    for inside in ["169.254.169.254", "::ffff:169.254.169.254"] {
        assert!(fetch(&["media.example", inside], false).is_ok());
        assert!(fetch(&["media.example", inside], true).is_err());
    }
    assert!(fetch(&["::ffff:93.184.216.34"], true).is_ok());
}

/// f669_f2: with the permit taken from the request head, a request past the
/// cap costs no body read and no parse.
#[test]
fn f669_f2_a_request_past_the_cap_is_refused_unread() {
    let serve = |permit_first: bool| {
        let (cap, mut in_flight, mut bytes_read, mut refused) = (2_usize, 0, 0, 0);
        for body in [&[b'x'; 1000][..]; 5] {
            if !permit_first {
                bytes_read += body.len();
            }
            if in_flight == cap {
                refused += 1;
                continue;
            }
            in_flight += 1;
            if permit_first {
                bytes_read += body.len();
            }
        }
        (refused, bytes_read)
    };
    assert_eq!(serve(false), (3, 5000));
    assert_eq!(serve(true), (3, 2000));
}
