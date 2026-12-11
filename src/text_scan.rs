//! Shared parse-light text guards for the compile-fix lanes.
//!
//! The casualty law's bounded helpers, in ONE home: `draft::clippy_feed`'s
//! `unused_mut` feature-casualty gate (riir-refine Tier-1 batch, verdict C2)
//! and the `rustc_errors` playbooks' feature-combination law (issue 270)
//! both need the same three primitives — the enclosing-fn brace scan, the
//! cfg-occurrence scan, and the attribute-run scan above an item. Deduplicating
//! them is the point: the two lanes must never disagree about what
//! "conservative" means.
//!
//! Parse-light discipline (the unused_mut gate's doctrine, verbatim in
//! spirit): textual, no `syn`, no disk, no cargo. Unbalanced braces inside
//! string literals can mis-place a body bound — the failure modes are a
//! refusal (`None`) or a WIDER region (over-refusal), never a silent pass.

/// A plain ascii identifier: non-empty, `[A-Za-z_][A-Za-z0-9_]*`. Raw
/// identifiers (`r#type`) and unicode idents do not qualify.
#[must_use]
pub fn is_plain_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Does `src[start..end]` carry any compile-time cfg — an attribute
/// (`#[cfg` / `#[cfg_attr`) or the `cfg!` macro? The conservative
/// feature-casualty signal: a region that mentions cfg MAY compile to
/// different code under another feature posture of the owning crate, so
/// every consumer that needs "identical under every feature combination"
/// must treat it as unprovable and refuse.
#[must_use]
pub fn region_has_cfg(src: &str, start: usize, end: usize) -> bool {
    let Some(region) = src.get(start..end) else {
        return true; // unestablishable bounds refuse (never a silent pass)
    };
    region.contains("#[cfg") || region.contains("cfg!(")
}

/// Does the attribute run directly above the line containing `item_start`
/// contain a cfg? `item_start` may be mid-line (an offset inside the
/// item's decl) — the walk starts at the newline BEFORE the item's line,
/// so only the FULL lines above are examined, walking back while the
/// trimmed line starts with `#[` (an attribute); stops at the first
/// non-attribute line (or start of file).
#[must_use]
pub fn attrs_above_contain_cfg(src: &str, item_start: usize) -> bool {
    let head = &src[..item_start.min(src.len())];
    // The newline immediately before the item's line — mid-line and
    // line-start offsets both land here. No newline => the item is on the
    // first line, nothing above it.
    let Some(mut line_end) = head.rfind('\n') else {
        return false;
    };
    loop {
        let line_start = head[..line_end].rfind('\n').map_or(0, |nl| nl + 1);
        let line = head[line_start..line_end].trim_start();
        if !line.starts_with("#[") {
            // A blank or code line ends the attribute run.
            return false;
        }
        if line.contains("#[cfg") {
            return true;
        }
        if line_start == 0 {
            return false; // top of file — run exhausted
        }
        line_end = line_start - 1;
    }
}

/// The nearest `fn` keyword above `pos` whose brace body contains it:
/// returns `(fn_keyword_offset, body_start, body_end)` with the body the
/// brace interior. Unbalanced braces inside string literals can mis-place
/// the body bounds — the failure modes are a refusal (`None`) or a WIDER
/// region (over-refusal), never a silent pass.
///
/// Moved verbatim from `draft::clippy_feed` (the `unused_mut` casualty
/// gate's own scanner) so both casualty lanes share one home.
#[must_use]
pub fn enclosing_fn_body(src: &str, pos: usize) -> Option<(usize, usize, usize)> {
    let mut upper = pos;
    while upper > 0 {
        let rel = src[..upper].rfind("fn ")?;
        let boundary_ok = rel == 0
            || src[..rel]
                .chars()
                .next_back()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        upper = rel;
        if !boundary_ok {
            continue;
        }
        let Some(open_rel) = src[rel..].find('{') else {
            continue;
        };
        let open = rel + open_rel;
        if open >= pos {
            continue; // a fn declared after the decl — not the enclosing one
        }
        let bytes = src.as_bytes();
        let mut depth = 0usize;
        let mut i = open;
        while i < bytes.len() {
            match bytes[i] {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        if pos < i {
                            return Some((rel, open + 1, i));
                        }
                        break;
                    }
                    return None; // the fn body closed before pos
                }
                _ => {}
            }
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ident_accepts_and_refuses_the_documented_classes() {
        assert!(is_plain_ident("count"));
        assert!(is_plain_ident("_private"));
        assert!(is_plain_ident("MAX_RETRIES"));
        assert!(!is_plain_ident(""));
        assert!(!is_plain_ident("9lives"));
        assert!(!is_plain_ident("r#type"));
        assert!(!is_plain_ident("has space"));
    }

    #[test]
    fn cfg_scan_finds_both_spellings_and_refuses_unestablishable_bounds() {
        let src = "#[cfg(feature = \"f\")]\nfn a() {}\nfn b() { let _ = cfg!(test); }\n";
        assert!(region_has_cfg(src, 0, src.len()));
        assert!(region_has_cfg(
            src,
            src.find("fn b").unwrap(),
            src.len() - 1
        ));
        // A region genuinely free of cfg spellings reads false.
        let clean = "fn a() {}\n";
        assert!(!region_has_cfg(clean, 0, clean.len()));
        // Unestablishable bounds (out of range) refuse.
        assert!(region_has_cfg(src, 0, src.len() + 10));
    }

    #[test]
    fn attrs_above_scans_the_contiguous_run_only() {
        let src = "#[cfg(feature = \"f\")]\n#[inline]\nfn gated() {}\n\nfn plain() {}\n";
        let gated_at = src.find("fn gated").unwrap();
        assert!(attrs_above_contain_cfg(src, gated_at));
        // Mid-line offsets (inside the decl) must still see the cfg ABOVE
        // the item's line — the captured casualty shape a6.
        let name_at = src.find("gated()").unwrap();
        assert!(name_at > gated_at);
        assert!(attrs_above_contain_cfg(src, name_at));
        // `#[inline]` alone carries no cfg — the run is scanned, the result
        // is false only when no run line mentions cfg.
        let plain_src = "#[inline]\nfn plain2() {}\n";
        assert!(!attrs_above_contain_cfg(
            plain_src,
            plain_src.find("fn plain2").unwrap()
        ));
        let plain_at = src.find("fn plain()").unwrap();
        assert!(!attrs_above_contain_cfg(src, plain_at));
        // First-line item: nothing above.
        assert!(!attrs_above_contain_cfg("fn top() {}\n", 0));
    }

    #[test]
    fn fn_body_scan_matches_the_clippy_feed_precedent() {
        let src = "pub fn probe(v: u8) -> u8 {\n    let x = v;\n    x\n}\n";
        let pos = src.find("let x").unwrap();
        let (kw, bs, be) = enclosing_fn_body(src, pos).expect("body found");
        assert!(src[kw..].starts_with("fn probe"));
        assert!(pos >= bs && pos < be);
        assert_eq!(&src[bs..be], "\n    let x = v;\n    x\n");
    }
}
