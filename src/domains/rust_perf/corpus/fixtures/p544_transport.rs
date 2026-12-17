//! Plan 544. Original decision fixtures. Run standalone with rustc --edition 2024 --test.
//! Origins are resolved before policy checks. The service guarantees keyed replay.
use std::time::Duration;

type Origin<'a> = (&'a str, &'a str, u16);

fn follow(method: &str, initial: Origin<'_>, next: Origin<'_>, followed: u8) -> bool {
    followed < 5 && matches!(method, "GET" | "HEAD") && initial == next
}

fn replay(
    method: &str,
    keyed: bool,
    status: u16,
    delay: Option<Duration>,
    capacity_refusal: bool,
    remaining: u8,
) -> bool {
    if remaining == 0 || capacity_refusal || delay.is_some_and(|d| d > Duration::from_secs(60)) {
        return false;
    }
    match status {
        429 => true,
        409 => keyed && delay.is_some(),
        408 | 500 | 502 | 503 | 504 => keyed || matches!(method, "GET" | "HEAD" | "PUT" | "DELETE"),
        _ => false,
    }
}

fn balanced(groups: &[&[f64]]) -> Option<f64> {
    let (total, count) = groups
        .iter()
        .filter(|g| !g.is_empty())
        .fold((0.0, 0usize), |(s, n), g| {
            (s + g.iter().sum::<f64>() / g.len() as f64, n + 1)
        });
    (count > 0).then(|| total / count as f64)
}

#[test]
fn redirect_boundary() {
    let home = ("https", "a.example", 443);
    for method in ["GET", "HEAD"] {
        assert!(follow(method, home, home, 4));
        assert!(!follow(method, home, home, 5));
        for other in [
            ("http", home.1, 443),
            ("https", "b.example", 443),
            ("https", home.1, 444),
        ] {
            assert!(!follow(method, home, other, 0));
        }
    }
    assert!(!follow("POST", home, home, 0));
}

#[test]
fn response_policy() {
    let limit = Some(Duration::from_secs(60));
    for keyed in [false, true] {
        for hint in [None, limit] {
            assert_eq!(
                replay("POST", keyed, 409, hint, false, 1),
                keyed && hint.is_some()
            );
            assert!(replay("POST", keyed, 429, hint, false, 1));
            assert!(!replay("POST", keyed, 429, hint, true, 1));
            for code in [408, 500, 502, 503, 504] {
                assert_eq!(replay("POST", keyed, code, hint, false, 1), keyed);
                assert!(replay("PUT", keyed, code, hint, false, 1));
            }
        }
    }
    assert!(!replay(
        "GET",
        false,
        503,
        Some(Duration::from_millis(60001)),
        false,
        1
    ));
    assert!(!replay("POST", true, 503, limit, false, 0));
    assert!(!replay("POST", true, 404, limit, false, 1));
}

#[test]
fn group_weighting() {
    let a = [1., 1., 1., 0.];
    let b = balanced(&[&[0.625; 3], &[0.625]]).unwrap();
    assert!(a.iter().sum::<f64>() / 4. > b);
    assert_eq!(balanced(&[&a[..3], &a[3..]]), Some(0.5));
    assert!(0.5 < b);
    for first in [&[0., 1.][..], &[0., 1., 0., 1.]] {
        assert_eq!(balanced(&[first, &[1.], &[]]), Some(0.75));
    }
    assert_eq!(balanced(&[&[]]), None);
}
fn records(chunks: &[&[u8]], carry: bool) -> (Vec<Vec<u8>>, Vec<u8>, usize) {
    let mut buf = Vec::new();
    let mut rows = Vec::new();
    let mut cursor = 0;
    let mut probes = 0;
    for chunk in chunks {
        buf.extend_from_slice(chunk);
        let mut start = 0;
        if !carry {
            cursor = 0;
        }
        while cursor < buf.len() {
            let byte = buf[cursor];
            probes += 1;
            if byte == b'\r' && cursor + 1 == buf.len() {
                break;
            }
            if matches!(byte, b'\r' | b'\n') {
                rows.push(buf[start..cursor].to_vec());
                cursor += usize::from(byte == b'\r' && buf.get(cursor + 1) == Some(&b'\n'));
                start = cursor + 1;
            }
            cursor += 1;
        }
        buf.drain(..start);
        cursor -= start;
    }
    (rows, buf, probes)
}

#[test]
fn splits() {
    let bytes = b"one\r\ntwo\rthree\n\ntail\r";
    for i in 0..=bytes.len() {
        for j in i..=bytes.len() {
            for carry in [false, true] {
                let (lines, tail, _) = records(&[&bytes[..i], &bytes[i..j], &bytes[j..]], carry);
                assert_eq!(lines, [&b"one"[..], b"two", b"three", b""]);
                assert_eq!(tail, b"tail\r");
            }
        }
    }
}

#[test]
fn probes() {
    for k in [1, 2, 8, 64] {
        for w in [1, 7, 128, 1024] {
            let block = vec![b'x'; w];
            let mut chunks = vec![block.as_slice(); k];
            let expected = vec![b'x'; k * w];
            for carry in [false, true] {
                let (lines, tail, n) = records(&chunks, carry);
                assert!(lines.is_empty());
                assert_eq!(tail, expected);
                assert_eq!(n, if carry { k * w } else { k * w * (k + 1) / 2 });
            }
            chunks.push(b"\r");
            chunks.push(b"\n\n");
            for carry in [false, true] {
                let (lines, tail, _) = records(&chunks, carry);
                assert_eq!(lines, [expected.as_slice(), b""]);
                assert!(tail.is_empty());
            }
        }
    }
}

// Optional parity against the verified source checkout. No vendored source.
#[cfg(grad_reference)]
#[path = "../../../../../.raw/grad/sdks/rust/src/sse.rs"]
mod reference;

#[cfg(grad_reference)]
#[test]
fn event_parity() {
    use reference::SseParser;
    let input =
        "id: 7\r\nevent: sample\rdata: α\ndata: two\r\nretry: 5\r\n\r\n: comment\ndata: end\n\n"
            .as_bytes();
    let expected = SseParser::new().feed(input);
    assert_eq!(expected.len(), 2);
    assert_eq!(expected[0].data, "α\ntwo");
    assert_eq!(expected[1].id.as_deref(), Some("7"));
    for i in 0..=input.len() {
        for j in i..=input.len() {
            let chunks = [&input[..i], &input[i..j], &input[j..]];
            for carry in [false, true] {
                let (lines, tail, _) = records(&chunks, carry);
                assert!(tail.is_empty());
                let mut parser = SseParser::new();
                let mut actual = Vec::new();
                for mut line in lines {
                    line.push(b'\n');
                    actual.extend(parser.feed(&line));
                }
                assert_eq!(actual, expected);
            }
        }
    }
}
