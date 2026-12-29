# Plan 647 — Clippy manual_main_separator_str screen
**Status:** Closed 29 December 2026 ICT. [Research 650](../.research/650_main_separator_str.md) found the adjusted-type guard (&str expected) is typeck territory — the firing surface extends into annotation-invisible positions (format args) and the &String shape is silent-upstream/E0308-if-fired; zero default-eco evidence mass. Review-only.
**Lease closed:** glm-flash@amo, 1798591200, original expiry 2026-12-31T22:40:00Z (claim `8f7973a2`).

- [x] Check existing coverage (zero corpus hits; 0 default-eco evidence rows measured) and the upstream lint source (adjusted-type guard read at `b940084d7e`).
- [x] Replay the suggested edit on the canonical &str-let, format-arg, &String (trust arm) and owned-String shapes.
- [x] Record automatic rewrite eligibility, evidence census and queue outcome.
