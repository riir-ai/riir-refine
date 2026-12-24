//! Batch 549, Plan 544. Original examples based on Gradiated/grad at
//! 151d2dd63fa730e4b1c9a2116df02b62502b1c12 (MIT).
//! See `sdks/rust/src/transport.rs` 4–12 and 674–690, `sdks/rust/src/sse.rs`
//! 29–50 and `core/src/router.rs` 15–43, 270–280 and 338–340.
//! The incremental scan is a local refinement. See `fixtures/p544_transport.rs`
//! for the response matrix, framing parity, probe counts and ranking reversal.

use crate::domains::rust_perf::PerfRule;

pub fn entries() -> Vec<PerfRule> {
    vec![
        PerfRule {
            rule_id: "keyed-post-idempotency-retry-matrix".to_string(),
            name: "Gate HTTP response retries on replay guarantees, capacity refusal and the full server delay.".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// A write may already have committed. Clamping retries too early.
fn retry(status: u16, wait: u64) -> Option<u64> {
    matches!(status, 408 | 409 | 429 | 500..=599).then_some(wait.min(60))
}
"#.to_string(),
            fixed_code: r#"use std::time::Duration;

// keyed means a POST with a stable key and server-side replay support.
fn replay(method: &str, keyed: bool, status: u16, delay: Option<Duration>,
          capacity_refusal: bool, remaining: u8) -> bool {
    if remaining == 0 || capacity_refusal
        || delay.is_some_and(|d| d > Duration::from_secs(60)) {
        return false;
    }
    match status {
        429 => true,
        409 => keyed && delay.is_some(),
        408 | 500 | 502 | 503 | 504 => keyed
            || matches!(method, "GET" | "HEAD" | "PUT" | "DELETE"),
        _ => false,
    }
}
"#.to_string(),
            context_notes: Some("Grade B-, suggestion only. NotBenchable-by-domain. Apply this response matrix only under the documented service contract. A regular 429 guarantees rejection before execution here. A queue capacity error is terminal. A keyed POST with Retry-After on 409 can wait for an in-flight request. Reuse the same key and body across attempts. Honor the entire delay or decline if the caller budget cannot cover it. A 60 s hint passes the service limit and 60001 ms fails. Handle transport failures separately. An unkeyed POST requires proof that no request was sent before retrying a connection failure. The sec entries_13 ownership check separately addresses ambiguous creates.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "incremental-parser-resumes-scan-at-last-offset".to_string(),
            name: "Carry the first undecided byte across stream chunks and retain a trailing CR until the next byte resolves CRLF.".to_string(),
            category: "io".to_string(),
            buggy_code: r#"// Each small append searches the entire unfinished line again.
fn append(buf: &mut Vec<u8>, chunk: &[u8]) -> Option<usize> {
    buf.extend_from_slice(chunk);
    buf.iter().position(|&b| matches!(b, b'\r' | b'\n'))
}
"#.to_string(),
            fixed_code: r#"// Initially the buffer is empty and scan is zero.
fn feed(buf: &mut Vec<u8>, scan: &mut usize, chunk: &[u8], mut emit: impl FnMut(&[u8])) {
    buf.extend_from_slice(chunk);
    let mut start = 0;
    while *scan < buf.len() {
        let b = buf[*scan];
        if b == b'\r' && *scan + 1 == buf.len() {
            break;
        }
        if matches!(b, b'\r' | b'\n') {
            emit(&buf[start..*scan]);
            *scan += usize::from(b == b'\r' && buf.get(*scan + 1) == Some(&b'\n'));
            start = *scan + 1;
        }
        *scan += 1;
    }
    buf.drain(..start);
    *scan -= start;
}
"#.to_string(),
            context_notes: Some("Grade B, suggestion only. NotBenchable-by-domain for the timing harness. The fixture counts inspected bytes on k equal chunks of width w without terminators. Restarting costs w*k*(k+1)/2 probes and carrying costs w*k. This count excludes copying and makes no latency claim. Drain once per feed and rebase the cursor. Preserve empty records, split CRLF and incomplete suffixes. Finalize pending CR at EOF according to the protocol. This push parser complements entries_30's pull-based BufRead scratch reuse. R3a hardening is independent. Bound retained line and accumulated event bytes before allocation and reject oversize inputs. No independent stream controller was established.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
        PerfRule {
            rule_id: "repeated-observations-averaged-within-prompt-group".to_string(),
            name: "Give each observed prompt group equal weight by averaging repeated scores within each model and group first.".to_string(),
            category: "measurement-honesty".to_string(),
            buggy_code: r#"// Extra samples from an easy prompt can reverse a model ranking.
fn score(rows: &[f64]) -> Option<f64> {
    (!rows.is_empty()).then(|| rows.iter().sum::<f64>() / rows.len() as f64)
}
"#.to_string(),
            fixed_code: r#"// One model, one split, one slice per resolved group.
fn balanced(groups: &[&[f64]]) -> Option<f64> {
    let (sum, n) = groups.iter().filter(|g| !g.is_empty())
        .fold((0.0, 0usize), |(s, n), g| {
            (s + g.iter().sum::<f64>() / g.len() as f64, n + 1)
        });
    (n > 0).then(|| sum / n as f64)
}
"#.to_string(),
            context_notes: Some("Grade B-, suggestion only. NotBenchable-by-domain. Use for prompt-balanced evaluation with finite scores. Respect explicit group IDs before canonical prompt identity, keep each group in one split and report coverage. Compare models on common support. Three ones for one prompt and one zero for another average to 0.75 by row and 0.5 by prompt, reversing the ranking against a constant 0.625. Replicating an entire group's observations leaves its mean unchanged. Missing groups supply no score. Retain row weights when sampling frequency is the target distribution. Batch 402 entries_96 selects a lower median across paired trials and cannot correct unequal prompt multiplicity.".to_string()),
            #[cfg(feature = "rust_perf_bench")]
            bench_spec: None,
        },
    ]
}
